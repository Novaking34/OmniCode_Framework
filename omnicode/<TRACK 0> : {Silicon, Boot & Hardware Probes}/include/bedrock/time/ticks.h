// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2E Leaf 0 Ticks & Chronos | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 128b mul_div, @-6 delta, chronos & laws. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 0 ticks.h brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/time/ticks.h                       | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.time.ticks.h                                                             | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2E Leaf 0 (Monotonic 128b Scaling, @-6 Delta, Chronos & 9 Lenses ABI)    | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_time_leaf_0                                                              | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-18                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-18                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 2E Time Substrate (Limb 0x0010, Monotonic Tick & Chronos Layer)           | || [M.4] SYSTEM    ||
// || | @role          Exact 32b-Limb 128b mul_div, @-6 Monotonic Delta, 24B Chronos Projection, Horizon & 9 Lenses     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2E Leaf 0 Foundation)                   | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_i128 | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) 64-step 128b division, O(1) delta/chronos/lens, 24B chronos + 8B cfg + 20B Flight Card PODs | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_ticks_chronos | asm_safe                                            | || [EXT] FORMAT    ||
// || | @width_ladder  32b limb -> 64x64->128b product -> 64b quotient | kHz [1..10M] -> ns/us/ms | 3x3 = 9 lenses      | || [EXT] LADDER    ||
// || | @envelope      ZERO_FLOAT | kHz [1..10000000] | MODE=0x08..0x0F | BATON=0x01/0x01 | errors 0x0601..0x0606       | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:time_ticks subsystems:3 class:c_header floor:2 leaf:0                   | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, codes.h | out: time/calendar.h (0x03), pacer.h (0x07), time.h, registers(@-6)     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero float/double & zero __int128: portable 32-bit-limb 64x64->128b math + 65th-bit div loop. | || [M.6] INVAR 2   ||
// || |                3. Fail-closed on disarmed MONO_LOCK, void rev, zero den, hi>=den, backwards tick & null sinks.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 39:4                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "LORD, make me to know mine end, and the measure of my days, what it is: that I may know how frail I am."   : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Psalms 22:2                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "My God, I cry in the daytime, but you don't answer; in the night season, and am not silent."               : || [Z:-1] LIGHT    ||
// ||   : @principle     Measure every hardware tick monotonically without float drift or silent 64-bit overflow        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b00c96728c9ded347e90b2e3:5040b890b9e8ea87167ff4f9db9b3f5251e835c8460f3417      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Turns raw hardware tick counts into exact nanoseconds, microseconds, or milliseconds : || [M.8] HUMAN     ||
// ||   :     using pure whole-number math, catches backwards clock jumps, and keeps past/present/future clearly apart. : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2E Leaf 0 (0x01, Limb 0x0010) implementing portable      : || [M.8] ENGINE    ||
// ||   :     32b-limb 128b mul_div, @-6 monotonic delta, 24B <chronos>, [0..now] horizon, 9 lenses & 0x0601..0606.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, zero-float 128b tick scaling, <chronos> separation & V2 seal locked; yielding Static X -> Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Ticks Intake, Clamps & PODs       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2E Leaf 0 Ticks Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2E Leaf 0 foundation.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A Intake & Extern-C : Includes bedrock/prelude.h + sentinels/codes.h & opens extern "C".    | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Limb 0x0010, kHz clamps, mode bits, 0x01 baton & fault probes. | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 2 clamped valves & 24B chronos + 8B/20B Flight Card PODs.| || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience ticks model + verified class=c_header intake posture.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2E Leaf 0 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across calendar.h/pacer.h/time.h while anchoring clangd to one ticks root.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_TIME_TICKS_H outside !__ASSEMBLER__ for full GAS .S parity.           | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2E Leaf 0 monotonic ticks, 128b mul_div & chronos ABI. */                             // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_TIME_TICKS_H                                                                         // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_TIME_TICKS_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes Intake & Extern-C Guard | Z=0 FIREWALL ]-------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 bedrock/prelude.h and Floor 2A sentinels/codes.h & opens extern "C".                  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 0 -> Floor 2A/0) and keeps GAS assembly builds 100% pure.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes both ASM-safe bases before !__ASSEMBLER__ so ASM inherits Rev 5, Limb 0x0010 & 0x01 baton. | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, kHz Rails, Mode, Baton & Fault-Probe Axioms | Z=0 AXIOMS ]-----------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, Limb 0x0010, SI time ratios, kHz clamps, mode bits, 0x01 baton & golden/fault tokens.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across Block 3..5 128b math, chronos projection, PODs & negative probes.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 0 constants; O.3.2 mirrors axioms as hoverable enums, 64b consts & probes. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Limb, SI Ratio, kHz Clamp, Mode & Baton Pins ]------------------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2E Leaf 0 ticks ABI interface revision pin (Rev 5). */                                    // | || [O.3.1] DOC_REV ||
#define OMNI_TICKS_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] REV=5     ||
#ifndef OMNI_TIME_INTERFACE_REV                                                                                      // | || [O.3.1] TRV_IF  ||
/** @brief Canonical Track 0 Floor 2E time interface revision pinned to Rev 5 (5). */                                // | || [O.3.1] DOC_TRV ||
#define OMNI_TIME_INTERFACE_REV OMNI_U_CONST(5)                                                                    // ==| || [PIN] TREV=5    ||
#endif /* OMNI_TIME_INTERFACE_REV */                                                                                 // | || [O.3.1] TRV_END ||
#if (OMNI_TIME_INTERFACE_REV != OMNI_TICKS_INTERFACE_REV)                                                            // | || [O.3.1] CLM_TRV ||
#error "O.3 OMNI_TIME_INTERFACE_REV diverged from OMNI_TICKS_INTERFACE_REV (5)"                                      // | || [O.3.1] ERR_TRV ||
#endif                                                                                                               // | || [O.3.1] END_TRV ||
#ifndef OMNI_TIME_BEDROCK_LIMB_BIT                                                                                   // | || [O.3.1] LMB_IF  ||
/** @brief Future Bedrock Bit 4 limb assignment for Floor 2E time/ (0x0010, Wave D mount). */                        // | || [O.3.1] DOC_LMB ||
#define OMNI_TIME_BEDROCK_LIMB_BIT OMNI_U_CONST(0x0010)                                                            // ==| || [PIN] LIMB_10   ||
#endif /* OMNI_TIME_BEDROCK_LIMB_BIT */                                                                              // | || [O.3.1] LMB_END ||
/** @brief Nanoseconds per SI second (1,000,000,000). */                                                             // | || [O.3.1] DOC_NSS ||
#define OMNI_TICKS_NS_PER_SEC OMNI_U_CONST(1000000000)                                                             // ==| || [PIN] NS_SEC    ||
/** @brief Nanoseconds per millisecond (1,000,000). */                                                               // | || [O.3.1] DOC_NSM ||
#define OMNI_TICKS_NS_PER_MS OMNI_U_CONST(1000000)                                                                 // ==| || [PIN] NS_MS     ||
/** @brief Nanoseconds per microsecond (1,000). */                                                                   // | || [O.3.1] DOC_NSU ||
#define OMNI_TICKS_NS_PER_US OMNI_U_CONST(1000)                                                                      // | || [PIN] NS_US     ||
/** @brief Microseconds per second (1,000,000). */                                                                   // | || [O.3.1] DOC_USS ||
#define OMNI_TICKS_US_PER_SEC OMNI_U_CONST(1000000)                                                                  // | || [PIN] US_SEC    ||
/** @brief Immutable minimum nominal tick frequency clamp (1 kHz). */                                                // | || [O.3.1] DOC_KMN ||
#define OMNI_TICKS_KHZ_MIN_ABS OMNI_U_CONST(1)                                                                       // | || [PIN] KMN=1     ||
/** @brief Quarantined default nominal tick frequency (1,000,000 kHz = 1 GHz = 1 ns/tick). */                        // | || [O.3.1] DOC_KDF ||
#define OMNI_TICKS_KHZ_DEFAULT_ABS OMNI_U_CONST(1000000)                                                             // | || [PIN] KDF=1M    ||
/** @brief Immutable maximum nominal tick frequency clamp (10,000,000 kHz = 10 GHz). */                              // | || [O.3.1] DOC_KMX ||
#define OMNI_TICKS_KHZ_MAX_ABS OMNI_U_CONST(10000000)                                                                // | || [PIN] KMX=10M   ||
/** @brief Portable limb width for zero-__int128 64x64->128b multiply (32 bits). */                                  // | || [O.3.1] DOC_L32 ||
#define OMNI_TICKS_LIMB_BITS OMNI_U_CONST(32)                                                                        // | || [PIN] LIMB=32   ||
/** @brief Full intermediate product width for exact rational tick scaling (128 bits). */                            // | || [O.3.1] DOC_P12 ||
#define OMNI_TICKS_PROD_BITS OMNI_U_CONST(128)                                                                       // | || [PIN] PROD=128  ||
/** @brief Total 3x3 Temporal Lens coordinates (FROM {-1,0,+1} x AT {-1,0,+1} = 9). */                               // | || [O.3.1] DOC_LN9 ||
#define OMNI_TICKS_LENS_COUNT OMNI_U_CONST(9)                                                                        // | || [PIN] LENS=9    ||
/** @brief Dedicated Floor 3 CSR clock slot (@-6 yourself/clock). */                                                 // | || [O.3.1] DOC_CSR ||
#define OMNI_TICKS_CSR_CLOCK_SLOT (-6)                                                                               // | || [PIN] CSR_M6    ||
/** @brief Floor 4A HAL monotonic clock capability bit (0x0001). */                                                  // | || [O.3.1] DOC_CAP ||
#define OMNI_TICKS_HAL_CAP_MONOTONIC OMNI_U_CONST(0x0001)                                                            // | || [PIN] CAP_01    ||
/** @brief Mode lane bit 0: 128b mul_div & tick<->ns/us/ms scaling active (0x01). */                                 // | || [O.3.1] DOC_M0  ||
#define OMNI_TICKS_MODE_SCALE OMNI_U_CONST(0x01)                                                                     // | || [PIN] MODE_SCL  ||
/** @brief Mode lane bit 1: @-6 monotonic checked delta guard active (0x02). */                                      // | || [O.3.1] DOC_M1  ||
#define OMNI_TICKS_MODE_DELTA OMNI_U_CONST(0x02)                                                                     // | || [PIN] MODE_DLT  ||
/** @brief Mode lane bit 2: 24B <chronos>, [0..now] horizon & 9 temporal lenses active (0x04). */                    // | || [O.3.1] DOC_M2  ||
#define OMNI_TICKS_MODE_CHRONOS OMNI_U_CONST(0x04)                                                                   // | || [PIN] MODE_CHR  ||
/** @brief Mode lane bit 3: mandatory MONO_LOCK & zero-denom trap armed (0x08). */                                   // | || [O.3.1] DOC_M3  ||
#define OMNI_TICKS_MODE_MONO_LOCK OMNI_U_CONST(0x08)                                                               // ==| || [PIN] MONO_LCK  ||
/** @brief Full 4-lane Leaf 0 ticks mode mask (0x0F). */                                                             // | || [O.3.1] DOC_MAL ||
#define OMNI_TICKS_MODE_ALL OMNI_U_CONST(0x0F)                                                                     // ==| || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_TICKS_MODE_ALL (4). */                                           // | || [O.3.1] DOC_MCT ||
#define OMNI_TICKS_MODE_COUNT OMNI_U_CONST(4)                                                                        // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_TICKS_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                          // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 2A Leaf 0 sentinels/codes.h baton bit (0x01). */                                  // | || [O.3.1] DOC_UP2 ||
#define OMNI_TICKS_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                             // | || [PIN] UP_CDS_01 ||
/** @brief Floor 2E Leaf 0 own DAG bit (0x01 = ticks.h). */                                                          // | || [O.3.1] DOC_LBT ||
#define OMNI_TICKS_LEAF_BIT OMNI_U_CONST(0x01)                                                                       // | || [PIN] LEAF_01   ||
/** @brief Floor 2E Leaf 0 baton bit handed forward to calendar.h, pacer.h & time.h (0x01). */                       // | || [O.3.1] DOC_BTB ||
#define OMNI_TICKS_BATON_BIT OMNI_TICKS_LEAF_BIT                                                                   // ==| || [PIN] BATON_01  ||
/** @brief Cumulative Floor 2E mask through Leaf 0 (ticks = 0x01). */                                                // | || [O.3.1] DOC_CMK ||
#define OMNI_TICKS_CUMULATIVE_MASK OMNI_U_CONST(0x01)                                                              // ==| || [PIN] CUMUL_01  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x01). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_TICKS_BATON_MASK OMNI_TICKS_CUMULATIVE_MASK                                                             // | || [PIN] BMASK_01  ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_ticks_cfg_t POD (8 B, 0 pad). */                                   // | || [O.3.1] DOC_CFB ||
#define OMNI_TICKS_CFG_BYTES OMNI_U_CONST(8)                                                                         // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Layer-2 omnicode_chronos_clock_t POD (24 B, 0 pad). */                             // | || [O.3.1] DOC_CHB ||
#define OMNI_TICKS_CHRONOS_BYTES OMNI_U_CONST(24)                                                                    // | || [PIN] CHRN_24B  ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_ticks_flight_card_t POD (20 B, 0 pad). */                          // | || [O.3.1] DOC_FCB ||
#define OMNI_TICKS_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 64-Bit Constants, Horizon & Fault Probes (!__ASSEMBLER__) ]--------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2E Leaf 0 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_ticks_axioms {                                                                                         // | || [O.3.2] EN_AX   ||
  OMNI_TICKS_AXIOM_REV = 5,          /**< Immutable Rev 5 Leaf 0 ABI version pin. */                                 // | || [AX] REV=5      ||
  OMNI_TICKS_AXIOM_CFG_BYTES = 8,    /**< Fixed 8-byte Leaf 0 policy POD size. */                                    // | || [AX] CFG=8      ||
  OMNI_TICKS_AXIOM_CHRONOS_BYTES = 24, /**< Fixed 24-byte <chronos> clock POD size. */                               // | || [AX] CHRN=24    ||
  OMNI_TICKS_AXIOM_FC_BYTES = 20,    /**< Fixed 20-byte Leaf 0 Flight Card size. */                                  // | || [AX] FC=20      ||
  OMNI_TICKS_AXIOM_KHZ_MIN = 1,      /**< Immutable lower kHz clamp (1 kHz). */                                      // | || [AX] KMN=1      ||
  OMNI_TICKS_AXIOM_BATON = 0x01,     /**< Floor 2E Leaf 0 own baton bit (0x01). */                                   // | || [AX] BATON=0X01 ||
  OMNI_TICKS_AXIOM_CUMUL = 0x01,     /**< Cumulative Floor 2E mask (0x01). */                                        // | || [AX] CUMUL=0X01 ||
  OMNI_TICKS_HORIZON_PAST = -1,      /**< Replayable past coordinate (< now). */                                     // | || [AX] HOR_PAST   ||
  OMNI_TICKS_HORIZON_PRESENT = 0,    /**< Live present coordinate (== now). */                                       // | || [AX] HOR_PRES   ||
  OMNI_TICKS_HORIZON_UNBORN = 1      /**< Unborn future horizon (> now, barred from =). */                           // | || [AX] HOR_UNBN   ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Low 32-bit mask (0xFFFFFFFF) for portable 32-bit-limb 64x64->128b arithmetic. */                          // | || [O.3.2] DOC_M32 ||
#define OMNI_TICKS_MASK_LOW32 ((uint64_t)0xFFFFFFFFULL)                                                              // | || [PIN] LO_32     ||
/** @brief Signed 64-bit positive maximum (INT64_MAX) for overflow-free chronos projection. */                       // | || [O.3.2] DOC_I6M ||
#define OMNI_TICKS_I64_MAX_U64 ((uint64_t)0x7FFFFFFFFFFFFFFFULL)                                                     // | || [PIN] I64_MAX   ||
/** @brief Chronos clock flag bit 0: backing hardware counter is strictly monotonic (0x0001). */                     // | || [O.3.2] DOC_CF0 ||
#define OMNI_TICKS_CHRONOS_FLAG_MONOTONIC ((uint16_t)OMNI_U_CONST(0x0001))                                           // | || [PIN] CF_MONO   ||
/** @brief Chronos clock flag bit 1: world_offset_ns is anchored to UTC/RTC epoch (0x0002). */                       // | || [O.3.2] DOC_CF1 ||
#define OMNI_TICKS_CHRONOS_FLAG_OFFSET_VALID ((uint16_t)OMNI_U_CONST(0x0002))                                        // | || [PIN] CF_OFF    ||
/** @brief Void 16-bit revision poison sentinel (0xFFFF) tripping NULL:HALT (0x0601). */                             // | || [O.3.2] DOC_V16 ||
#define OMNI_TICKS_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                       // | || [PIN] VOID_16   ||
/** @brief Void zero revision probe (0) tripping NULL:HALT (0x0601). */                                              // | || [O.3.2] DOC_V0  ||
#define OMNI_TICKS_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                             // | || [PIN] VOID_0    ||
/** @brief Stale Rev 4 probe verifying -1:ROLLBACK on revision skew (0x0605). */                                     // | || [O.3.2] DOC_ST4 ||
#define OMNI_TICKS_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_R4  ||
/** @brief Disarmed MONO_LOCK mode mask (0x07) proving fail-closed NULL:HALT (0x0602). */                            // | || [O.3.2] DOC_BNL ||
#define OMNI_TICKS_POISON_NO_MONO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                 // | || [PIN] NO_ML_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits (0x0605). */                             // | || [O.3.2] DOC_BMH ||
#define OMNI_TICKS_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                    // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = SCALE|DELTA|MONO_LOCK) -> 0:AWAIT (0x0606). */                           // | || [O.3.2] DOC_NRW ||
#define OMNI_TICKS_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                       // | || [PIN] NRW_0B    ||
/** @brief Zero kHz probe (0 < 1) proving -1:ROLLBACK (0x0603). */                                                   // | || [O.3.2] DOC_KLO ||
#define OMNI_TICKS_OOB_KHZ_LOW ((uint32_t)OMNI_U_CONST(0))                                                           // | || [PIN] OOB_K0    ||
/** @brief Oversized kHz probe (10,000,001 > 10M) proving -1:ROLLBACK (0x0603). */                                   // | || [O.3.2] DOC_KHI ||
#define OMNI_TICKS_OOB_KHZ_HIGH ((uint32_t)10000001UL)                                                               // | || [PIN] OOB_KHI   ||
/** @brief Canary 32-bit tag (0xFA015EEDUL) proving zero mutation on faulted cfg sinks. */                           // | || [O.3.2] DOC_C32 ||
#define OMNI_TICKS_CANARY_U32 ((uint32_t)0xFA015EEDUL)                                                               // | || [PIN] CANARY32  ||
/** @brief Canary 64-bit tag proving zero mutation on faulted mul_div / delta sinks. */                              // | || [O.3.2] DOC_C64 ||
#define OMNI_TICKS_CANARY_U64 ((uint64_t)0xCAFE5EED12345678ULL)                                                      // | || [PIN] CANARY64  ||
/** @brief Golden mul_div large input (10^12) overflowing naive 64b multiply (time.toml). */                         // | || [O.3.2] DOC_GV1 ||
#define OMNI_TICKS_VEC_BIG_VAL ((uint64_t)1000000000000ULL)                                                          // | || [PIN] VEC_VAL   ||
/** @brief Golden mul_div multiplier (10^9) matching time.toml [golden_vectors]. */                                  // | || [O.3.2] DOC_GV2 ||
#define OMNI_TICKS_VEC_BIG_NUM ((uint64_t)1000000000ULL)                                                             // | || [PIN] VEC_NUM   ||
/** @brief Golden mul_div divisor (10^9) matching time.toml [golden_vectors]. */                                     // | || [O.3.2] DOC_GV3 ||
#define OMNI_TICKS_VEC_BIG_DEN ((uint64_t)1000000000ULL)                                                             // | || [PIN] VEC_DEN   ||
/** @brief Bit-width and lens-grid constants hoisted out of Block 3 (zero magic literals). */                        // | || [O.3.2] DOC_BW  ||
#define OMNI_TICKS_WORD_BITS 64U                                                                                     // | || [PIN] WORD_64   ||
#define OMNI_TICKS_WORD_MSB 63U                                                                                      // | || [PIN] MSB_63    ||
#define OMNI_TICKS_LENS_STRIDE 3                                                                                     // | || [PIN] LENS_3    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Ticks Policy Clamps & 24B/8B/20B Twin-Rail PODs | Z=0 FALLBACK ]--------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 2 Leaf 0 valves & defines 24B chronos + 8B/20B Flight Card PODs.| || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask & nominal_khz tunable inside O.3 walls with 100% C/Rust ABI parity.                 | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps mode/kHz; O.4.3 emits enums, 24B chronos & 8B/20B cards.          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 0 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_TICKS_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TICKS_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_TICKS_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2E Leaf 0 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_TICKS_HAS_GEN_CONFIG                                                        // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_TICKS_DEF_MODE_MASK) && defined(OMNI_TICKS_DEF_MODE_HEX)                                           // | || [O.4.1] BR_HEX  ||
/** @brief Bridge generated bedrock_config.gen.h OMNI_TICKS_DEF_MODE_HEX to mode mask valve. */                      // | || [O.4.1] DOC_BHX ||
#define OMNI_TICKS_DEF_MODE_MASK OMNI_TICKS_DEF_MODE_HEX                                                             // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if !defined(OMNI_TICKS_DEF_MODE_MASK) && defined(OMNI_TICKS_DEF_MODE)                                               // | || [O.4.1] BR_MOD  ||
/** @brief Bridge CLI short-form OMNI_TICKS_DEF_MODE into DEF_MODE_MASK valve. */                                    // | || [O.4.1] DOC_BRM ||
#define OMNI_TICKS_DEF_MODE_MASK OMNI_TICKS_DEF_MODE                                                                 // | || [O.4.1] SET_BRM ||
#endif                                                                                                               // | || [O.4.1] END_BRM ||
#if (OMNI_TICKS_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_TICKS_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_TICKS_DEF_MODE_MASK) || defined(OMNI_TICKS_NOMINAL_KHZ)                                           // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or NOMINAL_KHZ override was set. */                      // | || [O.4.1] DOC_IN2 ||
#define OMNI_TICKS_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 ticks fallback defaults apply. */                      // | || [O.4.1] DOC_IN0 ||
#define OMNI_TICKS_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Ticks Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_TICKS_DEF_MODE_MASK                                                                                     // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 0 mode mask (default 0x0F; bit 3 MONO_LOCK mandatory). */                        // | || [O.4.2] DOC_MOD ||
#define OMNI_TICKS_DEF_MODE_MASK OMNI_TICKS_MODE_ALL                                                                 // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_TICKS_DEF_MODE_MASK */                                                                                // | || [O.4.2] END_MOD ||
#ifndef OMNI_TICKS_NOMINAL_KHZ                                                                                       // | || [O.4.2] IF_KHZ  ||
/** @brief Quarantined nominal hardware tick rate (default 1,000,000 kHz, clamped [1..10M]). */                      // | || [O.4.2] DOC_KHZ ||
#define OMNI_TICKS_NOMINAL_KHZ OMNI_TICKS_KHZ_DEFAULT_ABS                                                            // | || [DFLT] KHZ=1M   ||
#endif /* OMNI_TICKS_NOMINAL_KHZ */                                                                                  // | || [O.4.2] END_KHZ ||
#if (OMNI_TICKS_DEF_MODE_MASK > OMNI_TICKS_MODE_ALL)                                                                 // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_TICKS_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                              // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_TICKS_DEF_MODE_MASK & OMNI_TICKS_MODE_MONO_LOCK) != OMNI_TICKS_MODE_MONO_LOCK)                            // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_TICKS_DEF_MODE_MASK disarmed mandatory bit 3 OMNI_TICKS_MODE_MONO_LOCK (0x08)"                      // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_TICKS_NOMINAL_KHZ < OMNI_TICKS_KHZ_MIN_ABS)                                                                // | || [O.4.2] CLM_KLO ||
#error "O.4 OMNI_TICKS_NOMINAL_KHZ fell below O.3 floor (1 kHz)"                                                     // | || [O.4.2] ERR_KLO ||
#endif                                                                                                               // | || [O.4.2] END_CKL ||
#if (OMNI_TICKS_NOMINAL_KHZ > OMNI_TICKS_KHZ_MAX_ABS)                                                                // | || [O.4.2] CLM_KHI ||
#error "O.4 OMNI_TICKS_NOMINAL_KHZ exceeded O.3 ceiling (10,000,000 kHz)"                                            // | || [O.4.2] ERR_KHI ||
#endif                                                                                                               // | || [O.4.2] END_CKH ||
// || | ---[ O.4.3: Twin-Rail Enums, 24B Chronos POD, 8B/20B Flight Card & Provenance Helpers ]-----------------------  | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_ticks_source OMNI_ENUM_U32 {                                                                   // | || [O.4.3] SRC_ENM ||
  OMNI_TICKS_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                    // | || [O.4.3] SRC_FLB ||
  OMNI_TICKS_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                                // | || [O.4.3] SRC_CFG ||
  OMNI_TICKS_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                     // | || [O.4.3] SRC_DAT ||
  OMNI_TICKS_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                    // | || [O.4.3] SRC_CFD ||
} omnicode_ticks_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI status for Floor 2E Leaf 0 ticks resolution & math (+1/0/-1/-2). */                        // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_ticks_status {                                                                                 // | || [O.4.3] ST_ENUM ||
  OMNI_TICKS_PROCEED = 1,   /**< +1:PROCEED: full 0x0F mode, valid kHz/math & Rev 5 ok. */                           // | || [+1] PROCEED    ||
  OMNI_TICKS_AWAIT = 0,     /**< 0:AWAIT: fallback or narrowed mode holding calmly (0x0606). */                      // | || [0] AWAIT       ||
  OMNI_TICKS_ROLLBACK = -1, /**< -1:ROLLBACK: zero den, overflow, backwards tick or stale rev. */                    // | || [-1] ROLLBACK   ||
  OMNI_TICKS_HALT = -2      /**< NULL:HALT (-2): disarmed MONO_LOCK, void rev or upstream breach. */                 // | || [NULL] HALT     ||
} omnicode_ticks_status_t;                                                                                           // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_ticks_cpi_signal {                                                                             // | || [O.4.3] CPI_ENM ||
  OMNI_TICKS_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Floor 2E Leaf 0 ticks ground clear. */                      // | || [+1] CPI_CLEAR  ||
  OMNI_TICKS_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected config or narrowed lanes. */                   // | || [0] CPI_CATCH   ||
  OMNI_TICKS_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on math/rev/backwards fault. */                  // | || [-1] CPI_THROW  ||
  OMNI_TICKS_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on void/MONO_LOCK breach. */                  // | || [NULL] CPI_TRIP ||
} omnicode_ticks_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/** @brief Stack-only 24B Layer-2 <chronos> clock: local ticks + world offset (0 pad). */                            // | || [O.4.3] DOC_CHR ||
typedef struct omnicode_chronos_clock {                                                                              // | || [O.4.3] CHR_STR ||
  uint64_t local_tick;      /**< Strictly monotonic local counter (bytes 0..7). */                                   // | || [POD] LOC_TCK   ||
  int64_t world_offset_ns;  /**< Signed UTC/world anchor offset in ns (bytes 8..15). */                              // | || [POD] WLD_OFF   ||
  uint32_t tick_khz;        /**< Backing tick rate in [1..10000000] kHz (bytes 16..19). */                           // | || [POD] TCK_KHZ   ||
  uint16_t flags;           /**< Chronos bitflags (MONOTONIC=0x01, OFFSET_VALID=0x02, 20..21). */                    // | || [POD] CHR_FLG   ||
  uint16_t reserved_zero;   /**< Zero-initialized ABI pad word (must stay 0, bytes 22..23). */                       // | || [POD] CHR_ZRO   ||
} omnicode_chronos_clock_t;                                                                                        // ==| || [POD] END_CHR   ||
/** @brief Stack-only 8B POD Leaf 0 ticks policy card (4B align, 0 pad, #[repr(C)] ready). */                        // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_ticks_cfg {                                                                                  // | || [O.4.3] CFG_STR ||
  uint32_t nominal_khz;  /**< Nominal tick frequency clamped [1..10M] kHz (bytes 0..3). */                           // | || [POD] NOM_KHZ   ||
  uint16_t interface_rev;/**< Interface rev pinned to Rev 5 (bytes 4..5). */                                         // | || [POD] REV       ||
  uint8_t mode_mask;     /**< Active 4-lane mask in 0x08..0x0F (byte 6). */                                          // | || [POD] MODE_MSK  ||
  uint8_t reserved_pad;  /**< Zero-initialized ABI pad byte (byte 7). */                                             // | || [POD] PAD_ZERO  ||
} omnicode_ticks_cfg_t;                                                                                            // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 0 ticks posture & 0x01 baton. */                             // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_ticks_flight_card {                                                                          // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev (Rev 5, bytes 0..3). */                                                 // | || [FC] INTF_REV   ||
  uint32_t nominal_khz;   /**< Resolved nominal frequency in kHz (bytes 4..7). */                                    // | || [FC] NOM_KHZ    ||
  uint8_t mode_mask;      /**< Resolved active mode mask (0x08..0x0F, byte 8). */                                    // | || [FC] MODE_MASK  ||
  uint8_t upstream_mask;  /**< Verified upstream codes baton (0x01, byte 9). */                                      // | || [FC] UPS_MASK   ||
  uint8_t source;         /**< Provenance tag (0..3, byte 10). */                                                    // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit latch (1=pass/rest, 0=refused, byte 11). */                                    // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 caliper & upstream verdict (byte 12). */                                  // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 128b math & fault verdict (byte 13). */                                   // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad verdict (byte 14). */                                  // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 emergence verdict (byte 15). */                                           // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                                   // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI control state (+1/0/-1/-2, byte 17). */                                     // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Composite gate meet(macro, micro) (byte 18). */                                       // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 2E baton (0x01, byte 19). */                                         // | || [FC] BATON_MSK  ||
} omnicode_ticks_flight_card_t;                                                                                    // ==| || [FC] END_FC     ||
/** @brief Internal compiled-default field aliases avoiding backslash continuations. */                              // | || [O.4.3] DOC_DAL ||
#define OMNI_TICKS_DFLT_KHZ ((uint32_t)OMNI_TICKS_NOMINAL_KHZ)                                                       // | || [O.4.3] D_KHZ   ||
#define OMNI_TICKS_DFLT_REV ((uint16_t)OMNI_TICKS_INTERFACE_REV)                                                     // | || [O.4.3] D_REV   ||
#define OMNI_TICKS_DFLT_MOD ((uint8_t)OMNI_TICKS_DEF_MODE_MASK)                                                      // | || [O.4.3] D_MOD   ||
#define OMNI_TICKS_DFLT_PAD ((uint8_t)0U)                                                                            // | || [O.4.3] D_PAD   ||
#define OMNI_TICKS_DFLT_HI OMNI_TICKS_DFLT_KHZ, OMNI_TICKS_DFLT_REV                                                  // | || [O.4.3] D_HI    ||
#define OMNI_TICKS_DFLT_LO OMNI_TICKS_DFLT_MOD, OMNI_TICKS_DFLT_PAD                                                  // | || [O.4.3] D_LO    ||
/** @brief Compiled active Leaf 0 ticks policy card initializer (O.4.1/O.4.2). */                                    // | || [O.4.3] DOC_INI ||
#define OMNI_TICKS_DEFAULT_CFG {OMNI_TICKS_DFLT_HI, OMNI_TICKS_DFLT_LO}                                              // | || [O.4.3] DFLT_CF ||
/** @brief Baseline survival fallback field aliases pinned directly to O.3 rails. */                                 // | || [O.4.3] DOC_FBL ||
#define OMNI_TICKS_FB_KHZ ((uint32_t)OMNI_TICKS_KHZ_DEFAULT_ABS)                                                     // | || [O.4.3] FB_KHZ  ||
#define OMNI_TICKS_FB_MOD ((uint8_t)OMNI_TICKS_MODE_ALL)                                                             // | || [O.4.3] FB_MOD  ||
#define OMNI_TICKS_FB_HI OMNI_TICKS_FB_KHZ, OMNI_TICKS_DFLT_REV                                                      // | || [O.4.3] FB_HI   ||
#define OMNI_TICKS_FB_LO OMNI_TICKS_FB_MOD, OMNI_TICKS_DFLT_PAD                                                      // | || [O.4.3] FB_LO   ||
/** @brief Pure baseline survival fallback ticks POD initializer (O.3 defaults). */                                  // | || [O.4.3] DOC_FBC ||
#define OMNI_TICKS_FALLBACK_CFG {OMNI_TICKS_FB_HI, OMNI_TICKS_FB_LO}                                                 // | || [O.4.3] FLBK_CF ||
/** @brief Return compiled active 8B Floor 2E Leaf 0 ticks policy card. */                                           // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_ticks_cfg_t omni_ticks_default_cfg(void) OMNI_NOEXCEPT {                       // | || [O.4.3] FN_DCF  ||
  const omnicode_ticks_cfg_t c = OMNI_TICKS_DEFAULT_CFG;                                                             // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return pure baseline 8B survival fallback ticks policy card. */                                           // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_ticks_cfg_t omni_ticks_fallback_cfg(void) OMNI_NOEXCEPT {                      // | || [O.4.3] FN_FCF  ||
  const omnicode_ticks_cfg_t c = OMNI_TICKS_FALLBACK_CFG;                                                            // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_ticks_source_is_valid(                                                        // | || [O.4.3] FN_SV   ||
    omnicode_ticks_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_TICKS_SRC_CONFIG_DATA;                                            // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_ticks_source_is_fallback(                                                     // | || [O.4.3] FN_SF   ||
    omnicode_ticks_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SF  ||
  return src == OMNI_TICKS_SRC_FALLBACK;                                                                           // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_ticks_source_has_config(                                                      // | || [O.4.3] FN_SC   ||
    omnicode_ticks_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SC  ||
  return omni_ticks_source_is_valid(src)                                                                             // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_TICKS_SRC_CONFIG) != 0U);                                        // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_ticks_source_has_data(                                                        // | || [O.4.3] FN_SD   ||
    omnicode_ticks_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SD  ||
  return omni_ticks_source_is_valid(src)                                                                             // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_TICKS_SRC_DATA) != 0U);                                          // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Converts ticks into ns/us/ms with exact 128-bit whole numbers so multi-year uptimes    : || [O.5] HUMAN     ||
// ||   :   never wrap, rejects backwards clocks, and keeps past replay separate from the unborn future horizon.        : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Locks kHz [1..10M], mandatory 0x08 MONO_LOCK, 24B <chronos> POD,        : || [O.5] ENGINE    ||
// ||   :   [0..now] horizon, 3x3=9 Temporal Lenses & 8B/20B Flight Card PODs in freestanding C99..C++23/ASM.           : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Floor 0/2A intake, kHz rails, MONO_LOCK & 24B/8B/20B PODs locked; yielding cleanly to Block 3 Body.           : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 128b Mul-Div, Chronos & T4 Policy         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 128b Mul-Div & Units | [B.2] Delta, Chronos & 9 Lenses | [B.3] T4 Policy | [B.4]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only freestanding ticks engine (zero float, zero i128, zero heap). | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   128b Scale  : Portable 32b-limb 64x64->128b mul_div & checked ticks <-> ns/us/ms scaling.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Chronos/Len : @-6 monotonic delta, 24B <chronos> epoch, [0..now] horizon & 3x3=9 Lenses.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x0601..0x0606 cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Portable 32b-Limb 128b Mul-Div & Tick Unit Scaling | Z=0 CORE ]-------------------------------+ || [B.1] MULDIV    ||
// || | DOC: WHAT - Computes exact floor(val * num / den) via 32-bit limbs & scales ticks <-> ns/us/ms inside kHz rail. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero __int128 keeps 32-bit MCU/MSVC/C99 portable while preventing 64-bit intermediate overflow.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 delegates to Floor 0 bits.h wide mul/div; B.1.2 wraps ns/us/ms kHz conversions cleanly.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Portable 32-Bit-Limb 64x64->128b Multiply & Exact 128/64 Division (via prelude/bits.h) ]----------- | || [B.1.1] MULDIV  ||
/** @brief Exact floor(val * num / den) via Floor 0 bits.h 128b mul/div (0 __int128, atomic). */                     // | || [B.1.1] DOC_MD  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_mul_div_u64(                                            // | || [B.1.1] FN_MD1  ||
    uint64_t val, uint64_t num, uint64_t den, uint64_t *OMNI_RESTRICT out_val) OMNI_NOEXCEPT {                       // | || [B.1.1] FN_MD2  ||
  uint64_t hi = 0ULL;                                                                                                // | || [B.1.1] MD_HI   ||
  uint64_t lo = 0ULL;                                                                                                // | || [B.1.1] MD_LO   ||
  if ((out_val == OMNI_NULL) || (den == 0ULL)) { return OMNI_TICKS_ROLLBACK; }                                       // | || [B.1.1] MD_ZDN  ||
  if (omni_mul_u64_wide(val, num, &hi, &lo) != OMNI_BITS_PROCEED) { return OMNI_TICKS_ROLLBACK; }                    // | || [B.1.1] MD_MUL  ||
  if (omni_div_u128_by_u64(hi, lo, den, out_val, (uint64_t *)OMNI_NULL) != OMNI_BITS_PROCEED) {                      // | || [B.1.1] MD_DIV  ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.1.1] MD_ORB  ||
  }                                                                                                                  // | || [B.1.1] MD_EDV  ||
  return OMNI_TICKS_PROCEED;                                                                                       // ==| || [B.1.1] MD_OK   ||
}                                                                                                                    // | || [B.1.1] END_MD  ||
// || | ---[ B.1.2: Checked Tick <-> Nanosecond, Microsecond & Millisecond Scaling (kHz in [1..10M]) ]----------------  | || [B.1.2] UNITS   ||
/** @brief True iff tick_khz lies within immutable O.3 bounds [1..10,000,000] kHz. */                                // | || [B.1.2] DOC_KV  ||
OMNI_NODISCARD static inline bool omni_ticks_khz_is_valid(uint32_t tick_khz) OMNI_NOEXCEPT {                         // | || [B.1.2] FN_KV   ||
  return (tick_khz >= (uint32_t)OMNI_TICKS_KHZ_MIN_ABS)                                                              // | || [B.1.2] KV_LO   ||
      && (tick_khz <= (uint32_t)OMNI_TICKS_KHZ_MAX_ABS);                                                           // ==| || [B.1.2] KV_HI   ||
}                                                                                                                    // | || [B.1.2] END_KV  ||
/** @brief Convert raw ticks at tick_khz to exact nanoseconds (ticks * 1e6 / tick_khz). */                           // | || [B.1.2] DOC_TN  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_to_ns(                                            // | || [B.1.2] FN_TN1  ||
    uint64_t ticks, uint32_t tick_khz, uint64_t *OMNI_RESTRICT out_ns) OMNI_NOEXCEPT {                               // | || [B.1.2] FN_TN2  ||
  if (!omni_ticks_khz_is_valid(tick_khz)) { return OMNI_TICKS_ROLLBACK; }                                            // | || [B.1.2] TN_CHK  ||
  return omni_mul_div_u64(ticks, (uint64_t)OMNI_TICKS_NS_PER_MS, (uint64_t)tick_khz, out_ns);                      // ==| || [B.1.2] TN_RET  ||
}                                                                                                                    // | || [B.1.2] END_TN  ||
/** @brief Convert raw ticks at tick_khz to exact microseconds (ticks * 1e3 / tick_khz). */                          // | || [B.1.2] DOC_TU  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_to_us(                                            // | || [B.1.2] FN_TU1  ||
    uint64_t ticks, uint32_t tick_khz, uint64_t *OMNI_RESTRICT out_us) OMNI_NOEXCEPT {                               // | || [B.1.2] FN_TU2  ||
  if (!omni_ticks_khz_is_valid(tick_khz)) { return OMNI_TICKS_ROLLBACK; }                                            // | || [B.1.2] TU_CHK  ||
  return omni_mul_div_u64(ticks, (uint64_t)OMNI_TICKS_NS_PER_US, (uint64_t)tick_khz, out_us);                      // ==| || [B.1.2] TU_RET  ||
}                                                                                                                    // | || [B.1.2] END_TU  ||
/** @brief Convert raw hardware ticks at tick_khz into exact milliseconds (ticks / tick_khz). */                     // | || [B.1.2] DOC_TM  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_to_ms(                                            // | || [B.1.2] FN_TM1  ||
    uint64_t ticks, uint32_t tick_khz, uint64_t *OMNI_RESTRICT out_ms) OMNI_NOEXCEPT {                               // | || [B.1.2] FN_TM2  ||
  if ((out_ms == OMNI_NULL) || !omni_ticks_khz_is_valid(tick_khz)) { return OMNI_TICKS_ROLLBACK; }                   // | || [B.1.2] TM_CHK  ||
  *out_ms = ticks / (uint64_t)tick_khz;                                                                              // | || [B.1.2] TM_DIV  ||
  return OMNI_TICKS_PROCEED;                                                                                       // ==| || [B.1.2] TM_RET  ||
}                                                                                                                    // | || [B.1.2] END_TM  ||
/** @brief Convert nanoseconds into hardware ticks at tick_khz (ns * tick_khz / 1e6). */                             // | || [B.1.2] DOC_NT  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ns_to_ticks(                                            // | || [B.1.2] FN_NT1  ||
    uint64_t ns, uint32_t tick_khz, uint64_t *OMNI_RESTRICT out_ticks) OMNI_NOEXCEPT {                               // | || [B.1.2] FN_NT2  ||
  if (!omni_ticks_khz_is_valid(tick_khz)) { return OMNI_TICKS_ROLLBACK; }                                            // | || [B.1.2] NT_CHK  ||
  return omni_mul_div_u64(ns, (uint64_t)tick_khz, (uint64_t)OMNI_TICKS_NS_PER_MS, out_ticks);                      // ==| || [B.1.2] NT_RET  ||
}                                                                                                                    // | || [B.1.2] END_NT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Monotonic @-6 Delta, 24B <chronos>, Horizon & 9 Temporal Lenses | Z=0 CHRONOS ]-------------+ || [B.2] CHRONOS   ||
// || | DOC: WHAT - Enforces non-decreasing @-6 tick deltas, projects 24B <chronos> to epoch ns, horizon & 9 lenses.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects backwards clock jumps without sink mutation and bars >now unborn coordinates from fact (=). | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks monotonic delta & signed chronos epoch; B.2.2 classifies horizon & 3x3 Temporal Lens.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Checked Monotonic Tick Delta & 24B <chronos> Signed Epoch Projection ]----------------------------- | || [B.2.1] DELTA   ||
/** @brief Compute monotonic tick delta now - prev via Floor 0 omni_sub_u64_checked (-1 on wrap). */                 // | || [B.2.1] DOC_DLT ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_delta_checked(                                    // | || [B.2.1] FN_DL1  ||
    uint64_t prev_ticks, uint64_t now_ticks, uint64_t *OMNI_RESTRICT out_delta) OMNI_NOEXCEPT {                      // | || [B.2.1] FN_DL2  ||
  if (omni_sub_u64_checked(now_ticks, prev_ticks, out_delta) != OMNI_BITS_PROCEED) {                                 // | || [B.2.1] DL_CHK  ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.2.1] DL_RBK  ||
  }                                                                                                                  // | || [B.2.1] DL_ECK  ||
  return OMNI_TICKS_PROCEED;                                                                                       // ==| || [B.2.1] DL_OK   ||
}                                                                                                                    // | || [B.2.1] END_DLT ||
/** @brief Project Layer-2 24B <chronos> clock (local_tick + world_offset_ns) to signed epoch ns. */                 // | || [B.2.1] DOC_CHR ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_chronos_project_epoch_ns(                               // | || [B.2.1] FN_CH1  ||
    const omnicode_chronos_clock_t *clk, int64_t *OMNI_RESTRICT out_epoch_ns) OMNI_NOEXCEPT {                        // | || [B.2.1] FN_CH2  ||
  uint64_t mono_ns = 0ULL;                                                                                           // | || [B.2.1] CH_MNS  ||
  enum omnicode_ticks_status st = OMNI_TICKS_ROLLBACK;                                                               // | || [B.2.1] CH_ST   ||
  if ((clk == OMNI_NULL) || (out_epoch_ns == OMNI_NULL) || (clk->reserved_zero != 0U)) {                             // | || [B.2.1] CH_NUL  ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.2.1] CH_NRB  ||
  }                                                                                                                  // | || [B.2.1] CH_ENL  ||
  st = omni_ticks_to_ns(clk->local_tick, clk->tick_khz, &mono_ns);                                                   // | || [B.2.1] CH_SCL  ||
  if ((st != OMNI_TICKS_PROCEED) || (mono_ns > OMNI_TICKS_I64_MAX_U64)) {                                            // | || [B.2.1] CH_OV1  ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.2.1] CH_OR1  ||
  }                                                                                                                  // | || [B.2.1] CH_EO1  ||
  if (omni_add_i64_checked(clk->world_offset_ns, (int64_t)mono_ns, out_epoch_ns)                                     // | || [B.2.1] CH_ADD  ||
      != OMNI_BITS_PROCEED) {                                                                                        // | || [B.2.1] CH_ADDB ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.2.1] CH_OR2  ||
  }                                                                                                                  // | || [B.2.1] CH_EO2  ||
  return OMNI_TICKS_PROCEED;                                                                                       // ==| || [B.2.1] CH_OK   ||
}                                                                                                                    // | || [B.2.1] END_CHR ||
// || | ---[ B.2.2: [0..now] Replay vs Unborn Horizon Guard & 3x3 = 9 Temporal Lenses Classifier ]--------------------  | || [B.2.2] HORIZON ||
/** @brief Classify target_tick against now_tick: -1=past, 0=present, +1=unborn (>now horizon). */                   // | || [B.2.2] DOC_HOR ||
OMNI_NODISCARD static inline int8_t omni_ticks_horizon_classify(                                                     // | || [B.2.2] FN_HOR1 ||
    uint64_t target_tick, uint64_t now_tick) OMNI_NOEXCEPT {                                                         // | || [B.2.2] FN_HOR2 ||
  if (target_tick < now_tick) { return (int8_t)OMNI_TICKS_HORIZON_PAST; }                                            // | || [B.2.2] HOR_LT  ||
  if (target_tick > now_tick) { return (int8_t)OMNI_TICKS_HORIZON_UNBORN; }                                          // | || [B.2.2] HOR_GT  ||
  return (int8_t)OMNI_TICKS_HORIZON_PRESENT;                                                                       // ==| || [B.2.2] HOR_EQ  ||
}                                                                                                                    // | || [B.2.2] END_HOR ||
/** @brief Map (FROM {-1,0,+1}, AT {-1,0,+1}) onto canonical 3x3 = 9 Temporal Lens ID [0..8]. */                     // | || [B.2.2] DOC_LNS ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_temporal_lens(                                    // | || [B.2.2] FN_LN1  ||
    int8_t from_trit, int8_t at_trit, uint8_t *OMNI_RESTRICT out_lens_id) OMNI_NOEXCEPT {                            // | || [B.2.2] FN_LN2  ||
  const int f = (int)from_trit;                                                                                      // | || [B.2.2] LN_F    ||
  const int a = (int)at_trit;                                                                                        // | || [B.2.2] LN_A    ||
  if ((out_lens_id == OMNI_NULL) || (f < -1) || (f > 1) || (a < -1) || (a > 1)) {                                    // | || [B.2.2] LN_CHK  ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.2.2] LN_RBK  ||
  }                                                                                                                  // | || [B.2.2] LN_ECK  ||
  *out_lens_id = (uint8_t)(((f + 1) * OMNI_TICKS_LENS_STRIDE) + (a + 1));                                            // | || [B.2.2] LN_WR   ||
  return OMNI_TICKS_PROCEED;                                                                                       // ==| || [B.2.2] LN_OK   ||
}                                                                                                                    // | || [B.2.2] END_LNS ||
/** @brief Compute monotonic ticks remaining until deadline_ticks (saturates to 0 when expired). */                  // | || [B.2.2] DOC_DLR ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_deadline_remaining(                               // | || [B.2.2] FN_DLR1 ||
    uint64_t now_ticks, uint64_t deadline_ticks,                                                                     // | || [B.2.2] FN_DLR2 ||
    uint64_t *OMNI_RESTRICT out_remaining, bool *OMNI_RESTRICT out_expired) OMNI_NOEXCEPT {                          // | || [B.2.2] FN_DLR3 ||
  if ((out_remaining == OMNI_NULL) || (out_expired == OMNI_NULL)) {                                                  // | || [B.2.2] DLR_NL  ||
    return OMNI_TICKS_HALT;                                                                                          // | || [B.2.2] DLR_HLT ||
  }                                                                                                                  // | || [B.2.2] DLR_ENL ||
  if (now_ticks >= deadline_ticks) {                                                                                 // | || [B.2.2] DLR_EXP ||
    *out_remaining = 0ULL;                                                                                           // | || [B.2.2] DLR_Z0  ||
    *out_expired = true;                                                                                             // | || [B.2.2] DLR_TR  ||
  } else {                                                                                                           // | || [B.2.2] DLR_ELS ||
    *out_remaining = deadline_ticks - now_ticks;                                                                     // | || [B.2.2] DLR_DIF ||
    *out_expired = false;                                                                                            // | || [B.2.2] DLR_FL  ||
  }                                                                                                                  // | || [B.2.2] DLR_EEX ||
  return OMNI_TICKS_PROCEED;                                                                                       // ==| || [B.2.2] DLR_OK  ||
}                                                                                                                    // | || [B.2.2] END_DLR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} T4 Meet-Lattice, Policy Validation & 1x Resolver Core | Z=0 POLICY ]--------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Implements T4 meet-lattice, CPI<->SI maps, 0x0601..0x0606 cfg checks & single-pass resolver.        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps HALT (-2) dominant over ROLLBACK (-1) and guarantees zero mutation of caller sinks on fault.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 maps T4 lattice; B.3.2 validates cfg cards & resolves provenance in one core routine.         | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Lattice & Twin-Rail (CPI- <-> -SI) Converters ]-------------------------------------------- | || [B.3.1] T4_MAP  ||
/** @brief T4 meet-lattice returning minimum severity (HALT < ROLLBACK < AWAIT < PROCEED). */                        // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_t4_meet(                                          // | || [B.3.1] FN_MT1  ||
    enum omnicode_ticks_status a, enum omnicode_ticks_status b) OMNI_NOEXCEPT {                                      // | || [B.3.1] FN_MT2  ||
  if ((a <= OMNI_TICKS_HALT) || (b <= OMNI_TICKS_HALT)) {                                                            // | || [B.3.1] MT_HLT  ||
    return OMNI_TICKS_HALT;                                                                                          // | || [B.3.1] MT_HR   ||
  }                                                                                                                  // | || [B.3.1] MT_HE   ||
  if ((a <= OMNI_TICKS_ROLLBACK) || (b <= OMNI_TICKS_ROLLBACK)) {                                                    // | || [B.3.1] MT_RBK  ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_RE   ||
  if ((a <= OMNI_TICKS_AWAIT) || (b <= OMNI_TICKS_AWAIT)) {                                                          // | || [B.3.1] MT_AWT  ||
    return OMNI_TICKS_AWAIT;                                                                                         // | || [B.3.1] MT_AR   ||
  }                                                                                                                  // | || [B.3.1] MT_AE   ||
  return OMNI_TICKS_PROCEED;                                                                                       // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Project CPI- perceptual rail (+1/0/-1/-2) onto -SI execution rail (+1/0/-1/-2). */                        // | || [B.3.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_cpi_to_si(                                        // | || [B.3.1] FN_C2S  ||
    enum omnicode_ticks_cpi_signal sig) OMNI_NOEXCEPT {                                                              // | || [B.3.1] ARG_C2S ||
  if (sig == OMNI_TICKS_CPI_CLEAR) { return OMNI_TICKS_PROCEED; }                                                    // | || [B.3.1] C2S_P1  ||
  if (sig == OMNI_TICKS_CPI_CATCH) { return OMNI_TICKS_AWAIT; }                                                      // | || [B.3.1] C2S_0   ||
  if (sig == OMNI_TICKS_CPI_THROW) { return OMNI_TICKS_ROLLBACK; }                                                   // | || [B.3.1] C2S_N1  ||
  return OMNI_TICKS_HALT;                                                                                          // ==| || [B.3.1] C2S_NL  ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
/** @brief Project -SI execution rail (+1/0/-1/-2) onto CPI- perceptual rail (+1/0/-1/-2). */                        // | || [B.3.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_ticks_cpi_signal omni_ticks_si_to_cpi(                                    // | || [B.3.1] FN_S2C  ||
    enum omnicode_ticks_status st) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] ARG_S2C ||
  if (st == OMNI_TICKS_PROCEED) { return OMNI_TICKS_CPI_CLEAR; }                                                     // | || [B.3.1] S2C_P1  ||
  if (st == OMNI_TICKS_AWAIT) { return OMNI_TICKS_CPI_CATCH; }                                                       // | || [B.3.1] S2C_0   ||
  if (st == OMNI_TICKS_ROLLBACK) { return OMNI_TICKS_CPI_THROW; }                                                    // | || [B.3.1] S2C_N1  ||
  return OMNI_TICKS_CPI_TRIP;                                                                                      // ==| || [B.3.1] S2C_NL  ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
/** @brief Project ground status onto Macro CPI- rail (downgrading injected builds to CATCH). */                     // | || [B.3.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_ticks_cpi_signal omni_ticks_macro_from_ground(                            // | || [B.3.1] FN_MFG  ||
    enum omnicode_ticks_status s_ground) OMNI_NOEXCEPT {                                                             // | || [B.3.1] ARG_MFG ||
  if ((s_ground == OMNI_TICKS_PROCEED) && (OMNI_TICKS_CFG_INJECTED > 0)) {                                           // | || [B.3.1] MFG_INJ ||
    return OMNI_TICKS_CPI_CATCH;                                                                                     // | || [B.3.1] MFG_CAT ||
  }                                                                                                                  // | || [B.3.1] MFG_EIF ||
  return omni_ticks_si_to_cpi(s_ground);                                                                           // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: Policy Card Validator (0x0601..0x0606) & Single-Pass Provenance Resolver ]------------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate an 8B ticks policy card strictly across all 6 Leaf 0 error branches. */                          // | || [B.3.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_validate_cfg(                                     // | || [B.3.2] FN_VAL  ||
    const omnicode_ticks_cfg_t *cfg) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] ARG_VAL ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] V_NUL   ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.3.2] V_NRB   ||
  }                                                                                                                  // | || [B.3.2] V_ENL   ||
  if ((cfg->interface_rev == OMNI_TICKS_VOID_REV0) || (cfg->interface_rev == OMNI_TICKS_VOID_REV16)                  // | || [B.3.2] V_VD1   ||
      || (cfg->reserved_pad == (uint8_t)OMNI_CODE_TRIT_NULL_SENTINEL)) {                                             // | || [B.3.2] V_VD2   ||
    return OMNI_TICKS_HALT;                                                                                          // | || [B.3.2] V_H0601 ||
  }                                                                                                                  // | || [B.3.2] V_EVD   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_TICKS_MODE_MONO_LOCK) != (uint8_t)OMNI_TICKS_MODE_MONO_LOCK) {                 // | || [B.3.2] V_MLK   ||
    return OMNI_TICKS_HALT;                                                                                          // | || [B.3.2] V_H0602 ||
  }                                                                                                                  // | || [B.3.2] V_EMK   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_TICKS_INTERFACE_REV)                                                     // | || [B.3.2] V_ST1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_TICKS_MODE_ALL) || (cfg->reserved_pad != 0U)) {                             // | || [B.3.2] V_ST2   ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.3.2] V_R0605 ||
  }                                                                                                                  // | || [B.3.2] V_EST   ||
  if (!omni_ticks_khz_is_valid(cfg->nominal_khz)) {                                                                  // | || [B.3.2] V_KHZ   ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.3.2] V_R0603 ||
  }                                                                                                                  // | || [B.3.2] V_EKH   ||
  if (cfg->mode_mask != (uint8_t)OMNI_TICKS_MODE_ALL) {                                                              // | || [B.3.2] V_NRW   ||
    return OMNI_TICKS_AWAIT;                                                                                         // | || [B.3.2] V_A0606 ||
  }                                                                                                                  // | || [B.3.2] V_ENW   ||
  return OMNI_TICKS_PROCEED;                                                                                       // ==| || [B.3.2] V_OK    ||
}                                                                                                                    // | || [B.3.2] END_VAL ||
/** @brief Single-pass Leaf 0 policy & 2-bit provenance resolver (zero mutation on fault). */                        // | || [B.3.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_resolve_cfg_from(                                 // | || [B.3.2] FN_RSF1 ||
    const omnicode_ticks_cfg_t *cfg,                                                                                 // | || [B.3.2] FN_RSF2 ||
    omnicode_ticks_source_t caller_src,                                                                              // | || [B.3.2] FN_RSF3 ||
    omnicode_ticks_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.3.2] FN_RSF4 ||
    omnicode_ticks_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.3.2] FN_RSF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RSF6 ||
  const bool injected = (OMNI_TICKS_CFG_INJECTED > 0);                                                               // | || [B.3.2] R_INJ   ||
  omnicode_ticks_cfg_t eff = OMNI_TICKS_DEFAULT_CFG;                                                                 // | || [B.3.2] R_EFF   ||
  omnicode_ticks_source_t src = injected ? OMNI_TICKS_SRC_CONFIG : OMNI_TICKS_SRC_FALLBACK;                          // | || [B.3.2] R_SRC   ||
  enum omnicode_ticks_status st = OMNI_TICKS_AWAIT;                                                                  // | || [B.3.2] R_ST    ||
  if (!omni_ticks_source_is_valid(caller_src)) {                                                                     // | || [B.3.2] R_BSRC  ||
    return OMNI_TICKS_ROLLBACK;                                                                                      // | || [B.3.2] R_BRBK  ||
  }                                                                                                                  // | || [B.3.2] R_EBS   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.2] R_HAS   ||
    eff = *cfg;                                                                                                      // | || [B.3.2] R_CPY   ||
    src = omni_ticks_source_is_fallback(caller_src) ? OMNI_TICKS_SRC_DATA : caller_src;                              // | || [B.3.2] R_CSRC  ||
    st = omni_ticks_validate_cfg(&eff);                                                                              // | || [B.3.2] R_VAL   ||
    if ((st == OMNI_TICKS_PROCEED) && (src != OMNI_TICKS_SRC_DATA)) {                                                // | || [B.3.2] R_HOLD  ||
      st = OMNI_TICKS_AWAIT;                                                                                         // | || [B.3.2] R_AWT   ||
    }                                                                                                                // | || [B.3.2] R_EHLD  ||
  } else {                                                                                                           // | || [B.3.2] R_ELSE  ||
    st = omni_ticks_validate_cfg(&eff);                                                                              // | || [B.3.2] R_DVAL  ||
    if (st == OMNI_TICKS_PROCEED) {                                                                                  // | || [B.3.2] R_DHLD  ||
      st = OMNI_TICKS_AWAIT;                                                                                         // | || [B.3.2] R_DAWT  ||
    }                                                                                                                // | || [B.3.2] R_EDH   ||
  }                                                                                                                  // | || [B.3.2] R_EHAS  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] R_NUL   ||
    return omni_ticks_t4_meet(st, OMNI_TICKS_ROLLBACK);                                                              // | || [B.3.2] R_NRB   ||
  }                                                                                                                  // | || [B.3.2] R_ENL   ||
  if (st < OMNI_TICKS_AWAIT) {                                                                                       // | || [B.3.2] R_FLT   ||
    return st;                                                                                                       // | || [B.3.2] R_FRET  ||
  }                                                                                                                  // | || [B.3.2] R_EFLT  ||
  *out_cfg = eff;                                                                                                    // | || [B.3.2] R_WCF   ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.3.2] R_WS1   ||
    *out_src = src;                                                                                                  // | || [B.3.2] R_WS2   ||
  }                                                                                                                  // | || [B.3.2] R_WS3   ||
  return st;                                                                                                       // ==| || [B.3.2] R_RET   ||
}                                                                                                                    // | || [B.3.2] END_RSF ||
/** @brief Resolve Leaf 0 policy card with default SRC_DATA provenance on caller overrides. */                       // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_resolve_cfg(                                      // | || [B.3.2] FN_RS1  ||
    const omnicode_ticks_cfg_t *cfg,                                                                                 // | || [B.3.2] FN_RS2  ||
    omnicode_ticks_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.3.2] FN_RS3  ||
    omnicode_ticks_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.3.2] FN_RS4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RS5  ||
  return omni_ticks_resolve_cfg_from(cfg, OMNI_TICKS_SRC_DATA, out_cfg, out_src);                                  // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Converts ticks into ns/us/ms with exact 128-bit integer math and catches backwards     : || [B.4] HUMAN     ||
// ||   :   jumps or out-of-range frequencies before calendars or pacers trust the hardware clock.                      : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline 32b-limb 64x64->128b mul_div, @-6 delta, 24B <chronos>,     : || [B.4] ENGINE    ||
// ||   :   [0..now] horizon, 3x3=9 Temporal Lenses, T4 meet-lattice & 1x resolver aligned 1:1 to 0x0601..0x0606.       : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 Ticks 4x4 Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2E Leaf 0 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static POD/mask/rev calipers + live sec1_always_pass(bool) check.          | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : 128b mul_div golden/overflow, @-6 delta, <chronos>, 9 lenses & 0x0601..0606.  | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate & zero-mutation canary verification.         | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x01 check for calendar.h/pacer.h, 4-Signal Quad & DAR_MAP.     | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Macro CPI- clarity, composite audit_verdict() & VALID+SOUND proof summary.    | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=11, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Upstream Check) | Z=0 VERIFY ]-----------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 24B chronos, 8B cfg, 20B Flight Card, Rev 5, mode/baton pins & live Floor 0/2A readiness.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any struct padding, bit-width skew, or upstream seal drift at compile time before link.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 10 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.              | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 10 calipers & Floor 0/2A ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT upstream fail. | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_TICKS_INTERFACE_REV == 5U, ticks_rev5, "Leaf 0 ticks must lock Rev 5");                      // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_chronos_clock_t) == OMNI_TICKS_CHRONOS_BYTES,                                     // | || [A.1.1] SA_02   ||
                   ticks_c24, "chronos 24 B");                                                                       // | || [A.1.1] SA_02B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_ticks_cfg_t) == OMNI_TICKS_CFG_BYTES,                                             // | || [A.1.1] SA_03   ||
                   ticks_cfg8, "ticks cfg 8 B");                                                                     // | || [A.1.1] SA_03B  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA_04A  ||
    sizeof(omnicode_ticks_flight_card_t) == OMNI_TICKS_FLIGHT_CARD_BYTES,                                            // | || [A.1.1] SA_04   ||
    ticks_fc20, "ticks fc 20 B");                                                                                    // | || [A.1.1] SA_04B  ||
OMNI_STATIC_ASSERT(OMNI_TICKS_MODE_ALL == 0x0FU, ticks_m0f, "ticks mode mask must be 0x0F");                         // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_TICKS_MODE_MONO_LOCK == 0x08U, ticks_mlk, "MONO_LOCK == 0x08");                              // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_TICKS_BATON_BIT == 0x01U, ticks_b01, "ticks baton bit must be 0x01");                        // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_TICKS_CUMULATIVE_MASK == 0x01U, ticks_c01, "cum mask == 0x01");                              // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_TICKS_SRC_CONFIG_DATA == 3, ticks_src3, "CONFIG_DATA == 3");                                 // | || [A.1.1] SA_09   ||
OMNI_STATIC_ASSERT(OMNI_TICKS_KHZ_MIN_ABS < OMNI_TICKS_KHZ_MAX_ABS, ticks_khz, "khz min<max");                       // | || [A.1.1] SA_10   ||
OMNI_TRIPWIRE(OMNI_PRELUDE_ACTIVE_MASK == OMNI_TICKS_UPSTREAM_PRELUDE_MASK, ticks_pre, "0xFF");                      // | || [A.1.1] TRP_11  ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
/** @brief Live Section 1 probe confirming Leaf 0 default cfg, bounds & Floor 0/2A upstreams. */                     // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_sec1_always_pass(                                 // | || [A.1.2] FN_S1   ||
    bool allow_injected_proceed) OMNI_NOEXCEPT {                                                                     // | || [A.1.2] ARG_S1  ||
  const omnicode_ticks_cfg_t d = OMNI_TICKS_DEFAULT_CFG;                                                             // | || [A.1.2] S1_CFG  ||
  const enum omnicode_ticks_status vst = omni_ticks_validate_cfg(&d);                                                // | || [A.1.2] S1_VAL  ||
  const uint32_t pre_m = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                         // | || [A.1.2] S1_PRE  ||
  const bool injected = (OMNI_TICKS_CFG_INJECTED > 0);                                                               // | || [A.1.2] S1_INJ  ||
  const bool up_ok = (pre_m == (uint32_t)OMNI_TICKS_UPSTREAM_PRELUDE_MASK)                                           // | || [A.1.2] S1_UP1  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.2] S1_UP2  ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_TICKS_UPSTREAM_CODES_BIT);                                // | || [A.1.2] S1_UP3  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_TICKS_HALT);                                                                        // | || [A.1.2] S1_TRP  ||
  if (vst < OMNI_TICKS_AWAIT) { return vst; }                                                                        // | || [A.1.2] S1_FLT  ||
  if ((injected && !allow_injected_proceed) || (vst == OMNI_TICKS_AWAIT)) {                                          // | || [A.1.2] S1_REQ  ||
    return OMNI_TICKS_AWAIT;                                                                                         // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_EREQ ||
  return OMNI_TICKS_PROCEED;                                                                                       // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (128b Math, Chronos & Fault Bench) | Z=0 VALIDATE ]------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs live 128b mul_div vectors, extreme u64 max-edge div, @-6 delta, chronos, lenses & 0x0601..06.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero 64b wraparound, exact 65th-bit carry division & zero-mutation on faulted sinks.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive stack-only self-audit exercising every golden math vector and every negative branch.| || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED math, chronos & traps pass | 0:AWAIT held | -1:ROLLBACK fault | NULL:HALT math/sink drift.  | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live 128b Mul-Div, Chronos, Horizon, 9 Lenses & Adversarial Fault Probe ]-------------------------- | || [A.2.1] LIVE_S2 ||
/** @brief Live Section 2 self-audit verifying 128b mul_div, chronos, horizon, lenses & traps. */                    // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status                                                              // | || [A.2.1] FN_S2   ||
omni_ticks_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2B  ||
  const uint64_t u64_max = ~(uint64_t)0ULL;                                                                          // | || [A.2.1] U64_MAX ||
  omnicode_ticks_cfg_t probe = OMNI_TICKS_FALLBACK_CFG;                                                              // | || [A.2.1] PRB_CF  ||
  omnicode_ticks_cfg_t sink = {OMNI_TICKS_CANARY_U32, OMNI_TICKS_STALE_REV4, 0x0DU, 0U};                             // | || [A.2.1] SNK_CF  ||
  omnicode_chronos_clock_t clk = {5000000ULL, -1000000000LL, 1000000U, 0x0003U, 0U};                                 // | || [A.2.1] CLK_V   ||
  omnicode_ticks_source_t *const no_src = (omnicode_ticks_source_t *)OMNI_NULL;                                      // | || [A.2.1] NO_SRC  ||
  omnicode_ticks_cfg_t *const no_cfg = (omnicode_ticks_cfg_t *)OMNI_NULL;                                            // | || [A.2.1] NO_CFG  ||
  uint64_t out64 = OMNI_TICKS_CANARY_U64;                                                                            // | || [A.2.1] OUT64   ||
  uint64_t edge64 = 0ULL;                                                                                            // | || [A.2.1] EDGE64  ||
  uint64_t ns_v = 0ULL;                                                                                              // | || [A.2.1] NS_V    ||
  uint64_t us_v = 0ULL;                                                                                              // | || [A.2.1] US_V    ||
  uint64_t ms_v = 0ULL;                                                                                              // | || [A.2.1] MS_V    ||
  uint64_t tk_v = 0ULL;                                                                                              // | || [A.2.1] TK_V    ||
  uint64_t dlt = 0ULL;                                                                                               // | || [A.2.1] DLT_V   ||
  uint64_t dl_rem = OMNI_TICKS_CANARY_U64;                                                                           // | || [A.2.1] DL_REM  ||
  bool dl_exp = false;                                                                                               // | || [A.2.1] DL_EXP  ||
  int64_t ep_ns = 0;                                                                                                 // | || [A.2.1] EP_NS   ||
  uint8_t lens_p = 99U;                                                                                              // | || [A.2.1] LENS_P  ||
  bool math_ok = false;                                                                                              // | || [A.2.1] MTH_OK  ||
  bool chr_ok = false;                                                                                               // | || [A.2.1] CHR_OK  ||
  bool flt_ok = false;                                                                                               // | || [A.2.1] FLT_OK  ||
  math_ok = (omni_mul_div_u64(OMNI_TICKS_VEC_BIG_VAL, OMNI_TICKS_VEC_BIG_NUM,                                        // | || [A.2.1] M_BG1   ||
                 OMNI_TICKS_VEC_BIG_DEN, &out64) == OMNI_TICKS_PROCEED)                                              // | || [A.2.1] M_BG2   ||
      && (out64 == OMNI_TICKS_VEC_BIG_VAL)                                                                           // | || [A.2.1] M_BG3   ||
      && (omni_mul_div_u64(u64_max, u64_max - 1ULL, u64_max, &edge64) == OMNI_TICKS_PROCEED)                         // | || [A.2.1] M_ED1   ||
      && (edge64 == (u64_max - 1ULL))                                                                                // | || [A.2.1] M_ED2   ||
      && (omni_ticks_to_ns(2500ULL, 1000U, &ns_v) == OMNI_TICKS_PROCEED) && (ns_v == 2500000ULL)                     // | || [A.2.1] M_NS    ||
      && (omni_ticks_to_us(2500ULL, 1000U, &us_v) == OMNI_TICKS_PROCEED) && (us_v == 2500ULL)                        // | || [A.2.1] M_US    ||
      && (omni_ticks_to_ms(2500ULL, 1000U, &ms_v) == OMNI_TICKS_PROCEED) && (ms_v == 2ULL)                           // | || [A.2.1] M_MS    ||
      && (omni_ns_to_ticks(2500000ULL, 1000U, &tk_v) == OMNI_TICKS_PROCEED) && (tk_v == 2500ULL);                    // | || [A.2.1] M_TK    ||
  chr_ok = (omni_ticks_delta_checked(100ULL, 350ULL, &dlt) == OMNI_TICKS_PROCEED) && (dlt == 250ULL)                 // | || [A.2.1] C_DLT   ||
      && (omni_chronos_project_epoch_ns(&clk, &ep_ns) == OMNI_TICKS_PROCEED)                                         // | || [A.2.1] C_PR1   ||
      && (ep_ns == -995000000LL)                                                                                     // | || [A.2.1] C_PR2   ||
      && (omni_ticks_horizon_classify(99ULL, 100ULL) == (int8_t)OMNI_TICKS_HORIZON_PAST)                             // | || [A.2.1] C_HP    ||
      && (omni_ticks_horizon_classify(100ULL, 100ULL) == (int8_t)OMNI_TICKS_HORIZON_PRESENT)                         // | || [A.2.1] C_HN    ||
      && (omni_ticks_horizon_classify(101ULL, 100ULL) == (int8_t)OMNI_TICKS_HORIZON_UNBORN)                          // | || [A.2.1] C_HU    ||
      && (omni_ticks_temporal_lens(0, 0, &lens_p) == OMNI_TICKS_PROCEED) && (lens_p == 4U)                           // | || [A.2.1] C_LN4   ||
      && (omni_ticks_deadline_remaining(100ULL, 350ULL, &dl_rem, &dl_exp) == OMNI_TICKS_PROCEED)                     // | || [A.2.1] C_DL1   ||
      && (dl_rem == 250ULL) && !dl_exp                                                                               // | || [A.2.1] C_DL2   ||
      && (omni_ticks_deadline_remaining(350ULL, 350ULL, &dl_rem, &dl_exp) == OMNI_TICKS_PROCEED)                     // | || [A.2.1] C_DL3   ||
      && (dl_rem == 0ULL) && dl_exp                                                                                  // | || [A.2.1] C_DL4   ||
      && (omni_ticks_deadline_remaining(500ULL, 350ULL, &dl_rem, &dl_exp) == OMNI_TICKS_PROCEED)                     // | || [A.2.1] C_DL5   ||
      && (dl_rem == 0ULL) && dl_exp;                                                                                 // | || [A.2.1] C_DL6   ||
  out64 = OMNI_TICKS_CANARY_U64;                                                                                     // | || [A.2.1] F_RSTC  ||
  probe.interface_rev = OMNI_TICKS_VOID_REV0;                                                                        // | || [A.2.1] F_VD0   ||
  flt_ok = (omni_ticks_resolve_cfg(&probe, &sink, no_src) == OMNI_TICKS_HALT);                                       // | || [A.2.1] F_CHK1  ||
  probe = omni_ticks_fallback_cfg();                                                                                 // | || [A.2.1] F_RST1  ||
  probe.mode_mask = OMNI_TICKS_POISON_NO_MONO_LOCK;                                                                  // | || [A.2.1] F_MLK   ||
  flt_ok = flt_ok && (omni_ticks_resolve_cfg(&probe, &sink, no_src) == OMNI_TICKS_HALT)                              // | || [A.2.1] F_CHK2  ||
      && (omni_ticks_resolve_cfg(&probe, no_cfg, no_src) == OMNI_TICKS_HALT);                                        // | || [A.2.1] F_HOVN  ||
  probe = omni_ticks_fallback_cfg();                                                                                 // | || [A.2.1] F_RST2  ||
  probe.interface_rev = OMNI_TICKS_STALE_REV4;                                                                       // | || [A.2.1] F_ST4   ||
  flt_ok = flt_ok && (omni_ticks_resolve_cfg(&probe, &sink, no_src) == OMNI_TICKS_ROLLBACK);                         // | || [A.2.1] F_CHK3  ||
  probe = omni_ticks_fallback_cfg();                                                                                 // | || [A.2.1] F_RST3  ||
  probe.mode_mask = OMNI_TICKS_POISON_HIGH_MODE;                                                                     // | || [A.2.1] F_MHI   ||
  flt_ok = flt_ok && (omni_ticks_resolve_cfg(&probe, &sink, no_src) == OMNI_TICKS_ROLLBACK);                         // | || [A.2.1] F_CHK4  ||
  probe = omni_ticks_fallback_cfg();                                                                                 // | || [A.2.1] F_RST4  ||
  probe.nominal_khz = OMNI_TICKS_OOB_KHZ_LOW;                                                                        // | || [A.2.1] F_KLO   ||
  flt_ok = flt_ok && (omni_ticks_resolve_cfg(&probe, &sink, no_src) == OMNI_TICKS_ROLLBACK);                         // | || [A.2.1] F_CHK5  ||
  probe.nominal_khz = OMNI_TICKS_OOB_KHZ_HIGH;                                                                       // | || [A.2.1] F_KHI   ||
  flt_ok = flt_ok && (omni_ticks_resolve_cfg(&probe, &sink, no_src) == OMNI_TICKS_ROLLBACK)                          // | || [A.2.1] F_CHK6  ||
      && (omni_mul_div_u64(10ULL, 10ULL, 0ULL, &out64) == OMNI_TICKS_ROLLBACK)                                       // | || [A.2.1] F_ZDN   ||
      && (omni_mul_div_u64(u64_max, 2ULL, 1ULL, &out64) == OMNI_TICKS_ROLLBACK)                                      // | || [A.2.1] F_OVF   ||
      && (omni_ticks_delta_checked(500ULL, 499ULL, &out64) == OMNI_TICKS_ROLLBACK)                                   // | || [A.2.1] F_BCK   ||
      && (omni_ticks_temporal_lens(2, 0, &lens_p) == OMNI_TICKS_ROLLBACK)                                            // | || [A.2.1] F_BLN   ||
      && (omni_ticks_deadline_remaining(100ULL, 350ULL, (uint64_t *)OMNI_NULL, &dl_exp)                              // | || [A.2.1] F_DLN1  ||
          == OMNI_TICKS_HALT)                                                                                        // | || [A.2.1] F_DLN2  ||
      && (omni_ticks_deadline_remaining(100ULL, 350ULL, &out64, (bool *)OMNI_NULL)                                   // | || [A.2.1] F_DLN3  ||
          == OMNI_TICKS_HALT)                                                                                        // | || [A.2.1] F_DLN4  ||
      && (out64 == OMNI_TICKS_CANARY_U64) && (sink.nominal_khz == OMNI_TICKS_CANARY_U32);                            // | || [A.2.1] F_CNRY  ||
  probe = omni_ticks_fallback_cfg();                                                                                 // | || [A.2.1] F_RST5  ||
  probe.mode_mask = OMNI_TICKS_NARROWED_MODE;                                                                        // | || [A.2.1] F_NRW   ||
  flt_ok = flt_ok && (omni_ticks_validate_cfg(&probe) == OMNI_TICKS_AWAIT);                                          // | || [A.2.1] F_CHK9  ||
  return (math_ok && chr_ok && flt_ok) ? OMNI_TICKS_PROCEED : OMNI_TICKS_HALT;                                     // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Quad-state T4 self-audit joining Section 1 & Section 2 via meet (+1/0/-1/-2). */                          // | || [A.2.1] DOC_T4A ||
OMNI_NODISCARD static inline enum omnicode_ticks_status                                                              // | || [A.2.1] FN_T4A  ||
omni_ticks_t4_self_audit(void) OMNI_NOEXCEPT {                                                                       // | || [A.2.1] FN_T4AB ||
  return omni_ticks_t4_meet(omni_ticks_sec1_always_pass(true), omni_ticks_sec2_never_fail());                      // ==| || [A.2.1] T4A_RET ||
}                                                                                                                    // | || [A.2.1] END_T4A ||
/** @brief Boolean Leaf 0 self-audit returning true iff T4 self-audit reaches >= 0:AWAIT. */                         // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_ticks_self_audit(void) OMNI_NOEXCEPT {                                        // | || [A.2.1] FN_SA   ||
  return omni_ticks_t4_self_audit() >= OMNI_TICKS_AWAIT;                                                           // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Triad Gate | Z=0 ASSERTIONS ]----------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Evaluates caller cfg + 2-bit provenance against live Section 2 self-audit in 1 pass.                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates Micro -SI execution control cleanly from Macro CPI- ground clarity without re-resolving.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Single-pass triad_gate_core_ resolves cfg once and hands resolved cfg/src up to Flight Card.        | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 0x0F/kHz ok | 0:AWAIT fallback/narrow | -1:ROLLBACK bad rev/kHz | NULL:HALT lock breach.    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Single-Pass Live Triad Gate Core ]----------------------------------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Single-pass Section 3 live triad gate returning resolved cfg & provenance. */                             // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_triad_gate_core_(                                 // | || [A.3.1] FN_TGC1 ||
    const omnicode_ticks_cfg_t *cfg,                                                                                 // | || [A.3.1] FN_TGC2 ||
    omnicode_ticks_source_t caller_src,                                                                              // | || [A.3.1] FN_TGC3 ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC4 ||
    omnicode_ticks_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [A.3.1] FN_TGC5 ||
    omnicode_ticks_source_t *OMNI_RESTRICT out_src                                                                   // | || [A.3.1] FN_TGC6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC7 ||
  omnicode_ticks_cfg_t tmp_cfg = OMNI_TICKS_DEFAULT_CFG;                                                             // | || [A.3.1] TG_CFG  ||
  omnicode_ticks_source_t tmp_src = OMNI_TICKS_SRC_FALLBACK;                                                         // | || [A.3.1] TG_SRC  ||
  enum omnicode_ticks_status rst;                                                                                    // | || [A.3.1] TG_ST   ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_TICKS_HALT);                                                                      // | || [A.3.1] TG_TRP  ||
  rst = omni_ticks_resolve_cfg_from(cfg, caller_src, &tmp_cfg, &tmp_src);                                            // | || [A.3.1] TG_RES  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_TICKS_HALT, OMNI_TICKS_HALT);                                                       // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_TICKS_ROLLBACK, OMNI_TICKS_ROLLBACK);                                                    // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_TICKS_PROCEED, OMNI_TICKS_PROCEED);                                                      // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_TICKS_AWAIT, OMNI_TICKS_AWAIT, OMNI_TICKS_HALT);                                // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller ticks policy card. */                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_triad_gate(                                       // | || [A.3.1] FN_TG   ||
    const omnicode_ticks_cfg_t *cfg) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] ARG_TG  ||
  return omni_ticks_triad_gate_core_(                                                                                // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_TICKS_SRC_DATA, omni_ticks_sec2_never_fail() == OMNI_TICKS_PROCEED,                                  // | || [A.3.1] TG_DL2  ||
      (omnicode_ticks_cfg_t *)OMNI_NULL, (omnicode_ticks_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] TG_DL3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x01 baton readiness for calendar.h/pacer.h, 4-Signal Quad & DAR_MAP coordinates.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 exports deterministic ns/us/ms & <chronos> cleanly one layer up without cycles.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes cross-unit round-trip parity; A.4.2 maps all 4 signals and DAR_MAP to time.toml.       | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x01 & roundtrip ok | 0:AWAIT reserved | -1:ROLLBACK drift | NULL:HALT emergence err. | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton Emergence Probe ]------------------------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking forward 0x01 baton & tick<->ns round-trip parity. */                   // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_edge_probe(void) OMNI_NOEXCEPT {                  // | || [A.4.1] FN_EDG  ||
  uint64_t ns_rt = 0ULL;                                                                                             // | || [A.4.1] E_NS    ||
  uint64_t tk_rt = 0ULL;                                                                                             // | || [A.4.1] E_TK    ||
  const bool ok = ((uint32_t)OMNI_TICKS_BATON_BIT == 0x01U)                                                          // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_TICKS_CUMULATIVE_MASK == 0x01U)                                                             // | || [A.4.1] E_OK2   ||
      && (omni_ticks_to_ns(16667ULL, 1000U, &ns_rt) == OMNI_TICKS_PROCEED)                                           // | || [A.4.1] E_OK3   ||
      && (omni_ns_to_ticks(ns_rt, 1000U, &tk_rt) == OMNI_TICKS_PROCEED) && (tk_rt == 16667ULL);                      // | || [A.4.1] E_OK4   ||
  return ok ? OMNI_TICKS_PROCEED : OMNI_TICKS_HALT;                                                                // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x0601..0x0606) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> 128b mul_div, 0x01 baton & 0x0F mode clean | 0:CATCH -> fallback/narrowed (0x0606)     | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> zero den/overflow/backwards (0x0603..0605) | NULL:TRIP -> void/MONO_LOCK (0x0601..02)  | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=ticks.h:O.3..O.4    | res=R20 | code=T0.F2E.TICKS.ERR_DISARMED_MONO_LOCK | 0xF3     | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=ticks.h:B.1..B.2    | res=R10 | code=T0.F2E.TICKS.ERR_VOID_REV_OR_POISON | 0xFF     | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=ticks.h:B.3..cfg    | res=R15 | code=T0.F2E.TICKS.ERR_BACKWARDS_OR_BAD_CFG | 0xFB   | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=calendar.h+pacer.h  | res=R5  | code=T0.F2E.TICKS.ERR_MULDIV_OVERFLOW | 0xF9        | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Macro Clarity, Audit Verdict & Proof Sheet | Z=0 PROOF_SHEET ]---------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Macro CPI- clarity, composite audit_verdict() & Valid/Sound proof sheet summary.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 Flight Card & downstream calendar.h one clean ground verdict over Floor 0/2A + Ticks. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Checks Floor 0/2A readiness once and meets A.1..A.4 verdicts without redundant self-audit passes.   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Upstream Readiness Helper, Macro Clarity & Composite Audit Verdict ]------------------------------- | || [A.5.1] PROOF   ||
/** @brief Internal O(1) cross-ladder baton probe (Floor 0 0xFF & Floor 2A 0x01). */                                 // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_ticks_upstreams_ready_(void) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_UPR  ||
  const uint32_t pre_m = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                         // | || [A.5.1] UPR_0   ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1A  ||
      && (pre_m == (uint32_t)OMNI_TICKS_UPSTREAM_PRELUDE_MASK)                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_TICKS_UPSTREAM_CODES_BIT);                              // ==| || [A.5.1] UPR_3   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & Floor 0/2A upstreams on CPI- rail. */                 // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_ticks_cpi_signal                                                          // | || [A.5.1] RET_MAC ||
omni_ticks_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_ticks_upstreams_ready_();                                                                  // | || [A.5.1] MAC_UP  ||
  enum omnicode_ticks_status s24;                                                                                    // | || [A.5.1] MAC_24  ||
  enum omnicode_ticks_status s_ground;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_TICKS_CPI_TRIP);                                                                    // | || [A.5.1] MAC_TRP ||
  s24 = omni_ticks_t4_meet(omni_ticks_sec2_never_fail(), omni_ticks_edge_probe());                                   // | || [A.5.1] MAC_C1  ||
  s_ground = omni_ticks_t4_meet(omni_ticks_sec1_always_pass(true), s24);                                             // | || [A.5.1] MAC_CGN ||
  return omni_ticks_macro_from_ground(s_ground);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 ticks proof sections & Twin-Rail ground via T4 meet-lattice. */                             // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_audit_verdict(                                    // | || [A.5.1] FN_VRD  ||
    const omnicode_ticks_cfg_t *cfg) OMNI_NOEXCEPT {                                                                 // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_ticks_upstreams_ready_();                                                                  // | || [A.5.1] VRD_UP  ||
  const enum omnicode_ticks_status s1 = OMNI_CATCH_OR(                                                               // | || [A.5.1] RUN_S1A ||
      up_ok, omni_ticks_sec1_always_pass(true), OMNI_TICKS_HALT);                                                    // | || [A.5.1] RUN_S1B ||
  const enum omnicode_ticks_status s2 = omni_ticks_sec2_never_fail();                                                // | || [A.5.1] RUN_S2  ||
  const enum omnicode_ticks_status s3 = omni_ticks_triad_gate_core_(                                                 // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_TICKS_SRC_DATA, s2 == OMNI_TICKS_PROCEED,                                                            // | || [A.5.1] RUN_S3B ||
      (omnicode_ticks_cfg_t *)OMNI_NULL, (omnicode_ticks_source_t *)OMNI_NULL);                                      // | || [A.5.1] RUN_S3C ||
  const enum omnicode_ticks_status s4 = omni_ticks_edge_probe();                                                     // | || [A.5.1] RUN_S4  ||
  const enum omnicode_ticks_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                    // | || [A.5.1] VRD_M1  ||
      up_ok, omni_ticks_macro_from_ground(omni_ticks_t4_meet(s1, omni_ticks_t4_meet(s2, s4))),                       // | || [A.5.1] VRD_M2  ||
      OMNI_TICKS_CPI_TRIP);                                                                                          // | || [A.5.1] VRD_M3  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_ticks_t4_meet(omni_ticks_cpi_to_si(macro_cpi), s3), OMNI_TICKS_HALT);                            // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves exact 128-bit tick scaling, backwards-jump guards & horizon checks work cleanly : || [A.6] HUMAN     ||
// ||   :   before calendars, pacers, or Sabbath clocks depend on hardware time.                                        : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 0 4x4 bench pinning 10 static calipers, 1 OMNI_TRIPWIRE,      : || [A.6] ENGINE    ||
// ||   :   128b mul_div edge cases, <chronos> offset, 9 lenses, 0x0601..0x0606 traps, Macro CPI- & DAR_MAP table.      : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (0x01 baton -> calendar.h).   | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Ticks Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready().  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes forward only after 128b math, bounds & Floor 0/2A upstreams clear.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & exports omni_ticks_is_ready().             | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 0 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_flight_card_resolved_(                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_ticks_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_ticks_source_t caller_src,                                                                              // | || [C.1.1] FN_FCR2S||
    omnicode_ticks_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [C.1.1] FN_FCR3 ||
    omnicode_ticks_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_FCR4 ||
    omnicode_ticks_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_ticks_cfg_t res_cfg = OMNI_TICKS_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_ticks_source_t res_src = OMNI_TICKS_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_ticks_upstreams_ready_();                                                                  // | || [C.1.1] UP_OK   ||
  const enum omnicode_ticks_status s1 = OMNI_CATCH_OR(                                                               // | || [C.1.1] RUN_S1A ||
      up_ok, omni_ticks_sec1_always_pass(true), OMNI_TICKS_HALT);                                                    // | || [C.1.1] RUN_S1B ||
  const enum omnicode_ticks_status s2 = omni_ticks_sec2_never_fail();                                                // | || [C.1.1] RUN_S2  ||
  const enum omnicode_ticks_status s3 = omni_ticks_triad_gate_core_(                                                 // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_TICKS_PROCEED, &res_cfg, &res_src);                                                // | || [C.1.1] RUN_S3B ||
  const enum omnicode_ticks_status s4 = omni_ticks_edge_probe();                                                     // | || [C.1.1] RUN_S4  ||
  const enum omnicode_ticks_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                    // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_ticks_macro_from_ground(omni_ticks_t4_meet(s1, omni_ticks_t4_meet(s2, s4))),                       // | || [C.1.1] RUN_MC2 ||
      OMNI_TICKS_CPI_TRIP);                                                                                          // | || [C.1.1] RUN_MC3 ||
  const enum omnicode_ticks_status final_st = OMNI_CATCH_OR(                                                         // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_ticks_t4_meet(omni_ticks_cpi_to_si(macro_cpi), s3), OMNI_TICKS_HALT);                              // | || [C.1.1] TWIN_M2 ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_ticks_t4_meet(final_st, OMNI_TICKS_ROLLBACK);                                                        // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_TICKS_AWAIT)) {                                                                     // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_TICKS_CUMULATIVE_MASK;                                                                // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_TICKS_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->nominal_khz = res_cfg.nominal_khz;                                                                       // | || [C.1.1] ST_KHZ  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_TICKS_UPSTREAM_CODES_BIT;                                                  // | || [C.1.1] ST_UPM  ||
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
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_flight_card_from(                                 // | || [C.1.1] FN_FCF1 ||
    const omnicode_ticks_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCF2 ||
    omnicode_ticks_source_t caller_src,                                                                              // | || [C.1.1] FN_FCF3 ||
    omnicode_ticks_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_ticks_flight_card_resolved_(cfg, caller_src,                                                           // | || [C.1.1] FCF_DL1 ||
      (omnicode_ticks_cfg_t *)OMNI_NULL, (omnicode_ticks_source_t *)OMNI_NULL, out_card);                          // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 0 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x01 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_flight_card(                                      // | || [C.1.1] FN_FC1  ||
    const omnicode_ticks_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_ticks_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_ticks_flight_card_from(cfg, OMNI_TICKS_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_execute_from(                                     // | || [C.1.1] FN_EF1  ||
    const omnicode_ticks_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_ticks_source_t caller_src,                                                                              // | || [C.1.1] FN_EF2S ||
    omnicode_ticks_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EF3  ||
    omnicode_ticks_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF4  ||
    omnicode_ticks_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_ticks_flight_card_t card;                                                                                 // | || [C.1.1] EX_CRD  ||
  omnicode_ticks_cfg_t res_cfg = OMNI_TICKS_DEFAULT_CFG;                                                             // | || [C.1.1] EX_RCF  ||
  omnicode_ticks_source_t res_src = OMNI_TICKS_SRC_FALLBACK;                                                         // | || [C.1.1] EX_RSR  ||
  const enum omnicode_ticks_status card_st =                                                                         // | || [C.1.1] EX_BL1  ||
      omni_ticks_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                  // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_TICKS_HALT);                                                // | || [C.1.1] EX_WHL  ||
    const enum omnicode_ticks_status final_st = omni_ticks_t4_meet(card_st, OMNI_TICKS_ROLLBACK);                    // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_TICKS_HALT, OMNI_TICKS_ROLLBACK);                           // | || [C.1.1] EX_NM1  ||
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
/** @brief Sandwich-Effect closing gate: routes through Block 4 Flight Card before commit. */                        // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_ticks_status omni_ticks_execute(                                          // | || [C.1.1] FN_EX1  ||
    const omnicode_ticks_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_ticks_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EX3  ||
    omnicode_ticks_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_ticks_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_ticks_execute_from(cfg, OMNI_TICKS_SRC_DATA, out_cfg, out_src, out_card);                            // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 0 Flight Card commits baton 0x01 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_ticks_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_ticks_cfg_t act_cfg = OMNI_TICKS_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_ticks_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_ticks_status st = omni_ticks_flight_card(&act_cfg, &card);                                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_TICKS_AWAIT) && (card.commit_ok != 0U)                                                          // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_TICKS_CUMULATIVE_MASK);                                                 // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, valid kHz & 128b math ok; b=0x01 )          | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback or narrowed mode; b=0x01 )             | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> zero den, overflow, backwards; b=0 )       | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> MONO_LOCK off, void rev or Floor 0/2A upstream breach )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives calendar.h (0x03), pacer.h (0x07), time.h & ASM TUs verifiable identity & C++ closure.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[calendar.h, pacer.h, time.h, registers(@-6)]        | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2E Leaf 0 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_TICKS_HEADER_ID "omnicode.track0.bedrock.time.ticks.h"                                                  // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2E Leaf 0 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_TICKS_SEALED OMNI_U_CONST(1)                                                                          // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving every 128-bit tick scale, monotonic delta, and     : || [C.5] HUMAN     ||
// ||   :   horizon check agrees without float or libc before passing baton 0x01 upward to calendar.h and pacer.h.      : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Floor 0/2A readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly ahead of time/calendar.h.   : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, valid kHz & 128b math ok, baton 0x01 out.         : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback or narrowed mode rests cleanly.        : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; zero den, overflow, backwards or stale rev refused.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; MONO_LOCK off, void rev or Floor 0/2A upstream breach locked.    : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 2 Kings 6:32 (open:WEB) [C39.230[++00+]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "But Elisha was sitting in his house, and the elders were sitting with him; and [the king] sent a man from" : || [C.5] THIRD_TXT ||
// ||   :   "before him: but before the messenger came to him, he said to the elders, See you how this son of a"        : || [C.5] THIRD_TX2 ||
// ||   :   "murderer has sent to take away my head? behold, when the messenger comes, shut the door, and hold the"     : || [C.5] THIRD_TX3 ||
// ||   :   "door fast against him: isn't the sound of his master's feet behind him?"                                   : || [C.5] THIRD_TX4 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_TIME_TICKS_H */
