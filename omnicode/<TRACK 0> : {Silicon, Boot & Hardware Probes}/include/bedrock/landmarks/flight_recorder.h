// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4C Leaf 5 Flight Recorder | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 32B slot, 64B OMFR ctrl & warm DRAM scan.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 5 recorder brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/landmarks/flight_recorder.h        | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.landmarks.flight_recorder.h                                              | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4C Leaf 5 (32B Flight Ring Slot, 64B OMFR Ctrl, Freeze & Warm Recovery)  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_landmarks_leaf_5                                                         | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Floor 4C Landmarks, Firmware, Topology, Modules, Flight Ring & Boot Handoff     | || [M.4] SYSTEM    ||
// || | @role          Append 32B FNV-Sealed Flight Cards, Freeze on Fatal Traps, Recover Warm DRAM Rings & Drain FIFO  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4C Leaf 5, Baton 0x20 -> 0x3F, Limb 0x0800)             | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) append, O(N) bounded warm recovery & FIFO drain (8..256 slots, 16 slots / 512B sector)      | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_landmarks_flight_recorder | asm_safe                                | || [EXT] FORMAT    ||
// || | @width_ladder  32B Slot (16/sector) | 64B OMFR Ctrl | [8..256] Slots | Freeze 0xF3/FC/FF | Warm DRAM Recovery   | || [EXT] LADDER    ||
// || | @envelope      RING_LOCK | Limb 0x0800 | BATON=0x20->0x3F | Black-Box Crash Ring | 0x045F..0x0464               | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:landmarks_flight_recorder subsystems:3 class:c_header floor:4 leaf:5    | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: landmarks/modules.h, integrity/fnv.h | out: landmarks/{handoff,landmarks}.h, Track 2 boot    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Fatal 0xF3/0xFC/0xFF traps freeze ring; subsequent append trips NULL:HALT (0x0460) 0-mut.     | || [M.6] INVAR 2   ||
// || |                3. Warm recovery scans raw 32B FNV-1a32 slots headerlessly without heap & drains oldest->newest. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 31:28                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "Gather unto me all the elders of your tribes, and your officers, that I may speak these words in their"    : || [Z:-1] ANCHOR   ||
// ||   :   "ears, and call heaven and earth to record against them."                                                   : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web 1 Chronicles 16:4                                                                              : || [Z:-1] WEB (+1) ||
// ||   :   "He appointed certain of the Levites to minister before the ark of Yahweh, and to celebrate and to thank"   : || [Z:-1] LIGHT    ||
// ||   :   "and praise Yahweh, the God of Israel:"                                                                     : || [Z:-1] LIGHT+   ||
// ||   : @principle     Seal 32B Flight Ring slots, freeze on fatal traps, and recover warm DRAM rings without heap    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:0a22fe987f536ef8aa9233b7:febaef6d42e08684bff2eae5bba32fc304607c0fae9adee9      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Acts as MillenniumOS's airplane black-box: records each boot card into a fixed ring, : || [M.8] HUMAN     ||
// ||   :     locks the tape on fatal crashes so evidence cannot be overwritten, and recovers it after a warm reboot.   : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4C Leaf 5 (0x20->0x3F) defining 32B FNV-1a32 slots       : || [M.8] ENGINE    ||
// ||   :     (16/512B sector), 64B OMFR FNV-1a64 ctrl, freeze-on-halt latch (0x0460), headerless warm scan & FIFO.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 32B slot, 64B OMFR ctrl, freeze-on-halt & warm DRAM FIFO recovery locked; yielding -> Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Flight Ring Intake & 32B/64B PODs | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4C Leaf 5 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4C Leaf 5 recorder ABI. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 4 & FNV Firewall        : Includes landmarks/modules.h (0x1F), integrity/fnv.h & extern "C".    | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 32B slot, 64B OMFR ctrl, [8..256] slots & 0x045F..0x0464.      | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 32B/64B/8B/20B zero-pad ABI PODs.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience Flight Ring model + verified c_header intake seal.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4C Leaf 5 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across handoff.h & landmarks.h while anchoring clangd to flight_recorder.h.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_LANDMARKS_FLIGHT_RECORDER_H outside !__ASSEMBLER__ for GAS parity.    | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4C Leaf 5 Black-Box 32B Flight Ring, Freeze & Warm Recovery ABI. */                   // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_LANDMARKS_FLIGHT_RECORDER_H                                                          // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_LANDMARKS_FLIGHT_RECORDER_H                                                        // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf 4 Modules & Floor 2D FNV Intake Firewall | Z=0 FIREWALL ]-----------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls landmarks/modules.h (0x1F) & integrity/fnv.h before !__ASSEMBLER__ & opens extern "C".        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Reuses topology warm-DRAM gate and Floor 2D FNV-1a32/FNV-1a64 sealing with zero duplicate crypto.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe upstream headers outside !__ASSEMBLER__; checks O(1) sealed joints in Block 4.    | || [O.2] DOC_HOW   ||
#include "bedrock/landmarks/modules.h"                                                                               // | || [O.2] LMK_MOD   ||
#include "bedrock/integrity/fnv.h"                                                                                   // | || [O.2] INT_FNV   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 32B Slot, 64B OMFR Ctrl, [8..256] Slots & 0x045F..0x0464 | Z=0 AXIOMS ]----------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 32B slot (16/sector), 64B OMFR ctrl, [8..256] slot corridor & 0x045F..0x0464.          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 512B floppy sector alignment & endian-neutral FNV digests across warm reboots.            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 5 constants; O.3.2 mirrors enums & fault-probe tokens under !__ASSEMBLER__.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Ring Geometry, Mode, Baton & Error Pins ]----------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4C Leaf 5 flight_recorder ABI interface revision pin (Rev 5). */                          // | || [O.3.1] DOC_LRV ||
#define OMNI_LMK_RECORDER_INTERFACE_REV OMNI_U_CONST(5)                                                            // ==| || [PIN] LREV=5    ||
#if (OMNI_LANDMARKS_INTERFACE_REV != OMNI_LMK_RECORDER_INTERFACE_REV)                                                // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_LMK_RECORDER_INTERFACE_REV diverged from Rev 5"                                                     // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Immutable 32B slot, 64B OMFR ctrl, 16 slots/sector & [8..256] ring slot corridor. */                      // | || [O.3.1] DOC_GEO ||
#define OMNI_LMK_FLIGHT_SLOT_BYTES OMNI_U_CONST(32)                                                                // ==| || [PIN] SLT_32B   ||
#define OMNI_LMK_FLIGHT_CARD_PAYLOAD_BYTES OMNI_U_CONST(20)                                                          // | || [PIN] CRD_20B   ||
#define OMNI_LMK_FLIGHT_SLOT_HASH_PREFIX_BYTES OMNI_U_CONST(28)                                                      // | || [PIN] PRX_28B   ||
#define OMNI_LMK_FLIGHT_CTRL_BYTES OMNI_U_CONST(64)                                                                // ==| || [PIN] CTL_64B   ||
#define OMNI_LMK_FLIGHT_SLOTS_PER_SECTOR OMNI_U_CONST(16)                                                            // | || [PIN] SPS_16    ||
#define OMNI_LMK_FLIGHT_SLOTS_MIN OMNI_U_CONST(8)                                                                    // | || [PIN] MIN_8     ||
#define OMNI_LMK_FLIGHT_SLOTS_DEF OMNI_U_CONST(32)                                                                   // | || [PIN] DEF_32    ||
#define OMNI_LMK_FLIGHT_SLOTS_MAX OMNI_U_CONST(256)                                                                // ==| || [PIN] MAX_256   ||
#define OMNI_LMK_FLIGHT_MAGIC_BYTES OMNI_U_CONST(4)                                                                  // | || [PIN] MAG_4B    ||
#define OMNI_LMK_FLIGHT_PAD_BYTES OMNI_U_CONST(3)                                                                    // | || [PIN] PAD_3B    ||
#define OMNI_LMK_FLIGHT_RSV_BYTES OMNI_U_CONST(8)                                                                    // | || [PIN] RSV_8B    ||
#define OMNI_LMK_FLIGHT_OFF_SEQ OMNI_U_CONST(20)                                                                     // | || [PIN] OFF_20    ||
#define OMNI_LMK_FLIGHT_OFF_SNT OMNI_U_CONST(24)                                                                     // | || [PIN] OFF_24    ||
#define OMNI_LMK_FLIGHT_OFF_MOD OMNI_U_CONST(25)                                                                     // | || [PIN] OFF_25    ||
#define OMNI_LMK_FLIGHT_OFF_SUB OMNI_U_CONST(26)                                                                     // | || [PIN] OFF_26    ||
#define OMNI_LMK_FLIGHT_IDX2 OMNI_U_CONST(2)                                                                         // | || [PIN] IDX_2     ||
#define OMNI_LMK_FLIGHT_IDX3 OMNI_U_CONST(3)                                                                         // | || [PIN] IDX_3     ||
/** @brief Leaf 5 mode lane bits (0x01 APPEND | 0x02 FREEZE | 0x04 WARM_SCAN | 0x08 RING_LOCK). */                   // | || [O.3.1] DOC_MOD ||
#define OMNI_LMK_REC_MODE_APPEND OMNI_U_CONST(0x01)                                                                  // | || [PIN] M_APP     ||
#define OMNI_LMK_REC_MODE_FREEZE OMNI_U_CONST(0x02)                                                                  // | || [PIN] M_FRZ     ||
#define OMNI_LMK_REC_MODE_WARM_SCAN OMNI_U_CONST(0x04)                                                               // | || [PIN] M_WRM     ||
#define OMNI_LMK_REC_MODE_RING_LOCK OMNI_U_CONST(0x08)                                                             // ==| || [PIN] RNG_LOCK  ||
#define OMNI_LMK_REC_MODE_ALL OMNI_U_CONST(0x0F)                                                                   // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4C Leaf 5 DAG bit & cumulative baton mask (0x20 -> 0x3F). */                                        // | || [O.3.1] DOC_BT  ||
#define OMNI_LMK_REC_LEAF_BIT OMNI_U_CONST(0x20)                                                                     // | || [PIN] LEAF_20   ||
#define OMNI_LMK_REC_BATON_BIT OMNI_LMK_REC_LEAF_BIT                                                               // ==| || [PIN] BATON_20  ||
#define OMNI_LMK_REC_UPSTREAM_MASK OMNI_U_CONST(0x1F)                                                                // | || [PIN] UP_1F     ||
#define OMNI_LMK_REC_CUMULATIVE_MASK OMNI_U_CONST(0x3F)                                                            // ==| || [PIN] CUMUL_3F  ||
#define OMNI_LMK_REC_BATON_MASK OMNI_LMK_REC_CUMULATIVE_MASK                                                         // | || [PIN] BMASK_3F  ||
/** @brief Exact ABI POD sizes for Leaf 5 policy & card (8B cfg, 20B card). */                                       // | || [O.3.1] DOC_SZ  ||
#define OMNI_LMK_REC_CFG_BYTES OMNI_U_CONST(8)                                                                       // | || [PIN] CFG_8B    ||
#define OMNI_LMK_REC_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                              // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/landmarks/flight_recorder.h (0x045F..0x0464). */                     // | || [O.3.1] DOC_EC  ||
#define OMNI_LMK_REC_ERR_VOID_REV OMNI_U_CONST(0x045F)                                                               // | || [ERR] 0x045F    ||
#define OMNI_LMK_REC_ERR_LOCK_OR_FROZEN OMNI_U_CONST(0x0460)                                                         // | || [ERR] 0x0460    ||
#define OMNI_LMK_REC_ERR_CTRL_OR_RING OMNI_U_CONST(0x0461)                                                           // | || [ERR] 0x0461    ||
#define OMNI_LMK_REC_ERR_CORRUPT_SLOT OMNI_U_CONST(0x0462)                                                           // | || [ERR] 0x0462    ||
#define OMNI_LMK_REC_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0463)                                                           // | || [ERR] 0x0463    ||
#define OMNI_LMK_REC_ERR_WARM_EMPTY_AWAIT OMNI_U_CONST(0x0464)                                                       // | || [ERR] 0x0464    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors & Fault-Probe Tokens (!__ASSEMBLER__) ]----------------------------------   | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
enum omnicode_lmk_rec_axioms {                                                                                       // | || [O.3.2] EN_AX   ||
  OMNI_LMK_REC_AXIOM_REV = 5,      /**< Immutable Rev 5 Leaf 5 ABI pin. */                                           // | || [AX] REV=5      ||
  OMNI_LMK_REC_AXIOM_SLOT_B = 32,  /**< Fixed 32B omnicode_flight_slot_t size. */                                    // | || [AX] SLT=32     ||
  OMNI_LMK_REC_AXIOM_CTRL_B = 64,  /**< Fixed 64B omnicode_flight_ring_ctrl_t size. */                               // | || [AX] CTL=64     ||
  OMNI_LMK_REC_AXIOM_MIN = 8,      /**< Minimum ring capacity (8 slots). */                                          // | || [AX] MIN=8      ||
  OMNI_LMK_REC_AXIOM_MAX = 256,    /**< Maximum ring capacity (256 slots = 8 KiB). */                                // | || [AX] MAX=256    ||
  OMNI_LMK_REC_AXIOM_BATON = 0x3F  /**< Cumulative Floor 4C Leaf 5 baton (0x3F). */                                  // | || [AX] BATON=0X3F ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
#define OMNI_LMK_REC_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                     // | || [PIN] VOID_16   ||
#define OMNI_LMK_REC_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                           // | || [PIN] VOID_0    ||
#define OMNI_LMK_REC_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                    // | || [PIN] NO_LK     ||
#define OMNI_LMK_REC_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                     // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 32B/64B/8B/20B Recorder PODs | Z=0 FALLBACK ]------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 5 valves & defines 32B/64B/8B/20B zero-pad PODs.         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps slot_count [8..256] & freeze_on_halt [0..1] bound cleanly to bedrock_config.toml.             | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 3 valves; O.4.3 defines provenance, status & fixed-width PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 5 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_LMK_RECORDER_HAS_GEN_CONFIG 1                                                                           // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_LMK_RECORDER_HAS_GEN_CONFIG                                                                             // | || [O.4.1] CHK_GEN ||
#define OMNI_LMK_RECORDER_HAS_GEN_CONFIG 0                                                                           // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_LMK_RECORDER_DEF_MODE_MASK) && defined(OMNI_LMK_RECORDER_DEF_MODE_HEX)                             // | || [O.4.1] BR_HEX  ||
#define OMNI_LMK_RECORDER_DEF_MODE_MASK OMNI_LMK_RECORDER_DEF_MODE_HEX                                               // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_LMK_RECORDER_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                      // | || [O.4.1] CHK_IN1 ||
#define OMNI_LMK_RECORDER_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_LMK_RECORDER_DEF_MODE_MASK) || defined(OMNI_LMK_RECORDER_SLOT_COUNT)                              // | || [O.4.1] CHK_IN2 ||
#define OMNI_LMK_RECORDER_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_LMK_RECORDER_FREEZE_ON_HALT)                                                                      // | || [O.4.1] CHK_IN3 ||
#define OMNI_LMK_RECORDER_CFG_INJECTED 1                                                                             // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_LMK_RECORDER_CFG_INJECTED 0                                                                             // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Landmarks Flight Recorder Policy Valves & Immutable O.3 Axiom Clamps ]----------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_LMK_RECORDER_DEF_MODE_MASK                                                                              // | || [O.4.2] IF_MOD  ||
#define OMNI_LMK_RECORDER_DEF_MODE_MASK OMNI_LMK_REC_MODE_ALL                                                        // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_LMK_RECORDER_SLOT_COUNT                                                                                 // | || [O.4.2] IF_SLT  ||
#define OMNI_LMK_RECORDER_SLOT_COUNT OMNI_LMK_FLIGHT_SLOTS_DEF                                                       // | || [DFLT] SLT=32   ||
#endif                                                                                                               // | || [O.4.2] END_SLT ||
#ifndef OMNI_LMK_RECORDER_FREEZE_ON_HALT                                                                             // | || [O.4.2] IF_FRZ  ||
#define OMNI_LMK_RECORDER_FREEZE_ON_HALT OMNI_U_CONST(1)                                                             // | || [DFLT] FRZ=1    ||
#endif                                                                                                               // | || [O.4.2] END_FRZ ||
#if (OMNI_LMK_RECORDER_DEF_MODE_MASK > OMNI_LMK_REC_MODE_ALL)                                                        // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_LMK_RECORDER_DEF_MODE_MASK breached O.3 ceiling (0x0F)"                                             // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_LMK_RECORDER_DEF_MODE_MASK & OMNI_LMK_REC_MODE_RING_LOCK) == 0U)                                          // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_LMK_RECORDER_DEF_MODE_MASK disarmed mandatory bit 3 RING_LOCK (0x08)"                               // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_LMK_RECORDER_SLOT_COUNT < OMNI_LMK_FLIGHT_SLOTS_MIN)                                                       // | || [O.4.2] CLM_SLL ||
#error "O.4 OMNI_LMK_RECORDER_SLOT_COUNT fell below O.3 floor (8)"                                                   // | || [O.4.2] ERR_SLL ||
#endif                                                                                                               // | || [O.4.2] END_SLL ||
#if (OMNI_LMK_RECORDER_SLOT_COUNT > OMNI_LMK_FLIGHT_SLOTS_MAX)                                                       // | || [O.4.2] CLM_SLH ||
#error "O.4 OMNI_LMK_RECORDER_SLOT_COUNT exceeded O.3 ceiling (256)"                                                 // | || [O.4.2] ERR_SLH ||
#endif                                                                                                               // | || [O.4.2] END_SLH ||
#if (OMNI_LMK_RECORDER_FREEZE_ON_HALT > OMNI_U_CONST(1))                                                             // | || [O.4.2] CLM_FRZ ||
#error "O.4 OMNI_LMK_RECORDER_FREEZE_ON_HALT must be 0 or 1"                                                         // | || [O.4.2] ERR_FRZ ||
#endif                                                                                                               // | || [O.4.2] END_CFZ ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 32B/64B/8B/20B Flight Recorder PODs ]-------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
typedef enum omnicode_lmk_rec_source OMNI_ENUM_U32 {                                                                 // | || [O.4.3] EN_SRC  ||
  OMNI_LMK_REC_SRC_FALLBACK = 0,   /**< Pure O.4.2 survival fallback (0:AWAIT). */                                   // | || [O.4.3] SRC_FLB ||
  OMNI_LMK_REC_SRC_CONFIG = 1,     /**< Config bit: header/-D or config/ (0:AWAIT). */                               // | || [O.4.3] SRC_CFG ||
  OMNI_LMK_REC_SRC_DATA = 2,       /**< Data bit: caller or data/abi/ payload. */                                    // | || [O.4.3] SRC_DAT ||
  OMNI_LMK_REC_SRC_CONFIG_DATA = 3 /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                   // | || [O.4.3] SRC_CFD ||
} omnicode_lmk_rec_source_t;                                                                                         // | || [O.4.3] END_SRC ||
#define OMNI_LMK_RECORDER_SRC_CONFIG_DATA OMNI_LMK_REC_SRC_CONFIG_DATA                                               // | || [O.4.3] ALS_CFD ||
typedef enum omnicode_lmk_rec_status {                                                                               // | || [O.4.3] EN_ST   ||
  OMNI_LMK_REC_PROCEED = 1,   /**< +1:PROCEED: 32B slot appended, recovered or FIFO drained. */                      // | || [+1] PROCEED    ||
  OMNI_LMK_REC_AWAIT = 0,     /**< 0:AWAIT: Cold boot, empty warm DRAM or fallback (0x0464). */                      // | || [0] AWAIT       ||
  OMNI_LMK_REC_ROLLBACK = -1, /**< -1:ROLLBACK: Bad OMFR ctrl, corrupt slot or cfg (61..63). */                      // | || [-1] ROLLBACK   ||
  OMNI_LMK_REC_HALT = -2      /**< NULL:HALT (-2): Append on frozen ring, void or lock. */                           // | || [NULL] HALT     ||
} omnicode_lmk_rec_status_t;                                                                                         // | || [O.4.3] END_ST  ||
typedef enum omnicode_lmk_rec_cpi_signal {                                                                           // | || [O.4.3] EN_CPI  ||
  OMNI_LMK_REC_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Flight Ring & OMFR control. */                            // | || [+1] CPI_CLEAR  ||
  OMNI_LMK_REC_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on cold/empty warm DRAM ring. */                         // | || [0] CPI_CATCH   ||
  OMNI_LMK_REC_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on corrupt ctrl/slot or cfg. */                          // | || [-1] CPI_THROW  ||
  OMNI_LMK_REC_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on frozen ring/void. */                      // | || [NULL] CPI_TRIP ||
} omnicode_lmk_rec_cpi_signal_t;                                                                                     // | || [O.4.3] END_CPI ||
/** @brief Portable 32B Flight Ring slot POD (16 slots/512B sector: 20+4+1+1+2+4 == 32B). */                         // | || [O.4.3] DOC_SLT ||
typedef struct omnicode_flight_slot {                                                                                // | || [O.4.3] STR_SLT ||
  uint8_t card_bytes[OMNI_LMK_FLIGHT_CARD_PAYLOAD_BYTES]; /**< 20B embedded card (bytes 0..19). */                   // | || [POD] SL_CRD    ||
  uint32_t seq_no;        /**< Monotonic 1-based ring sequence number (bytes 20..23). */                             // | || [POD] SL_SEQ    ||
  uint8_t sentinel_byte;  /**< Out-of-band Tryte5 sentinel 0xF3..0xFF (byte 24). */                                  // | || [POD] SL_SNT    ||
  uint8_t module_id;      /**< Originating Track 0 module ID (byte 25). */                                           // | || [POD] SL_MOD    ||
  uint16_t subcode_hex;   /**< 16-bit Rank-0 error subcode (bytes 26..27). */                                        // | || [POD] SL_SUB    ||
  uint32_t fnv1a32;       /**< Sealed FNV-1a32 over canonical 28B prefix (bytes 28..31). */                          // | || [POD] SL_FNV    ||
} omnicode_flight_slot_t;                                                                                          // ==| || [POD] END_SLT   ||
/** @brief Portable 64B "OMFR" Flight Ring control header (1 cacheline, 0 pad == 64B). */                            // | || [O.4.3] DOC_CTL ||
typedef struct omnicode_flight_ring_ctrl {                                                                           // | || [O.4.3] STR_CTL ||
  uint8_t magic[4];           /**< ASCII magic "OMFR" (bytes 0..3). */                                               // | || [POD] CT_MAG    ||
  uint16_t interface_rev;     /**< ABI revision pinned to 5 (bytes 4..5). */                                         // | || [POD] CT_REV    ||
  uint16_t slot_cap;          /**< Ring capacity in [8..256] slots (bytes 6..7). */                                  // | || [POD] CT_CAP    ||
  uint32_t head_seq;          /**< Highest appended sequence number (0=empty, bytes 8..11). */                       // | || [POD] CT_HD     ||
  uint32_t tail_seq;          /**< Oldest retained sequence number (0=empty, bytes 12..15). */                       // | || [POD] CT_TL     ||
  uint32_t write_idx;         /**< Next slot index in [0..slot_cap-1] (bytes 16..19). */                             // | || [POD] CT_WI     ||
  uint32_t valid_count;       /**< Active valid slots in [0..slot_cap] (bytes 20..23). */                            // | || [POD] CT_VC     ||
  uint8_t frozen_on_halt;     /**< 1 iff ring froze on fatal 0xF3/FC/FF trap (byte 24). */                           // | || [POD] CT_FRZ    ||
  uint8_t freeze_policy;      /**< 1 iff fatal traps freeze ring (0/1, byte 25). */                                  // | || [POD] CT_FP     ||
  uint16_t last_halt_subcode; /**< Rank-0 subcode of triggering fatal trap (bytes 26..27). */                        // | || [POD] CT_HSB    ||
  uint8_t last_halt_sentinel; /**< Triggering Tryte5 sentinel (0=none, byte 28). */                                  // | || [POD] CT_HSN    ||
  uint8_t pad[3];             /**< Explicit zero pad bytes (bytes 29..31). */                                        // | || [POD] CT_PAD    ||
  uint64_t ring_base_phys;    /**< Physical 512B-aligned ring base (>=0x1000, bytes 32..39). */                      // | || [POD] CT_BAS    ||
  uint64_t boot_epoch_seq;    /**< Boot epoch counter across warm resets (bytes 40..47). */                          // | || [POD] CT_EPC    ||
  uint8_t reserved[8];        /**< Explicit zero reserved tail (bytes 48..55). */                                    // | || [POD] CT_RSV    ||
  uint64_t ctrl_fnv1a64;      /**< Sealed FNV-1a64 over canonical bytes 0..55 (bytes 56..63). */                     // | || [POD] CT_FNV    ||
} omnicode_flight_ring_ctrl_t;                                                                                     // ==| || [POD] END_CTL   ||
/** @brief Stack-only 8B POD Leaf 5 Flight Recorder policy card (2B align, 0 pad). */                                // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_lmk_recorder_cfg {                                                                           // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;  /**< Expected ABI revision pinned to 5 (bytes 0..1). */                                   // | || [POD] CF_REV    ||
  uint16_t slot_count;     /**< Active ring slot capacity [8..256] (bytes 2..3). */                                  // | || [POD] CF_SLT    ||
  uint8_t mode_mask;       /**< Active Leaf 5 mode bits (0x08..0x0F, byte 4). */                                     // | || [POD] CF_MOD    ||
  uint8_t freeze_on_halt;  /**< Freeze ring on fatal 0xF3/FC/FF (0/1, byte 5). */                                    // | || [POD] CF_FRZ    ||
  uint16_t pad16;          /**< Explicit zero pad bytes (bytes 6..7). */                                             // | || [POD] CF_PAD    ||
} omnicode_lmk_recorder_cfg_t;                                                                                     // ==| || [POD] END_CFG   ||
/** @brief Fixed 20B Leaf 5 Flight Card POD (4B align, 0 pad). */                                                    // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_lmk_recorder_flight_card {                                                                   // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Verified Rev 5 ABI pin (bytes 0..3). */                                               // | || [POD] FC_REV    ||
  uint16_t leaf_bit;      /**< Leaf 5 bit 0x20 (bytes 4..5). */                                                      // | || [POD] FC_BIT    ||
  uint16_t err_code;      /**< Last Rank-0 code 0 or 0x045F..0x0464 (bytes 6..7). */                                 // | || [POD] FC_ERR    ||
  uint8_t mode_mask;      /**< Resolved mode mask (byte 8). */                                                       // | || [POD] FC_MOD    ||
  uint8_t source;         /**< Resolved 2-bit provenance (byte 9). */                                                // | || [POD] FC_SRC    ||
  uint8_t freeze_on_halt; /**< Resolved freeze policy (byte 10). */                                                  // | || [POD] FC_FRZ    ||
  uint8_t commit_ok;      /**< 1 on commit/rest, 0 on refusal (byte 11). */                                          // | || [POD] FC_CMT    ||
  int8_t sec1_verify;     /**< Section 1 Always Pass verdict (byte 12). */                                           // | || [POD] FC_S1     ||
  int8_t sec2_validate;   /**< Section 2 Never Fail verdict (byte 13). */                                            // | || [POD] FC_S2     ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate verdict (byte 14). */                                            // | || [POD] FC_S3     ||
  int8_t sec4_emerge;     /**< Section 4 Emergence verdict (byte 15). */                                             // | || [POD] FC_S4     ||
  int8_t macro_cpi;       /**< Macro CPI- clarity rail (byte 16). */                                                 // | || [POD] FC_MAC    ||
  int8_t micro_si;        /**< Micro -SI control rail (byte 17). */                                                  // | || [POD] FC_MIC    ||
  int8_t final_t4;        /**< Composite T4 verdict (byte 18). */                                                    // | || [POD] FC_FIN    ||
  uint8_t baton_mask;     /**< Passed baton 0x3F on commit, else 0x00 (byte 19). */                                  // | || [POD] FC_BTN    ||
} omnicode_lmk_recorder_flight_card_t;                                                                             // ==| || [POD] END_FC    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Turns a reserved band of RAM into a tamper-evident flight recorder that freezes on     : || [O.5] HUMAN     ||
// ||   :   fatal errors and replays every saved boot card oldest-to-newest after a warm reset without heap memory.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pins 32B FNV-1a32 slots (16/512B sector), 64B OMFR FNV-1a64 ctrl,       : || [O.5] ENGINE    ||
// ||   :   freeze-on-halt latch (0x0460), headerless warm DRAM scanner gated by topology.h & bounded FIFO drain.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 5 Flight Recorder axioms, clamps & 32B/64B/8B/20B PODs settled; yielding across OPENING --> BODY.        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Flight Ring Append, Freeze & Warm Recovery| [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Init, Seal & Append | [B.2] Warm Recovery & FIFO | [B.3] Policy | [B.4] WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Recorder Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 MAP ]----------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Ring Control & Append : init_cold, ctrl_seal/verify & omni_lmk_flight_append (freeze latch). | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Warm Scan & FIFO      : omni_lmk_flight_recover_warm (headerless) & read_fifo oldest->newest.| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Policy & Twin-Rail    : Default/fallback cfg, Null-Sink-Dominant resolver & CPI<->SI maps.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract   : Pure Y-Space leaf contract yielding cleanly to Block 4 QA bench.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Cold Init, OMFR FNV-1a64 Seal/Verify & Freeze-on-Halt Append | Z=0 APPEND ]-------------------+ || [B.1] APPEND    ||
// || | DOC: WHAT - Initializes 64B OMFR ctrl, seals/verifies canonical LE digests & appends 32B FNV-1a32 ring slots.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Freezes immediately on 0xF3/0xFC/0xFF so post-mortem crash cards survive without overwrite.         | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 defines canonical LE FNV helpers, init_cold, seal/verify & omni_lmk_flight_append().          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Canonical FNV-1a32/64 Digests, Cold Init, OMFR Seal/Verify & Ring Append ]------------------------- | || [B.1.1] RING_FN ||
/** @brief Internal endian-neutral FNV-1a32 digest over canonical 28B slot prefix. */                                // | || [B.1.1] DOC_SD  ||
OMNI_NODISCARD static inline uint32_t omni_lmk_flight_slot_digest_(                                                  // | || [B.1.1] FN_SD1  ||
    const omnicode_flight_slot_t *slot) OMNI_NOEXCEPT {                                                              // | || [B.1.1] FN_SD2  ||
  uint8_t buf[OMNI_LMK_FLIGHT_SLOT_HASH_PREFIX_BYTES];                                                               // | || [B.1.1] SD_BUF  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] SD_I    ||
  for (i = 0U; i < (size_t)OMNI_LMK_FLIGHT_CARD_PAYLOAD_BYTES; ++i) {                                                // | || [B.1.1] SD_CP   ||
    buf[i] = slot->card_bytes[i];                                                                                    // | || [B.1.1] SD_CP2  ||
  }                                                                                                                  // | || [B.1.1] SD_CP3  ||
  omni_store_le32_unaligned(buf + (size_t)OMNI_LMK_FLIGHT_OFF_SEQ, slot->seq_no);                                    // | || [B.1.1] SD_SEQ  ||
  buf[OMNI_LMK_FLIGHT_OFF_SNT] = slot->sentinel_byte;                                                                // | || [B.1.1] SD_SNT  ||
  buf[OMNI_LMK_FLIGHT_OFF_MOD] = slot->module_id;                                                                    // | || [B.1.1] SD_MOD  ||
  omni_store_le16_unaligned(buf + (size_t)OMNI_LMK_FLIGHT_OFF_SUB, slot->subcode_hex);                               // | || [B.1.1] SD_SUB  ||
  return omni_fnv1a32_bytes(buf, sizeof(buf));                                                                     // ==| || [B.1.1] SD_RET  ||
}                                                                                                                    // | || [B.1.1] END_SD  ||
/** @brief Internal endian-neutral FNV-1a64 digest over canonical 56B OMFR control prefix. */                        // | || [B.1.1] DOC_CD  ||
OMNI_NODISCARD static inline uint64_t omni_lmk_flight_ctrl_digest_(                                                  // | || [B.1.1] FN_CD1  ||
    const omnicode_flight_ring_ctrl_t *ctrl) OMNI_NOEXCEPT {                                                         // | || [B.1.1] FN_CD2  ||
  uint64_t h = omni_fnv1a64_init();                                                                                  // | || [B.1.1] CD_H    ||
  h = omni_fnv1a64_update(h, ctrl->magic, (size_t)OMNI_LMK_FLIGHT_MAGIC_BYTES);                                      // | || [B.1.1] CD_MG   ||
  h = omni_fnv1a64_u16_le(h, ctrl->interface_rev);                                                                   // | || [B.1.1] CD_RV   ||
  h = omni_fnv1a64_u16_le(h, ctrl->slot_cap);                                                                        // | || [B.1.1] CD_CP   ||
  h = omni_fnv1a64_u32_le(h, ctrl->head_seq);                                                                        // | || [B.1.1] CD_HD   ||
  h = omni_fnv1a64_u32_le(h, ctrl->tail_seq);                                                                        // | || [B.1.1] CD_TL   ||
  h = omni_fnv1a64_u32_le(h, ctrl->write_idx);                                                                       // | || [B.1.1] CD_WI   ||
  h = omni_fnv1a64_u32_le(h, ctrl->valid_count);                                                                     // | || [B.1.1] CD_VC   ||
  h = omni_fnv1a64_u8(h, ctrl->frozen_on_halt);                                                                      // | || [B.1.1] CD_FZ   ||
  h = omni_fnv1a64_u8(h, ctrl->freeze_policy);                                                                       // | || [B.1.1] CD_FP   ||
  h = omni_fnv1a64_u16_le(h, ctrl->last_halt_subcode);                                                               // | || [B.1.1] CD_HS   ||
  h = omni_fnv1a64_u8(h, ctrl->last_halt_sentinel);                                                                  // | || [B.1.1] CD_HN   ||
  h = omni_fnv1a64_update(h, ctrl->pad, (size_t)OMNI_LMK_FLIGHT_PAD_BYTES);                                          // | || [B.1.1] CD_PD   ||
  h = omni_fnv1a64_u64_le(h, ctrl->ring_base_phys);                                                                  // | || [B.1.1] CD_BS   ||
  h = omni_fnv1a64_u64_le(h, ctrl->boot_epoch_seq);                                                                  // | || [B.1.1] CD_EP   ||
  h = omni_fnv1a64_update(h, ctrl->reserved, (size_t)OMNI_LMK_FLIGHT_RSV_BYTES);                                     // | || [B.1.1] CD_RS   ||
  return h;                                                                                                        // ==| || [B.1.1] CD_RET  ||
}                                                                                                                    // | || [B.1.1] END_CD  ||
/** @brief True iff Tryte5 sentinel triggers automatic crash-ring freeze (0xF3/0xFC/0xFF). */                        // | || [B.1.1] DOC_FT  ||
OMNI_NODISCARD static inline bool omni_lmk_flight_is_fatal_sentinel(                                                 // | || [B.1.1] FN_FT   ||
    uint8_t sentinel) OMNI_NOEXCEPT {                                                                                // | || [B.1.1] FN_FT2  ||
  return (sentinel == (uint8_t)OMNI_SENTINEL_HALT) || (sentinel == (uint8_t)OMNI_TRAP_WATCHDOG)                      // | || [B.1.1] FT_1    ||
      || (sentinel == (uint8_t)OMNI_SENTINEL_NULL);                                                                // ==| || [B.1.1] FT_2    ||
}                                                                                                                    // | || [B.1.1] END_FT  ||
/** @brief Seal 64B OMFR control header with canonical FNV-1a64 digest. */                                           // | || [B.1.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_flight_ctrl_seal(                                 // | || [B.1.1] FN_CS1  ||
    omnicode_flight_ring_ctrl_t *ctrl, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                              // | || [B.1.1] FN_CS2  ||
  if ((ctrl == OMNI_NULL) || (ctrl->slot_cap < (uint16_t)OMNI_LMK_FLIGHT_SLOTS_MIN)                                  // | || [B.1.1] CS_B1   ||
      || (ctrl->slot_cap > (uint16_t)OMNI_LMK_FLIGHT_SLOTS_MAX)                                                      // | || [B.1.1] CS_B2   ||
      || (ctrl->ring_base_phys < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)                                           // | || [B.1.1] CS_B3   ||
      || !omni_is_aligned_u64(ctrl->ring_base_phys, (uint64_t)OMNI_LMK_SECTOR_ALIGN_BYTES)) {                        // | || [B.1.1] CS_B4   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CTRL_OR_RING; }                                // | || [B.1.1] CS_BE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.1.1] CS_BR   ||
  }                                                                                                                  // | || [B.1.1] CS_EB   ||
  ctrl->magic[0] = (uint8_t)'O';                                                                                     // | || [B.1.1] CS_M0   ||
  ctrl->magic[1] = (uint8_t)'M';                                                                                     // | || [B.1.1] CS_M1   ||
  ctrl->magic[OMNI_LMK_FLIGHT_IDX2] = (uint8_t)'F';                                                                  // | || [B.1.1] CS_M2   ||
  ctrl->magic[OMNI_LMK_FLIGHT_IDX3] = (uint8_t)'R';                                                                  // | || [B.1.1] CS_M3   ||
  ctrl->interface_rev = (uint16_t)OMNI_LMK_RECORDER_INTERFACE_REV;                                                   // | || [B.1.1] CS_RV   ||
  ctrl->pad[0] = 0U;                                                                                                 // | || [B.1.1] CS_P0   ||
  ctrl->pad[1] = 0U;                                                                                                 // | || [B.1.1] CS_P1   ||
  ctrl->pad[OMNI_LMK_FLIGHT_IDX2] = 0U;                                                                              // | || [B.1.1] CS_P2   ||
  omni_zero_bytes(ctrl->reserved, sizeof(ctrl->reserved));                                                           // | || [B.1.1] CS_RS   ||
  ctrl->ctrl_fnv1a64 = omni_lmk_flight_ctrl_digest_(ctrl);                                                           // | || [B.1.1] CS_FN   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] CS_E0   ||
  return OMNI_LMK_REC_PROCEED;                                                                                     // ==| || [B.1.1] CS_OK   ||
}                                                                                                                    // | || [B.1.1] END_CS  ||
/** @brief Verify 64B OMFR control header magic, bounds & canonical FNV-1a64 seal. */                                // | || [B.1.1] DOC_CV  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_flight_ctrl_verify(                               // | || [B.1.1] FN_CV1  ||
    const omnicode_flight_ring_ctrl_t *ctrl, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                        // | || [B.1.1] FN_CV2  ||
  const uint8_t mag[OMNI_LMK_FLIGHT_MAGIC_BYTES] = {'O', 'M', 'F', 'R'};                                             // | || [B.1.1] CV_MG   ||
  if (ctrl == OMNI_NULL) {                                                                                           // | || [B.1.1] CV_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CTRL_OR_RING; }                                // | || [B.1.1] CV_NE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.1.1] CV_NR   ||
  }                                                                                                                  // | || [B.1.1] CV_ENL  ||
  if ((ctrl->interface_rev == OMNI_LMK_REC_VOID_REV0)                                                                // | || [B.1.1] CV_V1   ||
      || (ctrl->interface_rev == OMNI_LMK_REC_VOID_REV16)) {                                                         // | || [B.1.1] CV_V2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_VOID_REV; }                                    // | || [B.1.1] CV_VE   ||
    return OMNI_LMK_REC_HALT;                                                                                        // | || [B.1.1] CV_VH   ||
  }                                                                                                                  // | || [B.1.1] CV_EV   ||
  if (!omni_ct_bytes_eq(ctrl->magic, mag, (size_t)OMNI_LMK_FLIGHT_MAGIC_BYTES)                                       // | || [B.1.1] CV_B1   ||
      || (ctrl->interface_rev != (uint16_t)OMNI_LMK_RECORDER_INTERFACE_REV)                                          // | || [B.1.1] CV_B2   ||
      || (ctrl->slot_cap < (uint16_t)OMNI_LMK_FLIGHT_SLOTS_MIN)                                                      // | || [B.1.1] CV_B3   ||
      || (ctrl->slot_cap > (uint16_t)OMNI_LMK_FLIGHT_SLOTS_MAX)                                                      // | || [B.1.1] CV_B4   ||
      || (ctrl->write_idx >= (uint32_t)ctrl->slot_cap)                                                               // | || [B.1.1] CV_B5   ||
      || (ctrl->valid_count > (uint32_t)ctrl->slot_cap)                                                              // | || [B.1.1] CV_B5B  ||
      || (ctrl->frozen_on_halt > 1U) || (ctrl->freeze_policy > 1U)                                                   // | || [B.1.1] CV_B6   ||
      || (ctrl->ring_base_phys < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)                                           // | || [B.1.1] CV_B7   ||
      || !omni_is_aligned_u64(ctrl->ring_base_phys, (uint64_t)OMNI_LMK_SECTOR_ALIGN_BYTES)                           // | || [B.1.1] CV_B8   ||
      || (ctrl->ctrl_fnv1a64 != omni_lmk_flight_ctrl_digest_(ctrl))) {                                               // | || [B.1.1] CV_B9   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CTRL_OR_RING; }                                // | || [B.1.1] CV_BE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.1.1] CV_BR   ||
  }                                                                                                                  // | || [B.1.1] CV_EB   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] CV_E0   ||
  return OMNI_LMK_REC_PROCEED;                                                                                     // ==| || [B.1.1] CV_OK   ||
}                                                                                                                    // | || [B.1.1] END_CV  ||
/** @brief Cold-initialize Flight Ring control header and zero caller-provided 32B slot array. */                    // | || [B.1.1] DOC_IN  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_flight_init_cold(                                 // | || [B.1.1] FN_IN1  ||
    omnicode_flight_ring_ctrl_t *ctrl, omnicode_flight_slot_t *slots, uint16_t slot_cap,                             // | || [B.1.1] FN_IN2  ||
    uint64_t ring_base_phys, uint64_t boot_epoch_seq, uint8_t freeze_policy,                                         // | || [B.1.1] FN_IN3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_IN4  ||
  if ((ctrl == OMNI_NULL) || (slots == OMNI_NULL) || (freeze_policy > 1U)                                            // | || [B.1.1] IN_B1   ||
      || (slot_cap < (uint16_t)OMNI_LMK_FLIGHT_SLOTS_MIN)                                                            // | || [B.1.1] IN_B2   ||
      || (slot_cap > (uint16_t)OMNI_LMK_FLIGHT_SLOTS_MAX)) {                                                         // | || [B.1.1] IN_B3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CTRL_OR_RING; }                                // | || [B.1.1] IN_BE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.1.1] IN_BR   ||
  }                                                                                                                  // | || [B.1.1] IN_EB   ||
  omni_zero_bytes((uint8_t *)(void *)ctrl, sizeof(*ctrl));                                                           // | || [B.1.1] IN_ZC   ||
  omni_zero_bytes((uint8_t *)(void *)slots, (size_t)slot_cap * sizeof(omnicode_flight_slot_t));                      // | || [B.1.1] IN_ZS   ||
  ctrl->slot_cap = slot_cap;                                                                                         // | || [B.1.1] IN_CP   ||
  ctrl->freeze_policy = freeze_policy;                                                                               // | || [B.1.1] IN_FP   ||
  ctrl->ring_base_phys = ring_base_phys;                                                                             // | || [B.1.1] IN_BS   ||
  ctrl->boot_epoch_seq = boot_epoch_seq;                                                                             // | || [B.1.1] IN_EP   ||
  return omni_lmk_flight_ctrl_seal(ctrl, out_err);                                                                 // ==| || [B.1.1] IN_RET  ||
}                                                                                                                    // | || [B.1.1] END_IN  ||
/** @brief Append 20B card into 32B ring slot; freezes on 0xF3/FC/FF, HALT 0x0460 if frozen. */                      // | || [B.1.1] DOC_AP  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_flight_append(                                    // | || [B.1.1] FN_AP1  ||
    omnicode_flight_ring_ctrl_t *ctrl, omnicode_flight_slot_t *slots,                                                // | || [B.1.1] FN_AP2  ||
    const uint8_t card_20b[OMNI_LMK_FLIGHT_CARD_PAYLOAD_BYTES],                                                      // | || [B.1.1] FN_AP2B ||
    uint8_t sentinel_byte, uint8_t module_id, uint16_t subcode_hex,                                                  // | || [B.1.1] FN_AP3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_AP4  ||
  enum omnicode_lmk_rec_status vst;                                                                                  // | || [B.1.1] AP_VS   ||
  omnicode_flight_slot_t slot;                                                                                       // | || [B.1.1] AP_SL   ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] AP_I    ||
  uint32_t next_seq = 0U;                                                                                            // | || [B.1.1] AP_SQ   ||
  if ((ctrl == OMNI_NULL) || (slots == OMNI_NULL) || (card_20b == OMNI_NULL)) {                                      // | || [B.1.1] AP_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CTRL_OR_RING; }                                // | || [B.1.1] AP_NE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.1.1] AP_NR   ||
  }                                                                                                                  // | || [B.1.1] AP_ENL  ||
  vst = omni_lmk_flight_ctrl_verify(ctrl, out_err);                                                                  // | || [B.1.1] AP_VR   ||
  if (vst != OMNI_LMK_REC_PROCEED) { return vst; }                                                                   // | || [B.1.1] AP_VRR  ||
  if (ctrl->frozen_on_halt != 0U) {                                                                                  // | || [B.1.1] AP_FRZ  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_LOCK_OR_FROZEN; }                              // | || [B.1.1] AP_FE   ||
    return OMNI_LMK_REC_HALT;                                                                                        // | || [B.1.1] AP_FH   ||
  }                                                                                                                  // | || [B.1.1] AP_EFR  ||
  if (!omni_is_sentinel_byte(sentinel_byte)) {                                                                       // | || [B.1.1] AP_SN1  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CORRUPT_SLOT; }                                // | || [B.1.1] AP_SE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.1.1] AP_SR   ||
  }                                                                                                                  // | || [B.1.1] AP_ESN  ||
  next_seq = ctrl->head_seq + 1U;                                                                                    // | || [B.1.1] AP_NSQ  ||
  if (next_seq == 0U) { next_seq = 1U; }                                                                             // | || [B.1.1] AP_NZ   ||
  for (i = 0U; i < (size_t)OMNI_LMK_FLIGHT_CARD_PAYLOAD_BYTES; ++i) {                                                // | || [B.1.1] AP_CP   ||
    slot.card_bytes[i] = card_20b[i];                                                                                // | || [B.1.1] AP_CP2  ||
  }                                                                                                                  // | || [B.1.1] AP_CP3  ||
  slot.seq_no = next_seq;                                                                                            // | || [B.1.1] AP_SSQ  ||
  slot.sentinel_byte = sentinel_byte;                                                                                // | || [B.1.1] AP_SSN  ||
  slot.module_id = module_id;                                                                                        // | || [B.1.1] AP_SMD  ||
  slot.subcode_hex = subcode_hex;                                                                                    // | || [B.1.1] AP_SSB  ||
  slot.fnv1a32 = omni_lmk_flight_slot_digest_(&slot);                                                                // | || [B.1.1] AP_SFN  ||
  slots[ctrl->write_idx] = slot;                                                                                     // | || [B.1.1] AP_WR   ||
  ctrl->head_seq = next_seq;                                                                                         // | || [B.1.1] AP_HD   ||
  if (ctrl->valid_count < (uint32_t)ctrl->slot_cap) {                                                                // | || [B.1.1] AP_VC1  ||
    if (ctrl->valid_count == 0U) { ctrl->tail_seq = next_seq; }                                                      // | || [B.1.1] AP_TL1  ||
    ctrl->valid_count += 1U;                                                                                         // | || [B.1.1] AP_VC2  ||
  } else {                                                                                                           // | || [B.1.1] AP_VC3  ||
    const uint32_t next_oldest = (ctrl->write_idx + 1U) % (uint32_t)ctrl->slot_cap;                                  // | || [B.1.1] AP_OL   ||
    ctrl->tail_seq = slots[next_oldest].seq_no;                                                                      // | || [B.1.1] AP_TL2  ||
  }                                                                                                                  // | || [B.1.1] AP_EVC  ||
  ctrl->write_idx = (ctrl->write_idx + 1U) % (uint32_t)ctrl->slot_cap;                                               // | || [B.1.1] AP_WI   ||
  if ((ctrl->freeze_policy != 0U) && omni_lmk_flight_is_fatal_sentinel(sentinel_byte)) {                             // | || [B.1.1] AP_LT   ||
    ctrl->frozen_on_halt = 1U;                                                                                       // | || [B.1.1] AP_LTF  ||
    ctrl->last_halt_subcode = subcode_hex;                                                                           // | || [B.1.1] AP_LTS  ||
    ctrl->last_halt_sentinel = sentinel_byte;                                                                        // | || [B.1.1] AP_LTN  ||
  }                                                                                                                  // | || [B.1.1] AP_ELT  ||
  return omni_lmk_flight_ctrl_seal(ctrl, out_err);                                                                 // ==| || [B.1.1] AP_RET  ||
}                                                                                                                    // | || [B.1.1] END_AP  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Headerless Warm DRAM Ring Recovery & Bounded FIFO Drain | Z=0 RECOVERY ]--------------------+ || [B.2] RECOVERY  ||
// || | DOC: WHAT - Recovers warm DRAM rings headerlessly gated by topology.h and drains valid slots oldest->newest.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Even if OMFR header was clobbered, FNV-1a32 per-slot verification recovers intact crash cards.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 implements omni_lmk_flight_recover_warm() & omni_lmk_flight_read_fifo() with zero heap.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Headerless Warm DRAM Recovery & Chronological FIFO Drain ]----------------------------------------- | || [B.2.1] REC_FN  ||
/** @brief Headerless warm DRAM recovery gated by topology.h; cold/empty -> 0:AWAIT (0x0464). */                     // | || [B.2.1] DOC_RW  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_flight_recover_warm(                              // | || [B.2.1] FN_RW1  ||
    const omnicode_smp_topology_t *topo, const omnicode_flight_slot_t *slots, uint16_t slot_cap,                     // | || [B.2.1] FN_RW2  ||
    uint64_t ring_base_phys, uint64_t boot_epoch_seq,                                                                // | || [B.2.1] FN_RW3  ||
    omnicode_flight_ring_ctrl_t *OMNI_RESTRICT out_ctrl,                                                             // | || [B.2.1] FN_RW4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_RW5  ||
  uint32_t i = 0U;                                                                                                   // | || [B.2.1] RW_I    ||
  uint32_t valid = 0U;                                                                                               // | || [B.2.1] RW_VC   ||
  uint32_t min_seq = 0U;                                                                                             // | || [B.2.1] RW_MN   ||
  uint32_t max_seq = 0U;                                                                                             // | || [B.2.1] RW_MX   ||
  uint32_t max_idx = 0U;                                                                                             // | || [B.2.1] RW_MI   ||
  uint8_t froze = 0U;                                                                                                // | || [B.2.1] RW_FZ   ||
  uint16_t halt_sub = 0U;                                                                                            // | || [B.2.1] RW_HS   ||
  uint8_t halt_snt = 0U;                                                                                             // | || [B.2.1] RW_HN   ||
  if ((topo == OMNI_NULL) || (slots == OMNI_NULL) || (out_ctrl == OMNI_NULL)                                         // | || [B.2.1] RW_B1   ||
      || (slot_cap < (uint16_t)OMNI_LMK_FLIGHT_SLOTS_MIN)                                                            // | || [B.2.1] RW_B2   ||
      || (slot_cap > (uint16_t)OMNI_LMK_FLIGHT_SLOTS_MAX)                                                            // | || [B.2.1] RW_B3   ||
      || (ring_base_phys < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)                                                 // | || [B.2.1] RW_B4   ||
      || !omni_is_aligned_u64(ring_base_phys, (uint64_t)OMNI_LMK_SECTOR_ALIGN_BYTES)) {                              // | || [B.2.1] RW_B5   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CTRL_OR_RING; }                                // | || [B.2.1] RW_BE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.2.1] RW_BR   ||
  }                                                                                                                  // | || [B.2.1] RW_EB   ||
  omni_zero_bytes((uint8_t *)(void *)out_ctrl, sizeof(*out_ctrl));                                                   // | || [B.2.1] RW_ZC   ||
  out_ctrl->slot_cap = slot_cap;                                                                                     // | || [B.2.1] RW_CP   ||
  out_ctrl->freeze_policy = (uint8_t)OMNI_LMK_RECORDER_FREEZE_ON_HALT;                                               // | || [B.2.1] RW_FP   ||
  out_ctrl->ring_base_phys = ring_base_phys;                                                                         // | || [B.2.1] RW_BS   ||
  out_ctrl->boot_epoch_seq = boot_epoch_seq;                                                                         // | || [B.2.1] RW_EP   ||
  if (!omni_lmk_topology_can_recover_warm_dram(topo)) {                                                              // | || [B.2.1] RW_CLD  ||
    if (omni_lmk_flight_ctrl_seal(out_ctrl, out_err) != OMNI_LMK_REC_PROCEED) {                                      // | || [B.2.1] RW_CSL1 ||
      return OMNI_LMK_REC_ROLLBACK;                                                                                  // | || [B.2.1] RW_CSL2 ||
    }                                                                                                                // | || [B.2.1] RW_CSL3 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_WARM_EMPTY_AWAIT; }                            // | || [B.2.1] RW_CE   ||
    return OMNI_LMK_REC_AWAIT;                                                                                       // | || [B.2.1] RW_CA   ||
  }                                                                                                                  // | || [B.2.1] RW_ECL  ||
  for (i = 0U; i < (uint32_t)slot_cap; ++i) {                                                                        // | || [B.2.1] RW_LP   ||
    const omnicode_flight_slot_t *s = &slots[i];                                                                     // | || [B.2.1] RW_SP   ||
    if ((s->seq_no == 0U) || (s->fnv1a32 == 0U) || !omni_is_sentinel_byte(s->sentinel_byte)) {                       // | || [B.2.1] RW_S1   ||
      continue;                                                                                                      // | || [B.2.1] RW_CT1  ||
    }                                                                                                                // | || [B.2.1] RW_ES1  ||
    if (s->fnv1a32 != omni_lmk_flight_slot_digest_(s)) { continue; }                                                 // | || [B.2.1] RW_S4   ||
    if ((valid == 0U) || (s->seq_no < min_seq)) { min_seq = s->seq_no; }                                             // | || [B.2.1] RW_MNU  ||
    if ((valid == 0U) || (s->seq_no >= max_seq)) {                                                                   // | || [B.2.1] RW_MXU  ||
      max_seq = s->seq_no;                                                                                           // | || [B.2.1] RW_MX1  ||
      max_idx = i;                                                                                                   // | || [B.2.1] RW_MI1  ||
    }                                                                                                                // | || [B.2.1] RW_EMX  ||
    if (omni_lmk_flight_is_fatal_sentinel(s->sentinel_byte)) {                                                       // | || [B.2.1] RW_FT   ||
      froze = 1U;                                                                                                    // | || [B.2.1] RW_FZ1  ||
      halt_sub = s->subcode_hex;                                                                                     // | || [B.2.1] RW_HS1  ||
      halt_snt = s->sentinel_byte;                                                                                   // | || [B.2.1] RW_HN1  ||
    }                                                                                                                // | || [B.2.1] RW_EFT  ||
    valid += 1U;                                                                                                     // | || [B.2.1] RW_VI   ||
  }                                                                                                                  // | || [B.2.1] RW_ELP  ||
  if (valid == 0U) {                                                                                                 // | || [B.2.1] RW_Z0   ||
    if (omni_lmk_flight_ctrl_seal(out_ctrl, out_err) != OMNI_LMK_REC_PROCEED) {                                      // | || [B.2.1] RW_ZSL1 ||
      return OMNI_LMK_REC_ROLLBACK;                                                                                  // | || [B.2.1] RW_ZSL2 ||
    }                                                                                                                // | || [B.2.1] RW_ZSL3 ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_WARM_EMPTY_AWAIT; }                            // | || [B.2.1] RW_Z0E  ||
    return OMNI_LMK_REC_AWAIT;                                                                                       // | || [B.2.1] RW_Z0A  ||
  }                                                                                                                  // | || [B.2.1] RW_EZ0  ||
  out_ctrl->head_seq = max_seq;                                                                                      // | || [B.2.1] RW_HD   ||
  out_ctrl->tail_seq = min_seq;                                                                                      // | || [B.2.1] RW_TL   ||
  out_ctrl->write_idx = (max_idx + 1U) % (uint32_t)slot_cap;                                                         // | || [B.2.1] RW_WI   ||
  out_ctrl->valid_count = valid;                                                                                     // | || [B.2.1] RW_VCW  ||
  out_ctrl->frozen_on_halt = froze;                                                                                  // | || [B.2.1] RW_FZW  ||
  out_ctrl->last_halt_subcode = halt_sub;                                                                            // | || [B.2.1] RW_HSW  ||
  out_ctrl->last_halt_sentinel = halt_snt;                                                                           // | || [B.2.1] RW_HNW  ||
  return omni_lmk_flight_ctrl_seal(out_ctrl, out_err);                                                             // ==| || [B.2.1] RW_RET  ||
}                                                                                                                    // | || [B.2.1] END_RW  ||
/** @brief Drain valid Flight Ring slots oldest->newest into caller buffer, verifying FNV-1a32. */                   // | || [B.2.1] DOC_FF  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_flight_read_fifo(                                 // | || [B.2.1] FN_FF1  ||
    const omnicode_flight_ring_ctrl_t *ctrl, const omnicode_flight_slot_t *slots,                                    // | || [B.2.1] FN_FF2  ||
    omnicode_flight_slot_t *OMNI_RESTRICT out_fifo, uint16_t out_cap,                                                // | || [B.2.1] FN_FF3  ||
    uint16_t *OMNI_RESTRICT out_count, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                              // | || [B.2.1] FN_FF4  ||
  enum omnicode_lmk_rec_status vst;                                                                                  // | || [B.2.1] FF_VS   ||
  uint32_t start = 0U;                                                                                               // | || [B.2.1] FF_ST   ||
  uint32_t i = 0U;                                                                                                   // | || [B.2.1] FF_I    ||
  if ((ctrl == OMNI_NULL) || (slots == OMNI_NULL) || (out_fifo == OMNI_NULL)                                         // | || [B.2.1] FF_NL1  ||
      || (out_count == OMNI_NULL)) {                                                                                 // | || [B.2.1] FF_NL2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CTRL_OR_RING; }                                // | || [B.2.1] FF_NE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.2.1] FF_NR   ||
  }                                                                                                                  // | || [B.2.1] FF_ENL  ||
  vst = omni_lmk_flight_ctrl_verify(ctrl, out_err);                                                                  // | || [B.2.1] FF_VR   ||
  if (vst != OMNI_LMK_REC_PROCEED) { return vst; }                                                                   // | || [B.2.1] FF_VRR  ||
  if ((uint32_t)out_cap < ctrl->valid_count) {                                                                       // | || [B.2.1] FF_CAP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CTRL_OR_RING; }                                // | || [B.2.1] FF_CE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.2.1] FF_CR   ||
  }                                                                                                                  // | || [B.2.1] FF_ECP  ||
  start = (ctrl->write_idx + (uint32_t)ctrl->slot_cap - ctrl->valid_count)                                           // | || [B.2.1] FF_S1   ||
      % (uint32_t)ctrl->slot_cap;                                                                                    // | || [B.2.1] FF_S2   ||
  for (i = 0U; i < ctrl->valid_count; ++i) {                                                                         // | || [B.2.1] FF_LP   ||
    const uint32_t idx = (start + i) % (uint32_t)ctrl->slot_cap;                                                     // | || [B.2.1] FF_IX   ||
    if (slots[idx].fnv1a32 != omni_lmk_flight_slot_digest_(&slots[idx])) {                                           // | || [B.2.1] FF_CK   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CORRUPT_SLOT; }                              // | || [B.2.1] FF_KE   ||
      return OMNI_LMK_REC_ROLLBACK;                                                                                  // | || [B.2.1] FF_KR   ||
    }                                                                                                                // | || [B.2.1] FF_ECK  ||
    out_fifo[i] = slots[idx];                                                                                        // | || [B.2.1] FF_CP   ||
  }                                                                                                                  // | || [B.2.1] FF_ELP  ||
  *out_count = (uint16_t)ctrl->valid_count;                                                                          // | || [B.2.1] FF_WC   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] FF_E0   ||
  return OMNI_LMK_REC_PROCEED;                                                                                     // ==| || [B.2.1] FF_OK   ||
}                                                                                                                    // | || [B.2.1] END_FF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Resolver, Provenance Helpers & Twin-Rail Bridges | Z=0 POLICY ]------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges for Leaf 5.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice across RING_LOCK & slot limits cleanly.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + provenance; B.3.2 validates/resolves 8B policy PODs cleanly.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Defaults, Provenance Helpers & Twin-Rail Bridges ]------------------------------------------------- | || [B.3.1] HELPERS ||
OMNI_NODISCARD static inline omnicode_lmk_recorder_cfg_t                                                             // | || [B.3.1] FN_DCF  ||
omni_lmk_recorder_default_cfg(void) OMNI_NOEXCEPT {                                                                  // | || [B.3.1] FN_DCF2 ||
  omnicode_lmk_recorder_cfg_t c = {                                                                                  // | || [B.3.1] DCF_1   ||
      (uint16_t)OMNI_LMK_RECORDER_INTERFACE_REV, (uint16_t)OMNI_LMK_RECORDER_SLOT_COUNT,                             // | || [B.3.1] DCF_2   ||
      (uint8_t)OMNI_LMK_RECORDER_DEF_MODE_MASK, (uint8_t)OMNI_LMK_RECORDER_FREEZE_ON_HALT, 0U};                      // | || [B.3.1] DCF_3   ||
  return c;                                                                                                        // ==| || [B.3.1] DCF_R   ||
}                                                                                                                    // | || [B.3.1] END_DCF ||
OMNI_NODISCARD static inline omnicode_lmk_recorder_cfg_t                                                             // | || [B.3.1] FN_FCF  ||
omni_lmk_recorder_fallback_cfg(void) OMNI_NOEXCEPT {                                                                 // | || [B.3.1] FN_FCF2 ||
  omnicode_lmk_recorder_cfg_t c = {                                                                                  // | || [B.3.1] FCF_1   ||
      (uint16_t)OMNI_LMK_RECORDER_INTERFACE_REV, (uint16_t)OMNI_LMK_FLIGHT_SLOTS_DEF,                                // | || [B.3.1] FCF_2   ||
      (uint8_t)OMNI_LMK_REC_MODE_ALL, 1U, 0U};                                                                       // | || [B.3.1] FCF_3   ||
  return c;                                                                                                        // ==| || [B.3.1] FCF_R   ||
}                                                                                                                    // | || [B.3.1] END_FCF ||
#define OMNI_LMK_RECORDER_DEFAULT_CFG omni_lmk_recorder_default_cfg()                                                // | || [B.3.1] DEF_CF  ||
#define OMNI_LMK_RECORDER_FALLBACK_CFG omni_lmk_recorder_fallback_cfg()                                              // | || [B.3.1] FLB_CF  ||
OMNI_NODISCARD static inline bool omni_lmk_rec_source_is_valid(                                                      // | || [B.3.1] FN_SV   ||
    omnicode_lmk_rec_source_t s) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] FN_SV2  ||
  return ((unsigned int)s <= (unsigned int)OMNI_LMK_REC_SRC_CONFIG_DATA);                                            // | || [B.3.1] SV_RET  ||
}                                                                                                                    // | || [B.3.1] END_SV  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_t4_meet(                                      // | || [B.3.1] FN_MT1  ||
    enum omnicode_lmk_rec_status a, enum omnicode_lmk_rec_status b) OMNI_NOEXCEPT {                                  // | || [B.3.1] FN_MT2  ||
  return ((int)a < (int)b) ? a : b;                                                                                // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_cpi_signal omni_lmk_rec_si_to_cpi(                                // | || [B.3.1] FN_S2C  ||
    enum omnicode_lmk_rec_status st) OMNI_NOEXCEPT {                                                                 // | || [B.3.1] ARG_S2C ||
  if (st == OMNI_LMK_REC_PROCEED) { return OMNI_LMK_REC_CPI_CLEAR; }                                                 // | || [B.3.1] S2C_C   ||
  if (st == OMNI_LMK_REC_AWAIT) { return OMNI_LMK_REC_CPI_CATCH; }                                                   // | || [B.3.1] S2C_A   ||
  if (st == OMNI_LMK_REC_ROLLBACK) { return OMNI_LMK_REC_CPI_THROW; }                                                // | || [B.3.1] S2C_T   ||
  return OMNI_LMK_REC_CPI_TRIP;                                                                                    // ==| || [B.3.1] S2C_H   ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_cpi_to_si(                                    // | || [B.3.1] FN_C2S  ||
    enum omnicode_lmk_rec_cpi_signal sig) OMNI_NOEXCEPT {                                                            // | || [B.3.1] ARG_C2S ||
  if (sig == OMNI_LMK_REC_CPI_CLEAR) { return OMNI_LMK_REC_PROCEED; }                                                // | || [B.3.1] C2S_P   ||
  if (sig == OMNI_LMK_REC_CPI_CATCH) { return OMNI_LMK_REC_AWAIT; }                                                  // | || [B.3.1] C2S_A   ||
  if (sig == OMNI_LMK_REC_CPI_THROW) { return OMNI_LMK_REC_ROLLBACK; }                                               // | || [B.3.1] C2S_R   ||
  return OMNI_LMK_REC_HALT;                                                                                        // ==| || [B.3.1] C2S_H   ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
// || | ---[ B.3.2: Policy Card Validation & Null-Sink-Dominant Resolution ]------------------------------------------- | || [B.3.2] RESOLVE ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_validate_cfg(                                 // | || [B.3.2] FN_VC1  ||
    const omnicode_lmk_recorder_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                         // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] VC_NE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_ENL  ||
  if ((cfg->interface_rev == OMNI_LMK_REC_VOID_REV0)                                                                 // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_LMK_REC_VOID_REV16)                                                             // | || [B.3.2] VC_VR1B ||
      || (cfg->mode_mask == (uint8_t)OMNI_SENTINEL_NULL)) {                                                          // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_VOID_REV; }                                    // | || [B.3.2] VC_VE   ||
    return OMNI_LMK_REC_HALT;                                                                                        // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EVR  ||
  if ((cfg->mode_mask & (uint8_t)OMNI_LMK_REC_MODE_RING_LOCK) == 0U) {                                               // | || [B.3.2] VC_LK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_LOCK_OR_FROZEN; }                              // | || [B.3.2] VC_LE   ||
    return OMNI_LMK_REC_HALT;                                                                                        // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_ELK  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_LMK_RECORDER_INTERFACE_REV)                                              // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_LMK_REC_MODE_ALL)                                                           // | || [B.3.2] VC_B2   ||
      || (cfg->slot_count < (uint16_t)OMNI_LMK_FLIGHT_SLOTS_MIN)                                                     // | || [B.3.2] VC_B3   ||
      || (cfg->slot_count > (uint16_t)OMNI_LMK_FLIGHT_SLOTS_MAX)                                                     // | || [B.3.2] VC_B4   ||
      || (cfg->freeze_on_halt > 1U) || (cfg->pad16 != 0U)) {                                                         // | || [B.3.2] VC_B5   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] VC_BE   ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_LMK_REC_MODE_ALL) {                                                            // | || [B.3.2] VC_NRW  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_WARM_EMPTY_AWAIT; }                            // | || [B.3.2] VC_NWE  ||
    return OMNI_LMK_REC_AWAIT;                                                                                       // | || [B.3.2] VC_NWA  ||
  }                                                                                                                  // | || [B.3.2] VC_ENW  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_LMK_REC_PROCEED;                                                                                     // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_resolve_cfg_err_(                             // | || [B.3.2] FN_RE1  ||
    const omnicode_lmk_recorder_cfg_t *raw_cfg, omnicode_lmk_rec_source_t caller_src,                                // | || [B.3.2] FN_RE2  ||
    omnicode_lmk_recorder_cfg_t *OMNI_RESTRICT out_cfg,                                                              // | || [B.3.2] FN_RE3  ||
    omnicode_lmk_rec_source_t *OMNI_RESTRICT out_src,                                                                // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  omnicode_lmk_recorder_cfg_t res = omni_lmk_recorder_default_cfg();                                                 // | || [B.3.2] RE_RES  ||
  omnicode_lmk_rec_source_t src = OMNI_LMK_REC_SRC_FALLBACK;                                                         // | || [B.3.2] RE_SRC  ||
  enum omnicode_lmk_rec_status st = OMNI_LMK_REC_AWAIT;                                                              // | || [B.3.2] RE_ST   ||
  uint16_t err = 0U;                                                                                                 // | || [B.3.2] RE_ERR  ||
  if (!omni_lmk_rec_source_is_valid(caller_src)) {                                                                   // | || [B.3.2] RE_BS   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] RE_BSE  ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.3.2] RE_BSR  ||
  }                                                                                                                  // | || [B.3.2] RE_EBS  ||
  if (raw_cfg != OMNI_NULL) {                                                                                        // | || [B.3.2] RE_RAW  ||
    st = omni_lmk_rec_validate_cfg(raw_cfg, &err);                                                                   // | || [B.3.2] RE_VL   ||
    if (st == OMNI_LMK_REC_HALT) {                                                                                   // | || [B.3.2] RE_HL   ||
      if (out_err != OMNI_NULL) { *out_err = err; }                                                                  // | || [B.3.2] RE_HLE  ||
      return OMNI_LMK_REC_HALT;                                                                                      // | || [B.3.2] RE_HLR  ||
    }                                                                                                                // | || [B.3.2] RE_EHL  ||
    if (st == OMNI_LMK_REC_ROLLBACK) {                                                                               // | || [B.3.2] RE_RB   ||
      if (out_err != OMNI_NULL) { *out_err = err; }                                                                  // | || [B.3.2] RE_RBE  ||
      return OMNI_LMK_REC_ROLLBACK;                                                                                  // | || [B.3.2] RE_RBR  ||
    }                                                                                                                // | || [B.3.2] RE_ERB  ||
    res = *raw_cfg;                                                                                                  // | || [B.3.2] RE_CP   ||
    src = (caller_src == OMNI_LMK_REC_SRC_FALLBACK) ? OMNI_LMK_REC_SRC_DATA : caller_src;                            // | || [B.3.2] RE_SR   ||
    if ((src != OMNI_LMK_REC_SRC_DATA) && (st == OMNI_LMK_REC_PROCEED)) {                                            // | || [B.3.2] RE_NC   ||
      st = OMNI_LMK_REC_AWAIT;                                                                                       // | || [B.3.2] RE_NCA  ||
      err = (uint16_t)OMNI_LMK_REC_ERR_WARM_EMPTY_AWAIT;                                                             // | || [B.3.2] RE_NCE  ||
    }                                                                                                                // | || [B.3.2] RE_ENC  ||
  } else {                                                                                                           // | || [B.3.2] RE_FB   ||
    src = (OMNI_LMK_RECORDER_CFG_INJECTED > 0)                                                                       // | || [B.3.2] RE_FBS  ||
        ? OMNI_LMK_REC_SRC_CONFIG : OMNI_LMK_REC_SRC_FALLBACK;                                                       // | || [B.3.2] RE_FBS2 ||
    st = OMNI_LMK_REC_AWAIT;                                                                                         // | || [B.3.2] RE_FBA  ||
    err = (uint16_t)OMNI_LMK_REC_ERR_WARM_EMPTY_AWAIT;                                                               // | || [B.3.2] RE_FBE  ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] RE_NLE  ||
    return OMNI_LMK_REC_ROLLBACK;                                                                                    // | || [B.3.2] RE_NLR  ||
  }                                                                                                                  // | || [B.3.2] RE_ENL  ||
  *out_cfg = res;                                                                                                    // | || [B.3.2] RE_WC   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.3.2] RE_WS   ||
  if (out_err != OMNI_NULL) { *out_err = err; }                                                                      // | || [B.3.2] RE_WE   ||
  return st;                                                                                                       // ==| || [B.3.2] RE_RET  ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_resolve_cfg_from(                             // | || [B.3.2] FN_RF1  ||
    const omnicode_lmk_recorder_cfg_t *raw_cfg, omnicode_lmk_rec_source_t caller_src,                                // | || [B.3.2] FN_RF2  ||
    omnicode_lmk_recorder_cfg_t *OMNI_RESTRICT out_cfg,                                                              // | || [B.3.2] FN_RF3  ||
    omnicode_lmk_rec_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_RF4  ||
  return omni_lmk_rec_resolve_cfg_err_(                                                                              // | || [B.3.2] RF_RET  ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET2 ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_resolve_cfg(                                  // | || [B.3.2] FN_RS1  ||
    const omnicode_lmk_recorder_cfg_t *raw_cfg, omnicode_lmk_recorder_cfg_t *OMNI_RESTRICT out_cfg,                  // | || [B.3.2] FN_RS2  ||
    omnicode_lmk_rec_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_RS3  ||
  return omni_lmk_rec_resolve_cfg_from(raw_cfg, OMNI_LMK_REC_SRC_DATA, out_cfg, out_src);                          // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_protocol_status(                              // | || [B.3.2] FN_PS1  ||
    const omnicode_lmk_recorder_cfg_t *raw_cfg) OMNI_NOEXCEPT {                                                      // | || [B.3.2] FN_PS2  ||
  omnicode_lmk_recorder_cfg_t out_c = omni_lmk_recorder_default_cfg();                                               // | || [B.3.2] PS_OC   ||
  omnicode_lmk_rec_source_t out_s = OMNI_LMK_REC_SRC_FALLBACK;                                                       // | || [B.3.2] PS_OS   ||
  return omni_lmk_rec_resolve_cfg(raw_cfg, &out_c, &out_s);                                                        // ==| || [B.3.2] PS_RET  ||
}                                                                                                                    // | || [B.3.2] END_PS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Seals every 20-byte boot card into a 32-byte ring slot, freezes the recorder on fatal  : || [B.4] HUMAN     ||
// ||   :   crashes so evidence stays untouched, and scans warm DRAM headerlessly to replay events oldest to newest.    : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure freestanding Y-Space leaf providing 32B FNV-1a32 slots, 64B OMFR   : || [B.4] ENGINE    ||
// ||   :   FNV-1a64 ctrl, freeze-on-halt latch (0x0460), warm recovery gated by topology.h & zero-heap FIFO drain.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | pure_y_space=true                      : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_heap=true | omni_null=true | no_leak=true                                                : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 5 Recorder Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Leaf 5 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]---------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 9 static assertions (32B*16=512B, 64B OMFR), 1 tripwire (modules|fnv) & sec1. | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Frozen append HALT (0x0460), corrupt slot (0x0462), cold AWAIT & void cfg.    | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Live Triad   : 4-Signal Quad triad_gate_core_ & triad_gate provenance enforcement.           | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Append -> fatal freeze -> headerless warm recovery -> FIFO drain & DAR_MAP.   | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Twin-rail macro_clarity(), audit_verdict() & VALID/SOUND Proof Sheet.         | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).          | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (9 Static Pins + 1 Upstream Tripwire) | Z=0 ALWAYS_PASS ]-------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 32B slot (16/512B sector), 64B OMFR ctrl, 8B cfg, 20B card, 256 max & modules|fnv seals.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compile immediately if floppy-sector slot geometry or upstream sealed joints ever drift.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Runs 9 OMNI_STATIC_ASSERT calipers, 1 OMNI_TRIPWIRE & runtime omni_lmk_rec_sec1_always_pass().      | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (32B*16=512B + 64B OMFR + 0x3F) | 0=AWAIT (hold) | -1=ROLLBACK (cfg) | NULL=HALT        | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers, Upstream Sealed-Joint Tripwire & Runtime Section 1 Gate ]--------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_flight_slot_t) == 32U, lmk_rec_sl32, "32B");                                      // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_flight_ring_ctrl_t) == 64U, lmk_rec_ct64, "64B");                                 // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_recorder_cfg_t) == 8U, lmk_rec_cfg8, "8B");                                   // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_recorder_flight_card_t) == 20U, lmk_rec_fc20, "20B");                         // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_flight_slot_t) * 16U == 512U, lmk_rec_sec, "512B");                               // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_LMK_RECORDER_INTERFACE_REV == 5U, lmk_rec_rev5, "Rev 5");                                    // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_LMK_FLIGHT_SLOTS_MAX == 256U, lmk_rec_m256, "256");                                          // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_LMK_REC_LEAF_BIT == 0x20U, lmk_rec_b20, "0x20");                                             // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_LMK_REC_CUMULATIVE_MASK == 0x3FU, lmk_rec_c3f, "0x3F");                                      // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.1.1] SA_10   ||
    (OMNI_LMK_MODULES_SEALED == 1U) && (OMNI_FNV_SEALED == 1U), lmk_rec_up, "up_sealed");                            // | || [A.1.1] SA_10B  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status                                                            // | || [A.1.1] FN_S1   ||
omni_lmk_rec_sec1_always_pass(void) OMNI_NOEXCEPT {                                                                  // | || [A.1.1] FN_S1B  ||
  const bool ok = (sizeof(omnicode_flight_slot_t) == (size_t)OMNI_LMK_FLIGHT_SLOT_BYTES)                             // | || [A.1.1] S1_OK1  ||
      && (sizeof(omnicode_flight_ring_ctrl_t) == (size_t)OMNI_LMK_FLIGHT_CTRL_BYTES)                                 // | || [A.1.1] S1_OK2  ||
      && (OMNI_LMK_MODULES_SEALED == 1U) && (OMNI_FNV_SEALED == 1U);                                                 // | || [A.1.1] S1_OK3  ||
  return ok ? OMNI_LMK_REC_PROCEED : OMNI_LMK_REC_HALT;                                                            // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Frozen Append HALT, Corrupt Slot & Void Cfg) | Z=0 ]----------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes fatal freeze-on-halt latch, frozen append HALT (0x0460), void rev & RING_LOCK disarm.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves fatal crashes lock the flight ring fail-closed so post-mortem evidence cannot be clobbered.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises init_cold, fatal append, post-freeze append rejection & validate_cfg on stack buffers.    | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (all checks ok) | 0=AWAIT (cold) | -1=ROLLBACK (corrupt) | NULL=HALT (frozen/void)      | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Adversarial Freeze-on-Halt, Frozen Append & Void Policy Bench ]------------------------------------ | || [A.2.1] VALID   ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status                                                            // | || [A.2.1] FN_S2   ||
omni_lmk_rec_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                   // | || [A.2.1] FN_S2B  ||
  omnicode_flight_ring_ctrl_t ctrl;                                                                                  // | || [A.2.1] V_CTL   ||
  omnicode_flight_slot_t slots[8];                                                                                   // | || [A.2.1] V_SLT   ||
  uint8_t card[20];                                                                                                  // | || [A.2.1] V_CRD   ||
  omnicode_lmk_recorder_cfg_t bad = omni_lmk_recorder_fallback_cfg();                                                // | || [A.2.1] V_BD    ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] V_ERR   ||
  bool ok;                                                                                                           // | || [A.2.1] V_OK    ||
  omni_zero_bytes(card, sizeof(card));                                                                               // | || [A.2.1] Z_CRD   ||
  card[0] = 0x5AU;                                                                                                   // | || [A.2.1] S_CRD   ||
  ok = (omni_lmk_flight_init_cold(&ctrl, slots, 8U, 0x00100000ULL, 1ULL, 1U, &err)                                   // | || [A.2.1] T_IN    ||
        == OMNI_LMK_REC_PROCEED);                                                                                    // | || [A.2.1] T_IN2   ||
  ok = ok && (omni_lmk_flight_append(                                                                                // | || [A.2.1] T_FR1   ||
                  &ctrl, slots, card, (uint8_t)OMNI_SENTINEL_HALT, 1U, 0x0442U, &err)                                // | || [A.2.1] T_FR1B  ||
              == OMNI_LMK_REC_PROCEED) && (ctrl.frozen_on_halt == 1U);                                               // | || [A.2.1] T_FR2   ||
  ok = ok && (omni_lmk_flight_append(                                                                                // | || [A.2.1] T_FH1   ||
                  &ctrl, slots, card, (uint8_t)OMNI_SENTINEL_PROCEED, 2U, 0U, &err)                                  // | || [A.2.1] T_FH1B  ||
              == OMNI_LMK_REC_HALT) && (err == (uint16_t)OMNI_LMK_REC_ERR_LOCK_OR_FROZEN);                           // | || [A.2.1] T_FH2   ||
  bad.interface_rev = OMNI_LMK_REC_VOID_REV0;                                                                        // | || [A.2.1] B_V0    ||
  ok = ok && (omni_lmk_rec_validate_cfg(&bad, &err) == OMNI_LMK_REC_HALT)                                            // | || [A.2.1] B_V0C   ||
      && (err == (uint16_t)OMNI_LMK_REC_ERR_VOID_REV);                                                               // | || [A.2.1] B_V0E   ||
  bad = omni_lmk_recorder_fallback_cfg();                                                                            // | || [A.2.1] B_LK    ||
  bad.mode_mask = OMNI_LMK_REC_POISON_NO_LOCK;                                                                       // | || [A.2.1] B_LKM   ||
  ok = ok && (omni_lmk_rec_validate_cfg(&bad, &err) == OMNI_LMK_REC_HALT)                                            // | || [A.2.1] B_LKC   ||
      && (err == (uint16_t)OMNI_LMK_REC_ERR_LOCK_OR_FROZEN);                                                         // | || [A.2.1] B_LKE   ||
  return ok ? OMNI_LMK_REC_PROCEED : OMNI_LMK_REC_HALT;                                                            // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live 4-Signal Quad Triad Gate (Single-Pass Core) | Z=0 TRIAD ]---------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over Leaf 5 policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 synthesizes the 20B Flight Card.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before writing caller out_cfg/out_src.        | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (SRC_DATA + 0x0F ok) | 0=AWAIT (fallback/narrow) | -1=ROLLBACK | NULL=HALT              | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_triad_gate_core_(                             // | || [A.3.1] FN_TC1  ||
    const omnicode_lmk_recorder_cfg_t *raw_cfg, omnicode_lmk_rec_source_t caller_src, bool sec2_ok,                  // | || [A.3.1] FN_TC2  ||
    omnicode_lmk_recorder_cfg_t *OMNI_RESTRICT out_cfg,                                                              // | || [A.3.1] FN_TC3  ||
    omnicode_lmk_rec_source_t *OMNI_RESTRICT out_src,                                                                // | || [A.3.1] FN_TC4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TC5  ||
  omnicode_lmk_recorder_cfg_t tmp = omni_lmk_recorder_default_cfg();                                                 // | || [A.3.1] TC_TMP  ||
  omnicode_lmk_rec_source_t src = OMNI_LMK_REC_SRC_FALLBACK;                                                         // | || [A.3.1] TC_SRC  ||
  enum omnicode_lmk_rec_status st;                                                                                   // | || [A.3.1] TC_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TC_S2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_REC_ERR_VOID_REV; }                                    // | || [A.3.1] TC_S2E  ||
    OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_LMK_REC_HALT);                                                                  // | || [A.3.1] TC_S2H  ||
  }                                                                                                                  // | || [A.3.1] TC_ES2  ||
  st = omni_lmk_rec_resolve_cfg_err_(raw_cfg, caller_src, &tmp, &src, out_err);                                      // | || [A.3.1] TC_RS   ||
  OMNI_TRIPWIRE_GATE(st != OMNI_LMK_REC_HALT, OMNI_LMK_REC_HALT);                                                    // | || [A.3.1] TC_HL   ||
  OMNI_THROW_IF(st == OMNI_LMK_REC_ROLLBACK, OMNI_LMK_REC_ROLLBACK);                                                 // | || [A.3.1] TC_RB   ||
  if (out_cfg != OMNI_NULL) { *out_cfg = tmp; }                                                                      // | || [A.3.1] TC_WC   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] TC_WS   ||
  OMNI_CLEAR_IF(st == OMNI_LMK_REC_PROCEED, OMNI_LMK_REC_PROCEED);                                                   // | || [A.3.1] TC_CL   ||
  return OMNI_CATCH_OR(st == OMNI_LMK_REC_PROCEED, OMNI_LMK_REC_PROCEED, OMNI_LMK_REC_AWAIT);                      // ==| || [A.3.1] TC_RET  ||
}                                                                                                                    // | || [A.3.1] END_TC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_triad_gate(                                   // | || [A.3.1] FN_TG   ||
    const omnicode_lmk_recorder_cfg_t *raw_cfg) OMNI_NOEXCEPT {                                                      // | || [A.3.1] ARG_TG  ||
  const bool ok = (omni_lmk_rec_sec1_always_pass() == OMNI_LMK_REC_PROCEED)                                          // | || [A.3.1] TG_OK1  ||
      && (omni_lmk_rec_sec2_never_fail() == OMNI_LMK_REC_PROCEED);                                                   // | || [A.3.1] TG_OK2  ||
  return omni_lmk_rec_triad_gate_core_(                                                                              // | || [A.3.1] TG_GO1  ||
      raw_cfg, OMNI_LMK_REC_SRC_DATA, ok, (omnicode_lmk_recorder_cfg_t *)OMNI_NULL,                                  // | || [A.3.1] TG_GO2  ||
      (omnicode_lmk_rec_source_t *)OMNI_NULL, (uint16_t *)OMNI_NULL);                                              // ==| || [A.3.1] TG_GO3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence (Warm DRAM Recovery + FIFO) & DAR_MAP | Z=0 ]----------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Proves append -> watchdog 0xFC freeze -> headerless warm DRAM scan -> chronological FIFO drain.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 5 cooperates cleanly with topology.h warm-reset gating ahead of handoff.h.            | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs full crash-to-warm-recovery cycle on stack; A.4.2 pins DAR map 0x045F..0x0464.           | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (freeze+warm scan+FIFO ok) | 0=AWAIT (cold) | -1=ROLLBACK (corrupt) | NULL=HALT         | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Watchdog Freeze, Headerless Warm DRAM Scan & FIFO Emergence Probe ]------------------- | || [A.4.1] EDGE    ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status                                                            // | || [A.4.1] FN_EDG  ||
omni_lmk_rec_edge_probe(void) OMNI_NOEXCEPT {                                                                        // | || [A.4.1] FN_EDGB ||
  omnicode_flight_ring_ctrl_t ctrl;                                                                                  // | || [A.4.1] V_CTL   ||
  omnicode_flight_ring_ctrl_t rec;                                                                                   // | || [A.4.1] V_REC   ||
  omnicode_flight_slot_t slots[8];                                                                                   // | || [A.4.1] V_SLT   ||
  omnicode_flight_slot_t fifo[8];                                                                                    // | || [A.4.1] V_FIF   ||
  omnicode_smp_topology_t topo;                                                                                      // | || [A.4.1] V_TOP   ||
  uint8_t card[20];                                                                                                  // | || [A.4.1] V_CRD   ||
  uint16_t drained = 0U;                                                                                             // | || [A.4.1] V_DRN   ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] V_ERR   ||
  bool ok;                                                                                                           // | || [A.4.1] V_OK    ||
  omni_zero_bytes(card, sizeof(card));                                                                               // | || [A.4.1] Z_CRD   ||
  omni_lmk_smp_topology_seed_default(&topo);                                                                         // | || [A.4.1] S_TOP   ||
  topo.reset_cause = (uint8_t)OMNI_LMK_RESET_WATCHDOG_0XFC;                                                          // | || [A.4.1] T_WDG   ||
  topo.dram_preserved_ok = 1U;                                                                                       // | || [A.4.1] T_DRM   ||
  ok = (omni_lmk_flight_init_cold(&ctrl, slots, 8U, 0x00100000ULL, 1ULL, 1U, &err)                                   // | || [A.4.1] E_IN    ||
        == OMNI_LMK_REC_PROCEED);                                                                                    // | || [A.4.1] E_IN2   ||
  card[0] = 0x11U;                                                                                                   // | || [A.4.1] C1      ||
  ok = ok && (omni_lmk_flight_append(                                                                                // | || [A.4.1] E_AP1   ||
                  &ctrl, slots, card, (uint8_t)OMNI_SENTINEL_PROCEED, 1U, 0U, &err)                                  // | || [A.4.1] E_AP1A  ||
              == OMNI_LMK_REC_PROCEED);                                                                              // | || [A.4.1] E_AP1B  ||
  card[0] = 0x22U;                                                                                                   // | || [A.4.1] C2      ||
  ok = ok && (omni_lmk_flight_append(                                                                                // | || [A.4.1] E_AP2   ||
                  &ctrl, slots, card, (uint8_t)OMNI_TRAP_WATCHDOG, 2U, 0x0460U, &err)                                // | || [A.4.1] E_AP2A  ||
              == OMNI_LMK_REC_PROCEED);                                                                              // | || [A.4.1] E_AP2B  ||
  ok = ok && (omni_lmk_flight_recover_warm(&topo, slots, 8U, 0x00100000ULL, 2ULL, &rec, &err)                        // | || [A.4.1] E_RW1   ||
              == OMNI_LMK_REC_PROCEED) && (rec.valid_count == 2U) && (rec.frozen_on_halt == 1U);                     // | || [A.4.1] E_RW2   ||
  ok = ok && (omni_lmk_flight_read_fifo(&rec, slots, fifo, 8U, &drained, &err)                                       // | || [A.4.1] E_FF1   ||
              == OMNI_LMK_REC_PROCEED)                                                                               // | || [A.4.1] E_FF1B  ||
      && (drained == 2U) && (fifo[0].seq_no == 1U) && (fifo[1].seq_no == 2U)                                         // | || [A.4.1] E_FF2   ||
      && (fifo[1].sentinel_byte == (uint8_t)OMNI_TRAP_WATCHDOG);                                                     // | || [A.4.1] E_FF3   ||
  return ok ? OMNI_LMK_REC_PROCEED : OMNI_LMK_REC_HALT;                                                            // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: DAR Fault-Localization Table (0x045F..0x0464) ]---------------------------------------------------- | || [A.4.2] DAR     ||
// || | DAR_MAP 1: sec=A.1 | target=recorder.h:O.3 | res=R20 | code=T0.F4C.RECORDER.VOID_REV | 0xFF                     | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 | target=recorder.h:B.1 | res=R20 | code=T0.F4C.RECORDER.LOCK_OR_FROZEN_HALT_LATCH | 0xF3    | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 | target=recorder.h:B.2 | res=R15 | code=T0.F4C.RECORDER.RING_CAP_OR_SECTOR_BOUNDS | 0xF9    | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 | target=handoff.h      | res=R5  | code=T0.F4C.RECORDER.EMPTY_OR_COLD_AWAIT | 0xF5          | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis & Composite Leaf 5 Arbiter | Z=0 PROOF ]---------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Macro CPI- clarity, composite audit_verdict() & VALID+SOUND Proof Sheet summary.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Meets A.1..A.4 cleanly in O(1) over sealed joints ahead of Block 5 20B Flight Card synthesis.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exports macro_clarity(), audit_verdict() & self_audit() feeding Block 5 C.1 directly.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Macro Clarity, Composite Audit Verdict & Self-Audit Arbiter ]-------------------------------------- | || [A.5.1] PROOF   ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_cpi_signal                                                        // | || [A.5.1] FN_MAC  ||
omni_lmk_rec_macro_clarity(void) OMNI_NOEXCEPT {                                                                     // | || [A.5.1] FN_MAC2 ||
  const enum omnicode_lmk_rec_status g = omni_lmk_rec_t4_meet(                                                       // | || [A.5.1] MC_1    ||
      omni_lmk_rec_sec1_always_pass(),                                                                               // | || [A.5.1] MC_2    ||
      omni_lmk_rec_t4_meet(omni_lmk_rec_sec2_never_fail(), omni_lmk_rec_edge_probe()));                              // | || [A.5.1] MC_3    ||
  if ((g == OMNI_LMK_REC_PROCEED) && (OMNI_LMK_RECORDER_CFG_INJECTED > 0)) {                                         // | || [A.5.1] MC_INJ  ||
    return OMNI_LMK_REC_CPI_CATCH;                                                                                   // | || [A.5.1] MC_INJ2 ||
  }                                                                                                                  // | || [A.5.1] MC_INJ3 ||
  return omni_lmk_rec_si_to_cpi(g);                                                                                // ==| || [A.5.1] MC_RET  ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_audit_verdict(                                // | || [A.5.1] FN_VRD  ||
    const omnicode_lmk_recorder_cfg_t *cfg) OMNI_NOEXCEPT {                                                          // | || [A.5.1] ARG_VRD ||
  const enum omnicode_lmk_rec_status s1 = omni_lmk_rec_sec1_always_pass();                                           // | || [A.5.1] V_S1    ||
  const enum omnicode_lmk_rec_status s2 = omni_lmk_rec_sec2_never_fail();                                            // | || [A.5.1] V_S2    ||
  const enum omnicode_lmk_rec_status s4 = omni_lmk_rec_edge_probe();                                                 // | || [A.5.1] V_S4    ||
  const enum omnicode_lmk_rec_status g = omni_lmk_rec_t4_meet(s1, omni_lmk_rec_t4_meet(s2, s4));                     // | || [A.5.1] V_G     ||
  const enum omnicode_lmk_rec_status s3 = omni_lmk_rec_triad_gate_core_(                                             // | || [A.5.1] V_S3A   ||
      cfg, OMNI_LMK_REC_SRC_DATA, (g >= OMNI_LMK_REC_AWAIT),                                                         // | || [A.5.1] V_S3B   ||
      (omnicode_lmk_recorder_cfg_t *)OMNI_NULL,                                                                      // | || [A.5.1] V_S3B2  ||
      (omnicode_lmk_rec_source_t *)OMNI_NULL, (uint16_t *)OMNI_NULL);                                                // | || [A.5.1] V_S3C   ||
  const enum omnicode_lmk_rec_status m =                                                                             // | || [A.5.1] V_M1    ||
      ((g == OMNI_LMK_REC_PROCEED) && (OMNI_LMK_RECORDER_CFG_INJECTED > 0))                                          // | || [A.5.1] V_M2    ||
      ? OMNI_LMK_REC_AWAIT : g;                                                                                      // | || [A.5.1] V_M2B   ||
  return omni_lmk_rec_t4_meet(m, s3);                                                                              // ==| || [A.5.1] V_RET   ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status                                                            // | || [A.5.1] FN_SA   ||
omni_lmk_rec_self_audit(void) OMNI_NOEXCEPT {                                                                        // | || [A.5.1] FN_SA2  ||
  const omnicode_lmk_recorder_cfg_t d = omni_lmk_recorder_default_cfg();                                             // | || [A.5.1] SA_CF   ||
  return omni_lmk_rec_audit_verdict(&d);                                                                           // ==| || [A.5.1] SA_RET  ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves 16 black-box cards fit cleanly in one 512-byte sector, fatal crashes lock the   : || [A.6] HUMAN     ||
// ||   :   ring against overwrites, and warm-reboot recovery replays saved events in exact chronological order.        : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: 4x4 freestanding bench pinning 9 static asserts, 1 upstream tripwire    : || [A.6] ENGINE    ||
// ||   :   (modules|fnv), freeze-on-halt HALT (0x0460), headerless warm DRAM scan & VALID/SOUND Proof Sheet.           : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_header | role=header_abi | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------------------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY] [EXEC] : 20B Flight Card, Sandwich-Effect omni_lmk_recorder_execute() & is_ready().              | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]     : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail walk.                | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]      : PROOF_CARD, HEADER_ID, SEALED=1 latch & extern "C" closure.                             | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]      : Commit Gate Law (pass_on/rest; zero-mutation fault) & @closing_contract.                | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]     : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key (WEB).                       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] 20B Flight Card, Sandwich-Effect Execution & Readiness Probe | Z=0 PLAY ]----------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, gates execute() via Block 4 & exports omni_lmk_recorder_is_ready().    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x3F passes forward only after freeze-on-halt, warm recovery & FIFO checks clear.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, enforces HALT-over-Null-Sink dominance & emits 20B Flight Card.         | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich Execution & Readiness Probe ]----------------------------- | || [C.1.1] EXEC    ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_rec_flight_card_resolved_(                        // | || [C.1.1] FN_FCR1 ||
    const omnicode_lmk_recorder_cfg_t *cfg, omnicode_lmk_rec_source_t caller_src,                                    // | || [C.1.1] FN_FCR2 ||
    omnicode_lmk_recorder_cfg_t *OMNI_RESTRICT out_res,                                                              // | || [C.1.1] FN_FCR3 ||
    omnicode_lmk_rec_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_FCR4 ||
    omnicode_lmk_recorder_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_FCR5 ||
  omnicode_lmk_recorder_cfg_t res = omni_lmk_recorder_default_cfg();                                                 // | || [C.1.1] RES_CF  ||
  omnicode_lmk_rec_source_t src = OMNI_LMK_REC_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  uint16_t err = 0U;                                                                                                 // | || [C.1.1] RES_ER  ||
  const enum omnicode_lmk_rec_status s1 = omni_lmk_rec_sec1_always_pass();                                           // | || [C.1.1] S1      ||
  const enum omnicode_lmk_rec_status s2 = omni_lmk_rec_sec2_never_fail();                                            // | || [C.1.1] S2      ||
  const enum omnicode_lmk_rec_status s4 = omni_lmk_rec_edge_probe();                                                 // | || [C.1.1] S4      ||
  const enum omnicode_lmk_rec_status g = omni_lmk_rec_t4_meet(s1, omni_lmk_rec_t4_meet(s2, s4));                     // | || [C.1.1] GND     ||
  const enum omnicode_lmk_rec_status s3 = omni_lmk_rec_triad_gate_core_(                                             // | || [C.1.1] S3_1    ||
      cfg, caller_src, (g >= OMNI_LMK_REC_AWAIT), &res, &src, &err);                                                 // | || [C.1.1] S3_2    ||
  const enum omnicode_lmk_rec_cpi_signal mcpi =                                                                      // | || [C.1.1] MC_1    ||
      ((g == OMNI_LMK_REC_PROCEED) && (OMNI_LMK_RECORDER_CFG_INJECTED > 0))                                          // | || [C.1.1] MC_2    ||
      ? OMNI_LMK_REC_CPI_CATCH : omni_lmk_rec_si_to_cpi(g);                                                          // | || [C.1.1] MC_3    ||
  const enum omnicode_lmk_rec_status fin = omni_lmk_rec_t4_meet(omni_lmk_rec_cpi_to_si(mcpi), s3);                   // | || [C.1.1] FIN     ||
  const uint8_t cmt = (fin >= OMNI_LMK_REC_AWAIT) ? 1U : 0U;                                                         // | || [C.1.1] CMT     ||
  const uint8_t btn = (cmt != 0U) ? (uint8_t)OMNI_LMK_REC_CUMULATIVE_MASK : 0U;                                      // | || [C.1.1] BTN     ||
  if (out_card == OMNI_NULL) { return omni_lmk_rec_t4_meet(fin, OMNI_LMK_REC_ROLLBACK); }                            // | || [C.1.1] NUL_C   ||
  if (cmt != 0U) {                                                                                                   // | || [C.1.1] W_OK    ||
    if (out_res != OMNI_NULL) { *out_res = res; }                                                                    // | || [C.1.1] W_CF    ||
    if (out_src != OMNI_NULL) { *out_src = src; }                                                                    // | || [C.1.1] W_SR    ||
  }                                                                                                                  // | || [C.1.1] E_WOK   ||
  out_card->interface_rev = (uint32_t)OMNI_LMK_RECORDER_INTERFACE_REV;                                               // | || [C.1.1] C_RV    ||
  out_card->leaf_bit = (uint16_t)OMNI_LMK_REC_LEAF_BIT;                                                              // | || [C.1.1] C_BT    ||
  out_card->err_code = err;                                                                                          // | || [C.1.1] C_ER    ||
  out_card->mode_mask = res.mode_mask;                                                                               // | || [C.1.1] C_MD    ||
  out_card->source = (uint8_t)src;                                                                                   // | || [C.1.1] C_SR    ||
  out_card->freeze_on_halt = res.freeze_on_halt;                                                                     // | || [C.1.1] C_FZ    ||
  out_card->commit_ok = cmt;                                                                                         // | || [C.1.1] C_CM    ||
  out_card->sec1_verify = (int8_t)s1;                                                                                // | || [C.1.1] C_S1    ||
  out_card->sec2_validate = (int8_t)s2;                                                                              // | || [C.1.1] C_S2    ||
  out_card->sec3_triad = (int8_t)s3;                                                                                 // | || [C.1.1] C_S3    ||
  out_card->sec4_emerge = (int8_t)s4;                                                                                // | || [C.1.1] C_S4    ||
  out_card->macro_cpi = (int8_t)mcpi;                                                                                // | || [C.1.1] C_MC    ||
  out_card->micro_si = (int8_t)s3;                                                                                   // | || [C.1.1] C_MI    ||
  out_card->final_t4 = (int8_t)fin;                                                                                  // | || [C.1.1] C_FN    ||
  out_card->baton_mask = btn;                                                                                        // | || [C.1.1] C_BN    ||
  return fin;                                                                                                      // ==| || [C.1.1] FCR_RET ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_recorder_flight_card_from(                        // | || [C.1.1] FN_FCF1 ||
    const omnicode_lmk_recorder_cfg_t *cfg, omnicode_lmk_rec_source_t caller_src,                                    // | || [C.1.1] FN_FCF2 ||
    omnicode_lmk_recorder_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_FCF3 ||
  return omni_lmk_rec_flight_card_resolved_(                                                                         // | || [C.1.1] FCF_1   ||
      cfg, caller_src, (omnicode_lmk_recorder_cfg_t *)OMNI_NULL,                                                     // | || [C.1.1] FCF_2   ||
      (omnicode_lmk_rec_source_t *)OMNI_NULL, out_card);                                                           // ==| || [C.1.1] FCF_3   ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_recorder_flight_card(                             // | || [C.1.1] FN_FC1  ||
    const omnicode_lmk_recorder_cfg_t *cfg,                                                                          // | || [C.1.1] FN_FC2  ||
    omnicode_lmk_recorder_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_FC3  ||
  return omni_lmk_recorder_flight_card_from(cfg, OMNI_LMK_REC_SRC_DATA, out_card);                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_recorder_execute_from(                            // | || [C.1.1] FN_EF1  ||
    const omnicode_lmk_recorder_cfg_t *cfg, omnicode_lmk_rec_source_t caller_src,                                    // | || [C.1.1] FN_EF2  ||
    omnicode_lmk_recorder_cfg_t *OMNI_RESTRICT out_cfg,                                                              // | || [C.1.1] FN_EF3  ||
    omnicode_lmk_rec_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EF4  ||
    omnicode_lmk_recorder_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_EF5  ||
  omnicode_lmk_recorder_cfg_t res = omni_lmk_recorder_default_cfg();                                                 // | || [C.1.1] EX_CF   ||
  omnicode_lmk_rec_source_t src = OMNI_LMK_REC_SRC_FALLBACK;                                                         // | || [C.1.1] EX_SR   ||
  omnicode_lmk_recorder_flight_card_t card;                                                                          // | || [C.1.1] EX_CD   ||
  const enum omnicode_lmk_rec_status st =                                                                            // | || [C.1.1] EX_ST1  ||
      omni_lmk_rec_flight_card_resolved_(cfg, caller_src, &res, &src, &card);                                        // | || [C.1.1] EX_ST2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NL   ||
    const enum omnicode_lmk_rec_status fin = omni_lmk_rec_t4_meet(st, OMNI_LMK_REC_ROLLBACK);                        // | || [C.1.1] EX_NF   ||
    card.final_t4 = (int8_t)fin;                                                                                     // | || [C.1.1] EX_NC1  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NC2  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NC3  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NC4  ||
    return fin;                                                                                                      // | || [C.1.1] EX_NR   ||
  }                                                                                                                  // | || [C.1.1] EX_ENL  ||
  if (card.commit_ok != 0U) {                                                                                        // | || [C.1.1] EX_CM   ||
    *out_cfg = res;                                                                                                  // | || [C.1.1] EX_WC   ||
    if (out_src != OMNI_NULL) { *out_src = src; }                                                                    // | || [C.1.1] EX_WS   ||
  }                                                                                                                  // | || [C.1.1] EX_ECM  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_WCD  ||
  return st;                                                                                                       // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EF  ||
OMNI_NODISCARD static inline enum omnicode_lmk_rec_status omni_lmk_recorder_execute(                                 // | || [C.1.1] FN_EX1  ||
    const omnicode_lmk_recorder_cfg_t *cfg, omnicode_lmk_recorder_cfg_t *OMNI_RESTRICT out_cfg,                      // | || [C.1.1] FN_EX2  ||
    omnicode_lmk_rec_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EX3  ||
    omnicode_lmk_recorder_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_EX4  ||
  return omni_lmk_recorder_execute_from(cfg, OMNI_LMK_REC_SRC_DATA, out_cfg, out_src, out_card);                   // ==| || [C.1.1] EX_GO   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline bool omni_lmk_recorder_is_ready(void) OMNI_NOEXCEPT {                                   // | || [C.1.1] FN_RDY  ||
  const omnicode_lmk_recorder_cfg_t d = omni_lmk_recorder_default_cfg();                                             // | || [C.1.1] RD_CF   ||
  omnicode_lmk_recorder_flight_card_t c;                                                                             // | || [C.1.1] RD_CD   ||
  return (omni_lmk_recorder_flight_card(&d, &c) >= OMNI_LMK_REC_AWAIT)                                               // | || [C.1.1] RD_OK1  ||
      && (c.commit_ok != 0U) && (c.baton_mask == (uint8_t)OMNI_LMK_REC_CUMULATIVE_MASK);                           // ==| || [C.1.1] RD_OK2  ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 32B slots, freeze & warm scan ok; baton 0x3F )         | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR/CATCH : AWAIT:0 -> cold boot, empty warm DRAM or fallback; 0x0464 )       | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR/THROW : ROLLBACK:-1 -> bad OMFR ctrl, corrupt slot or cfg; 0x0461..63 )   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> append on frozen ring, void rev or lock; 0x045F..0x0460 )  | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail   : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT).       | || [C.2.2] DBL_RL  ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X on faults.     | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & SEALED=1 Latch, and Extern-C Closure | Z=0 RECORD ]--------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 5 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives handoff.h..landmarks.h & ASM TUs verifiable Leaf 5 identity & clean C++ closure.              | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATON=0x3F -> handoff.h                                     | || [C.3.1] PC_BAT  ||
#define OMNI_LMK_RECORDER_HEADER_ID "omnicode.track0.bedrock.landmarks.flight_recorder.h"                            // | || [C.3.1] SEAL_ID ||
#define OMNI_LMK_RECORDER_SEALED OMNI_U_CONST(1)                                                                   // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x3F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving the black-box crash ring locks on fatal traps and  : || [C.5] HUMAN     ||
// ||   :   recovers warm DRAM history oldest-to-newest before passing baton 0x3F upward to landmarks/handoff.h.        : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over modules & fnv sealed joints,   : || [C.5] ENGINE    ||
// ||   :   exporting OMNI_LMK_RECORDER_HEADER_ID/SEALED and closing extern "C" ahead of landmarks/handoff.h.           : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 32B slots, freeze & warm recovery ok, baton 0x3F out.        : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; cold boot, empty warm DRAM or fallback (0x0464).         : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad OMFR ctrl, corrupt slot or cfg (0x0461..0x0463).  : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; append on frozen ring, void rev or RING_LOCK disarm (0x045F..60).: || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 2 Peter 1:9 (open:WEB) [C125.125[000++]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "For he who lacks these things is blind, seeing only what is near, having forgotten the cleansing from      : || [C.5] THIRD_TXT ||
// ||   :    his old sins."                                                                                             : || [C.5] THIRD_TX+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_LANDMARKS_FLIGHT_RECORDER_H */
