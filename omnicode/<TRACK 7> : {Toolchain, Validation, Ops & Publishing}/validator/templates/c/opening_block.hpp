// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | C++17..23 Axioms, Config & Fallback| [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Constexpr | O.4 Fallback & POD | O.5 Tri | O.6 Gate  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & C++17..C++23 Native Header Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  cpp_opening.header : Native C++17..C++23 freestanding header (-fno-exceptions -fno-rtti).            | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] File Doc & Guard     : Hoverable @file docstring + #ifndef/#define guard matched in Blk 5. | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Freestanding Firewall: C++17+ check, <cstddef>/<cstdint>/<type_traits> & scoped namespace. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Constexpr Axioms     : Inline constexpr walls + Rank-0 errors (O.3.1) & host probes (3.2). | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Config, Fallback, POD: __has_include seam, clamps, rails, 20B Card & 16B ProofSheet POD.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Aud Model & Gate : Tri-audience mental model + verified cpp_opening.header posture.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical C++ header include guard matched at EOF in Block 5.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Portable #ifndef/#define guards prevent symlink double-inclusion while rooting clangd file hovers.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Leaves lock one canonical _HPP guard; sub-orchestrators split once-guarded core from re-entry body. | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Hoverable File Brief & Canonical Once-Guard ([MIN/REQ]) ]------------------------------------------ | || [O.1.1] GUARD   ||
// || | - - [ Group O.1.1.a: File Docstring & Include Guard Latch ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/**
 * @file
 * @brief Track N ISO C++17..C++23 zero-exception axiom, config, and fallback header.
 * @note Invariant: Freestanding `-fno-exceptions -fno-rtti` header with zero STL heap usage.
 * @note DAR: `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]` on missing header guard or subclass drift.
 */                                                                                                                  // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACKN_MODULE_TEMPLATE_HPP                                                                          // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACKN_MODULE_TEMPLATE_HPP                                                                        // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Freestanding C++17..C++23 Firewall & Scoped Namespace | Z=0 FIREWALL ]---------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Enforces ISO C++17+, admits freestanding standard headers, and opens the scoped module namespace.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Native C++ headers use namespaces/constexpr (never file-wide extern "C" or global using namespace). | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Pulls only <cstddef>, <cstdint>, <type_traits> under -fno-exceptions -fno-rtti; closed in Block 5.  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Freestanding C++17+ Headers & Scoped Module Namespace ([MIN/REQ]) ]-------------------------------- | || [O.2.1] FIREWL  ||
// || | - - [ Group O.2.1.a: Standard Guard, Zero-STL Includes & Namespace Open ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
#if !defined(__cplusplus) || (__cplusplus < 201703L)                                                                 // | || [O.2] CXX_CHK   ||
#error "opening_block.hpp requires ISO C++17, C++20, or C++23"                                                       // | || [O.2] CXX_ERR   ||
#endif                                                                                                               // | || [O.2] CXX_END   ||
#include <cstddef>                                                                                                   // | || [!] ZERO_LIBC   ||
#include <cstdint>                                                                                                   // | || [O.2] CSTDINT   ||
#include <type_traits>                                                                                               // | || [O.2] TRAITS    ||
/**
 * @brief Canonical Track N zero-exception/zero-RTTI C++17..C++23 module namespace.
 * @note Invariant: Closed deterministically in Block 5 `C.3.2` with zero `using namespace` leaks.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` on global namespace pollution.
 */                                                                                                                  // | || [O.2] DOC_NS    ||
namespace omnicode::template_mod {                                                                                 // ==| || [C++] NS_OPEN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Inline Constexpr Axioms & Host Probes | Z=0 AXIOMS ]------------------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks ODR-safe inline constexpr Rev 5 ABI pins, ladder, Rank-0 errors, walls, and host probes.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Hard constants live ONLY in Block 2; inline constexpr yields first-class typed clangd AST hovers.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins immutable axioms + Rank-0 error band; O.3.2 computes static host word bits & trit lanes. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ODR-Safe Inline Constexpr ABI Pins, Walls & Rank-0 Error Band ([MIN/REQ]) ]------------------------ | || [O.3.1] AXIOMS  ||
// || | - - [ Group O.3.1.a: Immutable ABI Revision, Width Ladder & Corridor Walls ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * @brief Preprocessor mirror of unoverrideable lower floor wall for fallback clamps (`8`).
 * @note Invariant: Mirrors `kAbsMinCap` for `#if` preprocessor bounds checks.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on floor inversion.
 */                                                                                                                  // | || [O.3.1] DOC_PMN ||
#define OMNI_CPP_TMPL_ABS_MIN_CAP 8U                                                                                 // | || [PIN] PMIN=8    ||
/**
 * @brief Preprocessor mirror of unoverrideable zero-heap ceiling for fallback clamps (`1024`).
 * @note Invariant: Mirrors `kAbsMaxCap` for `#if` preprocessor bounds checks.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on ceiling breach.
 */                                                                                                                  // | || [O.3.1] DOC_PMX ||
#define OMNI_CPP_TMPL_ABS_MAX_CAP 1024U                                                                              // | || [PIN] PMAX=1024 ||
/**
 * @brief Immutable module interface ABI revision pin (`Rev 5`).
 * @note Value: Fixed at `5U`; verified via `static_assert` in Block 4 `A.1`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on ABI revision drift.
 */                                                                                                                  // | || [O.3.1] DOC_REV ||
inline constexpr std::uint32_t kInterfaceRev = 5U;                                                                 // ==| || [PIN] REV=5     ||
/**
 * @brief Immutable survival word minimum bits (`16`-bit rung).
 * @note Invariant: Equals `2U * kTritMinLanes`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on bit/trit ladder skew.
 */                                                                                                                  // | || [O.3.1] DOC_WMN ||
inline constexpr std::uint32_t kWordMinBits = 16U;                                                                   // | || [PIN] W_MIN=16  ||
/**
 * @brief Immutable ceiling word width bits (`64`-bit rung).
 * @note Invariant: Equals `2U * kTritMaxLanes`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on bit/trit ladder skew.
 */                                                                                                                  // | || [O.3.1] DOC_WMX ||
inline constexpr std::uint32_t kWordMaxBits = 64U;                                                                   // | || [PIN] W_MAX=64  ||
/**
 * @brief Immutable survival dual-rail trit minimum lanes (`8`-trit rung).
 * @note Invariant: Paired 1:2 with `kWordMinBits`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on trit-floor skew.
 */                                                                                                                  // | || [O.3.1] DOC_TMN ||
inline constexpr std::uint32_t kTritMinLanes = 8U;                                                                   // | || [PIN] T_MIN=8   ||
/**
 * @brief Immutable ceiling dual-rail trit lanes (`32`-trit rung).
 * @note Invariant: Paired 1:2 with `kWordMaxBits`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on trit-ceiling skew.
 */                                                                                                                  // | || [O.3.1] DOC_TMX ||
inline constexpr std::uint32_t kTritMaxLanes = 32U;                                                                  // | || [PIN] T_MAX=32  ||
/**
 * @brief Unoverrideable physical floor wall bounding fallback `MIN_CAP` overrides (`8`).
 * @note Invariant: Bounded statically in Block 4 `A.1`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on floor inversion.
 */                                                                                                                  // | || [O.3.1] DOC_AMN ||
inline constexpr std::uint32_t kAbsMinCap = OMNI_CPP_TMPL_ABS_MIN_CAP;                                               // | || [PIN] ABS_MIN=8 ||
/**
 * @brief Unoverrideable zero-heap stack ceiling wall bounding fallback `MAX_CAP` (`1024`).
 * @note Invariant: Protects stack frames under `ALLOC_ZERO_HEAP`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on stack ceiling breach.
 */                                                                                                                  // | || [O.3.1] DOC_AMX ||
inline constexpr std::uint32_t kAbsMaxCap = OMNI_CPP_TMPL_ABS_MAX_CAP;                                               // | || [PIN] ABS_MAX   ||
// || | - - [ Group O.3.1.b: Rank-0 Module Error Code Band (16-Bit Atomic Pins) ] - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.b   ||
/**
 * @brief Rank-0 clear error code (`0x0000`: zero error condition).
 * @note Value: Certifies clean `+1:PROCEED` or resting `0:AWAIT` posture.
 * @note DAR: Clear baseline paired with `[E-LANG-0101..0104]`.
 */                                                                                                                  // | || [O.3.1] DOC_E0  ||
inline constexpr std::uint16_t kErrOk = 0x0000U;                                                                     // | || [ERR] OK=0x0000 ||
/**
 * @brief Rank-0 error code: null pointer or missing caller sink (`0x0F01`).
 * @note Invariant: Returned whenever a caller pointer parameter is `nullptr`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on null pointer violation.
 */                                                                                                                  // | || [O.3.1] DOC_E1  ||
inline constexpr std::uint16_t kErrNullPtr = 0x0F01U;                                                                // | || [ERR] NULL_PTR  ||
/**
 * @brief Rank-0 error code: caller ABI revision pin mismatch (`0x0F02`).
 * @note Invariant: Returned when `Config::version_tag != kInterfaceRev`.
 * @note DAR: `[E-LANG-0101 | Tryte5 244/0xF4 Rollback]` on stale ABI revision.
 */                                                                                                                  // | || [O.3.1] DOC_E2  ||
inline constexpr std::uint16_t kErrRevMismatch = 0x0F02U;                                                            // | || [ERR] REV_BAD   ||
/**
 * @brief Rank-0 error code: requested capacity breached `MIN..MAX` corridor (`0x0F03`).
 * @note Invariant: Returned when `Config::flags` falls outside `[kFallbackMinCap..kMaxCap]`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on corridor breach.
 */                                                                                                                  // | || [O.3.1] DOC_E3  ||
inline constexpr std::uint16_t kErrCorridor = 0x0F03U;                                                               // | || [ERR] CORRIDOR  ||
/**
 * @brief Rank-0 error code: Block 4 self-audit or triad tripwire halted (`0x0F04`).
 * @note Invariant: Locks Block 5 commit gate closed until Operator repair.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on preflight tripwire.
 */                                                                                                                  // | || [O.3.1] DOC_E4  ||
inline constexpr std::uint16_t kErrTripwire = 0x0F04U;                                                               // | || [ERR] TRIPWIRE  ||
// || | ---[ O.3.2: Static Host Binary Word Width & Dual-Rail Trit Lane Probes ([STD]) ]------------------------------- | || [O.3.2] HOST    ||
// || | - - [ Group O.3.2.a: Compile-Time Host Word & Trit Probes ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.2.a   ||
/**
 * @brief Static host binary word width computed directly from `sizeof(void *)` at compile time.
 * @note Invariant: Bounded inside `[kWordMinBits..kWordMaxBits]`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on unsupported host word width.
 */                                                                                                                  // | || [O.3.2] DOC_HBT ||
inline constexpr std::uint32_t kHostWordBits = static_cast<std::uint32_t>(sizeof(void *) * 8U);                      // | || [HOST] BITS     ||
/**
 * @brief Static host dual-rail trit lane count (`kHostWordBits / 2U`).
 * @note Invariant: Bounded inside `[kTritMinLanes..kTritMaxLanes]`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on host trit-lane drift.
 */                                                                                                                  // | || [O.3.2] DOC_HTR ||
inline constexpr std::uint32_t kHostTritLanes = kHostWordBits / 2U;                                                  // | || [HOST] TRITS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config-Driven Seam, Quarantined Fallback Rungs & Typed POD Ontology | Z=0 FALLBACK ]-------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes generated C++ config first, clamps fallbacks, lifts constexpr rungs & defines rails + PODs.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Hardcoded rungs act strictly as survival fallbacks clamped by immutable walls; static_assert=Blk 4. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes __has_include/-D; O.4.2 clamps + lifts constexpr; O.4.3 defines rails, Config & Card.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Build Override Latch) ([STD]) ]----------------------- | || [O.4.1] CFGSEAM ||
// || | - - [ Group O.4.1.a: Generated Header Probe & Build Injection Latch ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("omni_template_config.gen.hpp")                                                                    // | || [O.4.1] PROBE_H ||
#include "omni_template_config.gen.hpp"                                                                              // | || [O.4.1] LOAD_H  ||
/**
 * @brief Latch set to `1` when generated C++ config header was loaded at compile time.
 * @note Invariant: Feeds `kCfgInjected` provenance tracking cleanly.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` distinguishes injected vs fallback build.
 */                                                                                                                  // | || [O.4.1] DOC_GN1 ||
#define OMNI_CPP_TMPL_HAS_GEN_CONFIG 1                                                                               // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_CPP_TMPL_HAS_GEN_CONFIG                                                                                 // | || [O.4.1] CHK_GEN ||
/**
 * @brief Latch set to `0` when no generated C++ config header was present at compile time.
 * @note Invariant: Routes module calmly onto quarantined `O.4.2` fallback rungs.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` records fallback provenance.
 */                                                                                                                  // | || [O.4.1] DOC_GN0 ||
#define OMNI_CPP_TMPL_HAS_GEN_CONFIG 0                                                                               // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if (OMNI_CPP_TMPL_HAS_GEN_CONFIG > 0) || defined(OMNI_CPP_TMPL_IDEAL_CAP)                                           // | || [O.4.1] CHK_IN1 ||
/**
 * @brief Compile-time provenance: `1` when generated header or `-D` ideal cap supplied values.
 * @note Invariant: Lifted into typed `inline constexpr bool kCfgInjected`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if injected values breach `O.4.2` clamps.
 */                                                                                                                  // | || [O.4.1] DOC_IN1 ||
#define OMNI_CPP_TMPL_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON  ||
#elif defined(OMNI_CPP_TMPL_BUFFER_CAP) || defined(OMNI_CPP_TMPL_MAX_CAP)                                            // | || [O.4.1] CHK_IN2 ||
/**
 * @brief Compile-time provenance: `1` when `-D` buffer or max cap override supplied build values.
 * @note Invariant: Lifted into typed `inline constexpr bool kCfgInjected`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if overrides breach `O.4.2` clamps.
 */                                                                                                                  // | || [O.4.1] DOC_IN2 ||
#define OMNI_CPP_TMPL_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/**
 * @brief Compile-time provenance: `0` when pure Block 2 survival fallback rungs apply.
 * @note Invariant: Keeps fallback provenance explicit (`Source::kFallback`).
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` signals standing survival fallback.
 */                                                                                                                  // | || [O.4.1] DOC_IN0 ||
#define OMNI_CPP_TMPL_CFG_INJECTED 0                                                                                 // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
/**
 * @brief Typed compile-time provenance flag bridged from config intake seam (`true` = injected).
 * @note Invariant: ODR-safe `inline constexpr` mirror of `OMNI_CPP_TMPL_CFG_INJECTED`.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` separates fallback vs injected provenance.
 */                                                                                                                  // | || [O.4.1] DOC_CIN ||
inline constexpr bool kCfgInjected = (OMNI_CPP_TMPL_CFG_INJECTED != 0);                                              // | || [O.4.1] CFG_INJ ||
// || | ---[ O.4.2: Quarantined Hardcoded Fallback Rungs, Preprocessor Clamp & Constexpr Bridge ([MIN/REQ]) ]---------- | || [O.4.2] RUNGS   ||
// || | - - [ Group O.4.2.a: Elastic Fallback Defaults, Clamps & Constexpr Mirrors ] - - - - - - - - - - - - - - - - -  | || [GRP] O.4.2.a   ||
#ifndef OMNI_CPP_TMPL_FALLBACK_MIN_CAP                                                                               // | || [O.4.2] IF_MIN  ||
/**
 * @brief Quarantined survival floor capacity fallback (default `16U`; bounded by `ABS_MIN_CAP`).
 * @note Invariant: `ABS_MIN_CAP <= FALLBACK_MIN_CAP <= IDEAL_CAP`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on corridor inversion.
 */                                                                                                                  // | || [O.4.2] DOC_MIN ||
#define OMNI_CPP_TMPL_FALLBACK_MIN_CAP 16U                                                                           // | || [PIN] MIN_CAP   ||
#endif /* OMNI_CPP_TMPL_FALLBACK_MIN_CAP */                                                                          // | || [O.4.2] END_MIN ||
#ifndef OMNI_CPP_TMPL_IDEAL_CAP                                                                                      // | || [O.4.2] IF_IDL  ||
/**
 * @brief Quarantined ideal target capacity fallback (default `64U`; overridable by config/build).
 * @note Invariant: `FALLBACK_MIN_CAP <= IDEAL_CAP <= MAX_CAP`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on corridor inversion.
 */                                                                                                                  // | || [O.4.2] DOC_IDL ||
#define OMNI_CPP_TMPL_IDEAL_CAP 64U                                                                                  // | || [DFLT] IDEAL=64 ||
#endif /* OMNI_CPP_TMPL_IDEAL_CAP */                                                                                 // | || [O.4.2] END_IDL ||
#ifndef OMNI_CPP_TMPL_MAX_CAP                                                                                        // | || [O.4.2] IF_MAX  ||
/**
 * @brief Quarantined upper capacity ceiling fallback (default `256U`; clamped by `ABS_MAX_CAP`).
 * @note Invariant: `IDEAL_CAP <= MAX_CAP <= ABS_MAX_CAP`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on stack ceiling breach.
 */                                                                                                                  // | || [O.4.2] DOC_MAX ||
#define OMNI_CPP_TMPL_MAX_CAP 256U                                                                                   // | || [PIN] MAX_CAP   ||
#endif /* OMNI_CPP_TMPL_MAX_CAP */                                                                                   // | || [O.4.2] END_MAX ||
#ifndef OMNI_CPP_TMPL_BUFFER_CAP                                                                                     // | || [O.4.2] IF_BUF  ||
/**
 * @brief Quarantined stack buffer capacity fallback bound to `IDEAL_CAP` unless overridden.
 * @note Invariant: Bounded inside `[FALLBACK_MIN_CAP..MAX_CAP]`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on buffer corridor breach.
 */                                                                                                                  // | || [O.4.2] DOC_BUF ||
#define OMNI_CPP_TMPL_BUFFER_CAP OMNI_CPP_TMPL_IDEAL_CAP                                                             // | || [DFLT] BUF_CAP  ||
#endif /* OMNI_CPP_TMPL_BUFFER_CAP */                                                                                // | || [O.4.2] END_BUF ||
#ifndef OMNI_CPP_TMPL_ELASTIC_TIER                                                                                   // | || [O.4.2] IF_TIER ||
/**
 * @brief Elastic scaling tier latch (`1U` = nominal `IDEAL` tier, `0U` = degraded `MIN` tier).
 * @note Invariant: Degraded tier holds calmly at `Status::kAwait`.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` on degraded survival tier.
 */                                                                                                                  // | || [O.4.2] DOC_TR  ||
#define OMNI_CPP_TMPL_ELASTIC_TIER 1U                                                                                // | || [DFLT] TIER=1   ||
#endif /* OMNI_CPP_TMPL_ELASTIC_TIER */                                                                              // | || [O.4.2] END_TR  ||
#if (OMNI_CPP_TMPL_FALLBACK_MIN_CAP < OMNI_CPP_TMPL_ABS_MIN_CAP)                                                     // | || [O.4.2] CLM_AMN ||
#error "Fallback MIN_CAP breached absolute physical floor"                                                           // | || [O.4.2] ERR_AMN ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if (OMNI_CPP_TMPL_FALLBACK_MIN_CAP > OMNI_CPP_TMPL_IDEAL_CAP)                                                       // | || [O.4.2] CLM_LO  ||
#error "Fallback ordering violated: MIN_CAP must be <= IDEAL_CAP"                                                    // | || [O.4.2] ERR_LO  ||
#endif                                                                                                               // | || [O.4.2] END_CLO ||
#if (OMNI_CPP_TMPL_IDEAL_CAP > OMNI_CPP_TMPL_MAX_CAP)                                                                // | || [O.4.2] CLM_HI  ||
#error "Fallback ordering violated: IDEAL_CAP must be <= MAX_CAP"                                                    // | || [O.4.2] ERR_HI  ||
#endif                                                                                                               // | || [O.4.2] END_CHI ||
#if (OMNI_CPP_TMPL_BUFFER_CAP < OMNI_CPP_TMPL_FALLBACK_MIN_CAP)                                                      // | || [O.4.2] CLM_BFL ||
#error "Fallback BUFFER_CAP sits below FALLBACK_MIN_CAP floor"                                                       // | || [O.4.2] ERR_BFL ||
#endif                                                                                                               // | || [O.4.2] END_BFL ||
#if (OMNI_CPP_TMPL_BUFFER_CAP > OMNI_CPP_TMPL_MAX_CAP)                                                               // | || [O.4.2] CLM_BFH ||
#error "Fallback BUFFER_CAP sits above MAX_CAP ceiling"                                                              // | || [O.4.2] ERR_BFH ||
#endif                                                                                                               // | || [O.4.2] END_BFH ||
#if (OMNI_CPP_TMPL_MAX_CAP > OMNI_CPP_TMPL_ABS_MAX_CAP)                                                              // | || [O.4.2] CLM_AMX ||
#error "Fallback MAX_CAP breached absolute zero-heap ceiling"                                                        // | || [O.4.2] ERR_AMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
/**
 * @brief Typed `inline constexpr` mirror of survival minimum capacity fallback rung.
 * @note Invariant: Equals `OMNI_CPP_TMPL_FALLBACK_MIN_CAP` after `O.4.2` clamps.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on caliper mismatch.
 */                                                                                                                  // | || [O.4.2] DOC_KMN ||
inline constexpr std::uint32_t kFallbackMinCap = OMNI_CPP_TMPL_FALLBACK_MIN_CAP;                                     // | || [O.4.2] K_MIN   ||
/**
 * @brief Typed `inline constexpr` mirror of ideal target capacity fallback rung.
 * @note Invariant: Equals `OMNI_CPP_TMPL_IDEAL_CAP` within `[kFallbackMinCap..kMaxCap]`.
 * @note DAR: `[E-LANG-0104 | Tryte5 243/0xF3 Halt]` on caliper mismatch.
 */                                                                                                                  // | || [O.4.2] DOC_KID ||
inline constexpr std::uint32_t kIdealCap = OMNI_CPP_TMPL_IDEAL_CAP;                                                  // | || [O.4.2] K_IDEAL ||
/**
 * @brief Typed `inline constexpr` mirror of upper capacity ceiling fallback rung.
 * @note Invariant: Equals `OMNI_CPP_TMPL_MAX_CAP` clamped by `kAbsMaxCap`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on ceiling breach.
 */                                                                                                                  // | || [O.4.2] DOC_KMX ||
inline constexpr std::uint32_t kMaxCap = OMNI_CPP_TMPL_MAX_CAP;                                                      // | || [O.4.2] K_MAX   ||
/**
 * @brief Typed `inline constexpr` mirror of active stack buffer capacity fallback rung.
 * @note Invariant: Bounded inside `[kFallbackMinCap..kMaxCap]`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` on buffer corridor breach.
 */                                                                                                                  // | || [O.4.2] DOC_KBF ||
inline constexpr std::uint32_t kBufferCap = OMNI_CPP_TMPL_BUFFER_CAP;                                                // | || [O.4.2] K_BUF   ||
/**
 * @brief Typed `inline constexpr` mirror of elastic scaling tier latch (`1` = IDEAL, `0` = MIN).
 * @note Invariant: Governs nominal vs degraded fallback routing cleanly.
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` on degraded tier.
 */                                                                                                                  // | || [O.4.2] DOC_KTR ||
inline constexpr std::uint32_t kElasticTier = OMNI_CPP_TMPL_ELASTIC_TIER;                                            // | || [O.4.2] K_TIER  ||
// || | ---[ O.4.3: 4-State Provenance, Double-Rail Enums, 8B Config & 20B Flight Card ([STD]) ]----------------------- | || [O.4.3] ONTOLOGY||
// || | - - [ Group O.4.3.a: Uniform 2-Bit Provenance, Micro -SI & Macro CPI- Rail Enums ] - - - - - - - - - - - - - -  | || [GRP] O.4.3.a   ||
/**
 * @brief Uniform 2-bit provenance tag (`0`=FALLBACK, `1`=CONFIG, `2`=DATA, `3`=CONFIG_DATA).
 * @note Invariant: Stored in `FlightCard::provenance` (`0..3`).
 * @note DAR: `[W-LANG-0103 | Tryte5 245/0xF5 Await]` tracks fallback provenance cleanly.
 */                                                                                                                  // | || [O.4.3] DOC_SRC ||
enum class Source : std::uint8_t {                                                                                   // | || [O.4.3] SRC_ENM ||
  kFallback = 0U,   /**< Pure Block 2 O.4.2 survival fallback rung (0:AWAIT baseline). */                            // | || [O.4.3] SRC_FLB ||
  kConfig = 1U,     /**< Compile-time config injected via generated header or -D flag. */                            // | || [O.4.3] SRC_CFG ||
  kData = 2U,       /**< Live external .tablet/.toml data verified at runtime (+1). */                               // | || [O.4.3] SRC_DAT ||
  kConfigData = 3U  /**< Both compile-time config & runtime external data active (+1). */                            // | || [O.4.3] SRC_CD  ||
};                                                                                                                   // | || [O.4.3] SRC_END ||
/**
 * @brief Micro `-SI` quad-state T4 outcome status across validation gates (`+1/0/-1/-2`).
 * @note Invariant: Matches C/Rust `T4Verdict` discriminants (`+1/0/-1/-2`) 1:1.
 * @note DAR: Maps `-1` -> `[E-LANG-0102 | Rollback]`, `-2` -> `[E-LANG-0104 | Halt]`.
 */                                                                                                                  // | || [O.4.3] DOC_ST  ||
enum class Status : std::int8_t {                                                                                    // | || [O.4.3] ST_ENUM ||
  kProceed = 1,   /**< Nominal +1:PROCEED: explicit state and bounds verified cleanly. */                            // | || [+1] PROCEED    ||
  kAwait = 0,     /**< Balanced 0:AWAIT: survival fallback or degraded MIN mode active. */                           // | || [0] AWAIT       ||
  kRollback = -1, /**< Reject -1:ROLLBACK: stale revision or corridor breach detected. */                            // | || [-1] ROLLBACK   ||
  kHalt = -2      /**< Fail-closed NULL:HALT (-2): hard tripwire safety gate fired. */                               // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4.3] ST_END  ||
/**
 * @brief Macro `CPI-` governance rail paired 1:1 with Micro `-SI` `Status` inside `FlightCard`.
 * @note Invariant: Discriminants mirror `Status` (`+1/0/-1/-2`).
 * @note DAR: Maps `kTrip` (`-2`) to `[E-LANG-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4.3] DOC_CPI ||
enum class CpiRail : std::int8_t {                                                                                   // | || [O.4.3] CPI_ENM ||
  kClear = 1,  /**< +1:CLEAR: macro governance aligns with verified micro state. */                                  // | || [+1] CLEAR      ||
  kAwait = 0,  /**< 0:AWAIT: resting at survival fallback or paused review gate. */                                  // | || [0] AWAIT       ||
  kThrow = -1, /**< -1:THROW: localized fault routed to DAR repair coordinates. */                                   // | || [-1] THROW      ||
  kTrip = -2   /**< NULL:TRIP: hard tripwire lock escalated to Operator review. */                                   // | || [NULL] TRIP     ||
};                                                                                                                   // | || [O.4.3] CPI_END ||
// || | - - [ Group O.4.3.b: Zero-Padding 8B Config, 20B FlightCard & 16B ProofSheet PODs ] - - - - - - - - - - - - -   | || [GRP] O.4.3.b   ||
/**
 * @brief Standard-layout 8B POD config matching C/Rust #[repr(C)] TemplateCfg (4B align).
 *
 * Rejects stale `version_tag` (`kErrRevMismatch`) and out-of-corridor `flags` (`kErrCorridor`)
 * in Block 3 `B.1..B.2`.
 */                                                                                                                  // | || [O.4.3] DOC_CFG ||
struct alignas(4) Config {                                                                                           // | || [O.4.3] CFG_STR ||
  std::uint32_t version_tag; /**< Interface rev matching kInterfaceRev (bytes 0..3). */                              // | || [POD] VERSION   ||
  std::uint32_t flags;       /**< Requested or normalized capacity in corridor (bytes 4..7). */                      // | || [POD] FLAGS     ||
};                                                                                                                 // ==| || [POD] END_CF    ||
/**
 * @brief Zero-padding 20B standard-layout stack FlightCard pairing CPI- & -SI rails (4B align).
 *
 * Stamped once (`1x`) in Block 5 `C.1` from Block 4 `A.5` `proof_sheet` and checked by Block 5
 * `C.4` `can_commit` before committing any resolved config.
 */                                                                                                                  // | || [O.4.3] DOC_FC  ||
struct alignas(4) FlightCard {                                                                                       // | || [O.4.3] FC_STR  ||
  std::uint32_t rev_tag;    /**< Verified interface revision pin (bytes 0..3). */                                    // | || [POD] REV_TAG   ||
  std::uint32_t active_cap; /**< Resolved active corridor capacity (bytes 4..7). */                                  // | || [POD] ACT_CAP   ||
  std::uint16_t baton_mask; /**< Cumulative earned DAG baton bitmask (bytes 8..9). */                                // | || [POD] BATON_MSK ||
  std::uint16_t last_err;   /**< Rank-0 16-bit error code pin kErr* (bytes 10..11). */                               // | || [POD] LAST_ERR  ||
  std::int8_t cpi_rail;     /**< Macro CPI- governance signal (+1/0/-1/-2; byte 12). */                              // | || [POD] CPI_RAIL  ||
  std::int8_t si_rail;      /**< Micro -SI structural verdict (+1/0/-1/-2; byte 13). */                              // | || [POD] SI_RAIL   ||
  std::int8_t final_t4;     /**< Combined safe-stop T4 exit verdict (+1/0/-1/-2; byte 14). */                        // | || [POD] FINAL_T4  ||
  std::uint8_t provenance;  /**< Uniform 2-bit source tag (0..3; byte 15). */                                        // | || [POD] PROVEN    ||
  std::uint8_t sec1_ok;     /**< Block 4 Section 1 Always-Pass witness flag (0/1; byte 16). */                       // | || [POD] SEC1_OK   ||
  std::uint8_t sec2_ok;     /**< Block 4 Section 2 Never-Fail witness flag (0/1; byte 17). */                        // | || [POD] SEC2_OK   ||
  std::uint8_t sec3_ok;     /**< Block 4 Section 3 Triad-Gate witness flag (0/1; byte 18). */                        // | || [POD] SEC3_OK   ||
  std::uint8_t sec4_ok;     /**< Block 4 Section 4 Edge-Probe witness flag (0/1; byte 19). */                        // | || [POD] SEC4_OK   ||
};                                                                                                                 // ==| || [POD] END_FC    ||
/**
 * @brief Zero-padding 16B standard-layout ProofSheet sealing Block 4 criteria & earned baton.
 *
 * Computed once (`1x`) in Block 4 `A.5` `proof_sheet` (compile-time constexpr-proven). Releases
 * a non-zero `earned_baton` strictly when `validity > 0` and `t4_verdict >= 0`.
 */                                                                                                                  // | || [O.4.3] DOC_PS  ||
struct alignas(4) ProofSheet {                                                                                       // | || [O.4.3] PS_STR  ||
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
 * @brief Survival fallback `constexpr` POD config built from immutable rev and buffer cap.
 * @note Invariant: Zero-heap, `noexcept`, `constexpr` matching C `OMNI_TEMPLATE_DEFAULT_CFG`.
 * @note DAR: `[E-LANG-0102 | Tryte5 244/0xF4 Rollback]` if copied and mutated out of bounds.
 */                                                                                                                  // | || [O.4.3] DOC_INI ||
inline constexpr Config kDefaultConfig{kInterfaceRev, kBufferCap};                                                 // ==| || [O.4.3] DFLT_CF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps permanent rules as typed compile-time constants and safe backup numbers in a     : || [O.5] HUMAN     ||
// ||   :   scoped namespace so external configs steer behavior while bare-metal startup stays safe without them.       : || [O.5] HUMAN+    ||
// ||   : For Intermediate Developers: Separates Rank-0 kErr* pins, 4-state Source (kFallback..kConfigData), CpiRail    : || [O.5] INTERMED  ||
// ||   :   & Status double-rail enums, 8B Config POD & 20B FlightCard inside 4-level Subsection->Group chambers.       : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Completes Static Hemisphere X for native C++17..C++23 headers under     : || [O.5] ENGINE    ||
// ||   :   -fno-exceptions -fno-rtti with ODR-safe inline constexpr pins, zero-padding alignas(4) PODs & C/Rust ABI.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=cpp_opening.header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true : || [O.6] POSTURE   ||
// ||   : @intake_posture+ extern_c=false | asm_safe=false | width_ceiling=143 | record_bytes=144 | no_leak=true        : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ audience=tri | schema_tier=template_schema | subsections=7 | groups=9                        : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (class=cpp_opening.header); yielding cleanly across OPENING --> BODY.             : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
