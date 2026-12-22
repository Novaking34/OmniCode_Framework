// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 0 Trit-Lift & 5+3 Codec  | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, 8=5+3 split, seams & invariants.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect [d|b1 b0] & POD brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/prelude/trit_lift.h                | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.prelude.trit_lift.h                                                      | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 0 Prelude Leaf 5 (Working-Tier 5+3 & [d|b1 b0] Lift)                     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | working_tier_trit_lift                                                          | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-10                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          ASM-Safe Tryte5 (243+13=256), [d|b1 b0] Rails, 8=5+3 Codec & 8B/20B Lift PODs                    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Working Tier Leaf 5)                                          | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) bitwise 8=5+3 pack/unpack, 2x4 directional table & bounds probes                            | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       OMNICODE_ENHANCEMENT                                                                             | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | working_tier_lift | tryte5_plus_3                                                | || [EXT] FORMAT    ||
// || | @width_ladder  8-bit byte = 5-trit data tryte (243) + 3-bit [d|b1 b0] directional lift (13 spare bytes)         | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | [000..011]=FWD (0,+1,-1,NULL) | [100..111]=REV (0,+1,-1,NULL)                        | || [EXT] ENVELOPE  ||
// || | @tags          domain:prelude subsystem:trit_lift subsystems:3 class:c_header floor:0 leaf:5                    | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude/bits.h | out: prelude.h, sentinels, trit, registers                          | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Tryte 243 + 13 spare control states == 256 byte states across ASM & C/C++.                    | || [M.6] INVAR 2   ||
// || |                3. [Working Tier] OMNI_T3_FLIP_DIR involution holds & mandatory 0x08 NULL_TRAP stays armed.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 1:21                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "When those went, these went; and when those stood, these stood; and when those were lifted up from the     : || [Z:-1] ANCHOR   ||
// ||   :    earth, the wheels were lifted up over against them: for the spirit of the living creature was in the       : || [Z:-1] ANCHOR+  ||
// ||   :    wheels." [C84.73]                                                                                          : || [Z:-1] ANCHOR++ ||
// ||   : @scripture_web Numbers 7:8                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "and he gave four wagons and eight oxen to the sons of Merari, according to their service, under the        : || [Z:-1] LIGHT    ||
// ||   :    direction of Ithamar the son of Aaron the priest."                                                         : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C84.73[-++-0]] (Ezekiel 1:21) | [C15.213[+0++-]] (Numbers 7:8)                                : || [Z:-1] COORDS   ||
// ||   : @principle     Ternary rails carry both polarity and flow direction identically forward, reverse, or lifted   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:048a11894374fb034fe2aa31:56dbaac9fc6c879f837f7c9f85e1390faf641e59bde29d69      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Packs 5 ternary symbols plus a 3-bit forward/reverse direction tag into one standard : || [M.8] HUMAN     ||
// ||   :     8-bit byte cleanly without wasting a bit or masking out fault signals.                                    : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Houses Tryte5/spare pins (243+13=256), OMNI_RAIL_*, OMNI_DIR_*,       : || [M.8] ENGINE    ||
// ||   :     OMNI_T3_*, 8=5+3 codec macros & 8B/20B Twin-Rail lift PODs on Floor 0 Working Tier Leaf 5 (0xAF).         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 243+13=256 split, [d|b1 b0] rails, W^X/zero-heap safety & V2 seal locked; yielding X-Space -> B2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Trit-Lift Axioms & 8B/20B PODs   | [Z:+1] THRESHOLD|| [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 0 Trit-Lift Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..C++23 + ASM Floor 0 Leaf 5 manifold.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 4A Baton & Extern-C Gate: Includes bedrock/prelude/bits.h (0x2F) & opens C++ extern "C" (!ASM). | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 5+3=8, 243+13=256, [d|b1 b0], mode lanes, baton 0xAF & enums.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Corridor, NULL Lock & PODs   : Config seam, 1..31 lo5 & 0x08 NULL_TRAP clamps + 8B/20B lift PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience Working-Tier lift model + verified class=c_header gate. | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Leaf 5 once-guard matched at EOF in Block 5.             | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents macro re-entry loops across staged prelude.h loads while giving clangd a clean doc root.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIT_LIFT_H cleanly outside !__ASSEMBLER__ for ASM parity.    | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 0 Leaf 5 Working-Tier Tryte5, [d|b1 b0] & 8=5+3 lift manifold. */                     // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIT_LIFT_H                                                                  // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIT_LIFT_H                                                                // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Leaf 4A Dependency & Polyglot Extern-C Baton | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 Leaf 4A bits.h (0x2F baton) and opens C++ extern "C" cleanly inside !__ASSEMBLER__.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (trit_lift -> bits; orthogonal to order/bytes) keeping ASM parity.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes bits.h before !__ASSEMBLER__ so ASM inherits Rev 5, BYTE_BITS=8 & 0x2F branch baton pins.  | || [O.2] DOC_HOW   ||
#include "bedrock/prelude/bits.h"                                                                                    // | || [O.2] BITS      ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Tryte5 (243+13=256), [d|b1 b0] Rails, Modes & Baton Axioms | Z=0 AXIOMS ]--------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 5+3=8, 243+13=256, dual-rail & [d|b1 b0] pins, 0x01..0x0F modes, baton 0xAF & enums.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees bit-to-trit lift walls and sentinel floor (0xF3..0xFF) with zero magic literals in B3..5.| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Working-Tier constants; O.3.2 mirrors axioms as hoverable enums + probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Tryte5 Capacity, [d|b1 b0] Rails, Modes & Baton Pins ]---------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 0 Leaf 5 Working-Tier Trit-Lift interface ABI revision pin (Rev 5). */                    // | || [O.3.1] DOC_LRV ||
#define OMNI_TRIT_LIFT_INTERFACE_REV OMNI_U_CONST(5)                                                               // ==| || [PIN] L_REV=5   ||
#ifndef OMNI_PRELUDE_TRIT_LIFT_REV                                                                                   // | || [O.3.1] PRV_IF  ||
/** @brief Backward-compatible Floor 0 trit-lift revision alias clamped strictly to Rev 5. */                        // | || [O.3.1] DOC_PRV ||
#define OMNI_PRELUDE_TRIT_LIFT_REV OMNI_PRELUDE_INTERFACE_REV                                                      // ==| || [PIN] TLIFT_REV ||
#endif /* OMNI_PRELUDE_TRIT_LIFT_REV */                                                                              // | || [O.3.1] PRV_END ||
#if (OMNI_PRELUDE_TRIT_LIFT_REV != OMNI_TRIT_LIFT_INTERFACE_REV)                                                     // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_PRELUDE_TRIT_LIFT_REV diverged from Rev 5 trit-lift pin"                                            // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
/** @brief Packed Tryte5 trit count inside an 8-bit byte (5 of 8 bits / 3^5=243 states). */                          // | || [O.3.1] DOC_TRT ||
#define OMNI_TRYTE_TRITS OMNI_U_CONST(5)                                                                             // | || [PIN] TRYTE=5t  ||
/** @brief Remaining 3 bits of 8 = 5 + 3 byte-to-tryte split (directional/control tail bits). */                     // | || [O.3.1] DOC_TIL ||
#define OMNI_TRYTE_TAIL_BITS OMNI_U_CONST(3)                                                                         // | || [PIN] TAIL=3b   ||
/** @brief Minimum unsigned 5-bit datum value in the low-5 byte slot (0 = 0x00). */                                  // | || [O.3.1] DOC_L50 ||
#define OMNI_TRYTE_LOW5_ZERO OMNI_U_CONST(0)                                                                         // | || [PIN] LO5_MIN=0 ||
/** @brief Unoverrideable minimum non-zero policy ceiling for low-5 slot capacity (1). */                            // | || [O.3.1] DOC_L51 ||
#define OMNI_TRIT_LIFT_LO5_ABS_MIN OMNI_U_CONST(1)                                                                   // | || [PIN] L5CAP>=1  ||
/** @brief Unoverrideable maximum unsigned 5-bit datum & bitmask in low-5 slot (31 = 0x1F). */                       // | || [O.3.1] DOC_L5M ||
#define OMNI_TRYTE_LOW5_MAX OMNI_U_CONST(31)                                                                         // | || [PIN] LO5_MAX31 ||
/** @brief Distinct balanced-ternary values encoded by a 5-trit tryte (3^5 = 243). */                                // | || [O.3.1] DOC_243 ||
#define OMNI_TRYTE_STATES OMNI_U_CONST(243)                                                                          // | || [PIN] 3^5=243   ||
/** @brief Highest balanced-ternary payload code before the spare sentinel floor (242 = 0xF2). */                    // | || [O.3.1] DOC_242 ||
#define OMNI_TRYTE_MAX_PAYLOAD OMNI_U_CONST(242)                                                                     // | || [PIN] MAX_P=242 ||
/** @brief Spare control/sentinel byte codes outside 0..242 (256 - 243 = 13). */                                     // | || [O.3.1] DOC_SP1 ||
#define OMNI_TRYTE_SPARE_STATES OMNI_U_CONST(13)                                                                     // | || [PIN] SPARE=13  ||
/** @brief First spare control/sentinel byte code above Tryte5 data space (243 = 0xF3). */                           // | || [O.3.1] DOC_SFL ||
#define OMNI_TRYTE_SENTINEL_FLOOR OMNI_U_CONST(243)                                                                  // | || [PIN] SENT_0XF3 ||
/** @brief Final spare control/sentinel byte code at byte ceiling (255 = 0xFF = NULL:HALT). */                       // | || [O.3.1] DOC_SCL ||
#define OMNI_TRYTE_SENTINEL_CEIL OMNI_U_CONST(255)                                                                   // | || [PIN] SENT_0XFF ||
/** @brief Total binary states representable in one 8-bit byte (2^8 = 256). */                                       // | || [O.3.1] DOC_256 ||
#define OMNI_BYTE_STATES OMNI_U_CONST(256)                                                                           // | || [PIN] 2^8=256   ||
/** @brief [Working Tier] 2-bit dual rail code for 0 / Flux / Thermal Sabbath (00). */                               // | || [O.3.1] DOC_RL0 ||
#define OMNI_RAIL_ZERO OMNI_U_CONST(0)                                                                               // | || [WT] RAIL=00    ||
/** @brief [Working Tier] 2-bit dual rail code for +1 / Tov / Proceed (01). */                                       // | || [O.3.1] DOC_RL1 ||
#define OMNI_RAIL_POS1 OMNI_U_CONST(1)                                                                               // | || [WT] RAIL=01    ||
/** @brief [Working Tier] 2-bit dual rail code for -1 / Shavar / Rollback (10). */                                   // | || [O.3.1] DOC_RL2 ||
#define OMNI_RAIL_NEG1 OMNI_U_CONST(2)                                                                               // | || [WT] RAIL=10    ||
/** @brief [Working Tier] 2-bit dual rail code for NULL / Halt / Contradiction (11). */                              // | || [O.3.1] DOC_RL3 ||
#define OMNI_RAIL_NULL OMNI_U_CONST(3)                                                                               // | || [WT] RAIL=11    ||
/** @brief [Working Tier] Bit width of 2-bit dual rail [b1 b0] inside [d | b1 b0] (2 bits). */                       // | || [O.3.1] DOC_RLB ||
#define OMNI_RAIL_BITS OMNI_U_CONST(2)                                                                               // | || [WT] RAIL_B=2   ||
/** @brief [Working Tier] Bitmask selecting lower 2 rail bits in [d | b1 b0] packet (0x03). */                       // | || [O.3.1] DOC_RMK ||
#define OMNI_RAIL_MASK OMNI_U_CONST(3)                                                                               // | || [WT] RAIL_MSK   ||
/** @brief [Working Tier] Distinct 2-bit dual-rail polarity states (0..3 = 4 states). */                             // | || [O.3.1] DOC_RST ||
#define OMNI_RAIL_STATES OMNI_U_CONST(4)                                                                             // | || [WT] RAIL_ST=4  ||
/** @brief [Working Tier] Direction bit 0 (--> forward flow) in [d | b1 b0]. */                                      // | || [O.3.1] DOC_DFW ||
#define OMNI_DIR_FWD OMNI_U_CONST(0)                                                                                 // | || [WT] DIR_FWD    ||
/** @brief [Working Tier] Direction bit 1 (<-- reverse flow) in [d | b1 b0]. */                                      // | || [O.3.1] DOC_DRV ||
#define OMNI_DIR_REV OMNI_U_CONST(1)                                                                                 // | || [WT] DIR_REV    ||
/** @brief [Working Tier] 1-bit mask selecting normalized direction bit d in 0..1 (0x01). */                         // | || [O.3.1] DOC_DMK ||
#define OMNI_DIR_MASK OMNI_U_CONST(1)                                                                                // | || [WT] DIR_MSK=1  ||
/** @brief [Working Tier] 1-bit field width of direction flag d inside 3-bit [d | b1 b0] (1). */                     // | || [O.3.1] DOC_DBT ||
#define OMNI_DIR_BITS OMNI_U_CONST(1)                                                                                // | || [WT] DIR_BIT=1  ||
/** @brief [Working Tier] Bit position of direction flag d inside 3-bit [d | b1 b0] (bit 2). */                      // | || [O.3.1] DOC_DSH ||
#define OMNI_DIR_SHIFT OMNI_U_CONST(2)                                                                               // | || [WT] DIR_SHF    ||
/** @brief [Working Tier] XOR bitmask toggling direction flag d (1 << 2 = 4) inside [d | b1 b0]. */                  // | || [O.3.1] DOC_DBM ||
#define OMNI_DIR_BIT_MASK OMNI_U_CONST(4)                                                                            // | || [WT] DIR_BIT=4  ||
/** @brief [Working Tier] Bit offset of 3-bit [d | b1 b0] high tag inside 8 = 5 + 3 byte (bit 5). */                 // | || [O.3.1] DOC_P5S ||
#define OMNI_PACK_5_3_HI_SHIFT OMNI_U_CONST(5)                                                                       // | || [WT] HI3_SHF=5  ||
/** @brief [Working Tier] 3-bit packet mask (0..7) for [d | b1 b0] directional lift. */                              // | || [O.3.1] DOC_T3M ||
#define OMNI_T3_MASK OMNI_U_CONST(7)                                                                                 // | || [WT] T3_MSK     ||
/** @brief [Working Tier] Distinct 3-bit [d | b1 b0] directional lift packet states (2 x 4 = 8). */                  // | || [O.3.1] DOC_T3S ||
#define OMNI_T3_STATES OMNI_U_CONST(8)                                                                               // | || [WT] T3_ST=8    ||
/** @brief [Working Tier] 3-bit 0 (-->) = 000b; introductory foothold, held open. */                                 // | || [O.3.1] DOC_0FW ||
#define OMNI_T3_ZERO_FWD OMNI_U_CONST(0)                                                                             // | || [WT] 000=0->    ||
/** @brief [Working Tier] 3-bit +1 (-->) = 001b; introductory foothold, held open. */                                // | || [O.3.1] DOC_PFW ||
#define OMNI_T3_POS1_FWD OMNI_U_CONST(1)                                                                             // | || [WT] 001=+1->   ||
/** @brief [Working Tier] 3-bit -1 (-->) = 010b; introductory foothold, held open. */                                // | || [O.3.1] DOC_NFW ||
#define OMNI_T3_NEG1_FWD OMNI_U_CONST(2)                                                                             // | || [WT] 010=-1->   ||
/** @brief [Working Tier] 3-bit NULL (-->) = 011b; introductory foothold, held open. */                              // | || [O.3.1] DOC_UFW ||
#define OMNI_T3_NULL_FWD OMNI_U_CONST(3)                                                                             // | || [WT] 011=N->    ||
/** @brief [Working Tier] 3-bit 0 (<--) = 100b; introductory foothold, held open. */                                 // | || [O.3.1] DOC_0RV ||
#define OMNI_T3_ZERO_REV OMNI_U_CONST(4)                                                                             // | || [WT] 100=0<-    ||
/** @brief [Working Tier] 3-bit +1 (<--) = 101b; introductory foothold, held open. */                                // | || [O.3.1] DOC_PRV ||
#define OMNI_T3_POS1_REV OMNI_U_CONST(5)                                                                             // | || [WT] 101=+1<-   ||
/** @brief [Working Tier] 3-bit -1 (<--) = 110b; introductory foothold, held open. */                                // | || [O.3.1] DOC_NRV ||
#define OMNI_T3_NEG1_REV OMNI_U_CONST(6)                                                                             // | || [WT] 110=-1<-   ||
/** @brief [Working Tier] 3-bit NULL (<--) = 111b; introductory foothold, held open. */                              // | || [O.3.1] DOC_URV ||
#define OMNI_T3_NULL_REV OMNI_U_CONST(7)                                                                             // | || [WT] 111=N<-    ||
/** @brief Working-Tier lift lane bit 0: forward [0 | b1 b0] directional packet ops (0x01). */                       // | || [O.3.1] DOC_MFW ||
#define OMNI_TRIT_LIFT_MODE_FWD OMNI_U_CONST(1)                                                                      // | || [PIN] MODE_FWD  ||
/** @brief Working-Tier lift lane bit 1: reverse [1 | b1 b0] & FLIP_DIR involution ops (0x02). */                    // | || [O.3.1] DOC_MRV ||
#define OMNI_TRIT_LIFT_MODE_REV OMNI_U_CONST(2)                                                                      // | || [PIN] MODE_REV  ||
/** @brief Working-Tier lift lane bit 2: 8 = 5 + 3 low-5 / high-3 byte pack/unpack codec (0x04). */                  // | || [O.3.1] DOC_MPK ||
#define OMNI_TRIT_LIFT_MODE_PACK53 OMNI_U_CONST(4)                                                                   // | || [PIN] MODE_P53  ||
/** @brief Working-Tier lift lane bit 3: mandatory NULL-rail & 243..255 trap lock (0x08). */                         // | || [O.3.1] DOC_MNT ||
#define OMNI_TRIT_LIFT_MODE_NULL_TRAP OMNI_U_CONST(8)                                                                // | || [PIN] MODE_NTRP ||
/** @brief Full 4-lane Working-Tier Trit-Lift capability mask (0x0F = FWD|REV|PACK53|NULL_TRAP). */                  // | || [O.3.1] DOC_MAL ||
#define OMNI_TRIT_LIFT_MODE_ALL OMNI_U_CONST(15)                                                                     // | || [PIN] MODE_0X0F ||
/** @brief Exact stack-only byte footprint of omnicode_trit_lift_cfg_t (8 bytes, 0 padding). */                      // | || [O.3.1] DOC_CFB ||
#define OMNI_TRIT_LIFT_CFG_BYTES OMNI_U_CONST(8)                                                                     // | || [PIN] CFG_8B    ||
/** @brief Exact stack-only byte footprint of omnicode_trit_lift_flight_card_t (20B, 0 pad). */                      // | || [O.3.1] DOC_FCB ||
#define OMNI_TRIT_LIFT_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                            // | || [PIN] FC_20B    ||
/** @brief Canonical Floor 0 Leaf 5 baton bit (0x80 = OMNI_PRELUDE_BIT_TRIT_LIFT). */                                // | || [O.3.1] DOC_BTN ||
#define OMNI_TRIT_LIFT_BATON_BIT OMNI_U_CONST(128)                                                                   // | || [PIN] BATON_80  ||
/** @brief Required upstream Floor 0 relay mask beneath Leaf 5 (0x2F = DIA|ATR|TRD|WID|BIT). */                      // | || [O.3.1] DOC_UPM ||
#define OMNI_TRIT_LIFT_UPSTREAM_MASK OMNI_U_CONST(47)                                                                // | || [PIN] UP_0X2F   ||
/** @brief Cumulative Floor 0 branch mask through Leaf 5 (0xAF = 0x2F|TLIFT; indep of 0x10/0x40). */                 // | || [O.3.1] DOC_CUM ||
#define OMNI_TRIT_LIFT_CUMULATIVE_MASK OMNI_U_CONST(175)                                                             // | || [PIN] MASK_0XAF ||
// || | ---[ O.3.2: Hoverable Trit-Lift Axiom Enum Mirrors & Fault-Probe Sentinels ]----------------------------------- | || [O.3.2] AX_MIR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Typed compile-time mirror of O.3.1 Tryte5, [d|b1 b0], mode & baton pins for clangd. */                    // | || [O.3.2] DOC_AXE ||
enum omnicode_prelude_trit_lift_axioms {                                                                             // | || [O.3.2] AX_ENUM ||
  OMNI_TRIT_LIFT_AXIOM_REV = 5,         /**< Immutable Rev 5 ABI pin (TRIT_LIFT_INTERFACE_REV). */                   // | || [O.3.2] AX_REV  ||
  OMNI_TRIT_LIFT_AXIOM_TRITS = 5,       /**< Tryte5 low-slot trit width inside 8-bit byte (5). */                    // | || [O.3.2] AX_TRT5 ||
  OMNI_TRIT_LIFT_AXIOM_TAIL_BITS = 3,   /**< High-slot directional/control bit count (3). */                         // | || [O.3.2] AX_TIL3 ||
  OMNI_TRIT_LIFT_AXIOM_LO5_MIN = 1,     /**< Minimum non-zero low-5 policy cap floor (1). */                         // | || [O.3.2] AX_L5MN ||
  OMNI_TRIT_LIFT_AXIOM_LO5_MAX = 31,    /**< Maximum 5-bit unsigned low-slot value (31 = 0x1F). */                   // | || [O.3.2] AX_L5MX ||
  OMNI_TRIT_LIFT_AXIOM_TRYTE_ST = 243,  /**< Balanced-ternary Tryte5 data states (3^5 = 243). */                     // | || [O.3.2] AX_243  ||
  OMNI_TRIT_LIFT_AXIOM_MAX_PAY = 242,   /**< Highest Tryte5 payload code before 0xF3 floor (242). */                 // | || [O.3.2] AX_242  ||
  OMNI_TRIT_LIFT_AXIOM_SPARE_ST = 13,   /**< Spare sentinel byte codes above Tryte5 (256-243=13). */                 // | || [O.3.2] AX_13   ||
  OMNI_TRIT_LIFT_AXIOM_SENT_FL = 243,   /**< Tryte5 spare sentinel floor byte (243 = 0xF3). */                       // | || [O.3.2] AX_SFL  ||
  OMNI_TRIT_LIFT_AXIOM_SENT_CL = 255,   /**< Tryte5 spare sentinel ceiling byte (255 = 0xFF). */                     // | || [O.3.2] AX_SCL  ||
  OMNI_TRIT_LIFT_AXIOM_BYTE_ST = 256,   /**< Total addressable 8-bit byte states (2^8 = 256). */                     // | || [O.3.2] AX_256  ||
  OMNI_TRIT_LIFT_AXIOM_RAIL_ST = 4,     /**< Distinct 2-bit dual-rail codes (0/+1/-1/NULL = 4). */                   // | || [O.3.2] AX_RL4  ||
  OMNI_TRIT_LIFT_AXIOM_DIR_MSK = 1,     /**< 1-bit normalized direction mask (OMNI_DIR_MASK). */                     // | || [O.3.2] AX_DMK1 ||
  OMNI_TRIT_LIFT_AXIOM_HI_SHF = 5,      /**< High-3 shift in 8=5+3 byte (OMNI_PACK_5_3_HI_SHIFT). */                 // | || [O.3.2] AX_SHF5 ||
  OMNI_TRIT_LIFT_AXIOM_T3_ST = 8,       /**< Distinct 3-bit [d|b1 b0] packet states (2x4 = 8). */                    // | || [O.3.2] AX_T38  ||
  OMNI_TRIT_LIFT_AXIOM_MODE_FWD = 1,    /**< Lift mode bit 0: forward directional lane (0x01). */                    // | || [O.3.2] AX_MFW  ||
  OMNI_TRIT_LIFT_AXIOM_MODE_REV = 2,    /**< Lift mode bit 1: reverse & FLIP_DIR lane (0x02). */                     // | || [O.3.2] AX_MRV  ||
  OMNI_TRIT_LIFT_AXIOM_MODE_P53 = 4,    /**< Lift mode bit 2: 8=5+3 pack/unpack lane (0x04). */                      // | || [O.3.2] AX_MPK  ||
  OMNI_TRIT_LIFT_AXIOM_MODE_NTR = 8,    /**< Lift mode bit 3: mandatory NULL_TRAP lock (0x08). */                    // | || [O.3.2] AX_MNT  ||
  OMNI_TRIT_LIFT_AXIOM_MODE_ALL = 15,   /**< Full 4-lane Working-Tier Lift suite mask (0x0F). */                     // | || [O.3.2] AX_MAL  ||
  OMNI_TRIT_LIFT_AXIOM_CFG_B = 8,       /**< Stack-only trit_lift cfg POD byte size (8B, 0 pad). */                  // | || [O.3.2] AX_CFG8 ||
  OMNI_TRIT_LIFT_AXIOM_FC_B = 20,       /**< Stack-only trit_lift Flight Card size (20B, 0 pad). */                  // | || [O.3.2] AX_FC20 ||
  OMNI_TRIT_LIFT_AXIOM_BATON = 128,     /**< Leaf 5 DAG baton bit (0x80 = BIT_TRIT_LIFT). */                         // | || [O.3.2] AX_B128 ||
  OMNI_TRIT_LIFT_AXIOM_UP_MSK = 47,     /**< Upstream Floor 0 mask (0x2F = DIA|ATR|TRD|WID|BIT). */                  // | || [O.3.2] AX_UP47 ||
  OMNI_TRIT_LIFT_AXIOM_CUM_MSK = 175    /**< Cumulative Floor 0 branch mask at Leaf 5 (0xAF). */                     // | || [O.3.2] AX_C175 ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief 16-bit void/poison sentinel (0xFFFF = paired 0xFF TRIT_NULL_SENTINEL). */                                 // | || [O.3.2] DOC_V16 ||
#define OMNI_TRIT_LIFT_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                     // | || [PIN] VOID16    ||
/** @brief 32-bit void/poison ABI revision tag sentinel (0xFFFFFFFF). */                                             // | || [O.3.2] DOC_V32 ||
#define OMNI_TRIT_LIFT_VOID_REV32 ((uint32_t)OMNI_U_CONST(0xFFFFFFFF))                                               // | || [PIN] VOID32    ||
/** @brief Canonical stale ABI revision probe constant (Rev 4 != Rev 5) for fault tests. */                          // | || [O.3.2] DOC_RV4 ||
#define OMNI_TRIT_LIFT_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                        // | || [PIN] STALE_RV4 ||
/** @brief Canonical 5-bit non-trivial round-trip sample pattern (29 = 11101b in 0..31). */                          // | || [O.3.2] DOC_S29 ||
#define OMNI_TRIT_LIFT_SAMPLE_LO5 ((uint16_t)OMNI_U_CONST(29))                                                       // | || [PIN] SMPL_LO5  ||
/** @brief Canonical packed 8=5+3 sentinel witness byte (PACK_5_3(29, NULL_REV=7) = 253 = 0xFD). */                  // | || [O.3.2] DOC_SFD ||
#define OMNI_TRIT_LIFT_SAMPLE_PACKED ((uint16_t)OMNI_U_CONST(253))                                                   // | || [PIN] SMPL_253  ||
/** @brief Canonical over-ceiling low-5 probe constant (32 > 31 five-bit slot wall). */                              // | || [O.3.2] DOC_O32 ||
#define OMNI_TRIT_LIFT_OVER_LO5_32 ((uint16_t)OMNI_U_CONST(32))                                                      // | || [PIN] OVER_L532 ||
/** @brief Canonical out-of-range 3-bit [d|b1 b0] probe constant (8 > 7 packet ceiling). */                          // | || [O.3.2] DOC_OT8 ||
#define OMNI_TRIT_LIFT_OVER_T3_8 ((uint16_t)OMNI_U_CONST(8))                                                         // | || [PIN] OVER_T3_8 ||
/** @brief Disarmed NULL_TRAP mode probe mask (0x07 = missing mandatory 0x08 bit -> HALT). */                        // | || [O.3.2] DOC_NN7 ||
#define OMNI_TRIT_LIFT_NO_NULL_MASK7 ((uint16_t)OMNI_U_CONST(7))                                                     // | || [PIN] NO_NTRP7  ||
/** @brief Out-of-range 5-bit mode probe mask (0x1F > 0x0F with NULL_TRAP set -> ROLLBACK). */                       // | || [O.3.2] DOC_O31 ||
#define OMNI_TRIT_LIFT_OVER_MODE31 ((uint16_t)OMNI_U_CONST(31))                                                      // | || [PIN] OVER_M31  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Low-5 Corridor, NULL_TRAP Lock & Lift Policy POD Ontology | Z=0 FALLBACK ]----------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps 1..31 low-5 caps, locks mandatory NULL_TRAP & defines 8B/20B lift PODs.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors quarantined Working-Tier bounds so disarming NULL_TRAP halts while tighter lo5 caps await.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps lo5/mode rungs; O.4.3 emits Twin-Rail enums & 8B/20B POD cards.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Trit-Lift Override Latch) ]--------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_TRIT_LIFT_HAS_GEN_CONFIG 1                                                                              // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TRIT_LIFT_HAS_GEN_CONFIG                                                                                // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_TRIT_LIFT_HAS_GEN_CONFIG 0                                                                              // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 0 Leaf 5 O.4.1 intake seam. */                              // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_TRIT_LIFT_HAS_GEN_CONFIG                                                    // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_TRIT_LIFT_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                         // | || [O.4.1] CHK_IN0 ||
/** @brief Compile-time provenance: 1 when generated config header override applied. */                              // | || [O.4.1] DOC_IN0 ||
#define OMNI_TRIT_LIFT_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON0 ||
#elif defined(OMNI_TRIT_LIFT_MIN_LO5)                                                                                // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated config or -D MIN_LO5 override applied. */                       // | || [O.4.1] DOC_IN1 ||
#define OMNI_TRIT_LIFT_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_TRIT_LIFT_IDEAL_LO5) || defined(OMNI_TRIT_LIFT_MAX_LO5)                                           // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D IDEAL_LO5 or MAX_LO5 override applied. */                              // | || [O.4.1] DOC_IN2 ||
#define OMNI_TRIT_LIFT_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_TRIT_LIFT_DEF_MODE)                                                                               // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D OMNI_TRIT_LIFT_DEF_MODE override applied. */                           // | || [O.4.1] DOC_IN3 ||
#define OMNI_TRIT_LIFT_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 lift-corridor fallback rungs apply. */                 // | || [O.4.1] DOC_IN0 ||
#define OMNI_TRIT_LIFT_CFG_INJECTED 0                                                                                // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Low-5 Payload & Lift-Mode Corridor Rungs (MIN / IDEAL / MAX) & Clamps ]---------------- | || [O.4.2] RUNGS   ||
#ifndef OMNI_TRIT_LIFT_MIN_LO5                                                                                       // | || [O.4.2] IF_MIN  ||
/** @brief Quarantined minimum low-5 slot ceiling fallback (default 1; clamped >= 1). */                             // | || [O.4.2] DOC_MIN ||
#define OMNI_TRIT_LIFT_MIN_LO5 OMNI_U_CONST(1)                                                                       // | || [PIN] MIN_L5=1  ||
#endif /* OMNI_TRIT_LIFT_MIN_LO5 */                                                                                  // | || [O.4.2] END_MIN ||
#ifndef OMNI_TRIT_LIFT_IDEAL_LO5                                                                                     // | || [O.4.2] IF_IDL  ||
/** @brief Quarantined ideal low-5 payload ceiling (default 31 = full 5-bit window; -D tunable). */                  // | || [O.4.2] DOC_IDL ||
#define OMNI_TRIT_LIFT_IDEAL_LO5 OMNI_U_CONST(31)                                                                    // | || [DFLT] IDL_L5=31||
#endif /* OMNI_TRIT_LIFT_IDEAL_LO5 */                                                                                // | || [O.4.2] END_IDL ||
#ifndef OMNI_TRIT_LIFT_MAX_LO5                                                                                       // | || [O.4.2] IF_MAX  ||
/** @brief Quarantined upper low-5 payload slot ceiling (default 31; clamped <= 31 = 0x1F). */                       // | || [O.4.2] DOC_MAX ||
#define OMNI_TRIT_LIFT_MAX_LO5 OMNI_U_CONST(31)                                                                      // | || [PIN] MAX_L5=31 ||
#endif /* OMNI_TRIT_LIFT_MAX_LO5 */                                                                                  // | || [O.4.2] END_MAX ||
#ifndef OMNI_TRIT_LIFT_DEF_MODE                                                                                      // | || [O.4.2] IF_DFM  ||
/** @brief Quarantined active lift capability mode mask (default 0x0F; must retain NULL_TRAP). */                    // | || [O.4.2] DOC_DFM ||
#define OMNI_TRIT_LIFT_DEF_MODE OMNI_TRIT_LIFT_MODE_ALL                                                              // | || [DFLT] DEF_MODE ||
#endif /* OMNI_TRIT_LIFT_DEF_MODE */                                                                                 // | || [O.4.2] END_DFM ||
#if (OMNI_TRIT_LIFT_MIN_LO5 < OMNI_TRIT_LIFT_LO5_ABS_MIN)                                                            // | || [O.4.2] CLM_AMN ||
#error "O.4 OMNI_TRIT_LIFT_MIN_LO5 breached O.3 minimum cap floor (1)"                                               // | || [O.4.2] ERR_AMN ||
#endif                                                                                                               // | || [O.4.2] END_CMN ||
#if (OMNI_TRIT_LIFT_MIN_LO5 > OMNI_TRIT_LIFT_IDEAL_LO5)                                                              // | || [O.4.2] CLM_LO  ||
#error "O.4 ordering violated: MIN_LO5 must be <= IDEAL_LO5"                                                         // | || [O.4.2] ERR_LO  ||
#endif                                                                                                               // | || [O.4.2] END_CLO ||
#if (OMNI_TRIT_LIFT_IDEAL_LO5 > OMNI_TRIT_LIFT_MAX_LO5)                                                              // | || [O.4.2] CLM_HI  ||
#error "O.4 ordering violated: IDEAL_LO5 must be <= MAX_LO5"                                                         // | || [O.4.2] ERR_HI  ||
#endif                                                                                                               // | || [O.4.2] END_CHI ||
#if (OMNI_TRIT_LIFT_MAX_LO5 > OMNI_TRYTE_LOW5_MAX)                                                                   // | || [O.4.2] CLM_AMX ||
#error "O.4 OMNI_TRIT_LIFT_MAX_LO5 breached O.3 5-bit ceiling (31 = 0x1F)"                                           // | || [O.4.2] ERR_AMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if !(OMNI_TRIT_LIFT_DEF_MODE & OMNI_TRIT_LIFT_MODE_NULL_TRAP)                                                       // | || [O.4.2] CLM_NTR ||
#error "O.4 OMNI_TRIT_LIFT_DEF_MODE must retain mandatory 0x08 NULL_TRAP bit"                                        // | || [O.4.2] ERR_NTR ||
#endif                                                                                                               // | || [O.4.2] END_CNT ||
#if (OMNI_TRIT_LIFT_DEF_MODE > OMNI_TRIT_LIFT_MODE_ALL)                                                              // | || [O.4.2] CLM_DFM ||
#error "O.4 OMNI_TRIT_LIFT_DEF_MODE exceeded 0x0F mode ceiling"                                                      // | || [O.4.2] ERR_DFM ||
#endif                                                                                                               // | || [O.4.2] END_CDM ||
// || | ---[ O.4.3: Provenance, Quad-State Twin-Rail & 8B/20B Working-Tier Lift POD Ontology ]------------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Provenance tag distinguishing survival fallback (0:AWAIT) from config or live data. */                    // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_trit_lift_source OMNI_ENUM_U32 {                                                               // | || [O.4.3] SRC_ENM ||
  OMNI_TRIT_LIFT_SRC_FALLBACK = 0, /**< Block 2 O.4.2 lift-corridor fallback (0:AWAIT baseline). */                  // | || [O.4.3] SRC_FLB ||
  OMNI_TRIT_LIFT_SRC_CONFIG = 1,      /**< Compile-time config via O.4.1 header or -D flag. */                       // | || [O.4.3] SRC_CFG ||
  OMNI_TRIT_LIFT_SRC_DATA = 2,        /**< Explicit caller trit-lift card verified cleanly (+1). */                  // | || [O.4.3] SRC_DAT ||
  OMNI_TRIT_LIFT_SRC_CONFIG_DATA = 3  /**< Config-seeded + data-hydrated (SRC_CONFIG|SRC_DATA). */                   // | || [O.4.3] SRC_CD  ||
} omnicode_trit_lift_source_t;                                                                                       // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Trit-Lift resolution and codec gates (+1/0/-1/-2). */                   // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_trit_lift_status {                                                                             // | || [O.4.3] ST_ENUM ||
  OMNI_TRIT_LIFT_PROCEED = 1,   /**< Nominal +1:PROCEED: 0x0F lift suite, ideal lo5 & Rev 5 ok. */                   // | || [+1] PROCEED    ||
  OMNI_TRIT_LIFT_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, rev/Flux packet or narrowed lo5. */                 // | || [0] AWAIT       ||
  OMNI_TRIT_LIFT_ROLLBACK = -1, /**< Reject -1:ROLLBACK: NULL rail, stale rev, >31 or bad mask. */                   // | || [-1] ROLLBACK   ||
  OMNI_TRIT_LIFT_HALT = -2      /**< Fail-closed NULL:HALT (-2): disarmed NULL_TRAP or void tag. */                  // | || [NULL] HALT     ||
} omnicode_trit_lift_status_t;                                                                                       // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_trit_lift_cpi_signal {                                                                         // | || [O.4.3] CPI_ENM ||
  OMNI_TRIT_LIFT_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed lift ground & upstream 0x2F clear. */                   // | || [+1] CPI_CLEAR  ||
  OMNI_TRIT_LIFT_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or fallback. */                   // | || [0] CPI_CATCH   ||
  OMNI_TRIT_LIFT_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on NULL rail or over-cap. */                 // | || [-1] CPI_THROW  ||
  OMNI_TRIT_LIFT_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker or NULL_TRAP breach. */                    // | || [NULL] CPI_TRIP ||
} omnicode_trit_lift_cpi_signal_t;                                                                                   // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Trit-Lift policy card (4B align, 0 pad, #[repr(C)] ABI ready). */                       // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_trit_lift_cfg {                                                                              // | || [O.4.3] CFG_STR ||
  uint32_t version_tag; /**< Interface rev matching OMNI_TRIT_LIFT_INTERFACE_REV (bytes 0..3). */                    // | || [POD] VERSION   ||
  uint16_t lo5_cap;     /**< Bounded low-5 payload ceiling in [MIN_LO5..MAX_LO5] (bytes 4..5). */                    // | || [POD] LO5_CAP   ||
  uint16_t mode_mask;   /**< Active lift lanes in 0x08..0x0F (NULL_TRAP locked, bytes 6..7). */                      // | || [POD] MODE_MASK ||
} omnicode_trit_lift_cfg_t;                                                                                        // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 5 lift policy, 0x2F & 0xAF branch baton. */                  // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_trit_lift_flight_card {                                                                      // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev matching OMNI_TRIT_LIFT_INTERFACE_REV (bytes 0..3). */                  // | || [FC] INTF_REV   ||
  uint16_t lo5_cap;       /**< Resolved low-5 payload ceiling in [1..31] (bytes 4..5). */                            // | || [FC] LO5_CAP    ||
  uint16_t mode_mask;     /**< Active 4-lane Working-Tier lift mode mask in 0x08..0x0F (b6..7). */                   // | || [FC] MODE_MASK  ||
  uint8_t upstream_mask;  /**< Live upstream Leaf 0..4A readiness mask (0x2F = DIA..BIT, b8). */                     // | || [FC] UP_MASK    ||
  uint8_t cfg_injected;   /**< External O.4.1 config override latch (0=probed, 1=injected, b9). */                   // | || [FC] CFG_INJ    ||
  uint8_t source;         /**< Provenance omnicode_trit_lift_source_t (0..3, byte 10). */                            // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Closing commit latch (1=pass_on/rest, 0=refused/locked, byte 11). */                  // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 static/lift caliber verdict in {-2,+1} (byte 12). */                      // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion & 2x4 sweep verdict (byte 13). */                         // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                       // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 boundary-edge & Floor 0/2 seam emergence (byte 15). */                    // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                        // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                           // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 0 branch baton (0xAF on commit_ok=1, else 0). */                     // | || [FC] BATON_MSK  ||
} omnicode_trit_lift_flight_card_t;                                                                                // ==| || [FC] END_FC     ||
/** @brief Short internal alias for O.3 Rev 5 pin inside OMNI_TRIT_LIFT_DEFAULT_CFG. */                              // | || [O.4.3] DOC_DRV ||
#define OMNI_TLIFT_DFLT_REV OMNI_TRIT_LIFT_AXIOM_REV                                                                 // | || [O.4.3] D_REV   ||
/** @brief Short internal alias for O.4 ideal low-5 cap inside OMNI_TRIT_LIFT_DEFAULT_CFG. */                        // | || [O.4.3] DOC_DL5 ||
#define OMNI_TLIFT_DFLT_LO5 OMNI_TRIT_LIFT_IDEAL_LO5                                                                 // | || [O.4.3] D_LO5   ||
/** @brief Short internal alias for O.4 active mode mask inside OMNI_TRIT_LIFT_DEFAULT_CFG. */                       // | || [O.4.3] DOC_DMD ||
#define OMNI_TLIFT_DFLT_MOD OMNI_TRIT_LIFT_DEF_MODE                                                                  // | || [O.4.3] D_MOD   ||
/** @brief Compiled active POD initializer built from O.3 rev, O.4 ideal lo5 & DEF_MODE. */                          // | || [O.4.3] DOC_INI ||
#define OMNI_TRIT_LIFT_DEFAULT_CFG {OMNI_TLIFT_DFLT_REV, OMNI_TLIFT_DFLT_LO5, OMNI_TLIFT_DFLT_MOD}                   // | || [O.4.3] DFLT_CF ||
/** @brief Short internal alias for fallback low-5 max inside OMNI_TRIT_LIFT_FALLBACK_CFG. */                        // | || [O.4.3] DOC_FL5 ||
#define OMNI_TLIFT_FB_LO5 OMNI_TRYTE_LOW5_MAX                                                                        // | || [O.4.3] FB_LO5  ||
/** @brief Short internal alias for fallback mode mask inside OMNI_TRIT_LIFT_FALLBACK_CFG. */                        // | || [O.4.3] DOC_FMD ||
#define OMNI_TLIFT_FB_MOD OMNI_TRIT_LIFT_MODE_ALL                                                                    // | || [O.4.3] FB_MOD  ||
/** @brief Immutable in-file fallback POD baseline (Rev 5, lo5=31, full 0x0F mode suite). */                         // | || [O.4.3] DOC_FLB ||
#define OMNI_TRIT_LIFT_FALLBACK_CFG {OMNI_TLIFT_DFLT_REV, OMNI_TLIFT_FB_LO5, OMNI_TLIFT_FB_MOD}                      // | || [O.4.3] FLBK_CF ||
/** @brief Return true iff src is a valid 2-bit trit-lift provenance tag (0..3). */                                  // | || [O.4.3] DOC_SVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SVL  ||
omni_trit_lift_source_is_valid(omnicode_trit_lift_source_t src) OMNI_NOEXCEPT {                                      // | || [O.4.3] FN_SVL  ||
  return (unsigned int)src <= (unsigned int)OMNI_TRIT_LIFT_SRC_CONFIG_DATA;                                        // ==| || [O.4.3] SVL_RET ||
}                                                                                                                    // | || [O.4.3] END_SVL ||
/** @brief Return true iff src is pure in-file fallback (neither config nor data bit set). */                        // | || [O.4.3] DOC_SFB ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SFB  ||
omni_trit_lift_source_is_fallback(omnicode_trit_lift_source_t src) OMNI_NOEXCEPT {                                   // | || [O.4.3] FN_SFB  ||
  return src == OMNI_TRIT_LIFT_SRC_FALLBACK;                                                                       // ==| || [O.4.3] SFB_RET ||
}                                                                                                                    // | || [O.4.3] END_SFB ||
/** @brief Return true iff src carries config bit (SRC_CONFIG or SRC_CONFIG_DATA). */                                // | || [O.4.3] DOC_SCG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SCG  ||
omni_trit_lift_source_has_config(omnicode_trit_lift_source_t src) OMNI_NOEXCEPT {                                    // | || [O.4.3] FN_SCG  ||
  return omni_trit_lift_source_is_valid(src)                                                                         // | || [O.4.3] SCG_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_TRIT_LIFT_SRC_CONFIG)) != 0U);                                // ==| || [O.4.3] SCG_RET ||
}                                                                                                                    // | || [O.4.3] END_SCG ||
/** @brief Return true iff src carries data bit (SRC_DATA or SRC_CONFIG_DATA). */                                    // | || [O.4.3] DOC_SDT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SDT  ||
omni_trit_lift_source_has_data(omnicode_trit_lift_source_t src) OMNI_NOEXCEPT {                                      // | || [O.4.3] FN_SDT  ||
  return omni_trit_lift_source_is_valid(src)                                                                         // | || [O.4.3] SDT_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_TRIT_LIFT_SRC_DATA)) != 0U);                                  // ==| || [O.4.3] SDT_RET ||
}                                                                                                                    // | || [O.4.3] END_SDT ||
/** @brief Return compiled active trit-lift policy card (config-injected or fallback). */                            // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_trit_lift_cfg_t                                                                // | || [O.4.3] RT_DCF  ||
omni_trit_lift_default_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] FN_DCF  ||
  const omnicode_trit_lift_cfg_t cfg = OMNI_TRIT_LIFT_DEFAULT_CFG;                                                   // | || [O.4.3] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return immutable in-file fallback trit-lift policy card (ignores O.4.1 valves). */                        // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_trit_lift_cfg_t                                                                // | || [O.4.3] RT_FCF  ||
omni_trit_lift_fallback_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [O.4.3] FN_FCF  ||
  const omnicode_trit_lift_cfg_t cfg = OMNI_TRIT_LIFT_FALLBACK_CFG;                                                  // | || [O.4.3] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Splits every standard 8-bit byte cleanly into 5 ternary data trits plus 3 directional  : || [O.5] HUMAN     ||
// ||   :   control bits so forward, reverse, and fault states travel together without hiding contradictions.           : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 0 Working-Tier Leaf 5 above     : || [O.5] ENGINE    ||
// ||   :   bits.h (0x2F -> 0xAF, orthogonal to order/bytes 0x57): 243+13=256 pins, 0x08 NULL_TRAP & 8B/20B PODs.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 0 Leaf 5); yielding across OPENING --> BODY to Working-Tier lift codecs.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Working-Tier Trit-Lift & 5+3 Policy Cogs  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] [d|b1 b0] & Rails | [B.2] 5+3 & Policy | [B.3] Meet & Gate | [B.4] Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 0 Leaf 5 Working-Tier [d|b1 b0], 8=5+3 & policy cogs (0xAF branch).    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   [d|b1 b0] & Rails : Zero-literal T3 macros (B.1.1) & polarity negate/decode helpers (B.1.2). | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> 5+3 & Lift Policy : 8=5+3 pack/unpack/sentinel (B.2.1) & atomic OMNI_RESTRICT cfg (B.2.2).   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Meet & Pack Gate  : Monotone t4_meet, eval_t3, checked pack53 & protocol_status (B.3.1).     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract : Pure Y-Space boundary yielding cleanly to Block 4 live lift QA bench.  | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] [d|b1 b0] Directional Lift Macros & Dual-Rail Polarity Helpers | Z=0 WORKING TIER ]-----------+ || [B.1] T3_LIFT   ||
// || | DOC: WHAT - Lowers zero-literal [d|b1 b0] macros (B.1.1) and branchless dual-rail polarity helpers (B.1.2).     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 2-bit polarity (00/01/10/11) and 1-bit flow d orthogonal while holding NULL an invariant trap.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 routes through bits.h zero-UB EXTRACT/INSERT_U8; B.1.2 swaps b0/b1 & rejects NULL cleanly.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Zero-UB bits.h-Backed [d | b1 b0] Directional Packet Macros (OMNI_T3_*) ]-------------------------- | || [B.1.1] T3_MAC  ||
/** @brief Internal unsigned bridge over bits.h zero-UB OMNI_BITS_EXTRACT_U8 constant expression. */                 // | || [B.1.1] DOC_EX8 ||
#define OMNI_TL_EXT8_(v, s, w) ((unsigned)OMNI_BITS_EXTRACT_U8((v), (s), (w)))                                       // | || [B.1.1] TL_EX8  ||
/** @brief Internal unsigned bridge over bits.h zero-UB OMNI_BITS_INSERT_U8 constant expression. */                  // | || [B.1.1] DOC_IN8 ||
#define OMNI_TL_INS8_(a, b, s, w) ((unsigned)OMNI_BITS_INSERT_U8((a), (b), (s), (w)))                                // | || [B.1.1] TL_IN8  ||
#ifndef OMNI_T3_RAIL                                                                                                 // | || [B.1.1] IF_RL   ||
/** @brief Extract lower 2-bit ternary rail [b1 b0] (0..3) via bits.h zero-UB bitfield extract. */                   // | || [B.1.1] DOC_RL  ||
#define OMNI_T3_RAIL(t3) OMNI_TL_EXT8_((t3), 0U, OMNI_RAIL_BITS)                                                     // | || [WT] T3_RAIL    ||
#endif /* OMNI_T3_RAIL */                                                                                            // | || [B.1.1] END_RL  ||
#ifndef OMNI_T3_MAKE                                                                                                 // | || [B.1.1] IF_MK   ||
/** @brief Pack 1-bit direction d and 2-bit dual rail [b1 b0] via bits.h zero-UB bitfield insert. */                 // | || [B.1.1] DOC_MK  ||
#define OMNI_T3_MAKE(d, r) OMNI_TL_INS8_(OMNI_T3_RAIL(r), (d), OMNI_DIR_SHIFT, OMNI_DIR_BITS)                        // | || [WT] T3_MAKE    ||
#endif /* OMNI_T3_MAKE */                                                                                            // | || [B.1.1] END_MK  ||
#ifndef OMNI_T3_DIR                                                                                                  // | || [B.1.1] IF_DR   ||
/** @brief Extract direction bit d (0=FWD, 1=REV) via bits.h zero-UB bitfield extract. */                            // | || [B.1.1] DOC_DR  ||
#define OMNI_T3_DIR(t3) OMNI_TL_EXT8_((t3), OMNI_DIR_SHIFT, OMNI_DIR_BITS)                                           // | || [WT] T3_DIR     ||
#endif /* OMNI_T3_DIR */                                                                                             // | || [B.1.1] END_DR  ||
#ifndef OMNI_T3_FLIP_DIR                                                                                             // | || [B.1.1] IF_FL   ||
/** @brief Flip direction flag d while keeping 2-bit rail intact (involution on 0..7). */                            // | || [B.1.1] DOC_FL  ||
#define OMNI_T3_FLIP_DIR(t3) (((unsigned)(t3) ^ OMNI_DIR_BIT_MASK) & OMNI_T3_MASK)                                   // | || [WT] T3_FLIP    ||
#endif /* OMNI_T3_FLIP_DIR */                                                                                        // | || [B.1.1] END_FL  ||
#ifndef OMNI_T3_IS_FLUX                                                                                              // | || [B.1.1] IF_FX   ||
/** @brief Non-zero when 3-bit [d | b1 b0] packet carries Flux/Zero (000 or 100). */                                 // | || [B.1.1] DOC_FX  ||
#define OMNI_T3_IS_FLUX(t3) (OMNI_T3_RAIL(t3) == OMNI_RAIL_ZERO)                                                     // | || [WT] T3_FLUX    ||
#endif /* OMNI_T3_IS_FLUX */                                                                                         // | || [B.1.1] END_FX  ||
#ifndef OMNI_T3_IS_NULL                                                                                              // | || [B.1.1] IF_NL   ||
/** @brief Non-zero when 3-bit [d | b1 b0] packet carries NULL contradiction (011 or 111). */                        // | || [B.1.1] DOC_NL  ||
#define OMNI_T3_IS_NULL(t3) (OMNI_T3_RAIL(t3) == OMNI_RAIL_NULL)                                                     // | || [WT] T3_NULL    ||
#endif /* OMNI_T3_IS_NULL */                                                                                         // | || [B.1.1] END_NL  ||
// || | ---[ B.1.2: Branchless Dual-Rail Polarity Negation, Signed Decode & Packet Validity ]-------------------------- | || [B.1.2] POL_FN  ||
/** @brief Negate 2-bit rail (0->0,+1<->-1); NULL(3) or >3 traps fail-closed to OMNI_RAIL_NULL. */                   // | || [B.1.2] DOC_NG  ||
OMNI_NODISCARD static inline unsigned int omni_rail_negate(unsigned int rail) OMNI_NOEXCEPT {                        // | || [B.1.2] FN_NG   ||
  const unsigned int bit = (unsigned int)OMNI_DIR_MASK;                                                              // | || [B.1.2] NG_BIT  ||
  if (rail >= (unsigned int)OMNI_RAIL_NULL) {                                                                        // | || [B.1.2] NG_TRAP ||
    return (unsigned int)OMNI_RAIL_NULL;                                                                             // | || [B.1.2] NG_NULL ||
  }                                                                                                                  // | || [B.1.2] NG_END  ||
  return ((rail & bit) << bit) | ((rail >> bit) & bit);                                                            // ==| || [B.1.2] NG_RET  ||
}                                                                                                                    // | || [B.1.2] END_NG  ||
/** @brief Decode valid 2-bit rail (0..2) into signed int8_t {0,+1,-1}; NULL/>2 fails cleanly. */                    // | || [B.1.2] DOC_I8  ||
OMNI_NODISCARD static inline bool omni_rail_to_i8(                                                                   // | || [B.1.2] FN_I8   ||
    unsigned int rail,                                                                                               // | || [B.1.2] I8_P1   ||
    int8_t *OMNI_RESTRICT out_trit) OMNI_NOEXCEPT {                                                                  // | || [B.1.2] I8_P2   ||
  const unsigned int bit = (unsigned int)OMNI_DIR_MASK;                                                              // | || [B.1.2] I8_BIT  ||
  if ((out_trit == OMNI_NULL) || (rail >= (unsigned int)OMNI_RAIL_NULL)) {                                           // | || [B.1.2] I8_CHK  ||
    return false;                                                                                                    // | || [B.1.2] I8_BAD  ||
  }                                                                                                                  // | || [B.1.2] I8_END  ||
  *out_trit = (int8_t)((int)(rail & bit) - (int)((rail >> bit) & bit));                                              // | || [B.1.2] I8_SET  ||
  return true;                                                                                                     // ==| || [B.1.2] I8_OK   ||
}                                                                                                                    // | || [B.1.2] END_I8  ||
/** @brief Negate 2-bit rail in [d|b1 b0] keeping d; t3 > 7 traps fail-closed to NULL_REV (7). */                    // | || [B.1.2] DOC_TN  ||
OMNI_NODISCARD static inline unsigned int omni_t3_negate_rail(unsigned int t3) OMNI_NOEXCEPT {                       // | || [B.1.2] FN_TN   ||
  if (t3 > (unsigned int)OMNI_T3_MASK) {                                                                             // | || [B.1.2] TN_TRAP ||
    return (unsigned int)OMNI_T3_NULL_REV;                                                                           // | || [B.1.2] TN_NULL ||
  }                                                                                                                  // | || [B.1.2] TN_END  ||
  return OMNI_T3_MAKE(OMNI_T3_DIR(t3), omni_rail_negate(OMNI_T3_RAIL(t3)));                                        // ==| || [B.1.2] TN_RET  ||
}                                                                                                                    // | || [B.1.2] END_TN  ||
/** @brief Return true iff t3 fits in 0..7 and carries a non-NULL ternary rail (0/+1/-1). */                         // | || [B.1.2] DOC_TV  ||
OMNI_NODISCARD static inline bool omni_t3_is_valid(unsigned int t3) OMNI_NOEXCEPT {                                  // | || [B.1.2] FN_TV   ||
  return (t3 <= (unsigned int)OMNI_T3_MASK) && !OMNI_T3_IS_NULL(t3);                                               // ==| || [B.1.2] TV_RET  ||
}                                                                                                                    // | || [B.1.2] END_TV  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 8 = 5 + 3 Byte Codec & Working-Tier Lift Policy Resolver | Z=0 CODEC & POLICY ]-------------+ || [B.2] PACK_POL  ||
// || | DOC: WHAT - Lowers zero-literal 8=5+3 macros & sentinel check (B.2.1); resolves 8B policy cards (B.2.2).        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods triad.h 4-Signal Quad: disarmed 0x08 NULL_TRAP halts (-2) & faults never mutate sinks.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 routes 8=5+3 via bits.h EXTRACT/INSERT_U8; B.2.2 validates before OMNI_RESTRICT writes.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Zero-UB bits.h-Backed 8 = 5 + 3 Pack/Unpack Macros & Spare Sentinel Predicate ]-------------------- | || [B.2.1] P53_MAC ||
#ifndef OMNI_UNPACK_5_3_LO5                                                                                          // | || [B.2.1] IF_UL5  ||
/** @brief Unpack lower 5-bit datum (0..31) via bits.h zero-UB bitfield extract. */                                  // | || [B.2.1] DOC_UL5 ||
#define OMNI_UNPACK_5_3_LO5(b) OMNI_TL_EXT8_((b), 0U, OMNI_TRYTE_TRITS)                                              // | || [WT] UNPK_LO5   ||
#endif /* OMNI_UNPACK_5_3_LO5 */                                                                                     // | || [B.2.1] END_UL5 ||
#ifndef OMNI_UNPACK_5_3_HI3                                                                                          // | || [B.2.1] IF_UH3  ||
/** @brief Unpack upper 3-bit [d | b1 b0] directional tag (0..7) via bits.h zero-UB extract. */                      // | || [B.2.1] DOC_UH3 ||
#define OMNI_UNPACK_5_3_HI3(b) OMNI_TL_EXT8_((b), OMNI_PACK_5_3_HI_SHIFT, OMNI_TRYTE_TAIL_BITS)                      // | || [WT] UNPK_HI3   ||
#endif /* OMNI_UNPACK_5_3_HI3 */                                                                                     // | || [B.2.1] END_UH3 ||
/** @brief Internal short alias for low-5 unpack used inside OMNI_PACK_5_3 under 100 columns. */                     // | || [B.2.1] DOC_PL  ||
#define OMNI_TL_P53_L_(l) OMNI_UNPACK_5_3_LO5(l)                                                                     // | || [B.2.1] P53_L   ||
/** @brief Internal short alias for high-3 bit offset used inside OMNI_PACK_5_3 under 100 cols. */                   // | || [B.2.1] DOC_PS  ||
#define OMNI_TL_P53_S_ OMNI_PACK_5_3_HI_SHIFT                                                                        // | || [B.2.1] P53_S   ||
/** @brief Internal short alias for high-3 bit width used inside OMNI_PACK_5_3 under 100 cols. */                    // | || [B.2.1] DOC_PW  ||
#define OMNI_TL_P53_W_ OMNI_TRYTE_TAIL_BITS                                                                          // | || [B.2.1] P53_W   ||
#ifndef OMNI_PACK_5_3                                                                                                // | || [B.2.1] IF_P53  ||
/** @brief Pack low 5-bit datum (0..31) and high 3-bit [d | b1 b0] tag via bits.h zero-UB insert. */                 // | || [B.2.1] DOC_P53 ||
#define OMNI_PACK_5_3(l, h) OMNI_TL_INS8_(OMNI_TL_P53_L_(l), (h), OMNI_TL_P53_S_, OMNI_TL_P53_W_)                    // | || [WT] PACK_5_3   ||
#endif /* OMNI_PACK_5_3 */                                                                                           // | || [B.2.1] END_P53 ||
/** @brief Return true iff byte_val lies in the 13-state Tryte5 spare sentinel band (243..255). */                   // | || [B.2.1] DOC_SNT ||
OMNI_NODISCARD static inline bool omni_byte_is_tryte_sentinel(uint8_t byte_val) OMNI_NOEXCEPT {                      // | || [B.2.1] FN_SNT  ||
  return byte_val >= (uint8_t)OMNI_TRYTE_SENTINEL_FLOOR;                                                           // ==| || [B.2.1] SNT_RET ||
}                                                                                                                    // | || [B.2.1] END_SNT ||
// || | ---[ B.2.2: Stack-Only 8B Trit-Lift Policy Validator & Validate-Before-Write Resolver ]------------------------ | || [B.2.2] RESOLVE ||
/** @brief Validate 8B lift policy card: +1 PROCEED, -1 ROLLBACK (skew/cap), -2 HALT (no trap). */                   // | || [B.2.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [B.2.2] RET_VAL ||
omni_trit_lift_validate_cfg(const omnicode_trit_lift_cfg_t *cfg) OMNI_NOEXCEPT {                                     // | || [B.2.2] FN_VAL  ||
  unsigned int mmask;                                                                                                // | || [B.2.2] VAR_MM  ||
  unsigned int trap_bit;                                                                                             // | || [B.2.2] VAR_TB  ||
  bool healthy;                                                                                                      // | || [B.2.2] VAR_HL  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_TRIT_LIFT_ROLLBACK);                                                          // | || [B.2.2] NUL_THW ||
  mmask = (unsigned int)cfg->mode_mask;                                                                              // | || [B.2.2] GET_MM  ||
  trap_bit = (unsigned int)OMNI_TRIT_LIFT_MODE_NULL_TRAP;                                                            // | || [B.2.2] GET_TB  ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_TRIT_LIFT_VOID_REV32)                              // | || [B.2.2] HL_1    ||
      && (cfg->lo5_cap != 0U) && (cfg->lo5_cap != OMNI_TRIT_LIFT_VOID_U16)                                           // | || [B.2.2] HL_2    ||
      && (cfg->mode_mask != 0U) && (cfg->mode_mask != OMNI_TRIT_LIFT_VOID_U16)                                       // | || [B.2.2] HL_3    ||
      && ((mmask & trap_bit) != 0U);                                                                                 // | || [B.2.2] HL_4    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_TRIT_LIFT_HALT);                                                                  // | || [B.2.2] HLT_GT  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.2] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_TRIT_LIFT_INTERFACE_REV)                                                   // | || [B.2.2] REV_CHK ||
          || (cfg->lo5_cap < (uint16_t)OMNI_TRIT_LIFT_MIN_LO5)                                                       // | || [B.2.2] MIN_CHK ||
          || (cfg->lo5_cap > (uint16_t)OMNI_TRIT_LIFT_MAX_LO5)                                                       // | || [B.2.2] MAX_CHK ||
          || (mmask > (unsigned int)OMNI_TRIT_LIFT_MODE_ALL),                                                        // | || [B.2.2] MM_CHK  ||
      OMNI_TRIT_LIFT_ROLLBACK);                                                                                      // | || [B.2.2] BAD_THW ||
  return OMNI_TRIT_LIFT_PROCEED;                                                                                   // ==| || [B.2.2] OK_RET  ||
}                                                                                                                    // | || [B.2.2] END_VAL ||
/**
 * @brief Resolve Leaf 5 lift policy card with explicit caller provenance into stack sinks.
 * @param[in] raw_cfg Optional caller policy card (OMNI_NULL selects Block 2 fallback/config).
 * @param[in] caller_src Provenance tag (0..3) stamped verbatim when raw_cfg is non-NULL.
 * @param[out] out_cfg Non-null, non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for 2-bit provenance (0..3).
 * @return PROCEED (+1) full 0x0F suite & ideal lo5, AWAIT (0) fallback/narrowed, -1, or -2.
 */                                                                                                                  // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status omni_trit_lift_resolve_cfg_from(                         // | || [B.2.2] FN_RF1  ||
    const omnicode_trit_lift_cfg_t *raw_cfg,                                                                         // | || [B.2.2] PF_RAW  ||
    omnicode_trit_lift_source_t caller_src,                                                                          // | || [B.2.2] PF_CSR  ||
    omnicode_trit_lift_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.2.2] PF_OUT  ||
    omnicode_trit_lift_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.2] PF_SRC  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FNF_BDY ||
  const omnicode_trit_lift_cfg_t def_cfg = OMNI_TRIT_LIFT_DEFAULT_CFG;                                               // | || [B.2.2] DEF_CFG ||
  const bool injected = (OMNI_TRIT_LIFT_CFG_INJECTED > 0);                                                           // | || [B.2.2] INJ_FLG ||
  const unsigned int full_m = (unsigned int)OMNI_TRIT_LIFT_MODE_ALL;                                                 // | || [B.2.2] FULL_M  ||
  enum omnicode_trit_lift_status v_st;                                                                               // | || [B.2.2] VAR_VST ||
  omnicode_trit_lift_source_t eff_src;                                                                               // | || [B.2.2] EFF_SRC ||
  unsigned int req_m;                                                                                                // | || [B.2.2] VAR_RM  ||
  bool ideal_ok;                                                                                                     // | || [B.2.2] VAR_IDL ||
  if ((out_cfg == OMNI_NULL) || !omni_trit_lift_source_is_valid(caller_src)) {                                       // | || [B.2.2] SINK_IF ||
    OMNI_TRIPWIRE_GATE(                                                                                              // | || [B.2.2] SNK_W1  ||
        (raw_cfg == OMNI_NULL) || (omni_trit_lift_validate_cfg(raw_cfg) != OMNI_TRIT_LIFT_HALT),                     // | || [B.2.2] SNK_W2  ||
        OMNI_TRIT_LIFT_HALT);                                                                                        // | || [B.2.2] SNK_W3  ||
    return OMNI_TRIT_LIFT_ROLLBACK;                                                                                  // | || [B.2.2] SINK_RB ||
  }                                                                                                                  // | || [B.2.2] SINK_EN ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.2] FLB_IF  ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.2] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] FLB_SR1 ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_TRIT_LIFT_SRC_CONFIG, OMNI_TRIT_LIFT_SRC_FALLBACK);                    // | || [B.2.2] FLB_SR2 ||
    }                                                                                                                // | || [B.2.2] FLB_SR3 ||
    return OMNI_TRIT_LIFT_AWAIT;                                                                                   // ==| || [B.2.2] FLB_AWT ||
  }                                                                                                                  // | || [B.2.2] FLB_EN  ||
  v_st = omni_trit_lift_validate_cfg(raw_cfg);                                                                       // | || [B.2.2] RUN_VAL ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_TRIT_LIFT_HALT, OMNI_TRIT_LIFT_HALT);                                              // | || [B.2.2] VAL_HLT ||
  OMNI_THROW_IF(v_st != OMNI_TRIT_LIFT_PROCEED, v_st);                                                               // | || [B.2.2] VAL_THW ||
  req_m = (unsigned int)raw_cfg->mode_mask;                                                                          // | || [B.2.2] GET_RM  ||
  OMNI_THROW_IF(req_m > full_m, OMNI_TRIT_LIFT_ROLLBACK);                                                            // | || [B.2.2] OVR_M   ||
  eff_src = omni_trit_lift_source_is_fallback(caller_src)                                                            // | || [B.2.2] NRM_SR1 ||
      ? OMNI_TRIT_LIFT_SRC_DATA : caller_src;                                                                        // | || [B.2.2] NRM_SR2 ||
  *out_cfg = *raw_cfg;                                                                                               // | || [B.2.2] WRT_CFG ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.2.2] SRC_IF  ||
    *out_src = eff_src;                                                                                              // | || [B.2.2] SRC_DAT ||
  }                                                                                                                  // | || [B.2.2] SRC_EN  ||
  if (omni_trit_lift_source_has_config(eff_src)) {                                                                   // | || [B.2.2] CFG_IF  ||
    return OMNI_TRIT_LIFT_AWAIT;                                                                                     // | || [B.2.2] CFG_AWT ||
  }                                                                                                                  // | || [B.2.2] CFG_EN  ||
  ideal_ok = (raw_cfg->lo5_cap >= (uint16_t)OMNI_TRIT_LIFT_IDEAL_LO5);                                               // | || [B.2.2] CHK_IDL ||
  OMNI_CLEAR_IF(ideal_ok && (req_m == full_m), OMNI_TRIT_LIFT_PROCEED);                                              // | || [B.2.2] CLR_OUT ||
  return OMNI_TRIT_LIFT_AWAIT;                                                                                     // ==| || [B.2.2] T4_AWT  ||
}                                                                                                                    // | || [B.2.2] END_RSF ||
/**
 * @brief Resolve Leaf 5 Working-Tier lift policy card & provenance atomically into stack sinks.
 * @param[in] raw_cfg Optional caller policy card (OMNI_NULL selects Block 2 fallback rung).
 * @param[out] out_cfg Non-null, non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for fallback/config/data provenance.
 * @return PROCEED (+1) full 0x0F suite & ideal lo5, AWAIT (0) fallback/narrowed, -1, or -2.
 */                                                                                                                  // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status omni_trit_lift_resolve_cfg(                              // | || [B.2.2] FN_RES1 ||
    const omnicode_trit_lift_cfg_t *raw_cfg,                                                                         // | || [B.2.2] P_RAW   ||
    omnicode_trit_lift_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.2.2] P_OUT   ||
    omnicode_trit_lift_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_BODY ||
  return omni_trit_lift_resolve_cfg_from(raw_cfg, OMNI_TRIT_LIFT_SRC_DATA, out_cfg, out_src);                      // ==| || [B.2.2] RES_DL  ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Monotone T4 Meet, Checked 5+3 Pack & Protocol Selector | Z=0 DISPATCH SURFACE ]---------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Exposes monotone t4_meet, eval_t3, capability-checked pack53 & pure protocol_status selector.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces all 4 mode lanes (FWD, REV, PACK53, NULL_TRAP) & lo5_cap without mutating caller sinks.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.1/B.2 codecs & resolver into pure stack-only inline gates for Block 4..Floor 7.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet Semilattice, T3 Evaluator, Checked 5+3 Pack & Pure Protocol Selector ]--------------------- | || [B.3.1] SELECT  ||
/** @brief Combine two T4 lift states via meet-semilattice (-2 < -1 < 0 < +1). */                                    // | || [B.3.1] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status omni_trit_lift_t4_meet(                                  // | || [B.3.1] FN_MET  ||
    enum omnicode_trit_lift_status a,                                                                                // | || [B.3.1] MET_P1  ||
    enum omnicode_trit_lift_status b) OMNI_NOEXCEPT {                                                                // | || [B.3.1] MET_P2  ||
  if (((int)a <= (int)OMNI_TRIT_LIFT_HALT) || ((int)b <= (int)OMNI_TRIT_LIFT_HALT)) {                                // | || [B.3.1] MT_HLT  ||
    return OMNI_TRIT_LIFT_HALT;                                                                                      // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_TRIT_LIFT_ROLLBACK) || ((int)b == (int)OMNI_TRIT_LIFT_ROLLBACK)) {                        // | || [B.3.1] MT_RBK  ||
    return OMNI_TRIT_LIFT_ROLLBACK;                                                                                  // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_TRIT_LIFT_AWAIT) || ((int)b == (int)OMNI_TRIT_LIFT_AWAIT)) {                              // | || [B.3.1] MT_AWT  ||
    return OMNI_TRIT_LIFT_AWAIT;                                                                                     // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_TRIT_LIFT_PROCEED;                                                                                   // ==| || [B.3.1] MET_MIN ||
}                                                                                                                    // | || [B.3.1] END_MET ||
/** @brief Classify [d|b1 b0] packet: +1 FWD +/-1, 0 REV/Flux, -1 NULL rail or >7. */                                // | || [B.3.1] DOC_EVL ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [B.3.1] RET_EVL ||
omni_trit_lift_eval_t3(unsigned int t3) OMNI_NOEXCEPT {                                                              // | || [B.3.1] FN_EVL  ||
  OMNI_THROW_IF(!omni_t3_is_valid(t3), OMNI_TRIT_LIFT_ROLLBACK);                                                     // | || [B.3.1] EVL_THW ||
  OMNI_CLEAR_IF((OMNI_T3_DIR(t3) == OMNI_DIR_FWD) && !OMNI_T3_IS_FLUX(t3), OMNI_TRIT_LIFT_PROCEED);                  // | || [B.3.1] EVL_CLR ||
  return OMNI_TRIT_LIFT_AWAIT;                                                                                     // ==| || [B.3.1] EVL_AWT ||
}                                                                                                                    // | || [B.3.1] END_EVL ||
/** @brief Pack 5+3 byte through policy lanes (FWD/REV/PACK53/NULL_TRAP) & lo5_cap safely. */                        // | || [B.3.1] DOC_PKC ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status omni_trit_lift_pack53_checked(                           // | || [B.3.1] FN_PKC  ||
    uint8_t lo5,                                                                                                     // | || [B.3.1] PKC_P1  ||
    uint8_t hi3,                                                                                                     // | || [B.3.1] PKC_P2  ||
    const omnicode_trit_lift_cfg_t *cfg,                                                                             // | || [B.3.1] PKC_P3  ||
    uint8_t *OMNI_RESTRICT out_byte) OMNI_NOEXCEPT {                                                                 // | || [B.3.1] PKC_P4  ||
  omnicode_trit_lift_cfg_t pol;                                                                                      // | || [B.3.1] PKC_POL ||
  omnicode_trit_lift_source_t src;                                                                                   // | || [B.3.1] PKC_SRC ||
  enum omnicode_trit_lift_status cfg_st;                                                                             // | || [B.3.1] PKC_CST ||
  enum omnicode_trit_lift_status t3_st;                                                                              // | || [B.3.1] PKC_TST ||
  enum omnicode_trit_lift_status gate_st;                                                                            // | || [B.3.1] PKC_GST ||
  unsigned int need_lanes;                                                                                           // | || [B.3.1] PKC_LNS ||
  cfg_st = omni_trit_lift_resolve_cfg(cfg, &pol, &src);                                                              // | || [B.3.1] PKC_RES ||
  OMNI_TRIPWIRE_GATE(cfg_st != OMNI_TRIT_LIFT_HALT, OMNI_TRIT_LIFT_HALT);                                            // | || [B.3.1] PKC_HLT ||
  OMNI_THROW_IF(cfg_st < OMNI_TRIT_LIFT_AWAIT, cfg_st);                                                              // | || [B.3.1] PKC_CRB ||
  OMNI_THROW_IF(out_byte == OMNI_NULL, OMNI_TRIT_LIFT_ROLLBACK);                                                     // | || [B.3.1] PKC_NUL ||
  t3_st = omni_trit_lift_eval_t3((unsigned int)hi3);                                                                 // | || [B.3.1] PKC_EVL ||
  OMNI_THROW_IF(t3_st < OMNI_TRIT_LIFT_AWAIT, t3_st);                                                                // | || [B.3.1] PKC_TRB ||
  need_lanes = (unsigned int)OMNI_TRIT_LIFT_MODE_PACK53                                                              // | || [B.3.1] PKC_LN1 ||
      | OMNI_CATCH_OR(OMNI_T3_DIR(hi3) == OMNI_DIR_FWD,                                                              // | || [B.3.1] PKC_LN2 ||
          (unsigned int)OMNI_TRIT_LIFT_MODE_FWD, (unsigned int)OMNI_TRIT_LIFT_MODE_REV);                             // | || [B.3.1] PKC_LN3 ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.1] PKC_CK1 ||
      (((unsigned int)pol.mode_mask & need_lanes) != need_lanes) || ((uint16_t)lo5 > pol.lo5_cap),                   // | || [B.3.1] PKC_CK2 ||
      OMNI_TRIT_LIFT_ROLLBACK);                                                                                      // | || [B.3.1] PKC_CK3 ||
  *out_byte = (uint8_t)OMNI_PACK_5_3(lo5, hi3);                                                                      // | || [B.3.1] PKC_WRT ||
  gate_st = OMNI_CATCH_OR(                                                                                           // | || [B.3.1] PKC_GT1 ||
      (cfg == OMNI_NULL) && (OMNI_TRIT_LIFT_CFG_INJECTED == 0), OMNI_TRIT_LIFT_PROCEED, cfg_st);                     // | || [B.3.1] PKC_GT2 ||
  return omni_trit_lift_t4_meet(gate_st, t3_st);                                                                   // ==| || [B.3.1] PKC_RET ||
}                                                                                                                    // | || [B.3.1] END_PKC ||
/** @brief Evaluate pure quad-state T4 lift status (+1/0/-1/-2) over optional policy cfg card. */                    // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [B.3.1] RET_PRO ||
omni_trit_lift_protocol_status(const omnicode_trit_lift_cfg_t *cfg) OMNI_NOEXCEPT {                                  // | || [B.3.1] FN_PRO  ||
  omnicode_trit_lift_cfg_t resolved;                                                                                 // | || [B.3.1] CFG_LOC ||
  omnicode_trit_lift_source_t src;                                                                                   // | || [B.3.1] SRC_LOC ||
  return omni_trit_lift_resolve_cfg(cfg, &resolved, &src);                                                         // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Turns forward/reverse ternary signals and 5-bit values into clean bytes while stopping : || [B.4] HUMAN     ||
// ||   :   NULL faults or out-of-range values before touching caller memory.                                           : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space lowering zero-literal [d|b1 b0] & 8=5+3 macros, fail-closed: || [B.4] ENGINE    ||
// ||   :   polarity negate/decode, atomic OMNI_RESTRICT policy resolver & 4-lane pack53_checked over bits.h (0xAF).    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Trit-Lift 4x4 Bench      | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Trit-Lift 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 5 T4 bench (domain=prelude | subsystems=3).  | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass   : 9 OMNI_STATIC_ASSERT pins & sec1_always_pass (0x2F indep of 0x10/0x40).   | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] Never Fail    : Fault-inversion (-1 rollback vs -2 no-trap), 2x4 sweep & self_audit().    | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    Live Relations: OMNI_TRIPWIRE & triad_gate check lift provenance & 5+3 pack (+1/0/-1/-2). | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up    : lo5/sentinel edges, t4_meet laws, Floor 0/2 seams & DAR_MAP table.        | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet   : CPI-<->-SI transducers, macro_clarity(), audit_verdict() & Proof Sheet.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      WHY/Contract  : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).      | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI, 243+13=256 & NULL_TRAP Pins) | Z=0 ALWAYS_PASS ]---------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 zero-cost OMNI_STATIC_ASSERT calipers + sec1_always_pass() over 0x2F baton & 0x08 NULL_TRAP.| || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken Rev 5, 5+3=8, 243+13=256, disarmed NULL_TRAP, or Leaf 0..4A fracture halts at t0.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 lowers across C99..C23 & C++11..23; A.1.2 checks 0x2F (no order/bytes) to keep 0xAF DAG pure. | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (9 static pins + Leaf 0..4A batons + 0x08 NULL_TRAP) | 0=AWAIT (O.4.1 injected hold)    | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (lo5 corridor ordering skew) | NULL=HALT (Leaf 0..4A unready, Rev 5 or no NULL_TRAP)   | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time Rev 5, Tryte5, [d|b1 b0], Mode, Baton, POD & Twin-Rail Lattice Calipers ]-------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] REV_OPN ||
    (OMNI_TRIT_LIFT_INTERFACE_REV == OMNI_U_CONST(5))                                                                // | || [A.1.1] REV_A   ||
        && (OMNI_PRELUDE_TRIT_LIFT_REV == OMNI_U_CONST(5)),                                                          // | || [A.1.1] REV_B   ||
    prelude_trit_lift_rev_pin, "Floor 0 Leaf 5 trit_lift must preserve Rev 5 ABI parity"                             // | || [A.1.1] REV_MSG ||
);                                                                                                                 // ==| || [A.1.1] REV_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] B53_OPN ||
    ((OMNI_TRYTE_TRITS + OMNI_TRYTE_TAIL_BITS) == OMNI_PRELUDE_BYTE_BITS)                                            // | || [A.1.1] B53_A   ||
        && (OMNI_PACK_5_3_HI_SHIFT == OMNI_TRYTE_TRITS)                                                              // | || [A.1.1] B53_B   ||
        && (OMNI_TRYTE_LOW5_MAX == OMNI_U_CONST(31)),                                                                // | || [A.1.1] B53_C   ||
    prelude_trit_byte_5_3_pin, "8-bit byte must decompose cleanly into 5 low trits plus 3 tail bits"                 // | || [A.1.1] B53_MSG ||
);                                                                                                                 // ==| || [A.1.1] B53_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CAP_OPN ||
    ((OMNI_TRYTE_STATES + OMNI_TRYTE_SPARE_STATES) == OMNI_BYTE_STATES)                                              // | || [A.1.1] CAP_A   ||
        && ((OMNI_TRYTE_MAX_PAYLOAD + OMNI_U_CONST(1)) == OMNI_TRYTE_SENTINEL_FLOOR)                                 // | || [A.1.1] CAP_B   ||
        && (OMNI_TRYTE_SENTINEL_CEIL == OMNI_U_CONST(255)),                                                          // | || [A.1.1] CAP_C   ||
    prelude_trit_tryte_cap_pin, "Tryte5 243 data + 13 spare sentinels (0xF3..0xFF) must equal 256"                   // | || [A.1.1] CAP_MSG ||
);                                                                                                                 // ==| || [A.1.1] CAP_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] T3_OPN  ||
    (OMNI_T3_MAKE(OMNI_DIR_FWD, OMNI_RAIL_ZERO) == OMNI_T3_ZERO_FWD)                                                 // | || [A.1.1] T3_A    ||
        && (OMNI_T3_MAKE(OMNI_DIR_REV, OMNI_RAIL_ZERO) == OMNI_T3_ZERO_REV)                                          // | || [A.1.1] T3_B    ||
        && (OMNI_T3_MAKE(OMNI_DIR_FWD, OMNI_RAIL_NULL) == OMNI_T3_NULL_FWD)                                          // | || [A.1.1] T3_C    ||
        && (OMNI_T3_MAKE(OMNI_DIR_REV, OMNI_RAIL_NULL) == OMNI_T3_NULL_REV)                                          // | || [A.1.1] T3_D    ||
        && (OMNI_DIR_BITS == OMNI_U_CONST(1)),                                                                       // | || [A.1.1] T3_E    ||
    prelude_trit_t3_dir_pin, "Working-Tier [d|b1 b0] 000/100=0 & 011/111=NULL identities must hold"                  // | || [A.1.1] T3_MSG  ||
);                                                                                                                 // ==| || [A.1.1] T3_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] MOD_OPN ||
    (OMNI_TRIT_LIFT_MODE_FWD == OMNI_U_CONST(1)) && (OMNI_TRIT_LIFT_MODE_REV == OMNI_U_CONST(2))                     // | || [A.1.1] MOD_A   ||
        && (OMNI_TRIT_LIFT_MODE_PACK53 == OMNI_U_CONST(4))                                                           // | || [A.1.1] MOD_B   ||
        && (OMNI_TRIT_LIFT_MODE_NULL_TRAP == OMNI_U_CONST(8))                                                        // | || [A.1.1] MOD_C   ||
        && ((OMNI_TRIT_LIFT_DEF_MODE & OMNI_TRIT_LIFT_MODE_NULL_TRAP) != OMNI_U_CONST(0)),                           // | || [A.1.1] MOD_D   ||
    prelude_trit_modes_pin, "Lift mode bits 0x01..0x08 and mandatory 0x08 NULL_TRAP must hold"                       // | || [A.1.1] MOD_MSG ||
);                                                                                                                 // ==| || [A.1.1] MOD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] COR_OPN ||
    (OMNI_TRIT_LIFT_LO5_ABS_MIN <= OMNI_TRIT_LIFT_MIN_LO5)                                                           // | || [A.1.1] COR_A   ||
        && (OMNI_TRIT_LIFT_MIN_LO5 <= OMNI_TRIT_LIFT_IDEAL_LO5)                                                      // | || [A.1.1] COR_B   ||
        && (OMNI_TRIT_LIFT_IDEAL_LO5 <= OMNI_TRIT_LIFT_MAX_LO5)                                                      // | || [A.1.1] COR_C   ||
        && (OMNI_TRIT_LIFT_MAX_LO5 <= OMNI_TRYTE_LOW5_MAX),                                                          // | || [A.1.1] COR_D   ||
    prelude_trit_corridor_pin, "Low-5 corridor 1 <= MIN_LO5 <= IDEAL_LO5 <= MAX_LO5 <= 31 must hold"                 // | || [A.1.1] COR_MSG ||
);                                                                                                                 // ==| || [A.1.1] COR_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] POD_OPN ||
    (OMNI_TRIT_LIFT_BATON_BIT == OMNI_U_CONST(128))                                                                  // | || [A.1.1] POD_A   ||
        && (OMNI_TRIT_LIFT_UPSTREAM_MASK == OMNI_U_CONST(47))                                                        // | || [A.1.1] POD_B   ||
        && (OMNI_TRIT_LIFT_CUMULATIVE_MASK == OMNI_U_CONST(175))                                                     // | || [A.1.1] POD_C   ||
        && (sizeof(omnicode_trit_lift_cfg_t) == OMNI_TRIT_LIFT_CFG_BYTES)                                            // | || [A.1.1] POD_D   ||
        && (sizeof(omnicode_trit_lift_flight_card_t) == OMNI_TRIT_LIFT_FLIGHT_CARD_BYTES),                           // | || [A.1.1] POD_E   ||
    trit_lift_pod_baton_pin, "Leaf 5 baton 0x80 over 0x2F=0xAF and 8B/20B POD sizes must hold"                       // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_TRIT_LIFT_HALT == -2) && (OMNI_TRIT_LIFT_ROLLBACK == -1)                                                   // | || [A.1.1] SI_NEG  ||
        && (OMNI_TRIT_LIFT_AWAIT == 0) && (OMNI_TRIT_LIFT_PROCEED == 1)                                              // | || [A.1.1] SI_POS  ||
        && (OMNI_TRIT_LIFT_SRC_FALLBACK == 0) && (OMNI_TRIT_LIFT_SRC_CONFIG == 1)                                    // | || [A.1.1] SI_SR0  ||
        && (OMNI_TRIT_LIFT_SRC_DATA == 2) && (OMNI_TRIT_LIFT_SRC_CONFIG_DATA == 3),                                  // | || [A.1.1] SI_SR1  ||
    prelude_trit_si_lattice_pin,                                                                                     // | || [A.1.1] SI_ID   ||
    "-SI T4 lattice (-2..+1) and 2-bit provenance (0..3) must stay pinned"                                           // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_TRIT_LIFT_CPI_TRIP == -2) && (OMNI_TRIT_LIFT_CPI_THROW == -1)                                              // | || [A.1.1] CPI_NEG ||
        && (OMNI_TRIT_LIFT_CPI_CATCH == 0) && (OMNI_TRIT_LIFT_CPI_CLEAR == 1),                                       // | || [A.1.1] CPI_POS ||
    prelude_trit_cpi_lattice_pin, "CPI- quad lattice order (-2 < -1 < 0 < +1) must stay pinned"                      // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
// || | ---[ A.1.2: Section 1 Always-Pass Intake & Upstream Leaf 0..4A Baton Evaluator (0xAF Branch) ]----------------- | || [A.1.2] SEC1_EV ||
/** @brief Check Section 1 Leaf 5 health, 0x2F batons (no order/bytes) & 0x08 NULL_TRAP. @return. */                 // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [A.1.2] RET_S1  ||
omni_trit_lift_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                         // | || [A.1.2] FN_S1   ||
  const uint32_t rev = (uint32_t)OMNI_PRELUDE_TRIT_LIFT_REV;                                                         // | || [A.1.2] S1_REV  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [A.1.2] S1_DIA  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [A.1.2] S1_ATR  ||
  const uint32_t trd_seal = (uint32_t)OMNI_PRELUDE_TRIAD_SEALED;                                                     // | || [A.1.2] S1_TRD  ||
  const uint32_t wid_seal = (uint32_t)OMNI_PRELUDE_WIDTH_SEALED;                                                     // | || [A.1.2] S1_WID  ||
  const uint32_t bit_seal = (uint32_t)OMNI_PRELUDE_BITS_SEALED;                                                      // | || [A.1.2] S1_BIT  ||
  const uint16_t l_min = (uint16_t)OMNI_TRIT_LIFT_MIN_LO5;                                                           // | || [A.1.2] S1_LMN  ||
  const uint16_t l_idl = (uint16_t)OMNI_TRIT_LIFT_IDEAL_LO5;                                                         // | || [A.1.2] S1_LID  ||
  const uint16_t l_max = (uint16_t)OMNI_TRIT_LIFT_MAX_LO5;                                                           // | || [A.1.2] S1_LMX  ||
  const unsigned int def_m = (unsigned int)OMNI_TRIT_LIFT_DEF_MODE;                                                  // | || [A.1.2] S1_DFM  ||
  const unsigned int ntr_b = (unsigned int)OMNI_TRIT_LIFT_MODE_NULL_TRAP;                                            // | || [A.1.2] S1_NTR  ||
  const bool injected = (OMNI_TRIT_LIFT_CFG_INJECTED > 0);                                                           // | || [A.1.2] S1_INJ  ||
  const bool base_ok = (dia_seal != 0U) && (atr_seal != 0U) && (trd_seal != 0U)                                      // | || [A.1.2] S1_BS1  ||
      && (wid_seal != 0U) && (bit_seal != 0U) && (rev == (uint32_t)OMNI_TRIT_LIFT_AXIOM_REV)                         // | || [A.1.2] S1_BS4  ||
      && ((def_m & ntr_b) != 0U);                                                                                    // | || [A.1.2] S1_BS5  ||
  const bool ord_bad = (l_min > l_idl) || (l_idl > l_max)                                                            // | || [A.1.2] S1_ORD1 ||
      || (def_m > (unsigned int)OMNI_TRIT_LIFT_MODE_ALL);                                                            // | || [A.1.2] S1_ORD2 ||
  OMNI_TRIPWIRE_GATE(base_ok, OMNI_TRIT_LIFT_HALT);                                                                  // | || [A.1.2] S1_HLT  ||
  OMNI_THROW_IF(ord_bad, OMNI_TRIT_LIFT_ROLLBACK);                                                                   // | || [A.1.2] S1_RBK  ||
  OMNI_CLEAR_IF(!injected || allow_injected_proceed, OMNI_TRIT_LIFT_PROCEED);                                        // | || [A.1.2] S1_CLR  ||
  return OMNI_TRIT_LIFT_AWAIT;                                                                                     // ==| || [A.1.2] S1_AWT  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, 2x4 Sweep & 4-Lane Audit) | Z=0 NEVER_FAIL ]-------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void/no-trap/poison (-2) & null/rev/over-lo5/lanes (-1) + sweeps all 8 [d|b1 b0] codes.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves disarming 0x08 NULL_TRAP halts, out-of-range rails trap NULL & faults never mutate sinks.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only sec2_never_fail(), self_audit() & legacy omni_prelude_trit_lift_self_audit(). | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (HALT==-2, ROLLBACK==-1, 2x4 sweep, negate & sinks ok) | 0=AWAIT (OMNI_NULL -> 0)       | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (fault class or codec skew) | NULL=HALT (no-trap/poison passed >=0 or mutated sink)    | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault Inversion, 2x4 Directional Sweep, Polarity & Legacy Bridge ]---------------------- | || [A.2.1] AUDIT   ||
/** @brief Probe -2 HALT vs -1 ROLLBACK, 2x4 sweep, polarity trap & 4-lane pack53. @return T4. */                    // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [A.2.1] RET_S2  ||
omni_trit_lift_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                 // | || [A.2.1] FN_S2   ||
  const omnicode_trit_lift_cfg_t seed = OMNI_TRIT_LIFT_DEFAULT_CFG;                                                  // | || [A.2.1] SEED    ||
  const uint32_t rev5 = (uint32_t)OMNI_TRIT_LIFT_AXIOM_REV;                                                          // | || [A.2.1] REV5    ||
  const uint8_t smpl_lo5 = (uint8_t)OMNI_TRIT_LIFT_SAMPLE_LO5;                                                       // | || [A.2.1] S_LO5   ||
  const uint8_t smpl_253 = (uint8_t)OMNI_TRIT_LIFT_SAMPLE_PACKED;                                                    // | || [A.2.1] S_253   ||
  const unsigned int packed = OMNI_PACK_5_3(smpl_lo5, OMNI_T3_NULL_REV);                                             // | || [A.2.1] PK_SMPL ||
  omnicode_trit_lift_cfg_t guard_cfg = seed;                                                                         // | || [A.2.1] GRD_CF  ||
  omnicode_trit_lift_cfg_t tmp_cfg = seed;                                                                           // | || [A.2.1] TMP_CF  ||
  omnicode_trit_lift_source_t guard_src = OMNI_TRIT_LIFT_SRC_DATA;                                                   // | || [A.2.1] GRD_SR  ||
  uint8_t guard_byte = smpl_253;                                                                                     // | || [A.2.1] GRD_BY  ||
  int8_t guard_i8 = (int8_t)OMNI_TRIT_LIFT_PROCEED;                                                                  // | || [A.2.1] GRD_I8  ||
  int8_t dec_i8 = 0;                                                                                                 // | || [A.2.1] DEC_I8  ||
  omnicode_trit_lift_cfg_t zero_void;                                                                                // | || [A.2.1] ZV_DCL  ||
  omnicode_trit_lift_cfg_t no_trap;                                                                                  // | || [A.2.1] NT_DCL  ||
  omnicode_trit_lift_cfg_t poison_cfg;                                                                               // | || [A.2.1] PS_DCL  ||
  omnicode_trit_lift_cfg_t stale_cfg;                                                                                // | || [A.2.1] ST_DCL  ||
  omnicode_trit_lift_cfg_t over_lo5;                                                                                 // | || [A.2.1] OL_DCL  ||
  omnicode_trit_lift_cfg_t over_mode;                                                                                // | || [A.2.1] OM_DCL  ||
  omnicode_trit_lift_cfg_t no_pack_cfg;                                                                              // | || [A.2.1] NP_DCL  ||
  omnicode_trit_lift_cfg_t fwd_only;                                                                                 // | || [A.2.1] FO_DCL  ||
  omnicode_trit_lift_cfg_t rev_only;                                                                                 // | || [A.2.1] RO_DCL  ||
  unsigned int d_idx = 0U;                                                                                           // | || [A.2.1] D_IDX   ||
  unsigned int r_idx = 0U;                                                                                           // | || [A.2.1] R_IDX   ||
  enum omnicode_trit_lift_status h1;                                                                                 // | || [A.2.1] H1_VAR  ||
  enum omnicode_trit_lift_status h2;                                                                                 // | || [A.2.1] H2_VAR  ||
  enum omnicode_trit_lift_status h3;                                                                                 // | || [A.2.1] H3_VAR  ||
  enum omnicode_trit_lift_status h4;                                                                                 // | || [A.2.1] H4_VAR  ||
  bool rbk_ok;                                                                                                       // | || [A.2.1] RBK_OK  ||
  bool opt_ok;                                                                                                       // | || [A.2.1] OPT_OK  ||
  bool ops_ok;                                                                                                       // | || [A.2.1] OPS_OK  ||
  bool sweep_ok = true;                                                                                              // | || [A.2.1] SWP_OK  ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  zero_void.version_tag = 0U; zero_void.lo5_cap = 0U; zero_void.mode_mask = 0U;                                      // | || [A.2.1] ZV_SET  ||
  no_trap.version_tag = rev5;                                                                                        // | || [A.2.1] NT_V    ||
  no_trap.lo5_cap = seed.lo5_cap; no_trap.mode_mask = OMNI_TRIT_LIFT_NO_NULL_MASK7;                                  // | || [A.2.1] NT_LM   ||
  poison_cfg.version_tag = rev5;                                                                                     // | || [A.2.1] PS_V    ||
  poison_cfg.lo5_cap = OMNI_TRIT_LIFT_VOID_U16; poison_cfg.mode_mask = seed.mode_mask;                               // | || [A.2.1] PS_LM   ||
  stale_cfg.version_tag = OMNI_TRIT_LIFT_STALE_REV4;                                                                 // | || [A.2.1] ST_V    ||
  stale_cfg.lo5_cap = seed.lo5_cap; stale_cfg.mode_mask = seed.mode_mask;                                            // | || [A.2.1] ST_LM   ||
  over_lo5.version_tag = rev5;                                                                                       // | || [A.2.1] OL_V    ||
  over_lo5.lo5_cap = OMNI_TRIT_LIFT_OVER_LO5_32; over_lo5.mode_mask = seed.mode_mask;                                // | || [A.2.1] OL_LM   ||
  over_mode.version_tag = rev5;                                                                                      // | || [A.2.1] OM_V    ||
  over_mode.lo5_cap = seed.lo5_cap; over_mode.mode_mask = OMNI_TRIT_LIFT_OVER_MODE31;                                // | || [A.2.1] OM_LM   ||
  no_pack_cfg.version_tag = rev5; no_pack_cfg.lo5_cap = seed.lo5_cap;                                                // | || [A.2.1] NP_VL   ||
  no_pack_cfg.mode_mask = (uint16_t)(OMNI_TRIT_LIFT_MODE_NULL_TRAP | OMNI_TRIT_LIFT_MODE_FWD);                       // | || [A.2.1] NP_M    ||
  fwd_only.version_tag = rev5; fwd_only.lo5_cap = seed.lo5_cap;                                                      // | || [A.2.1] FO_VL   ||
  fwd_only.mode_mask = (uint16_t)(                                                                                   // | || [A.2.1] FO_M1   ||
      OMNI_TRIT_LIFT_MODE_NULL_TRAP | OMNI_TRIT_LIFT_MODE_PACK53 | OMNI_TRIT_LIFT_MODE_FWD);                         // | || [A.2.1] FO_M2   ||
  rev_only.version_tag = rev5; rev_only.lo5_cap = seed.lo5_cap;                                                      // | || [A.2.1] RO_VL   ||
  rev_only.mode_mask = (uint16_t)(                                                                                   // | || [A.2.1] RO_M1   ||
      OMNI_TRIT_LIFT_MODE_NULL_TRAP | OMNI_TRIT_LIFT_MODE_PACK53 | OMNI_TRIT_LIFT_MODE_REV);                         // | || [A.2.1] RO_M2   ||
  h1 = omni_trit_lift_validate_cfg(&zero_void);                                                                      // | || [A.2.1] RUN_H1  ||
  h2 = omni_trit_lift_resolve_cfg(&no_trap, &guard_cfg, &guard_src);                                                 // | || [A.2.1] RUN_H2  ||
  h3 = omni_trit_lift_protocol_status(&poison_cfg);                                                                  // | || [A.2.1] RUN_H3  ||
  h4 = omni_trit_lift_resolve_cfg(&no_trap, OMNI_NULL, &guard_src);                                                  // | || [A.2.1] RUN_H4  ||
  rbk_ok = (omni_trit_lift_validate_cfg(OMNI_NULL) == OMNI_TRIT_LIFT_ROLLBACK)                                       // | || [A.2.1] RBK_1   ||
      && (omni_trit_lift_resolve_cfg(OMNI_NULL, OMNI_NULL, &guard_src) == OMNI_TRIT_LIFT_ROLLBACK)                   // | || [A.2.1] RBK_2   ||
      && (omni_trit_lift_resolve_cfg(&stale_cfg, &guard_cfg, &guard_src) == OMNI_TRIT_LIFT_ROLLBACK)                 // | || [A.2.1] RBK_3   ||
      && (omni_trit_lift_resolve_cfg(&over_lo5, &guard_cfg, &guard_src) == OMNI_TRIT_LIFT_ROLLBACK)                  // | || [A.2.1] RBK_4   ||
      && (omni_trit_lift_resolve_cfg(&over_mode, &guard_cfg, &guard_src) == OMNI_TRIT_LIFT_ROLLBACK)                 // | || [A.2.1] RBK_5   ||
      && (omni_trit_lift_eval_t3(OMNI_T3_NULL_FWD) == OMNI_TRIT_LIFT_ROLLBACK)                                       // | || [A.2.1] RBK_6   ||
      && (omni_trit_lift_eval_t3(OMNI_T3_NULL_REV) == OMNI_TRIT_LIFT_ROLLBACK)                                       // | || [A.2.1] RBK_7   ||
      && (omni_trit_lift_eval_t3(OMNI_TRIT_LIFT_OVER_T3_8) == OMNI_TRIT_LIFT_ROLLBACK);                              // | || [A.2.1] RBK_8   ||
  rbk_ok = rbk_ok                                                                                                    // | || [A.2.1] RBK_9A  ||
      && (omni_trit_lift_pack53_checked(0U, (uint8_t)OMNI_T3_POS1_FWD, &no_trap, &guard_byte)                        // | || [A.2.1] RBK_9B  ||
          == OMNI_TRIT_LIFT_HALT)                                                                                    // | || [A.2.1] RBK_9C  ||
      && (omni_trit_lift_pack53_checked(0U, (uint8_t)OMNI_T3_POS1_FWD, OMNI_NULL, OMNI_NULL)                         // | || [A.2.1] RBK_10A ||
          == OMNI_TRIT_LIFT_ROLLBACK)                                                                                // | || [A.2.1] RBK_10B ||
      && (omni_trit_lift_pack53_checked(                                                                             // | || [A.2.1] RBK_11A ||
            (uint8_t)OMNI_TRIT_LIFT_OVER_LO5_32, (uint8_t)OMNI_T3_POS1_FWD, OMNI_NULL, &guard_byte)                  // | || [A.2.1] RBK_11B ||
          == OMNI_TRIT_LIFT_ROLLBACK)                                                                                // | || [A.2.1] RBK_11C ||
      && (omni_trit_lift_pack53_checked(0U, (uint8_t)OMNI_T3_POS1_FWD, &no_pack_cfg, &guard_byte)                    // | || [A.2.1] RBK_12A ||
          == OMNI_TRIT_LIFT_ROLLBACK)                                                                                // | || [A.2.1] RBK_12B ||
      && (omni_trit_lift_pack53_checked(0U, (uint8_t)OMNI_T3_POS1_REV, &fwd_only, &guard_byte)                       // | || [A.2.1] RBK_13A ||
          == OMNI_TRIT_LIFT_ROLLBACK)                                                                                // | || [A.2.1] RBK_13B ||
      && (omni_trit_lift_pack53_checked(0U, (uint8_t)OMNI_T3_POS1_FWD, &rev_only, &guard_byte)                       // | || [A.2.1] RBK_14A ||
          == OMNI_TRIT_LIFT_ROLLBACK)                                                                                // | || [A.2.1] RBK_14B ||
      && (omni_trit_lift_pack53_checked(0U, (uint8_t)OMNI_T3_NULL_FWD, &fwd_only, &guard_byte)                       // | || [A.2.1] RBK_15A ||
          == OMNI_TRIT_LIFT_ROLLBACK);                                                                               // | || [A.2.1] RBK_15B ||
  opt_ok = (omni_trit_lift_protocol_status(OMNI_NULL) == OMNI_TRIT_LIFT_AWAIT)                                       // | || [A.2.1] OPT_1   ||
      && (omni_trit_lift_resolve_cfg(OMNI_NULL, &tmp_cfg, OMNI_NULL) == OMNI_TRIT_LIFT_AWAIT)                        // | || [A.2.1] OPT_2   ||
      && (tmp_cfg.lo5_cap == seed.lo5_cap) && (tmp_cfg.mode_mask == seed.mode_mask);                                 // | || [A.2.1] OPT_3   ||
  ops_ok = (packed == (unsigned int)smpl_253)                                                                        // | || [A.2.1] OP_PK1A ||
      && (OMNI_UNPACK_5_3_LO5(packed) == (unsigned int)smpl_lo5)                                                     // | || [A.2.1] OP_PK1B ||
      && (OMNI_UNPACK_5_3_HI3(packed) == OMNI_T3_NULL_REV)                                                           // | || [A.2.1] OP_PK2  ||
      && omni_byte_is_tryte_sentinel(smpl_253)                                                                       // | || [A.2.1] OP_SN1  ||
      && !omni_byte_is_tryte_sentinel((uint8_t)OMNI_TRYTE_MAX_PAYLOAD)                                               // | || [A.2.1] OP_SN2  ||
      && OMNI_T3_IS_FLUX(OMNI_T3_ZERO_FWD) && OMNI_T3_IS_FLUX(OMNI_T3_ZERO_REV)                                      // | || [A.2.1] OP_FLX  ||
      && OMNI_T3_IS_NULL(OMNI_T3_NULL_FWD) && OMNI_T3_IS_NULL(OMNI_T3_NULL_REV)                                      // | || [A.2.1] OP_NUL  ||
      && !OMNI_T3_IS_NULL(OMNI_T3_POS1_REV)                                                                          // | || [A.2.1] OP_POS  ||
      && (omni_rail_negate(OMNI_TRIT_LIFT_OVER_T3_8) == OMNI_RAIL_NULL)                                              // | || [A.2.1] OP_NGT  ||
      && (omni_t3_negate_rail(OMNI_TRIT_LIFT_OVER_T3_8) == OMNI_T3_NULL_REV)                                         // | || [A.2.1] OP_TNT  ||
      && !omni_rail_to_i8(OMNI_RAIL_NULL, &guard_i8)                                                                 // | || [A.2.1] OP_I8N  ||
      && !omni_rail_to_i8(OMNI_RAIL_POS1, OMNI_NULL)                                                                 // | || [A.2.1] OP_I8P  ||
      && omni_rail_to_i8(OMNI_RAIL_NEG1, &dec_i8) && (dec_i8 == -1);                                                 // | || [A.2.1] OP_I8M  ||
  for (d_idx = (unsigned int)OMNI_DIR_FWD; d_idx <= (unsigned int)OMNI_DIR_REV; ++d_idx) {                           // | || [A.2.1] SWP_D   ||
    for (r_idx = (unsigned int)OMNI_RAIL_ZERO; r_idx <= (unsigned int)OMNI_RAIL_NULL; ++r_idx) {                     // | || [A.2.1] SWP_R   ||
      const unsigned int t3 = OMNI_T3_MAKE(d_idx, r_idx);                                                            // | || [A.2.1] SWP_T3  ||
      const unsigned int flip = OMNI_T3_FLIP_DIR(t3);                                                                // | || [A.2.1] SWP_FL  ||
      const unsigned int neg = omni_t3_negate_rail(t3);                                                              // | || [A.2.1] SWP_NG  ||
      const bool hdr_ok = (OMNI_T3_DIR(t3) == d_idx) && (OMNI_T3_RAIL(t3) == r_idx);                                 // | || [A.2.1] SWP_HD  ||
      const bool inv_ok = (OMNI_T3_DIR(flip) != d_idx) && (OMNI_T3_RAIL(flip) == r_idx)                              // | || [A.2.1] SWP_IV1 ||
          && (OMNI_T3_FLIP_DIR(flip) == t3) && (omni_t3_negate_rail(neg) == t3);                                     // | || [A.2.1] SWP_IV2 ||
      if (!hdr_ok || !inv_ok) {                                                                                      // | || [A.2.1] SWP_CK  ||
        sweep_ok = false;                                                                                            // | || [A.2.1] SWP_NO  ||
      }                                                                                                              // | || [A.2.1] SWP_EN  ||
    }                                                                                                                // | || [A.2.1] SWP_ER  ||
  }                                                                                                                  // | || [A.2.1] SWP_ED  ||
  sink_ok = (guard_cfg.version_tag == seed.version_tag) && (guard_cfg.lo5_cap == seed.lo5_cap)                       // | || [A.2.1] SNK_1   ||
      && (guard_cfg.mode_mask == seed.mode_mask) && (guard_src == OMNI_TRIT_LIFT_SRC_DATA)                           // | || [A.2.1] SNK_2   ||
      && (guard_byte == smpl_253) && (guard_i8 == (int8_t)OMNI_TRIT_LIFT_PROCEED);                                   // | || [A.2.1] SNK_3   ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.1] HLT_OPN ||
      sink_ok && (h1 < OMNI_TRIT_LIFT_AWAIT) && (h2 < OMNI_TRIT_LIFT_AWAIT)                                          // | || [A.2.1] HLT_C1  ||
          && (h3 < OMNI_TRIT_LIFT_AWAIT) && (h4 < OMNI_TRIT_LIFT_AWAIT),                                             // | || [A.2.1] HLT_C2  ||
      OMNI_TRIT_LIFT_HALT);                                                                                          // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.1] RBK_OPN ||
      (h1 != OMNI_TRIT_LIFT_HALT) || (h2 != OMNI_TRIT_LIFT_HALT) || (h3 != OMNI_TRIT_LIFT_HALT)                      // | || [A.2.1] RBK_C1  ||
          || (h4 != OMNI_TRIT_LIFT_HALT) || !rbk_ok || !opt_ok || !ops_ok || !sweep_ok,                              // | || [A.2.1] RBK_C2  ||
      OMNI_TRIT_LIFT_ROLLBACK);                                                                                      // | || [A.2.1] S2_RBK  ||
  return OMNI_TRIT_LIFT_PROCEED;                                                                                   // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 trit-lift self-audit combining Section 1 & Section 2 via T4 meet. */                    // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [A.2.1] RET_SA  ||
omni_trit_lift_self_audit(void) OMNI_NOEXCEPT {                                                                      // | || [A.2.1] FN_SA   ||
  return omni_trit_lift_t4_meet(                                                                                     // | || [A.2.1] SA_MT1  ||
      omni_trit_lift_sec1_always_pass(true), omni_trit_lift_sec2_never_fail());                                    // ==| || [A.2.1] SA_MT2  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/** @brief Legacy bool self-audit bridge for Floor 0 prelude.h & c_prelude_test.c consumers. */                      // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool omni_prelude_trit_lift_self_audit(void) OMNI_NOEXCEPT {                            // | || [A.2.1] FN_LEG  ||
  return ((unsigned int)OMNI_PRELUDE_BITS_SEALED != 0U)                                                              // | || [A.2.1] LEG_UP  ||
      && (omni_trit_lift_self_audit() == OMNI_TRIT_LIFT_PROCEED);                                                  // ==| || [A.2.1] LEG_RET ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Triad Gate | AUDIT --> CLOSING ]---------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live lift-policy provenance + [d|b1 b0] gate via 4-Signal Quad.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating stops NULL_TRAP disarming, provenance drift or >7 packets. | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE + OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CLEAR_IF -> OMNI_CATCH_OR.   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0x0F mode + ideal lo5 + SRC_DATA parity) | 0=AWAIT (OMNI_NULL fallback or narrowed)    | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, stale rev, >31/5-bit) | NULL=HALT (self_audit!=+1 or 0x07 no-trap)  | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Live Provenance Interlock & Legacy [d|b1 b0] Gate ]------------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_PACK_5_3(OMNI_TRIT_LIFT_SAMPLE_LO5, OMNI_T3_NULL_REV) == OMNI_TRIT_LIFT_SAMPLE_PACKED)                     // | || [A.3.1] WIRE_2A ||
        && (OMNI_UNPACK_5_3_LO5(OMNI_TRIT_LIFT_SAMPLE_PACKED) == OMNI_TRIT_LIFT_SAMPLE_LO5)                          // | || [A.3.1] WIRE_2B ||
        && (OMNI_UNPACK_5_3_HI3(OMNI_TRIT_LIFT_SAMPLE_PACKED) == OMNI_T3_NULL_REV),                                  // | || [A.3.1] WIRE_2C ||
    prelude_trit_pack53_wire,                                                                                        // | || [A.3.1] WIRE_3  ||
    "Tripwire: 8=5+3 pack/unpack round-trip identity must hold at compile time"                                      // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Single-pass internal trit-lift triad-gate core reusing caller-verified self_audit. */                     // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status omni_trit_lift_triad_gate_core_(                         // | || [A.3.1] FN_TGC1 ||
    const omnicode_trit_lift_cfg_t *probe_cfg,                                                                       // | || [A.3.1] FN_TGC2 ||
    omnicode_trit_lift_source_t caller_src,                                                                          // | || [A.3.1] FN_TCS  ||
    bool self_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_trit_lift_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [A.3.1] FN_TGC4 ||
    omnicode_trit_lift_source_t *OMNI_RESTRICT out_src                                                               // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  const omnicode_trit_lift_cfg_t def_cfg = OMNI_TRIT_LIFT_DEFAULT_CFG;                                               // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_TRIT_LIFT_CFG_INJECTED > 0);                                                           // | || [A.3.1] INJ_FLG ||
  const omnicode_trit_lift_source_t exp_flb = OMNI_CATCH_OR(                                                         // | || [A.3.1] EXP_F1  ||
      injected, OMNI_TRIT_LIFT_SRC_CONFIG, OMNI_TRIT_LIFT_SRC_FALLBACK);                                             // | || [A.3.1] EXP_F2  ||
  omnicode_trit_lift_cfg_t resolved;                                                                                 // | || [A.3.1] RES_CF  ||
  omnicode_trit_lift_source_t src = OMNI_TRIT_LIFT_SRC_FALLBACK;                                                     // | || [A.3.1] RES_SR  ||
  enum omnicode_trit_lift_status st;                                                                                 // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(self_ok, OMNI_TRIT_LIFT_HALT);                                                                  // | || [A.3.1] S3_HLT  ||
  st = omni_trit_lift_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                      // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_TRIT_LIFT_HALT, OMNI_TRIT_LIFT_HALT);                                                // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_TRIT_LIFT_ROLLBACK, OMNI_TRIT_LIFT_ROLLBACK);                                             // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    const omnicode_trit_lift_source_t exp_src = omni_trit_lift_source_is_fallback(caller_src)                        // | || [A.3.1] PRV_S1  ||
        ? OMNI_TRIT_LIFT_SRC_DATA : caller_src;                                                                      // | || [A.3.1] PRV_S2  ||
    prov_ok = (src == exp_src) && (resolved.version_tag == probe_cfg->version_tag)                                   // | || [A.3.1] PRV_D1  ||
        && (resolved.lo5_cap == probe_cfg->lo5_cap) && (resolved.mode_mask == probe_cfg->mode_mask);                 // | || [A.3.1] PRV_D2  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.version_tag == def_cfg.version_tag)                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.lo5_cap == def_cfg.lo5_cap) && (resolved.mode_mask == def_cfg.mode_mask);                       // | || [A.3.1] PRV_F2  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_TRIT_LIFT_ROLLBACK);                                                                  // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_TRIT_LIFT_PROCEED, OMNI_TRIT_LIFT_PROCEED);                                               // | || [A.3.1] CLR_RET ||
  return OMNI_CATCH_OR(st == OMNI_TRIT_LIFT_PROCEED, OMNI_TRIT_LIFT_PROCEED, OMNI_TRIT_LIFT_AWAIT);                // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/**
 * @brief Run live relational provenance assertions through Leaf 5's 4-Signal Quad interlock gate.
 * @param[in] probe_cfg Optional borrowed lift policy card (OMNI_NULL selects fallback rung).
 * @return PROCEED (+1 full 0x0F suite), AWAIT (0 fallback/narrowed), ROLLBACK (-1), or HALT (-2).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [A.3.1] RET_TG  ||
omni_trit_lift_triad_gate(const omnicode_trit_lift_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                 // | || [A.3.1] FN_TG   ||
  return omni_trit_lift_triad_gate_core_(probe_cfg, OMNI_TRIT_LIFT_SRC_DATA,                                         // | || [A.3.1] TG_DL1  ||
      omni_trit_lift_self_audit() == OMNI_TRIT_LIFT_PROCEED, (omnicode_trit_lift_cfg_t *)OMNI_NULL,                  // | || [A.3.1] TG_DL2  ||
      (omnicode_trit_lift_source_t *)OMNI_NULL);                                                                   // ==| || [A.3.1] TG_DL3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Section 3 alias delegating live lift assertions to omni_trit_lift_triad_gate(). */                        // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [A.3.1] RET_S3  ||
omni_trit_lift_sec3_assertions(const omnicode_trit_lift_cfg_t *probe_cfg) OMNI_NOEXCEPT {                            // | || [A.3.1] FN_S3   ||
  return omni_trit_lift_triad_gate(probe_cfg);                                                                     // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/** @brief Legacy int [d|b1 b0] triad gate (+1 FWD, 0 REV, -1 NULL/>7, -2 HALT). */                                  // | || [A.3.1] DOC_LTG ||
OMNI_NODISCARD static inline int omni_prelude_trit_lift_triad_gate(unsigned t3) OMNI_NOEXCEPT {                      // | || [A.3.1] FN_LTG  ||
  OMNI_TRIPWIRE_GATE(omni_prelude_trit_lift_self_audit(), -2);                                                       // | || [A.3.1] LTG_HLT ||
  OMNI_THROW_IF(!omni_t3_is_valid(t3), -1);                                                                          // | || [A.3.1] LTG_THW ||
  return OMNI_CATCH_OR(OMNI_T3_DIR(t3) == OMNI_DIR_FWD, 1, 0);                                                     // ==| || [A.3.1] LTG_RET ||
}                                                                                                                    // | || [A.3.1] END_LTG ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3.1] SIG_SUM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Lo5/Sentinel Edges & DAR_MAP | Z=0 EMERGENCE ]--------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes lo5/sentinel boundary edges, t4_meet laws, triad_gate convergence & publishes DAR_MAP.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Leaky 5+3 walls or disarmed NULL_TRAP fracture prelude.h, sentinels, trit/codec.h & registers.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs stack-only omni_trit_lift_edge_probe() + legacy bridge; A.4.2 binds DAR_MAP cards.       | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (lo5/sentinel edges + meet laws + 4-state gate ok) | 0=AWAIT (trap-only step-down)      | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (lo5>cap or 0x1F mode leak) | NULL=HALT (disarmed 0x07 NULL_TRAP passed 1-up gate)     | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Low-5 Corridor Edges, Sentinel Boundary, Semilattice Laws & 1-Layer-Up Probe ]--------------------- | || [A.4.1] EDGE    ||
/** @brief Probe lo5/sentinel boundary edges, t4_meet laws & 4-state triad_gate convergence. */                      // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [A.4.1] RET_EDG ||
omni_trit_lift_edge_probe(void) OMNI_NOEXCEPT {                                                                      // | || [A.4.1] FN_EDG  ||
  const uint32_t rev5 = (uint32_t)OMNI_TRIT_LIFT_AXIOM_REV;                                                          // | || [A.4.1] REV5    ||
  const uint16_t min_l = (uint16_t)OMNI_TRIT_LIFT_MIN_LO5;                                                           // | || [A.4.1] MIN_L   ||
  const uint16_t idl_l = (uint16_t)OMNI_TRIT_LIFT_IDEAL_LO5;                                                         // | || [A.4.1] IDL_L   ||
  const unsigned int act_m = (unsigned int)OMNI_TRIT_LIFT_DEF_MODE;                                                  // | || [A.4.1] ACT_M   ||
  const unsigned int full_m = (unsigned int)OMNI_TRIT_LIFT_MODE_ALL;                                                 // | || [A.4.1] FULL_M  ||
  const omnicode_trit_lift_cfg_t act_cfg = OMNI_TRIT_LIFT_DEFAULT_CFG;                                               // | || [A.4.1] ACT_CF  ||
  const enum omnicode_trit_lift_status exp_act = OMNI_CATCH_OR(                                                      // | || [A.4.1] EXP_A1  ||
      act_m == full_m, OMNI_TRIT_LIFT_PROCEED, OMNI_TRIT_LIFT_AWAIT);                                                // | || [A.4.1] EXP_A2  ||
  const enum omnicode_trit_lift_status exp_min = OMNI_CATCH_OR(                                                      // | || [A.4.1] EXP_M1  ||
      min_l >= idl_l, OMNI_TRIT_LIFT_PROCEED, OMNI_TRIT_LIFT_AWAIT);                                                 // | || [A.4.1] EXP_M2  ||
  omnicode_trit_lift_cfg_t min_cfg;                                                                                  // | || [A.4.1] MIN_CF  ||
  omnicode_trit_lift_cfg_t trap_only;                                                                                // | || [A.4.1] TRP_CF  ||
  omnicode_trit_lift_cfg_t over_mode;                                                                                // | || [A.4.1] OVM_CF  ||
  omnicode_trit_lift_cfg_t no_trap;                                                                                  // | || [A.4.1] NTR_CF  ||
  uint8_t out_b = 0U;                                                                                                // | || [A.4.1] OUT_B   ||
  enum omnicode_trit_lift_status ntr_st;                                                                             // | || [A.4.1] NTR_ST  ||
  bool edge_ok;                                                                                                      // | || [A.4.1] EDG_OK  ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MET_OK  ||
  bool state_ok;                                                                                                     // | || [A.4.1] STT_OK  ||
  bool all_ok;                                                                                                       // | || [A.4.1] ALL_OK  ||
  min_cfg.version_tag = rev5; min_cfg.lo5_cap = min_l; min_cfg.mode_mask = (uint16_t)full_m;                         // | || [A.4.1] MIN_ST  ||
  trap_only.version_tag = rev5;                                                                                      // | || [A.4.1] TRP_V   ||
  trap_only.lo5_cap = idl_l; trap_only.mode_mask = (uint16_t)OMNI_TRIT_LIFT_MODE_NULL_TRAP;                          // | || [A.4.1] TRP_LM  ||
  over_mode.version_tag = rev5;                                                                                      // | || [A.4.1] OVM_V   ||
  over_mode.lo5_cap = idl_l; over_mode.mode_mask = OMNI_TRIT_LIFT_OVER_MODE31;                                       // | || [A.4.1] OVM_LM  ||
  no_trap.version_tag = rev5;                                                                                        // | || [A.4.1] NTR_V   ||
  no_trap.lo5_cap = idl_l; no_trap.mode_mask = OMNI_TRIT_LIFT_NO_NULL_MASK7;                                         // | || [A.4.1] NTR_LM  ||
  edge_ok = (omni_trit_lift_pack53_checked(                                                                          // | || [A.4.1] ED_1A   ||
                 (uint8_t)min_l, (uint8_t)OMNI_T3_POS1_FWD, &min_cfg, &out_b) == exp_min)                            // | || [A.4.1] ED_1B   ||
      && (OMNI_UNPACK_5_3_LO5(out_b) == (unsigned int)min_l)                                                         // | || [A.4.1] ED_1C   ||
      && (OMNI_UNPACK_5_3_HI3(out_b) == OMNI_T3_POS1_FWD)                                                            // | || [A.4.1] ED_1D   ||
      && (omni_trit_lift_pack53_checked(                                                                             // | || [A.4.1] ED_2A   ||
              (uint8_t)(min_l + 1U), (uint8_t)OMNI_T3_POS1_FWD, &min_cfg, &out_b)                                    // | || [A.4.1] ED_2B   ||
          == OMNI_TRIT_LIFT_ROLLBACK)                                                                                // | || [A.4.1] ED_2C   ||
      && (OMNI_UNPACK_5_3_LO5(out_b) == (unsigned int)min_l)                                                         // | || [A.4.1] ED_2D   ||
      && (omni_trit_lift_eval_t3(OMNI_T3_ZERO_FWD) == OMNI_TRIT_LIFT_AWAIT)                                          // | || [A.4.1] ED_3A   ||
      && (omni_trit_lift_eval_t3(OMNI_T3_NEG1_REV) == OMNI_TRIT_LIFT_AWAIT)                                          // | || [A.4.1] ED_3B   ||
      && (omni_trit_lift_eval_t3(OMNI_T3_POS1_FWD) == OMNI_TRIT_LIFT_PROCEED)                                        // | || [A.4.1] ED_3C   ||
      && !omni_byte_is_tryte_sentinel((uint8_t)OMNI_TRYTE_MAX_PAYLOAD)                                               // | || [A.4.1] ED_4A   ||
      && omni_byte_is_tryte_sentinel((uint8_t)OMNI_TRYTE_SENTINEL_FLOOR)                                             // | || [A.4.1] ED_4B   ||
      && omni_byte_is_tryte_sentinel((uint8_t)OMNI_TRYTE_SENTINEL_CEIL)                                              // | || [A.4.1] ED_4C   ||
      && (omni_popcount32((uint32_t)OMNI_TRYTE_LOW5_MAX) == (uint8_t)OMNI_TRYTE_TRITS)                               // | || [A.4.1] ED_PC5  ||
      && (omni_popcount32((uint32_t)OMNI_T3_MASK) == (uint8_t)OMNI_TRYTE_TAIL_BITS);                                 // | || [A.4.1] ED_PC3  ||
  meet_ok = (omni_trit_lift_t4_meet(OMNI_TRIT_LIFT_PROCEED, OMNI_TRIT_LIFT_HALT)                                     // | || [A.4.1] M_HL1   ||
                == OMNI_TRIT_LIFT_HALT)                                                                              // | || [A.4.1] M_HL2   ||
      && (omni_trit_lift_t4_meet(OMNI_TRIT_LIFT_AWAIT, OMNI_TRIT_LIFT_ROLLBACK)                                      // | || [A.4.1] M_RB1   ||
          == OMNI_TRIT_LIFT_ROLLBACK)                                                                                // | || [A.4.1] M_RB2   ||
      && (omni_trit_lift_t4_meet(OMNI_TRIT_LIFT_PROCEED, OMNI_TRIT_LIFT_AWAIT)                                       // | || [A.4.1] M_AW1   ||
          == OMNI_TRIT_LIFT_AWAIT)                                                                                   // | || [A.4.1] M_AW2   ||
      && (omni_trit_lift_t4_meet(OMNI_TRIT_LIFT_PROCEED, OMNI_TRIT_LIFT_PROCEED)                                     // | || [A.4.1] M_PR1   ||
          == OMNI_TRIT_LIFT_PROCEED);                                                                                // | || [A.4.1] M_PR2   ||
  ntr_st = omni_trit_lift_triad_gate_core_(&no_trap, OMNI_TRIT_LIFT_SRC_DATA, true,                                  // | || [A.4.1] RUN_NT1 ||
      (omnicode_trit_lift_cfg_t *)OMNI_NULL, (omnicode_trit_lift_source_t *)OMNI_NULL);                              // | || [A.4.1] RUN_NT2 ||
  OMNI_TRIPWIRE_GATE(ntr_st == OMNI_TRIT_LIFT_HALT, OMNI_TRIT_LIFT_HALT);                                            // | || [A.4.1] EDG_HLT ||
  state_ok = (omni_trit_lift_triad_gate_core_(&act_cfg, OMNI_TRIT_LIFT_SRC_DATA, true,                               // | || [A.4.1] ST_AC1  ||
                  (omnicode_trit_lift_cfg_t *)OMNI_NULL, (omnicode_trit_lift_source_t *)OMNI_NULL)                   // | || [A.4.1] ST_AC2  ||
              == exp_act)                                                                                            // | || [A.4.1] ST_AC3  ||
      && (omni_trit_lift_triad_gate_core_(OMNI_NULL, OMNI_TRIT_LIFT_SRC_DATA, true,                                  // | || [A.4.1] ST_NL1  ||
              (omnicode_trit_lift_cfg_t *)OMNI_NULL, (omnicode_trit_lift_source_t *)OMNI_NULL)                       // | || [A.4.1] ST_NL2  ||
          == OMNI_TRIT_LIFT_AWAIT)                                                                                   // | || [A.4.1] ST_NL3  ||
      && (omni_trit_lift_triad_gate_core_(&trap_only, OMNI_TRIT_LIFT_SRC_DATA, true,                                 // | || [A.4.1] ST_TP1  ||
              (omnicode_trit_lift_cfg_t *)OMNI_NULL, (omnicode_trit_lift_source_t *)OMNI_NULL)                       // | || [A.4.1] ST_TP2  ||
          == OMNI_TRIT_LIFT_AWAIT)                                                                                   // | || [A.4.1] ST_TP3  ||
      && (omni_trit_lift_triad_gate_core_(&over_mode, OMNI_TRIT_LIFT_SRC_DATA, true,                                 // | || [A.4.1] ST_OV1  ||
              (omnicode_trit_lift_cfg_t *)OMNI_NULL, (omnicode_trit_lift_source_t *)OMNI_NULL)                       // | || [A.4.1] ST_OV2  ||
          == OMNI_TRIT_LIFT_ROLLBACK);                                                                               // | || [A.4.1] ST_OV3  ||
  all_ok = edge_ok && meet_ok && state_ok;                                                                           // | || [A.4.1] CHK_ALL ||
  return OMNI_CATCH_OR(all_ok, OMNI_TRIT_LIFT_PROCEED, OMNI_TRIT_LIFT_ROLLBACK);                                   // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
/** @brief Legacy bool emergence bridge for Floor 0 prelude.h omni_prelude_edge_probe(). */                          // | || [A.4.1] DOC_LEP ||
OMNI_NODISCARD static inline bool omni_prelude_trit_lift_edge_probe(void) OMNI_NOEXCEPT {                            // | || [A.4.1] FN_LEP  ||
  return omni_trit_lift_edge_probe() == OMNI_TRIT_LIFT_PROCEED;                                                    // ==| || [A.4.1] LEP_RET ||
}                                                                                                                    // | || [A.4.1] END_LEP ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=trit_lift.h:O.3..4 | res=R20 | code=T0.F0.TRIT_LIFT.ERR_DISARMED_NULL_LOCK | 0xF3   | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=trit_lift.h:B.1..2 | res=R10 | code=T0.F0.TRIT_LIFT.ERR_VOID_OR_NULL_RAIL | 0xFF    | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=trit_lift.h:pack53 | res=R15 | code=T0.F0.TRIT_LIFT.ERR_PACK53_BOUNDS | 0xF9        | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=prelude+trit+reg   | res=R5  | code=T0.F0.TRIT_LIFT.ERR_NULL_CFG_OR_SINK | 0xF4     | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof Sheet.            | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_clarity() over sec1/sec2/sec4 & 4-room audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI trit-lift control state into its corresponding CPI- clarity signal. */                    // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_cpi_signal                                                      // | || [A.5.1] RET_S2C ||
omni_trit_lift_si_to_cpi(enum omnicode_trit_lift_status st) OMNI_NOEXCEPT {                                          // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_TRIT_LIFT_PROCEED, OMNI_TRIT_LIFT_CPI_CLEAR);                                             // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_TRIT_LIFT_AWAIT) {                                                                                  // | || [A.5.1] S2C_A   ||
    return OMNI_TRIT_LIFT_CPI_CATCH;                                                                                 // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_TRIT_LIFT_ROLLBACK, OMNI_TRIT_LIFT_CPI_THROW);                                            // | || [A.5.1] S2C_THW ||
  return OMNI_TRIT_LIFT_CPI_TRIP;                                                                                  // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI trit-lift control rail value. */                    // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [A.5.1] RET_C2S ||
omni_trit_lift_cpi_to_si(enum omnicode_trit_lift_cpi_signal sig) OMNI_NOEXCEPT {                                     // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_TRIT_LIFT_CPI_CLEAR, OMNI_TRIT_LIFT_PROCEED);                                            // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_TRIT_LIFT_CPI_CATCH) {                                                                             // | || [A.5.1] C2S_K   ||
    return OMNI_TRIT_LIFT_AWAIT;                                                                                     // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_TRIT_LIFT_CPI_THROW, OMNI_TRIT_LIFT_ROLLBACK);                                           // | || [A.5.1] C2S_RBK ||
  return OMNI_TRIT_LIFT_HALT;                                                                                      // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project already-computed sec1/sec2/sec4 ground meet onto Macro CPI- clarity rail. */                      // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_cpi_signal                                                      // | || [A.5.1] RET_MFG ||
omni_trit_lift_macro_from_ground(enum omnicode_trit_lift_status s_ground) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_TRIT_LIFT_CFG_INJECTED > 0);                                                           // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_TRIT_LIFT_PROCEED) && injected) {                                                            // | || [A.5.1] MFG_IF  ||
    return OMNI_TRIT_LIFT_CPI_CATCH;                                                                                 // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_trit_lift_si_to_cpi(s_ground);                                                                       // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 on CPI- rail; catches overrides. */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_cpi_signal                                                      // | || [A.5.1] RET_MAC ||
omni_trit_lift_macro_clarity(void) OMNI_NOEXCEPT {                                                                   // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] MAC_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_TRIAD_SEALED != 0U)                  // | || [A.5.1] MAC_UP2 ||
      && ((uint32_t)OMNI_PRELUDE_WIDTH_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_BITS_SEALED != 0U)                   // | || [A.5.1] MAC_UP3 ||
      && omni_bits_is_ready();                                                                                       // | || [A.5.1] MAC_UP4 ||
  enum omnicode_trit_lift_status s24;                                                                                // | || [A.5.1] MAC_24  ||
  enum omnicode_trit_lift_status s_ground;                                                                           // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_TRIT_LIFT_CPI_TRIP);                                                                // | || [A.5.1] MAC_TRP ||
  s24 = omni_trit_lift_t4_meet(omni_trit_lift_sec2_never_fail(), omni_trit_lift_edge_probe());                       // | || [A.5.1] MAC_C24 ||
  s_ground = omni_trit_lift_t4_meet(omni_trit_lift_sec1_always_pass(true), s24);                                     // | || [A.5.1] MAC_CGN ||
  return omni_trit_lift_macro_from_ground(s_ground);                                                               // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 trit-lift proof sections via Twin-Rail T4 meet-lattice (1x sec2). */                        // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [A.5.1] RET_VRD ||
omni_trit_lift_audit_verdict(const omnicode_trit_lift_cfg_t *cfg) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_DIALECT_SEALED != 0U)                                                   // | || [A.5.1] VRD_UP1 ||
      && ((uint32_t)OMNI_PRELUDE_ATTRS_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_TRIAD_SEALED != 0U)                  // | || [A.5.1] VRD_UP2 ||
      && ((uint32_t)OMNI_PRELUDE_WIDTH_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_BITS_SEALED != 0U)                   // | || [A.5.1] VRD_UP3 ||
      && omni_bits_is_ready();                                                                                       // | || [A.5.1] VRD_UP4 ||
  const enum omnicode_trit_lift_status s1 =                                                                          // | || [A.5.1] VRD_S1A ||
      OMNI_CATCH_OR(up_ok, omni_trit_lift_sec1_always_pass(true), OMNI_TRIT_LIFT_HALT);                              // | || [A.5.1] VRD_S1B ||
  const enum omnicode_trit_lift_status s2 = omni_trit_lift_sec2_never_fail();                                        // | || [A.5.1] VRD_S2  ||
  const bool sa_ok = (omni_trit_lift_t4_meet(s1, s2) >= OMNI_TRIT_LIFT_AWAIT);                                       // | || [A.5.1] VRD_SA  ||
  const enum omnicode_trit_lift_status s3 = omni_trit_lift_triad_gate_core_(                                         // | || [A.5.1] VRD_S30 ||
      cfg, OMNI_TRIT_LIFT_SRC_DATA, sa_ok,                                                                           // | || [A.5.1] VRD_S3A ||
      (omnicode_trit_lift_cfg_t *)OMNI_NULL, (omnicode_trit_lift_source_t *)OMNI_NULL);                              // | || [A.5.1] VRD_S3B ||
  const enum omnicode_trit_lift_status s4 = omni_trit_lift_edge_probe();                                             // | || [A.5.1] VRD_S4  ||
  const enum omnicode_trit_lift_status gnd =                                                                         // | || [A.5.1] VRD_GN1 ||
      omni_trit_lift_t4_meet(s1, omni_trit_lift_t4_meet(s2, s4));                                                    // | || [A.5.1] VRD_GN2 ||
  const enum omnicode_trit_lift_cpi_signal mc =                                                                      // | || [A.5.1] VRD_MC1 ||
      OMNI_CATCH_OR(up_ok, omni_trit_lift_macro_from_ground(gnd), OMNI_TRIT_LIFT_CPI_TRIP);                          // | || [A.5.1] VRD_MC2 ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_RT1 ||
      up_ok, omni_trit_lift_t4_meet(omni_trit_lift_cpi_to_si(mc), s3), OMNI_TRIT_LIFT_HALT);                       // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves 5+3 byte packing, direction flips, and NULL fault traps work cleanly without    : || [A.6] HUMAN     ||
// ||   :   corrupting caller memory before Block 5 seals out Leaf 5 for Floor 0..7 consumers.                          : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 5 [TRIT_LIFT] 4x4 state-machine bench pinning 9 static pins,  : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, active 4-Signal Quad gating, 0xAF DAG independence, Macro CPI- & DAR_MAP.     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=prelude | subsystems=3 | archetype=c_header_abi                       : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 5 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 5 closing port (baton 0xAF -> prelude/trit). | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Trit-Lift Execution & 20B Flight Card | Z=0 EXECUTION ]------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0xAF passes independently of order/bytes only after 0x08 NULL_TRAP & 0x2F ready.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 meets Macro CPI- clarity (sec1/sec2/sec4) with Micro -SI (A.3) & Leaf 0..4A batons single-pass| || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 5 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status omni_trit_lift_flight_card_resolved_(                    // | || [C.1.1] FN_FCR1 ||
    const omnicode_trit_lift_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCR2 ||
    omnicode_trit_lift_source_t caller_src,                                                                          // | || [C.1.1] FN_FCS  ||
    omnicode_trit_lift_flight_card_t *OMNI_RESTRICT out_card,                                                        // | || [C.1.1] FN_FCR3 ||
    omnicode_trit_lift_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [C.1.1] FN_FCR4 ||
    omnicode_trit_lift_source_t *OMNI_RESTRICT out_src                                                               // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_trit_lift_cfg_t res_cfg = OMNI_TRIT_LIFT_DEFAULT_CFG;                                                     // | || [C.1.1] RES_CF  ||
  omnicode_trit_lift_source_t res_src = OMNI_TRIT_LIFT_SRC_FALLBACK;                                                 // | || [C.1.1] RES_SR  ||
  const uint32_t dia_seal = (uint32_t)OMNI_PRELUDE_DIALECT_SEALED;                                                   // | || [C.1.1] DIA_SL  ||
  const uint32_t atr_seal = (uint32_t)OMNI_PRELUDE_ATTRS_SEALED;                                                     // | || [C.1.1] ATR_SL  ||
  const uint32_t trd_seal = (uint32_t)OMNI_PRELUDE_TRIAD_SEALED;                                                     // | || [C.1.1] TRD_SL  ||
  const uint32_t wid_seal = (uint32_t)OMNI_PRELUDE_WIDTH_SEALED;                                                     // | || [C.1.1] WID_SL  ||
  const uint32_t bit_seal = (uint32_t)OMNI_PRELUDE_BITS_SEALED;                                                      // | || [C.1.1] BIT_SL  ||
  const bool bit_ok = (dia_seal != 0U) && (atr_seal != 0U) && (trd_seal != 0U)                                       // | || [C.1.1] BIT_OK1 ||
      && (wid_seal != 0U) && (bit_seal != 0U) && omni_bits_is_ready();                                               // | || [C.1.1] BIT_OK2 ||
  const uint8_t up_mask = (uint8_t)OMNI_CATCH_OR(bit_ok, OMNI_TRIT_LIFT_UPSTREAM_MASK, 0U);                          // | || [C.1.1] UP_MSK  ||
  const bool up_ok = (up_mask == (uint8_t)OMNI_TRIT_LIFT_UPSTREAM_MASK);                                             // | || [C.1.1] UP_OK   ||
  enum omnicode_trit_lift_status s1;                                                                                 // | || [C.1.1] VAR_S1  ||
  enum omnicode_trit_lift_status s2;                                                                                 // | || [C.1.1] VAR_S2  ||
  enum omnicode_trit_lift_status s3;                                                                                 // | || [C.1.1] VAR_S3  ||
  enum omnicode_trit_lift_status s4;                                                                                 // | || [C.1.1] VAR_S4  ||
  enum omnicode_trit_lift_cpi_signal macro_cpi;                                                                      // | || [C.1.1] VAR_MC  ||
  enum omnicode_trit_lift_status macro_st;                                                                           // | || [C.1.1] VAR_MS  ||
  enum omnicode_trit_lift_status final_st;                                                                           // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_trit_lift_sec1_always_pass(true);                                                                        // | || [C.1.1] RUN_S1  ||
  s2 = omni_trit_lift_sec2_never_fail();                                                                             // | || [C.1.1] RUN_S2  ||
  s3 = omni_trit_lift_triad_gate_core_(                                                                              // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_TRIT_LIFT_PROCEED, &res_cfg, &res_src);                                            // | || [C.1.1] RUN_S3B ||
  s4 = omni_trit_lift_edge_probe();                                                                                  // | || [C.1.1] RUN_S4  ||
  macro_cpi = omni_trit_lift_macro_from_ground(                                                                      // | || [C.1.1] RUN_MC1 ||
      omni_trit_lift_t4_meet(s1, omni_trit_lift_t4_meet(s2, s4)));                                                   // | || [C.1.1] RUN_MC2 ||
  if (!up_ok) {                                                                                                      // | || [C.1.1] UP_CL1  ||
    s1 = OMNI_TRIT_LIFT_HALT;                                                                                        // | || [C.1.1] UP_CL2  ||
    macro_cpi = OMNI_TRIT_LIFT_CPI_TRIP;                                                                             // | || [C.1.1] UP_CL3  ||
  }                                                                                                                  // | || [C.1.1] UP_CLE  ||
  macro_st = omni_trit_lift_cpi_to_si(macro_cpi);                                                                    // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_trit_lift_t4_meet(macro_st, s3), OMNI_TRIT_LIFT_HALT);                        // | || [C.1.1] TWIN_MT ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_trit_lift_t4_meet(final_st, OMNI_TRIT_LIFT_ROLLBACK);                                                // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_TRIT_LIFT_AWAIT)) {                                                                 // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_TRIT_LIFT_CUMULATIVE_MASK;                                                            // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_TRIT_LIFT_INTERFACE_REV;                                                  // | || [C.1.1] ST_REV  ||
  out_card->lo5_cap = res_cfg.lo5_cap;                                                                               // | || [C.1.1] ST_CAP  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = up_mask;                                                                                 // | || [C.1.1] ST_UPM  ||
  out_card->cfg_injected = (uint8_t)OMNI_TRIT_LIFT_CFG_INJECTED;                                                     // | || [C.1.1] ST_INJ  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] ST_S2   ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] ST_S3   ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->macro_cpi = (int8_t)macro_cpi;                                                                           // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] ST_MIC  ||
  out_card->final_t4 = (int8_t)final_st;                                                                             // | || [C.1.1] ST_FIN  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Populate Leaf 5 20B Flight Card preserving explicit 2-bit caller provenance (0..3). */                    // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [C.1.1] RET_FCF ||
omni_trit_lift_flight_card_from(                                                                                     // | || [C.1.1] FN_FCF1 ||
    const omnicode_trit_lift_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCF2 ||
    omnicode_trit_lift_source_t caller_src,                                                                          // | || [C.1.1] FN_FCF3 ||
    omnicode_trit_lift_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_trit_lift_flight_card_resolved_(cfg, caller_src, out_card,                                             // | || [C.1.1] FCF_DL1 ||
      (omnicode_trit_lift_cfg_t *)OMNI_NULL, (omnicode_trit_lift_source_t *)OMNI_NULL);                            // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 5 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x2F batons. */                   // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [C.1.1] RET_FC  ||
omni_trit_lift_flight_card(                                                                                          // | || [C.1.1] FN_FC1  ||
    const omnicode_trit_lift_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FC2  ||
    omnicode_trit_lift_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_trit_lift_flight_card_from(cfg, OMNI_TRIT_LIFT_SRC_DATA, out_card);                                  // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate preserving explicit 2-bit caller provenance (0..3). */                       // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [C.1.1] RET_EXF ||
omni_trit_lift_execute_from(                                                                                         // | || [C.1.1] FN_EF1  ||
    const omnicode_trit_lift_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EF2  ||
    omnicode_trit_lift_source_t caller_src,                                                                          // | || [C.1.1] FN_EF2B ||
    omnicode_trit_lift_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EF3  ||
    omnicode_trit_lift_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EF4  ||
    omnicode_trit_lift_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_trit_lift_flight_card_t card;                                                                             // | || [C.1.1] EX_CRD  ||
  omnicode_trit_lift_cfg_t res_cfg = OMNI_TRIT_LIFT_DEFAULT_CFG;                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_trit_lift_source_t res_src = OMNI_TRIT_LIFT_SRC_FALLBACK;                                                 // | || [C.1.1] EX_RSR  ||
  const enum omnicode_trit_lift_status card_st =                                                                     // | || [C.1.1] EX_BL1  ||
      omni_trit_lift_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                              // | || [C.1.1] EX_BL2  ||
  enum omnicode_trit_lift_status final_st;                                                                           // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_TRIT_LIFT_HALT);                                            // | || [C.1.1] EX_WHL  ||
    final_st = omni_trit_lift_t4_meet(card_st, OMNI_TRIT_LIFT_ROLLBACK);                                             // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_TRIT_LIFT_HALT, OMNI_TRIT_LIFT_ROLLBACK);                   // | || [C.1.1] EX_NMC  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NCW  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_RFW  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EX_WSR  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_WCD  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect closing gate: routes through Block 4 Flight Card before Body commit. */                   // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_trit_lift_status                                                          // | || [C.1.1] RET_EX  ||
omni_trit_lift_execute(                                                                                              // | || [C.1.1] FN_EX1  ||
    const omnicode_trit_lift_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EX2  ||
    omnicode_trit_lift_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EX3  ||
    omnicode_trit_lift_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EX4  ||
    omnicode_trit_lift_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_trit_lift_execute_from(cfg, OMNI_TRIT_LIFT_SRC_DATA, out_cfg, out_src, out_card);                    // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 5 Flight Card commits baton 0xAF cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_trit_lift_is_ready(void) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_RDY  ||
  const omnicode_trit_lift_cfg_t act_cfg = OMNI_TRIT_LIFT_DEFAULT_CFG;                                               // | || [C.1.1] RDY_CF  ||
  omnicode_trit_lift_flight_card_t card;                                                                             // | || [C.1.1] RDY_CD  ||
  const enum omnicode_trit_lift_status st = omni_trit_lift_flight_card(&act_cfg, &card);                             // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_TRIT_LIFT_AWAIT)                                                                                // | || [C.1.1] RDY_OK1 ||
      && (card.upstream_mask == (uint8_t)OMNI_TRIT_LIFT_UPSTREAM_MASK)                                               // | || [C.1.1] RDY_OK2 ||
      && (card.commit_ok != 0U) && (card.baton_mask == (uint8_t)OMNI_TRIT_LIFT_CUMULATIVE_MASK);                   // ==| || [C.1.1] RDY_OK3 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 5 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F suite, ideal lo5 & 0x2F clear; pass baton 0xAF )  | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, REV/flux or narrowed; rest 0xAF )     | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, NULL rail, >31/>7; baton 0 )    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> disarmed 0x08 NULL_TRAP, 0xFFFF poison or 0x2F breach )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 5 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives downstream floors and ASM TUs verifiable header identity and clean C++ linkage closure.       | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[prelude.h, sentinels, trit/codec.h, registers]      | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 0 Leaf 5 identity seal matching Block 1 @id. */                                   // | || [C.3.1] DOC_ID  ||
#define OMNI_PRELUDE_TRIT_LIFT_HEADER_ID "omnicode.track0.bedrock.prelude.trit_lift.h"                               // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 0 Leaf 5 Block 5 completion latch (1 = sealed, ASM-safe). */                           // | || [C.3.1] DOC_SL  ||
#define OMNI_PRELUDE_TRIT_LIFT_SEALED OMNI_U_CONST(1)                                                              // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0xAF strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving 5+3 packing, direction flips & NULL fault traps    : || [C.5] HUMAN     ||
// ||   :   hold cleanly before handing baton 0xAF forward to prelude.h, sentinels, trit/codec.h & registers.           : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   0x2F Leaf 0..4A readiness (order/bytes-free 0xAF DAG), exporting HEADER_ID/SEALED and closing extern "C".   : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, ideal lo5 & 0x2F clear, baton 0xAF passed.        : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, REV/flux or narrowed rests safely.    : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, NULL rail, >31/>7 or null sink refused.    : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; disarmed 0x08 NULL_TRAP, 0xFFFF poison or 0x2F breach locked.    : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Job 32:9 (open:WEB) [C56.32[-0-0+]]                                                      : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_PRELUDE_TRIT_LIFT_H */
