// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 0 Bit-to-Trit Directional Lift & 8=5+3 Codec            | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 0 Tryte5 Capacity, [d|b1 b0] Rails & 8=5+3 Lift Macros ]======================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/trit_lift.h                | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.prelude.trit_lift.h                                                      | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 4 (Working-Tier 5+3 & [d|b1 b0] Lift)                     | ||                 ||
// || | @archetype     bedrock_header | working_tier_trit_lift                                                          | ||                 ||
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
// || | @role          ASM-Safe Tryte5 (243+13=256), 2-Bit Dual-Rail Codes & 3-Bit [d|b1 b0] / 8=5+3 Codec Macros       | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Working Tier Leaf 4)                                          | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | C99..C23 + C++11..23 + GAS/NASM Working Tier Constants                               | ||                 ||
// || | @scale         O(1) bitwise pack/unpack & 2x4 directional state table verification                              | ||                 ||
// || | @format        c_header_leaf | working_tier_lift | tryte5_plus_3                                                | || [EXT] FORMAT    ||
// || | @width_ladder  8-bit byte = 5-trit data tryte (243) + 3-bit [d|b1 b0] directional lift (13 spare bytes)         | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | [000..011]=FWD (0,+1,-1,NULL) | [100..111]=REV (0,+1,-1,NULL)                        | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.6 SEAMS ||
// || | @seams         in: bedrock/prelude/width.h | out: prelude.h, sentinels, registers                               | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | ||                 ||
// || |                2. Tryte 243 + 13 spare control states == 256 byte states across ASM & C/C++.                    | ||                 ||
// || |                3. [Working Tier] double direction flip OMNI_T3_FLIP_DIR(OMNI_T3_FLIP_DIR(t3)) == (t3 & 7).      | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 1:21                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "When those went, these went; and when those stood, these stood; and when those were lifted up from the     : ||                 ||
// ||   :    earth, the wheels were lifted up over against them: for the spirit of the living creature was in the       : ||                 ||
// ||   :    wheels." [C84.73]                                                                                          : ||                 ||
// ||   : @scripture_web Numbers 7:8                                                                                    : || [WEB +1] LIGHT  ||
// ||   :   "and he gave four wagons and eight oxen to the sons of Merari, according to their service, under the        : ||                 ||
// ||   :    direction of Ithamar the son of Aaron the priest."                                                         : ||                 ||
// ||   :   Coordinates: [C84.73[-++-0]] (Ezekiel 1:21) | [C15.213[+0++-]] (Numbers 7:8)                                : ||                 ||
// ||   : @principle     Ternary rails carry both polarity and flow direction identically forward, reverse, or lifted   : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:eb47e7007e470e4b3034fbcb:fda2cb13ce10e08394a0fd9b6e0d8887ba5801a89541f710      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Packs 5 ternary symbols plus a 3-bit forward/reverse direction tag into one standard : || [M.8] HUMAN     ||
// ||   :     8-bit byte cleanly without wasting a bit.                                                                 : ||                 ||
// ||   :   For Systems Programmers & Architects: Houses Tryte5/spare pins (243+13=256), OMNI_RAIL_*, OMNI_DIR_*,       : || [M.8] ENGINE    ||
// ||   :     OMNI_T3_* constants, and OMNI_PACK_5_3 / OMNI_UNPACK_5_3_* cleanly in Floor 0 Working Tier Leaf 4.        : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Trit-Lift Staging               | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Chambers O.1..O.8: Guard | Firewall | Pins | Envelope | Dialects | O.6[OMIT] | Model | Gate                         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIT_LIFT_H                                                                  // | ||                 ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIT_LIFT_H                                                                  // | || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Leaf 3A Dependency & Extern C Baton | Z=0 FIREWALL ]-------------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude/width.h"                                                                                   // | || [O.2] WIDTH     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                         // | || [C++] EXTERN_C  ||
#endif                                                                                                               // | ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Tryte5 Capacity, Dual-Rail & [d|b1 b0] Pins | Z=0 SILICON PINS ]------------------------------+ || [REQ] O.3 PINS  ||
/** @brief Packed Tryte5 trit count inside an 8-bit byte (5 of 8 bits / 3^5=243 states). */                          // | ||                 ||
#define OMNI_TRYTE_TRITS OMNI_U_CONST(5)                                                                             // | || [PIN] TRYTE=5t  ||
/** @brief Remaining 3 bits of 8 = 5 + 3 byte-to-tryte split (directional/control tail bits). */                     // | ||                 ||
#define OMNI_TRYTE_TAIL_BITS OMNI_U_CONST(3)                                                                         // | || [PIN] TAIL=3b   ||
/** @brief Distinct balanced-ternary values encoded by a 5-trit tryte (3^5 = 243). */                                // | ||                 ||
#define OMNI_TRYTE_STATES OMNI_U_CONST(243)                                                                          // | || [PIN] 3^5=243   ||
/** @brief Spare control/sentinel byte codes outside 0..242 (256 - 243 = 13). */                                     // | ||                 ||
#define OMNI_TRYTE_SPARE_STATES OMNI_U_CONST(13)                                                                     // | || [PIN] SPARE=13  ||
/** @brief Total binary states representable in one 8-bit byte (2^8 = 256). */                                       // | ||                 ||
#define OMNI_BYTE_STATES OMNI_U_CONST(256)                                                                           // | || [PIN] 2^8=256   ||
/** @brief [Working Tier] 2-bit dual rail code for 0 / Flux / Thermal Sabbath (00). */                               // | ||                 ||
#define OMNI_RAIL_ZERO OMNI_U_CONST(0)                                                                               // | || [WT] RAIL=00    ||
/** @brief [Working Tier] 2-bit dual rail code for +1 / Tov / Proceed (01). */                                       // | ||                 ||
#define OMNI_RAIL_POS1 OMNI_U_CONST(1)                                                                               // | || [WT] RAIL=01    ||
/** @brief [Working Tier] 2-bit dual rail code for -1 / Shavar / Rollback (10). */                                   // | ||                 ||
#define OMNI_RAIL_NEG1 OMNI_U_CONST(2)                                                                               // | || [WT] RAIL=10    ||
/** @brief [Working Tier] 2-bit dual rail code for NULL / Halt / Contradiction (11). */                              // | ||                 ||
#define OMNI_RAIL_NULL OMNI_U_CONST(3)                                                                               // | || [WT] RAIL=11    ||
/** @brief [Working Tier] Bitmask selecting lower 2 rail bits in [d | b1 b0] packet. */                              // | ||                 ||
#define OMNI_RAIL_MASK OMNI_U_CONST(3)                                                                               // | || [WT] RAIL_MSK   ||
/** @brief [Working Tier] Direction bit 0 (--> forward flow) in [d | b1 b0]. */                                      // | ||                 ||
#define OMNI_DIR_FWD OMNI_U_CONST(0)                                                                                 // | || [WT] DIR_FWD    ||
/** @brief [Working Tier] Direction bit 1 (<-- reverse flow) in [d | b1 b0]. */                                      // | ||                 ||
#define OMNI_DIR_REV OMNI_U_CONST(1)                                                                                 // | || [WT] DIR_REV    ||
/** @brief [Working Tier] Bit position of direction flag d inside 3-bit [d | b1 b0]. */                              // | ||                 ||
#define OMNI_DIR_SHIFT OMNI_U_CONST(2)                                                                               // | || [WT] DIR_SHF    ||
/** @brief [Working Tier] 3-bit packet mask (0..7) for [d | b1 b0] directional lift. */                              // | ||                 ||
#define OMNI_T3_MASK OMNI_U_CONST(7)                                                                                 // | || [WT] T3_MSK     ||
/** @brief [Working Tier] 3-bit 0 (-->) = 000b; introductory foothold, held open. */                                 // | ||                 ||
#define OMNI_T3_ZERO_FWD OMNI_U_CONST(0)                                                                             // | || [WT] 000=0->    ||
/** @brief [Working Tier] 3-bit +1 (-->) = 001b; introductory foothold, held open. */                                // | ||                 ||
#define OMNI_T3_POS1_FWD OMNI_U_CONST(1)                                                                             // | || [WT] 001=+1->   ||
/** @brief [Working Tier] 3-bit -1 (-->) = 010b; introductory foothold, held open. */                                // | ||                 ||
#define OMNI_T3_NEG1_FWD OMNI_U_CONST(2)                                                                             // | || [WT] 010=-1->   ||
/** @brief [Working Tier] 3-bit NULL (-->) = 011b; introductory foothold, held open. */                              // | ||                 ||
#define OMNI_T3_NULL_FWD OMNI_U_CONST(3)                                                                             // | || [WT] 011=N->    ||
/** @brief [Working Tier] 3-bit 0 (<--) = 100b; introductory foothold, held open. */                                 // | ||                 ||
#define OMNI_T3_ZERO_REV OMNI_U_CONST(4)                                                                             // | || [WT] 100=0<-    ||
/** @brief [Working Tier] 3-bit +1 (<--) = 101b; introductory foothold, held open. */                                // | ||                 ||
#define OMNI_T3_POS1_REV OMNI_U_CONST(5)                                                                             // | || [WT] 101=+1<-   ||
/** @brief [Working Tier] 3-bit -1 (<--) = 110b; introductory foothold, held open. */                                // | ||                 ||
#define OMNI_T3_NEG1_REV OMNI_U_CONST(6)                                                                             // | || [WT] 110=-1<-   ||
/** @brief [Working Tier] 3-bit NULL (<--) = 111b; introductory foothold, held open. */                              // | ||                 ||
#define OMNI_T3_NULL_REV OMNI_U_CONST(7)                                                                             // | || [WT] 111=N<-    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Directional 5+3 Split Corridor | Z=0 ENVELOPE ]--------------------------------------------------------+ || [O.4] ENVELOPE  ||
// ||   : Governs 5-trit tryte data (0..242) vs 13 spare control states (243..255) across [000..111] 3-bit lift tags.   : || [O.4] CORRIDOR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Parent Width Ladder Dependency Latch | Z=0 HOST/DIALECTS ]---------------------------------------------+ || [O.5] DIALECTS  ||
// ||   : Consumes OMNI_PRELUDE_BYTE_BITS (8) & dual-rail pins resolved cleanly atop Floor 0 width.h.                   : || [O.5] LAT_LINK  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: [OMITTED] Domain Ontology & POD Structs | Z=0 DEFERRED TO FLOOR 1 ]------------------------------------+ || [O.6] OMITTED   ||
// ||   : Working-tier lift defines zero POD structs/enums; structural fault tables enter cleanly at Floor 2A.          : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Splits every byte cleanly into 5 data trits plus 3 directional control bits.           : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Keeps introductory Working-Tier 8=5+3 & [d|b1 b0] macros isolated on    : || [O.7] ENGINE    ||
// ||   :   Floor 0 Leaf 4 so dialect/attrs/triad remain compact for embedded or minimal C targets.                     : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|omit=O.6                                           : || [O.8] POSTURE2  ||
// ||   : ASM-safe 243/13/256 & [d|b1 b0] pins loaded; yielding cleanly to Block 3 Working-Tier Lift Codec Macros.      : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Bit-to-Trit Lift & 8=5+3 Codec            | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] [d|b1 b0] Directional Packet Ops | [B.2] 8=5+3 Pack & Unpack                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] <Triangle> 3-Bit [d|b1 b0] Ops        : OMNI_T3_MAKE, RAIL, DIR, FLIP_DIR, IS_FLUX, IS_NULL.            | || [B.0] ITEM_1    ||
// || | - [B.2] {Circle}   8=5+3 Pack & Unpack Codec  : OMNI_PACK_5_3, OMNI_UNPACK_5_3_LO5, OMNI_UNPACK_5_3_HI3.        | || [B.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: <Triangle> Bit-to-Trit Directional Lift Operations | Z=0 WORKING TIER ]--------------------------------+ || [B.1] T3_LIFT   ||
// || +--[ OMNI_T3_MAKE .. OMNI_T3_IS_NULL ]------------------------------------------------------------------------====+ || >> T3_OPS       ||
/// @brief Pack 1-bit flow direction d and 2-bit ternary rail code [b1 b0] into 3-bit [d | b1 b0].                   // | || [B.1] DOC_T3M1  ||
/// @note Everyday: Tags a three-state signal with forward or reverse flow in 3 bits.                                // | || [B.1] DOC_T3M2  ||
/// @note Systems: Shifts d left by OMNI_DIR_SHIFT (2) and ORs 2-bit rail cleanly.                                   // | || [B.1] DOC_T3M3  ||
/// @param[in] dir Direction bit (0 = OMNI_DIR_FWD, 1 = OMNI_DIR_REV).                                               // | || [B.1] DOC_T3M4  ||
/// @param[in] rail 2-bit dual rail code in 0..3 matching OMNI_RAIL_*.                                               // | || [B.1] DOC_T3M5  ||
/// @return Unsigned 3-bit [d | b1 b0] packet value in 0..7.                                                         // | || [B.1] DOC_T3M6  ||
#ifndef OMNI_T3_MAKE                                                                                                 // | ||                 ||
#define OMNI_T3_MAKE(dir, rail) ((((unsigned)(dir) & 1U) << 2U) | ((unsigned)(rail) & 3U))                           // | || [WT] T3_MAKE    ||
#endif /* OMNI_T3_MAKE */                                                                                            // | ||                 ||
/// @brief Extract the lower 2-bit ternary rail code [b1 b0] from a 3-bit [d | b1 b0] packet.                        // | || [B.1] DOC_T3R1  ||
/// @note Everyday: Reads the core ternary value regardless of flow direction.                                       // | || [B.1] DOC_T3R2  ||
/// @note Systems: Masks t3 with 3U (OMNI_RAIL_MASK); upper bits ignored cleanly.                                    // | || [B.1] DOC_T3R3  ||
/// @param[in] t3 3-bit [d | b1 b0] encoded value.                                                                   // | || [B.1] DOC_T3R4  ||
/// @return 2-bit rail value in 0..3 matching OMNI_RAIL_*.                                                           // | || [B.1] DOC_T3R5  ||
#ifndef OMNI_T3_RAIL                                                                                                 // | ||                 ||
#define OMNI_T3_RAIL(t3) ((unsigned)(t3) & 3U)                                                                       // | || [WT] T3_RAIL    ||
#endif /* OMNI_T3_RAIL */                                                                                            // | ||                 ||
/// @brief Extract the direction flag d (bit 2) from a 3-bit [d | b1 b0] packet.                                     // | || [B.1] DOC_T3D1  ||
/// @note Everyday: Checks whether the 3-bit ternary signal points forward (0) or reverse (1).                       // | || [B.1] DOC_T3D2  ||
/// @note Systems: Shifts right by OMNI_DIR_SHIFT (2) and masks with 1U.                                             // | || [B.1] DOC_T3D3  ||
/// @param[in] t3 3-bit [d | b1 b0] encoded value.                                                                   // | || [B.1] DOC_T3D4  ||
/// @return Direction bit 0 (OMNI_DIR_FWD) or 1 (OMNI_DIR_REV).                                                      // | || [B.1] DOC_T3D5  ||
#ifndef OMNI_T3_DIR                                                                                                  // | ||                 ||
#define OMNI_T3_DIR(t3) (((unsigned)(t3) >> 2U) & 1U)                                                                // | || [WT] T3_DIR     ||
#endif /* OMNI_T3_DIR */                                                                                             // | ||                 ||
/// @brief Reverse the direction flag bit d while preserving the 2-bit ternary rail untouched.                       // | || [B.1] DOC_T3F1  ||
/// @note Everyday: Turns a forward token into its reverse mirror without changing its core state.                   // | || [B.1] DOC_T3F2  ||
/// @note Systems: XORs bit 2 (`^ 4U`) and clamps to 3 bits (`& 7U`); applying twice is an identity.                 // | || [B.1] DOC_T3F3  ||
/// @param[in] t3 3-bit [d | b1 b0] encoded value.                                                                   // | || [B.1] DOC_T3F4  ||
/// @return Direction-flipped 3-bit [d^1 | b1 b0] value in 0..7.                                                     // | || [B.1] DOC_T3F5  ||
#ifndef OMNI_T3_FLIP_DIR                                                                                             // | ||                 ||
#define OMNI_T3_FLIP_DIR(t3) (((unsigned)(t3) ^ 4U) & 7U)                                                            // | || [WT] T3_FLIP    ||
#endif /* OMNI_T3_FLIP_DIR */                                                                                        // | ||                 ||
/// @brief Return non-zero if a 3-bit [d | b1 b0] packet carries Flux/Zero (000 or 100).                             // | || [B.1] DOC_T3Z1  ||
/// @note Everyday: Recognizes balanced rest/Flux state in either forward or reverse direction.                      // | || [B.1] DOC_T3Z2  ||
/// @note Systems: Compares extracted OMNI_T3_RAIL(t3) == OMNI_RAIL_ZERO (0).                                        // | || [B.1] DOC_T3Z3  ||
/// @param[in] t3 3-bit [d | b1 b0] encoded value.                                                                   // | || [B.1] DOC_T3Z4  ||
/// @return Non-zero (1) when rail is OMNI_RAIL_ZERO, 0 otherwise.                                                   // | || [B.1] DOC_T3Z5  ||
#ifndef OMNI_T3_IS_FLUX                                                                                              // | ||                 ||
#define OMNI_T3_IS_FLUX(t3) (OMNI_T3_RAIL(t3) == OMNI_RAIL_ZERO)                                                     // | || [WT] T3_FLUX    ||
#endif /* OMNI_T3_IS_FLUX */                                                                                         // | ||                 ||
/// @brief Return non-zero if a 3-bit [d | b1 b0] packet carries NULL contradiction (011 or 111).                    // | || [B.1] DOC_T3N1  ||
/// @note Everyday: Detects halt/contradiction in either flow direction without hiding faults.                       // | || [B.1] DOC_T3N2  ||
/// @note Systems: Compares extracted OMNI_T3_RAIL(t3) == OMNI_RAIL_NULL (3).                                        // | || [B.1] DOC_T3N3  ||
/// @param[in] t3 3-bit [d | b1 b0] encoded value.                                                                   // | || [B.1] DOC_T3N4  ||
/// @return Non-zero (1) when rail is OMNI_RAIL_NULL, 0 otherwise.                                                   // | || [B.1] DOC_T3N5  ||
#ifndef OMNI_T3_IS_NULL                                                                                              // | ||                 ||
#define OMNI_T3_IS_NULL(t3) (OMNI_T3_RAIL(t3) == OMNI_RAIL_NULL)                                                     // | || [WT] T3_NULL    ||
#endif /* OMNI_T3_IS_NULL */                                                                                         // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: {Circle} 8 = 5 + 3 Byte Pack / Unpack Codec | Z=0 WORKING TIER ]---------------------------------------+ || [B.2] PACK_5_3  ||
// || +--[ OMNI_PACK_5_3 / UNPACK_5_3_LO5 / UNPACK_5_3_HI3 ]--------------------------------------------------------====+ || >> PACK_5_3     ||
/// @brief Pack a 5-bit low payload and 3-bit high directional/control tag into one 8-bit byte.                      // | || [B.2] DOC_P53_1 ||
/// @note Everyday: Combines 5 data bits and 3 direction/control bits into one byte (`8 = 5 + 3`).                   // | || [B.2] DOC_P53_2 ||
/// @note Systems: Masks hi3 (& 7U) << 5 | lo5 (& 31U) to prevent out-of-range bit bleed.                            // | || [B.2] DOC_P53_3 ||
/// @param[in] lo5 Low 5-bit datum (0..31).                                                                          // | || [B.2] DOC_P53_4 ||
/// @param[in] hi3 High 3-bit [d | b1 b0] control/directional tag (0..7).                                            // | || [B.2] DOC_P53_5 ||
/// @return Packed 8-bit unsigned value (0..255).                                                                    // | || [B.2] DOC_P53_6 ||
#ifndef OMNI_PACK_5_3                                                                                                // | ||                 ||
#define OMNI_PACK_5_3(lo5, hi3) ((((unsigned)(hi3) & 7U) << 5U) | ((unsigned)(lo5) & 31U))                           // | || [WT] PACK_5_3   ||
#endif /* OMNI_PACK_5_3 */                                                                                           // | ||                 ||
/// @brief Unpack the lower 5-bit datum from an 8-bit `5 + 3` byte.                                                  // | || [B.2] DOC_UL5_1 ||
/// @note Everyday: Extracts the 5 data bits from the lower floor of a packed `5 + 3` byte.                          // | || [B.2] DOC_UL5_2 ||
/// @note Systems: Applies mask `31U` (`0x1FU`) over unsigned cast of b.                                             // | || [B.2] DOC_UL5_3 ||
/// @param[in] b Packed 8-bit byte produced by OMNI_PACK_5_3 or Tryte/byte stream.                                   // | || [B.2] DOC_UL5_4 ||
/// @return Unsigned 5-bit value in 0..31.                                                                           // | || [B.2] DOC_UL5_5 ||
#ifndef OMNI_UNPACK_5_3_LO5                                                                                          // | ||                 ||
#define OMNI_UNPACK_5_3_LO5(b) ((unsigned)(b) & 31U)                                                                 // | || [WT] UNPK_LO5   ||
#endif /* OMNI_UNPACK_5_3_LO5 */                                                                                     // | ||                 ||
/// @brief Unpack the upper 3-bit directional/control tag from an 8-bit `5 + 3` byte.                                // | || [B.2] DOC_UH3_1 ||
/// @note Everyday: Extracts the 3 direction/control bits from the top cap of a `5 + 3` byte.                        // | || [B.2] DOC_UH3_2 ||
/// @note Systems: Shifts right by 5 and masks `& 7U` to isolate [d | b1 b0] cleanly.                                // | || [B.2] DOC_UH3_3 ||
/// @param[in] b Packed 8-bit byte produced by OMNI_PACK_5_3 or Tryte/byte stream.                                   // | || [B.2] DOC_UH3_4 ||
/// @return Unsigned 3-bit value in 0..7 matching OMNI_T3_*.                                                         // | || [B.2] DOC_UH3_5 ||
#ifndef OMNI_UNPACK_5_3_HI3                                                                                          // | ||                 ||
#define OMNI_UNPACK_5_3_HI3(b) (((unsigned)(b) >> 5U) & 7U)                                                          // | || [WT] UNPK_HI3   ||
#endif /* OMNI_UNPACK_5_3_HI3 */                                                                                     // | ||                 ||
// || +-------------------------------------------------------------------------------------------------------------====+ ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ Dual-Audience Mental Model & @body_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Encodes directional ternary packets into standard bytes cleanly without losing flow.   : || [BODY] HUMAN    ||
// ||   : For Systems Programmers & Architects: Pure Working-Tier Leaf 4 above width.h exposing 5+3 & [d|b1 b0] macros  : || [BODY] ENGINE   ||
// ||   :   with zero libc; open !__ASSEMBLER__ guard closes in Block 5.                                                : ||                 ||
// ||   : @body_contract archetype=protocol_prelude|subsystems=2|zero_heap=true|omni_null=true|no_leak=true             : || [BODY] CONTRACT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Trit-Lift DAR & Sweep     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Why   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Trit-Lift DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]--------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static Tryte & T3 Pins     : 3 OMNI_STATIC_ASSERT pins check 5+3=8, 243+13=256 & [d|b1 b0].  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Pure Non-Destructive Audit : omni_prelude_trit_lift_self_audit sweeps all 8 [d|b1 b0] codes. | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire Gate  : OMNI_TRIPWIRE + omni_prelude_trit_lift_triad_gate (+1/0/-1/-2). | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Leaf Contract & Dual WHY   : Documents Working-Tier lift invariants & @audit_contract.       | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.1: [VERIFY] Three Compile-Time Tryte5, Spare & [d|b1 b0] Pins | Z=0 CALIBERS ]----------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_B53_1 ||
    (OMNI_TRYTE_TRITS + OMNI_TRYTE_TAIL_BITS) == OMNI_PRELUDE_BYTE_BITS,                                             // | || [A.1] PIN_B53_2 ||
    prelude_trit_byte_5_3_pin,                                                                                       // | || [A.1] PIN_B53_3 ||
    "8-bit byte must decompose exactly into 5 tryte trits plus 3 tail bits"                                          // | || [A.1] PIN_B53_4 ||
);                                                                                                                 // ==| || [A.1] PIN_B53_5 ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_243_1 ||
    (OMNI_TRYTE_STATES + OMNI_TRYTE_SPARE_STATES) == OMNI_BYTE_STATES,                                               // | || [A.1] PIN_243_2 ||
    prelude_trit_tryte_cap_pin,                                                                                      // | || [A.1] PIN_243_3 ||
    "5-trit tryte capacity 243 plus 13 spare control states must equal 256 byte states"                              // | || [A.1] PIN_243_4 ||
);                                                                                                                 // ==| || [A.1] PIN_243_5 ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_T3_1  ||
    (OMNI_T3_MAKE(OMNI_DIR_FWD, OMNI_RAIL_ZERO) == OMNI_T3_ZERO_FWD)                                                 // | || [A.1] PIN_T3_2  ||
        && (OMNI_T3_MAKE(OMNI_DIR_REV, OMNI_RAIL_ZERO) == OMNI_T3_ZERO_REV)                                          // | || [A.1] PIN_T3_3  ||
        && (OMNI_T3_MAKE(OMNI_DIR_FWD, OMNI_RAIL_NULL) == OMNI_T3_NULL_FWD)                                          // | || [A.1] PIN_T3_4  ||
        && (OMNI_T3_MAKE(OMNI_DIR_REV, OMNI_RAIL_NULL) == OMNI_T3_NULL_REV),                                         // | || [A.1] PIN_T3_5  ||
    prelude_trit_t3_dir_pin,                                                                                         // | || [A.1] PIN_T3_6  ||
    "Introductory [d|b1 b0] 000/100=0 and 011/111=NULL identities must hold"                                         // | || [A.1] PIN_T3_7  ||
);                                                                                                                 // ==| || [A.1] PIN_T3_8  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Pure Non-Destructive [d|b1 b0] & 5+3 Sweep Audit | Z=0 RUNTIME PROBE ]----------------------+ || [A.2] AUDIT     ||
/// @brief Verify width audit, 8=5+3 pack/unpack & double-flip across all 8 [d|b1 b0] codes.                         // | || [A.2] DOC_SA1   ||
/// @note Everyday: Stress-tests every direction/rail combination and 5+3 pack/unpack cleanly.                       // | || [A.2] DOC_SA2   ||
/// @note Systems: Exercises 2x4 trit sweep, Flux/NULL predicates & 5+3 bitfield isolation.                          // | || [A.2] DOC_SA3   ||
/// @return True when all 8 [d|b1 b0] codes and 5+3 codec checks pass cleanly.                                       // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_prelude_trit_lift_self_audit(void) OMNI_NOEXCEPT {                            // | || [A.2] SELF      ||
  const unsigned packed = OMNI_PACK_5_3(29U, OMNI_T3_NULL_REV);                                                      // | || [A.2] PK53      ||
  const bool flux_ok = OMNI_T3_IS_FLUX(OMNI_T3_ZERO_FWD) && OMNI_T3_IS_FLUX(OMNI_T3_ZERO_REV);                       // | || [A.2] FLUX_OK   ||
  const bool null_ok = OMNI_T3_IS_NULL(OMNI_T3_NULL_FWD) && OMNI_T3_IS_NULL(OMNI_T3_NULL_REV);                       // | || [A.2] NULL_OK   ||
  const bool pos_ok = !OMNI_T3_IS_NULL(OMNI_T3_POS1_REV);                                                            // | || [A.2] POS1_CHK  ||
  unsigned d_idx = 0U;                                                                                               // | || [A.2] T3_D      ||
  unsigned r_idx = 0U;                                                                                               // | || [A.2] T3_R      ||
  if (!omni_prelude_width_self_audit()) {                                                                            // | || [A.2] CHK_PAR   ||
    return false;                                                                                                    // | || [A.2] RET_PAR   ||
  }                                                                                                                  // | || [A.2] EPAR      ||
  if ((OMNI_UNPACK_5_3_LO5(packed) != 29U) || (OMNI_UNPACK_5_3_HI3(packed) != OMNI_T3_NULL_REV)) {                   // | || [A.2] UNPK_CHK  ||
    return false;                                                                                                    // | || [A.2] RET_PK1   ||
  }                                                                                                                  // | || [A.2] EPK1      ||
  if (!flux_ok || !null_ok || !pos_ok) {                                                                             // | || [A.2] CHK_ST    ||
    return false;                                                                                                    // | || [A.2] RET_PK2   ||
  }                                                                                                                  // | || [A.2] EPK2      ||
  for (d_idx = 0U; d_idx <= 1U; ++d_idx) {                                                                           // | || [A.2] T3_LOOP_D ||
    for (r_idx = 0U; r_idx <= 3U; ++r_idx) {                                                                         // | || [A.2] T3_LOOP_R ||
      const unsigned t3 = OMNI_T3_MAKE(d_idx, r_idx);                                                                // | || [A.2] T3_VAL    ||
      const unsigned flip = OMNI_T3_FLIP_DIR(t3);                                                                    // | || [A.2] T3_FLIP   ||
      const bool hdr_ok = (OMNI_T3_DIR(t3) == d_idx) && (OMNI_T3_RAIL(t3) == r_idx);                                 // | || [A.2] T3_HDR    ||
      const bool inv_ok = (OMNI_T3_DIR(flip) != d_idx) && (OMNI_T3_RAIL(flip) == r_idx);                             // | || [A.2] T3_INV    ||
      if (!hdr_ok || !inv_ok || (OMNI_T3_FLIP_DIR(flip) != t3)) {                                                    // | || [A.2] T3_CHK_1  ||
        return false;                                                                                                // | || [A.2] T3_FAIL   ||
      }                                                                                                              // | || [A.2] T3_END_IF ||
    }                                                                                                                // | || [A.2] T3_END_R  ||
  }                                                                                                                  // | || [A.2] T3_END_D  ||
  return true;                                                                                                       // | || [A.2] SELF_DONE ||
}                                                                                                                    // | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Fail-Closed Directional Packet Signal Triad Gate | Z=0 INTERLOCK ]-----------------------------+ || [A.3] TRIAD     ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_PACK_5_3(29U, OMNI_T3_NULL_REV) == 253U)                                                                   // | || [A.3] WIRE_2A   ||
        && (OMNI_UNPACK_5_3_LO5(253U) == 29U) && (OMNI_UNPACK_5_3_HI3(253U) == OMNI_T3_NULL_REV),                    // | || [A.3] WIRE_2B   ||
    prelude_trit_pack53_wire,                                                                                        // | || [A.3] WIRE_3    ||
    "Tripwire: 8=5+3 pack/unpack round-trip identity must hold at compile time"                                      // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Classify a 3-bit [d|b1 b0] packet through the fail-closed Signal Triad (+1/+0/-1/-2).                     // | || [A.3] DOC_TG1   ||
/// @note Everyday: Rates packet forward (+1), reverse/rest (0), NULL (-1), or self-audit halt (-2).                 // | || [A.3] DOC_TG2   ||
/// @note Systems: Runs OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF(IS_NULL) -> OMNI_CATCH_OR(FWD, +1, 0).                   // | || [A.3] DOC_TG3   ||
/// @param[in] t3 3-bit [d | b1 b0] directional ternary packet value (0..7).                                         // | || [A.3] DOC_TG4   ||
/// @return +1 forward non-NULL, 0 reverse non-NULL, -1 NULL contradiction, -2 audit halt.                           // | || [A.3] DOC_TG5   ||
OMNI_NODISCARD static inline int omni_prelude_trit_lift_triad_gate(unsigned t3) OMNI_NOEXCEPT {                      // | || [A.3] TRIAD_FN  ||
  OMNI_TRIPWIRE_GATE(omni_prelude_trit_lift_self_audit(), -2);                                                       // | || [A.3] GATE_WIRE ||
  OMNI_THROW_IF(OMNI_T3_IS_NULL(t3) || (t3 > (unsigned)OMNI_T3_MASK), -1);                                           // | || [A.3] THROW_IF  ||
  return OMNI_CATCH_OR(OMNI_T3_DIR(t3) == OMNI_DIR_FWD, 1, 0);                                                       // | || [A.3] CATCH_OR  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Confirms 5+3 pack/unpack and directional flip rules pass cleanly before proceeding.    : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure Working-Tier DAR cell locking 4 static invariants, 2x4 directional : || [A.4] ENGINE    ||
// ||   :   sweep, and live +1/0/-1/-2 Catch/Throw/Tripwire gate prior to AUDIT --> CLOSING.                            : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=4             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Trit-Lift Epilogue   | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Identity & T4 | [C.2] Polyglot Close | [C.3] WHY & Contract | [C.4] WEB  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.N) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Header Seal & Quad-State T4 Switch : OMNI_PRELUDE_TRIT_LIFT_HEADER_ID & 4 T4 switch states.             | || [C.0] ITEM_1    ||
// || | - [C.2] Polyglot Extern-C & ASM Guard Pop  : Closes B.1 !__ASSEMBLER__ & O.2 extern "C" cleanly at floor exit.  | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_4    ||
// || | - [EXEC] [OMITTED] Pure Atomic Leaf Header : Leaf exports no main() entrypoint.                                 | || [C.0] ITEM_OMIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.1] PORT      ||
/** @brief Canonical Track 0 Floor 0 Leaf 4 identity seal matching Block 1 @id. */                                   // | ||                 ||
#define OMNI_PRELUDE_TRIT_LIFT_HEADER_ID "omnicode.track0.bedrock.prelude.trit_lift.h"                               // | || [C.1] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 243+13=256 states, 8=5+3 codec & all 8 [d|b1 b0] packet inversions )       | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Reverse-flow or Flux packet handled cleanly through OMNI_CATCH_OR )                 | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( NULL-rail contradiction 011/111 or out-of-range [d|b1 b0] packet rejected )         | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( 5+3 round-trip failure or corrupt 243+13=256 O.3 constant pin )                     | || [C.1] POS_4     ||
// || | - batons   : bedrock/prelude.h | sentinels | registers                                                          | || [C.1] CONSUMERS ||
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
// ||   : For Everyday Builders: Confirms 5+3 codec and directional packets seal cleanly for Track 0..7 consumers.      : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly before Floor 0 orchestrator.    : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.4] 3RD_KEY   ||
// ||   : @scripture_third_key Job 32:9 (open:WEB) [C56.32[-0-0+]]                                                      : || [C.4] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIT_LIFT_H */
