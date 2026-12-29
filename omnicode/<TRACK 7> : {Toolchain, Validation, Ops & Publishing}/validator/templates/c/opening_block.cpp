// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | C++17..23 TU Axioms & Fallback    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Self-Hdr | O.2 Firewall | O.3 TU Constexpr | O.4 Fallback | O.5 Tri | O.6 Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & C++17..C++23 Translation Unit Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]--+ || [REQ] O.0 INDEX ||
// || | - [class]  cpp_opening.unit : Native C++17..C++23 TU/probe intake (-fno-exceptions -fno-rtti).                  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] File Doc & Self-Hdr  : Hoverable @file doc + paired self-header #include (no once-guard).  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Freestanding Firewall: C++17+ check, <cstddef>/<cstdint>/<type_traits> & module namespace. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] TU Private Constexpr : Anonymous-namespace ABI lock (O.3.1) + host width/trit probes (3.2).| || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Config, Fallback, POD: __has_include seam, clamps, UnitState & 16B UnitProofSheet POD.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Aud Model & Gate : Tri-audience TU model + verified class=cpp_opening.unit posture.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Self-Header Anchor | Z=0 THRESHOLD ]----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and includes the paired self-header first with zero #ifndef once-guard.| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Compiling the paired .hpp first guarantees header self-containment before TU symbols enter scope.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Real .cpp units include "<module>.hpp" first; this standalone template anchors Floor 0 prelude.h.   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Hoverable File Brief & Self-Header First Intake ([MIN/REQ]) ]-------------------------------------- | || [O.1.1] SELFHDR ||
// || | - - [ Group O.1.1.a: File Docstring & Paired Header Include ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/**
 * @file
 * @brief Track N ISO C++17..C++23 translation unit axiom, config, and fallback intake.
 * @note Invariant: Freestanding `-fno-exceptions -fno-rtti` TU anchored to paired `.hpp`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if hosted STL or heap alloc leaks.
 */                                                                                                                  // | || [O.1] FILE_DOC  ||
#if defined(__has_include)                                                                                           // | || [O.1] HAS_SELF  ||
#if __has_include("omni_template_self.hpp")                                                                          // | || [O.1] PROBE_SLF ||
#include "omni_template_self.hpp"                                                                                  // ==| || [PIN] SELF_HDR  ||
#endif                                                                                                               // | || [O.1] END_PRB   ||
#endif                                                                                                               // | || [O.1] END_HAS   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Freestanding C++17..C++23 TU Firewall & Module Namespace | Z=0 FIREWALL ]------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Enforces ISO C++17+, admits freestanding C++ headers, and opens the module implementation namespace.| || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps C++ units strictly freestanding under -fno-exceptions -fno-rtti with zero hosted STL bloat.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Pulls <cstddef>, <cstdint>, <type_traits> and opens namespace omnicode::template_mod (closed EOF).  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Freestanding C++17+ Headers & Module Namespace ([MIN/REQ]) ]--------------------------------------- | || [O.2.1] FIREWL  ||
// || | - - [ Group O.2.1.a: Standard Guard, Zero-STL Includes & Namespace Open ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
#if !defined(__cplusplus) || (__cplusplus < 201703L)                                                                 // | || [O.2] CXX_CHK   ||
#error "opening_block.cpp requires ISO C++17, C++20, or C++23"                                                       // | || [O.2] CXX_ERR   ||
#endif                                                                                                               // | || [O.2] CXX_END   ||
#include <cstddef>                                                                                                   // | || [!] ZERO_LIBC   ||
#include <cstdint>                                                                                                   // | || [O.2] CSTDINT   ||
#include <type_traits>                                                                                               // | || [O.2] TRAITS    ||
/**
 * @brief Canonical Track N zero-exception/zero-RTTI C++17..C++23 module namespace.
 * @note Invariant: Closed deterministically in Block 5 `C.3.2` with zero `using namespace`.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` on global namespace pollution.
 */                                                                                                                  // | || [O.2] DOC_NS    ||
namespace omnicode::template_mod {                                                                                 // ==| || [C++] NS_OPEN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: TU-Private Anonymous-Namespace Axioms & Self-Header Lock | Z=0 AXIOMS ]--------------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks self-header ABI revision parity and quarantines TU-internal constexpr walls in anon namespace.| || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anonymous namespace gives strict internal linkage in C++17..23 so TU pins never collide at link.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 enforces header rev lock + constexpr corridor walls; O.3.2 exposes host word/trit constants.  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Self-Header ABI Lock & TU-Private Constexpr Corridor Walls ([MIN/REQ]) ]--------------------------- | || [O.3.1] AXIOMS  ||
// || | - - [ Group O.3.1.a: Prelude Revision/Mask Check & Anonymous Constexpr Pins ] - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
#if (OMNI_PRELUDE_INTERFACE_REV != 5U)                                                                               // | || [O.3.1] CHK_REV ||
#error "Self-header Floor 0 prelude interface revision mismatch (expected Rev 5)"                                    // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_REV ||
#if (OMNI_PRELUDE_MASK_ALL == OMNI_U_CONST(0))                                                                       // | || [O.3.1] CHK_MSK ||
#error "Self-header Floor 0 prelude leaf mask lock must be non-zero"                                                 // | || [O.3.1] ERR_MSK ||
#endif                                                                                                               // | || [O.3.1] END_MSK ||
/**
 * @brief Preprocessor mirror of unoverrideable TU lower batch floor wall (`1U`).
 * @note Invariant: Checked statically against `OMNI_CPP_UNIT_MIN_BATCH`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on TU floor inversion.
 */                                                                                                                  // | || [O.3.1] DOC_BMN ||
#define OMNI_CPP_UNIT_BATCH_ABS_MIN 1U                                                                               // | || [PIN] B_MIN=1   ||
/**
 * @brief Preprocessor mirror of unoverrideable TU zero-heap batch ceiling wall (`64U`).
 * @note Invariant: Protects TU stack storage under `ALLOC_ZERO_HEAP`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on TU ceiling breach.
 */                                                                                                                  // | || [O.3.1] DOC_BMX ||
#define OMNI_CPP_UNIT_BATCH_ABS_MAX 64U                                                                              // | || [PIN] B_MAX=64  ||
/**
 * @brief Preprocessor mirror of unoverrideable TU retry-budget ceiling wall (`16U`).
 * @note Invariant: Guarantees bounded O(1) retry termination.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on retry ceiling breach.
 */                                                                                                                  // | || [O.3.1] DOC_RMX ||
#define OMNI_CPP_UNIT_RETRY_ABS_MAX 16U                                                                              // | || [PIN] R_MAX=16  ||
namespace {                                                                                                          // | || [O.3.1] ANON_OP ||
/**
 * @brief Immutable TU revision pin matched against paired header (`Rev 5`).
 * @note Value: Fixed at `5U`; checked at compile time in Block 4 `A.1`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on TU revision drift.
 */                                                                                                                  // | || [O.3.1] DOC_REV ||
constexpr std::uint32_t kUnitRevPin = 5U;                                                                          // ==| || [PIN] REV=5     ||
/**
 * @brief Unoverrideable lower wall bounding TU batch fallback overrides (`1`).
 * @note Invariant: Internal-linkage `constexpr` mirror of `OMNI_CPP_UNIT_BATCH_ABS_MIN`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on floor inversion.
 */                                                                                                                  // | || [O.3.1] DOC_AMN ||
[[maybe_unused]] constexpr std::uint32_t kUnitBatchAbsMin = OMNI_CPP_UNIT_BATCH_ABS_MIN;                             // | || [PIN] ABS_MIN=1 ||
/**
 * @brief Unoverrideable zero-heap upper wall bounding TU batch fallback overrides (`64`).
 * @note Invariant: Internal-linkage `constexpr` mirror of `OMNI_CPP_UNIT_BATCH_ABS_MAX`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on ceiling breach.
 */                                                                                                                  // | || [O.3.1] DOC_AMX ||
[[maybe_unused]] constexpr std::uint32_t kUnitBatchAbsMax = OMNI_CPP_UNIT_BATCH_ABS_MAX;                             // | || [PIN] ABS_MAX   ||
/**
 * @brief Unoverrideable upper wall bounding TU retry-budget fallback overrides (`16`).
 * @note Invariant: Internal-linkage `constexpr` mirror of `OMNI_CPP_UNIT_RETRY_ABS_MAX`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on retry ceiling breach.
 */                                                                                                                  // | || [O.3.1] DOC_ARM ||
[[maybe_unused]] constexpr std::uint32_t kUnitRetryAbsMax = OMNI_CPP_UNIT_RETRY_ABS_MAX;                             // | || [PIN] RTY_MAX   ||
// || | ---[ O.3.2: TU-Private Static Host Binary Word Width & Trit Lane Probes ([STD]) ]------------------------------ | || [O.3.2] HOST    ||
// || | - - [ Group O.3.2.a: Prelude Host Word & Trit Mirrors ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.2.a   ||
/**
 * @brief Static host binary word width resolved cleanly from Floor 0 prelude inside this TU.
 * @note Invariant: Mirrors `OMNI_HOST_WORD_BITS` cleanly.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on unsupported host word width.
 */                                                                                                                  // | || [O.3.2] DOC_HBT ||
[[maybe_unused]] constexpr std::uint32_t kUnitHostWordBits = OMNI_HOST_WORD_BITS;                                    // | || [HOST] BITS     ||
/**
 * @brief Static host dual-rail trit lane count (`kUnitHostWordBits / 2U`).
 * @note Invariant: Paired 1:2 with `kUnitHostWordBits`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on host trit-lane drift.
 */                                                                                                                  // | || [O.3.2] DOC_HTR ||
[[maybe_unused]] constexpr std::uint32_t kUnitHostTritLanes = kUnitHostWordBits / 2U;                                // | || [HOST] TRITS    ||
} /* anonymous namespace */                                                                                          // | || [O.3.2] ANON_CL ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: TU Config Override Seam, Quarantined Fallbacks & .rodata State | Z=0 FALLBACK ]------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes generated TU config first, clamps #ifndef fallbacks, and binds TU-private constexpr state.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Hardcoded TU values serve only as survival fallbacks clamped by immutable walls when data is absent.| || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes __has_include/-D; O.4.2 clamps #ifndef rungs; O.4.3 defines anon-namespace POD state.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External TU Config Intake Seam (__has_include & Build Override Latch) ([STD]) ]-------------------- | || [O.4.1] CFGSEAM ||
// || | - - [ Group O.4.1.a: Generated Header Probe & Build Injection Latch ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("omni_template_unit.gen.hpp")                                                                      // | || [O.4.1] PROBE_H ||
#include "omni_template_unit.gen.hpp"                                                                                // | || [O.4.1] LOAD_H  ||
/**
 * @brief Latch set to `1` when a generated C++ TU config header was loaded at compile time.
 * @note Invariant: Feeds `OMNI_CPP_UNIT_CFG_INJECTED` provenance cleanly.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` records generated-config provenance.
 */                                                                                                                  // | || [O.4.1] DOC_GN1 ||
#define OMNI_CPP_UNIT_HAS_GEN 1                                                                                      // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_CPP_UNIT_HAS_GEN                                                                                        // | || [O.4.1] CHK_GEN ||
/**
 * @brief Latch set to `0` when no generated C++ TU config header was present at compile time.
 * @note Invariant: Routes TU startup calmly onto `O.4.2` fallback rungs.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` records fallback provenance.
 */                                                                                                                  // | || [O.4.1] DOC_GN0 ||
#define OMNI_CPP_UNIT_HAS_GEN 0                                                                                      // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if (OMNI_CPP_UNIT_HAS_GEN > 0) || defined(OMNI_CPP_UNIT_IDEAL_BATCH)                                                // | || [O.4.1] CHK_IN1 ||
/**
 * @brief Compile-time TU provenance: `1` when generated header or `-D` ideal batch supplied values.
 * @note Invariant: Stored in `kUnitFallbackState.cfg_injected`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if injected values breach `O.4.2` clamps.
 */                                                                                                                  // | || [O.4.1] DOC_IN1 ||
#define OMNI_CPP_UNIT_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON  ||
#elif defined(OMNI_CPP_UNIT_RETRY_CAP) || defined(OMNI_CPP_UNIT_MAX_BATCH)                                           // | || [O.4.1] CHK_IN2 ||
/**
 * @brief Compile-time TU provenance: `1` when `-D` retry or max batch override supplied values.
 * @note Invariant: Stored in `kUnitFallbackState.cfg_injected`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if overrides breach `O.4.2` clamps.
 */                                                                                                                  // | || [O.4.1] DOC_IN2 ||
#define OMNI_CPP_UNIT_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/**
 * @brief Compile-time TU provenance: `0` when pure Block 2 survival fallback rungs apply.
 * @note Invariant: Keeps `.rodata` survival state deterministic without external configs.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` marks fallback TU provenance.
 */                                                                                                                  // | || [O.4.1] DOC_IN0 ||
#define OMNI_CPP_UNIT_CFG_INJECTED 0                                                                                 // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined TU Fallback Rungs & Compile-Time Axiom Corridor Clamp ([MIN/REQ]) ]-------------------- | || [O.4.2] RUNGS   ||
// || | - - [ Group O.4.2.a: Elastic TU Batch/Retry Fallbacks & Corridor Clamps ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
#ifndef OMNI_CPP_UNIT_MIN_BATCH                                                                                      // | || [O.4.2] IF_MIN  ||
/**
 * @brief Quarantined TU survival minimum batch fallback (default `1U`; bounded by `ABS_MIN`).
 * @note Invariant: `BATCH_ABS_MIN <= MIN_BATCH <= IDEAL_BATCH`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on TU corridor inversion.
 */                                                                                                                  // | || [O.4.2] DOC_MIN ||
#define OMNI_CPP_UNIT_MIN_BATCH 1U                                                                                   // | || [PIN] MIN_B=1   ||
#endif /* OMNI_CPP_UNIT_MIN_BATCH */                                                                                 // | || [O.4.2] END_MIN ||
#ifndef OMNI_CPP_UNIT_IDEAL_BATCH                                                                                    // | || [O.4.2] IF_IDL  ||
/**
 * @brief Quarantined TU ideal batch fallback (default `16U`; overridable by config/build).
 * @note Invariant: `MIN_BATCH <= IDEAL_BATCH <= MAX_BATCH`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on TU corridor inversion.
 */                                                                                                                  // | || [O.4.2] DOC_IDL ||
#define OMNI_CPP_UNIT_IDEAL_BATCH 16U                                                                                // | || [DFLT] IDL_B=16 ||
#endif /* OMNI_CPP_UNIT_IDEAL_BATCH */                                                                               // | || [O.4.2] END_IDL ||
#ifndef OMNI_CPP_UNIT_MAX_BATCH                                                                                      // | || [O.4.2] IF_MAX  ||
/**
 * @brief Quarantined TU upper batch ceiling fallback (default `64U`; clamped by `ABS_MAX`).
 * @note Invariant: `IDEAL_BATCH <= MAX_BATCH <= BATCH_ABS_MAX`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on ceiling breach.
 */                                                                                                                  // | || [O.4.2] DOC_MAX ||
#define OMNI_CPP_UNIT_MAX_BATCH 64U                                                                                  // | || [PIN] MAX_B=64  ||
#endif /* OMNI_CPP_UNIT_MAX_BATCH */                                                                                 // | || [O.4.2] END_MAX ||
#ifndef OMNI_CPP_UNIT_RETRY_CAP                                                                                      // | || [O.4.2] IF_RTY  ||
/**
 * @brief Quarantined TU retry budget fallback (default `4U`; clamped by `RETRY_ABS_MAX`).
 * @note Invariant: `RETRY_CAP <= RETRY_ABS_MAX` checked statically below.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on retry ceiling breach.
 */                                                                                                                  // | || [O.4.2] DOC_RTY ||
#define OMNI_CPP_UNIT_RETRY_CAP 4U                                                                                   // | || [DFLT] RETRY=4  ||
#endif /* OMNI_CPP_UNIT_RETRY_CAP */                                                                                 // | || [O.4.2] END_RTY ||
#if (OMNI_CPP_UNIT_MIN_BATCH < OMNI_CPP_UNIT_BATCH_ABS_MIN)                                                          // | || [O.4.2] CLM_AMN ||
#error "TU fallback MIN_BATCH breached absolute lower wall"                                                          // | || [O.4.2] ERR_AMN ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if (OMNI_CPP_UNIT_MIN_BATCH > OMNI_CPP_UNIT_IDEAL_BATCH)                                                            // | || [O.4.2] CLM_LO  ||
#error "TU fallback ordering violated: MIN_BATCH must be <= IDEAL_BATCH"                                             // | || [O.4.2] ERR_LO  ||
#endif                                                                                                               // | || [O.4.2] END_CLO ||
#if (OMNI_CPP_UNIT_IDEAL_BATCH > OMNI_CPP_UNIT_MAX_BATCH)                                                            // | || [O.4.2] CLM_HI  ||
#error "TU fallback ordering violated: IDEAL_BATCH must be <= MAX_BATCH"                                             // | || [O.4.2] ERR_HI  ||
#endif                                                                                                               // | || [O.4.2] END_CHI ||
#if (OMNI_CPP_UNIT_MAX_BATCH > OMNI_CPP_UNIT_BATCH_ABS_MAX)                                                          // | || [O.4.2] CLM_AMX ||
#error "TU fallback MAX_BATCH breached absolute zero-heap ceiling"                                                   // | || [O.4.2] ERR_AMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if (OMNI_CPP_UNIT_RETRY_CAP > OMNI_CPP_UNIT_RETRY_ABS_MAX)                                                          // | || [O.4.2] CLM_RTY ||
#error "TU fallback RETRY_CAP breached absolute retry ceiling"                                                       // | || [O.4.2] ERR_RTY ||
#endif                                                                                                               // | || [O.4.2] END_RTY ||
// || | ---[ O.4.3: TU-Private Anonymous-Namespace Opaque State & W^X .rodata Fallback ([STD]) ]----------------------- | || [O.4.3] ONTOLOGY||
// || | - - [ Group O.4.3.a: 16B UnitState, 16B UnitProofSheet & Read-Only Survival Fallback ] - - - - - - - - - - - -  | || [GRP] O.4.3.a   ||
namespace {                                                                                                          // | || [O.4.3] ANON_OP ||
/**
 * @brief TU-private 16B standard-layout state descriptor kept hidden from public .hpp ABI.
 *
 * Verified at compile time in Block 4 `A.1` via `unit_state_valid(kUnitFallbackState)`.
 */                                                                                                                  // | || [O.4.3] DOC_CTX ||
struct alignas(4) UnitState {                                                                                        // | || [O.4.3] CTX_STR ||
  std::uint32_t rev_tag;      /**< Interface rev lock matched against kUnitRevPin (bytes 0..3). */                   // | || [POD] REV_TAG   ||
  std::uint32_t batch_cap;    /**< Active batch capacity inside fallback corridor (bytes 4..7). */                   // | || [POD] BATCH_CAP ||
  std::uint32_t retry_cap;    /**< Active retry budget bounded by kUnitRetryAbsMax (bytes 8..11). */                 // | || [POD] RETRY_CAP ||
  std::uint32_t cfg_injected; /**< Provenance latch (0 = fallback, 1 = injected; bytes 12..15). */                   // | || [POD] INJECTED  ||
};                                                                                                                 // ==| || [POD] END_CTX   ||
/**
 * @brief TU-private 16B standard-layout ProofSheet sealing Block 4 TU criteria & earned baton.
 *
 * Synthesized once (`1x`) in Block 4 `A.5` `unit_proof_sheet` and consumed by Block 5 `C.1` and
 * `C.4` without re-running TU self-audit or edge probes.
 */                                                                                                                  // | || [O.4.3] DOC_PS  ||
struct alignas(4) UnitProofSheet {                                                                                   // | || [O.4.3] PS_STR  ||
  std::uint32_t earned_baton;    /**< Non-zero baton iff valid & non-fault (bytes 0..3). */                          // | || [POD] PS_BATON  ||
  std::uint16_t criteria_mask;   /**< 4-bit section pass bitmask (0x000F clean; bytes 4..5). */                      // | || [POD] PS_MASK   ||
  std::uint16_t escalation_code; /**< Rank-0 error code kErr* (bytes 6..7). */                                       // | || [POD] PS_ESC    ||
  std::int8_t sec1_verify;       /**< Section 1 Always-Pass verdict (+1/-1/-2; byte 8). */                           // | || [POD] PS_SEC1   ||
  std::int8_t sec2_validate;     /**< Section 2 Never-Fail verdict (+1/-1; byte 9). */                               // | || [POD] PS_SEC2   ||
  std::int8_t sec3_triad;        /**< Section 3 Triad-Gate verdict (+1/0/-1/-2; byte 10). */                         // | || [POD] PS_SEC3   ||
  std::int8_t sec4_emerge;       /**< Section 4 Edge-Probe verdict (+1/-1; byte 11). */                              // | || [POD] PS_SEC4   ||
  std::int8_t validity;          /**< Structural validity (+1 valid, -1 invalid, -2 halt; 12). */                    // | || [POD] PS_VALID  ||
  std::int8_t soundness;         /**< Runtime soundness (+1 full, 0 await, -1 fault; byte 13). */                    // | || [POD] PS_SOUND  ||
  std::int8_t t4_verdict;        /**< Monotone meet across sections (+1/0/-1/-2; byte 14). */                        // | || [POD] PS_T4     ||
  std::uint8_t reserved;         /**< Explicit zero alignment pad (must be 0; byte 15). */                           // | || [POD] PS_PAD    ||
};                                                                                                                 // ==| || [POD] END_PS    ||
/**
 * @brief W^X read-only `.rodata` survival fallback descriptor for zero-heap C++ TU startup.
 * @note Invariant: Immutable 16B `constexpr` descriptor verified at compile time in Block 4 `A.1`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` if `.rodata` fallback fails self-audit.
 */                                                                                                                  // | || [O.4.3] DOC_ROD ||
[[maybe_unused]] constexpr UnitState kUnitFallbackState{                                                             // | || [O.4.3] ROD_OPN ||
  kUnitRevPin, OMNI_CPP_UNIT_IDEAL_BATCH, OMNI_CPP_UNIT_RETRY_CAP, OMNI_CPP_UNIT_CFG_INJECTED                        // | || [O.4.3] ROD_VAL ||
};                                                                                                                 // ==| || [O.4.3] ROD_END ||
} /* anonymous namespace */                                                                                          // | || [O.4.3] ANON_CL ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Loads its paired header first, isolates private helper settings in an anonymous scope, : || [O.5] HUMAN     ||
// ||   :   and pins safe backup numbers in read-only memory so startup works even without external config files.       : || [O.5] HUMAN+    ||
// ||   : For Intermediate Developers: Uses a non-zero OMNI_PRELUDE_MASK_ALL check (growing cleanly past 0x3F/0xFF/     : || [O.5] INTERMED  ||
// ||   :   0x3FFF), 4-level Subsection->Group rooms, and 16B standard-layout UnitState inside anonymous namespace.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Completes Static Hemisphere X for C++17..C++23 translation units under  : || [O.5] ENGINE    ||
// ||   :   -fno-exceptions -fno-rtti with internal-linkage constexpr walls, .rodata fallbacks & closed /** */ hovers.  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=cpp_opening.unit | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ extern_c=false | asm_safe=false | width_ceiling=143 | record_bytes=144 | no_leak=true        : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ audience=tri | schema_tier=template_schema | subsections=7 | groups=7                        : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (class=cpp_opening.unit); yielding cleanly across OPENING --> BODY to Block 3 TU. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
