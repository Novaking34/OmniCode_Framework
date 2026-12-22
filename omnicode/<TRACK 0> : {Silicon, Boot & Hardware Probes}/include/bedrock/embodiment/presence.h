// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4D Leaf 1 Presence HUD    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 3-layer HUD5 & heartbeat staleness wall. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 1 presence.h.      | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/embodiment/presence.h              | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.embodiment.presence.h                                                    | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4D Leaf 1 (3-Layer Flip-the-Stone HUD5 & Heartbeat Presence ABI)         | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_embodiment_leaf_1                                                        | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-21                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 4D Embodiment Substrate (Limb 0x1000, Leaf 1 Presence & HUD5 ABI)         | || [M.4] SYSTEM    ||
// || | @role          3-Layer Flip-the-Stone HUD5 Projection (L0..L2) Parity & Monotonic Heartbeat Staleness Guard     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4D Leaf 1, Baton 0x02 -> 0x03)                          | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) 32B HUD5/PRS5 CRC-32C projection, flip & staleness check; 8B cfg + 20B Flight Card          | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_presence_hud | asm_safe                                             | || [EXT] FORMAT    ||
// || | @width_ladder  3 HUD Layers [L0..L2] | 32B HUD5 | 32B PRS5 Heartbeat | Max Stale 250ms | 0x0497..0x049C         | || [EXT] LADDER    ||
// || | @envelope      PARITY_LOCK | Limb 0x1000 | HUD5 0x48554435 | PRS5 0x50525335 | BATON=0x03 | 0x0497..0x049C      | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:presence subsystems:3 class:c_header floor:4 leaf:1                     | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: embodiment/sense_bridge.h, time/ticks.h | out: embodiment/embodiment.h, track_1..6 HUD       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Flip-the-Stone L0 <-> L1 <-> L2 preserves room_coord_hash & ground_truth_digest 1:1 (CRC-32C).| || [M.6] INVAR 2   ||
// || |                3. Heartbeat staleness rejects reversed ticks & deltas > max_stale_ms cleanly (-1:ROLLBACK).     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Chronicles 6:12                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "And he stood before the altar of the LORD in the presence of all the congregation of Israel, and spread    : || [Z:-1] ANCHOR   ||
// ||   :    forth his hands:"                                                                                          : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Luke 14:10                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "But when you are invited, go and sit in the lowest place, so that when he who invited you comes, he may    : || [Z:-1] LIGHT    ||
// ||   :    tell you, 'Friend, move up higher.' Then you will be honored in the presence of all who sit at the table   : || [Z:-1] LIGHT+   ||
// ||   :    with you."                                                                                                 : || [Z:-1] LIGHT++  ||
// ||   : @principle     Keep Human, System & Raw Bedrock HUD views locked to one identical hardware ground truth       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ba4ad7c487e184b54c7445ca:8a771f6efff16c0ac4689c3e7f73ea6bebc82ba65f8f27cc      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Guarantees that flipping between plain-English Human view, System view, and Raw      : || [M.8] HUMAN     ||
// ||   :     Bedrock hex always reflects the exact same live hardware pulse without stale lies or drift.               : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4D Leaf 1 (0x02->0x03, Limb 0x1000) locking 32B HUD5     : || [M.8] ENGINE    ||
// ||   :     projections, 3-layer Flip-the-Stone parity, 32B PRS5 monotonic heartbeats & 0x0497..0x049C error band.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 3-layer HUD5 Flip-the-Stone parity, heartbeat staleness & V2 seal locked; yielding Static X -> B2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Presence HUD5 Intake & 32B PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4D Leaf 1 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4D Leaf 1 presence HUD. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 0 & Ticks Firewall      : Includes embodiment/sense_bridge.h & time/ticks.h; extern "C" (!ASM). | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Limb 0x1000, HUD5/PRS5, 3 layers, stale rails, 0x0497..049C.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 4 clamped valves & 32B/32B/8B/20B zero-pad ABI PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience HUD5 model + verified class=c_header intake seal.       | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4D Leaf 1 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Anchors clangd & stops duplicate re-entry when embodiment.h routes Leaf 1 capstone cleanly.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_EMBODIMENT_PRESENCE_H outside !__ASSEMBLER__ for GAS parity.          | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4D Leaf 1 Presence & 3-Layer Flip-the-Stone HUD5 ABI. */                              // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_EMBODIMENT_PRESENCE_H                                                                // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_EMBODIMENT_PRESENCE_H                                                              // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf 0 Sense Bridge & Floor 2E Ticks Intake Firewall | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls embodiment/sense_bridge.h (0x01) & time/ticks.h (rank 2) & opens extern "C" under !ASM.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Grounds HUD5 in Leaf 0 sense packets & dogfoods @-6 omni_ticks_delta_checked() downward (4->2).     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes sense_bridge.h & time/ticks.h before !__ASSEMBLER__ so GAS shares Floor 4D/2E constants.   | || [O.2] DOC_HOW   ||
#include "bedrock/embodiment/sense_bridge.h"                                                                         // | || [O.2] SENSE_BR  ||
#include "bedrock/time/ticks.h"                                                                                      // | || [O.2] TICKS     ||
#include "bedrock/registers/bank.h"                                                                                  // | || [O.2] REGBANK   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, HUD5/PRS5 Magics, 3 Layers & 0x0497..0x049C | Z=0 AXIOMS ]-----------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 3 HUD layers (L0..L2), HUD5/PRS5 magics, stale corridors & 0x0497..0x049C errors.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero HUD layer counts, magic words, or staleness limits drift between Track 0 and Track 1..6 UIs.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 1 constants; O.3.2 mirrors axioms as hoverable enums & fault tokens.       | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Magic, Layer, Staleness, Error & Baton Pins ]------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4D Leaf 1 presence ABI interface revision pin (Rev 5). */                                 // | || [O.3.1] DOC_LRV ||
#define OMNI_PRESENCE_INTERFACE_REV OMNI_U_CONST(5)                                                                // ==| || [PIN] LREV=5    ||
#if (OMNI_EMBODIMENT_INTERFACE_REV != OMNI_PRESENCE_INTERFACE_REV)                                                   // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_EMBODIMENT_INTERFACE_REV diverged from OMNI_PRESENCE_INTERFACE_REV (5)"                             // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief ASCII magics pinning 32B HUD5 projection (0x48554435) & 32B PRS5 presence state. */                       // | || [O.3.1] DOC_MAG ||
#define OMNI_PRESENCE_HUD_MAGIC OMNI_U_CONST(0x48554435)                                                           // ==| || [PIN] HUD5_MAG  ||
#define OMNI_PRESENCE_STATE_MAGIC OMNI_U_CONST(0x50525335)                                                         // ==| || [PIN] PRS5_MAG  ||
/** @brief Immutable 3-layer Flip-the-Stone roster (0..2), layer mask 0x07 & stale corridor. */                      // | || [O.3.1] DOC_CAP ||
#define OMNI_PRESENCE_LAYER_COUNT OMNI_U_CONST(3)                                                                  // ==| || [PIN] LYRS=3    ||
#define OMNI_PRESENCE_LAYER_MASK_ALL OMNI_U_CONST(0x07)                                                            // ==| || [PIN] LMSK=07   ||
#define OMNI_PRESENCE_STALE_MIN_ABS OMNI_U_CONST(16)                                                                 // | || [PIN] STL_MN    ||
#define OMNI_PRESENCE_STALE_DEF_ABS OMNI_U_CONST(250)                                                                // | || [PIN] STL_DF    ||
#define OMNI_PRESENCE_STALE_MAX_ABS OMNI_U_CONST(10000)                                                            // ==| || [PIN] STL_MX    ||
#define OMNI_PRESENCE_US_PER_MS OMNI_U_CONST(1000)                                                                 // ==| || [PIN] US_MS     ||
#define OMNI_PRESENCE_CRC_SPAN_BYTES OMNI_U_CONST(28)                                                              // ==| || [PIN] CRC_28B   ||
/** @brief Leaf 1 mode lane bits (0x01 HUD | 0x02 FLIP | 0x04 BEAT | 0x08 PARITY_LOCK). */                           // | || [O.3.1] DOC_MOD ||
#define OMNI_PRESENCE_MODE_HUD OMNI_U_CONST(0x01)                                                                    // | || [PIN] M_HUD     ||
#define OMNI_PRESENCE_MODE_FLIP OMNI_U_CONST(0x02)                                                                   // | || [PIN] M_FLP     ||
#define OMNI_PRESENCE_MODE_BEAT OMNI_U_CONST(0x04)                                                                   // | || [PIN] M_BET     ||
#define OMNI_PRESENCE_MODE_PARITY_LOCK OMNI_U_CONST(0x08)                                                          // ==| || [PIN] PAR_LOCK  ||
#define OMNI_PRESENCE_MODE_ALL OMNI_U_CONST(0x0F)                                                                  // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4D Leaf 1 DAG bit & cumulative capstone baton mask (0x02 -> 0x03). */                               // | || [O.3.1] DOC_BT  ||
#define OMNI_PRESENCE_LEAF_BIT OMNI_U_CONST(0x02)                                                                    // | || [PIN] LEAF_02   ||
#define OMNI_PRESENCE_BATON_BIT OMNI_PRESENCE_LEAF_BIT                                                             // ==| || [PIN] BATON_02  ||
#define OMNI_PRESENCE_UPSTREAM_MASK OMNI_U_CONST(0x01)                                                               // | || [PIN] UP_01     ||
#define OMNI_PRESENCE_CUMULATIVE_MASK OMNI_U_CONST(0x03)                                                           // ==| || [PIN] CUMUL_03  ||
#define OMNI_PRESENCE_BATON_MASK OMNI_PRESENCE_CUMULATIVE_MASK                                                       // | || [PIN] BMASK_03  ||
/** @brief Exact ABI POD byte sizes for Leaf 1 (32B HUD5, 32B PRS5, 8B cfg, 20B card). */                            // | || [O.3.1] DOC_SZ  ||
#define OMNI_HUD_PROJECTION_BYTES OMNI_U_CONST(32)                                                                 // ==| || [PIN] HUD_32B   ||
#define OMNI_PRESENCE_STATE_BYTES OMNI_U_CONST(32)                                                                 // ==| || [PIN] PRS_32B   ||
#define OMNI_PRESENCE_CFG_BYTES OMNI_U_CONST(8)                                                                      // | || [PIN] CFG_8B    ||
#define OMNI_PRESENCE_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                             // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/embodiment/presence.h (0x0497..0x049C). */                           // | || [O.3.1] DOC_EC  ||
#define OMNI_PRESENCE_ERR_VOID_REV OMNI_U_CONST(0x0497)                                                              // | || [ERR] 0x0497    ||
#define OMNI_PRESENCE_ERR_PARITY_OR_LOCK OMNI_U_CONST(0x0498)                                                        // | || [ERR] 0x0498    ||
#define OMNI_PRESENCE_ERR_INVALID_HUD_LAYER OMNI_U_CONST(0x0499)                                                     // | || [ERR] 0x0499    ||
#define OMNI_PRESENCE_ERR_STALE_HEARTBEAT OMNI_U_CONST(0x049A)                                                       // | || [ERR] 0x049A    ||
#define OMNI_PRESENCE_ERR_CFG_CORRIDOR OMNI_U_CONST(0x049B)                                                          // | || [ERR] 0x049B    ||
#define OMNI_PRESENCE_ERR_AWAIT_HOLD OMNI_U_CONST(0x049C)                                                            // | || [ERR] 0x049C    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 3-Layer HUD Enum & Fault Tokens (!__ASSEMBLER__) ]-----------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 4D Leaf 1 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_presence_axioms {                                                                                      // | || [O.3.2] EN_AX   ||
  OMNI_PRESENCE_AXIOM_REV = 5,      /**< Immutable Rev 5 Leaf 1 ABI version pin. */                                  // | || [AX] REV=5      ||
  OMNI_PRESENCE_AXIOM_LYRS = 3,     /**< Exact Flip-the-Stone HUD layer count (3). */                                // | || [AX] LYRS=3     ||
  OMNI_PRESENCE_AXIOM_STALE = 250,  /**< Default presence heartbeat ceiling (250 ms). */                             // | || [AX] STALE=250  ||
  OMNI_PRESENCE_AXIOM_HUD_B = 32,   /**< Fixed 32B omnicode_hud_projection_t size. */                                // | || [AX] HUD=32     ||
  OMNI_PRESENCE_AXIOM_PRS_B = 32,   /**< Fixed 32B omnicode_presence_state_t size. */                                // | || [AX] PRS=32     ||
  OMNI_PRESENCE_AXIOM_CFG_B = 8,    /**< Fixed 8B Leaf 1 policy POD size. */                                         // | || [AX] CFG=8      ||
  OMNI_PRESENCE_AXIOM_FC_B = 20,    /**< Fixed 20B Leaf 1 Flight Card size. */                                       // | || [AX] FC=20      ||
  OMNI_PRESENCE_AXIOM_BATON = 0x03  /**< Cumulative Floor 4D Leaf 1 baton (0x03). */                                 // | || [AX] BATON=0X03 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Canonical 3 Flip-the-Stone HUD lenses projecting one hardware ground truth (0..2). */                     // | || [O.3.2] DOC_LR  ||
typedef enum omnicode_hud_layer {                                                                                    // | || [O.3.2] EN_LR   ||
  OMNI_HUD_L0_HUMAN_NARRATIVE = 0, /**< 0: Everyday Builder plain-English narrative HUD. */                          // | || [LR] 0=HUMAN    ||
  OMNI_HUD_L1_SYSTEM_ANATOMY = 1,  /**< 1: Systems Architect structured anatomy HUD. */                              // | || [LR] 1=SYSTEM   ||
  OMNI_HUD_L2_RAW_BEDROCK_HEX = 2  /**< 2: Raw Bedrock register/POD hex lens HUD. */                                 // | || [LR] 2=BEDROCK  ||
} omnicode_hud_layer_t;                                                                                              // | || [O.3.2] END_LR  ||
/** @brief Fault-probe tokens for Section 2 never-fail tests (0x0497..0x049C). */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_PRESENCE_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                    // | || [PIN] VOID_16   ||
#define OMNI_PRESENCE_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                          // | || [PIN] VOID_0    ||
#define OMNI_PRESENCE_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                   // | || [PIN] NO_LK     ||
#define OMNI_PRESENCE_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                    // | || [PIN] NRW_0B    ||
#define OMNI_PRESENCE_GOLDEN_ROOM ((uint64_t)0x4855443500004D01ULL)                                                  // | || [PIN] GOLD_RM   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 32B/32B/8B/20B Presence HUD5 PODs | Z=0 FALLBACK ]-------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 4 Leaf 1 valves & defines 32B/32B/8B/20B zero-pad PODs.         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask, default_layer [0..2], max_stale_ms [16..10000] & require_parity bound to config.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves; O.4.3 defines provenance, status & fixed-width PODs.      | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 1 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_PRESENCE_HAS_GEN_CONFIG 1                                                                               // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_PRESENCE_HAS_GEN_CONFIG                                                                                 // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_PRESENCE_HAS_GEN_CONFIG 0                                                                               // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_PRESENCE_DEF_MODE_MASK) && defined(OMNI_PRESENCE_DEF_MODE_HEX)                                     // | || [O.4.1] BR_HEX  ||
#define OMNI_PRESENCE_DEF_MODE_MASK OMNI_PRESENCE_DEF_MODE_HEX                                                       // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_PRESENCE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                          // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_PRESENCE_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_PRESENCE_DEF_MODE_MASK) || defined(OMNI_PRESENCE_DEFAULT_LAYER)                                   // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or DEFAULT_LAYER override was set. */                    // | || [O.4.1] DOC_IN2 ||
#define OMNI_PRESENCE_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_PRESENCE_MAX_STALE_MS) || defined(OMNI_PRESENCE_REQUIRE_PARITY)                                   // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D MAX_STALE_MS or REQUIRE_PARITY override was set. */                    // | || [O.4.1] DOC_IN3 ||
#define OMNI_PRESENCE_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 fallback defaults apply. */                            // | || [O.4.1] DOC_IN0 ||
#define OMNI_PRESENCE_CFG_INJECTED 0                                                                                 // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Presence Policy Valves & Immutable O.3 Axiom Clamps ]---------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_PRESENCE_DEF_MODE_MASK                                                                                  // | || [O.4.2] IF_MOD  ||
#define OMNI_PRESENCE_DEF_MODE_MASK OMNI_PRESENCE_MODE_ALL                                                           // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_PRESENCE_DEFAULT_LAYER                                                                                  // | || [O.4.2] IF_LYR  ||
#define OMNI_PRESENCE_DEFAULT_LAYER OMNI_U_CONST(0)                                                                  // | || [DFLT] LYR=0    ||
#endif                                                                                                               // | || [O.4.2] END_LYR ||
#ifndef OMNI_PRESENCE_MAX_STALE_MS                                                                                   // | || [O.4.2] IF_STL  ||
#define OMNI_PRESENCE_MAX_STALE_MS OMNI_PRESENCE_STALE_DEF_ABS                                                       // | || [DFLT] STL=250  ||
#endif                                                                                                               // | || [O.4.2] END_STL ||
#ifndef OMNI_PRESENCE_REQUIRE_PARITY                                                                                 // | || [O.4.2] IF_PAR  ||
#define OMNI_PRESENCE_REQUIRE_PARITY OMNI_U_CONST(1)                                                                 // | || [DFLT] PAR=1    ||
#endif                                                                                                               // | || [O.4.2] END_PAR ||
#if (OMNI_PRESENCE_DEF_MODE_MASK > OMNI_PRESENCE_MODE_ALL)                                                           // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_PRESENCE_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                           // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_PRESENCE_DEF_MODE_MASK & OMNI_PRESENCE_MODE_PARITY_LOCK) == 0U)                                           // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_PRESENCE_DEF_MODE_MASK disarmed mandatory bit 3 PARITY_LOCK (0x08)"                                 // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_PRESENCE_DEFAULT_LAYER >= OMNI_PRESENCE_LAYER_COUNT)                                                       // | || [O.4.2] CLM_LR  ||
#error "O.4 OMNI_PRESENCE_DEFAULT_LAYER exceeded O.3 3-layer HUD ceiling (0..2)"                                     // | || [O.4.2] ERR_LR  ||
#endif                                                                                                               // | || [O.4.2] END_CLR ||
#if (OMNI_PRESENCE_MAX_STALE_MS < OMNI_PRESENCE_STALE_MIN_ABS)                                                       // | || [O.4.2] CLM_SL  ||
#error "O.4 OMNI_PRESENCE_MAX_STALE_MS fell below O.3 floor (16 ms)"                                                 // | || [O.4.2] ERR_SL  ||
#endif                                                                                                               // | || [O.4.2] END_CSL ||
#if (OMNI_PRESENCE_MAX_STALE_MS > OMNI_PRESENCE_STALE_MAX_ABS)                                                       // | || [O.4.2] CLM_SH  ||
#error "O.4 OMNI_PRESENCE_MAX_STALE_MS exceeded O.3 ceiling (10000 ms)"                                              // | || [O.4.2] ERR_SH  ||
#endif                                                                                                               // | || [O.4.2] END_CSH ||
#if (OMNI_PRESENCE_REQUIRE_PARITY > OMNI_U_CONST(1))                                                                 // | || [O.4.2] CLM_PR  ||
#error "O.4 OMNI_PRESENCE_REQUIRE_PARITY must be 0 or 1"                                                             // | || [O.4.2] ERR_PR  ||
#endif                                                                                                               // | || [O.4.2] END_CPR ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 32B/32B/8B/20B Presence HUD5 PODs ]---------------------------  | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_presence_source OMNI_ENUM_U32 {                                                                // | || [O.4.3] EN_SRC  ||
  OMNI_PRESENCE_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                 // | || [O.4.3] SRC_FLB ||
  OMNI_PRESENCE_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                             // | || [O.4.3] SRC_CFG ||
  OMNI_PRESENCE_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                  // | || [O.4.3] SRC_DAT ||
  OMNI_PRESENCE_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                 // | || [O.4.3] SRC_CFD ||
} omnicode_presence_source_t;                                                                                        // | || [O.4.3] END_SRC ||
/** @brief Quad-state -SI control status for Floor 4D Leaf 1 presence (+1/0/-1/-2). */                               // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_presence_status {                                                                              // | || [O.4.3] EN_ST   ||
  OMNI_PRESENCE_PROCEED = 1,   /**< +1:PROCEED: HUD5 projection, flip parity & heartbeat live. */                    // | || [+1] PROCEED    ||
  OMNI_PRESENCE_AWAIT = 0,     /**< 0:AWAIT: Fallback/config hold or narrowed mode (0x049C). */                      // | || [0] AWAIT       ||
  OMNI_PRESENCE_ROLLBACK = -1, /**< -1:ROLLBACK: Invalid layer, stale heartbeat or cfg (99..9B). */                  // | || [-1] ROLLBACK   ||
  OMNI_PRESENCE_HALT = -2      /**< NULL:HALT (-2): Void rev, HUD5 tamper, parity/lock (97..98). */                  // | || [NULL] HALT     ||
} omnicode_presence_status_t;                                                                                        // | || [O.4.3] END_ST  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                   // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_presence_cpi_signal {                                                                          // | || [O.4.3] EN_CPI  ||
  OMNI_PRESENCE_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed 3-layer HUD5 & heartbeat ground. */                      // | || [+1] CPI_CLEAR  ||
  OMNI_PRESENCE_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on config or narrowed mode. */                          // | || [0] CPI_CATCH   ||
  OMNI_PRESENCE_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on HUD layer, stale beat or cfg. */                     // | || [-1] CPI_THROW  ||
  OMNI_PRESENCE_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on parity/CRC/lock. */                      // | || [NULL] CPI_TRIP ||
} omnicode_presence_cpi_signal_t;                                                                                    // | || [O.4.3] END_CPI ||
/** @brief Portable 32B CRC-32C sealed Flip-the-Stone HUD5 projection POD (8B align, 0 pad). */                      // | || [O.4.3] DOC_HUD ||
typedef struct omnicode_hud_projection {                                                                             // | || [O.4.3] STR_HUD ||
  uint64_t ground_truth_digest; /**< Hardware ground-truth digest shared across L0..L2 (0..7). */                    // | || [POD] HD_GT     ||
  uint64_t room_coord_hash;     /**< Spatial/room coordinate hash preserved on flip (8..15). */                      // | || [POD] HD_RM     ||
  uint32_t hud_magic;           /**< ASCII magic "HUD5" 0x48554435 (bytes 16..19). */                                // | || [POD] HD_MAG    ||
  uint32_t projection_seq;      /**< Monotonic HUD projection / flip counter (bytes 20..23). */                      // | || [POD] HD_SEQ    ||
  uint8_t active_layer;         /**< Active lens layer in [0..2] (byte 24). */                                       // | || [POD] HD_LYR    ||
  uint8_t layer_mask;           /**< Allowed lens bitmask subset of 0x07 (byte 25). */                               // | || [POD] HD_MSK    ||
  uint16_t reserved_pad;        /**< Zero-initialized ABI pad (bytes 26..27). */                                     // | || [POD] HD_PAD    ||
  uint32_t crc32c;              /**< Castagnoli CRC-32C over bytes 0..27 (bytes 28..31). */                          // | || [POD] HD_CRC    ||
} omnicode_hud_projection_t;                                                                                       // ==| || [POD] END_HUD   ||
/** @brief Portable 32B CRC-32C sealed monotonic presence heartbeat state POD (8B align, 0 pad). */                  // | || [O.4.3] DOC_PRS ||
typedef struct omnicode_presence_state {                                                                             // | || [O.4.3] STR_PRS ||
  uint64_t last_heartbeat_us;   /**< Last verified presence heartbeat timestamp in us (0..7). */                     // | || [POD] PS_TS     ||
  uint64_t ground_truth_digest; /**< Non-zero hardware ground-truth digest (bytes 8..15). */                         // | || [POD] PS_GT     ||
  uint32_t state_magic;         /**< ASCII magic "PRS5" 0x50525335 (bytes 16..19). */                                // | || [POD] PS_MAG    ||
  uint32_t heartbeat_seq;       /**< Monotonic presence pulse counter (bytes 20..23). */                             // | || [POD] PS_SEQ    ||
  uint8_t active_layer;         /**< Current active HUD layer in [0..2] (byte 24). */                                // | || [POD] PS_LYR    ||
  uint8_t healthy_flag;         /**< Presence liveness indicator 0/1 (byte 25). */                                   // | || [POD] PS_HL     ||
  uint16_t reserved_pad;        /**< Zero-initialized ABI pad (bytes 26..27). */                                     // | || [POD] PS_PAD    ||
  uint32_t crc32c;              /**< Castagnoli CRC-32C over bytes 0..27 (bytes 28..31). */                          // | || [POD] PS_CRC    ||
} omnicode_presence_state_t;                                                                                       // ==| || [POD] END_PRS   ||
/** @brief Portable 8B Leaf 1 Presence policy card POD (2B align, 0 pad). */                                         // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_presence_cfg {                                                                               // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev; /**< Pinned Rev 5 ABI interface revision (bytes 0..1). */                                  // | || [POD] CF_REV    ||
  uint16_t max_stale_ms;  /**< Max allowed heartbeat staleness [16..10000] ms (bytes 2..3). */                       // | || [POD] CF_STL    ||
  uint8_t mode_mask;      /**< Active 4-lane mask 0x08..0x0F (byte 4). */                                            // | || [POD] CF_MOD    ||
  uint8_t default_layer;  /**< Default Flip-the-Stone HUD layer [0..2] (byte 5). */                                  // | || [POD] CF_LYR    ||
  uint8_t require_parity; /**< Strict cross-layer digest parity enforcement 0/1 (byte 6). */                         // | || [POD] CF_PAR    ||
  uint8_t reserved_pad;   /**< Zero-initialized ABI pad byte (byte 7). */                                            // | || [POD] CF_PAD    ||
} omnicode_presence_cfg_t;                                                                                         // ==| || [POD] END_CFG   ||
/** @brief Portable 20B Leaf 1 Flight Card carrying Twin-Rail posture & 0x03 baton (4B align). */                    // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_presence_flight_card {                                                                       // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Interface rev (Rev 5, bytes 0..3). */                                                 // | || [FC] REV        ||
  uint16_t max_stale_ms;  /**< Resolved max staleness ceiling (bytes 4..5). */                                       // | || [FC] STALE      ||
  uint16_t last_err;      /**< Exact Rank-0 error 0x0497..0x049C or 0 (bytes 6..7). */                               // | || [FC] ERR        ||
  uint8_t mode_mask;      /**< Resolved mode mask 0x08..0x0F (byte 8). */                                            // | || [FC] MODE       ||
  uint8_t default_layer;  /**< Resolved default HUD layer 0..2 (byte 9). */                                          // | || [FC] LYR        ||
  uint8_t source;         /**< Provenance tag 0..3 (byte 10). */                                                     // | || [FC] SRC        ||
  uint8_t commit_ok;      /**< Commit latch 1=pass/rest, 0=refused (byte 11). */                                     // | || [FC] CMT        ||
  int8_t sec1_verify;     /**< Block 4 A.1 caliper verdict (byte 12). */                                             // | || [FC] S1         ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion verdict (byte 13). */                                     // | || [FC] S2         ||
  int8_t sec3_triad;      /**< Block 4 A.3 triad gate verdict (byte 14). */                                          // | || [FC] S3         ||
  int8_t sec4_emerge;     /**< Block 4 A.4 emergence verdict (byte 15). */                                           // | || [FC] S4         ||
  int8_t macro_cpi;       /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                          // | || [FC] MAC        ||
  int8_t micro_si;        /**< Micro -SI control (+1/0/-1/-2, byte 17). */                                           // | || [FC] MIC        ||
  int8_t final_t4;        /**< Composite meet(macro, micro) (byte 18). */                                            // | || [FC] FIN        ||
  uint8_t baton_mask;     /**< Cumulative Floor 4D baton 0x03 (byte 19). */                                          // | || [FC] BTN        ||
} omnicode_presence_flight_card_t;                                                                                 // ==| || [FC] END_FC     ||
#define OMNI_PRS_REV_ ((uint16_t)OMNI_PRESENCE_INTERFACE_REV)                                                        // | || [O.4.3] P_RV    ||
#define OMNI_PRS_STL_ ((uint16_t)OMNI_PRESENCE_MAX_STALE_MS)                                                         // | || [O.4.3] P_ST    ||
#define OMNI_PRS_MOD_ ((uint8_t)OMNI_PRESENCE_DEF_MODE_MASK)                                                         // | || [O.4.3] P_MD    ||
#define OMNI_PRS_LYR_ ((uint8_t)OMNI_PRESENCE_DEFAULT_LAYER)                                                         // | || [O.4.3] P_LY    ||
#define OMNI_PRS_FSTL_ ((uint16_t)OMNI_PRESENCE_STALE_DEF_ABS)                                                       // | || [O.4.3] P_FS    ||
#define OMNI_PRESENCE_DFLT_HI OMNI_PRS_REV_, OMNI_PRS_STL_                                                           // | || [O.4.3] D_HI    ||
#define OMNI_PRESENCE_DFLT_LO OMNI_PRS_MOD_, OMNI_PRS_LYR_                                                           // | || [O.4.3] D_LO    ||
#define OMNI_PRESENCE_DFLT_TL ((uint8_t)OMNI_PRESENCE_REQUIRE_PARITY), ((uint8_t)0U)                                 // | || [O.4.3] D_TL    ||
#define OMNI_PRS_D0_ OMNI_PRESENCE_DFLT_HI                                                                           // | || [O.4.3] D_0     ||
#define OMNI_PRS_D1_ OMNI_PRESENCE_DFLT_LO                                                                           // | || [O.4.3] D_1     ||
#define OMNI_PRS_D2_ OMNI_PRESENCE_DFLT_TL                                                                           // | || [O.4.3] D_2     ||
#define OMNI_PRESENCE_DEFAULT_CFG {OMNI_PRS_D0_, OMNI_PRS_D1_, OMNI_PRS_D2_}                                         // | || [O.4.3] D_CF    ||
#define OMNI_PRESENCE_FB_HI OMNI_PRS_REV_, OMNI_PRS_FSTL_                                                            // | || [O.4.3] F_HI    ||
#define OMNI_PRESENCE_FB_LO ((uint8_t)OMNI_PRESENCE_MODE_ALL), ((uint8_t)0U)                                         // | || [O.4.3] F_LO    ||
#define OMNI_PRESENCE_FB_TL ((uint8_t)1U), ((uint8_t)0U)                                                             // | || [O.4.3] F_TL    ||
#define OMNI_PRESENCE_FALLBACK_CFG {OMNI_PRESENCE_FB_HI, OMNI_PRESENCE_FB_LO, OMNI_PRESENCE_FB_TL}                   // | || [O.4.3] F_CF    ||
/** @brief Return compiled active 8B Floor 4D Leaf 1 presence policy card. */                                        // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_presence_cfg_t omni_presence_default_cfg(void) OMNI_NOEXCEPT {                 // | || [O.4.3] FN_DCF  ||
  const omnicode_presence_cfg_t c = OMNI_PRESENCE_DEFAULT_CFG;                                                       // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return pure baseline 8B survival fallback presence policy card. */                                        // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_presence_cfg_t                                                                 // | || [O.4.3] FN_FCF0 ||
omni_presence_fallback_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] FN_FCF  ||
  const omnicode_presence_cfg_t c = OMNI_PRESENCE_FALLBACK_CFG;                                                      // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_presence_source_is_valid(                                                     // | || [O.4.3] FN_SV   ||
    omnicode_presence_source_t src) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_PRESENCE_SRC_CONFIG_DATA;                                         // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_presence_source_has_config(                                                   // | || [O.4.3] FN_SC   ||
    omnicode_presence_source_t src) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] ARG_SC  ||
  return omni_presence_source_is_valid(src)                                                                          // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_PRESENCE_SRC_CONFIG) != 0U);                                     // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Projects grounded sensory packets onto three Flip-the-Stone lenses (Human, System,     : || [O.5] HUMAN     ||
// ||   :   Bedrock) that always agree 1:1, and flags any stale or reversed heartbeat immediately.                      : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pins 32B HUD5 projections, CRC-32C layer flip parity, 32B PRS5          : || [O.5] ENGINE    ||
// ||   :   heartbeat staleness & exact 0x0497..0x049C error routing over Leaf 0 sense_bridge.h (0x01 -> 0x03).         : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 0 intake, HUD5/PRS5 axioms & 32B/8B/20B PODs locked; yielding cleanly into Block 3 Body.                 : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | HUD5 Projection, Flip & Heartbeat Guard   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] HUD5 Project | [B.2] Flip Parity & Heartbeat | [B.3] T4 & Policy | [B.4] WHY        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only freestanding presence & HUD5 engine (zero heap, zero float).  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   HUD5 Proj   : Projects grounded sense packet onto 32B CRC-32C HUD5 card & validates magic.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Flip & Beat : Flips L0<->L1<->L2 preserving digest 1:1 & guards monotonic heartbeat ticks.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x0497..0x049C cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] 32B Flip-the-Stone HUD5 Projection & Tamper Validation | Z=0 CORE ]---------------------------+ || [B.1] HUD_CORE  ||
// || | DOC: WHAT - Projects a validated sense packet onto a 32B HUD5 card & validates HUD5 magic/CRC/layer integrity.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops spoofed HUD lenses or tampered digests via Castagnoli CRC-32C fail-closed check (0x0498).     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 binds ground_truth_digest + room_coord_hash, checks layer [0..2] & seals 28B prefix CRC-32C.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Forward Policy Hook, HUD5 Projection & Validation API ]-------------------------------------------- | || [B.1.1] HUD_API ||
/** @brief Forward prototype for Leaf 1 cfg validator used by B.1/B.2 core helpers. */                               // | || [B.1.1] FWD_DOC ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_validate_cfg(                               // | || [B.1.1] FWD_1   ||
    const omnicode_presence_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT;                              // | || [B.1.1] FWD_2   ||
/** @brief Validate a 32B HUD5 projection card against magic, CRC-32C, ground truth & layer. */                      // | || [B.1.1] DOC_HV  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_hud_validate(                               // | || [B.1.1] FN_HV1  ||
    const omnicode_hud_projection_t *hud, const omnicode_presence_cfg_t *cfg,                                        // | || [B.1.1] FN_HV2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_HV3  ||
  uint16_t cerr = 0U;                                                                                                // | || [B.1.1] HV_CE   ||
  uint32_t expected_crc = 0U;                                                                                        // | || [B.1.1] HV_CRC  ||
  enum omnicode_presence_status cst;                                                                                 // | || [B.1.1] HV_CS   ||
  if ((hud == OMNI_NULL) || (cfg == OMNI_NULL)) {                                                                    // | || [B.1.1] HV_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] HV_NLE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.1.1] HV_NLR  ||
  }                                                                                                                  // | || [B.1.1] HV_ENL  ||
  cst = omni_presence_validate_cfg(cfg, &cerr);                                                                      // | || [B.1.1] HV_VC   ||
  if (cst < OMNI_PRESENCE_AWAIT) {                                                                                   // | || [B.1.1] HV_VCE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.1.1] HV_VCW  ||
    return cst;                                                                                                      // | || [B.1.1] HV_VCR  ||
  }                                                                                                                  // | || [B.1.1] HV_EVC  ||
  expected_crc = omni_crc32c((const void *)hud, (size_t)OMNI_PRESENCE_CRC_SPAN_BYTES);                               // | || [B.1.1] HV_EXP  ||
  if ((hud->hud_magic != (uint32_t)OMNI_PRESENCE_HUD_MAGIC)                                                          // | || [B.1.1] HV_MG1  ||
      || (hud->crc32c != expected_crc)                                                                               // | || [B.1.1] HV_MG2  ||
      || (hud->ground_truth_digest == 0ULL) || (hud->reserved_pad != 0U)) {                                          // | || [B.1.1] HV_MG3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK; }                             // | || [B.1.1] HV_MGE  ||
    return OMNI_PRESENCE_HALT;                                                                                       // | || [B.1.1] HV_MGH  ||
  }                                                                                                                  // | || [B.1.1] HV_EMG  ||
  if ((hud->active_layer >= (uint8_t)OMNI_PRESENCE_LAYER_COUNT)                                                      // | || [B.1.1] HV_LR1  ||
      || (hud->layer_mask == 0U)                                                                                     // | || [B.1.1] HV_LR2  ||
      || ((hud->layer_mask & ~(uint8_t)OMNI_PRESENCE_LAYER_MASK_ALL) != 0U)                                          // | || [B.1.1] HV_LR3  ||
      || ((hud->layer_mask & (uint8_t)(1U << hud->active_layer)) == 0U)) {                                           // | || [B.1.1] HV_LR4  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_INVALID_HUD_LAYER; }                          // | || [B.1.1] HV_LRE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.1.1] HV_LRR  ||
  }                                                                                                                  // | || [B.1.1] HV_ELR  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] HV_E0   ||
  return OMNI_PRESENCE_PROCEED;                                                                                    // ==| || [B.1.1] HV_OK   ||
}                                                                                                                    // | || [B.1.1] END_HV  ||
/** @brief Project a grounded sense packet onto a 32B CRC-32C sealed HUD5 projection card. */                        // | || [B.1.1] DOC_HP  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_hud_project(                                // | || [B.1.1] FN_HP1  ||
    const omnicode_sense_packet_t *pkt, uint64_t room_coord_hash, uint8_t layer, uint8_t layer_mask,                 // | || [B.1.1] FN_HP2  ||
    const omnicode_presence_cfg_t *cfg, omnicode_hud_projection_t *OMNI_RESTRICT out_hud,                            // | || [B.1.1] FN_HP3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_HP4  ||
  const omnicode_sense_bridge_cfg_t sbr_cfg = omni_sense_bridge_fallback_cfg();                                      // | || [B.1.1] HP_SB   ||
  omnicode_hud_projection_t tmp;                                                                                     // | || [B.1.1] HP_TMP  ||
  uint16_t cerr = 0U;                                                                                                // | || [B.1.1] HP_CE   ||
  enum omnicode_presence_status cst;                                                                                 // | || [B.1.1] HP_CS   ||
  enum omnicode_sense_bridge_status pst;                                                                             // | || [B.1.1] HP_PS   ||
  if ((pkt == OMNI_NULL) || (cfg == OMNI_NULL) || (out_hud == OMNI_NULL)) {                                          // | || [B.1.1] HP_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] HP_NLE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.1.1] HP_NLR  ||
  }                                                                                                                  // | || [B.1.1] HP_ENL  ||
  cst = omni_presence_validate_cfg(cfg, &cerr);                                                                      // | || [B.1.1] HP_VC   ||
  if (cst < OMNI_PRESENCE_AWAIT) {                                                                                   // | || [B.1.1] HP_VCE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.1.1] HP_VCW  ||
    return cst;                                                                                                      // | || [B.1.1] HP_VCR  ||
  }                                                                                                                  // | || [B.1.1] HP_EVC  ||
  pst = omni_sense_bridge_packet_validate(pkt, &sbr_cfg, &cerr);                                                     // | || [B.1.1] HP_PV   ||
  if (pst == OMNI_SENSE_BRIDGE_HALT) {                                                                               // | || [B.1.1] HP_PVH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK; }                             // | || [B.1.1] HP_PVE  ||
    return OMNI_PRESENCE_HALT;                                                                                       // | || [B.1.1] HP_PVR  ||
  }                                                                                                                  // | || [B.1.1] HP_EPV  ||
  if (pst < OMNI_SENSE_BRIDGE_AWAIT) {                                                                               // | || [B.1.1] HP_PV2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.1.1] HP_P2E  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.1.1] HP_P2R  ||
  }                                                                                                                  // | || [B.1.1] HP_EP2  ||
  if ((layer >= (uint8_t)OMNI_PRESENCE_LAYER_COUNT) || (layer_mask == 0U)                                            // | || [B.1.1] HP_LR1  ||
      || ((layer_mask & ~(uint8_t)OMNI_PRESENCE_LAYER_MASK_ALL) != 0U)                                               // | || [B.1.1] HP_LR2  ||
      || ((layer_mask & (uint8_t)(1U << layer)) == 0U)) {                                                            // | || [B.1.1] HP_LR3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_INVALID_HUD_LAYER; }                          // | || [B.1.1] HP_LRE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.1.1] HP_LRR  ||
  }                                                                                                                  // | || [B.1.1] HP_ELR  ||
  omni_memzero_fixed(&tmp, sizeof(tmp));                                                                             // | || [B.1.1] HP_ZT   ||
  tmp.ground_truth_digest = pkt->hardware_ground_truth;                                                              // | || [B.1.1] HP_GT   ||
  tmp.room_coord_hash = room_coord_hash;                                                                             // | || [B.1.1] HP_RM   ||
  tmp.hud_magic = (uint32_t)OMNI_PRESENCE_HUD_MAGIC;                                                                 // | || [B.1.1] HP_MG   ||
  tmp.projection_seq = 1U;                                                                                           // | || [B.1.1] HP_SQ   ||
  tmp.active_layer = layer;                                                                                          // | || [B.1.1] HP_LR   ||
  tmp.layer_mask = layer_mask;                                                                                       // | || [B.1.1] HP_MK   ||
  tmp.crc32c = omni_crc32c((const void *)&tmp, (size_t)OMNI_PRESENCE_CRC_SPAN_BYTES);                                // | || [B.1.1] HP_CR   ||
  *out_hud = tmp;                                                                                                    // | || [B.1.1] HP_WR   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] HP_E0   ||
  return OMNI_PRESENCE_PROCEED;                                                                                    // ==| || [B.1.1] HP_OK   ||
}                                                                                                                    // | || [B.1.1] END_HP  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Flip-the-Stone Layer Switch, Parity Verifier & Heartbeat Staleness | Z=0 PRESENCE ]---------+ || [B.2] PRESENCE  ||
// || | DOC: WHAT - Flips HUD5 L0<->L1<->L2 preserving digests 1:1, checks pair parity & guards monotonic heartbeats.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures Human, System & Raw Bedrock views never diverge and stale presence beats trigger 0x049A.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Re-validates source HUD5 CRC-32C before flipping and computes pure-integer us-to-ms tick delta.     | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: HUD5 Layer Flip, Cross-Layer Parity & Monotonic Heartbeat Staleness API ]-------------------------- | || [B.2.1] FLP_API ||
/** @brief Flip a sealed HUD5 card to target_layer preserving ground_truth_digest & room hash. */                    // | || [B.2.1] DOC_FL  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_hud_flip_layer(                             // | || [B.2.1] FN_FL1  ||
    const omnicode_hud_projection_t *src_hud, uint8_t target_layer,                                                  // | || [B.2.1] FN_FL2  ||
    const omnicode_presence_cfg_t *cfg, omnicode_hud_projection_t *OMNI_RESTRICT out_hud,                            // | || [B.2.1] FN_FL2B ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_FL3  ||
  omnicode_hud_projection_t tmp;                                                                                     // | || [B.2.1] FL_TMP  ||
  uint16_t verr = 0U;                                                                                                // | || [B.2.1] FL_VE   ||
  enum omnicode_presence_status vst;                                                                                 // | || [B.2.1] FL_VS   ||
  if ((src_hud == OMNI_NULL) || (cfg == OMNI_NULL) || (out_hud == OMNI_NULL)) {                                      // | || [B.2.1] FL_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] FL_NLE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.2.1] FL_NLR  ||
  }                                                                                                                  // | || [B.2.1] FL_ENL  ||
  vst = omni_presence_hud_validate(src_hud, cfg, &verr);                                                             // | || [B.2.1] FL_VL   ||
  if (vst < OMNI_PRESENCE_AWAIT) {                                                                                   // | || [B.2.1] FL_VLE  ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.2.1] FL_VLW  ||
    return vst;                                                                                                      // | || [B.2.1] FL_VLR  ||
  }                                                                                                                  // | || [B.2.1] FL_EVL  ||
  if ((target_layer >= (uint8_t)OMNI_PRESENCE_LAYER_COUNT)                                                           // | || [B.2.1] FL_LR1  ||
      || ((src_hud->layer_mask & (uint8_t)(1U << target_layer)) == 0U)) {                                            // | || [B.2.1] FL_LR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_INVALID_HUD_LAYER; }                          // | || [B.2.1] FL_LRE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.2.1] FL_LRR  ||
  }                                                                                                                  // | || [B.2.1] FL_ELR  ||
  tmp = *src_hud;                                                                                                    // | || [B.2.1] FL_CP   ||
  tmp.active_layer = target_layer;                                                                                   // | || [B.2.1] FL_SET  ||
  tmp.projection_seq = src_hud->projection_seq + 1U;                                                                 // | || [B.2.1] FL_SEQ  ||
  tmp.crc32c = omni_crc32c((const void *)&tmp, (size_t)OMNI_PRESENCE_CRC_SPAN_BYTES);                                // | || [B.2.1] FL_CRC  ||
  *out_hud = tmp;                                                                                                    // | || [B.2.1] FL_WR   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] FL_E0   ||
  return OMNI_PRESENCE_PROCEED;                                                                                    // ==| || [B.2.1] FL_OK   ||
}                                                                                                                    // | || [B.2.1] END_FL  ||
/** @brief Verify two HUD5 lens projections share identical ground_truth_digest & room hash. */                      // | || [B.2.1] DOC_PR  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_hud_verify_parity(                          // | || [B.2.1] FN_PR1  ||
    const omnicode_hud_projection_t *a, const omnicode_hud_projection_t *b,                                          // | || [B.2.1] FN_PR2  ||
    const omnicode_presence_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.2.1] FN_PR3  ||
  uint16_t err_a = 0U;                                                                                               // | || [B.2.1] PR_EA   ||
  uint16_t err_b = 0U;                                                                                               // | || [B.2.1] PR_EB   ||
  enum omnicode_presence_status sa;                                                                                  // | || [B.2.1] PR_SA   ||
  enum omnicode_presence_status sb;                                                                                  // | || [B.2.1] PR_SB   ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL) || (cfg == OMNI_NULL)) {                                                  // | || [B.2.1] PR_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] PR_NLE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.2.1] PR_NLR  ||
  }                                                                                                                  // | || [B.2.1] PR_ENL  ||
  sa = omni_presence_hud_validate(a, cfg, &err_a);                                                                   // | || [B.2.1] PR_VA   ||
  if (sa < OMNI_PRESENCE_AWAIT) {                                                                                    // | || [B.2.1] PR_VAE  ||
    if (out_err != OMNI_NULL) { *out_err = err_a; }                                                                  // | || [B.2.1] PR_VAW  ||
    return sa;                                                                                                       // | || [B.2.1] PR_VAR  ||
  }                                                                                                                  // | || [B.2.1] PR_EVA  ||
  sb = omni_presence_hud_validate(b, cfg, &err_b);                                                                   // | || [B.2.1] PR_VB   ||
  if (sb < OMNI_PRESENCE_AWAIT) {                                                                                    // | || [B.2.1] PR_VBE  ||
    if (out_err != OMNI_NULL) { *out_err = err_b; }                                                                  // | || [B.2.1] PR_VBW  ||
    return sb;                                                                                                       // | || [B.2.1] PR_VBR  ||
  }                                                                                                                  // | || [B.2.1] PR_EVB  ||
  if ((cfg->require_parity != 0U)                                                                                    // | || [B.2.1] PR_CK1  ||
      && ((a->ground_truth_digest != b->ground_truth_digest)                                                         // | || [B.2.1] PR_CK2  ||
          || (a->room_coord_hash != b->room_coord_hash))) {                                                          // | || [B.2.1] PR_CK3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK; }                             // | || [B.2.1] PR_CKE  ||
    return OMNI_PRESENCE_HALT;                                                                                       // | || [B.2.1] PR_CKH  ||
  }                                                                                                                  // | || [B.2.1] PR_ECK  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] PR_E0   ||
  return OMNI_PRESENCE_PROCEED;                                                                                    // ==| || [B.2.1] PR_OK   ||
}                                                                                                                    // | || [B.2.1] END_PR  ||
/** @brief Verify 32B HUD5 lens & 32B PRP5 proprioception card share exact ground_truth_digest. */                   // | || [B.2.1] DOC_BP  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_hud_bind_proprioception(                    // | || [B.2.1] FN_BP1  ||
    const omnicode_hud_projection_t *hud, const omnicode_proprioception_card_t *prp,                                 // | || [B.2.1] FN_BP2  ||
    const omnicode_sense_bridge_cfg_t *sb_cfg, const omnicode_presence_cfg_t *prs_cfg,                               // | || [B.2.1] FN_BP3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_BP4  ||
  uint16_t herr = 0U;                                                                                                // | || [B.2.1] BP_HE   ||
  uint16_t perr = 0U;                                                                                                // | || [B.2.1] BP_PE   ||
  enum omnicode_presence_status hst;                                                                                 // | || [B.2.1] BP_HS   ||
  enum omnicode_sense_bridge_status pst;                                                                             // | || [B.2.1] BP_PS   ||
  if ((hud == OMNI_NULL) || (prp == OMNI_NULL) || (sb_cfg == OMNI_NULL) || (prs_cfg == OMNI_NULL)) {                 // | || [B.2.1] BP_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] BP_NLE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.2.1] BP_NLR  ||
  }                                                                                                                  // | || [B.2.1] BP_ENL  ||
  hst = omni_presence_hud_validate(hud, prs_cfg, &herr);                                                             // | || [B.2.1] BP_HV   ||
  if (hst < OMNI_PRESENCE_AWAIT) {                                                                                   // | || [B.2.1] BP_HVE  ||
    if (out_err != OMNI_NULL) { *out_err = herr; }                                                                   // | || [B.2.1] BP_HVW  ||
    return hst;                                                                                                      // | || [B.2.1] BP_HVR  ||
  }                                                                                                                  // | || [B.2.1] BP_EHV  ||
  pst = omni_sense_bridge_proprioception_eval(prp, sb_cfg, &perr);                                                   // | || [B.2.1] BP_PV   ||
  if (pst < OMNI_SENSE_BRIDGE_AWAIT) {                                                                               // | || [B.2.1] BP_PVE  ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.2.1] BP_PV0  ||
      *out_err = (pst == OMNI_SENSE_BRIDGE_HALT) ? (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK                        // | || [B.2.1] BP_PV1  ||
                                                 : (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR;                         // | || [B.2.1] BP_PV2  ||
    }                                                                                                                // | || [B.2.1] BP_PV3  ||
    return (pst == OMNI_SENSE_BRIDGE_HALT) ? OMNI_PRESENCE_HALT : OMNI_PRESENCE_ROLLBACK;                            // | || [B.2.1] BP_PVR  ||
  }                                                                                                                  // | || [B.2.1] BP_EPV  ||
  if (hud->ground_truth_digest != prp->ground_truth_digest) {                                                        // | || [B.2.1] BP_DV   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK; }                             // | || [B.2.1] BP_DVE  ||
    return OMNI_PRESENCE_HALT;                                                                                       // | || [B.2.1] BP_DVH  ||
  }                                                                                                                  // | || [B.2.1] BP_EDV  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] BP_E0   ||
  return OMNI_PRESENCE_PROCEED;                                                                                    // ==| || [B.2.1] BP_OK   ||
}                                                                                                                    // | || [B.2.1] END_BP  ||
/** @brief Seal a 32B PRS5 presence heartbeat state card with Castagnoli CRC-32C. */                                 // | || [B.2.1] DOC_HS  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_heartbeat_seal(                             // | || [B.2.1] FN_HS1  ||
    omnicode_presence_state_t *st, const omnicode_presence_cfg_t *cfg,                                               // | || [B.2.1] FN_HS2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_HS3  ||
  uint16_t cerr = 0U;                                                                                                // | || [B.2.1] HS_CE   ||
  enum omnicode_presence_status cst;                                                                                 // | || [B.2.1] HS_CS   ||
  if ((st == OMNI_NULL) || (cfg == OMNI_NULL)) {                                                                     // | || [B.2.1] HS_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] HS_NLE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.2.1] HS_NLR  ||
  }                                                                                                                  // | || [B.2.1] HS_ENL  ||
  cst = omni_presence_validate_cfg(cfg, &cerr);                                                                      // | || [B.2.1] HS_VC   ||
  if (cst < OMNI_PRESENCE_AWAIT) {                                                                                   // | || [B.2.1] HS_VCE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.2.1] HS_VCW  ||
    return cst;                                                                                                      // | || [B.2.1] HS_VCR  ||
  }                                                                                                                  // | || [B.2.1] HS_EVC  ||
  if ((st->ground_truth_digest == 0ULL) || (st->reserved_pad != 0U) || (st->healthy_flag > 1U)) {                    // | || [B.2.1] HS_GT   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK; }                             // | || [B.2.1] HS_GTE  ||
    return OMNI_PRESENCE_HALT;                                                                                       // | || [B.2.1] HS_GTH  ||
  }                                                                                                                  // | || [B.2.1] HS_EGT  ||
  if (st->active_layer >= (uint8_t)OMNI_PRESENCE_LAYER_COUNT) {                                                      // | || [B.2.1] HS_LR   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_INVALID_HUD_LAYER; }                          // | || [B.2.1] HS_LRE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.2.1] HS_LRR  ||
  }                                                                                                                  // | || [B.2.1] HS_ELR  ||
  st->state_magic = (uint32_t)OMNI_PRESENCE_STATE_MAGIC;                                                             // | || [B.2.1] HS_MG   ||
  st->crc32c = omni_crc32c((const void *)st, (size_t)OMNI_PRESENCE_CRC_SPAN_BYTES);                                  // | || [B.2.1] HS_CRC  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] HS_E0   ||
  return OMNI_PRESENCE_PROCEED;                                                                                    // ==| || [B.2.1] HS_OK   ||
}                                                                                                                    // | || [B.2.1] END_HS  ||
/** @brief Check monotonic presence heartbeat against CRC-32C & max_stale_ms ceiling. */                             // | || [B.2.1] DOC_HC  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_heartbeat_check(                            // | || [B.2.1] FN_HC1  ||
    const omnicode_presence_state_t *st, uint64_t now_us, const omnicode_presence_cfg_t *cfg,                        // | || [B.2.1] FN_HC2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_HC3  ||
  uint16_t cerr = 0U;                                                                                                // | || [B.2.1] HC_CE   ||
  uint32_t expected_crc = 0U;                                                                                        // | || [B.2.1] HC_CRC  ||
  uint64_t delta_us = 0ULL;                                                                                          // | || [B.2.1] HC_DUS  ||
  uint64_t delta_ms = 0ULL;                                                                                          // | || [B.2.1] HC_DMS  ||
  enum omnicode_presence_status cst;                                                                                 // | || [B.2.1] HC_CS   ||
  if ((st == OMNI_NULL) || (cfg == OMNI_NULL)) {                                                                     // | || [B.2.1] HC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] HC_NLE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.2.1] HC_NLR  ||
  }                                                                                                                  // | || [B.2.1] HC_ENL  ||
  cst = omni_presence_validate_cfg(cfg, &cerr);                                                                      // | || [B.2.1] HC_VC   ||
  if (cst < OMNI_PRESENCE_AWAIT) {                                                                                   // | || [B.2.1] HC_VCE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.2.1] HC_VCW  ||
    return cst;                                                                                                      // | || [B.2.1] HC_VCR  ||
  }                                                                                                                  // | || [B.2.1] HC_EVC  ||
  expected_crc = omni_crc32c((const void *)st, (size_t)OMNI_PRESENCE_CRC_SPAN_BYTES);                                // | || [B.2.1] HC_EXP  ||
  if ((st->state_magic != (uint32_t)OMNI_PRESENCE_STATE_MAGIC)                                                       // | || [B.2.1] HC_MG1  ||
      || (st->crc32c != expected_crc)                                                                                // | || [B.2.1] HC_MG2  ||
      || (st->ground_truth_digest == 0ULL) || (st->reserved_pad != 0U)) {                                            // | || [B.2.1] HC_MG3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK; }                             // | || [B.2.1] HC_MGE  ||
    return OMNI_PRESENCE_HALT;                                                                                       // | || [B.2.1] HC_MGH  ||
  }                                                                                                                  // | || [B.2.1] HC_EMG  ||
  if (omni_ticks_delta_checked(st->last_heartbeat_us, now_us, &delta_us) != OMNI_TICKS_PROCEED) {                    // | || [B.2.1] HC_RV   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_STALE_HEARTBEAT; }                            // | || [B.2.1] HC_RVE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.2.1] HC_RVR  ||
  }                                                                                                                  // | || [B.2.1] HC_ERV  ||
  delta_ms = delta_us / (uint64_t)OMNI_PRESENCE_US_PER_MS;                                                           // | || [B.2.1] HC_DLT  ||
  if ((delta_ms > (uint64_t)cfg->max_stale_ms) || (st->healthy_flag == 0U)) {                                        // | || [B.2.1] HC_ST   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_STALE_HEARTBEAT; }                            // | || [B.2.1] HC_STE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.2.1] HC_STR  ||
  }                                                                                                                  // | || [B.2.1] HC_EST  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] HC_E0   ||
  return OMNI_PRESENCE_PROCEED;                                                                                    // ==| || [B.2.1] HC_OK   ||
}                                                                                                                    // | || [B.2.1] END_HC  ||
/** @brief Read @-3 its/local SMP/NUMA/APIC/flags from RegBank via Floor 3 CSR accessor. */                          // | || [B.2.1] DOC_IL  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_emb_presence_read_its_local(                         // | || [B.2.1] FN_IL1  ||
    const omnicode_regbank_t *bank, uint8_t *OMNI_RESTRICT out_numa,                                                 // | || [B.2.1] FN_IL2  ||
    uint8_t *OMNI_RESTRICT out_smt, uint16_t *OMNI_RESTRICT out_apic,                                                // | || [B.2.1] FN_IL3  ||
    uint16_t *OMNI_RESTRICT out_cpu_slot, uint16_t *OMNI_RESTRICT out_flags,                                         // | || [B.2.1] FN_IL4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_IL5  ||
  if (omni_regbank_read_its_local(bank, out_numa, out_smt, out_apic, out_cpu_slot, out_flags)                        // | || [B.2.1] IL_RD1  ||
      != OMNI_REG_BANK_PROCEED) {                                                                                    // | || [B.2.1] IL_RD2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.2.1] IL_ER   ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.2.1] IL_RB   ||
  }                                                                                                                  // | || [B.2.1] IL_END  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] IL_E0   ||
  return OMNI_PRESENCE_PROCEED;                                                                                    // ==| || [B.2.1] IL_OK   ||
}                                                                                                                    // | || [B.2.1] END_IL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} T4 Meet-Lattice, Twin-Rail Transducers & Policy Resolver | Z=0 POLICY ]-----------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Provides monotone T4 meet, CPI<->SI transducers, cfg validator & zero-mutation resolver core.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED dominance and exact 0x0497..0x049C error reporting.      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 maps T4 lattice; B.3.2 validates 8B policy cards & resolves provenance with Null-Sink guard.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Monotone T4 Meet-Semilattice & CPI- <-> -SI Transducers ]------------------------------------------ | || [B.3.1] LATTICE ||
/** @brief Monotone T4 meet-semilattice: HALT (-2) < ROLLBACK (-1) < AWAIT (0) < PROCEED (+1). */                    // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_t4_meet(                                    // | || [B.3.1] FN_MT1  ||
    enum omnicode_presence_status a, enum omnicode_presence_status b) OMNI_NOEXCEPT {                                // | || [B.3.1] FN_MT2  ||
  if ((a == OMNI_PRESENCE_HALT) || (b == OMNI_PRESENCE_HALT)                                                         // | || [B.3.1] MT_H1   ||
      || ((int)a < (int)OMNI_PRESENCE_ROLLBACK) || ((int)b < (int)OMNI_PRESENCE_ROLLBACK)) {                         // | || [B.3.1] MT_H2   ||
    return OMNI_PRESENCE_HALT;                                                                                       // | || [B.3.1] MT_HR   ||
  }                                                                                                                  // | || [B.3.1] MT_HE   ||
  if ((a == OMNI_PRESENCE_ROLLBACK) || (b == OMNI_PRESENCE_ROLLBACK)) {                                              // | || [B.3.1] MT_RB   ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.3.1] MT_RB2  ||
  }                                                                                                                  // | || [B.3.1] MT_RB3  ||
  if ((a == OMNI_PRESENCE_AWAIT) || (b == OMNI_PRESENCE_AWAIT)) { return OMNI_PRESENCE_AWAIT; }                      // | || [B.3.1] MT_AW   ||
  return OMNI_PRESENCE_PROCEED;                                                                                    // ==| || [B.3.1] MT_OK   ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Translate -SI status to CPI- clarity signal (+1/0/-1/-2). */                                              // | || [B.3.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_presence_cpi_signal omni_presence_si_to_cpi(                              // | || [B.3.1] FN_S2C  ||
    enum omnicode_presence_status st) OMNI_NOEXCEPT {                                                                // | || [B.3.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_PRESENCE_PROCEED, OMNI_PRESENCE_CPI_CLEAR);                                               // | || [B.3.1] S2C_CL  ||
  if (st == OMNI_PRESENCE_AWAIT) { return OMNI_PRESENCE_CPI_CATCH; }                                                 // | || [B.3.1] S2C_CA  ||
  OMNI_THROW_IF(st == OMNI_PRESENCE_ROLLBACK, OMNI_PRESENCE_CPI_THROW);                                              // | || [B.3.1] S2C_TH  ||
  return OMNI_PRESENCE_CPI_TRIP;                                                                                   // ==| || [B.3.1] S2C_TR  ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
/** @brief Translate CPI- clarity signal to monotone -SI status (+1/0/-1/-2). */                                     // | || [B.3.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_cpi_to_si(                                  // | || [B.3.1] FN_C2S  ||
    enum omnicode_presence_cpi_signal sig) OMNI_NOEXCEPT {                                                           // | || [B.3.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_PRESENCE_CPI_CLEAR, OMNI_PRESENCE_PROCEED);                                              // | || [B.3.1] C2S_PR  ||
  if (sig == OMNI_PRESENCE_CPI_CATCH) { return OMNI_PRESENCE_AWAIT; }                                                // | || [B.3.1] C2S_AW  ||
  OMNI_THROW_IF(sig == OMNI_PRESENCE_CPI_THROW, OMNI_PRESENCE_ROLLBACK);                                             // | || [B.3.1] C2S_RB  ||
  return OMNI_PRESENCE_HALT;                                                                                       // ==| || [B.3.1] C2S_HL  ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
/** @brief Project ground meet onto Macro CPI- clarity rail (injected config -> 0:CATCH). */                         // | || [B.3.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_presence_cpi_signal omni_presence_macro_from_ground(                      // | || [B.3.1] FN_MFG  ||
    enum omnicode_presence_status s_ground) OMNI_NOEXCEPT {                                                          // | || [B.3.1] ARG_MFG ||
  if ((s_ground == OMNI_PRESENCE_PROCEED) && (OMNI_PRESENCE_CFG_INJECTED > 0)) {                                     // | || [B.3.1] MFG_INJ ||
    return OMNI_PRESENCE_CPI_CATCH;                                                                                  // | || [B.3.1] MFG_CAT ||
  }                                                                                                                  // | || [B.3.1] MFG_EN  ||
  return omni_presence_si_to_cpi(s_ground);                                                                        // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: Policy Card Validation & Zero-Mutation Provenance Resolver ]--------------------------------------- | || [B.3.2] POLICY  ||
/** @brief Validate 8B presence policy card emitting exact 0x0497..0x049C Rank-0 codes. */                           // | || [B.3.2] DOC_VC  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_validate_cfg(                               // | || [B.3.2] FN_VC1  ||
    const omnicode_presence_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                             // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] VC_NLE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.3.2] VC_NLR  ||
  }                                                                                                                  // | || [B.3.2] VC_ENL  ||
  if ((cfg->interface_rev == OMNI_PRESENCE_VOID_REV0)                                                                // | || [B.3.2] VC_VR   ||
      || (cfg->interface_rev == OMNI_PRESENCE_VOID_REV16)) {                                                         // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_VOID_REV; }                                   // | || [B.3.2] VC_VE   ||
    return OMNI_PRESENCE_HALT;                                                                                       // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EV   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_PRESENCE_MODE_PARITY_LOCK) == 0U) {                                            // | || [B.3.2] VC_LK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK; }                             // | || [B.3.2] VC_LE   ||
    return OMNI_PRESENCE_HALT;                                                                                       // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_EL   ||
  if (cfg->default_layer >= (uint8_t)OMNI_PRESENCE_LAYER_COUNT) {                                                    // | || [B.3.2] VC_LR   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_INVALID_HUD_LAYER; }                          // | || [B.3.2] VC_LRE  ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.3.2] VC_LRR  ||
  }                                                                                                                  // | || [B.3.2] VC_ELR  ||
  if ((cfg->max_stale_ms < (uint16_t)OMNI_PRESENCE_STALE_MIN_ABS)                                                    // | || [B.3.2] VC_S1   ||
      || (cfg->max_stale_ms > (uint16_t)OMNI_PRESENCE_STALE_MAX_ABS)) {                                              // | || [B.3.2] VC_S2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_STALE_HEARTBEAT; }                            // | || [B.3.2] VC_SE   ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.3.2] VC_SR   ||
  }                                                                                                                  // | || [B.3.2] VC_ES   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_PRESENCE_INTERFACE_REV)                                                  // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_PRESENCE_MODE_ALL)                                                          // | || [B.3.2] VC_B2   ||
      || (cfg->require_parity > 1U) || (cfg->reserved_pad != 0U)) {                                                  // | || [B.3.2] VC_B3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] VC_BE   ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_PRESENCE_MODE_ALL) {                                                           // | || [B.3.2] VC_AW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_AWAIT_HOLD; }                                 // | || [B.3.2] VC_AE   ||
    return OMNI_PRESENCE_AWAIT;                                                                                      // | || [B.3.2] VC_AR   ||
  }                                                                                                                  // | || [B.3.2] VC_EA   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_PRESENCE_PROCEED;                                                                                    // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
/** @brief Internal resolver exporting cfg, src & exact Rank-0 error (Null-Sink Dominance). */                       // | || [B.3.2] DOC_RE  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_resolve_cfg_err_(                           // | || [B.3.2] FN_RE1  ||
    const omnicode_presence_cfg_t *raw_cfg, omnicode_presence_source_t caller_src,                                   // | || [B.3.2] FN_RE2  ||
    omnicode_presence_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RE3  ||
    omnicode_presence_source_t *OMNI_RESTRICT out_src,                                                               // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_presence_cfg_t def_cfg = omni_presence_default_cfg();                                               // | || [B.3.2] RE_DEF  ||
  const bool injected = (OMNI_PRESENCE_CFG_INJECTED > 0);                                                            // | || [B.3.2] RE_INJ  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VE   ||
  enum omnicode_presence_status vst;                                                                                 // | || [B.3.2] RE_VS   ||
  if ((out_cfg == OMNI_NULL) || !omni_presence_source_is_valid(caller_src)) {                                        // | || [B.3.2] RE_SNK  ||
    if ((raw_cfg != OMNI_NULL)                                                                                       // | || [B.3.2] RE_SH   ||
        && (omni_presence_validate_cfg(raw_cfg, &verr) == OMNI_PRESENCE_HALT)) {                                     // | || [B.3.2] RE_SH2  ||
      if (out_err != OMNI_NULL) { *out_err = verr; }                                                                 // | || [B.3.2] RE_SHE  ||
      return OMNI_PRESENCE_HALT;                                                                                     // | || [B.3.2] RE_SHR  ||
    }                                                                                                                // | || [B.3.2] RE_ESH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                               // | || [B.3.2] RE_SE   ||
    return OMNI_PRESENCE_ROLLBACK;                                                                                   // | || [B.3.2] RE_SR   ||
  }                                                                                                                  // | || [B.3.2] RE_ESK  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    *out_cfg = def_cfg;                                                                                              // | || [B.3.2] RE_FW   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.3.2] RE_FS1  ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_PRESENCE_SRC_CONFIG, OMNI_PRESENCE_SRC_FALLBACK);                      // | || [B.3.2] RE_FS2  ||
    }                                                                                                                // | || [B.3.2] RE_FS3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_AWAIT_HOLD; }                                 // | || [B.3.2] RE_FE   ||
    return OMNI_PRESENCE_AWAIT;                                                                                      // | || [B.3.2] RE_FR   ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  vst = omni_presence_validate_cfg(raw_cfg, &verr);                                                                  // | || [B.3.2] RE_VL   ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_VWE  ||
  OMNI_TRIPWIRE_GATE(vst != OMNI_PRESENCE_HALT, OMNI_PRESENCE_HALT);                                                 // | || [B.3.2] RE_VHL  ||
  OMNI_THROW_IF(vst < OMNI_PRESENCE_AWAIT, vst);                                                                     // | || [B.3.2] RE_VTW  ||
  {                                                                                                                  // | || [B.3.2] RE_OK   ||
    const omnicode_presence_source_t eff_src = OMNI_CATCH_OR(                                                        // | || [B.3.2] RE_ES1  ||
        caller_src == OMNI_PRESENCE_SRC_FALLBACK, OMNI_PRESENCE_SRC_DATA, caller_src);                               // | || [B.3.2] RE_ES2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.3.2] RE_WC   ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.3.2] RE_WS   ||
    if (omni_presence_source_has_config(eff_src)) {                                                                  // | || [B.3.2] RE_CF   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_AWAIT_HOLD; }                               // | || [B.3.2] RE_CE   ||
      return OMNI_PRESENCE_AWAIT;                                                                                    // | || [B.3.2] RE_CR   ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EOK  ||
  return vst;                                                                                                      // ==| || [B.3.2] RE_RT   ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
/** @brief Resolve Leaf 1 presence policy card with explicit 2-bit caller provenance. */                             // | || [B.3.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_resolve_cfg_from(                           // | || [B.3.2] FN_RF1  ||
    const omnicode_presence_cfg_t *raw_cfg, omnicode_presence_source_t caller_src,                                   // | || [B.3.2] FN_RF2  ||
    omnicode_presence_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RF3  ||
    omnicode_presence_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                               // | || [B.3.2] FN_RF4  ||
  return omni_presence_resolve_cfg_err_(                                                                             // | || [B.3.2] RF_RET0 ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
/** @brief Resolve Leaf 1 presence policy card using default SRC_DATA provenance. */                                 // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_resolve_cfg(                                // | || [B.3.2] FN_RS1  ||
    const omnicode_presence_cfg_t *raw_cfg, omnicode_presence_cfg_t *OMNI_RESTRICT out_cfg,                          // | || [B.3.2] FN_RS2  ||
    omnicode_presence_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                               // | || [B.3.2] FN_RS3  ||
  return omni_presence_resolve_cfg_from(raw_cfg, OMNI_PRESENCE_SRC_DATA, out_cfg, out_src);                        // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Projects live sensor packets into 3-layer Flip-the-Stone HUD lenses that never drift   : || [B.4] HUMAN     ||
// ||   :   apart, and triggers an immediate rollback if a presence heartbeat stops updating or reverses in time.       : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 1 presence engine over sense_bridge.h enforcing HUD5/PRS5: || [B.4] ENGINE    ||
// ||   :   CRC-32C seals, L0..L2 digest parity & 0x0497..0x049C error routing; yielding cleanly to Block 4.            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 1 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Presence 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]----------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static calipers (32B/32B/8B/20B PODs, Rev 5, 3 layers, HUD5, 0x03) + sec1. | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : HUD5 tamper HALT, parity divergence HALT, invalid layer, stale beat & cfg.    | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate enforcing HALT > ROLLBACK dominance.         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x03 baton & L0->L1->L2 flip parity for embodiment.h + DAR map.       | || [A.0] ITEM_4    ||
// || | - [A.5..A.6] [PROOF] O(1) Leaf 0 sealed joint, Proof Sheet (VALID+SOUND) & @audit_contract sanctuary.           | || [A.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & Live Gate) | Z=0 VERIFY ]--------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time POD/layer/magic calipers and runtime sec1_always_pass() across Leaf 1.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero HUD5/PRS5 ABI drift or broken Leaf 0 seal survives compilation on 32b or 64b hosts.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static asserts pin 32B/32B/8B/20B PODs & O.3 constants; sec1 checks Leaf 0 sealed joint in O(1).    | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 calipers & seals ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT upstream breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Section 1 Runtime Verification Gate ]---------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_hud_projection_t) == 32U, prs_hud_32b, "32B");                                    // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_presence_state_t) == 32U, prs_st_32b, "32B");                                     // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_presence_cfg_t) == 8U, prs_cfg_8b, "8B");                                         // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_presence_flight_card_t) == 20U, prs_fc_20b, "20B");                               // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_PRESENCE_INTERFACE_REV == 5U, prs_rev5, "rev5");                                             // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_PRESENCE_LAYER_COUNT == 3U, prs_lyr3, "lyr3");                                               // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_PRESENCE_HUD_MAGIC == 0x48554435U, prs_hud5, "HUD5");                                        // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_PRESENCE_UPSTREAM_MASK == 0x01U, prs_up01, "0x01");                                          // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_PRESENCE_CUMULATIVE_MASK == 0x03U, prs_b03, "0x03");                                         // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(OMNI_SENSE_BRIDGE_SEALED == 1U, prs_up_sbr, "sense_bridge_sealed");                                    // | || [A.1.1] SA_10   ||
/** @brief Section 1 always-pass verifier checking Leaf 1 ABI bounds & Leaf 0 seal. */                               // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_presence_status                                                           // | || [A.1.1] FN_S1   ||
omni_presence_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                                 // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_PRESENCE_INTERFACE_REV == OMNI_U_CONST(5))                                                   // | || [A.1.1] S1_OK1  ||
      && (OMNI_PRESENCE_LAYER_COUNT == OMNI_U_CONST(3))                                                              // | || [A.1.1] S1_OK2  ||
      && ((uint32_t)OMNI_SENSE_BRIDGE_SEALED != 0U);                                                                 // | || [A.1.1] S1_OK3  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_PRESENCE_HALT);                                                                        // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_PRESENCE_PROCEED : OMNI_PRESENCE_AWAIT;                                            // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (HUD5 Tamper, Layer, Stale Beat & Cfg) | Z=0 VALIDATE ]--------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies HUD5 magic/parity HALT (0x0498), layer>=3 (0x0499), stale beat (0x049A) & cfg traps.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves HUD5 lenses cannot diverge and stale heartbeats never slip past Track 0 presence guards.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises project, flip, verify_parity, heartbeat_seal/check & validate_cfg fault traps live.       | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED HUD5/flip/beat/cfg traps ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT breach.          | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Flip-the-Stone Parity, Heartbeat Staleness & Fault Inversion Bench ]-------------------------- | || [A.2.1] VALID   ||
/** @brief Section 2 never-fail bench verifying HUD5 tamper, layer, heartbeat & cfg traps. */                        // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_presence_status                                                           // | || [A.2.1] FN_S20  ||
omni_presence_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_S2   ||
  const omnicode_sense_bridge_cfg_t sbr_fb = omni_sense_bridge_fallback_cfg();                                       // | || [A.2.1] VAR_SB  ||
  const omnicode_presence_cfg_t fb = omni_presence_fallback_cfg();                                                   // | || [A.2.1] VAR_FB  ||
  omnicode_presence_cfg_t bad = omni_presence_fallback_cfg();                                                        // | || [A.2.1] VAR_BD  ||
  omnicode_sense_packet_t pkt;                                                                                       // | || [A.2.1] VAR_PK  ||
  omnicode_hud_projection_t h0;                                                                                      // | || [A.2.1] VAR_H0  ||
  omnicode_hud_projection_t h1;                                                                                      // | || [A.2.1] VAR_H1  ||
  omnicode_presence_state_t pst;                                                                                     // | || [A.2.1] VAR_PS  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  bool ok = true;                                                                                                    // | || [A.2.1] VAR_OK  ||
  omni_memzero_fixed(&pkt, sizeof(pkt));                                                                             // | || [A.2.1] Z_PK    ||
  omni_memzero_fixed(&h0, sizeof(h0));                                                                               // | || [A.2.1] Z_H0    ||
  omni_memzero_fixed(&h1, sizeof(h1));                                                                               // | || [A.2.1] Z_H1    ||
  omni_memzero_fixed(&pst, sizeof(pst));                                                                             // | || [A.2.1] Z_PS    ||
  pkt.hardware_ground_truth = OMNI_SENSE_BRIDGE_GOLDEN_GT;                                                           // | || [A.2.1] PK_GT   ||
  pkt.timestamp_us = OMNI_SENSE_BRIDGE_GOLDEN_TS;                                                                    // | || [A.2.1] PK_TS   ||
  pkt.payload_digest = 0x48554435UL;                                                                                 // | || [A.2.1] PK_DG   ||
  pkt.confidence_permille = 900U;                                                                                    // | || [A.2.1] PK_CN   ||
  pkt.channel_id = (uint8_t)OMNI_SENSE_SIGHT;                                                                        // | || [A.2.1] PK_CH   ||
  ok = ok && (omni_sense_bridge_packet_seal(&pkt, &sbr_fb, &err) == OMNI_SENSE_BRIDGE_PROCEED);                      // | || [A.2.1] T_SL    ||
  ok = ok && (omni_presence_hud_project(&pkt, OMNI_PRESENCE_GOLDEN_ROOM, 0U,                                         // | || [A.2.1] T_PJ1   ||
                                        (uint8_t)OMNI_PRESENCE_LAYER_MASK_ALL, &fb, &h0, &err)                       // | || [A.2.1] T_PJ2   ||
              == OMNI_PRESENCE_PROCEED)                                                                              // | || [A.2.1] T_PJ3   ||
      && (omni_presence_hud_flip_layer(&h0, 1U, &fb, &h1, &err) == OMNI_PRESENCE_PROCEED)                            // | || [A.2.1] T_FL1   ||
      && (omni_presence_hud_verify_parity(&h0, &h1, &fb, &err) == OMNI_PRESENCE_PROCEED);                            // | || [A.2.1] T_PR1   ||
  ok = ok && (omni_presence_hud_flip_layer(&h0, 3U, &fb, &h1, &err) == OMNI_PRESENCE_ROLLBACK)                       // | || [A.2.1] T_LR1   ||
      && (err == (uint16_t)OMNI_PRESENCE_ERR_INVALID_HUD_LAYER);                                                     // | || [A.2.1] T_LR2   ||
  h1.hud_magic = 0xDEADBEEFUL;                                                                                       // | || [A.2.1] T_TM1   ||
  ok = ok && (omni_presence_hud_validate(&h1, &fb, &err) == OMNI_PRESENCE_HALT)                                      // | || [A.2.1] T_TM2   ||
      && (err == (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK);                                                        // | || [A.2.1] T_TM3   ||
  pst.last_heartbeat_us = 1000000ULL;                                                                                // | || [A.2.1] PS_T0   ||
  pst.ground_truth_digest = OMNI_SENSE_BRIDGE_GOLDEN_GT;                                                             // | || [A.2.1] PS_GT   ||
  pst.heartbeat_seq = 1U;                                                                                            // | || [A.2.1] PS_SQ   ||
  pst.active_layer = 0U;                                                                                             // | || [A.2.1] PS_LR   ||
  pst.healthy_flag = 1U;                                                                                             // | || [A.2.1] PS_HL   ||
  ok = ok && (omni_presence_heartbeat_seal(&pst, &fb, &err) == OMNI_PRESENCE_PROCEED)                                // | || [A.2.1] T_HB1   ||
      && (omni_presence_heartbeat_check(&pst, 1100000ULL, &fb, &err) == OMNI_PRESENCE_PROCEED)                       // | || [A.2.1] T_HB2   ||
      && (omni_presence_heartbeat_check(&pst, 1300000ULL, &fb, &err) == OMNI_PRESENCE_ROLLBACK)                      // | || [A.2.1] T_HB3   ||
      && (err == (uint16_t)OMNI_PRESENCE_ERR_STALE_HEARTBEAT)                                                        // | || [A.2.1] T_HB4   ||
      && (omni_presence_heartbeat_check(&pst, 900000ULL, &fb, &err) == OMNI_PRESENCE_ROLLBACK)                       // | || [A.2.1] T_HB5   ||
      && (err == (uint16_t)OMNI_PRESENCE_ERR_STALE_HEARTBEAT);                                                       // | || [A.2.1] T_HB6   ||
  bad.interface_rev = OMNI_PRESENCE_VOID_REV0;                                                                       // | || [A.2.1] C_V0    ||
  ok = ok && (omni_presence_validate_cfg(&bad, &err) == OMNI_PRESENCE_HALT)                                          // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_PRESENCE_ERR_VOID_REV);                                                              // | || [A.2.1] C_V0B   ||
  bad = omni_presence_fallback_cfg();                                                                                // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_PRESENCE_POISON_NO_LOCK;                                                                      // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_presence_validate_cfg(&bad, &err) == OMNI_PRESENCE_HALT)                                          // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK);                                                        // | || [A.2.1] C_LK3   ||
  bad = omni_presence_fallback_cfg();                                                                                // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_PRESENCE_NARROWED_MODE;                                                                       // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_presence_validate_cfg(&bad, &err) == OMNI_PRESENCE_AWAIT)                                         // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_PRESENCE_ERR_AWAIT_HOLD);                                                            // | || [A.2.1] C_AW3   ||
  {                                                                                                                  // | || [A.2.1] IL_BLK  ||
    omnicode_regbank_t rb;                                                                                           // | || [A.2.1] IL_RB   ||
    const omnicode_reg_bank_cfg_t rcfg = omni_reg_bank_fallback_cfg();                                               // | || [A.2.1] IL_CF   ||
    uint8_t nid = 0U;                                                                                                // | || [A.2.1] IL_NID  ||
    uint8_t smt = 0U;                                                                                                // | || [A.2.1] IL_SMT  ||
    uint16_t apic = 0U;                                                                                              // | || [A.2.1] IL_APC  ||
    uint16_t cid = 0U;                                                                                               // | || [A.2.1] IL_CID  ||
    uint16_t flg = 0U;                                                                                               // | || [A.2.1] IL_FLG  ||
    omni_regbank_init(&rb);                                                                                          // | || [A.2.1] IL_ZR   ||
    ok = ok && (omni_regbank_write_its_local(                                                                        // | || [A.2.1] IL_W1   ||
        &rb, 1U, 2U, 4U, 7U, 0x05U, OMNI_REG_PRIV_SUPERVISOR, &rcfg) == OMNI_REG_BANK_PROCEED)                       // | || [A.2.1] IL_W2   ||
        && (omni_emb_presence_read_its_local(&rb, &nid, &smt, &apic, &cid, &flg, &err)                               // | || [A.2.1] IL_R1   ||
            == OMNI_PRESENCE_PROCEED)                                                                                // | || [A.2.1] IL_R2   ||
        && (nid == 1U) && (smt == 2U) && (apic == 4U)                                                                // | || [A.2.1] IL_R3A  ||
        && (cid == 7U) && (flg == 0x05U) && (err == 0U);                                                             // | || [A.2.1] IL_R3B  ||
  }                                                                                                                  // | || [A.2.1] IL_END  ||
  return ok ? OMNI_PRESENCE_PROCEED : OMNI_PRESENCE_HALT;                                                          // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Internal Section 3 triad gate core returning resolved cfg, provenance & exact error. */                   // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_triad_gate_core_(                           // | || [A.3.1] FN_TGC1 ||
    const omnicode_presence_cfg_t *cfg, omnicode_presence_source_t caller_src, bool sec2_ok,                         // | || [A.3.1] FN_TGC2 ||
    omnicode_presence_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [A.3.1] FN_TGC3 ||
    omnicode_presence_source_t *OMNI_RESTRICT out_src,                                                               // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_presence_cfg_t tmp_cfg = omni_presence_default_cfg();                                                     // | || [A.3.1] TG_CF   ||
  omnicode_presence_source_t tmp_src = OMNI_PRESENCE_SRC_FALLBACK;                                                   // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_presence_status rst;                                                                                 // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK; }                             // | || [A.3.1] TG_TRE  ||
    return OMNI_PRESENCE_HALT;                                                                                       // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_presence_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                  // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_PRESENCE_HALT, OMNI_PRESENCE_HALT);                                                 // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_PRESENCE_ROLLBACK, OMNI_PRESENCE_ROLLBACK);                                              // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_PRESENCE_PROCEED, OMNI_PRESENCE_PROCEED);                                                // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_PRESENCE_AWAIT, OMNI_PRESENCE_AWAIT, OMNI_PRESENCE_HALT);                       // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller presence policy card. */                               // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_triad_gate(                                 // | || [A.3.1] FN_TG   ||
    const omnicode_presence_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_TG  ||
  return omni_presence_triad_gate_core_(                                                                             // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_PRESENCE_SRC_DATA, omni_presence_sec2_never_fail() == OMNI_PRESENCE_PROCEED,                         // | || [A.3.1] TG_DL2  ||
      (omnicode_presence_cfg_t *)OMNI_NULL, (omnicode_presence_source_t *)OMNI_NULL,                                 // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_sec3_assertions(                            // | || [A.3.1] FN_S3A  ||
    const omnicode_presence_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_S3A ||
  return omni_presence_triad_gate(cfg);                                                                            // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x03 baton & full L0->L1->L2 Flip-the-Stone parity for embodiment.h + DAR_MAP.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every HUD lens holds 1:1 ground-truth parity before Floor 4D Hub latches SEALED=1.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 flips L0->L1->L2 & verifies parity; A.4.2 maps Signal Quad & DAR_MAP 0x0497..0x049C.          | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x03 & L0..L2 parity ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT breach.        | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & Full L0 -> L1 -> L2 Flip-the-Stone Parity Probe ]--------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x03 baton & full L0 -> L1 -> L2 HUD parity. */                        // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_presence_status                                                           // | || [A.4.1] FN_EDG0 ||
omni_presence_edge_probe(void) OMNI_NOEXCEPT {                                                                       // | || [A.4.1] FN_EDG  ||
  const omnicode_sense_bridge_cfg_t sbr_fb = omni_sense_bridge_fallback_cfg();                                       // | || [A.4.1] E_SB    ||
  const omnicode_presence_cfg_t fb = omni_presence_fallback_cfg();                                                   // | || [A.4.1] E_FB    ||
  omnicode_sense_packet_t pkt;                                                                                       // | || [A.4.1] E_PK    ||
  omnicode_hud_projection_t h0;                                                                                      // | || [A.4.1] E_H0    ||
  omnicode_hud_projection_t h1;                                                                                      // | || [A.4.1] E_H1    ||
  omnicode_hud_projection_t h2;                                                                                      // | || [A.4.1] E_H2    ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] E_ER    ||
  bool ok = ((uint32_t)OMNI_PRESENCE_BATON_BIT == 0x02U)                                                             // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_PRESENCE_CUMULATIVE_MASK == 0x03U);                                                         // | || [A.4.1] E_OK2   ||
  omni_memzero_fixed(&pkt, sizeof(pkt));                                                                             // | || [A.4.1] E_ZP    ||
  pkt.hardware_ground_truth = OMNI_SENSE_BRIDGE_GOLDEN_GT;                                                           // | || [A.4.1] E_GT    ||
  pkt.timestamp_us = OMNI_SENSE_BRIDGE_GOLDEN_TS;                                                                    // | || [A.4.1] E_TS    ||
  pkt.payload_digest = 0x004D0102UL;                                                                                 // | || [A.4.1] E_DG    ||
  pkt.confidence_permille = 950U;                                                                                    // | || [A.4.1] E_CN    ||
  pkt.channel_id = (uint8_t)OMNI_SENSE_PROPRIOCEPTION;                                                               // | || [A.4.1] E_CH    ||
  ok = ok && (omni_sense_bridge_packet_seal(&pkt, &sbr_fb, &err) == OMNI_SENSE_BRIDGE_PROCEED)                       // | || [A.4.1] E_SL    ||
      && (omni_presence_hud_project(&pkt, OMNI_PRESENCE_GOLDEN_ROOM, 0U,                                             // | || [A.4.1] E_P1    ||
                                    (uint8_t)OMNI_PRESENCE_LAYER_MASK_ALL, &fb, &h0, &err)                           // | || [A.4.1] E_P2    ||
          == OMNI_PRESENCE_PROCEED)                                                                                  // | || [A.4.1] E_P3    ||
      && (omni_presence_hud_flip_layer(&h0, 1U, &fb, &h1, &err) == OMNI_PRESENCE_PROCEED)                            // | || [A.4.1] E_F1    ||
      && (omni_presence_hud_flip_layer(&h1, 2U, &fb, &h2, &err) == OMNI_PRESENCE_PROCEED)                            // | || [A.4.1] E_F2    ||
      && (h0.active_layer == 0U) && (h1.active_layer == 1U) && (h2.active_layer == 2U)                               // | || [A.4.1] E_LA    ||
      && (h2.projection_seq == 3U)                                                                                   // | || [A.4.1] E_SQ    ||
      && (omni_presence_hud_verify_parity(&h0, &h2, &fb, &err) == OMNI_PRESENCE_PROCEED);                            // | || [A.4.1] E_PR    ||
  return ok ? OMNI_PRESENCE_PROCEED : OMNI_PRESENCE_HALT;                                                          // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 0x0497..0x049C) ]----------------------- | || [A.4.2] DAR_MAP ||
// || | SIGNAL_QUAD: +1:CLEAR -> 3-layer HUD5 & heartbeat live | 0:CATCH -> fallback/narrow mode (0x049C)               | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> invalid layer/stale beat/cfg (99..9B) | NULL:TRIP -> HUD5 tamper/parity/lock (97..98)  | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=presence.h:O.3..O.4  | res=R20 | code=T0.F4D.PRESENCE.PARITY_OR_LOCK_BREACH | 0xF3  | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=presence.h:B.1       | res=R10 | code=T0.F4D.PRESENCE.INVALID_HUD_LAYER | 0xF9      | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=presence.h:B.2       | res=R15 | code=T0.F4D.PRESENCE.STALE_HEARTBEAT | 0xF8        | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=embodiment.h+hud     | res=R5  | code=T0.F4D.PRESENCE.CFG_CORRIDOR | 0xF4           | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joint, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]-----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Leaf 0 readiness joint, Macro CPI- clarity & VALID+SOUND proof sheet summary.           | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Validates intra-floor sense_bridge_is_ready() before Floor 4D Hub latches capstone baton 0x03.      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Meets A.1..A.4 verdicts cleanly ahead of Block 5 Flight Card synthesis.                             | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Intra-Floor Upstream Joint Helper, Macro Clarity & Self-Audit ]------------------------------------ | || [A.5.1] PROOF   ||
/** @brief Internal intra-floor upstream probe verifying Leaf 0 sense_bridge.h readiness. */                         // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_presence_upstreams_ready_(void) OMNI_NOEXCEPT {                               // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_SENSE_BRIDGE_SEALED != 0U) && omni_sense_bridge_is_ready();                               // ==| || [A.5.1] UPR_1   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & Leaf 0 sense_bridge readiness. */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_presence_cpi_signal                                                       // | || [A.5.1] RET_MAC ||
omni_presence_macro_clarity(void) OMNI_NOEXCEPT {                                                                    // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_presence_upstreams_ready_();                                                               // | || [A.5.1] MAC_UP  ||
  enum omnicode_presence_status s24;                                                                                 // | || [A.5.1] MAC_24  ||
  enum omnicode_presence_status s_ground;                                                                            // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_PRESENCE_CPI_TRIP);                                                                 // | || [A.5.1] MAC_TRP ||
  s24 = omni_presence_t4_meet(omni_presence_sec2_never_fail(), omni_presence_edge_probe());                          // | || [A.5.1] MAC_C1  ||
  s_ground = omni_presence_t4_meet(omni_presence_sec1_always_pass(true), s24);                                       // | || [A.5.1] MAC_CGN ||
  return omni_presence_macro_from_ground(s_ground);                                                                // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 presence proof sections & Twin-Rail ground via T4 meet-lattice. */                          // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_audit_verdict(                              // | || [A.5.1] FN_VRD  ||
    const omnicode_presence_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_presence_upstreams_ready_();                                                               // | || [A.5.1] VRD_UP  ||
  const enum omnicode_presence_status s1 = OMNI_CATCH_OR(                                                            // | || [A.5.1] RUN_S1A ||
      up_ok, omni_presence_sec1_always_pass(true), OMNI_PRESENCE_HALT);                                              // | || [A.5.1] RUN_S1B ||
  const enum omnicode_presence_status s2 = omni_presence_sec2_never_fail();                                          // | || [A.5.1] RUN_S2  ||
  const enum omnicode_presence_status s3 = omni_presence_triad_gate_core_(                                           // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_PRESENCE_SRC_DATA, s2 == OMNI_PRESENCE_PROCEED,                                                      // | || [A.5.1] RUN_S3B ||
      (omnicode_presence_cfg_t *)OMNI_NULL, (omnicode_presence_source_t *)OMNI_NULL,                                 // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_presence_status s4 = omni_presence_edge_probe();                                               // | || [A.5.1] RUN_S4  ||
  const enum omnicode_presence_status gnd =                                                                          // | || [A.5.1] VRD_G1  ||
      omni_presence_t4_meet(s1, omni_presence_t4_meet(s2, s4));                                                      // | || [A.5.1] VRD_G2  ||
  const enum omnicode_presence_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                 // | || [A.5.1] VRD_M1  ||
      up_ok, omni_presence_macro_from_ground(gnd), OMNI_PRESENCE_CPI_TRIP);                                          // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_presence_t4_meet(omni_presence_cpi_to_si(macro_cpi), s3), OMNI_PRESENCE_HALT);                   // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
/** @brief Compat bool self-audit verifying Floor 4D Leaf 1 presence ground. */                                      // | || [A.5.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_presence_self_audit(void) OMNI_NOEXCEPT {                                     // | || [A.5.1] FN_SA   ||
  const omnicode_presence_cfg_t fb = omni_presence_fallback_cfg();                                                   // | || [A.5.1] SA_FB   ||
  return omni_presence_audit_verdict(&fb) >= OMNI_PRESENCE_AWAIT;                                                  // ==| || [A.5.1] SA_RET  ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves Human, System & Raw Bedrock HUD views stay locked 1:1 with live heartbeats.     : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: Freestanding c_header DAR cell locking 10 static pins, HUD5 tamper &    : || [A.6] ENGINE    ||
// ||   :   staleness traps, L0..L2 emergence, 4-Signal Quad & 0x0497..0x049C DAR_MAP ahead of Block 5 capstone commit. : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational | verify=static_asserts: || [A.6] CONTRACT  ||
// ||   : @audit_contract+ validate=self_audit | static_asserts=10 | self_audit=true | signal_triad=true                : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_quad=true | t4_tripwires=true | t4_conditions=true | four_sections=true               : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 closing port (0x03 baton -> embodiment.h). | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_presence_is_ready().           | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures capstone baton 0x03 passes to embodiment.h only after Leaf 0 & HUD5 parity clear.           | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 1 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_flight_card_resolved_(                      // | || [C.1.1] FN_FCR1 ||
    const omnicode_presence_cfg_t *cfg, omnicode_presence_source_t caller_src,                                       // | || [C.1.1] FN_FCR2 ||
    omnicode_presence_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [C.1.1] FN_FCR3 ||
    omnicode_presence_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_FCR4 ||
    omnicode_presence_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FCR5 ||
  omnicode_presence_cfg_t res_cfg = omni_presence_default_cfg();                                                     // | || [C.1.1] RES_CF  ||
  omnicode_presence_source_t res_src = OMNI_PRESENCE_SRC_FALLBACK;                                                   // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_presence_upstreams_ready_();                                                               // | || [C.1.1] UP_OK   ||
  const enum omnicode_presence_status s1 = OMNI_CATCH_OR(                                                            // | || [C.1.1] RUN_S1A ||
      up_ok, omni_presence_sec1_always_pass(true), OMNI_PRESENCE_HALT);                                              // | || [C.1.1] RUN_S1B ||
  const enum omnicode_presence_status s2 = omni_presence_sec2_never_fail();                                          // | || [C.1.1] RUN_S2  ||
  const enum omnicode_presence_status s3 = omni_presence_triad_gate_core_(                                           // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_PRESENCE_PROCEED, &res_cfg, &res_src, &triad_err);                                 // | || [C.1.1] RUN_S3B ||
  const enum omnicode_presence_status s4 = omni_presence_edge_probe();                                               // | || [C.1.1] RUN_S4  ||
  const enum omnicode_presence_status s_g =                                                                          // | || [C.1.1] RUN_MG1 ||
      omni_presence_t4_meet(s1, omni_presence_t4_meet(s2, s4));                                                      // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_presence_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                 // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_presence_macro_from_ground(s_g), OMNI_PRESENCE_CPI_TRIP);                                          // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_presence_status final_st = OMNI_CATCH_OR(                                                      // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_presence_t4_meet(omni_presence_cpi_to_si(macro_cpi), s3), OMNI_PRESENCE_HALT);                     // | || [C.1.1] TWIN_M2 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) { return omni_presence_t4_meet(final_st, OMNI_PRESENCE_ROLLBACK); }                     // | || [C.1.1] NUL_IF  ||
  if (up_ok && (final_st >= OMNI_PRESENCE_AWAIT)) {                                                                  // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_PRESENCE_CUMULATIVE_MASK;                                                             // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK; }                                             // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_PRESENCE_PROCEED) { card_err = 0U; }                                                     // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_PRESENCE_AWAIT) { card_err = (uint16_t)OMNI_PRESENCE_ERR_AWAIT_HOLD; }                   // | || [C.1.1] ER_AW   ||
  else { card_err = (uint16_t)OMNI_PRESENCE_ERR_PARITY_OR_LOCK; }                                                    // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_PRESENCE_INTERFACE_REV;                                                   // | || [C.1.1] ST_REV  ||
  out_card->max_stale_ms = res_cfg.max_stale_ms;                                                                     // | || [C.1.1] ST_STL  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->default_layer = res_cfg.default_layer;                                                                   // | || [C.1.1] ST_LYR  ||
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
/** @brief Populate Leaf 1 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x03 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_flight_card_from(                           // | || [C.1.1] FN_FC1  ||
    const omnicode_presence_cfg_t *cfg, omnicode_presence_source_t caller_src,                                       // | || [C.1.1] FN_FC2  ||
    omnicode_presence_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FC3  ||
  return omni_presence_flight_card_resolved_(                                                                        // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_presence_cfg_t *)OMNI_NULL,                                                         // | || [C.1.1] FCF_D1  ||
      (omnicode_presence_source_t *)OMNI_NULL, out_card);                                                          // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 1 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_flight_card(                                // | || [C.1.1] FN_FCW1 ||
    const omnicode_presence_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FCW2 ||
    omnicode_presence_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_FCW3 ||
  return omni_presence_flight_card_from(cfg, OMNI_PRESENCE_SRC_DATA, out_card);                                    // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_execute_from(                               // | || [C.1.1] FN_EXF1 ||
    const omnicode_presence_cfg_t *cfg, omnicode_presence_source_t caller_src,                                       // | || [C.1.1] FN_EXF2 ||
    omnicode_presence_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] FN_EXF3 ||
    omnicode_presence_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EXF4 ||
    omnicode_presence_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_EXF5 ||
  omnicode_presence_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                      // | || [C.1.1] EX_CRD  ||
  omnicode_presence_cfg_t res_cfg = omni_presence_default_cfg();                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_presence_source_t res_src = OMNI_PRESENCE_SRC_FALLBACK;                                                   // | || [C.1.1] EX_RSR  ||
  const enum omnicode_presence_status card_st =                                                                      // | || [C.1.1] EX_BL1  ||
      omni_presence_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                               // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_PRESENCE_HALT);                                             // | || [C.1.1] EX_WHL  ||
    const enum omnicode_presence_status final_st =                                                                   // | || [C.1.1] EX_NR1  ||
        omni_presence_t4_meet(card_st, OMNI_PRESENCE_ROLLBACK);                                                      // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_PRESENCE_HALT, OMNI_PRESENCE_ROLLBACK);                     // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_PRESENCE_ERR_CFG_CORRIDOR; }                                     // | || [C.1.1] EX_NER  ||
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
/** @brief Sandwich-Effect closing gate routing through Block 4 Flight Card before commit. */                        // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_presence_status omni_presence_execute(                                    // | || [C.1.1] FN_EX1  ||
    const omnicode_presence_cfg_t *cfg, omnicode_presence_cfg_t *OMNI_RESTRICT out_cfg,                              // | || [C.1.1] FN_EX2  ||
    omnicode_presence_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EX3  ||
    omnicode_presence_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                         // | || [C.1.1] FN_EX4  ||
  return omni_presence_execute_from(cfg, OMNI_PRESENCE_SRC_DATA, out_cfg, out_src, out_card);                      // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 1 Flight Card commits capstone baton 0x03. */                   // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_presence_is_ready(void) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_RDY  ||
  const omnicode_presence_cfg_t act_cfg = omni_presence_default_cfg();                                               // | || [C.1.1] RDY_CF  ||
  omnicode_presence_flight_card_t card = {0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                      // | || [C.1.1] RDY_CD  ||
  const enum omnicode_presence_status st = omni_presence_flight_card(&act_cfg, &card);                               // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_PRESENCE_AWAIT) && (card.commit_ok != 0U)                                                       // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_PRESENCE_CUMULATIVE_MASK);                                              // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> HUD5 L0..L2 parity & heartbeat live; baton 0x03 )      | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/injected config or narrow mode 049C )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad layer, stale beat or cfg 0499..9B )    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> HUD5 tamper, parity drift, void rev or lock 0497..98 )     | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives embodiment.h & ASM TUs verifiable Floor 4D Leaf 1 capstone identity & clean C++ closure.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[embodiment.h, track_1..6 HUD]                       | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 4D Leaf 1 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_PRESENCE_HEADER_ID "omnicode.track0.bedrock.embodiment.presence.h"                                      // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 4D Leaf 1 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_PRESENCE_SEALED OMNI_U_CONST(1)                                                                       // ==| || [C.3.1] SEALED  ||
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
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all three Flip-the-Stone HUD lenses agree 1:1      : || [C.5] HUMAN     ||
// ||   :   with live monotonic heartbeats before handing capstone baton 0x03 to embodiment.h.                          : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over Leaf 0 sense_bridge.h,         : || [C.5] ENGINE    ||
// ||   :   exporting OMNI_PRESENCE_HEADER_ID/SEALED and closing extern "C" cleanly ahead of embodiment.h.              : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; HUD5 L0..L2 parity & heartbeat ok, baton 0x03 out.           : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback/injected config rests cleanly (049C).  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad layer, stale beat or cfg fault (0499..9B).        : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; HUD5 tamper, parity drift, void rev or lock disarm (0497..98).   : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 1 Chronicles 15:25 (open:WEB) [C44.126[00+--]]                                           : || [C.5] 3RD_KEY   ||
// ||   :   "So David, and the elders of Israel, and the captains over thousands, went to bring up the ark of the       : || [C.5] THIRD_TXT ||
// ||   :    covenant of Yahweh out of the house of Obed-Edom with joy."                                                : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_EMBODIMENT_PRESENCE_H */
