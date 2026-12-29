// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Split-Guard Sub-Orchestrator Core  | [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Need | O.2 Firewall | O.3 Masks | O.4 Fallback & POD | O.5 Tri-Aud | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Class B Split-Guard Sub-Orchestrator Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]--+ || [REQ] O.0 INDEX ||
// || | - [class]  c_opening.sub_orchestrator : Re-entrant split-guard subfolder orchestrator (shares metadata_block.h).| || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] File Doc & Need Mask : Hoverable @file doc + re-entrant OMNI_SUB_ORCH_NEED_MASK default.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Polyglot Firewall    : Freestanding prelude/stdint/stdbool & balanced per-entry extern "C".| || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Once-Guarded Axioms  : CORE_H guard locking uint16_t leaf bitmasks (0x0001..) & error band.| || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Fallback & PODs      : __has_include seam, clamped rungs, 4-state src, 8B/20B/16B PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Aud Model & Gate : Split-guard mental model + verified c_opening.sub_orchestrator gate.| || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Re-Entrant Need-Mask Intake | Z=0 THRESHOLD ]-------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds @file docstring and defaults caller OMNI_SUB_ORCH_NEED_MASK to ALL on direct inclusion.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Split-guard sub-orchestrators stay re-entrant across Block 3 so selective callers pull exact leaves.| || [O.1] DOC_WHY   ||
// || | DOC: HOW  - O.1 defaults NEED_MASK; O.3..O.4 wraps static core once under OMNICODE_TRACKN_SUB_ORCH_CORE_H.      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Hoverable File Brief & Re-Entrant Need-Mask Default ([MIN/REQ]) ]---------------------------------- | || [O.1.1] GUARD   ||
// || | - - [ Group O.1.1.a: File Docstring & Re-Entrant Selector Latch ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/**
 * @file
 * @brief Track N C99..C23 and C++11..C++23 split-guard re-entrant subfolder orchestrator.
 * @note Invariant: Re-entrant Block 3 routing paired with once-guarded `CORE_H` axioms & PODs.
 * @note DAR: `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]` on guard skew or extern-C imbalance.
 */                                                                                                                  // | || [O.1] FILE_DOC  ||
#ifndef OMNI_SUB_ORCH_NEED_MASK                                                                                      // | || [O.1] NEED_IF   ||
/**
 * @brief Default selective leaf request mask on direct sub-orchestrator include (`ALL`).
 * @note Value: `0x0003` selects both concrete subfolder leaves when caller omits a mask.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if caller requests ghost leaf bits.
 */                                                                                                                  // | || [O.1] DOC_NEED  ||
#define OMNI_SUB_ORCH_NEED_MASK OMNI_U_CONST(0x0003)                                                               // ==| || [PIN] NEED_ALL  ||
#endif /* OMNI_SUB_ORCH_NEED_MASK */                                                                                 // | || [O.1] NEED_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Libc Freestanding Firewall & Re-Entrant Extern-C Baton | Z=0 FIREWALL ]---------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits Floor 0 prelude + freestanding types and opens balanced extern "C" on every include pass.    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Opening extern "C" outside CORE_H matches Block 5 C.3.2 closure 1:1 on both first & re-entrant pass.| || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Guards __ASSEMBLER__ away from C types and nests cleanly with included leaf extern "C" envelopes.   | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Freestanding Prelude, C Types & Balanced Extern-C Envelope ([MIN/REQ]) ]--------------------------- | || [O.2.1] FIREWL  ||
// || | - - [ Group O.2.1.a: Zero-Libc Includes & Per-Entry Extern-C Baton ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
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
// || +---[ O.3: Once-Guarded Leaf Bitmask Axioms & Static Host Probes | Z=0 AXIOMS ]-----------------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Opens CORE_H once-guard locking uint16_t leaf bitmasks, Rank-0 error codes & host width probes.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Honest uint16_t leaf accounting assigns every concrete leaf a unique power-of-two bit (zero ghosts).| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins CORE_H, uint16_t bits & error band; O.3.2 mirrors host probes + hoverable enum pins.     | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Once-Guarded ABI Rev, uint16_t Leaf Bitmasks & Rank-0 Error Band ([MIN/REQ]) ]--------------------- | || [O.3.1] AXIOMS  ||
// || | - - [ Group O.3.1.a: Core Once-Guard, ABI Rev & uint16_t Leaf Bitmask Pins ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
#ifndef OMNICODE_TRACKN_SUB_ORCH_CORE_H                                                                              // | || [O.3.1] CORE_IF ||
/**
 * @brief Once-guard locking static sub-orchestrator core axioms, masks, enums & POD types.
 * @note Invariant: Popped after ontology chamber so Block 3 leaf routing stays re-entrant.
 * @note DAR: `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]` on broken split-guard boundaries.
 */                                                                                                                  // | || [O.3.1] DOC_COR ||
#define OMNICODE_TRACKN_SUB_ORCH_CORE_H                                                                            // ==| || [PIN] CORE_GRD  ||
/**
 * @brief Immutable sub-orchestrator interface ABI revision pin (`Rev 5`).
 * @note Value: Fixed at `5`; verified statically in Block 4 `A.1`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on ABI revision drift.
 */                                                                                                                  // | || [O.3.1] DOC_REV ||
#define OMNI_SUB_ORCH_INTERFACE_REV OMNI_U_CONST(5)                                                                // ==| || [PIN] REV=5     ||
/**
 * @brief Concrete leaf 0 bitmask position in `uint16_t` domain ledger (`0x0001`).
 * @note Invariant: Disjoint power-of-two leaf bit; zero ghost bits permitted.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on overlapping leaf bits.
 */                                                                                                                  // | || [O.3.1] DOC_B0  ||
#define OMNI_SUB_ORCH_BIT_LEAF0 OMNI_U_CONST(0x0001)                                                                 // | || [PIN] BIT_0     ||
/**
 * @brief Concrete leaf 1 bitmask position in `uint16_t` domain ledger (`0x0002`).
 * @note Invariant: Disjoint power-of-two leaf bit paired with `OMNI_SUB_ORCH_BIT_LEAF0`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on overlapping leaf bits.
 */                                                                                                                  // | || [O.3.1] DOC_B1  ||
#define OMNI_SUB_ORCH_BIT_LEAF1 OMNI_U_CONST(0x0002)                                                                 // | || [PIN] BIT_1     ||
/**
 * @brief Full coherent `uint16_t` mask covering all concrete leaves in this subfolder.
 * @note Invariant: Bitwise OR of every concrete leaf bit (`0x0003`).
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on DAG mask mismatch.
 */                                                                                                                  // | || [O.3.1] DOC_ALL ||
#define OMNI_SUB_ORCH_MASK_ALL (OMNI_SUB_ORCH_BIT_LEAF0 | OMNI_SUB_ORCH_BIT_LEAF1)                                 // ==| || [PIN] MASK_ALL  ||
/**
 * @brief Unoverrideable physical floor wall bounding fallback `MIN_CAP` overrides (`8`).
 * @note Invariant: Checked statically by fallback `#error` corridor clamps.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on floor inversion.
 */                                                                                                                  // | || [O.3.1] DOC_AMN ||
#define OMNI_SUB_ORCH_ABS_MIN_CAP OMNI_U_CONST(8)                                                                    // | || [PIN] ABS_MIN=8 ||
/**
 * @brief Unoverrideable zero-heap stack ceiling wall bounding fallback `MAX_CAP` (`1024`).
 * @note Invariant: Protects stack frames under `ALLOC_ZERO_HEAP`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on stack ceiling breach.
 */                                                                                                                  // | || [O.3.1] DOC_AMX ||
#define OMNI_SUB_ORCH_ABS_MAX_CAP OMNI_U_CONST(1024)                                                                 // | || [PIN] ABS_MAX   ||
// || | - - [ Group O.3.1.b: Rank-0 Sub-Orchestrator Error Code Band (16-Bit Pins) ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.b   ||
/**
 * @brief Rank-0 clear error code (`0x0000`: zero error condition).
 * @note Value: Certifies clean `+1:PROCEED` or resting `0:AWAIT` posture.
 * @note DAR: Clear baseline paired with `[E-LANG-0101..0104]`.
 */                                                                                                                  // | || [O.3.1] DOC_E0  ||
#define OMNI_SUB_ORCH_ERR_OK OMNI_U_CONST(0x0000)                                                                    // | || [ERR] OK=0x0000 ||
/**
 * @brief Rank-0 error code: null pointer or missing caller sink (`0x0F11`).
 * @note Invariant: Returned whenever a required sink is `OMNI_NULL`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on null pointer violation.
 */                                                                                                                  // | || [O.3.1] DOC_E1  ||
#define OMNI_SUB_ORCH_ERR_NULL_PTR OMNI_U_CONST(0x0F11)                                                              // | || [ERR] NULL_PTR  ||
/**
 * @brief Rank-0 error code: incoherent DAG mask or missing prerequisite leaf bit (`0x0F12`).
 * @note Invariant: Emitted when `requested_mask` violates leaf dependency ordering.
 * @note DAR: `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]` on DAG mask incoherence.
 */                                                                                                                  // | || [O.3.1] DOC_E2  ||
#define OMNI_SUB_ORCH_ERR_DAG_MASK OMNI_U_CONST(0x0F12)                                                              // | || [ERR] DAG_MASK  ||
/**
 * @brief Rank-0 error code: requested capacity breached `MIN..MAX` corridor (`0x0F13`).
 * @note Invariant: Emitted when `target_cap` lies outside `[MIN_CAP..MAX_CAP]`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on corridor breach.
 */                                                                                                                  // | || [O.3.1] DOC_E3  ||
#define OMNI_SUB_ORCH_ERR_CORRIDOR OMNI_U_CONST(0x0F13)                                                              // | || [ERR] CORRIDOR  ||
/**
 * @brief Rank-0 error code: Block 4 self-audit or triad tripwire halted (`0x0F14`).
 * @note Invariant: Locks Block 5 commit gate closed until Operator repair.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on preflight tripwire.
 */                                                                                                                  // | || [O.3.1] DOC_E4  ||
#define OMNI_SUB_ORCH_ERR_TRIPWIRE OMNI_U_CONST(0x0F14)                                                              // | || [ERR] TRIPWIRE  ||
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
 * @note Invariant: Mirrors `OMNI_HOST_WORD_BITS` cleanly.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on unsupported host word width.
 */                                                                                                                  // | || [O.3.2] DOC_HBT ||
#define OMNI_SUB_ORCH_HOST_BITS OMNI_HOST_WORD_BITS                                                                  // | || [HOST] BITS     ||
/**
 * @brief Static host dual-rail trit lane count (`host word bits / 2`).
 * @note Invariant: Mirrors `OMNI_HOST_TRIT_LANES` cleanly.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on host trit-lane drift.
 */                                                                                                                  // | || [O.3.2] DOC_HTR ||
#define OMNI_SUB_ORCH_HOST_TRITS OMNI_HOST_TRIT_LANES                                                                // | || [HOST] TRITS    ||
/**
 * @brief Typed compile-time mirror of sub-orchestrator axioms for clangd hover tooltips.
 * @note Invariant: Matches `OMNI_SUB_ORCH_INTERFACE_REV` and `OMNI_SUB_ORCH_MASK_ALL` 1:1.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` if typed mirror drifts.
 */                                                                                                                  // | || [O.3.2] DOC_AXE ||
enum omnicode_sub_orch_axiom_pins OMNI_ENUM_U32 {                                                                    // | || [O.3.2] AX_ENUM ||
  OMNI_SO_AXIOM_REV = 5,          /**< Immutable Rev 5 ABI pin (OMNI_SUB_ORCH_INTERFACE_REV). */                     // | || [O.3.2] AX_REV  ||
  OMNI_SO_AXIOM_MASK_ALL = 0x0003 /**< Full coherent uint16_t leaf mask (OMNI_SUB_ORCH_MASK_ALL). */                 // | || [O.3.2] AX_MSK  ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config-Driven Seam, Quarantined Fallbacks & 20B Flight Card Ontology | Z=0 FALLBACK ]------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes generated config, clamps fallback rungs, defines 4-state src/rails/cfg/20B Card & ends CORE. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Closing CORE_H at O.4.3 keeps static types once-defined while letting Block 3 route leaves cleanly. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes __has_include; O.4.2 clamps rungs; O.4.3 defines PODs and closes CORE_H once-guard.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Build Override Latch) ([STD]) ]----------------------- | || [O.4.1] CFGSEAM ||
// || | - - [ Group O.4.1.a: Generated Header Probe & Build Injection Latch ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("omni_sub_orch_config.gen.h")                                                                      // | || [O.4.1] PROBE_H ||
#include "omni_sub_orch_config.gen.h"                                                                                // | || [O.4.1] LOAD_H  ||
/**
 * @brief Latch set to `1` when generated sub-orchestrator config header loaded cleanly.
 * @note Invariant: Feeds `OMNI_SUB_ORCH_CFG_INJECTED` provenance tracking cleanly.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` records generated-config provenance.
 */                                                                                                                  // | || [O.4.1] DOC_GN1 ||
#define OMNI_SUB_ORCH_HAS_GEN_CONFIG 1                                                                               // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_SUB_ORCH_HAS_GEN_CONFIG                                                                                 // | || [O.4.1] CHK_GEN ||
/**
 * @brief Latch set to `0` when no generated sub-orchestrator config header was present at build.
 * @note Invariant: Routes startup calmly onto `O.4.2` fallback rungs.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` records fallback provenance.
 */                                                                                                                  // | || [O.4.1] DOC_GN0 ||
#define OMNI_SUB_ORCH_HAS_GEN_CONFIG 0                                                                               // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if (OMNI_SUB_ORCH_HAS_GEN_CONFIG > 0) || defined(OMNI_SUB_ORCH_IDEAL_CAP)                                           // | || [O.4.1] CHK_IN1 ||
/**
 * @brief Compile-time provenance: `1` when generated config header or `-D` flag supplied values.
 * @note Invariant: Selects `OMNI_SO_SRC_CONFIG` provenance in Block 3 `B.2`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if injected values breach `O.4.2` clamps.
 */                                                                                                                  // | || [O.4.1] DOC_IN1 ||
#define OMNI_SUB_ORCH_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON  ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/**
 * @brief Compile-time provenance: `0` when pure Block 2 `O.4.2` survival fallback rungs apply.
 * @note Invariant: Selects `OMNI_SO_SRC_FALLBACK` provenance in Block 3 `B.2`.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` marks fallback provenance.
 */                                                                                                                  // | || [O.4.1] DOC_IN0 ||
#define OMNI_SUB_ORCH_CFG_INJECTED 0                                                                                 // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Hardcoded Fallback Rungs (MIN / IDEAL / MAX) & O.3 Axiom Clamp ([MIN/REQ]) ]----------- | || [O.4.2] RUNGS   ||
// || | - - [ Group O.4.2.a: Elastic Fallback Defaults & Preprocessor Corridor Clamps ] - - - - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
#ifndef OMNI_SUB_ORCH_MIN_CAP                                                                                        // | || [O.4.2] IF_MIN  ||
/**
 * @brief Quarantined survival floor capacity fallback (default `16`; bounded by `ABS_MIN_CAP`).
 * @note Invariant: `ABS_MIN_CAP <= MIN_CAP <= IDEAL_CAP`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on corridor inversion.
 */                                                                                                                  // | || [O.4.2] DOC_MIN ||
#define OMNI_SUB_ORCH_MIN_CAP OMNI_U_CONST(16)                                                                       // | || [PIN] MIN_CAP   ||
#endif /* OMNI_SUB_ORCH_MIN_CAP */                                                                                   // | || [O.4.2] END_MIN ||
#ifndef OMNI_SUB_ORCH_IDEAL_CAP                                                                                      // | || [O.4.2] IF_IDL  ||
/**
 * @brief Quarantined ideal target capacity fallback (default `64`; overridable by config/build).
 * @note Invariant: `MIN_CAP <= IDEAL_CAP <= MAX_CAP`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on corridor inversion.
 */                                                                                                                  // | || [O.4.2] DOC_IDL ||
#define OMNI_SUB_ORCH_IDEAL_CAP OMNI_U_CONST(64)                                                                     // | || [DFLT] IDEAL=64 ||
#endif /* OMNI_SUB_ORCH_IDEAL_CAP */                                                                                 // | || [O.4.2] END_IDL ||
#ifndef OMNI_SUB_ORCH_MAX_CAP                                                                                        // | || [O.4.2] IF_MAX  ||
/**
 * @brief Quarantined upper capacity ceiling fallback (default `256`; clamped by `ABS_MAX_CAP`).
 * @note Invariant: `IDEAL_CAP <= MAX_CAP <= ABS_MAX_CAP`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on stack ceiling breach.
 */                                                                                                                  // | || [O.4.2] DOC_MAX ||
#define OMNI_SUB_ORCH_MAX_CAP OMNI_U_CONST(256)                                                                      // | || [PIN] MAX_CAP   ||
#endif /* OMNI_SUB_ORCH_MAX_CAP */                                                                                   // | || [O.4.2] END_MAX ||
#if (OMNI_SUB_ORCH_MIN_CAP < OMNI_SUB_ORCH_ABS_MIN_CAP)                                                              // | || [O.4.2] CLM_AMN ||
#error "O.4 sub-orchestrator MIN_CAP breached ABS_MIN_CAP physical floor"                                            // | || [O.4.2] ERR_AMN ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if (OMNI_SUB_ORCH_MIN_CAP > OMNI_SUB_ORCH_IDEAL_CAP)                                                                // | || [O.4.2] CLM_LO  ||
#error "O.4 sub-orchestrator ordering violated: MIN_CAP <= IDEAL_CAP"                                                // | || [O.4.2] ERR_LO  ||
#endif                                                                                                               // | || [O.4.2] END_CLO ||
#if (OMNI_SUB_ORCH_IDEAL_CAP > OMNI_SUB_ORCH_MAX_CAP)                                                                // | || [O.4.2] CLM_HI  ||
#error "O.4 sub-orchestrator ordering violated: IDEAL_CAP <= MAX_CAP"                                                // | || [O.4.2] ERR_HI  ||
#endif                                                                                                               // | || [O.4.2] END_CHI ||
#if (OMNI_SUB_ORCH_MAX_CAP > OMNI_SUB_ORCH_ABS_MAX_CAP)                                                              // | || [O.4.2] CLM_AMX ||
#error "O.4 sub-orchestrator MAX_CAP breached ABS_MAX_CAP ceiling"                                                   // | || [O.4.2] ERR_AMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
// || | ---[ O.4.3: 4-State Provenance, Double-Rail Enums, 8B Config, 20B Card & CORE_H Pop ([STD]) ]------------------ | || [O.4.3] ONTOLOGY||
// || | - - [ Group O.4.3.a: Uniform 2-Bit Provenance, Micro -SI & Macro CPI- Rail Enums ] - - - - - - - - - - - - - -  | || [GRP] O.4.3.a   ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/**
 * @brief Uniform 2-bit provenance tag (`0`=FALLBACK, `1`=CONFIG, `2`=DATA, `3`=CONFIG_DATA).
 * @note Invariant: Stored in `omnicode_sub_orch_flight_card_t::provenance` (`0..3`).
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` tracks fallback provenance cleanly.
 */                                                                                                                  // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_sub_orch_source {                                                                              // | || [O.4.3] SRC_ENM ||
  OMNI_SO_SRC_FALLBACK = 0,    /**< Pure Block 2 survival fallback rung (0:AWAIT). */                                // | || [O.4.3] SRC_FLB ||
  OMNI_SO_SRC_CONFIG = 1,      /**< Compile-time config injected via header or -D flag. */                           // | || [O.4.3] SRC_CFG ||
  OMNI_SO_SRC_DATA = 2,        /**< Live external .tablet/.toml data verified at runtime (+1). */                    // | || [O.4.3] SRC_DAT ||
  OMNI_SO_SRC_CONFIG_DATA = 3  /**< Both compile-time config & runtime external data active (+1). */                 // | || [O.4.3] SRC_CD  ||
} omnicode_sub_orch_source_t;                                                                                        // | || [O.4.3] SRC_END ||
/**
 * @brief Micro `-SI` quad-state T4 outcome across sub-orchestrator gates (`+1/0/-1/-2`).
 * @note Invariant: Discriminants align 1:1 with Rust/Go `T4Verdict` (`+1/0/-1/-2`).
 * @note DAR: Maps `-1` -> `[E-LANG-0102 | Rollback]`, `-2` -> `[E-LANG-0104 | Halt]`.
 */                                                                                                                  // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_sub_orch_status {                                                                              // | || [O.4.3] ST_ENUM ||
  OMNI_SO_PROCEED = 1,   /**< Nominal +1:PROCEED: coherent DAG mask & config verified cleanly. */                    // | || [+1] PROCEED    ||
  OMNI_SO_AWAIT = 0,     /**< Balanced 0:AWAIT: survival fallback or selective subset active. */                     // | || [0] AWAIT       ||
  OMNI_SO_ROLLBACK = -1, /**< Reject -1:ROLLBACK: incoherent DAG mask or corridor breach. */                         // | || [-1] ROLLBACK   ||
  OMNI_SO_HALT = -2      /**< Fail-closed NULL:HALT (-2): hard tripwire safety gate fired. */                        // | || [NULL] HALT     ||
} omnicode_sub_orch_status_t;                                                                                        // | || [O.4.3] ST_END  ||
/**
 * @brief Macro `CPI-` governance rail paired 1:1 with Micro `-SI` inside Flight Cards.
 * @note Invariant: Discriminants mirror `omnicode_sub_orch_status_t` (`+1/0/-1/-2`).
 * @note DAR: Maps `OMNI_SO_CPI_TRIP` (`-2`) to `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_sub_orch_cpi_rail {                                                                            // | || [O.4.3] CPI_ENM ||
  OMNI_SO_CPI_CLEAR = 1, /**< +1:CLEAR: macro governance aligns with verified micro state. */                        // | || [+1] CLEAR      ||
  OMNI_SO_CPI_AWAIT = 0, /**< 0:AWAIT: resting at survival fallback or selective subset. */                          // | || [0] AWAIT       ||
  OMNI_SO_CPI_THROW = -1,/**< -1:THROW: localized fault routed to DAR repair coordinates. */                         // | || [-1] THROW      ||
  OMNI_SO_CPI_TRIP = -2  /**< NULL:TRIP: hard tripwire lock escalated to Operator review. */                         // | || [NULL] TRIP     ||
} omnicode_sub_orch_cpi_rail_t;                                                                                      // | || [O.4.3] CPI_END ||
// || | - - [ Group O.4.3.b: Zero-Padding 8B Config, 20B Card, 16B Proof Sheet & CORE_H Pop ] - - - - - - - - - - - -   | || [GRP] O.4.3.b   ||
/**
 * @brief Stack-only 8B POD config for sub-orchestrator policy overrides (4B align, 0 padding).
 *
 * Rejects stale `version_tag` (`OMNI_SUB_ORCH_ERR_DAG_MASK`) and out-of-corridor `target_cap`
 * (`OMNI_SUB_ORCH_ERR_CORRIDOR`) in Block 3 `B.2`.
 */                                                                                                                  // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_sub_orch_cfg {                                                                               // | || [O.4.3] CFG_STR ||
  uint32_t version_tag; /**< Interface rev matching OMNI_SUB_ORCH_INTERFACE_REV (bytes 0..3). */                     // | || [POD] VERSION   ||
  uint32_t target_cap;  /**< Requested or normalized capacity in O.4 corridor (bytes 4..7). */                       // | || [POD] CAP       ||
} omnicode_sub_orch_cfg_t;                                                                                         // ==| || [POD] END_CF    ||
/**
 * @brief Zero-padding 20B stack Flight Card carrying uint16_t earned leaf baton mask (4B align).
 *
 * Stamped once (`1x`) in Block 5 `C.1` from Block 4 `A.5` `omni_sub_orch_proof_sheet` and gated
 * by Block 5 `C.4` `omni_sub_orch_can_commit` before committing any resolved config.
 */                                                                                                                  // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_sub_orch_flight_card {                                                                       // | || [O.4.3] FC_STR  ||
  uint32_t rev_tag;    /**< Verified interface revision pin (bytes 0..3). */                                         // | || [POD] REV_TAG   ||
  uint32_t active_cap; /**< Resolved active corridor capacity (bytes 4..7). */                                       // | || [POD] ACT_CAP   ||
  uint16_t baton_mask; /**< Cumulative uint16_t earned leaf DAG baton mask (bytes 8..9). */                          // | || [POD] BATON_MSK ||
  uint16_t last_err;   /**< Rank-0 16-bit error code pin OMNI_SUB_ORCH_ERR_* (bytes 10..11). */                      // | || [POD] LAST_ERR  ||
  int8_t cpi_rail;     /**< Macro CPI- governance signal (+1/0/-1/-2; byte 12). */                                   // | || [POD] CPI_RAIL  ||
  int8_t si_rail;      /**< Micro -SI structural verdict (+1/0/-1/-2; byte 13). */                                   // | || [POD] SI_RAIL   ||
  int8_t final_t4;     /**< Combined safe-stop T4 exit verdict (+1/0/-1/-2; byte 14). */                             // | || [POD] FINAL_T4  ||
  uint8_t provenance;  /**< Uniform 2-bit source tag (0..3; byte 15). */                                             // | || [POD] PROVEN    ||
  uint8_t sec1_ok;     /**< Block 4 Section 1 Always-Pass witness flag (0/1; byte 16). */                            // | || [POD] SEC1_OK   ||
  uint8_t sec2_ok;     /**< Block 4 Section 2 Never-Fail witness flag (0/1; byte 17). */                             // | || [POD] SEC2_OK   ||
  uint8_t sec3_ok;     /**< Block 4 Section 3 Triad-Gate witness flag (0/1; byte 18). */                             // | || [POD] SEC3_OK   ||
  uint8_t sec4_ok;     /**< Block 4 Section 4 Edge-Probe witness flag (0/1; byte 19). */                             // | || [POD] SEC4_OK   ||
} omnicode_sub_orch_flight_card_t;                                                                                 // ==| || [POD] END_FC    ||
/**
 * @brief Zero-padding 16B stack Proof Sheet sealing Block 4 criteria & DAG baton (4B align).
 *
 * Computed once (`1x`) in Block 4 `A.5` `omni_sub_orch_proof_sheet`. Releases a non-zero
 * `earned_baton` (`0x10000 | mask`) iff `validity > 0` and `t4_verdict >= OMNI_SO_AWAIT`.
 */                                                                                                                  // | || [O.4.3] DOC_PS  ||
typedef struct omnicode_sub_orch_proof_sheet {                                                                       // | || [O.4.3] PS_STR  ||
  uint32_t earned_baton;    /**< Non-zero baton (0x10000|mask) iff valid & non-fault (0..3). */                      // | || [POD] PS_BATON  ||
  uint16_t criteria_mask;   /**< 4-bit section pass bitmask (0x000F clean; bytes 4..5). */                           // | || [POD] PS_MASK   ||
  uint16_t escalation_code; /**< Rank-0 error code OMNI_SUB_ORCH_ERR_* (bytes 6..7). */                              // | || [POD] PS_ESC    ||
  int8_t sec1_verify;       /**< Section 1 Always-Pass verdict (+1/-1/-2; byte 8). */                                // | || [POD] PS_SEC1   ||
  int8_t sec2_validate;     /**< Section 2 Never-Fail verdict (+1/-1; byte 9). */                                    // | || [POD] PS_SEC2   ||
  int8_t sec3_triad;        /**< Section 3 Triad-Gate verdict (+1/0/-1/-2; byte 10). */                              // | || [POD] PS_SEC3   ||
  int8_t sec4_emerge;       /**< Section 4 Edge-Probe verdict (+1/-1; byte 11). */                                   // | || [POD] PS_SEC4   ||
  int8_t validity;          /**< Structural validity (+1 valid, -1 invalid, -2 halt; 12). */                         // | || [POD] PS_VALID  ||
  int8_t soundness;         /**< Runtime soundness (+1 full, 0 await, -1 fault; byte 13). */                         // | || [POD] PS_SOUND  ||
  int8_t t4_verdict;        /**< Monotone meet across sections (+1/0/-1/-2; byte 14). */                             // | || [POD] PS_T4     ||
  uint8_t reserved;         /**< Explicit zero alignment pad (must be 0; byte 15). */                                // | || [POD] PS_PAD    ||
} omnicode_sub_orch_proof_sheet_t;                                                                                 // ==| || [POD] END_PS    ||
/**
 * @brief Survival fallback POD initializer built strictly from `O.3` rev and `O.4` ideal cap.
 * @note Invariant: Zero-heap brace initializer valid in both C99..C23 and C++11..C++23.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if mutated out of corridor bounds.
 */                                                                                                                  // | || [O.4.3] DOC_INI ||
#define OMNI_SUB_ORCH_DEFAULT_CFG { OMNI_SUB_ORCH_INTERFACE_REV, OMNI_SUB_ORCH_IDEAL_CAP }                           // | || [O.4.3] DFLT_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
#endif /* OMNICODE_TRACKN_SUB_ORCH_CORE_H */                                                                       // ==| || [O.4.3] CORE_CL ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Acts as a smart hallway switchboard for a subfolder so callers can pull one leaf or    : || [O.5] HUMAN     ||
// ||   :   every leaf cleanly without duplicating definitions or dragging unrelated files into compile time.           : || [O.5] HUMAN+    ||
// ||   : For Intermediate Developers: Splits once-guarded CORE_H types/uint16_t masks from re-entrant Block 3 routing  : || [O.5] INTERMED  ||
// ||   :   while keeping balanced extern "C" envelopes outside CORE_H so repeated #include passes stay 100% warning-0. : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Implements Class B split-guard sub-orchestrator Static Hemisphere X     : || [O.5] ENGINE    ||
// ||   :   with honest uint16_t leaf bit accounting, Rank-0 error pins, 4-state provenance & 20B zero-padding Card.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_opening.sub_orchestrator | wx_safe=true | zero_deps=true | zero_heap=true             : || [O.6] POSTURE   ||
// ||   : @intake_posture+ freestanding=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144     : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=template_schema | subsections=7 | groups=9         : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (class=c_opening.sub_orchestrator); yielding across OPENING --> BODY.             : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
