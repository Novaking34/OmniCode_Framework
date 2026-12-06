// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | <AXIOMS, CONFIG & FALLBACK>     | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Fallback & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Multi-Form C/C++ Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_<header/sub_orchestrator/unit/probe> : Form-aware C99..C23 + C++17..C++23 axiom/fallback manifold. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard      : Hoverable @file docstring + once-guard (.c uses self-header #include). | || [O.0] ITEM_1    ||
// || | - [O.2]    Polyglot Tier-1 Firewall    : Freestanding stddef/stdint/stdbool, __ASSEMBLER__ & extern "C" baton.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms : Immutable Rev/width/corridor walls (O.3.1) + host & enum pins (O.3.2). | || [O.0] ITEM_3    ||
// || | - [O.4]    Config, Fallback & Ontology : __has_include seam (O.4.1), fallback clamp (O.4.2) & POD types (O.4.3).| || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate    : Axiom/fallback mental model + verified @intake_posture handshake.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical include once-guard matched at EOF in Block 5.            | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero-orphan Block 2 folding prevents macro loops while giving clangd/Doxygen a clean file doc root. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - .h leaves lock #ifndef/#define; .c units include their self-header first; sub-orch splits guards.   | || [O.1] DOC_HOW   ||
/** @file @brief Track N C99..C23 and C++17..C++23 axiom, config, and fallback intake manifold. */                   // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACKN_MODULE_TEMPLATE_H                                                                            // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACKN_MODULE_TEMPLATE_H                                                                          // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Zero-Libc Freestanding Firewall & Polyglot Extern-C Baton | Z=0 FIREWALL ]-----------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits Floor 0 prelude plus minimal freestanding C types while blocking hosted libc/heap bloat.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps C99..C23, C++17..C++23, and ASM compilation clean; guards bool on pre-C23 without hosted I/O. | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Guards __ASSEMBLER__ away from C types and opens extern "C" (pure .c units omit file-wide extern C).| || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#include <stddef.h>                                                                                                  // | || [!] ZERO_LIBC   ||
#include <stdint.h>                                                                                                  // | || [O.2] STDINT    ||
#if !defined(__cplusplus) && (!defined(__STDC_VERSION__) || (__STDC_VERSION__ < 202311L))                            // | || [O.2] C23_BOOL  ||
#include <stdbool.h>                                                                                                 // | || [O.2] STDBOOL   ||
#endif                                                                                                               // | || [O.2] END_BOOL  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [O.2] EXTERN_C  ||
#ifdef __cplusplus                                                                                                   // | || [C++] CPP_IF    ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Physical & ABI Axioms + Static Host Probes | Z=0 AXIOMS ]-------------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks immutable Rev 5 ABI pins, bit/trit ladder, absolute corridor walls, and static host probes.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Hard constants live ONLY in Block 2 so Body code stays statically dynamic and dynamically static.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe axioms (never overridden); O.3.2 mirrors host probes + hoverable enum constants.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable ABI, Bit-Trit Ladder & Absolute Corridor Walls ]-------------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable module interface ABI revision pin (Rev 5). */                                                   // | || [O.3.1] DOC_REV ||
#define OMNI_TEMPLATE_INTERFACE_REV OMNI_U_CONST(5)                                                                // ==| || [PIN] REV=5     ||
/** @brief Immutable survival word minimum bits (16-bit rung). */                                                    // | || [O.3.1] DOC_WMN ||
#define OMNI_TEMPLATE_WORD_MIN_BITS OMNI_U_CONST(16)                                                                 // | || [PIN] W_MIN=16  ||
/** @brief Immutable ceiling word width bits (64-bit rung). */                                                       // | || [O.3.1] DOC_WMX ||
#define OMNI_TEMPLATE_WORD_MAX_BITS OMNI_U_CONST(64)                                                                 // | || [PIN] W_MAX=64  ||
/** @brief Immutable survival dual-rail trit minimum lanes (8-trit rung). */                                         // | || [O.3.1] DOC_TMN ||
#define OMNI_TEMPLATE_TRIT_MIN_LANES OMNI_U_CONST(8)                                                                 // | || [PIN] T_MIN=8   ||
/** @brief Immutable ceiling dual-rail trit lanes (32-trit rung). */                                                 // | || [O.3.1] DOC_TMX ||
#define OMNI_TEMPLATE_TRIT_MAX_LANES OMNI_U_CONST(32)                                                                // | || [PIN] T_MAX=32  ||
/** @brief Unoverrideable physical floor wall bounding O.4 MIN_CAP overrides (8). */                                 // | || [O.3.1] DOC_AMN ||
#define OMNI_TEMPLATE_ABS_MIN_CAP OMNI_U_CONST(8)                                                                    // | || [PIN] ABS_MIN=8 ||
/** @brief Unoverrideable zero-heap stack ceiling wall bounding O.4 MAX_CAP overrides (1024). */                     // | || [O.3.1] DOC_AMX ||
#define OMNI_TEMPLATE_ABS_MAX_CAP OMNI_U_CONST(1024)                                                                 // | || [PIN] ABS_MAX   ||
// || | ---[ O.3.2: Static Host Width/Trit Probes & Hoverable Axiom Enum Mirrors ]------------------------------------- | || [O.3.2] HOST    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Static host binary word width resolved cleanly from Floor 0 prelude. */                                   // | || [O.3.2] DOC_HBT ||
#define OMNI_TEMPLATE_HOST_BITS OMNI_HOST_WORD_BITS                                                                  // | || [HOST] BITS     ||
/** @brief Static host dual-rail trit lane count (host word bits / 2). */                                            // | || [O.3.2] DOC_HTR ||
#define OMNI_TEMPLATE_HOST_TRITS OMNI_HOST_TRIT_LANES                                                                // | || [HOST] TRITS    ||
/** @brief Typed compile-time mirror of O.3.1 axioms for first-class IDE/clangd hover tooltips. */                   // | || [O.3.2] DOC_AXE ||
enum omnicode_template_axiom_pins {                                                                                  // | || [O.3.2] AX_ENUM ||
  OMNI_TMPL_AXIOM_REV = 5,       /**< Immutable Rev 5 ABI pin (OMNI_TEMPLATE_INTERFACE_REV). */                      // | || [O.3.2] AX_REV  ||
  OMNI_TMPL_AXIOM_ABS_MIN = 8,   /**< Absolute physical floor (OMNI_TEMPLATE_ABS_MIN_CAP). */                        // | || [O.3.2] AX_MIN  ||
  OMNI_TMPL_AXIOM_ABS_MAX = 1024 /**< Absolute stack ceiling (OMNI_TEMPLATE_ABS_MAX_CAP). */                         // | || [O.3.2] AX_MAX  ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config-Driven Seam, Quarantined Fallback Rungs & Data-Driven Ontology | Z=0 FALLBACK ]-----------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Loads build/generated config first, falls back to quarantined MIN/IDEAL/MAX, and defines POD types. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Hardcoded rungs act strictly as survival fallbacks clamped by O.3 so data/config drives Body logic. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes __has_include/-D; O.4.2 sets #ifndef fallbacks + clamp; O.4.3 defines provenance/POD.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Build Override Latch) ]------------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("omni_template_config.gen.h")                                                                      // | || [O.4.1] PROBE_H ||
#include "omni_template_config.gen.h"                                                                                // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated external config header was loaded at compile time. */                       // | || [O.4.1] DOC_GN1 ||
#define OMNI_TEMPLATE_HAS_GEN_CONFIG 1                                                                               // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TEMPLATE_HAS_GEN_CONFIG                                                                                 // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated external config header was present at compile time. */                   // | || [O.4.1] DOC_GN0 ||
#define OMNI_TEMPLATE_HAS_GEN_CONFIG 0                                                                               // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if (OMNI_TEMPLATE_HAS_GEN_CONFIG > 0) || defined(OMNI_TEMPLATE_IDEAL_CAP)                                           // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated config header or -D flag supplied values. */                    // | || [O.4.1] DOC_IN1 ||
#define OMNI_TEMPLATE_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON  ||
#elif defined(OMNI_TEMPLATE_BUFFER_CAP) || defined(OMNI_TEMPLATE_MAX_CAP)                                            // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D buffer or max cap override supplied build values. */                   // | || [O.4.1] DOC_IN2 ||
#define OMNI_TEMPLATE_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 survival fallback rungs apply. */                      // | || [O.4.1] DOC_IN0 ||
#define OMNI_TEMPLATE_CFG_INJECTED 0                                                                                 // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Hardcoded Fallback Rungs (MIN / IDEAL / MAX) & O.3 Axiom Clamp ]----------------------- | || [O.4.2] RUNGS   ||
#ifndef OMNI_TEMPLATE_FALLBACK_MIN_CAP                                                                               // | || [O.4.2] IF_MIN  ||
/** @brief Quarantined survival floor capacity fallback (default 16; bounded by O.3 ABS_MIN_CAP). */                 // | || [O.4.2] DOC_MIN ||
#define OMNI_TEMPLATE_FALLBACK_MIN_CAP OMNI_U_CONST(16)                                                              // | || [PIN] MIN_CAP   ||
#endif /* OMNI_TEMPLATE_FALLBACK_MIN_CAP */                                                                          // | || [O.4.2] END_MIN ||
#ifndef OMNI_TEMPLATE_IDEAL_CAP                                                                                      // | || [O.4.2] IF_IDL  ||
/** @brief Quarantined ideal target capacity fallback (default 64; overridable by config/build). */                  // | || [O.4.2] DOC_IDL ||
#define OMNI_TEMPLATE_IDEAL_CAP OMNI_U_CONST(64)                                                                     // | || [DFLT] IDEAL=64 ||
#endif /* OMNI_TEMPLATE_IDEAL_CAP */                                                                                 // | || [O.4.2] END_IDL ||
#ifndef OMNI_TEMPLATE_MAX_CAP                                                                                        // | || [O.4.2] IF_MAX  ||
/** @brief Quarantined upper capacity ceiling fallback (default 256; clamped by O.3 ABS_MAX_CAP). */                 // | || [O.4.2] DOC_MAX ||
#define OMNI_TEMPLATE_MAX_CAP OMNI_U_CONST(256)                                                                      // | || [PIN] MAX_CAP   ||
#endif /* OMNI_TEMPLATE_MAX_CAP */                                                                                   // | || [O.4.2] END_MAX ||
#ifndef OMNI_TEMPLATE_BUFFER_CAP                                                                                     // | || [O.4.2] IF_BUF  ||
/** @brief Quarantined stack buffer capacity fallback bound to IDEAL_CAP unless overridden. */                       // | || [O.4.2] DOC_BUF ||
#define OMNI_TEMPLATE_BUFFER_CAP OMNI_TEMPLATE_IDEAL_CAP                                                             // | || [DFLT] BUF_CAP  ||
#endif /* OMNI_TEMPLATE_BUFFER_CAP */                                                                                // | || [O.4.2] END_BUF ||
#ifndef OMNI_TEMPLATE_ELASTIC_TIER                                                                                   // | || [O.4.2] IF_TIER ||
/** @brief Elastic scaling tier latch (1 = nominal IDEAL tier, 0 = degraded MIN survival tier). */                   // | || [O.4.2] DOC_TR  ||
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
// || | ---[ O.4.3: Data-Driven Provenance, Quad-State T4 Enum & 8B POD Config Ontology ]------------------------------ | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Provenance tag distinguishing survival fallback (0:AWAIT) from config or live data. */                    // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_template_source {                                                                              // | || [O.4.3] SRC_ENM ||
  OMNI_TMPL_SRC_FALLBACK = 0, /**< Block 2 O.4.2 survival fallback rung (0:AWAIT baseline). */                       // | || [O.4.3] SRC_FLB ||
  OMNI_TMPL_SRC_CONFIG = 1,   /**< Compile-time config injected via O.4.1 header or -D flag. */                      // | || [O.4.3] SRC_CFG ||
  OMNI_TMPL_SRC_DATA = 2      /**< Live external .tablet/.toml data verified at runtime (+1). */                     // | || [O.4.3] SRC_DAT ||
} omnicode_template_source_t;                                                                                        // | || [O.4.3] SRC_END ||
/** @brief Quad-state T4 outcome status across validation and triad gates (+1/0/-1/-2). */                           // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_template_status {                                                                              // | || [O.4.3] ST_ENUM ||
  OMNI_TMPL_PROCEED = 1,   /**< Nominal +1:PROCEED: explicit state and bounds verified cleanly. */                   // | || [+1] PROCEED    ||
  OMNI_TMPL_AWAIT = 0,     /**< Balanced 0:AWAIT: survival fallback or degraded MIN mode active. */                  // | || [0] AWAIT       ||
  OMNI_TMPL_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale revision or corridor breach detected. */                   // | || [-1] ROLLBACK   ||
  OMNI_TMPL_HALT = -2      /**< Fail-closed NULL:HALT (-2): hard tripwire safety gate fired. */                      // | || [NULL] HALT     ||
} omnicode_template_status_t;                                                                                        // | || [O.4.3] ST_END  ||
/** @brief Stack-only 8B POD config matching Rust #[repr(C)] TemplateCfg (4B align, 0 padding). */                   // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_template_cfg {                                                                               // | || [O.4.3] CFG_STR ||
  uint32_t version_tag; /**< Interface rev matching OMNI_TEMPLATE_INTERFACE_REV (bytes 0..3). */                     // | || [POD] VERSION   ||
  uint32_t flags;       /**< Requested or normalized capacity in O.4 corridor (bytes 4..7). */                       // | || [POD] FLAGS     ||
} omnicode_template_cfg_t;                                                                                         // ==| || [POD] END_CF    ||
/** @brief Survival fallback POD initializer built strictly from O.3 rev and O.4 buffer cap. */                      // | || [O.4.3] DOC_INI ||
#define OMNI_TEMPLATE_DEFAULT_CFG { OMNI_TEMPLATE_INTERFACE_REV, OMNI_TEMPLATE_BUFFER_CAP }                          // | || [O.4.3] DFLT_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps permanent rules in O.3 and safe backup numbers in O.4 so external config/data    : || [O.5] HUMAN     ||
// ||   :   files steer the module normally while bare-metal startup still works cleanly if those files are absent.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X (Preamble -> Axioms -> Config/Fallback)   : || [O.5] ENGINE    ||
// ||   :   with zero magic literals left for Block 3, pure closed /** */ hovers, and C99..C23 + C++17..C++23 parity.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (class=c_<header/sub_orchestrator/unit/probe>); yielding across OPENING --> BODY. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+
