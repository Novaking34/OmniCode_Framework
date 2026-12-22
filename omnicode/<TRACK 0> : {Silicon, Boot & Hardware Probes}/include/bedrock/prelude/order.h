// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 0 Memory Ordering Leaf   | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, ordering envelope & invariants. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect barrier/MMIO brief.     | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/order.h                    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.prelude.order.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 3B (Compiler Barriers, Volatile I/O & Memory Ordering)    | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | freestanding_ordering_primitives                                                | || [M.2] KIND      ||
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
// || | @role          Barriers, READ/WRITE_ONCE, Launder, Fences, RV Zihintpause Relax & Freestanding u32/u64 Atomics  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 0 Leaf 3B Memory Ordering Primitives)                   | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) zero-branch inline barriers, volatile single-access I/O, value laundering & fence dispatch  | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       STANDARD_OS_BEDROCK                                                                              | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | ordering_primitives | memory_fences                                              | || [EXT] FORMAT    ||
// || | @width_ladder  C99..C23 + C++11..23 u8/u16/u32/u64 single-access volatile I/O & fence orders 0,2,3,4,5          | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | MIN=0x08 COMPILER_FENCE | IDEAL=0x0F Full Suite | MAX=SEQ_CST(5)                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:prelude subsystem:memory_ordering subsystems:3 class:c_header floor:0 leaf:3b             | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude/triad.h | out: prelude/bytes.h, prelude.h, landmarks/flight_recorder.h       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero <stdatomic.h> libc dependency; every READ/WRITE_ONCE helper guards OMNI_NULL upfront.    | || [M.6] INVAR 2   ||
// || |                3. Mandatory 0x08 COMPILER_FENCE bit stays armed; invalid memory order returns -1:ROLLBACK.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Chronicles 15:13                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "For because ye did it not at the first, the LORD our God made a breach upon us, for that we sought him     : || [Z:-1] ANCHOR   ||
// ||   :    not after the due order." [C44.112[00-00]]                                                                 : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Numbers 2:17                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Then the tent of meeting shall set out, with the camp of the Levites in the midst of the camps. As they    : || [Z:-1] LIGHT    ||
// ||   :    encamp, so shall they set out, every man in his place, by their standards." [C15.30[-0-0-]]                : || [Z:-1] LIGHT+   ||
// ||   : @principle     Every hardware read, write, scrub, and fence keeps its due order without compiler reordering   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:147831083f28e155e53ff65d:22daac205935e95c7d2bf39d1a4a250c2dd362f9ba36ebb1      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Guarantees the compiler and processor perform sensitive wipes, hardware register     : || [M.8] HUMAN     ||
// ||   :     reads, and flight-record commits in exact intended order instead of silently reshuffling or deleting them.: || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Provides Floor 0 Leaf 3B (0x10 bit / 0x17 branch) freestanding        : || [M.8] ENGINE    ||
// ||   :     compiler barriers, READ/WRITE_ONCE u8..u64, CT value laundering, memory fences & cpu_relax under bytes.h. : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, memory-ordering corridor, W^X/zero-heap safety & V2 witness locked; yielding Static Hemisphere X.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Memory Ordering Axioms & PODs    | [Z:+1] THRESHOLD|| [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 0 Memory Ordering Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..C++23 + ASM Floor 0 Leaf 3B manifold.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 2 Baton & Extern-C Gate : Includes bedrock/prelude/triad.h & opens C++ extern "C" under !ASM.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, mode bits 0x01..0x0F, memorders 0/2/3/4/5 & baton 0x10/0x17.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Corridor, Mode & POD Cards   : Config seam, fence lock, atomic/asm probes & 8B/20B Twin-Rail PODs.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience ordering model + verified class=c_header posture.       | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Leaf 3B once-guard matched at EOF in Block 5.            | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents macro re-entry loops across staged prelude.h loads while giving clangd a clean doc root.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_PRELUDE_ORDER_H cleanly outside !__ASSEMBLER__ for ASM parity.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 0 Leaf 3B compiler barriers, READ/WRITE_ONCE, fences & cpu_relax. */                  // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_ORDER_H                                                                      // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_ORDER_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Leaf 2 Dependency & Polyglot Extern-C Baton | Z=0 FIREWALL ]-----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 Leaf 2 triad.h (0x07 baton) and opens C++ extern "C" cleanly inside !__ASSEMBLER__.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (order -> triad; orthogonal to width.h) anchoring the 0x17 wing.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes triad.h before !__ASSEMBLER__ so ASM inherits Rev 5, OMNI_U_CONST & Leaf 0..2 baton pins.  | || [O.2] DOC_HOW   ||
#include "bedrock/prelude/triad.h"                                                                                   // | || [O.2] TRIAD     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Ordering Modes, Memory Orders & Baton Axioms | Z=0 AXIOMS ]----------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks immutable Rev 5, ordering mode bits (0x01..0x0F), memory orders (0,2..5), baton 0x17 & enums. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees mandatory 0x08 COMPILER_FENCE & valid memory orders with zero magic literals in B3..B5.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe axioms & mode flags; O.3.2 mirrors axioms as hoverable enums + fault sentinels. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Ordering Mode Bits, Memory Orders & Baton Pins ]---------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 0 Leaf 3B Memory Ordering interface ABI revision pin (Rev 5). */                          // | || [O.3.1] DOC_ORV ||
#define OMNI_ORDER_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] O_REV=5   ||
#ifndef OMNI_PRELUDE_ORDER_REV                                                                                       // | || [O.3.1] PRV_IF  ||
/** @brief Backward-compatible Floor 0 order revision alias clamped strictly to Rev 5. */                            // | || [O.3.1] DOC_PRV ||
#define OMNI_PRELUDE_ORDER_REV OMNI_PRELUDE_INTERFACE_REV                                                          // ==| || [PIN] ORDER_REV ||
#endif /* OMNI_PRELUDE_ORDER_REV */                                                                                  // | || [O.3.1] PRV_END ||
#if (OMNI_PRELUDE_ORDER_REV != OMNI_ORDER_INTERFACE_REV)                                                             // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_PRELUDE_ORDER_REV diverged from Rev 5 order pin"                                                    // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
/** @brief Ordering lane bit 0 (0x01): single-access READ_ONCE / WRITE_ONCE volatile I/O. */                         // | || [O.3.1] DOC_MIO ||
#define OMNI_ORDER_MODE_ONCE_IO OMNI_U_CONST(1)                                                                      // | || [PIN] MD_ONCE   ||
/** @brief Ordering lane bit 1 (0x02): architectural spin-wait cpu_relax pause/yield hint. */                        // | || [O.3.1] DOC_MRL ||
#define OMNI_ORDER_MODE_CPU_RELAX OMNI_U_CONST(2)                                                                    // | || [PIN] MD_RELAX  ||
/** @brief Ordering security lane bit 2 (0x04): hardware atomic thread-fence barrier dispatch. */                    // | || [O.3.1] DOC_MHW ||
#define OMNI_ORDER_MODE_HW_FENCE OMNI_U_CONST(4)                                                                     // | || [PIN] MD_HWFNC  ||
/** @brief Ordering lane bit 3 (0x08): mandatory non-eliding compiler scheduling barrier. */                         // | || [O.3.1] DOC_MCF ||
#define OMNI_ORDER_MODE_COMPILER_FENCE OMNI_U_CONST(8)                                                               // | || [PIN] MD_CFENCE ||
/** @brief Full 4-lane ordering suite bitmask (0x0F = ONCE_IO|CPU_RELAX|HW_FENCE|COMPILER_FENCE). */                 // | || [O.3.1] DOC_MAL ||
#define OMNI_ORDER_MODE_ALL OMNI_U_CONST(15)                                                                         // | || [PIN] MODE_0X0F ||
/** @brief Relaxed memory ordering constant (0; atomicity only, no inter-thread ordering). */                        // | || [O.3.1] DOC_OR0 ||
#define OMNI_ORDER_RELAXED OMNI_U_CONST(0)                                                                           // | || [PIN] ORD_RLX=0 ||
/** @brief Acquire memory ordering constant (2; blocks later reads/writes hoisting above load). */                   // | || [O.3.1] DOC_OR2 ||
#define OMNI_ORDER_ACQUIRE OMNI_U_CONST(2)                                                                           // | || [PIN] ORD_ACQ=2 ||
/** @brief Release memory ordering constant (3; blocks prior reads/writes sinking below store). */                   // | || [O.3.1] DOC_OR3 ||
#define OMNI_ORDER_RELEASE OMNI_U_CONST(3)                                                                           // | || [PIN] ORD_REL=3 ||
/** @brief Acquire-release memory ordering constant (4; combined bidirectional half-barrier). */                     // | || [O.3.1] DOC_OR4 ||
#define OMNI_ORDER_ACQ_REL OMNI_U_CONST(4)                                                                           // | || [PIN] ORD_ARL=4 ||
/** @brief Sequentially consistent memory ordering constant (5; total global memory order). */                       // | || [O.3.1] DOC_OR5 ||
#define OMNI_ORDER_SEQ_CST OMNI_U_CONST(5)                                                                           // | || [PIN] ORD_SEQ=5 ||
/** @brief Strict hardware fence flag ceiling (1 = require compiler atomic fence built-in). */                       // | || [O.3.1] DOC_SHM ||
#define OMNI_ORDER_STRICT_MAX OMNI_U_CONST(1)                                                                        // | || [PIN] STR_MAX=1 ||
/** @brief Exact stack-only byte footprint of omnicode_order_cfg_t (8 bytes, 0 padding). */                          // | || [O.3.1] DOC_CFB ||
#define OMNI_ORDER_CFG_BYTES OMNI_U_CONST(8)                                                                         // | || [PIN] CFG_8B    ||
/** @brief Exact stack-only byte footprint of omnicode_order_flight_card_t (20 bytes, 0 pad). */                     // | || [O.3.1] DOC_FCB ||
#define OMNI_ORDER_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
/** @brief Canonical Floor 0 Leaf 3B baton bit (0x10 = OMNI_PRELUDE_BIT_ORDER). */                                   // | || [O.3.1] DOC_BTN ||
#define OMNI_ORDER_BATON_BIT OMNI_U_CONST(16)                                                                        // | || [PIN] BATON_10  ||
/** @brief Required upstream Floor 0 relay mask beneath Leaf 3B (0x07 = DIA | ATTRS | TRIAD). */                     // | || [O.3.1] DOC_UPM ||
#define OMNI_ORDER_UPSTREAM_MASK OMNI_U_CONST(7)                                                                     // | || [PIN] UP_0X07   ||
/** @brief Cumulative Floor 0 branch mask through Leaf 3B (0x17 = 0x07|ORDER; indep of 0x08). */                     // | || [O.3.1] DOC_CUM ||
#define OMNI_ORDER_CUMULATIVE_MASK OMNI_U_CONST(23)                                                                  // | || [PIN] MASK_0X17 ||
/** @brief Bit width of one architectural byte (8 bits) for shift-safe nospec index masks. */                        // | || [O.3.1] DOC_BB  ||
#define OMNI_ORDER_BYTE_BITS OMNI_U_CONST(8)                                                                         // | || [PIN] BYTE_8B   ||
// || | ---[ O.3.2: Hoverable Memory Ordering Axiom Enum Mirrors & Fault-Probe Sentinels ]----------------------------- | || [O.3.2] AX_MIR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Typed compile-time mirror of O.3.1 ordering mode bits, fence orders & batons. */                          // | || [O.3.2] DOC_AXE ||
enum omnicode_prelude_order_axioms {                                                                                 // | || [O.3.2] AX_ENUM ||
  OMNI_ORDER_AXIOM_REV = 5,            /**< Immutable Rev 5 ABI pin (OMNI_ORDER_INTERFACE_REV). */                   // | || [O.3.2] AX_REV  ||
  OMNI_ORDER_AXIOM_MODE_ONCE = 1,      /**< Ordering bit 0: single-access READ/WRITE_ONCE (0x01). */                 // | || [O.3.2] AX_M1   ||
  OMNI_ORDER_AXIOM_MODE_RELAX = 2,     /**< Ordering bit 1: spin-wait cpu_relax hint (0x02). */                      // | || [O.3.2] AX_M2   ||
  OMNI_ORDER_AXIOM_MODE_HW_FENCE = 4,  /**< Ordering bit 2: hardware atomic thread fence (0x04). */                  // | || [O.3.2] AX_M4   ||
  OMNI_ORDER_AXIOM_MODE_CFENCE = 8,    /**< Ordering bit 3: mandatory compiler barrier (0x08). */                    // | || [O.3.2] AX_M8   ||
  OMNI_ORDER_AXIOM_MODE_ALL = 15,      /**< Full 4-lane ordering suite mask (0x0F). */                               // | || [O.3.2] AX_MALL ||
  OMNI_ORDER_AXIOM_CFG_BYTES = 8,      /**< Stack-only order cfg POD byte size (8B, 0 pad). */                       // | || [O.3.2] AX_CFG8 ||
  OMNI_ORDER_AXIOM_FC_BYTES = 20,      /**< Stack-only order Flight Card byte size (20B, 0 pad). */                  // | || [O.3.2] AX_FC20 ||
  OMNI_ORDER_AXIOM_BATON_BIT = 16,     /**< Leaf 3B DAG baton bit (0x10 = BIT_ORDER). */                             // | || [O.3.2] AX_BT16 ||
  OMNI_ORDER_AXIOM_UP_MASK = 7,        /**< Required upstream Floor 0 mask (0x07 = DIA|ATR|TRD). */                  // | || [O.3.2] AX_UPM7 ||
  OMNI_ORDER_AXIOM_CUM_MASK = 23       /**< Cumulative Floor 0 mask through Leaf 3B (0x17). */                       // | || [O.3.2] AX_CM23 ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief 8-bit void/poison sentinel (0xFF = TRIT_NULL_SENTINEL). */                                                // | || [O.3.2] DOC_V8  ||
#define OMNI_ORDER_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                             // | || [PIN] VOID8     ||
/** @brief 16-bit void/poison sentinel (0xFFFF = paired 0xFF TRIT_NULL_SENTINEL). */                                 // | || [O.3.2] DOC_V16 ||
#define OMNI_ORDER_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                         // | || [PIN] VOID16    ||
/** @brief 32-bit void/poison ABI revision tag sentinel (0xFFFFFFFF). */                                             // | || [O.3.2] DOC_V32 ||
#define OMNI_ORDER_VOID_REV32 ((uint32_t)OMNI_U_CONST(0xFFFFFFFF))                                                   // | || [PIN] VOID32    ||
/** @brief Canonical stale ABI revision probe constant (Rev 4 != Rev 5) for fault tests. */                          // | || [O.3.2] DOC_RV4 ||
#define OMNI_ORDER_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_RV4 ||
/** @brief Disarmed compiler-fence probe mask (0x07 = missing mandatory 0x08 bit -> HALT). */                        // | || [O.3.2] DOC_NF7 ||
#define OMNI_ORDER_NO_FENCE_MASK7 ((uint16_t)OMNI_U_CONST(7))                                                        // | || [PIN] NO_FNC7   ||
/** @brief Out-of-range 5-bit mode probe mask (0x1F > 0x0F with 0x08 set -> ROLLBACK). */                            // | || [O.3.2] DOC_O31 ||
#define OMNI_ORDER_OVER_MODE31 ((uint16_t)OMNI_U_CONST(31))                                                          // | || [PIN] OVER_M31  ||
/** @brief Invalid strict_hw_fence probe value (2 > 1 -> ROLLBACK). */                                               // | || [O.3.2] DOC_BS2 ||
#define OMNI_ORDER_BAD_STRICT2 ((uint8_t)OMNI_U_CONST(2))                                                            // | || [PIN] BAD_STR2  ||
/** @brief Non-zero reserved_pad probe value (1 != 0 -> ROLLBACK). */                                                // | || [O.3.2] DOC_BP1 ||
#define OMNI_ORDER_BAD_PAD1 ((uint8_t)OMNI_U_CONST(1))                                                               // | || [PIN] BAD_PAD1  ||
/** @brief Deprecated consume memory order probe (1 -> invalid -> -1:ROLLBACK). */                                   // | || [O.3.2] DOC_IM1 ||
#define OMNI_ORDER_INVALID_CONSUME1 ((uint8_t)OMNI_U_CONST(1))                                                       // | || [PIN] BAD_ORD1  ||
/** @brief Out-of-range memory order probe (6 > SEQ_CST 5 -> -1:ROLLBACK). */                                        // | || [O.3.2] DOC_IM6 ||
#define OMNI_ORDER_OVER_MEMORDER6 ((uint8_t)OMNI_U_CONST(6))                                                         // | || [PIN] BAD_ORD6  ||
/** @brief 8-bit single-access I/O & value-launder audit vector (0x5A). */                                           // | || [O.3.2] DOC_VU8 ||
#define OMNI_ORDER_VEC_U8 ((uint8_t)OMNI_U_CONST(0x5A))                                                              // | || [PIN] VEC_U8    ||
/** @brief 16-bit single-access I/O audit vector (0xA55A). */                                                        // | || [O.3.2] DOC_V16V||
#define OMNI_ORDER_VEC_U16 ((uint16_t)OMNI_U_CONST(0xA55A))                                                          // | || [PIN] VEC_U16   ||
/** @brief 32-bit single-access I/O audit vector (0x5A5AA5A5). */                                                    // | || [O.3.2] DOC_V32V||
#define OMNI_ORDER_VEC_U32 ((uint32_t)OMNI_U_CONST(0x5A5AA5A5))                                                      // | || [PIN] VEC_U32   ||
/** @brief 64-bit upper half-word audit vector (0x5A5AA5A5) shifted by 32 bits. */                                   // | || [O.3.2] DOC_V6H ||
#define OMNI_ORDER_VEC_U64_HI ((uint64_t)OMNI_U_CONST(0x5A5AA5A5))                                                   // | || [PIN] VEC_64H   ||
/** @brief 64-bit lower half-word audit vector (0x13572468). */                                                      // | || [O.3.2] DOC_V6L ||
#define OMNI_ORDER_VEC_U64_LO ((uint64_t)OMNI_U_CONST(0x13572468))                                                   // | || [PIN] VEC_64L   ||
/** @brief 32-bit half-word shift width used to assemble 64-bit test vectors portably. */                            // | || [O.3.2] DOC_SH3 ||
#define OMNI_ORDER_HALF64_SHIFT OMNI_U_CONST(32)                                                                     // | || [PIN] SH32      ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Ordering Mode Lock, Compiler Fence Probes & POD Ontology | Z=0 FALLBACK ]-----------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps mode/strict valves, detects asm/atomic fence builtins & defines 8B/20B PODs.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors mandatory compiler barrier lock while degrading gracefully to 0:AWAIT if hw fences absent.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves & probes toolchain; O.4.3 emits Twin-Rail & 8B/20B PODs.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Order Override Latch) ]------------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_ORDER_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_ORDER_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_ORDER_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 0 Leaf 3B O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_ORDER_HAS_GEN_CONFIG                                                        // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_ORDER_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_ORDER_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_ORDER_DEF_MODE) || defined(OMNI_ORDER_STRICT_HW_FENCE)                                            // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE or STRICT_HW_FENCE override applied. */                       // | || [O.4.1] DOC_IN2 ||
#define OMNI_ORDER_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 ordering fallback valves apply. */                     // | || [O.4.1] DOC_IN0 ||
#define OMNI_ORDER_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Ordering Valves, O.3 Axiom Clamps & Toolchain Fence Probes ]--------------------------- | || [O.4.2] RUNGS   ||
#ifndef OMNI_ORDER_DEF_MODE                                                                                          // | || [O.4.2] IF_DFM  ||
/** @brief Quarantined active ordering mode mask fallback (default 0x0F; keeps COMPILER_FENCE). */                   // | || [O.4.2] DOC_DFM ||
#define OMNI_ORDER_DEF_MODE OMNI_ORDER_MODE_ALL                                                                      // | || [DFLT] DEF_MODE ||
#endif /* OMNI_ORDER_DEF_MODE */                                                                                     // | || [O.4.2] END_DFM ||
#ifndef OMNI_ORDER_STRICT_HW_FENCE                                                                                   // | || [O.4.2] IF_SHW  ||
/** @brief Quarantined strict hardware-fence requirement valve (default 0 = allow fallback). */                      // | || [O.4.2] DOC_SHW ||
#define OMNI_ORDER_STRICT_HW_FENCE OMNI_U_CONST(0)                                                                   // | || [DFLT] STR_HW=0 ||
#endif /* OMNI_ORDER_STRICT_HW_FENCE */                                                                              // | || [O.4.2] END_SHW ||
#if !(OMNI_ORDER_DEF_MODE & OMNI_ORDER_MODE_COMPILER_FENCE)                                                          // | || [O.4.2] CLM_CF  ||
#error "O.4 OMNI_ORDER_DEF_MODE must retain mandatory 0x08 COMPILER_FENCE bit"                                       // | || [O.4.2] ERR_CF  ||
#endif                                                                                                               // | || [O.4.2] END_CF  ||
#if (OMNI_ORDER_DEF_MODE > OMNI_ORDER_MODE_ALL)                                                                      // | || [O.4.2] CLM_DFM ||
#error "O.4 OMNI_ORDER_DEF_MODE must stay inside 0x08..0x0F ordering corridor"                                       // | || [O.4.2] ERR_DFM ||
#endif                                                                                                               // | || [O.4.2] END_CDM ||
#if (OMNI_ORDER_STRICT_HW_FENCE > OMNI_ORDER_STRICT_MAX)                                                             // | || [O.4.2] CLM_SHW ||
#error "O.4 OMNI_ORDER_STRICT_HW_FENCE must stay inside 0..1 boolean corridor"                                       // | || [O.4.2] ERR_SHW ||
#endif                                                                                                               // | || [O.4.2] END_CSH ||
#if defined(__GNUC__) || defined(__clang__)                                                                          // | || [O.4.2] PRB_ASM ||
/** @brief Toolchain probe: 1 when GNU/Clang double-underscore __asm__ __volatile__ is supported. */                 // | || [O.4.2] DOC_GA1 ||
#define OMNI_ORDER_HAS_GNU_ASM OMNI_U_CONST(1)                                                                       // | || [PIN] GNU_ASM=1 ||
#else                                                                                                                // | || [O.4.2] EL_ASM  ||
/** @brief Toolchain probe: 0 when GNU/Clang inline asm is unavailable (volatile barrier path). */                   // | || [O.4.2] DOC_GA0 ||
#define OMNI_ORDER_HAS_GNU_ASM OMNI_U_CONST(0)                                                                       // | || [PIN] GNU_ASM=0 ||
#endif                                                                                                               // | || [O.4.2] END_ASM ||
#if (OMNI_ORDER_HAS_GNU_ASM > 0) && (defined(__x86_64__) || defined(__aarch64__))                                    // | || [O.4.2] PRB_U64 ||
/** @brief Toolchain probe: 1 when 64-bit GPR asm laundering is safe (x86_64/aarch64/rv64). */                       // | || [O.4.2] DOC_U61 ||
#define OMNI_ORDER_HAS_U64_ASM OMNI_U_CONST(1)                                                                       // | || [PIN] U64_ASM=1 ||
#elif (OMNI_ORDER_HAS_GNU_ASM > 0) && defined(__riscv) && (__riscv_xlen == 64)                                       // | || [O.4.2] PRB_RV6 ||
/** @brief Toolchain probe: 1 when 64-bit GPR asm laundering is safe on RV64 targets. */                             // | || [O.4.2] DOC_U6R ||
#define OMNI_ORDER_HAS_U64_ASM OMNI_U_CONST(1)                                                                       // | || [PIN] U64_RV6=1 ||
#else                                                                                                                // | || [O.4.2] EL_U64  ||
/** @brief Toolchain probe: 0 when 64-bit asm laundering falls back to volatile + barrier. */                        // | || [O.4.2] DOC_U60 ||
#define OMNI_ORDER_HAS_U64_ASM OMNI_U_CONST(0)                                                                       // | || [PIN] U64_ASM=0 ||
#endif                                                                                                               // | || [O.4.2] END_U64 ||
#if defined(__ATOMIC_SEQ_CST) && (defined(__GNUC__) || defined(__clang__))                                           // | || [O.4.2] PRB_ATF ||
/** @brief Toolchain probe: 1 when compiler __atomic_thread_fence hardware barriers are active. */                   // | || [O.4.2] DOC_AF1 ||
#define OMNI_ORDER_HAS_ATOMIC_FENCE OMNI_U_CONST(1)                                                                  // | || [PIN] HWFNC=1   ||
#else                                                                                                                // | || [O.4.2] EL_ATF  ||
/** @brief Toolchain probe: 0 when hardware atomic fences are absent (compiler barrier await). */                    // | || [O.4.2] DOC_AF0 ||
#define OMNI_ORDER_HAS_ATOMIC_FENCE OMNI_U_CONST(0)                                                                  // | || [PIN] HWFNC=0   ||
#endif                                                                                                               // | || [O.4.2] END_ATF ||
#if defined(__ATOMIC_RELAXED) && defined(__ATOMIC_ACQUIRE) && defined(__ATOMIC_RELEASE)                              // | || [O.4.2] PRB_AT1 ||
#if defined(__ATOMIC_ACQ_REL) && (OMNI_COMPILER_GNU_LIKE > 0)                                                        // | || [O.4.2] PRB_AT2 ||
/** @brief Toolchain probe: 1 when zero-<stdatomic.h> __atomic_* builtins are available. */                          // | || [O.4.2] DOC_AO1 ||
#define OMNI_ORDER_HAS_ATOMIC_OPS OMNI_U_CONST(1)                                                                    // | || [PIN] HWATO=1   ||
#endif                                                                                                               // | || [O.4.2] END_AT2 ||
#endif                                                                                                               // | || [O.4.2] END_AT1 ||
#ifndef OMNI_ORDER_HAS_ATOMIC_OPS                                                                                    // | || [O.4.2] NF_ATO  ||
/** @brief Toolchain probe: 0 when atomic ops degrade to single-core volatile + barrier path. */                     // | || [O.4.2] DOC_AO0 ||
#define OMNI_ORDER_HAS_ATOMIC_OPS OMNI_U_CONST(0)                                                                    // | || [PIN] HWATO=0   ||
#endif                                                                                                               // | || [O.4.2] END_ATO ||
// || | ---[ O.4.3: Provenance, Quad-State Twin-Rail & 8B/20B Ordering Policy POD Ontology ]--------------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief 2-bit provenance bitmask: 0=fallback, 1=config/, 2=data/, 3=config/+data/. */                             // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_order_source OMNI_ENUM_U32 {                                                                   // | || [O.4.3] SRC_ENM ||
  OMNI_ORDER_SRC_FALLBACK = 0,    /**< Pure in-file survival fallback (bit 0=0, bit 1=0). */                         // | || [O.4.3] SRC_FLB ||
  OMNI_ORDER_SRC_CONFIG = 1,      /**< Loaded from config/ or -D override (bit 0=1). */                              // | || [O.4.3] SRC_CFG ||
  OMNI_ORDER_SRC_DATA = 2,        /**< Loaded from data/ or explicit caller card (bit 1=1). */                       // | || [O.4.3] SRC_DAT ||
  OMNI_ORDER_SRC_CONFIG_DATA = 3  /**< Merged config/ + data/ provenance (SRC_CONFIG|SRC_DATA). */                   // | || [O.4.3] SRC_BTH ||
} omnicode_order_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Memory Ordering resolution and gates (+1/0/-1/-2). */                   // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_order_status {                                                                                 // | || [O.4.3] ST_ENUM ||
  OMNI_ORDER_PROCEED = 1,   /**< Nominal +1:PROCEED: full 0x0F suite, hw fences & Rev 5 clear. */                    // | || [+1] PROCEED    ||
  OMNI_ORDER_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, narrowed, or compiler-only fence. */                    // | || [0] AWAIT       ||
  OMNI_ORDER_ROLLBACK = -1, /**< Reject -1:ROLLBACK: NULL ptr, stale rev, bad order/mode/pad. */                     // | || [-1] ROLLBACK   ||
  OMNI_ORDER_HALT = -2      /**< Fail-closed NULL:HALT (-2): no 0x08 barrier or 0xFFFF void. */                      // | || [NULL] HALT     ||
} omnicode_order_status_t;                                                                                           // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_order_cpi_signal {                                                                             // | || [O.4.3] CPI_ENM ||
  OMNI_ORDER_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed ordering ground & upstream 0x07 clear. */                   // | || [+1] CPI_CLEAR  ||
  OMNI_ORDER_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected O.4.1 override or fallback. */                 // | || [0] CPI_CATCH   ||
  OMNI_ORDER_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on invalid order or bad cfg. */                  // | || [-1] CPI_THROW  ||
  OMNI_ORDER_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory fail-closed breaker or fence breach. */                  // | || [NULL] CPI_TRIP ||
} omnicode_order_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Memory Ordering policy card (4B align, 0 pad, #[repr(C)] ABI ready). */                 // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_order_cfg {                                                                                  // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;     /**< Interface rev matching OMNI_ORDER_INTERFACE_REV (bytes 0..3). */                    // | || [POD] VERSION   ||
  uint16_t mode_mask;       /**< Active ordering lanes in 0x08..0x0F (0x08 mandatory, b4..5). */                     // | || [POD] MODE_MASK ||
  uint8_t strict_hw_fence;  /**< Require hardware atomic fence built-in (0 or 1, byte 6). */                         // | || [POD] STRICT_HW ||
  uint8_t reserved_pad;     /**< Zero-pinned ABI padding byte (must be 0, byte 7). */                                // | || [POD] PAD_ZERO  ||
} omnicode_order_cfg_t;                                                                                            // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 3B ordering policy, 0x07 & 0x17 baton. */                    // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_order_flight_card {                                                                          // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;   /**< Interface rev matching OMNI_ORDER_INTERFACE_REV (bytes 0..3). */                    // | || [FC] INTF_REV   ||
  uint16_t mode_mask;       /**< Active 4-lane ordering mode mask in 0x08..0x0F (bytes 4..5). */                     // | || [FC] MODE_MASK  ||
  uint8_t strict_hw_fence;  /**< Resolved strict hardware-fence requirement (0 or 1, byte 6). */                     // | || [FC] STRICT_HW  ||
  uint8_t hw_fence_avail;   /**< Live toolchain hardware-fence capability (0 or 1, byte 7). */                       // | || [FC] HWF_AVAIL  ||
  uint8_t upstream_mask;    /**< Live upstream Leaf 0..2 readiness mask (0x07 = DIA|ATR|TRD, b8). */                 // | || [FC] UP_MASK    ||
  uint8_t cfg_injected;     /**< External O.4.1 config override latch (0=probed, 1=injected, b9). */                 // | || [FC] CFG_INJ    ||
  uint8_t source;           /**< Provenance omnicode_order_source_t (0..3, byte 10). */                              // | || [FC] SOURCE     ||
  uint8_t commit_ok;        /**< Closing commit latch (1=pass/rest, 0=refused/locked, byte 11). */                   // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;       /**< Block 4 A.1 static/order caliber verdict in {-2,+1} (byte 12). */                   // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;     /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                      // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;        /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                     // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;       /**< Block 4 A.4 boundary-edge & Floor 0/5 seam emergence (byte 15). */                  // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;         /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                      // | || [FC] MACRO_CPI  ||
  int8_t micro_si;          /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                         // | || [FC] MICRO_SI   ||
  int8_t final_t4;          /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                    // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;       /**< Cumulative Floor 0 branch baton (0x17 on commit_ok=1, else 0). */                   // | || [FC] BATON_MSK  ||
} omnicode_order_flight_card_t;                                                                                    // ==| || [FC] END_FC     ||
/** @brief Internal shorthand alias for OMNI_ORDER_STRICT_HW_FENCE inside default POD macro. */                      // | || [O.4.3] DOC_SHW ||
#define OMNI_ORDER_DEF_SHW OMNI_ORDER_STRICT_HW_FENCE                                                                // | || [O.4.3] AL_SHW  ||
/** @brief Compiled default POD initializer built from O.3 rev, O.4 DEF_MODE & STRICT_HW. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_ORDER_DEFAULT_CFG {OMNI_ORDER_AXIOM_REV, OMNI_ORDER_DEF_MODE, OMNI_ORDER_DEF_SHW, 0}                    // | || [O.4.3] DFLT_CF ||
/** @brief Pure in-file fallback POD initializer (Rev 5, mode 0x0F, strict=0, pad=0). */                             // | || [O.4.3] DOC_FLB ||
#define OMNI_ORDER_FALLBACK_CFG {OMNI_ORDER_AXIOM_REV, OMNI_ORDER_MODE_ALL, 0U, 0U}                                  // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Sets clear traffic lights between software, compiler, and silicon so memory wipes,     : || [O.5] HUMAN     ||
// ||   :   hardware reads, and flight-record commits stay strictly in order and never vanish under optimization.       : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 0 Leaf 3B (Rung 3 sibling to    : || [O.5] ENGINE    ||
// ||   :   width.h over triad.h 0x07): mandatory 0x08 COMPILER_FENCE lock, atomic fence probes & 8B/20B POD cards.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 0 Leaf 3B); yielding across OPENING --> BODY to memory-ordering cogs.      : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Compiler Barriers, Volatile I/O & Fences  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Barriers, I/O & Fence | [B.2] Policy Resolver | [B.3] Meet & Eval | [B.4] WHY   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 0 Leaf 3B compiler barriers, READ/WRITE_ONCE, launder, fences & relax. | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Barriers, I/O & Fence : Compiler barrier, READ/WRITE_ONCE u8..64, launder, fence & cpu_relax.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Policy Validation     : 8B order policy validator & atomic OMNI_RESTRICT resolver (B.2.1).   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Meet & Fence Gate     : Monotone t4_meet, eval_fence & protocol_status selector (B.3.1).     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract   : Pure Y-Space boundary yielding cleanly to Block 4 ordering QA bench. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Compiler Barrier, Single-Access Volatile I/O, Value Launder & Fences | Z=0 ORDERING ]---------+ || [B.1] ORDERING  ||
// || | DOC: WHAT - Emits compiler barrier, OMNI_NULL-safe READ/WRITE_ONCE u8..u64, CT launder, memory_fence & relax.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Blocks compiler reordering, load/store tearing & secret value folding without <stdatomic.h> libc.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 lowers barrier, volatile I/O & launder; B.1.2 dispatches memorder fences & arch cpu_relax.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Compiler Barrier, OMNI_NULL-Safe READ/WRITE_ONCE (u8..u64) & Constant-Time Value Launder ]--------- | || [B.1.1] IO_BAR  ||
/** @brief Emit non-eliding compiler scheduling barrier preventing memory access reordering. */                      // | || [B.1.1] DOC_CB  ||
static inline void omni_compiler_barrier(void) OMNI_NOEXCEPT {                                                       // | || [B.1.1] FN_CB   ||
#if (OMNI_ORDER_HAS_GNU_ASM > 0)                                                                                     // | || [B.1.1] CB_ASM1 ||
  __asm__ __volatile__("" : : : "memory");                                                                           // | || [B.1.1] CB_ASM2 ||
#else                                                                                                                // | || [B.1.1] CB_EL   ||
  volatile uint8_t omni_cb_sink_ = 0U;                                                                               // | || [B.1.1] CB_FL1  ||
  (void)omni_cb_sink_;                                                                                               // | || [B.1.1] CB_FL2  ||
#endif                                                                                                               // | || [B.1.1] CB_END  ||
}                                                                                                                    // | || [B.1.1] END_CB  ||
/** @brief Macro wrapper invoking omni_compiler_barrier() cleanly at any C/C++ callsite. */                          // | || [B.1.1] DOC_CBM ||
#define OMNI_COMPILER_BARRIER() omni_compiler_barrier()                                                              // | || [B.1.1] MAC_CB  ||
/** @brief Single-access volatile load of one uint8_t; returns 0 on OMNI_NULL pointer. */                            // | || [B.1.1] DOC_R8  ||
OMNI_NODISCARD static inline uint8_t omni_read_once_u8(const uint8_t *ptr) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_R8   ||
  const volatile uint8_t *vp = (const volatile uint8_t *)ptr;                                                        // | || [B.1.1] R8_VP   ||
  if (vp == OMNI_NULL) {                                                                                             // | || [B.1.1] R8_NUL  ||
    return 0U;                                                                                                       // | || [B.1.1] R8_RT0  ||
  }                                                                                                                  // | || [B.1.1] R8_ENL  ||
  return *vp;                                                                                                      // ==| || [B.1.1] R8_RET  ||
}                                                                                                                    // | || [B.1.1] END_R8  ||
/** @brief Single-access volatile load of one uint16_t; returns 0 on OMNI_NULL pointer. */                           // | || [B.1.1] DOC_R16 ||
OMNI_NODISCARD static inline uint16_t omni_read_once_u16(const uint16_t *ptr) OMNI_NOEXCEPT {                        // | || [B.1.1] FN_R16  ||
  const volatile uint16_t *vp = (const volatile uint16_t *)ptr;                                                      // | || [B.1.1] R16_VP  ||
  if (vp == OMNI_NULL) {                                                                                             // | || [B.1.1] R16_NUL ||
    return 0U;                                                                                                       // | || [B.1.1] R16_RT0 ||
  }                                                                                                                  // | || [B.1.1] R16_ENL ||
  return *vp;                                                                                                      // ==| || [B.1.1] R16_RET ||
}                                                                                                                    // | || [B.1.1] END_R16 ||
/** @brief Single-access volatile load of one uint32_t; returns 0 on OMNI_NULL pointer. */                           // | || [B.1.1] DOC_R32 ||
OMNI_NODISCARD static inline uint32_t omni_read_once_u32(const uint32_t *ptr) OMNI_NOEXCEPT {                        // | || [B.1.1] FN_R32  ||
  const volatile uint32_t *vp = (const volatile uint32_t *)ptr;                                                      // | || [B.1.1] R32_VP  ||
  if (vp == OMNI_NULL) {                                                                                             // | || [B.1.1] R32_NUL ||
    return 0U;                                                                                                       // | || [B.1.1] R32_RT0 ||
  }                                                                                                                  // | || [B.1.1] R32_ENL ||
  return *vp;                                                                                                      // ==| || [B.1.1] R32_RET ||
}                                                                                                                    // | || [B.1.1] END_R32 ||
/** @brief Single-access volatile load of one uint64_t; returns 0 on OMNI_NULL pointer. */                           // | || [B.1.1] DOC_R64 ||
OMNI_NODISCARD static inline uint64_t omni_read_once_u64(const uint64_t *ptr) OMNI_NOEXCEPT {                        // | || [B.1.1] FN_R64  ||
  const volatile uint64_t *vp = (const volatile uint64_t *)ptr;                                                      // | || [B.1.1] R64_VP  ||
  if (vp == OMNI_NULL) {                                                                                             // | || [B.1.1] R64_NUL ||
    return 0U;                                                                                                       // | || [B.1.1] R64_RT0 ||
  }                                                                                                                  // | || [B.1.1] R64_ENL ||
  return *vp;                                                                                                      // ==| || [B.1.1] R64_RET ||
}                                                                                                                    // | || [B.1.1] END_R64 ||
/** @brief Single-access volatile store of one uint8_t; no-op on OMNI_NULL pointer. */                               // | || [B.1.1] DOC_W8  ||
static inline void omni_write_once_u8(uint8_t *ptr, uint8_t val) OMNI_NOEXCEPT {                                     // | || [B.1.1] FN_W8   ||
  volatile uint8_t *vp = (volatile uint8_t *)ptr;                                                                    // | || [B.1.1] W8_VP   ||
  if (vp == OMNI_NULL) {                                                                                             // | || [B.1.1] W8_NUL  ||
    return;                                                                                                          // | || [B.1.1] W8_RET  ||
  }                                                                                                                  // | || [B.1.1] W8_ENL  ||
  *vp = val;                                                                                                         // | || [B.1.1] W8_SET  ||
}                                                                                                                    // | || [B.1.1] END_W8  ||
/** @brief Single-access volatile store of one uint16_t; no-op on OMNI_NULL pointer. */                              // | || [B.1.1] DOC_W16 ||
static inline void omni_write_once_u16(uint16_t *ptr, uint16_t val) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_W16  ||
  volatile uint16_t *vp = (volatile uint16_t *)ptr;                                                                  // | || [B.1.1] W16_VP  ||
  if (vp == OMNI_NULL) {                                                                                             // | || [B.1.1] W16_NUL ||
    return;                                                                                                          // | || [B.1.1] W16_RET ||
  }                                                                                                                  // | || [B.1.1] W16_ENL ||
  *vp = val;                                                                                                         // | || [B.1.1] W16_SET ||
}                                                                                                                    // | || [B.1.1] END_W16 ||
/** @brief Single-access volatile store of one uint32_t; no-op on OMNI_NULL pointer. */                              // | || [B.1.1] DOC_W32 ||
static inline void omni_write_once_u32(uint32_t *ptr, uint32_t val) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_W32  ||
  volatile uint32_t *vp = (volatile uint32_t *)ptr;                                                                  // | || [B.1.1] W32_VP  ||
  if (vp == OMNI_NULL) {                                                                                             // | || [B.1.1] W32_NUL ||
    return;                                                                                                          // | || [B.1.1] W32_RET ||
  }                                                                                                                  // | || [B.1.1] W32_ENL ||
  *vp = val;                                                                                                         // | || [B.1.1] W32_SET ||
}                                                                                                                    // | || [B.1.1] END_W32 ||
/** @brief Single-access volatile store of one uint64_t; no-op on OMNI_NULL pointer. */                              // | || [B.1.1] DOC_W64 ||
static inline void omni_write_once_u64(uint64_t *ptr, uint64_t val) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_W64  ||
  volatile uint64_t *vp = (volatile uint64_t *)ptr;                                                                  // | || [B.1.1] W64_VP  ||
  if (vp == OMNI_NULL) {                                                                                             // | || [B.1.1] W64_NUL ||
    return;                                                                                                          // | || [B.1.1] W64_RET ||
  }                                                                                                                  // | || [B.1.1] W64_ENL ||
  *vp = val;                                                                                                         // | || [B.1.1] W64_SET ||
}                                                                                                                    // | || [B.1.1] END_W64 ||
/** @brief Macro alias for single-access volatile uint8_t load. */                                                   // | || [B.1.1] DOC_MR8 ||
#define OMNI_READ_ONCE_U8(ptr) omni_read_once_u8((ptr))                                                              // | || [B.1.1] MAC_R8  ||
/** @brief Macro alias for single-access volatile uint16_t load. */                                                  // | || [B.1.1] DOC_MR6 ||
#define OMNI_READ_ONCE_U16(ptr) omni_read_once_u16((ptr))                                                            // | || [B.1.1] MAC_R16 ||
/** @brief Macro alias for single-access volatile uint32_t load. */                                                  // | || [B.1.1] DOC_MR3 ||
#define OMNI_READ_ONCE_U32(ptr) omni_read_once_u32((ptr))                                                            // | || [B.1.1] MAC_R32 ||
/** @brief Macro alias for single-access volatile uint64_t load. */                                                  // | || [B.1.1] DOC_MR4 ||
#define OMNI_READ_ONCE_U64(ptr) omni_read_once_u64((ptr))                                                            // | || [B.1.1] MAC_R64 ||
/** @brief Macro alias for single-access volatile uint8_t store. */                                                  // | || [B.1.1] DOC_MW8 ||
#define OMNI_WRITE_ONCE_U8(ptr, val) omni_write_once_u8((ptr), (val))                                                // | || [B.1.1] MAC_W8  ||
/** @brief Macro alias for single-access volatile uint16_t store. */                                                 // | || [B.1.1] DOC_MW6 ||
#define OMNI_WRITE_ONCE_U16(ptr, val) omni_write_once_u16((ptr), (val))                                              // | || [B.1.1] MAC_W16 ||
/** @brief Macro alias for single-access volatile uint32_t store. */                                                 // | || [B.1.1] DOC_MW3 ||
#define OMNI_WRITE_ONCE_U32(ptr, val) omni_write_once_u32((ptr), (val))                                              // | || [B.1.1] MAC_W32 ||
/** @brief Macro alias for single-access volatile uint64_t store. */                                                 // | || [B.1.1] DOC_MW4 ||
#define OMNI_WRITE_ONCE_U64(ptr, val) omni_write_once_u64((ptr), (val))                                              // | || [B.1.1] MAC_W64 ||
/** @brief Value optimization barrier laundering uint8_t so compiler cannot introduce branches. */                   // | || [B.1.1] DOC_LU8 ||
OMNI_NODISCARD static inline uint8_t omni_order_launder_u8(uint8_t val) OMNI_NOEXCEPT {                              // | || [B.1.1] FN_LU8  ||
#if (OMNI_ORDER_HAS_GNU_ASM > 0)                                                                                     // | || [B.1.1] LU8_A1  ||
  uint8_t out = val;                                                                                                 // | || [B.1.1] LU8_A2  ||
  __asm__ __volatile__("" : "+r"(out) : : "memory");                                                                 // | || [B.1.1] LU8_A3  ||
  return out;                                                                                                      // ==| || [B.1.1] LU8_A4  ||
#else                                                                                                                // | || [B.1.1] LU8_EL  ||
  volatile uint8_t sink = val;                                                                                       // | || [B.1.1] LU8_F1  ||
  omni_compiler_barrier();                                                                                           // | || [B.1.1] LU8_F2  ||
  return sink;                                                                                                     // ==| || [B.1.1] LU8_F3  ||
#endif                                                                                                               // | || [B.1.1] LU8_EN  ||
}                                                                                                                    // | || [B.1.1] END_LU8 ||
/** @brief Value optimization barrier laundering uint64_t without secret-dependent folding. */                       // | || [B.1.1] DOC_L64 ||
OMNI_NODISCARD static inline uint64_t omni_order_launder_u64(uint64_t val) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_L64  ||
#if (OMNI_ORDER_HAS_U64_ASM > 0)                                                                                     // | || [B.1.1] L64_A1  ||
  uint64_t out = val;                                                                                                // | || [B.1.1] L64_A2  ||
  __asm__ __volatile__("" : "+r"(out) : : "memory");                                                                 // | || [B.1.1] L64_A3  ||
  return out;                                                                                                      // ==| || [B.1.1] L64_A4  ||
#else                                                                                                                // | || [B.1.1] L64_EL  ||
  volatile uint64_t sink = val;                                                                                      // | || [B.1.1] L64_F1  ||
  omni_compiler_barrier();                                                                                           // | || [B.1.1] L64_F2  ||
  return sink;                                                                                                     // ==| || [B.1.1] L64_F3  ||
#endif                                                                                                               // | || [B.1.1] L64_EN  ||
}                                                                                                                    // | || [B.1.1] END_L64 ||
/** @brief Value optimization barrier laundering size_t so compiler cannot fold nospec masks. */                     // | || [B.1.1] DOC_LSZ ||
OMNI_NODISCARD static inline size_t omni_order_launder_size(size_t val) OMNI_NOEXCEPT {                              // | || [B.1.1] FN_LSZ  ||
#if (OMNI_ORDER_HAS_GNU_ASM > 0)                                                                                     // | || [B.1.1] LSZ_A1  ||
  size_t out = val;                                                                                                  // | || [B.1.1] LSZ_A2  ||
  __asm__ __volatile__("" : "+r"(out) : : "memory");                                                                 // | || [B.1.1] LSZ_A3  ||
  return out;                                                                                                      // ==| || [B.1.1] LSZ_A4  ||
#else                                                                                                                // | || [B.1.1] LSZ_EL  ||
  volatile size_t sink = val;                                                                                        // | || [B.1.1] LSZ_F1  ||
  omni_compiler_barrier();                                                                                           // | || [B.1.1] LSZ_F2  ||
  return sink;                                                                                                     // ==| || [B.1.1] LSZ_F3  ||
#endif                                                                                                               // | || [B.1.1] LSZ_EN  ||
}                                                                                                                    // | || [B.1.1] END_LSZ ||
/** @brief Branchless Spectre-v1 mask: ~0 if idx < bound across full 0..SIZE_MAX, else 0. */                         // | || [B.1.1] DOC_MSK ||
OMNI_NODISCARD static inline size_t                                                                                  // | || [B.1.1] RET_MSK ||
omni_index_mask_nospec(size_t idx, size_t bound) OMNI_NOEXCEPT {                                                     // | || [B.1.1] FN_MSK  ||
  const size_t shift = (sizeof(size_t) * (size_t)OMNI_ORDER_BYTE_BITS) - 1U;                                         // | || [B.1.1] MSK_SH  ||
  const size_t li = omni_order_launder_size(idx);                                                                    // | || [B.1.1] MSK_LI  ||
  const size_t lb = omni_order_launder_size(bound);                                                                  // | || [B.1.1] MSK_LB  ||
  const size_t diff = li - lb;                                                                                       // | || [B.1.1] MSK_DF  ||
  const size_t borrow = (((~li) & lb) | (((~li) | lb) & diff)) >> shift;                                             // | || [B.1.1] MSK_BR  ||
  return omni_order_launder_size((size_t)0U - borrow);                                                             // ==| || [B.1.1] MSK_RET ||
}                                                                                                                    // | || [B.1.1] END_MSK ||
/** @brief Clamp idx to 0 under speculative out-of-bounds execution after bounds checks. */                          // | || [B.1.1] DOC_NSP ||
OMNI_NODISCARD static inline size_t                                                                                  // | || [B.1.1] RET_NSP ||
omni_index_nospec(size_t idx, size_t bound) OMNI_NOEXCEPT {                                                          // | || [B.1.1] FN_NSP  ||
  const size_t mask = omni_index_mask_nospec(idx, bound);                                                            // | || [B.1.1] NSP_MK  ||
  return omni_order_launder_size(idx & mask);                                                                      // ==| || [B.1.1] NSP_RET ||
}                                                                                                                    // | || [B.1.1] END_NSP ||
// || | ---[ B.1.2: Typed Memory Order Enum, Hardware Thread Fence & Architectural CPU Relax ]------------------------- | || [B.1.2] FENCES  ||
/** @brief Canonical C11/C++11-compatible memory ordering tokens (no deprecated consume slot 1). */                  // | || [B.1.2] DOC_MO  ||
typedef enum omnicode_memory_order {                                                                                 // | || [B.1.2] MO_ENUM ||
  OMNI_MEMORDER_RELAXED = OMNI_ORDER_RELAXED, /**< Atomicity without inter-thread ordering. */                       // | || [B.1.2] MO_RLX  ||
  OMNI_MEMORDER_ACQUIRE = OMNI_ORDER_ACQUIRE, /**< Acquire barrier stopping later reads hoisting. */                 // | || [B.1.2] MO_ACQ  ||
  OMNI_MEMORDER_RELEASE = OMNI_ORDER_RELEASE, /**< Release barrier stopping prior writes sinking. */                 // | || [B.1.2] MO_REL  ||
  OMNI_MEMORDER_ACQ_REL = OMNI_ORDER_ACQ_REL, /**< Combined acquire-release half-barrier. */                         // | || [B.1.2] MO_ARL  ||
  OMNI_MEMORDER_SEQ_CST = OMNI_ORDER_SEQ_CST  /**< Sequentially consistent total global barrier. */                  // | || [B.1.2] MO_SEQ  ||
} omnicode_memory_order_t;                                                                                           // | || [B.1.2] MO_END  ||
/** @brief Return true iff ord is one of the 5 valid memory ordering tokens (0, 2, 3, 4, 5). */                      // | || [B.1.2] DOC_VMO ||
OMNI_NODISCARD static inline bool omni_order_is_valid_memorder(uint8_t ord) OMNI_NOEXCEPT {                          // | || [B.1.2] FN_VMO  ||
  return (ord == (uint8_t)OMNI_MEMORDER_RELAXED) || (ord == (uint8_t)OMNI_MEMORDER_ACQUIRE)                          // | || [B.1.2] VMO_1   ||
      || (ord == (uint8_t)OMNI_MEMORDER_RELEASE) || (ord == (uint8_t)OMNI_MEMORDER_ACQ_REL)                          // | || [B.1.2] VMO_2   ||
      || (ord == (uint8_t)OMNI_MEMORDER_SEQ_CST);                                                                  // ==| || [B.1.2] VMO_3   ||
}                                                                                                                    // | || [B.1.2] END_VMO ||
/** @brief Emit thread fence: +1 hardware fence, 0 compiler-barrier fallback, -1 invalid order. */                   // | || [B.1.2] DOC_FNC ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [B.1.2] RET_FNC ||
omni_memory_fence(uint8_t ord) OMNI_NOEXCEPT {                                                                       // | || [B.1.2] FN_FNC  ||
#if (OMNI_ORDER_HAS_ATOMIC_FENCE > 0)                                                                                // | || [B.1.2] FNC_HW  ||
  switch (ord) {                                                                                                     // | || [B.1.2] FNC_SW  ||
    case OMNI_MEMORDER_RELAXED:                                                                                      // | || [B.1.2] FNC_C0  ||
      __atomic_thread_fence(__ATOMIC_RELAXED);                                                                       // | || [B.1.2] FNC_A0  ||
      return OMNI_ORDER_PROCEED;                                                                                     // | || [B.1.2] FNC_R0  ||
    case OMNI_MEMORDER_ACQUIRE:                                                                                      // | || [B.1.2] FNC_C2  ||
      __atomic_thread_fence(__ATOMIC_ACQUIRE);                                                                       // | || [B.1.2] FNC_A2  ||
      return OMNI_ORDER_PROCEED;                                                                                     // | || [B.1.2] FNC_R2  ||
    case OMNI_MEMORDER_RELEASE:                                                                                      // | || [B.1.2] FNC_C3  ||
      __atomic_thread_fence(__ATOMIC_RELEASE);                                                                       // | || [B.1.2] FNC_A3  ||
      return OMNI_ORDER_PROCEED;                                                                                     // | || [B.1.2] FNC_R3  ||
    case OMNI_MEMORDER_ACQ_REL:                                                                                      // | || [B.1.2] FNC_C4  ||
      __atomic_thread_fence(__ATOMIC_ACQ_REL);                                                                       // | || [B.1.2] FNC_A4  ||
      return OMNI_ORDER_PROCEED;                                                                                     // | || [B.1.2] FNC_R4  ||
    case OMNI_MEMORDER_SEQ_CST:                                                                                      // | || [B.1.2] FNC_C5  ||
      __atomic_thread_fence(__ATOMIC_SEQ_CST);                                                                       // | || [B.1.2] FNC_A5  ||
      return OMNI_ORDER_PROCEED;                                                                                     // | || [B.1.2] FNC_R5  ||
    default:                                                                                                         // | || [B.1.2] FNC_DF  ||
      return OMNI_ORDER_ROLLBACK;                                                                                    // | || [B.1.2] FNC_RB  ||
  }                                                                                                                  // | || [B.1.2] FNC_ESW ||
#else                                                                                                                // | || [B.1.2] FNC_FL  ||
  OMNI_THROW_IF(!omni_order_is_valid_memorder(ord), OMNI_ORDER_ROLLBACK);                                            // | || [B.1.2] FNC_THW ||
  omni_compiler_barrier();                                                                                           // | || [B.1.2] FNC_CB  ||
  return OMNI_ORDER_AWAIT;                                                                                         // ==| || [B.1.2] FNC_AWT ||
#endif                                                                                                               // | || [B.1.2] FNC_EN  ||
}                                                                                                                    // | || [B.1.2] END_FNC ||
/** @brief Emit low-power spin-wait hint (pause x86, yield ARM, Zihintpause RV, barrier else). */                    // | || [B.1.2] DOC_RLX ||
static inline void omni_cpu_relax(void) OMNI_NOEXCEPT {                                                              // | || [B.1.2] FN_RLX  ||
#if (OMNI_ORDER_HAS_GNU_ASM > 0) && (defined(__x86_64__) || defined(__i386__))                                       // | || [B.1.2] RLX_X86 ||
  __asm__ __volatile__("pause" : : : "memory");                                                                      // | || [B.1.2] RLX_PAU ||
#elif (OMNI_ORDER_HAS_GNU_ASM > 0) && defined(__aarch64__)                                                           // | || [B.1.2] RLX_A64 ||
  __asm__ __volatile__("yield" : : : "memory");                                                                      // | || [B.1.2] RLX_YA6 ||
#elif (OMNI_ORDER_HAS_GNU_ASM > 0) && defined(__ARM_ARCH) && (__ARM_ARCH >= 6)                                       // | || [B.1.2] RLX_ARM ||
  __asm__ __volatile__("yield" : : : "memory");                                                                      // | || [B.1.2] RLX_YLD ||
#elif (OMNI_ORDER_HAS_GNU_ASM > 0) && defined(__riscv)                                                               // | || [B.1.2] RLX_RV  ||
  __asm__ __volatile__(".insn i 0x0F, 0, x0, x0, 0x010" : : : "memory");                                             // | || [B.1.2] RLX_ZHP ||
#else                                                                                                                // | || [B.1.2] RLX_EL  ||
  omni_compiler_barrier();                                                                                           // | || [B.1.2] RLX_CB  ||
#endif                                                                                                               // | || [B.1.2] RLX_EN  ||
}                                                                                                                    // | || [B.1.2] END_RLX ||
/** @brief Freestanding acquire load of uint32_t without <stdatomic.h>; returns 0 on OMNI_NULL. */                   // | || [B.1.2] DOC_AL3 ||
OMNI_NODISCARD static inline uint32_t omni_atomic_load_acq_u32(const uint32_t *ptr) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_AL3  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] AL3_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AL3_HW  ||
  return __atomic_load_n(ptr, __ATOMIC_ACQUIRE);                                                                   // ==| || [B.1.2] AL3_RET ||
#else                                                                                                                // | || [B.1.2] AL3_EL  ||
  { uint32_t v = omni_read_once_u32(ptr); omni_compiler_barrier(); return v; }                                       // | || [B.1.2] AL3_FB  ||
#endif                                                                                                               // | || [B.1.2] AL3_EN  ||
}                                                                                                                    // | || [B.1.2] END_AL3 ||
/** @brief Freestanding release store of uint32_t without <stdatomic.h>; no-op on OMNI_NULL. */                      // | || [B.1.2] DOC_AS3 ||
static inline void omni_atomic_store_rel_u32(uint32_t *ptr, uint32_t val) OMNI_NOEXCEPT {                            // | || [B.1.2] FN_AS3  ||
  if (ptr == OMNI_NULL) { return; }                                                                                  // | || [B.1.2] AS3_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AS3_HW  ||
  __atomic_store_n(ptr, val, __ATOMIC_RELEASE);                                                                      // | || [B.1.2] AS3_ST  ||
#else                                                                                                                // | || [B.1.2] AS3_EL  ||
  omni_compiler_barrier(); omni_write_once_u32(ptr, val);                                                            // | || [B.1.2] AS3_FB  ||
#endif                                                                                                               // | || [B.1.2] AS3_EN  ||
}                                                                                                                    // | || [B.1.2] END_AS3 ||
/** @brief Freestanding acq_rel fetch-add of uint32_t returning previous value; 0 on OMNI_NULL. */                   // | || [B.1.2] DOC_AA3 ||
OMNI_NODISCARD static inline uint32_t                                                                                // | || [B.1.2] RT_AA3  ||
omni_atomic_fetch_add_acq_rel_u32(uint32_t *ptr, uint32_t delta) OMNI_NOEXCEPT {                                     // | || [B.1.2] FN_AA3  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] AA3_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AA3_HW  ||
  return __atomic_fetch_add(ptr, delta, __ATOMIC_ACQ_REL);                                                         // ==| || [B.1.2] AA3_RET ||
#else                                                                                                                // | || [B.1.2] AA3_EL  ||
  { uint32_t old = omni_read_once_u32(ptr); omni_write_once_u32(ptr, old + delta);                                   // | || [B.1.2] AA3_FB1 ||
    omni_compiler_barrier(); return old; }                                                                           // | || [B.1.2] AA3_FB2 ||
#endif                                                                                                               // | || [B.1.2] AA3_EN  ||
}                                                                                                                    // | || [B.1.2] END_AA3 ||
/** @brief Freestanding acq_rel fetch-or of uint32_t returning previous value; 0 on OMNI_NULL. */                    // | || [B.1.2] DOC_AO3 ||
OMNI_NODISCARD static inline uint32_t                                                                                // | || [B.1.2] RT_AO3  ||
omni_atomic_fetch_or_acq_rel_u32(uint32_t *ptr, uint32_t mask) OMNI_NOEXCEPT {                                       // | || [B.1.2] FN_AO3  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] AO3_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AO3_HW  ||
  return __atomic_fetch_or(ptr, mask, __ATOMIC_ACQ_REL);                                                           // ==| || [B.1.2] AO3_RET ||
#else                                                                                                                // | || [B.1.2] AO3_EL  ||
  { uint32_t old = omni_read_once_u32(ptr); omni_write_once_u32(ptr, old | mask);                                    // | || [B.1.2] AO3_FB1 ||
    omni_compiler_barrier(); return old; }                                                                           // | || [B.1.2] AO3_FB2 ||
#endif                                                                                                               // | || [B.1.2] AO3_EN  ||
}                                                                                                                    // | || [B.1.2] END_AO3 ||
/** @brief Freestanding acq_rel fetch-and of uint32_t returning previous value; 0 on OMNI_NULL. */                   // | || [B.1.2] DOC_AN3 ||
OMNI_NODISCARD static inline uint32_t                                                                                // | || [B.1.2] RT_AN3  ||
omni_atomic_fetch_and_acq_rel_u32(uint32_t *ptr, uint32_t mask) OMNI_NOEXCEPT {                                      // | || [B.1.2] FN_AN3  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] AN3_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AN3_HW  ||
  return __atomic_fetch_and(ptr, mask, __ATOMIC_ACQ_REL);                                                          // ==| || [B.1.2] AN3_RET ||
#else                                                                                                                // | || [B.1.2] AN3_EL  ||
  { uint32_t old = omni_read_once_u32(ptr); omni_write_once_u32(ptr, old & mask);                                    // | || [B.1.2] AN3_FB1 ||
    omni_compiler_barrier(); return old; }                                                                           // | || [B.1.2] AN3_FB2 ||
#endif                                                                                                               // | || [B.1.2] AN3_EN  ||
}                                                                                                                    // | || [B.1.2] END_AN3 ||
/** @brief Freestanding strong acq_rel CAS of uint32_t; returns false on any OMNI_NULL pointer. */                   // | || [B.1.2] DOC_AC3 ||
OMNI_NODISCARD static inline bool omni_atomic_cas_acq_rel_u32(                                                       // | || [B.1.2] FN_AC31 ||
    uint32_t *ptr, uint32_t *expected, uint32_t desired) OMNI_NOEXCEPT {                                             // | || [B.1.2] FN_AC32 ||
  if ((ptr == OMNI_NULL) || (expected == OMNI_NULL)) { return false; }                                               // | || [B.1.2] AC3_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AC3_HW  ||
  return __atomic_compare_exchange_n(                                                                                // | || [B.1.2] AC3_R1  ||
      ptr, expected, desired, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE);                                          // ==| || [B.1.2] AC3_RET ||
#else                                                                                                                // | || [B.1.2] AC3_EL  ||
  { uint32_t cur = omni_read_once_u32(ptr);                                                                          // | || [B.1.2] AC3_FB1 ||
    if (cur == *expected) {                                                                                          // | || [B.1.2] AC3_F2A ||
      omni_write_once_u32(ptr, desired); omni_compiler_barrier(); return true;                                       // | || [B.1.2] AC3_F2B ||
    }                                                                                                                // | || [B.1.2] AC3_F2C ||
    *expected = cur; omni_compiler_barrier(); return false; }                                                        // | || [B.1.2] AC3_FB3 ||
#endif                                                                                                               // | || [B.1.2] AC3_EN  ||
}                                                                                                                    // | || [B.1.2] END_AC3 ||
/** @brief Freestanding acquire load of uint64_t without <stdatomic.h>; returns 0 on OMNI_NULL. */                   // | || [B.1.2] DOC_AL6 ||
OMNI_NODISCARD static inline uint64_t omni_atomic_load_acq_u64(const uint64_t *ptr) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_AL6  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] AL6_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AL6_HW  ||
  return __atomic_load_n(ptr, __ATOMIC_ACQUIRE);                                                                   // ==| || [B.1.2] AL6_RET ||
#else                                                                                                                // | || [B.1.2] AL6_EL  ||
  { uint64_t v = omni_read_once_u64(ptr); omni_compiler_barrier(); return v; }                                       // | || [B.1.2] AL6_FB  ||
#endif                                                                                                               // | || [B.1.2] AL6_EN  ||
}                                                                                                                    // | || [B.1.2] END_AL6 ||
/** @brief Freestanding release store of uint64_t without <stdatomic.h>; no-op on OMNI_NULL. */                      // | || [B.1.2] DOC_AS6 ||
static inline void omni_atomic_store_rel_u64(uint64_t *ptr, uint64_t val) OMNI_NOEXCEPT {                            // | || [B.1.2] FN_AS6  ||
  if (ptr == OMNI_NULL) { return; }                                                                                  // | || [B.1.2] AS6_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AS6_HW  ||
  __atomic_store_n(ptr, val, __ATOMIC_RELEASE);                                                                      // | || [B.1.2] AS6_ST  ||
#else                                                                                                                // | || [B.1.2] AS6_EL  ||
  omni_compiler_barrier(); omni_write_once_u64(ptr, val);                                                            // | || [B.1.2] AS6_FB  ||
#endif                                                                                                               // | || [B.1.2] AS6_EN  ||
}                                                                                                                    // | || [B.1.2] END_AS6 ||
/** @brief Freestanding acq_rel fetch-add of uint64_t returning previous value; 0 on OMNI_NULL. */                   // | || [B.1.2] DOC_AA6 ||
OMNI_NODISCARD static inline uint64_t                                                                                // | || [B.1.2] RT_AA6  ||
omni_atomic_fetch_add_acq_rel_u64(uint64_t *ptr, uint64_t delta) OMNI_NOEXCEPT {                                     // | || [B.1.2] FN_AA6  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] AA6_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AA6_HW  ||
  return __atomic_fetch_add(ptr, delta, __ATOMIC_ACQ_REL);                                                         // ==| || [B.1.2] AA6_RET ||
#else                                                                                                                // | || [B.1.2] AA6_EL  ||
  { uint64_t old = omni_read_once_u64(ptr); omni_write_once_u64(ptr, old + delta);                                   // | || [B.1.2] AA6_FB1 ||
    omni_compiler_barrier(); return old; }                                                                           // | || [B.1.2] AA6_FB2 ||
#endif                                                                                                               // | || [B.1.2] AA6_EN  ||
}                                                                                                                    // | || [B.1.2] END_AA6 ||
/** @brief Freestanding acq_rel fetch-or of uint64_t returning previous value; 0 on OMNI_NULL. */                    // | || [B.1.2] DOC_AO6 ||
OMNI_NODISCARD static inline uint64_t                                                                                // | || [B.1.2] RT_AO6  ||
omni_atomic_fetch_or_acq_rel_u64(uint64_t *ptr, uint64_t mask) OMNI_NOEXCEPT {                                       // | || [B.1.2] FN_AO6  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] AO6_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AO6_HW  ||
  return __atomic_fetch_or(ptr, mask, __ATOMIC_ACQ_REL);                                                           // ==| || [B.1.2] AO6_RET ||
#else                                                                                                                // | || [B.1.2] AO6_EL  ||
  { uint64_t old = omni_read_once_u64(ptr); omni_write_once_u64(ptr, old | mask);                                    // | || [B.1.2] AO6_FB1 ||
    omni_compiler_barrier(); return old; }                                                                           // | || [B.1.2] AO6_FB2 ||
#endif                                                                                                               // | || [B.1.2] AO6_EN  ||
}                                                                                                                    // | || [B.1.2] END_AO6 ||
/** @brief Freestanding acq_rel fetch-and of uint64_t returning previous value; 0 on OMNI_NULL. */                   // | || [B.1.2] DOC_AN6 ||
OMNI_NODISCARD static inline uint64_t                                                                                // | || [B.1.2] RT_AN6  ||
omni_atomic_fetch_and_acq_rel_u64(uint64_t *ptr, uint64_t mask) OMNI_NOEXCEPT {                                      // | || [B.1.2] FN_AN6  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] AN6_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AN6_HW  ||
  return __atomic_fetch_and(ptr, mask, __ATOMIC_ACQ_REL);                                                          // ==| || [B.1.2] AN6_RET ||
#else                                                                                                                // | || [B.1.2] AN6_EL  ||
  { uint64_t old = omni_read_once_u64(ptr); omni_write_once_u64(ptr, old & mask);                                    // | || [B.1.2] AN6_FB1 ||
    omni_compiler_barrier(); return old; }                                                                           // | || [B.1.2] AN6_FB2 ||
#endif                                                                                                               // | || [B.1.2] AN6_EN  ||
}                                                                                                                    // | || [B.1.2] END_AN6 ||
/** @brief Freestanding strong acq_rel CAS of uint64_t; returns false on any OMNI_NULL pointer. */                   // | || [B.1.2] DOC_AC6 ||
OMNI_NODISCARD static inline bool omni_atomic_cas_acq_rel_u64(                                                       // | || [B.1.2] FN_AC61 ||
    uint64_t *ptr, uint64_t *expected, uint64_t desired) OMNI_NOEXCEPT {                                             // | || [B.1.2] FN_AC62 ||
  if ((ptr == OMNI_NULL) || (expected == OMNI_NULL)) { return false; }                                               // | || [B.1.2] AC6_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AC6_HW  ||
  return __atomic_compare_exchange_n(                                                                                // | || [B.1.2] AC6_R1  ||
      ptr, expected, desired, false, __ATOMIC_ACQ_REL, __ATOMIC_ACQUIRE);                                          // ==| || [B.1.2] AC6_RET ||
#else                                                                                                                // | || [B.1.2] AC6_EL  ||
  { uint64_t cur = omni_read_once_u64(ptr);                                                                          // | || [B.1.2] AC6_FB1 ||
    if (cur == *expected) {                                                                                          // | || [B.1.2] AC6_F2A ||
      omni_write_once_u64(ptr, desired); omni_compiler_barrier(); return true;                                       // | || [B.1.2] AC6_F2B ||
    }                                                                                                                // | || [B.1.2] AC6_F2C ||
    *expected = cur; omni_compiler_barrier(); return false; }                                                        // | || [B.1.2] AC6_FB3 ||
#endif                                                                                                               // | || [B.1.2] AC6_EN  ||
}                                                                                                                    // | || [B.1.2] END_AC6 ||
/** @brief Freestanding relaxed load of uint32_t without <stdatomic.h>; returns 0 on OMNI_NULL. */                   // | || [B.1.2] DOC_LR3 ||
OMNI_NODISCARD static inline uint32_t omni_atomic_load_rlx_u32(const uint32_t *ptr) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_LR3  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] LR3_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] LR3_HW  ||
  return __atomic_load_n(ptr, __ATOMIC_RELAXED);                                                                   // ==| || [B.1.2] LR3_RET ||
#else                                                                                                                // | || [B.1.2] LR3_EL  ||
  return omni_read_once_u32(ptr);                                                                                  // ==| || [B.1.2] LR3_FB  ||
#endif                                                                                                               // | || [B.1.2] LR3_EN  ||
}                                                                                                                    // | || [B.1.2] END_LR3 ||
/** @brief Freestanding relaxed store of uint32_t without <stdatomic.h>; no-op on OMNI_NULL. */                      // | || [B.1.2] DOC_SR3 ||
static inline void omni_atomic_store_rlx_u32(uint32_t *ptr, uint32_t val) OMNI_NOEXCEPT {                            // | || [B.1.2] FN_SR3  ||
  if (ptr == OMNI_NULL) { return; }                                                                                  // | || [B.1.2] SR3_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] SR3_HW  ||
  __atomic_store_n(ptr, val, __ATOMIC_RELAXED);                                                                      // | || [B.1.2] SR3_ST  ||
#else                                                                                                                // | || [B.1.2] SR3_EL  ||
  omni_write_once_u32(ptr, val);                                                                                     // | || [B.1.2] SR3_FB  ||
#endif                                                                                                               // | || [B.1.2] SR3_EN  ||
}                                                                                                                    // | || [B.1.2] END_SR3 ||
/** @brief Freestanding acq_rel atomic exchange of uint32_t returning previous value; 0 on NULL. */                  // | || [B.1.2] DOC_AX3 ||
OMNI_NODISCARD static inline uint32_t                                                                                // | || [B.1.2] RT_AX3  ||
omni_atomic_exchange_acq_rel_u32(uint32_t *ptr, uint32_t val) OMNI_NOEXCEPT {                                        // | || [B.1.2] FN_AX3  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] AX3_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AX3_HW  ||
  return __atomic_exchange_n(ptr, val, __ATOMIC_ACQ_REL);                                                          // ==| || [B.1.2] AX3_RET ||
#else                                                                                                                // | || [B.1.2] AX3_EL  ||
  { uint32_t old = omni_read_once_u32(ptr); omni_write_once_u32(ptr, val);                                           // | || [B.1.2] AX3_FB1 ||
    omni_compiler_barrier(); return old; }                                                                           // | || [B.1.2] AX3_FB2 ||
#endif                                                                                                               // | || [B.1.2] AX3_EN  ||
}                                                                                                                    // | || [B.1.2] END_AX3 ||
/** @brief Freestanding relaxed load of uint64_t without <stdatomic.h>; returns 0 on OMNI_NULL. */                   // | || [B.1.2] DOC_LR6 ||
OMNI_NODISCARD static inline uint64_t omni_atomic_load_rlx_u64(const uint64_t *ptr) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_LR6  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] LR6_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] LR6_HW  ||
  return __atomic_load_n(ptr, __ATOMIC_RELAXED);                                                                   // ==| || [B.1.2] LR6_RET ||
#else                                                                                                                // | || [B.1.2] LR6_EL  ||
  return omni_read_once_u64(ptr);                                                                                  // ==| || [B.1.2] LR6_FB  ||
#endif                                                                                                               // | || [B.1.2] LR6_EN  ||
}                                                                                                                    // | || [B.1.2] END_LR6 ||
/** @brief Freestanding relaxed store of uint64_t without <stdatomic.h>; no-op on OMNI_NULL. */                      // | || [B.1.2] DOC_SR6 ||
static inline void omni_atomic_store_rlx_u64(uint64_t *ptr, uint64_t val) OMNI_NOEXCEPT {                            // | || [B.1.2] FN_SR6  ||
  if (ptr == OMNI_NULL) { return; }                                                                                  // | || [B.1.2] SR6_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] SR6_HW  ||
  __atomic_store_n(ptr, val, __ATOMIC_RELAXED);                                                                      // | || [B.1.2] SR6_ST  ||
#else                                                                                                                // | || [B.1.2] SR6_EL  ||
  omni_write_once_u64(ptr, val);                                                                                     // | || [B.1.2] SR6_FB  ||
#endif                                                                                                               // | || [B.1.2] SR6_EN  ||
}                                                                                                                    // | || [B.1.2] END_SR6 ||
/** @brief Freestanding acq_rel atomic exchange of uint64_t returning previous value; 0 on NULL. */                  // | || [B.1.2] DOC_AX6 ||
OMNI_NODISCARD static inline uint64_t                                                                                // | || [B.1.2] RT_AX6  ||
omni_atomic_exchange_acq_rel_u64(uint64_t *ptr, uint64_t val) OMNI_NOEXCEPT {                                        // | || [B.1.2] FN_AX6  ||
  if (ptr == OMNI_NULL) { return 0U; }                                                                               // | || [B.1.2] AX6_NUL ||
#if (OMNI_ORDER_HAS_ATOMIC_OPS > 0)                                                                                  // | || [B.1.2] AX6_HW  ||
  return __atomic_exchange_n(ptr, val, __ATOMIC_ACQ_REL);                                                          // ==| || [B.1.2] AX6_RET ||
#else                                                                                                                // | || [B.1.2] AX6_EL  ||
  { uint64_t old = omni_read_once_u64(ptr); omni_write_once_u64(ptr, val);                                           // | || [B.1.2] AX6_FB1 ||
    omni_compiler_barrier(); return old; }                                                                           // | || [B.1.2] AX6_FB2 ||
#endif                                                                                                               // | || [B.1.2] AX6_EN  ||
}                                                                                                                    // | || [B.1.2] END_AX6 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Stack-Only 8B Ordering Policy Validator & Atomic Resolver | Z=0 POLICY SURFACE ]------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Validates 8B ordering policy cards & resolves provenance into non-aliasing OMNI_RESTRICT sinks.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods triad.h 4-Signal Quad: disarming 0x08 COMPILER_FENCE halts (-2) with zero sink mutation.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks void/fence-lock first (-2), corridor/strict/pad second (-1), then writes sinks.        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Only 8B Ordering Policy Validator & Validate-Before-Write Atomic Resolver ]------------------ | || [B.2.1] RESOLVE ||
/** @brief Validate 8B order card: +1 PROCEED, -1 ROLLBACK (skew/strict/pad), -2 HALT (no 0x08). */                  // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [B.2.1] RET_VAL ||
omni_order_validate_cfg(const omnicode_order_cfg_t *cfg) OMNI_NOEXCEPT {                                             // | || [B.2.1] FN_VAL  ||
  unsigned int mmask;                                                                                                // | || [B.2.1] VAR_MM  ||
  unsigned int cfence_bit;                                                                                           // | || [B.2.1] VAR_CF  ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_ORDER_ROLLBACK);                                                              // | || [B.2.1] NUL_THW ||
  mmask = (unsigned int)cfg->mode_mask;                                                                              // | || [B.2.1] GET_MM  ||
  cfence_bit = (unsigned int)OMNI_ORDER_MODE_COMPILER_FENCE;                                                         // | || [B.2.1] GET_CF  ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_ORDER_VOID_REV32)                                  // | || [B.2.1] HL_1    ||
      && (cfg->mode_mask != 0U) && (cfg->mode_mask != OMNI_ORDER_VOID_U16)                                           // | || [B.2.1] HL_2    ||
      && (cfg->strict_hw_fence != OMNI_ORDER_VOID_U8)                                                                // | || [B.2.1] HL_3    ||
      && (cfg->reserved_pad != OMNI_ORDER_VOID_U8)                                                                   // | || [B.2.1] HL_4    ||
      && ((mmask & cfence_bit) != 0U);                                                                               // | || [B.2.1] HL_5    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_ORDER_HALT);                                                                      // | || [B.2.1] HLT_GT  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.1] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_ORDER_INTERFACE_REV)                                                       // | || [B.2.1] REV_CHK ||
          || (mmask > (unsigned int)OMNI_ORDER_MODE_ALL)                                                             // | || [B.2.1] MM_CHK  ||
          || (cfg->strict_hw_fence > (uint8_t)OMNI_ORDER_STRICT_MAX)                                                 // | || [B.2.1] STR_CHK ||
          || (cfg->reserved_pad != 0U),                                                                              // | || [B.2.1] PAD_CHK ||
      OMNI_ORDER_ROLLBACK);                                                                                          // | || [B.2.1] BAD_THW ||
  return OMNI_ORDER_PROCEED;                                                                                       // ==| || [B.2.1] OK_RET  ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
/** @brief Return true iff src is a legal 2-bit order provenance tag in {0,1,2,3}. */                                // | || [B.2.1] DOC_SVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RT_SVL  ||
omni_order_source_is_valid(omnicode_order_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.1] FN_SVL  ||
  return ((unsigned int)src <= (unsigned int)OMNI_ORDER_SRC_CONFIG_DATA);                                          // ==| || [B.2.1] SVL_RET ||
}                                                                                                                    // | || [B.2.1] END_SVL ||
/** @brief Return true iff src is pure in-file fallback (SRC_FALLBACK == 0). */                                      // | || [B.2.1] DOC_SFB ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RT_SFB  ||
omni_order_source_is_fallback(omnicode_order_source_t src) OMNI_NOEXCEPT {                                           // | || [B.2.1] FN_SFB  ||
  return (src == OMNI_ORDER_SRC_FALLBACK);                                                                         // ==| || [B.2.1] SFB_RET ||
}                                                                                                                    // | || [B.2.1] END_SFB ||
/** @brief Return true iff src carries config/ provenance (bit 0: SRC_CONFIG or SRC_CONFIG_DATA). */                 // | || [B.2.1] DOC_SCG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RT_SCG  ||
omni_order_source_has_config(omnicode_order_source_t src) OMNI_NOEXCEPT {                                            // | || [B.2.1] FN_SCG  ||
  return omni_order_source_is_valid(src)                                                                             // | || [B.2.1] SCG_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_ORDER_SRC_CONFIG)) != 0U);                                    // ==| || [B.2.1] SCG_RET ||
}                                                                                                                    // | || [B.2.1] END_SCG ||
/** @brief Return true iff src carries data/ provenance (bit 1: SRC_DATA or SRC_CONFIG_DATA). */                     // | || [B.2.1] DOC_SDT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RT_SDT  ||
omni_order_source_has_data(omnicode_order_source_t src) OMNI_NOEXCEPT {                                              // | || [B.2.1] FN_SDT  ||
  return omni_order_source_is_valid(src)                                                                             // | || [B.2.1] SDT_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_ORDER_SRC_DATA)) != 0U);                                      // ==| || [B.2.1] SDT_RET ||
}                                                                                                                    // | || [B.2.1] END_SDT ||
/** @brief Return active compiled default Leaf 3B ordering policy card reflecting O.4.1/O.4.2. */                    // | || [B.2.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_order_cfg_t omni_order_default_cfg(void) OMNI_NOEXCEPT {                       // | || [B.2.1] FN_DCF  ||
  const omnicode_order_cfg_t cfg = OMNI_ORDER_DEFAULT_CFG;                                                           // | || [B.2.1] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.1] DCF_RET ||
}                                                                                                                    // | || [B.2.1] END_DCF ||
/** @brief Return pure un-overridden in-file fallback Leaf 3B ordering policy card (0x0F, hw=0). */                  // | || [B.2.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_order_cfg_t omni_order_fallback_cfg(void) OMNI_NOEXCEPT {                      // | || [B.2.1] FN_FCF  ||
  const omnicode_order_cfg_t cfg = OMNI_ORDER_FALLBACK_CFG;                                                          // | || [B.2.1] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [B.2.1] FCF_RET ||
}                                                                                                                    // | || [B.2.1] END_FCF ||
/** @brief Resolve Leaf 3B ordering policy card and explicit 2-bit provenance into stack sinks. */                   // | || [B.2.1] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_order_status omni_order_resolve_cfg_from(                                 // | || [B.2.1] FN_RF1  ||
    const omnicode_order_cfg_t *raw_cfg,                                                                             // | || [B.2.1] PF_RAW  ||
    omnicode_order_source_t caller_src,                                                                              // | || [B.2.1] PF_CSRC ||
    omnicode_order_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.1] PF_OUT  ||
    omnicode_order_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.1] PF_SRC  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FNF_BDY ||
  const omnicode_order_cfg_t def_cfg = OMNI_ORDER_DEFAULT_CFG;                                                       // | || [B.2.1] DEF_CFG ||
  const bool injected = (OMNI_ORDER_CFG_INJECTED > 0);                                                               // | || [B.2.1] INJ_FLG ||
  const bool has_hw = (OMNI_ORDER_HAS_ATOMIC_FENCE > 0);                                                             // | || [B.2.1] HAS_HW  ||
  const unsigned int full_m = (unsigned int)OMNI_ORDER_MODE_ALL;                                                     // | || [B.2.1] FULL_M  ||
  enum omnicode_order_status v_st;                                                                                   // | || [B.2.1] VAR_VST ||
  omnicode_order_source_t eff_src;                                                                                   // | || [B.2.1] EFF_SRC ||
  unsigned int req_m;                                                                                                // | || [B.2.1] VAR_RM  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.2.1] SNK_W1  ||
      (raw_cfg == OMNI_NULL) || (omni_order_validate_cfg(raw_cfg) != OMNI_ORDER_HALT),                               // | || [B.2.1] SNK_W2  ||
      OMNI_ORDER_HALT);                                                                                              // | || [B.2.1] SNK_W3  ||
  OMNI_THROW_IF((out_cfg == OMNI_NULL) || !omni_order_source_is_valid(caller_src),                                   // | || [B.2.1] SINK_R1 ||
      OMNI_ORDER_ROLLBACK);                                                                                          // | || [B.2.1] SINK_RB ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.1] FLB_IF  ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.1] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.1] FLB_SR1 ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_ORDER_SRC_CONFIG, OMNI_ORDER_SRC_FALLBACK);                            // | || [B.2.1] FLB_SR2 ||
    }                                                                                                                // | || [B.2.1] FLB_SR3 ||
    return OMNI_ORDER_AWAIT;                                                                                       // ==| || [B.2.1] FLB_AWT ||
  }                                                                                                                  // | || [B.2.1] FLB_EN  ||
  v_st = omni_order_validate_cfg(raw_cfg);                                                                           // | || [B.2.1] RUN_VAL ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_ORDER_HALT, OMNI_ORDER_HALT);                                                      // | || [B.2.1] VAL_HLT ||
  OMNI_THROW_IF(v_st != OMNI_ORDER_PROCEED, v_st);                                                                   // | || [B.2.1] VAL_THW ||
  req_m = (unsigned int)raw_cfg->mode_mask;                                                                          // | || [B.2.1] GET_RM  ||
  OMNI_THROW_IF(req_m > full_m, OMNI_ORDER_ROLLBACK);                                                                // | || [B.2.1] OVR_M   ||
  OMNI_THROW_IF((raw_cfg->strict_hw_fence != 0U) && !has_hw, OMNI_ORDER_ROLLBACK);                                   // | || [B.2.1] STR_CHK ||
  eff_src = omni_order_source_is_fallback(caller_src) ? OMNI_ORDER_SRC_DATA : caller_src;                            // | || [B.2.1] NRM_SRC ||
  *out_cfg = *raw_cfg;                                                                                               // | || [B.2.1] WRT_CFG ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.1] SRC_IF  ||
    *out_src = eff_src;                                                                                              // | || [B.2.1] SRC_DAT ||
  }                                                                                                                  // | || [B.2.1] SRC_EN  ||
  if (omni_order_source_has_config(eff_src)) {                                                                       // | || [B.2.1] CFG_IF  ||
    return OMNI_ORDER_AWAIT;                                                                                         // | || [B.2.1] CFG_AWT ||
  }                                                                                                                  // | || [B.2.1] CFG_EN  ||
  OMNI_CLEAR_IF((req_m == full_m) && has_hw, OMNI_ORDER_PROCEED);                                                    // | || [B.2.1] CLR_OUT ||
  return OMNI_ORDER_AWAIT;                                                                                         // ==| || [B.2.1] T4_AWT  ||
}                                                                                                                    // | || [B.2.1] END_RF  ||
/** @brief Resolve Leaf 3B ordering policy card assuming SRC_DATA for raw_cfg. */                                    // | || [B.2.1] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_order_status omni_order_resolve_cfg(                                      // | || [B.2.1] FN_RES1 ||
    const omnicode_order_cfg_t *raw_cfg,                                                                             // | || [B.2.1] P_RAW   ||
    omnicode_order_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.1] P_OUT   ||
    omnicode_order_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.1] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_BODY ||
  return omni_order_resolve_cfg_from(raw_cfg, OMNI_ORDER_SRC_DATA, out_cfg, out_src);                              // ==| || [B.2.1] RES_DLG ||
}                                                                                                                    // | || [B.2.1] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Monotone T4 Meet, Live Fence Gate & Protocol Selector | Z=0 DISPATCH SURFACE ]----------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Exposes monotone t4_meet, live eval_fence gate & pure stack-only protocol_status selector.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates hw fence (+1), compiler-only fallback (0) & invalid memory order (-1) with zero UB.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.1 omni_memory_fence & B.2 resolver into pure header-only inline helpers.           | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet Semilattice, Live Fence Evaluator & Pure Protocol Selector ]------------------------------- | || [B.3.1] SELECT  ||
/** @brief Combine two T4 ordering states via meet-semilattice (-2 < -1 < 0 < +1). */                                // | || [B.3.1] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [B.3.1] RET_MET ||
omni_order_t4_meet(enum omnicode_order_status a, enum omnicode_order_status b) OMNI_NOEXCEPT {                       // | || [B.3.1] FN_MET  ||
  if (((int)a <= (int)OMNI_ORDER_HALT) || ((int)b <= (int)OMNI_ORDER_HALT)) {                                        // | || [B.3.1] MT_HLT  ||
    return OMNI_ORDER_HALT;                                                                                          // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_ORDER_ROLLBACK) || ((int)b == (int)OMNI_ORDER_ROLLBACK)) {                                // | || [B.3.1] MT_RBK  ||
    return OMNI_ORDER_ROLLBACK;                                                                                      // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_ORDER_AWAIT) || ((int)b == (int)OMNI_ORDER_AWAIT)) {                                      // | || [B.3.1] MT_AWT  ||
    return OMNI_ORDER_AWAIT;                                                                                         // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_ORDER_PROCEED;                                                                                       // ==| || [B.3.1] MET_MIN ||
}                                                                                                                    // | || [B.3.1] END_MET ||
/** @brief Evaluate memory order token & execute fence: +1 hw fence, 0 compiler fallback, -1 bad. */                 // | || [B.3.1] DOC_EVL ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [B.3.1] RET_EVL ||
omni_order_eval_fence(uint8_t ord) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] FN_EVL  ||
  OMNI_THROW_IF(!omni_order_is_valid_memorder(ord), OMNI_ORDER_ROLLBACK);                                            // | || [B.3.1] EVL_THW ||
  return omni_memory_fence(ord);                                                                                   // ==| || [B.3.1] EVL_RUN ||
}                                                                                                                    // | || [B.3.1] END_EVL ||
/** @brief Evaluate pure quad-state T4 order status (+1/0/-1/-2) over optional policy cfg card. */                   // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [B.3.1] RET_PRO ||
omni_order_protocol_status(const omnicode_order_cfg_t *cfg) OMNI_NOEXCEPT {                                          // | || [B.3.1] FN_PRO  ||
  omnicode_order_cfg_t resolved;                                                                                     // | || [B.3.1] CFG_LOC ||
  omnicode_order_source_t src;                                                                                       // | || [B.3.1] SRC_LOC ||
  return omni_order_resolve_cfg(cfg, &resolved, &src);                                                             // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps hardware register reads, memory wipes, and spin-waits running in strict order    : || [B.4] HUMAN     ||
// ||   :   without letting optimizing compilers delete wipes or inject timing branches on secret bytes.                : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space lowering compiler barrier, OMNI_NULL-safe READ/WRITE_ONCE  : || [B.4] ENGINE    ||
// ||   :   u8..u64, value launder, memory_fence (0,2..5), arch cpu_relax & atomic OMNI_RESTRICT policy over triad.h.   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Order 4x4 State Bench     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Order 4x4 State Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 3B T4 bench (domain=prelude | subsystems=3). | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 9 OMNI_STATIC_ASSERT pins & sec1_always_pass (0x07 independent of width). | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : Fault-inversion (-1 rollback vs -2 no-fence), volatile I/O & self_audit.  | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    Live Relations: OMNI_TRIPWIRE & single-pass triad_gate_core_ over order provenance.       | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : Memorder 0..6 edges, t4_meet laws, bytes.h/flight_recorder seam & DAR_MAP.| || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : CPI-<->-SI transducers, macro_clarity(), audit_verdict() & Proof Sheet.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).      | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI, Memorder & Fence Lock Pins) | Z=0 ALWAYS_PASS ]----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 zero-cost OMNI_STATIC_ASSERT calipers + sec1_always_pass() over 0x07 baton & 0x08 barrier.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken Rev 5, disarmed 0x08 COMPILER_FENCE, or Leaf 0..2 fracture halts at compile/t0.          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 lowers across C99..C23 & C++11..23; A.1.2 checks 0x07 (never width.h) to preserve 0x17 DAG.   | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 static pins + Leaf 0..2 batons + 0x08 fence lock) | 0=AWAIT (O.4.1 injected hold)    | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (mode/strict corridor skew) | NULL=HALT (Leaf 0..2 unready, Rev 5 or disarmed 0x08)    | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time Rev 5, Ordering Modes, Memorder, Baton, POD & Twin-Rail Calipers ]--------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] REV_OPN ||
    (OMNI_ORDER_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_PRELUDE_ORDER_REV == OMNI_U_CONST(5)),                    // | || [A.1.1] REV_A   ||
    prelude_order_rev_pin, "Floor 0 Leaf 3B order must preserve Rev 5 ABI parity"                                    // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] TYP_OPN ||
    (sizeof(uint8_t) == 1U) && (sizeof(uint16_t) == 2U)                                                              // | || [A.1.1] TYP_A   ||
        && (sizeof(uint32_t) == 4U) && (sizeof(uint64_t) == 8U),                                                     // | || [A.1.1] TYP_B   ||
    prelude_order_io_widths_pin, "READ/WRITE_ONCE scalar widths u8/u16/u32/u64 must equal 1/2/4/8B"                  // | || [A.1.1] TYP_MSG ||
);                                                                                                                 // ==| || [A.1.1] TYP_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] MOD_OPN ||
    (OMNI_ORDER_MODE_ONCE_IO == OMNI_U_CONST(1)) && (OMNI_ORDER_MODE_CPU_RELAX == OMNI_U_CONST(2))                   // | || [A.1.1] MOD_A   ||
        && (OMNI_ORDER_MODE_HW_FENCE == OMNI_U_CONST(4))                                                             // | || [A.1.1] MOD_B   ||
        && (OMNI_ORDER_MODE_COMPILER_FENCE == OMNI_U_CONST(8))                                                       // | || [A.1.1] MOD_C   ||
        && (OMNI_ORDER_MODE_ALL == OMNI_U_CONST(15)),                                                                // | || [A.1.1] MOD_D   ||
    prelude_order_modes_pin, "Ordering mode bits 0x01..0x08 and 0x0F mask must stay pinned"                          // | || [A.1.1] MOD_MSG ||
);                                                                                                                 // ==| || [A.1.1] MOD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] DFM_OPN ||
    ((OMNI_ORDER_DEF_MODE & OMNI_ORDER_MODE_COMPILER_FENCE) != OMNI_U_CONST(0))                                      // | || [A.1.1] DFM_A   ||
        && (OMNI_ORDER_DEF_MODE <= OMNI_ORDER_MODE_ALL),                                                             // | || [A.1.1] DFM_B   ||
    prelude_order_def_mode_pin, "OMNI_ORDER_DEF_MODE must keep 0x08 COMPILER_FENCE inside 0x0F"                      // | || [A.1.1] DFM_MSG ||
);                                                                                                                 // ==| || [A.1.1] DFM_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] ORD_OPN ||
    (OMNI_MEMORDER_RELAXED == 0) && (OMNI_MEMORDER_ACQUIRE == 2) && (OMNI_MEMORDER_RELEASE == 3)                     // | || [A.1.1] ORD_A   ||
        && (OMNI_MEMORDER_ACQ_REL == 4) && (OMNI_MEMORDER_SEQ_CST == 5),                                             // | || [A.1.1] ORD_B   ||
    prelude_order_memorder_pin, "Memory ordering tokens 0,2,3,4,5 must match C11/C++11 layout"                       // | || [A.1.1] ORD_MSG ||
);                                                                                                                 // ==| || [A.1.1] ORD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] STR_OPN ||
    (OMNI_ORDER_STRICT_MAX == OMNI_U_CONST(1))                                                                       // | || [A.1.1] STR_A   ||
        && (OMNI_ORDER_STRICT_HW_FENCE <= OMNI_ORDER_STRICT_MAX),                                                    // | || [A.1.1] STR_B   ||
    prelude_order_strict_pin, "OMNI_ORDER_STRICT_HW_FENCE must stay bounded inside 0..1 corridor"                    // | || [A.1.1] STR_MSG ||
);                                                                                                                 // ==| || [A.1.1] STR_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] POD_OPN ||
    (OMNI_ORDER_BATON_BIT == OMNI_U_CONST(16)) && (OMNI_ORDER_UPSTREAM_MASK == OMNI_U_CONST(7))                      // | || [A.1.1] POD_A   ||
        && (OMNI_ORDER_CUMULATIVE_MASK == OMNI_U_CONST(23))                                                          // | || [A.1.1] POD_B   ||
        && (sizeof(omnicode_order_cfg_t) == OMNI_ORDER_CFG_BYTES)                                                    // | || [A.1.1] POD_C   ||
        && (sizeof(omnicode_order_flight_card_t) == OMNI_ORDER_FLIGHT_CARD_BYTES),                                   // | || [A.1.1] POD_D   ||
    order_pod_baton_pin, "Leaf 3B baton 0x10 over 0x07=0x17 and 8B/20B POD sizes must hold"                          // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_ORDER_HALT == -2) && (OMNI_ORDER_ROLLBACK == -1)                                                           // | || [A.1.1] SI_NEG  ||
        && (OMNI_ORDER_AWAIT == 0) && (OMNI_ORDER_PROCEED == 1),                                                     // | || [A.1.1] SI_POS  ||
    prelude_order_si_lattice_pin, "-SI T4 lattice order (-2 < -1 < 0 < +1) must stay pinned"                         // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_ORDER_CPI_TRIP == -2) && (OMNI_ORDER_CPI_THROW == -1)                                                      // | || [A.1.1] CPI_NEG ||
        && (OMNI_ORDER_CPI_CATCH == 0) && (OMNI_ORDER_CPI_CLEAR == 1),                                               // | || [A.1.1] CPI_POS ||
    prelude_order_cpi_lattice_pin, "CPI- quad lattice order (-2 < -1 < 0 < +1) must stay pinned"                     // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
// || | ---[ A.1.2: Section 1 Always-Pass Intake & Upstream Leaf 0..2 Baton Evaluator (0x17 Branch) ]------------------ | || [A.1.2] SEC1_EV ||
/** @brief Check Section 1 Leaf 3B health, 0x07 batons (no width dep) & 0x08 fence lock. */                          // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [A.1.2] RET_S1  ||
omni_order_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                             // | || [A.1.2] FN_S1   ||
  const uint32_t rev = (uint32_t)OMNI_PRELUDE_ORDER_REV;                                                             // | || [A.1.2] S1_REV  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [A.1.2] S1_DIA  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [A.1.2] S1_ATR  ||
  const uint32_t trd_seal = (uint32_t)OMNI_PRELUDE_TRIAD_SEALED;                                                     // | || [A.1.2] S1_TRD  ||
  const unsigned int def_m = (unsigned int)OMNI_ORDER_DEF_MODE;                                                      // | || [A.1.2] S1_DFM  ||
  const unsigned int cfn_b = (unsigned int)OMNI_ORDER_MODE_COMPILER_FENCE;                                           // | || [A.1.2] S1_CFN  ||
  const uint8_t strict_v = (uint8_t)OMNI_ORDER_STRICT_HW_FENCE;                                                      // | || [A.1.2] S1_STR  ||
  const bool injected = (OMNI_ORDER_CFG_INJECTED > 0);                                                               // | || [A.1.2] S1_INJ  ||
  const bool base_ok = (dia_seal != 0U) && (atr_seal != 0U) && (trd_seal != 0U)                                      // | || [A.1.2] S1_BS1  ||
      && (rev == (uint32_t)OMNI_ORDER_AXIOM_REV) && ((def_m & cfn_b) != 0U);                                         // | || [A.1.2] S1_BS2  ||
  const bool ord_bad = (def_m > (unsigned int)OMNI_ORDER_MODE_ALL)                                                   // | || [A.1.2] S1_OR1  ||
      || (strict_v > (uint8_t)OMNI_ORDER_STRICT_MAX);                                                                // | || [A.1.2] S1_OR2  ||
  OMNI_TRIPWIRE_GATE(base_ok, OMNI_ORDER_HALT);                                                                      // | || [A.1.2] S1_HLT  ||
  OMNI_THROW_IF(ord_bad, OMNI_ORDER_ROLLBACK);                                                                       // | || [A.1.2] S1_RBK  ||
  OMNI_CLEAR_IF(!injected || allow_injected_proceed, OMNI_ORDER_PROCEED);                                            // | || [A.1.2] S1_CLR  ||
  return OMNI_ORDER_AWAIT;                                                                                         // ==| || [A.1.2] S1_AWT  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, Volatile I/O & Barrier Audit) | Z=0 NEVER_FAIL ]---+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void/no-fence/poison (-2) & null/rev/5-bit/strict/pad/bad-ord (-1) + tests READ/WRITE_ONCE. | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves disarming 0x08 barrier halts, bad memorders rollback, NULL I/O stays safe & sinks untainted. | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only sec2_never_fail(), self_audit() & legacy omni_prelude_order_self_audit().     | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (HALT==-2, ROLLBACK==-1, volatile I/O, launder & sinks clean) | 0=AWAIT (OMNI_NULL->0)  | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (fault class or helper skew) | NULL=HALT (no-fence/poison passed >=0 or mutated sink)  | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault Inversion, READ/WRITE_ONCE u8..64, Launder, Fence & Legacy Bridge ]--------------- | || [A.2.1] AUDIT   ||
/** @brief Probe -2 HALT vs -1 ROLLBACK, READ/WRITE_ONCE, launder, fences & relax. @return T4. */                    // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [A.2.1] RET_S2  ||
omni_order_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2   ||
  const omnicode_order_cfg_t seed = OMNI_ORDER_DEFAULT_CFG;                                                          // | || [A.2.1] SEED    ||
  const uint32_t rev5 = (uint32_t)OMNI_ORDER_AXIOM_REV;                                                              // | || [A.2.1] REV5    ||
  const uint64_t vec64 = (OMNI_ORDER_VEC_U64_HI << OMNI_ORDER_HALF64_SHIFT) | OMNI_ORDER_VEC_U64_LO;                 // | || [A.2.1] VEC64   ||
  omnicode_order_cfg_t guard_cfg = seed;                                                                             // | || [A.2.1] GRD_CF  ||
  omnicode_order_cfg_t tmp_cfg = seed;                                                                               // | || [A.2.1] TMP_CF  ||
  omnicode_order_source_t guard_src = OMNI_ORDER_SRC_DATA;                                                           // | || [A.2.1] GRD_SR  ||
  omnicode_order_cfg_t zero_void;                                                                                    // | || [A.2.1] ZV_DCL  ||
  omnicode_order_cfg_t no_fence;                                                                                     // | || [A.2.1] NF_DCL  ||
  omnicode_order_cfg_t poison_cfg;                                                                                   // | || [A.2.1] PS_DCL  ||
  omnicode_order_cfg_t stale_cfg;                                                                                    // | || [A.2.1] ST_DCL  ||
  omnicode_order_cfg_t over_mode;                                                                                    // | || [A.2.1] OM_DCL  ||
  omnicode_order_cfg_t bad_strict;                                                                                   // | || [A.2.1] BS_DCL  ||
  omnicode_order_cfg_t bad_pad;                                                                                      // | || [A.2.1] BP_DCL  ||
  uint8_t slot8 = 0U;                                                                                                // | || [A.2.1] SL8     ||
  uint16_t slot16 = 0U;                                                                                              // | || [A.2.1] SL16    ||
  uint32_t slot32 = 0U;                                                                                              // | || [A.2.1] SL32    ||
  uint64_t slot64 = 0U;                                                                                              // | || [A.2.1] SL64    ||
  enum omnicode_order_status h1;                                                                                     // | || [A.2.1] H1_VAR  ||
  enum omnicode_order_status h2;                                                                                     // | || [A.2.1] H2_VAR  ||
  enum omnicode_order_status h3;                                                                                     // | || [A.2.1] H3_VAR  ||
  enum omnicode_order_status h4;                                                                                     // | || [A.2.1] H4_VAR  ||
  bool rbk_ok;                                                                                                       // | || [A.2.1] RBK_OK  ||
  bool opt_ok;                                                                                                       // | || [A.2.1] OPT_OK  ||
  bool io_ok;                                                                                                        // | || [A.2.1] IO_OK   ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  zero_void.version_tag = 0U; zero_void.mode_mask = 0U;                                                              // | || [A.2.1] ZV_S1   ||
  zero_void.strict_hw_fence = 0U; zero_void.reserved_pad = 0U;                                                       // | || [A.2.1] ZV_S2   ||
  no_fence.version_tag = rev5; no_fence.mode_mask = OMNI_ORDER_NO_FENCE_MASK7;                                       // | || [A.2.1] NF_S1   ||
  no_fence.strict_hw_fence = 0U; no_fence.reserved_pad = 0U;                                                         // | || [A.2.1] NF_S2   ||
  poison_cfg.version_tag = OMNI_ORDER_VOID_REV32; poison_cfg.mode_mask = seed.mode_mask;                             // | || [A.2.1] PS_S1   ||
  poison_cfg.strict_hw_fence = 0U; poison_cfg.reserved_pad = 0U;                                                     // | || [A.2.1] PS_S2   ||
  stale_cfg.version_tag = OMNI_ORDER_STALE_REV4; stale_cfg.mode_mask = seed.mode_mask;                               // | || [A.2.1] ST_S1   ||
  stale_cfg.strict_hw_fence = 0U; stale_cfg.reserved_pad = 0U;                                                       // | || [A.2.1] ST_S2   ||
  over_mode.version_tag = rev5; over_mode.mode_mask = OMNI_ORDER_OVER_MODE31;                                        // | || [A.2.1] OM_S1   ||
  over_mode.strict_hw_fence = 0U; over_mode.reserved_pad = 0U;                                                       // | || [A.2.1] OM_S2   ||
  bad_strict.version_tag = rev5; bad_strict.mode_mask = seed.mode_mask;                                              // | || [A.2.1] BS_S1   ||
  bad_strict.strict_hw_fence = OMNI_ORDER_BAD_STRICT2; bad_strict.reserved_pad = 0U;                                 // | || [A.2.1] BS_S2   ||
  bad_pad.version_tag = rev5; bad_pad.mode_mask = seed.mode_mask;                                                    // | || [A.2.1] BP_S1   ||
  bad_pad.strict_hw_fence = 0U; bad_pad.reserved_pad = OMNI_ORDER_BAD_PAD1;                                          // | || [A.2.1] BP_S2   ||
  h1 = omni_order_validate_cfg(&zero_void);                                                                          // | || [A.2.1] RUN_H1  ||
  h2 = omni_order_resolve_cfg(&no_fence, &guard_cfg, &guard_src);                                                    // | || [A.2.1] RUN_H2  ||
  h3 = omni_order_protocol_status(&poison_cfg);                                                                      // | || [A.2.1] RUN_H3  ||
  h4 = omni_order_resolve_cfg(&no_fence, OMNI_NULL, &guard_src);                                                     // | || [A.2.1] RUN_H4  ||
  rbk_ok = (omni_order_validate_cfg(OMNI_NULL) == OMNI_ORDER_ROLLBACK)                                               // | || [A.2.1] RBK_1   ||
      && (omni_order_resolve_cfg(OMNI_NULL, OMNI_NULL, &guard_src) == OMNI_ORDER_ROLLBACK)                           // | || [A.2.1] RBK_2   ||
      && (omni_order_resolve_cfg(&stale_cfg, &guard_cfg, &guard_src) == OMNI_ORDER_ROLLBACK)                         // | || [A.2.1] RBK_3   ||
      && (omni_order_resolve_cfg(&over_mode, &guard_cfg, &guard_src) == OMNI_ORDER_ROLLBACK)                         // | || [A.2.1] RBK_4   ||
      && (omni_order_resolve_cfg(&bad_strict, &guard_cfg, &guard_src) == OMNI_ORDER_ROLLBACK)                        // | || [A.2.1] RBK_5   ||
      && (omni_order_resolve_cfg(&bad_pad, &guard_cfg, &guard_src) == OMNI_ORDER_ROLLBACK)                           // | || [A.2.1] RBK_6   ||
      && (omni_order_eval_fence(OMNI_ORDER_INVALID_CONSUME1) == OMNI_ORDER_ROLLBACK)                                 // | || [A.2.1] RBK_7   ||
      && (omni_order_eval_fence(OMNI_ORDER_OVER_MEMORDER6) == OMNI_ORDER_ROLLBACK);                                  // | || [A.2.1] RBK_8   ||
  opt_ok = (omni_order_protocol_status(OMNI_NULL) == OMNI_ORDER_AWAIT)                                               // | || [A.2.1] OPT_1   ||
      && (omni_order_resolve_cfg(OMNI_NULL, &tmp_cfg, OMNI_NULL) == OMNI_ORDER_AWAIT)                                // | || [A.2.1] OPT_2   ||
      && (tmp_cfg.mode_mask == seed.mode_mask) && (tmp_cfg.reserved_pad == 0U);                                      // | || [A.2.1] OPT_3   ||
  OMNI_WRITE_ONCE_U8((uint8_t *)OMNI_NULL, OMNI_ORDER_VEC_U8);                                                       // | || [A.2.1] W8_NUL  ||
  OMNI_WRITE_ONCE_U16((uint16_t *)OMNI_NULL, OMNI_ORDER_VEC_U16);                                                    // | || [A.2.1] W16_NUL ||
  OMNI_WRITE_ONCE_U32((uint32_t *)OMNI_NULL, OMNI_ORDER_VEC_U32);                                                    // | || [A.2.1] W32_NUL ||
  OMNI_WRITE_ONCE_U64((uint64_t *)OMNI_NULL, vec64);                                                                 // | || [A.2.1] W64_NUL ||
  OMNI_WRITE_ONCE_U8(&slot8, OMNI_ORDER_VEC_U8);                                                                     // | || [A.2.1] W8_DO   ||
  OMNI_WRITE_ONCE_U16(&slot16, OMNI_ORDER_VEC_U16);                                                                  // | || [A.2.1] W16_DO  ||
  OMNI_WRITE_ONCE_U32(&slot32, OMNI_ORDER_VEC_U32);                                                                  // | || [A.2.1] W32_DO  ||
  OMNI_WRITE_ONCE_U64(&slot64, vec64);                                                                               // | || [A.2.1] W64_DO  ||
  OMNI_COMPILER_BARRIER();                                                                                           // | || [A.2.1] CB_DO   ||
  omni_cpu_relax();                                                                                                  // | || [A.2.1] RLX_DO  ||
  io_ok = (OMNI_READ_ONCE_U8((const uint8_t *)OMNI_NULL) == 0U)                                                      // | || [A.2.1] IO_1    ||
      && (OMNI_READ_ONCE_U16((const uint16_t *)OMNI_NULL) == 0U)                                                     // | || [A.2.1] IO_2    ||
      && (OMNI_READ_ONCE_U32((const uint32_t *)OMNI_NULL) == 0U)                                                     // | || [A.2.1] IO_3    ||
      && (OMNI_READ_ONCE_U64((const uint64_t *)OMNI_NULL) == 0U)                                                     // | || [A.2.1] IO_4    ||
      && (OMNI_READ_ONCE_U8(&slot8) == OMNI_ORDER_VEC_U8)                                                            // | || [A.2.1] IO_5    ||
      && (OMNI_READ_ONCE_U16(&slot16) == OMNI_ORDER_VEC_U16)                                                         // | || [A.2.1] IO_6    ||
      && (OMNI_READ_ONCE_U32(&slot32) == OMNI_ORDER_VEC_U32)                                                         // | || [A.2.1] IO_7    ||
      && (OMNI_READ_ONCE_U64(&slot64) == vec64)                                                                      // | || [A.2.1] IO_8    ||
      && (omni_order_launder_u8(OMNI_ORDER_VEC_U8) == OMNI_ORDER_VEC_U8)                                             // | || [A.2.1] IO_9    ||
      && (omni_order_launder_u64(vec64) == vec64);                                                                   // | || [A.2.1] IO_10   ||
  {                                                                                                                  // | || [A.2.1] NSP_OPN ||
    const size_t n_lo = (size_t)OMNI_ORDER_ACQUIRE;                                                                  // | || [A.2.1] NSP_LO  ||
    const size_t n_hi = (size_t)OMNI_ORDER_SEQ_CST;                                                                  // | || [A.2.1] NSP_HI  ||
    const size_t n_max = ~((size_t)0U);                                                                              // | || [A.2.1] NSP_MX  ||
    io_ok = io_ok && (omni_order_launder_size(n_hi) == n_hi)                                                         // | || [A.2.1] IO_11   ||
        && (omni_index_mask_nospec(0U, 0U) == 0U)                                                                    // | || [A.2.1] IO_12   ||
        && (omni_index_mask_nospec(n_lo, n_hi) == n_max)                                                             // | || [A.2.1] IO_13   ||
        && (omni_index_mask_nospec(n_hi, n_hi) == 0U)                                                                // | || [A.2.1] IO_14   ||
        && (omni_index_nospec(n_lo, n_hi) == n_lo)                                                                   // | || [A.2.1] IO_15   ||
        && (omni_index_nospec(n_hi, n_hi) == 0U)                                                                     // | || [A.2.1] IO_16   ||
        && (omni_index_nospec(n_max, n_max) == 0U)                                                                   // | || [A.2.1] IO_17   ||
        && (omni_index_nospec(n_max - 1U, n_max) == (n_max - 1U));                                                   // | || [A.2.1] IO_18   ||
  }                                                                                                                  // | || [A.2.1] NSP_CLS ||
  {                                                                                                                  // | || [A.2.1] ATO_OPN ||
    uint32_t a32 = 10U;                                                                                              // | || [A.2.1] ATO_32  ||
    uint32_t e32 = 15U;                                                                                              // | || [A.2.1] ATO_E32 ||
    uint64_t a64 = 100U;                                                                                             // | || [A.2.1] ATO_64  ||
    uint64_t e64 = 104U;                                                                                             // | || [A.2.1] ATO_E64 ||
    omni_atomic_store_rel_u32((uint32_t *)OMNI_NULL, 1U);                                                            // | || [A.2.1] ATO_SN3 ||
    omni_atomic_store_rel_u64((uint64_t *)OMNI_NULL, 1U);                                                            // | || [A.2.1] ATO_SN6 ||
    omni_atomic_store_rel_u32(&a32, 12U);                                                                            // | || [A.2.1] ATO_ST3 ||
    omni_atomic_store_rel_u64(&a64, 100U);                                                                           // | || [A.2.1] ATO_ST6 ||
    io_ok = io_ok && (omni_atomic_load_acq_u32((const uint32_t *)OMNI_NULL) == 0U)                                   // | || [A.2.1] ATO_LN3 ||
        && (omni_atomic_load_acq_u64((const uint64_t *)OMNI_NULL) == 0U)                                             // | || [A.2.1] ATO_LN6 ||
        && (omni_atomic_load_acq_u32(&a32) == 12U)                                                                   // | || [A.2.1] ATO_LD3 ||
        && (omni_atomic_fetch_add_acq_rel_u32(&a32, 3U) == 12U)                                                      // | || [A.2.1] ATO_FA3 ||
        && (omni_atomic_fetch_or_acq_rel_u32(&a32, 0x10U) == 15U)                                                    // | || [A.2.1] ATO_FO3 ||
        && (omni_atomic_fetch_and_acq_rel_u32(&a32, 0x0FU) == 0x1FU)                                                 // | || [A.2.1] ATO_FN3 ||
        && omni_atomic_cas_acq_rel_u32(&a32, &e32, 99U) && (omni_atomic_load_acq_u32(&a32) == 99U)                   // | || [A.2.1] ATO_C3  ||
        && !omni_atomic_cas_acq_rel_u32(&a32, &e32, 77U) && (e32 == 99U)                                             // | || [A.2.1] ATO_C3F ||
        && !omni_atomic_cas_acq_rel_u32((uint32_t *)OMNI_NULL, &e32, 1U)                                             // | || [A.2.1] ATO_C3N ||
        && (omni_atomic_fetch_add_acq_rel_u64(&a64, 4U) == 100U)                                                     // | || [A.2.1] ATO_FA6 ||
        && (omni_atomic_fetch_or_acq_rel_u64(&a64, 0x100U) == 104U)                                                  // | || [A.2.1] ATO_FO6 ||
        && (omni_atomic_fetch_and_acq_rel_u64(&a64, 0xFFU) == 0x168U)                                                // | || [A.2.1] ATO_FN6 ||
        && omni_atomic_cas_acq_rel_u64(&a64, &e64, vec64)                                                            // | || [A.2.1] ATO_C6A ||
        && (omni_atomic_load_acq_u64(&a64) == vec64)                                                                 // | || [A.2.1] ATO_C6B ||
        && !omni_atomic_cas_acq_rel_u64((uint64_t *)OMNI_NULL, &e64, 1U);                                            // | || [A.2.1] ATO_C6N ||
    omni_atomic_store_rlx_u32((uint32_t *)OMNI_NULL, 1U);                                                            // | || [A.2.1] ATO_RN3 ||
    omni_atomic_store_rlx_u64((uint64_t *)OMNI_NULL, 1U);                                                            // | || [A.2.1] ATO_RN6 ||
    omni_atomic_store_rlx_u32(&a32, 0x55U);                                                                          // | || [A.2.1] ATO_RS3 ||
    omni_atomic_store_rlx_u64(&a64, 0xAA55U);                                                                        // | || [A.2.1] ATO_RS6 ||
    io_ok = io_ok && (omni_atomic_load_rlx_u32((const uint32_t *)OMNI_NULL) == 0U)                                   // | || [A.2.1] ATO_RLN ||
        && (omni_atomic_load_rlx_u64((const uint64_t *)OMNI_NULL) == 0U)                                             // | || [A.2.1] ATO_R6N ||
        && (omni_atomic_load_rlx_u32(&a32) == 0x55U)                                                                 // | || [A.2.1] ATO_RL3 ||
        && (omni_atomic_load_rlx_u64(&a64) == 0xAA55U)                                                               // | || [A.2.1] ATO_RL6 ||
        && (omni_atomic_exchange_acq_rel_u32((uint32_t *)OMNI_NULL, 1U) == 0U)                                       // | || [A.2.1] ATO_XN3 ||
        && (omni_atomic_exchange_acq_rel_u64((uint64_t *)OMNI_NULL, 1U) == 0U)                                       // | || [A.2.1] ATO_XN6 ||
        && (omni_atomic_exchange_acq_rel_u32(&a32, 0U) == 0x55U)                                                     // | || [A.2.1] ATO_EX3 ||
        && (omni_atomic_load_rlx_u32(&a32) == 0U)                                                                    // | || [A.2.1] ATO_EZ3 ||
        && (omni_atomic_exchange_acq_rel_u64(&a64, 0U) == 0xAA55U)                                                   // | || [A.2.1] ATO_EX6 ||
        && (omni_atomic_load_rlx_u64(&a64) == 0U);                                                                   // | || [A.2.1] ATO_EZ6 ||
  }                                                                                                                  // | || [A.2.1] ATO_CLS ||
  sink_ok = (guard_cfg.version_tag == seed.version_tag) && (guard_cfg.mode_mask == seed.mode_mask)                   // | || [A.2.1] SNK_1   ||
      && (guard_cfg.strict_hw_fence == seed.strict_hw_fence)                                                         // | || [A.2.1] SNK_2A  ||
      && (guard_cfg.reserved_pad == seed.reserved_pad)                                                               // | || [A.2.1] SNK_2B  ||
      && (guard_src == OMNI_ORDER_SRC_DATA);                                                                         // | || [A.2.1] SNK_3   ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.1] HLT_OPN ||
      sink_ok && (h1 < OMNI_ORDER_AWAIT) && (h2 < OMNI_ORDER_AWAIT)                                                  // | || [A.2.1] HLT_C1  ||
          && (h3 < OMNI_ORDER_AWAIT) && (h4 < OMNI_ORDER_AWAIT),                                                     // | || [A.2.1] HLT_C2  ||
      OMNI_ORDER_HALT);                                                                                              // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.1] RBK_OPN ||
      (h1 != OMNI_ORDER_HALT) || (h2 != OMNI_ORDER_HALT) || (h3 != OMNI_ORDER_HALT)                                  // | || [A.2.1] RBK_C1  ||
          || (h4 != OMNI_ORDER_HALT) || !rbk_ok || !opt_ok || !io_ok,                                                // | || [A.2.1] RBK_C2  ||
      OMNI_ORDER_ROLLBACK);                                                                                          // | || [A.2.1] S2_RBK  ||
  return OMNI_ORDER_PROCEED;                                                                                       // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 ordering self-audit combining Section 1 & Section 2 via T4 meet. */                     // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [A.2.1] RET_SA  ||
omni_order_self_audit(void) OMNI_NOEXCEPT {                                                                          // | || [A.2.1] FN_SA   ||
  return omni_order_t4_meet(omni_order_sec1_always_pass(true), omni_order_sec2_never_fail());                      // ==| || [A.2.1] SA_MEET ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/** @brief Legacy bool self-audit bridge for Floor 0 prelude.h & c_prelude_test.c consumers. */                      // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool omni_prelude_order_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2.1] FN_LEG  ||
  return ((unsigned int)OMNI_PRELUDE_TRIAD_SEALED != 0U)                                                             // | || [A.2.1] LEG_UP  ||
      && (omni_order_self_audit() == OMNI_ORDER_PROCEED);                                                          // ==| || [A.2.1] LEG_RET ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Triad Gate | AUDIT --> CLOSING ]---------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs single-pass ordering provenance + fence gate via 4-Signal Quad.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire stops disarmed 0x08 fences, provenance drift & bad memorders.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE + triad_gate_core_ (1x resolve) & delegates public triad_gate wrappers.    | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0x0F mode + hw fence + SRC_DATA parity) | 0=AWAIT (OMNI_NULL fallback or narrowed)     | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, stale rev, 5-bit/bad pad) | NULL=HALT (audit!=+1 or 0x07 no-fence)  | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Provenance Interlock & Live Fence Gate ]------------------------ | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_PRELUDE_ORDER_REV == OMNI_U_CONST(5))                                                                      // | || [A.3.1] WIRE_2A ||
        && ((OMNI_ORDER_DEF_MODE & OMNI_ORDER_MODE_COMPILER_FENCE) != OMNI_U_CONST(0)),                              // | || [A.3.1] WIRE_2B ||
    prelude_order_leaf_wire,                                                                                         // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 0 order Rev 5 & mandatory 0x08 COMPILER_FENCE invariant must hold"                              // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Single-pass core triad gate taking precomputed sec2_ok & optional resolved sinks. */                      // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_order_status omni_order_triad_gate_core_(                                 // | || [A.3.1] FN_TGC  ||
    const omnicode_order_cfg_t *probe_cfg, omnicode_order_source_t caller_src, bool sec2_ok,                         // | || [A.3.1] TGC_AG1 ||
    omnicode_order_cfg_t *OMNI_RESTRICT out_res, omnicode_order_source_t *OMNI_RESTRICT out_src                      // | || [A.3.1] TGC_AG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] TGC_OPN ||
  const omnicode_order_cfg_t def_cfg = OMNI_ORDER_DEFAULT_CFG;                                                       // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_ORDER_CFG_INJECTED > 0);                                                               // | || [A.3.1] INJ_FLG ||
  const omnicode_order_source_t exp_flb = OMNI_CATCH_OR(                                                             // | || [A.3.1] EXP_F1  ||
      injected, OMNI_ORDER_SRC_CONFIG, OMNI_ORDER_SRC_FALLBACK);                                                     // | || [A.3.1] EXP_F2  ||
  const bool sec1_ok = (omni_order_sec1_always_pass(true) == OMNI_ORDER_PROCEED);                                    // | || [A.3.1] S1_OK   ||
  omnicode_order_cfg_t resolved;                                                                                     // | || [A.3.1] RES_CF  ||
  omnicode_order_source_t src = OMNI_ORDER_SRC_FALLBACK;                                                             // | || [A.3.1] RES_SR  ||
  enum omnicode_order_status st;                                                                                     // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(sec1_ok && sec2_ok, OMNI_ORDER_HALT);                                                           // | || [A.3.1] S3_HLT  ||
  st = omni_order_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                          // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_ORDER_HALT, OMNI_ORDER_HALT);                                                        // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_ORDER_ROLLBACK, OMNI_ORDER_ROLLBACK);                                                     // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    const omnicode_order_source_t exp_src = omni_order_source_is_fallback(caller_src)                                // | || [A.3.1] PRV_S1  ||
        ? OMNI_ORDER_SRC_DATA : caller_src;                                                                          // | || [A.3.1] PRV_S2  ||
    prov_ok = (src == exp_src) && (resolved.version_tag == probe_cfg->version_tag)                                   // | || [A.3.1] PRV_D1  ||
        && (resolved.mode_mask == probe_cfg->mode_mask)                                                              // | || [A.3.1] PRV_D2  ||
        && (resolved.strict_hw_fence == probe_cfg->strict_hw_fence)                                                  // | || [A.3.1] PRV_D3  ||
        && (resolved.reserved_pad == probe_cfg->reserved_pad);                                                       // | || [A.3.1] PRV_D4  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.version_tag == def_cfg.version_tag)                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.mode_mask == def_cfg.mode_mask)                                                                 // | || [A.3.1] PRV_F2  ||
        && (resolved.strict_hw_fence == def_cfg.strict_hw_fence)                                                     // | || [A.3.1] PRV_F3  ||
        && (resolved.reserved_pad == def_cfg.reserved_pad);                                                          // | || [A.3.1] PRV_F4  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_ORDER_ROLLBACK);                                                                      // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_ORDER_PROCEED, OMNI_ORDER_PROCEED);                                                       // | || [A.3.1] CLR_RET ||
  return OMNI_CATCH_OR(st == OMNI_ORDER_PROCEED, OMNI_ORDER_PROCEED, OMNI_ORDER_AWAIT);                            // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/**
 * @brief Run live relational provenance assertions through Leaf 3B's 4-Signal Quad interlock gate.
 * @param[in] probe_cfg Optional borrowed ordering policy card (OMNI_NULL selects fallback rung).
 * @return PROCEED (+1 full 0x0F + hw fence), AWAIT (0 fallback/narrowed), ROLLBACK (-1), HALT (-2).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [A.3.1] RET_TG  ||
omni_order_triad_gate(const omnicode_order_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                         // | || [A.3.1] FN_TG   ||
  const bool sec2_ok = (omni_order_sec2_never_fail() == OMNI_ORDER_PROCEED);                                         // | || [A.3.1] TG_S2   ||
  return omni_order_triad_gate_core_(probe_cfg, OMNI_ORDER_SRC_DATA, sec2_ok,                                        // | || [A.3.1] TG_CA1  ||
      (omnicode_order_cfg_t *)OMNI_NULL, (omnicode_order_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] TG_CA2  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Section 3 alias delegating live ordering assertions to omni_order_triad_gate(). */                        // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [A.3.1] RET_S3  ||
omni_order_sec3_assertions(const omnicode_order_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                    // | || [A.3.1] FN_S3   ||
  return omni_order_triad_gate(probe_cfg);                                                                         // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/** @brief Legacy int fence triad gate delegating to omni_order_eval_fence() after self-audit. */                    // | || [A.3.1] DOC_LTG ||
OMNI_NODISCARD static inline int omni_prelude_order_triad_gate(uint8_t ord) OMNI_NOEXCEPT {                          // | || [A.3.1] FN_LTG  ||
  OMNI_TRIPWIRE_GATE(omni_prelude_order_self_audit(), (int)OMNI_ORDER_HALT);                                         // | || [A.3.1] LTG_HLT ||
  return (int)omni_order_eval_fence(ord);                                                                          // ==| || [A.3.1] LTG_RET ||
}                                                                                                                    // | || [A.3.1] END_LTG ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3.1] SIG_SUM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Memorder Edges & DAR_MAP | Z=0 EMERGENCE ]------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes all 5 valid + 2 invalid memorders, t4_meet laws, triad_gate convergence & DAR_MAP pointers.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Leaky fences or disarmed compiler barriers break bytes.h wipes & Floor 5 flight_recorder commits.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs stack-only omni_order_edge_probe() (single-pass); A.4.2 binds DAR_MAP to error_codes.    | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (memorder edges + meet laws + 4-state triad_gate clear) | 0=AWAIT (fence-only stepdown) | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (bad memorder or 0x1F mode leak) | NULL=HALT (disarmed 0x07 barrier passed triad_gate) | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Memorder Corridor Edges, Semilattice Laws & 1-Layer-Up Convergence Probe ]------------------------- | || [A.4.1] EDGE    ||
/** @brief Probe 5 valid + 2 invalid memorders, t4_meet laws & 4-state triad_gate convergence. */                    // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [A.4.1] RET_EDG ||
omni_order_edge_probe(void) OMNI_NOEXCEPT {                                                                          // | || [A.4.1] FN_EDG  ||
  const uint32_t rev5 = (uint32_t)OMNI_ORDER_AXIOM_REV;                                                              // | || [A.4.1] REV5    ||
  const unsigned int act_m = (unsigned int)OMNI_ORDER_DEF_MODE;                                                      // | || [A.4.1] ACT_M   ||
  const unsigned int full_m = (unsigned int)OMNI_ORDER_MODE_ALL;                                                     // | || [A.4.1] FULL_M  ||
  const bool has_hw = (OMNI_ORDER_HAS_ATOMIC_FENCE > 0);                                                             // | || [A.4.1] HAS_HW  ||
  const omnicode_order_cfg_t act_cfg = OMNI_ORDER_DEFAULT_CFG;                                                       // | || [A.4.1] ACT_CF  ||
  const enum omnicode_order_status exp_act = OMNI_CATCH_OR(                                                          // | || [A.4.1] EXP_A1  ||
      (act_m == full_m) && has_hw, OMNI_ORDER_PROCEED, OMNI_ORDER_AWAIT);                                            // | || [A.4.1] EXP_A2  ||
  const enum omnicode_order_status exp_fnc = OMNI_CATCH_OR(                                                          // | || [A.4.1] EXP_FN1 ||
      has_hw, OMNI_ORDER_PROCEED, OMNI_ORDER_AWAIT);                                                                 // | || [A.4.1] EXP_FN2 ||
  omnicode_order_cfg_t *const no_c = (omnicode_order_cfg_t *)OMNI_NULL;                                              // | || [A.4.1] NO_CFG  ||
  omnicode_order_source_t *const no_s = (omnicode_order_source_t *)OMNI_NULL;                                        // | || [A.4.1] NO_SRC  ||
  omnicode_order_cfg_t cfence_only;                                                                                  // | || [A.4.1] CFO_CF  ||
  omnicode_order_cfg_t over_mode;                                                                                    // | || [A.4.1] OVM_CF  ||
  omnicode_order_cfg_t no_fence;                                                                                     // | || [A.4.1] NFC_CF  ||
  enum omnicode_order_status nfc_st;                                                                                 // | || [A.4.1] NFC_ST  ||
  bool fence_ok;                                                                                                     // | || [A.4.1] FNC_OK  ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MET_OK  ||
  bool state_ok;                                                                                                     // | || [A.4.1] STT_OK  ||
  bool all_ok;                                                                                                       // | || [A.4.1] ALL_OK  ||
  cfence_only.version_tag = rev5; cfence_only.mode_mask = (uint16_t)OMNI_ORDER_MODE_COMPILER_FENCE;                  // | || [A.4.1] CFO_S1  ||
  cfence_only.strict_hw_fence = 0U; cfence_only.reserved_pad = 0U;                                                   // | || [A.4.1] CFO_S2  ||
  over_mode.version_tag = rev5; over_mode.mode_mask = OMNI_ORDER_OVER_MODE31;                                        // | || [A.4.1] OVM_S1  ||
  over_mode.strict_hw_fence = 0U; over_mode.reserved_pad = 0U;                                                       // | || [A.4.1] OVM_S2  ||
  no_fence.version_tag = rev5; no_fence.mode_mask = OMNI_ORDER_NO_FENCE_MASK7;                                       // | || [A.4.1] NFC_S1  ||
  no_fence.strict_hw_fence = 0U; no_fence.reserved_pad = 0U;                                                         // | || [A.4.1] NFC_S2  ||
  fence_ok = (omni_order_eval_fence((uint8_t)OMNI_MEMORDER_RELAXED) == exp_fnc)                                      // | || [A.4.1] FN_0    ||
      && (omni_order_eval_fence((uint8_t)OMNI_MEMORDER_ACQUIRE) == exp_fnc)                                          // | || [A.4.1] FN_2    ||
      && (omni_order_eval_fence((uint8_t)OMNI_MEMORDER_RELEASE) == exp_fnc)                                          // | || [A.4.1] FN_3    ||
      && (omni_order_eval_fence((uint8_t)OMNI_MEMORDER_ACQ_REL) == exp_fnc)                                          // | || [A.4.1] FN_4    ||
      && (omni_order_eval_fence((uint8_t)OMNI_MEMORDER_SEQ_CST) == exp_fnc)                                          // | || [A.4.1] FN_5    ||
      && (omni_order_eval_fence(OMNI_ORDER_INVALID_CONSUME1) == OMNI_ORDER_ROLLBACK)                                 // | || [A.4.1] FN_B1   ||
      && (omni_order_eval_fence(OMNI_ORDER_OVER_MEMORDER6) == OMNI_ORDER_ROLLBACK);                                  // | || [A.4.1] FN_B6   ||
  meet_ok = (omni_order_t4_meet(OMNI_ORDER_PROCEED, OMNI_ORDER_HALT) == OMNI_ORDER_HALT)                             // | || [A.4.1] M_HLT   ||
      && (omni_order_t4_meet(OMNI_ORDER_AWAIT, OMNI_ORDER_ROLLBACK) == OMNI_ORDER_ROLLBACK)                          // | || [A.4.1] M_RBK   ||
      && (omni_order_t4_meet(OMNI_ORDER_PROCEED, OMNI_ORDER_AWAIT) == OMNI_ORDER_AWAIT)                              // | || [A.4.1] M_AWT   ||
      && (omni_order_t4_meet(OMNI_ORDER_PROCEED, OMNI_ORDER_PROCEED) == OMNI_ORDER_PROCEED)                          // | || [A.4.1] M_PRD   ||
      && (omni_index_mask_nospec(~((size_t)0U), 0U) == 0U)                                                           // | || [A.4.1] M_NSP0  ||
      && (omni_index_mask_nospec(0U, ~((size_t)0U)) == ~((size_t)0U));                                               // | || [A.4.1] M_NSP1  ||
  nfc_st = omni_order_triad_gate_core_(&no_fence, OMNI_ORDER_SRC_DATA, true, no_c, no_s);                            // | || [A.4.1] RUN_NFC ||
  OMNI_TRIPWIRE_GATE(nfc_st == OMNI_ORDER_HALT, OMNI_ORDER_HALT);                                                    // | || [A.4.1] EDG_HLT ||
  state_ok =                                                                                                         // | || [A.4.1] ST_OPN  ||
      (omni_order_triad_gate_core_(&act_cfg, OMNI_ORDER_SRC_DATA, true, no_c, no_s) == exp_act)                      // | || [A.4.1] ST_ACT  ||
      && (omni_order_triad_gate_core_(OMNI_NULL, OMNI_ORDER_SRC_DATA, true, no_c, no_s)                              // | || [A.4.1] ST_NUL1 ||
          == OMNI_ORDER_AWAIT)                                                                                       // | || [A.4.1] ST_NUL2 ||
      && (omni_order_triad_gate_core_(&cfence_only, OMNI_ORDER_SRC_DATA, true, no_c, no_s)                           // | || [A.4.1] ST_CFN1 ||
          == OMNI_ORDER_AWAIT)                                                                                       // | || [A.4.1] ST_CFN2 ||
      && (omni_order_triad_gate_core_(&over_mode, OMNI_ORDER_SRC_DATA, true, no_c, no_s)                             // | || [A.4.1] ST_OVM1 ||
          == OMNI_ORDER_ROLLBACK);                                                                                   // | || [A.4.1] ST_OVM2 ||
  all_ok = fence_ok && meet_ok && state_ok;                                                                          // | || [A.4.1] CHK_ALL ||
  return OMNI_CATCH_OR(all_ok, OMNI_ORDER_PROCEED, OMNI_ORDER_ROLLBACK);                                           // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
/** @brief Legacy bool emergence bridge for Floor 0 prelude.h omni_prelude_edge_probe(). */                          // | || [A.4.1] DOC_LEP ||
OMNI_NODISCARD static inline bool omni_prelude_order_edge_probe(void) OMNI_NOEXCEPT {                                // | || [A.4.1] FN_LEP  ||
  return omni_order_edge_probe() == OMNI_ORDER_PROCEED;                                                            // ==| || [A.4.1] LEP_RET ||
}                                                                                                                    // | || [A.4.1] END_LEP ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=order.h:O.3..O.4    | res=R20 | code=T0.F0.ORDER.ERR_VOID_INTERFACE_REV | 0xFF      | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=order.h:B.1..B.2    | res=R10 | code=T0.F0.ORDER.ERR_DISARMED_FENCE_LOCK | 0xF3     | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=order.h:resolve     | res=R15 | code=T0.F0.ORDER.ERR_INVALID_MEMORY_ORDER | 0xF9    | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=bytes+flight_rec    | res=R5  | code=T0.F0.ORDER.ERR_NULL_CFG_OR_SINK | 0xF4        | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via omni_order_t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof Sheet. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_clarity() over sec1/sec2/sec4 & 4-room audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI ordering control state into its corresponding CPI- clarity signal. */                     // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_order_cpi_signal                                                          // | || [A.5.1] RET_S2C ||
omni_order_si_to_cpi(enum omnicode_order_status st) OMNI_NOEXCEPT {                                                  // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_ORDER_PROCEED, OMNI_ORDER_CPI_CLEAR);                                                     // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_ORDER_AWAIT) {                                                                                      // | || [A.5.1] S2C_A   ||
    return OMNI_ORDER_CPI_CATCH;                                                                                     // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_ORDER_ROLLBACK, OMNI_ORDER_CPI_THROW);                                                    // | || [A.5.1] S2C_THW ||
  return OMNI_ORDER_CPI_TRIP;                                                                                      // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI ordering control rail value. */                     // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [A.5.1] RET_C2S ||
omni_order_cpi_to_si(enum omnicode_order_cpi_signal sig) OMNI_NOEXCEPT {                                             // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_ORDER_CPI_CLEAR, OMNI_ORDER_PROCEED);                                                    // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_ORDER_CPI_CATCH) {                                                                                 // | || [A.5.1] C2S_K   ||
    return OMNI_ORDER_AWAIT;                                                                                         // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_ORDER_CPI_THROW, OMNI_ORDER_ROLLBACK);                                                   // | || [A.5.1] C2S_RBK ||
  return OMNI_ORDER_HALT;                                                                                          // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project already-computed sec1/sec2/sec4 ground meet onto Macro CPI- clarity rail. */                      // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_order_cpi_signal                                                          // | || [A.5.1] RET_MFG ||
omni_order_macro_from_ground(enum omnicode_order_status s_ground) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_ORDER_CFG_INJECTED > 0);                                                               // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_ORDER_PROCEED) && injected) {                                                                // | || [A.5.1] MFG_IF  ||
    return OMNI_ORDER_CPI_CATCH;                                                                                     // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_order_si_to_cpi(s_ground);                                                                           // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 on CPI- rail; catches overrides. */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_order_cpi_signal                                                          // | || [A.5.1] RET_MAC ||
omni_order_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] MAC_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_TRIAD_SEALED != 0U)                  // | || [A.5.1] MAC_UP2 ||
      && omni_triad_is_ready();                                                                                      // | || [A.5.1] MAC_UP3 ||
  enum omnicode_order_status s24;                                                                                    // | || [A.5.1] MAC_24  ||
  enum omnicode_order_status s_ground;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_ORDER_CPI_TRIP);                                                                    // | || [A.5.1] MAC_TRP ||
  s24 = omni_order_t4_meet(omni_order_sec2_never_fail(), omni_order_edge_probe());                                   // | || [A.5.1] MAC_C24 ||
  s_ground = omni_order_t4_meet(omni_order_sec1_always_pass(true), s24);                                             // | || [A.5.1] MAC_CGN ||
  return omni_order_macro_from_ground(s_ground);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 ordering proof sections via Twin-Rail T4 meet-lattice (1x sec2). */                         // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [A.5.1] RET_VRD ||
omni_order_audit_verdict(const omnicode_order_cfg_t *cfg) OMNI_NOEXCEPT {                                            // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] VRD_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_TRIAD_SEALED != 0U)                  // | || [A.5.1] VRD_UP2 ||
      && omni_triad_is_ready();                                                                                      // | || [A.5.1] VRD_UP3 ||
  const enum omnicode_order_status s1 =                                                                              // | || [A.5.1] VRD_S1A ||
      OMNI_CATCH_OR(up_ok, omni_order_sec1_always_pass(true), OMNI_ORDER_HALT);                                      // | || [A.5.1] VRD_S1B ||
  const enum omnicode_order_status s2 = omni_order_sec2_never_fail();                                                // | || [A.5.1] VRD_S2  ||
  const bool sa_ok = (omni_order_t4_meet(s1, s2) >= OMNI_ORDER_AWAIT);                                               // | || [A.5.1] VRD_SA  ||
  const enum omnicode_order_status s3 = omni_order_triad_gate_core_(cfg, OMNI_ORDER_SRC_DATA, sa_ok,                 // | || [A.5.1] VRD_S3A ||
      (omnicode_order_cfg_t *)OMNI_NULL, (omnicode_order_source_t *)OMNI_NULL);                                      // | || [A.5.1] VRD_S3B ||
  const enum omnicode_order_status s4 = omni_order_edge_probe();                                                     // | || [A.5.1] VRD_S4  ||
  const enum omnicode_order_status gnd = omni_order_t4_meet(s1, omni_order_t4_meet(s2, s4));                         // | || [A.5.1] VRD_GN  ||
  const enum omnicode_order_cpi_signal mc =                                                                          // | || [A.5.1] VRD_MC1 ||
      OMNI_CATCH_OR(up_ok, omni_order_macro_from_ground(gnd), OMNI_ORDER_CPI_TRIP);                                  // | || [A.5.1] VRD_MC2 ||
  return OMNI_CATCH_OR(up_ok, omni_order_t4_meet(omni_order_cpi_to_si(mc), s3), OMNI_ORDER_HALT);                  // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves compiler barriers stay armed, volatile reads/writes never dereference null,     : || [A.6] HUMAN     ||
// ||   :   and invalid memory orders are stopped cleanly without mutating caller memory before Block 5 seals out.      : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 3B [ORDER] 4x4 state-machine bench pinning 9 static asserts,  : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, single-pass 4-Signal Quad gating, 0x17 independence, CPI- clarity & DAR_MAP.  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=prelude | subsystems=3 | archetype=c_header_abi                       : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 3B Baton   | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 3B closing port (baton 0x17 -> bytes.h).     | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Single-pass 20B Flight Card, execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Ordering Execution & 20B Flight Card | Z=0 EXECUTION ]-------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card in 1 pass, gates execute() through Block 4, & proves is_ready().    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x17 passes independently of width.h only after 0x08 fence & Leaf 0..2 readiness.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, captures res_cfg/res_src in triad_gate_core_ & commits baton 0x17.      | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Single-Pass 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]---------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 3B Flight Card synthesizer returning resolved cfg/src (1x resolve). */                   // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_order_status omni_order_flight_card_resolved_(                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_order_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_order_source_t caller_src,                                                                              // | || [C.1.1] FN_FCS  ||
    omnicode_order_flight_card_t *OMNI_RESTRICT out_card,                                                            // | || [C.1.1] FN_FCR3 ||
    omnicode_order_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [C.1.1] FN_FCR4 ||
    omnicode_order_source_t *OMNI_RESTRICT out_src                                                                   // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_order_cfg_t res_cfg = OMNI_ORDER_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_order_source_t res_src = OMNI_ORDER_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [C.1.1] DIA_SL  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [C.1.1] ATR_SL  ||
  const uint32_t trd_seal = (uint32_t)OMNI_PRELUDE_TRIAD_SEALED;                                                     // | || [C.1.1] TRD_SL  ||
  const bool trd_ok = (dia_seal != 0U) && (atr_seal != 0U) && (trd_seal != 0U)                                       // | || [C.1.1] TRD_OK1 ||
      && omni_triad_is_ready();                                                                                      // | || [C.1.1] TRD_OK2 ||
  const uint8_t up_mask = (uint8_t)OMNI_CATCH_OR(trd_ok, OMNI_ORDER_UPSTREAM_MASK, 0U);                              // | || [C.1.1] UP_MSK  ||
  const bool up_ok = (up_mask == (uint8_t)OMNI_ORDER_UPSTREAM_MASK);                                                 // | || [C.1.1] UP_OK   ||
  enum omnicode_order_status s1;                                                                                     // | || [C.1.1] VAR_S1  ||
  enum omnicode_order_status s2;                                                                                     // | || [C.1.1] VAR_S2  ||
  enum omnicode_order_status s3;                                                                                     // | || [C.1.1] VAR_S3  ||
  enum omnicode_order_status s4;                                                                                     // | || [C.1.1] VAR_S4  ||
  enum omnicode_order_cpi_signal macro_cpi;                                                                          // | || [C.1.1] VAR_MC  ||
  enum omnicode_order_status macro_st;                                                                               // | || [C.1.1] VAR_MS  ||
  enum omnicode_order_status final_st;                                                                               // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_order_sec1_always_pass(true);                                                                            // | || [C.1.1] RUN_S1  ||
  s2 = omni_order_sec2_never_fail();                                                                                 // | || [C.1.1] RUN_S2  ||
  s3 = omni_order_triad_gate_core_(cfg, caller_src, s2 == OMNI_ORDER_PROCEED, &res_cfg, &res_src);                   // | || [C.1.1] RUN_S3  ||
  s4 = omni_order_edge_probe();                                                                                      // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_order_macro_from_ground(omni_order_t4_meet(s1, omni_order_t4_meet(s2, s4))),                       // | || [C.1.1] RUN_MC2 ||
      OMNI_ORDER_CPI_TRIP);                                                                                          // | || [C.1.1] RUN_MC3 ||
  if (!up_ok) {                                                                                                      // | || [C.1.1] UP_CL1  ||
    s1 = OMNI_ORDER_HALT;                                                                                            // | || [C.1.1] UP_CL2  ||
  }                                                                                                                  // | || [C.1.1] UP_CLE  ||
  macro_st = omni_order_cpi_to_si(macro_cpi);                                                                        // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_order_t4_meet(macro_st, s3), OMNI_ORDER_HALT);                                // | || [C.1.1] TWIN_MT ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_order_t4_meet(final_st, OMNI_ORDER_ROLLBACK);                                                        // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_ORDER_AWAIT)) {                                                                     // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_ORDER_CUMULATIVE_MASK;                                                                // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_ORDER_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->strict_hw_fence = res_cfg.strict_hw_fence;                                                               // | || [C.1.1] ST_STR  ||
  out_card->hw_fence_avail = (uint8_t)OMNI_ORDER_HAS_ATOMIC_FENCE;                                                   // | || [C.1.1] ST_HWF  ||
  out_card->upstream_mask = up_mask;                                                                                 // | || [C.1.1] ST_UPM  ||
  out_card->cfg_injected = (uint8_t)OMNI_ORDER_CFG_INJECTED;                                                         // | || [C.1.1] ST_INJ  ||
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
/** @brief Populate Leaf 3B 20B Flight Card preserving caller 2-bit provenance (0..3). */                            // | || [C.1.1] DOC_FF  ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [C.1.1] RET_FF  ||
omni_order_flight_card_from(                                                                                         // | || [C.1.1] FN_FF1  ||
    const omnicode_order_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FF2  ||
    omnicode_order_source_t caller_src,                                                                              // | || [C.1.1] FN_FF3  ||
    omnicode_order_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FF4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FF5  ||
  return omni_order_flight_card_resolved_(cfg, caller_src, out_card,                                                 // | || [C.1.1] FF_DL1  ||
      (omnicode_order_cfg_t *)OMNI_NULL, (omnicode_order_source_t *)OMNI_NULL);                                    // ==| || [C.1.1] FF_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FF  ||
/** @brief Populate Leaf 3B 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x07 batons. */                  // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [C.1.1] RET_FC  ||
omni_order_flight_card(                                                                                              // | || [C.1.1] FN_FC1  ||
    const omnicode_order_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_order_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_order_flight_card_from(cfg, OMNI_ORDER_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate preserving honest caller 2-bit provenance (0..3). */                         // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [C.1.1] RET_EF  ||
omni_order_execute_from(                                                                                             // | || [C.1.1] FN_EF1  ||
    const omnicode_order_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_order_source_t caller_src,                                                                              // | || [C.1.1] FN_EF3  ||
    omnicode_order_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EF4  ||
    omnicode_order_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF5  ||
    omnicode_order_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF6  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF7  ||
  omnicode_order_flight_card_t card;                                                                                 // | || [C.1.1] EX_CRD  ||
  omnicode_order_cfg_t res_cfg = OMNI_ORDER_DEFAULT_CFG;                                                             // | || [C.1.1] EX_RCF  ||
  omnicode_order_source_t res_src = OMNI_ORDER_SRC_FALLBACK;                                                         // | || [C.1.1] EX_RSR  ||
  const enum omnicode_order_status card_st =                                                                         // | || [C.1.1] EX_BL1  ||
      omni_order_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                                  // | || [C.1.1] EX_BL2  ||
  enum omnicode_order_status final_st;                                                                               // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_ORDER_HALT);                                                // | || [C.1.1] EX_WHL  ||
    final_st = omni_order_t4_meet(card_st, OMNI_ORDER_ROLLBACK);                                                     // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_ORDER_HALT, OMNI_ORDER_ROLLBACK);                           // | || [C.1.1] EX_NMC  ||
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
OMNI_NODISCARD static inline enum omnicode_order_status                                                              // | || [C.1.1] RET_EX  ||
omni_order_execute(                                                                                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_order_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_order_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EX3  ||
    omnicode_order_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_order_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_order_execute_from(cfg, OMNI_ORDER_SRC_DATA, out_cfg, out_src, out_card);                            // ==| || [C.1.1] EX_DLG  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 3B Flight Card commits baton 0x17 cleanly. */                   // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_order_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_order_cfg_t act_cfg = OMNI_ORDER_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_order_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_order_status st = omni_order_flight_card(&act_cfg, &card);                                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_ORDER_AWAIT) && (card.upstream_mask == (uint8_t)OMNI_ORDER_UPSTREAM_MASK)                       // | || [C.1.1] RDY_OK1 ||
      && (card.commit_ok != 0U) && (card.baton_mask == (uint8_t)OMNI_ORDER_CUMULATIVE_MASK);                       // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 3B ABI) ]-------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F suite, hw fences & 0x07 clear; pass baton 0x17 )  | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, narrowed or compiler-only fence )     | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, bad memorder/pad/null; baton 0 )| || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> disarmed 0x08 barrier, 0xFFFF poison or 0x07 breach )      | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 3B seal macros, and closes extern "C".  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives downstream bytes.h, prelude.h, Floor 5 & ASM TUs verifiable identity and clean C++ closure.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[prelude/bytes.h, prelude.h, landmarks/flight_rec]   | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 0 Leaf 3B identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_PRELUDE_ORDER_HEADER_ID "omnicode.track0.bedrock.prelude.order.h"                                       // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 0 Leaf 3B Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_PRELUDE_ORDER_SEALED OMNI_U_CONST(1)                                                                  // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x17 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving compiler barriers, single-access volatile I/O &    : || [C.5] HUMAN     ||
// ||   :   memory fences hold cleanly before handing baton 0x17 forward to prelude/bytes.h, prelude.h & Floor 5.       : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes single-pass Sandwich-Effect C.1 gating (Closing->Audit->Body)  : || [C.5] ENGINE    ||
// ||   :   across 0x07 Leaf 0..2 readiness (width-free 0x17 DAG), exporting HEADER_ID/SEALED & closing extern "C".     : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, hw fences & 0x07 clear, baton 0x17 passed.        : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, narrowed or compiler-only fence rests.: || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, bad memorder/strict/pad or null refused.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; disarmed 0x08 barrier, 0xFFFF poison or 0x07 breach locked.      : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 1 Samuel 17:42 (open:WEB) [C31.128[00+-+]]                                               : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_ORDER_H */
