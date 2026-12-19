// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2E Leaf 2 Kairos Pacer    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 64B pacer, <kairos>, <still> & 0xFC.     | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 2 pacer.h brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/time/pacer.h                       | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.time.pacer.h                                                             | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2E Leaf 2 (64B Fixed-Step Pacer, Kairos, Sabbath <still> & Watchdog ABI) | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_time_leaf_2                                                              | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Floor 2E Time Substrate (Deterministic Fixed-Step, Kairos & Sabbath Pacer)      | || [M.4] SYSTEM    ||
// || | @role          64B Nanosecond Fixed-Step Loop, Integer Alpha Q16/1k, <kairos>, Sabbath <still> & 0xFC Watchdog  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2E Capstone Leaf 2 Cumulative 0x07)     | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) per-frame step/clamp/alpha/kairos, exact 64B 1-cacheline POD + 16B cfg + 20B Flight Card    | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_kairos_pacer | asm_safe                                             | || [EXT] FORMAT    ||
// || | @width_ladder  step_us [250..1M] -> 64B accum -> Q16/1k alpha -> Kairos [-100..+100] -> 0xFD/0xF6/0xF5/0xFC     | || [EXT] LADDER    ||
// || | @envelope      ZERO_FLOAT | DELTA [16..1000]ms | SUB [1..16] | MODE=0x08..0x0F | BATON=0x04/0x07 | 0x060D..13   | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:time_pacer subsystems:3 class:c_header floor:2 leaf:2                   | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: time/calendar.h (0x03) | out: time.h (0x07), capabilities/bus.h, sabbath/, cornerstone       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero float/double; exact [16..1000]ms & [1..16] substep bus.h parity; 64B cacheline state POD.| || [M.6] INVAR 2   ||
// || |                3. Intentional Sabbath <still> rest/resume never triggers spiral clamps or 0xFC watchdog trips.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 104:23                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Man goeth forth unto his work and to his labour until the evening."                                        : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Acts 15:21                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "For Moses from generations of old has in every city those who preach him, being read in the synagogues"    : || [Z:-1] LIGHT    ||
// ||   :   "every Sabbath."                                                                                            : || [Z:-1] LIGHT+   ||
// ||   : @principle     Pace fixed steps steadily within bounded deltas, honor Sabbath stillness & trap real stalls    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:6e0ad5db2cf1e7fd46f07003:e67f45e028bfa450ceb7289668e0a98e2a16fccf795d8af9      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Keeps game and system loops ticking smoothly without runaway catch-up spirals, lets  : || [M.8] HUMAN     ||
// ||   :     the system pause cleanly for Sabbath rest and resume without false alarms, and traps true stalls.         : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Capstone Floor 2E Leaf 2 (0x04/0x07) providing a 64B 1-cacheline POD, : || [M.8] ENGINE    ||
// ||   :     Q16/permille integer alpha, <kairos> deadband -> 0xFD/0xF6/0xF5, ARINC 653 deadline & 0xFC watchdog trap. : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 64B Kairos pacer, Sabbath <still>, bus.h corridor & V2 seal locked; yielding Static X -> Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Pacer Intake, Clamps & PODs       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2E Leaf 2 Pacer Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2E Capstone Leaf 2.     | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 1 Intake & Extern-C     : Includes bedrock/time/calendar.h (0x03) & opens extern "C".           | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, bus.h delta/substep rails, Kairos/watchdog clamps & 0x04/0x07. | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 6 clamped valves, 64B state + 16B cfg + 20B Flight Card. | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience pacer model + verified class=c_header intake posture.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2E Leaf 2 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across time.h/sabbath/cornerstone while anchoring clangd to one pacer root.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_TIME_PACER_H outside !__ASSEMBLER__ for full GAS .S parity.           | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2E Leaf 2 64B Fixed-Step Pacer, Kairos & Sabbath <still> ABI. */                      // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_TIME_PACER_H                                                                         // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_TIME_PACER_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf 1 Calendar Intake & Extern-C Guard | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 2E Leaf 1 bedrock/time/calendar.h (0x03) and opens extern "C" outside !__ASSEMBLER__.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict linear DAG (Leaf 2 -> Leaf 1 -> Leaf 0 -> Floor 2A/0) and keeps GAS ASM builds pure.| || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes calendar.h before !__ASSEMBLER__ so ASM inherits Rev 5, 0x03 upstream & 0x04/0x07 batons.  | || [O.2] DOC_HOW   ||
#include "bedrock/time/calendar.h"                                                                                   // | || [O.2] CALENDAR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Fixed-Step/Bus Corridor, Kairos, Watchdog & Baton Axioms | Z=0 AXIOMS ]----------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, step/delta/substep/deadband/watchdog clamps, Q16/1k alpha & 0x04/0x07 baton pins.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across fixed-step loops, Sabbath rest/resume & 0xFC watchdog tripwires.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 2 constants; O.3.2 mirrors axioms as hoverable enums, flags & fault probes.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Corridor Clamps, Alpha Scales, Mode & Baton Pins ]-------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2E Leaf 2 pacer ABI interface revision pin (Rev 5). */                                    // | || [O.3.1] DOC_REV ||
#define OMNI_PACER_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] REV=5     ||
#if (OMNI_TIME_INTERFACE_REV != OMNI_PACER_INTERFACE_REV)                                                            // | || [O.3.1] CLM_TRV ||
#error "O.3 OMNI_TIME_INTERFACE_REV diverged from OMNI_PACER_INTERFACE_REV (5)"                                      // | || [O.3.1] ERR_TRV ||
#endif                                                                                                               // | || [O.3.1] END_TRV ||
/** @brief Immutable minimum fixed-step duration (250 us = 4,000 Hz ceiling). */                                     // | || [O.3.1] DOC_SMN ||
#define OMNI_PACER_STEP_US_MIN_ABS OMNI_U_CONST(250)                                                                 // | || [PIN] SMN=250   ||
/** @brief Quarantined default fixed-step duration (16,667 us ~= 60 Hz). */                                          // | || [O.3.1] DOC_SDF ||
#define OMNI_PACER_STEP_US_DEFAULT_ABS OMNI_U_CONST(16667)                                                           // | || [PIN] SDF=16667 ||
/** @brief Immutable maximum fixed-step duration (1,000,000 us = 1 Hz floor). */                                     // | || [O.3.1] DOC_SMX ||
#define OMNI_PACER_STEP_US_MAX_ABS OMNI_U_CONST(1000000)                                                             // | || [PIN] SMX=1M    ||
/** @brief Immutable minimum spiral-of-death delta clamp (16 ms; capabilities/bus.h parity). */                      // | || [O.3.1] DOC_DMN ||
#define OMNI_PACER_DELTA_MS_MIN_ABS OMNI_U_CONST(16)                                                                 // | || [PIN] DMN=16    ||
/** @brief Quarantined default spiral-of-death delta clamp (100 ms; capabilities/bus.h parity). */                   // | || [O.3.1] DOC_DDF ||
#define OMNI_PACER_DELTA_MS_DEFAULT_ABS OMNI_U_CONST(100)                                                            // | || [PIN] DDF=100   ||
/** @brief Immutable maximum spiral-of-death delta clamp (1,000 ms; capabilities/bus.h parity). */                   // | || [O.3.1] DOC_DMX ||
#define OMNI_PACER_DELTA_MS_MAX_ABS OMNI_U_CONST(1000)                                                               // | || [PIN] DMX=1000  ||
/** @brief Immutable minimum substeps per frame (1; capabilities/bus.h parity). */                                   // | || [O.3.1] DOC_BMN ||
#define OMNI_PACER_SUBSTEPS_MIN_ABS OMNI_U_CONST(1)                                                                  // | || [PIN] BMN=1     ||
/** @brief Quarantined default substeps per frame (3; capabilities/bus.h parity). */                                 // | || [O.3.1] DOC_BDF ||
#define OMNI_PACER_SUBSTEPS_DEFAULT_ABS OMNI_U_CONST(3)                                                              // | || [PIN] BDF=3     ||
/** @brief Immutable maximum substeps per frame (16; capabilities/bus.h parity). */                                  // | || [O.3.1] DOC_BMX ||
#define OMNI_PACER_SUBSTEPS_MAX_ABS OMNI_U_CONST(16)                                                                 // | || [PIN] BMX=16    ||
/** @brief Immutable minimum Kairos deadband percentage (10%). */                                                    // | || [O.3.1] DOC_KMN ||
#define OMNI_PACER_KAIROS_DB_MIN_ABS OMNI_U_CONST(10)                                                                // | || [PIN] KMN=10    ||
/** @brief Quarantined default Kairos deadband percentage (50%). */                                                  // | || [O.3.1] DOC_KDF ||
#define OMNI_PACER_KAIROS_DB_DEFAULT_ABS OMNI_U_CONST(50)                                                            // | || [PIN] KDF=50    ||
/** @brief Immutable maximum Kairos deadband percentage (90%). */                                                    // | || [O.3.1] DOC_KMX ||
#define OMNI_PACER_KAIROS_DB_MAX_ABS OMNI_U_CONST(90)                                                                // | || [PIN] KMX=90    ||
/** @brief Immutable minimum consecutive clamped frames before 0xFC watchdog trip (1). */                            // | || [O.3.1] DOC_WMN ||
#define OMNI_PACER_WATCHDOG_MIN_ABS OMNI_U_CONST(1)                                                                  // | || [PIN] WMN=1     ||
/** @brief Quarantined default consecutive clamped frames before 0xFC watchdog trip (120). */                        // | || [O.3.1] DOC_WDF ||
#define OMNI_PACER_WATCHDOG_DEFAULT_ABS OMNI_U_CONST(120)                                                            // | || [PIN] WDF=120   ||
/** @brief Immutable maximum consecutive clamped frames before 0xFC watchdog trip (3,600). */                        // | || [O.3.1] DOC_WMX ||
#define OMNI_PACER_WATCHDOG_MAX_ABS OMNI_U_CONST(3600)                                                               // | || [PIN] WMX=3600  ||
/** @brief Integer interpolation alpha permille scale (1,000 -> [0..999]). */                                        // | || [O.3.1] DOC_A1K ||
#define OMNI_PACER_ALPHA_PERMILLE_SCALE OMNI_U_CONST(1000)                                                           // | || [PIN] ALPH_1K   ||
/** @brief Integer interpolation alpha Q16.16 scale (65,536 -> [0..65535]). */                                       // | || [O.3.1] DOC_AQ1 ||
#define OMNI_PACER_ALPHA_Q16_SCALE OMNI_U_CONST(65536)                                                               // | || [PIN] ALPH_Q16  ||
/** @brief Mode lane bit 0: nanosecond fixed-step accumulator & spiral clamp active (0x01). */                       // | || [O.3.1] DOC_M0  ||
#define OMNI_PACER_MODE_FIXED_STEP OMNI_U_CONST(0x01)                                                                // | || [PIN] MODE_STP  ||
/** @brief Mode lane bit 1: <kairos> balance deadband & Tryte5 projection active (0x02). */                          // | || [O.3.1] DOC_M1  ||
#define OMNI_PACER_MODE_KAIROS OMNI_U_CONST(0x02)                                                                    // | || [PIN] MODE_KAI  ||
/** @brief Mode lane bit 2: Sabbath <still> rest/resume & ARINC 653 deadlines active (0x04). */                      // | || [O.3.1] DOC_M2  ||
#define OMNI_PACER_MODE_SABBATH_DEADLINE OMNI_U_CONST(0x04)                                                          // | || [PIN] MODE_SAB  ||
/** @brief Mode lane bit 3: mandatory 0xFC WATCHDOG_LOCK armed (0x08). */                                            // | || [O.3.1] DOC_M3  ||
#define OMNI_PACER_MODE_WATCHDOG_LOCK OMNI_U_CONST(0x08)                                                           // ==| || [PIN] WDG_LCK   ||
/** @brief Full 4-lane Leaf 2 pacer mode mask (0x0F). */                                                             // | || [O.3.1] DOC_MAL ||
#define OMNI_PACER_MODE_ALL OMNI_U_CONST(0x0F)                                                                     // ==| || [PIN] MODE_0F   ||
/** @brief Required upstream Floor 2E Leaf 1 calendar.h cumulative baton mask (0x03). */                             // | || [O.3.1] DOC_UP1 ||
#define OMNI_PACER_UPSTREAM_CAL_MASK OMNI_U_CONST(0x03)                                                              // | || [PIN] UP_CAL_03 ||
/** @brief Floor 2E Leaf 2 own DAG bit (0x04 = pacer.h). */                                                          // | || [O.3.1] DOC_LBT ||
#define OMNI_PACER_LEAF_BIT OMNI_U_CONST(0x04)                                                                       // | || [PIN] LEAF_04   ||
/** @brief Floor 2E Leaf 2 baton bit handed forward to time.h hub (0x04). */                                         // | || [O.3.1] DOC_BTB ||
#define OMNI_PACER_BATON_BIT OMNI_PACER_LEAF_BIT                                                                   // ==| || [PIN] BATON_04  ||
/** @brief Cumulative Floor 2E mask through Capstone Leaf 2 (ticks|calendar|pacer = 0x07). */                        // | || [O.3.1] DOC_CMK ||
#define OMNI_PACER_CUMULATIVE_MASK OMNI_U_CONST(0x07)                                                              // ==| || [PIN] CUMUL_07  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x07). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_PACER_BATON_MASK OMNI_PACER_CUMULATIVE_MASK                                                             // | || [PIN] BMASK_07  ||
/** @brief Exact ABI byte size of omnicode_pacer_cfg_t POD (16 B, 0 pad). */                                         // | || [O.3.1] DOC_CFB ||
#define OMNI_PACER_CFG_BYTES OMNI_U_CONST(16)                                                                        // | || [PIN] CFG_16B   ||
/** @brief Exact ABI byte size of 1-cacheline omnicode_pacer_state_t POD (64 B, 0 pad). */                           // | || [O.3.1] DOC_STB ||
#define OMNI_PACER_STATE_BYTES OMNI_U_CONST(64)                                                                    // ==| || [PIN] ST_64B    ||
/** @brief Exact ABI byte size of omnicode_pacer_flight_card_t POD (20 B, 0 pad). */                                 // | || [O.3.1] DOC_FCB ||
#define OMNI_PACER_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Frame Flags & Fault-Probe Constants (!__ASSEMBLER__) ]-------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2E Leaf 2 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_pacer_axioms {                                                                                         // | || [O.3.2] EN_AX   ||
  OMNI_PACER_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 2 ABI version pin. */                                  // | || [AX] REV=5      ||
  OMNI_PACER_AXIOM_CFG_BYTES = 16,  /**< Fixed 16-byte Leaf 2 policy POD size. */                                    // | || [AX] CFG=16     ||
  OMNI_PACER_AXIOM_STATE_BYTES = 64,/**< Fixed 64-byte 1-cacheline pacer state POD size. */                          // | || [AX] ST=64      ||
  OMNI_PACER_AXIOM_FC_BYTES = 20,   /**< Fixed 20-byte Leaf 2 Flight Card size. */                                   // | || [AX] FC=20      ||
  OMNI_PACER_AXIOM_BATON = 0x04,    /**< Floor 2E Leaf 2 own baton bit (0x04). */                                    // | || [AX] BATON=0X04 ||
  OMNI_PACER_AXIOM_CUMUL = 0x07     /**< Cumulative Floor 2E mask (0x07). */                                         // | || [AX] CUMUL=0X07 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief frame_flags bits: 0..4 substeps, 5 clamped, 6 Sabbath rest, 7 initialized. */                             // | || [O.3.2] DOC_FF  ||
#define OMNI_PACER_FLAG_SUBSTEP_MASK ((uint8_t)OMNI_U_CONST(0x1F))                                                   // | || [PIN] FF_SUB    ||
#define OMNI_PACER_FLAG_LAST_CLAMPED ((uint8_t)OMNI_U_CONST(0x20))                                                   // | || [PIN] FF_CLM    ||
#define OMNI_PACER_FLAG_SABBATH_REST ((uint8_t)OMNI_U_CONST(0x40))                                                   // | || [PIN] FF_REST   ||
#define OMNI_PACER_FLAG_INITIALIZED ((uint8_t)OMNI_U_CONST(0x80))                                                    // | || [PIN] FF_INIT   ||
/** @brief Fault-injection probe constants for Leaf 2 pacer Block 4 A.2 bench. */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_PACER_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                             // | || [PIN] VOID_0    ||
#define OMNI_PACER_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                       // | || [PIN] VOID_16   ||
#define OMNI_PACER_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_R4  ||
#define OMNI_PACER_POISON_NO_WDG_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                  // | || [PIN] NO_WL_07  ||
#define OMNI_PACER_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                    // | || [PIN] HI_MD_1F  ||
#define OMNI_PACER_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                       // | || [PIN] NRW_0B    ||
#define OMNI_PACER_CANARY_STEP ((uint32_t)0xFA015EEDUL)                                                              // | || [PIN] CANARY    ||
/** @brief Saturating counter ceiling & Kairos percentage scale hoisted out of Block 3. */                           // | || [O.3.2] DOC_SAT ||
#define OMNI_PACER_U16_SAT_MAX 0xFFFFU                                                                               // | || [PIN] U16_SAT   ||
#define OMNI_PACER_PCT_SCALE 100ULL                                                                                  // | || [PIN] PCT_100   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Pacer Policy Clamps & 64B/16B/20B Twin-Rail PODs | Z=0 FALLBACK ]-------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 6 Leaf 2 valves & defines 64B state + 16B cfg + 20B Flight Card.| || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps step_us, bus.h delta/substeps, Kairos deadband & watchdog tunable inside immutable O.3 walls. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 6 valves; O.4.3 emits PODs & provenance helpers.                  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_PACER_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_PACER_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_PACER_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2E Leaf 2 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_PACER_HAS_GEN_CONFIG                                                        // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_PACER_DEF_MODE_MASK) && defined(OMNI_PACER_DEF_MODE_HEX)                                           // | || [O.4.1] BR_HEX  ||
/** @brief Bridge generated bedrock_config.gen.h OMNI_PACER_DEF_MODE_HEX to mode mask. */                            // | || [O.4.1] DOC_BHX ||
#define OMNI_PACER_DEF_MODE_MASK OMNI_PACER_DEF_MODE_HEX                                                             // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if !defined(OMNI_PACER_DEF_MODE_MASK) && defined(OMNI_PACER_DEF_MODE)                                               // | || [O.4.1] BR_MOD  ||
/** @brief Bridge CLI short-form OMNI_PACER_DEF_MODE into DEF_MODE_MASK valve. */                                    // | || [O.4.1] DOC_BRM ||
#define OMNI_PACER_DEF_MODE_MASK OMNI_PACER_DEF_MODE                                                                 // | || [O.4.1] SET_BRM ||
#endif                                                                                                               // | || [O.4.1] END_BRM ||
#if (OMNI_PACER_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_PACER_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_PACER_DEF_MODE_MASK) || defined(OMNI_PACER_STEP_US)                                               // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE or STEP_US override was set. */                               // | || [O.4.1] DOC_IN2 ||
#define OMNI_PACER_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_PACER_MAX_DELTA_MS) || defined(OMNI_PACER_MAX_SUBSTEPS)                                           // | || [O.4.1] CHK_I2B ||
/** @brief Compile-time provenance: 1 when -D MAX_DELTA_MS or MAX_SUBSTEPS was set. */                               // | || [O.4.1] DOC_I2B ||
#define OMNI_PACER_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_O2B ||
#elif defined(OMNI_PACER_KAIROS_DEADBAND_PCT) || defined(OMNI_PACER_WATCHDOG_FRAMES)                                 // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D KAIROS_DEADBAND_PCT or WATCHDOG_FRAMES set. */                         // | || [O.4.1] DOC_IN3 ||
#define OMNI_PACER_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 pacer fallback defaults apply. */                      // | || [O.4.1] DOC_IN0 ||
#define OMNI_PACER_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Pacer Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_PACER_DEF_MODE_MASK                                                                                     // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 2 mode mask (default 0x0F; bit 3 WATCHDOG_LOCK mandatory). */                    // | || [O.4.2] DOC_MOD ||
#define OMNI_PACER_DEF_MODE_MASK OMNI_PACER_MODE_ALL                                                                 // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_PACER_DEF_MODE_MASK */                                                                                // | || [O.4.2] END_MOD ||
#ifndef OMNI_PACER_STEP_US                                                                                           // | || [O.4.2] IF_STP  ||
/** @brief Quarantined default fixed-step in microseconds (16,667 us, clamped [250..1M]). */                         // | || [O.4.2] DOC_STP ||
#define OMNI_PACER_STEP_US OMNI_PACER_STEP_US_DEFAULT_ABS                                                            // | || [DFLT] STP=16K  ||
#endif /* OMNI_PACER_STEP_US */                                                                                      // | || [O.4.2] END_STP ||
#ifndef OMNI_PACER_MAX_DELTA_MS                                                                                      // | || [O.4.2] IF_DLT  ||
/** @brief Quarantined default spiral clamp delta in ms (100 ms, clamped [16..1000]). */                             // | || [O.4.2] DOC_DLT ||
#define OMNI_PACER_MAX_DELTA_MS OMNI_PACER_DELTA_MS_DEFAULT_ABS                                                      // | || [DFLT] DLT=100  ||
#endif /* OMNI_PACER_MAX_DELTA_MS */                                                                                 // | || [O.4.2] END_DLT ||
#ifndef OMNI_PACER_MAX_SUBSTEPS                                                                                      // | || [O.4.2] IF_SUB  ||
/** @brief Quarantined default max fixed substeps per frame (3, clamped [1..16]). */                                 // | || [O.4.2] DOC_SUB ||
#define OMNI_PACER_MAX_SUBSTEPS OMNI_PACER_SUBSTEPS_DEFAULT_ABS                                                      // | || [DFLT] SUB=3    ||
#endif /* OMNI_PACER_MAX_SUBSTEPS */                                                                                 // | || [O.4.2] END_SUB ||
#ifndef OMNI_PACER_KAIROS_DEADBAND_PCT                                                                               // | || [O.4.2] IF_KDB  ||
/** @brief Quarantined default Kairos deadband percentage (50%, clamped [10..90]). */                                // | || [O.4.2] DOC_KDB ||
#define OMNI_PACER_KAIROS_DEADBAND_PCT OMNI_PACER_KAIROS_DB_DEFAULT_ABS                                              // | || [DFLT] KDB=50   ||
#endif /* OMNI_PACER_KAIROS_DEADBAND_PCT */                                                                          // | || [O.4.2] END_KDB ||
#ifndef OMNI_PACER_WATCHDOG_FRAMES                                                                                   // | || [O.4.2] IF_WDG  ||
/** @brief Quarantined default consecutive spiral-clamp frames to trip 0xFC (120, [1..3600]). */                     // | || [O.4.2] DOC_WDG ||
#define OMNI_PACER_WATCHDOG_FRAMES OMNI_PACER_WATCHDOG_DEFAULT_ABS                                                   // | || [DFLT] WDG=120  ||
#endif /* OMNI_PACER_WATCHDOG_FRAMES */                                                                              // | || [O.4.2] END_WDG ||
#if (OMNI_PACER_DEF_MODE_MASK > OMNI_PACER_MODE_ALL)                                                                 // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_PACER_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                              // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_PACER_DEF_MODE_MASK & OMNI_PACER_MODE_WATCHDOG_LOCK) != OMNI_PACER_MODE_WATCHDOG_LOCK)                    // | || [O.4.2] CLM_WLK ||
#error "O.4 OMNI_PACER_DEF_MODE_MASK disarmed mandatory bit 3 OMNI_PACER_MODE_WATCHDOG_LOCK (0x08)"                  // | || [O.4.2] ERR_WLK ||
#endif                                                                                                               // | || [O.4.2] END_CWL ||
#if (OMNI_PACER_STEP_US < OMNI_PACER_STEP_US_MIN_ABS)                                                                // | || [O.4.2] CLM_ST1 ||
#error "O.4 OMNI_PACER_STEP_US fell below immutable O.3 corridor (250)"                                              // | || [O.4.2] ERR_ST1 ||
#endif                                                                                                               // | || [O.4.2] END_ST1 ||
#if (OMNI_PACER_STEP_US > OMNI_PACER_STEP_US_MAX_ABS)                                                                // | || [O.4.2] CLM_ST2 ||
#error "O.4 OMNI_PACER_STEP_US escaped immutable O.3 corridor (1000000)"                                             // | || [O.4.2] ERR_ST2 ||
#endif                                                                                                               // | || [O.4.2] END_CST ||
#if (OMNI_PACER_MAX_DELTA_MS < OMNI_PACER_DELTA_MS_MIN_ABS)                                                          // | || [O.4.2] CLM_DL1 ||
#error "O.4 OMNI_PACER_MAX_DELTA_MS fell below immutable O.3 bus.h corridor (16)"                                    // | || [O.4.2] ERR_DL1 ||
#endif                                                                                                               // | || [O.4.2] END_DL1 ||
#if (OMNI_PACER_MAX_DELTA_MS > OMNI_PACER_DELTA_MS_MAX_ABS)                                                          // | || [O.4.2] CLM_DL2 ||
#error "O.4 OMNI_PACER_MAX_DELTA_MS escaped immutable O.3 bus.h corridor (1000)"                                     // | || [O.4.2] ERR_DL2 ||
#endif                                                                                                               // | || [O.4.2] END_CDL ||
#if (OMNI_PACER_MAX_SUBSTEPS < OMNI_PACER_SUBSTEPS_MIN_ABS)                                                          // | || [O.4.2] CLM_SB1 ||
#error "O.4 OMNI_PACER_MAX_SUBSTEPS fell below immutable O.3 bus.h corridor (1)"                                     // | || [O.4.2] ERR_SB1 ||
#endif                                                                                                               // | || [O.4.2] END_SB1 ||
#if (OMNI_PACER_MAX_SUBSTEPS > OMNI_PACER_SUBSTEPS_MAX_ABS)                                                          // | || [O.4.2] CLM_SB2 ||
#error "O.4 OMNI_PACER_MAX_SUBSTEPS escaped immutable O.3 bus.h corridor (16)"                                       // | || [O.4.2] ERR_SB2 ||
#endif                                                                                                               // | || [O.4.2] END_CSB ||
#if (OMNI_PACER_KAIROS_DEADBAND_PCT < OMNI_PACER_KAIROS_DB_MIN_ABS)                                                  // | || [O.4.2] CLM_KD1 ||
#error "O.4 OMNI_PACER_KAIROS_DEADBAND_PCT fell below O.3 floor (10)"                                                // | || [O.4.2] ERR_KD1 ||
#endif                                                                                                               // | || [O.4.2] END_CK1 ||
#if (OMNI_PACER_KAIROS_DEADBAND_PCT > OMNI_PACER_KAIROS_DB_MAX_ABS)                                                  // | || [O.4.2] CLM_KD2 ||
#error "O.4 OMNI_PACER_KAIROS_DEADBAND_PCT exceeded O.3 ceiling (90)"                                                // | || [O.4.2] ERR_KD2 ||
#endif                                                                                                               // | || [O.4.2] END_CK2 ||
#if (OMNI_PACER_WATCHDOG_FRAMES < OMNI_PACER_WATCHDOG_MIN_ABS)                                                       // | || [O.4.2] CLM_WD1 ||
#error "O.4 OMNI_PACER_WATCHDOG_FRAMES fell below O.3 floor (1)"                                                     // | || [O.4.2] ERR_WD1 ||
#endif                                                                                                               // | || [O.4.2] END_CW1 ||
#if (OMNI_PACER_WATCHDOG_FRAMES > OMNI_PACER_WATCHDOG_MAX_ABS)                                                       // | || [O.4.2] CLM_WD2 ||
#error "O.4 OMNI_PACER_WATCHDOG_FRAMES exceeded O.3 ceiling (3600)"                                                  // | || [O.4.2] ERR_WD2 ||
#endif                                                                                                               // | || [O.4.2] END_CW2 ||
// || | ---[ O.4.3: Twin-Rail Enums, 64B State POD, 16B Cfg POD, 20B Flight Card & Provenance Helpers ]---------------  | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_pacer_source {                                                                                 // | || [O.4.3] SRC_ENM ||
  OMNI_PACER_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                    // | || [O.4.3] SRC_FLB ||
  OMNI_PACER_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                                // | || [O.4.3] SRC_CFG ||
  OMNI_PACER_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                     // | || [O.4.3] SRC_DAT ||
  OMNI_PACER_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                    // | || [O.4.3] SRC_CFD ||
} omnicode_pacer_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI status for Floor 2E Leaf 2 pacer resolution & stepping (+1/0/-1/-2). */                    // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_pacer_status {                                                                                 // | || [O.4.3] ST_ENUM ||
  OMNI_PACER_PROCEED = 1,   /**< +1:PROCEED: steady frame cadence & valid cfg/deadline. */                           // | || [+1] PROCEED    ||
  OMNI_PACER_AWAIT = 0,     /**< 0:AWAIT: fallback, Sabbath <still>, clamped, drag or overspeed. */                  // | || [0] AWAIT       ||
  OMNI_PACER_ROLLBACK = -1, /**< -1:ROLLBACK: bad cfg, backwards clock, null or miss. */                             // | || [-1] ROLLBACK   ||
  OMNI_PACER_HALT = -2      /**< NULL:HALT (-2): 0xFC watchdog stall, void rev or cal breach. */                     // | || [NULL] HALT     ||
} omnicode_pacer_status_t;                                                                                           // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_pacer_cpi_signal {                                                                             // | || [O.4.3] CPI_ENM ||
  OMNI_PACER_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Floor 2E Leaf 2 pacer ground clear. */                      // | || [+1] CPI_CLEAR  ||
  OMNI_PACER_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected config, drag, or <still>. */                   // | || [0] CPI_CATCH   ||
  OMNI_PACER_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on step/deadline/backwards. */                   // | || [-1] CPI_THROW  ||
  OMNI_PACER_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on 0xFC stall or lock off. */                 // | || [NULL] CPI_TRIP ||
} omnicode_pacer_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/** @brief Stack-only 16B POD Leaf 2 pacer policy card (4B align, 0 pad, #[repr(C)] ready). */                       // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_pacer_cfg {                                                                                  // | || [O.4.3] CFG_STR ||
  uint32_t step_us;            /**< Target fixed-step in us [250..1,000,000] (bytes 0..3). */                        // | || [POD] STEP_US   ||
  uint16_t interface_rev;      /**< Interface rev pinned to Rev 5 (bytes 4..5). */                                   // | || [POD] REV       ||
  uint16_t max_delta_ms;       /**< Spiral clamp ceiling [16..1,000] ms (bytes 6..7). */                             // | || [POD] MAX_DLT   ||
  uint16_t watchdog_frames;    /**< Consecutive clamped frames to trip 0xFC [1..3600] (8..9). */                     // | || [POD] WDG_FRM   ||
  uint8_t max_substeps;        /**< Max fixed steps per frame [1..16] (byte 10). */                                  // | || [POD] MAX_SUB   ||
  uint8_t kairos_deadband_pct; /**< Kairos steady deadband [10..90]% (byte 11). */                                   // | || [POD] KAI_DB    ||
  uint8_t mode_mask;           /**< Active 4-lane mask in 0x08..0x0F (byte 12). */                                   // | || [POD] MODE_MSK  ||
  uint8_t flags;               /**< Pacer policy flags (must stay 0 in Rev 5, byte 13). */                           // | || [POD] CFG_FLG   ||
  uint16_t reserved_zero;      /**< Zero-initialized ABI pad word (must stay 0, bytes 14..15). */                    // | || [POD] RSV_ZERO  ||
} omnicode_pacer_cfg_t;                                                                                            // ==| || [POD] END_CFG   ||
/** @brief Stack-only 64B 1-cacheline POD fixed-step accumulator, Kairos & Sabbath <still> state. */                 // | || [O.4.3] DOC_STT ||
typedef struct omnicode_pacer_state {                                                                                // | || [O.4.3] STT_STR ||
  uint64_t step_ns;             /**< Target fixed-step in nanoseconds (bytes 0..7). */                               // | || [POD] ST_SNS    ||
  uint64_t max_delta_ns;        /**< Spiral-of-death frame clamp in nanoseconds (bytes 8..15). */                    // | || [POD] ST_MDNS   ||
  uint64_t accum_ns;            /**< Unconsumed nanosecond residual accumulator (bytes 16..23). */                   // | || [POD] ST_ACC    ||
  uint64_t last_tick_ns;        /**< Monotonic ns timestamp of previous frame/resume (24..31). */                    // | || [POD] ST_LAST   ||
  uint64_t frame_index;         /**< Total frames begun since init (bytes 32..39). */                                // | || [POD] ST_FRM    ||
  uint64_t step_count;          /**< Total fixed simulation steps executed (bytes 40..47). */                        // | || [POD] ST_STP    ||
  uint32_t alpha_q16;           /**< Integer interpolation alpha in [0..65535] (bytes 48..51). */                    // | || [POD] ST_AQ16   ||
  uint16_t alpha_permille;      /**< Integer interpolation alpha in [0..999] (bytes 52..53). */                      // | || [POD] ST_A1K    ||
  uint16_t spiral_clamp_count;  /**< Lifetime spiral-clamped frames (saturating, bytes 54..55). */                   // | || [POD] ST_CLM    ||
  uint16_t consecutive_clamps;  /**< Consecutive clamped frames toward watchdog_limit (56..57). */                   // | || [POD] ST_CCLM   ||
  uint16_t watchdog_limit;      /**< Watchdog stall frame threshold [1..3600] (bytes 58..59). */                     // | || [POD] ST_WDG    ||
  int8_t kairos_balance;        /**< Signed Kairos cadence balance [-100..+100] (byte 60). */                        // | || [POD] ST_KAI    ||
  uint8_t deadband_pct;         /**< Kairos deadband [10..90]% (byte 61). */                                         // | || [POD] ST_DB     ||
  uint8_t max_substeps;         /**< Max substeps allowed per frame [1..16] (byte 62). */                            // | || [POD] ST_SUB    ||
  uint8_t frame_flags;          /**< Substeps(0..4)|CLAMP(5)|SABBATH_REST(6)|INIT(7) (byte 63). */                   // | || [POD] ST_FLG    ||
} omnicode_pacer_state_t;                                                                                          // ==| || [POD] END_STT   ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 2 pacer posture & 0x07 cumulative baton. */                  // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_pacer_flight_card {                                                                          // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev (Rev 5, bytes 0..3). */                                                 // | || [FC] INTF_REV   ||
  uint32_t step_us;       /**< Resolved fixed-step duration in us (bytes 4..7). */                                   // | || [FC] STEP_US    ||
  uint8_t mode_mask;      /**< Resolved active mode mask (0x08..0x0F, byte 8). */                                    // | || [FC] MODE_MASK  ||
  uint8_t max_substeps;   /**< Resolved substep ceiling (1..16, byte 9). */                                          // | || [FC] MAX_SUB    ||
  uint8_t source;         /**< Provenance tag (0..3, byte 10). */                                                    // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit latch (1=pass/rest, 0=refused, byte 11). */                                    // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 caliper & upstream verdict (byte 12). */                                  // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 pacer, Sabbath & 0xFC verdict (byte 13). */                               // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad verdict (byte 14). */                                  // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 emergence verdict (byte 15). */                                           // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                                   // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI control state (+1/0/-1/-2, byte 17). */                                     // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Composite gate meet(macro, micro) (byte 18). */                                       // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 2E baton (0x07, byte 19). */                                         // | || [FC] BATON_MSK  ||
} omnicode_pacer_flight_card_t;                                                                                    // ==| || [FC] END_FC     ||
/** @brief Internal compiled-default field aliases avoiding backslash continuations. */                              // | || [O.4.3] DOC_DAL ||
#define OMNI_PCR_DFLT_STP ((uint32_t)OMNI_PACER_STEP_US)                                                             // | || [O.4.3] D_STP   ||
#define OMNI_PCR_DFLT_REV ((uint16_t)OMNI_PACER_INTERFACE_REV)                                                       // | || [O.4.3] D_REV   ||
#define OMNI_PCR_DFLT_DLT ((uint16_t)OMNI_PACER_MAX_DELTA_MS)                                                        // | || [O.4.3] D_DLT   ||
#define OMNI_PCR_DFLT_WDG ((uint16_t)OMNI_PACER_WATCHDOG_FRAMES)                                                     // | || [O.4.3] D_WDG   ||
#define OMNI_PCR_DFLT_SUB ((uint8_t)OMNI_PACER_MAX_SUBSTEPS)                                                         // | || [O.4.3] D_SUB   ||
#define OMNI_PCR_DFLT_KDB ((uint8_t)OMNI_PACER_KAIROS_DEADBAND_PCT)                                                  // | || [O.4.3] D_KDB   ||
#define OMNI_PCR_DFLT_MOD ((uint8_t)OMNI_PACER_DEF_MODE_MASK)                                                        // | || [O.4.3] D_MOD   ||
#define OMNI_PCR_DFLT_Z8 ((uint8_t)0U)                                                                               // | || [O.4.3] D_Z8    ||
#define OMNI_PCR_DFLT_Z16 ((uint16_t)0U)                                                                             // | || [O.4.3] D_Z16   ||
#define OMNI_PCR_DFLT_A OMNI_PCR_DFLT_STP, OMNI_PCR_DFLT_REV, OMNI_PCR_DFLT_DLT, OMNI_PCR_DFLT_WDG                   // | || [O.4.3] D_A     ||
#define OMNI_PCR_DFLT_B OMNI_PCR_DFLT_SUB, OMNI_PCR_DFLT_KDB, OMNI_PCR_DFLT_MOD                                      // | || [O.4.3] D_B     ||
#define OMNI_PCR_DFLT_Z OMNI_PCR_DFLT_Z8, OMNI_PCR_DFLT_Z16                                                          // | || [O.4.3] D_Z     ||
/** @brief Compiled active Leaf 2 pacer policy card initializer (O.4.1/O.4.2). */                                    // | || [O.4.3] DOC_INI ||
#define OMNI_PACER_DEFAULT_CFG {OMNI_PCR_DFLT_A, OMNI_PCR_DFLT_B, OMNI_PCR_DFLT_Z}                                   // | || [O.4.3] DFLT_CF ||
/** @brief Baseline survival fallback field aliases pinned directly to O.3 rails. */                                 // | || [O.4.3] DOC_FBL ||
#define OMNI_PCR_FB_STP ((uint32_t)OMNI_PACER_STEP_US_DEFAULT_ABS)                                                   // | || [O.4.3] FB_STP  ||
#define OMNI_PCR_FB_DLT ((uint16_t)OMNI_PACER_DELTA_MS_DEFAULT_ABS)                                                  // | || [O.4.3] FB_DLT  ||
#define OMNI_PCR_FB_WDG ((uint16_t)OMNI_PACER_WATCHDOG_DEFAULT_ABS)                                                  // | || [O.4.3] FB_WDG  ||
#define OMNI_PCR_FB_SUB ((uint8_t)OMNI_PACER_SUBSTEPS_DEFAULT_ABS)                                                   // | || [O.4.3] FB_SUB  ||
#define OMNI_PCR_FB_KDB ((uint8_t)OMNI_PACER_KAIROS_DB_DEFAULT_ABS)                                                  // | || [O.4.3] FB_KDB  ||
#define OMNI_PCR_FB_MOD ((uint8_t)OMNI_PACER_MODE_ALL)                                                               // | || [O.4.3] FB_MOD  ||
#define OMNI_PCR_FB_A OMNI_PCR_FB_STP, OMNI_PCR_DFLT_REV, OMNI_PCR_FB_DLT, OMNI_PCR_FB_WDG                           // | || [O.4.3] FB_A    ||
#define OMNI_PCR_FB_B OMNI_PCR_FB_SUB, OMNI_PCR_FB_KDB, OMNI_PCR_FB_MOD                                              // | || [O.4.3] FB_B    ||
/** @brief Pure baseline survival fallback pacer POD initializer (O.3 defaults). */                                  // | || [O.4.3] DOC_FBC ||
#define OMNI_PACER_FALLBACK_CFG {OMNI_PCR_FB_A, OMNI_PCR_FB_B, OMNI_PCR_DFLT_Z}                                      // | || [O.4.3] FLBK_CF ||
/** @brief Return compiled active 16B Floor 2E Leaf 2 pacer policy card. */                                          // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_pacer_cfg_t omni_pacer_default_cfg(void) OMNI_NOEXCEPT {                       // | || [O.4.3] FN_DCF  ||
  const omnicode_pacer_cfg_t c = OMNI_PACER_DEFAULT_CFG;                                                             // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return pure baseline 16B survival fallback pacer policy card. */                                          // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_pacer_cfg_t omni_pacer_fallback_cfg(void) OMNI_NOEXCEPT {                      // | || [O.4.3] FN_FCF  ||
  const omnicode_pacer_cfg_t c = OMNI_PACER_FALLBACK_CFG;                                                            // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_pacer_source_is_valid(                                                        // | || [O.4.3] FN_SV   ||
    omnicode_pacer_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_PACER_SRC_CONFIG_DATA;                                            // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_pacer_source_is_fallback(                                                     // | || [O.4.3] FN_SF   ||
    omnicode_pacer_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SF  ||
  return src == OMNI_PACER_SRC_FALLBACK;                                                                           // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_pacer_source_has_config(                                                      // | || [O.4.3] FN_SC   ||
    omnicode_pacer_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SC  ||
  return omni_pacer_source_is_valid(src)                                                                             // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_PACER_SRC_CONFIG) != 0U);                                        // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_pacer_source_has_data(                                                        // | || [O.4.3] FN_SD   ||
    omnicode_pacer_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SD  ||
  return omni_pacer_source_is_valid(src)                                                                             // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_PACER_SRC_DATA) != 0U);                                          // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps simulations stepping smoothly on whole nanoseconds, pauses cleanly for Sabbath   : || [O.5] HUMAN     ||
// ||   :   rest without false alarms on wake-up, and trips a protective 0xFC watchdog if a loop stalls too long.       : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Locks exact 64B 1-cacheline pacer state, bus.h [16..1000]ms & [1..16]   : || [O.5] ENGINE    ||
// ||   :   substeps, Q16/permille alpha, <kairos> [-100..+100] -> 0xFD/0xF6/0xF5, ARINC 653 & 0xFC in pure C99..C++23. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 1 calendar intake, 6 clamped valves & 64B/16B/20B PODs locked; yielding cleanly to Block 3 Body.         : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Fixed-Step, Kairos, Sabbath & Policy      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] T4 Policy & Validator | [B.2] Fixed-Step & Sabbath | [B.3] Kairos/ARINC | [B.4] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only freestanding 64B Kairos Pacer (zero float/libc/heap).         | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   T4 Policy   : Meet-lattice, CPI<->SI map, 0x060D..0x0613 cfg validator & 1x resolver core.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Fixed-Step  : State init, begin_frame, 0xFC watchdog, should/consume step & Sabbath <still>. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Kairos/Dead : Integer Q16/permille alpha, <kairos> Tryte5 projection & ARINC 653 deadline.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] T4 Meet-Lattice, Policy Validation & 1x Resolver Core | Z=0 POLICY ]--------------------------+ || [B.1] POLICY    ||
// || | DOC: WHAT - Implements T4 meet-lattice, CPI<->SI maps, 0x060D..0x0613 cfg checks & single-pass resolver.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps HALT (-2) dominant over ROLLBACK (-1) and guarantees zero mutation of caller sinks on fault.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 maps T4 lattice; B.1.2 validates 16B cfg cards & resolves provenance before state_init.       | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: T4 Meet-Lattice & Twin-Rail (CPI- <-> -SI) Converters ]-------------------------------------------- | || [B.1.1] T4_MAP  ||
/** @brief T4 meet-lattice returning minimum severity (HALT < ROLLBACK < AWAIT < PROCEED). */                        // | || [B.1.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_t4_meet(                                          // | || [B.1.1] FN_MT1  ||
    enum omnicode_pacer_status a, enum omnicode_pacer_status b) OMNI_NOEXCEPT {                                      // | || [B.1.1] FN_MT2  ||
  if ((a <= OMNI_PACER_HALT) || (b <= OMNI_PACER_HALT)) {                                                            // | || [B.1.1] MT_HLT  ||
    return OMNI_PACER_HALT;                                                                                          // | || [B.1.1] MT_HR   ||
  }                                                                                                                  // | || [B.1.1] MT_HE   ||
  if ((a <= OMNI_PACER_ROLLBACK) || (b <= OMNI_PACER_ROLLBACK)) {                                                    // | || [B.1.1] MT_RBK  ||
    return OMNI_PACER_ROLLBACK;                                                                                      // | || [B.1.1] MT_RR   ||
  }                                                                                                                  // | || [B.1.1] MT_RE   ||
  if ((a <= OMNI_PACER_AWAIT) || (b <= OMNI_PACER_AWAIT)) {                                                          // | || [B.1.1] MT_AWT  ||
    return OMNI_PACER_AWAIT;                                                                                         // | || [B.1.1] MT_AR   ||
  }                                                                                                                  // | || [B.1.1] MT_AE   ||
  return OMNI_PACER_PROCEED;                                                                                       // ==| || [B.1.1] MT_RET  ||
}                                                                                                                    // | || [B.1.1] END_MT  ||
/** @brief Project CPI- perceptual rail (+1/0/-1/-2) onto -SI execution rail (+1/0/-1/-2). */                        // | || [B.1.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_cpi_to_si(                                        // | || [B.1.1] FN_C2S  ||
    enum omnicode_pacer_cpi_signal sig) OMNI_NOEXCEPT {                                                              // | || [B.1.1] ARG_C2S ||
  if (sig == OMNI_PACER_CPI_CLEAR) { return OMNI_PACER_PROCEED; }                                                    // | || [B.1.1] C2S_P1  ||
  if (sig == OMNI_PACER_CPI_CATCH) { return OMNI_PACER_AWAIT; }                                                      // | || [B.1.1] C2S_0   ||
  if (sig == OMNI_PACER_CPI_THROW) { return OMNI_PACER_ROLLBACK; }                                                   // | || [B.1.1] C2S_N1  ||
  return OMNI_PACER_HALT;                                                                                          // ==| || [B.1.1] C2S_NL  ||
}                                                                                                                    // | || [B.1.1] END_C2S ||
/** @brief Project -SI execution rail (+1/0/-1/-2) onto CPI- perceptual rail (+1/0/-1/-2). */                        // | || [B.1.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_pacer_cpi_signal omni_pacer_si_to_cpi(                                    // | || [B.1.1] FN_S2C  ||
    enum omnicode_pacer_status st) OMNI_NOEXCEPT {                                                                   // | || [B.1.1] ARG_S2C ||
  if (st == OMNI_PACER_PROCEED) { return OMNI_PACER_CPI_CLEAR; }                                                     // | || [B.1.1] S2C_P1  ||
  if (st == OMNI_PACER_AWAIT) { return OMNI_PACER_CPI_CATCH; }                                                       // | || [B.1.1] S2C_0   ||
  if (st == OMNI_PACER_ROLLBACK) { return OMNI_PACER_CPI_THROW; }                                                    // | || [B.1.1] S2C_N1  ||
  return OMNI_PACER_CPI_TRIP;                                                                                      // ==| || [B.1.1] S2C_NL  ||
}                                                                                                                    // | || [B.1.1] END_S2C ||
/** @brief Project ground status onto Macro CPI- rail (downgrading injected builds to CATCH). */                     // | || [B.1.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_pacer_cpi_signal omni_pacer_macro_from_ground(                            // | || [B.1.1] FN_MFG  ||
    enum omnicode_pacer_status s_ground) OMNI_NOEXCEPT {                                                             // | || [B.1.1] ARG_MFG ||
  if ((s_ground == OMNI_PACER_PROCEED) && (OMNI_PACER_CFG_INJECTED > 0)) {                                           // | || [B.1.1] MFG_INJ ||
    return OMNI_PACER_CPI_CATCH;                                                                                     // | || [B.1.1] MFG_CAT ||
  }                                                                                                                  // | || [B.1.1] MFG_EIF ||
  return omni_pacer_si_to_cpi(s_ground);                                                                           // ==| || [B.1.1] MFG_RET ||
}                                                                                                                    // | || [B.1.1] END_MFG ||
// || | ---[ B.1.2: Policy Card Validator (0x060D..0x0613) & Single-Pass Provenance Resolver ]------------------------- | || [B.1.2] RESOLVE ||
/** @brief Validate a 16B pacer policy card strictly across all Leaf 2 error branches. */                            // | || [B.1.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_validate_cfg(                                     // | || [B.1.2] FN_VAL  ||
    const omnicode_pacer_cfg_t *cfg) OMNI_NOEXCEPT {                                                                 // | || [B.1.2] ARG_VAL ||
  if (cfg == OMNI_NULL) { return OMNI_PACER_ROLLBACK; }                                                              // | || [B.1.2] V_NUL   ||
  if ((cfg->interface_rev == OMNI_PACER_VOID_REV0) || (cfg->interface_rev == OMNI_PACER_VOID_REV16)                  // | || [B.1.2] V_VD1   ||
      || (cfg->flags == (uint8_t)OMNI_CODE_TRIT_NULL_SENTINEL)) {                                                    // | || [B.1.2] V_VD2   ||
    return OMNI_PACER_HALT;                                                                                          // | || [B.1.2] V_H060D ||
  }                                                                                                                  // | || [B.1.2] V_EVD   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_PACER_MODE_WATCHDOG_LOCK)                                                      // | || [B.1.2] V_WLK   ||
      != (uint8_t)OMNI_PACER_MODE_WATCHDOG_LOCK) {                                                                   // | || [B.1.2] V_WLKB  ||
    return OMNI_PACER_HALT;                                                                                          // | || [B.1.2] V_H060F ||
  }                                                                                                                  // | || [B.1.2] V_EWK   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_PACER_INTERFACE_REV)                                                     // | || [B.1.2] V_ST1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_PACER_MODE_ALL) || (cfg->flags != 0U)                                       // | || [B.1.2] V_ST2   ||
      || (cfg->reserved_zero != 0U)) {                                                                               // | || [B.1.2] V_ST2B  ||
    return OMNI_PACER_ROLLBACK;                                                                                      // | || [B.1.2] V_R0611 ||
  }                                                                                                                  // | || [B.1.2] V_EST   ||
  if ((cfg->step_us < (uint32_t)OMNI_PACER_STEP_US_MIN_ABS)                                                          // | || [B.1.2] V_OOB1  ||
      || (cfg->step_us > (uint32_t)OMNI_PACER_STEP_US_MAX_ABS)                                                       // | || [B.1.2] V_OOB1B ||
      || (cfg->max_delta_ms < (uint16_t)OMNI_PACER_DELTA_MS_MIN_ABS)                                                 // | || [B.1.2] V_OOB2  ||
      || (cfg->max_delta_ms > (uint16_t)OMNI_PACER_DELTA_MS_MAX_ABS)                                                 // | || [B.1.2] V_OOB3  ||
      || (cfg->max_substeps < (uint8_t)OMNI_PACER_SUBSTEPS_MIN_ABS)                                                  // | || [B.1.2] V_OOB4  ||
      || (cfg->max_substeps > (uint8_t)OMNI_PACER_SUBSTEPS_MAX_ABS)                                                  // | || [B.1.2] V_OOB5  ||
      || (cfg->kairos_deadband_pct < (uint8_t)OMNI_PACER_KAIROS_DB_MIN_ABS)                                          // | || [B.1.2] V_OOB6  ||
      || (cfg->kairos_deadband_pct > (uint8_t)OMNI_PACER_KAIROS_DB_MAX_ABS)                                          // | || [B.1.2] V_OOB7  ||
      || (cfg->watchdog_frames < (uint16_t)OMNI_PACER_WATCHDOG_MIN_ABS)                                              // | || [B.1.2] V_OOB8  ||
      || (cfg->watchdog_frames > (uint16_t)OMNI_PACER_WATCHDOG_MAX_ABS)) {                                           // | || [B.1.2] V_OOB9  ||
    return OMNI_PACER_ROLLBACK;                                                                                      // | || [B.1.2] V_R0610 ||
  }                                                                                                                  // | || [B.1.2] V_EOOB  ||
  if (cfg->mode_mask != (uint8_t)OMNI_PACER_MODE_ALL) { return OMNI_PACER_AWAIT; }                                   // | || [B.1.2] V_A0613 ||
  return OMNI_PACER_PROCEED;                                                                                       // ==| || [B.1.2] V_OK    ||
}                                                                                                                    // | || [B.1.2] END_VAL ||
/** @brief Single-pass Leaf 2 policy & 2-bit provenance resolver (zero mutation on fault). */                        // | || [B.1.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_resolve_cfg_from(                                 // | || [B.1.2] FN_RSF1 ||
    const omnicode_pacer_cfg_t *cfg,                                                                                 // | || [B.1.2] FN_RSF2 ||
    omnicode_pacer_source_t caller_src,                                                                              // | || [B.1.2] FN_RSF3 ||
    omnicode_pacer_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.1.2] FN_RSF4 ||
    omnicode_pacer_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.1.2] FN_RSF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_RSF6 ||
  const bool injected = (OMNI_PACER_CFG_INJECTED > 0);                                                               // | || [B.1.2] R_INJ   ||
  omnicode_pacer_cfg_t eff = OMNI_PACER_DEFAULT_CFG;                                                                 // | || [B.1.2] R_EFF   ||
  omnicode_pacer_source_t src = injected ? OMNI_PACER_SRC_CONFIG : OMNI_PACER_SRC_FALLBACK;                          // | || [B.1.2] R_SRC   ||
  enum omnicode_pacer_status st = OMNI_PACER_AWAIT;                                                                  // | || [B.1.2] R_ST    ||
  if (!omni_pacer_source_is_valid(caller_src)) { return OMNI_PACER_ROLLBACK; }                                       // | || [B.1.2] R_BSRC  ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.1.2] R_HAS   ||
    eff = *cfg;                                                                                                      // | || [B.1.2] R_CPY   ||
    src = omni_pacer_source_is_fallback(caller_src) ? OMNI_PACER_SRC_DATA : caller_src;                              // | || [B.1.2] R_CSRC  ||
    st = omni_pacer_validate_cfg(&eff);                                                                              // | || [B.1.2] R_VAL   ||
    if ((st == OMNI_PACER_PROCEED) && (src != OMNI_PACER_SRC_DATA)) { st = OMNI_PACER_AWAIT; }                       // | || [B.1.2] R_HOLD  ||
  } else {                                                                                                           // | || [B.1.2] R_ELSE  ||
    st = omni_pacer_validate_cfg(&eff);                                                                              // | || [B.1.2] R_DVAL  ||
    if (st == OMNI_PACER_PROCEED) { st = OMNI_PACER_AWAIT; }                                                         // | || [B.1.2] R_DHLD  ||
  }                                                                                                                  // | || [B.1.2] R_EHAS  ||
  if (out_cfg == OMNI_NULL) { return omni_pacer_t4_meet(st, OMNI_PACER_ROLLBACK); }                                  // | || [B.1.2] R_NUL   ||
  if (st < OMNI_PACER_AWAIT) { return st; }                                                                          // | || [B.1.2] R_FLT   ||
  *out_cfg = eff;                                                                                                    // | || [B.1.2] R_WCF   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.1.2] R_WSR   ||
  return st;                                                                                                       // ==| || [B.1.2] R_RET   ||
}                                                                                                                    // | || [B.1.2] END_RSF ||
/** @brief Resolve Leaf 2 policy card with default SRC_DATA provenance on caller overrides. */                       // | || [B.1.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_resolve_cfg(                                      // | || [B.1.2] FN_RS1  ||
    const omnicode_pacer_cfg_t *cfg,                                                                                 // | || [B.1.2] FN_RS2  ||
    omnicode_pacer_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.1.2] FN_RS3  ||
    omnicode_pacer_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.1.2] FN_RS4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_RS5  ||
  return omni_pacer_resolve_cfg_from(cfg, OMNI_PACER_SRC_DATA, out_cfg, out_src);                                  // ==| || [B.1.2] RS_RET  ||
}                                                                                                                    // | || [B.1.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 64B Fixed-Step Accumulator, Watchdog & Sabbath <still> Lifecycle | Z=0 ENGINE ]-------------+ || [B.2] ENGINE    ||
// || | DOC: WHAT - Initializes 64B pacer state, runs spiral-clamped frames, 0xFC watchdog & Sabbath <still> rest.      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Stops runaway simulation spirals while letting intentional Sabbath rest pause & resume cleanly.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 manages init/begin/step; B.2.2 implements enter_sabbath_rest() & resume_from_rest().          | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: State Initialization, Frame Intake, Spiral-of-Death Clamp & Substep Consumption ]------------------ | || [B.2.1] STEP    ||
/** @brief Initialize 64B 1-cacheline pacer state from validated cfg at monotonic start_ns. */                       // | || [B.2.1] DOC_INI ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_state_init(                                       // | || [B.2.1] FN_IN1  ||
    omnicode_pacer_state_t *OMNI_RESTRICT st, const omnicode_pacer_cfg_t *cfg,                                       // | || [B.2.1] FN_IN2  ||
    uint64_t start_ns) OMNI_NOEXCEPT {                                                                               // | || [B.2.1] FN_IN3  ||
  enum omnicode_pacer_status cst = OMNI_PACER_ROLLBACK;                                                              // | || [B.2.1] IN_CST  ||
  if ((st == OMNI_NULL) || (cfg == OMNI_NULL)) { return OMNI_PACER_ROLLBACK; }                                       // | || [B.2.1] IN_NUL  ||
  cst = omni_pacer_validate_cfg(cfg);                                                                                // | || [B.2.1] IN_VAL  ||
  if (cst < OMNI_PACER_AWAIT) { return cst; }                                                                        // | || [B.2.1] IN_FLT  ||
  st->step_ns = (uint64_t)cfg->step_us * (uint64_t)OMNI_TICKS_NS_PER_US;                                             // | || [B.2.1] IN_SNS  ||
  st->max_delta_ns = (uint64_t)cfg->max_delta_ms * (uint64_t)OMNI_TICKS_NS_PER_MS;                                   // | || [B.2.1] IN_MDN  ||
  st->accum_ns = 0ULL;                                                                                               // | || [B.2.1] IN_ACC  ||
  st->last_tick_ns = start_ns;                                                                                       // | || [B.2.1] IN_LST  ||
  st->frame_index = 0ULL;                                                                                            // | || [B.2.1] IN_FRM  ||
  st->step_count = 0ULL;                                                                                             // | || [B.2.1] IN_STP  ||
  st->alpha_q16 = 0U;                                                                                                // | || [B.2.1] IN_AQ1  ||
  st->alpha_permille = 0U;                                                                                           // | || [B.2.1] IN_A1K  ||
  st->spiral_clamp_count = 0U;                                                                                       // | || [B.2.1] IN_CLM  ||
  st->consecutive_clamps = 0U;                                                                                       // | || [B.2.1] IN_CCL  ||
  st->watchdog_limit = cfg->watchdog_frames;                                                                         // | || [B.2.1] IN_WDG  ||
  st->kairos_balance = 0;                                                                                            // | || [B.2.1] IN_KAI  ||
  st->deadband_pct = cfg->kairos_deadband_pct;                                                                       // | || [B.2.1] IN_DB   ||
  st->max_substeps = cfg->max_substeps;                                                                              // | || [B.2.1] IN_SUB  ||
  st->frame_flags = OMNI_PACER_FLAG_INITIALIZED;                                                                     // | || [B.2.1] IN_FLG  ||
  return OMNI_PACER_PROCEED;                                                                                       // ==| || [B.2.1] IN_OK   ||
}                                                                                                                    // | || [B.2.1] END_INI ||
/** @brief Begin frame at monotonic now_ns: clamps spirals, honors Sabbath <still>, trips 0xFC. */                   // | || [B.2.1] DOC_BEG ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_begin_frame(                                      // | || [B.2.1] FN_BG1  ||
    omnicode_pacer_state_t *st, uint64_t now_ns) OMNI_NOEXCEPT {                                                     // | || [B.2.1] FN_BG2  ||
  uint64_t raw_delta = 0ULL;                                                                                         // | || [B.2.1] BG_RAW  ||
  uint64_t clamped_d = 0ULL;                                                                                         // | || [B.2.1] BG_CLM  ||
  uint64_t next_acc = 0ULL;                                                                                          // | || [B.2.1] BG_ACC  ||
  bool did_clamp = false;                                                                                            // | || [B.2.1] BG_DC   ||
  if ((st == OMNI_NULL) || ((st->frame_flags & OMNI_PACER_FLAG_INITIALIZED) == 0U)) {                                // | || [B.2.1] BG_CHK  ||
    return OMNI_PACER_ROLLBACK;                                                                                      // | || [B.2.1] BG_CHKB ||
  }                                                                                                                  // | || [B.2.1] BG_CHKE ||
  if ((st->frame_flags & OMNI_PACER_FLAG_SABBATH_REST) != 0U) { return OMNI_PACER_AWAIT; }                           // | || [B.2.1] BG_RST  ||
  if (omni_ticks_delta_checked(st->last_tick_ns, now_ns, &raw_delta) != OMNI_TICKS_PROCEED) {                        // | || [B.2.1] BG_DLT  ||
    return OMNI_PACER_ROLLBACK;                                                                                      // | || [B.2.1] BG_BCK  ||
  }                                                                                                                  // | || [B.2.1] BG_EDL  ||
  st->frame_flags = OMNI_PACER_FLAG_INITIALIZED;                                                                     // | || [B.2.1] BG_FLG  ||
  st->last_tick_ns = now_ns;                                                                                         // | || [B.2.1] BG_LST  ||
  st->frame_index += 1ULL;                                                                                           // | || [B.2.1] BG_FRM  ||
  if (raw_delta > st->max_delta_ns) {                                                                                // | || [B.2.1] BG_OVF  ||
    clamped_d = st->max_delta_ns;                                                                                    // | || [B.2.1] BG_CAP  ||
    did_clamp = true;                                                                                                // | || [B.2.1] BG_MRK  ||
    st->frame_flags = (uint8_t)(st->frame_flags | OMNI_PACER_FLAG_LAST_CLAMPED);                                     // | || [B.2.1] BG_FLC  ||
    st->spiral_clamp_count = omni_add_u16_sat(st->spiral_clamp_count, 1U);                                           // | || [B.2.1] BG_INC1 ||
    st->consecutive_clamps = omni_add_u16_sat(st->consecutive_clamps, 1U);                                           // | || [B.2.1] BG_INC2 ||
  } else {                                                                                                           // | || [B.2.1] BG_ELC  ||
    clamped_d = raw_delta;                                                                                           // | || [B.2.1] BG_NRM  ||
    st->consecutive_clamps = 0U;                                                                                     // | || [B.2.1] BG_ZCL  ||
  }                                                                                                                  // | || [B.2.1] BG_EOV  ||
  if (omni_add_u64_checked(st->accum_ns, clamped_d, &next_acc) == OMNI_BITS_PROCEED) {                               // | || [B.2.1] BG_ADD  ||
    st->accum_ns = next_acc;                                                                                         // | || [B.2.1] BG_WAC  ||
  } else {                                                                                                           // | || [B.2.1] BG_SAT  ||
    st->accum_ns = st->max_delta_ns;                                                                                 // | || [B.2.1] BG_WSA  ||
  }                                                                                                                  // | || [B.2.1] BG_EAD  ||
  if (st->consecutive_clamps >= st->watchdog_limit) { return OMNI_PACER_HALT; }                                      // | || [B.2.1] BG_WDG  ||
  return did_clamp ? OMNI_PACER_AWAIT : OMNI_PACER_PROCEED;                                                        // ==| || [B.2.1] BG_RET  ||
}                                                                                                                    // | || [B.2.1] END_BEG ||
/** @brief True iff another fixed simulation step should execute in the current frame. */                            // | || [B.2.1] DOC_SHD ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] FN_SHD  ||
omni_pacer_should_step(const omnicode_pacer_state_t *st) OMNI_NOEXCEPT {                                             // | || [B.2.1] FN_SHDB ||
  uint8_t subs = 0U;                                                                                                 // | || [B.2.1] SHD_SB  ||
  if ((st == OMNI_NULL) || ((st->frame_flags & OMNI_PACER_FLAG_INITIALIZED) == 0U)                                   // | || [B.2.1] SHD_CK1 ||
      || ((st->frame_flags & OMNI_PACER_FLAG_SABBATH_REST) != 0U) || (st->step_ns == 0ULL)) {                        // | || [B.2.1] SHD_CK2 ||
    return false;                                                                                                    // | || [B.2.1] SHD_NO  ||
  }                                                                                                                  // | || [B.2.1] SHD_ECK ||
  subs = (uint8_t)(st->frame_flags & OMNI_PACER_FLAG_SUBSTEP_MASK);                                                  // | || [B.2.1] SHD_CNT ||
  return (subs < st->max_substeps) && (st->accum_ns >= st->step_ns);                                               // ==| || [B.2.1] SHD_RET ||
}                                                                                                                    // | || [B.2.1] END_SHD ||
/** @brief Consume one fixed step from accum_ns and bump substep & lifetime counters. */                             // | || [B.2.1] DOC_CON ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_consume_step(                                     // | || [B.2.1] FN_CON  ||
    omnicode_pacer_state_t *st) OMNI_NOEXCEPT {                                                                      // | || [B.2.1] ARG_CON ||
  uint8_t subs = 0U;                                                                                                 // | || [B.2.1] CON_SB  ||
  if (!omni_pacer_should_step(st)) { return OMNI_PACER_ROLLBACK; }                                                   // | || [B.2.1] CON_CHK ||
  st->accum_ns -= st->step_ns;                                                                                       // | || [B.2.1] CON_DEC ||
  subs = (uint8_t)((st->frame_flags & OMNI_PACER_FLAG_SUBSTEP_MASK) + 1U);                                           // | || [B.2.1] CON_INC ||
  st->frame_flags = (uint8_t)((st->frame_flags & (uint8_t)(~OMNI_PACER_FLAG_SUBSTEP_MASK))                           // | || [B.2.1] CON_FL1 ||
      | (subs & OMNI_PACER_FLAG_SUBSTEP_MASK));                                                                      // | || [B.2.1] CON_FL2 ||
  st->step_count += 1ULL;                                                                                            // | || [B.2.1] CON_CNT ||
  return OMNI_PACER_PROCEED;                                                                                       // ==| || [B.2.1] CON_OK  ||
}                                                                                                                    // | || [B.2.1] END_CON ||
// || | ---[ B.2.2: Intentional Sabbath / Selah <still> Rest & Clean Resume Latch (Wave B.8 Hook) ]-------------------  | || [B.2.2] SABBATH ||
/** @brief Enter intentional Sabbath / Selah <still> rest (returns 0:AWAIT; suppresses clamps). */                   // | || [B.2.2] DOC_ENT ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_enter_sabbath_rest(                               // | || [B.2.2] FN_ENT  ||
    omnicode_pacer_state_t *st) OMNI_NOEXCEPT {                                                                      // | || [B.2.2] ARG_ENT ||
  if ((st == OMNI_NULL) || ((st->frame_flags & OMNI_PACER_FLAG_INITIALIZED) == 0U)) {                                // | || [B.2.2] ENT_CHK ||
    return OMNI_PACER_ROLLBACK;                                                                                      // | || [B.2.2] ENT_CH2 ||
  }                                                                                                                  // | || [B.2.2] ENT_CHE ||
  st->frame_flags = (uint8_t)(OMNI_PACER_FLAG_INITIALIZED | OMNI_PACER_FLAG_SABBATH_REST);                           // | || [B.2.2] ENT_FLG ||
  st->consecutive_clamps = 0U;                                                                                       // | || [B.2.2] ENT_ZCL ||
  st->kairos_balance = 0;                                                                                            // | || [B.2.2] ENT_K0  ||
  return OMNI_PACER_AWAIT;                                                                                         // ==| || [B.2.2] ENT_RET ||
}                                                                                                                    // | || [B.2.2] END_ENT ||
/** @brief Resume cleanly from Sabbath <still> rest at now_ns (re-anchors clock; zero 0xFC trip). */                 // | || [B.2.2] DOC_RSM ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_resume_from_rest(                                 // | || [B.2.2] FN_RS1  ||
    omnicode_pacer_state_t *st, uint64_t now_ns) OMNI_NOEXCEPT {                                                     // | || [B.2.2] FN_RS2  ||
  if ((st == OMNI_NULL) || ((st->frame_flags & OMNI_PACER_FLAG_INITIALIZED) == 0U)) {                                // | || [B.2.2] RSM_CHK ||
    return OMNI_PACER_ROLLBACK;                                                                                      // | || [B.2.2] RSM_CH2 ||
  }                                                                                                                  // | || [B.2.2] RSM_CHE ||
  if (now_ns < st->last_tick_ns) { return OMNI_PACER_ROLLBACK; }                                                     // | || [B.2.2] RSM_BCK ||
  st->last_tick_ns = now_ns;                                                                                         // | || [B.2.2] RSM_ANC ||
  st->accum_ns = 0ULL;                                                                                               // | || [B.2.2] RSM_ACC ||
  st->consecutive_clamps = 0U;                                                                                       // | || [B.2.2] RSM_ZCL ||
  st->alpha_permille = 0U;                                                                                           // | || [B.2.2] RSM_A1K ||
  st->alpha_q16 = 0U;                                                                                                // | || [B.2.2] RSM_AQ1 ||
  st->kairos_balance = 0;                                                                                            // | || [B.2.2] RSM_K0  ||
  st->frame_flags = OMNI_PACER_FLAG_INITIALIZED;                                                                     // | || [B.2.2] RSM_FLG ||
  return OMNI_PACER_PROCEED;                                                                                       // ==| || [B.2.2] RSM_OK  ||
}                                                                                                                    // | || [B.2.2] END_RSM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Integer Q16/1k Alpha, <kairos> Tryte5 Projection & ARINC 653 Deadline | Z=0 KAIROS ]----------+ || [B.3] KAIROS    ||
// || | DOC: WHAT - Finalizes integer Q16/permille alpha, computes <kairos> [-100..+100] & checks ARINC 653 deadlines.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Cornerstone & MillenniumOS zero-float interpolation & direct Tryte5 0xFD/0xF6/0xF5/0xFC hooks.| || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 uses ticks.h omni_mul_div_u64; B.3.2 projects Kairos to Tryte5 & enforces partition deadline. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: End-Frame Integer Alpha (Permille & Q16.16) + Kairos Cadence Balance ]----------------------------- | || [B.3.1] ALPHA   ||
/** @brief Finalize frame: compute integer alpha_permille/Q16 and signed <kairos> [-100..+100]. */                   // | || [B.3.1] DOC_END ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_end_frame(                                        // | || [B.3.1] FN_EN1  ||
    omnicode_pacer_state_t *st, uint64_t raw_frame_ns) OMNI_NOEXCEPT {                                               // | || [B.3.1] FN_EN2  ||
  uint64_t a1k = 0ULL;                                                                                               // | || [B.3.1] EN_A1K  ||
  uint64_t aq16 = 0ULL;                                                                                              // | || [B.3.1] EN_AQ1  ||
  uint64_t mag = 0ULL;                                                                                               // | || [B.3.1] EN_MAG  ||
  int8_t bal = 0;                                                                                                    // | || [B.3.1] EN_BAL  ||
  int8_t db = 0;                                                                                                     // | || [B.3.1] EN_DB   ||
  if ((st == OMNI_NULL) || ((st->frame_flags & OMNI_PACER_FLAG_INITIALIZED) == 0U)                                   // | || [B.3.1] EN_CHK  ||
      || (st->step_ns == 0ULL)) {                                                                                    // | || [B.3.1] EN_CHKB ||
    return OMNI_PACER_ROLLBACK;                                                                                      // | || [B.3.1] EN_RBK  ||
  }                                                                                                                  // | || [B.3.1] EN_ECK  ||
  if ((st->frame_flags & OMNI_PACER_FLAG_SABBATH_REST) != 0U) {                                                      // | || [B.3.1] EN_RST  ||
    st->alpha_permille = 0U;                                                                                         // | || [B.3.1] EN_RA1  ||
    st->alpha_q16 = 0U;                                                                                              // | || [B.3.1] EN_RA2  ||
    st->kairos_balance = 0;                                                                                          // | || [B.3.1] EN_RK0  ||
    return OMNI_PACER_AWAIT;                                                                                         // | || [B.3.1] EN_RAW  ||
  }                                                                                                                  // | || [B.3.1] EN_ERS  ||
  if (st->accum_ns >= st->step_ns) { st->accum_ns = st->step_ns - 1ULL; }                                            // | || [B.3.1] EN_CAP  ||
  if ((omni_mul_div_u64(st->accum_ns, (uint64_t)OMNI_PACER_ALPHA_PERMILLE_SCALE, st->step_ns, &a1k)                  // | || [B.3.1] EN_M1K  ||
          != OMNI_TICKS_PROCEED)                                                                                     // | || [B.3.1] EN_M1E  ||
      || (omni_mul_div_u64(st->accum_ns, (uint64_t)OMNI_PACER_ALPHA_Q16_SCALE, st->step_ns, &aq16)                   // | || [B.3.1] EN_MQ1  ||
          != OMNI_TICKS_PROCEED)) {                                                                                  // | || [B.3.1] EN_MQE  ||
    return OMNI_PACER_ROLLBACK;                                                                                      // | || [B.3.1] EN_MRB  ||
  }                                                                                                                  // | || [B.3.1] EN_EML  ||
  if (a1k >= (uint64_t)OMNI_PACER_ALPHA_PERMILLE_SCALE) {                                                            // | || [B.3.1] EN_C1K  ||
    a1k = (uint64_t)OMNI_PACER_ALPHA_PERMILLE_SCALE - 1ULL;                                                          // | || [B.3.1] EN_C1KB ||
  }                                                                                                                  // | || [B.3.1] EN_C1KE ||
  if (aq16 >= (uint64_t)OMNI_PACER_ALPHA_Q16_SCALE) {                                                                // | || [B.3.1] EN_CQ1  ||
    aq16 = (uint64_t)OMNI_PACER_ALPHA_Q16_SCALE - 1ULL;                                                              // | || [B.3.1] EN_CQ1B ||
  }                                                                                                                  // | || [B.3.1] EN_CQ1E ||
  st->alpha_permille = (uint16_t)a1k;                                                                                // | || [B.3.1] EN_W1K  ||
  st->alpha_q16 = (uint32_t)aq16;                                                                                    // | || [B.3.1] EN_WQ1  ||
  if (raw_frame_ns > st->step_ns) {                                                                                  // | || [B.3.1] EN_DRG  ||
    const uint64_t diff = raw_frame_ns - st->step_ns;                                                                // | || [B.3.1] EN_DD1  ||
    if (omni_mul_div_u64(diff, OMNI_PACER_PCT_SCALE, st->step_ns, &mag) != OMNI_TICKS_PROCEED) {                     // | || [B.3.1] EN_MD1  ||
      mag = OMNI_PACER_PCT_SCALE;                                                                                    // | || [B.3.1] EN_MD1B ||
    }                                                                                                                // | || [B.3.1] EN_MD1E ||
    mag = omni_min_u64(mag, OMNI_PACER_PCT_SCALE);                                                                   // | || [B.3.1] EN_CD1  ||
    bal = (int8_t)(-(int)mag);                                                                                       // | || [B.3.1] EN_BD1  ||
  } else if (raw_frame_ns < st->step_ns) {                                                                           // | || [B.3.1] EN_OVS  ||
    const uint64_t diff = st->step_ns - raw_frame_ns;                                                                // | || [B.3.1] EN_DD2  ||
    if (omni_mul_div_u64(diff, OMNI_PACER_PCT_SCALE, st->step_ns, &mag) != OMNI_TICKS_PROCEED) {                     // | || [B.3.1] EN_MD2  ||
      mag = OMNI_PACER_PCT_SCALE;                                                                                    // | || [B.3.1] EN_MD2B ||
    }                                                                                                                // | || [B.3.1] EN_MD2E ||
    mag = omni_min_u64(mag, OMNI_PACER_PCT_SCALE);                                                                   // | || [B.3.1] EN_CD2  ||
    bal = (int8_t)mag;                                                                                               // | || [B.3.1] EN_BD2  ||
  }                                                                                                                  // | || [B.3.1] EN_EB   ||
  st->kairos_balance = bal;                                                                                          // | || [B.3.1] EN_WBL  ||
  db = (int8_t)st->deadband_pct;                                                                                     // | || [B.3.1] EN_LDB  ||
  if ((bal < (int8_t)(-db)) || (bal > db)) { return OMNI_PACER_AWAIT; }                                              // | || [B.3.1] EN_OUT  ||
  return OMNI_PACER_PROCEED;                                                                                       // ==| || [B.3.1] EN_OK   ||
}                                                                                                                    // | || [B.3.1] END_END ||
// || | ---[ B.3.2: Kairos Tryte5 Sentinel Projection (0xFD/0xF6/0xF5/0xFC) & ARINC 653 Partition Deadline ]----------  | || [B.3.2] PROJ    ||
/** @brief Project pacer state to Tryte5 sentinel (0xFC stall, 0xFD drag, 0xF6 steady, 0xF5). */                     // | || [B.3.2] DOC_KS  ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.3.2] FN_KS   ||
omni_pacer_kairos_sentinel(const omnicode_pacer_state_t *st) OMNI_NOEXCEPT {                                         // | || [B.3.2] FN_KSB  ||
  int8_t db = 0;                                                                                                     // | || [B.3.2] KS_DB   ||
  if ((st == OMNI_NULL) || ((st->frame_flags & OMNI_PACER_FLAG_INITIALIZED) == 0U)) {                                // | || [B.3.2] KS_NUL  ||
    return (uint8_t)OMNI_TRAP_BOUNDS;                                                                                // | || [B.3.2] KS_F9   ||
  }                                                                                                                  // | || [B.3.2] KS_ENL  ||
  if ((st->frame_flags & OMNI_PACER_FLAG_SABBATH_REST) != 0U) {                                                      // | || [B.3.2] KS_RST  ||
    return (uint8_t)OMNI_SENTINEL_AWAIT;                                                                             // | || [B.3.2] KS_RSTB ||
  }                                                                                                                  // | || [B.3.2] KS_RSTE ||
  if (st->consecutive_clamps >= st->watchdog_limit) { return (uint8_t)OMNI_TRAP_WATCHDOG; }                          // | || [B.3.2] KS_FC   ||
  db = (int8_t)st->deadband_pct;                                                                                     // | || [B.3.2] KS_LDB  ||
  if (st->kairos_balance < (int8_t)(-db)) { return (uint8_t)OMNI_TRAP_THERMAL_POWER; }                               // | || [B.3.2] KS_FD   ||
  if (st->kairos_balance > db) { return (uint8_t)OMNI_SENTINEL_AWAIT; }                                              // | || [B.3.2] KS_F5   ||
  return (uint8_t)OMNI_SENTINEL_PROCEED;                                                                           // ==| || [B.3.2] KS_F6   ||
}                                                                                                                    // | || [B.3.2] END_KS  ||
/** @brief ARINC 653 partition deadline guard: returns -1:ROLLBACK on zero deadline or overrun. */                   // | || [B.3.2] DOC_DL  ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_check_partition_deadline(                         // | || [B.3.2] FN_DL1  ||
    uint64_t elapsed_ns, uint64_t deadline_ns) OMNI_NOEXCEPT {                                                       // | || [B.3.2] FN_DL2  ||
  if ((deadline_ns == 0ULL) || (elapsed_ns > deadline_ns)) { return OMNI_PACER_ROLLBACK; }                           // | || [B.3.2] DL_OVR  ||
  return OMNI_PACER_PROCEED;                                                                                       // ==| || [B.3.2] DL_OK   ||
}                                                                                                                    // | || [B.3.2] END_DL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Runs steady fixed-step loops in whole nanoseconds, pauses cleanly for Sabbath rest and : || [B.4] HUMAN     ||
// ||   :   wakes up without false stall alarms, while catching true freezes with a protective 0xFC watchdog.           : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline 64B 1-cacheline pacer state, bus.h [16..1000]ms & [1..16]   : || [B.4] ENGINE    ||
// ||   :   substeps, Q16/permille alpha, <kairos> Tryte5 (0xFD/0xF6/0xF5/0xFC), ARINC 653 & 0x060D..13 policy gates.   : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 2 Pacer 4x4 Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2E Leaf 2 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static POD/mask/rev calipers + live sec1_always_pass(bool) check.          | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Fixed-step, Q16/1k alpha, Sabbath <still>, 0xFC watchdog & 0x060D..13 traps.  | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate & zero-mutation canary verification.         | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x07 check for time.h/cornerstone, 4-Signal Quad & DAR_MAP.     | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Macro CPI- clarity, composite audit_verdict() & VALID+SOUND proof summary.    | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=11, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Upstream Check) | Z=0 VERIFY ]-----------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 64B state, 16B cfg, 20B Flight Card, Rev 5, baton 0x07 & calendar.h (0x03) upstream.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches cacheline padding skew, bus.h clamp drift, or Leaf 1 seal breach at compile time.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 10 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.              | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 10 calipers & calendar.h ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT upstream fail. | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_PACER_INTERFACE_REV == 5U, pcr_rev5, "Leaf 2 pacer must lock Rev 5");                        // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_pacer_state_t) == OMNI_PACER_STATE_BYTES,                                         // | || [A.1.1] SA_02   ||
                   pcr_st64, "pacer state 64 B");                                                                    // | || [A.1.1] SA_02B  ||
OMNI_STATIC_ASSERT(OMNI_ALIGNOF(omnicode_pacer_state_t) == OMNI_U_CONST(8),                                          // | || [A.1.1] SA_03   ||
                   pcr_al8, "pacer state 8B align");                                                                 // | || [A.1.1] SA_03B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_pacer_cfg_t) == OMNI_PACER_CFG_BYTES,                                             // | || [A.1.1] SA_04   ||
                   pcr_cfg16, "pacer cfg 16 B");                                                                     // | || [A.1.1] SA_04B  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA_05A  ||
    sizeof(omnicode_pacer_flight_card_t) == OMNI_PACER_FLIGHT_CARD_BYTES,                                            // | || [A.1.1] SA_05   ||
    pcr_fc20, "pacer fc 20 B");                                                                                      // | || [A.1.1] SA_05B  ||
OMNI_STATIC_ASSERT(OMNI_PACER_MODE_ALL == 0x0FU, pcr_m0f, "pacer mode mask must be 0x0F");                           // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_PACER_MODE_WATCHDOG_LOCK == 0x08U, pcr_wlk, "WATCHDOG_LOCK == 0x08");                        // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_PACER_BATON_BIT == 0x04U, pcr_b04, "pacer baton bit must be 0x04");                          // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_PACER_CUMULATIVE_MASK == 0x07U, pcr_c07, "cum mask == 0x07");                                // | || [A.1.1] SA_09   ||
OMNI_STATIC_ASSERT(OMNI_PACER_SRC_CONFIG_DATA == 3, pcr_src3, "CONFIG_DATA == 3");                                   // | || [A.1.1] SA_10   ||
OMNI_TRIPWIRE(OMNI_CALENDAR_SEALED == 1U, pcr_cal_seal, "calendar.h must seal before pacer.h");                      // | || [A.1.1] TRP_11  ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
/** @brief Live Section 1 probe confirming Leaf 2 default cfg, bounds & Leaf 1 calendar.h ready. */                  // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_sec1_always_pass(                                 // | || [A.1.2] FN_S1   ||
    bool allow_injected_proceed) OMNI_NOEXCEPT {                                                                     // | || [A.1.2] ARG_S1  ||
  const omnicode_pacer_cfg_t d = OMNI_PACER_DEFAULT_CFG;                                                             // | || [A.1.2] S1_CFG  ||
  const enum omnicode_pacer_status vst = omni_pacer_validate_cfg(&d);                                                // | || [A.1.2] S1_VAL  ||
  const bool injected = (OMNI_PACER_CFG_INJECTED > 0);                                                               // | || [A.1.2] S1_INJ  ||
  const bool up_ok = ((uint32_t)OMNI_CALENDAR_SEALED != 0U)                                                          // | || [A.1.2] S1_UP1  ||
      && ((uint32_t)OMNI_CALENDAR_CUMULATIVE_MASK == (uint32_t)OMNI_PACER_UPSTREAM_CAL_MASK);                        // | || [A.1.2] S1_UP2  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_PACER_HALT);                                                                        // | || [A.1.2] S1_TRP  ||
  if (vst < OMNI_PACER_AWAIT) { return vst; }                                                                        // | || [A.1.2] S1_FLT  ||
  if ((injected && !allow_injected_proceed) || (vst == OMNI_PACER_AWAIT)) {                                          // | || [A.1.2] S1_REQ  ||
    return OMNI_PACER_AWAIT;                                                                                         // | || [A.1.2] S1_REQB ||
  }                                                                                                                  // | || [A.1.2] S1_REQE ||
  return OMNI_PACER_PROCEED;                                                                                       // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fixed-Step, Sabbath <still>, 0xFC & Fault Bench) | Z=0 BENCH ]------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs fixed-step, Q16/1k alpha, Sabbath rest/resume, 0xFD/0xF6/0xF5/0xFC & 0x060D..13 fault traps.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero spiral runaway, clean Sabbath wake-up, true 0xFC stall trap & zero sink mutation.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive stack-only self-audit exercising every positive cadence & negative branch.          | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED pacer, Sabbath & 0xFC ok | 0:AWAIT held | -1:ROLLBACK fault | NULL:HALT drift.              | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Fixed-Step, Alpha, Sabbath <still>, Watchdog 0xFC & Fault-Injection Probe ]------------------- | || [A.2.1] LIVE_S2 ||
/** @brief Live Section 2 self-audit verifying fixed-step, alpha, Sabbath rest, 0xFC & traps. */                     // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_pacer_status                                                              // | || [A.2.1] FN_S2   ||
omni_pacer_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2B  ||
  omnicode_pacer_cfg_t cfg = OMNI_PACER_FALLBACK_CFG;                                                                // | || [A.2.1] P_CFG   ||
  omnicode_pacer_cfg_t probe = OMNI_PACER_FALLBACK_CFG;                                                              // | || [A.2.1] PRB_CF  ||
  omnicode_pacer_cfg_t sink = {OMNI_PACER_CANARY_STEP, OMNI_PACER_STALE_REV4,                                        // | || [A.2.1] SNK_CF  ||
                               100U, 120U, 3U, 50U, 0x0DU, 0U, 0U};                                                  // | || [A.2.1] SNK_CFB ||
  omnicode_pacer_source_t *const no_src = (omnicode_pacer_source_t *)OMNI_NULL;                                      // | || [A.2.1] NO_SRC  ||
  omnicode_pacer_cfg_t *const no_cfg = (omnicode_pacer_cfg_t *)OMNI_NULL;                                            // | || [A.2.1] NO_CFG  ||
  omnicode_pacer_state_t st;                                                                                         // | || [A.2.1] ST_VAR  ||
  bool run_ok = false;                                                                                               // | || [A.2.1] RUN_OK  ||
  bool sab_ok = false;                                                                                               // | || [A.2.1] SAB_OK  ||
  bool wdg_ok = false;                                                                                               // | || [A.2.1] WDG_OK  ||
  bool flt_ok = false;                                                                                               // | || [A.2.1] FLT_OK  ||
  cfg.step_us = 10000U;                                                                                              // | || [A.2.1] SET_10M ||
  cfg.max_delta_ms = 50U;                                                                                            // | || [A.2.1] SET_D50 ||
  cfg.watchdog_frames = 2U;                                                                                          // | || [A.2.1] SET_W2  ||
  omni_zero_bytes(&st, sizeof(st));                                                                                  // | || [A.2.1] ZRO_ST  ||
  run_ok = (omni_pacer_state_init(&st, &cfg, 1000000000ULL) == OMNI_PACER_PROCEED)                                   // | || [A.2.1] R_INI   ||
      && (omni_pacer_begin_frame(&st, 1025000000ULL) == OMNI_PACER_PROCEED)                                          // | || [A.2.1] R_BEG   ||
      && omni_pacer_should_step(&st) && (omni_pacer_consume_step(&st) == OMNI_PACER_PROCEED)                         // | || [A.2.1] R_S1    ||
      && omni_pacer_should_step(&st) && (omni_pacer_consume_step(&st) == OMNI_PACER_PROCEED)                         // | || [A.2.1] R_S2    ||
      && !omni_pacer_should_step(&st) && (st.step_count == 2ULL) && (st.accum_ns == 5000000ULL)                      // | || [A.2.1] R_REM   ||
      && (omni_pacer_end_frame(&st, 10000000ULL) == OMNI_PACER_PROCEED)                                              // | || [A.2.1] R_END   ||
      && (st.alpha_permille == 500U) && (st.alpha_q16 == 32768U) && (st.kairos_balance == 0)                         // | || [A.2.1] R_ALP   ||
      && (omni_pacer_kairos_sentinel(&st) == (uint8_t)OMNI_SENTINEL_PROCEED);                                        // | || [A.2.1] R_F6    ||
  sab_ok = (omni_pacer_enter_sabbath_rest(&st) == OMNI_PACER_AWAIT)                                                  // | || [A.2.1] S_ENT   ||
      && (omni_pacer_begin_frame(&st, 90000000000ULL) == OMNI_PACER_AWAIT)                                           // | || [A.2.1] S_HLD   ||
      && (omni_pacer_kairos_sentinel(&st) == (uint8_t)OMNI_SENTINEL_AWAIT)                                           // | || [A.2.1] S_F5    ||
      && (omni_pacer_resume_from_rest(&st, 90000000000ULL) == OMNI_PACER_PROCEED)                                    // | || [A.2.1] S_RSM   ||
      && (st.consecutive_clamps == 0U) && (st.spiral_clamp_count == 0U)                                              // | || [A.2.1] S_CLN   ||
      && (omni_pacer_begin_frame(&st, 90010000000ULL) == OMNI_PACER_PROCEED);                                        // | || [A.2.1] S_NXT   ||
  wdg_ok = (omni_pacer_begin_frame(&st, 90200000000ULL) == OMNI_PACER_AWAIT)                                         // | || [A.2.1] W_CLM1  ||
      && (st.consecutive_clamps == 1U)                                                                               // | || [A.2.1] W_CNT1  ||
      && (omni_pacer_begin_frame(&st, 90400000000ULL) == OMNI_PACER_HALT)                                            // | || [A.2.1] W_TRP   ||
      && (omni_pacer_kairos_sentinel(&st) == (uint8_t)OMNI_TRAP_WATCHDOG)                                            // | || [A.2.1] W_0XFC  ||
      && (omni_pacer_check_partition_deadline(5000ULL, 10000ULL) == OMNI_PACER_PROCEED)                              // | || [A.2.1] W_DL1   ||
      && (omni_pacer_check_partition_deadline(10001ULL, 10000ULL) == OMNI_PACER_ROLLBACK);                           // | || [A.2.1] W_DL2   ||
  probe.interface_rev = OMNI_PACER_VOID_REV0;                                                                        // | || [A.2.1] F_VD0   ||
  flt_ok = (omni_pacer_resolve_cfg(&probe, &sink, no_src) == OMNI_PACER_HALT);                                       // | || [A.2.1] F_CHK1  ||
  probe = omni_pacer_fallback_cfg();                                                                                 // | || [A.2.1] F_RST1  ||
  probe.mode_mask = OMNI_PACER_POISON_NO_WDG_LOCK;                                                                   // | || [A.2.1] F_WLK   ||
  flt_ok = flt_ok && (omni_pacer_resolve_cfg(&probe, &sink, no_src) == OMNI_PACER_HALT)                              // | || [A.2.1] F_CHK2  ||
      && (omni_pacer_resolve_cfg(&probe, no_cfg, no_src) == OMNI_PACER_HALT);                                        // | || [A.2.1] F_HOVN  ||
  probe = omni_pacer_fallback_cfg();                                                                                 // | || [A.2.1] F_RST2  ||
  probe.interface_rev = OMNI_PACER_STALE_REV4;                                                                       // | || [A.2.1] F_ST4   ||
  flt_ok = flt_ok && (omni_pacer_resolve_cfg(&probe, &sink, no_src) == OMNI_PACER_ROLLBACK);                         // | || [A.2.1] F_CHK3  ||
  probe = omni_pacer_fallback_cfg();                                                                                 // | || [A.2.1] F_RST3  ||
  probe.max_delta_ms = 15U;                                                                                          // | || [A.2.1] F_DLO   ||
  flt_ok = flt_ok && (omni_pacer_resolve_cfg(&probe, &sink, no_src) == OMNI_PACER_ROLLBACK)                          // | || [A.2.1] F_CHK4  ||
      && (omni_pacer_begin_frame(&st, 10ULL) == OMNI_PACER_ROLLBACK)                                                 // | || [A.2.1] F_BCK   ||
      && (sink.step_us == OMNI_PACER_CANARY_STEP);                                                                   // | || [A.2.1] F_CNRY  ||
  probe = omni_pacer_fallback_cfg();                                                                                 // | || [A.2.1] F_RST5  ||
  probe.mode_mask = OMNI_PACER_NARROWED_MODE;                                                                        // | || [A.2.1] F_NRW   ||
  flt_ok = flt_ok && (omni_pacer_validate_cfg(&probe) == OMNI_PACER_AWAIT);                                          // | || [A.2.1] F_CHK9  ||
  return (run_ok && sab_ok && wdg_ok && flt_ok) ? OMNI_PACER_PROCEED : OMNI_PACER_HALT;                            // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Quad-state T4 self-audit joining Section 1 & Section 2 via meet (+1/0/-1/-2). */                          // | || [A.2.1] DOC_T4A ||
OMNI_NODISCARD static inline enum omnicode_pacer_status                                                              // | || [A.2.1] FN_T4A  ||
omni_pacer_t4_self_audit(void) OMNI_NOEXCEPT {                                                                       // | || [A.2.1] FN_T4AB ||
  return omni_pacer_t4_meet(omni_pacer_sec1_always_pass(true), omni_pacer_sec2_never_fail());                      // ==| || [A.2.1] T4A_RET ||
}                                                                                                                    // | || [A.2.1] END_T4A ||
/** @brief Boolean Leaf 2 self-audit returning true iff T4 self-audit reaches >= 0:AWAIT. */                         // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_pacer_self_audit(void) OMNI_NOEXCEPT {                                        // | || [A.2.1] FN_SA   ||
  return omni_pacer_t4_self_audit() >= OMNI_PACER_AWAIT;                                                           // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Triad Gate | Z=0 ASSERTIONS ]----------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Evaluates caller cfg + 2-bit provenance against live Section 2 self-audit in 1 pass.                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates Micro -SI execution control cleanly from Macro CPI- ground clarity without re-resolving.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Single-pass triad_gate_core_ resolves cfg once and hands resolved cfg/src up to Flight Card.        | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 0x0F/clamps ok | 0:AWAIT fallback/narrow | -1:ROLLBACK bad cfg | NULL:HALT lock breach.     | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Single-Pass Live Triad Gate Core ]----------------------------------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Single-pass Section 3 live triad gate returning resolved cfg & provenance. */                             // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_triad_gate_core_(                                 // | || [A.3.1] FN_TGC1 ||
    const omnicode_pacer_cfg_t *cfg,                                                                                 // | || [A.3.1] FN_TGC2 ||
    omnicode_pacer_source_t caller_src,                                                                              // | || [A.3.1] FN_TGC3 ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC4 ||
    omnicode_pacer_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [A.3.1] FN_TGC5 ||
    omnicode_pacer_source_t *OMNI_RESTRICT out_src                                                                   // | || [A.3.1] FN_TGC6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC7 ||
  omnicode_pacer_cfg_t tmp_cfg = OMNI_PACER_DEFAULT_CFG;                                                             // | || [A.3.1] TG_CFG  ||
  omnicode_pacer_source_t tmp_src = OMNI_PACER_SRC_FALLBACK;                                                         // | || [A.3.1] TG_SRC  ||
  enum omnicode_pacer_status rst;                                                                                    // | || [A.3.1] TG_ST   ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_PACER_HALT);                                                                      // | || [A.3.1] TG_TRP  ||
  rst = omni_pacer_resolve_cfg_from(cfg, caller_src, &tmp_cfg, &tmp_src);                                            // | || [A.3.1] TG_RES  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_PACER_HALT, OMNI_PACER_HALT);                                                       // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_PACER_ROLLBACK, OMNI_PACER_ROLLBACK);                                                    // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_PACER_PROCEED, OMNI_PACER_PROCEED);                                                      // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_PACER_AWAIT, OMNI_PACER_AWAIT, OMNI_PACER_HALT);                                // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller pacer policy card. */                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_triad_gate(                                       // | || [A.3.1] FN_TG   ||
    const omnicode_pacer_cfg_t *cfg) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] ARG_TG  ||
  return omni_pacer_triad_gate_core_(                                                                                // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_PACER_SRC_DATA, omni_pacer_sec2_never_fail() == OMNI_PACER_PROCEED,                                  // | || [A.3.1] TG_DL2  ||
      (omnicode_pacer_cfg_t *)OMNI_NULL, (omnicode_pacer_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] TG_DL3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x07 baton readiness for time.h/cornerstone, Kairos drag/overspeed & DAR_MAP.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 2 closes all 3 Floor 2E leaves cleanly before time.h exports baton 0x07.              | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0xFD drag & 0xF5 overspeed sentinels; A.4.2 maps DAR_MAP to error_codes/time.toml.     | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x07 & Kairos sentinels ok | 0:AWAIT reserved | -1:ROLLBACK drift | NULL:HALT err.    | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton Emergence Probe ]------------------------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x07 baton & Kairos 0xFD drag / 0xF5 overspeed. */                     // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_edge_probe(void) OMNI_NOEXCEPT {                  // | || [A.4.1] FN_EDG  ||
  const omnicode_pacer_cfg_t cfg = OMNI_PACER_FALLBACK_CFG;                                                          // | || [A.4.1] E_CFG   ||
  omnicode_pacer_state_t st;                                                                                         // | || [A.4.1] E_ST    ||
  bool ok = ((uint32_t)OMNI_PACER_BATON_BIT == 0x04U)                                                                // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_PACER_CUMULATIVE_MASK == 0x07U)                                                             // | || [A.4.1] E_OK2   ||
      && (omni_pacer_state_init(&st, &cfg, 0ULL) == OMNI_PACER_PROCEED)                                              // | || [A.4.1] E_OK3   ||
      && (omni_pacer_end_frame(&st, 30000000ULL) == OMNI_PACER_AWAIT)                                                // | || [A.4.1] E_DRG   ||
      && (omni_pacer_kairos_sentinel(&st) == (uint8_t)OMNI_TRAP_THERMAL_POWER)                                       // | || [A.4.1] E_FD    ||
      && (omni_pacer_end_frame(&st, 5000000ULL) == OMNI_PACER_AWAIT)                                                 // | || [A.4.1] E_OVS   ||
      && (omni_pacer_kairos_sentinel(&st) == (uint8_t)OMNI_SENTINEL_AWAIT);                                          // | || [A.4.1] E_F5    ||
  return ok ? OMNI_PACER_PROCEED : OMNI_PACER_HALT;                                                                // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x060D..0x0613) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> 64B pacer, 0x07 baton & 0x0F mode clean | 0:CATCH -> drag/overspeed/<still> (0x0612-3) | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> OOB step/deadline/backwards (0x0610..11) | NULL:TRIP -> 0xFC stall/lock (0x060D..0F)   | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=pacer.h:O.3..O.4    | res=R20 | code=T0.F2E.PACER.ERR_UPSTREAM_CAL_SEAL | 0xF3      | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=pacer.h:B.2..B.3    | res=R10 | code=T0.F2E.PACER.ERR_WATCHDOG_STALL_TRIP | 0xFC    | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=pacer.h:B.1..cfg    | res=R15 | code=T0.F2E.PACER.ERR_STEP_OR_DEADLINE_OOB | 0xF9   | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=time.h+cornerstone  | res=R5  | code=T0.F2E.PACER.ERR_STALE_CFG_OR_SINK | 0xFB      | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Macro Clarity, Audit Verdict & Proof Sheet | Z=0 PROOF_SHEET ]---------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Macro CPI- clarity, composite audit_verdict() & Valid/Sound proof sheet summary.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 Flight Card & time.h single frontier tip one clean verdict over all 3 Floor 2E leaves.| || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Checks Leaf 1 calendar.h readiness once and meets A.1..A.4 verdicts without redundant audits.       | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Upstream Readiness Helper, Macro Clarity & Composite Audit Verdict ]------------------------------- | || [A.5.1] PROOF   ||
/** @brief Internal single-check upstream readiness probe (Leaf 1 calendar.h 0x03). */                               // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_pacer_upstreams_ready_(void) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_CALENDAR_SEALED != 0U)                                                                      // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_CALENDAR_CUMULATIVE_MASK == (uint32_t)OMNI_PACER_UPSTREAM_CAL_MASK)                         // | || [A.5.1] UPR_2   ||
      && omni_calendar_is_ready();                                                                                 // ==| || [A.5.1] UPR_3   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & calendar.h upstream on CPI- rail. */                  // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_pacer_cpi_signal                                                          // | || [A.5.1] RET_MAC ||
omni_pacer_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_pacer_upstreams_ready_();                                                                  // | || [A.5.1] MAC_UP  ||
  enum omnicode_pacer_status s24;                                                                                    // | || [A.5.1] MAC_24  ||
  enum omnicode_pacer_status s_ground;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_PACER_CPI_TRIP);                                                                    // | || [A.5.1] MAC_TRP ||
  s24 = omni_pacer_t4_meet(omni_pacer_sec2_never_fail(), omni_pacer_edge_probe());                                   // | || [A.5.1] MAC_C1  ||
  s_ground = omni_pacer_t4_meet(omni_pacer_sec1_always_pass(true), s24);                                             // | || [A.5.1] MAC_CGN ||
  return omni_pacer_macro_from_ground(s_ground);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 pacer proof sections & Twin-Rail ground via T4 meet-lattice. */                             // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_audit_verdict(                                    // | || [A.5.1] FN_VRD  ||
    const omnicode_pacer_cfg_t *cfg) OMNI_NOEXCEPT {                                                                 // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_pacer_upstreams_ready_();                                                                  // | || [A.5.1] VRD_UP  ||
  const enum omnicode_pacer_status s1 = OMNI_CATCH_OR(                                                               // | || [A.5.1] RUN_S1A ||
      up_ok, omni_pacer_sec1_always_pass(true), OMNI_PACER_HALT);                                                    // | || [A.5.1] RUN_S1B ||
  const enum omnicode_pacer_status s2 = omni_pacer_sec2_never_fail();                                                // | || [A.5.1] RUN_S2  ||
  const enum omnicode_pacer_status s3 = omni_pacer_triad_gate_core_(                                                 // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_PACER_SRC_DATA, s2 == OMNI_PACER_PROCEED,                                                            // | || [A.5.1] RUN_S3B ||
      (omnicode_pacer_cfg_t *)OMNI_NULL, (omnicode_pacer_source_t *)OMNI_NULL);                                      // | || [A.5.1] RUN_S3C ||
  const enum omnicode_pacer_status s4 = omni_pacer_edge_probe();                                                     // | || [A.5.1] RUN_S4  ||
  const enum omnicode_pacer_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                    // | || [A.5.1] VRD_M1  ||
      up_ok, omni_pacer_macro_from_ground(omni_pacer_t4_meet(s1, omni_pacer_t4_meet(s2, s4))),                       // | || [A.5.1] VRD_M2  ||
      OMNI_PACER_CPI_TRIP);                                                                                          // | || [A.5.1] VRD_M3  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_pacer_t4_meet(omni_pacer_cpi_to_si(macro_cpi), s3), OMNI_PACER_HALT);                            // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves fixed-step pacing, Sabbath pause/resume, and 0xFC stall protection work cleanly : || [A.6] HUMAN     ||
// ||   :   before time.h hands baton 0x07 upward to Cornerstone, Sabbath lifecycle, and MillenniumOS schedulers.       : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 4x4 bench pinning 10 static calipers, 1 OMNI_TRIPWIRE,      : || [A.6] ENGINE    ||
// ||   :   64B cacheline state, Q16/permille alpha, Sabbath <still>, 0xFC watchdog, 0x060D..13 traps & DAR_MAP table.  : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 2 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (0x07 baton -> time.h).       | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Pacer Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready().  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x07 passes forward only after fixed-step, Sabbath, 0xFC & calendar.h clear.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & exports omni_pacer_is_ready().             | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 2 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_flight_card_resolved_(                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_pacer_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_pacer_source_t caller_src,                                                                              // | || [C.1.1] FN_FCR2S||
    omnicode_pacer_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [C.1.1] FN_FCR3 ||
    omnicode_pacer_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_FCR4 ||
    omnicode_pacer_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_pacer_cfg_t res_cfg = OMNI_PACER_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_pacer_source_t res_src = OMNI_PACER_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_pacer_upstreams_ready_();                                                                  // | || [C.1.1] UP_OK   ||
  const enum omnicode_pacer_status s1 = OMNI_CATCH_OR(                                                               // | || [C.1.1] RUN_S1A ||
      up_ok, omni_pacer_sec1_always_pass(true), OMNI_PACER_HALT);                                                    // | || [C.1.1] RUN_S1B ||
  const enum omnicode_pacer_status s2 = omni_pacer_sec2_never_fail();                                                // | || [C.1.1] RUN_S2  ||
  const enum omnicode_pacer_status s3 = omni_pacer_triad_gate_core_(                                                 // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_PACER_PROCEED, &res_cfg, &res_src);                                                // | || [C.1.1] RUN_S3B ||
  const enum omnicode_pacer_status s4 = omni_pacer_edge_probe();                                                     // | || [C.1.1] RUN_S4  ||
  const enum omnicode_pacer_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                    // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_pacer_macro_from_ground(omni_pacer_t4_meet(s1, omni_pacer_t4_meet(s2, s4))),                       // | || [C.1.1] RUN_MC2 ||
      OMNI_PACER_CPI_TRIP);                                                                                          // | || [C.1.1] RUN_MC3 ||
  const enum omnicode_pacer_status final_st = OMNI_CATCH_OR(                                                         // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_pacer_t4_meet(omni_pacer_cpi_to_si(macro_cpi), s3), OMNI_PACER_HALT);                              // | || [C.1.1] TWIN_M2 ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) { return omni_pacer_t4_meet(final_st, OMNI_PACER_ROLLBACK); }                           // | || [C.1.1] NUL_IF  ||
  if (up_ok && (final_st >= OMNI_PACER_AWAIT)) {                                                                     // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_PACER_CUMULATIVE_MASK;                                                                // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_PACER_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->step_us = res_cfg.step_us;                                                                               // | || [C.1.1] ST_STP  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->max_substeps = res_cfg.max_substeps;                                                                     // | || [C.1.1] ST_SUB  ||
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
/** @brief Populate Leaf 2 20B Flight Card with explicit 2-bit caller provenance. */                                 // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_flight_card_from(                                 // | || [C.1.1] FN_FCF1 ||
    const omnicode_pacer_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCF2 ||
    omnicode_pacer_source_t caller_src,                                                                              // | || [C.1.1] FN_FCF3 ||
    omnicode_pacer_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_pacer_flight_card_resolved_(cfg, caller_src,                                                           // | || [C.1.1] FCF_DL1 ||
      (omnicode_pacer_cfg_t *)OMNI_NULL, (omnicode_pacer_source_t *)OMNI_NULL, out_card);                          // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 2 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x07 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_flight_card(                                      // | || [C.1.1] FN_FC1  ||
    const omnicode_pacer_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_pacer_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_pacer_flight_card_from(cfg, OMNI_PACER_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_execute_from(                                     // | || [C.1.1] FN_EF1  ||
    const omnicode_pacer_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_pacer_source_t caller_src,                                                                              // | || [C.1.1] FN_EF2S ||
    omnicode_pacer_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EF3  ||
    omnicode_pacer_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF4  ||
    omnicode_pacer_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_pacer_flight_card_t card;                                                                                 // | || [C.1.1] EX_CRD  ||
  omnicode_pacer_cfg_t res_cfg = OMNI_PACER_DEFAULT_CFG;                                                             // | || [C.1.1] EX_RCF  ||
  omnicode_pacer_source_t res_src = OMNI_PACER_SRC_FALLBACK;                                                         // | || [C.1.1] EX_RSR  ||
  const enum omnicode_pacer_status card_st =                                                                         // | || [C.1.1] EX_BL1  ||
      omni_pacer_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                  // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_PACER_HALT);                                                // | || [C.1.1] EX_WHL  ||
    const enum omnicode_pacer_status final_st = omni_pacer_t4_meet(card_st, OMNI_PACER_ROLLBACK);                    // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_PACER_HALT, OMNI_PACER_ROLLBACK);                           // | || [C.1.1] EX_NM1  ||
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
OMNI_NODISCARD static inline enum omnicode_pacer_status omni_pacer_execute(                                          // | || [C.1.1] FN_EX1  ||
    const omnicode_pacer_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_pacer_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EX3  ||
    omnicode_pacer_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_pacer_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_pacer_execute_from(cfg, OMNI_PACER_SRC_DATA, out_cfg, out_src, out_card);                            // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x07 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_pacer_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_pacer_cfg_t act_cfg = OMNI_PACER_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_pacer_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_pacer_status st = omni_pacer_flight_card(&act_cfg, &card);                                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_PACER_AWAIT) && (card.commit_ok != 0U)                                                          // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_PACER_CUMULATIVE_MASK);                                                 // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 2 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 64B pacer & Kairos steady; b=0x07 )         | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, Sabbath <still>, drag/overspeed )     | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> OOB step/deadline, backwards or null )     | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> 0xFC stall trip, WATCHDOG_LOCK off or calendar breach )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives time.h (0x07), sabbath/, cornerstone & ASM TUs verifiable identity & C++ extern "C" closure.  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[time.h, sabbath/, capabilities/bus.h, cornerstone]  | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2E Leaf 2 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_PACER_HEADER_ID "omnicode.track0.bedrock.time.pacer.h"                                                  // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2E Leaf 2 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_PACER_SEALED OMNI_U_CONST(1)                                                                          // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x07 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving fixed-step pacing, Sabbath pause/resume, and 0xFC  : || [C.5] HUMAN     ||
// ||   :   watchdog stall protection agree cleanly before handing baton 0x07 upward to time.h and Cornerstone.         : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Leaf 1 calendar.h readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly ahead of time.h.     : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, 64B pacer & Kairos steady, baton 0x07 out.        : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, Sabbath <still>, drag or overspeed.   : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; OOB step/deadline, backwards clock or null sink.      : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; 0xFC watchdog stall, WATCHDOG_LOCK off or calendar.h breach.     : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Judges 18:12 (open:WEB) [C28.202[+0000]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "They went up, and encamped in Kiriath Jearim, in Judah: therefore they called that place Mahaneh Dan, to"  : || [C.5] THIRD_TXT ||
// ||   :   "this day; behold, it is behind Kiriath Jearim."                                                            : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_TIME_PACER_H */
