// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2C Leaf 1 Trit Codecs     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, 8 packs/DualRail, seams & laws. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 2C Leaf 1 brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/trit/codec.h                       | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.trit.codec.h                                                             | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2C Leaf 1 (All 8 Byte Packs, 3^0..3^26 Ladder & Tryte5/DualRail Codecs)  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_trit_leaf_1                                                              | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Balanced Ternary Silicon Substrate                                              | || [M.4] SYSTEM    ||
// || | @role          Encode/Decode 8 Packs, 3^0..3^26, FaithNet 6T, Glyphs, DualRail2..64 & 8B/20B Cards              | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2C Leaf 1 Trit Codecs Foundation)       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) 8-mode byte pack/unpack & O(K) balanced radix codecs over 3^0..3^26 and DualRail2..64       | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_codec | asm_safe                                                    | || [EXT] FORMAT    ||
// || | @width_ladder  8 / 7+1 / 5+3 / 4+4 / 4+2+2 / 3+3+2 / 4x2 / 8x1 byte packs + DualRail2..64 multi-trit lanes      | || [EXT] LADDER    ||
// || | @envelope      Tryte5 [0..242] vs [243..255] | Tribble3 [0..26] | 3^0..3^26 | MODE=0x08..0x0F | BATON=0x02/0x03 | || [EXT] ENVELOPE  ||
// || | @tags          domain:trit subsystem:codec subsystems:4 class:c_header floor:2 leaf:1                           | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h (0xFF), codes.h (0x01), trit/types.h (0x01) | out: trit/{arith,cube,trit}.h        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Out-of-band Tryte5 bytes >= 243 & 11=NULL lanes fail closed with ERR_PARITY/ERR_NULL.         | || [M.6] INVAR 2   ||
// || |                3. Dogfoods bits.h, trit_lift.h, codes.h & types.h; zero libc, zero heap, C99..C++23 parity.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Ezra 8:34                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "By number and by weight of every one: and all the weight was written at that time."                        : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web 1 Corinthians 2:12                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "But we received, not the spirit of the world, but the Spirit which is from God, that we might know the"    : || [Z:-1] LIGHT    ||
// ||   :   "things that were freely given to us by God."                                                               : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C50.85[0--00]] (Ezra 8:34) | [C116.218[++--+]] (1 Corinthians 2:12) dual-witness anchor       : || [Z:-1] COORD    ||
// ||   : @principle     Biject binary packings, Tryte5 payloads, and dual-rail words losslessly without trap leaks     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ab75a7bbc7dbbb498eae9fc9:bb1ec35b5060ace07c89edf595cc730dc6d42ebff2eea75c      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Converts back and forth between ordinary integers/ASCII flags and every 8-bit &      : || [M.8] HUMAN     ||
// ||   :     dual-rail ternary packing layout without losing alarms or allocating memory.                              : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2C Leaf 1 owning 3^0..3^26 lookup, symmetric 8-mode      : || [M.8] ENGINE    ||
// ||   :     pack/unpack, Tribble3, Tryte5, DualRail2..64 lane/radix codecs & 8B/20B Twin-Rail Flight Cards.           : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 8 pack modes, 3^0..3^26 ladder, DualRail2..64 codecs & V2 seal locked; yielding X -> Block 2.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 8-Bit Packs & 3^K Intake        | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2C Leaf 1 Trit Codec Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2C Leaf 1 codec leaf.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A/2C Intake & C++   : Includes prelude.h (0xFF), codes.h (0x01), trit/types.h (0x01) & C++. | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 3^0..3^26, 8-pack shifts, modes, 0x02/0x03 baton & probes.     | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 8B/20B Twin-Rail Flight Card PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience codec model + verified class=c_header @intake_posture.  | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2C Leaf 1 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across arith.h/trit.h while giving clangd one clean codec doc root.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_TRIT_CODEC_H outside !__ASSEMBLER__ for GAS .S assembly parity.       | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2C Leaf 1 8-bit packs, 3^0..3^26 ladder, Tryte5 & DualRail codecs. */                 // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_TRIT_CODEC_H                                                                         // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_TRIT_CODEC_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes, Leaf 0 Types Intake & Extern-C | Z=0 FIREWALL ]-----------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h (0xFF), codes.h (0x01), trit/types.h (0x01) & opens extern "C" under !__ASSEMBLER__.| || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Floor 2C Leaf 1 -> Floor 0 + Floor 2A + Leaf 0) keeping GAS .S pure.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all 3 upstream headers before !__ASSEMBLER__ so ASM inherits OMNI_U_CONST & DualRail pins. | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/trit/types.h"                                                                                      // | || [O.2] TYPES     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 3^0..3^26, 8-Pack Geometry, Mode & Baton Axioms | Z=0 AXIOMS ]-------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 27-entry pow3 table, 8-pack shifts/masks, mode lanes, 0x02/0x03 baton & fault probes.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps balanced ternary codec geometry immutable across ASM, C99..C23 & C++11..23 with zero magic.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe codec/pack/baton axioms; O.3.2 mirrors axioms as hoverable enums & probes.      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Powers-of-3, 8-Pack Bit Geometry, Modes & Baton Pins ]---------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2C Leaf 1 Trit Codec ABI interface revision pin (Rev 5). */                               // | || [O.3.1] DOC_REV ||
#define OMNI_TRIT_CODEC_INTERFACE_REV OMNI_U_CONST(5)                                                              // ==| || [PIN] REV=5     ||
#if (OMNI_TRIT_INTERFACE_REV != OMNI_TRIT_CODEC_INTERFACE_REV)                                                       // | || [O.3.1] CLM_TRV ||
#error "O.3 OMNI_TRIT_INTERFACE_REV diverged from OMNI_TRIT_CODEC_INTERFACE_REV (5)"                                 // | || [O.3.1] ERR_TRV ||
#endif                                                                                                               // | || [O.3.1] END_CTV ||
/** @brief Exact length of the ROM 3^0..3^26 power-of-3 ladder table (27). */                                        // | || [O.3.1] DOC_PWL ||
#define OMNI_TRIT_POW3_TABLE_LEN OMNI_U_CONST(27)                                                                  // ==| || [PIN] PWL=27    ||
/** @brief Highest valid exponent index in the ROM 3^0..3^26 power table (26). */                                    // | || [O.3.1] DOC_PMX ||
#define OMNI_TRIT_POW3_MAX_EXP OMNI_U_CONST(26)                                                                      // | || [PIN] PMX=26    ||
/** @brief Balanced ternary radix base (3) used in base-3 encode/decode loops. */                                    // | || [O.3.1] DOC_RDX ||
#define OMNI_TRIT_RADIX3 OMNI_U_CONST(3)                                                                             // | || [PIN] RADIX=3   ||
/** @brief Remainder 2 (mod 3) mapping to -1 trit with +1 balanced carry. */                                         // | || [O.3.1] DOC_R2  ||
#define OMNI_TRIT_RADIX3_NEG_REM OMNI_U_CONST(2)                                                                     // | || [PIN] NEG_R=2   ||
/** @brief Lowest valid 7-bit W^X mask (0x7F) inside 7+1 parity packets. */                                          // | || [O.3.1] DOC_W7M ||
#define OMNI_PACK_7_1_DATA_MASK OMNI_U_CONST(0x7F)                                                                   // | || [PIN] MSK_7_1   ||
/** @brief Bit width (7) of low W^X payload field inside 7+1 byte layout. */                                         // | || [O.3.1] DOC_W7B ||
#define OMNI_PACK_7_1_DATA_BITS OMNI_U_CONST(7)                                                                      // | || [PIN] BIT_7_1   ||
/** @brief Bit shift (7) isolating the top parity/lock flag inside 7+1 layout. */                                    // | || [O.3.1] DOC_F7S ||
#define OMNI_PACK_7_1_FLAG_SHIFT OMNI_U_CONST(7)                                                                     // | || [PIN] SHF_7_1   ||
/** @brief Bit mask (0x80) for the top 1-bit parity/lock flag inside 7+1 layout. */                                  // | || [O.3.1] DOC_F7B ||
#define OMNI_PACK_7_1_FLAG_BIT OMNI_U_CONST(0x80)                                                                    // | || [PIN] FLG_0X80  ||
/** @brief Bit width (4) of one nibble inside 4+4 and 4+2+2 byte layouts. */                                         // | || [O.3.1] DOC_NBB ||
#define OMNI_PACK_NIBBLE_BITS OMNI_U_CONST(4)                                                                        // | || [PIN] NIB_4B    ||
/** @brief Bit shift (4) placing the upper nibble into bits [7:4]. */                                                // | || [O.3.1] DOC_NBS ||
#define OMNI_PACK_NIBBLE_SHIFT OMNI_U_CONST(4)                                                                       // | || [PIN] NIB_SH4   ||
/** @brief Bit width (3) of one directed T3 packet inside 3+3+2 byte layout. */                                      // | || [O.3.1] DOC_T3B ||
#define OMNI_PACK_T3_BITS OMNI_U_CONST(3)                                                                            // | || [PIN] T3_3B     ||
/** @brief Bit width (2) of one 2-bit dual-rail trit inside 4+2+2, 3+3+2 & 4x2. */                                   // | || [O.3.1] DOC_T2B ||
#define OMNI_PACK_TRIT2_BITS OMNI_U_CONST(2)                                                                         // | || [PIN] TR2_2B    ||
/** @brief Bit shift (2) placing middle trit t1 inside 4+2+2 byte layout. */                                         // | || [O.3.1] DOC_42S ||
#define OMNI_PACK_4_2_2_T1_SHIFT OMNI_U_CONST(2)                                                                     // | || [PIN] P422_S2   ||
/** @brief Bit shift (2) placing low T3 packet inside 3+3+2 byte layout. */                                          // | || [O.3.1] DOC_33L ||
#define OMNI_PACK_3_3_2_LO_SHIFT OMNI_U_CONST(2)                                                                     // | || [PIN] P332_S2   ||
/** @brief Bit shift (5) placing high T3 packet inside 3+3+2 byte layout. */                                         // | || [O.3.1] DOC_33H ||
#define OMNI_PACK_3_3_2_HI_SHIFT OMNI_U_CONST(5)                                                                     // | || [PIN] P332_S5   ||
/** @brief Lane count (4) inside a 4x2 quad-trit byte carrier. */                                                    // | || [O.3.1] DOC_4XL ||
#define OMNI_PACK_4X2_LANES OMNI_U_CONST(4)                                                                          // | || [PIN] P4X2_4L   ||
/** @brief Bit shift (2) for lane 1 inside a 4x2 quad-trit byte carrier. */                                          // | || [O.3.1] DOC_4X1 ||
#define OMNI_PACK_4X2_L1_SHIFT OMNI_U_CONST(2)                                                                       // | || [PIN] P4X2_S2   ||
/** @brief Bit shift (4) for lane 2 inside a 4x2 quad-trit byte carrier. */                                          // | || [O.3.1] DOC_4X2 ||
#define OMNI_PACK_4X2_L2_SHIFT OMNI_U_CONST(4)                                                                       // | || [PIN] P4X2_S4   ||
/** @brief Bit shift (6) for lane 3 inside a 4x2 quad-trit byte carrier. */                                          // | || [O.3.1] DOC_4X3 ||
#define OMNI_PACK_4X2_L3_SHIFT OMNI_U_CONST(6)                                                                       // | || [PIN] P4X2_S6   ||
/** @brief Alternating even-bit mask (0x55) isolating 4x2 low wire bits branchlessly. */                             // | || [O.3.1] DOC_4XE ||
#define OMNI_PACK_4X2_EVEN_MASK OMNI_U_CONST(0x55)                                                                   // | || [PIN] P4X2_55   ||
/** @brief Bit lane count (8) inside an 8x1 switch/limb bitmask byte carrier. */                                     // | || [O.3.1] DOC_8XL ||
#define OMNI_PACK_8X1_LANES OMNI_U_CONST(8)                                                                          // | || [PIN] P8X1_8L   ||
/** @brief 5-bit all-ones overflow trap sentinel (31 = 0x1F) for Tribble3 encode. */                                 // | || [O.3.1] DOC_T3T ||
#define OMNI_TRIBBLE3_TRAP_U5 OMNI_U_CONST(31)                                                                       // | || [PIN] TRB_31    ||
/** @brief Bit shift (27) isolating reserved top 5 pad lanes [31:27] of Word27. */                                   // | || [O.3.1] DOC_W2P ||
#define OMNI_WORD27_PAD_SHIFT OMNI_U_CONST(27)                                                                       // | || [PIN] W27_SH27  ||
/** @brief FaithNet binary byte bridge width (6 balanced trits per byte, 3^6 = 729 > 256). */                        // | || [O.3.1] DOC_FNT ||
#define OMNI_TRIT_FAITHNET_BYTE_TRITS OMNI_U_CONST(6)                                                              // ==| || [PIN] FNET_6T   ||
/** @brief FaithNet binary byte centering bias (+128: v = b - 128 in [-128..+127]). */                               // | || [O.3.1] DOC_FNB ||
#define OMNI_TRIT_FAITHNET_BYTE_BIAS OMNI_U_CONST(128)                                                               // | || [PIN] FNET_128  ||
/** @brief Maximum unsigned 8-bit byte value (255) for FaithNet 6-trit decode bounds. */                             // | || [O.3.1] DOC_B25 ||
#define OMNI_TRIT_BYTE_MAX_U8 OMNI_U_CONST(255)                                                                      // | || [PIN] BYTE_255  ||
/** @brief Exact ASCII glyph length of a 3-trit balanced Tribble3 token (3). */                                      // | || [O.3.1] DOC_G3L ||
#define OMNI_TRIT_TRIBBLE3_GLYPH_LEN OMNI_U_CONST(3)                                                                 // | || [PIN] GLY_3     ||
/** @brief Exact ASCII glyph length of a 5-trit balanced Tryte5 token (5). */                                        // | || [O.3.1] DOC_G5L ||
#define OMNI_TRIT_TRYTE5_GLYPH_LEN OMNI_U_CONST(5)                                                                   // | || [PIN] GLY_5     ||
/** @brief Canonical balanced ternary negative glyph character ('-'). */                                             // | || [O.3.1] DOC_GN  ||
#define OMNI_TRIT_GLYPH_NEG '-'                                                                                      // | || [PIN] CH_NEG    ||
/** @brief Canonical balanced ternary neutral zero glyph character ('0'). */                                         // | || [O.3.1] DOC_GZ  ||
#define OMNI_TRIT_GLYPH_ZERO '0'                                                                                     // | || [PIN] CH_ZERO   ||
/** @brief Canonical balanced ternary positive glyph character ('+'). */                                             // | || [O.3.1] DOC_GP  ||
#define OMNI_TRIT_GLYPH_POS '+'                                                                                      // | || [PIN] CH_POS    ||
/** @brief Canonical balanced ternary 11=NULL fault glyph character ('?'). */                                        // | || [O.3.1] DOC_GQ  ||
#define OMNI_TRIT_GLYPH_NULL '?'                                                                                     // | || [PIN] CH_NULL   ||
/** @brief Mode lane bit 0: all 8 byte-packing/unpacking codecs active (0x01). */                                    // | || [O.3.1] DOC_M0  ||
#define OMNI_TRIT_CODEC_MODE_PACK8 OMNI_U_CONST(0x01)                                                                // | || [PIN] MODE_PK8  ||
/** @brief Mode lane bit 1: dense Tryte5 & Tribble3 radix codecs active (0x02). */                                   // | || [O.3.1] DOC_M1  ||
#define OMNI_TRIT_CODEC_MODE_TRYTE_TRIB OMNI_U_CONST(0x02)                                                           // | || [PIN] MODE_T53  ||
/** @brief Mode lane bit 2: 6-rung DualRail2..64 & Word27 codecs active (0x04). */                                   // | || [O.3.1] DOC_M2  ||
#define OMNI_TRIT_CODEC_MODE_DUAL_RAIL OMNI_U_CONST(0x04)                                                            // | || [PIN] MODE_DRL  ||
/** @brief Mode lane bit 3: mandatory 11=NULL & 0xFF sentinel trap lock (0x08). */                                   // | || [O.3.1] DOC_M3  ||
#define OMNI_TRIT_CODEC_MODE_NULL_LOCK OMNI_U_CONST(0x08)                                                          // ==| || [PIN] NULL_LCK  ||
/** @brief Full 4-lane Leaf 1 Trit Codec mode mask (0x0F). */                                                        // | || [O.3.1] DOC_MAL ||
#define OMNI_TRIT_CODEC_MODE_ALL OMNI_U_CONST(0x0F)                                                                  // | || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_TRIT_CODEC_MODE_ALL (4). */                                      // | || [O.3.1] DOC_MCT ||
#define OMNI_TRIT_CODEC_MODE_COUNT OMNI_U_CONST(4)                                                                   // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_TRIT_CODEC_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                     // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 2A Leaf 0 sentinels/codes.h baton bit (0x01). */                                  // | || [O.3.1] DOC_UP2 ||
#define OMNI_TRIT_CODEC_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                        // | || [PIN] UP_CDS_01 ||
/** @brief Required upstream Floor 2C Leaf 0 trit/types.h baton mask (0x01). */                                      // | || [O.3.1] DOC_UPT ||
#define OMNI_TRIT_CODEC_UPSTREAM_TYPES_MASK OMNI_U_CONST(0x01)                                                       // | || [PIN] UP_TYP_01 ||
/** @brief Floor 2C Leaf 1 own DAG bit (0x02 = codec.h). */                                                          // | || [O.3.1] DOC_LBT ||
#define OMNI_TRIT_CODEC_LEAF_BIT OMNI_U_CONST(0x02)                                                                  // | || [PIN] LEAF_02   ||
/** @brief Floor 2C Leaf 1 baton bit handed forward to arith.h & trit.h (0x02). */                                   // | || [O.3.1] DOC_BTB ||
#define OMNI_TRIT_CODEC_BATON_BIT OMNI_TRIT_CODEC_LEAF_BIT                                                         // ==| || [PIN] BATON_02  ||
/** @brief Cumulative Floor 2C mask through Leaf 1 (types 0x01 | codec 0x02 = 0x03). */                              // | || [O.3.1] DOC_CMK ||
#define OMNI_TRIT_CODEC_CUMULATIVE_MASK OMNI_U_CONST(0x03)                                                         // ==| || [PIN] CUMUL_03  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x03). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_TRIT_CODEC_BATON_MASK OMNI_TRIT_CODEC_CUMULATIVE_MASK                                                   // | || [PIN] BMASK_03  ||
/** @brief Exact ABI byte size of Leaf 1 omnicode_trit_codec_cfg_t POD (8 B). */                                     // | || [O.3.1] DOC_CFB ||
#define OMNI_TRIT_CODEC_CFG_BYTES OMNI_U_CONST(8)                                                                    // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Leaf 1 omnicode_trit_codec_flight_card_t POD (20 B). */                            // | || [O.3.1] DOC_FCB ||
#define OMNI_TRIT_CODEC_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                           // | || [PIN] FC_20B    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors & Named Fault/Edge Probe Constants (!__ASSEMBLER__) ]---------------------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2C Leaf 1 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_trit_codec_axioms {                                                                                    // | || [O.3.2] EN_AX   ||
  OMNI_TRIT_CODEC_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 1 ABI version pin. */                             // | || [AX] REV=5      ||
  OMNI_TRIT_CODEC_AXIOM_POW3_LEN = 27,   /**< Exact 27-entry 3^0..3^26 power ladder. */                              // | || [AX] POW3=27    ||
  OMNI_TRIT_CODEC_AXIOM_PACKS = 8,       /**< Eight symmetric 8-bit packing layouts. */                              // | || [AX] PACKS=8    ||
  OMNI_TRIT_CODEC_AXIOM_CFG_BYTES = 8,   /**< Fixed 8-byte Leaf 1 policy POD size. */                                // | || [AX] CFG=8      ||
  OMNI_TRIT_CODEC_AXIOM_FC_BYTES = 20,   /**< Fixed 20-byte Leaf 1 Flight Card size. */                              // | || [AX] FC=20      ||
  OMNI_TRIT_CODEC_AXIOM_BATON = 0x02,    /**< Floor 2C Leaf 1 own baton bit (0x02). */                               // | || [AX] BATON=0X02 ||
  OMNI_TRIT_CODEC_AXIOM_CUMUL = 0x03     /**< Cumulative Floor 2C mask (0x03). */                                    // | || [AX] CUMUL=0X03 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Exact ceiling value 3^26 (2,541,865,828,329) at index 26 of omni_pow3(). */                               // | || [O.3.2] DOC_P26 ||
#define OMNI_TRIT_POW3_MAX_VAL 2541865828329ULL                                                                      // | || [PIN] POW3_26   ||
/** @brief Named immutable 3^0..3^26 radix weights hoisted into Static Hemisphere X. */                              // | || [O.3.2] DOC_PTB ||
#define OMNI_TRIT_POW3_0 1ULL                                                                                        // | || [PIN] P3_0      ||
#define OMNI_TRIT_POW3_1 3ULL                                                                                        // | || [PIN] P3_1      ||
#define OMNI_TRIT_POW3_2 9ULL                                                                                        // | || [PIN] P3_2      ||
#define OMNI_TRIT_POW3_3 27ULL                                                                                       // | || [PIN] P3_3      ||
#define OMNI_TRIT_POW3_4 81ULL                                                                                       // | || [PIN] P3_4      ||
#define OMNI_TRIT_POW3_5 243ULL                                                                                      // | || [PIN] P3_5      ||
#define OMNI_TRIT_POW3_6 729ULL                                                                                      // | || [PIN] P3_6      ||
#define OMNI_TRIT_POW3_7 2187ULL                                                                                     // | || [PIN] P3_7      ||
#define OMNI_TRIT_POW3_8 6561ULL                                                                                     // | || [PIN] P3_8      ||
#define OMNI_TRIT_POW3_9 19683ULL                                                                                    // | || [PIN] P3_9      ||
#define OMNI_TRIT_POW3_10 59049ULL                                                                                   // | || [PIN] P3_10     ||
#define OMNI_TRIT_POW3_11 177147ULL                                                                                  // | || [PIN] P3_11     ||
#define OMNI_TRIT_POW3_12 531441ULL                                                                                  // | || [PIN] P3_12     ||
#define OMNI_TRIT_POW3_13 1594323ULL                                                                                 // | || [PIN] P3_13     ||
#define OMNI_TRIT_POW3_14 4782969ULL                                                                                 // | || [PIN] P3_14     ||
#define OMNI_TRIT_POW3_15 14348907ULL                                                                                // | || [PIN] P3_15     ||
#define OMNI_TRIT_POW3_16 43046721ULL                                                                                // | || [PIN] P3_16     ||
#define OMNI_TRIT_POW3_17 129140163ULL                                                                               // | || [PIN] P3_17     ||
#define OMNI_TRIT_POW3_18 387420489ULL                                                                               // | || [PIN] P3_18     ||
#define OMNI_TRIT_POW3_19 1162261467ULL                                                                              // | || [PIN] P3_19     ||
#define OMNI_TRIT_POW3_20 3486784401ULL                                                                              // | || [PIN] P3_20     ||
#define OMNI_TRIT_POW3_21 10460353203ULL                                                                             // | || [PIN] P3_21     ||
#define OMNI_TRIT_POW3_22 31381059609ULL                                                                             // | || [PIN] P3_22     ||
#define OMNI_TRIT_POW3_23 94143178827ULL                                                                             // | || [PIN] P3_23     ||
#define OMNI_TRIT_POW3_24 282429536481ULL                                                                            // | || [PIN] P3_24     ||
#define OMNI_TRIT_POW3_25 847288609443ULL                                                                            // | || [PIN] P3_25     ||
#define OMNI_TRIT_POW3_26 OMNI_TRIT_POW3_MAX_VAL                                                                     // | || [PIN] P3_26     ||
/** @brief Void 8-bit poison sentinel (0xFF) tripping NULL:HALT in validation probes. */                             // | || [O.3.2] DOC_V8  ||
#define OMNI_TRIT_CODEC_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                        // | || [PIN] VOID_U8   ||
/** @brief Void 32-bit revision poison sentinel (0xFFFFFFFF) tripping NULL:HALT. */                                  // | || [O.3.2] DOC_V32 ||
#define OMNI_TRIT_CODEC_VOID_REV32 ((uint32_t)0xFFFFFFFFUL)                                                          // | || [PIN] VOID_U32  ||
/** @brief Stale Rev 4 version probe verifying -1:ROLLBACK on revision skew. */                                      // | || [O.3.2] DOC_ST4 ||
#define OMNI_TRIT_CODEC_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                       // | || [PIN] STALE_R4  ||
/** @brief Disarmed NULL_LOCK mode mask (0x07) proving fail-closed -2:HALT. */                                       // | || [O.3.2] DOC_BNL ||
#define OMNI_TRIT_CODEC_POISON_NO_NULL_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                            // | || [PIN] NO_NL_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits. */                                      // | || [O.3.2] DOC_BMH ||
#define OMNI_TRIT_CODEC_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                               // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = PACK8|TRYTE_TRIB|NULL_LOCK) -> 0:AWAIT. */                               // | || [O.3.2] DOC_NRW ||
#define OMNI_TRIT_CODEC_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                  // | || [PIN] NRW_0B    ||
/** @brief Invalid boolean flag probe (2) proving -1:ROLLBACK on non-binary flags. */                                // | || [O.3.2] DOC_BFL ||
#define OMNI_TRIT_CODEC_BAD_BOOL_FLAG ((uint8_t)OMNI_U_CONST(2))                                                     // | || [PIN] BAD_BL2   ||
/** @brief Mismatched pow3 table length pin probe (26 != 27) -> -1:ROLLBACK. */                                      // | || [O.3.2] DOC_BP3 ||
#define OMNI_TRIT_CODEC_BAD_POW3_PIN ((uint8_t)OMNI_U_CONST(26))                                                     // | || [PIN] BAD_PW26  ||
/** @brief Canary sentinel tag (0xC0DEC1DEUL) proving zero mutation on faulted sinks. */                             // | || [O.3.2] DOC_CNY ||
#define OMNI_TRIT_CODEC_CANARY_TAG ((uint32_t)0xC0DEC1DEUL)                                                          // | || [PIN] CANARY    ||
/** @brief Sample ASCII 'A' (0x41) payload used in 7+1 pack/unpack audit probes. */                                  // | || [O.3.2] DOC_P41 ||
#define OMNI_TRIT_CODEC_PROBE_ASCII_A ((uint8_t)OMNI_U_CONST(0x41))                                                  // | || [PIN] ASC_41    ||
/** @brief Expected packed 7+1 byte (0xC1) for ASCII 'A' with lock flag set. */                                      // | || [O.3.2] DOC_PC1 ||
#define OMNI_TRIT_CODEC_PROBE_PACK71_C1 ((uint8_t)OMNI_U_CONST(0xC1))                                                // | || [PIN] PK71_C1   ||
/** @brief Sample lo4 nibble (0x05) used in 4+4 pack/unpack probes. */                                               // | || [O.3.2] DOC_N5  ||
#define OMNI_TRIT_CODEC_PROBE_NIB5 ((uint8_t)OMNI_U_CONST(0x05))                                                     // | || [PIN] NIB_5     ||
/** @brief Sample hi4 nibble (0x0A) used in 4+4 pack/unpack probes. */                                               // | || [O.3.2] DOC_NA  ||
#define OMNI_TRIT_CODEC_PROBE_NIBA ((uint8_t)OMNI_U_CONST(0x0A))                                                     // | || [PIN] NIB_A     ||
/** @brief Sample tag4 nibble (0x0C) used in 4+2+2 pack/unpack probes. */                                            // | || [O.3.2] DOC_NC  ||
#define OMNI_TRIT_CODEC_PROBE_TAGC ((uint8_t)OMNI_U_CONST(0x0C))                                                     // | || [PIN] TAG_C     ||
/** @brief Sample high T3 packet (5) used in 3+3+2 pack/unpack probes. */                                            // | || [O.3.2] DOC_T5  ||
#define OMNI_TRIT_CODEC_PROBE_T3_HI5 ((uint8_t)OMNI_U_CONST(5))                                                      // | || [PIN] T3_HI5    ||
/** @brief Sample low T3 packet (3) used in 3+3+2 pack/unpack probes. */                                             // | || [O.3.2] DOC_T3  ||
#define OMNI_TRIT_CODEC_PROBE_T3_LO3 ((uint8_t)OMNI_U_CONST(3))                                                      // | || [PIN] T3_LO3    ||
/** @brief Sample 5-bit payload (19) used in 5+3 pack/unpack probes. */                                              // | || [O.3.2] DOC_L19 ||
#define OMNI_TRIT_CODEC_PROBE_LO5_19 ((uint8_t)OMNI_U_CONST(19))                                                     // | || [PIN] LO5_19    ||
/** @brief Sample balanced DualRail8 signed test value (-2025) inside -3280..+3280. */                               // | || [O.3.2] DOC_S8  ||
#define OMNI_TRIT_CODEC_PROBE_DR8_VAL (-2025)                                                                        // | || [PIN] DR8_N2025 ||
/** @brief Sample out-of-range DualRail8 overflow value (4000 > 3280) for trap tests. */                             // | || [O.3.2] DOC_OV8 ||
#define OMNI_TRIT_CODEC_PROBE_DR8_OVF 4000                                                                           // | || [PIN] DR8_OVF   ||
/** @brief Sample balanced DualRail16 signed test value (-1234567) inside +-21.5M. */                                // | || [O.3.2] DOC_S16 ||
#define OMNI_TRIT_CODEC_PROBE_DR16_VAL (-1234567L)                                                                   // | || [PIN] DR16_VAL  ||
/** @brief Sample 8x1 bit probe index (6) inside 0..7. */                                                            // | || [O.3.2] DOC_B6  ||
#define OMNI_TRIT_CODEC_PROBE_BIT6 ((uint8_t)OMNI_U_CONST(6))                                                        // | || [PIN] BIT_6     ||
/** @brief Sample DualRail64 high lane index (63) verifying 64-trit lane getter. */                                  // | || [O.3.2] DOC_L63 ||
#define OMNI_TRIT_CODEC_PROBE_LANE63 ((uint8_t)OMNI_U_CONST(63))                                                     // | || [PIN] LANE_63   ||
/** @brief Sample DualRail16 high lane index (15) verifying 16-trit lane getter. */                                  // | || [O.3.2] DOC_L15 ||
#define OMNI_TRIT_CODEC_PROBE_LANE15 ((uint8_t)OMNI_U_CONST(15))                                                     // | || [PIN] LANE_15   ||
/** @brief Dirty Word27 pad mask (1U << 27) verifying pad-lane rejection on decode. */                               // | || [O.3.2] DOC_WPD ||
#define OMNI_TRIT_CODEC_PROBE_W27_DIRTY ((uint32_t)1U << OMNI_WORD27_PAD_SHIFT)                                      // | || [PIN] W27_DRT   ||
/** @brief Sample FaithNet binary byte (0xA5) for 1B <-> 6-trit bridge verification. */                              // | || [O.3.2] DOC_FNB ||
#define OMNI_TRIT_CODEC_PROBE_FNET_BYTE ((uint8_t)OMNI_U_CONST(0xA5))                                                // | || [PIN] FNET_A5   ||
/** @brief Non-canonical balanced trit poison (+2 outside {-1,0,+1}) tripping ERR_NULL. */                           // | || [O.3.2] DOC_FNP ||
#define OMNI_TRIT_CODEC_PROBE_FNET_BAD_TRIT ((int8_t)2)                                                              // | || [PIN] FNET_BAD2 ||
/** @brief Sample invalid ASCII glyph ('X') verifying glyph decoder ERR_PARITY rejection. */                         // | || [O.3.2] DOC_GBD ||
#define OMNI_TRIT_CODEC_PROBE_BAD_GLYPH 'X'                                                                          // | || [PIN] GLY_BADX  ||
/** @brief Sample Tryte5 signed witness (-68 = offset 53 -> "-0+++") for glyph codec tests. */                       // | || [O.3.2] DOC_N68 ||
#define OMNI_TRIT_CODEC_PROBE_T5_NEG68 ((int16_t)(-68))                                                              // | || [PIN] T5_NEG68  ||
/** @brief Sample DualRail32 signed witness (-123,456,789,012,345) inside +-9.26e14. */                              // | || [O.3.2] DOC_D32 ||
#define OMNI_TRIT_CODEC_PROBE_DR32_VAL (-123456789012345LL)                                                          // | || [PIN] DR32_VAL  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Trit Codec Policy Clamps & 8B/20B Twin-Rail PODs | Z=0 FALLBACK ]-------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 1 valves & defines 8B/20B Twin-Rail Trit Codec PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Tryte5/Word27 strictness tunable inside O.3 walls while locking 100% C/Rust codec ABI parity. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps mode/tryte5/word27; O.4.3 emits Twin-Rail enums & 8B/20B PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 1 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_TRIT_CODEC_HAS_GEN_CONFIG 1                                                                             // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TRIT_CODEC_HAS_GEN_CONFIG                                                                               // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_TRIT_CODEC_HAS_GEN_CONFIG 0                                                                             // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2C Leaf 1 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_TRIT_CODEC_HAS_GEN_CONFIG                                                   // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_TRIT_CODEC_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                        // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_TRIT_CODEC_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_TRIT_CODEC_DEF_MODE_MASK) || defined(OMNI_TRIT_CODEC_STRICT_TRYTE5_SENTINEL)                      // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or STRICT_TRYTE5_SENTINEL set. */                        // | || [O.4.1] DOC_IN2 ||
#define OMNI_TRIT_CODEC_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_TRIT_CODEC_STRICT_WORD27_PAD)                                                                     // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D STRICT_WORD27_PAD override was applied. */                             // | || [O.4.1] DOC_IN3 ||
#define OMNI_TRIT_CODEC_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 trit codec fallback defaults apply. */                 // | || [O.4.1] DOC_IN0 ||
#define OMNI_TRIT_CODEC_CFG_INJECTED 0                                                                               // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Trit Codec Policy Valves & Immutable O.3 Axiom Clamps ]-------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_TRIT_CODEC_DEF_MODE_MASK                                                                                // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 1 mode mask (default 0x0F; bit 3 NULL_LOCK mandatory). */                        // | || [O.4.2] DOC_MOD ||
#define OMNI_TRIT_CODEC_DEF_MODE_MASK OMNI_TRIT_CODEC_MODE_ALL                                                       // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_TRIT_CODEC_DEF_MODE_MASK */                                                                           // | || [O.4.2] END_MOD ||
#ifndef OMNI_TRIT_CODEC_STRICT_TRYTE5_SENTINEL                                                                       // | || [O.4.2] IF_T5S  ||
/** @brief Strict Tryte5 0..242 vs 243..255 sentinel separation valve (default 1, [0..1]). */                        // | || [O.4.2] DOC_T5S ||
#define OMNI_TRIT_CODEC_STRICT_TRYTE5_SENTINEL OMNI_U_CONST(1)                                                       // | || [DFLT] T5S=1    ||
#endif /* OMNI_TRIT_CODEC_STRICT_TRYTE5_SENTINEL */                                                                  // | || [O.4.2] END_T5S ||
#ifndef OMNI_TRIT_CODEC_STRICT_WORD27_PAD                                                                            // | || [O.4.2] IF_W27  ||
/** @brief Strict Word27 upper 5-lane pad zero-check valve (default 1, clamped [0..1]). */                           // | || [O.4.2] DOC_W27 ||
#define OMNI_TRIT_CODEC_STRICT_WORD27_PAD OMNI_U_CONST(1)                                                            // | || [DFLT] W27=1    ||
#endif /* OMNI_TRIT_CODEC_STRICT_WORD27_PAD */                                                                       // | || [O.4.2] END_W27 ||
#if (((OMNI_TRIT_CODEC_DEF_MODE_MASK) & OMNI_TRIT_CODEC_MODE_NULL_LOCK) == OMNI_U_CONST(0))                          // | || [O.4.2] CLM_NL  ||
#error "O.4 OMNI_TRIT_CODEC_DEF_MODE_MASK must keep bit 3 (0x08 NULL_LOCK) armed"                                    // | || [O.4.2] ERR_NL  ||
#endif                                                                                                               // | || [O.4.2] END_CNL ||
#if ((OMNI_TRIT_CODEC_DEF_MODE_MASK) > OMNI_TRIT_CODEC_MODE_ALL)                                                     // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_TRIT_CODEC_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                         // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_TRIT_CODEC_STRICT_TRYTE5_SENTINEL) > OMNI_U_CONST(1))                                                     // | || [O.4.2] CLM_T5S ||
#error "O.4 OMNI_TRIT_CODEC_STRICT_TRYTE5_SENTINEL must lie in [0..1]"                                               // | || [O.4.2] ERR_T5S ||
#endif                                                                                                               // | || [O.4.2] END_CT5 ||
#if ((OMNI_TRIT_CODEC_STRICT_WORD27_PAD) > OMNI_U_CONST(1))                                                          // | || [O.4.2] CLM_W27 ||
#error "O.4 OMNI_TRIT_CODEC_STRICT_WORD27_PAD must lie in [0..1]"                                                    // | || [O.4.2] ERR_W27 ||
#endif                                                                                                               // | || [O.4.2] END_CW2 ||
// || | ---[ O.4.3: Twin-Rail Codec Enums & 8B/20B Flight Card POD Ontology (!__ASSEMBLER__) ]------------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_trit_codec_source OMNI_ENUM_U32 {                                                              // | || [O.4.3] SRC_ENM ||
  OMNI_TRIT_CODEC_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                               // | || [O.4.3] SRC_FLB ||
  OMNI_TRIT_CODEC_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                           // | || [O.4.3] SRC_CFG ||
  OMNI_TRIT_CODEC_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                // | || [O.4.3] SRC_DAT ||
  OMNI_TRIT_CODEC_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                               // | || [O.4.3] SRC_CFD ||
} omnicode_trit_codec_source_t;                                                                                      // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 1 Trit Codec resolution & gates (+1/0/-1/-2). */                   // | || [O.4.3] DOC_T4S ||
typedef enum omnicode_trit_codec_status {                                                                            // | || [O.4.3] ST_ENUM ||
  OMNI_TRIT_CODEC_PROCEED = 1,   /**< Nominal +1:PROCEED: 0x0F mode, strict Tryte5/Word27 & 27. */                   // | || [+1] PROCEED    ||
  OMNI_TRIT_CODEC_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, narrowed mode or relaxed pad. */                   // | || [0] AWAIT       ||
  OMNI_TRIT_CODEC_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, corridor, pow3 or null. */                      // | || [-1] ROLLBACK   ||
  OMNI_TRIT_CODEC_HALT = -2      /**< Fail-closed NULL:HALT (-2): NULL_LOCK off, void or 0xF3. */                    // | || [NULL] HALT     ||
} omnicode_trit_codec_status_t;                                                                                      // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_trit_codec_cpi_signal {                                                                        // | || [O.4.3] CPI_ENM ||
  OMNI_TRIT_CODEC_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Leaf 0 (0x01) ground & 27-pow ABI. */                  // | || [+1] CPI_CLEAR  ||
  OMNI_TRIT_CODEC_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or narrow. */                    // | || [0] CPI_CATCH   ||
  OMNI_TRIT_CODEC_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on corridor/pow drift. */                   // | || [-1] CPI_THROW  ||
  OMNI_TRIT_CODEC_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory breaker on void or lock off. */                     // | || [NULL] CPI_TRIP ||
} omnicode_trit_codec_cpi_signal_t;                                                                                  // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Leaf 1 Trit Codec policy card (4B align, 0 pad, #[repr(C)] ABI). */                     // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_trit_codec_cfg {                                                                             // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;           /**< Interface rev matching CODEC_INTERFACE_REV (0..3). */                         // | || [POD] VERSION   ||
  uint8_t mode_mask;              /**< Active Leaf 1 mode mask in [0x08..0x0F] (byte 4). */                          // | || [POD] MODE_MSK  ||
  uint8_t strict_tryte5_sentinel; /**< Strict Tryte5 243+13 separation valve [0..1] (byte 5). */                     // | || [POD] TRYTE5_S  ||
  uint8_t strict_word27_pad;      /**< Strict Word27 top 5 pad lanes zero check [0..1] (byte 6). */                  // | || [POD] W27_PAD   ||
  uint8_t pow3_table_pin;         /**< Exact ROM 3^0..3^26 length pin == 27 (byte 7). */                             // | || [POD] POW3_PIN  ||
} omnicode_trit_codec_cfg_t;                                                                                       // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 1 codec pins, T4 & 0x03 baton. */                            // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_trit_codec_flight_card {                                                                     // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;  /**< Interface rev matching OMNI_TRIT_CODEC_INTERFACE_REV (0..3). */                      // | || [FC] INTF_REV   ||
  uint16_t pow3_entries;   /**< Canonical ROM 3^0..3^26 entry count == 27 (bytes 4..5). */                           // | || [FC] POW3_27    ||
  uint8_t pack_modes;      /**< Canonical 8-bit packing mode count == 8 (byte 6). */                                 // | || [FC] PACKS_8    ||
  uint8_t mode_mask;       /**< Resolved Leaf 1 mode mask in [0x08..0x0F] (byte 7). */                               // | || [FC] MODE_MSK   ||
  uint8_t strict_flags;    /**< Packed strict flags: bit 0=tryte5, bit 1=word27_pad (byte 8). */                     // | || [FC] STRT_FLG   ||
  uint8_t upstream_mask;   /**< Active upstream Floor 2C Leaf 0 baton 0x01 (byte 9). */                              // | || [FC] UP_MASK    ||
  uint8_t source;          /**< Provenance omnicode_trit_codec_source_t (0..3, byte 10). */                          // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                         // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;      /**< Block 4 A.1 static/geometry caliber verdict (byte 12). */                            // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;    /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                       // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;       /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                      // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 8-pack/DualRail/pow3 edge emergence (byte 15). */                        // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;        /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                       // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                          // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                     // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Cumulative Floor 2C baton (0x03 on commit_ok=1, else 0, byte 19). */                 // | || [FC] BATON_MSK  ||
} omnicode_trit_codec_flight_card_t;                                                                               // ==| || [FC] END_FC     ||
/** @brief Internal short alias for Rev 5 axiom inside single-line default POD initializer. */                       // | || [O.4.3] DOC_SR1 ||
#define OMNI_TC_R OMNI_TRIT_CODEC_AXIOM_REV                                                                          // | || [O.4.3] SH_REV  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_CODEC_DEF_MODE_MASK. */                                    // | || [O.4.3] DOC_SR2 ||
#define OMNI_TC_M ((uint8_t)OMNI_TRIT_CODEC_DEF_MODE_MASK)                                                           // | || [O.4.3] SH_MOD  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_CODEC_STRICT_TRYTE5_SENTINEL. */                           // | || [O.4.3] DOC_SR3 ||
#define OMNI_TC_T ((uint8_t)OMNI_TRIT_CODEC_STRICT_TRYTE5_SENTINEL)                                                  // | || [O.4.3] SH_TRY  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_CODEC_STRICT_WORD27_PAD. */                                // | || [O.4.3] DOC_SR4 ||
#define OMNI_TC_W ((uint8_t)OMNI_TRIT_CODEC_STRICT_WORD27_PAD)                                                       // | || [O.4.3] SH_W27  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_TRIT_POW3_TABLE_LEN (27). */                                    // | || [O.4.3] DOC_SR5 ||
#define OMNI_TC_P ((uint8_t)OMNI_TRIT_POW3_TABLE_LEN)                                                                // | || [O.4.3] SH_P3   ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 trit codec policy valves. */                     // | || [O.4.3] DOC_INI ||
#define OMNI_TRIT_CODEC_DEFAULT_CFG {OMNI_TC_R, OMNI_TC_M, OMNI_TC_T, OMNI_TC_W, OMNI_TC_P}                          // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline u8 aliases for un-overridden survival fallback policy card. */                          // | || [O.4.3] DOC_FB  ||
#define OMNI_TC_FM ((uint8_t)OMNI_TRIT_CODEC_MODE_ALL)                                                               // | || [O.4.3] FB_MOD  ||
#define OMNI_TC_FT ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_TRY  ||
#define OMNI_TC_FW ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_W27  ||
/** @brief Pure baseline survival fallback POD initializer pinned directly to O.3 ideal rails. */                    // | || [O.4.3] DOC_FBC ||
#define OMNI_TRIT_CODEC_FALLBACK_CFG {OMNI_TC_R, OMNI_TC_FM, OMNI_TC_FT, OMNI_TC_FW, OMNI_TC_P}                      // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Confirms every number pack/unpack helper fails safely on trap bytes or bad lanes       : || [O.5] HUMAN     ||
// ||   :   spanning 8-bit bytes up through 128-bit dual-rail vectors without allocating a single byte of heap memory.  : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 2C Leaf 1 over prelude (0xFF),  : || [O.5] ENGINE    ||
// ||   :   codes (0x01) & types (0x01): zero-magic pack shifts, 3^0..3^26 pins, clamped valves & 8B/20B Flight Cards.  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : 3^0..3^26 pins, 8-pack geometry, DualRail bounds & 3 policy valves verified; yielding across OPENING --> BODY.: || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pow3, 8 Packs, DualRail2..64 & Policy     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 3^0..3^26 | [B.2] 8 Packs | [B.3] Tryte5/Trib3 | [B.4] DualRail+Cfg | [B.5] WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Operational Leaf 1 Cogs (B.0 -> B.1..B.5 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   Powers of 3 Ladder   : omni_pow3(k) ROM table returning 3^k across 0..26 cleanly.            | || [B.0] COG_1     ||
// || | - [B.2] [Square]   8-Bit Packing Map    : Symmetric pack/unpack for 8, 7+1, 5+3, 4+4, 4+2+2, 3+3+2, 4x2 & 8x1.  | || [B.0] COG_2     ||
// || | - [B.3] <Triangle> Tryte5 & Tribble3    : Bijective [-121..+121] <-> [0..242] & [-13..+13] <-> [0..26].         | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   DualRail2..64 & Cfg  : 6-rung lane readers, balanced codecs, T4 meet & 8B policy resolver.   | || [B.0] COG_4     ||
// || | - [B.5] {Circle}   Dual WHY & Contract  : Z=-1 stewardship summary & 6-key @body_contract (subsystems=4).       | || [B.0] COG_5     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Pure Powers-of-Three Ladder (3^0 .. 3^26) | Z=0 COGS ]----------------------------------------+ || [B.1] POW3      ||
// || | DOC: WHAT - Exposes exact 27-entry ROM power-of-3 lookup table (3^0 = 1 .. 3^26 = 2,541,865,828,329).           | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps balanced radix spans O(1), deterministic, and free of runtime multiplication loops or libc.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 guards exp_val >= 27 fail-closed (0ULL, *ok_out=false) before indexing static ROM array.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: O(1) ROM 3^0..3^26 Lookup Ladder ]----------------------------------------------------------------- | || [B.1.1] TABLE   ||
/** @brief Lookup 3^exp for 0..=26, else 0ULL with *ok_out=false. */                                                 // | || [B.1.1] DOC_P3  ||
OMNI_NODISCARD static inline uint64_t omni_pow3(uint8_t exp_val, bool *ok_out) OMNI_NOEXCEPT {                       // | || [B.1.1] FN_P3   ||
  static const uint64_t pows[OMNI_TRIT_POW3_TABLE_LEN] = {                                                           // | || [B.1.1] P3_TBL  ||
    OMNI_TRIT_POW3_0, OMNI_TRIT_POW3_1, OMNI_TRIT_POW3_2, OMNI_TRIT_POW3_3,                                          // | || [B.1.1] P3_0_3  ||
    OMNI_TRIT_POW3_4, OMNI_TRIT_POW3_5, OMNI_TRIT_POW3_6, OMNI_TRIT_POW3_7,                                          // | || [B.1.1] P3_4_7  ||
    OMNI_TRIT_POW3_8, OMNI_TRIT_POW3_9, OMNI_TRIT_POW3_10, OMNI_TRIT_POW3_11,                                        // | || [B.1.1] P3_8_11 ||
    OMNI_TRIT_POW3_12, OMNI_TRIT_POW3_13, OMNI_TRIT_POW3_14, OMNI_TRIT_POW3_15,                                      // | || [B.1.1] P3_1215 ||
    OMNI_TRIT_POW3_16, OMNI_TRIT_POW3_17, OMNI_TRIT_POW3_18, OMNI_TRIT_POW3_19,                                      // | || [B.1.1] P3_1619 ||
    OMNI_TRIT_POW3_20, OMNI_TRIT_POW3_21, OMNI_TRIT_POW3_22, OMNI_TRIT_POW3_23,                                      // | || [B.1.1] P3_2023 ||
    OMNI_TRIT_POW3_24, OMNI_TRIT_POW3_25, OMNI_TRIT_POW3_26                                                          // | || [B.1.1] P3_2426 ||
  };                                                                                                                 // | || [B.1.1] P3_END  ||
  if (exp_val >= (uint8_t)OMNI_TRIT_POW3_TABLE_LEN) {                                                                // | || [B.1.1] P3_CHK  ||
    if (ok_out != OMNI_NULL) { *ok_out = false; }                                                                    // | || [B.1.1] P3_BAD  ||
    return 0ULL;                                                                                                     // | || [B.1.1] P3_Z    ||
  }                                                                                                                  // | || [B.1.1] P3_ECHK ||
  if (ok_out != OMNI_NULL) { *ok_out = true; }                                                                       // | || [B.1.1] P3_OK   ||
  return pows[omni_index_nospec((size_t)exp_val, (size_t)OMNI_TRIT_POW3_TABLE_LEN)];                               // ==| || [B.1.1] P3_RET  ||
}                                                                                                                    // | || [B.1.1] END_P3  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: [Square] Canonical 8-Bit Silicon Packing Map Codecs (8 / 7+1 .. 4x2 / 8x1) | Z=0 COGS ]----------------+ || [B.2] PACKS     ||
// || | DOC: WHAT - Provides complete symmetric pack & unpack helpers across all 8 Track 0 byte-packing layouts.        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates raw bit-mask duplication by dogfooding prelude/bits.h, prelude/trit_lift.h & codes.h.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 covers 8/7+1/5+3/4+4/4+2+2/3+3+2; B.2.2 covers 4x2 quad-trit & 8x1 switch bitplane helpers.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Modes 8, 7+1, 5+3, 4+4, 4+2+2 & 3+3+2 Symmetric Byte Pack/Unpack Helpers ]------------------------- | || [B.2.1] PK_LO   ||
/** @brief Mode 8 predicate: true iff byte_val lies in Tryte5 data plane [0..242]. */                                // | || [B.2.1] DOC_P8  ||
OMNI_NODISCARD static inline bool omni_pack_8_is_data(uint8_t byte_val) OMNI_NOEXCEPT {                              // | || [B.2.1] FN_P8   ||
  return omni_is_tryte5_data(byte_val);                                                                            // ==| || [B.2.1] P8_RET  ||
}                                                                                                                    // | || [B.2.1] END_P8  ||
/** @brief Pack 7+1 byte from 7-bit payload (0..127) and 1-bit parity/lock flag. */                                  // | || [B.2.1] DOC_P71 ||
OMNI_NODISCARD static inline uint8_t omni_pack_7_1(uint8_t data7, bool hi_flag) OMNI_NOEXCEPT {                      // | || [B.2.1] FN_P71  ||
  const uint8_t lo = (uint8_t)((unsigned int)data7 & (unsigned int)OMNI_PACK_7_1_DATA_MASK);                         // | || [B.2.1] P71_LO  ||
  const uint8_t fl = hi_flag ? (uint8_t)OMNI_PACK_7_1_FLAG_BIT : (uint8_t)0U;                                        // | || [B.2.1] P71_FL  ||
  return (uint8_t)(lo | fl);                                                                                       // ==| || [B.2.1] P71_RET ||
}                                                                                                                    // | || [B.2.1] END_P71 ||
/** @brief Unpack 7+1 byte cleanly into 7-bit data and 1-bit top flag via bits.h. */                                 // | || [B.2.1] DOC_U71 ||
static inline void omni_unpack_7_1(                                                                                  // | || [B.2.1] FN_U71A ||
    uint8_t byte_val, uint8_t *out_d7, bool *out_flag                                                                // | || [B.2.1] FN_U71B ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_U71C ||
  if (out_d7 != OMNI_NULL) {                                                                                         // | || [B.2.1] U71_DIF ||
    *out_d7 = OMNI_BITS_EXTRACT_U8(byte_val, 0U, OMNI_PACK_7_1_DATA_BITS);                                           // | || [B.2.1] U71_D7  ||
  }                                                                                                                  // | || [B.2.1] U71_DEN ||
  if (out_flag != OMNI_NULL) {                                                                                       // | || [B.2.1] U71_FIF ||
    *out_flag = OMNI_BITS_EXTRACT_U8(                                                                                // | || [B.2.1] U71_FL1 ||
                    byte_val, OMNI_PACK_7_1_FLAG_SHIFT, OMNI_TRIT_TYPES_BIT_MASK1)                                   // | || [B.2.1] U71_FL2 ||
        != 0U;                                                                                                       // | || [B.2.1] U71_FL3 ||
  }                                                                                                                  // | || [B.2.1] U71_FEN ||
}                                                                                                                    // | || [B.2.1] END_U71 ||
/** @brief Pack 5+3 byte reusing Floor 0 OMNI_PACK_5_3(lo5, hi3) from trit_lift.h. */                                // | || [B.2.1] DOC_P53 ||
OMNI_NODISCARD static inline uint8_t omni_pack_5_3(uint8_t lo5, uint8_t hi3) OMNI_NOEXCEPT {                         // | || [B.2.1] FN_P53  ||
  return (uint8_t)OMNI_PACK_5_3(lo5, hi3);                                                                         // ==| || [B.2.1] P53_RET ||
}                                                                                                                    // | || [B.2.1] END_P53 ||
/** @brief Unpack 5+3 byte cleanly via OMNI_UNPACK_5_3_LO5 and OMNI_UNPACK_5_3_HI3. */                               // | || [B.2.1] DOC_U53 ||
static inline void omni_unpack_5_3(uint8_t byte_val, uint8_t *lo5, uint8_t *hi3) OMNI_NOEXCEPT {                     // | || [B.2.1] FN_U53  ||
  if (lo5 != OMNI_NULL) { *lo5 = (uint8_t)OMNI_UNPACK_5_3_LO5(byte_val); }                                           // | || [B.2.1] U53_LO  ||
  if (hi3 != OMNI_NULL) { *hi3 = (uint8_t)OMNI_UNPACK_5_3_HI3(byte_val); }                                           // | || [B.2.1] U53_HI  ||
}                                                                                                                    // | || [B.2.1] END_U53 ||
/** @brief Pack 4+4 dual-nibble byte from low nibble (0..15) and high nibble (0..15). */                             // | || [B.2.1] DOC_P44 ||
OMNI_NODISCARD static inline uint8_t omni_pack_4_4(uint8_t lo4, uint8_t hi4) OMNI_NOEXCEPT {                         // | || [B.2.1] FN_P44  ||
  const uint8_t b = OMNI_BITS_INSERT_U8(0U, lo4, 0U, OMNI_PACK_NIBBLE_BITS);                                         // | || [B.2.1] P44_LO  ||
  return OMNI_BITS_INSERT_U8(b, hi4, OMNI_PACK_NIBBLE_SHIFT, OMNI_PACK_NIBBLE_BITS);                               // ==| || [B.2.1] P44_RET ||
}                                                                                                                    // | || [B.2.1] END_P44 ||
/** @brief Unpack 4+4 dual-nibble byte cleanly into low nibble and high nibble. */                                   // | || [B.2.1] DOC_U44 ||
static inline void omni_unpack_4_4(                                                                                  // | || [B.2.1] FN_U44A ||
    uint8_t byte_val, uint8_t *out_lo4, uint8_t *out_hi4                                                             // | || [B.2.1] FN_U44B ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_U44C ||
  if (out_lo4 != OMNI_NULL) {                                                                                        // | || [B.2.1] U44_LIF ||
    *out_lo4 = OMNI_BITS_EXTRACT_U8(byte_val, 0U, OMNI_PACK_NIBBLE_BITS);                                            // | || [B.2.1] U44_LO  ||
  }                                                                                                                  // | || [B.2.1] U44_LEN ||
  if (out_hi4 != OMNI_NULL) {                                                                                        // | || [B.2.1] U44_HIF ||
    *out_hi4 = OMNI_BITS_EXTRACT_U8(byte_val, OMNI_PACK_NIBBLE_SHIFT, OMNI_PACK_NIBBLE_BITS);                        // | || [B.2.1] U44_HI  ||
  }                                                                                                                  // | || [B.2.1] U44_HEN ||
}                                                                                                                    // | || [B.2.1] END_U44 ||
/** @brief Pack 4+2+2 byte (tag4 high nibble + two 2-bit dual-rail trits t1, t0). */                                 // | || [B.2.1] DOC_422 ||
OMNI_NODISCARD static inline uint8_t omni_pack_4_2_2(                                                                // | || [B.2.1] FN_422A ||
    uint8_t tag4, uint8_t t1, uint8_t t0                                                                             // | || [B.2.1] FN_422B ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_422C ||
  uint8_t b = OMNI_BITS_INSERT_U8(0U, t0, 0U, OMNI_PACK_TRIT2_BITS);                                                 // | || [B.2.1] P422_0  ||
  b = OMNI_BITS_INSERT_U8(b, t1, OMNI_PACK_4_2_2_T1_SHIFT, OMNI_PACK_TRIT2_BITS);                                    // | || [B.2.1] P422_1  ||
  return OMNI_BITS_INSERT_U8(b, tag4, OMNI_PACK_NIBBLE_SHIFT, OMNI_PACK_NIBBLE_BITS);                              // ==| || [B.2.1] P422_R  ||
}                                                                                                                    // | || [B.2.1] END_422 ||
/** @brief Unpack 4+2+2 byte cleanly into tag4 high nibble and two 2-bit trits. */                                   // | || [B.2.1] DOC_U42 ||
static inline void omni_unpack_4_2_2(                                                                                // | || [B.2.1] FN_U42A ||
    uint8_t byte_val, uint8_t *out_tag4, uint8_t *out_t1, uint8_t *out_t0                                            // | || [B.2.1] FN_U42B ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_U42C ||
  if (out_tag4 != OMNI_NULL) {                                                                                       // | || [B.2.1] U42_TIF ||
    *out_tag4 = OMNI_BITS_EXTRACT_U8(byte_val, OMNI_PACK_NIBBLE_SHIFT, OMNI_PACK_NIBBLE_BITS);                       // | || [B.2.1] U42_TAG ||
  }                                                                                                                  // | || [B.2.1] U42_TEN ||
  if (out_t1 != OMNI_NULL) {                                                                                         // | || [B.2.1] U42_1IF ||
    *out_t1 = OMNI_BITS_EXTRACT_U8(byte_val, OMNI_PACK_4_2_2_T1_SHIFT, OMNI_PACK_TRIT2_BITS);                        // | || [B.2.1] U42_T1  ||
  }                                                                                                                  // | || [B.2.1] U42_1EN ||
  if (out_t0 != OMNI_NULL) {                                                                                         // | || [B.2.1] U42_0IF ||
    *out_t0 = OMNI_BITS_EXTRACT_U8(byte_val, 0U, OMNI_PACK_TRIT2_BITS);                                              // | || [B.2.1] U42_T0  ||
  }                                                                                                                  // | || [B.2.1] U42_0EN ||
}                                                                                                                    // | || [B.2.1] END_U42 ||
/** @brief Pack 3+3+2 byte (two directed T3 packets + 2-bit dual-rail trit tr0). */                                  // | || [B.2.1] DOC_332 ||
OMNI_NODISCARD static inline uint8_t omni_pack_3_3_2(                                                                // | || [B.2.1] FN_332A ||
    uint8_t t3_hi, uint8_t t3_lo, uint8_t tr0                                                                        // | || [B.2.1] FN_332B ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_332C ||
  uint8_t b = OMNI_BITS_INSERT_U8(0U, tr0, 0U, OMNI_PACK_TRIT2_BITS);                                                // | || [B.2.1] P332_0  ||
  b = OMNI_BITS_INSERT_U8(b, t3_lo, OMNI_PACK_3_3_2_LO_SHIFT, OMNI_PACK_T3_BITS);                                    // | || [B.2.1] P332_1  ||
  return OMNI_BITS_INSERT_U8(b, t3_hi, OMNI_PACK_3_3_2_HI_SHIFT, OMNI_PACK_T3_BITS);                               // ==| || [B.2.1] P332_R  ||
}                                                                                                                    // | || [B.2.1] END_332 ||
/** @brief Unpack 3+3+2 byte cleanly into high T3, low T3 and bottom 2-bit trit. */                                  // | || [B.2.1] DOC_U33 ||
static inline void omni_unpack_3_3_2(                                                                                // | || [B.2.1] FN_U33A ||
    uint8_t byte_val, uint8_t *out_t3_hi, uint8_t *out_t3_lo, uint8_t *out_tr0                                       // | || [B.2.1] FN_U33B ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_U33C ||
  if (out_t3_hi != OMNI_NULL) {                                                                                      // | || [B.2.1] U33_HIF ||
    *out_t3_hi = OMNI_BITS_EXTRACT_U8(byte_val, OMNI_PACK_3_3_2_HI_SHIFT, OMNI_PACK_T3_BITS);                        // | || [B.2.1] U33_HI  ||
  }                                                                                                                  // | || [B.2.1] U33_HEN ||
  if (out_t3_lo != OMNI_NULL) {                                                                                      // | || [B.2.1] U33_LIF ||
    *out_t3_lo = OMNI_BITS_EXTRACT_U8(byte_val, OMNI_PACK_3_3_2_LO_SHIFT, OMNI_PACK_T3_BITS);                        // | || [B.2.1] U33_LO  ||
  }                                                                                                                  // | || [B.2.1] U33_LEN ||
  if (out_tr0 != OMNI_NULL) {                                                                                        // | || [B.2.1] U33_0IF ||
    *out_tr0 = OMNI_BITS_EXTRACT_U8(byte_val, 0U, OMNI_PACK_TRIT2_BITS);                                             // | || [B.2.1] U33_T0  ||
  }                                                                                                                  // | || [B.2.1] U33_0EN ||
}                                                                                                                    // | || [B.2.1] END_U33 ||
// || | ---[ B.2.2: Modes 4x2 (Quad 2-Bit Dual-Rail Trits) & 8x1 (8-Switch Bitplane) Helpers ]------------------------- | || [B.2.2] PK_HI   ||
/** @brief Pack 4x2 byte from four 2-bit dual-rail trits (t0..t3 at shifts 0,2,4,6). */                              // | || [B.2.2] DOC_4X2 ||
OMNI_NODISCARD static inline uint8_t omni_pack_4x2(                                                                  // | || [B.2.2] FN_4X2A ||
    uint8_t t0, uint8_t t1, uint8_t t2, uint8_t t3                                                                   // | || [B.2.2] FN_4X2B ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_4X2C ||
  uint8_t b = OMNI_BITS_INSERT_U8(0U, t0, 0U, OMNI_PACK_TRIT2_BITS);                                                 // | || [B.2.2] P4X2_0  ||
  b = OMNI_BITS_INSERT_U8(b, t1, OMNI_PACK_4X2_L1_SHIFT, OMNI_PACK_TRIT2_BITS);                                      // | || [B.2.2] P4X2_1  ||
  b = OMNI_BITS_INSERT_U8(b, t2, OMNI_PACK_4X2_L2_SHIFT, OMNI_PACK_TRIT2_BITS);                                      // | || [B.2.2] P4X2_2  ||
  return OMNI_BITS_INSERT_U8(b, t3, OMNI_PACK_4X2_L3_SHIFT, OMNI_PACK_TRIT2_BITS);                                 // ==| || [B.2.2] P4X2_R  ||
}                                                                                                                    // | || [B.2.2] END_4X2 ||
/** @brief Read lane 0..3 from 4x2 byte; invalid lane returns OMNI_T4_NULL. */                                       // | || [B.2.2] DOC_U4X ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.2.2] RET_U4X ||
omni_unpack_4x2_lane(uint8_t b, uint8_t lane) OMNI_NOEXCEPT {                                                        // | || [B.2.2] FN_U4X  ||
  const unsigned int sh = (unsigned int)lane * (unsigned int)OMNI_PACK_TRIT2_BITS;                                   // | || [B.2.2] U4X_SH  ||
  if (lane >= (uint8_t)OMNI_PACK_4X2_LANES) {                                                                        // | || [B.2.2] U4X_CHK ||
    return OMNI_T4_NULL;                                                                                             // | || [B.2.2] U4X_BAD ||
  }                                                                                                                  // | || [B.2.2] U4X_ECH ||
  return (enum omnicode_t4_trit)OMNI_BITS_EXTRACT_U8(b, sh, OMNI_PACK_TRIT2_BITS);                                 // ==| || [B.2.2] U4X_RET ||
}                                                                                                                    // | || [B.2.2] END_U4X ||
/** @brief Return true iff all 4 lanes in 4x2 byte are non-NULL (!= 11). */                                          // | || [B.2.2] DOC_C4X ||
OMNI_NODISCARD static inline bool omni_pack_4x2_is_clean(uint8_t b) OMNI_NOEXCEPT {                                  // | || [B.2.2] FN_C4X  ||
  const unsigned int ev = (unsigned int)OMNI_PACK_4X2_EVEN_MASK;                                                     // | || [B.2.2] C4X_EV  ||
  const unsigned int sh = (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT;                                                  // | || [B.2.2] C4X_SH  ||
  const unsigned int lo = (unsigned int)b & ev;                                                                      // | || [B.2.2] C4X_LO  ||
  const unsigned int hi = ((unsigned int)b >> sh) & ev;                                                              // | || [B.2.2] C4X_HI  ||
  return (lo & hi) == 0U;                                                                                          // ==| || [B.2.2] C4X_RET ||
}                                                                                                                    // | || [B.2.2] END_C4X ||
/** @brief Mode 8x1 reader: extract switch bit 0..7 cleanly (bit_idx >= 8 yields false). */                          // | || [B.2.2] DOC_8XG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RET_8XG ||
omni_pack_8x1_get(uint8_t byte_val, uint8_t bit_idx) OMNI_NOEXCEPT {                                                 // | || [B.2.2] FN_8XG  ||
  if (bit_idx >= (uint8_t)OMNI_PACK_8X1_LANES) {                                                                     // | || [B.2.2] G8X_CHK ||
    return false;                                                                                                    // | || [B.2.2] G8X_BAD ||
  }                                                                                                                  // | || [B.2.2] G8X_ECH ||
  return OMNI_BITS_EXTRACT_U8(byte_val, bit_idx, OMNI_TRIT_TYPES_BIT_MASK1) != 0U;                                 // ==| || [B.2.2] G8X_RET ||
}                                                                                                                    // | || [B.2.2] END_8XG ||
/** @brief Mode 8x1 writer: update bit 0..7 cleanly (bit_idx >= 8 returns byte unchanged). */                        // | || [B.2.2] DOC_8XS ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.2.2] RET_8XS ||
omni_pack_8x1_set(uint8_t byte_val, uint8_t bit_idx, bool bit_on) OMNI_NOEXCEPT {                                    // | || [B.2.2] FN_8XS  ||
  const uint8_t bit_v = bit_on ? (uint8_t)OMNI_TRIT_TYPES_BIT_MASK1 : (uint8_t)0U;                                   // | || [B.2.2] S8X_VAL ||
  if (bit_idx >= (uint8_t)OMNI_PACK_8X1_LANES) {                                                                     // | || [B.2.2] S8X_CHK ||
    return byte_val;                                                                                                 // | || [B.2.2] S8X_BAD ||
  }                                                                                                                  // | || [B.2.2] S8X_ECH ||
  return OMNI_BITS_INSERT_U8(byte_val, bit_v, bit_idx, OMNI_TRIT_TYPES_BIT_MASK1);                                 // ==| || [B.2.2] S8X_RET ||
}                                                                                                                    // | || [B.2.2] END_8XS ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: <Triangle> Dense Tryte5 (0..242 <-> -121..+121) & Tribble3 (0..26 <-> -13..+13) Codecs | Z=0 COGS ]----+ || [B.3] RADIX     ||
// || | DOC: WHAT - Bijects dense 5-trit Tryte5 [0..242] and 3-trit Tribble3 [0..26] against signed integers cleanly.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict 243-payload vs 13-sentinel separation by dogfooding sentinels/codes.h directly.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 preserves exact trap-write semantics (0xFF on Tryte5 ovf, 31 on Trib3 ovf, 0 on parity err).  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Bijective Tryte5 & Tribble3 Encode/Decode Codecs ]------------------------------------------------- | || [B.3.1] DENSE   ||
/** @brief Encode signed integer -121..+121 into dense Tryte5 payload byte (0..242). */                              // | || [B.3.1] DOC_T5E ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.3.1] RET_T5E ||
omni_tryte5_encode_i16(int16_t val, uint8_t *out_byte) OMNI_NOEXCEPT {                                               // | || [B.3.1] FN_T5E  ||
  if (out_byte == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                          // | || [B.3.1] T5E_NUL ||
  if (!omni_codes_signed_in_tryte5((int32_t)val)) {                                                                  // | || [B.3.1] T5E_BND ||
    *out_byte = (uint8_t)OMNI_SENTINEL_NULL;                                                                         // | || [B.3.1] T5E_SNT ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.3.1] T5E_OVF ||
  }                                                                                                                  // | || [B.3.1] T5E_EBN ||
  *out_byte = (uint8_t)((int)val + (int)OMNI_TRYTE5_SIGNED_MAX);                                                     // | || [B.3.1] T5E_ENC ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.1] T5E_OK  ||
}                                                                                                                    // | || [B.3.1] END_T5E ||
/** @brief Decode Tryte5 (0..242); rejects sentinel plane >= 243 with ERR_PARITY. */                                 // | || [B.3.1] DOC_T5D ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.3.1] RET_T5D ||
omni_tryte5_decode_i16(uint8_t byte_val, int16_t *out_val) OMNI_NOEXCEPT {                                           // | || [B.3.1] FN_T5D  ||
  if (out_val == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                           // | || [B.3.1] T5D_NUL ||
  if (!omni_is_tryte5_data(byte_val)) {                                                                              // | || [B.3.1] T5D_SNT ||
    *out_val = 0;                                                                                                    // | || [B.3.1] T5D_Z   ||
    return OMNI_TRIT_ERR_PARITY;                                                                                     // | || [B.3.1] T5D_ERR ||
  }                                                                                                                  // | || [B.3.1] T5D_ESN ||
  *out_val = (int16_t)((int)byte_val - (int)OMNI_TRYTE5_SIGNED_MAX);                                                 // | || [B.3.1] T5D_DEC ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.1] T5D_OK  ||
}                                                                                                                    // | || [B.3.1] END_T5D ||
/** @brief Encode signed -13..+13 to 5-bit Tribble3 (0..26); overflows trap 31 (0xF9). */                            // | || [B.3.1] DOC_T3E ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.3.1] RET_T3E ||
omni_tribble3_encode_i8(int8_t val, uint8_t *out_u5) OMNI_NOEXCEPT {                                                 // | || [B.3.1] FN_T3E  ||
  if (out_u5 == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                            // | || [B.3.1] T3E_NUL ||
  if (((int)val < OMNI_TRIBBLE3_SIGNED_MIN) || ((int)val > OMNI_TRIBBLE3_SIGNED_MAX)) {                              // | || [B.3.1] T3E_BND ||
    *out_u5 = (uint8_t)OMNI_TRIBBLE3_TRAP_U5;                                                                        // | || [B.3.1] T3E_31  ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.3.1] T3E_OVF ||
  }                                                                                                                  // | || [B.3.1] T3E_EBN ||
  *out_u5 = (uint8_t)((int)val + OMNI_TRIBBLE3_SIGNED_MAX);                                                          // | || [B.3.1] T3E_ENC ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.1] T3E_OK  ||
}                                                                                                                    // | || [B.3.1] END_T3E ||
/** @brief Decode 5-bit Tribble3 (0..26), rejecting >= 27 with ERR_PARITY. */                                        // | || [B.3.1] DOC_T3D ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.3.1] RET_T3D ||
omni_tribble3_decode_i8(uint8_t u5, int8_t *out_val) OMNI_NOEXCEPT {                                                 // | || [B.3.1] FN_T3D  ||
  if (out_val == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                           // | || [B.3.1] T3D_NUL ||
  if (u5 >= (uint8_t)OMNI_TRIBBLE3_STATES) {                                                                         // | || [B.3.1] T3D_BND ||
    *out_val = 0;                                                                                                    // | || [B.3.1] T3D_Z   ||
    return OMNI_TRIT_ERR_PARITY;                                                                                     // | || [B.3.1] T3D_ERR ||
  }                                                                                                                  // | || [B.3.1] T3D_EBN ||
  *out_val = (int8_t)((int)u5 - OMNI_TRIBBLE3_SIGNED_MAX);                                                           // | || [B.3.1] T3D_DEC ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.1] T3D_OK  ||
}                                                                                                                    // | || [B.3.1] END_T3D ||
// || | ---[ B.3.2: FaithNet 6-Trit Byte Bridge (1B <-> 6T, +128 Bias) & Balanced '-','0','+' Glyph Codecs ]----------  | || [B.3.2] FNETGLY ||
/** @brief Encode arbitrary byte (0..255) into 6 LE balanced trits centered at +128 (FaithNet). */                   // | || [B.3.2] DOC_FNE ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_trit_encode_byte_faithnet(                               // | || [B.3.2] FN_FNE1 ||
    uint8_t byte_val, int8_t out_trits[OMNI_TRIT_FAITHNET_BYTE_TRITS]                                                // | || [B.3.2] FN_FNE2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_FNE3 ||
  const int r3 = (int)OMNI_TRIT_RADIX3;                                                                              // | || [B.3.2] FNE_R3  ||
  const int r2 = (int)OMNI_TRIT_RADIX3_NEG_REM;                                                                      // | || [B.3.2] FNE_R2  ||
  int v = (int)byte_val - (int)OMNI_TRIT_FAITHNET_BYTE_BIAS;                                                         // | || [B.3.2] FNE_V   ||
  uint8_t k;                                                                                                         // | || [B.3.2] FNE_K   ||
  if (out_trits == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                         // | || [B.3.2] FNE_NUL ||
  for (k = 0U; k < (uint8_t)OMNI_TRIT_FAITHNET_BYTE_TRITS; ++k) {                                                    // | || [B.3.2] FNE_LP  ||
    int rem = v % r3;                                                                                                // | || [B.3.2] FNE_MOD ||
    v /= r3;                                                                                                         // | || [B.3.2] FNE_DIV ||
    if (rem == r2) { rem = -1; v += 1; }                                                                             // | || [B.3.2] FNE_P2  ||
    else if (rem == -r2) { rem = 1; v -= 1; }                                                                        // | || [B.3.2] FNE_N2  ||
    out_trits[k] = (int8_t)rem;                                                                                      // | || [B.3.2] FNE_WR  ||
  }                                                                                                                  // | || [B.3.2] FNE_ELP ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.2] FNE_OK  ||
}                                                                                                                    // | || [B.3.2] END_FNE ||
/** @brief Decode 6 LE balanced trits (FaithNet +128 bias) into byte [0..255] fail-closed. */                        // | || [B.3.2] DOC_FND ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_trit_decode_byte_faithnet(                               // | || [B.3.2] FN_FND1 ||
    const int8_t trits[OMNI_TRIT_FAITHNET_BYTE_TRITS], uint8_t *out_byte                                             // | || [B.3.2] FN_FND2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_FND3 ||
  const int r3 = (int)OMNI_TRIT_RADIX3;                                                                              // | || [B.3.2] FND_R3  ||
  int acc = 0;                                                                                                       // | || [B.3.2] FND_ACC ||
  int weight = 1;                                                                                                    // | || [B.3.2] FND_WGT ||
  int shifted;                                                                                                       // | || [B.3.2] FND_SHF ||
  uint8_t k;                                                                                                         // | || [B.3.2] FND_K   ||
  if (out_byte == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                          // | || [B.3.2] FND_NUL ||
  if (trits == OMNI_NULL) {                                                                                          // | || [B.3.2] FND_INL ||
    *out_byte = (uint8_t)OMNI_SENTINEL_NULL;                                                                         // | || [B.3.2] FND_INZ ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.3.2] FND_INR ||
  }                                                                                                                  // | || [B.3.2] FND_EIN ||
  for (k = 0U; k < (uint8_t)OMNI_TRIT_FAITHNET_BYTE_TRITS; ++k) {                                                    // | || [B.3.2] FND_LP  ||
    const int t = (int)trits[k];                                                                                     // | || [B.3.2] FND_T   ||
    if ((t < -1) || (t > 1)) {                                                                                       // | || [B.3.2] FND_BAD ||
      *out_byte = (uint8_t)OMNI_SENTINEL_NULL;                                                                       // | || [B.3.2] FND_BSN ||
      return OMNI_TRIT_ERR_NULL;                                                                                     // | || [B.3.2] FND_BER ||
    }                                                                                                                // | || [B.3.2] FND_EBD ||
    acc += t * weight;                                                                                               // | || [B.3.2] FND_ADD ||
    weight *= r3;                                                                                                    // | || [B.3.2] FND_W3  ||
  }                                                                                                                  // | || [B.3.2] FND_ELP ||
  shifted = acc + (int)OMNI_TRIT_FAITHNET_BYTE_BIAS;                                                                 // | || [B.3.2] FND_BIA ||
  if ((shifted < 0) || (shifted > (int)OMNI_TRIT_BYTE_MAX_U8)) {                                                     // | || [B.3.2] FND_OVF ||
    *out_byte = (uint8_t)OMNI_SENTINEL_NULL;                                                                         // | || [B.3.2] FND_OSN ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.3.2] FND_OER ||
  }                                                                                                                  // | || [B.3.2] FND_EOV ||
  *out_byte = (uint8_t)shifted;                                                                                      // | || [B.3.2] FND_WR  ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.2] FND_OK  ||
}                                                                                                                    // | || [B.3.2] END_FND ||
/** @brief Return true iff ASCII character is one of the 3 canonical trit glyphs ('-','0','+'). */                   // | || [B.3.2] DOC_GLV ||
OMNI_NODISCARD static inline bool omni_trit_glyph_is_valid(char ch) OMNI_NOEXCEPT {                                  // | || [B.3.2] FN_GLV  ||
  return (ch == OMNI_TRIT_GLYPH_NEG) || (ch == OMNI_TRIT_GLYPH_ZERO)                                                 // | || [B.3.2] GLV_1   ||
      || (ch == OMNI_TRIT_GLYPH_POS);                                                                              // ==| || [B.3.2] GLV_2   ||
}                                                                                                                    // | || [B.3.2] END_GLV ||
/** @brief Map 2-bit T4 wire trit onto canonical ASCII glyph ('-', '0', '+', or '?'). */                             // | || [B.3.2] DOC_T2G ||
OMNI_NODISCARD static inline char omni_trit_to_glyph(enum omnicode_t4_trit t) OMNI_NOEXCEPT {                        // | || [B.3.2] FN_T2G  ||
  if (t == OMNI_T4_NEG1) { return OMNI_TRIT_GLYPH_NEG; }                                                             // | || [B.3.2] T2G_N   ||
  if (t == OMNI_T4_ZERO) { return OMNI_TRIT_GLYPH_ZERO; }                                                            // | || [B.3.2] T2G_Z   ||
  if (t == OMNI_T4_POS1) { return OMNI_TRIT_GLYPH_POS; }                                                             // | || [B.3.2] T2G_P   ||
  return OMNI_TRIT_GLYPH_NULL;                                                                                     // ==| || [B.3.2] T2G_Q   ||
}                                                                                                                    // | || [B.3.2] END_T2G ||
/** @brief Parse canonical ASCII trit glyph ('-','0','+') into T4 wire trit fail-closed. */                          // | || [B.3.2] DOC_G2T ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_trit_from_glyph(                                         // | || [B.3.2] FN_G2T1 ||
    char ch, enum omnicode_t4_trit *out                                                                              // | || [B.3.2] FN_G2T2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_G2T3 ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.3.2] G2T_NUL ||
  if (ch == OMNI_TRIT_GLYPH_NEG) { *out = OMNI_T4_NEG1; return OMNI_TRIT_OK; }                                       // | || [B.3.2] G2T_N   ||
  if (ch == OMNI_TRIT_GLYPH_ZERO) { *out = OMNI_T4_ZERO; return OMNI_TRIT_OK; }                                      // | || [B.3.2] G2T_Z   ||
  if (ch == OMNI_TRIT_GLYPH_POS) { *out = OMNI_T4_POS1; return OMNI_TRIT_OK; }                                       // | || [B.3.2] G2T_P   ||
  *out = OMNI_T4_NULL;                                                                                               // | || [B.3.2] G2T_BAD ||
  return OMNI_TRIT_ERR_PARITY;                                                                                     // ==| || [B.3.2] G2T_ERR ||
}                                                                                                                    // | || [B.3.2] END_G2T ||
/** @brief Encode signed Tribble3 (-13..+13) into 3 MSB-first balanced glyphs ('-','0','+'). */                      // | || [B.3.2] DOC_3TG ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_tribble3_to_glyphs(                                      // | || [B.3.2] FN_3TG1 ||
    int8_t val, char out_glyphs[OMNI_TRIT_TRIBBLE3_GLYPH_LEN]                                                        // | || [B.3.2] FN_3TG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_3TG3 ||
  const int r3 = (int)OMNI_TRIT_RADIX3;                                                                              // | || [B.3.2] G3E_R3  ||
  const int r2 = (int)OMNI_TRIT_RADIX3_NEG_REM;                                                                      // | || [B.3.2] G3E_R2  ||
  int v = (int)val;                                                                                                  // | || [B.3.2] G3E_V   ||
  uint8_t k;                                                                                                         // | || [B.3.2] G3E_K   ||
  if (out_glyphs == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                        // | || [B.3.2] G3E_NUL ||
  if ((v < OMNI_TRIBBLE3_SIGNED_MIN) || (v > OMNI_TRIBBLE3_SIGNED_MAX)) {                                            // | || [B.3.2] G3E_BND ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.3.2] G3E_OVF ||
  }                                                                                                                  // | || [B.3.2] G3E_EBN ||
  for (k = 0U; k < (uint8_t)OMNI_TRIT_TRIBBLE3_GLYPH_LEN; ++k) {                                                     // | || [B.3.2] G3E_LP  ||
    const uint8_t pos = (uint8_t)(((uint8_t)OMNI_TRIT_TRIBBLE3_GLYPH_LEN - 1U) - k);                                 // | || [B.3.2] G3E_POS ||
    int rem = v % r3;                                                                                                // | || [B.3.2] G3E_MOD ||
    v /= r3;                                                                                                         // | || [B.3.2] G3E_DIV ||
    if (rem == r2) { rem = -1; v += 1; }                                                                             // | || [B.3.2] G3E_P2  ||
    else if (rem == -r2) { rem = 1; v -= 1; }                                                                        // | || [B.3.2] G3E_N2  ||
    out_glyphs[pos] = (rem > 0) ? OMNI_TRIT_GLYPH_POS                                                                // | || [B.3.2] G3E_C1  ||
        : ((rem < 0) ? OMNI_TRIT_GLYPH_NEG : OMNI_TRIT_GLYPH_ZERO);                                                  // | || [B.3.2] G3E_C2  ||
  }                                                                                                                  // | || [B.3.2] G3E_ELP ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.2] G3E_OK  ||
}                                                                                                                    // | || [B.3.2] END_3TG ||
/** @brief Decode 3 MSB-first balanced glyphs ('-','0','+') into signed Tribble3 (-13..+13). */                      // | || [B.3.2] DOC_3FG ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_tribble3_from_glyphs(                                    // | || [B.3.2] FN_3FG1 ||
    const char glyphs[OMNI_TRIT_TRIBBLE3_GLYPH_LEN], int8_t *out_val                                                 // | || [B.3.2] FN_3FG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_3FG3 ||
  const int r3 = (int)OMNI_TRIT_RADIX3;                                                                              // | || [B.3.2] G3D_R3  ||
  int acc = 0;                                                                                                       // | || [B.3.2] G3D_ACC ||
  uint8_t k;                                                                                                         // | || [B.3.2] G3D_K   ||
  if ((glyphs == OMNI_NULL) || (out_val == OMNI_NULL)) { return OMNI_TRIT_ERR_NULL; }                                // | || [B.3.2] G3D_NUL ||
  for (k = 0U; k < (uint8_t)OMNI_TRIT_TRIBBLE3_GLYPH_LEN; ++k) {                                                     // | || [B.3.2] G3D_LP  ||
    enum omnicode_t4_trit t = OMNI_T4_NULL;                                                                          // | || [B.3.2] G3D_T   ||
    bool ok_t = false;                                                                                               // | || [B.3.2] G3D_OK  ||
    if (omni_trit_from_glyph(glyphs[k], &t) != OMNI_TRIT_OK) {                                                       // | || [B.3.2] G3D_BAD ||
      *out_val = 0;                                                                                                  // | || [B.3.2] G3D_Z   ||
      return OMNI_TRIT_ERR_PARITY;                                                                                   // | || [B.3.2] G3D_ERR ||
    }                                                                                                                // | || [B.3.2] G3D_EBD ||
    acc = (acc * r3) + (int)omni_t4_to_i8((uint8_t)t, &ok_t);                                                        // | || [B.3.2] G3D_HR  ||
  }                                                                                                                  // | || [B.3.2] G3D_ELP ||
  *out_val = (int8_t)acc;                                                                                            // | || [B.3.2] G3D_WR  ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.2] G3D_FIN ||
}                                                                                                                    // | || [B.3.2] END_3FG ||
/** @brief Encode signed Tryte5 (-121..+121) into 5 MSB-first balanced glyphs ('-','0','+'). */                      // | || [B.3.2] DOC_5TG ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_tryte5_to_glyphs(                                        // | || [B.3.2] FN_5TG1 ||
    int16_t val, char out_glyphs[OMNI_TRIT_TRYTE5_GLYPH_LEN]                                                         // | || [B.3.2] FN_5TG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_5TG3 ||
  const int r3 = (int)OMNI_TRIT_RADIX3;                                                                              // | || [B.3.2] G5E_R3  ||
  const int r2 = (int)OMNI_TRIT_RADIX3_NEG_REM;                                                                      // | || [B.3.2] G5E_R2  ||
  int v = (int)val;                                                                                                  // | || [B.3.2] G5E_V   ||
  uint8_t k;                                                                                                         // | || [B.3.2] G5E_K   ||
  if (out_glyphs == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                        // | || [B.3.2] G5E_NUL ||
  if (!omni_codes_signed_in_tryte5((int32_t)val)) { return OMNI_TRIT_ERR_OVERFLOW; }                                 // | || [B.3.2] G5E_OVF ||
  for (k = 0U; k < (uint8_t)OMNI_TRIT_TRYTE5_GLYPH_LEN; ++k) {                                                       // | || [B.3.2] G5E_LP  ||
    const uint8_t pos = (uint8_t)(((uint8_t)OMNI_TRIT_TRYTE5_GLYPH_LEN - 1U) - k);                                   // | || [B.3.2] G5E_POS ||
    int rem = v % r3;                                                                                                // | || [B.3.2] G5E_MOD ||
    v /= r3;                                                                                                         // | || [B.3.2] G5E_DIV ||
    if (rem == r2) { rem = -1; v += 1; }                                                                             // | || [B.3.2] G5E_P2  ||
    else if (rem == -r2) { rem = 1; v -= 1; }                                                                        // | || [B.3.2] G5E_N2  ||
    out_glyphs[pos] = (rem > 0) ? OMNI_TRIT_GLYPH_POS                                                                // | || [B.3.2] G5E_C1  ||
        : ((rem < 0) ? OMNI_TRIT_GLYPH_NEG : OMNI_TRIT_GLYPH_ZERO);                                                  // | || [B.3.2] G5E_C2  ||
  }                                                                                                                  // | || [B.3.2] G5E_ELP ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.2] G5E_OK  ||
}                                                                                                                    // | || [B.3.2] END_5TG ||
/** @brief Decode 5 MSB-first balanced glyphs ('-','0','+') into signed Tryte5 (-121..+121). */                      // | || [B.3.2] DOC_5FG ||
OMNI_NODISCARD static inline enum omnicode_trit_status omni_tryte5_from_glyphs(                                      // | || [B.3.2] FN_5FG1 ||
    const char glyphs[OMNI_TRIT_TRYTE5_GLYPH_LEN], int16_t *out_val                                                  // | || [B.3.2] FN_5FG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_5FG3 ||
  const int r3 = (int)OMNI_TRIT_RADIX3;                                                                              // | || [B.3.2] G5D_R3  ||
  int acc = 0;                                                                                                       // | || [B.3.2] G5D_ACC ||
  uint8_t k;                                                                                                         // | || [B.3.2] G5D_K   ||
  if ((glyphs == OMNI_NULL) || (out_val == OMNI_NULL)) { return OMNI_TRIT_ERR_NULL; }                                // | || [B.3.2] G5D_NUL ||
  for (k = 0U; k < (uint8_t)OMNI_TRIT_TRYTE5_GLYPH_LEN; ++k) {                                                       // | || [B.3.2] G5D_LP  ||
    enum omnicode_t4_trit t = OMNI_T4_NULL;                                                                          // | || [B.3.2] G5D_T   ||
    bool ok_t = false;                                                                                               // | || [B.3.2] G5D_OK  ||
    if (omni_trit_from_glyph(glyphs[k], &t) != OMNI_TRIT_OK) {                                                       // | || [B.3.2] G5D_BAD ||
      *out_val = 0;                                                                                                  // | || [B.3.2] G5D_Z   ||
      return OMNI_TRIT_ERR_PARITY;                                                                                   // | || [B.3.2] G5D_ERR ||
    }                                                                                                                // | || [B.3.2] G5D_EBD ||
    acc = (acc * r3) + (int)omni_t4_to_i8((uint8_t)t, &ok_t);                                                        // | || [B.3.2] G5D_HR  ||
  }                                                                                                                  // | || [B.3.2] G5D_ELP ||
  *out_val = (int16_t)acc;                                                                                           // | || [B.3.2] G5D_WR  ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.3.2] G5D_FIN ||
}                                                                                                                    // | || [B.3.2] END_5FG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} 6-Rung DualRail2..64 Lane Readers, Balanced Codecs & 8B Policy Gate | Z=0 COGS ]--------------+ || [B.4] DUALRAIL  ||
// || | DOC: WHAT - Exposes all 6 DualRail{2..64}_get() readers, DualRail2..16/Word27 codecs & 8B codec policy gate.    | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Completes full 4b..128b balanced word coverage while keeping Null-Sink Dominance & zero heap intact.| || [B.4] DOC_WHY   ||
// || | DOC: HOW  - B.4.1 dogfoods omni_dual_rail*_null() from types.h; B.4.2 locks T4 meet, validate & resolve_cfg().  | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Six-Rung DualRail2..64 Lane Getters & Subword/Word Balanced Radix Codecs ]------------------------- | || [B.4.1] WORDS   ||
/** @brief Read lane 0..1 from DualRail2 nibble carrier; bad lane or dirty hi-nibble -> NULL. */                     // | || [B.4.1] DOC_G2  ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.4.1] RET_G2  ||
omni_dual_rail2_get(omnicode_dual_rail2_t w, uint8_t lane) OMNI_NOEXCEPT {                                           // | || [B.4.1] FN_G2   ||
  const unsigned int m1 = (unsigned int)OMNI_TRIT_TYPES_BIT_MASK1;                                                   // | || [B.4.1] G2_M1   ||
  const unsigned int sh = (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT;                                                  // | || [B.4.1] G2_SH   ||
  unsigned int p;                                                                                                    // | || [B.4.1] G2_P    ||
  unsigned int n;                                                                                                    // | || [B.4.1] G2_N    ||
  if ((lane >= (uint8_t)OMNI_DUAL_RAIL2_TRITS)                                                                       // | || [B.4.1] G2_CK1  ||
      || (((unsigned int)w.raw & (unsigned int)OMNI_DUAL_RAIL2_HI_MASK) != 0U)) {                                    // | || [B.4.1] G2_CK2  ||
    return OMNI_T4_NULL;                                                                                             // | || [B.4.1] G2_BAD  ||
  }                                                                                                                  // | || [B.4.1] G2_ECK  ||
  p = ((unsigned int)omni_dual_rail2_pos(w) >> lane) & m1;                                                           // | || [B.4.1] G2_GP   ||
  n = ((unsigned int)omni_dual_rail2_neg(w) >> lane) & m1;                                                           // | || [B.4.1] G2_GN   ||
  return (enum omnicode_t4_trit)(p | (n << sh));                                                                   // ==| || [B.4.1] G2_RET  ||
}                                                                                                                    // | || [B.4.1] END_G2  ||
/** @brief Encode signed -4..+4 into 2-trit DualRail2 carrier (overflow -> omni_dual_rail2_null). */                 // | || [B.4.1] DOC_E2  ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_E2  ||
omni_dual_rail2_encode_i8(int8_t val, omnicode_dual_rail2_t *out) OMNI_NOEXCEPT {                                    // | || [B.4.1] FN_E2   ||
  const int r3 = (int)OMNI_TRIT_RADIX3;                                                                              // | || [B.4.1] E2_R3   ||
  const int r2 = (int)OMNI_TRIT_RADIX3_NEG_REM;                                                                      // | || [B.4.1] E2_R2   ||
  int rem = (int)val;                                                                                                // | || [B.4.1] E2_REM  ||
  uint8_t pos = 0U;                                                                                                  // | || [B.4.1] E2_POS  ||
  uint8_t neg = 0U;                                                                                                  // | || [B.4.1] E2_NEG  ||
  uint8_t i;                                                                                                         // | || [B.4.1] E2_IDX  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] E2_NUL  ||
  if ((rem < -OMNI_DUAL_RAIL2_SIGNED_MAX) || (rem > OMNI_DUAL_RAIL2_SIGNED_MAX)) {                                   // | || [B.4.1] E2_BND  ||
    *out = omni_dual_rail2_null();                                                                                   // | || [B.4.1] E2_TRP  ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.4.1] E2_OVF  ||
  }                                                                                                                  // | || [B.4.1] E2_EBN  ||
  for (i = 0U; i < (uint8_t)OMNI_DUAL_RAIL2_TRITS; ++i) {                                                            // | || [B.4.1] E2_LP   ||
    int m = rem % r3;                                                                                                // | || [B.4.1] E2_MOD  ||
    if (m < 0) { m += r3; }                                                                                          // | || [B.4.1] E2_PM   ||
    if (m == 1) { pos = (uint8_t)(pos | (uint8_t)(1U << i)); rem -= 1; }                                             // | || [B.4.1] E2_T1   ||
    else if (m == r2) { neg = (uint8_t)(neg | (uint8_t)(1U << i)); rem += 1; }                                       // | || [B.4.1] E2_T2   ||
    rem /= r3;                                                                                                       // | || [B.4.1] E2_DIV  ||
  }                                                                                                                  // | || [B.4.1] E2_ELP  ||
  *out = omni_dual_rail2_make(pos, neg);                                                                             // | || [B.4.1] E2_SET  ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] E2_OK   ||
}                                                                                                                    // | || [B.4.1] END_E2  ||
/** @brief Decode 2-trit DualRail2 cleanly (-4..+4); traps dirty hi-nibble or 11=NULL. */                            // | || [B.4.1] DOC_D2  ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_D2  ||
omni_dual_rail2_decode_i8(omnicode_dual_rail2_t w, int8_t *out) OMNI_NOEXCEPT {                                      // | || [B.4.1] FN_D2   ||
  const int32_t r3 = (int32_t)OMNI_TRIT_RADIX3;                                                                      // | || [B.4.1] D2_R3   ||
  const uint8_t p = omni_dual_rail2_pos(w);                                                                          // | || [B.4.1] D2_P    ||
  const uint8_t n = omni_dual_rail2_neg(w);                                                                          // | || [B.4.1] D2_N    ||
  int32_t acc = 0;                                                                                                   // | || [B.4.1] D2_ACC  ||
  int32_t weight = 1;                                                                                                // | || [B.4.1] D2_WGT  ||
  uint8_t i;                                                                                                         // | || [B.4.1] D2_IDX  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] D2_NUL  ||
  if (!omni_dual_rail2_is_clean(w)) { *out = 0; return OMNI_TRIT_ERR_NULL; }                                         // | || [B.4.1] D2_CLN  ||
  for (i = 0U; i < (uint8_t)OMNI_DUAL_RAIL2_TRITS; ++i) {                                                            // | || [B.4.1] D2_LP   ||
    if (((p >> i) & 1U) != 0U) { acc += weight; }                                                                    // | || [B.4.1] D2_BP   ||
    else if (((n >> i) & 1U) != 0U) { acc -= weight; }                                                               // | || [B.4.1] D2_BN   ||
    weight *= r3;                                                                                                    // | || [B.4.1] D2_W3   ||
  }                                                                                                                  // | || [B.4.1] D2_ELP  ||
  *out = (int8_t)acc;                                                                                                // | || [B.4.1] D2_SET  ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] D2_OK   ||
}                                                                                                                    // | || [B.4.1] END_D2  ||
/** @brief Read lane 0..3 from DualRail4 planar byte carrier cleanly (invalid -> NULL). */                           // | || [B.4.1] DOC_G4  ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.4.1] RET_G4  ||
omni_dual_rail4_get(omnicode_dual_rail4_t w, uint8_t lane) OMNI_NOEXCEPT {                                           // | || [B.4.1] FN_G4   ||
  const unsigned int m1 = (unsigned int)OMNI_TRIT_TYPES_BIT_MASK1;                                                   // | || [B.4.1] G4_M1   ||
  const unsigned int sh = (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT;                                                  // | || [B.4.1] G4_SH   ||
  unsigned int p;                                                                                                    // | || [B.4.1] G4_P    ||
  unsigned int n;                                                                                                    // | || [B.4.1] G4_N    ||
  if (lane >= (uint8_t)OMNI_DUAL_RAIL4_TRITS) { return OMNI_T4_NULL; }                                               // | || [B.4.1] G4_CHK  ||
  p = ((unsigned int)omni_dual_rail4_pos(w) >> lane) & m1;                                                           // | || [B.4.1] G4_GP   ||
  n = ((unsigned int)omni_dual_rail4_neg(w) >> lane) & m1;                                                           // | || [B.4.1] G4_GN   ||
  return (enum omnicode_t4_trit)(p | (n << sh));                                                                   // ==| || [B.4.1] G4_RET  ||
}                                                                                                                    // | || [B.4.1] END_G4  ||
/** @brief Encode signed -40..+40 into 4-trit DualRail4 (overflow -> rail4_null). */                                 // | || [B.4.1] DOC_E4  ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_E4  ||
omni_dual_rail4_encode_i8(int8_t val, omnicode_dual_rail4_t *out) OMNI_NOEXCEPT {                                    // | || [B.4.1] FN_E4   ||
  const int r3 = (int)OMNI_TRIT_RADIX3;                                                                              // | || [B.4.1] E4_R3   ||
  const int r2 = (int)OMNI_TRIT_RADIX3_NEG_REM;                                                                      // | || [B.4.1] E4_R2   ||
  int rem = (int)val;                                                                                                // | || [B.4.1] E4_REM  ||
  uint8_t pos = 0U;                                                                                                  // | || [B.4.1] E4_POS  ||
  uint8_t neg = 0U;                                                                                                  // | || [B.4.1] E4_NEG  ||
  uint8_t i;                                                                                                         // | || [B.4.1] E4_IDX  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] E4_NUL  ||
  if ((rem < -OMNI_DUAL_RAIL4_SIGNED_MAX) || (rem > OMNI_DUAL_RAIL4_SIGNED_MAX)) {                                   // | || [B.4.1] E4_BND  ||
    *out = omni_dual_rail4_null();                                                                                   // | || [B.4.1] E4_TRP  ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.4.1] E4_OVF  ||
  }                                                                                                                  // | || [B.4.1] E4_EBN  ||
  for (i = 0U; i < (uint8_t)OMNI_DUAL_RAIL4_TRITS; ++i) {                                                            // | || [B.4.1] E4_LP   ||
    int m = rem % r3;                                                                                                // | || [B.4.1] E4_MOD  ||
    if (m < 0) { m += r3; }                                                                                          // | || [B.4.1] E4_PM   ||
    if (m == 1) { pos = (uint8_t)(pos | (uint8_t)(1U << i)); rem -= 1; }                                             // | || [B.4.1] E4_T1   ||
    else if (m == r2) { neg = (uint8_t)(neg | (uint8_t)(1U << i)); rem += 1; }                                       // | || [B.4.1] E4_T2   ||
    rem /= r3;                                                                                                       // | || [B.4.1] E4_DIV  ||
  }                                                                                                                  // | || [B.4.1] E4_ELP  ||
  *out = omni_dual_rail4_make(pos, neg);                                                                             // | || [B.4.1] E4_SET  ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] E4_OK   ||
}                                                                                                                    // | || [B.4.1] END_E4  ||
/** @brief Decode 4-trit DualRail4 cleanly (-40..+40); traps 11=NULL collisions. */                                  // | || [B.4.1] DOC_D4  ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_D4  ||
omni_dual_rail4_decode_i8(omnicode_dual_rail4_t w, int8_t *out) OMNI_NOEXCEPT {                                      // | || [B.4.1] FN_D4   ||
  const int32_t r3 = (int32_t)OMNI_TRIT_RADIX3;                                                                      // | || [B.4.1] D4_R3   ||
  const uint8_t p = omni_dual_rail4_pos(w);                                                                          // | || [B.4.1] D4_P    ||
  const uint8_t n = omni_dual_rail4_neg(w);                                                                          // | || [B.4.1] D4_N    ||
  int32_t acc = 0;                                                                                                   // | || [B.4.1] D4_ACC  ||
  int32_t weight = 1;                                                                                                // | || [B.4.1] D4_WGT  ||
  uint8_t i;                                                                                                         // | || [B.4.1] D4_IDX  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] D4_NUL  ||
  if (!omni_dual_rail4_is_clean(w)) { *out = 0; return OMNI_TRIT_ERR_NULL; }                                         // | || [B.4.1] D4_CLN  ||
  for (i = 0U; i < (uint8_t)OMNI_DUAL_RAIL4_TRITS; ++i) {                                                            // | || [B.4.1] D4_LP   ||
    if (((p >> i) & 1U) != 0U) { acc += weight; }                                                                    // | || [B.4.1] D4_BP   ||
    else if (((n >> i) & 1U) != 0U) { acc -= weight; }                                                               // | || [B.4.1] D4_BN   ||
    weight *= r3;                                                                                                    // | || [B.4.1] D4_W3   ||
  }                                                                                                                  // | || [B.4.1] D4_ELP  ||
  *out = (int8_t)acc;                                                                                                // | || [B.4.1] D4_SET  ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] D4_OK   ||
}                                                                                                                    // | || [B.4.1] END_D4  ||
/** @brief Read dual-rail lane 0..7 from omnicode_dual_rail8_t cleanly. */                                           // | || [B.4.1] DOC_G8  ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.4.1] RET_G8  ||
omni_dual_rail8_get(omnicode_dual_rail8_t w, uint8_t lane) OMNI_NOEXCEPT {                                           // | || [B.4.1] FN_G8   ||
  const unsigned int m1 = (unsigned int)OMNI_TRIT_TYPES_BIT_MASK1;                                                   // | || [B.4.1] G8_M1   ||
  const unsigned int sh = (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT;                                                  // | || [B.4.1] G8_SH   ||
  unsigned int p;                                                                                                    // | || [B.4.1] G8_P    ||
  unsigned int n;                                                                                                    // | || [B.4.1] G8_N    ||
  if (lane >= (uint8_t)OMNI_DUAL_RAIL8_TRITS) { return OMNI_T4_NULL; }                                               // | || [B.4.1] G8_CHK  ||
  p = ((unsigned int)w.pos >> lane) & m1;                                                                            // | || [B.4.1] G8_GP   ||
  n = ((unsigned int)w.neg >> lane) & m1;                                                                            // | || [B.4.1] G8_GN   ||
  return (enum omnicode_t4_trit)(p | (n << sh));                                                                   // ==| || [B.4.1] G8_RET  ||
}                                                                                                                    // | || [B.4.1] END_G8  ||
/** @brief Encode -3280..+3280 into 8-trit omnicode_dual_rail8_t (overflow -> rail8_null). */                        // | || [B.4.1] DOC_E8  ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_E8  ||
omni_dual_rail8_encode_i16(int16_t val, omnicode_dual_rail8_t *out) OMNI_NOEXCEPT {                                  // | || [B.4.1] FN_E8   ||
  const int r3 = (int)OMNI_TRIT_RADIX3;                                                                              // | || [B.4.1] E8_R3   ||
  const int r2 = (int)OMNI_TRIT_RADIX3_NEG_REM;                                                                      // | || [B.4.1] E8_R2   ||
  int rem = (int)val;                                                                                                // | || [B.4.1] E8_REM  ||
  uint8_t pos = 0U;                                                                                                  // | || [B.4.1] E8_POS  ||
  uint8_t neg = 0U;                                                                                                  // | || [B.4.1] E8_NEG  ||
  uint8_t i;                                                                                                         // | || [B.4.1] E8_IDX  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] E8_NUL  ||
  if ((rem < -OMNI_DUAL_RAIL8_SIGNED_MAX) || (rem > OMNI_DUAL_RAIL8_SIGNED_MAX)) {                                   // | || [B.4.1] E8_BND  ||
    *out = omni_dual_rail8_null();                                                                                   // | || [B.4.1] E8_TRAP ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.4.1] E8_OVF  ||
  }                                                                                                                  // | || [B.4.1] E8_EBND ||
  for (i = 0U; i < (uint8_t)OMNI_DUAL_RAIL8_TRITS; ++i) {                                                            // | || [B.4.1] E8_LOOP ||
    int m = rem % r3;                                                                                                // | || [B.4.1] E8_MOD  ||
    if (m < 0) { m += r3; }                                                                                          // | || [B.4.1] E8_POSM ||
    if (m == 1) { pos = (uint8_t)(pos | (uint8_t)(1U << i)); rem -= 1; }                                             // | || [B.4.1] E8_T1   ||
    else if (m == r2) { neg = (uint8_t)(neg | (uint8_t)(1U << i)); rem += 1; }                                       // | || [B.4.1] E8_T2   ||
    rem /= r3;                                                                                                       // | || [B.4.1] E8_DIV  ||
  }                                                                                                                  // | || [B.4.1] E8_ELP  ||
  *out = omni_dual_rail8_make(pos, neg);                                                                             // | || [B.4.1] E8_SET  ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] E8_OK   ||
}                                                                                                                    // | || [B.4.1] END_E8  ||
/** @brief Decode omnicode_dual_rail8_t cleanly (ERR_NULL on pos & neg collision). */                                // | || [B.4.1] DOC_D8  ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_D8  ||
omni_dual_rail8_decode_i16(omnicode_dual_rail8_t w, int16_t *out) OMNI_NOEXCEPT {                                    // | || [B.4.1] FN_D8   ||
  const int32_t r3 = (int32_t)OMNI_TRIT_RADIX3;                                                                      // | || [B.4.1] D8_R3   ||
  int32_t acc = 0;                                                                                                   // | || [B.4.1] D8_ACC  ||
  int32_t weight = 1;                                                                                                // | || [B.4.1] D8_WGT  ||
  uint8_t i;                                                                                                         // | || [B.4.1] D8_IDX  ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] D8_NUL  ||
  if (!omni_dual_rail8_is_clean(w)) { *out = 0; return OMNI_TRIT_ERR_NULL; }                                         // | || [B.4.1] D8_CLN  ||
  for (i = 0U; i < (uint8_t)OMNI_DUAL_RAIL8_TRITS; ++i) {                                                            // | || [B.4.1] D8_LOOP ||
    if ((((unsigned int)w.pos >> i) & 1U) != 0U) { acc += weight; }                                                  // | || [B.4.1] D8_P    ||
    else if ((((unsigned int)w.neg >> i) & 1U) != 0U) { acc -= weight; }                                             // | || [B.4.1] D8_N    ||
    weight *= r3;                                                                                                    // | || [B.4.1] D8_W3   ||
  }                                                                                                                  // | || [B.4.1] D8_ELP  ||
  *out = (int16_t)acc;                                                                                               // | || [B.4.1] D8_SET  ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] D8_OK   ||
}                                                                                                                    // | || [B.4.1] END_D8  ||
/** @brief Read dual-rail lane 0..15 from omnicode_dual_rail16_t cleanly. */                                         // | || [B.4.1] DOC_G16 ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.4.1] RET_G16 ||
omni_dual_rail16_get(omnicode_dual_rail16_t w, uint8_t lane) OMNI_NOEXCEPT {                                         // | || [B.4.1] FN_G16  ||
  const unsigned int m1 = (unsigned int)OMNI_TRIT_TYPES_BIT_MASK1;                                                   // | || [B.4.1] G16_M1  ||
  const unsigned int sh = (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT;                                                  // | || [B.4.1] G16_SH  ||
  unsigned int p;                                                                                                    // | || [B.4.1] G16_P   ||
  unsigned int n;                                                                                                    // | || [B.4.1] G16_N   ||
  if (lane >= (uint8_t)OMNI_DUAL_RAIL16_TRITS) { return OMNI_T4_NULL; }                                              // | || [B.4.1] G16_CHK ||
  p = ((unsigned int)w.pos >> lane) & m1;                                                                            // | || [B.4.1] G16_GP  ||
  n = ((unsigned int)w.neg >> lane) & m1;                                                                            // | || [B.4.1] G16_GN  ||
  return (enum omnicode_t4_trit)(p | (n << sh));                                                                   // ==| || [B.4.1] G16_RET ||
}                                                                                                                    // | || [B.4.1] END_G16 ||
/** @brief Encode signed -21,523,360..+21,523,360 into 16-trit DualRail16 carrier. */                                // | || [B.4.1] DOC_E16 ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_E16 ||
omni_dual_rail16_encode_i32(int32_t val, omnicode_dual_rail16_t *out) OMNI_NOEXCEPT {                                // | || [B.4.1] FN_E16  ||
  const int32_t lim = (int32_t)OMNI_DUAL_RAIL16_SIGNED_MAX;                                                          // | || [B.4.1] E16_LIM ||
  const int32_t r3 = (int32_t)OMNI_TRIT_RADIX3;                                                                      // | || [B.4.1] E16_R3  ||
  const int32_t r2 = (int32_t)OMNI_TRIT_RADIX3_NEG_REM;                                                              // | || [B.4.1] E16_R2  ||
  int32_t rem = val;                                                                                                 // | || [B.4.1] E16_REM ||
  uint16_t pos = 0U;                                                                                                 // | || [B.4.1] E16_POS ||
  uint16_t neg = 0U;                                                                                                 // | || [B.4.1] E16_NEG ||
  uint8_t i;                                                                                                         // | || [B.4.1] E16_IDX ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] E16_NUL ||
  if ((rem < -lim) || (rem > lim)) {                                                                                 // | || [B.4.1] E16_BND ||
    *out = omni_dual_rail16_null();                                                                                  // | || [B.4.1] E16_TRP ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.4.1] E16_OVF ||
  }                                                                                                                  // | || [B.4.1] E16_EBN ||
  for (i = 0U; i < (uint8_t)OMNI_DUAL_RAIL16_TRITS; ++i) {                                                           // | || [B.4.1] E16_LP  ||
    int32_t m = rem % r3;                                                                                            // | || [B.4.1] E16_MOD ||
    if (m < 0) { m += r3; }                                                                                          // | || [B.4.1] E16_PM  ||
    if (m == 1) { pos = (uint16_t)(pos | (uint16_t)(1U << i)); rem -= 1; }                                           // | || [B.4.1] E16_T1  ||
    else if (m == r2) { neg = (uint16_t)(neg | (uint16_t)(1U << i)); rem += 1; }                                     // | || [B.4.1] E16_T2  ||
    rem /= r3;                                                                                                       // | || [B.4.1] E16_DIV ||
  }                                                                                                                  // | || [B.4.1] E16_ELP ||
  *out = omni_dual_rail16_make(pos, neg);                                                                            // | || [B.4.1] E16_SET ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] E16_OK  ||
}                                                                                                                    // | || [B.4.1] END_E16 ||
/** @brief Decode 16-trit DualRail16 into int32_t cleanly (traps 11=NULL collisions). */                             // | || [B.4.1] DOC_D16 ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_D16 ||
omni_dual_rail16_decode_i32(omnicode_dual_rail16_t w, int32_t *out) OMNI_NOEXCEPT {                                  // | || [B.4.1] FN_D16  ||
  const int32_t r3 = (int32_t)OMNI_TRIT_RADIX3;                                                                      // | || [B.4.1] D16_R3  ||
  int32_t acc = 0;                                                                                                   // | || [B.4.1] D16_ACC ||
  int32_t weight = 1;                                                                                                // | || [B.4.1] D16_WGT ||
  uint8_t i;                                                                                                         // | || [B.4.1] D16_IDX ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] D16_NUL ||
  if (!omni_dual_rail16_is_clean(w)) { *out = 0; return OMNI_TRIT_ERR_NULL; }                                        // | || [B.4.1] D16_CLN ||
  for (i = 0U; i < (uint8_t)OMNI_DUAL_RAIL16_TRITS; ++i) {                                                           // | || [B.4.1] D16_LP  ||
    if ((((unsigned int)w.pos >> i) & 1U) != 0U) { acc += weight; }                                                  // | || [B.4.1] D16_BP  ||
    else if ((((unsigned int)w.neg >> i) & 1U) != 0U) { acc -= weight; }                                             // | || [B.4.1] D16_BN  ||
    weight *= r3;                                                                                                    // | || [B.4.1] D16_W3  ||
  }                                                                                                                  // | || [B.4.1] D16_ELP ||
  *out = acc;                                                                                                        // | || [B.4.1] D16_SET ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] D16_OK  ||
}                                                                                                                    // | || [B.4.1] END_D16 ||
/** @brief Read dual-rail lane 0..31 from omnicode_dual_rail32_t (Word27 compatible). */                             // | || [B.4.1] DOC_G32 ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.4.1] RET_G32 ||
omni_dual_rail32_get(omnicode_dual_rail32_t w, uint8_t lane) OMNI_NOEXCEPT {                                         // | || [B.4.1] FN_G32  ||
  const uint32_t m1 = (uint32_t)OMNI_TRIT_TYPES_BIT_MASK1;                                                           // | || [B.4.1] G32_M1  ||
  const unsigned int sh = (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT;                                                  // | || [B.4.1] G32_SH  ||
  uint32_t p;                                                                                                        // | || [B.4.1] G32_P   ||
  uint32_t n;                                                                                                        // | || [B.4.1] G32_N   ||
  if (lane >= (uint8_t)OMNI_DUAL_RAIL32_TRITS) { return OMNI_T4_NULL; }                                              // | || [B.4.1] G32_CHK ||
  p = (w.pos >> lane) & m1;                                                                                          // | || [B.4.1] G32_GP  ||
  n = (w.neg >> lane) & m1;                                                                                          // | || [B.4.1] G32_GN  ||
  return (enum omnicode_t4_trit)(p | (n << sh));                                                                   // ==| || [B.4.1] G32_RET ||
}                                                                                                                    // | || [B.4.1] END_G32 ||
/** @brief Encode signed Word27 (-3.81T..+3.81T) into DualRail32 (overflow -> rail32_null). */                       // | || [B.4.1] DOC_E27 ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_E27 ||
omni_word27_encode_i64(int64_t val, omnicode_dual_rail32_t *out) OMNI_NOEXCEPT {                                     // | || [B.4.1] FN_E27  ||
  const int64_t r3 = (int64_t)OMNI_TRIT_RADIX3;                                                                      // | || [B.4.1] E27_R3  ||
  const int64_t r2 = (int64_t)OMNI_TRIT_RADIX3_NEG_REM;                                                              // | || [B.4.1] E27_R2  ||
  int64_t rem = val;                                                                                                 // | || [B.4.1] E27_REM ||
  uint32_t pos = 0U;                                                                                                 // | || [B.4.1] E27_POS ||
  uint32_t neg = 0U;                                                                                                 // | || [B.4.1] E27_NEG ||
  uint8_t i;                                                                                                         // | || [B.4.1] E27_IDX ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] E27_NUL ||
  if ((rem < -OMNI_WORD27_SIGNED_MAX) || (rem > OMNI_WORD27_SIGNED_MAX)) {                                           // | || [B.4.1] E27_BND ||
    *out = omni_dual_rail32_null();                                                                                  // | || [B.4.1] E27_TRP ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.4.1] E27_OVF ||
  }                                                                                                                  // | || [B.4.1] E27_EBN ||
  for (i = 0U; i < (uint8_t)OMNI_WORD27_TRITS; ++i) {                                                                // | || [B.4.1] E27_LP  ||
    int64_t m = rem % r3;                                                                                            // | || [B.4.1] E27_MOD ||
    if (m < 0) { m += r3; }                                                                                          // | || [B.4.1] E27_PM  ||
    if (m == 1) { pos |= ((uint32_t)1U << i); rem -= 1; }                                                            // | || [B.4.1] E27_T1  ||
    else if (m == r2) { neg |= ((uint32_t)1U << i); rem += 1; }                                                      // | || [B.4.1] E27_T2  ||
    rem /= r3;                                                                                                       // | || [B.4.1] E27_DIV ||
  }                                                                                                                  // | || [B.4.1] E27_ELP ||
  *out = omni_dual_rail32_make(pos, neg);                                                                            // | || [B.4.1] E27_SET ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] E27_OK  ||
}                                                                                                                    // | || [B.4.1] END_E27 ||
/** @brief Decode 27-trit Word27 to int64_t, trapping dirty planes or non-zero top 5 pad lanes. */                   // | || [B.4.1] DOC_D27 ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_D27 ||
omni_word27_decode_i64(omnicode_dual_rail32_t w, int64_t *out) OMNI_NOEXCEPT {                                       // | || [B.4.1] FN_D27  ||
  const int64_t r3 = (int64_t)OMNI_TRIT_RADIX3;                                                                      // | || [B.4.1] D27_R3  ||
  const unsigned int psh = (unsigned int)OMNI_WORD27_PAD_SHIFT;                                                      // | || [B.4.1] D27_PSH ||
  int64_t acc = 0;                                                                                                   // | || [B.4.1] D27_ACC ||
  int64_t weight = 1;                                                                                                // | || [B.4.1] D27_WGT ||
  uint8_t i;                                                                                                         // | || [B.4.1] D27_IDX ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] D27_NUL ||
  if (!omni_dual_rail32_is_clean(w) || (((w.pos | w.neg) >> psh) != 0U)) {                                           // | || [B.4.1] D27_CLN ||
    *out = 0;                                                                                                        // | || [B.4.1] D27_Z   ||
    return OMNI_TRIT_ERR_NULL;                                                                                       // | || [B.4.1] D27_ERR ||
  }                                                                                                                  // | || [B.4.1] D27_ECL ||
  for (i = 0U; i < (uint8_t)OMNI_WORD27_TRITS; ++i) {                                                                // | || [B.4.1] D27_LP  ||
    if (((w.pos >> i) & 1U) != 0U) { acc += weight; }                                                                // | || [B.4.1] D27_P   ||
    else if (((w.neg >> i) & 1U) != 0U) { acc -= weight; }                                                           // | || [B.4.1] D27_N   ||
    weight *= r3;                                                                                                    // | || [B.4.1] D27_W3  ||
  }                                                                                                                  // | || [B.4.1] D27_ELP ||
  *out = acc;                                                                                                        // | || [B.4.1] D27_SET ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] D27_OK  ||
}                                                                                                                    // | || [B.4.1] END_D27 ||
/** @brief Encode full 32-trit signed int64_t (+-926.5T) into DualRail32 cleanly. */                                 // | || [B.4.1] DOC_E32 ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_E32 ||
omni_dual_rail32_encode_i64(int64_t val, omnicode_dual_rail32_t *out) OMNI_NOEXCEPT {                                // | || [B.4.1] FN_E32  ||
  const int64_t r3 = (int64_t)OMNI_TRIT_RADIX3;                                                                      // | || [B.4.1] E32_R3  ||
  const int64_t r2 = (int64_t)OMNI_TRIT_RADIX3_NEG_REM;                                                              // | || [B.4.1] E32_R2  ||
  int64_t rem = val;                                                                                                 // | || [B.4.1] E32_REM ||
  uint32_t pos = 0U;                                                                                                 // | || [B.4.1] E32_POS ||
  uint32_t neg = 0U;                                                                                                 // | || [B.4.1] E32_NEG ||
  uint8_t i;                                                                                                         // | || [B.4.1] E32_IDX ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] E32_NUL ||
  if ((rem < -OMNI_DUAL_RAIL32_SIGNED_MAX) || (rem > OMNI_DUAL_RAIL32_SIGNED_MAX)) {                                 // | || [B.4.1] E32_BND ||
    *out = omni_dual_rail32_null();                                                                                  // | || [B.4.1] E32_TRP ||
    return OMNI_TRIT_ERR_OVERFLOW;                                                                                   // | || [B.4.1] E32_OVF ||
  }                                                                                                                  // | || [B.4.1] E32_EBN ||
  for (i = 0U; i < (uint8_t)OMNI_DUAL_RAIL32_TRITS; ++i) {                                                           // | || [B.4.1] E32_LP  ||
    int64_t m = rem % r3;                                                                                            // | || [B.4.1] E32_MOD ||
    if (m < 0) { m += r3; }                                                                                          // | || [B.4.1] E32_PM  ||
    if (m == 1) { pos |= ((uint32_t)1U << i); rem -= 1; }                                                            // | || [B.4.1] E32_T1  ||
    else if (m == r2) { neg |= ((uint32_t)1U << i); rem += 1; }                                                      // | || [B.4.1] E32_T2  ||
    rem /= r3;                                                                                                       // | || [B.4.1] E32_DIV ||
  }                                                                                                                  // | || [B.4.1] E32_ELP ||
  *out = omni_dual_rail32_make(pos, neg);                                                                            // | || [B.4.1] E32_SET ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] E32_OK  ||
}                                                                                                                    // | || [B.4.1] END_E32 ||
/** @brief Decode full 32-trit DualRail32 into int64_t (+-926.5T), trapping 11=NULL collisions. */                   // | || [B.4.1] DOC_D32 ||
OMNI_NODISCARD static inline enum omnicode_trit_status                                                               // | || [B.4.1] RET_D32 ||
omni_dual_rail32_decode_i64(omnicode_dual_rail32_t w, int64_t *out) OMNI_NOEXCEPT {                                  // | || [B.4.1] FN_D32  ||
  const int64_t r3 = (int64_t)OMNI_TRIT_RADIX3;                                                                      // | || [B.4.1] D32_R3  ||
  int64_t acc = 0;                                                                                                   // | || [B.4.1] D32_ACC ||
  int64_t weight = 1;                                                                                                // | || [B.4.1] D32_WGT ||
  uint8_t i;                                                                                                         // | || [B.4.1] D32_IDX ||
  if (out == OMNI_NULL) { return OMNI_TRIT_ERR_NULL; }                                                               // | || [B.4.1] D32_NUL ||
  if (!omni_dual_rail32_is_clean(w)) { *out = 0; return OMNI_TRIT_ERR_NULL; }                                        // | || [B.4.1] D32_CLN ||
  for (i = 0U; i < (uint8_t)OMNI_DUAL_RAIL32_TRITS; ++i) {                                                           // | || [B.4.1] D32_LP  ||
    if (((w.pos >> i) & 1U) != 0U) { acc += weight; }                                                                // | || [B.4.1] D32_P   ||
    else if (((w.neg >> i) & 1U) != 0U) { acc -= weight; }                                                           // | || [B.4.1] D32_N   ||
    if ((i + 1U) < (uint8_t)OMNI_DUAL_RAIL32_TRITS) { weight *= r3; }                                                // | || [B.4.1] D32_W3  ||
  }                                                                                                                  // | || [B.4.1] D32_ELP ||
  *out = acc;                                                                                                        // | || [B.4.1] D32_SET ||
  return OMNI_TRIT_OK;                                                                                             // ==| || [B.4.1] D32_OK  ||
}                                                                                                                    // | || [B.4.1] END_D32 ||
/** @brief Read dual-rail lane 0..63 from 128-bit omnicode_dual_rail64_t wide vector cleanly. */                     // | || [B.4.1] DOC_G64 ||
OMNI_NODISCARD static inline enum omnicode_t4_trit                                                                   // | || [B.4.1] RET_G64 ||
omni_dual_rail64_get(omnicode_dual_rail64_t w, uint8_t lane) OMNI_NOEXCEPT {                                         // | || [B.4.1] FN_G64  ||
  const uint64_t m1 = (uint64_t)OMNI_TRIT_TYPES_BIT_MASK1;                                                           // | || [B.4.1] G64_M1  ||
  const unsigned int sh = (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT;                                                  // | || [B.4.1] G64_SH  ||
  unsigned int p;                                                                                                    // | || [B.4.1] G64_P   ||
  unsigned int n;                                                                                                    // | || [B.4.1] G64_N   ||
  if (lane >= (uint8_t)OMNI_DUAL_RAIL64_TRITS) { return OMNI_T4_NULL; }                                              // | || [B.4.1] G64_CHK ||
  p = (unsigned int)((w.pos >> lane) & m1);                                                                          // | || [B.4.1] G64_GP  ||
  n = (unsigned int)((w.neg >> lane) & m1);                                                                          // | || [B.4.1] G64_GN  ||
  return (enum omnicode_t4_trit)(p | (n << sh));                                                                   // ==| || [B.4.1] G64_RET ||
}                                                                                                                    // | || [B.4.1] END_G64 ||
// || | ---[ B.4.2: T4 Meet-Lattice, 8B Codec Policy Validation & Null-Sink-Dominant Resolution ]---------------------- | || [B.4.2] POLICY  ||
/** @brief Conservative T4 meet-lattice returning the more severe of two Leaf 1 statuses. */                         // | || [B.4.2] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status omni_trit_codec_t4_meet(                                // | || [B.4.2] FN_MT1  ||
    enum omnicode_trit_codec_status a, enum omnicode_trit_codec_status b                                             // | || [B.4.2] FN_MT2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.4.2] FN_MT3  ||
  if ((a <= OMNI_TRIT_CODEC_HALT) || (b <= OMNI_TRIT_CODEC_HALT)) {                                                  // | || [B.4.2] MT_HLT  ||
    return OMNI_TRIT_CODEC_HALT;                                                                                     // | || [B.4.2] MT_HR   ||
  }                                                                                                                  // | || [B.4.2] MT_HE   ||
  if ((a <= OMNI_TRIT_CODEC_ROLLBACK) || (b <= OMNI_TRIT_CODEC_ROLLBACK)) {                                          // | || [B.4.2] MT_RBK  ||
    return OMNI_TRIT_CODEC_ROLLBACK;                                                                                 // | || [B.4.2] MT_RR   ||
  }                                                                                                                  // | || [B.4.2] MT_RE   ||
  if ((a <= OMNI_TRIT_CODEC_AWAIT) || (b <= OMNI_TRIT_CODEC_AWAIT)) {                                                // | || [B.4.2] MT_AWT  ||
    return OMNI_TRIT_CODEC_AWAIT;                                                                                    // | || [B.4.2] MT_AR   ||
  }                                                                                                                  // | || [B.4.2] MT_AE   ||
  return OMNI_TRIT_CODEC_PROCEED;                                                                                  // ==| || [B.4.2] MT_RET  ||
}                                                                                                                    // | || [B.4.2] END_MT  ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [B.4.2] DOC_SV  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.4.2] RET_SV  ||
omni_trit_codec_source_is_valid(omnicode_trit_codec_source_t src) OMNI_NOEXCEPT {                                    // | || [B.4.2] FN_SV   ||
  return (unsigned int)src <= (unsigned int)OMNI_TRIT_CODEC_SRC_CONFIG_DATA;                                       // ==| || [B.4.2] SV_RET  ||
}                                                                                                                    // | || [B.4.2] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [B.4.2] DOC_SF  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.4.2] RET_SF  ||
omni_trit_codec_source_is_fallback(omnicode_trit_codec_source_t src) OMNI_NOEXCEPT {                                 // | || [B.4.2] FN_SF   ||
  return src == OMNI_TRIT_CODEC_SRC_FALLBACK;                                                                      // ==| || [B.4.2] SF_RET  ||
}                                                                                                                    // | || [B.4.2] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [B.4.2] DOC_SC  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.4.2] RET_SC  ||
omni_trit_codec_source_has_config(omnicode_trit_codec_source_t src) OMNI_NOEXCEPT {                                  // | || [B.4.2] FN_SC   ||
  return omni_trit_codec_source_is_valid(src)                                                                        // | || [B.4.2] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_TRIT_CODEC_SRC_CONFIG) != 0U);                                   // ==| || [B.4.2] SC_2    ||
}                                                                                                                    // | || [B.4.2] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [B.4.2] DOC_SD  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.4.2] RET_SD  ||
omni_trit_codec_source_has_data(omnicode_trit_codec_source_t src) OMNI_NOEXCEPT {                                    // | || [B.4.2] FN_SD   ||
  return omni_trit_codec_source_is_valid(src)                                                                        // | || [B.4.2] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_TRIT_CODEC_SRC_DATA) != 0U);                                     // ==| || [B.4.2] SD_2    ||
}                                                                                                                    // | || [B.4.2] END_SD  ||
/** @brief Validate 8B Leaf 1 codec policy card (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT). */                      // | || [B.4.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [B.4.2] RET_VAL ||
omni_trit_codec_validate_cfg(const omnicode_trit_codec_cfg_t *cfg) OMNI_NOEXCEPT {                                   // | || [B.4.2] FN_VAL  ||
  bool healthy;                                                                                                      // | || [B.4.2] VAR_HL  ||
  bool nominal;                                                                                                      // | || [B.4.2] VAR_NM  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_TRIT_CODEC_ROLLBACK);                                                         // | || [B.4.2] NUL_THW ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_TRIT_CODEC_VOID_REV32)                             // | || [B.4.2] HL_1    ||
      && (cfg->mode_mask != 0U) && (cfg->mode_mask != OMNI_TRIT_CODEC_VOID_U8)                                       // | || [B.4.2] HL_2    ||
      && ((cfg->mode_mask & (uint8_t)OMNI_TRIT_CODEC_MODE_NULL_LOCK) != 0U)                                          // | || [B.4.2] HL_3    ||
      && (cfg->strict_tryte5_sentinel != OMNI_TRIT_CODEC_VOID_U8)                                                    // | || [B.4.2] HL_4    ||
      && (cfg->strict_word27_pad != OMNI_TRIT_CODEC_VOID_U8)                                                         // | || [B.4.2] HL_5    ||
      && (cfg->pow3_table_pin != 0U) && (cfg->pow3_table_pin != OMNI_TRIT_CODEC_VOID_U8);                            // | || [B.4.2] HL_6    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_TRIT_CODEC_HALT);                                                                 // | || [B.4.2] HLT_GT  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.4.2] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_TRIT_CODEC_INTERFACE_REV)                                                  // | || [B.4.2] REV_CHK ||
          || (cfg->mode_mask > (uint8_t)OMNI_TRIT_CODEC_MODE_ALL)                                                    // | || [B.4.2] MOD_CHK ||
          || (cfg->strict_tryte5_sentinel > (uint8_t)OMNI_U_CONST(1))                                                // | || [B.4.2] T5_CHK  ||
          || (cfg->strict_word27_pad > (uint8_t)OMNI_U_CONST(1))                                                     // | || [B.4.2] W2_CHK  ||
          || (cfg->pow3_table_pin != (uint8_t)OMNI_TRIT_POW3_TABLE_LEN),                                             // | || [B.4.2] P3_CHK  ||
      OMNI_TRIT_CODEC_ROLLBACK);                                                                                     // | || [B.4.2] BAD_THW ||
  nominal = (cfg->mode_mask == (uint8_t)OMNI_TRIT_CODEC_MODE_ALL)                                                    // | || [B.4.2] NOM_1   ||
      && (cfg->strict_tryte5_sentinel == (uint8_t)OMNI_U_CONST(1))                                                   // | || [B.4.2] NOM_2   ||
      && (cfg->strict_word27_pad == (uint8_t)OMNI_U_CONST(1));                                                       // | || [B.4.2] NOM_3   ||
  OMNI_CLEAR_IF(nominal, OMNI_TRIT_CODEC_PROCEED);                                                                   // | || [B.4.2] CLR_RET ||
  return OMNI_TRIT_CODEC_AWAIT;                                                                                    // ==| || [B.4.2] AWT_RET ||
}                                                                                                                    // | || [B.4.2] END_VAL ||
/** @brief Resolve Leaf 1 codec policy with explicit 2-bit provenance & config AWAIT hold. */                        // | || [B.4.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status omni_trit_codec_resolve_cfg_from(                       // | || [B.4.2] FN_RSF1 ||
    const omnicode_trit_codec_cfg_t *raw_cfg,                                                                        // | || [B.4.2] P_RAW   ||
    omnicode_trit_codec_source_t caller_src,                                                                         // | || [B.4.2] P_CSRC  ||
    omnicode_trit_codec_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [B.4.2] P_OUT   ||
    omnicode_trit_codec_source_t *OMNI_RESTRICT out_src                                                              // | || [B.4.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.4.2] FN_BODY ||
  omnicode_trit_codec_cfg_t chosen = OMNI_TRIT_CODEC_DEFAULT_CFG;                                                    // | || [B.4.2] DEF_CFG ||
  omnicode_trit_codec_source_t src = OMNI_CATCH_OR(                                                                  // | || [B.4.2] INJ_S1  ||
      OMNI_TRIT_CODEC_CFG_INJECTED > 0, OMNI_TRIT_CODEC_SRC_CONFIG, OMNI_TRIT_CODEC_SRC_FALLBACK);                   // | || [B.4.2] INJ_S2  ||
  enum omnicode_trit_codec_status v_st;                                                                              // | || [B.4.2] VAR_VST ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.4.2] FLB_IF  ||
    v_st = omni_trit_codec_t4_meet(omni_trit_codec_validate_cfg(&chosen), OMNI_TRIT_CODEC_AWAIT);                    // | || [B.4.2] FLB_VAL ||
  } else {                                                                                                           // | || [B.4.2] DAT_ELS ||
    chosen = *raw_cfg;                                                                                               // | || [B.4.2] DAT_CPY ||
    v_st = omni_trit_codec_validate_cfg(&chosen);                                                                    // | || [B.4.2] DAT_VAL ||
  }                                                                                                                  // | || [B.4.2] FLB_END ||
  if ((out_cfg == OMNI_NULL) || !omni_trit_codec_source_is_valid(caller_src)) {                                      // | || [B.4.2] SINK_IF ||
    return omni_trit_codec_t4_meet(v_st, OMNI_TRIT_CODEC_ROLLBACK);                                                  // | || [B.4.2] SINK_RB ||
  }                                                                                                                  // | || [B.4.2] SINK_EN ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_TRIT_CODEC_HALT, OMNI_TRIT_CODEC_HALT);                                            // | || [B.4.2] DAT_HLT ||
  OMNI_THROW_IF(v_st == OMNI_TRIT_CODEC_ROLLBACK, OMNI_TRIT_CODEC_ROLLBACK);                                         // | || [B.4.2] DAT_RBK ||
  if (raw_cfg != OMNI_NULL) {                                                                                        // | || [B.4.2] DAT_US1 ||
    src = (caller_src == OMNI_TRIT_CODEC_SRC_FALLBACK) ? OMNI_TRIT_CODEC_SRC_DATA : caller_src;                      // | || [B.4.2] DAT_SDT ||
  }                                                                                                                  // | || [B.4.2] DAT_US2 ||
  if (omni_trit_codec_source_has_config(src)) {                                                                      // | || [B.4.2] DAT_CFG ||
    v_st = omni_trit_codec_t4_meet(v_st, OMNI_TRIT_CODEC_AWAIT);                                                     // | || [B.4.2] DAT_CAW ||
  }                                                                                                                  // | || [B.4.2] DAT_ECF ||
  *out_cfg = chosen;                                                                                                 // | || [B.4.2] DAT_WR  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.4.2] DAT_SRC ||
  return v_st;                                                                                                     // ==| || [B.4.2] DAT_RET ||
}                                                                                                                    // | || [B.4.2] END_RSF ||
/** @brief Resolve Leaf 1 codec policy card atomically (legacy wrapper delegating SRC_DATA). */                      // | || [B.4.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status omni_trit_codec_resolve_cfg(                            // | || [B.4.2] FN_RES1 ||
    const omnicode_trit_codec_cfg_t *raw_cfg,                                                                        // | || [B.4.2] R_RAW   ||
    omnicode_trit_codec_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [B.4.2] R_OUT   ||
    omnicode_trit_codec_source_t *OMNI_RESTRICT out_src                                                              // | || [B.4.2] R_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.4.2] R_BODY  ||
  return omni_trit_codec_resolve_cfg_from(                                                                           // | || [B.4.2] RES_DL1 ||
      raw_cfg, OMNI_TRIT_CODEC_SRC_DATA, out_cfg, out_src);                                                        // ==| || [B.4.2] RES_DL2 ||
}                                                                                                                    // | || [B.4.2] END_RES ||
/** @brief Return active compiled 8B Leaf 1 trit codec policy card (O.4.1/O.4.2). */                                 // | || [B.4.2] DOC_DEF ||
OMNI_NODISCARD static inline omnicode_trit_codec_cfg_t                                                               // | || [B.4.2] RET_DEF ||
omni_trit_codec_default_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.4.2] FN_DEF  ||
  const omnicode_trit_codec_cfg_t c = OMNI_TRIT_CODEC_DEFAULT_CFG;                                                   // | || [B.4.2] DEF_C   ||
  return c;                                                                                                        // ==| || [B.4.2] DEF_RET ||
}                                                                                                                    // | || [B.4.2] END_DEF ||
/** @brief Return pure baseline 8B Leaf 1 survival fallback policy card (O.3 ideal rails). */                        // | || [B.4.2] DOC_FLB ||
OMNI_NODISCARD static inline omnicode_trit_codec_cfg_t                                                               // | || [B.4.2] RET_FLB ||
omni_trit_codec_fallback_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [B.4.2] FN_FLB  ||
  const omnicode_trit_codec_cfg_t c = OMNI_TRIT_CODEC_FALLBACK_CFG;                                                  // | || [B.4.2] FLB_C   ||
  return c;                                                                                                        // ==| || [B.4.2] FLB_RET ||
}                                                                                                                    // | || [B.4.2] END_FLB ||
/** @brief Return live Leaf 1 protocol status without mutating caller memory (+1/0/-1/-2). */                        // | || [B.4.2] DOC_STS ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [B.4.2] RET_STS ||
omni_trit_codec_protocol_status(const omnicode_trit_codec_cfg_t *cfg) OMNI_NOEXCEPT {                                // | || [B.4.2] FN_STS  ||
  omnicode_trit_codec_cfg_t tmp = OMNI_TRIT_CODEC_DEFAULT_CFG;                                                       // | || [B.4.2] STS_TMP ||
  return omni_trit_codec_resolve_cfg(cfg, &tmp, (omnicode_trit_codec_source_t *)OMNI_NULL);                        // ==| || [B.4.2] STS_RET ||
}                                                                                                                    // | || [B.4.2] END_STS ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Dual-Audience Body WHY & @body_contract Sanctuary (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - + || [B.5] CONTRACT  ||
// ||   : For Everyday Builders: Turns signed numbers into 5-bit Tribble3, 8-bit Tryte5, all 8 byte-pack layouts, or    : || [B.5] HUMAN     ||
// ||   :   4b..128b dual-rail words safely without leaking trap signals or allocating memory.                          : || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap C99..C++23 codecs dogfooding bits.h, trit_lift.h, codes.h &   : || [B.5] ENGINE    ||
// ||   :   types.h across 3^0..3^26, symmetric 8-pack modes, DualRail2..64 & Null-Sink-Dominant 8B policy gating.      : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=trit | subsystems=4 | zero_heap=true | omni_null=true | no_leak=true   : || [B.5] PROMISE   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 1 Codec 4x4 Proofs  | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Leaf 1 Codec 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]------------+ || [A.0] QA_INDEX  ||
// || | - [class] c_header : Freestanding 4x4 state-machine bench (9 static asserts + 1 OMNI_TRIPWIRE = 10 pins).       | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass  : 9 static ABI/pod/baton pins + pure O(1) omni_trit_codec_sec1_always_pass(). | || [A.0] STEP_1    ||
// || | - [A.2]   [VALIDATE] Never Fail   : 1x sec2_core_() proving trap/overflow/dirty-pad/poison/null-sink rejection. | || [A.0] STEP_2    ||
// || | - [A.3]   [TRIAD]    Live Gates   : OMNI_TRIPWIRE, policy triad_gate_core_ & preserved byte triad_gate().       | || [A.0] STEP_3    ||
// || | - [A.4]   [EMERGE]   1-Layer Up   : 8-pack/DualRail2..64/pow3 edge_probe(), Quad & DAR_MAP (0x0287..0x028C).    | || [A.0] STEP_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet  : Twin-rail transducers, pure macro_from_ground, upstreams & audit_verdict(). | || [A.0] STEP_5    ||
// || | - [A.6]   [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (subsystems=4, static_asserts=10).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time ABI, POD & Baton Calipers) | Z=0 ALWAYS_PASS ]----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 compile-time ABI/POD/baton/Tryte5 pins and exposes pure O(1) sec1_always_pass().            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any broken POD size, baton bit or 243+13=256 invariant fails compile before runtime executes.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 runs 9 OMNI_STATIC_ASSERT pins; sec1_always_pass() returns O(1) without calling sec2.         | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 9 pins ok | 0:AWAIT config inject | -1:ROLLBACK pin skew | NULL:HALT static wire fail.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Nine Compile-Time ABI, POD, Baton & Tryte5 Static Assertions + O(1) Section 1 Probe ]-------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA1_A   ||
    OMNI_TRIT_CODEC_INTERFACE_REV == OMNI_U_CONST(5),                                                                // | || [A.1.1] SA1_B   ||
    trit_codec_rev5_pin,                                                                                             // | || [A.1.1] SA1_N   ||
    "trit/codec.h ABI interface revision must remain pinned to Rev 5");                                              // | || [A.1.1] SA1_E   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA2_A   ||
    (OMNI_TRIT_POW3_TABLE_LEN == OMNI_U_CONST(27))                                                                   // | || [A.1.1] SA2_B   ||
        && (OMNI_TRIT_POW3_MAX_EXP == OMNI_U_CONST(26)),                                                             // | || [A.1.1] SA2_C   ||
    trit_codec_pow3_len_pin,                                                                                         // | || [A.1.1] SA2_N   ||
    "trit/codec.h must pin exact 27-entry 3^0..3^26 ladder");                                                        // | || [A.1.1] SA2_E   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA3_A   ||
    sizeof(omnicode_trit_codec_cfg_t) == (size_t)OMNI_TRIT_CODEC_CFG_BYTES,                                          // | || [A.1.1] SA3_B   ||
    trit_codec_cfg_8b_pin,                                                                                           // | || [A.1.1] SA3_N   ||
    "omnicode_trit_codec_cfg_t must remain an exact 8-byte zero-padding POD");                                       // | || [A.1.1] SA3_E   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA4_A   ||
    sizeof(omnicode_trit_codec_flight_card_t) == (size_t)OMNI_TRIT_CODEC_FLIGHT_CARD_BYTES,                          // | || [A.1.1] SA4_B   ||
    trit_codec_fc_20b_pin,                                                                                           // | || [A.1.1] SA4_N   ||
    "omnicode_trit_codec_flight_card_t must remain an exact 20-byte zero-padding POD");                              // | || [A.1.1] SA4_E   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA5_A   ||
    ((OMNI_TRIT_CODEC_DEF_MODE_MASK & OMNI_TRIT_CODEC_MODE_NULL_LOCK) != OMNI_U_CONST(0))                            // | || [A.1.1] SA5_B   ||
        && (OMNI_TRIT_CODEC_DEF_MODE_MASK <= OMNI_TRIT_CODEC_MODE_ALL),                                              // | || [A.1.1] SA5_C   ||
    trit_codec_null_lock_pin,                                                                                        // | || [A.1.1] SA5_N   ||
    "trit/codec.h default mode mask must keep 0x08 NULL_LOCK armed inside 0x0F");                                    // | || [A.1.1] SA5_E   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA6_A   ||
    OMNI_TRIT_CODEC_BATON_BIT == OMNI_U_CONST(0x02),                                                                 // | || [A.1.1] SA6_B   ||
    trit_codec_baton_02_pin,                                                                                         // | || [A.1.1] SA6_N   ||
    "trit/codec.h must own Floor 2C Leaf 1 baton bit 0x02");                                                         // | || [A.1.1] SA6_E   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA7_A   ||
    (OMNI_TRIT_CODEC_CUMULATIVE_MASK == (OMNI_TRIT_TYPES_BATON_BIT | OMNI_TRIT_CODEC_BATON_BIT))                     // | || [A.1.1] SA7_B   ||
        && (OMNI_TRIT_CODEC_BATON_MASK == OMNI_U_CONST(0x03)),                                                       // | || [A.1.1] SA7_C   ||
    trit_codec_cumul_03_pin,                                                                                         // | || [A.1.1] SA7_N   ||
    "trit/codec.h cumulative Floor 2C mask must equal types(0x01)|codec(0x02) == 0x03");                             // | || [A.1.1] SA7_E   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA8_A   ||
    (OMNI_TRIT_TYPES_SEALED == OMNI_U_CONST(1))                                                                      // | || [A.1.1] SA8_B   ||
        && (OMNI_SENTINELS_CODES_SEALED == OMNI_U_CONST(1))                                                          // | || [A.1.1] SA8_C   ||
        && (OMNI_PRELUDE_SEALED == OMNI_U_CONST(1)),                                                                 // | || [A.1.1] SA8_D   ||
    trit_codec_upstream_seals_pin,                                                                                   // | || [A.1.1] SA8_N   ||
    "trit/codec.h requires sealed prelude.h, sentinels/codes.h & trit/types.h upstream");                            // | || [A.1.1] SA8_E   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA9_A   ||
    ((OMNI_TRYTE5_RADIX + OMNI_TRYTE5_SENTINEL_COUNT) == OMNI_TRYTE5_OCTET_SPACE)                                    // | || [A.1.1] SA9_B   ||
        && ((int)OMNI_TRIT_CODEC_SRC_FALLBACK == 0) && ((int)OMNI_TRIT_CODEC_SRC_CONFIG == 1)                        // | || [A.1.1] SA9_C1  ||
        && ((int)OMNI_TRIT_CODEC_SRC_DATA == 2) && ((int)OMNI_TRIT_CODEC_SRC_CONFIG_DATA == 3),                      // | || [A.1.1] SA9_C2  ||
    trit_codec_tryte5_256_pin,                                                                                       // | || [A.1.1] SA9_N   ||
    "Tryte5 (243+13=256) and 2-bit provenance tags 0..3 must remain pinned");                                        // | || [A.1.1] SA9_E   ||
/** @brief Pure O(1) Section 1 caliper check verifying upstream seals, POD geometry & defaults. */                   // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [A.1.1] RET_S1  ||
omni_trit_codec_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                        // | || [A.1.1] FN_S1   ||
  const omnicode_trit_codec_cfg_t def_c = OMNI_TRIT_CODEC_DEFAULT_CFG;                                               // | || [A.1.1] S1_DEF  ||
  const bool up_seals_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                     // | || [A.1.1] S1_UP1  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U) && ((uint32_t)OMNI_TRIT_TYPES_SEALED != 0U);                  // | || [A.1.1] S1_UP2  ||
  const bool geom_ok = (sizeof(omnicode_trit_codec_cfg_t) == (size_t)OMNI_TRIT_CODEC_CFG_BYTES)                      // | || [A.1.1] S1_G1   ||
      && (sizeof(omnicode_trit_codec_flight_card_t) == (size_t)OMNI_TRIT_CODEC_FLIGHT_CARD_BYTES)                    // | || [A.1.1] S1_G2   ||
      && ((uint32_t)OMNI_TRIT_POW3_TABLE_LEN == (uint32_t)OMNI_TRIT_CODEC_AXIOM_POW3_LEN)                            // | || [A.1.1] S1_G3   ||
      && ((uint32_t)OMNI_TRIT_CODEC_CUMULATIVE_MASK == (uint32_t)OMNI_TRIT_CODEC_AXIOM_CUMUL);                       // | || [A.1.1] S1_G4   ||
  const enum omnicode_trit_codec_status v = omni_trit_codec_validate_cfg(&def_c);                                    // | || [A.1.1] S1_VAL  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.1.1] S1_TRP1 ||
      up_seals_ok && geom_ok && (v >= OMNI_TRIT_CODEC_AWAIT), OMNI_TRIT_CODEC_HALT);                                 // | || [A.1.1] S1_TRP2 ||
  if (!allow_injected_proceed && (OMNI_TRIT_CODEC_CFG_INJECTED > 0)) {                                               // | || [A.1.1] S1_INJ  ||
    return OMNI_TRIT_CODEC_AWAIT;                                                                                    // | || [A.1.1] S1_AWT  ||
  }                                                                                                                  // | || [A.1.1] S1_EIN  ||
  return v;                                                                                                        // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault-Inversion & Sink-Guard Bench) | Z=0 NEVER_FAIL ]--------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs 1x sec2_core_() proving sentinel/overflow/dirty-pad/poison rejection & Null-Sink Dominance.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees bad bytes (>=243), dirty DualRail2/Word27 pads & disarmed locks fail closed cleanly.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 backs sec2_never_fail(), t4_self_audit() & preserved bool omni_trit_codec_self_audit().       | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all traps reject | 0:AWAIT reserved | -1:ROLLBACK sink drift | NULL:HALT trap leak.         | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Single-Pass Fault-Inversion Core & Preserved Legacy Self-Audit Wrapper ]--------------------------- | || [A.2.1] AUDIT   ||
/** @brief Single-pass internal Section 2 fault-inversion core (called 1x per audit/card). */                        // | || [A.2.1] DOC_C2  ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [A.2.1] RET_C2  ||
omni_trit_codec_sec2_core_(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_C2   ||
  bool ok = false;                                                                                                   // | || [A.2.1] C2_OK   ||
  uint8_t b = 0U;                                                                                                    // | || [A.2.1] C2_B    ||
  int8_t s8 = 0;                                                                                                     // | || [A.2.1] C2_S8   ||
  int16_t s16 = 0;                                                                                                   // | || [A.2.1] C2_S16  ||
  int32_t s32 = 0;                                                                                                   // | || [A.2.1] C2_S32  ||
  int64_t s64 = 0;                                                                                                   // | || [A.2.1] C2_S64  ||
  omnicode_dual_rail2_t dr2;                                                                                         // | || [A.2.1] C2_DR2  ||
  omnicode_dual_rail2_t d2_bad;                                                                                      // | || [A.2.1] C2_D2B  ||
  omnicode_dual_rail4_t dr4;                                                                                         // | || [A.2.1] C2_DR4  ||
  omnicode_dual_rail8_t dr8;                                                                                         // | || [A.2.1] C2_DR8  ||
  omnicode_dual_rail16_t dr16;                                                                                       // | || [A.2.1] C2_D16  ||
  omnicode_dual_rail32_t dr32;                                                                                       // | || [A.2.1] C2_D32  ||
  const omnicode_trit_codec_cfg_t nom = OMNI_TRIT_CODEC_FALLBACK_CFG;                                                // | || [A.2.1] C2_NOM  ||
  omnicode_trit_codec_cfg_t stale = nom;                                                                             // | || [A.2.1] C2_STL  ||
  omnicode_trit_codec_cfg_t over = nom;                                                                              // | || [A.2.1] C2_OVR  ||
  omnicode_trit_codec_cfg_t bad_b = nom;                                                                             // | || [A.2.1] C2_BDB  ||
  omnicode_trit_codec_cfg_t bad_p = nom;                                                                             // | || [A.2.1] C2_BDP  ||
  omnicode_trit_codec_cfg_t psn = nom;                                                                               // | || [A.2.1] C2_PSN  ||
  omnicode_trit_codec_cfg_t nrw = nom;                                                                               // | || [A.2.1] C2_NRW  ||
  omnicode_trit_codec_cfg_t canary = nom;                                                                            // | || [A.2.1] C2_CNY  ||
  omnicode_trit_codec_source_t src_c = OMNI_TRIT_CODEC_SRC_DATA;                                                     // | || [A.2.1] C2_SRC  ||
  bool codec_ok;                                                                                                     // | || [A.2.1] C2_COK  ||
  bool pol_ok;                                                                                                       // | || [A.2.1] C2_POK  ||
  d2_bad.raw = OMNI_TRIT_TYPES_PROBE_DIRTY_DR2;                                                                      // | || [A.2.1] MK_D2B  ||
  stale.version_tag = OMNI_TRIT_CODEC_STALE_REV4;                                                                    // | || [A.2.1] MK_STL  ||
  over.mode_mask = OMNI_TRIT_CODEC_POISON_HIGH_MODE;                                                                 // | || [A.2.1] MK_OVR  ||
  bad_b.strict_word27_pad = OMNI_TRIT_CODEC_BAD_BOOL_FLAG;                                                           // | || [A.2.1] MK_BDB  ||
  bad_p.pow3_table_pin = OMNI_TRIT_CODEC_BAD_POW3_PIN;                                                               // | || [A.2.1] MK_BDP  ||
  psn.mode_mask = OMNI_TRIT_CODEC_POISON_NO_NULL_LOCK;                                                               // | || [A.2.1] MK_PSN  ||
  nrw.mode_mask = OMNI_TRIT_CODEC_NARROWED_MODE;                                                                     // | || [A.2.1] MK_NRW  ||
  canary.version_tag = OMNI_TRIT_CODEC_CANARY_TAG;                                                                   // | || [A.2.1] MK_CNY  ||
  codec_ok = (omni_pow3((uint8_t)OMNI_TRIT_POW3_MAX_EXP, &ok) == OMNI_TRIT_POW3_MAX_VAL) && ok                       // | || [A.2.1] CK_P26  ||
      && (omni_pow3((uint8_t)OMNI_TRIT_POW3_TABLE_LEN, &ok) == 0ULL) && !ok                                          // | || [A.2.1] CK_P27  ||
      && (omni_tryte5_encode_i16((int16_t)OMNI_TRYTE5_SIGNED_MIN, &b) == OMNI_TRIT_OK) && (b == 0U)                  // | || [A.2.1] CK_T5E  ||
      && (omni_tryte5_encode_i16((int16_t)(OMNI_TRYTE5_SIGNED_MAX + 1), &b)                                          // | || [A.2.1] CK_T5O1 ||
          == OMNI_TRIT_ERR_OVERFLOW)                                                                                 // | || [A.2.1] CK_T5O2 ||
      && (b == (uint8_t)OMNI_SENTINEL_NULL)                                                                          // | || [A.2.1] CK_T5O3 ||
      && (omni_tryte5_decode_i16((uint8_t)OMNI_TRYTE5_SENTINEL_MIN, &s16) == OMNI_TRIT_ERR_PARITY)                   // | || [A.2.1] CK_T5D  ||
      && (omni_tribble3_encode_i8((int8_t)OMNI_TRIBBLE3_SIGNED_MAX, &b) == OMNI_TRIT_OK)                             // | || [A.2.1] CK_T3E  ||
      && (omni_tribble3_decode_i8(b, &s8) == OMNI_TRIT_OK)                                                           // | || [A.2.1] CK_T3D1 ||
      && (s8 == (int8_t)OMNI_TRIBBLE3_SIGNED_MAX)                                                                    // | || [A.2.1] CK_T3D2 ||
      && (omni_tribble3_decode_i8((uint8_t)OMNI_TRIBBLE3_STATES, &s8) == OMNI_TRIT_ERR_PARITY)                       // | || [A.2.1] CK_T3B  ||
      && omni_pack_4x2_is_clean(omni_pack_4x2(                                                                       // | || [A.2.1] CK_4X1  ||
             (uint8_t)OMNI_T4_ZERO, (uint8_t)OMNI_T4_POS1,                                                           // | || [A.2.1] CK_4X2A ||
             (uint8_t)OMNI_T4_NEG1, (uint8_t)OMNI_T4_ZERO))                                                          // | || [A.2.1] CK_4X2B ||
      && !omni_pack_4x2_is_clean(omni_pack_4x2(                                                                      // | || [A.2.1] CK_4X3  ||
             (uint8_t)OMNI_T4_ZERO, (uint8_t)OMNI_T4_NULL,                                                           // | || [A.2.1] CK_4X4A ||
             (uint8_t)OMNI_T4_NEG1, (uint8_t)OMNI_T4_ZERO))                                                          // | || [A.2.1] CK_4X4B ||
      && (omni_dual_rail2_decode_i8(d2_bad, &s8) == OMNI_TRIT_ERR_NULL)                                              // | || [A.2.1] CK_D2B  ||
      && (omni_dual_rail2_encode_i8((int8_t)(OMNI_DUAL_RAIL2_SIGNED_MAX + 1), &dr2)                                  // | || [A.2.1] CK_D2O1 ||
          == OMNI_TRIT_ERR_OVERFLOW)                                                                                 // | || [A.2.1] CK_D2O2 ||
      && omni_dual_rail2_has_null(dr2)                                                                               // | || [A.2.1] CK_D2O3 ||
      && (omni_dual_rail4_encode_i8((int8_t)(OMNI_DUAL_RAIL4_SIGNED_MAX + 1), &dr4)                                  // | || [A.2.1] CK_D4O1 ||
          == OMNI_TRIT_ERR_OVERFLOW)                                                                                 // | || [A.2.1] CK_D4O2 ||
      && omni_dual_rail4_has_null(dr4)                                                                               // | || [A.2.1] CK_D4O3 ||
      && (omni_dual_rail8_encode_i16((int16_t)OMNI_TRIT_CODEC_PROBE_DR8_VAL, &dr8) == OMNI_TRIT_OK)                  // | || [A.2.1] CK_D8E  ||
      && (omni_dual_rail8_decode_i16(dr8, &s16) == OMNI_TRIT_OK)                                                     // | || [A.2.1] CK_D8D1 ||
      && (s16 == (int16_t)OMNI_TRIT_CODEC_PROBE_DR8_VAL)                                                             // | || [A.2.1] CK_D8D2 ||
      && (omni_dual_rail8_encode_i16((int16_t)OMNI_TRIT_CODEC_PROBE_DR8_OVF, &dr8)                                   // | || [A.2.1] CK_D8O1 ||
          == OMNI_TRIT_ERR_OVERFLOW)                                                                                 // | || [A.2.1] CK_D8O2 ||
      && omni_dual_rail8_has_null(dr8)                                                                               // | || [A.2.1] CK_D8O3 ||
      && (omni_dual_rail16_decode_i32(omni_dual_rail16_null(), &s32) == OMNI_TRIT_ERR_NULL)                          // | || [A.2.1] CK_D16N ||
      && (omni_dual_rail16_encode_i32((int32_t)OMNI_DUAL_RAIL16_SIGNED_MAX + 1, &dr16)                               // | || [A.2.1] CK_D16O ||
          == OMNI_TRIT_ERR_OVERFLOW)                                                                                 // | || [A.2.1] CK_D16P ||
      && omni_dual_rail16_has_null(dr16)                                                                             // | || [A.2.1] CK_D16H ||
      && (omni_word27_encode_i64(OMNI_WORD27_SIGNED_MAX, &dr32) == OMNI_TRIT_OK)                                     // | || [A.2.1] CK_W27E ||
      && (omni_word27_decode_i64(dr32, &s64) == OMNI_TRIT_OK) && (s64 == OMNI_WORD27_SIGNED_MAX)                     // | || [A.2.1] CK_W27D ||
      && (omni_word27_decode_i64(                                                                                    // | || [A.2.1] CK_W2P1 ||
              omni_dual_rail32_make(OMNI_TRIT_CODEC_PROBE_W27_DIRTY, 0U), &s64)                                      // | || [A.2.1] CK_W2P2 ||
          == OMNI_TRIT_ERR_NULL)                                                                                     // | || [A.2.1] CK_W2P3 ||
      && (omni_dual_rail32_encode_i64(OMNI_DUAL_RAIL32_SIGNED_MAX + 1LL, &dr32)                                      // | || [A.2.1] CK_32O1 ||
          == OMNI_TRIT_ERR_OVERFLOW)                                                                                 // | || [A.2.1] CK_32O2 ||
      && omni_dual_rail32_has_null(dr32)                                                                             // | || [A.2.1] CK_32O3 ||
      && (omni_dual_rail32_decode_i64(omni_dual_rail32_null(), &s64) == OMNI_TRIT_ERR_NULL);                         // | || [A.2.1] CK_32N  ||
  {                                                                                                                  // | || [A.2.1] FN_BLK  ||
    const int8_t f_ovf[OMNI_TRIT_FAITHNET_BYTE_TRITS] = {1, 1, 1, 1, 1, 1};                                          // | || [A.2.1] FN_OVF  ||
    const int8_t f_psn[OMNI_TRIT_FAITHNET_BYTE_TRITS] = {                                                            // | || [A.2.1] FN_PSN1 ||
        0, OMNI_TRIT_CODEC_PROBE_FNET_BAD_TRIT, 0, 0, 0, 0};                                                         // | || [A.2.1] FN_PSN2 ||
    enum omnicode_t4_trit gt = OMNI_T4_ZERO;                                                                         // | || [A.2.1] FN_GT   ||
    codec_ok = codec_ok                                                                                              // | || [A.2.1] FN_CHK0 ||
        && (omni_trit_decode_byte_faithnet(f_ovf, &b) == OMNI_TRIT_ERR_OVERFLOW)                                     // | || [A.2.1] FN_CHK1 ||
        && (b == (uint8_t)OMNI_SENTINEL_NULL)                                                                        // | || [A.2.1] FN_CHK2 ||
        && (omni_trit_decode_byte_faithnet(f_psn, &b) == OMNI_TRIT_ERR_NULL)                                         // | || [A.2.1] FN_CHK3 ||
        && (omni_trit_from_glyph(OMNI_TRIT_CODEC_PROBE_BAD_GLYPH, &gt) == OMNI_TRIT_ERR_PARITY)                      // | || [A.2.1] FN_CHK4 ||
        && (gt == OMNI_T4_NULL)                                                                                      // | || [A.2.1] FN_CHK5 ||
        && (omni_trit_to_glyph(OMNI_T4_NULL) == OMNI_TRIT_GLYPH_NULL);                                               // | || [A.2.1] FN_CHK6 ||
  }                                                                                                                  // | || [A.2.1] FN_END  ||
  pol_ok = (omni_trit_codec_resolve_cfg(&stale, &canary, &src_c) == OMNI_TRIT_CODEC_ROLLBACK)                        // | || [A.2.1] PL_STL  ||
      && (canary.version_tag == OMNI_TRIT_CODEC_CANARY_TAG) && (src_c == OMNI_TRIT_CODEC_SRC_DATA)                   // | || [A.2.1] PL_CN1  ||
      && (omni_trit_codec_resolve_cfg(&over, &canary, &src_c) == OMNI_TRIT_CODEC_ROLLBACK)                           // | || [A.2.1] PL_OVR  ||
      && (omni_trit_codec_resolve_cfg(&bad_b, &canary, &src_c) == OMNI_TRIT_CODEC_ROLLBACK)                          // | || [A.2.1] PL_BDB  ||
      && (omni_trit_codec_resolve_cfg(&bad_p, &canary, &src_c) == OMNI_TRIT_CODEC_ROLLBACK)                          // | || [A.2.1] PL_BDP  ||
      && (omni_trit_codec_resolve_cfg(&psn, &canary, &src_c) == OMNI_TRIT_CODEC_HALT)                                // | || [A.2.1] PL_PSN  ||
      && (canary.version_tag == OMNI_TRIT_CODEC_CANARY_TAG)                                                          // | || [A.2.1] PL_CN2  ||
      && (omni_trit_codec_resolve_cfg(&psn, (omnicode_trit_codec_cfg_t *)OMNI_NULL, &src_c)                          // | || [A.2.1] PL_DM1  ||
          == OMNI_TRIT_CODEC_HALT)                                                                                   // | || [A.2.1] PL_DM2  ||
      && (omni_trit_codec_resolve_cfg(&nom, (omnicode_trit_codec_cfg_t *)OMNI_NULL, &src_c)                          // | || [A.2.1] PL_DM3  ||
          == OMNI_TRIT_CODEC_ROLLBACK)                                                                               // | || [A.2.1] PL_DM4  ||
      && (omni_trit_codec_resolve_cfg(&nrw, &canary, &src_c) == OMNI_TRIT_CODEC_AWAIT)                               // | || [A.2.1] PL_NRW  ||
      && (omni_trit_codec_resolve_cfg(                                                                               // | || [A.2.1] PL_FL1  ||
              (const omnicode_trit_codec_cfg_t *)OMNI_NULL, &canary, &src_c)                                         // | || [A.2.1] PL_FL2  ||
          == OMNI_TRIT_CODEC_AWAIT);                                                                                 // | || [A.2.1] PL_FL3  ||
  OMNI_TRIPWIRE_GATE(codec_ok && pol_ok, OMNI_TRIT_CODEC_HALT);                                                      // | || [A.2.1] C2_TRP  ||
  return OMNI_TRIT_CODEC_PROCEED;                                                                                  // ==| || [A.2.1] C2_RET  ||
}                                                                                                                    // | || [A.2.1] END_C2  ||
/** @brief Section 2 Never Fail entry delegating strictly 1x to sec2_core_(). */                                     // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [A.2.1] RET_S2  ||
omni_trit_codec_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                // | || [A.2.1] FN_S2   ||
  return omni_trit_codec_sec2_core_();                                                                             // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Quad-state T4 self-audit wrapper mirroring sec2_never_fail() (+1/0/-1/-2). */                             // | || [A.2.1] DOC_T4A ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [A.2.1] RET_T4A ||
omni_trit_codec_t4_self_audit(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_T4A  ||
  return omni_trit_codec_sec2_never_fail();                                                                        // ==| || [A.2.1] T4A_RET ||
}                                                                                                                    // | || [A.2.1] END_T4A ||
/** @brief Preserved boolean Leaf 1 self-audit verifying 8 packs, Tryte5, Tribble3 & DualRail. */                    // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_trit_codec_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.2.1] FN_SA   ||
  return omni_trit_codec_sec2_core_() == OMNI_TRIT_CODEC_PROCEED;                                                  // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & 4-Signal Quad Gate | AUDIT --> CLOSING ]--------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and runs policy triad_gate_core_ + preserved byte triad_gate().    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates 0..242 payloads (+1), 243..254 control (0), 0xFF NULL (-1) & audit/lock faults (-2).      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 pins OMNI_TRIPWIRE, single-pass policy core, sec3_assertions & preserved byte triad_gate().   | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED payload/0x0F ok | 0:AWAIT ctrl/narrow | -1:ROLLBACK 0xFF/bad | NULL:HALT audit/lock drift.  | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Policy Gate & Preserved Byte Triad Gate ]----------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_TRIT_CODEC_INTERFACE_REV == OMNI_U_CONST(5))                                                               // | || [A.3.1] WIRE_2A ||
        && (OMNI_TRIT_POW3_TABLE_LEN == OMNI_U_CONST(27))                                                            // | || [A.3.1] WIRE_2B ||
        && ((OMNI_TRIT_CODEC_DEF_MODE_MASK & OMNI_TRIT_CODEC_MODE_NULL_LOCK) != OMNI_U_CONST(0)),                    // | || [A.3.1] WIRE_2C ||
    trit_codec_rev5_wire,                                                                                            // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 2C trit/codec.h must pin Rev 5, 27 pow3 entries & 0x08 NULL_LOCK");                             // | || [A.3.1] WIRE_4  ||
/** @brief Single-pass internal policy triad-gate core reusing caller-verified sec2_ok status. */                    // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status omni_trit_codec_triad_gate_core_(                       // | || [A.3.1] FN_TGC1 ||
    const omnicode_trit_codec_cfg_t *cfg,                                                                            // | || [A.3.1] FN_TGC2 ||
    omnicode_trit_codec_source_t caller_src,                                                                         // | || [A.3.1] FN_TGC2S||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_trit_codec_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [A.3.1] FN_TGC4 ||
    omnicode_trit_codec_source_t *OMNI_RESTRICT out_src                                                              // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  omnicode_trit_codec_cfg_t local_cfg = OMNI_TRIT_CODEC_DEFAULT_CFG;                                                 // | || [A.3.1] TGC_CF  ||
  omnicode_trit_codec_source_t local_src = OMNI_TRIT_CODEC_SRC_FALLBACK;                                             // | || [A.3.1] TGC_SR  ||
  enum omnicode_trit_codec_status st;                                                                                // | || [A.3.1] TGC_ST  ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_TRIT_CODEC_HALT);                                                                 // | || [A.3.1] TGC_WIR ||
  st = omni_trit_codec_resolve_cfg_from(cfg, caller_src, &local_cfg, &local_src);                                    // | || [A.3.1] TGC_RES ||
  OMNI_TRIPWIRE_GATE(st != OMNI_TRIT_CODEC_HALT, OMNI_TRIT_CODEC_HALT);                                              // | || [A.3.1] TGC_HLT ||
  OMNI_THROW_IF(st == OMNI_TRIT_CODEC_ROLLBACK, OMNI_TRIT_CODEC_ROLLBACK);                                           // | || [A.3.1] TGC_RBK ||
  if (out_res != OMNI_NULL) { *out_res = local_cfg; }                                                                // | || [A.3.1] TGC_WCF ||
  if (out_src != OMNI_NULL) { *out_src = local_src; }                                                                // | || [A.3.1] TGC_WSR ||
  OMNI_CLEAR_IF(st == OMNI_TRIT_CODEC_PROCEED, OMNI_TRIT_CODEC_PROCEED);                                             // | || [A.3.1] TGC_CLR ||
  return OMNI_CATCH_OR(st == OMNI_TRIT_CODEC_AWAIT, OMNI_TRIT_CODEC_AWAIT, OMNI_TRIT_CODEC_HALT);                  // ==| || [A.3.1] TGC_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 policy Triad Gate routing caller card through live 4-Signal Quad. */                     // | || [A.3.1] DOC_CTG ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [A.3.1] RET_CTG ||
omni_trit_codec_cfg_triad_gate(const omnicode_trit_codec_cfg_t *cfg) OMNI_NOEXCEPT {                                 // | || [A.3.1] FN_CTG  ||
  return omni_trit_codec_triad_gate_core_(                                                                           // | || [A.3.1] CTG_1   ||
      cfg, OMNI_TRIT_CODEC_SRC_DATA,                                                                                 // | || [A.3.1] CTG_1S  ||
      omni_trit_codec_sec2_never_fail() == OMNI_TRIT_CODEC_PROCEED,                                                  // | || [A.3.1] CTG_2   ||
      (omnicode_trit_codec_cfg_t *)OMNI_NULL, (omnicode_trit_codec_source_t *)OMNI_NULL);                          // ==| || [A.3.1] CTG_3   ||
}                                                                                                                    // | || [A.3.1] END_CTG ||
/** @brief Section 3 alias delegating live Leaf 1 policy assertions to cfg_triad_gate(). */                          // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [A.3.1] RET_S3  ||
omni_trit_codec_sec3_assertions(const omnicode_trit_codec_cfg_t *cfg) OMNI_NOEXCEPT {                                // | || [A.3.1] FN_S3   ||
  return omni_trit_codec_cfg_triad_gate(cfg);                                                                      // ==| || [A.3.1] S3_RET  ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/** @brief Single-pass internal byte gate reusing caller-verified self_ok status. */                                 // | || [A.3.1] DOC_BGC ||
OMNI_NODISCARD static inline int omni_trit_codec_byte_gate_core_(                                                    // | || [A.3.1] FN_BGC1 ||
    uint8_t byte_val, bool self_ok                                                                                   // | || [A.3.1] FN_BGC2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_BGC3 ||
  OMNI_TRIPWIRE_GATE(self_ok, (int)OMNI_TRIT_CODEC_HALT);                                                            // | || [A.3.1] BGC_WIR ||
  OMNI_THROW_IF(omni_codes_is_null_byte(byte_val), (int)OMNI_TRIT_CODEC_ROLLBACK);                                   // | || [A.3.1] BGC_THW ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.3.1] BGC_C1  ||
      omni_is_tryte5_data(byte_val), (int)OMNI_TRIT_CODEC_PROCEED, (int)OMNI_TRIT_CODEC_AWAIT);                    // ==| || [A.3.1] BGC_C2  ||
}                                                                                                                    // | || [A.3.1] END_BGC ||
/** @brief Preserved byte Triad Gate: +1 (0..242), 0 (243..254), -1 (0xFF NULL), -2 (audit err). */                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline int omni_trit_codec_triad_gate(uint8_t byte_val) OMNI_NOEXCEPT {                        // | || [A.3.1] FN_TG   ||
  return omni_trit_codec_byte_gate_core_(byte_val, omni_trit_codec_self_audit());                                  // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence Sweep, Signals & DAR Map | Z=0 EMERGENCE ]-------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Sweeps 8 pack/unpack modes, 6 DualRail readers, radix edges, t4_meet & DAR (0x0287..0x028C).        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 1 feeds arith.h, trit.h & registers/ cleanly without 2x self-audit cost.              | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs edge_probe() on stack; A.4.2 binds 4-Signal Quad & DAR_MAP rows to error_codes.toml.     | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 8 packs & 6 rails ok | 0:AWAIT reserved | -1:ROLLBACK edge skew | NULL:HALT emergence err.  | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up 8-Pack Symmetry, 6-Rung DualRail & Policy Gate Emergence Probe ]---------------------- | || [A.4.1] PROBE   ||
/** @brief Section 4 1-layer-up emergence sweep across 8 packs, 6 DualRail widths & policy gates. */                 // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [A.4.1] RET_EP  ||
omni_trit_codec_edge_probe(void) OMNI_NOEXCEPT {                                                                     // | || [A.4.1] FN_EP   ||
  const omnicode_trit_codec_cfg_t def_c = omni_trit_codec_default_cfg();                                             // | || [A.4.1] EP_DEF  ||
  const omnicode_trit_codec_cfg_t flb_c = omni_trit_codec_fallback_cfg();                                            // | || [A.4.1] EP_FLB  ||
  omnicode_trit_codec_cfg_t nrw_c = flb_c;                                                                           // | || [A.4.1] EP_NRW  ||
  omnicode_trit_codec_cfg_t bad_c = flb_c;                                                                           // | || [A.4.1] EP_BAD  ||
  omnicode_trit_codec_cfg_t psn_c = flb_c;                                                                           // | || [A.4.1] EP_PSN  ||
  uint8_t u_a = 0U;                                                                                                  // | || [A.4.1] EP_UA   ||
  uint8_t u_b = 0U;                                                                                                  // | || [A.4.1] EP_UB   ||
  uint8_t u_c = 0U;                                                                                                  // | || [A.4.1] EP_UC   ||
  bool flg = false;                                                                                                  // | || [A.4.1] EP_FLG  ||
  int8_t i8_v = 0;                                                                                                   // | || [A.4.1] EP_I8   ||
  int32_t i32_v = 0;                                                                                                 // | || [A.4.1] EP_I32  ||
  omnicode_dual_rail2_t d2;                                                                                          // | || [A.4.1] EP_D2   ||
  omnicode_dual_rail4_t d4;                                                                                          // | || [A.4.1] EP_D4   ||
  omnicode_dual_rail16_t d16;                                                                                        // | || [A.4.1] EP_D16  ||
  const omnicode_dual_rail64_t d64 =                                                                                 // | || [A.4.1] EP_D64A ||
      omni_dual_rail64_make((uint64_t)1U << OMNI_TRIT_CODEC_PROBE_LANE63, (uint64_t)1U);                             // | || [A.4.1] EP_D64B ||
  bool pack_ok;                                                                                                      // | || [A.4.1] EP_PKOK ||
  bool rail_ok;                                                                                                      // | || [A.4.1] EP_RLOK ||
  bool gate_ok;                                                                                                      // | || [A.4.1] EP_GTOK ||
  nrw_c.mode_mask = OMNI_TRIT_CODEC_NARROWED_MODE;                                                                   // | || [A.4.1] MK_NRW  ||
  bad_c.pow3_table_pin = OMNI_TRIT_CODEC_BAD_POW3_PIN;                                                               // | || [A.4.1] MK_BAD  ||
  psn_c.mode_mask = OMNI_TRIT_CODEC_POISON_NO_NULL_LOCK;                                                             // | || [A.4.1] MK_PSN  ||
  omni_unpack_7_1(omni_pack_7_1(OMNI_TRIT_CODEC_PROBE_ASCII_A, true), &u_a, &flg);                                   // | || [A.4.1] PK_71   ||
  pack_ok = omni_pack_8_is_data((uint8_t)OMNI_TRYTE5_DATA_MAX)                                                       // | || [A.4.1] PK_8A   ||
      && !omni_pack_8_is_data((uint8_t)OMNI_TRYTE5_SENTINEL_MIN)                                                     // | || [A.4.1] PK_8B   ||
      && (omni_pack_7_1(OMNI_TRIT_CODEC_PROBE_ASCII_A, true) == OMNI_TRIT_CODEC_PROBE_PACK71_C1)                     // | || [A.4.1] PK_71V  ||
      && (u_a == OMNI_TRIT_CODEC_PROBE_ASCII_A) && flg;                                                              // | || [A.4.1] PK_71R  ||
  omni_unpack_5_3(                                                                                                   // | || [A.4.1] PK_53A  ||
      omni_pack_5_3(OMNI_TRIT_CODEC_PROBE_LO5_19, OMNI_TRIT_CODEC_PROBE_T3_HI5), &u_a, &u_b);                        // | || [A.4.1] PK_53B  ||
  pack_ok = pack_ok && (u_a == OMNI_TRIT_CODEC_PROBE_LO5_19)                                                         // | || [A.4.1] PK_53R1 ||
      && (u_b == OMNI_TRIT_CODEC_PROBE_T3_HI5);                                                                      // | || [A.4.1] PK_53R2 ||
  omni_unpack_4_4(                                                                                                   // | || [A.4.1] PK_44A  ||
      omni_pack_4_4(OMNI_TRIT_CODEC_PROBE_NIB5, OMNI_TRIT_CODEC_PROBE_NIBA), &u_a, &u_b);                            // | || [A.4.1] PK_44B  ||
  pack_ok = pack_ok && (u_a == OMNI_TRIT_CODEC_PROBE_NIB5) && (u_b == OMNI_TRIT_CODEC_PROBE_NIBA);                   // | || [A.4.1] PK_44R  ||
  omni_unpack_4_2_2(                                                                                                 // | || [A.4.1] PK_42A  ||
      omni_pack_4_2_2(OMNI_TRIT_CODEC_PROBE_TAGC, (uint8_t)OMNI_T4_NEG1, (uint8_t)OMNI_T4_POS1),                     // | || [A.4.1] PK_42B  ||
      &u_a, &u_b, &u_c);                                                                                             // | || [A.4.1] PK_42C  ||
  pack_ok = pack_ok && (u_a == OMNI_TRIT_CODEC_PROBE_TAGC)                                                           // | || [A.4.1] PK_42R1 ||
      && (u_b == (uint8_t)OMNI_T4_NEG1) && (u_c == (uint8_t)OMNI_T4_POS1);                                           // | || [A.4.1] PK_42R2 ||
  omni_unpack_3_3_2(                                                                                                 // | || [A.4.1] PK_33A  ||
      omni_pack_3_3_2(                                                                                               // | || [A.4.1] PK_33B1 ||
          OMNI_TRIT_CODEC_PROBE_T3_HI5, OMNI_TRIT_CODEC_PROBE_T3_LO3, (uint8_t)OMNI_T4_NEG1),                        // | || [A.4.1] PK_33B2 ||
      &u_a, &u_b, &u_c);                                                                                             // | || [A.4.1] PK_33C  ||
  pack_ok = pack_ok && (u_a == OMNI_TRIT_CODEC_PROBE_T3_HI5)                                                         // | || [A.4.1] PK_33R1 ||
      && (u_b == OMNI_TRIT_CODEC_PROBE_T3_LO3) && (u_c == (uint8_t)OMNI_T4_NEG1)                                     // | || [A.4.1] PK_33R2 ||
      && (omni_unpack_4x2_lane(                                                                                      // | || [A.4.1] PK_4XA  ||
              omni_pack_4x2((uint8_t)OMNI_T4_ZERO, (uint8_t)OMNI_T4_POS1,                                            // | || [A.4.1] PK_4XB  ||
                  (uint8_t)OMNI_T4_NEG1, (uint8_t)OMNI_T4_POS1),                                                     // | || [A.4.1] PK_4XC  ||
              (uint8_t)OMNI_PACK_TRIT2_BITS)                                                                         // | || [A.4.1] PK_4XD  ||
          == OMNI_T4_NEG1)                                                                                           // | || [A.4.1] PK_4XE  ||
      && omni_pack_8x1_get(                                                                                          // | || [A.4.1] PK_8X1A ||
          omni_pack_8x1_set(0U, OMNI_TRIT_CODEC_PROBE_BIT6, true), OMNI_TRIT_CODEC_PROBE_BIT6)                       // | || [A.4.1] PK_8X1B ||
      && !omni_pack_8x1_get(                                                                                         // | || [A.4.1] PK_8X2A ||
          omni_pack_8x1_set(0U, OMNI_TRIT_CODEC_PROBE_BIT6, true), (uint8_t)OMNI_PACK_8X1_LANES);                    // | || [A.4.1] PK_8X2B ||
  rail_ok = (omni_dual_rail2_encode_i8((int8_t)(-OMNI_DUAL_RAIL2_SIGNED_MAX), &d2) == OMNI_TRIT_OK)                  // | || [A.4.1] RL_2E   ||
      && (omni_dual_rail2_decode_i8(d2, &i8_v) == OMNI_TRIT_OK)                                                      // | || [A.4.1] RL_2D1  ||
      && (i8_v == (int8_t)(-OMNI_DUAL_RAIL2_SIGNED_MAX))                                                             // | || [A.4.1] RL_2D2  ||
      && (omni_dual_rail2_get(d2, 0U) == OMNI_T4_NEG1)                                                               // | || [A.4.1] RL_2G1  ||
      && (omni_dual_rail2_get(d2, 1U) == OMNI_T4_NEG1)                                                               // | || [A.4.1] RL_2G2  ||
      && (omni_dual_rail2_get(d2, (uint8_t)OMNI_DUAL_RAIL2_TRITS) == OMNI_T4_NULL)                                   // | || [A.4.1] RL_2OB  ||
      && (omni_dual_rail4_encode_i8((int8_t)OMNI_DUAL_RAIL4_SIGNED_MAX, &d4) == OMNI_TRIT_OK)                        // | || [A.4.1] RL_4E   ||
      && (omni_dual_rail4_decode_i8(d4, &i8_v) == OMNI_TRIT_OK)                                                      // | || [A.4.1] RL_4D1  ||
      && (i8_v == (int8_t)OMNI_DUAL_RAIL4_SIGNED_MAX)                                                                // | || [A.4.1] RL_4D2  ||
      && (omni_dual_rail4_get(d4, 0U) == OMNI_T4_POS1)                                                               // | || [A.4.1] RL_4G   ||
      && (omni_dual_rail16_encode_i32((int32_t)OMNI_TRIT_CODEC_PROBE_DR16_VAL, &d16)                                 // | || [A.4.1] RL_16E1 ||
          == OMNI_TRIT_OK)                                                                                           // | || [A.4.1] RL_16E2 ||
      && (omni_dual_rail16_decode_i32(d16, &i32_v) == OMNI_TRIT_OK)                                                  // | || [A.4.1] RL_16D1 ||
      && (i32_v == (int32_t)OMNI_TRIT_CODEC_PROBE_DR16_VAL)                                                          // | || [A.4.1] RL_16D2 ||
      && (omni_dual_rail16_get(                                                                                      // | || [A.4.1] RL_16G0 ||
              omni_dual_rail16_make((uint16_t)(1U << OMNI_TRIT_CODEC_PROBE_LANE15), 0U),                             // | || [A.4.1] RL_16G1 ||
              OMNI_TRIT_CODEC_PROBE_LANE15)                                                                          // | || [A.4.1] RL_16G2 ||
          == OMNI_T4_POS1)                                                                                           // | || [A.4.1] RL_16G3 ||
      && (omni_dual_rail64_get(d64, OMNI_TRIT_CODEC_PROBE_LANE63) == OMNI_T4_POS1)                                   // | || [A.4.1] RL_64G1 ||
      && (omni_dual_rail64_get(d64, 0U) == OMNI_T4_NEG1)                                                             // | || [A.4.1] RL_64G2 ||
      && (omni_dual_rail64_get(d64, (uint8_t)OMNI_DUAL_RAIL64_TRITS) == OMNI_T4_NULL)                                // | || [A.4.1] RL_64OB ||
      && (omni_trit_codec_t4_meet(OMNI_TRIT_CODEC_PROCEED, OMNI_TRIT_CODEC_HALT)                                     // | || [A.4.1] RL_MT1A ||
          == OMNI_TRIT_CODEC_HALT)                                                                                   // | || [A.4.1] RL_MT1B ||
      && (omni_trit_codec_t4_meet(OMNI_TRIT_CODEC_AWAIT, OMNI_TRIT_CODEC_ROLLBACK)                                   // | || [A.4.1] RL_MT2A ||
          == OMNI_TRIT_CODEC_ROLLBACK)                                                                               // | || [A.4.1] RL_MT2B ||
      && (omni_trit_codec_protocol_status(&def_c) >= OMNI_TRIT_CODEC_AWAIT)                                          // | || [A.4.1] RL_PS1  ||
      && (omni_trit_codec_protocol_status((const omnicode_trit_codec_cfg_t *)OMNI_NULL)                              // | || [A.4.1] RL_PS2A ||
          == OMNI_TRIT_CODEC_AWAIT);                                                                                 // | || [A.4.1] RL_PS2B ||
  {                                                                                                                  // | || [A.4.1] FG_BLK  ||
    int8_t fn_trits[OMNI_TRIT_FAITHNET_BYTE_TRITS];                                                                  // | || [A.4.1] FG_TR   ||
    char g3[OMNI_TRIT_TRIBBLE3_GLYPH_LEN];                                                                           // | || [A.4.1] FG_G3   ||
    char g5[OMNI_TRIT_TRYTE5_GLYPH_LEN];                                                                             // | || [A.4.1] FG_G5   ||
    uint8_t fn_out = 0U;                                                                                             // | || [A.4.1] FG_BO   ||
    int8_t g3_out = 0;                                                                                               // | || [A.4.1] FG_O3   ||
    int16_t g5_out = 0;                                                                                              // | || [A.4.1] FG_O5   ||
    int64_t d32_out = 0;                                                                                             // | || [A.4.1] FG_O32  ||
    omnicode_dual_rail32_t d32_w;                                                                                    // | || [A.4.1] FG_W32  ||
    rail_ok = rail_ok                                                                                                // | || [A.4.1] FG_CK0  ||
        && (omni_trit_encode_byte_faithnet(OMNI_TRIT_CODEC_PROBE_FNET_BYTE, fn_trits)                                // | || [A.4.1] FG_CK1A ||
            == OMNI_TRIT_OK)                                                                                         // | || [A.4.1] FG_CK1B ||
        && (omni_trit_decode_byte_faithnet(fn_trits, &fn_out) == OMNI_TRIT_OK)                                       // | || [A.4.1] FG_CK2  ||
        && (fn_out == OMNI_TRIT_CODEC_PROBE_FNET_BYTE)                                                               // | || [A.4.1] FG_CK3  ||
        && (omni_tribble3_to_glyphs((int8_t)OMNI_TRIBBLE3_SIGNED_MIN, g3) == OMNI_TRIT_OK)                           // | || [A.4.1] FG_CK4  ||
        && (omni_tribble3_from_glyphs(g3, &g3_out) == OMNI_TRIT_OK)                                                  // | || [A.4.1] FG_CK5  ||
        && (g3_out == (int8_t)OMNI_TRIBBLE3_SIGNED_MIN)                                                              // | || [A.4.1] FG_CK6  ||
        && (omni_tryte5_to_glyphs(OMNI_TRIT_CODEC_PROBE_T5_NEG68, g5) == OMNI_TRIT_OK)                               // | || [A.4.1] FG_CK7  ||
        && (g5[0] == OMNI_TRIT_GLYPH_NEG) && (g5[1] == OMNI_TRIT_GLYPH_ZERO)                                         // | || [A.4.1] FG_CK8  ||
        && (omni_tryte5_from_glyphs(g5, &g5_out) == OMNI_TRIT_OK)                                                    // | || [A.4.1] FG_CK9  ||
        && (g5_out == OMNI_TRIT_CODEC_PROBE_T5_NEG68)                                                                // | || [A.4.1] FG_CK10 ||
        && (omni_dual_rail32_encode_i64(OMNI_TRIT_CODEC_PROBE_DR32_VAL, &d32_w) == OMNI_TRIT_OK)                     // | || [A.4.1] FG_CK11 ||
        && (omni_dual_rail32_decode_i64(d32_w, &d32_out) == OMNI_TRIT_OK)                                            // | || [A.4.1] FG_CK12 ||
        && (d32_out == OMNI_TRIT_CODEC_PROBE_DR32_VAL);                                                              // | || [A.4.1] FG_CK13 ||
  }                                                                                                                  // | || [A.4.1] FG_END  ||
  {                                                                                                                  // | || [A.4.1] GT_BLK  ||
    omnicode_trit_codec_cfg_t *const n_cfg = (omnicode_trit_codec_cfg_t *)OMNI_NULL;                                 // | || [A.4.1] N_CFG   ||
    omnicode_trit_codec_source_t *const n_src = (omnicode_trit_codec_source_t *)OMNI_NULL;                           // | || [A.4.1] N_SRC   ||
    const enum omnicode_trit_codec_status s_nom =                                                                    // | || [A.4.1] RUN_NM1 ||
        omni_trit_codec_triad_gate_core_(&flb_c, OMNI_TRIT_CODEC_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_NM2 ||
    const enum omnicode_trit_codec_status s_nrw =                                                                    // | || [A.4.1] RUN_NW1 ||
        omni_trit_codec_triad_gate_core_(&nrw_c, OMNI_TRIT_CODEC_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_NW2 ||
    const enum omnicode_trit_codec_status s_bad =                                                                    // | || [A.4.1] RUN_BD1 ||
        omni_trit_codec_triad_gate_core_(&bad_c, OMNI_TRIT_CODEC_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_BD2 ||
    const enum omnicode_trit_codec_status s_psn =                                                                    // | || [A.4.1] RUN_PS1 ||
        omni_trit_codec_triad_gate_core_(&psn_c, OMNI_TRIT_CODEC_SRC_DATA, true, n_cfg, n_src);                      // | || [A.4.1] RUN_PS2 ||
    gate_ok = (s_nom == OMNI_TRIT_CODEC_PROCEED) && (s_nrw == OMNI_TRIT_CODEC_AWAIT)                                 // | || [A.4.1] GT_OK1  ||
        && (s_bad == OMNI_TRIT_CODEC_ROLLBACK) && (s_psn == OMNI_TRIT_CODEC_HALT)                                    // | || [A.4.1] GT_OK2  ||
        && (omni_trit_codec_byte_gate_core_(0U, true) == (int)OMNI_TRIT_CODEC_PROCEED)                               // | || [A.4.1] GT_OK3  ||
        && (omni_trit_codec_byte_gate_core_((uint8_t)OMNI_TRYTE5_SENTINEL_MIN, true)                                 // | || [A.4.1] GT_OK4A ||
            == (int)OMNI_TRIT_CODEC_AWAIT)                                                                           // | || [A.4.1] GT_OK4B ||
        && (omni_trit_codec_byte_gate_core_((uint8_t)OMNI_SENTINEL_NULL, true)                                       // | || [A.4.1] GT_OK5A ||
            == (int)OMNI_TRIT_CODEC_ROLLBACK);                                                                       // | || [A.4.1] GT_OK5B ||
  }                                                                                                                  // | || [A.4.1] GT_END  ||
  OMNI_TRIPWIRE_GATE(pack_ok && rail_ok && gate_ok, OMNI_TRIT_CODEC_HALT);                                           // | || [A.4.1] EP_TRP  ||
  return OMNI_TRIT_CODEC_PROCEED;                                                                                  // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: DAR Fault-Localization Map (data/abi/error_codes/trit.toml 0x0287..0x028C) ]------------------------| || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=codec.h:O.3..O.4  | res=R20 | code=T0.F2C.CODEC.ERR_DISARMED_NULL_LOCK | 0xF3       | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=codec.h:B.3..B.4  | res=R10 | code=T0.F2C.CODEC.ERR_SENTINEL_OR_PAD | 0xFB          | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=codec.h:resolve   | res=R15 | code=T0.F2C.CODEC.ERR_RADIX_OVERFLOW | 0xF9           | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=arith+trit+regs   | res=R5  | code=T0.F2C.CODEC.ERR_NULL_OUTPUT_SINK | 0xF4         | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), CPI- Macro clarity (Leaf 0 0x01) & live VALID/SOUND sheet.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) decoupled from Micro -SI request control.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, pure macro_from_ground, upstreams_ready_ & audit_verdict().     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI trit codec control state into its corresponding CPI- clarity signal. */                   // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_cpi_signal                                                     // | || [A.5.1] RET_S2C ||
omni_trit_codec_si_to_cpi(enum omnicode_trit_codec_status st) OMNI_NOEXCEPT {                                        // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_TRIT_CODEC_PROCEED, OMNI_TRIT_CODEC_CPI_CLEAR);                                           // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_TRIT_CODEC_AWAIT) {                                                                                 // | || [A.5.1] S2C_A   ||
    return OMNI_TRIT_CODEC_CPI_CATCH;                                                                                // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_TRIT_CODEC_ROLLBACK, OMNI_TRIT_CODEC_CPI_THROW);                                          // | || [A.5.1] S2C_THW ||
  return OMNI_TRIT_CODEC_CPI_TRIP;                                                                                 // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI trit codec control value. */                        // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [A.5.1] RET_C2S ||
omni_trit_codec_cpi_to_si(enum omnicode_trit_codec_cpi_signal sig) OMNI_NOEXCEPT {                                   // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_TRIT_CODEC_CPI_CLEAR, OMNI_TRIT_CODEC_PROCEED);                                          // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_TRIT_CODEC_CPI_CATCH) {                                                                            // | || [A.5.1] C2S_K   ||
    return OMNI_TRIT_CODEC_AWAIT;                                                                                    // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_TRIT_CODEC_CPI_THROW, OMNI_TRIT_CODEC_ROLLBACK);                                         // | || [A.5.1] C2S_RBK ||
  return OMNI_TRIT_CODEC_HALT;                                                                                     // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_cpi_signal                                                     // | || [A.5.1] RET_MFG ||
omni_trit_codec_macro_from_ground(enum omnicode_trit_codec_status s_ground) OMNI_NOEXCEPT {                          // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_TRIT_CODEC_CFG_INJECTED > 0);                                                          // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_TRIT_CODEC_PROCEED) && injected) {                                                           // | || [A.5.1] MFG_IF  ||
    return OMNI_TRIT_CODEC_CPI_CATCH;                                                                                // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_trit_codec_si_to_cpi(s_ground);                                                                      // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Internal live upstream gate checking prelude (0xFF), codes (0x01) & types.h (0x01) 1x. */                 // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_trit_codec_upstreams_ready_(void) OMNI_NOEXCEPT {                             // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_TRIT_CODEC_UPSTREAM_PRELUDE_MASK)                     // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_TRIT_CODEC_UPSTREAM_CODES_BIT)                            // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_TRIT_TYPES_SEALED != 0U)                                                                    // | || [A.5.1] UPR_5   ||
      && ((uint32_t)OMNI_TRIT_TYPES_BATON_MASK == (uint32_t)OMNI_TRIT_CODEC_UPSTREAM_TYPES_MASK)                     // | || [A.5.1] UPR_6   ||
      && omni_trit_types_is_ready();                                                                               // ==| || [A.5.1] UPR_7   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & Leaf 0 trit/types.h (0x01). */                        // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_cpi_signal                                                     // | || [A.5.1] RET_MAC ||
omni_trit_codec_macro_clarity(void) OMNI_NOEXCEPT {                                                                  // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_trit_codec_upstreams_ready_();                                                             // | || [A.5.1] MAC_UP  ||
  enum omnicode_trit_codec_status s24;                                                                               // | || [A.5.1] MAC_24  ||
  enum omnicode_trit_codec_status s_ground;                                                                          // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_TRIT_CODEC_CPI_TRIP);                                                               // | || [A.5.1] MAC_TRP ||
  s24 = omni_trit_codec_t4_meet(                                                                                     // | || [A.5.1] MAC_C1  ||
      omni_trit_codec_sec2_never_fail(), omni_trit_codec_edge_probe());                                              // | || [A.5.1] MAC_C2  ||
  s_ground = omni_trit_codec_t4_meet(omni_trit_codec_sec1_always_pass(true), s24);                                   // | || [A.5.1] MAC_CGN ||
  return omni_trit_codec_macro_from_ground(s_ground);                                                              // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 trit codec proof sections & Twin-Rail ground via T4 meet-lattice. */                        // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status                                                         // | || [A.5.1] RET_VRD ||
omni_trit_codec_audit_verdict(const omnicode_trit_codec_cfg_t *cfg) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_VRD  ||
  const bool up_ok = omni_trit_codec_upstreams_ready_();                                                             // | || [A.5.1] VRD_UP  ||
  const enum omnicode_trit_codec_status s1 = OMNI_CATCH_OR(                                                          // | || [A.5.1] RUN_S1A ||
      up_ok, omni_trit_codec_sec1_always_pass(true), OMNI_TRIT_CODEC_HALT);                                          // | || [A.5.1] RUN_S1B ||
  const enum omnicode_trit_codec_status s2 = omni_trit_codec_sec2_never_fail();                                      // | || [A.5.1] RUN_S2  ||
  const enum omnicode_trit_codec_status s3 = omni_trit_codec_triad_gate_core_(                                       // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_TRIT_CODEC_SRC_DATA, s2 == OMNI_TRIT_CODEC_PROCEED,                                                  // | || [A.5.1] RUN_S3B ||
      (omnicode_trit_codec_cfg_t *)OMNI_NULL, (omnicode_trit_codec_source_t *)OMNI_NULL);                            // | || [A.5.1] RUN_S3C ||
  const enum omnicode_trit_codec_status s4 = omni_trit_codec_edge_probe();                                           // | || [A.5.1] RUN_S4  ||
  const enum omnicode_trit_codec_cpi_signal macro_cpi = OMNI_CATCH_OR(                                               // | || [A.5.1] VRD_M1  ||
      up_ok,                                                                                                         // | || [A.5.1] VRD_M2  ||
      omni_trit_codec_macro_from_ground(                                                                             // | || [A.5.1] VRD_M3  ||
          omni_trit_codec_t4_meet(s1, omni_trit_codec_t4_meet(s2, s4))),                                             // | || [A.5.1] VRD_M4  ||
      OMNI_TRIT_CODEC_CPI_TRIP);                                                                                     // | || [A.5.1] VRD_M5  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_trit_codec_t4_meet(omni_trit_codec_cpi_to_si(macro_cpi), s3),                                      // | || [A.5.1] MEET_2  ||
      OMNI_TRIT_CODEC_HALT);                                                                                       // ==| || [A.5.1] MEET_3  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every packed byte layout, 3^0..3^26 lookup & dual-rail word codec passes      : || [A.6] HUMAN     ||
// ||   :   round-trip and trap checks before arithmetic or register layers rely on them.                               : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 1 [TRIT] 4x4 bench pinning 9 static asserts, 1 OMNI_TRIPWIRE, : || [A.6] ENGINE    ||
// ||   :   1x sec2 core, Macro CPI- clarity over Leaf 0 (0x01) & DAR_MAP pointers (trit.toml 0x0287..0x028C).          : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=trit | subsystems=4 | archetype=c_header_abi                          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 1 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 closing port (0x02 baton -> 0x03 arith.h). | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Trit Codec Execution & 20B Flight Card | Z=0 EXECUTION ]-----------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures cumulative baton 0x03 passes only after 8 packs, DualRail2..64 & Leaf 0 (0x01) clear.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks Leaf 0 live (covering 0xFF/0x01), runs sec1..sec4 1x & projects pure Macro CPI-.       | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 1 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status omni_trit_codec_flight_card_resolved_(                  // | || [C.1.1] FN_FCR1 ||
    const omnicode_trit_codec_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FCR2 ||
    omnicode_trit_codec_source_t caller_src,                                                                         // | || [C.1.1] FN_FCR2S||
    omnicode_trit_codec_flight_card_t *OMNI_RESTRICT out_card,                                                       // | || [C.1.1] FN_FCR3 ||
    omnicode_trit_codec_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [C.1.1] FN_FCR4 ||
    omnicode_trit_codec_source_t *OMNI_RESTRICT out_src                                                              // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_trit_codec_cfg_t res_cfg = OMNI_TRIT_CODEC_DEFAULT_CFG;                                                   // | || [C.1.1] RES_CF  ||
  omnicode_trit_codec_source_t res_src = OMNI_TRIT_CODEC_SRC_FALLBACK;                                               // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_trit_codec_upstreams_ready_();                                                             // | || [C.1.1] UP_OK   ||
  enum omnicode_trit_codec_status s1;                                                                                // | || [C.1.1] VAR_S1  ||
  enum omnicode_trit_codec_status s2;                                                                                // | || [C.1.1] VAR_S2  ||
  enum omnicode_trit_codec_status s3;                                                                                // | || [C.1.1] VAR_S3  ||
  enum omnicode_trit_codec_status s4;                                                                                // | || [C.1.1] VAR_S4  ||
  enum omnicode_trit_codec_cpi_signal macro_cpi;                                                                     // | || [C.1.1] VAR_MC  ||
  enum omnicode_trit_codec_status macro_st;                                                                          // | || [C.1.1] VAR_MS  ||
  enum omnicode_trit_codec_status final_st;                                                                          // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  uint8_t strict_fl;                                                                                                 // | || [C.1.1] VAR_SF  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_trit_codec_sec1_always_pass(true), OMNI_TRIT_CODEC_HALT);                           // | || [C.1.1] RUN_S1  ||
  s2 = omni_trit_codec_sec2_never_fail();                                                                            // | || [C.1.1] RUN_S2  ||
  s3 = omni_trit_codec_triad_gate_core_(                                                                             // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_TRIT_CODEC_PROCEED, &res_cfg, &res_src);                                           // | || [C.1.1] RUN_S3B ||
  s4 = omni_trit_codec_edge_probe();                                                                                 // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_trit_codec_macro_from_ground(                                                                             // | || [C.1.1] RUN_MC3 ||
          omni_trit_codec_t4_meet(s1, omni_trit_codec_t4_meet(s2, s4))),                                             // | || [C.1.1] RUN_MC4 ||
      OMNI_TRIT_CODEC_CPI_TRIP);                                                                                     // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_trit_codec_cpi_to_si(macro_cpi);                                                                   // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(                                                                                          // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_trit_codec_t4_meet(macro_st, s3), OMNI_TRIT_CODEC_HALT);                                           // | || [C.1.1] TWIN_M2 ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_trit_codec_t4_meet(final_st, OMNI_TRIT_CODEC_ROLLBACK);                                              // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_TRIT_CODEC_AWAIT)) {                                                                // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_TRIT_CODEC_CUMULATIVE_MASK;                                                           // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  strict_fl = (uint8_t)(                                                                                             // | || [C.1.1] ST_SF0  ||
      ((unsigned int)res_cfg.strict_word27_pad << (unsigned int)OMNI_TRIT_TYPES_RAIL_SHIFT)                          // | || [C.1.1] ST_SF1  ||
      | (unsigned int)res_cfg.strict_tryte5_sentinel);                                                               // | || [C.1.1] ST_SF2  ||
  out_card->interface_rev = (uint32_t)OMNI_TRIT_CODEC_INTERFACE_REV;                                                 // | || [C.1.1] ST_REV  ||
  out_card->pow3_entries = (uint16_t)OMNI_TRIT_POW3_TABLE_LEN;                                                       // | || [C.1.1] ST_P3   ||
  out_card->pack_modes = (uint8_t)OMNI_TRIT_PACK_MODE_COUNT;                                                         // | || [C.1.1] ST_PK8  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->strict_flags = strict_fl;                                                                                // | || [C.1.1] ST_SFL  ||
  out_card->upstream_mask = (uint8_t)OMNI_TRIT_TYPES_BATON_MASK;                                                     // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate Leaf 1 20B Flight Card with explicit 2-bit caller provenance. */                                 // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status omni_trit_codec_flight_card_from(                       // | || [C.1.1] FN_FCF1 ||
    const omnicode_trit_codec_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FCF2 ||
    omnicode_trit_codec_source_t caller_src,                                                                         // | || [C.1.1] FN_FCF3 ||
    omnicode_trit_codec_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_trit_codec_flight_card_resolved_(cfg, caller_src, out_card,                                            // | || [C.1.1] FCF_DL1 ||
      (omnicode_trit_codec_cfg_t *)OMNI_NULL, (omnicode_trit_codec_source_t *)OMNI_NULL);                          // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 1 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x01 upstream. */                 // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status omni_trit_codec_flight_card(                            // | || [C.1.1] FN_FC1  ||
    const omnicode_trit_codec_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FC2  ||
    omnicode_trit_codec_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_trit_codec_flight_card_from(cfg, OMNI_TRIT_CODEC_SRC_DATA, out_card);                                // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_trit_codec_status omni_trit_codec_execute_from(                           // | || [C.1.1] FN_EF1  ||
    const omnicode_trit_codec_cfg_t *cfg,                                                                            // | || [C.1.1] FN_EF2  ||
    omnicode_trit_codec_source_t caller_src,                                                                         // | || [C.1.1] FN_EF2S ||
    omnicode_trit_codec_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [C.1.1] FN_EF3  ||
    omnicode_trit_codec_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_EF4  ||
    omnicode_trit_codec_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_trit_codec_flight_card_t card;                                                                            // | || [C.1.1] EX_CRD  ||
  omnicode_trit_codec_cfg_t res_cfg = OMNI_TRIT_CODEC_DEFAULT_CFG;                                                   // | || [C.1.1] EX_RCF  ||
  omnicode_trit_codec_source_t res_src = OMNI_TRIT_CODEC_SRC_FALLBACK;                                               // | || [C.1.1] EX_RSR  ||
  const enum omnicode_trit_codec_status card_st =                                                                    // | || [C.1.1] EX_BL1  ||
      omni_trit_codec_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                             // | || [C.1.1] EX_BL2  ||
  enum omnicode_trit_codec_status final_st;                                                                          // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_TRIT_CODEC_HALT);                                           // | || [C.1.1] EX_WHL  ||
    final_st = omni_trit_codec_t4_meet(card_st, OMNI_TRIT_CODEC_ROLLBACK);                                           // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_TRIT_CODEC_HALT, OMNI_TRIT_CODEC_ROLLBACK);                                                   // | || [C.1.1] EX_NM2  ||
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
OMNI_NODISCARD static inline enum omnicode_trit_codec_status omni_trit_codec_execute(                                // | || [C.1.1] FN_EX1  ||
    const omnicode_trit_codec_cfg_t *cfg,                                                                            // | || [C.1.1] FN_EX2  ||
    omnicode_trit_codec_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [C.1.1] FN_EX3  ||
    omnicode_trit_codec_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_EX4  ||
    omnicode_trit_codec_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_trit_codec_execute_from(                                                                               // | || [C.1.1] EX_DL1  ||
      cfg, OMNI_TRIT_CODEC_SRC_DATA, out_cfg, out_src, out_card);                                                  // ==| || [C.1.1] EX_DL2  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 1 Flight Card commits baton 0x03 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_trit_codec_is_ready(void) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_RDY  ||
  const omnicode_trit_codec_cfg_t act_cfg = OMNI_TRIT_CODEC_DEFAULT_CFG;                                             // | || [C.1.1] RDY_CF  ||
  omnicode_trit_codec_flight_card_t card;                                                                            // | || [C.1.1] RDY_CD  ||
  const enum omnicode_trit_codec_status st = omni_trit_codec_flight_card(&act_cfg, &card);                           // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_TRIT_CODEC_AWAIT)                                                                               // | || [C.1.1] RDY_OK1 ||
      && (card.pow3_entries == (uint16_t)OMNI_TRIT_POW3_TABLE_LEN)                                                   // | || [C.1.1] RDY_OK2 ||
      && (card.pack_modes == (uint8_t)OMNI_TRIT_PACK_MODE_COUNT)                                                     // | || [C.1.1] RDY_OK3 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK4 ||
      && (card.baton_mask == (uint8_t)OMNI_TRIT_CODEC_CUMULATIVE_MASK);                                            // ==| || [C.1.1] RDY_OK5 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 1 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 8 packs, 27 pow3 & 0x01 ok; baton 0x03 )    | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, narrowed or sentinel ctrl; b=0x03 )   | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, corridor, >=243 or ovf; b=0 )   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> NULL_LOCK off, 0xF3/void or Leaf 0 0x01 upstream breach )  | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives arith.h, trit.h, registers & ASM TUs verifiable codec identity and clean C++ closure.         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[arith.h, trit.h, registers/, trit/codec.rs]         | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2C Leaf 1 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_TRIT_CODEC_HEADER_ID "omnicode.track0.bedrock.trit.codec.h"                                             // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2C Leaf 1 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_TRIT_CODEC_SEALED OMNI_U_CONST(1)                                                                     // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x03 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   :   Note: Policy/execute sinks stay zero-mutated on fault; lane-level decode ops propagate 11=NULL poison.      : || [C.4] LAW_3     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all 8 byte-pack layouts, 3^0..3^26 lookup, and     : || [C.5] HUMAN     ||
// ||   :   DualRail2..64 codecs convert cleanly without trap leaks before passing baton 0x03 to arith.h & registers.   : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Leaf 0 (0x01) readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly ahead of trit/arith.h.   : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, 8 packs, DualRail2..64 & 0x01 ok, baton 0x03 out. : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, narrowed or ctrl byte rests cleanly.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, corridor, >=243, ovf or null sink refused. : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; NULL_LOCK off, 0xF3/void or Leaf 0 0x01 upstream breach locked.  : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Romans 13:9 (open:WEB) [C116.95[0-00+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "...are all summed up in this saying, namely, You shall love your neighbor as yourself."                    : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_TRIT_CODEC_H */
