// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | C99..C23 TU Axioms & Fallbacks    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Self-Hdr | O.2 Firewall | O.3 TU Axioms | O.4 Fallback | O.5 Tri-Aud | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & C99..C23 Translation Unit Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_opening.unit : Pure ISO C99..C23 translation unit or standalone probe (`c_opening.probe`) intake.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] File Doc & Self-Hdr  : Hoverable @file doc + paired self-header #include (no #ifndef).     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Zero-Libc Firewall   : Freestanding stddef/stdint/stdbool without file-wide extern "C".    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] TU Private Axioms    : Self-header ABI rev lock (O.3.1) + TU host/enum pins (O.3.2).       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Config & .rodata     : __has_include seam, clamps, .rodata state & 16B TU Proof Sheet POD. | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Aud Model & Gate : TU axiom/fallback model + verified class=c_opening.unit gate.       | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Self-Header Anchor | Z=0 THRESHOLD ]----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and includes the paired self-header first with zero #ifndef once-guard.| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Compiling the paired header first catches missing header includes at line 1 before TU code runs.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Real .c units include "<module>.h" first; this standalone template anchors Floor 0 bedrock/prelude. | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Hoverable File Brief & Paired Self-Header Anchor ([MIN/REQ]) ]------------------------------------- | || [O.1.1] SELF    ||
// || | - - [ Group O.1.1.a: File Docstring & Self-Header Inclusion ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/**
 * @file
 * @brief Track N ISO C99..C23 translation unit axiom, config, and fallback intake.
 * @note Invariant: Freestanding, zero-heap C99..C23 TU anchored directly to paired self-header.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if hosted libc or heap allocation leaks.
 */                                                                                                                  // | || [O.1] FILE_DOC  ||
#if defined(__has_include)                                                                                           // | || [O.1] HAS_SELF  ||
#if __has_include("omni_template_self.h")                                                                            // | || [O.1] PROBE_SLF ||
#include "omni_template_self.h"                                                                                    // ==| || [PIN] SELF_HDR  ||
#endif                                                                                                               // | || [O.1] END_PRB   ||
#endif                                                                                                               // | || [O.1] END_HAS   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Libc Translation Unit Firewall | Z=0 FIREWALL ]---------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits minimal freestanding C headers (<stddef.h>, <stdint.h>, pre-C23 <stdbool.h>) without libc.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Pure .c units compile strictly under C99..C23, so file-wide extern "C" and __ASSEMBLER__ are noise. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Guards <stdbool.h> away from C23+ native bool while keeping hosted <stdio.h>/<stdlib.h> forbidden.  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Freestanding Standard Types & C23 Bool Guard ([MIN/REQ]) ]----------------------------------------- | || [O.2.1] FIREWL  ||
// || | - - [ Group O.2.1.a: Zero-Libc Fixed-Width Types ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
#include <stddef.h>                                                                                                  // | || [!] ZERO_LIBC   ||
#include <stdint.h>                                                                                                  // | || [O.2] STDINT    ||
#if !defined(__cplusplus) && (!defined(__STDC_VERSION__) || (__STDC_VERSION__ < 202311L))                            // | || [O.2] C23_BOOL  ||
#include <stdbool.h>                                                                                                 // | || [O.2] STDBOOL   ||
#endif                                                                                                               // | || [O.2] END_BOOL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Translation-Unit Private Axioms & Self-Header ABI Lock | Z=0 AXIOMS ]----------------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Verifies self-header Rev 5 ABI parity at t=0 and locks TU-private immutable batch/retry corridors.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeping private unit constants inside Block 2 prevents magic literals in Block 3 and header bloat.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 enforces non-zero prelude mask + corridor walls; O.3.2 exposes hoverable TU enum constants.   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Self-Header ABI Seam Lock & Immutable TU Corridor Walls ([MIN/REQ]) ]------------------------------ | || [O.3.1] AXIOMS  ||
// || | - - [ Group O.3.1.a: Floor 0 Revision/Mask Guards & TU Ceiling Pins ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
#if (OMNI_PRELUDE_INTERFACE_REV != OMNI_U_CONST(5))                                                                  // | || [O.3.1] CHK_REV ||
#error "Self-header Floor 0 prelude interface revision mismatch (expected Rev 5)"                                    // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_REV ||
#if (OMNI_PRELUDE_MASK_ALL == OMNI_U_CONST(0))                                                                       // | || [O.3.1] CHK_MSK ||
#error "Self-header Floor 0 prelude mask must be non-zero"                                                           // | || [O.3.1] ERR_MSK ||
#endif                                                                                                               // | || [O.3.1] END_MSK ||
/**
 * @brief Immutable translation-unit revision pin matched against paired header (`Rev 5`).
 * @note Value: Fixed at `5`; enforced by Block 4 `A.1` TU static assertions.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on TU revision mismatch.
 */                                                                                                                  // | || [O.3.1] DOC_REV ||
#define OMNI_TMPL_UNIT_REV_PIN OMNI_U_CONST(5)                                                                     // ==| || [PIN] REV=5     ||
/**
 * @brief Unoverrideable lower wall bounding TU batch fallback overrides (`1`).
 * @note Invariant: Verified statically against `OMNI_TMPL_UNIT_MIN_BATCH` by fallback clamps.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on floor inversion.
 */                                                                                                                  // | || [O.3.1] DOC_BMN ||
#define OMNI_TMPL_UNIT_BATCH_ABS_MIN OMNI_U_CONST(1)                                                                 // | || [PIN] B_MIN=1   ||
/**
 * @brief Unoverrideable zero-heap upper wall bounding TU batch fallback overrides (`64`).
 * @note Invariant: Protects TU stack storage under `ALLOC_ZERO_HEAP`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on ceiling breach.
 */                                                                                                                  // | || [O.3.1] DOC_BMX ||
#define OMNI_TMPL_UNIT_BATCH_ABS_MAX OMNI_U_CONST(64)                                                                // | || [PIN] B_MAX=64  ||
/**
 * @brief Unoverrideable upper wall bounding TU retry-budget fallback overrides (`16`).
 * @note Invariant: Guarantees bounded O(1) retry termination with zero infinite loops.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on retry ceiling breach.
 */                                                                                                                  // | || [O.3.1] DOC_RMX ||
#define OMNI_TMPL_UNIT_RETRY_ABS_MAX OMNI_U_CONST(16)                                                                // | || [PIN] R_MAX=16  ||
// || | ---[ O.3.2: Static Host Probes & Hoverable TU-Private Axiom Enum Mirrors ([STD]) ]----------------------------- | || [O.3.2] HOST    ||
// || | - - [ Group O.3.2.a: Host Width Probes & TU Axiom Enum Mirror ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.2.a   ||
/**
 * @brief Static host binary word width witnessed from Floor 0 prelude inside this TU.
 * @note Invariant: Mirrors `OMNI_HOST_WORD_BITS` with zero hosted headers.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on host width drift.
 */                                                                                                                  // | || [O.3.2] DOC_HBT ||
#define OMNI_TMPL_UNIT_HOST_BITS OMNI_HOST_WORD_BITS                                                                 // | || [HOST] BITS     ||
/**
 * @brief Static host dual-rail trit lane count witnessed from Floor 0 prelude inside this TU.
 * @note Invariant: Mirrors `OMNI_HOST_TRIT_LANES` (`host bits / 2`).
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on host trit-lane drift.
 */                                                                                                                  // | || [O.3.2] DOC_HTR ||
#define OMNI_TMPL_UNIT_HOST_TRITS OMNI_HOST_TRIT_LANES                                                               // | || [HOST] TRITS    ||
/**
 * @brief Typed TU-private compile-time mirror of immutable axioms for clangd hover tooltips.
 * @note Invariant: Enumerators match `O.3.1` macro pins 1:1.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` if typed mirror diverges.
 */                                                                                                                  // | || [O.3.2] DOC_AXE ||
enum omnicode_template_unit_axioms {                                                                                 // | || [O.3.2] AX_ENUM ||
  OMNI_TMPL_UNIT_AXIOM_REV = 5,   /**< Immutable Rev 5 TU seam lock (OMNI_TMPL_UNIT_REV_PIN). */                     // | || [O.3.2] AX_REV  ||
  OMNI_TMPL_UNIT_AXIOM_BMIN = 1,  /**< Absolute batch floor (OMNI_TMPL_UNIT_BATCH_ABS_MIN). */                       // | || [O.3.2] AX_MIN  ||
  OMNI_TMPL_UNIT_AXIOM_BMAX = 64, /**< Absolute batch ceiling (OMNI_TMPL_UNIT_BATCH_ABS_MAX). */                     // | || [O.3.2] AX_MAX  ||
  OMNI_TMPL_UNIT_AXIOM_RMAX = 16  /**< Absolute retry ceiling (OMNI_TMPL_UNIT_RETRY_ABS_MAX). */                     // | || [O.3.2] AX_RMAX ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: TU Config Override Seam, Quarantined Fallbacks & .rodata State | Z=0 FALLBACK ]------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes generated TU config first, falls back to clamped rungs, and binds .rodata default state.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Hardcoded TU limits act only as survival fallbacks bounded by immutable walls when data is absent.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes __has_include/-D; O.4.2 clamps #ifndef rungs; O.4.3 defines TU state + .rodata default.| || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External TU Config Intake Seam (__has_include & Build Override Latch) ([STD]) ]-------------------- | || [O.4.1] CFGSEAM ||
// || | - - [ Group O.4.1.a: Generated Header Probe & TU Injection Latch ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("omni_template_unit.gen.h")                                                                        // | || [O.4.1] PROBE_H ||
#include "omni_template_unit.gen.h"                                                                                  // | || [O.4.1] LOAD_H  ||
/**
 * @brief Latch set to `1` when a generated TU config header was loaded at compile time.
 * @note Invariant: Feeds `OMNI_TMPL_UNIT_CFG_INJECTED` provenance cleanly.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` records generated-config provenance.
 */                                                                                                                  // | || [O.4.1] DOC_GN1 ||
#define OMNI_TMPL_UNIT_HAS_GEN 1                                                                                     // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TMPL_UNIT_HAS_GEN                                                                                       // | || [O.4.1] CHK_GEN ||
/**
 * @brief Latch set to `0` when no generated TU config header was present at compile time.
 * @note Invariant: Routes TU startup calmly onto `O.4.2` fallback rungs.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` records fallback provenance.
 */                                                                                                                  // | || [O.4.1] DOC_GN0 ||
#define OMNI_TMPL_UNIT_HAS_GEN 0                                                                                     // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if (OMNI_TMPL_UNIT_HAS_GEN > 0) || defined(OMNI_TMPL_UNIT_IDEAL_BATCH)                                              // | || [O.4.1] CHK_IN1 ||
/**
 * @brief Compile-time TU provenance: `1` when generated header or `-D` ideal batch supplied values.
 * @note Invariant: Stored in `k_omni_tmpl_unit_fallback.cfg_injected`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if injected values breach `O.4.2` clamps.
 */                                                                                                                  // | || [O.4.1] DOC_IN1 ||
#define OMNI_TMPL_UNIT_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON  ||
#elif defined(OMNI_TMPL_UNIT_RETRY_CAP) || defined(OMNI_TMPL_UNIT_MAX_BATCH)                                         // | || [O.4.1] CHK_IN2 ||
/**
 * @brief Compile-time TU provenance: `1` when `-D` retry or max batch override supplied values.
 * @note Invariant: Stored in `k_omni_tmpl_unit_fallback.cfg_injected`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if overrides breach `O.4.2` clamps.
 */                                                                                                                  // | || [O.4.1] DOC_IN2 ||
#define OMNI_TMPL_UNIT_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/**
 * @brief Compile-time TU provenance: `0` when pure Block 2 survival fallback rungs apply.
 * @note Invariant: Keeps `.rodata` survival state deterministic without external configs.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` marks fallback TU provenance.
 */                                                                                                                  // | || [O.4.1] DOC_IN0 ||
#define OMNI_TMPL_UNIT_CFG_INJECTED 0                                                                                // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined TU Fallback Rungs & Compile-Time Axiom Corridor Clamp ([MIN/REQ]) ]-------------------- | || [O.4.2] RUNGS   ||
// || | - - [ Group O.4.2.a: Batch/Retry Fallback Defaults & Preprocessor Clamps ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.2.a   ||
#ifndef OMNI_TMPL_UNIT_MIN_BATCH                                                                                     // | || [O.4.2] IF_MIN  ||
/**
 * @brief Quarantined TU survival minimum batch fallback (default `1`; bounded by `ABS_MIN`).
 * @note Invariant: `BATCH_ABS_MIN <= MIN_BATCH <= IDEAL_BATCH`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on TU corridor inversion.
 */                                                                                                                  // | || [O.4.2] DOC_MIN ||
#define OMNI_TMPL_UNIT_MIN_BATCH OMNI_U_CONST(1)                                                                     // | || [PIN] MIN_B=1   ||
#endif /* OMNI_TMPL_UNIT_MIN_BATCH */                                                                                // | || [O.4.2] END_MIN ||
#ifndef OMNI_TMPL_UNIT_IDEAL_BATCH                                                                                   // | || [O.4.2] IF_IDL  ||
/**
 * @brief Quarantined TU ideal batch fallback (default `16`; overridable by config/build).
 * @note Invariant: `MIN_BATCH <= IDEAL_BATCH <= MAX_BATCH`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on TU corridor inversion.
 */                                                                                                                  // | || [O.4.2] DOC_IDL ||
#define OMNI_TMPL_UNIT_IDEAL_BATCH OMNI_U_CONST(16)                                                                  // | || [DFLT] IDL_B=16 ||
#endif /* OMNI_TMPL_UNIT_IDEAL_BATCH */                                                                              // | || [O.4.2] END_IDL ||
#ifndef OMNI_TMPL_UNIT_MAX_BATCH                                                                                     // | || [O.4.2] IF_MAX  ||
/**
 * @brief Quarantined TU upper batch ceiling fallback (default `64`; clamped by `ABS_MAX`).
 * @note Invariant: `IDEAL_BATCH <= MAX_BATCH <= BATCH_ABS_MAX`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on ceiling breach.
 */                                                                                                                  // | || [O.4.2] DOC_MAX ||
#define OMNI_TMPL_UNIT_MAX_BATCH OMNI_U_CONST(64)                                                                    // | || [PIN] MAX_B=64  ||
#endif /* OMNI_TMPL_UNIT_MAX_BATCH */                                                                                // | || [O.4.2] END_MAX ||
#ifndef OMNI_TMPL_UNIT_RETRY_CAP                                                                                     // | || [O.4.2] IF_RTY  ||
/**
 * @brief Quarantined TU retry budget fallback (default `4`; clamped by `RETRY_ABS_MAX`).
 * @note Invariant: `RETRY_CAP <= RETRY_ABS_MAX` checked statically below.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on retry ceiling breach.
 */                                                                                                                  // | || [O.4.2] DOC_RTY ||
#define OMNI_TMPL_UNIT_RETRY_CAP OMNI_U_CONST(4)                                                                     // | || [DFLT] RETRY=4  ||
#endif /* OMNI_TMPL_UNIT_RETRY_CAP */                                                                                // | || [O.4.2] END_RTY ||
#if (OMNI_TMPL_UNIT_MIN_BATCH < OMNI_TMPL_UNIT_BATCH_ABS_MIN)                                                        // | || [O.4.2] CLM_AMN ||
#error "TU fallback MIN_BATCH breached absolute lower wall"                                                          // | || [O.4.2] ERR_AMN ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if (OMNI_TMPL_UNIT_MIN_BATCH > OMNI_TMPL_UNIT_IDEAL_BATCH)                                                          // | || [O.4.2] CLM_LO  ||
#error "TU fallback ordering violated: MIN_BATCH must be <= IDEAL_BATCH"                                             // | || [O.4.2] ERR_LO  ||
#endif                                                                                                               // | || [O.4.2] END_CLO ||
#if (OMNI_TMPL_UNIT_IDEAL_BATCH > OMNI_TMPL_UNIT_MAX_BATCH)                                                          // | || [O.4.2] CLM_HI  ||
#error "TU fallback ordering violated: IDEAL_BATCH must be <= MAX_BATCH"                                             // | || [O.4.2] ERR_HI  ||
#endif                                                                                                               // | || [O.4.2] END_CHI ||
#if (OMNI_TMPL_UNIT_MAX_BATCH > OMNI_TMPL_UNIT_BATCH_ABS_MAX)                                                        // | || [O.4.2] CLM_AMX ||
#error "TU fallback MAX_BATCH breached absolute zero-heap ceiling"                                                   // | || [O.4.2] ERR_AMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if (OMNI_TMPL_UNIT_RETRY_CAP > OMNI_TMPL_UNIT_RETRY_ABS_MAX)                                                        // | || [O.4.2] CLM_RTY ||
#error "TU fallback RETRY_CAP breached absolute retry ceiling"                                                       // | || [O.4.2] ERR_RTY ||
#endif                                                                                                               // | || [O.4.2] END_RTY ||
// || | ---[ O.4.3: TU-Private Opaque State Record & W^X .rodata Survival Fallback Table ([STD]) ]--------------------- | || [O.4.3] ONTOLOGY||
// || | - - [ Group O.4.3.a: 16B TU State, 16B Proof Sheet & W^X .rodata Descriptor ] - - - - - - - - - - - - - - - - - | || [GRP] O.4.3.a   ||
/**
 * @brief TU-private 16B stack/rodata state descriptor kept hidden from public .h ABI consumers.
 *
 * Verified by Block 3 `B.1.1` `omni_tmpl_unit_state_valid` before any batch clamp executes.
 */                                                                                                                  // | || [O.4.3] DOC_CTX ||
typedef struct omnicode_template_unit_state {                                                                        // | || [O.4.3] CTX_STR ||
  uint32_t rev_tag;      /**< Interface rev lock matched against OMNI_TMPL_UNIT_REV_PIN (0..3). */                   // | || [POD] REV_TAG   ||
  uint32_t batch_cap;    /**< Active batch capacity inside fallback corridor (bytes 4..7). */                        // | || [POD] BATCH_CAP ||
  uint32_t retry_cap;    /**< Active retry budget bounded by RETRY_ABS_MAX (bytes 8..11). */                         // | || [POD] RETRY_CAP ||
  uint32_t cfg_injected; /**< Provenance latch (0 = fallback, 1 = build/header injected; 12..15). */                 // | || [POD] INJECTED  ||
} omnicode_template_unit_state_t;                                                                                  // ==| || [POD] END_CTX   ||
/**
 * @brief TU-private 16B zero-padding Proof Sheet sealing Block 4 criteria & earned baton.
 *
 * Synthesized once (`1x`) in Block 4 `A.5` `omni_tmpl_unit_proof_sheet` and consumed by Block 5
 * `C.1` and `C.4` without re-running TU self-audit or edge probes.
 */                                                                                                                  // | || [O.4.3] DOC_PS  ||
typedef struct omnicode_template_unit_proof_sheet {                                                                  // | || [O.4.3] PS_STR  ||
  uint32_t earned_baton;    /**< Non-zero baton iff valid & non-fault (bytes 0..3). */                               // | || [POD] PS_BATON  ||
  uint16_t criteria_mask;   /**< 4-bit section pass bitmask (0x000F clean; bytes 4..5). */                           // | || [POD] PS_MASK   ||
  uint16_t escalation_code; /**< Rank-0 error code OMNI_TEMPLATE_ERR_* (bytes 6..7). */                              // | || [POD] PS_ESC    ||
  int8_t sec1_verify;       /**< Section 1 Always-Pass verdict (+1/-1/-2; byte 8). */                                // | || [POD] PS_SEC1   ||
  int8_t sec2_validate;     /**< Section 2 Never-Fail verdict (+1/-1; byte 9). */                                    // | || [POD] PS_SEC2   ||
  int8_t sec3_triad;        /**< Section 3 Triad-Gate verdict (+1/0/-1/-2; byte 10). */                              // | || [POD] PS_SEC3   ||
  int8_t sec4_emerge;       /**< Section 4 Edge-Probe verdict (+1/-1; byte 11). */                                   // | || [POD] PS_SEC4   ||
  int8_t validity;          /**< Structural validity (+1 valid, -1 invalid, -2 halt; 12). */                         // | || [POD] PS_VALID  ||
  int8_t soundness;         /**< Runtime soundness (+1 full, 0 await, -1 fault; byte 13). */                         // | || [POD] PS_SOUND  ||
  int8_t t4_verdict;        /**< Monotone meet across sections (+1/0/-1/-2; byte 14). */                             // | || [POD] PS_T4     ||
  uint8_t reserved;         /**< Explicit zero alignment pad (must be 0; byte 15). */                                // | || [POD] PS_PAD    ||
} omnicode_template_unit_proof_sheet_t;                                                                            // ==| || [POD] END_PS    ||
/**
 * @brief W^X read-only `.rodata` survival fallback descriptor for zero-heap TU startup.
 * @note Invariant: Immutable 16B `static const` descriptor verified by Block 3 `B.1.1`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` if `.rodata` fallback fails self-audit.
 */                                                                                                                  // | || [O.4.3] DOC_ROD ||
OMNI_MAYBE_UNUSED static const omnicode_template_unit_state_t k_omni_tmpl_unit_fallback = {                          // | || [O.4.3] ROD_OPN ||
  OMNI_TMPL_UNIT_REV_PIN, OMNI_TMPL_UNIT_IDEAL_BATCH,                                                                // | || [O.4.3] ROD_V1  ||
  OMNI_TMPL_UNIT_RETRY_CAP, OMNI_TMPL_UNIT_CFG_INJECTED                                                              // | || [O.4.3] ROD_V2  ||
};                                                                                                                 // ==| || [O.4.3] ROD_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Loads its paired header first, locks safe backup numbers in read-only memory, and      : || [O.5] HUMAN     ||
// ||   :   keeps private helper settings inside this C file so external configs can guide execution without surprises. : || [O.5] HUMAN+    ||
// ||   : For Intermediate Developers: Guards non-zero OMNI_PRELUDE_MASK_ALL (surviving 0xFF and 14-leaf 0x3FFF masks)  : || [O.5] INTERMED  ||
// ||   :   and organizes O.1..O.4 under 4-level Subsection->Group chambers with dotted `c_opening.unit` classification.: || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Completes Static Hemisphere X for pure C99..C23 translation units with  : || [O.5] ENGINE    ||
// ||   :   self-header ABI verification, zero-heap .rodata fallback tables, and closed clangd /** */ hovers.           : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_opening.unit | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true     : || [O.6] POSTURE   ||
// ||   : @intake_posture+ extern_c=false | asm_safe=false | width_ceiling=143 | record_bytes=144 | no_leak=true        : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ audience=tri | schema_tier=template_schema | subsections=7 | groups=7                        : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (class=c_opening.unit); yielding across OPENING --> BODY to Block 3 TU functions. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
