// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 0 Hardware Word & Dual-Rail Trit Widths                 | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 0 16b..64b <=> 8t..32t Ladder & Pointer Envelope ]============================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/width.h                    | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.prelude.width.h                                                          | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 3A (Width Ladder & Pointer Envelope)                      | ||                 ||
// || | @archetype     bedrock_header | elastic_width_ladder                                                            | ||                 ||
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
// || | @role          ASM-Safe Byte/Word/Trit Constants, Host Bit Width Detection & Pointer Corridor Gates             | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 0 Leaf 3A Width Ladder)                                 | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | C99..C23 + C++11..23 + GAS/NASM ASM Constants                                        | ||                 ||
// || | @scale         O(1) compile-time ladder pins & inline bounds probes over 16b..64b host targets                  | ||                 ||
// || | @format        c_header_leaf | asm_safe_pins | pointer_corridor                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-trit <=> 16-bit..64-bit (2:1 dual-rail)                            | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | MIN=16b/8t | IDEAL=64b/32t | MAX=64b/32t (ptr 2B..16B CHERI)                         | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: bedrock/prelude/triad.h | out: trit_lift.h, prelude.h, chassis.h                             | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Every word/trit/pointer constant emits pure OMNI_U_CONST tokens under __ASSEMBLER__.          | ||                 ||
// || |                3. Hosts 16-bit, 32-bit, 64-bit & 128-bit CHERI pointer widths cleanly in [2B..16B].             | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 4:16                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "Moreover he said unto me, Son of man, behold, I will break the staff of bread in Jerusalem: and they shall : ||                 ||
// ||   :    eat bread by weight, and with care; and they shall drink water by measure, and with astonishment:"         : ||                 ||
// ||   : @scripture_web Genesis 28:12                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "He dreamed. Behold, a stairway set upon the earth, and the top of it reached to heaven. Behold, the angels : ||                 ||
// ||   :    of God ascending and descending on it."                                                                    : ||                 ||
// ||   :   Coordinates: [C84.133[00++0]] (Ezekiel 4:16) | [C3.56[-+--+]] (Genesis 28:12)                               : ||                 ||
// ||   : @principle     Word bits and ternary trit lanes weigh cleanly in exact 2:1 measure across hardware ladders    : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a34cf07a16f5722d43c2f2cb:d8f85c2dfeab1297ba1f607ee87122765a54cc07c9bb790d      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Measures computer word sizes from tiny 16-bit controllers up to 64-bit machines      : || [M.8] HUMAN     ||
// ||   :     and keeps pointer bounds verified cleanly.                                                                : ||                 ||
// ||   :   For Systems Programmers & Architects: Owns ASM-safe width pins, OMNI_HOST_WORD_BITS, OMNI_BITS_TO_TRITS,    : || [M.8] ENGINE    ||
// ||   :     OMNI_TRITS_TO_BITS, omni_prelude_bounds_probe, word_roundtrip_ok & triad_gate cleanly on Floor 0 Leaf 3A. : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Width Ladder Staging            | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Chambers O.1..O.8: Guard | Firewall | Pins | Envelope | Host Width | O.6[OMIT] | Model | Gate                       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_WIDTH_H                                                                      // | ||                 ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_WIDTH_H                                                                      // | || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Leaf 2 Dependency & Extern C Baton | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude/triad.h"                                                                                   // | || [O.2] TRIAD     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                         // | || [C++] EXTERN_C  ||
#endif                                                                                                               // | ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Byte & Word/Trit Width Ladder Pins | Z=0 SILICON PINS ]---------------------------------------+ || [REQ] O.3 PINS  ||
/** @brief Fixed bit count per addressable Track 0 byte (8). */                                                      // | ||                 ||
#define OMNI_PRELUDE_BYTE_BITS OMNI_U_CONST(8)                                                                       // | || [PIN] BYTE=8b   ||
/** @brief Survival-floor register bit width supporting 16-bit MCU/real-mode boot (16). */                           // | ||                 ||
#define OMNI_WORD_MIN_BITS OMNI_U_CONST(16)                                                                          // | || [PIN] W_MIN=16b ||
/** @brief Balanced workstation register bit width (64). */                                                          // | ||                 ||
#define OMNI_WORD_IDEAL_BITS OMNI_U_CONST(64)                                                                        // | || [PIN] W_IDL=64b ||
/** @brief Maximum native scalar CPU word bit width on host targets (64). */                                         // | ||                 ||
#define OMNI_WORD_MAX_BITS OMNI_U_CONST(64)                                                                          // | || [PIN] W_MAX=64b ||
/** @brief Dual-rail live T4 trit lane count at 16-bit MIN floor (8 trits). */                                       // | ||                 ||
#define OMNI_TRIT_MIN_LANES OMNI_U_CONST(8)                                                                          // | || [PIN] T_MIN=8t  ||
/** @brief Dual-rail live T4 trit lane count at 64-bit IDEAL sweet spot (32 trits). */                               // | ||                 ||
#define OMNI_TRIT_IDEAL_LANES OMNI_U_CONST(32)                                                                       // | || [PIN] T_IDL=32t ||
/** @brief Dual-rail live T4 trit lane count at 64-bit MAX ceiling (32 trits). */                                    // | ||                 ||
#define OMNI_TRIT_MAX_LANES OMNI_U_CONST(32)                                                                         // | || [PIN] T_MAX=32t ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Pointer Envelope & Fallback Defaults | Z=0 ENVELOPE ]------------------------------------------+ || [O.4] ENVELOPE  ||
/** @brief Minimum addressable pointer width in bytes (2 B = 16-bit survival floor). */                              // | ||                 ||
#define OMNI_PRELUDE_PTR_MIN_BYTES OMNI_U_CONST(2)                                                                   // | || [PIN] PTR>=2B   ||
/** @brief Hardcode-quarantined ideal pointer byte width (8 B = 64-bit workstation). */                              // | ||                 ||
#ifndef OMNI_PRELUDE_PTR_IDEAL_BYTES                                                                                 // | ||                 ||
#define OMNI_PRELUDE_PTR_IDEAL_BYTES OMNI_U_CONST(8)                                                                 // | || [DFLT] PTR=8B   ||
#endif /* OMNI_PRELUDE_PTR_IDEAL_BYTES */                                                                            // | ||                 ||
/** @brief Maximum pointer byte width ceiling including 128-bit CHERI capabilities (16 B). */                        // | ||                 ||
#define OMNI_PRELUDE_PTR_MAX_BYTES OMNI_U_CONST(16)                                                                  // | || [PIN] PTR<=16B  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Active Host Word Width Latch | Z=0 HOST/DIALECTS ]-----------------------------------------------------+ || [O.5] HOST_BITS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.5] NO_ASM    ||
#if defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 2)                                                         // | ||                 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(16)                                                                         // | || [O.5] HOST=16b  ||
#elif defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ == 4)                                                       // | ||                 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(32)                                                                         // | || [O.5] HOST=32b  ||
#elif defined(__SIZEOF_POINTER__) && (__SIZEOF_POINTER__ >= 8)                                                       // | ||                 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(64)                                                                         // | || [O.5] HOST=64b  ||
#elif defined(UINTPTR_MAX) && (UINTPTR_MAX <= 0xFFFFU)                                                               // | ||                 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(16)                                                                         // | || [O.5] HOST=16b  ||
#elif defined(UINTPTR_MAX) && (UINTPTR_MAX <= 0xFFFFFFFFUL)                                                          // | ||                 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(32)                                                                         // | || [O.5] HOST=32b  ||
#else                                                                                                                // | ||                 ||
#define OMNI_HOST_WORD_BITS OMNI_U_CONST(64)                                                                         // | || [O.5] HOST=64b  ||
#endif                                                                                                               // | ||                 ||
/** @brief Native live dual-rail T4 trit count matching active host CPU word width. */                               // | ||                 ||
#define OMNI_HOST_TRIT_LANES (OMNI_HOST_WORD_BITS / OMNI_U_CONST(2))                                                 // | || [O.5] TRIT_LANE ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: [OMITTED] Domain Ontology & POD Structs | Z=0 DEFERRED TO FLOOR 1 ]------------------------------------+ || [O.6] OMITTED   ||
// ||   : Domain POD structs intentionally omitted; deferred to Floor 1 chassis/probe.h & sentinels/table.h.            : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Sets one clear ruler translating between binary machine bits and dual-rail trits.      : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure Floor 0 width pins and 2:1 conversion macros ready for trit_lift.h : || [O.7] ENGINE    ||
// ||   :   and Floor 1 chassis without injecting POD definitions or libc headers.                                      : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|omit=O.6                                           : || [O.8] POSTURE2  ||
// ||   : ASM-safe width pins & host word bit width latched; yielding cleanly to Block 3 Width Bridge Macros.           : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Dual-Rail Width Conversions               | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Bits <=> Trits Ladder Conversions | [Z:-1] Mental Model & @body_contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1) | Z=0 NAVIGATION MAP ]-------------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] {Circle}   Dual-Rail Width Conversions : OMNI_BITS_TO_TRITS & OMNI_TRITS_TO_BITS 2:1 conversion bridge. | || [B.0] ITEM_1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: {Circle} Bits <=> Dual-Rail Trits Conversion Macros | Z=0 WIDTH PROTOCOL ]-----------------------------+ || [B.1] WIDTH_MAC ||
// || +--[ OMNI_BITS_TO_TRITS & OMNI_TRITS_TO_BITS ]----------------------------------------------------------------====+ || >> WIDTH_CONV   ||
/// @brief Convert dual-rail binary bit width into balanced ternary trit lane count (bits / 2).                      // | || [B.1] DOC_B2T1  ||
/// @note Everyday: Measures how many three-state wires fit in a binary word (2 bits per trit).                      // | || [B.1] DOC_B2T2  ||
/// @note Systems: Divides by OMNI_U_CONST(2); callers must supply even widths (16, 32, or 64).                      // | || [B.1] DOC_B2T3  ||
/// @param[in] bits Unsigned bit width along the 16..64 bit ladder.                                                  // | || [B.1] DOC_B2T4  ||
/// @return Count of 2-bit dual-rail trit lanes represented by bits.                                                 // | || [B.1] DOC_B2T5  ||
#ifndef OMNI_BITS_TO_TRITS                                                                                           // | ||                 ||
#define OMNI_BITS_TO_TRITS(bits) ((bits) / OMNI_U_CONST(2))                                                          // | || [LADDER] B2T    ||
#endif /* OMNI_BITS_TO_TRITS */                                                                                      // | ||                 ||
/// @brief Convert dual-rail balanced ternary trit lane count back to binary bits (trits * 2).                       // | || [B.1] DOC_T2B1  ||
/// @note Everyday: Translates a trit lane count back into hardware bit count (8..32t -> 16..64b).                   // | || [B.1] DOC_T2B2  ||
/// @note Systems: Exact inverse of OMNI_BITS_TO_TRITS for clean dual-rail register sizing.                          // | || [B.1] DOC_T2B3  ||
/// @param[in] trits Number of 2-bit dual-rail trit lanes (e.g. 8, 16, or 32).                                       // | || [B.1] DOC_T2B4  ||
/// @return Binary bit span occupied by trits dual-rail lanes.                                                       // | || [B.1] DOC_T2B5  ||
#ifndef OMNI_TRITS_TO_BITS                                                                                           // | ||                 ||
#define OMNI_TRITS_TO_BITS(trits) ((trits) * OMNI_U_CONST(2))                                                        // | || [LADDER] T2B    ||
#endif /* OMNI_TRITS_TO_BITS */                                                                                      // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ Dual-Audience Mental Model & @body_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Converts back and forth cleanly between binary machine widths and balanced trits.      : || [BODY] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pure macro ladder math using triad.h + O.3 pins; zero libc or heap.     : || [BODY] ENGINE   ||
// ||   : @body_contract archetype=protocol_prelude|subsystems=1|zero_heap=true|omni_null=true|no_leak=true             : || [BODY] CONTRACT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Width DAR Cell & Edge     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Edge  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Width DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static Width & Ladder Pins : 3 OMNI_STATIC_ASSERT pins lock byte=8, ptr 2..16B & 16..64b.    | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Pure Non-Destructive Audit : bounds_probe, word_roundtrip_ok & width_self_audit.             | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire Gate  : OMNI_TRIPWIRE + omni_prelude_triad_gate (+1/0/-1/-2 T4 status). | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Boundary Edge Probe & Why  : Exercises min-1..max+1 edges & @audit_contract cleanly.         | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] Three Compile-Time Byte, Pointer & Word/Trit Ladder Pins | Z=0 CALIBERS ]---------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_PTR_1 ||
    (sizeof(void *) >= OMNI_PRELUDE_PTR_MIN_BYTES)                                                                   // | || [A.1] PIN_PTR_2 ||
        && (sizeof(void *) <= OMNI_PRELUDE_PTR_MAX_BYTES),                                                           // | || [A.1] PIN_PTR_3 ||
    prelude_width_ptr_pin,                                                                                           // | || [A.1] PIN_PTR_3 ||
    "Host pointers must sit cleanly inside the 2B..16B Track 0 corridor"                                             // | || [A.1] PIN_PTR_4 ||
);                                                                                                                 // ==| || [A.1] PIN_PTR_5 ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_BYT_1 ||
    OMNI_PRELUDE_BYTE_BITS == OMNI_U_CONST(8),                                                                       // | || [A.1] PIN_BYT_2 ||
    prelude_width_byte_pin,                                                                                          // | || [A.1] PIN_BYT_3 ||
    "Track 0 byte width pinned to 8 bits in Floor 0 width leaf"                                                      // | || [A.1] PIN_BYT_4 ||
);                                                                                                                 // ==| || [A.1] PIN_BYT_5 ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_LAD_1 ||
    (OMNI_BITS_TO_TRITS(OMNI_WORD_MIN_BITS) == OMNI_TRIT_MIN_LANES)                                                  // | || [A.1] PIN_LAD_2 ||
        && (OMNI_TRITS_TO_BITS(OMNI_TRIT_MAX_LANES) == OMNI_WORD_MAX_BITS)                                           // | || [A.1] PIN_LAD_3 ||
        && (OMNI_WORD_MIN_BITS <= OMNI_WORD_IDEAL_BITS)                                                              // | || [A.1] PIN_LAD_4 ||
        && (OMNI_WORD_IDEAL_BITS <= OMNI_WORD_MAX_BITS),                                                             // | || [A.1] PIN_LAD_5 ||
    prelude_width_ladder_pin,                                                                                        // | || [A.1] PIN_LAD_6 ||
    "16..64 bit <=> 8..32 trit round-trip parity & MIN <= IDEAL <= MAX must hold"                                    // | || [A.1] PIN_LAD_7 ||
);                                                                                                                 // ==| || [A.1] PIN_LAD_8 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Pure Non-Destructive Bounds, Word & Width Self-Audit | Z=0 RUNTIME PROBE ]------------------+ || [A.2] AUDIT     ||
/// @brief Verify pointer bytes sit inside Track 0 [2B .. 16B] survival corridor.                                    // | || [A.2] DOC_BP1   ||
/// @note Everyday: Checks pointer width fits safely from 16-bit MCUs to CHERI.                                      // | || [A.2] DOC_BP2   ||
/// @note Systems: Branchless check in OMNI_PRELUDE_PTR_{MIN,MAX}_BYTES; zero heap or IO.                            // | || [A.2] DOC_BP3   ||
/// @param[in] ptr_bytes Pointer size in bytes to check (typically sizeof(void *): 2..16).                           // | || [A.2] DOC_BP4   ||
/// @return True when ptr_bytes sits inside [2 .. 16] inclusive, false otherwise.                                    // | || [A.2] DOC_BP5   ||
/// @retval true Input pointer byte count falls within the safe Track 0 pointer corridor.                            // | || [A.2] DOC_BP6   ||
/// @retval false Input width is 0, below 16-bit MIN floor (2B), or above 128-bit MAX ceiling (16B).                 // | || [A.2] DOC_BP7   ||
OMNI_NODISCARD static inline bool omni_prelude_bounds_probe(size_t ptr_bytes) OMNI_NOEXCEPT {                        // | || [A.2] BOUNDS    ||
  return (ptr_bytes >= (size_t)OMNI_PRELUDE_PTR_MIN_BYTES)                                                           // | || [A.2] MIN_CHK   ||
      && (ptr_bytes <= (size_t)OMNI_PRELUDE_PTR_MAX_BYTES);                                                          // | || [A.2] MAX_CHK   ||
}                                                                                                                    // | ||                 ||
/// @brief Verify bit width is in {16, 32, 64} and round-trips cleanly via dual-rail trits.                          // | || [A.2] DOC_WR1   ||
/// @note Everyday: Confirms word size maps evenly to two-bit ternary pairs and back.                                // | || [A.2] DOC_WR2   ||
/// @note Systems: Rejects non-ladder widths (e.g. 12, 24) and checks 2*(bits/2) == bits.                            // | || [A.2] DOC_WR3   ||
/// @param[in] bits Unsigned machine word bit width to verify against the 16..64 ladder.                             // | || [A.2] DOC_WR4   ||
/// @return True when bits is 16, 32, or 64 and survives dual-rail conversion intact, else false.                    // | || [A.2] DOC_WR5   ||
OMNI_NODISCARD static inline bool omni_prelude_word_roundtrip_ok(unsigned bits) OMNI_NOEXCEPT {                      // | || [A.2] ROUND_FN  ||
  const bool in_set = (bits == 16U) || (bits == 32U) || (bits == 64U);                                               // | || [A.2] RUNG_CHK  ||
  return in_set && (OMNI_TRITS_TO_BITS(OMNI_BITS_TO_TRITS(bits)) == bits);                                           // | || [A.2] RT_PARITY ||
}                                                                                                                    // | ||                 ||
/// @brief Run non-destructive Floor 0 width audit checking triad, 0B reject & host parity.                          // | || [A.2] DOC_SA1   ||
/// @note Everyday: Confirms Floor 0 width helpers match hardware before upper leaves run.                           // | || [A.2] DOC_SA2   ||
/// @note Systems: Stack-only check of bounds_probe(0), Rev 5, and host trit lanes parity.                           // | || [A.2] DOC_SA3   ||
/// @return True when every Floor 0 width invariant passes, false on any drift.                                      // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_prelude_width_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2] SELF      ||
  const void *p = OMNI_NULL;                                                                                         // | || [A.2] NULL_PTR  ||
  const size_t probe_bytes = sizeof(p);                                                                              // | || [A.2] PTR_SIZE  ||
  return omni_prelude_triad_self_audit()                                                                             // | || [A.2] CHK_PARENT||
      && !omni_prelude_bounds_probe((size_t)OMNI_U_CONST(0))                                                         // | || [A.2] CHK_ZERO  ||
      && (OMNI_U_CONST(5) == OMNI_PRELUDE_INTERFACE_REV)                                                             // | || [A.2] CHK_REV   ||
      && omni_prelude_word_roundtrip_ok((unsigned int)OMNI_HOST_WORD_BITS)                                           // | || [A.2] CHK_HOST  ||
      && (OMNI_BITS_TO_TRITS(OMNI_HOST_WORD_BITS) == OMNI_HOST_TRIT_LANES)                                           // | || [A.2] CHK_TRIT  ||
      && omni_prelude_bounds_probe(probe_bytes);                                                                   // ==| || [A.2] SELF_DONE ||
}                                                                                                                    // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Pointer Corridor Gate | AUDIT --> CLOSING ]---------------------------+ || [A.3] TRIAD     ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_PRELUDE_PTR_MIN_BYTES >= OMNI_U_CONST(2))                                                                  // | || [A.3] WIRE_2A   ||
        && (OMNI_PRELUDE_PTR_MIN_BYTES <= OMNI_PRELUDE_PTR_IDEAL_BYTES)                                              // | || [A.3] WIRE_2B   ||
        && (OMNI_PRELUDE_PTR_IDEAL_BYTES <= OMNI_PRELUDE_PTR_MAX_BYTES),                                             // | || [A.3] WIRE_2C   ||
    prelude_width_envelope_wire,                                                                                     // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 0 2B..16B pointer envelope MIN <= IDEAL <= MAX must hold"                                       // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Evaluate pointer width through the live Floor 0 Catch / Throw / Tripwire triad gate.                      // | || [A.3] DOC_TG1   ||
/// @note Everyday: Rates pointer width as ideal (+1), fallback (0), invalid (-1), or halt (-2).                     // | || [A.3] DOC_TG2   ||
/// @note Systems: Runs OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CATCH_OR in fail-closed order.                   // | || [A.3] DOC_TG3   ||
/// @param[in] ptr_bytes Pointer width in bytes to classify against host and [2B .. 16B].                            // | || [A.3] DOC_TG4   ||
/// @return Signed quad-state T4 integer verdict (+1, 0, -1, or -2).                                                 // | || [A.3] DOC_TG5   ||
OMNI_NODISCARD static inline int omni_prelude_triad_gate(size_t ptr_bytes) OMNI_NOEXCEPT {                           // | || [A.3] TRIAD_FN  ||
  OMNI_TRIPWIRE_GATE(omni_prelude_width_self_audit(), -2);                                                           // | || [A.3] GATE_WIRE ||
  OMNI_THROW_IF(!omni_prelude_bounds_probe(ptr_bytes), -1);                                                          // | || [A.3] THROW_IF  ||
  return OMNI_CATCH_OR(ptr_bytes == sizeof(void *), 1, 0);                                                           // | || [A.3] CATCH_OR  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Polyglot Boundary Edge Probe, Dual WHY & @audit_contract | Z=0 EMERGENCE ]--------------------+ || [A.4] EMERGE    ||
/// @brief Verify 16..64b round-trip, [2B..16B] edge bounds & triad_gate +1/0/-1 paths.                              // | || [A.4] DOC_EG1   ||
/// @note Everyday: Stress-tests edge bounds (min-1 to max+1) to confirm safe handling.                              // | || [A.4] DOC_EG2   ||
/// @note Systems: Exercises roundtrip parity and all non-halt triad verdicts cleanly.                               // | || [A.4] DOC_EG3   ||
/// @return True when every width boundary and triad edge probe passes cleanly.                                      // | || [A.4] DOC_EG4   ||
OMNI_NODISCARD static inline bool omni_prelude_width_edge_probe(void) OMNI_NOEXCEPT {                                // | || [A.4] EDGE      ||
  const size_t min_w = (size_t)OMNI_PRELUDE_PTR_MIN_BYTES;                                                           // | || [A.4] MIN_W     ||
  const size_t max_w = (size_t)OMNI_PRELUDE_PTR_MAX_BYTES;                                                           // | || [A.4] MAX_W     ||
  const size_t alt_w = (sizeof(void *) == min_w) ? (min_w * (size_t)2U) : min_w;                                     // | || [A.4] ALT_W     ||
  const bool rt16 = omni_prelude_word_roundtrip_ok(16U);                                                             // | || [A.4] RT16      ||
  const bool rt32 = omni_prelude_word_roundtrip_ok(32U);                                                             // | || [A.4] RT32      ||
  const bool rt64 = omni_prelude_word_roundtrip_ok(64U);                                                             // | || [A.4] RT64      ||
  const bool rt12_ok = !omni_prelude_word_roundtrip_ok(12U);                                                         // | || [A.4] RT12      ||
  const bool rt_ok = rt16 && rt32 && rt64 && rt12_ok;                                                                // | || [A.4] RT_OK     ||
  const bool low_bad = !omni_prelude_bounds_probe(min_w - (size_t)OMNI_U_CONST(1));                                  // | || [A.4] SUB_MIN   ||
  const bool high_bad = !omni_prelude_bounds_probe(max_w + (size_t)OMNI_U_CONST(1));                                 // | || [A.4] OVER_MAX  ||
  return rt_ok && omni_prelude_bounds_probe(min_w) && low_bad                                                        // | || [A.4] AT_MIN    ||
      && omni_prelude_bounds_probe(max_w) && high_bad                                                                // | || [A.4] AT_MAX    ||
      && (omni_prelude_triad_gate(sizeof(void *)) == 1)                                                              // | || [A.4] TRIAD_POS ||
      && (omni_prelude_triad_gate(alt_w) == 0)                                                                       // | || [A.4] TRIAD_0   ||
      && (omni_prelude_triad_gate(min_w - (size_t)OMNI_U_CONST(1)) == -1)                                            // | || [A.4] TRIAD_N1  ||
      && (omni_prelude_triad_gate(max_w + (size_t)OMNI_U_CONST(1)) == -1);                                         // ==| || [A.4] EDGE_DONE ||
}                                                                                                                    // | ||                 ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms 16..64-bit word conversion & pointer bounds pass before proceeding.           : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Width leaf pins 4 compile-time checks (3 asserts + 1 tripwire), live    : || [A.4] ENGINE    ||
// ||   :   triad_gate & min-1..max+1 edge probes before AUDIT --> CLOSING.                                             : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=4             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Width Epilogue       | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Identity & T4 | [C.2] Polyglot Close | [C.3] WHY & Contract | [C.4] WEB  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.N) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Header Seal & Quad-State T4 Switch : OMNI_PRELUDE_WIDTH_HEADER_ID & 4 T4 switch states.                 | || [C.0] ITEM_1    ||
// || | - [C.2] Polyglot Extern-C & ASM Guard Pop  : Closes B.1 !__ASSEMBLER__ & O.2 extern "C" cleanly at floor exit.  | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_4    ||
// || | - [EXEC] [OMITTED] Pure Atomic Leaf Header : Leaf exports no main() entrypoint.                                 | || [C.0] ITEM_OMIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.1] PORT      ||
/** @brief Canonical Track 0 Floor 0 Leaf 3A identity seal matching Block 1 @id. */                                  // | ||                 ||
#define OMNI_PRELUDE_WIDTH_HEADER_ID "omnicode.track0.bedrock.prelude.width.h"                                       // | || [C.1] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 16..64b <=> 8..32t parity & 2B..16B pointer corridor across C/C++/ASM )    | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Clean cross-width fallback while targeting 16/32/128-bit CHERI hosts )              | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Out-of-corridor width probe or broken 2:1 bit-to-trit ladder identity )             | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( Pointer width <2B / >16B or corrupt O.3 ASM width constants )                       | || [C.1] POS_4     ||
// || | - batons   : bedrock/prelude/trit_lift.h | bedrock/prelude.h | chassis/target.h                                 | || [C.1] CONSUMERS ||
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
// ||   : For Everyday Builders: Confirms hardware word sizes and pointer bounds seal cleanly for upper layers.         : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly before trit_lift.h.             : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.4] 3RD_KEY   ||
// ||   : @scripture_third_key Galatians 1:19 (open:WEB) [C119.168[+--+-]]                                              : || [C.4] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_WIDTH_H */
