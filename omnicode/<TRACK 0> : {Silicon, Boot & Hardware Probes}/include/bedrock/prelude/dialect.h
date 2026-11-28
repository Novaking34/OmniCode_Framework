// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 0 Language Standards & Core Types                       | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 0 Polyglot Dialect Detection & Static Assertions ]============================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/dialect.h                  | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.prelude.dialect.h                                                        | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 0 (Dialect & Core Foundation)                             | ||                 ||
// || | @archetype     bedrock_header | freestanding_dialect_foundation                                                 | ||                 ||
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
// || | @role          ASM Literal Bridge, Tier-1 Headers, C/C++ Standard Tiers, OMNI_NULL & Static Asserts             | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Zero-Dep Atomic Leaf 0)                                       | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | C99..C23 + C++11..23 + GAS/NASM Freestanding                                         | ||                 ||
// || | @scale         O(1) zero-cost preprocessor foundation beneath Floor 0 attrs/triad/width/bytes                   | ||                 ||
// || | @format        c_header_leaf | polyglot_dialect_foundation | freestanding_tier1                                 | || [EXT] FORMAT    ||
// || | @width_ladder  C99/C11/C17/C23 & C++11..23 scalar core (uint8..uint64, OMNI_NULL, static_assert)                | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | MIN=C99/ASM | IDEAL=C23/C++23 | MAX=Freestanding ABI Strict                          | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: freestanding <stddef.h>,<stdint.h>,<stdbool.h> | out: attrs.h, prelude.h                     | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Zero local or libc hosted includes; exposes only pure numeric pins under __ASSEMBLER__.       | ||                 ||
// || |                3. Owns OMNI_U_CONST, C/CXX_STD_TIER, OMNI_NOEXCEPT, OMNI_NULL, OMNI_STATIC_ASSERT cleanly.      | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Haggai 2:18                                                                                    : || [KJV 0] ANCHOR  ||
// ||   :   "Consider now from this day and upward, from the four and twentieth day of the ninth month, even from the   : ||                 ||
// ||   :    day that the foundation of the LORD's temple was laid, consider it." [C94.31]                              : ||                 ||
// ||   : @scripture_web Ephesians 1:4                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "even as he chose us in him before the foundation of the world, that we would be holy and without blemish   : ||                 ||
// ||   :    before him in love;"                                                                                       : ||                 ||
// ||   :   Coordinates: [C94.31[-0-00]] (Haggai 2:18) | [C120.50[-0+0+]] (Ephesians 1:4)                               : ||                 ||
// ||   : @principle     Every C and C++ standard, assembly probe, and freestanding type rests on one unmoved foundation: ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f495a227ff2224cd982a377f:cb2fc18d294c3cb3933038bf06c820fe24c53d9d5a3db5eb      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Detects which C, C++, or assembly language is building right now and prepares safe   : || [M.8] HUMAN     ||
// ||   :     fixed-size integer types and null pointers without relying on operating-system libraries.                 : ||                 ||
// ||   :   For Systems Programmers & Architects: Establishes atomic Floor 0 Leaf 0 providing OMNI_U_CONST, Rev 5 pin,  : || [M.8] ENGINE    ||
// ||   :     OMNI_C_STD_TIER / OMNI_CXX_STD_TIER, OMNI_LANG_*, OMNI_NOEXCEPT, OMNI_NULL, and OMNI_STATIC_ASSERT.       : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Dialect Staging                 | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Chambers O.1..O.8: Guard | Firewall | Pins | Envelope | Dialects | O.6[OMIT] | Model | Gate                         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard & ASM/C Unsigned Literal Bridge | Z=0 THRESHOLD ]------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_DIALECT_H                                                                    // | ||                 ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_DIALECT_H                                                                    // | || [PIN] ONCE_GUARD||
/// @brief Emit integer literal safe in both ASM expressions and C/C++ unsigned constants.                           // | || [O.1] DOC_UC1   ||
/// @note Everyday: Keeps numeric constants clean across assembly and C/C++ build steps.                             // | || [O.1] DOC_UC2   ||
/// @note Systems: Expands to (v) under __ASSEMBLER__ and (v##U) in C/C++; pass raw tokens only.                     // | || [O.1] DOC_UC3   ||
/// @param[in] v Unadorned decimal or hex literal token without trailing U suffix.                                   // | || [O.1] DOC_UC4   ||
/// @return Parenthesized token (v) in ASM or unsigned literal (v##U) in C/C++.                                      // | || [O.1] DOC_UC5   ||
#ifndef OMNI_U_CONST                                                                                                 // | ||                 ||
#ifdef __ASSEMBLER__                                                                                                 // | ||                 ||
#define OMNI_U_CONST(v) (v)                                                                                          // | || [ASM] RAW_LIT   ||
#else                                                                                                                // | ||                 ||
#define OMNI_U_CONST(v) (v##U)                                                                                       // | || [C/C++] U_LIT   ||
#endif                                                                                                               // | ||                 ||
#endif /* OMNI_U_CONST */                                                                                            // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Zero-Libc Tier-1 Freestanding Firewall & Extern C Baton | Z=0 FIREWALL ]-------------------------------+ || [O.2] FIREWALL  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#include <stddef.h>                                                                                                  // | || [!] ZERO_LIBC   ||
#include <stdint.h>                                                                                                  // | || [!] STDINT      ||
#ifndef __cplusplus                                                                                                  // | || [!] C_ONLY_BOOL ||
#include <stdbool.h>                                                                                                 // | || [!] STDBOOL     ||
#endif                                                                                                               // | ||                 ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                         // | || [C++] EXTERN_C  ||
#endif                                                                                                               // | ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Rev 5 Interface Revision Pin | Z=0 SILICON PINS ]---------------------------------------------+ || [REQ] O.3 PINS  ||
/** @brief Track 0 Bedrock prelude interface revision pinned to Rev 5 (5). */                                        // | ||                 ||
#ifndef OMNI_PRELUDE_INTERFACE_REV                                                                                   // | ||                 ||
#define OMNI_PRELUDE_INTERFACE_REV OMNI_U_CONST(5)                                                                   // | || [PIN] REV=5     ||
#endif /* OMNI_PRELUDE_INTERFACE_REV */                                                                              // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Language Standard Tier Corridors (OMNI_C_STD_TIER / OMNI_CXX_STD_TIER) | Z=0 ENVELOPE ]----------------+ || [O.4] ENVELOPE  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4] NO_ASM    ||
#if defined(__cplusplus)                                                                                             // | || [O.4] IF_CXX    ||
#ifndef OMNI_C_STD_TIER                                                                                              // | ||                 ||
#define OMNI_C_STD_TIER 0                                                                                            // | || [O.4] C_TIER_0  ||
#endif /* OMNI_C_STD_TIER */                                                                                         // | ||                 ||
#ifndef OMNI_CXX_STD_TIER                                                                                            // | ||                 ||
#if (__cplusplus >= 202302L)                                                                                         // | || [O.4] CXX23_IF  ||
#define OMNI_CXX_STD_TIER 23                                                                                         // | || [O.4] CXX_23    ||
#elif (__cplusplus >= 202002L)                                                                                       // | || [O.4] CXX20_IF  ||
#define OMNI_CXX_STD_TIER 20                                                                                         // | || [O.4] CXX_20    ||
#elif (__cplusplus >= 201703L)                                                                                       // | || [O.4] CXX17_IF  ||
#define OMNI_CXX_STD_TIER 17                                                                                         // | || [O.4] CXX_17    ||
#elif (__cplusplus >= 201402L)                                                                                       // | || [O.4] CXX14_IF  ||
#define OMNI_CXX_STD_TIER 14                                                                                         // | || [O.4] CXX_14    ||
#else                                                                                                                // | || [O.4] CXX11_EL  ||
#define OMNI_CXX_STD_TIER 11                                                                                         // | || [O.4] CXX_11    ||
#endif                                                                                                               // | || [O.4] CXX_END   ||
#endif /* OMNI_CXX_STD_TIER */                                                                                       // | ||                 ||
#else                                                                                                                // | || [O.4] ELSE_C    ||
#ifndef OMNI_CXX_STD_TIER                                                                                            // | ||                 ||
#define OMNI_CXX_STD_TIER 0                                                                                          // | || [O.4] CXX_0     ||
#endif /* OMNI_CXX_STD_TIER */                                                                                       // | ||                 ||
#ifndef OMNI_C_STD_TIER                                                                                              // | ||                 ||
#if defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L)                                                       // | || [O.4] C23_IF    ||
#define OMNI_C_STD_TIER 23                                                                                           // | || [O.4] C_23      ||
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201710L)                                                     // | || [O.4] C17_IF    ||
#define OMNI_C_STD_TIER 17                                                                                           // | || [O.4] C_17      ||
#elif defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201112L)                                                     // | || [O.4] C11_IF    ||
#define OMNI_C_STD_TIER 11                                                                                           // | || [O.4] C_11      ||
#else                                                                                                                // | || [O.4] C99_EL    ||
#define OMNI_C_STD_TIER 9                                                                                            // | || [O.4] C_99      ||
#endif                                                                                                               // | || [O.4] C_END     ||
#endif /* OMNI_C_STD_TIER */                                                                                         // | ||                 ||
#endif                                                                                                               // | || [O.4] STD_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Static Dialect & Compiler Family Latch Flags | Z=0 HOST/DIALECTS ]-------------------------------------+ || [O.5] DIALECTS  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.5] NO_ASM    ||
#if defined(__cplusplus)                                                                                             // | ||                 ||
#define OMNI_LANG_CPP 1                                                                                              // | || [O.5] CPP=1     ||
#else                                                                                                                // | ||                 ||
#define OMNI_LANG_CPP 0                                                                                              // | || [O.5] CPP=0     ||
#endif                                                                                                               // | ||                 ||
#if defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 202311L)                                                       // | ||                 ||
#define OMNI_LANG_C23 1                                                                                              // | || [O.5] C23=1     ||
#else                                                                                                                // | ||                 ||
#define OMNI_LANG_C23 0                                                                                              // | || [O.5] C23=0     ||
#endif                                                                                                               // | ||                 ||
#if defined(__STDC_VERSION__) && (__STDC_VERSION__ >= 201112L)                                                       // | ||                 ||
#define OMNI_LANG_C11 1                                                                                              // | || [O.5] C11=1     ||
#else                                                                                                                // | ||                 ||
#define OMNI_LANG_C11 0                                                                                              // | || [O.5] C11=0     ||
#endif                                                                                                               // | ||                 ||
#if defined(__GNUC__) || defined(__clang__)                                                                          // | ||                 ||
#define OMNI_COMPILER_GNU_LIKE 1                                                                                     // | || [O.5] GNU=1     ||
#else                                                                                                                // | ||                 ||
#define OMNI_COMPILER_GNU_LIKE 0                                                                                     // | || [O.5] GNU=0     ||
#endif                                                                                                               // | ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: [OMITTED] Domain Ontology & POD Structs | Z=0 DEFERRED TO FLOOR 1 ]------------------------------------+ || [O.6] OMITTED   ||
// ||   : Floor 0 dialect leaf stays strictly macro/inline-audit only; no POD structs or domain enums permitted here.   : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Picks the right language rules once at the bottom so higher layers never duplicate.    : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Lifts OMNI_C_STD_TIER & OMNI_CXX_STD_TIER down from Floor 1 chassis.h   : || [O.7] ENGINE    ||
// ||   :   into Floor 0 Leaf 0 alongside OMNI_U_CONST, Tier-1 headers, OMNI_NOEXCEPT, OMNI_NULL, & OMNI_STATIC_ASSERT. : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|omit=O.6                                           : || [O.8] POSTURE2  ||
// ||   : Language standard tiers and freestanding type headers ready; yielding cleanly to Block 3 Dialect Protocols.   : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Core Dialect Protocols                    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] OMNI_NOEXCEPT & OMNI_NULL | [B.2] OMNI_STATIC_ASSERT | [Z:-1] Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Qualifier & Typed-Null Surface : OMNI_NOEXCEPT and OMNI_NULL over O.4/O.5 dialect latches.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Compile-Time Trap Ladder       : OMNI_STATIC_ASSERT lowering across C++ / C23 / C11 / C99.   | || [B.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Compiler No-Throw & Typed-Null Bridge | Z=0 PROTOCOL SURFACE ]--------------------------------+ || [B.1] QUAL_NULL ||
// || +--[ OMNI_NOEXCEPT ]------------------------------------------------------------------------------------------====+ || >> OMNI_NOEXCEPT||
/// @brief Expands to non-throwing exception specifier in C++ and empty in C.                                        // | || [B.1] DOC_NE1   ||
/// @note Everyday: Promises C++ callers this helper never throws hidden exceptions downstream.                      // | || [B.1] DOC_NE2   ||
/// @note Systems: Expands to `noexcept` when OMNI_LANG_CPP != 0 and nothing in C99..C23.                            // | || [B.1] DOC_NE3   ||
/// @return Qualifier token `noexcept` in C++ or empty token stream in C.                                            // | || [B.1] DOC_NE4   ||
#ifndef OMNI_NOEXCEPT                                                                                                // | ||                 ||
#if OMNI_LANG_CPP                                                                                                    // | ||                 ||
#define OMNI_NOEXCEPT noexcept                                                                                     // ==| || [C++] noexcept  ||
#else                                                                                                                // | ||                 ||
#define OMNI_NOEXCEPT                                                                                                // | || [C] EMPTY       ||
#endif                                                                                                               // | ||                 ||
#endif /* OMNI_NOEXCEPT */                                                                                           // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] DIVIDE    ||
// || +--[ OMNI_NULL ]----------------------------------------------------------------------------------------------====+ || >> OMNI_NULL    ||
/// @brief Emits a type-safe null pointer literal across C99..C23 and C++11..23.                                     // | || [B.1] DOC_NL1   ||
/// @note Everyday: Prevents accidental zero-vs-pointer mixups when marking empty pointers.                          // | || [B.1] DOC_NL2   ||
/// @note Systems: Expands to `nullptr` in C++11+/C23 and `((void *)0)` in C99..17 (never raw NULL).                 // | || [B.1] DOC_NL3   ||
/// @return Null pointer constant safe for comparison and pointer assignment.                                        // | || [B.1] DOC_NL4   ||
#ifndef OMNI_NULL                                                                                                    // | ||                 ||
#if OMNI_LANG_CPP || OMNI_LANG_C23                                                                                   // | ||                 ||
#define OMNI_NULL nullptr                                                                                          // ==| || [C23/C++] NULL  ||
#else                                                                                                                // | ||                 ||
#define OMNI_NULL ((void *)0)                                                                                        // | || [C99..17] NULL  ||
#endif                                                                                                               // | ||                 ||
#endif /* OMNI_NULL */                                                                                               // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Compile-Time Trap Ladder (C++11..23 / C23 / C11..17 / C99) | Z=0 TRAP PROTOCOL ]------------+ || [B.2] TRAP_LADD ||
// || +--[ OMNI_STATIC_ASSERT ]-------------------------------------------------------------------------------------====+ || >> STATIC_ASSERT||
/// @brief Enforce a compile-time invariant cleanly across C++11..23, C23, C11..17, and C99.                         // | || [B.2] DOC_SA1   ||
/// @note Everyday: Locks critical hardware sizes before any instruction runs on silicon.                            // | || [B.2] DOC_SA2   ||
/// @note Systems: Lowers to static_assert (C++11+/C23), _Static_assert (C11..17), or C99 typedef.                   // | || [B.2] DOC_SA3   ||
/// @param[in] cond Constant integral expression that must evaluate non-zero at compile time.                        // | || [B.2] DOC_SA4   ||
/// @param[in] uid Unique identifier suffix disambiguating the C99 typedef array assertion symbol.                   // | || [B.2] DOC_SA5   ||
/// @param[in] msg Literal diagnostic string displayed on C11+/C++ compilers when cond fails.                        // | || [B.2] DOC_SA6   ||
/// @return Emits zero runtime instructions or RAM; triggers compilation failure if cond is zero.                    // | || [B.2] DOC_SA7   ||
#ifndef OMNI_STATIC_ASSERT                                                                                           // | ||                 ||
#if OMNI_LANG_CPP || OMNI_LANG_C23                                                                                   // | ||                 ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) static_assert((cond), msg)                                              // ==| || [C23/C++] SA    ||
#elif OMNI_LANG_C11                                                                                                  // | ||                 ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) _Static_assert((cond), msg)                                               // | || [C11..17] SA    ||
#else                                                                                                                // | ||                 ||
#define OMNI_STATIC_ASSERT(cond, uid, msg) typedef char omni_sa_##uid[(cond) ? 1 : -1]                               // | || [C99] TYPEDEF   ||
#endif                                                                                                               // | ||                 ||
#endif /* OMNI_STATIC_ASSERT */                                                                                      // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ Dual-Audience Mental Model & @body_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Supplies pure dialect tiers, null pointers, and compile-time size checks once.         : || [BODY] HUMAN    ||
// ||   : For Systems Programmers & Architects: Atomic Floor 0 Leaf 0 exporting OMNI_NOEXCEPT, OMNI_NULL, and           : || [BODY] ENGINE   ||
// ||   :   OMNI_STATIC_ASSERT with zero upstream dependencies; open !__ASSEMBLER__ guard closes in Block 5.            : ||                 ||
// ||   : @body_contract archetype=protocol_prelude|subsystems=2|zero_heap=true|omni_null=true|no_leak=true             : || [BODY] CONTRACT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Dialect Static Pins       | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Triad Note | [A.4] Emergence & Why     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Dialect DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]----------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static Scalar & Tier Pins  : 6 OMNI_STATIC_ASSERT pins verify stdint sizes, Rev 5 & tiers.   | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Pure Non-Destructive Audit : omni_prelude_dialect_self_audit verifies OMNI_NULL & std tiers. | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Deferred To Leaf 2 triad.h : Pre-triad leaf enforces static_assert + pure boolean checks.    | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Leaf Contract & Dual WHY   : Documents dialect invariants & @audit_contract cleanly.         | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] Six Compile-Time Dialect, Scalar & Rev 5 Pins | Z=0 CALIBERS ]--------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(sizeof(uint8_t) == 1U, prelude_dialect_u8_size, "uint8_t must be 1 byte");                        // | || [A.1] PIN_U8    ||
OMNI_STATIC_ASSERT(sizeof(uint16_t) == 2U, prelude_dialect_u16_size, "uint16_t must be 2 bytes");                    // | || [A.1] PIN_U16   ||
OMNI_STATIC_ASSERT(sizeof(uint32_t) == 4U, prelude_dialect_u32_size, "uint32_t must be 4 bytes");                    // | || [A.1] PIN_U32   ||
OMNI_STATIC_ASSERT(sizeof(uint64_t) == 8U, prelude_dialect_u64_size, "uint64_t must be 8 bytes");                    // | || [A.1] PIN_U64   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_REV_1 ||
    (OMNI_U_CONST(1) == 1U) && (OMNI_PRELUDE_INTERFACE_REV == OMNI_U_CONST(5)),                                      // | || [A.1] PIN_REV_2 ||
    prelude_dialect_rev_pin,                                                                                         // | || [A.1] PIN_REV_3 ||
    "OMNI_U_CONST and Rev 5 pin must hold in Floor 0 dialect leaf"                                                   // | || [A.1] PIN_REV_4 ||
);                                                                                                                 // ==| || [A.1] PIN_REV_5 ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_STD_1 ||
    ((OMNI_C_STD_TIER >= 9) && (OMNI_CXX_STD_TIER == 0))                                                             // | || [A.1] PIN_STD_2 ||
        || ((OMNI_CXX_STD_TIER >= 11) && (OMNI_C_STD_TIER == 0)),                                                    // | || [A.1] PIN_STD_3 ||
    prelude_dialect_std_tier_pin,                                                                                    // | || [A.1] PIN_STD_4 ||
    "Exactly one active C or C++ standard tier must be selected cleanly"                                             // | || [A.1] PIN_STD_5 ||
);                                                                                                                 // ==| || [A.1] PIN_STD_6 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Pure Non-Destructive Dialect Self-Audit | Z=0 RUNTIME PROBE ]-------------------------------+ || [A.2] AUDIT     ||
/// @brief Verify OMNI_NULL comparison, Rev 5 pin, and exclusive C/C++ standard tier selection.                      // | || [A.2] DOC_SA1   ||
/// @note Everyday: Confirms dialect detection and typed-null checks pass cleanly first.                             // | || [A.2] DOC_SA2   ||
/// @note Systems: Stack-only audit safe across C99..C23 and C++11..23 prior to attrs.h & triad.h.                   // | || [A.2] DOC_SA3   ||
/// @return True when dialect pins, Rev 5, and OMNI_NULL check pass cleanly.                                         // | || [A.2] DOC_SA4   ||
/// @retval true Typed null pointer, Rev 5 pin, and active language tier verified.                                   // | || [A.2] DOC_SA5   ||
/// @retval false Standard tier or typed null check failed consistency.                                              // | || [A.2] DOC_SA6   ||
static inline bool omni_prelude_dialect_self_audit(void) OMNI_NOEXCEPT {                                             // | || [A.2] SELF      ||
  const void *p = OMNI_NULL;                                                                                         // | || [A.2] NULL_PTR  ||
  const bool cpp_ok = (OMNI_LANG_CPP != 0) && (OMNI_CXX_STD_TIER >= 11) && (OMNI_C_STD_TIER == 0);                   // | || [A.2] CPP_PATH  ||
  const bool c_ok = (OMNI_LANG_CPP == 0) && (OMNI_C_STD_TIER >= 9) && (OMNI_CXX_STD_TIER == 0);                      // | || [A.2] C_PATH    ||
  return (p == OMNI_NULL) && (OMNI_PRELUDE_INTERFACE_REV == OMNI_U_CONST(5)) && (cpp_ok || c_ok);                    // | || [A.2] SELF_DONE ||
}                                                                                                                    // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Signal Triad Deferral Notice | Z=0 PRE-TRIAD LEAF ]--------------------------------------------+ || [A.3] TRIAD     ||
// ||   : Floor 0 Leaf 0 sits below triad.h; runtime Catch/Throw/Tripwire macros activate cleanly starting at triad.h.  : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms C/C++ mode and basic integer byte sizes match hardware before continuing.     : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pre-triad leaf locks 6 static_assert pins plus non-destructive          : || [A.4] ENGINE    ||
// ||   :   omni_prelude_dialect_self_audit() across C99..C23 and C++11..23 prior to attrs.h and triad.h.               : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=6             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=false|t4_tripwires=false|bounds_checked=true|dar_cell=true      : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Dialect Epilogue     | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Identity & T4 | [C.2] Polyglot Close | [C.3] WHY & Contract | [C.4] WEB  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.N) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Header Seal & Quad-State T4 Switch : OMNI_PRELUDE_DIALECT_HEADER_ID & 4 T4 switch states.               | || [C.0] ITEM_1    ||
// || | - [C.2] Polyglot Extern-C & ASM Guard Pop  : Closes B.1 !__ASSEMBLER__ & O.2 extern "C" cleanly at floor exit.  | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_4    ||
// || | - [EXEC] [OMITTED] Pure Atomic Leaf Header : Leaf exports no main() entrypoint.                                 | || [C.0] ITEM_OMIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.1] PORT      ||
/** @brief Canonical Track 0 Floor 0 Leaf 0 identity seal matching Block 1 @id. */                                   // | ||                 ||
#define OMNI_PRELUDE_DIALECT_HEADER_ID "omnicode.track0.bedrock.prelude.dialect.h"                                   // | || [C.1] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified C99..C23, C++11..23, & ASM literals + stdint pins clean )                  | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Ready for attrs.h & Floor 0 prelude sub-orchestrator staging )                      | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Failing scalar size pin, ambiguous C/C++ tier, or dishonest contract )              | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( __ASSEMBLER__ C token leak or broken OMNI_U_CONST / Rev 5 pin )                     | || [C.1] POS_4     ||
// || | - batons   : bedrock/prelude/attrs.h | bedrock/prelude.h | chassis.h                                            | || [C.1] CONSUMERS ||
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
// ||   : For Everyday Builders: Confirms language detection, null safety, and type sizes are locked at Floor 0 Leaf 0. : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly before attrs.h.                 : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.4] 3RD_KEY   ||
// ||   : @scripture_third_key Ezekiel 22:17 (open:WEB) [C86.100[0-+-0]]                                                : || [C.4] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_DIALECT_H */
