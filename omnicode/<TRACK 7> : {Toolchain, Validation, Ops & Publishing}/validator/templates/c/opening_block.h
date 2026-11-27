// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | <HEADER INTAKE & TYPES>         | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 Host | O.6 Domain | O.7 Model | O.8 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard & Border-Welded Anchor | Z=0 THRESHOLD ]---------------------------------------------+ || [O.1] GUARD     ||
// ||   + - [ DOC: Once-Inclusion Guard ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Prevents compiler loops if multiple headers pull this file in at once.                              : ||                 ||
// ||   : Systems : Canonical macro guard wrapping the entire file; matched #endif closes cleanly in Block 5.           : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
#ifndef OMNICODE_TRACKN_MODULE_TEMPLATE_H                                                                            // | ||                 ||
#define OMNICODE_TRACKN_MODULE_TEMPLATE_H                                                                          // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Zero-Libc Freestanding Firewall & Extern C Baton | Z=0 FIREWALL ]--------------------------------------+ || [O.2] FIREWALL  ||
// ||   + - [ DOC: Tier-1 Freestanding Includes & Extern C Entrance ] - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Admits only the minimal standard C types while blocking hosted file/heap/stdio bloat.               : ||                 ||
// ||   : Systems : Guards __ASSEMBLER__ away from C syntax and opens extern "C" linkage (closed cleanly in Block 5).   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#include <stddef.h>                                                                                                  // | || [!] ZERO_LIBC   ||
#include <stdint.h>                                                                                                  // | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] EXTERN_C  ||
#ifdef __cplusplus                                                                                                   // | ||                 ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Immutable ABI & Width Ladder Pins | Z=0 PINS ]------------------------------------------------+ || [REQ] O.3 PINS  ||
// ||   + - [ DOC: Immutable Revision & Bidirectional Width Bounds ] - - - - - - - - - - - - - - - - - - - - - - - - - -+ ||                 ||
// ||   : Everyday: Locks unchangeable version tags and 16b..64b <=> 8t..32t word boundaries across platforms.          : ||                 ||
// ||   : Systems : Unconditional ASM-safe ABI constants; never omitted and never overridden at build time.             : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** @brief Immutable module interface ABI revision pin (Rev 5). */                                                   // | ||                 ||
#define OMNI_TEMPLATE_INTERFACE_REV OMNI_U_CONST(5)                                                                // ==| || [PIN] REV=5     ||
/** @brief Immutable survival word minimum bits (16-bit rung). */                                                    // | ||                 ||
#define OMNI_TEMPLATE_WORD_MIN_BITS OMNI_U_CONST(16)                                                                 // | || [PIN] W_MIN=16  ||
/** @brief Immutable ceiling word width bits (64-bit rung). */                                                       // | ||                 ||
#define OMNI_TEMPLATE_WORD_MAX_BITS OMNI_U_CONST(64)                                                                 // | || [PIN] W_MAX=64  ||
/** @brief Immutable survival dual-rail trit minimum lanes (8-trit rung). */                                         // | ||                 ||
#define OMNI_TEMPLATE_TRIT_MIN_LANES OMNI_U_CONST(8)                                                                 // | || [PIN] T_MIN=8   ||
/** @brief Immutable ceiling dual-rail trit lanes (32-trit rung). */                                                 // | ||                 ||
#define OMNI_TEMPLATE_TRIT_MAX_LANES OMNI_U_CONST(32)                                                                // | || [PIN] T_MAX=32  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Fallback Envelope (NULL / MIN / IDEAL / MAX) | Z=0 ENVELOPE ]----------------------------------+ || [O.4] ENVELOPE  ||
// ||   + - [ DOC: Quarantined Data-Driven Fallback Rungs ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||   : Everyday: Sets the safe minimum, normal ideal, and maximum ceiling sizes if external data files are absent.   : ||                 ||
// ||   : Systems : Separates MIN survival floor from #ifndef overridable IDEAL and clamped MAX data-driven ceiling.    : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
/** @brief Bare-minimum safe floor constant enforced when degrading under pressure. */                               // | ||                 ||
#define OMNI_TEMPLATE_FALLBACK_MIN_CAP OMNI_U_CONST(16)                                                              // | || [PIN] MIN_CAP   ||
/** @brief Overridable ideal target capacity fallback (default 64). */                                               // | ||                 ||
#ifndef OMNI_TEMPLATE_IDEAL_CAP                                                                                      // | ||                 ||
#define OMNI_TEMPLATE_IDEAL_CAP OMNI_U_CONST(64)                                                                     // | || [DFLT] IDEAL=64 ||
#endif /* OMNI_TEMPLATE_IDEAL_CAP */                                                                                 // | ||                 ||
/** @brief Hard ceiling capacity constant for O.4 bounds corridor. */                                                // | ||                 ||
#define OMNI_TEMPLATE_MAX_CAP OMNI_U_CONST(256)                                                                      // | || [PIN] MAX_CAP   ||
/** @brief Hardcode-quarantined stack capacity fallback (overridable by build/data layer). */                        // | ||                 ||
#ifndef OMNI_TEMPLATE_BUFFER_CAP                                                                                     // | ||                 ||
#define OMNI_TEMPLATE_BUFFER_CAP OMNI_TEMPLATE_IDEAL_CAP                                                             // | || [DFLT] BUF_CAP  ||
#endif /* OMNI_TEMPLATE_BUFFER_CAP */                                                                                // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Static Host Width, Trit Lanes & Elastic Tier Latches | Z=0 HOST ]--------------------------------------+ || [O.5] HOST      ||
#ifndef OMNI_TEMPLATE_ELASTIC_TIER                                                                                   // | ||                 ||
#define OMNI_TEMPLATE_ELASTIC_TIER 1                                                                                 // | || [DFLT] TIER=1   ||
#endif /* OMNI_TEMPLATE_ELASTIC_TIER */                                                                              // | ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.5] NO_ASM    ||
/** @brief Static host binary word width resolved cleanly from Floor 0 prelude. */                                   // | ||                 ||
#define OMNI_TEMPLATE_HOST_BITS OMNI_HOST_WORD_BITS                                                                  // | || [HOST] BITS     ||
/** @brief Static host dual-rail trit lane count (bits / 2). */                                                      // | ||                 ||
#define OMNI_TEMPLATE_HOST_TRITS OMNI_HOST_TRIT_LANES                                                                // | || [HOST] TRITS    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: Domain Ontology, Quad-State T4 Enum & POD Structs | Z=0 ONTOLOGY ]-------------------------------------+ || [O.6] ONTOLOGY  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.6] NO_ASM    ||
// || +--[ omnicode_template_status_t ]-----------------------------------------------------------------------------====+ || >> STATUS_ENUM  ||
/// @brief Quad-state T4 outcome status across template validation and triad gates (+1/0/-1/-2).                     // | || [O.6] DOC_ST1   ||
/// @note Everyday: Gives every check four clear traffic-light signals instead of raw numbers.                       // | || [O.6] DOC_ST2   ||
/// @note Systems: Explicit signed ABI constants matching Rust #[repr(i8)] TemplateStatus cleanly.                   // | || [O.6] DOC_ST3   ||
enum omnicode_template_status {                                                                                      // | ||                 ||
  OMNI_TMPL_PROCEED = 1,   /**< Nominal +1:PROCEED verdict: state and bounds verified cleanly. */                    // | || [+1] PROCEED    ||
  OMNI_TMPL_AWAIT = 0,     /**< Balanced 0:AWAIT verdict: fallback or degraded MIN mode active. */                   // | || [0] AWAIT       ||
  OMNI_TMPL_ROLLBACK = -1, /**< Reject -1:ROLLBACK verdict: bad revision or corridor breach. */                      // | || [-1] ROLLBACK   ||
  OMNI_TMPL_HALT = -2      /**< Fail-closed NULL:HALT verdict (-2): hard tripwire gate fired. */                     // | || [NULL] HALT     ||
};                                                                                                                   // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] DIVIDE    ||
// || +--[ omnicode_template_cfg_t ]--------------------------------------------------------------------------------====+ || >> CONFIG_POD   ||
/// @brief Stack-only 8-byte POD configuration record (zero padding holes across C/C++/Rust).                        // | || [O.6] DOC_CF1   ||
/// @note Everyday: Stores module version and requested capacity cleanly on the stack with no heap.                  // | || [O.6] DOC_CF2   ||
/// @note Systems: Matches Rust #[repr(C)] TemplateCfg (8B total, 4B align, offsets 0..7).                           // | || [O.6] DOC_CF3   ||
typedef struct omnicode_template_cfg {                                                                               // | ||                 ||
  uint32_t version_tag; /**< Interface revision tag matching OMNI_TEMPLATE_INTERFACE_REV (0..3). */                  // | || [POD] VERSION   ||
  uint32_t flags;       /**< Requested or normalized capacity flags within O.4 corridor (4..7). */                   // | || [POD] FLAGS     ||
} omnicode_template_cfg_t;                                                                                         // ==| || [POD] TYPEDEF   ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Completes Static Hemisphere X (identity + safe envelope) before Body Y code begins.    : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Separates immutable O.3 pins, overridable O.4 MIN/IDEAL/MAX floors,     : || [O.7] ENGINE    ||
// ||   :   and O.5 host/tier latches while pairing __ASSEMBLER__/extern-"C" guards cleanly with Block 5 Closing.       : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=none                         : || [O.8] POSTURE2  ||
// ||   : Static Hemisphere X settled (O.1..O.8 countable/ordered); yielding context across OPENING --> BODY.           : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+
