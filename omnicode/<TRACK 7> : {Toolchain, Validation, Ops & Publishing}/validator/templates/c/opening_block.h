// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | C99..C23 Axioms, Config & Fallback | [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Fallback & POD | O.5 Tri-Aud | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Class A C Leaf Header Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_opening.header : Polyglot C99..C23 + C++11..C++23 leaf header axiom, config & fallback manifold.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] File Doc & Guard      : Hoverable @file docstring + once-guard matched at EOF in Block 5.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Polyglot Firewall     : Freestanding stddef/stdint/stdbool, __ASSEMBLER__ & extern "C".    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Unoverrideable Axioms : Rev/width/corridor + Rank-0 error pins (O.3.1) & host/enums (O.3.2)| || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Config, Fallback, POD : __has_include seam, clamps, rails, 20B Card & 16B Proof Sheet.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Aud Model & Gate  : Tri-audience mental model + verified @intake_posture handshake.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical include once-guard matched at EOF in Block 5.            | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-orphan Block 2 folding prevents macro loops while giving clangd/Doxygen a clean file doc root. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Leaf headers lock #ifndef/#define here; split-guard sub-orchestrators use opening_block_sub_orch.h. | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Hoverable File Brief & Canonical Once-Guard ([MIN/REQ]) ]------------------------------------------ | || [O.1.1] GUARD   ||
// || | - - [ Group O.1.1.a: File Docstring & Include Guard Latch ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/**
 * @file
 * @brief Track N C99..C23 and C++11..C++23 axiom, config, and fallback intake manifold.
 * @note Invariant: Freestanding, zero-heap, ASM-safe polyglot header under Option A 143+1 framing.
 * @note DAR: `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]` if once-guard or extern-C envelope drifts.
 */                                                                                                                  // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACKN_MODULE_TEMPLATE_H                                                                            // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACKN_MODULE_TEMPLATE_H                                                                          // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Libc Freestanding Firewall & Polyglot Extern-C Baton | Z=0 FIREWALL ]-----------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits Floor 0 prelude plus minimal freestanding C types while blocking hosted libc/heap bloat.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps C99..C23, C++11..C++23, and ASM compilation clean; guards bool on pre-C23 without hosted I/O. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Guards __ASSEMBLER__ away from C types and opens extern "C" closed deterministically in Block 5.    | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Freestanding Prelude, C Types & Polyglot Extern-C Linkage ([MIN/REQ]) ]---------------------------- | || [O.2.1] FIREWL  ||
// || | - - [ Group O.2.1.a: Zero-Libc Includes & Extern-C Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#include <stddef.h>                                                                                                  // | || [!] ZERO_LIBC   ||
#include <stdint.h>                                                                                                  // | || [O.2] STDINT    ||
#if !defined(__cplusplus) && (!defined(__STDC_VERSION__) || (__STDC_VERSION__ < 202311L))                            // | || [O.2] C23_BOOL  ||
#include <stdbool.h>                                                                                                 // | || [O.2] STDBOOL   ||
#endif                                                                                                               // | || [O.2] END_BOOL  ||
#ifdef __cplusplus                                                                                                   // | || [C++] CPP_IF    ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Physical & ABI Axioms + Static Host Probes | Z=0 AXIOMS ]-------------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks immutable Rev 5 ABI pins, bit/trit ladder, Rank-0 error codes, walls & static host probes.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Hard constants live ONLY in Block 2 so Body code stays statically dynamic and dynamically static.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe axioms + Rank-0 error band; O.3.2 mirrors host probes + hoverable enum pins.    | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable ABI, Bit-Trit Ladder, Walls & Rank-0 Error Band ([MIN/REQ]) ]------------------- | || [O.3.1] AXIOMS  ||
// || | - - [ Group O.3.1.a: Immutable ABI Revision, Width Ladder & Corridor Walls ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * @brief Immutable module interface ABI revision pin (`Rev 5`).
 * @note Value: Fixed at `5`; validated at compile time in Block 4 `A.1`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on ABI revision drift.
 */                                                                                                                  // | || [O.3.1] DOC_REV ||
#define OMNI_TEMPLATE_INTERFACE_REV OMNI_U_CONST(5)                                                                // ==| || [PIN] REV=5     ||
/**
 * @brief Immutable survival word minimum bits (`16`-bit rung).
 * @note Invariant: Must equal `2 * OMNI_TEMPLATE_TRIT_MIN_LANES`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on bit/trit ladder skew.
 */                                                                                                                  // | || [O.3.1] DOC_WMN ||
#define OMNI_TEMPLATE_WORD_MIN_BITS OMNI_U_CONST(16)                                                                 // | || [PIN] W_MIN=16  ||
/**
 * @brief Immutable ceiling word width bits (`64`-bit rung).
 * @note Invariant: Must equal `2 * OMNI_TEMPLATE_TRIT_MAX_LANES`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on bit/trit ladder skew.
 */                                                                                                                  // | || [O.3.1] DOC_WMX ||
#define OMNI_TEMPLATE_WORD_MAX_BITS OMNI_U_CONST(64)                                                                 // | || [PIN] W_MAX=64  ||
/**
 * @brief Immutable survival dual-rail trit minimum lanes (`8`-trit rung).
 * @note Invariant: Paired 1:2 with `OMNI_TEMPLATE_WORD_MIN_BITS`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on trit-floor skew.
 */                                                                                                                  // | || [O.3.1] DOC_TMN ||
#define OMNI_TEMPLATE_TRIT_MIN_LANES OMNI_U_CONST(8)                                                                 // | || [PIN] T_MIN=8   ||
/**
 * @brief Immutable ceiling dual-rail trit lanes (`32`-trit rung).
 * @note Invariant: Paired 1:2 with `OMNI_TEMPLATE_WORD_MAX_BITS`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on trit-ceiling skew.
 */                                                                                                                  // | || [O.3.1] DOC_TMX ||
#define OMNI_TEMPLATE_TRIT_MAX_LANES OMNI_U_CONST(32)                                                                // | || [PIN] T_MAX=32  ||
/**
 * @brief Unoverrideable physical floor wall bounding fallback `MIN_CAP` overrides (`8`).
 * @note Invariant: Checked statically by fallback `#error` corridor clamps.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` if build override breaches floor.
 */                                                                                                                  // | || [O.3.1] DOC_AMN ||
#define OMNI_TEMPLATE_ABS_MIN_CAP OMNI_U_CONST(8)                                                                    // | || [PIN] ABS_MIN=8 ||
/**
 * @brief Unoverrideable zero-heap stack ceiling wall bounding fallback `MAX_CAP` (`1024`).
 * @note Invariant: Protects stack frames under `ALLOC_ZERO_HEAP`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if capacity exceeds stack cap.
 */                                                                                                                  // | || [O.3.1] DOC_AMX ||
#define OMNI_TEMPLATE_ABS_MAX_CAP OMNI_U_CONST(1024)                                                                 // | || [PIN] ABS_MAX   ||
// || | - - [ Group O.3.1.b: Rank-0 Module Error Code Band (16-Bit Atomic Pins) ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.b   ||
/**
 * @brief Rank-0 clear error code (`0x0000`: zero error condition).
 * @note Value: `0x0000` certifies nominal `+1:PROCEED` or resting `0:AWAIT` posture.
 * @note DAR: Clear baseline paired with `[E-LANG-0101..0104]`.
 */                                                                                                                  // | || [O.3.1] DOC_E0  ||
#define OMNI_TEMPLATE_ERR_OK OMNI_U_CONST(0x0000)                                                                    // | || [ERR] OK=0x0000 ||
/**
 * @brief Rank-0 error code: null pointer or missing caller sink (`0x0F01`).
 * @note Invariant: Returned whenever an output sink is `OMNI_NULL`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on null pointer violation.
 */                                                                                                                  // | || [O.3.1] DOC_E1  ||
#define OMNI_TEMPLATE_ERR_NULL_PTR OMNI_U_CONST(0x0F01)                                                              // | || [ERR] NULL_PTR  ||
/**
 * @brief Rank-0 error code: caller ABI revision pin mismatch (`0x0F02`).
 * @note Invariant: Emitted by Block 3 `B.1` when `version_tag != OMNI_TEMPLATE_INTERFACE_REV`.
 * @note DAR: `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]` on stale ABI revision.
 */                                                                                                                  // | || [O.3.1] DOC_E2  ||
#define OMNI_TEMPLATE_ERR_REV_MISMATCH OMNI_U_CONST(0x0F02)                                                          // | || [ERR] REV_BAD   ||
/**
 * @brief Rank-0 error code: requested capacity breached `MIN..MAX` corridor (`0x0F03`).
 * @note Invariant: Emitted when `flags < MIN_CAP` or `flags > MAX_CAP`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on corridor breach.
 */                                                                                                                  // | || [O.3.1] DOC_E3  ||
#define OMNI_TEMPLATE_ERR_CORRIDOR OMNI_U_CONST(0x0F03)                                                              // | || [ERR] CORRIDOR  ||
/**
 * @brief Rank-0 error code: Block 4 self-audit or triad tripwire halted (`0x0F04`).
 * @note Invariant: Locks Block 5 commit gate closed until Operator repair.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on preflight tripwire.
 */                                                                                                                  // | || [O.3.1] DOC_E4  ||
#define OMNI_TEMPLATE_ERR_TRIPWIRE OMNI_U_CONST(0x0F04)                                                              // | || [ERR] TRIPWIRE  ||
// || | ---[ O.3.2: Static Host Width/Trit Probes & Hoverable Axiom Enum Mirrors ([STD]) ]----------------------------- | || [O.3.2] HOST    ||
// || | - - [ Group O.3.2.a: Host Width Probes, OMNI_ENUM_U32 Guard & Axiom Enum ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.2.a   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
#ifndef OMNI_ENUM_U32                                                                                                // | || [O.3.2] IF_EU32 ||
/**
 * @brief Portable C99..C23 / C++11..23 enum underlying-type specifier fallback.
 * @note Invariant: Expands empty on C99..C17 when Floor 0 prelude did not override it.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` on dialect compatibility drift.
 */                                                                                                                  // | || [O.3.2] DOC_EU  ||
#define OMNI_ENUM_U32                                                                                                // | || [O.3.2] DEF_EU  ||
#endif /* OMNI_ENUM_U32 */                                                                                           // | || [O.3.2] END_EU  ||
/**
 * @brief Static host binary word width resolved cleanly from Floor 0 prelude.
 * @note Invariant: Bounded inside `[OMNI_TEMPLATE_WORD_MIN_BITS..OMNI_TEMPLATE_WORD_MAX_BITS]`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on unsupported host word width.
 */                                                                                                                  // | || [O.3.2] DOC_HBT ||
#define OMNI_TEMPLATE_HOST_BITS OMNI_HOST_WORD_BITS                                                                  // | || [HOST] BITS     ||
/**
 * @brief Static host dual-rail trit lane count (`host word bits / 2`).
 * @note Invariant: Mirrors `OMNI_HOST_TRIT_LANES` from Floor 0 prelude.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on host trit-lane mismatch.
 */                                                                                                                  // | || [O.3.2] DOC_HTR ||
#define OMNI_TEMPLATE_HOST_TRITS OMNI_HOST_TRIT_LANES                                                                // | || [HOST] TRITS    ||
/**
 * @brief Typed compile-time mirror of `O.3.1` axioms for first-class IDE/clangd hover tooltips.
 * @note Invariant: Enumerators equal `OMNI_TEMPLATE_INTERFACE_REV`, `ABS_MIN_CAP`, `ABS_MAX_CAP`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` if typed mirror drifts from macro pins.
 */                                                                                                                  // | || [O.3.2] DOC_AXE ||
enum omnicode_template_axiom_pins OMNI_ENUM_U32 {                                                                    // | || [O.3.2] AX_ENUM ||
  OMNI_TMPL_AXIOM_REV = 5,       /**< Immutable Rev 5 ABI pin (OMNI_TEMPLATE_INTERFACE_REV). */                      // | || [O.3.2] AX_REV  ||
  OMNI_TMPL_AXIOM_ABS_MIN = 8,   /**< Absolute physical floor (OMNI_TEMPLATE_ABS_MIN_CAP). */                        // | || [O.3.2] AX_MIN  ||
  OMNI_TMPL_AXIOM_ABS_MAX = 1024 /**< Absolute stack ceiling (OMNI_TEMPLATE_ABS_MAX_CAP). */                         // | || [O.3.2] AX_MAX  ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config-Driven Seam, Quarantined Fallback Rungs & Data-Driven Ontology | Z=0 FALLBACK ]-----------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Loads build/generated config first, falls back to clamped rungs, and defines rails, cfg & 20B Card. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Hardcoded rungs act strictly as survival fallbacks clamped by O.3 so data/config drives Body logic. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes __has_include/-D; O.4.2 sets #ifndef fallbacks + clamp; O.4.3 defines rails & PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Build Override Latch) ([STD]) ]----------------------- | || [O.4.1] CFGSEAM ||
// || | - - [ Group O.4.1.a: Generated Header Probe & Build Injection Latch ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("omni_template_config.gen.h")                                                                      // | || [O.4.1] PROBE_H ||
#include "omni_template_config.gen.h"                                                                                // | || [O.4.1] LOAD_H  ||
/**
 * @brief Latch set to `1` when generated external config header was loaded at compile time.
 * @note Invariant: Feeds `OMNI_TEMPLATE_CFG_INJECTED` provenance tracking cleanly.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` distinguishes injected vs fallback build.
 */                                                                                                                  // | || [O.4.1] DOC_GN1 ||
#define OMNI_TEMPLATE_HAS_GEN_CONFIG 1                                                                               // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TEMPLATE_HAS_GEN_CONFIG                                                                                 // | || [O.4.1] CHK_GEN ||
/**
 * @brief Latch set to `0` when no generated external config header was present at compile time.
 * @note Invariant: Routes module calmly onto quarantined `O.4.2` fallback rungs.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` marks fallback provenance.
 */                                                                                                                  // | || [O.4.1] DOC_GN0 ||
#define OMNI_TEMPLATE_HAS_GEN_CONFIG 0                                                                               // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if (OMNI_TEMPLATE_HAS_GEN_CONFIG > 0) || defined(OMNI_TEMPLATE_IDEAL_CAP)                                           // | || [O.4.1] CHK_IN1 ||
/**
 * @brief Compile-time provenance: `1` when generated config header or `-D` flag supplied values.
 * @note Invariant: Selects `OMNI_TMPL_SRC_CONFIG` / `CONFIG_DATA` provenance in Block 3.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if injected values breach `O.4.2` clamps.
 */                                                                                                                  // | || [O.4.1] DOC_IN1 ||
#define OMNI_TEMPLATE_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON  ||
#elif defined(OMNI_TEMPLATE_BUFFER_CAP) || defined(OMNI_TEMPLATE_MAX_CAP)                                            // | || [O.4.1] CHK_IN2 ||
/**
 * @brief Compile-time provenance: `1` when `-D` buffer or max cap override supplied build values.
 * @note Invariant: Selects `OMNI_TMPL_SRC_CONFIG` provenance in Block 3 `B.2`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if overrides breach `O.4.2` clamps.
 */                                                                                                                  // | || [O.4.1] DOC_IN2 ||
#define OMNI_TEMPLATE_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/**
 * @brief Compile-time provenance: `0` when pure Block 2 `O.4.2` survival fallback rungs apply.
 * @note Invariant: Routes default config resolution calmly to `OMNI_TMPL_SRC_FALLBACK`.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` signals standing survival fallback.
 */                                                                                                                  // | || [O.4.1] DOC_IN0 ||
#define OMNI_TEMPLATE_CFG_INJECTED 0                                                                                 // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Hardcoded Fallback Rungs (MIN / IDEAL / MAX) & O.3 Axiom Clamp ([MIN/REQ]) ]----------- | || [O.4.2] RUNGS   ||
// || | - - [ Group O.4.2.a: Elastic Fallback Defaults & Preprocessor Corridor Clamps ] - - - - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
#ifndef OMNI_TEMPLATE_FALLBACK_MIN_CAP                                                                               // | || [O.4.2] IF_MIN  ||
/**
 * @brief Quarantined survival floor capacity fallback (default `16`; bounded by `ABS_MIN_CAP`).
 * @note Invariant: `ABS_MIN_CAP <= FALLBACK_MIN_CAP <= IDEAL_CAP`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on preprocessor corridor inversion.
 */                                                                                                                  // | || [O.4.2] DOC_MIN ||
#define OMNI_TEMPLATE_FALLBACK_MIN_CAP OMNI_U_CONST(16)                                                              // | || [PIN] MIN_CAP   ||
#endif /* OMNI_TEMPLATE_FALLBACK_MIN_CAP */                                                                          // | || [O.4.2] END_MIN ||
#ifndef OMNI_TEMPLATE_IDEAL_CAP                                                                                      // | || [O.4.2] IF_IDL  ||
/**
 * @brief Quarantined ideal target capacity fallback (default `64`; overridable by config/build).
 * @note Invariant: `FALLBACK_MIN_CAP <= IDEAL_CAP <= MAX_CAP`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on preprocessor corridor inversion.
 */                                                                                                                  // | || [O.4.2] DOC_IDL ||
#define OMNI_TEMPLATE_IDEAL_CAP OMNI_U_CONST(64)                                                                     // | || [DFLT] IDEAL=64 ||
#endif /* OMNI_TEMPLATE_IDEAL_CAP */                                                                                 // | || [O.4.2] END_IDL ||
#ifndef OMNI_TEMPLATE_MAX_CAP                                                                                        // | || [O.4.2] IF_MAX  ||
/**
 * @brief Quarantined upper capacity ceiling fallback (default `256`; clamped by `ABS_MAX_CAP`).
 * @note Invariant: `IDEAL_CAP <= MAX_CAP <= ABS_MAX_CAP`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on stack ceiling breach.
 */                                                                                                                  // | || [O.4.2] DOC_MAX ||
#define OMNI_TEMPLATE_MAX_CAP OMNI_U_CONST(256)                                                                      // | || [PIN] MAX_CAP   ||
#endif /* OMNI_TEMPLATE_MAX_CAP */                                                                                   // | || [O.4.2] END_MAX ||
#ifndef OMNI_TEMPLATE_BUFFER_CAP                                                                                     // | || [O.4.2] IF_BUF  ||
/**
 * @brief Quarantined stack buffer capacity fallback bound to `IDEAL_CAP` unless overridden.
 * @note Invariant: Bounded inside `[FALLBACK_MIN_CAP..MAX_CAP]`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on buffer corridor breach.
 */                                                                                                                  // | || [O.4.2] DOC_BUF ||
#define OMNI_TEMPLATE_BUFFER_CAP OMNI_TEMPLATE_IDEAL_CAP                                                             // | || [DFLT] BUF_CAP  ||
#endif /* OMNI_TEMPLATE_BUFFER_CAP */                                                                                // | || [O.4.2] END_BUF ||
#ifndef OMNI_TEMPLATE_ELASTIC_TIER                                                                                   // | || [O.4.2] IF_TIER ||
/**
 * @brief Elastic scaling tier latch (`1` = nominal `IDEAL` tier, `0` = degraded `MIN` tier).
 * @note Invariant: Degraded tier holds calmly at `OMNI_TMPL_AWAIT` (`0`).
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` on degraded survival tier.
 */                                                                                                                  // | || [O.4.2] DOC_TR  ||
#define OMNI_TEMPLATE_ELASTIC_TIER 1                                                                                 // | || [DFLT] TIER=1   ||
#endif /* OMNI_TEMPLATE_ELASTIC_TIER */                                                                              // | || [O.4.2] END_TR  ||
#if (OMNI_TEMPLATE_FALLBACK_MIN_CAP < OMNI_TEMPLATE_ABS_MIN_CAP)                                                     // | || [O.4.2] CLM_AMN ||
#error "O.4 MIN_CAP breached O.3 ABS_MIN_CAP physical floor"                                                         // | || [O.4.2] ERR_AMN ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if (OMNI_TEMPLATE_FALLBACK_MIN_CAP > OMNI_TEMPLATE_IDEAL_CAP)                                                       // | || [O.4.2] CLM_LO  ||
#error "O.4 ordering violated: MIN_CAP must be <= IDEAL_CAP"                                                         // | || [O.4.2] ERR_LO  ||
#endif                                                                                                               // | || [O.4.2] END_CLO ||
#if (OMNI_TEMPLATE_IDEAL_CAP > OMNI_TEMPLATE_MAX_CAP)                                                                // | || [O.4.2] CLM_HI  ||
#error "O.4 ordering violated: IDEAL_CAP must be <= MAX_CAP"                                                         // | || [O.4.2] ERR_HI  ||
#endif                                                                                                               // | || [O.4.2] END_CHI ||
#if (OMNI_TEMPLATE_BUFFER_CAP < OMNI_TEMPLATE_FALLBACK_MIN_CAP)                                                      // | || [O.4.2] CLM_BFL ||
#error "O.4 BUFFER_CAP sits below FALLBACK_MIN_CAP floor"                                                            // | || [O.4.2] ERR_BFL ||
#endif                                                                                                               // | || [O.4.2] END_BFL ||
#if (OMNI_TEMPLATE_BUFFER_CAP > OMNI_TEMPLATE_MAX_CAP)                                                               // | || [O.4.2] CLM_BFH ||
#error "O.4 BUFFER_CAP sits above MAX_CAP ceiling"                                                                   // | || [O.4.2] ERR_BFH ||
#endif                                                                                                               // | || [O.4.2] END_BFH ||
#if (OMNI_TEMPLATE_MAX_CAP > OMNI_TEMPLATE_ABS_MAX_CAP)                                                              // | || [O.4.2] CLM_AMX ||
#error "O.4 MAX_CAP breached O.3 ABS_MAX_CAP zero-heap ceiling"                                                      // | || [O.4.2] ERR_AMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
// || | ---[ O.4.3: 4-State Provenance, Double-Rail Enums, 8B Config & 20B Flight Card ([STD]) ]----------------------- | || [O.4.3] ONTOLOGY||
// || | - - [ Group O.4.3.a: Uniform 2-Bit Provenance, Micro -SI & Macro CPI- Rail Enums ] - - - - - - - - - - - - - -  | || [GRP] O.4.3.a   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/**
 * @brief Uniform 2-bit provenance tag (`0`=FALLBACK, `1`=CONFIG, `2`=DATA, `3`=CONFIG_DATA).
 * @note Invariant: Stored in `omnicode_template_flight_card_t::provenance` (`0..3`).
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` tracks fallback provenance cleanly.
 */                                                                                                                  // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_template_source {                                                                              // | || [O.4.3] SRC_ENM ||
  OMNI_TMPL_SRC_FALLBACK = 0,    /**< Pure Block 2 O.4.2 survival fallback rung (0:AWAIT). */                        // | || [O.4.3] SRC_FLB ||
  OMNI_TMPL_SRC_CONFIG = 1,      /**< Compile-time config injected via O.4.1 header or -D flag. */                   // | || [O.4.3] SRC_CFG ||
  OMNI_TMPL_SRC_DATA = 2,        /**< Live external .tablet/.toml data verified at runtime (+1). */                  // | || [O.4.3] SRC_DAT ||
  OMNI_TMPL_SRC_CONFIG_DATA = 3  /**< Compile-time config & live runtime data active (+1). */                        // | || [O.4.3] SRC_CD  ||
} omnicode_template_source_t;                                                                                        // | || [O.4.3] SRC_END ||
/**
 * @brief Micro `-SI` quad-state T4 outcome across validation and triad gates (`+1/0/-1/-2`).
 * @note Invariant: Discriminants align 1:1 with Rust/Go `T4Verdict` (`+1/0/-1/-2`).
 * @note DAR: `-1` -> `[E-LANG-0102 | Tryte5 244 Rollback]`, `-2` -> `[E-LANG-0104 | Halt]`.
 */                                                                                                                  // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_template_status {                                                                              // | || [O.4.3] ST_ENUM ||
  OMNI_TMPL_PROCEED = 1,   /**< Nominal +1:PROCEED: explicit state and bounds verified cleanly. */                   // | || [+1] PROCEED    ||
  OMNI_TMPL_AWAIT = 0,     /**< Balanced 0:AWAIT: survival fallback or degraded MIN mode active. */                  // | || [0] AWAIT       ||
  OMNI_TMPL_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale revision or corridor breach detected. */                   // | || [-1] ROLLBACK   ||
  OMNI_TMPL_HALT = -2      /**< Fail-closed NULL:HALT (-2): hard tripwire safety gate fired. */                      // | || [NULL] HALT     ||
} omnicode_template_status_t;                                                                                        // | || [O.4.3] ST_END  ||
/**
 * @brief Macro `CPI-` governance rail paired 1:1 with Micro `-SI` status inside Flight Cards.
 * @note Invariant: Discriminants mirror `omnicode_template_status_t` (`+1/0/-1/-2`).
 * @note DAR: Maps `-2` (`TRIP`) to `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_template_cpi_rail {                                                                            // | || [O.4.3] CPI_ENM ||
  OMNI_TMPL_CPI_CLEAR = 1, /**< +1:CLEAR: macro governance aligns with verified micro state. */                      // | || [+1] CLEAR      ||
  OMNI_TMPL_CPI_AWAIT = 0, /**< 0:AWAIT: resting at survival fallback or paused review gate. */                      // | || [0] AWAIT       ||
  OMNI_TMPL_CPI_THROW = -1,/**< -1:THROW: localized fault routed to DAR repair coordinates. */                       // | || [-1] THROW      ||
  OMNI_TMPL_CPI_TRIP = -2  /**< NULL:TRIP: hard tripwire lock escalated to Operator review. */                       // | || [NULL] TRIP     ||
} omnicode_template_cpi_rail_t;                                                                                      // | || [O.4.3] CPI_END ||
// || | - - [ Group O.4.3.b: Zero-Padding 8B Config, 20B Flight Card & 16B Proof Sheet PODs ] - - - - - - - - - - - -   | || [GRP] O.4.3.b   ||
/**
 * @brief Stack-only 8B POD config matching Rust #[repr(C)] TemplateCfg (4B align, 0 padding).
 *
 * Rejects stale `version_tag` (`OMNI_TEMPLATE_ERR_REV_MISMATCH`) and out-of-corridor `flags`
 * (`OMNI_TEMPLATE_ERR_CORRIDOR`) in Block 3 `B.1..B.2`.
 */                                                                                                                  // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_template_cfg {                                                                               // | || [O.4.3] CFG_STR ||
  uint32_t version_tag; /**< Interface rev matching OMNI_TEMPLATE_INTERFACE_REV (bytes 0..3). */                     // | || [POD] VERSION   ||
  uint32_t flags;       /**< Requested or normalized capacity in O.4 corridor (bytes 4..7). */                       // | || [POD] FLAGS     ||
} omnicode_template_cfg_t;                                                                                         // ==| || [POD] END_CF    ||
/**
 * @brief Zero-padding 20B stack Flight Card pairing Macro CPI- and Micro -SI rails (4B align).
 *
 * Stamped once (`1x`) in Block 5 `C.1` from Block 4 `A.5` `omni_template_proof_sheet` and gated
 * by Block 5 `C.4` `omni_template_can_commit` before committing any resolved config.
 */                                                                                                                  // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_template_flight_card {                                                                       // | || [O.4.3] FC_STR  ||
  uint32_t rev_tag;    /**< Verified interface revision pin (bytes 0..3). */                                         // | || [POD] REV_TAG   ||
  uint32_t active_cap; /**< Resolved active corridor capacity (bytes 4..7). */                                       // | || [POD] ACT_CAP   ||
  uint16_t baton_mask; /**< Cumulative earned DAG baton bitmask (bytes 8..9). */                                     // | || [POD] BATON_MSK ||
  uint16_t last_err;   /**< Rank-0 16-bit error code pin OMNI_TEMPLATE_ERR_* (bytes 10..11). */                      // | || [POD] LAST_ERR  ||
  int8_t cpi_rail;     /**< Macro CPI- governance signal (+1/0/-1/-2; byte 12). */                                   // | || [POD] CPI_RAIL  ||
  int8_t si_rail;      /**< Micro -SI structural verdict (+1/0/-1/-2; byte 13). */                                   // | || [POD] SI_RAIL   ||
  int8_t final_t4;     /**< Combined safe-stop T4 exit verdict (+1/0/-1/-2; byte 14). */                             // | || [POD] FINAL_T4  ||
  uint8_t provenance;  /**< Uniform 2-bit source tag (0..3; byte 15). */                                             // | || [POD] PROVEN    ||
  uint8_t sec1_ok;     /**< Block 4 Section 1 Always-Pass witness flag (0/1; byte 16). */                            // | || [POD] SEC1_OK   ||
  uint8_t sec2_ok;     /**< Block 4 Section 2 Never-Fail witness flag (0/1; byte 17). */                             // | || [POD] SEC2_OK   ||
  uint8_t sec3_ok;     /**< Block 4 Section 3 Triad-Gate witness flag (0/1; byte 18). */                             // | || [POD] SEC3_OK   ||
  uint8_t sec4_ok;     /**< Block 4 Section 4 Edge-Probe witness flag (0/1; byte 19). */                             // | || [POD] SEC4_OK   ||
} omnicode_template_flight_card_t;                                                                                 // ==| || [POD] END_FC    ||
/**
 * @brief Zero-padding 16B stack Proof Sheet sealing Block 4 criteria & earned baton (4B align).
 *
 * Computed once (`1x`) in Block 4 `A.5` `omni_template_proof_sheet`. Releases a non-zero
 * `earned_baton` strictly when `validity > 0` and `t4_verdict >= OMNI_TMPL_AWAIT`.
 */                                                                                                                  // | || [O.4.3] DOC_PS  ||
typedef struct omnicode_template_proof_sheet {                                                                       // | || [O.4.3] PS_STR  ||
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
} omnicode_template_proof_sheet_t;                                                                                 // ==| || [POD] END_PS    ||
/**
 * @brief Survival fallback POD initializer built strictly from `O.3` rev and `O.4` buffer cap.
 * @note Invariant: Zero-heap brace initializer valid in both C99..C23 and C++11..C++23.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if mutated out of corridor bounds.
 */                                                                                                                  // | || [O.4.3] DOC_INI ||
#define OMNI_TEMPLATE_DEFAULT_CFG { OMNI_TEMPLATE_INTERFACE_REV, OMNI_TEMPLATE_BUFFER_CAP }                          // | || [O.4.3] DFLT_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps permanent rules in O.3 and safe backup numbers in O.4 so external config/data    : || [O.5] HUMAN     ||
// ||   :   files steer the module normally while bare-metal startup still works cleanly if those files are absent.     : || [O.5] HUMAN+    ||
// ||   : For Intermediate Developers: Separates Rank-0 error codes, 4-state provenance (FALLBACK..CONFIG_DATA), Macro  : || [O.5] INTERMED  ||
// ||   :   CPI- / Micro -SI rails, 8B Config POD & 20B Flight Card inside 4-level Subsection->Group chambers cleanly.  : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Completes Static Hemisphere X (Preamble -> Axioms -> Config/Fallback)   : || [O.5] ENGINE    ||
// ||   :   with zero magic literals left for Block 3, pure closed /** */ hovers, and C99..C23 + C++11..C++23 parity.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_opening.header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144 | no_leak=true          : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ audience=tri | schema_tier=template_schema | subsections=7 | groups=9                        : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (class=c_opening.header); yielding cleanly across OPENING --> BODY.               : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
