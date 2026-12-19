// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 0 Signal Triad           | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, ABI seams & invariants.         | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect 4-Signal Quad summary.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/triad.h                    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.prelude.triad.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 2 (Freestanding 4-Signal Triad)                           | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | freestanding_signal_triad                                                       | || [M.2] KIND      ||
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
// || | @role          Zero-Heap 4-Signal Quad (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL) & T4 Guards                  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 0 Leaf 2 4-Signal Triad Gate)                           | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) stackless ternary/do-while guards & 8B/20B 4-Signal Quad state cards                        | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       OMNICODE_ENHANCEMENT                                                                             | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | signal_triad_primitives | fail_closed_interlock                                  | || [EXT] FORMAT    ||
// || | @width_ladder  C99..C23 + C++11..23 expression & statement 4-signal quad across all widths                      | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | ROLLBACK (-1) | AWAIT/CATCH (0) | PROCEED/CLEAR (+1)                            | || [EXT] ENVELOPE  ||
// || | @tags          domain:prelude subsystem:signal_triad subsystems:3 class:c_header floor:0 leaf:2                 | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude/attrs.h | out: width.h, bytes.h, prelude.h, Floors 1..7                      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero dynamic allocation, zero longjmp, zero C++ exception unwind tables.                      | || [M.6] INVAR 2   ||
// || |                3. Fail-closed order: OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CATCH_OR / CLEAR (+1).         | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 8:33                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Hear instruction, and be wise, and refuse it not." [C68.111]                                               : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Ecclesiastes 12:10                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "The Preacher sought to find out acceptable words, and that which was written blamelessly, words of truth." : || [Z:-1] LIGHT    ||
// ||   :   Coordinates: [C68.111[00-0-]] (Proverbs 8:33) | [C72.37[-00-0]] (Ecclesiastes 12:10)                        : || [Z:-1] COORDS   ||
// ||   : @principle     Catch adapts softly, Throw refuses invalid bounds, and Tripwire locks corrupt invariants shut  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:360c2f721d6a9830bc134f9e:eb9c921819cd09dd1856fbe741fb440219f2e6a414e48751      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Gives every function four honest exits (+1 clear/proceed, 0 catch/await, -1 throw    : || [M.8] HUMAN     ||
// ||   :     boundary exit, and -2 tripwire halt) without heavy crash-handling runtimes.                               : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Establishes Floor 0 Leaf 2 (OMNICODE_ENHANCEMENT gate) covering all   : || [M.8] ENGINE    ||
// ||   :     4 Signal Quad states (CLEAR/CATCH/THROW/TRIP) and 8B/20B T4 cards above dialect.h and attrs.h.            : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 4-Signal Quad bounds, W^X/zero-heap safety & V2 witness locked; yielding Static Hemisphere X to B2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 4-Signal Quad Axioms & PODs     | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 0 Signal Triad Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..C++23 + ASM Floor 0 Leaf 2 manifold.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 1 Baton & Extern-C Gate : Includes bedrock/prelude/attrs.h & opens C++ extern "C" under !ASM.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 4-Signal Quad lanes (0x01..0x0F), catch walls & baton 0x07.    | || [O.0] ITEM_3    ||
// || | - [O.4]    Corridor, Hints & POD Cards  : Config seam, catch clamps, hint latch, Twin-Rail T4 & 8B/20B PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience 4-Signal Quad model + verified class=c_header posture.  | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Leaf 2 once-guard matched at EOF in Block 5.             | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents macro re-entry loops across staged prelude.h loads while giving clangd a clean doc root.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIAD_H cleanly outside !__ASSEMBLER__ for ASM parity.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 0 Leaf 2 4-Signal Quad (CLEAR/CATCH/THROW/TRIP) intake manifold. */                   // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIAD_H                                                                      // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIAD_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Leaf 1 Dependency & Polyglot Extern-C Baton | Z=0 FIREWALL ]-----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 Leaf 1 attrs.h (and Leaf 0 dialect.h) and opens C++ extern "C" inside !__ASSEMBLER__. | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward Floor 0 DAG (triad -> attrs -> dialect) while keeping ASM free of C tokens.| || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes attrs.h before !__ASSEMBLER__ so ASM inherits Rev 5, OMNI_U_CONST & Leaf 0..1 baton pins.  | || [O.2] DOC_HOW   ||
#include "bedrock/prelude/attrs.h"                                                                                   // | || [O.2] ATTRS     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 4-Signal Quad Lanes, Catch Walls & Baton Axioms | Z=0 AXIOMS ]-------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks immutable Rev 5 pins, 4-Signal Quad bits (0x01..0x0F), catch walls, baton 0x07 & enum mirrors.| || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees full CLEAR/CATCH/THROW/TRIP coverage with zero magic literals left in Blocks 3..5.       | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe axioms + verdict predicate; O.3.2 mirrors axioms as hoverable enums + sentinels.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable ABI Revision, 4-Signal Quad Lanes, Catch Walls & Baton Pins ]------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 0 Leaf 2 Signal Triad interface ABI revision pin (Rev 5). */                              // | || [O.3.1] DOC_TRV ||
#define OMNI_TRIAD_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] T_REV=5   ||
#ifndef OMNI_PRELUDE_TRIAD_REV                                                                                       // | || [O.3.1] PRV_IF  ||
/** @brief Backward-compatible Floor 0 triad revision alias clamped strictly to Rev 5. */                            // | || [O.3.1] DOC_PRV ||
#define OMNI_PRELUDE_TRIAD_REV OMNI_PRELUDE_INTERFACE_REV                                                          // ==| || [PIN] TRIAD_REV ||
#endif /* OMNI_PRELUDE_TRIAD_REV */                                                                                  // | || [O.3.1] PRV_END ||
#if (OMNI_PRELUDE_TRIAD_REV != OMNI_TRIAD_INTERFACE_REV)                                                             // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_PRELUDE_TRIAD_REV diverged from Rev 5 triad pin"                                                    // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
/** @brief 4-Signal Quad lane bit 0 (0x01): +1:CLEAR unobstructed clearance lane. */                                 // | || [O.3.1] DOC_LCL ||
#define OMNI_TRIAD_LANE_CLEAR OMNI_U_CONST(1)                                                                        // | || [PIN] LN_CLEAR  ||
/** @brief 4-Signal Quad lane bit 1 (0x02): 0:CATCH adaptive fallback / rest lane. */                                // | || [O.3.1] DOC_LCA ||
#define OMNI_TRIAD_LANE_CATCH OMNI_U_CONST(2)                                                                        // | || [PIN] LN_CATCH  ||
/** @brief 4-Signal Quad lane bit 2 (0x04): -1:THROW kinetic frame-exit / boundary signal lane. */                   // | || [O.3.1] DOC_LTH ||
#define OMNI_TRIAD_LANE_THROW OMNI_U_CONST(4)                                                                        // | || [PIN] LN_THROW  ||
/** @brief 4-Signal Quad lane bit 3 (0x08): NULL:TRIP mandatory fail-closed breaker lane. */                         // | || [O.3.1] DOC_LTR ||
#define OMNI_TRIAD_LANE_TRIP OMNI_U_CONST(8)                                                                         // | || [PIN] LN_TRIP   ||
/** @brief Full 4-Signal Quad lane bitmask (0x0F = CLEAR | CATCH | THROW | TRIP). */                                 // | || [O.3.1] DOC_QAL ||
#define OMNI_TRIAD_QUAD_ALL OMNI_U_CONST(15)                                                                         // | || [PIN] QUAD_0X0F ||
/** @brief Unoverrideable minimum degraded-catch budget floor (1 catch step). */                                     // | || [O.3.1] DOC_CMN ||
#define OMNI_TRIAD_CATCH_ABS_MIN OMNI_U_CONST(1)                                                                     // | || [PIN] C_MIN=1   ||
/** @brief Unoverrideable maximum degraded-catch budget ceiling wall (64 catch steps). */                            // | || [O.3.1] DOC_CMX ||
#define OMNI_TRIAD_CATCH_ABS_MAX OMNI_U_CONST(64)                                                                    // | || [PIN] C_MAX=64  ||
/** @brief Compile-time predicate matching canonical signed T4/CPI- verdicts in [-2..+1]. */                         // | || [O.3.1] DOC_VRD ||
#define OMNI_TRIAD_IS_VALID_VERDICT(v) (((v) >= -2) && ((v) <= 1))                                                   // | || [PIN] VRD_PRED  ||
/** @brief Exact stack-only byte footprint of omnicode_triad_cfg_t (8 bytes, 0 padding). */                          // | || [O.3.1] DOC_CFB ||
#define OMNI_TRIAD_CFG_BYTES OMNI_U_CONST(8)                                                                         // | || [PIN] CFG_8B    ||
/** @brief Exact stack-only byte footprint of omnicode_triad_flight_card_t (20 bytes, 0 pad). */                     // | || [O.3.1] DOC_FCB ||
#define OMNI_TRIAD_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
/** @brief Canonical Floor 0 Leaf 2 baton bit (0x04 = OMNI_PRELUDE_BIT_TRIAD). */                                    // | || [O.3.1] DOC_BTN ||
#define OMNI_TRIAD_BATON_BIT OMNI_U_CONST(4)                                                                         // | || [PIN] BATON_04  ||
/** @brief Required upstream Floor 0 relay mask beneath Leaf 2 (0x03 = DIALECT | ATTRS). */                          // | || [O.3.1] DOC_UPM ||
#define OMNI_TRIAD_UPSTREAM_MASK OMNI_U_CONST(3)                                                                     // | || [PIN] UP_0X03   ||
/** @brief Cumulative Floor 0 relay mask through Leaf 2 (0x07 = DIALECT | ATTRS | TRIAD). */                         // | || [O.3.1] DOC_CUM ||
#define OMNI_TRIAD_CUMULATIVE_MASK OMNI_U_CONST(7)                                                                   // | || [PIN] MASK_0X07 ||
// || | ---[ O.3.2: Hoverable Signal Triad Axiom Enum Mirrors & Fault-Probe Sentinels ]-------------------------------- | || [O.3.2] AX_MIR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Typed compile-time mirror of O.3.1 4-Signal Quad pins, walls & batons for clangd. */                      // | || [O.3.2] DOC_AXE ||
enum omnicode_prelude_triad_axioms {                                                                                 // | || [O.3.2] AX_ENUM ||
  OMNI_TRIAD_AXIOM_REV = 5,         /**< Immutable Rev 5 ABI pin (OMNI_TRIAD_INTERFACE_REV). */                      // | || [O.3.2] AX_REV  ||
  OMNI_TRIAD_AXIOM_CLEAR_VAL = 1,   /**< Canonical +1 CLEAR / PROCEED signed verdict value. */                       // | || [O.3.2] AX_VCLR ||
  OMNI_TRIAD_AXIOM_CATCH_VAL = 0,   /**< Canonical 0 CATCH / AWAIT signed verdict value. */                          // | || [O.3.2] AX_VCAT ||
  OMNI_TRIAD_AXIOM_THROW_VAL = -1,  /**< Canonical -1 THROW / ROLLBACK signed verdict value. */                      // | || [O.3.2] AX_VTHW ||
  OMNI_TRIAD_AXIOM_TRIP_VAL = -2,   /**< Canonical -2 NULL:TRIP / HALT signed verdict value. */                      // | || [O.3.2] AX_VTRP ||
  OMNI_TRIAD_AXIOM_LANE_CLEAR = 1,  /**< 4-Signal Quad bit 0: +1 CLEAR lane (0x01). */                               // | || [O.3.2] AX_LCL  ||
  OMNI_TRIAD_AXIOM_LANE_CATCH = 2,  /**< 4-Signal Quad bit 1: 0 CATCH lane (0x02). */                                // | || [O.3.2] AX_LCA  ||
  OMNI_TRIAD_AXIOM_LANE_THROW = 4,  /**< 4-Signal Quad bit 2: -1 THROW lane (0x04). */                               // | || [O.3.2] AX_LTH  ||
  OMNI_TRIAD_AXIOM_LANE_TRIP = 8,   /**< 4-Signal Quad bit 3: mandatory NULL TRIP lane (0x08). */                    // | || [O.3.2] AX_LTR  ||
  OMNI_TRIAD_AXIOM_QUAD_ALL = 15,   /**< Full 4-Signal Quad lane mask (0x0F). */                                     // | || [O.3.2] AX_QALL ||
  OMNI_TRIAD_AXIOM_CATCH_MIN = 1,   /**< Catch-budget survival floor (OMNI_TRIAD_CATCH_ABS_MIN). */                  // | || [O.3.2] AX_CMIN ||
  OMNI_TRIAD_AXIOM_CATCH_IDL = 4,   /**< Default 4-state quad catch-budget rung (4). */                              // | || [O.3.2] AX_CIDL ||
  OMNI_TRIAD_AXIOM_CATCH_MAX = 16,  /**< Default upper catch-budget rung (16). */                                    // | || [O.3.2] AX_CMAX ||
  OMNI_TRIAD_AXIOM_CATCH_ABS = 64,  /**< Absolute catch ceiling (OMNI_TRIAD_CATCH_ABS_MAX). */                       // | || [O.3.2] AX_CABS ||
  OMNI_TRIAD_AXIOM_CFG_BYTES = 8,   /**< Stack-only triad cfg POD byte size (8B, 0 pad). */                          // | || [O.3.2] AX_CFG8 ||
  OMNI_TRIAD_AXIOM_FC_BYTES = 20,   /**< Stack-only triad Flight Card byte size (20B, 0 pad). */                     // | || [O.3.2] AX_FC20 ||
  OMNI_TRIAD_AXIOM_BATON_BIT = 4,   /**< Leaf 2 DAG baton bit (0x04 = OMNI_PRELUDE_BIT_TRIAD). */                    // | || [O.3.2] AX_BTN4 ||
  OMNI_TRIAD_AXIOM_UP_MASK = 3,     /**< Required upstream Floor 0 mask (0x03 = DIA | ATTRS). */                     // | || [O.3.2] AX_UPM3 ||
  OMNI_TRIAD_AXIOM_CUM_MASK = 7     /**< Cumulative Floor 0 baton mask through Leaf 2 (0x07). */                     // | || [O.3.2] AX_CUM7 ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief 16-bit void/poison sentinel (0xFFFF = paired 0xFF TRIT_NULL_SENTINEL). */                                 // | || [O.3.2] DOC_V16 ||
#define OMNI_TRIAD_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                         // | || [PIN] VOID16    ||
/** @brief 32-bit void/poison ABI revision tag sentinel (0xFFFFFFFF). */                                             // | || [O.3.2] DOC_V32 ||
#define OMNI_TRIAD_VOID_REV32 ((uint32_t)OMNI_U_CONST(0xFFFFFFFF))                                                   // | || [PIN] VOID32    ||
/** @brief Canonical stale ABI revision probe constant (Rev 4 != Rev 5) for fault tests. */                          // | || [O.3.2] DOC_RV4 ||
#define OMNI_TRIAD_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_RV4 ||
/** @brief Canonical out-of-band low verdict sentinel (-3 < -2) for verdict range probes. */                         // | || [O.3.2] DOC_VLO ||
#define OMNI_TRIAD_BAD_VERDICT_LO (-3)                                                                               // | || [PIN] BAD_VLO   ||
/** @brief Canonical out-of-band high verdict sentinel (+2 > +1) for verdict range probes. */                        // | || [O.3.2] DOC_VHI ||
#define OMNI_TRIAD_BAD_VERDICT_HI (2)                                                                                // | || [PIN] BAD_VHI   ||
/** @brief Disarmed-tripwire quad probe mask (0x07 = missing mandatory 0x08 TRIP bit -> HALT). */                    // | || [O.3.2] DOC_NT7 ||
#define OMNI_TRIAD_NO_TRIP_MASK7 ((uint16_t)OMNI_U_CONST(7))                                                         // | || [PIN] NO_TRIP7  ||
/** @brief Out-of-range 5-bit quad probe mask (0x1F > 0x0F with TRIP set -> ROLLBACK). */                            // | || [O.3.2] DOC_O31 ||
#define OMNI_TRIAD_OVER_QUAD31 ((uint16_t)OMNI_U_CONST(31))                                                          // | || [PIN] OVER_Q31  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Catch Corridor, Hint Latch & 4-Signal Quad POD Ontology | Z=0 FALLBACK ]------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps catch budget, normalizes hint latch & defines Twin-Rail 4-Signal Quad PODs.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors all 4 signals (CLEAR/CATCH/THROW/TRIP) so disarming TRIP halts while step-downs await.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps catch corridor; O.4.3 emits hints, Twin-Rail enums & 8B/20B PODs. | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Triad Override Latch) ]------------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_TRIAD_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TRIAD_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_TRIAD_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 0 Leaf 2 O.4.1 intake seam. */                              // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_TRIAD_HAS_GEN_CONFIG                                                        // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_TRIAD_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN0 ||
/** @brief Compile-time provenance: 1 when generated config header override applied. */                              // | || [O.4.1] DOC_IN0 ||
#define OMNI_TRIAD_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON0 ||
#elif defined(OMNI_TRIAD_MIN_CATCH)                                                                                  // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated config or -D MIN_CATCH override applied. */                     // | || [O.4.1] DOC_IN1 ||
#define OMNI_TRIAD_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_TRIAD_IDEAL_CATCH) || defined(OMNI_TRIAD_MAX_CATCH)                                               // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D IDEAL_CATCH or MAX_CATCH override applied. */                          // | || [O.4.1] DOC_IN2 ||
#define OMNI_TRIAD_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_TRIAD_USE_BRANCH_HINTS) || defined(OMNI_TRIAD_DEF_QUAD)                                           // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D branch-hint or DEF_QUAD override applied. */                           // | || [O.4.1] DOC_IN3 ||
#define OMNI_TRIAD_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 catch-budget fallback rungs apply. */                  // | || [O.4.1] DOC_IN0 ||
#define OMNI_TRIAD_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Catch-Budget Rungs (MIN / IDEAL / MAX) & O.3 Axiom Clamps ]---------------------------- | || [O.4.2] RUNGS   ||
#ifndef OMNI_TRIAD_MIN_CATCH                                                                                         // | || [O.4.2] IF_MIN  ||
/** @brief Quarantined minimum catch-budget fallback (default 1 step; clamped by O.3 ABS_MIN). */                    // | || [O.4.2] DOC_MIN ||
#define OMNI_TRIAD_MIN_CATCH OMNI_U_CONST(1)                                                                         // | || [PIN] MIN_CAT   ||
#endif /* OMNI_TRIAD_MIN_CATCH */                                                                                    // | || [O.4.2] END_MIN ||
#ifndef OMNI_TRIAD_IDEAL_CATCH                                                                                       // | || [O.4.2] IF_IDL  ||
/** @brief Quarantined ideal 4-state quad catch-budget fallback (default 4; overridable via -D). */                  // | || [O.4.2] DOC_IDL ||
#define OMNI_TRIAD_IDEAL_CATCH OMNI_U_CONST(4)                                                                       // | || [DFLT] IDEAL=4  ||
#endif /* OMNI_TRIAD_IDEAL_CATCH */                                                                                  // | || [O.4.2] END_IDL ||
#ifndef OMNI_TRIAD_MAX_CATCH                                                                                         // | || [O.4.2] IF_MAX  ||
/** @brief Quarantined upper catch-budget fallback (default 16; clamped by O.3 64-step wall). */                     // | || [O.4.2] DOC_MAX ||
#define OMNI_TRIAD_MAX_CATCH OMNI_U_CONST(16)                                                                        // | || [PIN] MAX_CAT   ||
#endif /* OMNI_TRIAD_MAX_CATCH */                                                                                    // | || [O.4.2] END_MAX ||
#ifndef OMNI_TRIAD_DEF_QUAD                                                                                          // | || [O.4.2] IF_DFQ  ||
/** @brief Quarantined active 4-Signal Quad mask fallback (default 0x0F; must keep 0x08 TRIP). */                    // | || [O.4.2] DOC_DFQ ||
#define OMNI_TRIAD_DEF_QUAD OMNI_TRIAD_QUAD_ALL                                                                      // | || [DFLT] DEF_QUAD ||
#endif /* OMNI_TRIAD_DEF_QUAD */                                                                                     // | || [O.4.2] END_DFQ ||
#if (OMNI_TRIAD_MIN_CATCH < OMNI_TRIAD_CATCH_ABS_MIN)                                                                // | || [O.4.2] CLM_AMN ||
#error "O.4 OMNI_TRIAD_MIN_CATCH breached O.3 ABS_MIN floor (1)"                                                     // | || [O.4.2] ERR_AMN ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if (OMNI_TRIAD_MIN_CATCH > OMNI_TRIAD_IDEAL_CATCH)                                                                  // | || [O.4.2] CLM_LO  ||
#error "O.4 ordering violated: MIN_CATCH must be <= IDEAL_CATCH"                                                     // | || [O.4.2] ERR_LO  ||
#endif                                                                                                               // | || [O.4.2] END_CLO ||
#if (OMNI_TRIAD_IDEAL_CATCH > OMNI_TRIAD_MAX_CATCH)                                                                  // | || [O.4.2] CLM_HI  ||
#error "O.4 ordering violated: IDEAL_CATCH must be <= MAX_CATCH"                                                     // | || [O.4.2] ERR_HI  ||
#endif                                                                                                               // | || [O.4.2] END_CHI ||
#if (OMNI_TRIAD_MAX_CATCH > OMNI_TRIAD_CATCH_ABS_MAX)                                                                // | || [O.4.2] CLM_AMX ||
#error "O.4 OMNI_TRIAD_MAX_CATCH breached O.3 ABS_MAX ceiling (64)"                                                  // | || [O.4.2] ERR_AMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if !(OMNI_TRIAD_DEF_QUAD & OMNI_TRIAD_LANE_TRIP) || (OMNI_TRIAD_DEF_QUAD > OMNI_TRIAD_QUAD_ALL)                     // | || [O.4.2] CLM_DFQ ||
#error "O.4 OMNI_TRIAD_DEF_QUAD must retain mandatory 0x08 TRIP bit inside 0x08..0x0F"                               // | || [O.4.2] ERR_DFQ ||
#endif                                                                                                               // | || [O.4.2] END_CDQ ||
// || | ---[ O.4.3: Branch-Hint Latch, Provenance, 4-Signal Quad Twin-Rail & 8B/20B POD Ontology ]--------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
#ifndef OMNI_TRIAD_USE_BRANCH_HINTS                                                                                  // | || [O.4.3] IF_HNT  ||
#if (OMNI_ATTRS_HAS_BUILTIN_EXPECT > 0)                                                                              // | || [O.4.3] HNT_EXP ||
/** @brief Branch-hint latch: 1 enables OMNI_LIKELY/UNLIKELY hints on runtime triad guards. */                       // | || [O.4.3] DOC_HN1 ||
#define OMNI_TRIAD_USE_BRANCH_HINTS 1                                                                                // | || [O.4.3] HNT_ON  ||
#else                                                                                                                // | || [O.4.3] HNT_EL  ||
/** @brief Branch-hint latch: 0 keeps plain predicates when compiler lacks __builtin_expect. */                      // | || [O.4.3] DOC_HN0 ||
#define OMNI_TRIAD_USE_BRANCH_HINTS 0                                                                                // | || [O.4.3] HNT_OFF ||
#endif                                                                                                               // | || [O.4.3] HNT_E2  ||
#endif /* OMNI_TRIAD_USE_BRANCH_HINTS */                                                                             // | || [O.4.3] END_HNT ||
#if (OMNI_TRIAD_USE_BRANCH_HINTS < 0) || (OMNI_TRIAD_USE_BRANCH_HINTS > 1)                                           // | || [O.4.3] CLM_HNT ||
#error "O.4 OMNI_TRIAD_USE_BRANCH_HINTS must be strictly 0 or 1"                                                     // | || [O.4.3] ERR_HNT ||
#endif                                                                                                               // | || [O.4.3] END_CHN ||
/** @brief 2-bit provenance bitmask: 0=fallback, 1=config/, 2=data/, 3=config/+data/. */                             // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_triad_source {                                                                                 // | || [O.4.3] SRC_ENM ||
  OMNI_TRIAD_SRC_FALLBACK = 0,    /**< Pure in-file survival fallback (bit 0=0, bit 1=0). */                         // | || [O.4.3] SRC_FLB ||
  OMNI_TRIAD_SRC_CONFIG = 1,      /**< Loaded from config/ or -D override (bit 0=1). */                              // | || [O.4.3] SRC_CFG ||
  OMNI_TRIAD_SRC_DATA = 2,        /**< Loaded from data/ or explicit caller card (bit 1=1). */                       // | || [O.4.3] SRC_DAT ||
  OMNI_TRIAD_SRC_CONFIG_DATA = 3  /**< Merged config/ + data/ provenance (SRC_CONFIG|SRC_DATA). */                   // | || [O.4.3] SRC_BTH ||
} omnicode_triad_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Signal Triad resolution and gates (+1/0/-1/-2). */                      // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_triad_status {                                                                                 // | || [O.4.3] ST_ENUM ||
  OMNI_TRIAD_PROCEED = 1,   /**< Nominal +1:PROCEED: full 0x0F quad, ideal catch & Rev 5 clear. */                   // | || [+1] PROCEED    ||
  OMNI_TRIAD_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback or valid survival step-down mode. */                     // | || [0] AWAIT       ||
  OMNI_TRIAD_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, bad catch bound, or mask > 0x0F. */                  // | || [-1] ROLLBACK   ||
  OMNI_TRIAD_HALT = -2      /**< Fail-closed NULL:HALT (-2): disarmed TRIP bit or 0/0xFFFF void. */                  // | || [NULL] HALT     ||
} omnicode_triad_status_t;                                                                                           // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- 4-Signal Quad rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                        // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_triad_cpi_signal {                                                                             // | || [O.4.3] CPI_ENM ||
  OMNI_TRIAD_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed ground and upstream baton 0x03 clear. */                    // | || [+1] CPI_CLEAR  ||
  OMNI_TRIAD_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected O.4.1 override or fallback. */                 // | || [0] CPI_CATCH   ||
  OMNI_TRIAD_CPI_THROW = -1, /**< -1:THROW: Kinetic frame-exit / boundary signal (neutral value). */                 // | || [-1] CPI_THROW  ||
  OMNI_TRIAD_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory fail-closed breaker or baton breach. */                  // | || [NULL] CPI_TRIP ||
} omnicode_triad_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Signal Triad policy card (4B align, 0 pad, #[repr(C)] ABI ready). */                    // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_triad_cfg {                                                                                  // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;  /**< Interface rev matching OMNI_TRIAD_INTERFACE_REV (bytes 0..3). */                       // | || [POD] VERSION   ||
  uint16_t catch_budget; /**< Bounded degraded-catch tolerance in [MIN..MAX_CATCH] (bytes 4..5). */                  // | || [POD] CATCH_BDG ||
  uint16_t quad_mask;    /**< Active 4-Signal Quad lanes in 0x08..0x0F (TRIP mandatory, b6..7). */                   // | || [POD] QUAD_MASK ||
} omnicode_triad_cfg_t;                                                                                            // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 2 4-Signal Quad, upstream 0x03 & baton. */                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_triad_flight_card {                                                                          // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev matching OMNI_TRIAD_INTERFACE_REV (bytes 0..3). */                      // | || [FC] INTF_REV   ||
  uint16_t catch_budget;  /**< Resolved catch budget in [MIN_CATCH..MAX_CATCH] (bytes 4..5). */                      // | || [FC] CATCH_BDG  ||
  uint16_t quad_mask;     /**< Active 4-Signal Quad lane mask in 0x08..0x0F (bytes 6..7). */                         // | || [FC] QUAD_MASK  ||
  uint8_t upstream_mask;  /**< Live upstream Leaf 0..1 readiness mask (0x03 = DIA|ATTRS, b8). */                     // | || [FC] UP_MASK    ||
  uint8_t cfg_injected;   /**< External O.4.1 config override latch (0=probed, 1=injected, b9). */                   // | || [FC] CFG_INJ    ||
  uint8_t source;         /**< Provenance omnicode_triad_source_t (0..3, byte 10). */                                // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Closing commit latch (1=pass_on/rest, 0=refused/locked, byte 11). */                  // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 static/quad caliber verdict in {-2,+1} (byte 12). */                      // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                        // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                       // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 verdict-edge & Floor 0/1 seam emergence (byte 15). */                     // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                        // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                           // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 0 baton (0x07 on commit_ok=1, else 0x00, b19). */                    // | || [FC] BATON_MSK  ||
} omnicode_triad_flight_card_t;                                                                                    // ==| || [FC] END_FC     ||
/** @brief Compiled default POD initializer built from O.3 rev, O.4 ideal catch & DEF_QUAD. */                       // | || [O.4.3] DOC_INI ||
#define OMNI_TRIAD_DEFAULT_CFG {OMNI_TRIAD_AXIOM_REV, OMNI_TRIAD_IDEAL_CATCH, OMNI_TRIAD_DEF_QUAD}                   // | || [O.4.3] DFLT_CF ||
/** @brief Pure un-overridden in-file fallback POD initializer (Rev 5, catch=4, quad=0x0F). */                       // | || [O.4.3] DOC_FLB ||
#define OMNI_TRIAD_FALLBACK_CFG {OMNI_TRIAD_AXIOM_REV, OMNI_U_CONST(4), OMNI_TRIAD_QUAD_ALL}                         // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Names all four honest outcomes -- clear (+1), soft catch (0), boundary throw (-1), and : || [O.5] HUMAN     ||
// ||   :   hard tripwire lock (-2) -- upfront so every higher header speaks one clear safety language with zero heap.  : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 0 Leaf 2 (OMNICODE_ENHANCEMENT  : || [O.5] ENGINE    ||
// ||   :   gate): 0x0F 4-Signal Quad lanes, mandatory 0x08 TRIP pin, catch corridor, hint latch & 8B/20B Twin-Rail POD.: || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 0 Leaf 2); yielding across OPENING --> BODY to 4-Signal Quad primitives.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 4-Signal Quad Macros & T4 Policy Cogs     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Quad Macros | [B.2] Guard & Resolve | [B.3] Meet & Eval | [B.4] WHY & Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 0 Leaf 2 4-Signal Quad primitives & stack-only T4 policy cogs.         | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   4-Signal Quad Macros: OMNI_CLEAR_IF/CATCH_OR/THROW_IF (B.1.1) & OMNI_TRIPWIRE/GATE (B.1.2).  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Guard & Resolver    : Verdict/policy validator (B.2.1) & atomic OMNI_RESTRICT resolver (B22).| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Meet & Quad Eval    : Monotone t4_meet, canonical eval_quad & protocol_status (B.3.1).       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract : Pure Y-Space boundary yielding cleanly to Block 4 live Triad bench.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Four-Signal Quad Primitives (CLEAR / CATCH / THROW / TRIP) | Z=0 QUAD SURFACE ]---------------+ || [B.1] QUAD_MAC  ||
// || | DOC: WHAT - Lowers all 5 4-Signal Quad macros from O.4 hint latches with zero heap, longjmp, or unwind tables.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives every higher floor +1 CLEAR, 0 CATCH, -1 neutral THROW exit & NULL TRIP fail-closed locks.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 emits CLEAR_IF/CATCH_OR/THROW_IF; B.1.2 emits TRIPWIRE/TRIPWIRE_GATE for B.2..B.3 & Floors 1+ | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Nominal Clearance (+1), Adaptive Catch (0) & Kinetic Boundary Throw (-1) ]------------------------- | || [B.1.1] CL_CA_T ||
#ifndef OMNI_CLEAR_IF                                                                                                // | || [B.1.1] CL_IF   ||
#if (OMNI_TRIAD_USE_BRANCH_HINTS > 0)                                                                                // | || [B.1.1] CL_HNT  ||
/** @brief Return clear_val early when cond holds (+1:CLEAR fast path with OMNI_LIKELY hint). */                     // | || [B.1.1] DOC_CL1 ||
#define OMNI_CLEAR_IF(c, v) do { if (OMNI_LIKELY(c)) { return (v); } } while (0)                                     // | || [QUAD] CLEAR_HN ||
#else                                                                                                                // | || [B.1.1] CL_ELS  ||
/** @brief Return clear_val early when cond holds (+1:CLEAR fast path without branch hints). */                      // | || [B.1.1] DOC_CL2 ||
#define OMNI_CLEAR_IF(c, v) do { if (c) { return (v); } } while (0)                                                  // | || [QUAD] CLEAR_PL ||
#endif                                                                                                               // | || [B.1.1] CL_E1   ||
#endif /* OMNI_CLEAR_IF */                                                                                           // | || [B.1.1] CL_END  ||
#ifndef OMNI_CATCH_OR                                                                                                // | || [B.1.1] CA_IF   ||
/** @brief Select ok when c holds else fallback fb (0:CATCH; pure ISO const-expr safe ternary). */                   // | || [B.1.1] DOC_CA  ||
#define OMNI_CATCH_OR(c, ok, fb) ((c) ? (ok) : (fb))                                                               // ==| || [QUAD] CATCH    ||
#endif /* OMNI_CATCH_OR */                                                                                           // | || [B.1.1] CA_END  ||
#ifndef OMNI_THROW_IF                                                                                                // | || [B.1.1] TH_IF   ||
#if (OMNI_TRIAD_USE_BRANCH_HINTS > 0)                                                                                // | || [B.1.1] TH_HNT  ||
/** @brief Exit frame early with v when c holds (-1 kinetic boundary throw; OMNI_UNLIKELY hint). */                  // | || [B.1.1] DOC_TH1 ||
#define OMNI_THROW_IF(c, v) do { if (OMNI_UNLIKELY(c)) { return (v); } } while (0)                                   // | || [QUAD] THROW_HN ||
#else                                                                                                                // | || [B.1.1] TH_ELS  ||
/** @brief Exit frame early with v when c holds (-1 kinetic boundary throw; plain predicate). */                     // | || [B.1.1] DOC_TH2 ||
#define OMNI_THROW_IF(c, v) do { if (c) { return (v); } } while (0)                                                  // | || [QUAD] THROW_PL ||
#endif                                                                                                               // | || [B.1.1] TH_E1   ||
#endif /* OMNI_THROW_IF */                                                                                           // | || [B.1.1] TH_END  ||
// || | ---[ B.1.2: Build-Time Structural Tripwire & Runtime Fail-Closed Tripwire Gate (NULL:TRIP) ]------------------- | || [B.1.2] TRIPWIR ||
#ifndef OMNI_TRIPWIRE                                                                                                // | || [B.1.2] TW_IF   ||
/** @brief Register build-time structural tripwire halting broken ABI states via static assert. */                   // | || [B.1.2] DOC_TW  ||
#define OMNI_TRIPWIRE(c, uid, msg) OMNI_STATIC_ASSERT((c), uid, msg)                                               // ==| || [QUAD] WIRE     ||
#endif /* OMNI_TRIPWIRE */                                                                                           // | || [B.1.2] TW_END  ||
#ifndef OMNI_TRIPWIRE_GATE                                                                                           // | || [B.1.2] WG_IF   ||
#if (OMNI_TRIAD_USE_BRANCH_HINTS > 0)                                                                                // | || [B.1.2] WG_HNT  ||
/** @brief Halt frame with v if runtime invariant c fails (NULL:TRIP lock; OMNI_UNLIKELY hint). */                   // | || [B.1.2] DOC_WG1 ||
#define OMNI_TRIPWIRE_GATE(c, v) do { if (OMNI_UNLIKELY(!(c))) { return (v); } } while (0)                         // ==| || [QUAD] GATE_HN  ||
#else                                                                                                                // | || [B.1.2] WG_ELS  ||
/** @brief Halt frame with v if runtime invariant c fails (NULL:TRIP lock; plain predicate). */                      // | || [B.1.2] DOC_WG2 ||
#define OMNI_TRIPWIRE_GATE(c, v) do { if (!(c)) { return (v); } } while (0)                                        // ==| || [QUAD] GATE_PL  ||
#endif                                                                                                               // | || [B.1.2] WG_E1   ||
#endif /* OMNI_TRIPWIRE_GATE */                                                                                      // | || [B.1.2] WG_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Verdict Guard, Policy Validator & Atomic Non-Mutating Resolver | Z=0 RESOLVE SURFACE ]------+ || [B.2] RESOLVE   ||
// || | DOC: WHAT - Validates [-2..+1] verdicts & 8B policy cards (B.2.1) and resolves stack sinks atomically (B.2.2).  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods B.1 macros directly: disarming 0x08 TRIP halts (-2) while faults never mutate caller RAM.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 enforces Rev 5 + catch corridor + mandatory TRIP; B.2.2 writes OMNI_RESTRICT sinks post-check.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Signed Quad-State Verdict Predicate & Policy Card Validator ]-------------------------------------- | || [B.2.1] VALID   ||
/** @brief Return true iff signed verdict lies in canonical [-2..+1] quad-state range. */                            // | || [B.2.1] DOC_VRD ||
OMNI_NODISCARD static inline bool omni_triad_is_valid_verdict(int verdict) OMNI_NOEXCEPT {                           // | || [B.2.1] FN_VRD  ||
  return (verdict >= (int)OMNI_TRIAD_AXIOM_TRIP_VAL)                                                                 // | || [B.2.1] VRD_LO  ||
      && (verdict <= (int)OMNI_TRIAD_AXIOM_CLEAR_VAL);                                                             // ==| || [B.2.1] VRD_HI  ||
}                                                                                                                    // | || [B.2.1] END_VRD ||
/** @brief Validate 8B triad cfg card: +1 PROCEED, -1 ROLLBACK (skew/bounds), -2 HALT (poison). */                   // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [B.2.1] RET_VAL ||
omni_triad_validate_cfg(const omnicode_triad_cfg_t *cfg) OMNI_NOEXCEPT {                                             // | || [B.2.1] FN_VAL  ||
  unsigned int qmask;                                                                                                // | || [B.2.1] VAR_QM  ||
  unsigned int trip_bit;                                                                                             // | || [B.2.1] VAR_TB  ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_TRIAD_ROLLBACK);                                                              // | || [B.2.1] NUL_THW ||
  qmask = (unsigned int)cfg->quad_mask;                                                                              // | || [B.2.1] GET_QM  ||
  trip_bit = (unsigned int)OMNI_TRIAD_LANE_TRIP;                                                                     // | || [B.2.1] GET_TB  ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_TRIAD_VOID_REV32)                                  // | || [B.2.1] HL_1    ||
      && (cfg->catch_budget != 0U) && (cfg->catch_budget != OMNI_TRIAD_VOID_U16)                                     // | || [B.2.1] HL_2    ||
      && (cfg->quad_mask != 0U) && (cfg->quad_mask != OMNI_TRIAD_VOID_U16)                                           // | || [B.2.1] HL_3    ||
      && ((qmask & trip_bit) != 0U);                                                                                 // | || [B.2.1] HL_4    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_TRIAD_HALT);                                                                      // | || [B.2.1] HLT_GT  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.1] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_TRIAD_INTERFACE_REV)                                                       // | || [B.2.1] REV_CHK ||
          || (cfg->catch_budget < (uint16_t)OMNI_TRIAD_MIN_CATCH)                                                    // | || [B.2.1] MIN_CHK ||
          || (cfg->catch_budget > (uint16_t)OMNI_TRIAD_MAX_CATCH)                                                    // | || [B.2.1] MAX_CHK ||
          || (qmask > (unsigned int)OMNI_TRIAD_QUAD_ALL),                                                            // | || [B.2.1] QM_CHK  ||
      OMNI_TRIAD_ROLLBACK);                                                                                          // | || [B.2.1] BAD_THW ||
  return OMNI_TRIAD_PROCEED;                                                                                       // ==| || [B.2.1] OK_RET  ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
// || | ---[ B.2.2: Validate-Before-Write Signal Triad Policy & Provenance Resolver ]---------------------------------- | || [B.2.2] RESOLVE ||
/**
 * @brief Resolve Leaf 2 4-Signal Quad policy card and provenance atomically into stack sinks.
 * @param[in] raw_cfg Optional caller policy card (OMNI_NULL selects Block 2 fallback rung).
 * @param[out] out_cfg Non-null, non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for fallback/config/data provenance.
 * @return PROCEED (+1) full 0x0F quad & ideal catch, AWAIT (0) fallback/step-down, -1, or -2.
 */                                                                                                                  // | || [B.2.2] DOC_RES ||
/** @brief Return true iff src is a legal 2-bit triad provenance tag in {0,1,2,3}. */                                // | || [B.2.2] DOC_SVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SVL  ||
omni_triad_source_is_valid(omnicode_triad_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.2] FN_SVL  ||
  return ((unsigned int)src <= (unsigned int)OMNI_TRIAD_SRC_CONFIG_DATA);                                          // ==| || [B.2.2] SVL_RET ||
}                                                                                                                    // | || [B.2.2] END_SVL ||
/** @brief Return true iff src is pure in-file fallback (SRC_FALLBACK == 0). */                                      // | || [B.2.2] DOC_SFB ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SFB  ||
omni_triad_source_is_fallback(omnicode_triad_source_t src) OMNI_NOEXCEPT {                                           // | || [B.2.2] FN_SFB  ||
  return (src == OMNI_TRIAD_SRC_FALLBACK);                                                                         // ==| || [B.2.2] SFB_RET ||
}                                                                                                                    // | || [B.2.2] END_SFB ||
/** @brief Return true iff src carries config/ provenance (bit 0: SRC_CONFIG or SRC_CONFIG_DATA). */                 // | || [B.2.2] DOC_SCG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SCG  ||
omni_triad_source_has_config(omnicode_triad_source_t src) OMNI_NOEXCEPT {                                            // | || [B.2.2] FN_SCG  ||
  return omni_triad_source_is_valid(src)                                                                             // | || [B.2.2] SCG_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_TRIAD_SRC_CONFIG)) != 0U);                                    // ==| || [B.2.2] SCG_RET ||
}                                                                                                                    // | || [B.2.2] END_SCG ||
/** @brief Return true iff src carries data/ provenance (bit 1: SRC_DATA or SRC_CONFIG_DATA). */                     // | || [B.2.2] DOC_SDT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RT_SDT  ||
omni_triad_source_has_data(omnicode_triad_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.2] FN_SDT  ||
  return omni_triad_source_is_valid(src)                                                                             // | || [B.2.2] SDT_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_TRIAD_SRC_DATA)) != 0U);                                      // ==| || [B.2.2] SDT_RET ||
}                                                                                                                    // | || [B.2.2] END_SDT ||
/** @brief Return active compiled default Leaf 2 policy card reflecting O.4.1/O.4.2 valves. */                       // | || [B.2.2] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_triad_cfg_t omni_triad_default_cfg(void) OMNI_NOEXCEPT {                       // | || [B.2.2] FN_DCF  ||
  const omnicode_triad_cfg_t cfg = OMNI_TRIAD_DEFAULT_CFG;                                                           // | || [B.2.2] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.2] DCF_RET ||
}                                                                                                                    // | || [B.2.2] END_DCF ||
/** @brief Return pure un-overridden in-file fallback Leaf 2 policy card (catch=4, quad=0x0F). */                    // | || [B.2.2] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_triad_cfg_t omni_triad_fallback_cfg(void) OMNI_NOEXCEPT {                      // | || [B.2.2] FN_FCF  ||
  const omnicode_triad_cfg_t cfg = OMNI_TRIAD_FALLBACK_CFG;                                                          // | || [B.2.2] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.2] FCF_RET ||
}                                                                                                                    // | || [B.2.2] END_FCF ||
/** @brief Resolve Leaf 2 policy card and explicit 2-bit provenance atomically into stack sinks. */                  // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_triad_status omni_triad_resolve_cfg_from(                                 // | || [B.2.2] FN_RF1  ||
    const omnicode_triad_cfg_t *raw_cfg,                                                                             // | || [B.2.2] PF_RAW  ||
    omnicode_triad_source_t caller_src,                                                                              // | || [B.2.2] PF_CSRC ||
    omnicode_triad_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] PF_OUT  ||
    omnicode_triad_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] PF_SRC  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FNF_BDY ||
  const omnicode_triad_cfg_t def_cfg = OMNI_TRIAD_DEFAULT_CFG;                                                       // | || [B.2.2] DEF_CFG ||
  const bool injected = (OMNI_TRIAD_CFG_INJECTED > 0);                                                               // | || [B.2.2] INJ_FLG ||
  const unsigned int full_q = (unsigned int)OMNI_TRIAD_QUAD_ALL;                                                     // | || [B.2.2] FULL_Q  ||
  enum omnicode_triad_status v_st;                                                                                   // | || [B.2.2] VAR_VST ||
  omnicode_triad_source_t eff_src;                                                                                   // | || [B.2.2] EFF_SRC ||
  unsigned int req_q;                                                                                                // | || [B.2.2] VAR_RQ  ||
  bool ideal_ok;                                                                                                     // | || [B.2.2] VAR_IDL ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.2.2] SNK_W1  ||
      (raw_cfg == OMNI_NULL) || (omni_triad_validate_cfg(raw_cfg) != OMNI_TRIAD_HALT),                               // | || [B.2.2] SNK_W2  ||
      OMNI_TRIAD_HALT);                                                                                              // | || [B.2.2] SNK_W3  ||
  OMNI_THROW_IF((out_cfg == OMNI_NULL) || !omni_triad_source_is_valid(caller_src),                                   // | || [B.2.2] SINK_R1 ||
      OMNI_TRIAD_ROLLBACK);                                                                                          // | || [B.2.2] SINK_RB ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.2] FLB_IF  ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.2] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] FLB_SR1 ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_TRIAD_SRC_CONFIG, OMNI_TRIAD_SRC_FALLBACK);                            // | || [B.2.2] FLB_SR2 ||
    }                                                                                                                // | || [B.2.2] FLB_SR3 ||
    return OMNI_TRIAD_AWAIT;                                                                                       // ==| || [B.2.2] FLB_AWT ||
  }                                                                                                                  // | || [B.2.2] FLB_EN  ||
  v_st = omni_triad_validate_cfg(raw_cfg);                                                                           // | || [B.2.2] RUN_VAL ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_TRIAD_HALT, OMNI_TRIAD_HALT);                                                      // | || [B.2.2] VAL_HLT ||
  OMNI_THROW_IF(v_st != OMNI_TRIAD_PROCEED, v_st);                                                                   // | || [B.2.2] VAL_THW ||
  req_q = (unsigned int)raw_cfg->quad_mask;                                                                          // | || [B.2.2] GET_RQ  ||
  OMNI_THROW_IF(req_q > full_q, OMNI_TRIAD_ROLLBACK);                                                                // | || [B.2.2] OVR_Q   ||
  eff_src = omni_triad_source_is_fallback(caller_src) ? OMNI_TRIAD_SRC_DATA : caller_src;                            // | || [B.2.2] NRM_SRC ||
  *out_cfg = *raw_cfg;                                                                                               // | || [B.2.2] WRT_CFG ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.2] SRC_IF  ||
    *out_src = eff_src;                                                                                              // | || [B.2.2] SRC_DAT ||
  }                                                                                                                  // | || [B.2.2] SRC_EN  ||
  if (omni_triad_source_has_config(eff_src)) {                                                                       // | || [B.2.2] CFG_IF  ||
    return OMNI_TRIAD_AWAIT;                                                                                         // | || [B.2.2] CFG_AWT ||
  }                                                                                                                  // | || [B.2.2] CFG_EN  ||
  ideal_ok = (raw_cfg->catch_budget >= (uint16_t)OMNI_TRIAD_IDEAL_CATCH);                                            // | || [B.2.2] CHK_IDL ||
  OMNI_CLEAR_IF(ideal_ok && (req_q == full_q), OMNI_TRIAD_PROCEED);                                                  // | || [B.2.2] CLR_OUT ||
  return OMNI_TRIAD_AWAIT;                                                                                         // ==| || [B.2.2] T4_AWT  ||
}                                                                                                                    // | || [B.2.2] END_RF  ||
/** @brief Resolve Leaf 2 policy card assuming SRC_DATA provenance for explicit raw_cfg. */                          // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_triad_status omni_triad_resolve_cfg(                                      // | || [B.2.2] FN_RES1 ||
    const omnicode_triad_cfg_t *raw_cfg,                                                                             // | || [B.2.2] P_RAW   ||
    omnicode_triad_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] P_OUT   ||
    omnicode_triad_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_BODY ||
  return omni_triad_resolve_cfg_from(raw_cfg, OMNI_TRIAD_SRC_DATA, out_cfg, out_src);                              // ==| || [B.2.2] RES_DLG ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Monotone T4 Meet, 4-Signal Quad Evaluator & Protocol Selector | Z=0 DISPATCH SURFACE ]--------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Exposes monotone t4_meet, canonical 4-Signal Quad eval_quad & pure stack-only protocol_status.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict fail-closed order (TRIP -> THROW -> CLEAR -> CATCH) with zero heap or side effects. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.1 macros & B.2 resolver into pure header-only inline helpers for Block 4..Floor 7. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet Semilattice, Canonical 4-Signal Quad Gate & Pure Protocol Selector ]----------------------- | || [B.3.1] SELECT  ||
/** @brief Combine two T4 triad states via meet-semilattice (-2 < -1 < 0 < +1). */                                   // | || [B.3.1] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [B.3.1] RET_MET ||
omni_triad_t4_meet(enum omnicode_triad_status a, enum omnicode_triad_status b) OMNI_NOEXCEPT {                       // | || [B.3.1] FN_MET  ||
  if (((int)a <= (int)OMNI_TRIAD_HALT) || ((int)b <= (int)OMNI_TRIAD_HALT)) {                                        // | || [B.3.1] MT_HLT  ||
    return OMNI_TRIAD_HALT;                                                                                          // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_TRIAD_ROLLBACK) || ((int)b == (int)OMNI_TRIAD_ROLLBACK)) {                                // | || [B.3.1] MT_RBK  ||
    return OMNI_TRIAD_ROLLBACK;                                                                                      // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_TRIAD_AWAIT) || ((int)b == (int)OMNI_TRIAD_AWAIT)) {                                      // | || [B.3.1] MT_AWT  ||
    return OMNI_TRIAD_AWAIT;                                                                                         // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_TRIAD_PROCEED;                                                                                       // ==| || [B.3.1] MET_MIN ||
}                                                                                                                    // | || [B.3.1] END_MET ||
/** @brief Run strict 4-Signal Quad order: TRIP (-2) -> THROW (-1) -> CLEAR (+1) -> CATCH (0). */                    // | || [B.3.1] DOC_EVL ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [B.3.1] RET_EVL ||
omni_triad_eval_quad(bool invariant_ok, bool bound_ok, bool clear_ready) OMNI_NOEXCEPT {                             // | || [B.3.1] FN_EVL  ||
  OMNI_TRIPWIRE_GATE(invariant_ok, OMNI_TRIAD_HALT);                                                                 // | || [B.3.1] EVL_TRP ||
  OMNI_THROW_IF(!bound_ok, OMNI_TRIAD_ROLLBACK);                                                                     // | || [B.3.1] EVL_THW ||
  OMNI_CLEAR_IF(clear_ready, OMNI_TRIAD_PROCEED);                                                                    // | || [B.3.1] EVL_CLR ||
  return OMNI_CATCH_OR(clear_ready, OMNI_TRIAD_PROCEED, OMNI_TRIAD_AWAIT);                                         // ==| || [B.3.1] EVL_CAT ||
}                                                                                                                    // | || [B.3.1] END_EVL ||
/** @brief Evaluate pure quad-state T4 triad status (+1/0/-1/-2) over optional policy cfg card. */                   // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [B.3.1] RET_PRO ||
omni_triad_protocol_status(const omnicode_triad_cfg_t *cfg) OMNI_NOEXCEPT {                                          // | || [B.3.1] FN_PRO  ||
  omnicode_triad_cfg_t resolved;                                                                                     // | || [B.3.1] CFG_LOC ||
  omnicode_triad_source_t src;                                                                                       // | || [B.3.1] SRC_LOC ||
  return omni_triad_resolve_cfg(cfg, &resolved, &src);                                                             // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Turns all four exits (clear, soft catch, boundary throw, hard lock) into fast,         : || [B.4] HUMAN     ||
// ||   :   stackless macros and proves policy cards safely before ever touching caller memory.                         : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space lowering all 5 Leaf 2 macros from O.4 hint latches, then   : || [B.4] ENGINE    ||
// ||   :   dogfooding them across atomic OMNI_RESTRICT policy resolution, monotone t4_meet & canonical eval_quad.      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Triad 4x4 State Bench     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Triad 4x4 State Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 T4 bench (domain=prelude | subsystems=3).  | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 9 OMNI_STATIC_ASSERT pins & sec1_always_pass (+1/0/-1/NULL intake gate).  | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : Fault-inversion (-1 rollback vs -2 halt), atomic sinks & self_audit().    | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    Live Relations: OMNI_TRIPWIRE & triad_gate check 4-Signal Quad + provenance (+1/0/-1/-2). | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : Verdict [-3..+2] & quad/catch edges, Floor 0/1 seams & DAR_MAP table.     | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : CPI-<->-SI transducers, macro_clarity(), audit_verdict() & Proof Sheet.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).      | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI, 4-Signal Quad & Twin-Rail Pins) | Z=0 ALWAYS_PASS ]------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 zero-cost OMNI_STATIC_ASSERT calipers + sec1_always_pass() over O.3..O.4 walls & quad bits. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken Rev 5, CATCH polarity, 0x08 TRIP lock, or Leaf 0..1 baton fracture halts at compile/t0.  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 lowers across C99..C23 & C++11..23; A.1.2 dogfoods B.1 CLEAR/CATCH/THROW/TRIPWIRE_GATE live.  | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 static pins + Leaf 0..1 batons + 0x08 TRIP clean) | 0=AWAIT (O.4.1 injected hold)    | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (catch/quad ordering skew) | NULL=HALT (Leaf 0..1 unready, Rev 5, CATCH or TRIP break) | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time Rev 5, 4-Signal Quad, Corridor, Baton, POD & Twin-Rail Lattice Calipers ]-------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] REV_OPN ||
    (OMNI_TRIAD_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_PRELUDE_TRIAD_REV == OMNI_U_CONST(5)),                    // | || [A.1.1] REV_A   ||
    prelude_triad_rev_pin, "Floor 0 Leaf 2 triad must preserve Rev 5 ABI parity"                                     // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CAT_OPN ||
    (OMNI_CATCH_OR(1, 7, 9) == 7) && (OMNI_CATCH_OR(0, 7, 9) == 9),                                                  // | || [A.1.1] CAT_A   ||
    prelude_triad_catch_pin, "OMNI_CATCH_OR must evaluate true->ok and false->fb as ISO const-expr"                  // | || [A.1.1] CAT_MSG ||
);                                                                                                                 // ==| || [A.1.1] CAT_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] QLN_OPN ||
    (OMNI_TRIAD_LANE_CLEAR == OMNI_U_CONST(1)) && (OMNI_TRIAD_LANE_CATCH == OMNI_U_CONST(2))                         // | || [A.1.1] QLN_A   ||
        && (OMNI_TRIAD_LANE_THROW == OMNI_U_CONST(4)) && (OMNI_TRIAD_LANE_TRIP == OMNI_U_CONST(8))                   // | || [A.1.1] QLN_B   ||
        && (OMNI_TRIAD_QUAD_ALL == OMNI_U_CONST(15)),                                                                // | || [A.1.1] QLN_C   ||
    prelude_triad_quad_lanes_pin, "4-Signal Quad lanes 0x01..0x08 and 0x0F mask must stay pinned"                    // | || [A.1.1] QLN_MSG ||
);                                                                                                                 // ==| || [A.1.1] QLN_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] DFQ_OPN ||
    ((OMNI_TRIAD_DEF_QUAD & OMNI_TRIAD_LANE_TRIP) != OMNI_U_CONST(0))                                                // | || [A.1.1] DFQ_A   ||
        && (OMNI_TRIAD_DEF_QUAD <= OMNI_TRIAD_QUAD_ALL),                                                             // | || [A.1.1] DFQ_B   ||
    prelude_triad_def_quad_pin, "OMNI_TRIAD_DEF_QUAD must retain mandatory 0x08 TRIP inside 0x0F"                    // | || [A.1.1] DFQ_MSG ||
);                                                                                                                 // ==| || [A.1.1] DFQ_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] COR_OPN ||
    (OMNI_TRIAD_CATCH_ABS_MIN <= OMNI_TRIAD_MIN_CATCH)                                                               // | || [A.1.1] COR_A   ||
        && (OMNI_TRIAD_MIN_CATCH <= OMNI_TRIAD_IDEAL_CATCH)                                                          // | || [A.1.1] COR_B   ||
        && (OMNI_TRIAD_IDEAL_CATCH <= OMNI_TRIAD_MAX_CATCH)                                                          // | || [A.1.1] COR_C   ||
        && (OMNI_TRIAD_MAX_CATCH <= OMNI_TRIAD_CATCH_ABS_MAX),                                                       // | || [A.1.1] COR_D   ||
    prelude_triad_corridor_pin, "Catch corridor ABS_MIN <= MIN <= IDEAL <= MAX <= ABS_MAX must hold"                 // | || [A.1.1] COR_MSG ||
);                                                                                                                 // ==| || [A.1.1] COR_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] BTN_OPN ||
    (OMNI_TRIAD_BATON_BIT == OMNI_U_CONST(4)) && (OMNI_TRIAD_UPSTREAM_MASK == OMNI_U_CONST(3))                       // | || [A.1.1] BTN_A   ||
        && (OMNI_TRIAD_CUMULATIVE_MASK == OMNI_U_CONST(7)),                                                          // | || [A.1.1] BTN_B   ||
    prelude_triad_baton_pin, "Leaf 2 baton 0x04 over upstream 0x03 must sum to cumulative 0x07"                      // | || [A.1.1] BTN_MSG ||
);                                                                                                                 // ==| || [A.1.1] BTN_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] POD_OPN ||
    (sizeof(omnicode_triad_cfg_t) == OMNI_TRIAD_CFG_BYTES)                                                           // | || [A.1.1] POD_A   ||
        && (sizeof(omnicode_triad_flight_card_t) == OMNI_TRIAD_FLIGHT_CARD_BYTES),                                   // | || [A.1.1] POD_B   ||
    triad_pod_sizes_pin, "Triad cfg (8B) and Flight Card (20B) POD layouts must carry zero pad"                      // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_TRIAD_HALT == -2) && (OMNI_TRIAD_ROLLBACK == -1)                                                           // | || [A.1.1] SI_NEG  ||
        && (OMNI_TRIAD_AWAIT == 0) && (OMNI_TRIAD_PROCEED == 1),                                                     // | || [A.1.1] SI_POS  ||
    prelude_triad_si_lattice_pin, "-SI T4 lattice order (-2 < -1 < 0 < +1) must stay pinned"                         // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_TRIAD_CPI_TRIP == -2) && (OMNI_TRIAD_CPI_THROW == -1)                                                      // | || [A.1.1] CPI_NEG ||
        && (OMNI_TRIAD_CPI_CATCH == 0) && (OMNI_TRIAD_CPI_CLEAR == 1),                                               // | || [A.1.1] CPI_POS ||
    prelude_triad_cpi_lattice_pin, "CPI- quad lattice order (-2 < -1 < 0 < +1) must stay pinned"                     // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
// || | ---[ A.1.2: Section 1 Always-Pass Intake & Upstream Leaf 0..1 Baton Evaluator ]-------------------------------- | || [A.1.2] SEC1_EV ||
/** @brief Check Section 1 Leaf 2 health, Leaf 0..1 batons & 0x08 TRIP lock. @return T4 status. */                   // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [A.1.2] RET_S1  ||
omni_triad_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                             // | || [A.1.2] FN_S1   ||
  const uint32_t rev = (uint32_t)OMNI_PRELUDE_TRIAD_REV;                                                             // | || [A.1.2] S1_REV  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [A.1.2] S1_DIA  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [A.1.2] S1_ATR  ||
  const uint16_t min_c = (uint16_t)OMNI_TRIAD_MIN_CATCH;                                                             // | || [A.1.2] S1_MIN  ||
  const uint16_t idl_c = (uint16_t)OMNI_TRIAD_IDEAL_CATCH;                                                           // | || [A.1.2] S1_IDL  ||
  const uint16_t max_c = (uint16_t)OMNI_TRIAD_MAX_CATCH;                                                             // | || [A.1.2] S1_MAX  ||
  const unsigned int def_q = (unsigned int)OMNI_TRIAD_DEF_QUAD;                                                      // | || [A.1.2] S1_DFQ  ||
  const unsigned int trip_b = (unsigned int)OMNI_TRIAD_LANE_TRIP;                                                    // | || [A.1.2] S1_TRP  ||
  const bool injected = (OMNI_TRIAD_CFG_INJECTED > 0);                                                               // | || [A.1.2] S1_INJ  ||
  const bool catch_ok = (OMNI_CATCH_OR(true, 11, 22) == 11)                                                          // | || [A.1.2] S1_CAT1 ||
      && (OMNI_CATCH_OR(false, 11, 22) == 22);                                                                       // | || [A.1.2] S1_CAT2 ||
  const bool base_ok = (dia_seal != 0U) && (atr_seal != 0U)                                                          // | || [A.1.2] S1_BS1  ||
      && (rev == (uint32_t)OMNI_TRIAD_AXIOM_REV)                                                                     // | || [A.1.2] S1_BS3  ||
      && ((def_q & trip_b) != 0U) && catch_ok;                                                                       // | || [A.1.2] S1_BS4  ||
  OMNI_TRIPWIRE_GATE(base_ok, OMNI_TRIAD_HALT);                                                                      // | || [A.1.2] S1_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.1.2] S1_ROPN ||
      (min_c > idl_c) || (idl_c > max_c) || (def_q > (unsigned int)OMNI_TRIAD_QUAD_ALL),                             // | || [A.1.2] S1_RCHK ||
      OMNI_TRIAD_ROLLBACK);                                                                                          // | || [A.1.2] S1_RBK  ||
  OMNI_CLEAR_IF(!injected || allow_injected_proceed, OMNI_TRIAD_PROCEED);                                            // | || [A.1.2] S1_CLR  ||
  return OMNI_TRIAD_AWAIT;                                                                                         // ==| || [A.1.2] S1_AWT  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, Atomic Sinks & Quad Probes) | Z=0 NEVER_FAIL ]-----+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void/disarmed-TRIP/poison (-2) & null/rev/catch/5-bit (-1) cards + checks sink non-mutation.| || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Block 3 separates unrecoverable HALT from recoverable ROLLBACK without mutating caller RAM.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only sec2_never_fail(), self_audit() & legacy gate_probe/prelude_triad_self_audit. | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (HALT traps==-2, ROLLBACK traps==-1, 4 lanes & sinks clean) | 0=AWAIT (OMNI_NULL -> 0)  | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (fault class skew) | NULL=HALT (poison/no-TRIP trap passed >=0 or mutated stack sink)  | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault Inversion, Atomic Sink Non-Mutation, Quad Lanes & Self-Audit Bridge ]------------- | || [A.2.1] AUDIT   ||
/** @brief Probe -2 HALT vs -1 ROLLBACK inversion, 4-lane eval & sink guard. @return T4 status. */                   // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [A.2.1] RET_S2  ||
omni_triad_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2   ||
  const omnicode_triad_cfg_t seed = OMNI_TRIAD_DEFAULT_CFG;                                                          // | || [A.2.1] SEED    ||
  const uint16_t max_c = (uint16_t)OMNI_TRIAD_MAX_CATCH;                                                             // | || [A.2.1] MAX_C   ||
  const uint16_t abs_max = (uint16_t)OMNI_TRIAD_AXIOM_CATCH_ABS;                                                     // | || [A.2.1] ABS_MX  ||
  const uint16_t one16 = (uint16_t)OMNI_U_CONST(1);                                                                  // | || [A.2.1] ONE16   ||
  omnicode_triad_cfg_t guard_cfg = seed;                                                                             // | || [A.2.1] GRD_CF  ||
  omnicode_triad_cfg_t tmp_cfg = seed;                                                                               // | || [A.2.1] TMP_CF  ||
  omnicode_triad_source_t guard_src = OMNI_TRIAD_SRC_DATA;                                                           // | || [A.2.1] GRD_SR  ||
  omnicode_triad_cfg_t zero_void;                                                                                    // | || [A.2.1] ZV_DCL  ||
  omnicode_triad_cfg_t no_trip_cfg;                                                                                  // | || [A.2.1] NT_DCL  ||
  omnicode_triad_cfg_t poison_cfg;                                                                                   // | || [A.2.1] PS_DCL  ||
  omnicode_triad_cfg_t stale_cfg;                                                                                    // | || [A.2.1] ST_DCL  ||
  omnicode_triad_cfg_t over_catch;                                                                                   // | || [A.2.1] OC_DCL  ||
  omnicode_triad_cfg_t over_quad;                                                                                    // | || [A.2.1] OQ_DCL  ||
  enum omnicode_triad_status h1;                                                                                     // | || [A.2.1] H1_VAR  ||
  enum omnicode_triad_status h2;                                                                                     // | || [A.2.1] H2_VAR  ||
  enum omnicode_triad_status h3;                                                                                     // | || [A.2.1] H3_VAR  ||
  enum omnicode_triad_status h4;                                                                                     // | || [A.2.1] H4_VAR  ||
  bool rbk_ok;                                                                                                       // | || [A.2.1] RBK_OK  ||
  bool opt_ok;                                                                                                       // | || [A.2.1] OPT_OK  ||
  bool quad_ok;                                                                                                      // | || [A.2.1] QUD_OK  ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  zero_void.version_tag = 0U;                                                                                        // | || [A.2.1] ZV_V    ||
  zero_void.catch_budget = 0U;                                                                                       // | || [A.2.1] ZV_C    ||
  zero_void.quad_mask = 0U;                                                                                          // | || [A.2.1] ZV_Q    ||
  no_trip_cfg.version_tag = (uint32_t)OMNI_TRIAD_AXIOM_REV;                                                          // | || [A.2.1] NT_V    ||
  no_trip_cfg.catch_budget = seed.catch_budget;                                                                      // | || [A.2.1] NT_C    ||
  no_trip_cfg.quad_mask = OMNI_TRIAD_NO_TRIP_MASK7;                                                                  // | || [A.2.1] NT_Q    ||
  poison_cfg.version_tag = (uint32_t)OMNI_TRIAD_AXIOM_REV;                                                           // | || [A.2.1] PS_V    ||
  poison_cfg.catch_budget = OMNI_TRIAD_VOID_U16;                                                                     // | || [A.2.1] PS_C    ||
  poison_cfg.quad_mask = seed.quad_mask;                                                                             // | || [A.2.1] PS_Q    ||
  stale_cfg.version_tag = OMNI_TRIAD_STALE_REV4;                                                                     // | || [A.2.1] ST_V    ||
  stale_cfg.catch_budget = seed.catch_budget;                                                                        // | || [A.2.1] ST_C    ||
  stale_cfg.quad_mask = seed.quad_mask;                                                                              // | || [A.2.1] ST_Q    ||
  over_catch.version_tag = (uint32_t)OMNI_TRIAD_AXIOM_REV;                                                           // | || [A.2.1] OC_V    ||
  over_catch.catch_budget = (max_c < abs_max) ? abs_max : (uint16_t)(abs_max + one16);                               // | || [A.2.1] OC_C    ||
  over_catch.quad_mask = seed.quad_mask;                                                                             // | || [A.2.1] OC_Q    ||
  over_quad.version_tag = (uint32_t)OMNI_TRIAD_AXIOM_REV;                                                            // | || [A.2.1] OQ_V    ||
  over_quad.catch_budget = seed.catch_budget;                                                                        // | || [A.2.1] OQ_C    ||
  over_quad.quad_mask = OMNI_TRIAD_OVER_QUAD31;                                                                      // | || [A.2.1] OQ_Q    ||
  h1 = omni_triad_validate_cfg(&zero_void);                                                                          // | || [A.2.1] RUN_H1  ||
  h2 = omni_triad_resolve_cfg(&no_trip_cfg, &guard_cfg, &guard_src);                                                 // | || [A.2.1] RUN_H2  ||
  h3 = omni_triad_protocol_status(&poison_cfg);                                                                      // | || [A.2.1] RUN_H3  ||
  h4 = omni_triad_resolve_cfg(&no_trip_cfg, OMNI_NULL, &guard_src);                                                  // | || [A.2.1] RUN_H4  ||
  rbk_ok = (omni_triad_validate_cfg(OMNI_NULL) == OMNI_TRIAD_ROLLBACK)                                               // | || [A.2.1] RBK_1   ||
      && (omni_triad_resolve_cfg(OMNI_NULL, OMNI_NULL, &guard_src) == OMNI_TRIAD_ROLLBACK)                           // | || [A.2.1] RBK_2   ||
      && (omni_triad_resolve_cfg(&stale_cfg, &guard_cfg, &guard_src) == OMNI_TRIAD_ROLLBACK)                         // | || [A.2.1] RBK_3   ||
      && (omni_triad_resolve_cfg(&over_catch, &guard_cfg, &guard_src) == OMNI_TRIAD_ROLLBACK)                        // | || [A.2.1] RBK_4   ||
      && (omni_triad_resolve_cfg(&over_quad, &guard_cfg, &guard_src) == OMNI_TRIAD_ROLLBACK);                        // | || [A.2.1] RBK_5   ||
  opt_ok = (omni_triad_protocol_status(OMNI_NULL) == OMNI_TRIAD_AWAIT)                                               // | || [A.2.1] OPT_1   ||
      && (omni_triad_resolve_cfg(OMNI_NULL, &tmp_cfg, OMNI_NULL) == OMNI_TRIAD_AWAIT)                                // | || [A.2.1] OPT_2   ||
      && (tmp_cfg.catch_budget == seed.catch_budget) && (tmp_cfg.quad_mask == seed.quad_mask);                       // | || [A.2.1] OPT_3   ||
  quad_ok = (omni_triad_eval_quad(true, true, true) == OMNI_TRIAD_PROCEED)                                           // | || [A.2.1] QUD_1   ||
      && (omni_triad_eval_quad(true, true, false) == OMNI_TRIAD_AWAIT)                                               // | || [A.2.1] QUD_2   ||
      && (omni_triad_eval_quad(true, false, true) == OMNI_TRIAD_ROLLBACK)                                            // | || [A.2.1] QUD_3   ||
      && (omni_triad_eval_quad(false, true, true) == OMNI_TRIAD_HALT);                                               // | || [A.2.1] QUD_4   ||
  sink_ok = (guard_cfg.version_tag == seed.version_tag)                                                              // | || [A.2.1] SNK_1   ||
      && (guard_cfg.catch_budget == seed.catch_budget)                                                               // | || [A.2.1] SNK_2   ||
      && (guard_cfg.quad_mask == seed.quad_mask) && (guard_src == OMNI_TRIAD_SRC_DATA);                              // | || [A.2.1] SNK_3   ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.1] HLT_OPN ||
      sink_ok && (h1 < OMNI_TRIAD_AWAIT) && (h2 < OMNI_TRIAD_AWAIT)                                                  // | || [A.2.1] HLT_C1  ||
          && (h3 < OMNI_TRIAD_AWAIT) && (h4 < OMNI_TRIAD_AWAIT),                                                     // | || [A.2.1] HLT_C2  ||
      OMNI_TRIAD_HALT);                                                                                              // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.1] RBK_OPN ||
      (h1 != OMNI_TRIAD_HALT) || (h2 != OMNI_TRIAD_HALT) || (h3 != OMNI_TRIAD_HALT)                                  // | || [A.2.1] RBK_C1  ||
          || (h4 != OMNI_TRIAD_HALT) || !rbk_ok || !opt_ok || !quad_ok,                                              // | || [A.2.1] RBK_C2  ||
      OMNI_TRIAD_ROLLBACK);                                                                                          // | || [A.2.1] S2_RBK  ||
  return OMNI_TRIAD_PROCEED;                                                                                       // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 triad self-audit combining Section 1 & Section 2 via T4 meet. */                        // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [A.2.1] RET_SA  ||
omni_triad_self_audit(void) OMNI_NOEXCEPT {                                                                          // | || [A.2.1] FN_SA   ||
  return omni_triad_t4_meet(omni_triad_sec1_always_pass(true), omni_triad_sec2_never_fail());                      // ==| || [A.2.1] SA_MEET ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/** @brief Legacy int quad-state probe delegating to omni_triad_eval_quad (+1/0/-1/-2). */                           // | || [A.2.1] DOC_GP  ||
OMNI_NODISCARD static inline int omni_prelude_triad_gate_probe(                                                      // | || [A.2.1] FN_GP   ||
    bool healthy,                                                                                                    // | || [A.2.1] GP_HLT  ||
    bool valid,                                                                                                      // | || [A.2.1] GP_VAL  ||
    bool nominal) OMNI_NOEXCEPT {                                                                                    // | || [A.2.1] GP_NOM  ||
  return (int)omni_triad_eval_quad(healthy, valid, nominal);                                                       // ==| || [A.2.1] GP_RET  ||
}                                                                                                                    // | || [A.2.1] END_GP  ||
/** @brief Legacy bool self-audit bridge for Floor 0 width.h, bytes.h & prelude.h consumers. */                      // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [A.2.1] RET_LEG ||
omni_prelude_triad_self_audit(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_LEG  ||
  return omni_prelude_attrs_self_audit() && (omni_triad_self_audit() == OMNI_TRIAD_PROCEED);                       // ==| || [A.2.1] LEG_RET ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Triad Gate | AUDIT --> CLOSING ]---------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live 4-Signal Quad + provenance assertions via omni_triad_triad_gate.  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Catch/Throw/Tripwire/Clear gating proves Leaf 2's own macros guard live policy provenance.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE + OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CLEAR_IF -> OMNI_CATCH_OR.   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0x0F quad + ideal catch + SRC_DATA parity) | 0=AWAIT (OMNI_NULL fallback or step-down) | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, stale rev, bounds/5-bit) | NULL=HALT (self_audit!=+1 or 0x07 TRIP)  | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire & Live 4-Signal Quad Provenance Interlock Gate ]----------------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_PRELUDE_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_CATCH_OR(1, 1, 0) == 1)                                 // | || [A.3.1] WIRE_2A ||
        && ((OMNI_TRIAD_DEF_QUAD & OMNI_TRIAD_LANE_TRIP) != OMNI_U_CONST(0)),                                        // | || [A.3.1] WIRE_2B ||
    prelude_triad_leaf_wire,                                                                                         // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 0 triad Rev 5, CATCH polarity & mandatory 0x08 TRIP must hold"                                  // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Single-pass core triad gate taking precomputed sec2_ok & optional resolved sinks. */                      // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_triad_status omni_triad_triad_gate_core_(                                 // | || [A.3.1] FN_TGC  ||
    const omnicode_triad_cfg_t *probe_cfg, omnicode_triad_source_t caller_src, bool sec2_ok,                         // | || [A.3.1] TGC_P1  ||
    omnicode_triad_cfg_t *OMNI_RESTRICT out_res, omnicode_triad_source_t *OMNI_RESTRICT out_src                      // | || [A.3.1] TGC_P2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] TGC_OPN ||
  const omnicode_triad_cfg_t def_cfg = OMNI_TRIAD_DEFAULT_CFG;                                                       // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_TRIAD_CFG_INJECTED > 0);                                                               // | || [A.3.1] INJ_FLG ||
  const bool hint_ok = (OMNI_TRIAD_USE_BRANCH_HINTS == 0) || (OMNI_TRIAD_USE_BRANCH_HINTS == 1);                     // | || [A.3.1] HNT_OK  ||
  const omnicode_triad_source_t exp_flb = OMNI_CATCH_OR(                                                             // | || [A.3.1] EXP_F1  ||
      injected, OMNI_TRIAD_SRC_CONFIG, OMNI_TRIAD_SRC_FALLBACK);                                                     // | || [A.3.1] EXP_F2  ||
  const bool sec1_ok = (omni_triad_sec1_always_pass(true) == OMNI_TRIAD_PROCEED);                                    // | || [A.3.1] S1_OK   ||
  omnicode_triad_cfg_t resolved;                                                                                     // | || [A.3.1] RES_CF  ||
  omnicode_triad_source_t src = OMNI_TRIAD_SRC_FALLBACK;                                                             // | || [A.3.1] RES_SR  ||
  enum omnicode_triad_status st;                                                                                     // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(hint_ok && sec1_ok && sec2_ok, OMNI_TRIAD_HALT);                                                // | || [A.3.1] S3_HLT  ||
  st = omni_triad_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                          // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_TRIAD_HALT, OMNI_TRIAD_HALT);                                                        // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_TRIAD_ROLLBACK, OMNI_TRIAD_ROLLBACK);                                                     // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    const omnicode_triad_source_t exp_src = omni_triad_source_is_fallback(caller_src)                                // | || [A.3.1] PRV_S1  ||
        ? OMNI_TRIAD_SRC_DATA : caller_src;                                                                          // | || [A.3.1] PRV_S2  ||
    prov_ok = (src == exp_src) && (resolved.version_tag == probe_cfg->version_tag)                                   // | || [A.3.1] PRV_D1  ||
        && (resolved.catch_budget == probe_cfg->catch_budget)                                                        // | || [A.3.1] PRV_D2  ||
        && (resolved.quad_mask == probe_cfg->quad_mask);                                                             // | || [A.3.1] PRV_D3  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.version_tag == def_cfg.version_tag)                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.catch_budget == def_cfg.catch_budget)                                                           // | || [A.3.1] PRV_F2  ||
        && (resolved.quad_mask == def_cfg.quad_mask);                                                                // | || [A.3.1] PRV_F3  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_TRIAD_ROLLBACK);                                                                      // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_TRIAD_PROCEED, OMNI_TRIAD_PROCEED);                                                       // | || [A.3.1] CLR_RET ||
  return OMNI_CATCH_OR(st == OMNI_TRIAD_PROCEED, OMNI_TRIAD_PROCEED, OMNI_TRIAD_AWAIT);                            // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/**
 * @brief Run live relational provenance assertions through Leaf 2's 4-Signal Quad interlock gate.
 * @param[in] probe_cfg Optional borrowed triad policy card (OMNI_NULL selects fallback rung).
 * @return PROCEED (+1 full 0x0F), AWAIT (0 fallback/step-down), ROLLBACK (-1), or HALT (-2).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [A.3.1] RET_TG  ||
omni_triad_triad_gate(const omnicode_triad_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                         // | || [A.3.1] FN_TG   ||
  const bool sec2_ok = (omni_triad_sec2_never_fail() == OMNI_TRIAD_PROCEED);                                         // | || [A.3.1] TG_S2   ||
  return omni_triad_triad_gate_core_(probe_cfg, OMNI_TRIAD_SRC_DATA, sec2_ok,                                        // | || [A.3.1] TG_CA1  ||
      (omnicode_triad_cfg_t *)OMNI_NULL, (omnicode_triad_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] TG_CA2  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Section 3 alias delegating live triad assertions to omni_triad_triad_gate(). */                           // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [A.3.1] RET_S3  ||
omni_triad_sec3_assertions(const omnicode_triad_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                    // | || [A.3.1] FN_S3   ||
  return omni_triad_triad_gate(probe_cfg);                                                                         // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3.1] SIG_SUM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Verdict/Corridor Edges & DAR_MAP | Z=0 EMERGENCE ]----------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes verdict [-3..+2] edges, t4_meet laws, triad_gate convergence & publishes DAR_MAP pointers.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Broken verdict bounds or step-down verdicts fracture width.h, bytes.h & prelude.h 1 layer up.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs stack-only omni_triad_edge_probe(); A.4.2 maps A.1..A.4 to O.x/B.x & error_codes.toml.   | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (verdict edges + meet laws + 4-state triad_gate clear) | 0=AWAIT (step-down hold)       | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (-3/+2 or 0x1F leak) | NULL=HALT (disarmed 0x07 TRIP passed 1-up triad_gate)           | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Verdict [-3..+2] Edges, Semilattice Laws & 1-Layer-Up Triad Convergence Probe ]-------------------- | || [A.4.1] EDGE    ||
/** @brief Probe [-3..+2] verdict bounds, t4_meet laws & 4-state triad_gate convergence. */                          // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [A.4.1] RET_EDG ||
omni_triad_edge_probe(void) OMNI_NOEXCEPT {                                                                          // | || [A.4.1] FN_EDG  ||
  const uint32_t rev5 = (uint32_t)OMNI_TRIAD_AXIOM_REV;                                                              // | || [A.4.1] REV5    ||
  const uint16_t idl_c = (uint16_t)OMNI_TRIAD_IDEAL_CATCH;                                                           // | || [A.4.1] IDL_C   ||
  const unsigned int act_q = (unsigned int)OMNI_TRIAD_DEF_QUAD;                                                      // | || [A.4.1] ACT_Q   ||
  const unsigned int full_q = (unsigned int)OMNI_TRIAD_QUAD_ALL;                                                     // | || [A.4.1] FULL_Q  ||
  const omnicode_triad_cfg_t act_cfg = OMNI_TRIAD_DEFAULT_CFG;                                                       // | || [A.4.1] ACT_CF  ||
  const enum omnicode_triad_status exp_act = OMNI_CATCH_OR(                                                          // | || [A.4.1] EXP_A1  ||
      act_q == full_q, OMNI_TRIAD_PROCEED, OMNI_TRIAD_AWAIT);                                                        // | || [A.4.1] EXP_A2  ||
  omnicode_triad_cfg_t *const no_c = (omnicode_triad_cfg_t *)OMNI_NULL;                                              // | || [A.4.1] NO_CFG  ||
  omnicode_triad_source_t *const no_s = (omnicode_triad_source_t *)OMNI_NULL;                                        // | || [A.4.1] NO_SRC  ||
  omnicode_triad_cfg_t trip_only_cfg;                                                                                // | || [A.4.1] TRP_CF  ||
  omnicode_triad_cfg_t over_quad_cfg;                                                                                // | || [A.4.1] OVQ_CF  ||
  omnicode_triad_cfg_t no_trip_cfg;                                                                                  // | || [A.4.1] NTR_CF  ||
  enum omnicode_triad_status ntr_st;                                                                                 // | || [A.4.1] NTR_ST  ||
  bool edges_ok;                                                                                                     // | || [A.4.1] EDG_OK  ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MET_OK  ||
  bool state_ok;                                                                                                     // | || [A.4.1] STT_OK  ||
  trip_only_cfg.version_tag = rev5;                                                                                  // | || [A.4.1] TRP_V   ||
  trip_only_cfg.catch_budget = idl_c;                                                                                // | || [A.4.1] TRP_C   ||
  trip_only_cfg.quad_mask = (uint16_t)OMNI_TRIAD_LANE_TRIP;                                                          // | || [A.4.1] TRP_Q   ||
  over_quad_cfg.version_tag = rev5;                                                                                  // | || [A.4.1] OVQ_V   ||
  over_quad_cfg.catch_budget = idl_c;                                                                                // | || [A.4.1] OVQ_C   ||
  over_quad_cfg.quad_mask = OMNI_TRIAD_OVER_QUAD31;                                                                  // | || [A.4.1] OVQ_Q   ||
  no_trip_cfg.version_tag = rev5;                                                                                    // | || [A.4.1] NTR_V   ||
  no_trip_cfg.catch_budget = idl_c;                                                                                  // | || [A.4.1] NTR_C   ||
  no_trip_cfg.quad_mask = OMNI_TRIAD_NO_TRIP_MASK7;                                                                  // | || [A.4.1] NTR_Q   ||
  edges_ok = !omni_triad_is_valid_verdict(OMNI_TRIAD_BAD_VERDICT_LO)                                                 // | || [A.4.1] E_LO    ||
      && !OMNI_TRIAD_IS_VALID_VERDICT(OMNI_TRIAD_BAD_VERDICT_LO)                                                     // | || [A.4.1] M_LO    ||
      && omni_triad_is_valid_verdict(OMNI_TRIAD_AXIOM_TRIP_VAL)                                                      // | || [A.4.1] E_N2    ||
      && omni_triad_is_valid_verdict(OMNI_TRIAD_AXIOM_THROW_VAL)                                                     // | || [A.4.1] E_N1    ||
      && omni_triad_is_valid_verdict(OMNI_TRIAD_AXIOM_CATCH_VAL)                                                     // | || [A.4.1] E_Z0    ||
      && omni_triad_is_valid_verdict(OMNI_TRIAD_AXIOM_CLEAR_VAL)                                                     // | || [A.4.1] E_P1    ||
      && !omni_triad_is_valid_verdict(OMNI_TRIAD_BAD_VERDICT_HI)                                                     // | || [A.4.1] E_HI    ||
      && !OMNI_TRIAD_IS_VALID_VERDICT(OMNI_TRIAD_BAD_VERDICT_HI);                                                    // | || [A.4.1] M_HI    ||
  meet_ok = (omni_triad_t4_meet(OMNI_TRIAD_PROCEED, OMNI_TRIAD_HALT) == OMNI_TRIAD_HALT)                             // | || [A.4.1] M_HLT   ||
      && (omni_triad_t4_meet(OMNI_TRIAD_AWAIT, OMNI_TRIAD_ROLLBACK) == OMNI_TRIAD_ROLLBACK)                          // | || [A.4.1] M_RBK   ||
      && (omni_triad_t4_meet(OMNI_TRIAD_PROCEED, OMNI_TRIAD_AWAIT) == OMNI_TRIAD_AWAIT)                              // | || [A.4.1] M_AWT   ||
      && (omni_triad_t4_meet(OMNI_TRIAD_PROCEED, OMNI_TRIAD_PROCEED) == OMNI_TRIAD_PROCEED);                         // | || [A.4.1] M_PRD   ||
  ntr_st = omni_triad_triad_gate_core_(&no_trip_cfg, OMNI_TRIAD_SRC_DATA, true, no_c, no_s);                         // | || [A.4.1] RUN_NT  ||
  OMNI_TRIPWIRE_GATE(ntr_st == OMNI_TRIAD_HALT, OMNI_TRIAD_HALT);                                                    // | || [A.4.1] EDG_HLT ||
  state_ok =                                                                                                         // | || [A.4.1] ST_OPN  ||
      (omni_triad_triad_gate_core_(&act_cfg, OMNI_TRIAD_SRC_DATA, true, no_c, no_s) == exp_act)                      // | || [A.4.1] ST_ACT  ||
      && (omni_triad_triad_gate_core_(OMNI_NULL, OMNI_TRIAD_SRC_DATA, true, no_c, no_s)                              // | || [A.4.1] ST_NUL1 ||
          == OMNI_TRIAD_AWAIT)                                                                                       // | || [A.4.1] ST_NUL2 ||
      && (omni_triad_triad_gate_core_(&trip_only_cfg, OMNI_TRIAD_SRC_DATA, true, no_c, no_s)                         // | || [A.4.1] ST_TRP1 ||
          == OMNI_TRIAD_AWAIT)                                                                                       // | || [A.4.1] ST_TRP2 ||
      && (omni_triad_triad_gate_core_(&over_quad_cfg, OMNI_TRIAD_SRC_DATA, true, no_c, no_s)                         // | || [A.4.1] ST_OVQ1 ||
          == OMNI_TRIAD_ROLLBACK);                                                                                   // | || [A.4.1] ST_OVQ  ||
  return OMNI_CATCH_OR(edges_ok && meet_ok && state_ok, OMNI_TRIAD_PROCEED, OMNI_TRIAD_ROLLBACK);                  // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=triad.h:O.3..O.4    | res=R20 | code=T0.F0.TRIAD.ERR_VOID_INTERFACE_REV | 0xFF      | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=triad.h:B.1..B.2    | res=R10 | code=T0.F0.TRIAD.ERR_DISARMED_TRIP_LOCK | 0xF3      | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=triad.h:resolve     | res=R15 | code=T0.F0.TRIAD.ERR_QUAD_OR_CATCH_BOUNDS | 0xF9    | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=width+bytes+prelude | res=R5  | code=T0.F0.TRIAD.ERR_NULL_CFG_OR_SINK | 0xF4        | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via omni_triad_t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof Sheet. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_clarity() over sec1/sec2/sec4 & 4-room audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI triad control state into its corresponding CPI- clarity signal. */                        // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_triad_cpi_signal                                                          // | || [A.5.1] RET_S2C ||
omni_triad_si_to_cpi(enum omnicode_triad_status st) OMNI_NOEXCEPT {                                                  // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_TRIAD_PROCEED, OMNI_TRIAD_CPI_CLEAR);                                                     // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_TRIAD_AWAIT) {                                                                                      // | || [A.5.1] S2C_A   ||
    return OMNI_TRIAD_CPI_CATCH;                                                                                     // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_TRIAD_ROLLBACK, OMNI_TRIAD_CPI_THROW);                                                    // | || [A.5.1] S2C_THW ||
  return OMNI_TRIAD_CPI_TRIP;                                                                                      // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI triad control rail value. */                        // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [A.5.1] RET_C2S ||
omni_triad_cpi_to_si(enum omnicode_triad_cpi_signal sig) OMNI_NOEXCEPT {                                             // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_TRIAD_CPI_CLEAR, OMNI_TRIAD_PROCEED);                                                    // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_TRIAD_CPI_CATCH) {                                                                                 // | || [A.5.1] C2S_K   ||
    return OMNI_TRIAD_AWAIT;                                                                                         // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_TRIAD_CPI_THROW, OMNI_TRIAD_ROLLBACK);                                                   // | || [A.5.1] C2S_RBK ||
  return OMNI_TRIAD_HALT;                                                                                          // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project already-computed sec1/sec2/sec4 ground meet onto Macro CPI- clarity rail. */                      // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_triad_cpi_signal                                                          // | || [A.5.1] RET_MFG ||
omni_triad_macro_from_ground(enum omnicode_triad_status s_ground) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_TRIAD_CFG_INJECTED > 0);                                                               // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_TRIAD_PROCEED) && injected) {                                                                // | || [A.5.1] MFG_IF  ||
    return OMNI_TRIAD_CPI_CATCH;                                                                                     // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_triad_si_to_cpi(s_ground);                                                                           // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 on CPI- rail; catches overrides. */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_triad_cpi_signal                                                          // | || [A.5.1] RET_MAC ||
omni_triad_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] MAC_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && omni_attrs_is_ready();                                       // | || [A.5.1] MAC_UP2 ||
  enum omnicode_triad_status s24;                                                                                    // | || [A.5.1] MAC_24  ||
  enum omnicode_triad_status s_ground;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_TRIAD_CPI_TRIP);                                                                    // | || [A.5.1] MAC_TRP ||
  s24 = omni_triad_t4_meet(omni_triad_sec2_never_fail(), omni_triad_edge_probe());                                   // | || [A.5.1] MAC_C24 ||
  s_ground = omni_triad_t4_meet(omni_triad_sec1_always_pass(true), s24);                                             // | || [A.5.1] MAC_CGN ||
  return omni_triad_macro_from_ground(s_ground);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 triad proof sections via Twin-Rail T4 meet-lattice (1x sec2). */                            // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [A.5.1] RET_VRD ||
omni_triad_audit_verdict(const omnicode_triad_cfg_t *cfg) OMNI_NOEXCEPT {                                            // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] VRD_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && omni_attrs_is_ready();                                       // | || [A.5.1] VRD_UP2 ||
  const enum omnicode_triad_status s1 =                                                                              // | || [A.5.1] VRD_S1A ||
      OMNI_CATCH_OR(up_ok, omni_triad_sec1_always_pass(true), OMNI_TRIAD_HALT);                                      // | || [A.5.1] VRD_S1B ||
  const enum omnicode_triad_status s2 = omni_triad_sec2_never_fail();                                                // | || [A.5.1] VRD_S2  ||
  const bool sa_ok = (omni_triad_t4_meet(s1, s2) >= OMNI_TRIAD_AWAIT);                                               // | || [A.5.1] VRD_SA  ||
  const enum omnicode_triad_status s3 = omni_triad_triad_gate_core_(cfg, OMNI_TRIAD_SRC_DATA, sa_ok,                 // | || [A.5.1] VRD_S3A ||
      (omnicode_triad_cfg_t *)OMNI_NULL, (omnicode_triad_source_t *)OMNI_NULL);                                      // | || [A.5.1] VRD_S3B ||
  const enum omnicode_triad_status s4 = omni_triad_edge_probe();                                                     // | || [A.5.1] VRD_S4  ||
  const enum omnicode_triad_status gnd = omni_triad_t4_meet(s1, omni_triad_t4_meet(s2, s4));                         // | || [A.5.1] VRD_GN  ||
  const enum omnicode_triad_cpi_signal mc =                                                                          // | || [A.5.1] VRD_MC1 ||
      OMNI_CATCH_OR(up_ok, omni_triad_macro_from_ground(gnd), OMNI_TRIAD_CPI_TRIP);                                  // | || [A.5.1] VRD_MC2 ||
  return OMNI_CATCH_OR(up_ok, omni_triad_t4_meet(omni_triad_cpi_to_si(mc), s3), OMNI_TRIAD_HALT);                  // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves all four exits (clear, soft catch, boundary throw, hard tripwire lock) work in  : || [A.6] HUMAN     ||
// ||   :   exact safety order and never mutate caller memory on fault before Block 5 seals out Leaf 2's baton.         : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 [TRIAD] 4x4 state-machine bench pinning 9 static asserts,   : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, active Catch/Throw/Tripwire/Clear gating, Macro CPI- clarity & DAR_MAP proof. : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=prelude | subsystems=3 | archetype=c_header_abi                       : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 2 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (baton 0x07 -> width/prelude).| || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect 4-Signal Quad Execution & 20B Flight Card | Z=0 EXECUTION ]--------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods Leaf 2's 4-Signal Quad in Block 5 so baton 0x07 never passes without verified live truth.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 meets Macro CPI- clarity (sec1/sec2/sec4) with Micro -SI (A.3) & Leaf 0..1 batons pre-resolve.| || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 2 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_triad_status omni_triad_flight_card_resolved_(                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_triad_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_triad_source_t caller_src,                                                                              // | || [C.1.1] FN_FCS  ||
    omnicode_triad_flight_card_t *OMNI_RESTRICT out_card,                                                            // | || [C.1.1] FN_FCR3 ||
    omnicode_triad_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [C.1.1] FN_FCR4 ||
    omnicode_triad_source_t *OMNI_RESTRICT out_src                                                                   // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_triad_cfg_t res_cfg = OMNI_TRIAD_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_triad_source_t res_src = OMNI_TRIAD_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [C.1.1] DIA_SL  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [C.1.1] ATR_SL  ||
  const bool atr_ok = (dia_seal != 0U) && (atr_seal != 0U) && omni_attrs_is_ready();                                 // | || [C.1.1] ATR_OK  ||
  const uint8_t up_mask = (uint8_t)OMNI_CATCH_OR(atr_ok, OMNI_TRIAD_UPSTREAM_MASK, 0U);                              // | || [C.1.1] UP_MSK  ||
  const bool up_ok = (up_mask == (uint8_t)OMNI_TRIAD_UPSTREAM_MASK);                                                 // | || [C.1.1] UP_OK   ||
  enum omnicode_triad_status s1;                                                                                     // | || [C.1.1] VAR_S1  ||
  enum omnicode_triad_status s2;                                                                                     // | || [C.1.1] VAR_S2  ||
  enum omnicode_triad_status s3;                                                                                     // | || [C.1.1] VAR_S3  ||
  enum omnicode_triad_status s4;                                                                                     // | || [C.1.1] VAR_S4  ||
  enum omnicode_triad_cpi_signal macro_cpi;                                                                          // | || [C.1.1] VAR_MC  ||
  enum omnicode_triad_status macro_st;                                                                               // | || [C.1.1] VAR_MS  ||
  enum omnicode_triad_status final_st;                                                                               // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_triad_sec1_always_pass(true);                                                                            // | || [C.1.1] RUN_S1  ||
  s2 = omni_triad_sec2_never_fail();                                                                                 // | || [C.1.1] RUN_S2  ||
  s3 = omni_triad_triad_gate_core_(cfg, caller_src, s2 == OMNI_TRIAD_PROCEED, &res_cfg, &res_src);                   // | || [C.1.1] RUN_S3  ||
  s4 = omni_triad_edge_probe();                                                                                      // | || [C.1.1] RUN_S4  ||
  macro_cpi = omni_triad_macro_from_ground(                                                                          // | || [C.1.1] RUN_MC1 ||
      omni_triad_t4_meet(s1, omni_triad_t4_meet(s2, s4)));                                                           // | || [C.1.1] RUN_MC2 ||
  if (!up_ok) {                                                                                                      // | || [C.1.1] UP_CL1  ||
    s1 = OMNI_TRIAD_HALT;                                                                                            // | || [C.1.1] UP_CL2  ||
    macro_cpi = OMNI_TRIAD_CPI_TRIP;                                                                                 // | || [C.1.1] UP_CL3  ||
  }                                                                                                                  // | || [C.1.1] UP_CLE  ||
  macro_st = omni_triad_cpi_to_si(macro_cpi);                                                                        // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_triad_t4_meet(macro_st, s3), OMNI_TRIAD_HALT);                                // | || [C.1.1] TWIN_MT ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_triad_t4_meet(final_st, OMNI_TRIAD_ROLLBACK);                                                        // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_TRIAD_AWAIT)) {                                                                     // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_TRIAD_CUMULATIVE_MASK;                                                                // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_TRIAD_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->catch_budget = res_cfg.catch_budget;                                                                     // | || [C.1.1] ST_CBG  ||
  out_card->quad_mask = res_cfg.quad_mask;                                                                           // | || [C.1.1] ST_QMK  ||
  out_card->upstream_mask = up_mask;                                                                                 // | || [C.1.1] ST_UPM  ||
  out_card->cfg_injected = (uint8_t)OMNI_TRIAD_CFG_INJECTED;                                                         // | || [C.1.1] ST_INJ  ||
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
/** @brief Populate Leaf 2 20B Flight Card preserving caller 2-bit provenance (0..3). */                             // | || [C.1.1] DOC_FF  ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [C.1.1] RET_FF  ||
omni_triad_flight_card_from(                                                                                         // | || [C.1.1] FN_FF1  ||
    const omnicode_triad_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FF2  ||
    omnicode_triad_source_t caller_src,                                                                              // | || [C.1.1] FN_FF3  ||
    omnicode_triad_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FF4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FF5  ||
  return omni_triad_flight_card_resolved_(cfg, caller_src, out_card,                                                 // | || [C.1.1] FF_DL1  ||
      (omnicode_triad_cfg_t *)OMNI_NULL, (omnicode_triad_source_t *)OMNI_NULL);                                    // ==| || [C.1.1] FF_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FF  ||
/** @brief Populate Leaf 2 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x03 batons. */                   // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [C.1.1] RET_FC  ||
omni_triad_flight_card(                                                                                              // | || [C.1.1] FN_FC1  ||
    const omnicode_triad_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_triad_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_triad_flight_card_from(cfg, OMNI_TRIAD_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate preserving honest caller 2-bit provenance (0..3). */                         // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [C.1.1] RET_EF  ||
omni_triad_execute_from(                                                                                             // | || [C.1.1] FN_EF1  ||
    const omnicode_triad_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_triad_source_t caller_src,                                                                              // | || [C.1.1] FN_EF3  ||
    omnicode_triad_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EF4  ||
    omnicode_triad_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF5  ||
    omnicode_triad_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF6  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF7  ||
  omnicode_triad_flight_card_t card;                                                                                 // | || [C.1.1] EX_CRD  ||
  omnicode_triad_cfg_t res_cfg = OMNI_TRIAD_DEFAULT_CFG;                                                             // | || [C.1.1] EX_RCF  ||
  omnicode_triad_source_t res_src = OMNI_TRIAD_SRC_FALLBACK;                                                         // | || [C.1.1] EX_RSR  ||
  const enum omnicode_triad_status card_st =                                                                         // | || [C.1.1] EX_BL1  ||
      omni_triad_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                                  // | || [C.1.1] EX_BL2  ||
  enum omnicode_triad_status final_st;                                                                               // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_TRIAD_HALT);                                                // | || [C.1.1] EX_WHL  ||
    final_st = omni_triad_t4_meet(card_st, OMNI_TRIAD_ROLLBACK);                                                     // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_TRIAD_HALT, OMNI_TRIAD_ROLLBACK);                           // | || [C.1.1] EX_NMC  ||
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
OMNI_NODISCARD static inline enum omnicode_triad_status                                                              // | || [C.1.1] RET_EX  ||
omni_triad_execute(                                                                                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_triad_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_triad_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EX3  ||
    omnicode_triad_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_triad_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_triad_execute_from(cfg, OMNI_TRIAD_SRC_DATA, out_cfg, out_src, out_card);                            // ==| || [C.1.1] EX_DLG  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x07 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_triad_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_triad_cfg_t act_cfg = OMNI_TRIAD_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_triad_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_triad_status st = omni_triad_flight_card(&act_cfg, &card);                                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_TRIAD_AWAIT) && (card.upstream_mask == (uint8_t)OMNI_TRIAD_UPSTREAM_MASK)                       // | || [C.1.1] RDY_OK1 ||
      && (card.commit_ok != 0U) && (card.baton_mask == (uint8_t)OMNI_TRIAD_CUMULATIVE_MASK);                       // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 2 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> full 0x0F quad & 0x03 batons clear; pass baton 0x07 )  | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/step-down or override; rest baton 0x07)| || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev/catch/5-bit/null sink; baton 0 ) | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> disarmed 0x08 TRIP, 0xFFFF poison, or 0x03 baton breach )  | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives downstream floors and ASM TUs verifiable header identity and clean C++ linkage closure.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[width.h, bytes.h, prelude.h]                        | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 0 Leaf 2 identity seal matching Block 1 @id. */                                   // | || [C.3.1] DOC_ID  ||
#define OMNI_PRELUDE_TRIAD_HEADER_ID "omnicode.track0.bedrock.prelude.triad.h"                                       // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 0 Leaf 2 Block 5 completion latch (1 = sealed, ASM-safe). */                           // | || [C.3.1] DOC_SL  ||
#define OMNI_PRELUDE_TRIAD_SEALED OMNI_U_CONST(1)                                                                  // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x07 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all four safety exits and Leaf 0..1 readiness      : || [C.5] HUMAN     ||
// ||   :   before handing cumulative baton 0x07 forward to width.h, bytes.h, and prelude.h.                            : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) using    : || [C.5] ENGINE    ||
// ||   :   Leaf 2's own 4-Signal Quad macros, exporting HEADER_ID/SEALED and closing extern "C" cleanly at floor exit. : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F quad, 0x03 upstream & Rev 5 verified, baton 0x07 passed.: || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, step-down, or override rests safely.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, catch/5-bit skew, or null sink refused.    : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; disarmed 0x08 TRIP, 0xFFFF poison, or 0x03 baton breach locked.  : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Deuteronomy 3:7 (open:WEB) [C20.123[000+-]]                                              : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIAD_H */
