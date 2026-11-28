// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 0 Freestanding Signal Triad Primitives                  | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 0 Catch / Throw / Tripwire Fail-Closed Primitives ]===========================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/triad.h                    | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.prelude.triad.h                                                          | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 2 (Freestanding Signal Triad)                             | ||                 ||
// || | @archetype     bedrock_header | freestanding_signal_triad                                                       | ||                 ||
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
// || | @role          Zero-Heap Catch (OMNI_CATCH_OR), Throw (OMNI_THROW_IF) & Tripwire (BUILD + RUNTIME) Guards       | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 0 Leaf 2 Signal Triad)                                  | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | Zero Setjmp / Exception Unwind | Stackless Fail-Closed Guards                        | ||                 ||
// || | @scale         O(1) ternary/do-while guards with zero allocation and zero unwind tables                         | ||                 ||
// || | @format        c_header_leaf | signal_triad_primitives | fail_closed_interlock                                  | || [EXT] FORMAT    ||
// || | @width_ladder  C99..C23 + C++11..23 expression & statement triad across all widths                              | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | ROLLBACK (-1) | AWAIT/ADAPT (0) | PROCEED (+1)                                  | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: bedrock/prelude/attrs.h | out: width.h, bytes.h, prelude.h, Floors 1..7                      | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Zero dynamic allocation, zero longjmp, zero C++ exception tables.                             | ||                 ||
// || |                3. Runtime failures pass through OMNI_TRIPWIRE_GATE before OMNI_THROW_IF / OMNI_CATCH_OR.        | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 8:33                                                                                  : || [KJV 0] ANCHOR  ||
// ||   :   "Hear instruction, and be wise, and refuse it not." [C68.111]                                               : ||                 ||
// ||   : @scripture_web Ecclesiastes 12:10                                                                             : || [WEB +1] LIGHT  ||
// ||   :   "The Preacher sought to find out acceptable words, and that which was written blamelessly, words of truth." : ||                 ||
// ||   :   Coordinates: [C68.111[00-0-]] (Proverbs 8:33) | [C72.37[-00-0]] (Ecclesiastes 12:10)                        : ||                 ||
// ||   : @principle     Catch adapts softly, Throw refuses invalid bounds, and Tripwire locks corrupt invariants shut  : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:4b0992c6a6497607c6f39505:cad2b34376a05c32a4749c9eccc767ae04f480dee77e0dae      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Gives every function four honest exits (+1 proceed, 0 fallback, -1 reject, -2 halt)  : || [M.8] HUMAN     ||
// ||   :     without heavy crash-handling runtimes.                                                                    : ||                 ||
// ||   :   For Systems Programmers & Architects: Isolates OMNI_CATCH_OR, OMNI_THROW_IF, OMNI_TRIPWIRE, and             : || [M.8] ENGINE    ||
// ||   :     OMNI_TRIPWIRE_GATE cleanly in Floor 0 Leaf 2 so width.h, bytes.h, and upper layers share one triad law.   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Signal Triad Staging            | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Chambers O.1..O.8: Guard | Firewall | Pins | Envelope | Dialects | O.6[OMIT] | Model | Gate                         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIAD_H                                                                      // | ||                 ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIAD_H                                                                      // | || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Leaf 1 Dependency & Extern C Baton | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude/attrs.h"                                                                                   // | || [O.2] ATTRS     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                         // | || [C++] EXTERN_C  ||
#endif                                                                                                               // | ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Triad Interface Revision Pin | Z=0 SILICON PINS ]---------------------------------------------+ || [REQ] O.3 PINS  ||
#ifndef OMNI_PRELUDE_TRIAD_REV                                                                                       // | ||                 ||
#define OMNI_PRELUDE_TRIAD_REV OMNI_PRELUDE_INTERFACE_REV                                                            // | || [PIN] TRIAD_REV ||
#endif /* OMNI_PRELUDE_TRIAD_REV */                                                                                  // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Quad-State Triad Verdict Envelope | Z=0 ENVELOPE ]-----------------------------------------------------+ || [O.4] ENVELOPE  ||
// ||   : Governs +1 PROCEED, 0 AWAIT/ADAPT, -1 ROLLBACK, and -2 FAIL-CLOSED HALT verdicts identically across builds.   : || [O.4] CORRIDOR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Dialect & Attribute Dependency Latch | Z=0 HOST/DIALECTS ]---------------------------------------------+ || [O.5] DIALECTS  ||
// ||   : Consumes OMNI_STATIC_ASSERT (dialect.h) and OMNI_NODISCARD/OMNI_NOEXCEPT (attrs.h/dialect.h) seamlessly.      : || [O.5] LAT_LINK  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: [OMITTED] Domain Ontology & POD Structs | Z=0 DEFERRED TO FLOOR 1 ]------------------------------------+ || [O.6] OMITTED   ||
// ||   : Signal triad primitives emit no domain POD enums; structural fault codes enter cleanly at Floor 2A sentinels. : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Turns normal checks, graceful fallbacks, early exits, and hard breakers into 4 macros. : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure preprocessor Catch/Throw/Tripwire primitives verified cleanly in   : || [O.7] ENGINE    ||
// ||   :   C99..C23 and C++11..23 prior to width.h and bytes.h.                                                        : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|omit=O.6                                           : || [O.8] POSTURE2  ||
// ||   : Dialect and compiler attributes ready; yielding cleanly to Block 3 Freestanding Signal Triad Macros.          : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Signal Triad Macros                       | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] OMNI_CATCH_OR & OMNI_THROW_IF | [B.2] OMNI_TRIPWIRE & GATE | [Z:-1] Why      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Degrade & Early-Exit Primitives : OMNI_CATCH_OR fallback & OMNI_THROW_IF stackless return.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Compile & Runtime Tripwire Lock : OMNI_TRIPWIRE static lock & OMNI_TRIPWIRE_GATE fail-halt.  | || [B.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Signal Catch & Early-Throw Primitives | Z=0 PROTOCOL SURFACE ]--------------------------------+ || [B.1] CATCH_THW ||
// || +--[ OMNI_CATCH_OR ]------------------------------------------------------------------------------------------====+ || >> OMNI_CATCH_OR||
/// @brief Adapt gracefully to an alternative safe fallback value when cond fails (Signal Catch).                    // | || [B.1] DOC_CT1   ||
/// @note Everyday: Picks the normal value when ready, or drops cleanly onto a safe backup option.                   // | || [B.1] DOC_CT2   ||
/// @note Systems: Pure ternary; evaluates only the chosen branch with zero heap or unwind cost.                     // | || [B.1] DOC_CT3   ||
/// @param[in] cond Boolean-context predicate selecting nominal vs fallback branch.                                  // | || [B.1] DOC_CT4   ||
/// @param[in] ok_val Nominal expression evaluated and returned when cond is non-zero.                               // | || [B.1] DOC_CT5   ||
/// @param[in] fallback_val Safe degraded expression evaluated and returned when cond is zero.                       // | || [B.1] DOC_CT6   ||
/// @return Evaluated result of ok_val (cond != 0) or fallback_val (cond == 0).                                      // | || [B.1] DOC_CT7   ||
#ifndef OMNI_CATCH_OR                                                                                                // | ||                 ||
#define OMNI_CATCH_OR(cond, ok_val, fallback_val) ((cond) ? (ok_val) : (fallback_val))                               // | || [TRIAD] CATCH   ||
#endif /* OMNI_CATCH_OR */                                                                                           // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] DIVIDE    ||
// || +--[ OMNI_THROW_IF ]------------------------------------------------------------------------------------------====+ || >> OMNI_THROW_IF||
/// @brief Return err_val immediately from the enclosing function if cond evaluates non-zero.                        // | || [B.1] DOC_TH1   ||
/// @note Everyday: Rejects bad input early with a clean status code instead of running onward.                      // | || [B.1] DOC_TH2   ||
/// @note Systems: Statement-safe do/while(0) guard; performs stackless early return cleanly.                        // | || [B.1] DOC_TH3   ||
/// @param[in] cond Failure predicate triggering early function exit when non-zero.                                  // | || [B.1] DOC_TH4   ||
/// @param[in] err_val Error or rollback value returned from the caller function when cond holds.                    // | || [B.1] DOC_TH5   ||
/// @return Does not produce a value; exits the caller function when cond holds, else falls through.                 // | || [B.1] DOC_TH6   ||
#ifndef OMNI_THROW_IF                                                                                                // | ||                 ||
#define OMNI_THROW_IF(cond, err_val) do { if (cond) { return (err_val); } } while (0)                                // | || [TRIAD] THROW   ||
#endif /* OMNI_THROW_IF */                                                                                           // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Build-Time & Runtime Fail-Closed Tripwires | Z=0 TRIPWIRE SURFACE ]-------------------------+ || [B.2] TRIPWIRES ||
// || +--[ OMNI_TRIPWIRE ]------------------------------------------------------------------------------------------====+ || >> OMNI_TRIPWIRE||
/// @brief Register a compile-time structural tripwire blocking unsafe ABI states upfront.                           // | || [B.2] DOC_TW1   ||
/// @note Everyday: Trips the workshop breaker during build if foundational rules break.                             // | || [B.2] DOC_TW2   ||
/// @note Systems: Delegates to OMNI_STATIC_ASSERT for zero-cost compile-time invariant snapping.                    // | || [B.2] DOC_TW3   ||
/// @param[in] cond Constant integral invariant that must remain non-zero across all targets.                        // | || [B.2] DOC_TW4   ||
/// @param[in] uid Unique C identifier suffix for C99 fallback compatibility.                                        // | || [B.2] DOC_TW5   ||
/// @param[in] msg Diagnostic string explaining the broken invariant when the tripwire fires.                        // | || [B.2] DOC_TW6   ||
/// @return Zero runtime code; aborts compilation immediately if cond evaluates zero.                                // | || [B.2] DOC_TW7   ||
#ifndef OMNI_TRIPWIRE                                                                                                // | ||                 ||
#define OMNI_TRIPWIRE(cond, uid, msg) OMNI_STATIC_ASSERT((cond), uid, msg)                                           // | || [TRIAD] WIRE    ||
#endif /* OMNI_TRIPWIRE */                                                                                           // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] DIVIDE    ||
// || +--[ OMNI_TRIPWIRE_GATE ]-------------------------------------------------------------------------------------====+ || >> WIRE_GATE    ||
/// @brief Halt execution cleanly with halt_val if runtime invariant cond evaluates zero.                            // | || [B.2] DOC_WG1   ||
/// @note Everyday: Locks the door into safe-halt mode if an impossible runtime self-check fails.                    // | || [B.2] DOC_WG2   ||
/// @note Systems: Statement-safe do/while(0) fail-closed gate returning halt_val on !(cond).                        // | || [B.2] DOC_WG3   ||
/// @param[in] cond Runtime invariant that must hold non-zero before continuing execution.                           // | || [B.2] DOC_WG4   ||
/// @param[in] halt_val Fatal halt sentinel returned from enclosing function if cond fails.                          // | || [B.2] DOC_WG5   ||
/// @return No expression value; returns halt_val when !(cond), otherwise continues normally.                        // | || [B.2] DOC_WG6   ||
#ifndef OMNI_TRIPWIRE_GATE                                                                                           // | ||                 ||
#define OMNI_TRIPWIRE_GATE(cond, halt_val) do { if (!(cond)) { return (halt_val); } } while (0)                      // | || [TRIAD] GATE    ||
#endif /* OMNI_TRIPWIRE_GATE */                                                                                      // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ Dual-Audience Mental Model & @body_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Defines clear fallback, early-exit, and lock-closed macros without OS overhead.        : || [BODY] HUMAN    ||
// ||   : For Systems Programmers & Architects: Floor 0 Leaf 2 supplies zero-heap stackless triad control flow above    : || [BODY] ENGINE   ||
// ||   :   attrs.h; !__ASSEMBLER__ closes cleanly inside Block 5.                                                      : ||                 ||
// ||   : @body_contract archetype=protocol_prelude|subsystems=2|zero_heap=true|omni_null=true|no_leak=true             : || [BODY] CONTRACT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Triad DAR Cell & Pins     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Edge  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Triad DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static Polarity Pins       : 2 OMNI_STATIC_ASSERT pins verify CATCH ternary & Rev 5 parity.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Pure Non-Destructive Audit : omni_prelude_triad_self_audit checks +1/0/-1/-2 triad paths.    | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Live Catch/Throw/Tripwire  : Active OMNI_TRIPWIRE + OMNI_TRIPWIRE_GATE + THROW + CATCH_OR.   | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Leaf Contract & Dual WHY   : Confirms fail-closed order before width.h & bytes.h load.       | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] Two Compile-Time Signal Triad Polarity Pins | Z=0 CALIBERS ]----------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_CT_1  ||
    (OMNI_CATCH_OR(1, 7, 9) == 7) && (OMNI_CATCH_OR(0, 7, 9) == 9),                                                  // | || [A.1] PIN_CT_2  ||
    prelude_triad_catch_pin,                                                                                         // | || [A.1] PIN_CT_3  ||
    "OMNI_CATCH_OR must evaluate strictly true -> ok_val and false -> fallback_val"                                  // | || [A.1] PIN_CT_4  ||
);                                                                                                                 // ==| || [A.1] PIN_CT_5  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_RV_1  ||
    OMNI_PRELUDE_TRIAD_REV == OMNI_U_CONST(5),                                                                       // | || [A.1] PIN_RV_2  ||
    prelude_triad_rev_pin,                                                                                           // | || [A.1] PIN_RV_3  ||
    "Floor 0 triad leaf must preserve Rev 5 ABI parity"                                                              // | || [A.1] PIN_RV_4  ||
);                                                                                                                 // ==| || [A.1] PIN_RV_5  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Pure Non-Destructive Quad-State Self-Audit | Z=0 RUNTIME PROBE ]----------------------------+ || [A.2] AUDIT     ||
static inline int omni_prelude_triad_gate_probe(                                                                     // | || [A.2] FWD_TG    ||
    bool healthy,                                                                                                    // | || [A.2] FWD_HLT   ||
    bool valid,                                                                                                      // | || [A.2] FWD_VAL   ||
    bool nominal) OMNI_NOEXCEPT;                                                                                     // | || [A.2] FWD_NOM   ||
/// @brief Verify all 4 Catch/Throw/Tripwire branches and parent attrs self-audit non-destructively.                 // | || [A.2] DOC_SA1   ||
/// @note Everyday: Checks proceed (+1), fallback (0), reject (-1), and halt (-2) paths cleanly.                     // | || [A.2] DOC_SA2   ||
/// @note Systems: Pure stack check over omni_prelude_attrs_self_audit() and triad_gate_probe().                     // | || [A.2] DOC_SA3   ||
/// @return True when parent attributes and all four triad return paths pass cleanly.                                // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_prelude_triad_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2] SELF      ||
  return omni_prelude_attrs_self_audit()                                                                             // | || [A.2] CHK_ATTR  ||
      && (omni_prelude_triad_gate_probe(true, true, true) == 1)                                                      // | || [A.2] CHK_POS1  ||
      && (omni_prelude_triad_gate_probe(true, true, false) == 0)                                                     // | || [A.2] CHK_ZERO  ||
      && (omni_prelude_triad_gate_probe(true, false, true) == -1)                                                    // | || [A.2] CHK_NEG1  ||
      && (omni_prelude_triad_gate_probe(false, true, true) == -2);                                                   // | || [A.2] SELF_DONE ||
}                                                                                                                    // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Live Catch / Throw / Tripwire Interlock Gate | Z=0 INTERLOCK ]---------------------------------+ || [A.3] TRIAD     ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_PRELUDE_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_CATCH_OR(1, 1, 0) == 1),                                // | || [A.3] WIRE_2    ||
    prelude_triad_leaf_wire,                                                                                         // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 0 triad leaf Rev 5 & OMNI_CATCH_OR polarity must hold"                                          // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Execute live Catch/Throw/Tripwire gate producing quad-state +1/0/-1/-2 verdict cleanly.                   // | || [A.3] DOC_TG1   ||
/// @note Everyday: Verifies all four exit paths work properly before higher leaves rely on them.                    // | || [A.3] DOC_TG2   ||
/// @note Systems: Executes OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CATCH_OR sequentially.                       // | || [A.3] DOC_TG3   ||
/// @param[in] healthy False triggers -2 HALT via OMNI_TRIPWIRE_GATE before input checks run.                        // | || [A.3] DOC_TG4   ||
/// @param[in] valid False triggers -1 ROLLBACK via OMNI_THROW_IF.                                                   // | || [A.3] DOC_TG5   ||
/// @param[in] nominal Selects +1 PROCEED vs 0 AWAIT fallback via OMNI_CATCH_OR.                                     // | || [A.3] DOC_TG6   ||
/// @return Signed quad-state T4 integer verdict (+1, 0, -1, or -2).                                                 // | || [A.3] DOC_TG7   ||
OMNI_NODISCARD static inline int omni_prelude_triad_gate_probe(                                                      // | || [A.3] TRIAD_FN  ||
    bool healthy,                                                                                                    // | || [A.3] PAR_HLT   ||
    bool valid,                                                                                                      // | || [A.3] PAR_VAL   ||
    bool nominal) OMNI_NOEXCEPT {                                                                                    // | || [A.3] PAR_NOM   ||
  OMNI_TRIPWIRE_GATE(healthy, -2);                                                                                   // | || [A.3] GATE_WIRE ||
  OMNI_THROW_IF(!valid, -1);                                                                                         // | || [A.3] THROW_IF  ||
  return OMNI_CATCH_OR(nominal, 1, 0);                                                                               // | || [A.3] CATCH_OR  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms every fail-safe exit path fires in exact safety order before proceeding.      : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Activates Floor 0 Signal Triad DAR cell with 2 static pins, 1 static    : || [A.4] ENGINE    ||
// ||   :   tripwire, and live +1/0/-1/-2 verification prior to AUDIT --> CLOSING.                                      : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=3             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Triad Epilogue       | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Identity & T4 | [C.2] Polyglot Close | [C.3] WHY & Contract | [C.4] WEB  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.N) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Header Seal & Quad-State T4 Switch : OMNI_PRELUDE_TRIAD_HEADER_ID & 4 T4 switch states.                 | || [C.0] ITEM_1    ||
// || | - [C.2] Polyglot Extern-C & ASM Guard Pop  : Closes B.1 !__ASSEMBLER__ & O.2 extern "C" cleanly at floor exit.  | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_4    ||
// || | - [EXEC] [OMITTED] Pure Atomic Leaf Header : Leaf exports no main() entrypoint.                                 | || [C.0] ITEM_OMIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.1] PORT      ||
/** @brief Canonical Track 0 Floor 0 Leaf 2 identity seal matching Block 1 @id. */                                   // | ||                 ||
#define OMNI_PRELUDE_TRIAD_HEADER_ID "omnicode.track0.bedrock.prelude.triad.h"                                       // | || [C.1] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified Catch/Throw/Tripwire ordering & Rev 5 polarity across C99..23 & C++11..23 )| || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Holds cleanly for width.h, bytes.h & Floor 1..7 triad consumers )                   | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing triad polarity probe or OMNI_THROW_IF / OMNI_CATCH_OR override clash )      | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( Corrupted tripwire lock or open !__ASSEMBLER__ guard leakage )                      | || [C.1] POS_4     ||
// || | - batons   : bedrock/prelude/width.h | bedrock/prelude/bytes.h | bedrock/prelude.h                              | || [C.1] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.2] CPP_ASM   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C++] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.3: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.3] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms all four safety switch branches seal cleanly for Floor 0..7 consumers.        : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly before width.h & bytes.h.       : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.4] 3RD_KEY   ||
// ||   : @scripture_third_key Deuteronomy 3:7 (open:WEB) [C20.123[000+-]]                                              : || [C.4] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIAD_H */
