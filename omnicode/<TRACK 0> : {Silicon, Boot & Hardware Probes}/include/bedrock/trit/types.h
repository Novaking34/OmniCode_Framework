// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2C Leaf 0 Trit Types      | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, DualRail2..64, seams & laws.    | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 2C Leaf 0 brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/trit/types.h                       | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.trit.types.h                                                             | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2C Leaf 0 (Dual-Rail 2b Atoms, Pack/Wall Enums & DualRail2..64 PODs)     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_trit_leaf_0                                                              | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-13                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Balanced Ternary Silicon Substrate                                              | || [M.4] SYSTEM    ||
// || | @role          ASM-Safe Bit-Trit Tower Pins, DualRail2..64 PODs, Pack/Wall Enums & 8B/20B Leaf 0 Flight Cards   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2C Leaf 0 Trit Types Foundation)        | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) stack dual-rail bitplane checks, sign decoding, branchless negation & 6-rung lane probes    | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_pod | asm_safe                                                      | || [EXT] FORMAT    ||
// || | @width_ladder  2b atom / 3b T3 / 4b..128b DualRail2..64 / 5b Tribble3 / 8b Tryte5 / Word27 (27T)                | || [EXT] LADDER    ||
// || | @envelope      00=0 01=+1 10=-1 11=NULL | 6 DualRail rungs | 8 packs | 4 walls | MODE=0x08..0x0F | BATON=0x01   | || [EXT] ENVELOPE  ||
// || | @tags          domain:trit subsystem:types subsystems:3 class:c_header floor:2 leaf:0                           | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h (0xFF), sentinels/codes.h (0x01) | out: trit/{codec,arith,trit}.h, regs    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Reuses prelude.h (0xFF) OMNI_RAIL_* & sentinels/codes.h (0x01) traps; zero libc/heap.         | || [M.6] INVAR 2   ||
// || |                3. DualRail{2,4,8,16,32,64} (pos&neg)==0 (and DR2 hi-nibble==0) locks zero NULL contradictions.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezekiel 5:3                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "Thou shalt also take thereof a few in number, and bind them in thy skirts."                                : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web John 1:17                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "For the law was given through Moses. Grace and truth came through Jesus Christ."                           : || [Z:-1] LIGHT    ||
// ||   :   Coordinates: [C84.137[0+--+]] (Ezekiel 5:3) | [C107.60[-+-+-]] (John 1:17) dual-witness anchor              : || [Z:-1] COORD    ||
// ||   : @principle     Lock dual-rail atom codes, Bit-Trit Tower bounds, and POD sizes before any ternary codec       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f896d81ec25551e3a9eecdc0:bb8ea8ee614aa12af4d1c495e88e2c8456b8356a66e5447d      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns pairs of ordinary binary wires into clean balanced digits (-1, 0, +1, or fault): || [M.8] HUMAN     ||
// ||   :     plus fixed-size word packets spanning 4-bit nibbles up to 128-bit wide vectors with zero heap memory.     : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2C Leaf 0 exporting ASM-safe Bit-Trit Tower pins,        : || [M.8] ENGINE    ||
// ||   :     DualRail2..64 PODs, pack/wall enums, Tryte5 trap statuses, T4 helpers & 8B/20B Twin-Rail Flight Cards.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, Bit-Trit Tower bounds, DualRail2..64 PODs, W^X/zero-heap & V2 seal locked; yielding X -> Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Dual-Rail Atoms & Bit-Trit Pins | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2C Leaf 0 Trit Types Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2C Leaf 0 types leaf.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A Intake & Extern-C : Includes prelude.h (0xFF), sentinels/codes.h (0x01) & C++ extern "C". | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Bit-Trit Tower, DualRail2..64 bounds, mode bits, PODs & probes.| || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 4 clamped valves, legacy PODs & 8B/20B Twin-Rail cards.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience wire/word model + verified class=c_header posture.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2C Leaf 0 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across codec.h/arith.h/trit.h while giving clangd one clean doc root.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_TRIT_TYPES_H outside !__ASSEMBLER__ for GAS .S assembly parity.       | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2C Leaf 0 dual-rail atoms, Bit-Trit Tower & DualRail2..64 PODs. */                    // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_TRIT_TYPES_H                                                                         // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_TRIT_TYPES_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes Intake & Extern-C Baton | Z=0 FIREWALL ]-------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 prelude.h (0xFF), Floor 2A codes.h (0x01) & opens extern "C" under !__ASSEMBLER__.    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Floor 2C Leaf 0 -> Floor 0 + Floor 2A codes) keeping GAS .S pure.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes both upstream headers before !__ASSEMBLER__ so ASM inherits OMNI_U_CONST & 0xF3..0xFF.     | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Bit-Trit Tower, DualRail2..64, Mode & Probe Axioms | Z=0 AXIOMS ]----------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, Bit-Trit 1..8 (skip 6), DualRail2..64 widths/bounds, mode bits, POD sizes & probes.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps balanced ternary geometry immutable across ASM, C99..C23 & C++11..23 with zero magic literals.| || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe tower/rail/mode/POD axioms; O.3.2 mirrors axioms as hoverable enums & probes.   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Bit-Trit Tower, DualRail2..64 Bounds, Modes & Baton Pins ]------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2C Leaf 0 Trit Types ABI interface revision pin (Rev 5). */                               // | || [O.3.1] DOC_REV ||
#define OMNI_TRIT_TYPES_INTERFACE_REV OMNI_U_CONST(5)                                                              // ==| || [PIN] REV=5     ||
#ifndef OMNI_TRIT_INTERFACE_REV                                                                                      // | || [O.3.1] CHK_TRV ||
/** @brief Track 0 Floor 2C balanced ternary silicon module ABI revision pinned to Rev 5. */                         // | || [O.3.1] DOC_TRV ||
#define OMNI_TRIT_INTERFACE_REV OMNI_TRIT_TYPES_INTERFACE_REV                                                      // ==| || [PIN] TR_REV5   ||
#endif /* OMNI_TRIT_INTERFACE_REV */                                                                                 // | || [O.3.1] END_TRV ||
#if (OMNI_TRIT_INTERFACE_REV != OMNI_TRIT_TYPES_INTERFACE_REV)                                                       // | || [O.3.1] CLM_TRV ||
#error "O.3 OMNI_TRIT_INTERFACE_REV diverged from OMNI_TRIT_TYPES_INTERFACE_REV (5)"                                 // | || [O.3.1] ERR_TRV ||
#endif                                                                                                               // | || [O.3.1] END_CTV ||
/** @brief Active rung count in the Track 0 Bit-Trit Tower (1, 2, 3, 4, 5, 7, 8). */                                 // | || [O.3.1] DOC_RNG ||
#define OMNI_TRIT_TOWER_ACTIVE_RUNGS OMNI_U_CONST(7)                                                                 // | || [PIN] RUNGS=7   ||
/** @brief Binary rung skipped (3^3=27 fits 5b; 3^4=81 needs 7b). */                                                 // | || [O.3.1] DOC_SKP ||
#define OMNI_TRIT_TOWER_SKIP_RUNG OMNI_U_CONST(6)                                                                    // | || [PIN] SKIP=6    ||
/** @brief Binary wires per dual-rail trit (00=0, 01=+1, 10=-1, 11=NULL). */                                         // | || [O.3.1] DOC_WIR ||
#define OMNI_TRIT_DUAL_RAIL_BITS OMNI_U_CONST(2)                                                                     // | || [PIN] BITS=2    ||
/** @brief Canonical 8-bit Packing Map layout count (8 modes). */                                                    // | || [O.3.1] DOC_PKC ||
#define OMNI_TRIT_PACK_MODE_COUNT OMNI_U_CONST(8)                                                                    // | || [PIN] PACKS=8   ||
/** @brief Distinct arithmetic overflow wall policy modes (trap, hold, wrap, carry). */                              // | || [O.3.1] DOC_WLC ||
#define OMNI_TRIT_WALL_POLICY_COUNT OMNI_U_CONST(4)                                                                  // | || [PIN] WALLS=4   ||
/** @brief Balanced trits per 5-bit Tribble3 (3^3=27, -13..+13). */                                                  // | || [O.3.1] DOC_T3T ||
#define OMNI_TRIBBLE3_TRITS OMNI_U_CONST(3)                                                                          // | || [PIN] TRIB_T=3  ||
/** @brief Payload state count of one balanced 3-trit Tribble3 (3^3 = 27). */                                        // | || [O.3.1] DOC_T3S ||
#define OMNI_TRIBBLE3_STATES OMNI_U_CONST(27)                                                                      // ==| || [PIN] TRIB_27   ||
/** @brief Minimum signed balanced value representable in Tribble3 (-13). */                                         // | || [O.3.1] DOC_T3M ||
#define OMNI_TRIBBLE3_SIGNED_MIN (-13)                                                                               // | || [PIN] TRIB_MN   ||
/** @brief Maximum signed balanced value representable in Tribble3 (+13). */                                         // | || [O.3.1] DOC_T3X ||
#define OMNI_TRIBBLE3_SIGNED_MAX 13                                                                                  // | || [PIN] TRIB_MX   ||
/** @brief Architectural Word27 trit count (3^27 = 7,625,597,484,987). */                                            // | || [O.3.1] DOC_W27 ||
#define OMNI_WORD27_TRITS OMNI_U_CONST(27)                                                                           // | || [PIN] W27=27    ||
/** @brief Maximum positive signed balanced Word27 integer (+3,812,798,742,493). */                                  // | || [O.3.1] DOC_W2M ||
#define OMNI_WORD27_SIGNED_MAX 3812798742493LL                                                                       // | || [PIN] W27_MAX   ||
/** @brief Exact Word27 balanced state span 3^27 (7,625,597,484,987 states). */                                      // | || [O.3.1] DOC_W2S ||
#define OMNI_WORD27_STATES 7625597484987ULL                                                                          // | || [PIN] W27_ST    ||
/** @brief Canonical 2:1 DualRail width rung count ({4,8,16,32,64,128}b <-> {2,4,8,16,32,64}t). */                   // | || [O.3.1] DOC_DRC ||
#define OMNI_TRIT_DUAL_RAIL_RUNG_COUNT OMNI_U_CONST(6)                                                               // | || [PIN] DR_RNG6   ||
/** @brief DualRail2 trit count (2 trits packed in 4-bit low nibble, 1 byte POD). */                                 // | || [O.3.1] DOC_D2T ||
#define OMNI_DUAL_RAIL2_TRITS OMNI_U_CONST(2)                                                                        // | || [PIN] DR2_T=2   ||
/** @brief DualRail2 active binary bit width (4 bits = 2 dual-rail trits). */                                        // | || [O.3.1] DOC_D2B ||
#define OMNI_DUAL_RAIL2_BITS OMNI_U_CONST(4)                                                                         // | || [PIN] DR2_B=4   ||
/** @brief DualRail2 storage size in bytes (1 byte; high nibble reserved 0). */                                      // | || [O.3.1] DOC_D2Y ||
#define OMNI_DUAL_RAIL2_BYTES OMNI_U_CONST(1)                                                                        // | || [PIN] DR2_1B    ||
/** @brief DualRail2 balanced state count (3^2 = 9 states, -4..+4). */                                               // | || [O.3.1] DOC_D2S ||
#define OMNI_DUAL_RAIL2_STATES OMNI_U_CONST(9)                                                                       // | || [PIN] DR2_S=9   ||
/** @brief Signed ceiling of a 2-trit dual-rail nibble word ((3^2 - 1) / 2 = 4). */                                  // | || [O.3.1] DOC_D2M ||
#define OMNI_DUAL_RAIL2_SIGNED_MAX 4                                                                                 // | || [PIN] DR2_MAX   ||
/** @brief DualRail2 2-bit per-rail lane mask (0x03). */                                                             // | || [O.3.1] DOC_D2L ||
#define OMNI_DUAL_RAIL2_LANE_MASK OMNI_U_CONST(0x03)                                                                 // | || [PIN] DR2_LMSK  ||
/** @brief DualRail2 active low-nibble mask (0x0F). */                                                               // | || [O.3.1] DOC_D2R ||
#define OMNI_DUAL_RAIL2_RAW_MASK OMNI_U_CONST(0x0F)                                                                  // | || [PIN] DR2_RMSK  ||
/** @brief DualRail2 reserved upper-nibble mask (0xF0; must stay zero when clean). */                                // | || [O.3.1] DOC_D2H ||
#define OMNI_DUAL_RAIL2_HI_MASK OMNI_U_CONST(0xF0)                                                                   // | || [PIN] DR2_HMSK  ||
/** @brief DualRail2 shift placing the 2-bit negative rail above bits 0..1. */                                       // | || [O.3.1] DOC_D2N ||
#define OMNI_DUAL_RAIL2_NEG_SHIFT OMNI_U_CONST(2)                                                                    // | || [PIN] DR2_NSH   ||
/** @brief DualRail4 trit count (4 trits packed in 8-bit byte, 1 byte POD). */                                       // | || [O.3.1] DOC_D4T ||
#define OMNI_DUAL_RAIL4_TRITS OMNI_U_CONST(4)                                                                        // | || [PIN] DR4_T=4   ||
/** @brief DualRail4 active binary bit width (8 bits = 4 dual-rail trits). */                                        // | || [O.3.1] DOC_D4B ||
#define OMNI_DUAL_RAIL4_BITS OMNI_U_CONST(8)                                                                         // | || [PIN] DR4_B=8   ||
/** @brief DualRail4 storage size in bytes (1 byte planar nibble pair). */                                           // | || [O.3.1] DOC_D4Y ||
#define OMNI_DUAL_RAIL4_BYTES OMNI_U_CONST(1)                                                                        // | || [PIN] DR4_1B    ||
/** @brief DualRail4 balanced state count (3^4 = 81 states, -40..+40). */                                            // | || [O.3.1] DOC_D4S ||
#define OMNI_DUAL_RAIL4_STATES OMNI_U_CONST(81)                                                                      // | || [PIN] DR4_S=81  ||
/** @brief Signed ceiling of a 4-trit dual-rail byte word ((3^4 - 1) / 2 = 40). */                                   // | || [O.3.1] DOC_D4M ||
#define OMNI_DUAL_RAIL4_SIGNED_MAX 40                                                                                // | || [PIN] DR4_MAX   ||
/** @brief DualRail4 4-bit per-rail lane mask (0x0F). */                                                             // | || [O.3.1] DOC_D4L ||
#define OMNI_DUAL_RAIL4_LANE_MASK OMNI_U_CONST(0x0F)                                                                 // | || [PIN] DR4_LMSK  ||
/** @brief DualRail4 shift placing the 4-bit negative rail above bits 0..3. */                                       // | || [O.3.1] DOC_D4N ||
#define OMNI_DUAL_RAIL4_NEG_SHIFT OMNI_U_CONST(4)                                                                    // | || [PIN] DR4_NSH   ||
/** @brief DualRail8 trit count (8 trits across 16 bits, 2 bytes). */                                                // | || [O.3.1] DOC_D8T ||
#define OMNI_DUAL_RAIL8_TRITS OMNI_U_CONST(8)                                                                        // | || [PIN] DR8_T=8   ||
/** @brief DualRail8 binary bit width (16 bits). */                                                                  // | || [O.3.1] DOC_D8B ||
#define OMNI_DUAL_RAIL8_BITS OMNI_U_CONST(16)                                                                        // | || [PIN] DR8_B=16  ||
/** @brief DualRail8 storage size in bytes (2 bytes). */                                                             // | || [O.3.1] DOC_D8Y ||
#define OMNI_DUAL_RAIL8_BYTES OMNI_U_CONST(2)                                                                        // | || [PIN] DR8_2B    ||
/** @brief Signed ceiling of an 8-trit dual-rail bench word ((3^8 - 1) / 2 = 3280). */                               // | || [O.3.1] DOC_D8M ||
#define OMNI_DUAL_RAIL8_SIGNED_MAX 3280                                                                              // | || [PIN] DR8_MAX   ||
/** @brief Exact DualRail8 balanced state span (3^8 = 6561 states). */                                               // | || [O.3.1] DOC_D8S ||
#define OMNI_DUAL_RAIL8_STATES 6561ULL                                                                               // | || [PIN] DR8_ST    ||
/** @brief DualRail16 trit count (16 trits across 32 bits, 4 bytes). */                                              // | || [O.3.1] DOC_16T ||
#define OMNI_DUAL_RAIL16_TRITS OMNI_U_CONST(16)                                                                      // | || [PIN] DR16_T16  ||
/** @brief DualRail16 binary bit width (32 bits). */                                                                 // | || [O.3.1] DOC_16B ||
#define OMNI_DUAL_RAIL16_BITS OMNI_U_CONST(32)                                                                       // | || [PIN] DR16_B32  ||
/** @brief DualRail16 storage size in bytes (4 bytes). */                                                            // | || [O.3.1] DOC_16Y ||
#define OMNI_DUAL_RAIL16_BYTES OMNI_U_CONST(4)                                                                       // | || [PIN] DR16_4B   ||
/** @brief Signed ceiling of a 16-trit dual-rail bench word ((3^16 - 1) / 2 = 21,523,360). */                        // | || [O.3.1] DOC_16M ||
#define OMNI_DUAL_RAIL16_SIGNED_MAX 21523360L                                                                        // | || [PIN] DR16_MAX  ||
/** @brief Exact DualRail16 balanced state span (3^16 = 43,046,721 states). */                                       // | || [O.3.1] DOC_16S ||
#define OMNI_DUAL_RAIL16_STATES 43046721ULL                                                                          // | || [PIN] DR16_ST   ||
/** @brief DualRail32 trit count (32 trits across 64 bits, 8 bytes). */                                              // | || [O.3.1] DOC_32T ||
#define OMNI_DUAL_RAIL32_TRITS OMNI_U_CONST(32)                                                                      // | || [PIN] DR32_T32  ||
/** @brief DualRail32 binary bit width (64 bits). */                                                                 // | || [O.3.1] DOC_32B ||
#define OMNI_DUAL_RAIL32_BITS OMNI_U_CONST(64)                                                                       // | || [PIN] DR32_B64  ||
/** @brief DualRail32 storage size in bytes (8 bytes). */                                                            // | || [O.3.1] DOC_32Y ||
#define OMNI_DUAL_RAIL32_BYTES OMNI_U_CONST(8)                                                                       // | || [PIN] DR32_8B   ||
/** @brief Signed ceiling of a 32-trit dual-rail bench word ((3^32 - 1) / 2). */                                     // | || [O.3.1] DOC_32M ||
#define OMNI_DUAL_RAIL32_SIGNED_MAX 926510094425920LL                                                                // | || [PIN] DR32_MAX  ||
/** @brief Exact DualRail32 balanced state span (3^32 = 1,853,020,188,851,841 states). */                            // | || [O.3.1] DOC_32S ||
#define OMNI_DUAL_RAIL32_STATES 1853020188851841ULL                                                                  // | || [PIN] DR32_ST   ||
/** @brief DualRail64 trit count (64 trits across 128 bits, 16 bytes, C99-portable). */                              // | || [O.3.1] DOC_64T ||
#define OMNI_DUAL_RAIL64_TRITS OMNI_U_CONST(64)                                                                      // | || [PIN] DR64_T64  ||
/** @brief DualRail64 binary bit width (128 bits; 2 x 64-bit bitplanes). */                                          // | || [O.3.1] DOC_64B ||
#define OMNI_DUAL_RAIL64_BITS OMNI_U_CONST(128)                                                                      // | || [PIN] DR64_B128 ||
/** @brief DualRail64 storage size in bytes (16 bytes; CHERI & 128b SIMD aligned). */                                // | || [O.3.1] DOC_64Y ||
#define OMNI_DUAL_RAIL64_BYTES OMNI_U_CONST(16)                                                                      // | || [PIN] DR64_16B  ||
/** @brief Single-bit mask (1) used in branchless dual-rail atom extraction. */                                      // | || [O.3.1] DOC_BM1 ||
#define OMNI_TRIT_TYPES_BIT_MASK1 OMNI_U_CONST(1)                                                                    // | || [PIN] BIT_M1    ||
/** @brief Two-bit wire mask (3) isolating a 2-bit dual-rail atom. */                                                // | || [O.3.1] DOC_BM2 ||
#define OMNI_TRIT_TYPES_BIT_MASK2 OMNI_U_CONST(3)                                                                    // | || [PIN] BIT_M2    ||
/** @brief Bit shift (1) separating the +1 wire (bit 0) from the -1 wire (bit 1). */                                 // | || [O.3.1] DOC_SH1 ||
#define OMNI_TRIT_TYPES_RAIL_SHIFT OMNI_U_CONST(1)                                                                   // | || [PIN] RAIL_SH1  ||
/** @brief Mode lane bit 0: 2-bit dual-rail T4 atom encode/decode active (0x01). */                                  // | || [O.3.1] DOC_M0  ||
#define OMNI_TRIT_TYPES_MODE_ATOMS OMNI_U_CONST(0x01)                                                                // | || [PIN] MODE_ATM  ||
/** @brief Mode lane bit 1: sub-word DualRail2/DualRail4 (4b/8b) carriers active (0x02). */                          // | || [O.3.1] DOC_M1  ||
#define OMNI_TRIT_TYPES_MODE_SUBWORD OMNI_U_CONST(0x02)                                                              // | || [PIN] MODE_SUB  ||
/** @brief Mode lane bit 2: word/vector DualRail8..64 (16b..128b) carriers active (0x04). */                         // | || [O.3.1] DOC_M2  ||
#define OMNI_TRIT_TYPES_MODE_WORDS OMNI_U_CONST(0x04)                                                                // | || [PIN] MODE_WRD  ||
/** @brief Mode lane bit 3: mandatory 11=NULL hardware contradiction lock (0x08). */                                 // | || [O.3.1] DOC_M3  ||
#define OMNI_TRIT_TYPES_MODE_NULL_LOCK OMNI_U_CONST(0x08)                                                          // ==| || [PIN] NULL_LCK  ||
/** @brief Full 4-lane Leaf 0 Trit Types mode mask (0x0F). */                                                        // | || [O.3.1] DOC_MAL ||
#define OMNI_TRIT_TYPES_MODE_ALL OMNI_U_CONST(0x0F)                                                                  // | || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_TRIT_TYPES_MODE_ALL (4). */                                      // | || [O.3.1] DOC_MCT ||
#define OMNI_TRIT_TYPES_MODE_COUNT OMNI_U_CONST(4)                                                                   // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_TRIT_TYPES_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                     // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 2A Leaf 0 sentinels/codes.h baton bit (0x01). */                                  // | || [O.3.1] DOC_UP2 ||
#define OMNI_TRIT_TYPES_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                        // | || [PIN] UP_CDS_01 ||
/** @brief Floor 2C Leaf 0 own DAG bit (0x01 = types.h). */                                                          // | || [O.3.1] DOC_LBT ||
#define OMNI_TRIT_TYPES_LEAF_BIT OMNI_U_CONST(0x01)                                                                  // | || [PIN] LEAF_01   ||
/** @brief Floor 2C Leaf 0 baton bit handed forward to codec.h, arith.h & trit.h (0x01). */                          // | || [O.3.1] DOC_BTB ||
#define OMNI_TRIT_TYPES_BATON_BIT OMNI_TRIT_TYPES_LEAF_BIT                                                         // ==| || [PIN] BATON_01  ||
/** @brief Cumulative Floor 2C mask through Leaf 0 (types = 0x01). */                                                // | || [O.3.1] DOC_CMK ||
#define OMNI_TRIT_TYPES_CUMULATIVE_MASK OMNI_TRIT_TYPES_LEAF_BIT                                                     // | || [PIN] CUMUL_01  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x01). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_TRIT_TYPES_BATON_MASK OMNI_TRIT_TYPES_CUMULATIVE_MASK                                                   // | || [PIN] BMASK_01  ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_trit_types_cfg_t POD (8 B). */                                     // | || [O.3.1] DOC_CFB ||
#define OMNI_TRIT_TYPES_CFG_BYTES OMNI_U_CONST(8)                                                                    // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_trit_types_flight_card_t POD (20 B). */                            // | || [O.3.1] DOC_FCB ||
#define OMNI_TRIT_TYPES_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                           // | || [PIN] FC_20B    ||
/** @brief Exact ABI byte size of stack-only omnicode_trit_rung_spec_t POD (24 B). */                                // | || [O.3.1] DOC_RSB ||
#define OMNI_TRIT_RUNG_SPEC_BYTES OMNI_U_CONST(24)                                                                   // | || [PIN] RSPEC_24B ||
/** @brief Exact ABI byte size of stack-only omnicode_trit_rung_table_t POD (168 B). */                              // | || [O.3.1] DOC_RTB ||
#define OMNI_TRIT_RUNG_TABLE_BYTES OMNI_U_CONST(168)                                                                 // | || [PIN] RTBL_168B ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors & Named Fault-Probe Sentinels (!__ASSEMBLER__) ]--------------------------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2C Leaf 0 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_trit_types_axioms {                                                                                    // | || [O.3.2] EN_AX   ||
  OMNI_TRIT_TYPES_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 0 ABI version pin. */                             // | || [AX] REV=5      ||
  OMNI_TRIT_TYPES_AXIOM_DR_RUNGS = 6,    /**< Six 2:1 DualRail width rungs (4b..128b). */                            // | || [AX] RUNGS=6    ||
  OMNI_TRIT_TYPES_AXIOM_PACKS = 8,       /**< Eight canonical 8-bit packing layouts. */                              // | || [AX] PACKS=8    ||
  OMNI_TRIT_TYPES_AXIOM_WALLS = 4,       /**< Four arithmetic overflow wall policies. */                             // | || [AX] WALLS=4    ||
  OMNI_TRIT_TYPES_AXIOM_CFG_BYTES = 8,   /**< Fixed 8-byte Leaf 0 policy POD size. */                                // | || [AX] CFG=8      ||
  OMNI_TRIT_TYPES_AXIOM_FC_BYTES = 20,   /**< Fixed 20-byte Leaf 0 Flight Card POD size. */                          // | || [AX] FC=20      ||
  OMNI_TRIT_TYPES_AXIOM_BATON = 0x01     /**< Floor 2C Leaf 0 baton bit handed to codec.h. */                        // | || [AX] BATON=0X01 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Void 8-bit poison sentinel (0xFF) tripping NULL:HALT in validation probes. */                             // | || [O.3.2] DOC_V8  ||
#define OMNI_TRIT_TYPES_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                        // | || [PIN] VOID_U8   ||
/** @brief Void 16-bit poison sentinel (0xFFFF) tripping NULL:HALT in lane probes. */                                // | || [O.3.2] DOC_V16 ||
#define OMNI_TRIT_TYPES_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                    // | || [PIN] VOID_U16  ||
/** @brief Void 32-bit revision poison sentinel (0xFFFFFFFF) tripping NULL:HALT. */                                  // | || [O.3.2] DOC_V32 ||
#define OMNI_TRIT_TYPES_VOID_REV32 ((uint32_t)0xFFFFFFFFUL)                                                          // | || [PIN] VOID_U32  ||
/** @brief Void 64-bit poison sentinel (~0ULL) tripping NULL:HALT in 128b planes. */                                 // | || [O.3.2] DOC_V64 ||
#define OMNI_TRIT_TYPES_VOID_U64 (~((uint64_t)0U))                                                                   // | || [PIN] VOID_U64  ||
/** @brief Stale Rev 4 version probe verifying -1:ROLLBACK on revision skew. */                                      // | || [O.3.2] DOC_ST4 ||
#define OMNI_TRIT_TYPES_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                       // | || [PIN] STALE_R4  ||
/** @brief Disarmed NULL_LOCK mode mask (0x07) proving fail-closed -2:HALT. */                                       // | || [O.3.2] DOC_BNL ||
#define OMNI_TRIT_TYPES_POISON_NO_NULL_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                            // | || [PIN] NO_NL_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits. */                                      // | || [O.3.2] DOC_BMH ||
#define OMNI_TRIT_TYPES_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                               // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = ATOMS|SUBWORD|NULL_LOCK) yielding 0:AWAIT. */                            // | || [O.3.2] DOC_NRW ||
#define OMNI_TRIT_TYPES_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                  // | || [PIN] NRW_0B    ||
/** @brief Invalid boolean flag probe (2) proving -1:ROLLBACK on non-binary flags. */                                // | || [O.3.2] DOC_BFL ||
#define OMNI_TRIT_TYPES_BAD_BOOL_FLAG ((uint8_t)OMNI_U_CONST(2))                                                     // | || [PIN] BAD_BL2   ||
/** @brief Invalid wall policy probe (4) proving -1:ROLLBACK beyond WALL_CARRY. */                                   // | || [O.3.2] DOC_BWL ||
#define OMNI_TRIT_TYPES_BAD_WALL_POLICY ((uint8_t)OMNI_U_CONST(4))                                                   // | || [PIN] BAD_WL4   ||
/** @brief Invalid odd lane width probe (6 bits) proving -1:ROLLBACK on skipped rung 6. */                           // | || [O.3.2] DOC_BL6 ||
#define OMNI_TRIT_TYPES_BAD_LANE_BITS6 ((uint16_t)OMNI_U_CONST(6))                                                   // | || [PIN] BAD_LN6   ||
/** @brief Probe pattern 0x55/0xAA verifying alternating DualRail8 clean negation. */                                // | || [O.3.2] DOC_P55 ||
#define OMNI_TRIT_TYPES_PROBE_ALT_LO8 ((uint8_t)OMNI_U_CONST(0x55))                                                  // | || [PIN] ALT_55    ||
/** @brief Complement probe pattern 0xAA verifying alternating DualRail8 clean negation. */                          // | || [O.3.2] DOC_PAA ||
#define OMNI_TRIT_TYPES_PROBE_ALT_HI8 ((uint8_t)OMNI_U_CONST(0xAA))                                                  // | || [PIN] ALT_AA    ||
/** @brief Probe collision mask 0x04 verifying DualRail8 11=NULL fault detection. */                                 // | || [O.3.2] DOC_PC4 ||
#define OMNI_TRIT_TYPES_PROBE_COLLIDE8 ((uint8_t)OMNI_U_CONST(0x04))                                                 // | || [PIN] COL_04    ||
/** @brief Probe dirty upper-nibble DualRail2 byte (0x10) proving upper bits fail clean. */                          // | || [O.3.2] DOC_D2D ||
#define OMNI_TRIT_TYPES_PROBE_DIRTY_DR2 ((uint8_t)OMNI_U_CONST(0x10))                                                // | || [PIN] DR2_D10   ||
/** @brief Probe signed out-of-range integer (2) proving omni_t4_from_i8 returns NULL. */                            // | || [O.3.2] DOC_SO2 ||
#define OMNI_TRIT_TYPES_PROBE_BAD_I8 2                                                                               // | || [PIN] BAD_I8_2  ||
/** @brief Probe raw wire candidate (4) proving omni_t4_clamp traps values >= 3. */                                  // | || [O.3.2] DOC_RW4 ||
#define OMNI_TRIT_TYPES_PROBE_RAW_OOB ((uint8_t)OMNI_U_CONST(4))                                                     // | || [PIN] RAW_OOB4  ||
/** @brief Probe 16-bit alternating pattern (0x55AA) for DualRail16 round-trip checks. */                            // | || [O.3.2] DOC_A16 ||
#define OMNI_TRIT_TYPES_PROBE_ALT_16A ((uint16_t)OMNI_U_CONST(0x55AA))                                               // | || [PIN] ALT16_A   ||
/** @brief Complement 16-bit alternating pattern (0xAA55) for DualRail16 checks. */                                  // | || [O.3.2] DOC_B16 ||
#define OMNI_TRIT_TYPES_PROBE_ALT_16B ((uint16_t)OMNI_U_CONST(0xAA55))                                               // | || [PIN] ALT16_B   ||
/** @brief Probe 32-bit alternating pattern (0x0F0F0F0FUL) for DualRail32 checks. */                                 // | || [O.3.2] DOC_A32 ||
#define OMNI_TRIT_TYPES_PROBE_ALT_32A ((uint32_t)0x0F0F0F0FUL)                                                       // | || [PIN] ALT32_A   ||
/** @brief Complement 32-bit alternating pattern (0xF0F0F0F0UL) for DualRail32 checks. */                            // | || [O.3.2] DOC_B32 ||
#define OMNI_TRIT_TYPES_PROBE_ALT_32B ((uint32_t)0xF0F0F0F0UL)                                                       // | || [PIN] ALT32_B   ||
/** @brief Probe 64-bit alternating pattern for DualRail64 128-bit vector checks. */                                 // | || [O.3.2] DOC_A64 ||
#define OMNI_TRIT_TYPES_PROBE_ALT_64A ((uint64_t)0x00FF00FF00FF00FFULL)                                              // | || [PIN] ALT64_A   ||
/** @brief Complement 64-bit alternating pattern for DualRail64 128-bit vector checks. */                            // | || [O.3.2] DOC_B64 ||
#define OMNI_TRIT_TYPES_PROBE_ALT_64B ((uint64_t)0xFF00FF00FF00FF00ULL)                                              // | || [PIN] ALT64_B   ||
/** @brief Canary sentinel tag (0xC0DEC0DEUL) proving zero mutation on faulted sinks. */                             // | || [O.3.2] DOC_CNY ||
#define OMNI_TRIT_TYPES_CANARY_TAG ((uint32_t)0xC0DEC0DEUL)                                                          // | || [PIN] CANARY    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Trit Policy Clamps & Legacy + Twin-Rail Trit Types PODs | Z=0 FALLBACK ]------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 4 valves & defines DualRail2..64 + 8B/20B Twin-Rail PODs.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Leaf 0 policy tunable inside O.3 rails while preserving 100% C/Rust FFI ABI for trit/ & regs. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps mode/strict/subword/wall; O.4.3 defines legacy & Twin-Rail PODs.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 0 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_TRIT_TYPES_HAS_GEN_CONFIG 1                                                                             // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TRIT_TYPES_HAS_GEN_CONFIG                                                                               // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_TRIT_TYPES_HAS_GEN_CONFIG 0                                                                             // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2C Leaf 0 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_TRIT_TYPES_HAS_GEN_CONFIG                                                   // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_TRIT_TYPES_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                        // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_TRIT_TYPES_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_TRIT_TYPES_DEF_MODE_MASK) || defined(OMNI_TRIT_TYPES_STRICT_NULL_TRAP)                            // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or STRICT_NULL_TRAP override applied. */                 // | || [O.4.1] DOC_IN2 ||
#define OMNI_TRIT_TYPES_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_TRIT_TYPES_ENABLE_SUBWORD_RAILS) || defined(OMNI_TRIT_TYPES_DEFAULT_WALL)                         // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D ENABLE_SUBWORD_RAILS or DEFAULT_WALL override set. */                  // | || [O.4.1] DOC_IN3 ||
#define OMNI_TRIT_TYPES_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 trit types fallback defaults apply. */                 // | || [O.4.1] DOC_IN0 ||
#define OMNI_TRIT_TYPES_CFG_INJECTED 0                                                                               // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Trit Types Policy Valves & Immutable O.3 Axiom Clamps ]-------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_TRIT_TYPES_DEF_MODE_MASK                                                                                // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 0 mode mask (default 0x0F; bit 3 NULL_LOCK mandatory). */                        // | || [O.4.2] DOC_MOD ||
#define OMNI_TRIT_TYPES_DEF_MODE_MASK OMNI_TRIT_TYPES_MODE_ALL                                                       // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_TRIT_TYPES_DEF_MODE_MASK */                                                                           // | || [O.4.2] END_MOD ||
#ifndef OMNI_TRIT_TYPES_STRICT_NULL_TRAP                                                                             // | || [O.4.2] IF_NUL  ||
/** @brief Strict 11=NULL hardware contradiction trap valve (default 1, clamped [0..1]). */                          // | || [O.4.2] DOC_NUL ||
#define OMNI_TRIT_TYPES_STRICT_NULL_TRAP OMNI_U_CONST(1)                                                             // | || [DFLT] NUL=1    ||
#endif /* OMNI_TRIT_TYPES_STRICT_NULL_TRAP */                                                                        // | || [O.4.2] END_NUL ||
#ifndef OMNI_TRIT_TYPES_ENABLE_SUBWORD_RAILS                                                                         // | || [O.4.2] IF_SUB  ||
/** @brief Sub-word DualRail2/DualRail4 (4b/8b) lane enable valve (default 1, clamped [0..1]). */                    // | || [O.4.2] DOC_SUB ||
#define OMNI_TRIT_TYPES_ENABLE_SUBWORD_RAILS OMNI_U_CONST(1)                                                         // | || [DFLT] SUB=1    ||
#endif /* OMNI_TRIT_TYPES_ENABLE_SUBWORD_RAILS */                                                                    // | || [O.4.2] END_SUB ||
#ifndef OMNI_TRIT_TYPES_DEFAULT_WALL                                                                                 // | || [O.4.2] IF_WAL  ||
/** @brief Default arithmetic overflow wall posture (default 0 = TRAP, clamped [0..3]). */                           // | || [O.4.2] DOC_WAL ||
#define OMNI_TRIT_TYPES_DEFAULT_WALL OMNI_U_CONST(0)                                                                 // | || [DFLT] WAL=0    ||
#endif /* OMNI_TRIT_TYPES_DEFAULT_WALL */                                                                            // | || [O.4.2] END_WAL ||
#if (((OMNI_TRIT_TYPES_DEF_MODE_MASK) & OMNI_TRIT_TYPES_MODE_NULL_LOCK) == OMNI_U_CONST(0))                          // | || [O.4.2] CLM_NL  ||
#error "O.4 OMNI_TRIT_TYPES_DEF_MODE_MASK must keep bit 3 (0x08 NULL_LOCK) armed"                                    // | || [O.4.2] ERR_NL  ||
#endif                                                                                                               // | || [O.4.2] END_CNL ||
#if ((OMNI_TRIT_TYPES_DEF_MODE_MASK) > OMNI_TRIT_TYPES_MODE_ALL)                                                     // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_TRIT_TYPES_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                         // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_TRIT_TYPES_STRICT_NULL_TRAP) > OMNI_U_CONST(1))                                                           // | || [O.4.2] CLM_STN ||
#error "O.4 OMNI_TRIT_TYPES_STRICT_NULL_TRAP must lie in [0..1]"                                                     // | || [O.4.2] ERR_STN ||
#endif                                                                                                               // | || [O.4.2] END_CSN ||
#if ((OMNI_TRIT_TYPES_ENABLE_SUBWORD_RAILS) > OMNI_U_CONST(1))                                                       // | || [O.4.2] CLM_SUB ||
#error "O.4 OMNI_TRIT_TYPES_ENABLE_SUBWORD_RAILS must lie in [0..1]"                                                 // | || [O.4.2] ERR_SUB ||
#endif                                                                                                               // | || [O.4.2] END_CSB ||
#if ((OMNI_TRIT_TYPES_DEFAULT_WALL) >= OMNI_TRIT_WALL_POLICY_COUNT)                                                  // | || [O.4.2] CLM_WAL ||
#error "O.4 OMNI_TRIT_TYPES_DEFAULT_WALL must lie in [0..3]"                                                         // | || [O.4.2] ERR_WAL ||
#endif                                                                                                               // | || [O.4.2] END_CWL ||
// || | ---[ O.4.3: Preserved Trit Enums, DualRail2..64 PODs & 8B/20B Twin-Rail Cards (!__ASSEMBLER__) ]--------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Canonical 4-state balanced ternary atom mapped 1:1 to OMNI_RAIL_* bit pairs. */                           // | || [O.4.3] DOC_T4E ||
enum omnicode_t4_trit {                                                                                              // | || [O.4.3] ENUM_T4 ||
  OMNI_T4_ZERO = OMNI_RAIL_ZERO, /**< 00: Neutral balanced zero flux equilibrium. */                                 // | || [O.4.3] T4_ZERO ||
  OMNI_T4_POS1 = OMNI_RAIL_POS1, /**< 01: Positive +1 wire assertion rail. */                                        // | || [O.4.3] T4_POS1 ||
  OMNI_T4_NEG1 = OMNI_RAIL_NEG1, /**< 10: Negative -1 wire assertion rail. */                                        // | || [O.4.3] T4_NEG1 ||
  OMNI_T4_NULL = OMNI_RAIL_NULL  /**< 11: Hardware contradiction / NULL fault trap. */                               // | || [O.4.3] T4_NULL ||
};                                                                                                                   // | || [O.4.3] END_T4  ||
/** @brief All 8 canonical byte packing layouts across the Track 0 Bit-Trit Tower. */                                // | || [O.4.3] DOC_PKE ||
enum omnicode_pack_mode {                                                                                            // | || [O.4.3] ENUM_PK ||
  OMNI_PACK_MODE_8 = 0,     /**< Dense Tryte5 byte (243 data states + 13 Tryte5 sentinels). */                       // | || [O.4.3] PK_8    ||
  OMNI_PACK_MODE_7_1 = 1,   /**< 7-bit W^X ASCII payload + 1-bit parity/lock flag. */                                // | || [O.4.3] PK_7_1  ||
  OMNI_PACK_MODE_5_3 = 2,   /**< 5-bit Tribble3 lo5 + 3-bit directed T3 packet hi3. */                               // | || [O.4.3] PK_5_3  ||
  OMNI_PACK_MODE_4_4 = 3,   /**< Dual 4-bit T4 nibble or DualRail4 planar byte carrier. */                           // | || [O.4.3] PK_4_4  ||
  OMNI_PACK_MODE_4_2_2 = 4, /**< 4-bit op/wall tag + two 2-bit dual-rail trits. */                                   // | || [O.4.3] PK_4_22 ||
  OMNI_PACK_MODE_3_3_2 = 5, /**< Two 3-bit T3 packets + one 2-bit dual-rail trit. */                                 // | || [O.4.3] PK_3_32 ||
  OMNI_PACK_MODE_4X2 = 6,   /**< Quad 2-bit dual-rail trit lane (4 trits = 81 states). */                            // | || [O.4.3] PK_4X2  ||
  OMNI_PACK_MODE_8X1 = 7    /**< Eight 1-bit switches or Track 0 8-bit limb bitmask. */                              // | || [O.4.3] PK_8X1  ||
};                                                                                                                   // | || [O.4.3] END_PK  ||
/** @brief Four deterministic arithmetic overflow wall policies governed by Track 0 ABI. */                          // | || [O.4.3] DOC_WLE ||
enum omnicode_wall_policy {                                                                                          // | || [O.4.3] ENUM_WL ||
  OMNI_WALL_TRAP = 0,  /**< Overflow returns NULL poison across lane & signals T4 halt. */                           // | || [O.4.3] WL_TRAP ||
  OMNI_WALL_HOLD = 1,  /**< Overflow saturates at plane minimum (-max) or maximum (+max). */                         // | || [O.4.3] WL_HOLD ||
  OMNI_WALL_WRAP = 2,  /**< Overflow wraps modulo 3^k across balanced radix window. */                               // | || [O.4.3] WL_WRAP ||
  OMNI_WALL_CARRY = 3  /**< Overflow emits carry trit out while retaining low k trits. */                            // | || [O.4.3] WL_CRRY ||
};                                                                                                                   // | || [O.4.3] END_WL  ||
/** @brief Deterministic fault status codes mapped directly onto Tryte5 trap sentinels. */                           // | || [O.4.3] DOC_STE ||
enum omnicode_trit_status {                                                                                          // | || [O.4.3] ENUM_ST ||
  OMNI_TRIT_OK = 0,                             /**< Clean ternary operation with zero trap. */                      // | || [O.4.3] ST_OK   ||
  OMNI_TRIT_ERR_NULL = OMNI_SENTINEL_HALT,      /**< 0xF3 protective halt on 11=NULL fault. */                       // | || [O.4.3] ST_NULL ||
  OMNI_TRIT_ERR_DIV_ZERO = OMNI_TRAP_BUS,       /**< 0xF8 bus trap on ternary division by 0. */                      // | || [O.4.3] ST_DIVZ ||
  OMNI_TRIT_ERR_OVERFLOW = OMNI_TRAP_BOUNDS,    /**< 0xF9 bounds trap on arithmetic overflow. */                     // | || [O.4.3] ST_OVF  ||
  OMNI_TRIT_ERR_PARITY = OMNI_TRAP_PARITY_CRC   /**< 0xFB parity trap on corrupt encoding. */                        // | || [O.4.3] ST_PAR  ||
};                                                                                                                   // | || [O.4.3] END_ST  ||
/** @brief 2-trit packed nibble dual-rail carrier (4b active in 1B POD: [neg1:0<<2|pos1:0]). */                      // | || [O.4.3] DOC_DR2 ||
struct omnicode_dual_rail2 {                                                                                         // | || [O.4.3] S_DR2   ||
  uint8_t raw; /**< Low nibble [3:2]=neg, [1:0]=pos; upper nibble [7:4] reserved 0. */                               // | || [O.4.3] DR2_RAW ||
};                                                                                                                   // | || [O.4.3] E_DR2   ||
typedef struct omnicode_dual_rail2 omnicode_dual_rail2_t;                                                            // | || [O.4.3] TD_DR2  ||
/** @brief 4-trit planar byte dual-rail carrier (8b in 1B POD: [neg3:0<<4|pos3:0]). */                               // | || [O.4.3] DOC_DR4 ||
struct omnicode_dual_rail4 {                                                                                         // | || [O.4.3] S_DR4   ||
  uint8_t raw; /**< Planar nibbles: low [3:0]=pos (+1), high [7:4]=neg (-1); 81 states. */                           // | || [O.4.3] DR4_RAW ||
};                                                                                                                   // | || [O.4.3] E_DR4   ||
typedef struct omnicode_dual_rail4 omnicode_dual_rail4_t;                                                            // | || [O.4.3] TD_DR4  ||
/** @brief 8-trit planar dual-rail word (16 bits, 2 bytes; matches Rust DualRail8 #[repr(C)]). */                    // | || [O.4.3] DOC_DR8 ||
struct omnicode_dual_rail8 {                                                                                         // | || [O.4.3] S_DR8   ||
  uint8_t pos; /**< +1 bitplane for lanes 0..7 (bit i = 1 sets +1 when neg bit i = 0). */                            // | || [O.4.3] DR8_POS ||
  uint8_t neg; /**< -1 bitplane for lanes 0..7 (bit i = 1 sets -1; both 1 = NULL fault). */                          // | || [O.4.3] DR8_NEG ||
};                                                                                                                   // | || [O.4.3] E_DR8   ||
typedef struct omnicode_dual_rail8 omnicode_dual_rail8_t;                                                            // | || [O.4.3] TD_DR8  ||
/** @brief 16-trit planar dual-rail workbench word (32 bits total, 4 bytes; #[repr(C)]). */                          // | || [O.4.3] DOC_D16 ||
struct omnicode_dual_rail16 {                                                                                        // | || [O.4.3] S_DR16  ||
  uint16_t pos; /**< +1 bitplane across 16 trit lanes. */                                                            // | || [O.4.3] D16_POS ||
  uint16_t neg; /**< -1 bitplane across 16 trit lanes. */                                                            // | || [O.4.3] D16_NEG ||
};                                                                                                                   // | || [O.4.3] E_DR16  ||
typedef struct omnicode_dual_rail16 omnicode_dual_rail16_t;                                                          // | || [O.4.3] TD_DR16 ||
/** @brief 32-trit planar dual-rail word (64 bits total, 8 bytes; hosts full Word27). */                             // | || [O.4.3] DOC_D32 ||
struct omnicode_dual_rail32 {                                                                                        // | || [O.4.3] S_DR32  ||
  uint32_t pos; /**< +1 bitplane across 32 trit lanes. */                                                            // | || [O.4.3] D32_POS ||
  uint32_t neg; /**< -1 bitplane across 32 trit lanes. */                                                            // | || [O.4.3] D32_NEG ||
};                                                                                                                   // | || [O.4.3] E_DR32  ||
typedef struct omnicode_dual_rail32 omnicode_dual_rail32_t;                                                          // | || [O.4.3] TD_DR32 ||
/** @brief 64-trit planar dual-rail wide vector (128 bits total, 16 bytes; C99-portable). */                         // | || [O.4.3] DOC_D64 ||
struct omnicode_dual_rail64 {                                                                                        // | || [O.4.3] S_DR64  ||
  uint64_t pos; /**< +1 bitplane across 64 trit lanes (C99 portable, zero __int128). */                              // | || [O.4.3] D64_POS ||
  uint64_t neg; /**< -1 bitplane across 64 trit lanes (C99 portable, zero __int128). */                              // | || [O.4.3] D64_NEG ||
};                                                                                                                   // | || [O.4.3] E_DR64  ||
typedef struct omnicode_dual_rail64 omnicode_dual_rail64_t;                                                          // | || [O.4.3] TD_DR64 ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_trit_types_source {                                                                            // | || [O.4.3] SRC_ENM ||
  OMNI_TRIT_TYPES_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                               // | || [O.4.3] SRC_FLB ||
  OMNI_TRIT_TYPES_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                           // | || [O.4.3] SRC_CFG ||
  OMNI_TRIT_TYPES_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                // | || [O.4.3] SRC_DAT ||
  OMNI_TRIT_TYPES_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                               // | || [O.4.3] SRC_CFD ||
} omnicode_trit_types_source_t;                                                                                      // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 0 Trit Types resolution & gates (+1/0/-1/-2). */                   // | || [O.4.3] DOC_T4S ||
typedef enum omnicode_trit_types_status {                                                                            // | || [O.4.3] ST_ENUM ||
  OMNI_TRIT_TYPES_PROCEED = 1,   /**< Nominal +1:PROCEED: 0x0F mode, strict trap & 6 rungs ok. */                    // | || [+1] PROCEED    ||
  OMNI_TRIT_TYPES_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, narrowed mode or subword off. */                   // | || [0] AWAIT       ||
  OMNI_TRIT_TYPES_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, corridor or bad wall/lane. */                   // | || [-1] ROLLBACK   ||
  OMNI_TRIT_TYPES_HALT = -2      /**< Fail-closed NULL:HALT (-2): NULL_LOCK off, void or 0xF3. */                    // | || [NULL] HALT     ||
} omnicode_trit_types_status_t;                                                                                      // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_trit_types_cpi_signal {                                                                        // | || [O.4.3] CPI_ENM ||
  OMNI_TRIT_TYPES_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed 0xFF/0x01 ground & 6-rung ABI. */                      // | || [+1] CPI_CLEAR  ||
  OMNI_TRIT_TYPES_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or narrow. */                    // | || [0] CPI_CATCH   ||
  OMNI_TRIT_TYPES_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on corridor drift. */                       // | || [-1] CPI_THROW  ||
  OMNI_TRIT_TYPES_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory breaker on void or lock off. */                     // | || [NULL] CPI_TRIP ||
} omnicode_trit_types_cpi_signal_t;                                                                                  // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Leaf 0 Trit Types policy card (4B align, 0 pad, #[repr(C)] ABI). */                     // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_trit_types_cfg {                                                                             // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;     /**< Interface rev matching OMNI_TRIT_TYPES_INTERFACE_REV (0..3). */                     // | || [POD] VERSION   ||
  uint8_t mode_mask;        /**< Active Leaf 0 mode mask in [0x08..0x0F] (byte 4). */                                // | || [POD] MODE_MSK  ||
  uint8_t strict_null_trap; /**< Strict 11=NULL hardware contradiction trap [0..1] (byte 5). */                      // | || [POD] NULL_TRP  ||
  uint8_t subword_rails;    /**< Sub-word DualRail2/DualRail4 enable switch [0..1] (byte 6). */                      // | || [POD] SUBWORD   ||
  uint8_t default_wall;     /**< Default overflow wall policy in [0..3] (byte 7). */                                 // | || [POD] DEF_WALL  ||
} omnicode_trit_types_cfg_t;                                                                                       // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 0 DualRail pins, T4 & 0x01 baton. */                         // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_trit_types_flight_card {                                                                     // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;  /**< Interface rev matching OMNI_TRIT_TYPES_INTERFACE_REV (0..3). */                      // | || [FC] INTF_REV   ||
  uint16_t tribble_states; /**< Canonical Tribble3 state count == 27 (bytes 4..5). */                                // | || [FC] TRIB_27    ||
  uint8_t dual_rail_rungs; /**< Canonical 2:1 DualRail rung count == 6 (byte 6). */                                  // | || [FC] DR_RNG6    ||
  uint8_t mode_mask;       /**< Resolved Leaf 0 mode mask in [0x08..0x0F] (byte 7). */                               // | || [FC] MODE_MSK   ||
  uint8_t default_wall;    /**< Resolved default overflow wall policy in [0..3] (byte 8). */                         // | || [FC] DEF_WALL   ||
  uint8_t upstream_mask;   /**< Active upstream Floor 2A codes baton 0x01 (byte 9). */                               // | || [FC] UP_MASK    ||
  uint8_t source;          /**< Provenance omnicode_trit_types_source_t (0..3, byte 10). */                          // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                         // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;      /**< Block 4 A.1 static/geometry caliber verdict (byte 12). */                            // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;    /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                       // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;       /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                      // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 DualRail2..64 & width edge emergence (byte 15). */                       // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;        /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                       // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                          // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                     // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Floor 2C Leaf 0 baton (0x01 on commit_ok=1, else 0, byte 19). */                     // | || [FC] BATON_MSK  ||
} omnicode_trit_types_flight_card_t;                                                                               // ==| || [FC] END_FC     ||
/** @brief Internal short alias for Rev 5 axiom inside single-line default POD initializer. */                       // | || [O.4.3] DOC_SR1 ||
#define OMNI_TT_R OMNI_TRIT_TYPES_AXIOM_REV                                                                          // | || [O.4.3] SH_REV  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_TYPES_DEF_MODE_MASK. */                                    // | || [O.4.3] DOC_SR2 ||
#define OMNI_TT_M ((uint8_t)OMNI_TRIT_TYPES_DEF_MODE_MASK)                                                           // | || [O.4.3] SH_MOD  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_TYPES_STRICT_NULL_TRAP. */                                 // | || [O.4.3] DOC_SR3 ||
#define OMNI_TT_N ((uint8_t)OMNI_TRIT_TYPES_STRICT_NULL_TRAP)                                                        // | || [O.4.3] SH_NUL  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_TYPES_ENABLE_SUBWORD_RAILS. */                             // | || [O.4.3] DOC_SR4 ||
#define OMNI_TT_S ((uint8_t)OMNI_TRIT_TYPES_ENABLE_SUBWORD_RAILS)                                                    // | || [O.4.3] SH_SUB  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_TYPES_DEFAULT_WALL. */                                     // | || [O.4.3] DOC_SR5 ||
#define OMNI_TT_W ((uint8_t)OMNI_TRIT_TYPES_DEFAULT_WALL)                                                            // | || [O.4.3] SH_WAL  ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 trit types policy valves. */                     // | || [O.4.3] DOC_INI ||
#define OMNI_TRIT_TYPES_DEFAULT_CFG {OMNI_TT_R, OMNI_TT_M, OMNI_TT_N, OMNI_TT_S, OMNI_TT_W}                          // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline u8 aliases for un-overridden survival fallback policy card. */                          // | || [O.4.3] DOC_FB  ||
#define OMNI_TT_FM ((uint8_t)OMNI_TRIT_TYPES_MODE_ALL)                                                               // | || [O.4.3] FB_MOD  ||
#define OMNI_TT_FN ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_NUL  ||
#define OMNI_TT_FS ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_SUB  ||
#define OMNI_TT_FW ((uint8_t)OMNI_WALL_TRAP)                                                                         // | || [O.4.3] FB_WAL  ||
/** @brief Pure baseline survival fallback POD initializer pinned directly to O.3 ideal rails. */                    // | || [O.4.3] DOC_FBC ||
#define OMNI_TRIT_TYPES_FALLBACK_CFG {OMNI_TT_R, OMNI_TT_FM, OMNI_TT_FN, OMNI_TT_FS, OMNI_TT_FW}                     // | || [O.4.3] FLBK_CF ||
/** @brief Stack-only 24B DualRail rung descriptor hydrated from data/abi/trit/trit.toml. */                         // | || [O.4.3] DOC_RSP ||
typedef struct omnicode_trit_rung_spec {                                                                             // | || [O.4.3] RSP_STR ||
  uint64_t radix_states;    /**< Exact 3^trits states (0ULL for >u64 64t, bytes 0..7). */                            // | || [POD] R_STATE   ||
  int64_t max_signed;       /**< Signed ceiling (3^k-1)/2 (0LL for 64t, bytes 8..15). */                             // | || [POD] R_MAXS    ||
  uint16_t bits;            /**< Binary lane bits {4, 8, 16, 32, 64, 128} (bytes 16..17). */                         // | || [POD] R_BITS    ||
  uint8_t trits;            /**< Balanced trit count {2, 4, 8, 16, 32, 64} (byte 18). */                             // | || [POD] R_TRITS   ||
  uint8_t storage_bytes;    /**< Storage POD bytes {1, 1, 2, 4, 8, 16} (byte 19). */                                 // | || [POD] R_BYTES   ||
  uint8_t is_subword;       /**< Sub-word flag (1 for DualRail2/4, 0 for 8..64, byte 20). */                         // | || [POD] R_SUBW    ||
  uint8_t reserved_pad[3];  /**< Explicit zero ABI padding to 24B (bytes 21..23). */                                 // | || [POD] R_PAD3    ||
} omnicode_trit_rung_spec_t;                                                                                       // ==| || [POD] END_RSP   ||
/** @brief Stack-only 168B DualRail+Word27 ladder POD for Floor 5 readers/trit.h hydration. */                       // | || [O.4.3] DOC_RTB ||
typedef struct omnicode_trit_rung_table {                                                                            // | || [O.4.3] RTB_STR ||
  uint64_t word27_states;   /**< Exact Word27 state span 3^27 (bytes 0..7). */                                       // | || [POD] W27_ST    ||
  int64_t word27_max_signed; /**< Exact Word27 ceiling +3,812,798,742,493 (bytes 8..15). */                          // | || [POD] W27_MX    ||
  omnicode_trit_rung_spec_t rungs[OMNI_TRIT_DUAL_RAIL_RUNG_COUNT]; /**< 6 DualRail rungs. */                         // | || [POD] RUNGS6    ||
  uint32_t interface_rev;   /**< Interface rev pinned to Rev 5 (bytes 160..163). */                                  // | || [POD] RT_REV    ||
  uint8_t rung_count;       /**< Active DualRail rung count == 6 (byte 164). */                                      // | || [POD] RT_CNT    ||
  uint8_t source;           /**< Provenance omnicode_trit_types_source_t (0..3, byte 165). */                        // | || [POD] RT_SRC    ||
  uint8_t reserved_pad[2];  /**< Explicit zero ABI padding to 168B (bytes 166..167). */                              // | || [POD] RT_PAD2   ||
} omnicode_trit_rung_table_t;                                                                                      // ==| || [POD] END_RTB   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Sets fixed wire colors (00=0, 01=+1, 10=-1, 11=fault), pack shapes, overflow walls,    : || [O.5] HUMAN     ||
// ||   :   and six clean carrier sizes from 4-bit nibbles up to 128-bit wide vectors before any math or packing runs.  : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 2C Leaf 0 over prelude (0xFF) & : || [O.5] ENGINE    ||
// ||   :   sentinels/codes (0x01): ASM-safe Bit-Trit pins, clamped valves, DualRail2..64 PODs & 8B/20B Twin-Rail cards.: || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Bit-Trit Tower, DualRail2..64 PODs & 4-lane policy valves verified; yielding custody across OPENING --> BODY. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Dual-Rail Atoms, DualRail2..64 & Policy   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Atoms & DualRail2..64 | [B.2] Policy Gate | [B.3] Lanes & Status | [B.4] Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Operational Leaf 0 Cogs (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   Atoms & DualRail2..64 : 2b wire ops, pack/wall checks & 6-width DualRail{2..64} helpers.     | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Policy & Lattice Gate : t4_meet(), validate_cfg() & Null-Sink-Dominant resolve_cfg().        | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Lanes & Status Probes : default/fallback_cfg(), 4..128b lane classifier & protocol_status(). | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY & Contract   : Z=-1 stewardship summary & 6-key @body_contract (subsystems=3).      | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Dual-Rail 2b Atom Ops, Taxonomy Checks & DualRail2..64 Helpers | Z=0 COGS ]-------------------+ || [B.1] RAILS     ||
// || | DOC: WHAT - Implements 2-bit dual-rail atom ops, pack/wall predicates & uniform DualRail{2,4,8,16,32,64} helpers| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps balanced wire conversions, trap detection & branchless negation O(1) with zero libc or heap.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 handles 2b atoms & Tryte5 status mapping; B.1.2 covers all 6 DualRail widths (4b..128b).      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Dual-Rail 2-Bit Atom Conversion, T3 Mapping & Pack/Wall/Status Predicates ]------------------------ | || [B.1.1] ATOMS   ||
/** @brief Clamp raw 2-bit wire atom cleanly; any value >= 3 becomes OMNI_T4_NULL. */                                // | || [B.1.1] DOC_CLM ||
OMNI_NODISCARD static inline enum omnicode_t4_trit omni_t4_clamp(uint8_t raw) OMNI_NOEXCEPT {                        // | || [B.1.1] FN_CLM  ||
  if (raw > (uint8_t)OMNI_T4_NEG1) {                                                                                 // | || [B.1.1] CLM_IF  ||
    return OMNI_T4_NULL;                                                                                             // | || [B.1.1] CLM_NUL ||
  }                                                                                                                  // | || [B.1.1] CLM_EN  ||
  return (enum omnicode_t4_trit)raw;                                                                               // ==| || [B.1.1] CLM_RET ||
}                                                                                                                    // | || [B.1.1] END_CLM ||
/** @brief Return true iff 2-bit wire atom is valid data (00=0, 01=+1, 10=-1). */                                    // | || [B.1.1] DOC_VAL ||
OMNI_NODISCARD static inline bool omni_t4_is_valid(uint8_t raw) OMNI_NOEXCEPT {                                      // | || [B.1.1] FN_VAL  ||
  return raw <= (uint8_t)OMNI_T4_NEG1;                                                                             // ==| || [B.1.1] VAL_RET ||
}                                                                                                                    // | || [B.1.1] END_VAL ||
/** @brief Return true iff wire atom is hardware contradiction 11=NULL (or >= 3). */                                 // | || [B.1.1] DOC_NUL ||
OMNI_NODISCARD static inline bool omni_t4_is_null(uint8_t raw) OMNI_NOEXCEPT {                                       // | || [B.1.1] FN_NUL  ||
  return raw >= (uint8_t)OMNI_T4_NULL;                                                                             // ==| || [B.1.1] NUL_RET ||
}                                                                                                                    // | || [B.1.1] END_NUL ||
/** @brief Decode 2-bit dual-rail wire to {-1,0,+1}; sets *ok_out=false and returns 0 on 11=NULL. */                 // | || [B.1.1] DOC_TI8 ||
OMNI_NODISCARD static inline int8_t omni_t4_to_i8(uint8_t raw, bool *ok_out) OMNI_NOEXCEPT {                         // | || [B.1.1] FN_TI8  ||
  const unsigned int m1 = (unsigned int)OMNI_TRIT_TYPES_BIT_MASK1;                                                   // | || [B.1.1] TI8_M1  ||
  const unsigned int sh = (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT;                                                  // | || [B.1.1] TI8_SH  ||
  if (ok_out != OMNI_NULL) {                                                                                         // | || [B.1.1] TI8_OKP ||
    *ok_out = false;                                                                                                 // | || [B.1.1] TI8_CLR ||
  }                                                                                                                  // | || [B.1.1] TI8_ENP ||
  if (raw >= (uint8_t)OMNI_T4_NULL) {                                                                                // | || [B.1.1] TI8_NUL ||
    return 0;                                                                                                        // | || [B.1.1] TI8_R0  ||
  }                                                                                                                  // | || [B.1.1] TI8_ENN ||
  if (ok_out != OMNI_NULL) {                                                                                         // | || [B.1.1] TI8_STP ||
    *ok_out = true;                                                                                                  // | || [B.1.1] TI8_TRU ||
  }                                                                                                                  // | || [B.1.1] TI8_ENT ||
  return (int8_t)((int)((unsigned int)raw & m1) - (int)(((unsigned int)raw >> sh) & m1));                          // ==| || [B.1.1] TI8_RET ||
}                                                                                                                    // | || [B.1.1] END_TI8 ||
/** @brief Encode {-1, 0, +1} into omnicode_t4_trit; out-of-range fails closed to NULL. */                           // | || [B.1.1] DOC_FI8 ||
OMNI_NODISCARD static inline enum omnicode_t4_trit omni_t4_from_i8(int v) OMNI_NOEXCEPT {                            // | || [B.1.1] FN_FI8  ||
  if (v == 0) {                                                                                                      // | || [B.1.1] FI8_Z   ||
    return OMNI_T4_ZERO;                                                                                             // | || [B.1.1] FI8_RZ  ||
  }                                                                                                                  // | || [B.1.1] FI8_EZ  ||
  if (v == 1) {                                                                                                      // | || [B.1.1] FI8_P   ||
    return OMNI_T4_POS1;                                                                                             // | || [B.1.1] FI8_RP  ||
  }                                                                                                                  // | || [B.1.1] FI8_EP  ||
  if (v == -1) {                                                                                                     // | || [B.1.1] FI8_N   ||
    return OMNI_T4_NEG1;                                                                                             // | || [B.1.1] FI8_RN  ||
  }                                                                                                                  // | || [B.1.1] FI8_EN  ||
  return OMNI_T4_NULL;                                                                                             // ==| || [B.1.1] FI8_RNL ||
}                                                                                                                    // | || [B.1.1] END_FI8 ||
/** @brief Branchless negation swap across 2-bit wires (00->00, 01->10, 10->01, 11->11). */                          // | || [B.1.1] DOC_FLP ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.1.1] RET_FLP ||
omni_t4_flip_rail(uint8_t raw) OMNI_NOEXCEPT {                                                                       // | || [B.1.1] FN_FLP  ||
  const unsigned int m1 = (unsigned int)OMNI_TRIT_TYPES_BIT_MASK1;                                                   // | || [B.1.1] FLP_M1  ||
  const unsigned int sh = (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT;                                                  // | || [B.1.1] FLP_SH  ||
  const unsigned int r = (unsigned int)omni_t4_clamp(raw);                                                           // | || [B.1.1] FLP_M2  ||
  return (enum omnicode_t4_trit)(((r & m1) << sh) | ((r >> sh) & m1));                                             // ==| || [B.1.1] FLP_RET ||
}                                                                                                                    // | || [B.1.1] END_FLP ||
/** @brief Pack clamped dual-rail wire with forward direction bit via Floor 0 OMNI_T3_MAKE. */                       // | || [B.1.1] DOC_TFD ||
OMNI_NODISCARD static inline uint8_t omni_t4_to_t3_fwd(uint8_t raw) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_TFD  ||
  return (uint8_t)OMNI_T3_MAKE(OMNI_DIR_FWD, (uint8_t)omni_t4_clamp(raw));                                         // ==| || [B.1.1] TFD_RET ||
}                                                                                                                    // | || [B.1.1] END_TFD ||
/** @brief Pack clamped dual-rail wire with reverse direction bit via Floor 0 OMNI_T3_MAKE. */                       // | || [B.1.1] DOC_TRV ||
OMNI_NODISCARD static inline uint8_t omni_t4_to_t3_rev(uint8_t raw) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_TRV  ||
  return (uint8_t)OMNI_T3_MAKE(OMNI_DIR_REV, (uint8_t)omni_t4_clamp(raw));                                         // ==| || [B.1.1] TRV_RET ||
}                                                                                                                    // | || [B.1.1] END_TRV ||
/** @brief Return true iff candidate byte-packing mode lies in [0..OMNI_TRIT_PACK_MODE_COUNT-1]. */                  // | || [B.1.1] DOC_PKV ||
OMNI_NODISCARD static inline bool omni_pack_mode_is_valid(uint8_t mode) OMNI_NOEXCEPT {                              // | || [B.1.1] FN_PKV  ||
  return mode < (uint8_t)OMNI_TRIT_PACK_MODE_COUNT;                                                                // ==| || [B.1.1] PKV_RET ||
}                                                                                                                    // | || [B.1.1] END_PKV ||
/** @brief Return true iff candidate wall policy lies in [0..OMNI_TRIT_WALL_POLICY_COUNT-1]. */                      // | || [B.1.1] DOC_WLV ||
OMNI_NODISCARD static inline bool omni_wall_policy_is_valid(uint8_t wall) OMNI_NOEXCEPT {                            // | || [B.1.1] FN_WLV  ||
  return wall < (uint8_t)OMNI_TRIT_WALL_POLICY_COUNT;                                                              // ==| || [B.1.1] WLV_RET ||
}                                                                                                                    // | || [B.1.1] END_WLV ||
/** @brief Project Tryte5-backed omnicode_trit_status onto Leaf 0 quad-state -SI control status. */                  // | || [B.1.1] DOC_S2T ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [B.1.1] RET_S2T ||
omni_trit_status_to_t4(enum omnicode_trit_status st) OMNI_NOEXCEPT {                                                 // | || [B.1.1] FN_S2T  ||
  if (st == OMNI_TRIT_OK) {                                                                                          // | || [B.1.1] S2T_OK  ||
    return OMNI_TRIT_TYPES_PROCEED;                                                                                  // | || [B.1.1] S2T_PRD ||
  }                                                                                                                  // | || [B.1.1] S2T_EOK ||
  if ((st == OMNI_TRIT_ERR_DIV_ZERO) || (st == OMNI_TRIT_ERR_OVERFLOW)                                               // | || [B.1.1] S2T_RB1 ||
      || (st == OMNI_TRIT_ERR_PARITY)) {                                                                             // | || [B.1.1] S2T_RB2 ||
    return OMNI_TRIT_TYPES_ROLLBACK;                                                                                 // | || [B.1.1] S2T_RBK ||
  }                                                                                                                  // | || [B.1.1] S2T_ERB ||
  return OMNI_TRIT_TYPES_HALT;                                                                                     // ==| || [B.1.1] S2T_HLT ||
}                                                                                                                    // | || [B.1.1] END_S2T ||
// || | ---[ B.1.2: Uniform DualRail{2,4,8,16,32,64} Constructors, Clean/Null Traps & Branchless Negation ]-----------  | || [B.1.2] DUALR   ||
/** @brief Construct a 2-trit packed nibble word (4b active: [neg1:0<<2|pos1:0], hi nibble 0). */                    // | || [B.1.2] DOC_M2  ||
OMNI_NODISCARD static inline omnicode_dual_rail2_t                                                                   // | || [B.1.2] RET_M2  ||
omni_dual_rail2_make(uint8_t pos, uint8_t neg) OMNI_NOEXCEPT {                                                       // | || [B.1.2] FN_M2   ||
  const unsigned int lm = (unsigned int)OMNI_DUAL_RAIL2_LANE_MASK;                                                   // | || [B.1.2] M2_LM   ||
  const unsigned int sh = (unsigned int)OMNI_DUAL_RAIL2_NEG_SHIFT;                                                   // | || [B.1.2] M2_SH   ||
  omnicode_dual_rail2_t w;                                                                                           // | || [B.1.2] M2_VAR  ||
  w.raw = (uint8_t)(((unsigned int)pos & lm) | (((unsigned int)neg & lm) << sh));                                    // | || [B.1.2] M2_RAW  ||
  return w;                                                                                                        // ==| || [B.1.2] M2_RET  ||
}                                                                                                                    // | || [B.1.2] END_M2  ||
/** @brief Extract 2-bit positive bitplane [1:0] from a DualRail2 packed nibble carrier. */                          // | || [B.1.2] DOC_P2  ||
OMNI_NODISCARD static inline uint8_t omni_dual_rail2_pos(omnicode_dual_rail2_t w) OMNI_NOEXCEPT {                    // | || [B.1.2] FN_P2   ||
  return (uint8_t)((unsigned int)w.raw & (unsigned int)OMNI_DUAL_RAIL2_LANE_MASK);                                 // ==| || [B.1.2] P2_RET  ||
}                                                                                                                    // | || [B.1.2] END_P2  ||
/** @brief Extract 2-bit negative bitplane [3:2] from a DualRail2 packed nibble carrier. */                          // | || [B.1.2] DOC_G2  ||
OMNI_NODISCARD static inline uint8_t omni_dual_rail2_neg(omnicode_dual_rail2_t w) OMNI_NOEXCEPT {                    // | || [B.1.2] FN_G2   ||
  const unsigned int lm = (unsigned int)OMNI_DUAL_RAIL2_LANE_MASK;                                                   // | || [B.1.2] G2_LM   ||
  const unsigned int sh = (unsigned int)OMNI_DUAL_RAIL2_NEG_SHIFT;                                                   // | || [B.1.2] G2_SH   ||
  return (uint8_t)(((unsigned int)w.raw >> sh) & lm);                                                              // ==| || [B.1.2] G2_RET  ||
}                                                                                                                    // | || [B.1.2] END_G2  ||
/** @brief True iff DualRail2 holds zero 11=NULL collisions and reserved upper nibble [7:4]==0. */                   // | || [B.1.2] DOC_C2  ||
OMNI_NODISCARD static inline bool omni_dual_rail2_is_clean(omnicode_dual_rail2_t w) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_C2   ||
  const unsigned int hi = (unsigned int)w.raw & (unsigned int)OMNI_DUAL_RAIL2_HI_MASK;                               // | || [B.1.2] C2_HI   ||
  const unsigned int p = (unsigned int)omni_dual_rail2_pos(w);                                                       // | || [B.1.2] C2_P    ||
  const unsigned int n = (unsigned int)omni_dual_rail2_neg(w);                                                       // | || [B.1.2] C2_N    ||
  return (hi == 0U) && ((p & n) == 0U);                                                                            // ==| || [B.1.2] C2_RET  ||
}                                                                                                                    // | || [B.1.2] END_C2  ||
/** @brief True iff DualRail2 carries any 11=NULL lane collision or dirty upper nibble. */                           // | || [B.1.2] DOC_H2  ||
OMNI_NODISCARD static inline bool omni_dual_rail2_has_null(omnicode_dual_rail2_t w) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_H2   ||
  return !omni_dual_rail2_is_clean(w);                                                                             // ==| || [B.1.2] H2_RET  ||
}                                                                                                                    // | || [B.1.2] END_H2  ||
/** @brief Negate DualRail2 swapping [1:0]<->[3:2] while preserving dirty [7:4] upper bits. */                       // | || [B.1.2] DOC_N2  ||
OMNI_NODISCARD static inline omnicode_dual_rail2_t                                                                   // | || [B.1.2] RET_N2  ||
omni_dual_rail2_negate(omnicode_dual_rail2_t w) OMNI_NOEXCEPT {                                                      // | || [B.1.2] FN_N2   ||
  const unsigned int hi = (unsigned int)w.raw & (unsigned int)OMNI_DUAL_RAIL2_HI_MASK;                               // | || [B.1.2] N2_HI   ||
  const unsigned int sh = (unsigned int)OMNI_DUAL_RAIL2_NEG_SHIFT;                                                   // | || [B.1.2] N2_SH   ||
  const unsigned int p = (unsigned int)omni_dual_rail2_pos(w);                                                       // | || [B.1.2] N2_P    ||
  const unsigned int n = (unsigned int)omni_dual_rail2_neg(w);                                                       // | || [B.1.2] N2_N    ||
  omnicode_dual_rail2_t out;                                                                                         // | || [B.1.2] N2_VAR  ||
  out.raw = (uint8_t)(hi | n | (p << sh));                                                                           // | || [B.1.2] N2_RAW  ||
  return out;                                                                                                      // ==| || [B.1.2] N2_RET  ||
}                                                                                                                    // | || [B.1.2] END_N2  ||
/** @brief Construct canonical all-NULL (11) poison DualRail2 carrier (raw=0x0F, hi=0). */                           // | || [B.1.2] DOC_Z2  ||
OMNI_NODISCARD static inline omnicode_dual_rail2_t omni_dual_rail2_null(void) OMNI_NOEXCEPT {                        // | || [B.1.2] FN_Z2   ||
  const uint8_t m = (uint8_t)OMNI_DUAL_RAIL2_LANE_MASK;                                                              // | || [B.1.2] Z2_M    ||
  return omni_dual_rail2_make(m, m);                                                                               // ==| || [B.1.2] Z2_RET  ||
}                                                                                                                    // | || [B.1.2] END_Z2  ||
/** @brief Construct a 4-trit planar byte carrier (8b: [neg3:0<<4|pos3:0], 81 states). */                            // | || [B.1.2] DOC_M4  ||
OMNI_NODISCARD static inline omnicode_dual_rail4_t                                                                   // | || [B.1.2] RET_M4  ||
omni_dual_rail4_make(uint8_t pos, uint8_t neg) OMNI_NOEXCEPT {                                                       // | || [B.1.2] FN_M4   ||
  const unsigned int lm = (unsigned int)OMNI_DUAL_RAIL4_LANE_MASK;                                                   // | || [B.1.2] M4_LM   ||
  const unsigned int sh = (unsigned int)OMNI_DUAL_RAIL4_NEG_SHIFT;                                                   // | || [B.1.2] M4_SH   ||
  omnicode_dual_rail4_t w;                                                                                           // | || [B.1.2] M4_VAR  ||
  w.raw = (uint8_t)(((unsigned int)pos & lm) | (((unsigned int)neg & lm) << sh));                                    // | || [B.1.2] M4_RAW  ||
  return w;                                                                                                        // ==| || [B.1.2] M4_RET  ||
}                                                                                                                    // | || [B.1.2] END_M4  ||
/** @brief Extract 4-bit positive bitplane [3:0] from a DualRail4 planar byte carrier. */                            // | || [B.1.2] DOC_P4  ||
OMNI_NODISCARD static inline uint8_t omni_dual_rail4_pos(omnicode_dual_rail4_t w) OMNI_NOEXCEPT {                    // | || [B.1.2] FN_P4   ||
  return (uint8_t)((unsigned int)w.raw & (unsigned int)OMNI_DUAL_RAIL4_LANE_MASK);                                 // ==| || [B.1.2] P4_RET  ||
}                                                                                                                    // | || [B.1.2] END_P4  ||
/** @brief Extract 4-bit negative bitplane [7:4] from a DualRail4 planar byte carrier. */                            // | || [B.1.2] DOC_G4  ||
OMNI_NODISCARD static inline uint8_t omni_dual_rail4_neg(omnicode_dual_rail4_t w) OMNI_NOEXCEPT {                    // | || [B.1.2] FN_G4   ||
  const unsigned int lm = (unsigned int)OMNI_DUAL_RAIL4_LANE_MASK;                                                   // | || [B.1.2] G4_LM   ||
  const unsigned int sh = (unsigned int)OMNI_DUAL_RAIL4_NEG_SHIFT;                                                   // | || [B.1.2] G4_SH   ||
  return (uint8_t)(((unsigned int)w.raw >> sh) & lm);                                                              // ==| || [B.1.2] G4_RET  ||
}                                                                                                                    // | || [B.1.2] END_G4  ||
/** @brief True iff 4-trit planar byte holds zero 11=NULL lane contradictions. */                                    // | || [B.1.2] DOC_C4  ||
OMNI_NODISCARD static inline bool omni_dual_rail4_is_clean(omnicode_dual_rail4_t w) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_C4   ||
  return ((unsigned int)omni_dual_rail4_pos(w) & (unsigned int)omni_dual_rail4_neg(w)) == 0U;                      // ==| || [B.1.2] C4_RET  ||
}                                                                                                                    // | || [B.1.2] END_C4  ||
/** @brief True iff 4-trit planar byte carries any 11=NULL lane contradiction. */                                    // | || [B.1.2] DOC_H4  ||
OMNI_NODISCARD static inline bool omni_dual_rail4_has_null(omnicode_dual_rail4_t w) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_H4   ||
  return !omni_dual_rail4_is_clean(w);                                                                             // ==| || [B.1.2] H4_RET  ||
}                                                                                                                    // | || [B.1.2] END_H4  ||
/** @brief Negate 4-trit byte carrier branchlessly by swapping low/high 4-bit nibbles. */                            // | || [B.1.2] DOC_N4  ||
OMNI_NODISCARD static inline omnicode_dual_rail4_t                                                                   // | || [B.1.2] RET_N4  ||
omni_dual_rail4_negate(omnicode_dual_rail4_t w) OMNI_NOEXCEPT {                                                      // | || [B.1.2] FN_N4   ||
  return omni_dual_rail4_make(omni_dual_rail4_neg(w), omni_dual_rail4_pos(w));                                     // ==| || [B.1.2] N4_RET  ||
}                                                                                                                    // | || [B.1.2] END_N4  ||
/** @brief Construct canonical all-NULL (11) poison DualRail4 carrier (raw=0xFF). */                                 // | || [B.1.2] DOC_Z4  ||
OMNI_NODISCARD static inline omnicode_dual_rail4_t omni_dual_rail4_null(void) OMNI_NOEXCEPT {                        // | || [B.1.2] FN_Z4   ||
  const uint8_t m = (uint8_t)OMNI_DUAL_RAIL4_LANE_MASK;                                                              // | || [B.1.2] Z4_M    ||
  return omni_dual_rail4_make(m, m);                                                                               // ==| || [B.1.2] Z4_RET  ||
}                                                                                                                    // | || [B.1.2] END_Z4  ||
/** @brief Construct an 8-trit planar dual-rail word from separate +1 and -1 bitplanes. */                           // | || [B.1.2] DOC_M8  ||
OMNI_NODISCARD static inline omnicode_dual_rail8_t                                                                   // | || [B.1.2] RET_M8  ||
omni_dual_rail8_make(uint8_t pos, uint8_t neg) OMNI_NOEXCEPT {                                                       // | || [B.1.2] FN_M8   ||
  omnicode_dual_rail8_t w;                                                                                           // | || [B.1.2] M8_VAR  ||
  w.pos = pos;                                                                                                       // | || [B.1.2] M8_P    ||
  w.neg = neg;                                                                                                       // | || [B.1.2] M8_N    ||
  return w;                                                                                                        // ==| || [B.1.2] M8_RET  ||
}                                                                                                                    // | || [B.1.2] END_M8  ||
/** @brief True iff 8-trit word holds zero 11=NULL lane faults. */                                                   // | || [B.1.2] DOC_C8  ||
OMNI_NODISCARD static inline bool omni_dual_rail8_is_clean(omnicode_dual_rail8_t w) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_C8   ||
  return (uint8_t)(w.pos & w.neg) == 0U;                                                                           // ==| || [B.1.2] C8_RET  ||
}                                                                                                                    // | || [B.1.2] END_C8  ||
/** @brief True iff 8-trit word carries any 11=NULL lane fault. */                                                   // | || [B.1.2] DOC_H8  ||
OMNI_NODISCARD static inline bool omni_dual_rail8_has_null(omnicode_dual_rail8_t w) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_H8   ||
  return !omni_dual_rail8_is_clean(w);                                                                             // ==| || [B.1.2] H8_RET  ||
}                                                                                                                    // | || [B.1.2] END_H8  ||
/** @brief Negate 8-trit word branchlessly by swapping +1/-1 bitplanes. */                                           // | || [B.1.2] DOC_N8  ||
OMNI_NODISCARD static inline omnicode_dual_rail8_t                                                                   // | || [B.1.2] RET_N8  ||
omni_dual_rail8_negate(omnicode_dual_rail8_t w) OMNI_NOEXCEPT {                                                      // | || [B.1.2] FN_N8   ||
  return omni_dual_rail8_make(w.neg, w.pos);                                                                       // ==| || [B.1.2] N8_RET  ||
}                                                                                                                    // | || [B.1.2] END_N8  ||
/** @brief Construct canonical all-NULL (11) poison DualRail8 carrier (0xFF, 0xFF). */                               // | || [B.1.2] DOC_Z8  ||
OMNI_NODISCARD static inline omnicode_dual_rail8_t omni_dual_rail8_null(void) OMNI_NOEXCEPT {                        // | || [B.1.2] FN_Z8   ||
  return omni_dual_rail8_make(OMNI_TRIT_TYPES_VOID_U8, OMNI_TRIT_TYPES_VOID_U8);                                   // ==| || [B.1.2] Z8_RET  ||
}                                                                                                                    // | || [B.1.2] END_Z8  ||
/** @brief Construct a 16-trit planar dual-rail word (pos, neg). */                                                  // | || [B.1.2] DOC_M16 ||
OMNI_NODISCARD static inline omnicode_dual_rail16_t                                                                  // | || [B.1.2] RET_M16 ||
omni_dual_rail16_make(uint16_t pos, uint16_t neg) OMNI_NOEXCEPT {                                                    // | || [B.1.2] FN_M16  ||
  omnicode_dual_rail16_t w;                                                                                          // | || [B.1.2] M16_VAR ||
  w.pos = pos;                                                                                                       // | || [B.1.2] M16_P   ||
  w.neg = neg;                                                                                                       // | || [B.1.2] M16_N   ||
  return w;                                                                                                        // ==| || [B.1.2] M16_RET ||
}                                                                                                                    // | || [B.1.2] END_M16 ||
/** @brief True iff 16-trit word contains zero 11=NULL lane faults. */                                               // | || [B.1.2] DOC_C16 ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.2] RET_C16 ||
omni_dual_rail16_is_clean(omnicode_dual_rail16_t w) OMNI_NOEXCEPT {                                                  // | || [B.1.2] FN_C16  ||
  return (uint16_t)(w.pos & w.neg) == 0U;                                                                          // ==| || [B.1.2] C16_RET ||
}                                                                                                                    // | || [B.1.2] END_C16 ||
/** @brief True iff 16-trit word carries any 11=NULL lane fault. */                                                  // | || [B.1.2] DOC_H16 ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.2] RET_H16 ||
omni_dual_rail16_has_null(omnicode_dual_rail16_t w) OMNI_NOEXCEPT {                                                  // | || [B.1.2] FN_H16  ||
  return !omni_dual_rail16_is_clean(w);                                                                            // ==| || [B.1.2] H16_RET ||
}                                                                                                                    // | || [B.1.2] END_H16 ||
/** @brief Negate 16-trit word branchlessly by swapping pos and neg bitplanes. */                                    // | || [B.1.2] DOC_N16 ||
OMNI_NODISCARD static inline omnicode_dual_rail16_t                                                                  // | || [B.1.2] RET_N16 ||
omni_dual_rail16_negate(omnicode_dual_rail16_t w) OMNI_NOEXCEPT {                                                    // | || [B.1.2] FN_N16  ||
  return omni_dual_rail16_make(w.neg, w.pos);                                                                      // ==| || [B.1.2] N16_RET ||
}                                                                                                                    // | || [B.1.2] END_N16 ||
/** @brief Construct canonical all-NULL (11) poison DualRail16 carrier (0xFFFF, 0xFFFF). */                          // | || [B.1.2] DOC_Z16 ||
OMNI_NODISCARD static inline omnicode_dual_rail16_t omni_dual_rail16_null(void) OMNI_NOEXCEPT {                      // | || [B.1.2] FN_Z16  ||
  return omni_dual_rail16_make(OMNI_TRIT_TYPES_VOID_U16, OMNI_TRIT_TYPES_VOID_U16);                                // ==| || [B.1.2] Z16_RET ||
}                                                                                                                    // | || [B.1.2] END_Z16 ||
/** @brief Construct a 32-trit planar dual-rail word (Word27 capable). */                                            // | || [B.1.2] DOC_M32 ||
OMNI_NODISCARD static inline omnicode_dual_rail32_t                                                                  // | || [B.1.2] RET_M32 ||
omni_dual_rail32_make(uint32_t pos, uint32_t neg) OMNI_NOEXCEPT {                                                    // | || [B.1.2] FN_M32  ||
  omnicode_dual_rail32_t w;                                                                                          // | || [B.1.2] M32_VAR ||
  w.pos = pos;                                                                                                       // | || [B.1.2] M32_P   ||
  w.neg = neg;                                                                                                       // | || [B.1.2] M32_N   ||
  return w;                                                                                                        // ==| || [B.1.2] M32_RET ||
}                                                                                                                    // | || [B.1.2] END_M32 ||
/** @brief True iff 32-trit word contains zero 11=NULL lane faults. */                                               // | || [B.1.2] DOC_C32 ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.2] RET_C32 ||
omni_dual_rail32_is_clean(omnicode_dual_rail32_t w) OMNI_NOEXCEPT {                                                  // | || [B.1.2] FN_C32  ||
  return (w.pos & w.neg) == 0U;                                                                                    // ==| || [B.1.2] C32_RET ||
}                                                                                                                    // | || [B.1.2] END_C32 ||
/** @brief True iff 32-trit word carries any 11=NULL lane fault. */                                                  // | || [B.1.2] DOC_H32 ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.2] RET_H32 ||
omni_dual_rail32_has_null(omnicode_dual_rail32_t w) OMNI_NOEXCEPT {                                                  // | || [B.1.2] FN_H32  ||
  return !omni_dual_rail32_is_clean(w);                                                                            // ==| || [B.1.2] H32_RET ||
}                                                                                                                    // | || [B.1.2] END_H32 ||
/** @brief Negate 32-trit word branchlessly by swapping pos and neg bitplanes. */                                    // | || [B.1.2] DOC_N32 ||
OMNI_NODISCARD static inline omnicode_dual_rail32_t                                                                  // | || [B.1.2] RET_N32 ||
omni_dual_rail32_negate(omnicode_dual_rail32_t w) OMNI_NOEXCEPT {                                                    // | || [B.1.2] FN_N32  ||
  return omni_dual_rail32_make(w.neg, w.pos);                                                                      // ==| || [B.1.2] N32_RET ||
}                                                                                                                    // | || [B.1.2] END_N32 ||
/** @brief Construct canonical all-NULL (11) poison DualRail32 carrier (all-ones planes). */                         // | || [B.1.2] DOC_Z32 ||
OMNI_NODISCARD static inline omnicode_dual_rail32_t omni_dual_rail32_null(void) OMNI_NOEXCEPT {                      // | || [B.1.2] FN_Z32  ||
  return omni_dual_rail32_make(OMNI_TRIT_TYPES_VOID_REV32, OMNI_TRIT_TYPES_VOID_REV32);                            // ==| || [B.1.2] Z32_RET ||
}                                                                                                                    // | || [B.1.2] END_Z32 ||
/** @brief Construct a 64-trit planar dual-rail wide vector (128 bits, C99-portable). */                             // | || [B.1.2] DOC_M64 ||
OMNI_NODISCARD static inline omnicode_dual_rail64_t                                                                  // | || [B.1.2] RET_M64 ||
omni_dual_rail64_make(uint64_t pos, uint64_t neg) OMNI_NOEXCEPT {                                                    // | || [B.1.2] FN_M64  ||
  omnicode_dual_rail64_t w;                                                                                          // | || [B.1.2] M64_VAR ||
  w.pos = pos;                                                                                                       // | || [B.1.2] M64_P   ||
  w.neg = neg;                                                                                                       // | || [B.1.2] M64_N   ||
  return w;                                                                                                        // ==| || [B.1.2] M64_RET ||
}                                                                                                                    // | || [B.1.2] END_M64 ||
/** @brief True iff 64-trit word contains zero 11=NULL lane faults. */                                               // | || [B.1.2] DOC_C64 ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.2] RET_C64 ||
omni_dual_rail64_is_clean(omnicode_dual_rail64_t w) OMNI_NOEXCEPT {                                                  // | || [B.1.2] FN_C64  ||
  return (w.pos & w.neg) == 0ULL;                                                                                  // ==| || [B.1.2] C64_RET ||
}                                                                                                                    // | || [B.1.2] END_C64 ||
/** @brief True iff 64-trit word carries any 11=NULL lane fault. */                                                  // | || [B.1.2] DOC_H64 ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.2] RET_H64 ||
omni_dual_rail64_has_null(omnicode_dual_rail64_t w) OMNI_NOEXCEPT {                                                  // | || [B.1.2] FN_H64  ||
  return !omni_dual_rail64_is_clean(w);                                                                            // ==| || [B.1.2] H64_RET ||
}                                                                                                                    // | || [B.1.2] END_H64 ||
/** @brief Negate 64-trit wide vector branchlessly by swapping pos and neg bitplanes. */                             // | || [B.1.2] DOC_N64 ||
OMNI_NODISCARD static inline omnicode_dual_rail64_t                                                                  // | || [B.1.2] RET_N64 ||
omni_dual_rail64_negate(omnicode_dual_rail64_t w) OMNI_NOEXCEPT {                                                    // | || [B.1.2] FN_N64  ||
  return omni_dual_rail64_make(w.neg, w.pos);                                                                      // ==| || [B.1.2] N64_RET ||
}                                                                                                                    // | || [B.1.2] END_N64 ||
/** @brief Construct canonical all-NULL (11) poison DualRail64 wide carrier (~0ULL planes). */                       // | || [B.1.2] DOC_Z64 ||
OMNI_NODISCARD static inline omnicode_dual_rail64_t omni_dual_rail64_null(void) OMNI_NOEXCEPT {                      // | || [B.1.2] FN_Z64  ||
  return omni_dual_rail64_make(OMNI_TRIT_TYPES_VOID_U64, OMNI_TRIT_TYPES_VOID_U64);                                // ==| || [B.1.2] Z64_RET ||
}                                                                                                                    // | || [B.1.2] END_Z64 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> T4 Meet-Lattice, Policy Validation & Null-Sink-Dominant Resolution | Z=0 POLICY ]-----------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Provides T4 meet-lattice plus atomic validate_cfg() and resolve_cfg() over 8B Leaf 0 policy PODs.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees void/disarmed-NULL_LOCK always triggers -2:HALT even on null sinks with zero mutation.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 computes conservative T4 meet; B.2.2 validates before writing caller output sinks cleanly.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Conservative Quad-State T4 Meet-Lattice (-2 < -1 < 0 < +1) ]--------------------------------------- | || [B.2.1] LATTICE ||
/** @brief Conservative T4 meet-lattice returning the more severe of two Leaf 0 statuses. */                         // | || [B.2.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_types_t4_meet(                                // | || [B.2.1] FN_MT1  ||
    enum omnicode_trit_types_status a, enum omnicode_trit_types_status b                                             // | || [B.2.1] FN_MT2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_MT3  ||
  return ((int)a < (int)b) ? a : b;                                                                                // ==| || [B.2.1] MT_RET  ||
}                                                                                                                    // | || [B.2.1] END_MT  ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [B.2.1] DOC_SV  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RET_SV  ||
omni_trit_types_source_is_valid(omnicode_trit_types_source_t src) OMNI_NOEXCEPT {                                    // | || [B.2.1] FN_SV   ||
  return (unsigned int)src <= (unsigned int)OMNI_TRIT_TYPES_SRC_CONFIG_DATA;                                       // ==| || [B.2.1] SV_RET  ||
}                                                                                                                    // | || [B.2.1] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [B.2.1] DOC_SF  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RET_SF  ||
omni_trit_types_source_is_fallback(omnicode_trit_types_source_t src) OMNI_NOEXCEPT {                                 // | || [B.2.1] FN_SF   ||
  return src == OMNI_TRIT_TYPES_SRC_FALLBACK;                                                                      // ==| || [B.2.1] SF_RET  ||
}                                                                                                                    // | || [B.2.1] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [B.2.1] DOC_SC  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RET_SC  ||
omni_trit_types_source_has_config(omnicode_trit_types_source_t src) OMNI_NOEXCEPT {                                  // | || [B.2.1] FN_SC   ||
  return omni_trit_types_source_is_valid(src)                                                                        // | || [B.2.1] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_TRIT_TYPES_SRC_CONFIG) != 0U);                                   // ==| || [B.2.1] SC_2    ||
}                                                                                                                    // | || [B.2.1] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [B.2.1] DOC_SD  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RET_SD  ||
omni_trit_types_source_has_data(omnicode_trit_types_source_t src) OMNI_NOEXCEPT {                                    // | || [B.2.1] FN_SD   ||
  return omni_trit_types_source_is_valid(src)                                                                        // | || [B.2.1] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_TRIT_TYPES_SRC_DATA) != 0U);                                     // ==| || [B.2.1] SD_2    ||
}                                                                                                                    // | || [B.2.1] END_SD  ||
// || | ---[ B.2.2: Validate-Before-Write Policy Card Inspection & Null-Sink-Dominant Resolution ]--------------------- | || [B.2.2] RES_CFG ||
/** @brief Validate an 8B Leaf 0 policy card against Rev 5, mandatory 0x08 NULL_LOCK & walls. */                     // | || [B.2.2] DOC_VCF ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [B.2.2] RET_VCF ||
omni_trit_types_validate_cfg(const omnicode_trit_types_cfg_t *cfg) OMNI_NOEXCEPT {                                   // | || [B.2.2] FN_VCF  ||
  const uint8_t v8 = OMNI_TRIT_TYPES_VOID_U8;                                                                        // | || [B.2.2] VCF_V8  ||
  const uint8_t nl = (uint8_t)OMNI_TRIT_TYPES_MODE_NULL_LOCK;                                                        // | || [B.2.2] VCF_NL  ||
  const uint8_t ma = (uint8_t)OMNI_TRIT_TYPES_MODE_ALL;                                                              // | || [B.2.2] VCF_MA  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.2] VCF_NP  ||
    return OMNI_TRIT_TYPES_ROLLBACK;                                                                                 // | || [B.2.2] VCF_NRB ||
  }                                                                                                                  // | || [B.2.2] VCF_ENP ||
  if ((cfg->version_tag == 0U) || (cfg->version_tag == OMNI_TRIT_TYPES_VOID_REV32)                                   // | || [B.2.2] VCF_H1  ||
      || (cfg->mode_mask == v8) || ((cfg->mode_mask & nl) == 0U)                                                     // | || [B.2.2] VCF_H2  ||
      || (cfg->strict_null_trap == v8) || (cfg->subword_rails == v8)                                                 // | || [B.2.2] VCF_H3  ||
      || (cfg->default_wall == v8)) {                                                                                // | || [B.2.2] VCF_H4  ||
    return OMNI_TRIT_TYPES_HALT;                                                                                     // | || [B.2.2] VCF_HLT ||
  }                                                                                                                  // | || [B.2.2] VCF_EH  ||
  if ((cfg->version_tag != (uint32_t)OMNI_TRIT_TYPES_INTERFACE_REV) || (cfg->mode_mask > ma)                         // | || [B.2.2] VCF_R1  ||
      || (cfg->strict_null_trap > (uint8_t)OMNI_U_CONST(1))                                                          // | || [B.2.2] VCF_R2  ||
      || (cfg->subword_rails > (uint8_t)OMNI_U_CONST(1))                                                             // | || [B.2.2] VCF_R3  ||
      || !omni_wall_policy_is_valid(cfg->default_wall)) {                                                            // | || [B.2.2] VCF_R4  ||
    return OMNI_TRIT_TYPES_ROLLBACK;                                                                                 // | || [B.2.2] VCF_RBK ||
  }                                                                                                                  // | || [B.2.2] VCF_ER  ||
  if ((cfg->mode_mask == ma) && (cfg->strict_null_trap == (uint8_t)OMNI_U_CONST(1))                                  // | || [B.2.2] VCF_P1  ||
      && (cfg->subword_rails == (uint8_t)OMNI_U_CONST(1))                                                            // | || [B.2.2] VCF_P2  ||
      && (cfg->default_wall == (uint8_t)OMNI_WALL_TRAP)) {                                                           // | || [B.2.2] VCF_P3  ||
    return OMNI_TRIT_TYPES_PROCEED;                                                                                  // | || [B.2.2] VCF_PRD ||
  }                                                                                                                  // | || [B.2.2] VCF_EP  ||
  return OMNI_TRIT_TYPES_AWAIT;                                                                                    // ==| || [B.2.2] VCF_AWT ||
}                                                                                                                    // | || [B.2.2] END_VCF ||
/** @brief Resolve Leaf 0 policy with explicit 2-bit provenance, Dominance & config AWAIT hold. */                   // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_types_resolve_cfg_from(                       // | || [B.2.2] FN_RSF1 ||
    const omnicode_trit_types_cfg_t *user_cfg,                                                                       // | || [B.2.2] FN_RSF2 ||
    omnicode_trit_types_source_t caller_src,                                                                         // | || [B.2.2] FN_RSF3 ||
    omnicode_trit_types_cfg_t *OMNI_RESTRICT out_resolved,                                                           // | || [B.2.2] FN_RSF4 ||
    omnicode_trit_types_source_t *OMNI_RESTRICT out_src                                                              // | || [B.2.2] FN_RSF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_RSF6 ||
  omnicode_trit_types_cfg_t chosen = OMNI_TRIT_TYPES_DEFAULT_CFG;                                                    // | || [B.2.2] RES_DEF ||
  omnicode_trit_types_source_t src = (OMNI_TRIT_TYPES_CFG_INJECTED > 0)                                              // | || [B.2.2] RES_DS1 ||
      ? OMNI_TRIT_TYPES_SRC_CONFIG : OMNI_TRIT_TYPES_SRC_FALLBACK;                                                   // | || [B.2.2] RES_DS2 ||
  enum omnicode_trit_types_status st;                                                                                // | || [B.2.2] RES_ST  ||
  if (user_cfg == OMNI_NULL) {                                                                                       // | || [B.2.2] RES_NUL ||
    st = omni_trit_types_t4_meet(omni_trit_types_validate_cfg(&chosen), OMNI_TRIT_TYPES_AWAIT);                      // | || [B.2.2] RES_VDF ||
  } else {                                                                                                           // | || [B.2.2] RES_ELS ||
    chosen = *user_cfg;                                                                                              // | || [B.2.2] RES_CPY ||
    src = (caller_src == OMNI_TRIT_TYPES_SRC_FALLBACK) ? OMNI_TRIT_TYPES_SRC_DATA : caller_src;                      // | || [B.2.2] RES_SDT ||
    st = omni_trit_types_validate_cfg(&chosen);                                                                      // | || [B.2.2] RES_VAL ||
  }                                                                                                                  // | || [B.2.2] RES_ENL ||
  if ((out_resolved == OMNI_NULL) || !omni_trit_types_source_is_valid(caller_src)) {                                 // | || [B.2.2] RES_DSK ||
    return omni_trit_types_t4_meet(st, OMNI_TRIT_TYPES_ROLLBACK);                                                    // | || [B.2.2] RES_DOM ||
  }                                                                                                                  // | || [B.2.2] RES_EDS ||
  if (st < OMNI_TRIT_TYPES_AWAIT) {                                                                                  // | || [B.2.2] RES_FLT ||
    return st;                                                                                                       // | || [B.2.2] RES_FRT ||
  }                                                                                                                  // | || [B.2.2] RES_EFL ||
  if (omni_trit_types_source_has_config(src)) {                                                                      // | || [B.2.2] RES_CFG ||
    st = omni_trit_types_t4_meet(st, OMNI_TRIT_TYPES_AWAIT);                                                         // | || [B.2.2] RES_CAW ||
  }                                                                                                                  // | || [B.2.2] RES_ECF ||
  *out_resolved = chosen;                                                                                            // | || [B.2.2] RES_WCF ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.2.2] RES_WDT ||
  return st;                                                                                                       // ==| || [B.2.2] RES_RET ||
}                                                                                                                    // | || [B.2.2] END_RSF ||
/** @brief Resolve caller or fallback Leaf 0 policy (legacy wrapper delegating with SRC_DATA). */                    // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_types_resolve_cfg(                            // | || [B.2.2] FN_RES1 ||
    const omnicode_trit_types_cfg_t *user_cfg,                                                                       // | || [B.2.2] FN_RES2 ||
    omnicode_trit_types_cfg_t *OMNI_RESTRICT out_resolved,                                                           // | || [B.2.2] FN_RES3 ||
    omnicode_trit_types_source_t *OMNI_RESTRICT out_src                                                              // | || [B.2.2] FN_RES4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_RES5 ||
  return omni_trit_types_resolve_cfg_from(                                                                           // | || [B.2.2] RES_DL1 ||
      user_cfg, OMNI_TRIT_TYPES_SRC_DATA, out_resolved, out_src);                                                  // ==| || [B.2.2] RES_DL2 ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Builders, 4..128b Lane Classifier & Protocol Status | Z=0 PROBES ]---------------------+ || [B.3] PROBES    ||
// || | DOC: WHAT - Returns default/fallback PODs, classifies 4..128b dual-rail lanes & evaluates protocol status.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods Floor 0 prelude/width.h 2:1 lane classifier cleanly across embedded 4b..128b hardware.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 exports default/fallback POD builders, lane classification & non-mutating protocol_status().  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Default/Fallback Policy Builders, 2:1 Lane Bit Classifier & Non-Mutating Protocol Status ]--------- | || [B.3.1] HELPERS ||
/** @brief Return compiled active default 8B Leaf 0 Trit Types policy card. */                                       // | || [B.3.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_trit_types_cfg_t                                                               // | || [B.3.1] RET_DCF ||
omni_trit_types_default_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.3.1] FN_DCF  ||
  const omnicode_trit_types_cfg_t cfg = OMNI_TRIT_TYPES_DEFAULT_CFG;                                                 // | || [B.3.1] DCF_VAR ||
  return cfg;                                                                                                      // ==| || [B.3.1] DCF_RET ||
}                                                                                                                    // | || [B.3.1] END_DCF ||
/** @brief Return un-overridden survival fallback 8B Leaf 0 Trit Types policy card. */                               // | || [B.3.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_trit_types_cfg_t                                                               // | || [B.3.1] RET_FCF ||
omni_trit_types_fallback_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] FN_FCF  ||
  const omnicode_trit_types_cfg_t cfg = OMNI_TRIT_TYPES_FALLBACK_CFG;                                                // | || [B.3.1] FCF_VAR ||
  return cfg;                                                                                                      // ==| || [B.3.1] FCF_RET ||
}                                                                                                                    // | || [B.3.1] END_FCF ||
/** @brief Classify a binary bus/lane width (4..128b) onto Leaf 0 quad-state T4 posture. */                          // | || [B.3.1] DOC_CLN ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [B.3.1] RET_CLN ||
omni_trit_types_classify_lane_bits(uint16_t bits, bool allow_subword) OMNI_NOEXCEPT {                                // | || [B.3.1] FN_CLN  ||
  if ((bits == 0U) || (bits == OMNI_TRIT_TYPES_VOID_U16)) {                                                          // | || [B.3.1] CLN_HLT ||
    return OMNI_TRIT_TYPES_HALT;                                                                                     // | || [B.3.1] CLN_RHL ||
  }                                                                                                                  // | || [B.3.1] CLN_EHL ||
  if (!omni_width_is_lane_bits(bits)) {                                                                              // | || [B.3.1] CLN_RBK ||
    return OMNI_TRIT_TYPES_ROLLBACK;                                                                                 // | || [B.3.1] CLN_RRB ||
  }                                                                                                                  // | || [B.3.1] CLN_ERB ||
  if ((bits == (uint16_t)OMNI_DUAL_RAIL2_BITS) || (bits == (uint16_t)OMNI_DUAL_RAIL4_BITS)) {                        // | || [B.3.1] CLN_SUB ||
    return allow_subword ? OMNI_TRIT_TYPES_PROCEED : OMNI_TRIT_TYPES_AWAIT;                                          // | || [B.3.1] CLN_RSB ||
  }                                                                                                                  // | || [B.3.1] CLN_ESB ||
  return OMNI_TRIT_TYPES_PROCEED;                                                                                  // ==| || [B.3.1] CLN_RET ||
}                                                                                                                    // | || [B.3.1] END_CLN ||
/** @brief Evaluate non-mutating Leaf 0 protocol status for caller or default policy card. */                        // | || [B.3.1] DOC_PST ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [B.3.1] RET_PST ||
omni_trit_types_protocol_status(const omnicode_trit_types_cfg_t *probe_cfg) OMNI_NOEXCEPT {                          // | || [B.3.1] FN_PST  ||
  omnicode_trit_types_cfg_t resolved = OMNI_TRIT_TYPES_DEFAULT_CFG;                                                  // | || [B.3.1] PST_CFG ||
  omnicode_trit_types_source_t src = OMNI_TRIT_TYPES_SRC_FALLBACK;                                                   // | || [B.3.1] PST_SRC ||
  return omni_trit_types_resolve_cfg(probe_cfg, &resolved, &src);                                                  // ==| || [B.3.1] PST_RET ||
}                                                                                                                    // | || [B.3.1] END_PST ||
/** @brief Hydrate stack-only 6-rung DualRail+Word27 fallback table (0:AWAIT, Floor 5 seam). */                      // | || [B.3.1] DOC_RTF ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_rung_table_fallback(                          // | || [B.3.1] FN_RTF1 ||
    omnicode_trit_rung_table_t *OMNI_RESTRICT out_tbl,                                                               // | || [B.3.1] FN_RTF2 ||
    omnicode_trit_types_source_t *OMNI_RESTRICT out_src                                                              // | || [B.3.1] FN_RTF3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_RTF4 ||
  omnicode_trit_rung_table_t t;                                                                                      // | || [B.3.1] RTF_T   ||
  if (out_tbl == OMNI_NULL) { return OMNI_TRIT_TYPES_ROLLBACK; }                                                     // | || [B.3.1] RTF_NUL ||
  t.word27_states = OMNI_WORD27_STATES;                                                                              // | || [B.3.1] RTF_W2S ||
  t.word27_max_signed = OMNI_WORD27_SIGNED_MAX;                                                                      // | || [B.3.1] RTF_W2M ||
  t.rungs[0].radix_states = (uint64_t)OMNI_DUAL_RAIL2_STATES;                                                        // | || [B.3.1] RTF_0S  ||
  t.rungs[0].max_signed = (int64_t)OMNI_DUAL_RAIL2_SIGNED_MAX;                                                       // | || [B.3.1] RTF_0M  ||
  t.rungs[0].bits = (uint16_t)OMNI_DUAL_RAIL2_BITS;                                                                  // | || [B.3.1] RTF_0B  ||
  t.rungs[0].trits = (uint8_t)OMNI_DUAL_RAIL2_TRITS;                                                                 // | || [B.3.1] RTF_0T  ||
  t.rungs[0].storage_bytes = (uint8_t)OMNI_DUAL_RAIL2_BYTES;                                                         // | || [B.3.1] RTF_0Y  ||
  t.rungs[0].is_subword = 1U;                                                                                        // | || [B.3.1] RTF_0W  ||
  t.rungs[0].reserved_pad[0] = 0U;                                                                                   // | || [B.3.1] RTF_0P0 ||
  t.rungs[0].reserved_pad[1] = 0U;                                                                                   // | || [B.3.1] RTF_0P1 ||
  t.rungs[0].reserved_pad[2] = 0U;                                                                                   // | || [B.3.1] RTF_0P2 ||
  t.rungs[1].radix_states = (uint64_t)OMNI_DUAL_RAIL4_STATES;                                                        // | || [B.3.1] RTF_1S  ||
  t.rungs[1].max_signed = (int64_t)OMNI_DUAL_RAIL4_SIGNED_MAX;                                                       // | || [B.3.1] RTF_1M  ||
  t.rungs[1].bits = (uint16_t)OMNI_DUAL_RAIL4_BITS;                                                                  // | || [B.3.1] RTF_1B  ||
  t.rungs[1].trits = (uint8_t)OMNI_DUAL_RAIL4_TRITS;                                                                 // | || [B.3.1] RTF_1T  ||
  t.rungs[1].storage_bytes = (uint8_t)OMNI_DUAL_RAIL4_BYTES;                                                         // | || [B.3.1] RTF_1Y  ||
  t.rungs[1].is_subword = 1U;                                                                                        // | || [B.3.1] RTF_1W  ||
  t.rungs[1].reserved_pad[0] = 0U;                                                                                   // | || [B.3.1] RTF_1P0 ||
  t.rungs[1].reserved_pad[1] = 0U;                                                                                   // | || [B.3.1] RTF_1P1 ||
  t.rungs[1].reserved_pad[2] = 0U;                                                                                   // | || [B.3.1] RTF_1P2 ||
  t.rungs[2].radix_states = OMNI_DUAL_RAIL8_STATES;                                                                  // | || [B.3.1] RTF_2S  ||
  t.rungs[2].max_signed = (int64_t)OMNI_DUAL_RAIL8_SIGNED_MAX;                                                       // | || [B.3.1] RTF_2M  ||
  t.rungs[2].bits = (uint16_t)OMNI_DUAL_RAIL8_BITS;                                                                  // | || [B.3.1] RTF_2B  ||
  t.rungs[2].trits = (uint8_t)OMNI_DUAL_RAIL8_TRITS;                                                                 // | || [B.3.1] RTF_2T  ||
  t.rungs[2].storage_bytes = (uint8_t)OMNI_DUAL_RAIL8_BYTES;                                                         // | || [B.3.1] RTF_2Y  ||
  t.rungs[2].is_subword = 0U;                                                                                        // | || [B.3.1] RTF_2W  ||
  t.rungs[2].reserved_pad[0] = 0U;                                                                                   // | || [B.3.1] RTF_2P0 ||
  t.rungs[2].reserved_pad[1] = 0U;                                                                                   // | || [B.3.1] RTF_2P1 ||
  t.rungs[2].reserved_pad[2] = 0U;                                                                                   // | || [B.3.1] RTF_2P2 ||
  t.rungs[3].radix_states = OMNI_DUAL_RAIL16_STATES;                                                                 // | || [B.3.1] RTF_3S  ||
  t.rungs[3].max_signed = (int64_t)OMNI_DUAL_RAIL16_SIGNED_MAX;                                                      // | || [B.3.1] RTF_3M  ||
  t.rungs[3].bits = (uint16_t)OMNI_DUAL_RAIL16_BITS;                                                                 // | || [B.3.1] RTF_3B  ||
  t.rungs[3].trits = (uint8_t)OMNI_DUAL_RAIL16_TRITS;                                                                // | || [B.3.1] RTF_3T  ||
  t.rungs[3].storage_bytes = (uint8_t)OMNI_DUAL_RAIL16_BYTES;                                                        // | || [B.3.1] RTF_3Y  ||
  t.rungs[3].is_subword = 0U;                                                                                        // | || [B.3.1] RTF_3W  ||
  t.rungs[3].reserved_pad[0] = 0U;                                                                                   // | || [B.3.1] RTF_3P0 ||
  t.rungs[3].reserved_pad[1] = 0U;                                                                                   // | || [B.3.1] RTF_3P1 ||
  t.rungs[3].reserved_pad[2] = 0U;                                                                                   // | || [B.3.1] RTF_3P2 ||
  t.rungs[4].radix_states = OMNI_DUAL_RAIL32_STATES;                                                                 // | || [B.3.1] RTF_4S  ||
  t.rungs[4].max_signed = OMNI_DUAL_RAIL32_SIGNED_MAX;                                                               // | || [B.3.1] RTF_4M  ||
  t.rungs[4].bits = (uint16_t)OMNI_DUAL_RAIL32_BITS;                                                                 // | || [B.3.1] RTF_4B  ||
  t.rungs[4].trits = (uint8_t)OMNI_DUAL_RAIL32_TRITS;                                                                // | || [B.3.1] RTF_4T  ||
  t.rungs[4].storage_bytes = (uint8_t)OMNI_DUAL_RAIL32_BYTES;                                                        // | || [B.3.1] RTF_4Y  ||
  t.rungs[4].is_subword = 0U;                                                                                        // | || [B.3.1] RTF_4W  ||
  t.rungs[4].reserved_pad[0] = 0U;                                                                                   // | || [B.3.1] RTF_4P0 ||
  t.rungs[4].reserved_pad[1] = 0U;                                                                                   // | || [B.3.1] RTF_4P1 ||
  t.rungs[4].reserved_pad[2] = 0U;                                                                                   // | || [B.3.1] RTF_4P2 ||
  t.rungs[5].radix_states = 0ULL;                                                                                    // | || [B.3.1] RTF_5S  ||
  t.rungs[5].max_signed = 0LL;                                                                                       // | || [B.3.1] RTF_5M  ||
  t.rungs[5].bits = (uint16_t)OMNI_DUAL_RAIL64_BITS;                                                                 // | || [B.3.1] RTF_5B  ||
  t.rungs[5].trits = (uint8_t)OMNI_DUAL_RAIL64_TRITS;                                                                // | || [B.3.1] RTF_5T  ||
  t.rungs[5].storage_bytes = (uint8_t)OMNI_DUAL_RAIL64_BYTES;                                                        // | || [B.3.1] RTF_5Y  ||
  t.rungs[5].is_subword = 0U;                                                                                        // | || [B.3.1] RTF_5W  ||
  t.rungs[5].reserved_pad[0] = 0U;                                                                                   // | || [B.3.1] RTF_5P0 ||
  t.rungs[5].reserved_pad[1] = 0U;                                                                                   // | || [B.3.1] RTF_5P1 ||
  t.rungs[5].reserved_pad[2] = 0U;                                                                                   // | || [B.3.1] RTF_5P2 ||
  t.interface_rev = (uint32_t)OMNI_TRIT_TYPES_INTERFACE_REV;                                                         // | || [B.3.1] RTF_RV  ||
  t.rung_count = (uint8_t)OMNI_TRIT_DUAL_RAIL_RUNG_COUNT;                                                            // | || [B.3.1] RTF_RC  ||
  t.source = (uint8_t)OMNI_TRIT_TYPES_SRC_FALLBACK;                                                                  // | || [B.3.1] RTF_SR  ||
  t.reserved_pad[0] = 0U;                                                                                            // | || [B.3.1] RTF_P0  ||
  t.reserved_pad[1] = 0U;                                                                                            // | || [B.3.1] RTF_P1  ||
  *out_tbl = t;                                                                                                      // | || [B.3.1] RTF_WR  ||
  if (out_src != OMNI_NULL) { *out_src = OMNI_TRIT_TYPES_SRC_FALLBACK; }                                             // | || [B.3.1] RTF_WS  ||
  return OMNI_TRIT_TYPES_AWAIT;                                                                                    // ==| || [B.3.1] RTF_RET ||
}                                                                                                                    // | || [B.3.1] END_RTF ||
/** @brief Validate a reader-hydrated or fallback DualRail+Word27 ladder table against O.3 rails. */                 // | || [B.3.1] DOC_RTV ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [B.3.1] RET_RTV ||
omni_trit_rung_table_validate(const omnicode_trit_rung_table_t *tbl) OMNI_NOEXCEPT {                                 // | || [B.3.1] FN_RTV  ||
  omnicode_trit_rung_table_t ref;                                                                                    // | || [B.3.1] RTV_REF ||
  omnicode_trit_types_source_t src;                                                                                  // | || [B.3.1] RTV_SRC ||
  unsigned int i;                                                                                                    // | || [B.3.1] RTV_I   ||
  if (tbl == OMNI_NULL) { return OMNI_TRIT_TYPES_ROLLBACK; }                                                         // | || [B.3.1] RTV_NP  ||
  if ((tbl->interface_rev == 0U) || (tbl->interface_rev == OMNI_TRIT_TYPES_VOID_REV32)                               // | || [B.3.1] RTV_H1  ||
      || (tbl->rung_count == 0U) || (tbl->rung_count == OMNI_TRIT_TYPES_VOID_U8)) {                                  // | || [B.3.1] RTV_H2  ||
    return OMNI_TRIT_TYPES_HALT;                                                                                     // | || [B.3.1] RTV_HLT ||
  }                                                                                                                  // | || [B.3.1] RTV_EH  ||
  if ((tbl->interface_rev != (uint32_t)OMNI_TRIT_TYPES_INTERFACE_REV)                                                // | || [B.3.1] RTV_R1  ||
      || (tbl->rung_count != (uint8_t)OMNI_TRIT_DUAL_RAIL_RUNG_COUNT)                                                // | || [B.3.1] RTV_R2  ||
      || (tbl->source > (uint8_t)OMNI_TRIT_TYPES_SRC_CONFIG_DATA)                                                    // | || [B.3.1] RTV_R3  ||
      || (tbl->reserved_pad[0] != 0U) || (tbl->reserved_pad[1] != 0U)                                                // | || [B.3.1] RTV_R4  ||
      || (tbl->word27_states != OMNI_WORD27_STATES)                                                                  // | || [B.3.1] RTV_R5  ||
      || (tbl->word27_max_signed != OMNI_WORD27_SIGNED_MAX)) {                                                       // | || [B.3.1] RTV_R6  ||
    return OMNI_TRIT_TYPES_ROLLBACK;                                                                                 // | || [B.3.1] RTV_RBK ||
  }                                                                                                                  // | || [B.3.1] RTV_ER  ||
  if (omni_trit_rung_table_fallback(&ref, (omnicode_trit_types_source_t *)OMNI_NULL)                                 // | || [B.3.1] RTV_LD1 ||
      != OMNI_TRIT_TYPES_AWAIT) {                                                                                    // | || [B.3.1] RTV_LD2 ||
    return OMNI_TRIT_TYPES_HALT;                                                                                     // | || [B.3.1] RTV_LD3 ||
  }                                                                                                                  // | || [B.3.1] RTV_LD4 ||
  for (i = 0U; i < (unsigned int)OMNI_TRIT_DUAL_RAIL_RUNG_COUNT; ++i) {                                              // | || [B.3.1] RTV_LP  ||
    if ((tbl->rungs[i].radix_states != ref.rungs[i].radix_states)                                                    // | || [B.3.1] RTV_C1  ||
        || (tbl->rungs[i].max_signed != ref.rungs[i].max_signed)                                                     // | || [B.3.1] RTV_C2  ||
        || (tbl->rungs[i].bits != ref.rungs[i].bits)                                                                 // | || [B.3.1] RTV_C3  ||
        || (tbl->rungs[i].trits != ref.rungs[i].trits)                                                               // | || [B.3.1] RTV_C4  ||
        || (tbl->rungs[i].storage_bytes != ref.rungs[i].storage_bytes)                                               // | || [B.3.1] RTV_C5  ||
        || (tbl->rungs[i].is_subword != ref.rungs[i].is_subword)                                                     // | || [B.3.1] RTV_C6  ||
        || (tbl->rungs[i].reserved_pad[0] != 0U) || (tbl->rungs[i].reserved_pad[1] != 0U)                            // | || [B.3.1] RTV_C7  ||
        || (tbl->rungs[i].reserved_pad[2] != 0U)) {                                                                  // | || [B.3.1] RTV_C8  ||
      return OMNI_TRIT_TYPES_ROLLBACK;                                                                               // | || [B.3.1] RTV_CRB ||
    }                                                                                                                // | || [B.3.1] RTV_EC  ||
  }                                                                                                                  // | || [B.3.1] RTV_ELP ||
  src = (omnicode_trit_types_source_t)tbl->source;                                                                   // | || [B.3.1] RTV_SR  ||
  if (omni_trit_types_source_is_fallback(src) || omni_trit_types_source_has_config(src)) {                           // | || [B.3.1] RTV_AW  ||
    return OMNI_TRIT_TYPES_AWAIT;                                                                                    // | || [B.3.1] RTV_RAW ||
  }                                                                                                                  // | || [B.3.1] RTV_EAW ||
  return OMNI_TRIT_TYPES_PROCEED;                                                                                  // ==| || [B.3.1] RTV_RET ||
}                                                                                                                    // | || [B.3.1] END_RTV ||
/** @brief Evaluate hydrated rung table with policy cfg & compose 2-bit provenance (tbl | cfg). */                   // | || [B.3.1] DOC_REF ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_rung_table_eval_from(                         // | || [B.3.1] FN_REF1 ||
    const omnicode_trit_rung_table_t *tbl,                                                                           // | || [B.3.1] FN_REF2 ||
    const omnicode_trit_types_cfg_t *cfg,                                                                            // | || [B.3.1] FN_REF3 ||
    omnicode_trit_types_source_t caller_src,                                                                         // | || [B.3.1] FN_REF4 ||
    omnicode_trit_types_source_t *OMNI_RESTRICT out_combined_src                                                     // | || [B.3.1] FN_REF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_REF6 ||
  omnicode_trit_types_cfg_t res_cfg = OMNI_TRIT_TYPES_DEFAULT_CFG;                                                   // | || [B.3.1] REF_CFG ||
  omnicode_trit_types_source_t chk_src = OMNI_TRIT_TYPES_SRC_FALLBACK;                                               // | || [B.3.1] REF_SRC ||
  const enum omnicode_trit_types_status cfg_st =                                                                     // | || [B.3.1] REF_CS1 ||
      omni_trit_types_resolve_cfg_from(cfg, caller_src, &res_cfg, &chk_src);                                         // | || [B.3.1] REF_CS2 ||
  const enum omnicode_trit_types_status tbl_st = omni_trit_rung_table_validate(tbl);                                 // | || [B.3.1] REF_TS  ||
  omnicode_trit_types_source_t tbl_src;                                                                              // | || [B.3.1] REF_TSR ||
  omnicode_trit_types_source_t comb_src;                                                                             // | || [B.3.1] REF_CSR ||
  enum omnicode_trit_types_status st;                                                                                // | || [B.3.1] REF_ST  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.3.1] REF_H1  ||
      (cfg_st != OMNI_TRIT_TYPES_HALT) && (tbl_st != OMNI_TRIT_TYPES_HALT), OMNI_TRIT_TYPES_HALT);                   // | || [B.3.1] REF_H2  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.1] REF_R1  ||
      (cfg_st < OMNI_TRIT_TYPES_AWAIT) || (tbl_st < OMNI_TRIT_TYPES_AWAIT),                                          // | || [B.3.1] REF_R2  ||
      OMNI_TRIT_TYPES_ROLLBACK);                                                                                     // | || [B.3.1] REF_R3  ||
  tbl_src = (omnicode_trit_types_source_t)tbl->source;                                                               // | || [B.3.1] REF_GTS ||
  comb_src = (omnicode_trit_types_source_t)((unsigned int)tbl_src | (unsigned int)chk_src);                          // | || [B.3.1] REF_OR  ||
  st = omni_trit_types_t4_meet(cfg_st, tbl_st);                                                                      // | || [B.3.1] REF_MT  ||
  if (omni_trit_types_source_is_fallback(tbl_src) || omni_trit_types_source_has_config(comb_src)) {                  // | || [B.3.1] REF_AW1 ||
    st = omni_trit_types_t4_meet(st, OMNI_TRIT_TYPES_AWAIT);                                                         // | || [B.3.1] REF_AW2 ||
  }                                                                                                                  // | || [B.3.1] REF_EAW ||
  if (out_combined_src != OMNI_NULL) { *out_combined_src = comb_src; }                                               // | || [B.3.1] REF_WSR ||
  return st;                                                                                                       // ==| || [B.3.1] REF_RET ||
}                                                                                                                    // | || [B.3.1] END_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Turns 2-wire signals into -1/0/+1 safely, flags 11 faults, and gives 6 clean word      : || [B.4] HUMAN     ||
// ||   :   carriers from 4-bit nibbles up to 128-bit wide registers with zero dynamic memory allocation.               : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Operational Floor 2C Leaf 0 unifying DualRail2..64 helpers, Validate-   : || [B.4] ENGINE    ||
// ||   :   Before-Write Null-Sink-Dominant policy resolution, and Floor 0 width.h 2:1 lane classification in 3 cogs.   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 4x4 Bench        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Trit Types 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]--------------------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Floor 2C Leaf 0 freestanding 4x4 state-machine bench (DualRail2..64 + 8B/20B cards).      | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass  : 9 OMNI_STATIC_ASSERT pins + O(1) sec1_always_pass() over 0xFF & 0x01.      | || [A.0] STEP_1    ||
// || | - [A.2]    [VALIDATE] Never Fail   : Non-destructive fault inversion, Null-Sink Dominance & DualRail2..64 checks| || [A.0] STEP_2    ||
// || | - [A.3]    [TRIAD]    Live Gate    : 1 OMNI_TRIPWIRE + 1x triad_gate_core_ + legacy wire triad_gate().          | || [A.0] STEP_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up   : edge_probe() over 4..128b ladder, t4_meet & DAR_MAP (0x0281..0x0286).      | || [A.0] STEP_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet  : Pure macro_from_ground(), live macro_clarity(), audit_verdict & VALID/SND. | || [A.0] STEP_5    ||
// || | - [A.6]    [WHY]      WHY/Contract : Z=-1 dual WHY & 22-key @audit_contract (domain=trit, static_asserts=10).   | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static Calipers & O(1) Upstream Gate) | Z=0 ALWAYS_PASS ]------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Pins Rev 5, 0x01 baton, 6 DualRail2..64 PODs, width.h lane parity, 8B/20B cards & T4 lattice.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops ABI size skew, Tryte5 trap drift, or Floor 0 width desync before any binary compiles.         | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 fires 9 OMNI_STATIC_ASSERT pins + O(1) sec1_always_pass(allow_injected_proceed).              | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 9 pins & 0xFF/0x01 ok | 0:AWAIT -D inject | -1:ROLLBACK skew | NULL:HALT breach.        | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Nine Compile-Time ABI Calipers & O(1) Section 1 Always-Pass Evaluator ]---------------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA1_OP  ||
    (OMNI_TRIT_TYPES_INTERFACE_REV == OMNI_U_CONST(5))                                                               // | || [A.1.1] SA1_C1  ||
        && (OMNI_TRIT_INTERFACE_REV == OMNI_U_CONST(5))                                                              // | || [A.1.1] SA1_C2  ||
        && (OMNI_TRIT_TYPES_BATON_BIT == OMNI_U_CONST(0x01))                                                         // | || [A.1.1] SA1_C3  ||
        && (OMNI_TRIT_TYPES_BATON_MASK == OMNI_U_CONST(0x01))                                                        // | || [A.1.1] SA1_C4  ||
        && (OMNI_PRELUDE_ACTIVE_MASK == OMNI_TRIT_TYPES_UPSTREAM_PRELUDE_MASK)                                       // | || [A.1.1] SA1_C5  ||
        && (OMNI_CODES_BATON_BIT == OMNI_TRIT_TYPES_UPSTREAM_CODES_BIT),                                             // | || [A.1.1] SA1_C6  ||
    trit_types_rev5_baton_upstream_pin,                                                                              // | || [A.1.1] SA1_NM  ||
    "Floor 2C Leaf 0 must lock Rev 5, baton 0x01, prelude 0xFF and codes 0x01");                                     // | || [A.1.1] SA1_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA2_OP  ||
    (OMNI_TRIT_TYPES_MODE_ALL == OMNI_U_CONST(0x0F))                                                                 // | || [A.1.1] SA2_C1  ||
        && (OMNI_TRIT_TYPES_MODE_NULL_LOCK == OMNI_U_CONST(0x08))                                                    // | || [A.1.1] SA2_C2  ||
        && ((OMNI_TRIT_TYPES_DEF_MODE_MASK & OMNI_TRIT_TYPES_MODE_NULL_LOCK) != OMNI_U_CONST(0))                     // | || [A.1.1] SA2_C3  ||
        && (OMNI_TRIT_TYPES_MODE_COUNT == OMNI_U_CONST(4)),                                                          // | || [A.1.1] SA2_C4  ||
    trit_types_mode_null_lock_pin,                                                                                   // | || [A.1.1] SA2_NM  ||
    "Leaf 0 mode mask must keep 4 lanes with mandatory 0x08 NULL_LOCK armed");                                       // | || [A.1.1] SA2_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA3_OP  ||
    (sizeof(omnicode_dual_rail2_t) == (size_t)OMNI_DUAL_RAIL2_BYTES)                                                 // | || [A.1.1] SA3_C1  ||
        && (sizeof(omnicode_dual_rail4_t) == (size_t)OMNI_DUAL_RAIL4_BYTES)                                          // | || [A.1.1] SA3_C2  ||
        && (sizeof(omnicode_dual_rail8_t) == (size_t)OMNI_DUAL_RAIL8_BYTES)                                          // | || [A.1.1] SA3_C3  ||
        && (sizeof(omnicode_dual_rail16_t) == (size_t)OMNI_DUAL_RAIL16_BYTES)                                        // | || [A.1.1] SA3_C4  ||
        && (sizeof(omnicode_dual_rail32_t) == (size_t)OMNI_DUAL_RAIL32_BYTES)                                        // | || [A.1.1] SA3_C5  ||
        && (sizeof(omnicode_dual_rail64_t) == (size_t)OMNI_DUAL_RAIL64_BYTES),                                       // | || [A.1.1] SA3_C6  ||
    trit_types_dual_rail2_to_64_size_pin,                                                                            // | || [A.1.1] SA3_NM  ||
    "DualRail2..64 PODs must occupy exact sizes {1, 1, 2, 4, 8, 16} bytes");                                         // | || [A.1.1] SA3_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA4_OP  ||
    OMNI_WIDTH_IS_LANE_BITS(OMNI_DUAL_RAIL2_BITS)                                                                    // | || [A.1.1] SA4_C1  ||
        && OMNI_WIDTH_IS_LANE_BITS(OMNI_DUAL_RAIL4_BITS)                                                             // | || [A.1.1] SA4_C2  ||
        && OMNI_WIDTH_IS_LANE_BITS(OMNI_DUAL_RAIL8_BITS)                                                             // | || [A.1.1] SA4_C3  ||
        && OMNI_WIDTH_IS_LANE_BITS(OMNI_DUAL_RAIL16_BITS)                                                            // | || [A.1.1] SA4_C4  ||
        && OMNI_WIDTH_IS_LANE_BITS(OMNI_DUAL_RAIL32_BITS)                                                            // | || [A.1.1] SA4_C5  ||
        && OMNI_WIDTH_IS_LANE_BITS(OMNI_DUAL_RAIL64_BITS)                                                            // | || [A.1.1] SA4_C6  ||
        && (OMNI_DUAL_RAIL2_TRITS == OMNI_TRIT_LANE_ABS_MIN)                                                         // | || [A.1.1] SA4_C7  ||
        && (OMNI_DUAL_RAIL4_TRITS == OMNI_TRIT_LANE_SUB4)                                                            // | || [A.1.1] SA4_C8  ||
        && (OMNI_DUAL_RAIL64_TRITS == OMNI_TRIT_LANE_ABS_MAX),                                                       // | || [A.1.1] SA4_C9  ||
    trit_types_width_lane_manifold_pin,                                                                              // | || [A.1.1] SA4_NM  ||
    "DualRail2..64 widths must match Floor 0 prelude/width.h 2:1 lane manifold");                                    // | || [A.1.1] SA4_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA5_OP  ||
    (OMNI_TRIBBLE3_STATES == OMNI_U_CONST(27))                                                                       // | || [A.1.1] SA5_C1  ||
        && ((OMNI_TRIBBLE3_SIGNED_MAX - OMNI_TRIBBLE3_SIGNED_MIN + 1) == 27)                                         // | || [A.1.1] SA5_C2  ||
        && (OMNI_WORD27_TRITS == OMNI_U_CONST(27))                                                                   // | || [A.1.1] SA5_C3  ||
        && (OMNI_DUAL_RAIL2_STATES == OMNI_U_CONST(9))                                                               // | || [A.1.1] SA5_C4  ||
        && (OMNI_DUAL_RAIL4_STATES == OMNI_U_CONST(81))                                                              // | || [A.1.1] SA5_C5  ||
        && (OMNI_TRIT_DUAL_RAIL_RUNG_COUNT == OMNI_U_CONST(6)),                                                      // | || [A.1.1] SA5_C6  ||
    trit_types_tribble_word27_dualrail_bounds,                                                                       // | || [A.1.1] SA5_NM  ||
    "Tribble3, Word27 and DualRail2/4 balanced radix-3 bounds must align");                                          // | || [A.1.1] SA5_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA6_OP  ||
    ((int)OMNI_T4_ZERO == 0) && ((int)OMNI_T4_POS1 == 1)                                                             // | || [A.1.1] SA6_C1  ||
        && ((int)OMNI_T4_NEG1 == 2) && ((int)OMNI_T4_NULL == 3)                                                      // | || [A.1.1] SA6_C2  ||
        && ((int)OMNI_TRIT_ERR_NULL == (int)OMNI_SENTINEL_HALT)                                                      // | || [A.1.1] SA6_C3  ||
        && ((int)OMNI_TRIT_ERR_DIV_ZERO == (int)OMNI_TRAP_BUS)                                                       // | || [A.1.1] SA6_C4  ||
        && ((int)OMNI_TRIT_ERR_OVERFLOW == (int)OMNI_TRAP_BOUNDS)                                                    // | || [A.1.1] SA6_C5  ||
        && ((int)OMNI_TRIT_ERR_PARITY == (int)OMNI_TRAP_PARITY_CRC),                                                 // | || [A.1.1] SA6_C6  ||
    trit_types_atom_and_tryte5_trap_pin,                                                                             // | || [A.1.1] SA6_NM  ||
    "T4 atom codes 0..3 and Tryte5 trap statuses must match Floor 0 & Floor 2A");                                    // | || [A.1.1] SA6_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA7_OP  ||
    (sizeof(omnicode_trit_types_cfg_t) == (size_t)OMNI_TRIT_TYPES_CFG_BYTES)                                         // | || [A.1.1] SA7_C1  ||
        && (sizeof(omnicode_trit_rung_spec_t) == (size_t)OMNI_TRIT_RUNG_SPEC_BYTES)                                  // | || [A.1.1] SA7_C2  ||
        && (sizeof(omnicode_trit_rung_table_t) == (size_t)OMNI_TRIT_RUNG_TABLE_BYTES),                               // | || [A.1.1] SA7_C3  ||
    trit_types_cfg_size_8b_pin,                                                                                      // | || [A.1.1] SA7_NM  ||
    "cfg_t (8B), rung_spec_t (24B) & rung_table_t (168B) POD sizes must stay pinned");                               // | || [A.1.1] SA7_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA8_OP  ||
    sizeof(omnicode_trit_types_flight_card_t) == (size_t)OMNI_TRIT_TYPES_FLIGHT_CARD_BYTES,                          // | || [A.1.1] SA8_C1  ||
    trit_types_flight_card_size_20b_pin,                                                                             // | || [A.1.1] SA8_NM  ||
    "omnicode_trit_types_flight_card_t must occupy exactly 20 bytes with zero padding");                             // | || [A.1.1] SA8_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA9_OP  ||
    ((int)OMNI_TRIT_TYPES_HALT < (int)OMNI_TRIT_TYPES_ROLLBACK)                                                      // | || [A.1.1] SA9_C1  ||
        && ((int)OMNI_TRIT_TYPES_ROLLBACK < (int)OMNI_TRIT_TYPES_AWAIT)                                              // | || [A.1.1] SA9_C2  ||
        && ((int)OMNI_TRIT_TYPES_AWAIT < (int)OMNI_TRIT_TYPES_PROCEED)                                               // | || [A.1.1] SA9_C3  ||
        && ((int)OMNI_TRIT_TYPES_CPI_TRIP < (int)OMNI_TRIT_TYPES_CPI_THROW)                                          // | || [A.1.1] SA9_C4  ||
        && ((int)OMNI_TRIT_TYPES_CPI_THROW < (int)OMNI_TRIT_TYPES_CPI_CATCH)                                         // | || [A.1.1] SA9_C5  ||
        && ((int)OMNI_TRIT_TYPES_CPI_CATCH < (int)OMNI_TRIT_TYPES_CPI_CLEAR)                                         // | || [A.1.1] SA9_C6  ||
        && ((int)OMNI_TRIT_TYPES_SRC_FALLBACK == 0)                                                                  // | || [A.1.1] SA9_C7  ||
        && ((int)OMNI_TRIT_TYPES_SRC_CONFIG == 1)                                                                    // | || [A.1.1] SA9_C8  ||
        && ((int)OMNI_TRIT_TYPES_SRC_DATA == 2)                                                                      // | || [A.1.1] SA9_C9  ||
        && ((int)OMNI_TRIT_TYPES_SRC_CONFIG_DATA == 3),                                                              // | || [A.1.1] SA9_C10 ||
    trit_types_twin_rail_lattice_pin,                                                                                // | || [A.1.1] SA9_NM  ||
    "Twin-Rail -SI and CPI- lattices and provenance tags must remain monotonic");                                    // | || [A.1.1] SA9_MS  ||
/** @brief O(1) Section 1 Always-Pass geometry, upstream seal & injected-config posture check. */                    // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [A.1.1] RET_S1  ||
omni_trit_types_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                        // | || [A.1.1] FN_S1   ||
  const omnicode_trit_types_cfg_t def_c = OMNI_TRIT_TYPES_DEFAULT_CFG;                                               // | || [A.1.1] S1_DEF  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                           // | || [A.1.1] S1_UP1  ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_TRIT_TYPES_UPSTREAM_PRELUDE_MASK)                     // | || [A.1.1] S1_UP2  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.1] S1_UP3  ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_TRIT_TYPES_UPSTREAM_CODES_BIT);                           // | || [A.1.1] S1_UP4  ||
  const bool pod_ok = (sizeof(omnicode_trit_types_cfg_t) == (size_t)OMNI_TRIT_TYPES_CFG_BYTES)                       // | || [A.1.1] S1_PD1  ||
      && (sizeof(omnicode_trit_types_flight_card_t) == (size_t)OMNI_TRIT_TYPES_FLIGHT_CARD_BYTES)                    // | || [A.1.1] S1_PD2  ||
      && (sizeof(omnicode_dual_rail2_t) == (size_t)OMNI_DUAL_RAIL2_BYTES)                                            // | || [A.1.1] S1_PD3  ||
      && (sizeof(omnicode_dual_rail4_t) == (size_t)OMNI_DUAL_RAIL4_BYTES)                                            // | || [A.1.1] S1_PD4  ||
      && (sizeof(omnicode_dual_rail64_t) == (size_t)OMNI_DUAL_RAIL64_BYTES);                                         // | || [A.1.1] S1_PD5  ||
  const bool def_ok = (omni_trit_types_validate_cfg(&def_c) >= OMNI_TRIT_TYPES_AWAIT);                               // | || [A.1.1] S1_DOK  ||
  OMNI_TRIPWIRE_GATE(up_ok && pod_ok && def_ok, OMNI_TRIT_TYPES_HALT);                                               // | || [A.1.1] S1_TRP  ||
  if (!allow_injected_proceed && (OMNI_TRIT_TYPES_CFG_INJECTED > 0)) {                                               // | || [A.1.1] S1_INJ  ||
    return OMNI_TRIT_TYPES_AWAIT;                                                                                    // | || [A.1.1] S1_AWT  ||
  }                                                                                                                  // | || [A.1.1] S1_EIN  ||
  return OMNI_TRIT_TYPES_PROCEED;                                                                                  // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion & DualRail2..64 Audit) | Z=0 NEVER_FAIL ]-----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Inverts void/unlocked-NULL_LOCK (-2), stale/bad-wall (-1), narrowed (0) & checks DualRail2..64.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves non-mutating Null-Sink Dominance and clean/null wire behavior across every width on stack.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs sec2_never_fail() strictly 1x & exposes preserved bool omni_trit_types_self_audit().     | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all faults invert | 0:AWAIT narrow/fallback | -1:ROLLBACK bad wall/rev | NULL:HALT breach.  | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Non-Destructive Fault-Inversion Bench & Legacy Self-Audit Entrypoint ]----------------------------- | || [A.2.1] FAULTS  ||
/** @brief Section 2 Never-Fail adversarial fault inversion & DualRail2..64 integrity sweep. */                      // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [A.2.1] RET_S2  ||
omni_trit_types_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                // | || [A.2.1] FN_S2   ||
  const omnicode_trit_types_cfg_t nom = OMNI_TRIT_TYPES_FALLBACK_CFG;                                                // | || [A.2.1] S2_NOM  ||
  omnicode_trit_types_cfg_t void_c = nom;                                                                            // | || [A.2.1] S2_VDC  ||
  omnicode_trit_types_cfg_t nol_c = nom;                                                                             // | || [A.2.1] S2_NLC  ||
  omnicode_trit_types_cfg_t stl_c = nom;                                                                             // | || [A.2.1] S2_STL  ||
  omnicode_trit_types_cfg_t him_c = nom;                                                                             // | || [A.2.1] S2_HIM  ||
  omnicode_trit_types_cfg_t bwl_c = nom;                                                                             // | || [A.2.1] S2_BWL  ||
  omnicode_trit_types_cfg_t bbl_c = nom;                                                                             // | || [A.2.1] S2_BBL  ||
  omnicode_trit_types_cfg_t nrw_c = nom;                                                                             // | || [A.2.1] S2_NRW  ||
  omnicode_trit_types_cfg_t sink = nom;                                                                              // | || [A.2.1] S2_SNK  ||
  omnicode_trit_types_source_t src = OMNI_TRIT_TYPES_SRC_DATA;                                                       // | || [A.2.1] S2_SRC  ||
  omnicode_trit_types_source_t exp_src = (OMNI_TRIT_TYPES_CFG_INJECTED > 0)                                          // | || [A.2.1] S2_ES1  ||
      ? OMNI_TRIT_TYPES_SRC_CONFIG : OMNI_TRIT_TYPES_SRC_FALLBACK;                                                   // | || [A.2.1] S2_ES2  ||
  const omnicode_dual_rail2_t a2 = omni_dual_rail2_make(                                                             // | || [A.2.1] S2_A2A  ||
      (uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_NEG1);                                                                 // | || [A.2.1] S2_A2B  ||
  const omnicode_dual_rail2_t n2 = omni_dual_rail2_negate(a2);                                                       // | || [A.2.1] S2_N2   ||
  const omnicode_dual_rail2_t b2 = omni_dual_rail2_make(                                                             // | || [A.2.1] S2_B2A  ||
      (uint8_t)OMNI_T4_POS1, (uint8_t)OMNI_T4_POS1);                                                                 // | || [A.2.1] S2_B2B  ||
  omnicode_dual_rail2_t d2;                                                                                          // | || [A.2.1] S2_D2   ||
  const omnicode_dual_rail4_t a4 = omni_dual_rail4_make(                                                             // | || [A.2.1] S2_A4A  ||
      (uint8_t)(OMNI_TRIT_TYPES_PROBE_ALT_LO8 & OMNI_DUAL_RAIL4_LANE_MASK),                                          // | || [A.2.1] S2_A4B  ||
      (uint8_t)(OMNI_TRIT_TYPES_PROBE_ALT_HI8 & OMNI_DUAL_RAIL4_LANE_MASK));                                         // | || [A.2.1] S2_A4C  ||
  const omnicode_dual_rail4_t n4 = omni_dual_rail4_negate(a4);                                                       // | || [A.2.1] S2_N4   ||
  const omnicode_dual_rail4_t b4 = omni_dual_rail4_make(                                                             // | || [A.2.1] S2_B4A  ||
      (uint8_t)OMNI_TRIT_TYPES_PROBE_COLLIDE8, (uint8_t)OMNI_TRIT_TYPES_PROBE_COLLIDE8);                             // | || [A.2.1] S2_B4B  ||
  const omnicode_dual_rail8_t a8 = omni_dual_rail8_make(                                                             // | || [A.2.1] S2_A8A  ||
      OMNI_TRIT_TYPES_PROBE_ALT_LO8, OMNI_TRIT_TYPES_PROBE_ALT_HI8);                                                 // | || [A.2.1] S2_A8B  ||
  const omnicode_dual_rail8_t n8 = omni_dual_rail8_negate(a8);                                                       // | || [A.2.1] S2_N8   ||
  const omnicode_dual_rail8_t b8 = omni_dual_rail8_make(                                                             // | || [A.2.1] S2_B8A  ||
      OMNI_TRIT_TYPES_PROBE_COLLIDE8, OMNI_TRIT_TYPES_PROBE_COLLIDE8);                                               // | || [A.2.1] S2_B8B  ||
  const omnicode_dual_rail16_t a16 = omni_dual_rail16_make(                                                          // | || [A.2.1] S2_A16A ||
      OMNI_TRIT_TYPES_PROBE_ALT_16A, OMNI_TRIT_TYPES_PROBE_ALT_16B);                                                 // | || [A.2.1] S2_A16B ||
  const omnicode_dual_rail16_t n16 = omni_dual_rail16_negate(a16);                                                   // | || [A.2.1] S2_N16  ||
  const omnicode_dual_rail32_t a32 = omni_dual_rail32_make(                                                          // | || [A.2.1] S2_A32A ||
      OMNI_TRIT_TYPES_PROBE_ALT_32A, OMNI_TRIT_TYPES_PROBE_ALT_32B);                                                 // | || [A.2.1] S2_A32B ||
  const omnicode_dual_rail32_t n32 = omni_dual_rail32_negate(a32);                                                   // | || [A.2.1] S2_N32  ||
  const omnicode_dual_rail64_t a64 = omni_dual_rail64_make(                                                          // | || [A.2.1] S2_A64A ||
      OMNI_TRIT_TYPES_PROBE_ALT_64A, OMNI_TRIT_TYPES_PROBE_ALT_64B);                                                 // | || [A.2.1] S2_A64B ||
  const omnicode_dual_rail64_t n64 = omni_dual_rail64_negate(a64);                                                   // | || [A.2.1] S2_N64  ||
  bool ok = false;                                                                                                   // | || [A.2.1] S2_OKV  ||
  bool cfg_ok;                                                                                                       // | || [A.2.1] S2_CFOK ||
  bool snk_ok;                                                                                                       // | || [A.2.1] S2_SKOK ||
  bool atom_ok;                                                                                                      // | || [A.2.1] S2_ATOK ||
  bool dr_ok;                                                                                                        // | || [A.2.1] S2_DROK ||
  void_c.version_tag = OMNI_TRIT_TYPES_VOID_REV32;                                                                   // | || [A.2.1] MK_VDC  ||
  nol_c.mode_mask = OMNI_TRIT_TYPES_POISON_NO_NULL_LOCK;                                                             // | || [A.2.1] MK_NLC  ||
  stl_c.version_tag = OMNI_TRIT_TYPES_STALE_REV4;                                                                    // | || [A.2.1] MK_STL  ||
  him_c.mode_mask = OMNI_TRIT_TYPES_POISON_HIGH_MODE;                                                                // | || [A.2.1] MK_HIM  ||
  bwl_c.default_wall = OMNI_TRIT_TYPES_BAD_WALL_POLICY;                                                              // | || [A.2.1] MK_BWL  ||
  bbl_c.strict_null_trap = OMNI_TRIT_TYPES_BAD_BOOL_FLAG;                                                            // | || [A.2.1] MK_BBL  ||
  nrw_c.mode_mask = OMNI_TRIT_TYPES_NARROWED_MODE;                                                                   // | || [A.2.1] MK_NRW  ||
  d2.raw = OMNI_TRIT_TYPES_PROBE_DIRTY_DR2;                                                                          // | || [A.2.1] MK_D2   ||
  cfg_ok = (omni_trit_types_validate_cfg((const omnicode_trit_types_cfg_t *)OMNI_NULL)                               // | || [A.2.1] C_NP1   ||
            == OMNI_TRIT_TYPES_ROLLBACK)                                                                             // | || [A.2.1] C_NP2   ||
      && (omni_trit_types_validate_cfg(&nom) == OMNI_TRIT_TYPES_PROCEED)                                             // | || [A.2.1] C_NOM   ||
      && (omni_trit_types_validate_cfg(&void_c) == OMNI_TRIT_TYPES_HALT)                                             // | || [A.2.1] C_VDC   ||
      && (omni_trit_types_validate_cfg(&nol_c) == OMNI_TRIT_TYPES_HALT)                                              // | || [A.2.1] C_NLC   ||
      && (omni_trit_types_validate_cfg(&stl_c) == OMNI_TRIT_TYPES_ROLLBACK)                                          // | || [A.2.1] C_STL   ||
      && (omni_trit_types_validate_cfg(&him_c) == OMNI_TRIT_TYPES_ROLLBACK)                                          // | || [A.2.1] C_HIM   ||
      && (omni_trit_types_validate_cfg(&bwl_c) == OMNI_TRIT_TYPES_ROLLBACK)                                          // | || [A.2.1] C_BWL   ||
      && (omni_trit_types_validate_cfg(&bbl_c) == OMNI_TRIT_TYPES_ROLLBACK)                                          // | || [A.2.1] C_BBL   ||
      && (omni_trit_types_validate_cfg(&nrw_c) == OMNI_TRIT_TYPES_AWAIT);                                            // | || [A.2.1] C_NRW   ||
  sink.version_tag = OMNI_TRIT_TYPES_CANARY_TAG;                                                                     // | || [A.2.1] MK_CNY  ||
  snk_ok = (omni_trit_types_resolve_cfg(                                                                             // | || [A.2.1] S_DM1   ||
                &nol_c, (omnicode_trit_types_cfg_t *)OMNI_NULL, &src) == OMNI_TRIT_TYPES_HALT)                       // | || [A.2.1] S_DM2   ||
      && (src == OMNI_TRIT_TYPES_SRC_DATA)                                                                           // | || [A.2.1] S_DM3   ||
      && (omni_trit_types_resolve_cfg(                                                                               // | || [A.2.1] S_NR1   ||
              &nom, (omnicode_trit_types_cfg_t *)OMNI_NULL, &src) == OMNI_TRIT_TYPES_ROLLBACK)                       // | || [A.2.1] S_NR2   ||
      && (omni_trit_types_resolve_cfg(&stl_c, &sink, &src) == OMNI_TRIT_TYPES_ROLLBACK)                              // | || [A.2.1] S_RBK   ||
      && (sink.version_tag == OMNI_TRIT_TYPES_CANARY_TAG)                                                            // | || [A.2.1] S_CNY   ||
      && (omni_trit_types_resolve_cfg(                                                                               // | || [A.2.1] S_FB1   ||
              (const omnicode_trit_types_cfg_t *)OMNI_NULL, &sink, &src) == OMNI_TRIT_TYPES_AWAIT)                   // | || [A.2.1] S_FB2   ||
      && (src == exp_src);                                                                                           // | || [A.2.1] S_FB3   ||
  atom_ok = (omni_t4_to_i8((uint8_t)OMNI_T4_POS1, &ok) == 1) && ok                                                   // | || [A.2.1] A_P1    ||
      && (omni_t4_to_i8((uint8_t)OMNI_T4_NEG1, &ok) == -1) && ok                                                     // | || [A.2.1] A_N1    ||
      && (omni_t4_to_i8((uint8_t)OMNI_T4_ZERO, &ok) == 0) && ok                                                      // | || [A.2.1] A_Z0    ||
      && (omni_t4_to_i8((uint8_t)OMNI_T4_NULL, &ok) == 0) && !ok                                                     // | || [A.2.1] A_NL    ||
      && (omni_t4_clamp(OMNI_TRIT_TYPES_PROBE_RAW_OOB) == OMNI_T4_NULL)                                              // | || [A.2.1] A_CLM   ||
      && omni_t4_is_valid((uint8_t)OMNI_T4_NEG1) && omni_t4_is_null((uint8_t)OMNI_T4_NULL)                           // | || [A.2.1] A_VN    ||
      && (omni_t4_flip_rail((uint8_t)OMNI_T4_POS1) == OMNI_T4_NEG1)                                                  // | || [A.2.1] A_FL1   ||
      && (omni_t4_flip_rail((uint8_t)OMNI_T4_NULL) == OMNI_T4_NULL)                                                  // | || [A.2.1] A_FLN   ||
      && (omni_t4_flip_rail(OMNI_TRIT_TYPES_PROBE_RAW_OOB) == OMNI_T4_NULL)                                          // | || [A.2.1] A_FLO   ||
      && (omni_t4_from_i8(-1) == OMNI_T4_NEG1) && (omni_t4_from_i8(1) == OMNI_T4_POS1)                               // | || [A.2.1] A_FI1   ||
      && (omni_t4_from_i8(0) == OMNI_T4_ZERO)                                                                        // | || [A.2.1] A_FI0   ||
      && (omni_t4_from_i8(OMNI_TRIT_TYPES_PROBE_BAD_I8) == OMNI_T4_NULL)                                             // | || [A.2.1] A_FIN   ||
      && (omni_t4_to_t3_fwd((uint8_t)OMNI_T4_POS1) != omni_t4_to_t3_rev((uint8_t)OMNI_T4_POS1))                      // | || [A.2.1] A_T3    ||
      && (OMNI_T3_RAIL(omni_t4_to_t3_fwd(OMNI_TRIT_TYPES_PROBE_RAW_OOB)) == (uint8_t)OMNI_T4_NULL);                  // | || [A.2.1] A_T3O   ||
  dr_ok = omni_dual_rail2_is_clean(a2) && omni_dual_rail2_is_clean(n2)                                               // | || [A.2.1] D_2A    ||
      && (omni_dual_rail2_pos(n2) == (uint8_t)OMNI_T4_NEG1)                                                          // | || [A.2.1] D_2B    ||
      && omni_dual_rail2_has_null(b2) && omni_dual_rail2_has_null(d2)                                                // | || [A.2.1] D_2C    ||
      && omni_dual_rail2_has_null(omni_dual_rail2_negate(d2))                                                        // | || [A.2.1] D_2D    ||
      && omni_dual_rail4_is_clean(a4) && omni_dual_rail4_is_clean(n4)                                                // | || [A.2.1] D_4A    ||
      && (omni_dual_rail4_pos(n4) == omni_dual_rail4_neg(a4)) && omni_dual_rail4_has_null(b4)                        // | || [A.2.1] D_4B    ||
      && omni_dual_rail8_is_clean(a8) && omni_dual_rail8_is_clean(n8)                                                // | || [A.2.1] D_8A    ||
      && (n8.pos == OMNI_TRIT_TYPES_PROBE_ALT_HI8) && omni_dual_rail8_has_null(b8)                                   // | || [A.2.1] D_8B    ||
      && omni_dual_rail16_is_clean(a16) && omni_dual_rail16_is_clean(n16)                                            // | || [A.2.1] D_16A   ||
      && (n16.pos == OMNI_TRIT_TYPES_PROBE_ALT_16B) && !omni_dual_rail16_has_null(a16)                               // | || [A.2.1] D_16B   ||
      && omni_dual_rail32_is_clean(a32) && omni_dual_rail32_is_clean(n32)                                            // | || [A.2.1] D_32A   ||
      && (n32.pos == OMNI_TRIT_TYPES_PROBE_ALT_32B) && !omni_dual_rail32_has_null(a32)                               // | || [A.2.1] D_32B   ||
      && omni_dual_rail64_is_clean(a64) && omni_dual_rail64_is_clean(n64)                                            // | || [A.2.1] D_64A   ||
      && (n64.pos == OMNI_TRIT_TYPES_PROBE_ALT_64B) && !omni_dual_rail64_has_null(a64);                              // | || [A.2.1] D_64B   ||
  OMNI_TRIPWIRE_GATE(cfg_ok && snk_ok && atom_ok && dr_ok, OMNI_TRIT_TYPES_HALT);                                    // | || [A.2.1] S2_TRP  ||
  return OMNI_TRIT_TYPES_PROCEED;                                                                                  // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Legacy Leaf 0 self-audit wrapper delegating cleanly to Section 2 Never-Fail bench. */                     // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_trit_types_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.2.1] FN_SA   ||
  return omni_trit_types_sec2_never_fail() == OMNI_TRIT_TYPES_PROCEED;                                             // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live 4-Signal Quad & Tripwire Interlock | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Binds compile-time OMNI_TRIPWIRE, 1x triad_gate_core_, cfg_triad_gate & legacy wire triad_gate.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Release-safe 4-Signal Quad checks active while avoiding redundant 2x Section 2 self-audits.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 pins OMNI_TRIPWIRE + internal 1x core + public policy and raw-wire triad gates.               | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED nominal | 0:AWAIT fallback/narrow | -1:ROLLBACK skew | NULL:HALT poison/audit drift.        | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Policy Gate Core & Legacy 2-Bit Wire Triad Gate ]--------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_TRIT_INTERFACE_REV == OMNI_U_CONST(5))                                                                     // | || [A.3.1] WIRE_2  ||
        && (OMNI_TRIT_PACK_MODE_COUNT == OMNI_U_CONST(8))                                                            // | || [A.3.1] WIRE_3  ||
        && (OMNI_TRIT_DUAL_RAIL_RUNG_COUNT == OMNI_U_CONST(6)),                                                      // | || [A.3.1] WIRE_4  ||
    trit_types_rev5_wire,                                                                                            // | || [A.3.1] WIRE_5  ||
    "Tripwire: Floor 2C trit/types.h must lock Rev 5, 8 pack modes and 6 DualRail rungs");                         // ==| || [A.3.1] WIRE_6  ||
/** @brief Single-pass internal Section 3 Triad Gate reusing pre-computed sec2_ok cleanly. */                        // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_types_triad_gate_core_(                       // | || [A.3.1] FN_TGC1 ||
    const omnicode_trit_types_cfg_t *cfg,                                                                            // | || [A.3.1] FN_TGC2 ||
    omnicode_trit_types_source_t caller_src,                                                                         // | || [A.3.1] FN_TGC2S||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_trit_types_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [A.3.1] FN_TGC4 ||
    omnicode_trit_types_source_t *OMNI_RESTRICT out_src                                                              // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  omnicode_trit_types_cfg_t local_cfg = OMNI_TRIT_TYPES_DEFAULT_CFG;                                                 // | || [A.3.1] TGC_CF  ||
  omnicode_trit_types_source_t local_src = OMNI_TRIT_TYPES_SRC_FALLBACK;                                             // | || [A.3.1] TGC_SR  ||
  enum omnicode_trit_types_status st;                                                                                // | || [A.3.1] TGC_ST  ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_TRIT_TYPES_HALT);                                                                 // | || [A.3.1] TGC_WIR ||
  st = omni_trit_types_resolve_cfg_from(cfg, caller_src, &local_cfg, &local_src);                                    // | || [A.3.1] TGC_RES ||
  OMNI_TRIPWIRE_GATE(st != OMNI_TRIT_TYPES_HALT, OMNI_TRIT_TYPES_HALT);                                              // | || [A.3.1] TGC_HLT ||
  OMNI_THROW_IF(st == OMNI_TRIT_TYPES_ROLLBACK, OMNI_TRIT_TYPES_ROLLBACK);                                           // | || [A.3.1] TGC_RBK ||
  if (out_res != OMNI_NULL) { *out_res = local_cfg; }                                                                // | || [A.3.1] TGC_WCF ||
  if (out_src != OMNI_NULL) { *out_src = local_src; }                                                                // | || [A.3.1] TGC_WSR ||
  OMNI_CLEAR_IF(st == OMNI_TRIT_TYPES_PROCEED, OMNI_TRIT_TYPES_PROCEED);                                             // | || [A.3.1] TGC_CLR ||
  return OMNI_CATCH_OR(st == OMNI_TRIT_TYPES_AWAIT, OMNI_TRIT_TYPES_AWAIT, OMNI_TRIT_TYPES_HALT);                  // ==| || [A.3.1] TGC_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 policy Triad Gate routing caller card through live 4-Signal Quad. */                     // | || [A.3.1] DOC_CTG ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [A.3.1] RET_CTG ||
omni_trit_types_cfg_triad_gate(const omnicode_trit_types_cfg_t *cfg) OMNI_NOEXCEPT {                                 // | || [A.3.1] FN_CTG  ||
  return omni_trit_types_triad_gate_core_(                                                                           // | || [A.3.1] CTG_1   ||
      cfg, OMNI_TRIT_TYPES_SRC_DATA,                                                                                 // | || [A.3.1] CTG_1S  ||
      omni_trit_types_sec2_never_fail() == OMNI_TRIT_TYPES_PROCEED,                                                  // | || [A.3.1] CTG_2   ||
      (omnicode_trit_types_cfg_t *)OMNI_NULL, (omnicode_trit_types_source_t *)OMNI_NULL);                          // ==| || [A.3.1] CTG_3   ||
}                                                                                                                    // | || [A.3.1] END_CTG ||
/** @brief Preserved raw 2-bit wire atom Triad Gate (+1 +/-1, 0 flux, -1 NULL, -2 audit drift). */                   // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline int omni_trit_types_triad_gate(uint8_t raw) OMNI_NOEXCEPT {                             // | || [A.3.1] FN_TG   ||
  OMNI_TRIPWIRE_GATE(omni_trit_types_self_audit(), -2);                                                              // | || [A.3.1] TG_WIRE ||
  OMNI_THROW_IF(omni_t4_is_null(raw), -1);                                                                           // | || [A.3.1] TG_THRW ||
  return OMNI_CATCH_OR(raw != (uint8_t)OMNI_T4_ZERO, 1, 0);                                                        // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence Sweep & DAR Map | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Sweeps 4..128b lane classification, width.h round-trips, popcount & DAR error-card pointers.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 feeds codec.h, arith.h, trit.h & registers/ cleanly without 2x self-audit cost.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs edge_probe() on stack; A.4.2 maps every section to error_codes/trit.toml 0x0281..0x0286. | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 6 lanes & gates ok | 0:AWAIT subword off | -1:ROLLBACK bad lane | NULL:HALT emergence drift.| || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up DualRail2..64 Lane Manifold & Gate Emergence Probe ]---------------------------------- | || [A.4.1] PROBE   ||
/** @brief Section 4 1-layer-up emergence sweep across 4..128b lanes, Tryte5 traps & core gates. */                  // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [A.4.1] RET_EP  ||
omni_trit_types_edge_probe(void) OMNI_NOEXCEPT {                                                                     // | || [A.4.1] FN_EP   ||
  const omnicode_trit_types_cfg_t def_c = omni_trit_types_default_cfg();                                             // | || [A.4.1] EP_DEF  ||
  const omnicode_trit_types_cfg_t flb_c = omni_trit_types_fallback_cfg();                                            // | || [A.4.1] EP_FLB  ||
  omnicode_trit_types_cfg_t nrw_c = flb_c;                                                                           // | || [A.4.1] EP_NRW  ||
  omnicode_trit_types_cfg_t bad_c = flb_c;                                                                           // | || [A.4.1] EP_BAD  ||
  omnicode_trit_types_cfg_t psn_c = flb_c;                                                                           // | || [A.4.1] EP_PSN  ||
  const uint16_t b2 = (uint16_t)OMNI_DUAL_RAIL2_BITS;                                                                // | || [A.4.1] EP_B2   ||
  const uint16_t b4 = (uint16_t)OMNI_DUAL_RAIL4_BITS;                                                                // | || [A.4.1] EP_B4   ||
  const uint16_t b8 = (uint16_t)OMNI_DUAL_RAIL8_BITS;                                                                // | || [A.4.1] EP_B8   ||
  const uint16_t b16 = (uint16_t)OMNI_DUAL_RAIL16_BITS;                                                              // | || [A.4.1] EP_B16  ||
  const uint16_t b32 = (uint16_t)OMNI_DUAL_RAIL32_BITS;                                                              // | || [A.4.1] EP_B32  ||
  const uint16_t b64 = (uint16_t)OMNI_DUAL_RAIL64_BITS;                                                              // | || [A.4.1] EP_B64  ||
  bool lane_ok;                                                                                                      // | || [A.4.1] EP_LNOK ||
  bool alg_ok;                                                                                                       // | || [A.4.1] EP_ALOK ||
  bool gate_ok;                                                                                                      // | || [A.4.1] EP_GTOK ||
  nrw_c.mode_mask = OMNI_TRIT_TYPES_NARROWED_MODE;                                                                   // | || [A.4.1] MK_NRW  ||
  bad_c.default_wall = OMNI_TRIT_TYPES_BAD_WALL_POLICY;                                                              // | || [A.4.1] MK_BAD  ||
  psn_c.mode_mask = OMNI_TRIT_TYPES_POISON_NO_NULL_LOCK;                                                             // | || [A.4.1] MK_PSN  ||
  lane_ok = (omni_trit_types_classify_lane_bits(b2, true) == OMNI_TRIT_TYPES_PROCEED)                                // | || [A.4.1] LN_1    ||
      && (omni_trit_types_classify_lane_bits(b2, false) == OMNI_TRIT_TYPES_AWAIT)                                    // | || [A.4.1] LN_2    ||
      && (omni_trit_types_classify_lane_bits(b4, true) == OMNI_TRIT_TYPES_PROCEED)                                   // | || [A.4.1] LN_3    ||
      && (omni_trit_types_classify_lane_bits(b4, false) == OMNI_TRIT_TYPES_AWAIT)                                    // | || [A.4.1] LN_4    ||
      && (omni_trit_types_classify_lane_bits(b8, false) == OMNI_TRIT_TYPES_PROCEED)                                  // | || [A.4.1] LN_5    ||
      && (omni_trit_types_classify_lane_bits(b16, false) == OMNI_TRIT_TYPES_PROCEED)                                 // | || [A.4.1] LN_6    ||
      && (omni_trit_types_classify_lane_bits(b32, false) == OMNI_TRIT_TYPES_PROCEED)                                 // | || [A.4.1] LN_7    ||
      && (omni_trit_types_classify_lane_bits(b64, false) == OMNI_TRIT_TYPES_PROCEED)                                 // | || [A.4.1] LN_8    ||
      && (omni_trit_types_classify_lane_bits(OMNI_TRIT_TYPES_BAD_LANE_BITS6, true)                                   // | || [A.4.1] LN_9A   ||
          == OMNI_TRIT_TYPES_ROLLBACK)                                                                               // | || [A.4.1] LN_9B   ||
      && (omni_trit_types_classify_lane_bits(0U, true) == OMNI_TRIT_TYPES_HALT)                                      // | || [A.4.1] LN_10   ||
      && (omni_trit_types_classify_lane_bits(OMNI_TRIT_TYPES_VOID_U16, true)                                         // | || [A.4.1] LN_11A  ||
          == OMNI_TRIT_TYPES_HALT)                                                                                   // | || [A.4.1] LN_11B  ||
      && (omni_width_lane_trits_for_bits(b2) == (uint8_t)OMNI_DUAL_RAIL2_TRITS)                                      // | || [A.4.1] LN_12   ||
      && (omni_width_lane_trits_for_bits(b4) == (uint8_t)OMNI_DUAL_RAIL4_TRITS)                                      // | || [A.4.1] LN_13   ||
      && (omni_width_bits_for_lane_trits((uint8_t)OMNI_DUAL_RAIL64_TRITS) == b64);                                   // | || [A.4.1] LN_14   ||
  alg_ok = (omni_popcount32((uint32_t)OMNI_TRIT_TYPES_MODE_ALL)                                                      // | || [A.4.1] AL_1A   ||
            == (uint8_t)OMNI_TRIT_TYPES_MODE_COUNT)                                                                  // | || [A.4.1] AL_1B   ||
      && omni_pack_mode_is_valid((uint8_t)OMNI_PACK_MODE_8X1)                                                        // | || [A.4.1] AL_2    ||
      && !omni_pack_mode_is_valid((uint8_t)OMNI_TRIT_PACK_MODE_COUNT)                                                // | || [A.4.1] AL_3    ||
      && omni_wall_policy_is_valid((uint8_t)OMNI_WALL_CARRY)                                                         // | || [A.4.1] AL_4    ||
      && !omni_wall_policy_is_valid(OMNI_TRIT_TYPES_BAD_WALL_POLICY)                                                 // | || [A.4.1] AL_5    ||
      && (omni_trit_status_to_t4(OMNI_TRIT_OK) == OMNI_TRIT_TYPES_PROCEED)                                           // | || [A.4.1] AL_6    ||
      && (omni_trit_status_to_t4(OMNI_TRIT_ERR_OVERFLOW) == OMNI_TRIT_TYPES_ROLLBACK)                                // | || [A.4.1] AL_7    ||
      && (omni_trit_status_to_t4(OMNI_TRIT_ERR_NULL) == OMNI_TRIT_TYPES_HALT)                                        // | || [A.4.1] AL_8    ||
      && (omni_trit_types_t4_meet(OMNI_TRIT_TYPES_PROCEED, OMNI_TRIT_TYPES_HALT)                                     // | || [A.4.1] AL_9A   ||
          == OMNI_TRIT_TYPES_HALT)                                                                                   // | || [A.4.1] AL_9B   ||
      && (omni_trit_types_t4_meet(OMNI_TRIT_TYPES_AWAIT, OMNI_TRIT_TYPES_ROLLBACK)                                   // | || [A.4.1] AL_10A  ||
          == OMNI_TRIT_TYPES_ROLLBACK)                                                                               // | || [A.4.1] AL_10B  ||
      && (omni_trit_types_protocol_status(&def_c) >= OMNI_TRIT_TYPES_AWAIT)                                          // | || [A.4.1] AL_11   ||
      && (omni_trit_types_protocol_status((const omnicode_trit_types_cfg_t *)OMNI_NULL)                              // | || [A.4.1] AL_12A  ||
          == OMNI_TRIT_TYPES_AWAIT)                                                                                  // | || [A.4.1] AL_12B  ||
      && omni_dual_rail2_has_null(omni_dual_rail2_null())                                                            // | || [A.4.1] AL_N2   ||
      && !omni_dual_rail2_is_clean(omni_dual_rail2_null())                                                           // | || [A.4.1] AL_C2   ||
      && omni_dual_rail4_has_null(omni_dual_rail4_null())                                                            // | || [A.4.1] AL_N4   ||
      && !omni_dual_rail4_is_clean(omni_dual_rail4_null())                                                           // | || [A.4.1] AL_C4   ||
      && omni_dual_rail8_has_null(omni_dual_rail8_null())                                                            // | || [A.4.1] AL_N8   ||
      && !omni_dual_rail8_is_clean(omni_dual_rail8_null())                                                           // | || [A.4.1] AL_C8   ||
      && omni_dual_rail16_has_null(omni_dual_rail16_null())                                                          // | || [A.4.1] AL_N16  ||
      && !omni_dual_rail16_is_clean(omni_dual_rail16_null())                                                         // | || [A.4.1] AL_C16  ||
      && omni_dual_rail32_has_null(omni_dual_rail32_null())                                                          // | || [A.4.1] AL_N32  ||
      && !omni_dual_rail32_is_clean(omni_dual_rail32_null())                                                         // | || [A.4.1] AL_C32  ||
      && omni_dual_rail64_has_null(omni_dual_rail64_null())                                                          // | || [A.4.1] AL_N64  ||
      && !omni_dual_rail64_is_clean(omni_dual_rail64_null());                                                        // | || [A.4.1] AL_C64  ||
  {                                                                                                                  // | || [A.4.1] GT_BLK  ||
    omnicode_trit_types_cfg_t *const n_cfg = (omnicode_trit_types_cfg_t *)OMNI_NULL;                                 // | || [A.4.1] N_CFG   ||
    omnicode_trit_types_source_t *const n_src = (omnicode_trit_types_source_t *)OMNI_NULL;                           // | || [A.4.1] N_SRC   ||
    const enum omnicode_trit_types_status s_nom =                                                                    // | || [A.4.1] RUN_NM1 ||
        omni_trit_types_triad_gate_core_(&flb_c, OMNI_TRIT_TYPES_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_NM2 ||
    const enum omnicode_trit_types_status s_nrw =                                                                    // | || [A.4.1] RUN_NW1 ||
        omni_trit_types_triad_gate_core_(&nrw_c, OMNI_TRIT_TYPES_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_NW2 ||
    const enum omnicode_trit_types_status s_bad =                                                                    // | || [A.4.1] RUN_BD1 ||
        omni_trit_types_triad_gate_core_(&bad_c, OMNI_TRIT_TYPES_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_BD2 ||
    const enum omnicode_trit_types_status s_psn =                                                                    // | || [A.4.1] RUN_PS1 ||
        omni_trit_types_triad_gate_core_(&psn_c, OMNI_TRIT_TYPES_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_PS2 ||
    gate_ok = (s_nom == OMNI_TRIT_TYPES_PROCEED) && (s_nrw == OMNI_TRIT_TYPES_AWAIT)                                 // | || [A.4.1] GT_OK1  ||
        && (s_bad == OMNI_TRIT_TYPES_ROLLBACK) && (s_psn == OMNI_TRIT_TYPES_HALT);                                   // | || [A.4.1] GT_OK2  ||
  }                                                                                                                  // | || [A.4.1] GT_END  ||
  OMNI_TRIPWIRE_GATE(lane_ok && alg_ok && gate_ok, OMNI_TRIT_TYPES_HALT);                                            // | || [A.4.1] EP_TRP  ||
  return OMNI_TRIT_TYPES_PROCEED;                                                                                  // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: DAR Fault-Localization Map (data/abi/error_codes/trit.toml 0x0241..0x0244) ]------------------------| || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=types.h:O.3..O.4  | res=R20 | code=T0.F2C.TYPES.ERR_DISARMED_NULL_LOCK | 0xF3       | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=types.h:B.1..B.2  | res=R10 | code=T0.F2C.TYPES.ERR_LANE_WIDTH_CORRIDOR | 0xF9      | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=types.h:resolve   | res=R15 | code=T0.F2C.TYPES.ERR_NULL_SINK_OR_DIV_TAG | 0xF4     | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=codec+arith+trit  | res=R5  | code=T0.F2C.TYPES.ERR_STATUS_OR_REV_PARITY | 0xFB     | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), CPI- Macro clarity (0xFF & 0x01) & live VALID/SOUND sheet.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) decoupled from Micro -SI request control.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, pure macro_from_ground, live macro_clarity & audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI trit types control state into its corresponding CPI- clarity signal. */                   // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_trit_types_cpi_signal                                                     // | || [A.5.1] RET_S2C ||
omni_trit_types_si_to_cpi(enum omnicode_trit_types_status st) OMNI_NOEXCEPT {                                        // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_TRIT_TYPES_PROCEED, OMNI_TRIT_TYPES_CPI_CLEAR);                                           // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_TRIT_TYPES_AWAIT) {                                                                                 // | || [A.5.1] S2C_A   ||
    return OMNI_TRIT_TYPES_CPI_CATCH;                                                                                // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_TRIT_TYPES_ROLLBACK, OMNI_TRIT_TYPES_CPI_THROW);                                          // | || [A.5.1] S2C_THW ||
  return OMNI_TRIT_TYPES_CPI_TRIP;                                                                                 // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI trit types control value. */                        // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [A.5.1] RET_C2S ||
omni_trit_types_cpi_to_si(enum omnicode_trit_types_cpi_signal sig) OMNI_NOEXCEPT {                                   // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_TRIT_TYPES_CPI_CLEAR, OMNI_TRIT_TYPES_PROCEED);                                          // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_TRIT_TYPES_CPI_CATCH) {                                                                            // | || [A.5.1] C2S_K   ||
    return OMNI_TRIT_TYPES_AWAIT;                                                                                    // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_TRIT_TYPES_CPI_THROW, OMNI_TRIT_TYPES_ROLLBACK);                                         // | || [A.5.1] C2S_RBK ||
  return OMNI_TRIT_TYPES_HALT;                                                                                     // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_trit_types_cpi_signal                                                     // | || [A.5.1] RET_MFG ||
omni_trit_types_macro_from_ground(enum omnicode_trit_types_status s_ground) OMNI_NOEXCEPT {                          // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_TRIT_TYPES_CFG_INJECTED > 0);                                                          // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_TRIT_TYPES_PROCEED) && injected) {                                                           // | || [A.5.1] MFG_IF  ||
    return OMNI_TRIT_TYPES_CPI_CATCH;                                                                                // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_trit_types_si_to_cpi(s_ground);                                                                      // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Internal live frontier gate covering Floor 0 (0xFF) & Floor 2A codes tip (0x01). */                       // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_trit_types_upstreams_ready_(void) OMNI_NOEXCEPT {                             // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_TRIT_TYPES_UPSTREAM_PRELUDE_MASK)                     // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_TRIT_TYPES_UPSTREAM_CODES_BIT)                            // | || [A.5.1] UPR_5   ||
      && omni_codes_is_ready();                                                                                    // ==| || [A.5.1] UPR_6   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & prelude (0xFF) + codes (0x01). */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_trit_types_cpi_signal                                                     // | || [A.5.1] RET_MAC ||
omni_trit_types_macro_clarity(void) OMNI_NOEXCEPT {                                                                  // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_trit_types_upstreams_ready_();                                                             // | || [A.5.1] MAC_UP  ||
  enum omnicode_trit_types_status s24;                                                                               // | || [A.5.1] MAC_24  ||
  enum omnicode_trit_types_status s_ground;                                                                          // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_TRIT_TYPES_CPI_TRIP);                                                               // | || [A.5.1] MAC_TRP ||
  s24 = omni_trit_types_t4_meet(                                                                                     // | || [A.5.1] MAC_C1  ||
      omni_trit_types_sec2_never_fail(), omni_trit_types_edge_probe());                                              // | || [A.5.1] MAC_C2  ||
  s_ground = omni_trit_types_t4_meet(omni_trit_types_sec1_always_pass(true), s24);                                   // | || [A.5.1] MAC_CGN ||
  return omni_trit_types_macro_from_ground(s_ground);                                                              // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 trit types proof sections & Twin-Rail ground via T4 meet-lattice. */                        // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status                                                         // | || [A.5.1] RET_VRD ||
omni_trit_types_audit_verdict(const omnicode_trit_types_cfg_t *cfg) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_VRD  ||
  const bool up_ok = omni_trit_types_upstreams_ready_();                                                             // | || [A.5.1] VRD_UP  ||
  const enum omnicode_trit_types_status s1 = OMNI_CATCH_OR(                                                          // | || [A.5.1] RUN_S1A ||
      up_ok, omni_trit_types_sec1_always_pass(true), OMNI_TRIT_TYPES_HALT);                                          // | || [A.5.1] RUN_S1B ||
  const enum omnicode_trit_types_status s2 = omni_trit_types_sec2_never_fail();                                      // | || [A.5.1] RUN_S2  ||
  const enum omnicode_trit_types_status s3 = omni_trit_types_triad_gate_core_(                                       // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_TRIT_TYPES_SRC_DATA, s2 == OMNI_TRIT_TYPES_PROCEED,                                                  // | || [A.5.1] RUN_S3B ||
      (omnicode_trit_types_cfg_t *)OMNI_NULL, (omnicode_trit_types_source_t *)OMNI_NULL);                            // | || [A.5.1] RUN_S3C ||
  const enum omnicode_trit_types_status s4 = omni_trit_types_edge_probe();                                           // | || [A.5.1] RUN_S4  ||
  const enum omnicode_trit_types_cpi_signal macro_cpi = OMNI_CATCH_OR(                                               // | || [A.5.1] VRD_M1  ||
      up_ok,                                                                                                         // | || [A.5.1] VRD_M2  ||
      omni_trit_types_macro_from_ground(                                                                             // | || [A.5.1] VRD_M3  ||
          omni_trit_types_t4_meet(s1, omni_trit_types_t4_meet(s2, s4))),                                             // | || [A.5.1] VRD_M4  ||
      OMNI_TRIT_TYPES_CPI_TRIP);                                                                                     // | || [A.5.1] VRD_M5  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_trit_types_t4_meet(omni_trit_types_cpi_to_si(macro_cpi), s3),                                      // | || [A.5.1] MEET_2  ||
      OMNI_TRIT_TYPES_HALT);                                                                                       // ==| || [A.5.1] MEET_3  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Sweeps wire colors (00/01/10/11), all six word sizes (4b..128b), and fault stops so    : || [A.6] HUMAN     ||
// ||   :   no corrupt signal sneaks past Leaf 0 into codec.h, arith.h, or register math.                               : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 0 [TRIT] 4x4 state-machine bench pinning 9 static asserts,    : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, 1x sec2 core, Macro CPI- clarity & DAR_MAP pointers (0x0281..0x0286).         : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=trit | subsystems=3 | archetype=c_header_abi                          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 0 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (baton 0x01 -> codec.h).      | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Trit Types Execution & 20B Flight Card | Z=0 EXECUTION ]-----------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes only after DualRail2..64 & Floor 0 (0xFF) + Floor 2A codes (0x01) clear.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks prelude+codes live, runs sec1..sec4 strictly 1x & projects pure Macro CPI- clarity.    | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 0 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_types_flight_card_resolved_(                  // | || [C.1.1] FN_FCR1 ||
    const omnicode_trit_types_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FCR2 ||
    omnicode_trit_types_source_t caller_src,                                                                         // | || [C.1.1] FN_FCR2S||
    omnicode_trit_types_flight_card_t *OMNI_RESTRICT out_card,                                                       // | || [C.1.1] FN_FCR3 ||
    omnicode_trit_types_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [C.1.1] FN_FCR4 ||
    omnicode_trit_types_source_t *OMNI_RESTRICT out_src                                                              // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_trit_types_cfg_t res_cfg = OMNI_TRIT_TYPES_DEFAULT_CFG;                                                   // | || [C.1.1] RES_CF  ||
  omnicode_trit_types_source_t res_src = OMNI_TRIT_TYPES_SRC_FALLBACK;                                               // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_trit_types_upstreams_ready_();                                                             // | || [C.1.1] UP_OK   ||
  enum omnicode_trit_types_status s1;                                                                                // | || [C.1.1] VAR_S1  ||
  enum omnicode_trit_types_status s2;                                                                                // | || [C.1.1] VAR_S2  ||
  enum omnicode_trit_types_status s3;                                                                                // | || [C.1.1] VAR_S3  ||
  enum omnicode_trit_types_status s4;                                                                                // | || [C.1.1] VAR_S4  ||
  enum omnicode_trit_types_cpi_signal macro_cpi;                                                                     // | || [C.1.1] VAR_MC  ||
  enum omnicode_trit_types_status macro_st;                                                                          // | || [C.1.1] VAR_MS  ||
  enum omnicode_trit_types_status final_st;                                                                          // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_trit_types_sec1_always_pass(true), OMNI_TRIT_TYPES_HALT);                           // | || [C.1.1] RUN_S1  ||
  s2 = omni_trit_types_sec2_never_fail();                                                                            // | || [C.1.1] RUN_S2  ||
  s3 = omni_trit_types_triad_gate_core_(                                                                             // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_TRIT_TYPES_PROCEED, &res_cfg, &res_src);                                           // | || [C.1.1] RUN_S3B ||
  s4 = omni_trit_types_edge_probe();                                                                                 // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_trit_types_macro_from_ground(                                                                             // | || [C.1.1] RUN_MC3 ||
          omni_trit_types_t4_meet(s1, omni_trit_types_t4_meet(s2, s4))),                                             // | || [C.1.1] RUN_MC4 ||
      OMNI_TRIT_TYPES_CPI_TRIP);                                                                                     // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_trit_types_cpi_to_si(macro_cpi);                                                                   // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(                                                                                          // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_trit_types_t4_meet(macro_st, s3), OMNI_TRIT_TYPES_HALT);                                           // | || [C.1.1] TWIN_M2 ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_trit_types_t4_meet(final_st, OMNI_TRIT_TYPES_ROLLBACK);                                              // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_TRIT_TYPES_AWAIT)) {                                                                // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_TRIT_TYPES_BATON_BIT;                                                                 // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_TRIT_TYPES_INTERFACE_REV;                                                 // | || [C.1.1] ST_REV  ||
  out_card->tribble_states = (uint16_t)OMNI_TRIBBLE3_STATES;                                                         // | || [C.1.1] ST_TRB  ||
  out_card->dual_rail_rungs = (uint8_t)OMNI_TRIT_DUAL_RAIL_RUNG_COUNT;                                               // | || [C.1.1] ST_RNG  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->default_wall = res_cfg.default_wall;                                                                     // | || [C.1.1] ST_WAL  ||
  out_card->upstream_mask = (uint8_t)OMNI_CODES_BATON_BIT;                                                           // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate Leaf 0 20B Flight Card with explicit 2-bit caller provenance. */                                 // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_types_flight_card_from(                       // | || [C.1.1] FN_FCF1 ||
    const omnicode_trit_types_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FCF2 ||
    omnicode_trit_types_source_t caller_src,                                                                         // | || [C.1.1] FN_FCF3 ||
    omnicode_trit_types_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_trit_types_flight_card_resolved_(cfg, caller_src, out_card,                                            // | || [C.1.1] FCF_DL1 ||
      (omnicode_trit_types_cfg_t *)OMNI_NULL, (omnicode_trit_types_source_t *)OMNI_NULL);                          // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 0 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0xFF/0x01. */                     // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_types_flight_card(                            // | || [C.1.1] FN_FC1  ||
    const omnicode_trit_types_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FC2  ||
    omnicode_trit_types_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_trit_types_flight_card_from(cfg, OMNI_TRIT_TYPES_SRC_DATA, out_card);                                // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_types_execute_from(                           // | || [C.1.1] FN_EF1  ||
    const omnicode_trit_types_cfg_t *cfg,                                                                            // | || [C.1.1] FN_EF2  ||
    omnicode_trit_types_source_t caller_src,                                                                         // | || [C.1.1] FN_EF2S ||
    omnicode_trit_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [C.1.1] FN_EF3  ||
    omnicode_trit_types_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_EF4  ||
    omnicode_trit_types_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_trit_types_flight_card_t card;                                                                            // | || [C.1.1] EX_CRD  ||
  omnicode_trit_types_cfg_t res_cfg = OMNI_TRIT_TYPES_DEFAULT_CFG;                                                   // | || [C.1.1] EX_RCF  ||
  omnicode_trit_types_source_t res_src = OMNI_TRIT_TYPES_SRC_FALLBACK;                                               // | || [C.1.1] EX_RSR  ||
  const enum omnicode_trit_types_status card_st =                                                                    // | || [C.1.1] EX_BL1  ||
      omni_trit_types_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                             // | || [C.1.1] EX_BL2  ||
  enum omnicode_trit_types_status final_st;                                                                          // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_TRIT_TYPES_HALT);                                           // | || [C.1.1] EX_WHL  ||
    final_st = omni_trit_types_t4_meet(card_st, OMNI_TRIT_TYPES_ROLLBACK);                                           // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_TRIT_TYPES_HALT, OMNI_TRIT_TYPES_ROLLBACK);                                                   // | || [C.1.1] EX_NM2  ||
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
OMNI_NODISCARD static inline enum omnicode_trit_types_status omni_trit_types_execute(                                // | || [C.1.1] FN_EX1  ||
    const omnicode_trit_types_cfg_t *cfg,                                                                            // | || [C.1.1] FN_EX2  ||
    omnicode_trit_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [C.1.1] FN_EX3  ||
    omnicode_trit_types_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_EX4  ||
    omnicode_trit_types_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_trit_types_execute_from(                                                                               // | || [C.1.1] EX_DL1  ||
      cfg, OMNI_TRIT_TYPES_SRC_DATA, out_cfg, out_src, out_card);                                                  // ==| || [C.1.1] EX_DL2  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 0 Flight Card commits baton 0x01 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_trit_types_is_ready(void) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_RDY  ||
  const omnicode_trit_types_cfg_t act_cfg = OMNI_TRIT_TYPES_DEFAULT_CFG;                                             // | || [C.1.1] RDY_CF  ||
  omnicode_trit_types_flight_card_t card;                                                                            // | || [C.1.1] RDY_CD  ||
  const enum omnicode_trit_types_status st = omni_trit_types_flight_card(&act_cfg, &card);                           // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_TRIT_TYPES_AWAIT)                                                                               // | || [C.1.1] RDY_OK1 ||
      && (card.tribble_states == (uint16_t)OMNI_TRIBBLE3_STATES)                                                     // | || [C.1.1] RDY_OK2 ||
      && (card.dual_rail_rungs == (uint8_t)OMNI_TRIT_DUAL_RAIL_RUNG_COUNT)                                           // | || [C.1.1] RDY_OK3 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK4 ||
      && (card.baton_mask == (uint8_t)OMNI_TRIT_TYPES_BATON_BIT);                                                  // ==| || [C.1.1] RDY_OK5 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 0 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 6 DualRail rungs & 0xFF/0x01 ok; b=0x01 )   | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, narrow or subword hold; baton 0x01 )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, corridor/wall/lane; baton 0 )   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> NULL_LOCK off, 0xF3/void or 0xFF/0x01 upstream breach )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives codec.h, arith.h, trit.h, registers & ASM TUs verifiable identity and clean C++ closure.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[codec.h, arith.h, trit.h, registers/]               | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2C Leaf 0 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_TRIT_TYPES_HEADER_ID "omnicode.track0.bedrock.trit.types.h"                                             // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2C Leaf 0 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_TRIT_TYPES_SEALED OMNI_U_CONST(1)                                                                     // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x01 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving dual-rail wire pairs and all six word carriers     : || [C.5] HUMAN     ||
// ||   :   (4b..128b) stay clean before handing Leaf 0's 0x01 baton forward to codec.h, arith.h, trit.h & registers.   : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   0xFF Floor 0 & 0x01 Floor 2A codes readiness, exporting HEADER_ID/SEALED and closing extern "C" at exit.    : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, DualRail2..64 & 0xFF/0x01 clear, baton 0x01 out.  : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, narrowed mode or subword hold rests.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, corridor/wall/lane or null sink refused.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; NULL_LOCK off, 0xF3/void or 0xFF/0x01 upstream breach locked.    : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Psalms 90:6 (open:WEB) [C63.79[-+++0]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "In the morning it sprouts and springs up. By evening, it is withered and dry."                             : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_TRIT_TYPES_H */
