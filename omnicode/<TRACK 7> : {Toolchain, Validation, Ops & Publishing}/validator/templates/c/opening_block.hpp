// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | <C++17..23 HEADER AXIOMS/FALLBACK> | [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Constexpr | O.4 Fallback & POD | O.5 Model | O.6 Gate|| [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & C++17..C++23 Native Header Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  cpp_<header/sub_orchestrator>: Native C++17..C++23 freestanding header (-fno-exceptions -fno-rtti).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + #ifndef/#define guard matched in Block 5. | || [O.0] ITEM_1    ||
// || | - [O.2]    Freestanding C++ Firewall    : C++17+ check, <cstddef>/<cstdint>/<type_traits> & scoped namespace.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Constexpr Axioms       : ODR-safe inline constexpr walls (O.3.1) + static host probes (O.3.2). | || [O.0] ITEM_3    ||
// || | - [O.4]    Config, Fallback & Ontology  : __has_include seam (O.4.1), clamped rungs (O.4.2) & POD types (O.4.3).| || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : C++ axiom/fallback mental model + verified class=cpp_header posture.  | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical C++ header include guard matched at EOF in Block 5.      | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Portable #ifndef/#define guards prevent symlink double-inclusion while rooting clangd file hovers.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Leaves lock one canonical _HPP guard; sub-orchestrators split once-guarded core from re-entry body. | || [O.1] DOC_HOW   ||
/** @file @brief Track N ISO C++17..C++23 zero-exception axiom, config, and fallback header. */                      // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACKN_MODULE_TEMPLATE_HPP                                                                          // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACKN_MODULE_TEMPLATE_HPP                                                                        // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Freestanding C++17..C++23 Firewall & Scoped Namespace | Z=0 FIREWALL ]---------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Enforces ISO C++17+, admits freestanding standard headers, and opens the scoped module namespace.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Native C++ headers use namespaces/constexpr (never file-wide extern "C" or global using namespace). | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Pulls only <cstddef>, <cstdint>, <type_traits> under -fno-exceptions -fno-rtti; closed in Block 5.  | || [O.2] DOC_HOW   ||
#if !defined(__cplusplus) || (__cplusplus < 201703L)                                                                 // | || [O.2] CXX_CHK   ||
#error "opening_block.hpp requires ISO C++17, C++20, or C++23"                                                       // | || [O.2] CXX_ERR   ||
#endif                                                                                                               // | || [O.2] CXX_END   ||
#include <cstddef>                                                                                                   // | || [!] ZERO_LIBC   ||
#include <cstdint>                                                                                                   // | || [O.2] CSTDINT   ||
#include <type_traits>                                                                                               // | || [O.2] TRAITS    ||
/** @brief Canonical Track N zero-exception/zero-RTTI C++17..C++23 module namespace. */                              // | || [O.2] DOC_NS    ||
namespace omnicode::template_mod {                                                                                 // ==| || [C++] NS_OPEN   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Inline Constexpr Axioms & Host Probes | Z=0 AXIOMS ]------------------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks ODR-safe inline constexpr Rev 5 ABI pins, bit/trit ladder, corridor walls, and host probes.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Hard constants live ONLY in Block 2; inline constexpr yields first-class typed clangd AST hovers.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins immutable axioms + clamp walls; O.3.2 computes static host word bits and trit lanes.     | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ODR-Safe Inline Constexpr ABI Pins, Bit-Trit Ladder & Absolute Corridor Walls ]-------------------- | || [O.3.1] AXIOMS  ||
/** @brief Preprocessor mirror of unoverrideable lower floor wall for fallback clamps (8). */                        // | || [O.3.1] DOC_PMN ||
#define OMNI_CPP_TMPL_ABS_MIN_CAP 8U                                                                                 // | || [PIN] PMIN=8    ||
/** @brief Preprocessor mirror of unoverrideable zero-heap ceiling for fallback clamps (1024). */                    // | || [O.3.1] DOC_PMX ||
#define OMNI_CPP_TMPL_ABS_MAX_CAP 1024U                                                                              // | || [PIN] PMAX=1024 ||
/** @brief Immutable module interface ABI revision pin (Rev 5). */                                                   // | || [O.3.1] DOC_REV ||
inline constexpr std::uint32_t kInterfaceRev = 5U;                                                                 // ==| || [PIN] REV=5     ||
/** @brief Immutable survival word minimum bits (16-bit rung). */                                                    // | || [O.3.1] DOC_WMN ||
inline constexpr std::uint32_t kWordMinBits = 16U;                                                                   // | || [PIN] W_MIN=16  ||
/** @brief Immutable ceiling word width bits (64-bit rung). */                                                       // | || [O.3.1] DOC_WMX ||
inline constexpr std::uint32_t kWordMaxBits = 64U;                                                                   // | || [PIN] W_MAX=64  ||
/** @brief Immutable survival dual-rail trit minimum lanes (8-trit rung). */                                         // | || [O.3.1] DOC_TMN ||
inline constexpr std::uint32_t kTritMinLanes = 8U;                                                                   // | || [PIN] T_MIN=8   ||
/** @brief Immutable ceiling dual-rail trit lanes (32-trit rung). */                                                 // | || [O.3.1] DOC_TMX ||
inline constexpr std::uint32_t kTritMaxLanes = 32U;                                                                  // | || [PIN] T_MAX=32  ||
/** @brief Unoverrideable physical floor wall bounding fallback MIN_CAP overrides (8). */                            // | || [O.3.1] DOC_AMN ||
inline constexpr std::uint32_t kAbsMinCap = OMNI_CPP_TMPL_ABS_MIN_CAP;                                               // | || [PIN] ABS_MIN=8 ||
/** @brief Unoverrideable zero-heap stack ceiling wall bounding fallback MAX_CAP (1024). */                          // | || [O.3.1] DOC_AMX ||
inline constexpr std::uint32_t kAbsMaxCap = OMNI_CPP_TMPL_ABS_MAX_CAP;                                               // | || [PIN] ABS_MAX   ||
// || | ---[ O.3.2: Static Host Binary Word Width & Dual-Rail Trit Lane Probes ]--------------------------------------- | || [O.3.2] HOST    ||
/** @brief Static host binary word width computed directly from sizeof(void *) at compile time. */                   // | || [O.3.2] DOC_HBT ||
inline constexpr std::uint32_t kHostWordBits = static_cast<std::uint32_t>(sizeof(void *) * 8U);                      // | || [HOST] BITS     ||
/** @brief Static host dual-rail trit lane count (host word bits / 2). */                                            // | || [O.3.2] DOC_HTR ||
inline constexpr std::uint32_t kHostTritLanes = kHostWordBits / 2U;                                                  // | || [HOST] TRITS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config-Driven Seam, Quarantined Fallback Rungs & Typed POD Ontology | Z=0 FALLBACK ]-------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes generated C++ config first, clamps #ifndef fallbacks, lifts constexpr rungs & defines POD.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Hardcoded rungs act strictly as survival fallbacks clamped by immutable walls; static_assert=Blk 4. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes __has_include/-D; O.4.2 clamps + lifts constexpr; O.4.3 defines enum class & Config.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Build Override Latch) ]------------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("omni_template_config.gen.hpp")                                                                    // | || [O.4.1] PROBE_H ||
#include "omni_template_config.gen.hpp"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated C++ config header was loaded at compile time. */                            // | || [O.4.1] DOC_GN1 ||
#define OMNI_CPP_TMPL_HAS_GEN_CONFIG 1                                                                               // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_CPP_TMPL_HAS_GEN_CONFIG                                                                                 // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated C++ config header was present at compile time. */                        // | || [O.4.1] DOC_GN0 ||
#define OMNI_CPP_TMPL_HAS_GEN_CONFIG 0                                                                               // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if (OMNI_CPP_TMPL_HAS_GEN_CONFIG > 0) || defined(OMNI_CPP_TMPL_IDEAL_CAP)                                           // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated header or -D ideal cap supplied values. */                      // | || [O.4.1] DOC_IN1 ||
#define OMNI_CPP_TMPL_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON  ||
#elif defined(OMNI_CPP_TMPL_BUFFER_CAP) || defined(OMNI_CPP_TMPL_MAX_CAP)                                            // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D buffer or max cap override supplied build values. */                   // | || [O.4.1] DOC_IN2 ||
#define OMNI_CPP_TMPL_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 survival fallback rungs apply. */                            // | || [O.4.1] DOC_IN0 ||
#define OMNI_CPP_TMPL_CFG_INJECTED 0                                                                                 // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
/** @brief Typed compile-time provenance flag bridged from config intake seam (true = injected). */                  // | || [O.4.1] DOC_CIN ||
inline constexpr bool kCfgInjected = (OMNI_CPP_TMPL_CFG_INJECTED != 0);                                              // | || [O.4.1] CFG_INJ ||
// || | ---[ O.4.2: Quarantined Hardcoded Fallback Rungs, Preprocessor Clamp & Constexpr Bridge ]---------------------- | || [O.4.2] RUNGS   ||
#ifndef OMNI_CPP_TMPL_FALLBACK_MIN_CAP                                                                               // | || [O.4.2] IF_MIN  ||
/** @brief Quarantined survival floor capacity fallback (default 16; bounded by ABS_MIN_CAP). */                     // | || [O.4.2] DOC_MIN ||
#define OMNI_CPP_TMPL_FALLBACK_MIN_CAP 16U                                                                           // | || [PIN] MIN_CAP   ||
#endif /* OMNI_CPP_TMPL_FALLBACK_MIN_CAP */                                                                          // | || [O.4.2] END_MIN ||
#ifndef OMNI_CPP_TMPL_IDEAL_CAP                                                                                      // | || [O.4.2] IF_IDL  ||
/** @brief Quarantined ideal target capacity fallback (default 64; overridable by config/build). */                  // | || [O.4.2] DOC_IDL ||
#define OMNI_CPP_TMPL_IDEAL_CAP 64U                                                                                  // | || [DFLT] IDEAL=64 ||
#endif /* OMNI_CPP_TMPL_IDEAL_CAP */                                                                                 // | || [O.4.2] END_IDL ||
#ifndef OMNI_CPP_TMPL_MAX_CAP                                                                                        // | || [O.4.2] IF_MAX  ||
/** @brief Quarantined upper capacity ceiling fallback (default 256; clamped by ABS_MAX_CAP). */                     // | || [O.4.2] DOC_MAX ||
#define OMNI_CPP_TMPL_MAX_CAP 256U                                                                                   // | || [PIN] MAX_CAP   ||
#endif /* OMNI_CPP_TMPL_MAX_CAP */                                                                                   // | || [O.4.2] END_MAX ||
#ifndef OMNI_CPP_TMPL_BUFFER_CAP                                                                                     // | || [O.4.2] IF_BUF  ||
/** @brief Quarantined stack buffer capacity fallback bound to IDEAL_CAP unless overridden. */                       // | || [O.4.2] DOC_BUF ||
#define OMNI_CPP_TMPL_BUFFER_CAP OMNI_CPP_TMPL_IDEAL_CAP                                                             // | || [DFLT] BUF_CAP  ||
#endif /* OMNI_CPP_TMPL_BUFFER_CAP */                                                                                // | || [O.4.2] END_BUF ||
#ifndef OMNI_CPP_TMPL_ELASTIC_TIER                                                                                   // | || [O.4.2] IF_TIER ||
/** @brief Elastic scaling tier latch (1 = nominal IDEAL tier, 0 = degraded MIN survival tier). */                   // | || [O.4.2] DOC_TR  ||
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
/** @brief Typed inline constexpr mirror of survival minimum capacity fallback rung. */                              // | || [O.4.2] DOC_KMN ||
inline constexpr std::uint32_t kFallbackMinCap = OMNI_CPP_TMPL_FALLBACK_MIN_CAP;                                     // | || [O.4.2] K_MIN   ||
/** @brief Typed inline constexpr mirror of ideal target capacity fallback rung. */                                  // | || [O.4.2] DOC_KID ||
inline constexpr std::uint32_t kIdealCap = OMNI_CPP_TMPL_IDEAL_CAP;                                                  // | || [O.4.2] K_IDEAL ||
/** @brief Typed inline constexpr mirror of upper capacity ceiling fallback rung. */                                 // | || [O.4.2] DOC_KMX ||
inline constexpr std::uint32_t kMaxCap = OMNI_CPP_TMPL_MAX_CAP;                                                      // | || [O.4.2] K_MAX   ||
/** @brief Typed inline constexpr mirror of active stack buffer capacity fallback rung. */                           // | || [O.4.2] DOC_KBF ||
inline constexpr std::uint32_t kBufferCap = OMNI_CPP_TMPL_BUFFER_CAP;                                                // | || [O.4.2] K_BUF   ||
/** @brief Typed inline constexpr mirror of elastic scaling tier latch (1 = IDEAL, 0 = MIN). */                      // | || [O.4.2] DOC_KTR ||
inline constexpr std::uint32_t kElasticTier = OMNI_CPP_TMPL_ELASTIC_TIER;                                            // | || [O.4.2] K_TIER  ||
// || | ---[ O.4.3: Strongly-Typed Enum Class Ontology & Standard-Layout 8B POD Config ]------------------------------- | || [O.4.3] ONTOLOGY||
/** @brief Provenance tag distinguishing survival fallback (0:AWAIT) from config or live data. */                    // | || [O.4.3] DOC_SRC ||
enum class Source : std::uint8_t {                                                                                   // | || [O.4.3] SRC_ENM ||
  kFallback = 0U, /**< Block 2 survival fallback rung (0:AWAIT baseline). */                                         // | || [O.4.3] SRC_FLB ||
  kConfig = 1U,   /**< Compile-time config injected via generated header or -D flag. */                              // | || [O.4.3] SRC_CFG ||
  kData = 2U      /**< Live external .tablet/.toml data verified at runtime (+1). */                                 // | || [O.4.3] SRC_DAT ||
};                                                                                                                   // | || [O.4.3] SRC_END ||
/** @brief Strongly-typed quad-state T4 outcome status across validation gates (+1/0/-1/-2). */                      // | || [O.4.3] DOC_ST  ||
enum class Status : std::int8_t {                                                                                    // | || [O.4.3] ST_ENUM ||
  kProceed = 1,   /**< Nominal +1:PROCEED: explicit state and bounds verified cleanly. */                            // | || [+1] PROCEED    ||
  kAwait = 0,     /**< Balanced 0:AWAIT: survival fallback or degraded MIN mode active. */                           // | || [0] AWAIT       ||
  kRollback = -1, /**< Reject -1:ROLLBACK: stale revision or corridor breach detected. */                            // | || [-1] ROLLBACK   ||
  kHalt = -2      /**< Fail-closed NULL:HALT (-2): hard tripwire safety gate fired. */                               // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4.3] ST_END  ||
/** @brief Standard-layout 8B POD config matching C/Rust #[repr(C)] TemplateCfg (4B align). */                       // | || [O.4.3] DOC_CFG ||
struct alignas(4) Config {                                                                                           // | || [O.4.3] CFG_STR ||
  std::uint32_t version_tag; /**< Interface rev matching kInterfaceRev (bytes 0..3). */                              // | || [POD] VERSION   ||
  std::uint32_t flags;       /**< Requested or normalized capacity in corridor (bytes 4..7). */                      // | || [POD] FLAGS     ||
};                                                                                                                 // ==| || [POD] END_CF    ||
/** @brief Survival fallback constexpr POD config built from immutable rev and buffer cap. */                        // | || [O.4.3] DOC_INI ||
inline constexpr Config kDefaultConfig{kInterfaceRev, kBufferCap};                                                 // ==| || [O.4.3] DFLT_CF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps permanent rules as typed compile-time constants and safe backup numbers in a     : || [O.5] HUMAN     ||
// ||   :   scoped namespace so external configs steer behavior while bare-metal startup stays safe without them.       : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for native C++17..C++23 headers under     : || [O.5] ENGINE    ||
// ||   :   -fno-exceptions -fno-rtti with ODR-safe inline constexpr pins, enum class T4 types & 8B alignas(4) POD.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=cpp_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true         : || [O.6] POSTURE   ||
// ||   : @intake_posture+ extern_c=false | asm_safe=false | width_ceiling=143 | record_bytes=144 | no_leak=true        : || [O.6] POSTURE+  ||
// ||   : Static Hemisphere X settled (class=cpp_<header/sub_orchestrator>); yielding across OPENING --> BODY.          : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
