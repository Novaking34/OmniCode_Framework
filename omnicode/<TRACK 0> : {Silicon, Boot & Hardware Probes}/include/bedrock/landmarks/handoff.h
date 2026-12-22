// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4C Leaf 6 Boot Handoff    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 64B baton, 256B capsule & CSR @-1/-2/-4/5| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 6 handoff brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/landmarks/handoff.h                | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.landmarks.handoff.h                                                      | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4C Leaf 6 Capstone (64B OMNI05LM Baton, 256B Capsule & CSR Bind ABI)     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_landmarks_leaf_6_capstone                                                | || [M.2] KIND      ||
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
// || | @role          Seal 64B OMNI05LM Batons & 256B Capsules, Atomically Bind CSRs @-1,-2,-4,-5 & Scrub on Abort     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4C Leaf 6 Capstone, Baton 0x40 -> 0x7F, Limb 0x0800)    | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) 64B baton / 256B capsule FNV-1a64 seal & 4-CSR atomic RegBank bind; 512B zero-page pin      | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_landmarks_handoff | asm_safe                                        | || [EXT] FORMAT    ||
// || | @width_ladder  64B OMNI05LM Baton | 256B Capsule | 512B Zero-Page Pin | CSRs @-1,-2,-4,-5 | Scrub on Abort      | || [EXT] LADDER    ||
// || | @envelope      SEAL_LOCK | Limb 0x0800 | BATON=0x40->0x7F | 10-CSR RegBank Coexistence | 0x0465..0x046A         | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:landmarks_handoff subsystems:3 class:c_header floor:4 leaf:6            | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: flight_recorder, chassis/probe, capabilities/probe, registers/bank, isa/syndrome, fnv        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero-page static budget: 256(RegBank) + 64(Bus) + 64(Baton) + 128(BodyCaps) == 512 B exact.   | || [M.6] INVAR 2   ||
// || |                3. Atomic CSR bind writes ONLY @-1,-2,-4,-5 (SUPERVISOR) leaving @-7,-8,-10..-13 untouched.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Chronicles 23:7                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "And the Levites shall compass the king round about, every man with his weapons in his hand; and whosoever" : || [Z:-1] ANCHOR   ||
// ||   :   "else cometh into the house, he shall be put to death: but be ye with the king when he cometh in, and when" : || [Z:-1] ANCHOR+  ||
// ||   :   "he goeth out."                                                                                             : || [Z:-1] ANCHOR++ ||
// ||   : @scripture_web 2 Kings 7:17                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "The king appointed the captain on whose hand he leaned to have the charge of the gate: and the people"     : || [Z:-1] LIGHT    ||
// ||   :   "trod on him in the gate, and he died as the man of God had said, who spoke when the king came down to him.": || [Z:-1] LIGHT+   ||
// ||   : @principle     Seal 64B OMNI05LM batons & 256B capsules, bind CSRs @-1,-2,-4,-5 cleanly & scrub on abort      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:652bb376f4d26e32d0a950fe:de702b36e09bfb7aeced3def66d0ea733bdad544092924fc      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Seals the final boot passport (64-byte baton + 256-byte capsule), loads four control : || [M.8] HUMAN     ||
// ||   :     registers cleanly without touching hardware capability slots, and wipes sensitive memory if boot aborts.  : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Floor 4C Leaf 6 capstone (0x40->0x7F) pinning 64B OMNI05LM baton,     : || [M.8] ENGINE    ||
// ||   :     256B capsule, 512B zero-page static budget, atomic RegBank @-1,-2,-4,-5 bind & volatile abort scrub.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 64B baton, 256B capsule, 512B zero-page pin & 10-CSR RegBank coexistence locked; -> Block 2.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Boot Handoff Intake & 64/256B POD | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4C Leaf 6 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 4C Leaf 6 handoff ABI.  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Cross-Floor Intake Firewall  : Includes flight_recorder, chassis, capabilities, regbank, syndrome.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 64B baton, 256B capsule, 512B budget & 0x0465..0x046A.         | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 4 clamped valves & 64B/256B/8B/20B zero-pad ABI PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience handoff model + verified c_header intake seal.          | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 4C Leaf 6 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Closes the 7-leaf Floor 4C linear DAG cleanly ahead of landmarks.h while anchoring clangd.          | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_LANDMARKS_HANDOFF_H outside !__ASSEMBLER__ for full GAS parity.       | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4C Leaf 6 64B OMNI05LM Baton, 256B Capsule & CSR Bind ABI. */                         // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_LANDMARKS_HANDOFF_H                                                                  // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_LANDMARKS_HANDOFF_H                                                                // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Cross-Floor Intake Firewall (Recorder, Chassis, Caps, RegBank, Syndrome & FNV) | Z=0 ]-----------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls flight_recorder, chassis/probe, capabilities/probe, registers/bank, isa/syndrome & fnv.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Unifies all 4 zero-page structures (512B) & 10-CSR RegBank coexistence with zero downward drift.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe upstream headers outside !__ASSEMBLER__; checks O(1) sealed joints in Block 4.    | || [O.2] DOC_HOW   ||
#include "bedrock/landmarks/flight_recorder.h"                                                                       // | || [O.2] LMK_REC   ||
#include "bedrock/chassis/probe.h"                                                                                   // | || [O.2] CHS_PRB   ||
#include "bedrock/capabilities/probe.h"                                                                              // | || [O.2] CAP_PRB   ||
#include "bedrock/registers/bank.h"                                                                                  // | || [O.2] REG_BNK   ||
#include "bedrock/isa/syndrome.h"                                                                                    // | || [O.2] ISA_SYN   ||
#include "bedrock/integrity/fnv.h"                                                                                   // | || [O.2] INT_FNV   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 64B Baton, 256B Capsule, 512B Pin & 0x0465..0x046A | Z=0 AXIOMS ]----------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 64B baton, 256B capsule, 512B zero-page budget, 4 CSR slots & 0x0465..0x046A.          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees all 4 zero-page structures fit inside 1 floppy sector (512B) with exact CSR ownership.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 6 constants; O.3.2 mirrors enums & fault-probe tokens under !__ASSEMBLER__.| || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Baton/Capsule Geometry, CSRs, Mode & Error Pins ]--------------------  | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 4C Leaf 6 landmarks/handoff ABI interface revision pin (Rev 5). */                        // | || [O.3.1] DOC_LRV ||
#define OMNI_LMK_HANDOFF_INTERFACE_REV OMNI_U_CONST(5)                                                             // ==| || [PIN] LREV=5    ||
#if (OMNI_LANDMARKS_INTERFACE_REV != OMNI_LMK_HANDOFF_INTERFACE_REV)                                                 // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_LMK_HANDOFF_INTERFACE_REV diverged from Rev 5"                                                      // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Immutable 64B baton, 256B capsule & 512B zero-page budget geometry pins. */                               // | || [O.3.1] DOC_GEO ||
#define OMNI_LMK_HANDOFF_BATON_BYTES OMNI_U_CONST(64)                                                              // ==| || [PIN] BTN_64B   ||
#define OMNI_LMK_HANDOFF_CAPSULE_BYTES OMNI_U_CONST(256)                                                           // ==| || [PIN] CAP_256B  ||
#define OMNI_LMK_ZERO_PAGE_BUDGET_BYTES OMNI_U_CONST(512)                                                          // ==| || [PIN] ZPB_512B  ||
#define OMNI_LMK_HANDOFF_MAGIC_BYTES OMNI_U_CONST(8)                                                                 // | || [PIN] MAG_8B    ||
#define OMNI_LMK_CAP_HI16_SHIFT OMNI_U_CONST(48)                                                                     // | || [PIN] HI16_SH   ||
#define OMNI_LMK_SHIELD_WX_SHIFT OMNI_U_CONST(32)                                                                    // | || [PIN] WX_SH32   ||
#define OMNI_LMK_LO32_MASK OMNI_U_CONST(0xFFFFFFFF)                                                                  // | || [PIN] LO32_MK   ||
/** @brief Four architectural RegBank CSR slots owned by landmarks/handoff (@-1,-2,-4,-5). */                        // | || [O.3.1] DOC_CSR ||
#define OMNI_LMK_CSR_GROUND_SLOT (-1)                                                                                // | || [PIN] CSR_M1    ||
#define OMNI_LMK_CSR_DOMAIN_SLOT (-2)                                                                                // | || [PIN] CSR_M2    ||
#define OMNI_LMK_CSR_SYNDROME_SLOT (-4)                                                                              // | || [PIN] CSR_M4    ||
#define OMNI_LMK_CSR_SHIELD_SLOT (-5)                                                                                // | || [PIN] CSR_M5    ||
/** @brief Leaf 6 mode lane bits (0x01 BATON | 0x02 CAPSULE | 0x04 CSR_BIND | 0x08 SEAL_LOCK). */                    // | || [O.3.1] DOC_MOD ||
#define OMNI_LMK_HND_MODE_BATON OMNI_U_CONST(0x01)                                                                   // | || [PIN] M_BTN     ||
#define OMNI_LMK_HND_MODE_CAPSULE OMNI_U_CONST(0x02)                                                                 // | || [PIN] M_CAP     ||
#define OMNI_LMK_HND_MODE_CSR_BIND OMNI_U_CONST(0x04)                                                                // | || [PIN] M_CSR     ||
#define OMNI_LMK_HND_MODE_SEAL_LOCK OMNI_U_CONST(0x08)                                                             // ==| || [PIN] SL_LOCK   ||
#define OMNI_LMK_HND_MODE_ALL OMNI_U_CONST(0x0F)                                                                   // ==| || [PIN] MODE_0F   ||
/** @brief Floor 4C Leaf 6 Capstone DAG bit & cumulative baton mask (0x40 -> 0x7F). */                               // | || [O.3.1] DOC_BT  ||
#define OMNI_LMK_HND_LEAF_BIT OMNI_U_CONST(0x40)                                                                     // | || [PIN] LEAF_40   ||
#define OMNI_LMK_HND_BATON_BIT OMNI_LMK_HND_LEAF_BIT                                                               // ==| || [PIN] BATON_40  ||
#define OMNI_LMK_HND_UPSTREAM_MASK OMNI_U_CONST(0x3F)                                                                // | || [PIN] UP_3F     ||
#define OMNI_LMK_HND_CUMULATIVE_MASK OMNI_U_CONST(0x7F)                                                            // ==| || [PIN] CUMUL_7F  ||
#define OMNI_LMK_HND_BATON_MASK OMNI_LMK_HND_CUMULATIVE_MASK                                                         // | || [PIN] BMASK_7F  ||
/** @brief Exact ABI POD sizes for Leaf 6 policy & card (8B cfg, 20B card). */                                       // | || [O.3.1] DOC_SZ  ||
#define OMNI_LMK_HND_CFG_BYTES OMNI_U_CONST(8)                                                                       // | || [PIN] CFG_8B    ||
#define OMNI_LMK_HND_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                              // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/landmarks/handoff.h (0x0465..0x046A). */                             // | || [O.3.1] DOC_EC  ||
#define OMNI_LMK_HND_ERR_VOID_REV OMNI_U_CONST(0x0465)                                                               // | || [ERR] 0x0465    ||
#define OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP OMNI_U_CONST(0x0466)                                                      // | || [ERR] 0x0466    ||
#define OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE OMNI_U_CONST(0x0467)                                                        // | || [ERR] 0x0467    ||
#define OMNI_LMK_HND_ERR_CSR_PRIV_OR_BIND OMNI_U_CONST(0x0468)                                                       // | || [ERR] 0x0468    ||
#define OMNI_LMK_HND_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0469)                                                           // | || [ERR] 0x0469    ||
#define OMNI_LMK_HND_ERR_SCRUB_AWAIT OMNI_U_CONST(0x046A)                                                            // | || [ERR] 0x046A    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors & Fault-Probe Tokens (!__ASSEMBLER__) ]----------------------------------   | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
enum omnicode_lmk_hnd_axioms {                                                                                       // | || [O.3.2] EN_AX   ||
  OMNI_LMK_HND_AXIOM_REV = 5,       /**< Immutable Rev 5 Leaf 6 ABI pin. */                                          // | || [AX] REV=5      ||
  OMNI_LMK_HND_AXIOM_BATON_B = 64,  /**< Fixed 64B omnicode_handoff_baton_t size. */                                 // | || [AX] BTN=64     ||
  OMNI_LMK_HND_AXIOM_CAPS_B = 256,  /**< Fixed 256B omnicode_boot_handoff_capsule_t size. */                         // | || [AX] CAP=256    ||
  OMNI_LMK_HND_AXIOM_ZPAGE_B = 512, /**< Static zero-page 4-POD sector budget (512B). */                             // | || [AX] ZPB=512    ||
  OMNI_LMK_HND_AXIOM_BATON = 0x7F   /**< Cumulative Floor 4C Leaf 6 baton (0x7F). */                                 // | || [AX] BATON=0X7F ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
#define OMNI_LMK_HND_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                     // | || [PIN] VOID_16   ||
#define OMNI_LMK_HND_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                           // | || [PIN] VOID_0    ||
#define OMNI_LMK_HND_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                    // | || [PIN] NO_LK     ||
#define OMNI_LMK_HND_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                     // | || [PIN] NRW_0B    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 64B/256B/8B/20B Handoff PODs | Z=0 FALLBACK ]------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 4 Leaf 6 valves & defines 64B/256B/8B/20B zero-pad PODs.        | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps strict_fnv1a, scrub_on_abort & strict_csr_bind bound cleanly to bedrock_config.toml.          | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 4 valves; O.4.3 defines provenance, status & fixed-width PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 6 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_LMK_HANDOFF_HAS_GEN_CONFIG 1                                                                            // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_LMK_HANDOFF_HAS_GEN_CONFIG                                                                              // | || [O.4.1] CHK_GEN ||
#define OMNI_LMK_HANDOFF_HAS_GEN_CONFIG 0                                                                            // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_LMK_HANDOFF_DEF_MODE_MASK) && defined(OMNI_LMK_HANDOFF_DEF_MODE_HEX)                               // | || [O.4.1] BR_HEX  ||
#define OMNI_LMK_HANDOFF_DEF_MODE_MASK OMNI_LMK_HANDOFF_DEF_MODE_HEX                                                 // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_LMK_HANDOFF_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                       // | || [O.4.1] CHK_IN1 ||
#define OMNI_LMK_HANDOFF_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_LMK_HANDOFF_DEF_MODE_MASK) || defined(OMNI_LMK_HANDOFF_STRICT_FNV1A)                              // | || [O.4.1] CHK_IN2 ||
#define OMNI_LMK_HANDOFF_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_LMK_HANDOFF_SCRUB_ON_ABORT) || defined(OMNI_LMK_HANDOFF_STRICT_CSR_BIND)                          // | || [O.4.1] CHK_IN3 ||
#define OMNI_LMK_HANDOFF_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_LMK_HANDOFF_CFG_INJECTED 0                                                                              // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Landmarks Handoff Policy Valves & Immutable O.3 Axiom Clamps ]------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_LMK_HANDOFF_DEF_MODE_MASK                                                                               // | || [O.4.2] IF_MOD  ||
#define OMNI_LMK_HANDOFF_DEF_MODE_MASK OMNI_LMK_HND_MODE_ALL                                                         // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_LMK_HANDOFF_STRICT_FNV1A                                                                                // | || [O.4.2] IF_FNV  ||
#define OMNI_LMK_HANDOFF_STRICT_FNV1A OMNI_U_CONST(1)                                                                // | || [DFLT] FNV=1    ||
#endif                                                                                                               // | || [O.4.2] END_FNV ||
#ifndef OMNI_LMK_HANDOFF_SCRUB_ON_ABORT                                                                              // | || [O.4.2] IF_SCR  ||
#define OMNI_LMK_HANDOFF_SCRUB_ON_ABORT OMNI_U_CONST(1)                                                              // | || [DFLT] SCR=1    ||
#endif                                                                                                               // | || [O.4.2] END_SCR ||
#ifndef OMNI_LMK_HANDOFF_STRICT_CSR_BIND                                                                             // | || [O.4.2] IF_CSR  ||
#define OMNI_LMK_HANDOFF_STRICT_CSR_BIND OMNI_U_CONST(1)                                                             // | || [DFLT] CSR=1    ||
#endif                                                                                                               // | || [O.4.2] END_CSR ||
#if (OMNI_LMK_HANDOFF_DEF_MODE_MASK > OMNI_LMK_HND_MODE_ALL)                                                         // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_LMK_HANDOFF_DEF_MODE_MASK breached O.3 ceiling (0x0F)"                                              // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_LMK_HANDOFF_DEF_MODE_MASK & OMNI_LMK_HND_MODE_SEAL_LOCK) == 0U)                                           // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_LMK_HANDOFF_DEF_MODE_MASK disarmed mandatory bit 3 SEAL_LOCK (0x08)"                                // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_LMK_HANDOFF_STRICT_FNV1A > OMNI_U_CONST(1))                                                                // | || [O.4.2] CLM_FNV ||
#error "O.4 OMNI_LMK_HANDOFF_STRICT_FNV1A must be 0 or 1"                                                            // | || [O.4.2] ERR_FNV ||
#endif                                                                                                               // | || [O.4.2] END_CFV ||
#if (OMNI_LMK_HANDOFF_SCRUB_ON_ABORT > OMNI_U_CONST(1))                                                              // | || [O.4.2] CLM_SCR ||
#error "O.4 OMNI_LMK_HANDOFF_SCRUB_ON_ABORT must be 0 or 1"                                                          // | || [O.4.2] ERR_SCR ||
#endif                                                                                                               // | || [O.4.2] END_CSC ||
#if (OMNI_LMK_HANDOFF_STRICT_CSR_BIND > OMNI_U_CONST(1))                                                             // | || [O.4.2] CLM_CSR ||
#error "O.4 OMNI_LMK_HANDOFF_STRICT_CSR_BIND must be 0 or 1"                                                         // | || [O.4.2] ERR_CSR ||
#endif                                                                                                               // | || [O.4.2] END_CCS ||
// || | ---[ O.4.3: Twin-Rail Enums & Portable Zero-Pad 64B/256B/8B/20B Handoff PODs ]--------------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
typedef enum omnicode_lmk_hnd_source OMNI_ENUM_U32 {                                                                 // | || [O.4.3] EN_SRC  ||
  OMNI_LMK_HND_SRC_FALLBACK = 0,   /**< Pure O.4.2 survival fallback (0:AWAIT). */                                   // | || [O.4.3] SRC_FLB ||
  OMNI_LMK_HND_SRC_CONFIG = 1,     /**< Config bit: header/-D or config/ (0:AWAIT). */                               // | || [O.4.3] SRC_CFG ||
  OMNI_LMK_HND_SRC_DATA = 2,       /**< Data bit: caller or data/abi/ payload. */                                    // | || [O.4.3] SRC_DAT ||
  OMNI_LMK_HND_SRC_CONFIG_DATA = 3 /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                   // | || [O.4.3] SRC_CFD ||
} omnicode_lmk_hnd_source_t;                                                                                         // | || [O.4.3] END_SRC ||
#define OMNI_LMK_HANDOFF_SRC_CONFIG_DATA OMNI_LMK_HND_SRC_CONFIG_DATA                                                // | || [O.4.3] ALS_CFD ||
typedef enum omnicode_lmk_hnd_status {                                                                               // | || [O.4.3] EN_ST   ||
  OMNI_LMK_HND_PROCEED = 1,   /**< +1:PROCEED: 64B baton, 256B capsule & CSR bind ok. */                             // | || [+1] PROCEED    ||
  OMNI_LMK_HND_AWAIT = 0,     /**< 0:AWAIT: Abort scrub, fallback or narrowed mode (0x046A). */                      // | || [0] AWAIT       ||
  OMNI_LMK_HND_ROLLBACK = -1, /**< -1:ROLLBACK: Bad seal, capsule, CSR priv or cfg (67..69). */                      // | || [-1] ROLLBACK   ||
  OMNI_LMK_HND_HALT = -2      /**< NULL:HALT (-2): Dirty cap hi16, zero-page, void or lock. */                       // | || [NULL] HALT     ||
} omnicode_lmk_hnd_status_t;                                                                                         // | || [O.4.3] END_ST  ||
typedef enum omnicode_lmk_hnd_cpi_signal {                                                                           // | || [O.4.3] EN_CPI  ||
  OMNI_LMK_HND_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed 64B/256B handoff & CSR ground. */                         // | || [+1] CPI_CLEAR  ||
  OMNI_LMK_HND_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on abort scrub or fallback. */                           // | || [0] CPI_CATCH   ||
  OMNI_LMK_HND_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on seal/capsule/CSR/cfg fault. */                        // | || [-1] CPI_THROW  ||
  OMNI_LMK_HND_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed breaker on dirty cap/void. */                        // | || [NULL] CPI_TRIP ||
} omnicode_lmk_hnd_cpi_signal_t;                                                                                     // | || [O.4.3] END_CPI ||
/** @brief Portable 64B "OMNI05LM" Handoff Baton POD (1 cacheline: 8+12+2+1+1+8*5 == 64B). */                        // | || [O.4.3] DOC_BTN ||
typedef struct omnicode_handoff_baton {                                                                              // | || [O.4.3] STR_BTN ||
  uint8_t magic[OMNI_LMK_HANDOFF_MAGIC_BYTES]; /**< ASCII magic "OMNI05LM" (bytes 0..7). */                          // | || [POD] BT_MAG    ||
  omnicode_chassis_probe_t chassis;            /**< 12B Floor 1 ChassisProbe (bytes 8..19). */                       // | || [POD] BT_CHS    ||
  uint16_t interface_rev;                      /**< ABI revision pinned to 5 (bytes 20..21). */                      // | || [POD] BT_REV    ||
  uint8_t boot_proto;                          /**< omnicode_lmk_boot_proto_t 0..7 (byte 22). */                     // | || [POD] BT_PRT    ||
  uint8_t handoff_flags;                       /**< Handoff flags (byte 23). */                                      // | || [POD] BT_FLG    ||
  uint64_t capability_mask64;                  /**< Clean 48b mask (hi16==0, bytes 24..31). */                       // | || [POD] BT_CAP    ||
  omnicode_phys_addr_t flight_ring_base;       /**< 512B-aligned Flight Ring base (32..39). */                       // | || [POD] BT_RNG    ||
  omnicode_phys_addr_t arena_base;             /**< Stage-2 Arena physical base (40..47). */                         // | || [POD] BT_ARN    ||
  uint64_t arena_len;                          /**< Stage-2 Arena byte length (48..55). */                           // | || [POD] BT_ALN    ||
  uint64_t fnv1a64_seal;                       /**< Sealed FNV-1a64 over bytes 0..55 (56..63). */                    // | || [POD] BT_FNV    ||
} omnicode_handoff_baton_t;                                                                                        // ==| || [POD] END_BTN   ||
/** @brief Portable 256B Boot Handoff Capsule POD (64+144+8*4+2+6*1+8 == 256B, 0 pad). */                            // | || [O.4.3] DOC_CAP ||
typedef struct omnicode_boot_handoff_capsule {                                                                       // | || [O.4.3] STR_CAP ||
  omnicode_handoff_baton_t baton; /**< 64B baton (bytes 0..63). */                                                   // | || [POD] CP_BTN    ||
  /** @brief Six canonical 24B W^X memory regions (bytes 64..207). */                                                // | || [POD] DOC_REG   ||
  omnicode_landmark_span_t regions[OMNI_LMK_REGION_KIND_COUNT];                                                      // | || [POD] CP_REG    ||
  omnicode_phys_addr_t capsule_domain_phys; /**< CSR @-2 domain base (208..215). */                                  // | || [POD] CP_DOM    ||
  omnicode_phys_addr_t vx02_rom_phys;       /**< VX02 ROM phys (216..223). */                                        // | || [POD] CP_VX2    ||
  omnicode_phys_addr_t firmware_root_phys;  /**< RSDP/FDT/UEFI root (224..231). */                                   // | || [POD] CP_FRM    ||
  uint64_t trap_syndrome64;                 /**< CSR @-4 syndrome64 (232..239). */                                   // | || [POD] CP_SYN    ||
  uint16_t online_cpus;                     /**< Online CPUs [1..256] (240..241). */                                 // | || [POD] CP_CPU    ||
  uint8_t numa_nodes;                       /**< NUMA nodes [1..8] (byte 242). */                                    // | || [POD] CP_NUM    ||
  uint8_t reset_cause;                      /**< Reset cause 0..5 (byte 243). */                                     // | || [POD] CP_RST    ||
  uint8_t module_count;                     /**< Boot modules 0..16 (byte 244). */                                   // | || [POD] CP_MOD    ||
  uint8_t active_landmarks_mask;            /**< Active mask 0x00..0x7F (byte 245). */                               // | || [POD] CP_MSK    ||
  uint8_t wx_fence_mask;                    /**< Active W^X fence bitmask (byte 246). */                             // | || [POD] CP_WXF    ||
  uint8_t reserved_pad;                     /**< Explicit zero pad byte (byte 247). */                               // | || [POD] CP_PAD    ||
  uint64_t capsule_fnv1a64;                 /**< Sealed FNV-1a64 over 0..247 (248..255). */                          // | || [POD] CP_FNV    ||
} omnicode_boot_handoff_capsule_t;                                                                                 // ==| || [POD] END_CAP   ||
/** @brief 64B-aligned 512B Zero-Page Sector (256B RegBank+64B Baton+64B Bus+128B Caps). */                          // | || [O.4.3] DOC_ZPS ||
typedef struct omnicode_zero_page_sector {                                                                           // | || [O.4.3] STR_ZPS ||
  OMNI_CACHELINE_ALIGNED omnicode_aligned_regbank_t regbank; /**< 256B RegBank (0..255). */                          // | || [POD] ZP_RB     ||
  omnicode_handoff_baton_t baton;       /**< 64B sealed OMNI05LM baton (bytes 256..319). */                          // | || [POD] ZP_BT     ||
  omnicode_hal_bus_descriptor_t hal_bus;/**< 64B HalBusDescriptor POD (bytes 320..383). */                           // | || [POD] ZP_BS     ||
  omnicode_body_capabilities_t body_caps;/**< 128B BodyCapabilities POD (bytes 384..511). */                         // | || [POD] ZP_CP     ||
} omnicode_zero_page_sector_t;                                                                                     // ==| || [POD] END_ZPS   ||
/** @brief Stack-only 8B POD Leaf 6 handoff policy card (2B align, 0 pad). */                                        // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_lmk_handoff_cfg {                                                                            // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;  /**< Expected ABI revision pinned to 5 (bytes 0..1). */                                   // | || [POD] CF_REV    ||
  uint8_t mode_mask;       /**< Active Leaf 6 mode bits (0x08..0x0F, byte 2). */                                     // | || [POD] CF_MOD    ||
  uint8_t strict_fnv1a;    /**< Require FNV-1a64 seals on baton & capsule (0/1, byte 3). */                          // | || [POD] CF_FNV    ||
  uint8_t scrub_on_abort;  /**< Volatile zero-scrub on abort (0/1, byte 4). */                                       // | || [POD] CF_SCR    ||
  uint8_t strict_csr_bind; /**< Enforce SUPERVISOR & @-4 unpack on bind (0/1, byte 5). */                            // | || [POD] CF_CSR    ||
  uint16_t pad16;          /**< Explicit zero pad bytes (bytes 6..7). */                                             // | || [POD] CF_PAD    ||
} omnicode_lmk_handoff_cfg_t;                                                                                      // ==| || [POD] END_CFG   ||
/** @brief Fixed 20B Leaf 6 Flight Card POD (4B align, 0 pad). */                                                    // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_lmk_handoff_flight_card {                                                                    // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Verified Rev 5 ABI pin (bytes 0..3). */                                               // | || [POD] FC_REV    ||
  uint16_t leaf_bit;      /**< Leaf 6 bit 0x40 (bytes 4..5). */                                                      // | || [POD] FC_BIT    ||
  uint16_t err_code;      /**< Last Rank-0 code 0 or 0x0465..0x046A (bytes 6..7). */                                 // | || [POD] FC_ERR    ||
  uint8_t mode_mask;      /**< Resolved mode mask (byte 8). */                                                       // | || [POD] FC_MOD    ||
  uint8_t source;         /**< Resolved 2-bit provenance (byte 9). */                                                // | || [POD] FC_SRC    ||
  uint8_t strict_csr;     /**< Resolved strict CSR bind latch (byte 10). */                                          // | || [POD] FC_CSR    ||
  uint8_t commit_ok;      /**< 1 on commit/rest, 0 on refusal (byte 11). */                                          // | || [POD] FC_CMT    ||
  int8_t sec1_verify;     /**< Section 1 Always Pass verdict (byte 12). */                                           // | || [POD] FC_S1     ||
  int8_t sec2_validate;   /**< Section 2 Never Fail verdict (byte 13). */                                            // | || [POD] FC_S2     ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate verdict (byte 14). */                                            // | || [POD] FC_S3     ||
  int8_t sec4_emerge;     /**< Section 4 Emergence verdict (byte 15). */                                             // | || [POD] FC_S4     ||
  int8_t macro_cpi;       /**< Macro CPI- clarity rail (byte 16). */                                                 // | || [POD] FC_MAC    ||
  int8_t micro_si;        /**< Micro -SI control rail (byte 17). */                                                  // | || [POD] FC_MIC    ||
  int8_t final_t4;        /**< Composite T4 verdict (byte 18). */                                                    // | || [POD] FC_FIN    ||
  uint8_t baton_mask;     /**< Passed baton 0x7F on commit, else 0x00 (byte 19). */                                  // | || [POD] FC_BTN    ||
} omnicode_lmk_handoff_flight_card_t;                                                                              // ==| || [POD] END_FC    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Combines hardware identity, capability rights, W^X memory rooms, and crash-ring        : || [O.5] HUMAN     ||
// ||   :   coordinates into one sealed 256-byte boot handoff capsule that loads control registers safely or scrubs.    : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pins 64B OMNI05LM baton, 256B capsule, 512B static zero-page budget,    : || [O.5] ENGINE    ||
// ||   :   HALT-over-NULL dirty hi16 cap check, atomic RegBank @-1,-2,-4,-5 bind & volatile abort zero-scrub.          : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 6 Handoff axioms, clamps & 64B/256B/8B/20B PODs settled; yielding across OPENING --> BODY to B.1..B.3.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Baton/Capsule Seal, CSR Bind & Abort Scrub| [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Baton, Capsule & Scrub | [B.2] Atomic RegBank Bind | [B.3] Policy | [B.4] WHY   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Handoff Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 MAP ]-----------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Baton/Capsule & Scrub : baton_seal/verify, capsule_seal/verify & volatile scrub_on_abort.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Atomic CSR Binding    : bind_regbank & bind_aligned_regbank (@-1,-2,-4,-5; leaves @-7..-13). | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Policy & Twin-Rail    : Default/fallback cfg, Null-Sink-Dominant resolver & CPI<->SI maps.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract   : Pure Y-Space leaf contract yielding cleanly to Block 4 QA bench.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] 64B Baton Seal/Verify, 256B Capsule Seal/Verify & Volatile Abort Scrub | Z=0 SEAL ]-----------+ || [B.1] SEAL      ||
// || | DOC: WHAT - Seals/verifies 64B OMNI05LM batons & 256B capsules with FNV-1a64 and scrubs capsules on abort.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Dirty hi16 capability masks trip HALT (0x0466) before NULL-sink checks; abort scrubs leave 0 bytes. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 defines canonical LE FNV-1a64 helpers, baton/capsule seal/verify & scrub_on_abort().          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Canonical FNV-1a64 Digests, 64B Baton, 256B Capsule & Abort Scrub ]-------------------------------- | || [B.1.1] SEAL_FN ||
/** @brief Internal canonical LE FNV-1a64 over bytes 0..55 of 64B omnicode_handoff_baton_t. */                       // | || [B.1.1] DOC_BD  ||
OMNI_NODISCARD static inline uint64_t omni_lmk_handoff_baton_digest_(                                                // | || [B.1.1] FN_BD1  ||
    const omnicode_handoff_baton_t *b) OMNI_NOEXCEPT {                                                               // | || [B.1.1] FN_BD2  ||
  uint64_t h = omni_fnv1a64_init();                                                                                  // | || [B.1.1] BD_H    ||
  h = omni_fnv1a64_update(h, b->magic, (size_t)OMNI_LMK_HANDOFF_MAGIC_BYTES);                                        // | || [B.1.1] BD_MG   ||
  h = omni_fnv1a64_u8(h, b->chassis.arch_id);                                                                        // | || [B.1.1] BD_C0   ||
  h = omni_fnv1a64_u8(h, b->chassis.plat_id);                                                                        // | || [B.1.1] BD_C1   ||
  h = omni_fnv1a64_u8(h, b->chassis.ptr_bits);                                                                       // | || [B.1.1] BD_C2   ||
  h = omni_fnv1a64_u8(h, b->chassis.endian_little);                                                                  // | || [B.1.1] BD_C3   ||
  h = omni_fnv1a64_u8(h, b->chassis.c_std_tier);                                                                     // | || [B.1.1] BD_C4   ||
  h = omni_fnv1a64_u8(h, b->chassis.cxx_std_tier);                                                                   // | || [B.1.1] BD_C5   ||
  h = omni_fnv1a64_u8(h, b->chassis.hosted_env);                                                                     // | || [B.1.1] BD_C6   ||
  h = omni_fnv1a64_u8(h, b->chassis.default_tier);                                                                   // | || [B.1.1] BD_C7   ||
  h = omni_fnv1a64_u16_le(h, b->chassis.view_cols_min);                                                              // | || [B.1.1] BD_C8   ||
  h = omni_fnv1a64_u16_le(h, b->chassis.view_cols_max);                                                              // | || [B.1.1] BD_C9   ||
  h = omni_fnv1a64_u16_le(h, b->interface_rev);                                                                      // | || [B.1.1] BD_RV   ||
  h = omni_fnv1a64_u8(h, b->boot_proto);                                                                             // | || [B.1.1] BD_PR   ||
  h = omni_fnv1a64_u8(h, b->handoff_flags);                                                                          // | || [B.1.1] BD_FL   ||
  h = omni_fnv1a64_u64_le(h, b->capability_mask64);                                                                  // | || [B.1.1] BD_CP   ||
  h = omni_fnv1a64_u64_le(h, b->flight_ring_base);                                                                   // | || [B.1.1] BD_RN   ||
  h = omni_fnv1a64_u64_le(h, b->arena_base);                                                                         // | || [B.1.1] BD_AR   ||
  h = omni_fnv1a64_u64_le(h, b->arena_len);                                                                          // | || [B.1.1] BD_AL   ||
  return h;                                                                                                        // ==| || [B.1.1] BD_RET  ||
}                                                                                                                    // | || [B.1.1] END_BD  ||
/** @brief Internal canonical LE FNV-1a64 over bytes 0..247 of 256B boot handoff capsule. */                         // | || [B.1.1] DOC_CD  ||
OMNI_NODISCARD static inline uint64_t omni_lmk_handoff_capsule_digest_(                                              // | || [B.1.1] FN_CD1  ||
    const omnicode_boot_handoff_capsule_t *c) OMNI_NOEXCEPT {                                                        // | || [B.1.1] FN_CD2  ||
  uint64_t h = omni_fnv1a64_u64_le(                                                                                  // | || [B.1.1] CD_H0   ||
      omni_lmk_handoff_baton_digest_(&c->baton), c->baton.fnv1a64_seal);                                             // | || [B.1.1] CD_H0B  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] CD_I    ||
  for (i = 0U; i < (size_t)OMNI_LMK_REGION_KIND_COUNT; ++i) {                                                        // | || [B.1.1] CD_LP   ||
    h = omni_fnv1a64_u64_le(h, c->regions[i].base_phys);                                                             // | || [B.1.1] CD_R0   ||
    h = omni_fnv1a64_u64_le(h, c->regions[i].byte_len);                                                              // | || [B.1.1] CD_R1   ||
    h = omni_fnv1a64_u32_le(h, c->regions[i].align_bytes);                                                           // | || [B.1.1] CD_R2   ||
    h = omni_fnv1a64_u8(h, c->regions[i].region_code);                                                               // | || [B.1.1] CD_R3   ||
    h = omni_fnv1a64_u8(h, c->regions[i].perm_mask);                                                                 // | || [B.1.1] CD_R4   ||
    h = omni_fnv1a64_u8(h, c->regions[i].cache_class);                                                               // | || [B.1.1] CD_R5   ||
    h = omni_fnv1a64_u8(h, c->regions[i].flags);                                                                     // | || [B.1.1] CD_R6   ||
  }                                                                                                                  // | || [B.1.1] CD_ELP  ||
  h = omni_fnv1a64_u64_le(h, c->capsule_domain_phys);                                                                // | || [B.1.1] CD_DM   ||
  h = omni_fnv1a64_u64_le(h, c->vx02_rom_phys);                                                                      // | || [B.1.1] CD_VX   ||
  h = omni_fnv1a64_u64_le(h, c->firmware_root_phys);                                                                 // | || [B.1.1] CD_FR   ||
  h = omni_fnv1a64_u64_le(h, c->trap_syndrome64);                                                                    // | || [B.1.1] CD_SY   ||
  h = omni_fnv1a64_u16_le(h, c->online_cpus);                                                                        // | || [B.1.1] CD_CP   ||
  h = omni_fnv1a64_u8(h, c->numa_nodes);                                                                             // | || [B.1.1] CD_NM   ||
  h = omni_fnv1a64_u8(h, c->reset_cause);                                                                            // | || [B.1.1] CD_RS   ||
  h = omni_fnv1a64_u8(h, c->module_count);                                                                           // | || [B.1.1] CD_MD   ||
  h = omni_fnv1a64_u8(h, c->active_landmarks_mask);                                                                  // | || [B.1.1] CD_MS   ||
  h = omni_fnv1a64_u8(h, c->wx_fence_mask);                                                                          // | || [B.1.1] CD_WX   ||
  h = omni_fnv1a64_u8(h, c->reserved_pad);                                                                           // | || [B.1.1] CD_PD   ||
  return h;                                                                                                        // ==| || [B.1.1] CD_RET  ||
}                                                                                                                    // | || [B.1.1] END_CD  ||
/** @brief Seal 64B "OMNI05LM" baton from BodyCapabilities (dirty hi16 -> HALT before NULL sink). */                 // | || [B.1.1] DOC_BS  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_baton_seal(                               // | || [B.1.1] FN_BS1  ||
    const omnicode_body_capabilities_t *body, uint8_t boot_proto, uint8_t handoff_flags,                             // | || [B.1.1] FN_BS2  ||
    omnicode_phys_addr_t flight_ring_base, omnicode_phys_addr_t arena_base, uint64_t arena_len,                      // | || [B.1.1] FN_BS3  ||
    omnicode_handoff_baton_t *OMNI_RESTRICT out_baton,                                                               // | || [B.1.1] FN_BS4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_BS5  ||
  uint64_t cap_w64 = 0ULL;                                                                                           // | || [B.1.1] BS_W64  ||
  uint64_t end_phys = 0ULL;                                                                                          // | || [B.1.1] BS_END  ||
  uint16_t terr = 0U;                                                                                                // | || [B.1.1] BS_TER  ||
  enum omnicode_cap_probe_status cst;                                                                                // | || [B.1.1] BS_CST  ||
  omnicode_handoff_baton_t tmp;                                                                                      // | || [B.1.1] BS_TMP  ||
  static const uint8_t mag[OMNI_LMK_HANDOFF_MAGIC_BYTES] = {'O', 'M', 'N', 'I', '0', '5', 'L', 'M'};                 // | || [B.1.1] BS_MAG  ||
  size_t mi = 0U;                                                                                                    // | || [B.1.1] BS_MI   ||
  cst = omni_cap_probe_export_handoff_word64(body, &cap_w64);                                                        // | || [B.1.1] BS_EXP  ||
  if (cst == OMNI_CAP_PROBE_HALT) {                                                                                  // | || [B.1.1] BS_HLT  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP; }                           // | || [B.1.1] BS_HLE  ||
    return OMNI_LMK_HND_HALT;                                                                                        // | || [B.1.1] BS_HLR  ||
  }                                                                                                                  // | || [B.1.1] BS_EHL  ||
  if ((flight_ring_base < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)                                                  // | || [B.1.1] BS_ZP1  ||
      || (arena_base < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)) {                                                  // | || [B.1.1] BS_ZP2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP; }                           // | || [B.1.1] BS_ZPE  ||
    return OMNI_LMK_HND_HALT;                                                                                        // | || [B.1.1] BS_ZPH  ||
  }                                                                                                                  // | || [B.1.1] BS_EZP  ||
  if ((cst < OMNI_CAP_PROBE_AWAIT) || (out_baton == OMNI_NULL)                                                       // | || [B.1.1] BS_B1   ||
      || !omni_lmk_boot_proto_is_valid(boot_proto)                                                                   // | || [B.1.1] BS_B2   ||
      || !omni_is_aligned_u64(flight_ring_base, (uint64_t)OMNI_LMK_SECTOR_ALIGN_BYTES)                               // | || [B.1.1] BS_B3   ||
      || (omni_lmk_range_end_checked(arena_base, arena_len, &end_phys, &terr)                                        // | || [B.1.1] BS_B4   ||
          != OMNI_LMK_TYPES_PROCEED)) {                                                                              // | || [B.1.1] BS_B4B  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                             // | || [B.1.1] BS_BE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.1.1] BS_BR   ||
  }                                                                                                                  // | || [B.1.1] BS_EB   ||
  omni_zero_bytes((uint8_t *)(void *)&tmp, sizeof(tmp));                                                             // | || [B.1.1] BS_ZRO  ||
  for (mi = 0U; mi < (size_t)OMNI_LMK_HANDOFF_MAGIC_BYTES; ++mi) { tmp.magic[mi] = mag[mi]; }                        // | || [B.1.1] BS_M0   ||
  tmp.chassis = body->chassis;                                                                                       // | || [B.1.1] BS_CH   ||
  tmp.interface_rev = (uint16_t)OMNI_LMK_HANDOFF_INTERFACE_REV;                                                      // | || [B.1.1] BS_RV   ||
  tmp.boot_proto = boot_proto;                                                                                       // | || [B.1.1] BS_PR   ||
  tmp.handoff_flags = handoff_flags;                                                                                 // | || [B.1.1] BS_FL   ||
  tmp.capability_mask64 = cap_w64;                                                                                   // | || [B.1.1] BS_CP   ||
  tmp.flight_ring_base = flight_ring_base;                                                                           // | || [B.1.1] BS_RN   ||
  tmp.arena_base = arena_base;                                                                                       // | || [B.1.1] BS_AR   ||
  tmp.arena_len = arena_len;                                                                                         // | || [B.1.1] BS_AL   ||
  tmp.fnv1a64_seal = omni_lmk_handoff_baton_digest_(&tmp);                                                           // | || [B.1.1] BS_FN   ||
  *out_baton = tmp;                                                                                                  // | || [B.1.1] BS_WR   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] BS_E0   ||
  return OMNI_LMK_HND_PROCEED;                                                                                     // ==| || [B.1.1] BS_OK   ||
}                                                                                                                    // | || [B.1.1] END_BS  ||
/** @brief Verify 64B "OMNI05LM" baton magic, clean hi16, zero-page bounds & FNV-1a64 seal. */                       // | || [B.1.1] DOC_BV  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_baton_verify(                             // | || [B.1.1] FN_BV1  ||
    const omnicode_handoff_baton_t *baton, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                          // | || [B.1.1] FN_BV2  ||
  const uint8_t mag[OMNI_LMK_HANDOFF_MAGIC_BYTES] = {'O', 'M', 'N', 'I', '0', '5', 'L', 'M'};                        // | || [B.1.1] BV_MG   ||
  uint64_t end_phys = 0ULL;                                                                                          // | || [B.1.1] BV_END  ||
  uint16_t terr = 0U;                                                                                                // | || [B.1.1] BV_TER  ||
  if (baton == OMNI_NULL) {                                                                                          // | || [B.1.1] BV_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                             // | || [B.1.1] BV_NE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.1.1] BV_NR   ||
  }                                                                                                                  // | || [B.1.1] BV_ENL  ||
  if ((baton->interface_rev == OMNI_LMK_HND_VOID_REV0)                                                               // | || [B.1.1] BV_V1   ||
      || (baton->interface_rev == OMNI_LMK_HND_VOID_REV16)) {                                                        // | || [B.1.1] BV_V2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_VOID_REV; }                                    // | || [B.1.1] BV_VE   ||
    return OMNI_LMK_HND_HALT;                                                                                        // | || [B.1.1] BV_VH   ||
  }                                                                                                                  // | || [B.1.1] BV_EV   ||
  if (((baton->capability_mask64 >> (unsigned int)OMNI_LMK_CAP_HI16_SHIFT) != 0ULL)                                  // | || [B.1.1] BV_H1   ||
      || (baton->flight_ring_base < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)                                        // | || [B.1.1] BV_H2   ||
      || (baton->arena_base < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES)) {                                           // | || [B.1.1] BV_H3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP; }                           // | || [B.1.1] BV_HE   ||
    return OMNI_LMK_HND_HALT;                                                                                        // | || [B.1.1] BV_HH   ||
  }                                                                                                                  // | || [B.1.1] BV_EH   ||
  if (!omni_ct_bytes_eq(baton->magic, mag, (size_t)OMNI_LMK_HANDOFF_MAGIC_BYTES)                                     // | || [B.1.1] BV_B1   ||
      || (baton->interface_rev != (uint16_t)OMNI_LMK_HANDOFF_INTERFACE_REV)                                          // | || [B.1.1] BV_B2   ||
      || !omni_lmk_boot_proto_is_valid(baton->boot_proto)                                                            // | || [B.1.1] BV_B3   ||
      || !omni_is_aligned_u64(baton->flight_ring_base, (uint64_t)OMNI_LMK_SECTOR_ALIGN_BYTES)                        // | || [B.1.1] BV_B4   ||
      || (omni_lmk_range_end_checked(baton->arena_base, baton->arena_len, &end_phys, &terr)                          // | || [B.1.1] BV_B5   ||
          != OMNI_LMK_TYPES_PROCEED)                                                                                 // | || [B.1.1] BV_B5B  ||
      || (baton->fnv1a64_seal != omni_lmk_handoff_baton_digest_(baton))) {                                           // | || [B.1.1] BV_B6   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                             // | || [B.1.1] BV_BE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.1.1] BV_BR   ||
  }                                                                                                                  // | || [B.1.1] BV_EB   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] BV_E0   ||
  return OMNI_LMK_HND_PROCEED;                                                                                     // ==| || [B.1.1] BV_OK   ||
}                                                                                                                    // | || [B.1.1] END_BV  ||
/** @brief Internal structural check of 256B boot handoff capsule prior to digest compare/seal. */                   // | || [B.1.1] DOC_CK  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_capsule_check_(                           // | || [B.1.1] FN_CK1  ||
    const omnicode_boot_handoff_capsule_t *cap, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                     // | || [B.1.1] FN_CK2  ||
  enum omnicode_lmk_hnd_status bst;                                                                                  // | || [B.1.1] CK_BS   ||
  enum omnicode_lmk_addr_status rst;                                                                                 // | || [B.1.1] CK_RS   ||
  uint16_t sub_err = 0U;                                                                                             // | || [B.1.1] CK_SE   ||
  if (cap == OMNI_NULL) {                                                                                            // | || [B.1.1] CK_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                             // | || [B.1.1] CK_NE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.1.1] CK_NR   ||
  }                                                                                                                  // | || [B.1.1] CK_ENL  ||
  bst = omni_lmk_handoff_baton_verify(&cap->baton, out_err);                                                         // | || [B.1.1] CK_BV   ||
  if (bst != OMNI_LMK_HND_PROCEED) { return bst; }                                                                   // | || [B.1.1] CK_BVR  ||
  rst = omni_lmk_spans_table_validate(                                                                               // | || [B.1.1] CK_SP1  ||
      cap->regions, (size_t)OMNI_LMK_REGION_KIND_COUNT, false, &sub_err);                                            // | || [B.1.1] CK_SP2  ||
  if (rst == OMNI_LMK_ADDR_HALT) {                                                                                   // | || [B.1.1] CK_SH   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP; }                           // | || [B.1.1] CK_SHE  ||
    return OMNI_LMK_HND_HALT;                                                                                        // | || [B.1.1] CK_SHR  ||
  }                                                                                                                  // | || [B.1.1] CK_ESH  ||
  if (cap->capsule_domain_phys < (uint64_t)OMNI_LMK_ZERO_PAGE_GUARD_BYTES) {                                         // | || [B.1.1] CK_DM   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP; }                           // | || [B.1.1] CK_DME  ||
    return OMNI_LMK_HND_HALT;                                                                                        // | || [B.1.1] CK_DMH  ||
  }                                                                                                                  // | || [B.1.1] CK_EDM  ||
  if ((rst != OMNI_LMK_ADDR_PROCEED) || (cap->online_cpus < (uint16_t)OMNI_LMK_MIN_CPUS_ABS)                         // | || [B.1.1] CK_B1   ||
      || (cap->online_cpus > (uint16_t)OMNI_LMK_MAX_CPUS_ABS)                                                        // | || [B.1.1] CK_B2   ||
      || (cap->numa_nodes < (uint8_t)OMNI_LMK_MIN_NUMA_NODES_ABS)                                                    // | || [B.1.1] CK_B3   ||
      || (cap->numa_nodes > (uint8_t)OMNI_LMK_MAX_NUMA_NODES_ABS)                                                    // | || [B.1.1] CK_B4   ||
      || (cap->reset_cause >= (uint8_t)OMNI_LMK_RESET_CAUSE_COUNT)                                                   // | || [B.1.1] CK_B5   ||
      || (cap->module_count > (uint8_t)OMNI_LMK_BOOT_MODULES_MAX)                                                    // | || [B.1.1] CK_B6   ||
      || (cap->active_landmarks_mask > (uint8_t)OMNI_LMK_HND_CUMULATIVE_MASK)                                        // | || [B.1.1] CK_B7   ||
      || (cap->reserved_pad != 0U)) {                                                                                // | || [B.1.1] CK_B8   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                             // | || [B.1.1] CK_BE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.1.1] CK_BR   ||
  }                                                                                                                  // | || [B.1.1] CK_EB   ||
  if (cap->trap_syndrome64 != 0ULL) {                                                                                // | || [B.1.1] CK_SY   ||
    omnicode_trap_syndrome_t syn;                                                                                    // | || [B.1.1] CK_SYV  ||
    if (omni_isa_syndrome_unpack(cap->trap_syndrome64, &syn, &sub_err)                                               // | || [B.1.1] CK_SYU  ||
        != OMNI_ISA_SYNDROME_PROCEED) {                                                                              // | || [B.1.1] CK_SYU2 ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                           // | || [B.1.1] CK_SYE  ||
      return OMNI_LMK_HND_ROLLBACK;                                                                                  // | || [B.1.1] CK_SYR  ||
    }                                                                                                                // | || [B.1.1] CK_ESU  ||
  }                                                                                                                  // | || [B.1.1] CK_ESY  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] CK_E0   ||
  return OMNI_LMK_HND_PROCEED;                                                                                     // ==| || [B.1.1] CK_OK   ||
}                                                                                                                    // | || [B.1.1] END_CK  ||
/** @brief Seal validated 256B boot handoff capsule with canonical FNV-1a64 digest. */                               // | || [B.1.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_capsule_seal(                             // | || [B.1.1] FN_CS1  ||
    omnicode_boot_handoff_capsule_t *cap, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_CS2  ||
  const enum omnicode_lmk_hnd_status st = omni_lmk_handoff_capsule_check_(cap, out_err);                             // | || [B.1.1] CS_CK   ||
  if (st != OMNI_LMK_HND_PROCEED) { return st; }                                                                     // | || [B.1.1] CS_CKR  ||
  cap->capsule_fnv1a64 = omni_lmk_handoff_capsule_digest_(cap);                                                      // | || [B.1.1] CS_FN   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] CS_E0   ||
  return OMNI_LMK_HND_PROCEED;                                                                                     // ==| || [B.1.1] CS_OK   ||
}                                                                                                                    // | || [B.1.1] END_CS  ||
/** @brief Verify 256B boot handoff capsule structure, W^X regions & canonical FNV-1a64 seal. */                     // | || [B.1.1] DOC_CV  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_capsule_verify(                           // | || [B.1.1] FN_CV1  ||
    const omnicode_boot_handoff_capsule_t *cap, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                     // | || [B.1.1] FN_CV2  ||
  const enum omnicode_lmk_hnd_status st = omni_lmk_handoff_capsule_check_(cap, out_err);                             // | || [B.1.1] CV_CK   ||
  if (st != OMNI_LMK_HND_PROCEED) { return st; }                                                                     // | || [B.1.1] CV_CKR  ||
  if (cap->capsule_fnv1a64 != omni_lmk_handoff_capsule_digest_(cap)) {                                               // | || [B.1.1] CV_FN   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                             // | || [B.1.1] CV_FE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.1.1] CV_FR   ||
  }                                                                                                                  // | || [B.1.1] CV_EFN  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] CV_E0   ||
  return OMNI_LMK_HND_PROCEED;                                                                                     // ==| || [B.1.1] CV_OK   ||
}                                                                                                                    // | || [B.1.1] END_CV  ||
/** @brief Volatile zero-scrub 256B boot handoff capsule on boot abort (returns 0:AWAIT 0x046A). */                  // | || [B.1.1] DOC_SC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_scrub_on_abort(                           // | || [B.1.1] FN_SC1  ||
    omnicode_boot_handoff_capsule_t *cap, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_SC2  ||
  if (cap == OMNI_NULL) {                                                                                            // | || [B.1.1] SC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CFG_CORRIDOR; }                                // | || [B.1.1] SC_NE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.1.1] SC_NR   ||
  }                                                                                                                  // | || [B.1.1] SC_ENL  ||
  omni_memzero_fixed((void *)cap, sizeof(*cap));                                                                     // | || [B.1.1] SC_ZR   ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SCRUB_AWAIT; }                                   // | || [B.1.1] SC_AE   ||
  return OMNI_LMK_HND_AWAIT;                                                                                       // ==| || [B.1.1] SC_AW   ||
}                                                                                                                    // | || [B.1.1] END_SC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Atomic RegBank CSR Binding (@-1,-2,-4,-5 | 10-CSR Coexistence) | Z=0 CSR_BIND ]-------------+ || [B.2] CSR_BIND  ||
// || | DOC: WHAT - Atomically stages and binds CSRs @-1,-2,-4,-5 from a verified 256B capsule under SUPERVISOR priv.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves @-7,-8,-10,-11,-12,-13 owned by capabilities/probe.h with zero partial mutation on fault. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 stages a stack copy of omnicode_regbank_t, writes 4 CSRs via bank.h & syndrome.h, commits.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Atomic 208B RegBank & 256B AlignedRegBank CSR Binder ]--------------------------------------------  | || [B.2.1] BIND_FN ||
/** @brief Atomically bind CSRs @-1,-2,-4,-5 in 208B RegBank (SUPERVISOR; @-7..-13 intact). */                       // | || [B.2.1] DOC_BR  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_bind_regbank(                             // | || [B.2.1] FN_BR1  ||
    const omnicode_boot_handoff_capsule_t *cap, omnicode_regbank_t *bank, uint8_t priv_mode,                         // | || [B.2.1] FN_BR2  ||
    const omnicode_lmk_handoff_cfg_t *cfg_opt, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                      // | || [B.2.1] FN_BR3  ||
  const uint8_t strict_csr = (cfg_opt != OMNI_NULL)                                                                  // | || [B.2.1] BR_SC1  ||
      ? cfg_opt->strict_csr_bind : (uint8_t)OMNI_LMK_HANDOFF_STRICT_CSR_BIND;                                        // | || [B.2.1] BR_SC2  ||
  const omnicode_reg_bank_cfg_t rb_cfg = omni_reg_bank_fallback_cfg();                                               // | || [B.2.1] BR_RCF  ||
  enum omnicode_lmk_hnd_status vst;                                                                                  // | || [B.2.1] BR_VS   ||
  omnicode_regbank_t staged;                                                                                         // | || [B.2.1] BR_STG  ||
  uint64_t shield_word = 0ULL;                                                                                       // | || [B.2.1] BR_SHD  ||
  uint16_t serr = 0U;                                                                                                // | || [B.2.1] BR_SER  ||
  vst = omni_lmk_handoff_capsule_verify(cap, out_err);                                                               // | || [B.2.1] BR_VR   ||
  if (vst != OMNI_LMK_HND_PROCEED) { return vst; }                                                                   // | || [B.2.1] BR_VRR  ||
  if ((bank == OMNI_NULL)                                                                                            // | || [B.2.1] BR_NL   ||
      || ((strict_csr != 0U) && (priv_mode != (uint8_t)OMNI_REG_PRIV_SUPERVISOR))) {                                 // | || [B.2.1] BR_PRV  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CSR_PRIV_OR_BIND; }                            // | || [B.2.1] BR_PE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] BR_PR   ||
  }                                                                                                                  // | || [B.2.1] BR_EPR  ||
  staged = *bank;                                                                                                    // | || [B.2.1] BR_CP   ||
  if (omni_regbank_write_checked(                                                                                    // | || [B.2.1] BR_W1A  ||
          &staged, (int8_t)OMNI_LMK_CSR_GROUND_SLOT, cap->baton.arena_base, priv_mode, &rb_cfg)                      // | || [B.2.1] BR_W1B  ||
      != OMNI_REG_BANK_PROCEED) {                                                                                    // | || [B.2.1] BR_W1C  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CSR_PRIV_OR_BIND; }                            // | || [B.2.1] BR_W1E  ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] BR_W1R  ||
  }                                                                                                                  // | || [B.2.1] BR_EW1  ||
  if (omni_regbank_write_checked(                                                                                    // | || [B.2.1] BR_W2A  ||
          &staged, (int8_t)OMNI_LMK_CSR_DOMAIN_SLOT, cap->capsule_domain_phys, priv_mode, &rb_cfg)                   // | || [B.2.1] BR_W2B  ||
      != OMNI_REG_BANK_PROCEED) {                                                                                    // | || [B.2.1] BR_W2C  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CSR_PRIV_OR_BIND; }                            // | || [B.2.1] BR_W2E  ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] BR_W2R  ||
  }                                                                                                                  // | || [B.2.1] BR_EW2  ||
  if (cap->trap_syndrome64 != 0ULL) {                                                                                // | || [B.2.1] BR_W4A  ||
    omnicode_trap_syndrome_t syn;                                                                                    // | || [B.2.1] BR_SYN  ||
    if ((omni_isa_syndrome_unpack(cap->trap_syndrome64, &syn, &serr) != OMNI_ISA_SYNDROME_PROCEED)                   // | || [B.2.1] BR_SU1  ||
        || (omni_isa_syndrome_latch_regbank(&staged, &syn, priv_mode, &serr)                                         // | || [B.2.1] BR_SU2  ||
            != OMNI_ISA_SYNDROME_PROCEED)) {                                                                         // | || [B.2.1] BR_SU3  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CSR_PRIV_OR_BIND; }                          // | || [B.2.1] BR_SUE  ||
      return OMNI_LMK_HND_ROLLBACK;                                                                                  // | || [B.2.1] BR_SUR  ||
    }                                                                                                                // | || [B.2.1] BR_ESU  ||
  } else {                                                                                                           // | || [B.2.1] BR_W4B  ||
    if (omni_regbank_write_checked(                                                                                  // | || [B.2.1] BR_W4C  ||
            &staged, (int8_t)OMNI_LMK_CSR_SYNDROME_SLOT, 0ULL, priv_mode, &rb_cfg)                                   // | || [B.2.1] BR_W4D  ||
        != OMNI_REG_BANK_PROCEED) {                                                                                  // | || [B.2.1] BR_W4E  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CSR_PRIV_OR_BIND; }                          // | || [B.2.1] BR_W4F  ||
      return OMNI_LMK_HND_ROLLBACK;                                                                                  // | || [B.2.1] BR_W4R  ||
    }                                                                                                                // | || [B.2.1] BR_EW4  ||
  }                                                                                                                  // | || [B.2.1] BR_E4   ||
  shield_word = (((uint64_t)cap->wx_fence_mask) << (unsigned int)OMNI_LMK_SHIELD_WX_SHIFT)                           // | || [B.2.1] BR_SHW  ||
      | (cap->baton.fnv1a64_seal & (uint64_t)OMNI_LMK_LO32_MASK);                                                    // | || [B.2.1] BR_SHW2 ||
  if (omni_regbank_write_checked(                                                                                    // | || [B.2.1] BR_W5A  ||
          &staged, (int8_t)OMNI_LMK_CSR_SHIELD_SLOT, shield_word, priv_mode, &rb_cfg)                                // | || [B.2.1] BR_W5B  ||
      != OMNI_REG_BANK_PROCEED) {                                                                                    // | || [B.2.1] BR_W5C  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CSR_PRIV_OR_BIND; }                            // | || [B.2.1] BR_W5E  ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] BR_W5R  ||
  }                                                                                                                  // | || [B.2.1] BR_EW5  ||
  *bank = staged;                                                                                                    // | || [B.2.1] BR_CMT  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] BR_E0   ||
  return OMNI_LMK_HND_PROCEED;                                                                                     // ==| || [B.2.1] BR_OK   ||
}                                                                                                                    // | || [B.2.1] END_BR  ||
/** @brief Atomically bind CSRs @-1,-2,-4,-5 inside 256B AlignedRegBank (leaves @-7..-13 intact). */                 // | || [B.2.1] DOC_BA  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_bind_aligned_regbank(                     // | || [B.2.1] FN_BA1  ||
    const omnicode_boot_handoff_capsule_t *cap, omnicode_aligned_regbank_t *abank,                                   // | || [B.2.1] FN_BA2  ||
    uint8_t priv_mode, const omnicode_lmk_handoff_cfg_t *cfg_opt,                                                    // | || [B.2.1] FN_BA3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_BA4  ||
  if (abank == OMNI_NULL) {                                                                                          // | || [B.2.1] BA_NL   ||
    return omni_lmk_handoff_bind_regbank(                                                                            // | || [B.2.1] BA_NLR  ||
        cap, (omnicode_regbank_t *)OMNI_NULL, priv_mode, cfg_opt, out_err);                                          // | || [B.2.1] BA_NLR2 ||
  }                                                                                                                  // | || [B.2.1] BA_ENL  ||
  return omni_lmk_handoff_bind_regbank(cap, &abank->bank, priv_mode, cfg_opt, out_err);                            // ==| || [B.2.1] BA_RET  ||
}                                                                                                                    // | || [B.2.1] END_BA  ||
/** @brief Bind monotonic boot timestamp into RegBank CSR @-6 yourself/clock (SUPERVISOR). */                        // | || [B.2.1] DOC_BCK ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_bind_clock_csr(                           // | || [B.2.1] FN_BK1  ||
    omnicode_regbank_t *bank, uint64_t ticks48, uint16_t flags, uint8_t priv_mode,                                   // | || [B.2.1] FN_BK2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_BK3  ||
  const omnicode_reg_bank_cfg_t rb_cfg = omni_reg_bank_fallback_cfg();                                               // | || [B.2.1] BK_CFG  ||
  if (bank == OMNI_NULL) {                                                                                           // | || [B.2.1] BK_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CSR_PRIV_OR_BIND; }                            // | || [B.2.1] BK_NE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] BK_NR   ||
  }                                                                                                                  // | || [B.2.1] BK_ENL  ||
  if (omni_regbank_write_yourself_clock(bank, ticks48, flags, priv_mode, &rb_cfg)                                    // | || [B.2.1] BK_W1   ||
      != OMNI_REG_BANK_PROCEED) {                                                                                    // | || [B.2.1] BK_W2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CSR_PRIV_OR_BIND; }                            // | || [B.2.1] BK_WE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] BK_WR   ||
  }                                                                                                                  // | || [B.2.1] BK_EW   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] BK_E0   ||
  return OMNI_LMK_HND_PROCEED;                                                                                     // ==| || [B.2.1] BK_OK   ||
}                                                                                                                    // | || [B.2.1] END_BK  ||
/** @brief Assemble validated 512B Zero-Page Sector atomically (zero partial mutation on fault). */                  // | || [B.2.1] DOC_ZPA ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_zero_page_assemble(                               // | || [B.2.1] FN_ZA1  ||
    const omnicode_aligned_regbank_t *regbank, const omnicode_handoff_baton_t *baton,                                // | || [B.2.1] FN_ZA2  ||
    const omnicode_hal_bus_descriptor_t *hal_bus, const omnicode_body_capabilities_t *body_caps,                     // | || [B.2.1] FN_ZA3  ||
    omnicode_zero_page_sector_t *OMNI_RESTRICT out_sector,                                                           // | || [B.2.1] FN_ZA4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_ZA5  ||
  enum omnicode_lmk_hnd_status bst;                                                                                  // | || [B.2.1] ZA_BS   ||
  if ((regbank == OMNI_NULL) || (baton == OMNI_NULL) || (hal_bus == OMNI_NULL)                                       // | || [B.2.1] ZA_N1   ||
      || (body_caps == OMNI_NULL) || (out_sector == OMNI_NULL)) {                                                    // | || [B.2.1] ZA_N2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                             // | || [B.2.1] ZA_NE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] ZA_NR   ||
  }                                                                                                                  // | || [B.2.1] ZA_EN   ||
  if ((body_caps->handoff_cap_word64 >> (unsigned int)OMNI_LMK_CAP_HI16_SHIFT) != 0ULL) {                            // | || [B.2.1] ZA_DRT  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP; }                           // | || [B.2.1] ZA_DE   ||
    return OMNI_LMK_HND_HALT;                                                                                        // | || [B.2.1] ZA_DH   ||
  }                                                                                                                  // | || [B.2.1] ZA_ED   ||
  bst = omni_lmk_handoff_baton_verify(baton, out_err);                                                               // | || [B.2.1] ZA_BV   ||
  if (bst != OMNI_LMK_HND_PROCEED) { return bst; }                                                                   // | || [B.2.1] ZA_BVR  ||
  if (!omni_aligned_regbank_pad_is_zero(regbank)                                                                     // | || [B.2.1] ZA_P1   ||
      || (baton->capability_mask64 != body_caps->handoff_cap_word64)) {                                              // | || [B.2.1] ZA_P2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                             // | || [B.2.1] ZA_PE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] ZA_PR   ||
  }                                                                                                                  // | || [B.2.1] ZA_EP   ||
  out_sector->regbank = *regbank;                                                                                    // | || [B.2.1] ZA_WRB  ||
  out_sector->baton = *baton;                                                                                        // | || [B.2.1] ZA_WBT  ||
  out_sector->hal_bus = *hal_bus;                                                                                    // | || [B.2.1] ZA_WBS  ||
  out_sector->body_caps = *body_caps;                                                                                // | || [B.2.1] ZA_WCP  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] ZA_E0   ||
  return OMNI_LMK_HND_PROCEED;                                                                                     // ==| || [B.2.1] ZA_OK   ||
}                                                                                                                    // | || [B.2.1] END_ZA  ||
/** @brief Verify assembled 512B Zero-Page Sector baton seal, clean hi16 & aligned pad hygiene. */                   // | || [B.2.1] DOC_ZPV ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_zero_page_verify(                                 // | || [B.2.1] FN_ZV1  ||
    const omnicode_zero_page_sector_t *sector, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                      // | || [B.2.1] FN_ZV2  ||
  enum omnicode_lmk_hnd_status bst;                                                                                  // | || [B.2.1] ZV_BS   ||
  if (sector == OMNI_NULL) {                                                                                         // | || [B.2.1] ZV_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                             // | || [B.2.1] ZV_NE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] ZV_NR   ||
  }                                                                                                                  // | || [B.2.1] ZV_EN   ||
  if ((sector->body_caps.handoff_cap_word64 >> (unsigned int)OMNI_LMK_CAP_HI16_SHIFT) != 0ULL) {                     // | || [B.2.1] ZV_DRT  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP; }                           // | || [B.2.1] ZV_DE   ||
    return OMNI_LMK_HND_HALT;                                                                                        // | || [B.2.1] ZV_DH   ||
  }                                                                                                                  // | || [B.2.1] ZV_ED   ||
  bst = omni_lmk_handoff_baton_verify(&sector->baton, out_err);                                                      // | || [B.2.1] ZV_BV   ||
  if (bst != OMNI_LMK_HND_PROCEED) { return bst; }                                                                   // | || [B.2.1] ZV_BVR  ||
  if (!omni_aligned_regbank_pad_is_zero(&sector->regbank)                                                            // | || [B.2.1] ZV_P1   ||
      || (sector->baton.capability_mask64 != sector->body_caps.handoff_cap_word64)) {                                // | || [B.2.1] ZV_P2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SEAL_OR_CAPSULE; }                             // | || [B.2.1] ZV_PE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] ZV_PR   ||
  }                                                                                                                  // | || [B.2.1] ZV_EP   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] ZV_E0   ||
  return OMNI_LMK_HND_PROCEED;                                                                                     // ==| || [B.2.1] ZV_OK   ||
}                                                                                                                    // | || [B.2.1] END_ZV  ||
/** @brief Volatile zero-scrub 512B Zero-Page Sector on boot abort (returns 0:AWAIT 0x046A). */                      // | || [B.2.1] DOC_ZPS ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_zero_page_scrub(                                  // | || [B.2.1] FN_ZS1  ||
    omnicode_zero_page_sector_t *sector, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                            // | || [B.2.1] FN_ZS2  ||
  if (sector == OMNI_NULL) {                                                                                         // | || [B.2.1] ZS_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CFG_CORRIDOR; }                                // | || [B.2.1] ZS_NE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.2.1] ZS_NR   ||
  }                                                                                                                  // | || [B.2.1] ZS_EN   ||
  omni_memzero_fixed((void *)sector, sizeof(*sector));                                                               // | || [B.2.1] ZS_ZR   ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SCRUB_AWAIT; }                                   // | || [B.2.1] ZS_AE   ||
  return OMNI_LMK_HND_AWAIT;                                                                                       // ==| || [B.2.1] ZS_AW   ||
}                                                                                                                    // | || [B.2.1] END_ZS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy Resolver, Provenance Helpers & Twin-Rail Bridges | Z=0 POLICY ]------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Exposes default/fallback cfg, Null-Sink-Dominant resolver & CPI-<->-SI bridges for Leaf 6.          | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK > AWAIT > PROCEED lattice across SEAL_LOCK & CSR bind cleanly.             | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + provenance; B.3.2 validates/resolves 8B policy PODs cleanly.              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Defaults, Provenance Helpers & Twin-Rail Bridges ]------------------------------------------------- | || [B.3.1] HELPERS ||
OMNI_NODISCARD static inline omnicode_lmk_handoff_cfg_t                                                              // | || [B.3.1] FN_DCF  ||
omni_lmk_handoff_default_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] FN_DCF2 ||
  omnicode_lmk_handoff_cfg_t c = {                                                                                   // | || [B.3.1] DCF_1   ||
      (uint16_t)OMNI_LMK_HANDOFF_INTERFACE_REV, (uint8_t)OMNI_LMK_HANDOFF_DEF_MODE_MASK,                             // | || [B.3.1] DCF_2   ||
      (uint8_t)OMNI_LMK_HANDOFF_STRICT_FNV1A, (uint8_t)OMNI_LMK_HANDOFF_SCRUB_ON_ABORT,                              // | || [B.3.1] DCF_3   ||
      (uint8_t)OMNI_LMK_HANDOFF_STRICT_CSR_BIND, 0U};                                                                // | || [B.3.1] DCF_4   ||
  return c;                                                                                                        // ==| || [B.3.1] DCF_R   ||
}                                                                                                                    // | || [B.3.1] END_DCF ||
OMNI_NODISCARD static inline omnicode_lmk_handoff_cfg_t                                                              // | || [B.3.1] FN_FCF  ||
omni_lmk_handoff_fallback_cfg(void) OMNI_NOEXCEPT {                                                                  // | || [B.3.1] FN_FCF2 ||
  omnicode_lmk_handoff_cfg_t c = {                                                                                   // | || [B.3.1] FCF_1   ||
      (uint16_t)OMNI_LMK_HANDOFF_INTERFACE_REV, (uint8_t)OMNI_LMK_HND_MODE_ALL, 1U, 1U, 1U, 0U};                     // | || [B.3.1] FCF_2   ||
  return c;                                                                                                        // ==| || [B.3.1] FCF_R   ||
}                                                                                                                    // | || [B.3.1] END_FCF ||
#define OMNI_LMK_HANDOFF_DEFAULT_CFG omni_lmk_handoff_default_cfg()                                                  // | || [B.3.1] DEF_CF  ||
#define OMNI_LMK_HANDOFF_FALLBACK_CFG omni_lmk_handoff_fallback_cfg()                                                // | || [B.3.1] FLB_CF  ||
OMNI_NODISCARD static inline bool omni_lmk_hnd_source_is_valid(                                                      // | || [B.3.1] FN_SV   ||
    omnicode_lmk_hnd_source_t s) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] FN_SV2  ||
  return ((unsigned int)s <= (unsigned int)OMNI_LMK_HND_SRC_CONFIG_DATA);                                            // | || [B.3.1] SV_RET  ||
}                                                                                                                    // | || [B.3.1] END_SV  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_t4_meet(                                      // | || [B.3.1] FN_MT1  ||
    enum omnicode_lmk_hnd_status a, enum omnicode_lmk_hnd_status b) OMNI_NOEXCEPT {                                  // | || [B.3.1] FN_MT2  ||
  return ((int)a < (int)b) ? a : b;                                                                                // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_cpi_signal omni_lmk_hnd_si_to_cpi(                                // | || [B.3.1] FN_S2C  ||
    enum omnicode_lmk_hnd_status st) OMNI_NOEXCEPT {                                                                 // | || [B.3.1] ARG_S2C ||
  if (st == OMNI_LMK_HND_PROCEED) { return OMNI_LMK_HND_CPI_CLEAR; }                                                 // | || [B.3.1] S2C_C   ||
  if (st == OMNI_LMK_HND_AWAIT) { return OMNI_LMK_HND_CPI_CATCH; }                                                   // | || [B.3.1] S2C_A   ||
  if (st == OMNI_LMK_HND_ROLLBACK) { return OMNI_LMK_HND_CPI_THROW; }                                                // | || [B.3.1] S2C_T   ||
  return OMNI_LMK_HND_CPI_TRIP;                                                                                    // ==| || [B.3.1] S2C_H   ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_cpi_to_si(                                    // | || [B.3.1] FN_C2S  ||
    enum omnicode_lmk_hnd_cpi_signal sig) OMNI_NOEXCEPT {                                                            // | || [B.3.1] ARG_C2S ||
  if (sig == OMNI_LMK_HND_CPI_CLEAR) { return OMNI_LMK_HND_PROCEED; }                                                // | || [B.3.1] C2S_P   ||
  if (sig == OMNI_LMK_HND_CPI_CATCH) { return OMNI_LMK_HND_AWAIT; }                                                  // | || [B.3.1] C2S_A   ||
  if (sig == OMNI_LMK_HND_CPI_THROW) { return OMNI_LMK_HND_ROLLBACK; }                                               // | || [B.3.1] C2S_R   ||
  return OMNI_LMK_HND_HALT;                                                                                        // ==| || [B.3.1] C2S_H   ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
// || | ---[ B.3.2: Policy Card Validation & Null-Sink-Dominant Resolution ]------------------------------------------- | || [B.3.2] RESOLVE ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_validate_cfg(                                 // | || [B.3.2] FN_VC1  ||
    const omnicode_lmk_handoff_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                          // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] VC_NE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.3.2] VC_NR   ||
  }                                                                                                                  // | || [B.3.2] VC_ENL  ||
  if ((cfg->interface_rev == OMNI_LMK_HND_VOID_REV0)                                                                 // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_LMK_HND_VOID_REV16)                                                             // | || [B.3.2] VC_VR1B ||
      || (cfg->mode_mask == (uint8_t)OMNI_SENTINEL_NULL)) {                                                          // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_VOID_REV; }                                    // | || [B.3.2] VC_VE   ||
    return OMNI_LMK_HND_HALT;                                                                                        // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EVR  ||
  if ((cfg->mode_mask & (uint8_t)OMNI_LMK_HND_MODE_SEAL_LOCK) == 0U) {                                               // | || [B.3.2] VC_LK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP; }                           // | || [B.3.2] VC_LE   ||
    return OMNI_LMK_HND_HALT;                                                                                        // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_ELK  ||
  if ((cfg->interface_rev != (uint16_t)OMNI_LMK_HANDOFF_INTERFACE_REV)                                               // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_LMK_HND_MODE_ALL) || (cfg->strict_fnv1a > 1U)                               // | || [B.3.2] VC_B2   ||
      || (cfg->scrub_on_abort > 1U) || (cfg->strict_csr_bind > 1U) || (cfg->pad16 != 0U)) {                          // | || [B.3.2] VC_B3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] VC_BE   ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_LMK_HND_MODE_ALL) {                                                            // | || [B.3.2] VC_NRW  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_SCRUB_AWAIT; }                                 // | || [B.3.2] VC_NWE  ||
    return OMNI_LMK_HND_AWAIT;                                                                                       // | || [B.3.2] VC_NWA  ||
  }                                                                                                                  // | || [B.3.2] VC_ENW  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_LMK_HND_PROCEED;                                                                                     // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_resolve_cfg_err_(                             // | || [B.3.2] FN_RE1  ||
    const omnicode_lmk_handoff_cfg_t *raw_cfg, omnicode_lmk_hnd_source_t caller_src,                                 // | || [B.3.2] FN_RE2  ||
    omnicode_lmk_handoff_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RE3  ||
    omnicode_lmk_hnd_source_t *OMNI_RESTRICT out_src,                                                                // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  omnicode_lmk_handoff_cfg_t res = omni_lmk_handoff_default_cfg();                                                   // | || [B.3.2] RE_RES  ||
  omnicode_lmk_hnd_source_t src = OMNI_LMK_HND_SRC_FALLBACK;                                                         // | || [B.3.2] RE_SRC  ||
  enum omnicode_lmk_hnd_status st = OMNI_LMK_HND_AWAIT;                                                              // | || [B.3.2] RE_ST   ||
  uint16_t err = 0U;                                                                                                 // | || [B.3.2] RE_ERR  ||
  if (!omni_lmk_hnd_source_is_valid(caller_src)) {                                                                   // | || [B.3.2] RE_BS   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] RE_BSE  ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.3.2] RE_BSR  ||
  }                                                                                                                  // | || [B.3.2] RE_EBS  ||
  if (raw_cfg != OMNI_NULL) {                                                                                        // | || [B.3.2] RE_RAW  ||
    st = omni_lmk_hnd_validate_cfg(raw_cfg, &err);                                                                   // | || [B.3.2] RE_VL   ||
    if (st == OMNI_LMK_HND_HALT) {                                                                                   // | || [B.3.2] RE_HL   ||
      if (out_err != OMNI_NULL) { *out_err = err; }                                                                  // | || [B.3.2] RE_HLE  ||
      return OMNI_LMK_HND_HALT;                                                                                      // | || [B.3.2] RE_HLR  ||
    }                                                                                                                // | || [B.3.2] RE_EHL  ||
    if (st == OMNI_LMK_HND_ROLLBACK) {                                                                               // | || [B.3.2] RE_RB   ||
      if (out_err != OMNI_NULL) { *out_err = err; }                                                                  // | || [B.3.2] RE_RBE  ||
      return OMNI_LMK_HND_ROLLBACK;                                                                                  // | || [B.3.2] RE_RBR  ||
    }                                                                                                                // | || [B.3.2] RE_ERB  ||
    res = *raw_cfg;                                                                                                  // | || [B.3.2] RE_CP   ||
    src = (caller_src == OMNI_LMK_HND_SRC_FALLBACK) ? OMNI_LMK_HND_SRC_DATA : caller_src;                            // | || [B.3.2] RE_SR   ||
    if ((src != OMNI_LMK_HND_SRC_DATA) && (st == OMNI_LMK_HND_PROCEED)) {                                            // | || [B.3.2] RE_NC   ||
      st = OMNI_LMK_HND_AWAIT;                                                                                       // | || [B.3.2] RE_NCA  ||
      err = (uint16_t)OMNI_LMK_HND_ERR_SCRUB_AWAIT;                                                                  // | || [B.3.2] RE_NCE  ||
    }                                                                                                                // | || [B.3.2] RE_ENC  ||
  } else {                                                                                                           // | || [B.3.2] RE_FB   ||
    src = (OMNI_LMK_HANDOFF_CFG_INJECTED > 0)                                                                        // | || [B.3.2] RE_FBS  ||
        ? OMNI_LMK_HND_SRC_CONFIG : OMNI_LMK_HND_SRC_FALLBACK;                                                       // | || [B.3.2] RE_FBS2 ||
    st = OMNI_LMK_HND_AWAIT;                                                                                         // | || [B.3.2] RE_FBA  ||
    err = (uint16_t)OMNI_LMK_HND_ERR_SCRUB_AWAIT;                                                                    // | || [B.3.2] RE_FBE  ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_CFG_CORRIDOR; }                                // | || [B.3.2] RE_NLE  ||
    return OMNI_LMK_HND_ROLLBACK;                                                                                    // | || [B.3.2] RE_NLR  ||
  }                                                                                                                  // | || [B.3.2] RE_ENL  ||
  *out_cfg = res;                                                                                                    // | || [B.3.2] RE_WC   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.3.2] RE_WS   ||
  if (out_err != OMNI_NULL) { *out_err = err; }                                                                      // | || [B.3.2] RE_WE   ||
  return st;                                                                                                       // ==| || [B.3.2] RE_RET  ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_resolve_cfg_from(                             // | || [B.3.2] FN_RF1  ||
    const omnicode_lmk_handoff_cfg_t *raw_cfg, omnicode_lmk_hnd_source_t caller_src,                                 // | || [B.3.2] FN_RF2  ||
    omnicode_lmk_handoff_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RF3  ||
    omnicode_lmk_hnd_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_RF4  ||
  return omni_lmk_hnd_resolve_cfg_err_(                                                                              // | || [B.3.2] RF_RET  ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET2 ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_resolve_cfg(                                  // | || [B.3.2] FN_RS1  ||
    const omnicode_lmk_handoff_cfg_t *raw_cfg, omnicode_lmk_handoff_cfg_t *OMNI_RESTRICT out_cfg,                    // | || [B.3.2] FN_RS2  ||
    omnicode_lmk_hnd_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_RS3  ||
  return omni_lmk_hnd_resolve_cfg_from(raw_cfg, OMNI_LMK_HND_SRC_DATA, out_cfg, out_src);                          // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_protocol_status(                              // | || [B.3.2] FN_PS1  ||
    const omnicode_lmk_handoff_cfg_t *raw_cfg) OMNI_NOEXCEPT {                                                       // | || [B.3.2] FN_PS2  ||
  omnicode_lmk_handoff_cfg_t out_c = omni_lmk_handoff_default_cfg();                                                 // | || [B.3.2] PS_OC   ||
  omnicode_lmk_hnd_source_t out_s = OMNI_LMK_HND_SRC_FALLBACK;                                                       // | || [B.3.2] PS_OS   ||
  return omni_lmk_hnd_resolve_cfg(raw_cfg, &out_c, &out_s);                                                        // ==| || [B.3.2] PS_RET  ||
}                                                                                                                    // | || [B.3.2] END_PS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Seals the 64-byte boot baton and 256-byte handoff capsule, loads four control          : || [B.4] HUMAN     ||
// ||   :   registers atomically without disturbing capability slots, and zero-wipes sensitive state on boot abort.     : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure freestanding Y-Space capstone sealing 64B OMNI05LM batons, 256B    : || [B.4] ENGINE    ||
// ||   :   capsules, 512B zero-page static budget, atomic RegBank @-1,-2,-4,-5 bind & volatile abort zero-scrub.       : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | pure_y_space=true                      : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_heap=true | omni_null=true | no_leak=true                                                : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 6 Handoff Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Leaf 6 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]---------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 9 static assertions (incl 512B zero-page pin), 1 tripwire (6 upstream seals). | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Dirty hi16 HALT-over-NULL, GUEST priv RBK, tamper seal RBK & void cfg.        | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Live Triad   : 4-Signal Quad triad_gate_core_ & triad_gate provenance enforcement.           | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : 64B baton -> 256B capsule -> 10-CSR RegBank bind -> scrub_on_abort & DAR_MAP. | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Twin-rail macro_clarity(), audit_verdict() & VALID/SOUND Proof Sheet.         | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & honest 22-key @audit_contract (`AUDIT --> CLOSING`).          | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (9 Static Pins + 1 Upstream Tripwire) | Z=0 ALWAYS_PASS ]-------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 64B baton, 256B capsule, 512B static zero-page budget, @-4 CSR & 6 upstream sealed joints.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Fails compile immediately if the 512B floppy-sector zero-page budget or CSR slot pins drift.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Runs 9 OMNI_STATIC_ASSERT calipers, 1 OMNI_TRIPWIRE & runtime omni_lmk_hnd_sec1_always_pass().      | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (64B/256B + 512B pin + 0x7F) | 0=AWAIT (hold) | -1=ROLLBACK (cfg) | NULL=HALT           | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers, 512B Zero-Page Budget Pin & 6-Way Sealed-Joint Tripwire ]--------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_handoff_baton_t) == 64U, lmk_hnd_bt64, "64B");                                    // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_boot_handoff_capsule_t) == 256U, lmk_hnd_cp256, "256B");                          // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_handoff_cfg_t) == 8U, lmk_hnd_cfg8, "8B");                                    // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_lmk_handoff_flight_card_t) == 20U, lmk_hnd_fc20, "20B");                          // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA_05A  ||
    (sizeof(omnicode_zero_page_sector_t) == (size_t)OMNI_LMK_ZERO_PAGE_BUDGET_BYTES)                                 // | || [A.1.1] SA_05B  ||
        && (OMNI_ALIGNOF(omnicode_zero_page_sector_t) == (size_t)OMNI_LMK_CACHELINE_ALIGN_BYTES),                    // | || [A.1.1] SA_05C  ||
    lmk_hnd_zp512, "512B/64B");                                                                                      // | || [A.1.1] SA_05E  ||
OMNI_STATIC_ASSERT(OMNI_LMK_HANDOFF_INTERFACE_REV == 5U, lmk_hnd_rev5, "Rev 5");                                     // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_LMK_CSR_SYNDROME_SLOT == OMNI_ISA_SYNDROME_CSR_SLOT_ABS, lmk_hnd_cm4, "-4");                 // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_LMK_HND_LEAF_BIT == 0x40U, lmk_hnd_b40, "0x40");                                             // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_LMK_HND_CUMULATIVE_MASK == 0x7FU, lmk_hnd_c7f, "0x7F");                                      // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.1.1] SA_10A  ||
    (OMNI_LMK_RECORDER_SEALED == 1U) && (OMNI_CHASSIS_PROBE_SEALED == 1U)                                            // | || [A.1.1] SA_10B  ||
        && (OMNI_CAPABILITIES_PROBE_SEALED == 1U) && (OMNI_REGISTERS_BANK_SEALED == 1U)                              // | || [A.1.1] SA_10C  ||
        && (OMNI_ISA_SYNDROME_SEALED == 1U) && (OMNI_FNV_SEALED == 1U),                                              // | || [A.1.1] SA_10D  ||
    lmk_hnd_up, "up_sealed");                                                                                        // | || [A.1.1] SA_10E  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status                                                            // | || [A.1.1] FN_S1   ||
omni_lmk_hnd_sec1_always_pass(void) OMNI_NOEXCEPT {                                                                  // | || [A.1.1] FN_S1B  ||
  const bool ok = (sizeof(omnicode_handoff_baton_t) == (size_t)OMNI_LMK_HANDOFF_BATON_BYTES)                         // | || [A.1.1] S1_OK1  ||
      && (sizeof(omnicode_boot_handoff_capsule_t) == (size_t)OMNI_LMK_HANDOFF_CAPSULE_BYTES)                         // | || [A.1.1] S1_OK2  ||
      && (OMNI_LMK_RECORDER_SEALED == 1U) && (OMNI_CAPABILITIES_PROBE_SEALED == 1U)                                  // | || [A.1.1] S1_OK3  ||
      && (OMNI_REGISTERS_BANK_SEALED == 1U) && (OMNI_ISA_SYNDROME_SEALED == 1U);                                     // | || [A.1.1] S1_OK4  ||
  return ok ? OMNI_LMK_HND_PROCEED : OMNI_LMK_HND_HALT;                                                            // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Dirty hi16 HALT-over-NULL, Tamper & Void Cfg) | Z=0 ]---------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Probes dirty hi16 HALT-over-NULL sink dominance (0x0466), void rev & SEAL_LOCK disarm.              | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures forged capability bits trip NULL:HALT even when caller passes a NULL output baton sink.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Exercises baton_seal with poisoned hi16 & validate_cfg against void/disarmed policy PODs.           | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (all checks ok) | 0=AWAIT (scrub) | -1=ROLLBACK (tamper) | NULL=HALT (dirty hi16/void)  | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Adversarial Dirty-hi16 HALT-over-NULL & Void Policy Bench ]---------------------------------------- | || [A.2.1] VALID   ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status                                                            // | || [A.2.1] FN_S2   ||
omni_lmk_hnd_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                   // | || [A.2.1] FN_S2B  ||
  omnicode_body_capabilities_t dirty;                                                                                // | || [A.2.1] V_DRT   ||
  omnicode_lmk_handoff_cfg_t bad = omni_lmk_handoff_fallback_cfg();                                                  // | || [A.2.1] V_BD    ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] V_ERR   ||
  bool ok;                                                                                                           // | || [A.2.1] V_OK    ||
  omni_zero_bytes((uint8_t *)(void *)&dirty, sizeof(dirty));                                                         // | || [A.2.1] Z_DRT   ||
  dirty.handoff_cap_word64 = ((uint64_t)0xFFFFULL << 48) | 0x01ULL;                                                  // | || [A.2.1] S_DRT   ||
  ok = (omni_lmk_handoff_baton_seal(                                                                                 // | || [A.2.1] T_DR1   ||
            &dirty, (uint8_t)OMNI_LMK_BOOT_PROTO_UEFI_X64, 0U, 0x00100000ULL, 0x00200000ULL,                         // | || [A.2.1] T_DR2   ||
            (uint64_t)OMNI_LMK_STAGE2_ARENA_BYTES, (omnicode_handoff_baton_t *)OMNI_NULL, &err)                      // | || [A.2.1] T_DR3   ||
        == OMNI_LMK_HND_HALT) && (err == (uint16_t)OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP);                              // | || [A.2.1] T_DR4   ||
  bad.interface_rev = OMNI_LMK_HND_VOID_REV0;                                                                        // | || [A.2.1] B_V0    ||
  ok = ok && (omni_lmk_hnd_validate_cfg(&bad, &err) == OMNI_LMK_HND_HALT)                                            // | || [A.2.1] B_V0C   ||
      && (err == (uint16_t)OMNI_LMK_HND_ERR_VOID_REV);                                                               // | || [A.2.1] B_V0E   ||
  bad = omni_lmk_handoff_fallback_cfg();                                                                             // | || [A.2.1] B_LK    ||
  bad.mode_mask = OMNI_LMK_HND_POISON_NO_LOCK;                                                                       // | || [A.2.1] B_LKM   ||
  ok = ok && (omni_lmk_hnd_validate_cfg(&bad, &err) == OMNI_LMK_HND_HALT)                                            // | || [A.2.1] B_LKC   ||
      && (err == (uint16_t)OMNI_LMK_HND_ERR_LOCK_OR_DIRTY_CAP);                                                      // | || [A.2.1] B_LKE   ||
  return ok ? OMNI_LMK_HND_PROCEED : OMNI_LMK_HND_HALT;                                                            // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live 4-Signal Quad Triad Gate (Single-Pass Core) | Z=0 TRIAD ]---------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over Leaf 6 policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 synthesizes the 20B Flight Card.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_err_() before writing caller out_cfg/out_src.        | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (SRC_DATA + 0x0F ok) | 0=AWAIT (fallback/narrow) | -1=ROLLBACK | NULL=HALT              | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core & Public Triad Gate ]----------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_triad_gate_core_(                             // | || [A.3.1] FN_TC1  ||
    const omnicode_lmk_handoff_cfg_t *raw_cfg, omnicode_lmk_hnd_source_t caller_src, bool sec2_ok,                   // | || [A.3.1] FN_TC2  ||
    omnicode_lmk_handoff_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [A.3.1] FN_TC3  ||
    omnicode_lmk_hnd_source_t *OMNI_RESTRICT out_src,                                                                // | || [A.3.1] FN_TC4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TC5  ||
  omnicode_lmk_handoff_cfg_t tmp = omni_lmk_handoff_default_cfg();                                                   // | || [A.3.1] TC_TMP  ||
  omnicode_lmk_hnd_source_t src = OMNI_LMK_HND_SRC_FALLBACK;                                                         // | || [A.3.1] TC_SRC  ||
  enum omnicode_lmk_hnd_status st;                                                                                   // | || [A.3.1] TC_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TC_S2   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_LMK_HND_ERR_VOID_REV; }                                    // | || [A.3.1] TC_S2E  ||
    OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_LMK_HND_HALT);                                                                  // | || [A.3.1] TC_S2H  ||
  }                                                                                                                  // | || [A.3.1] TC_ES2  ||
  st = omni_lmk_hnd_resolve_cfg_err_(raw_cfg, caller_src, &tmp, &src, out_err);                                      // | || [A.3.1] TC_RS   ||
  OMNI_TRIPWIRE_GATE(st != OMNI_LMK_HND_HALT, OMNI_LMK_HND_HALT);                                                    // | || [A.3.1] TC_HL   ||
  OMNI_THROW_IF(st == OMNI_LMK_HND_ROLLBACK, OMNI_LMK_HND_ROLLBACK);                                                 // | || [A.3.1] TC_RB   ||
  if (out_cfg != OMNI_NULL) { *out_cfg = tmp; }                                                                      // | || [A.3.1] TC_WC   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] TC_WS   ||
  OMNI_CLEAR_IF(st == OMNI_LMK_HND_PROCEED, OMNI_LMK_HND_PROCEED);                                                   // | || [A.3.1] TC_CL   ||
  return OMNI_CATCH_OR(st == OMNI_LMK_HND_PROCEED, OMNI_LMK_HND_PROCEED, OMNI_LMK_HND_AWAIT);                      // ==| || [A.3.1] TC_RET  ||
}                                                                                                                    // | || [A.3.1] END_TC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_triad_gate(                                   // | || [A.3.1] FN_TG   ||
    const omnicode_lmk_handoff_cfg_t *raw_cfg) OMNI_NOEXCEPT {                                                       // | || [A.3.1] ARG_TG  ||
  const bool ok = (omni_lmk_hnd_sec1_always_pass() == OMNI_LMK_HND_PROCEED)                                          // | || [A.3.1] TG_OK1  ||
      && (omni_lmk_hnd_sec2_never_fail() == OMNI_LMK_HND_PROCEED);                                                   // | || [A.3.1] TG_OK2  ||
  return omni_lmk_hnd_triad_gate_core_(                                                                              // | || [A.3.1] TG_GO1  ||
      raw_cfg, OMNI_LMK_HND_SRC_DATA, ok, (omnicode_lmk_handoff_cfg_t *)OMNI_NULL,                                   // | || [A.3.1] TG_GO2  ||
      (omnicode_lmk_hnd_source_t *)OMNI_NULL, (uint16_t *)OMNI_NULL);                                              // ==| || [A.3.1] TG_GO3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence (Baton + Capsule + 10-CSR Bind + Scrub) & DAR | Z=0 ]--------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Proves 64B baton -> 256B capsule -> atomic @-1,-2,-4,-5 RegBank bind -> volatile abort zero-scrub.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 6 seals end-to-end boot handoff state cleanly ahead of landmarks.h & Track 2 boot.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs full handoff-to-scrub emergence bench; A.4.2 pins DAR map 0x0465..0x046A.                | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (seal+bind+scrub ok) | 0=AWAIT (scrub) | -1=ROLLBACK (CSR priv) | NULL=HALT             | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Baton, Capsule, Atomic 4-CSR Bind & Abort Scrub Emergence Probe ]--------------------- | || [A.4.1] EDGE    ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status                                                            // | || [A.4.1] FN_EDG  ||
omni_lmk_hnd_edge_probe(void) OMNI_NOEXCEPT {                                                                        // | || [A.4.1] FN_EDGB ||
  const omnicode_cap_probe_cfg_t ccfg = OMNI_CAP_PROBE_FALLBACK_CFG;                                                 // | || [A.4.1] V_CCF   ||
  omnicode_body_capabilities_t body;                                                                                 // | || [A.4.1] V_BDY   ||
  omnicode_cap_probe_source_t csrc = OMNI_CAP_PROBE_SRC_FALLBACK;                                                    // | || [A.4.1] V_CSR   ||
  omnicode_boot_handoff_capsule_t cap;                                                                               // | || [A.4.1] V_CAP   ||
  omnicode_aligned_regbank_t abank;                                                                                  // | || [A.4.1] V_ABK   ||
  omnicode_trap_syndrome_t syn;                                                                                      // | || [A.4.1] V_SYN   ||
  uint64_t r1 = 0ULL;                                                                                                // | || [A.4.1] V_R1    ||
  uint64_t r4 = 0ULL;                                                                                                // | || [A.4.1] V_R4    ||
  uint64_t r5 = 0ULL;                                                                                                // | || [A.4.1] V_R5    ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] V_ERR   ||
  bool ok;                                                                                                           // | || [A.4.1] V_OK    ||
  omni_zero_bytes((uint8_t *)(void *)&cap, sizeof(cap));                                                             // | || [A.4.1] Z_CAP   ||
  omni_zero_bytes((uint8_t *)(void *)&abank, sizeof(abank));                                                         // | || [A.4.1] Z_ABK   ||
  omni_zero_bytes((uint8_t *)(void *)&syn, sizeof(syn));                                                             // | || [A.4.1] Z_SYN   ||
  ok = (omni_cap_probe_compile_time(&ccfg, &body, &csrc) >= OMNI_CAP_PROBE_AWAIT);                                   // | || [A.4.1] E_CP    ||
  ok = ok && (omni_lmk_handoff_baton_seal(                                                                           // | || [A.4.1] E_BS1   ||
                  &body, (uint8_t)OMNI_LMK_BOOT_PROTO_UEFI_X64, 1U, 0x00100000ULL, 0x00200000ULL,                    // | || [A.4.1] E_BS2   ||
                  (uint64_t)OMNI_LMK_STAGE2_ARENA_BYTES, &cap.baton, &err) == OMNI_LMK_HND_PROCEED);                 // | || [A.4.1] E_BS3   ||
  cap.regions[0].base_phys = 0x00020000ULL;                                                                          // | || [A.4.1] R0_B    ||
  cap.regions[0].byte_len = 0x00010000ULL;                                                                           // | || [A.4.1] R0_L    ||
  cap.regions[0].align_bytes = 512U;                                                                                 // | || [A.4.1] R0_A    ||
  cap.regions[0].region_code = (uint8_t)OMNI_LMK_ROM_VAULT;                                                          // | || [A.4.1] R0_C    ||
  cap.regions[0].perm_mask = (uint8_t)OMNI_LMK_PERM_R;                                                               // | || [A.4.1] R0_P    ||
  cap.regions[0].cache_class = (uint8_t)OMNI_LMK_CACHE_RO_IMMUTABLE;                                                 // | || [A.4.1] R0_K    ||
  cap.regions[1].base_phys = 0x00040000ULL;                                                                          // | || [A.4.1] R1_B    ||
  cap.regions[1].byte_len = 0x00020000ULL;                                                                           // | || [A.4.1] R1_L    ||
  cap.regions[1].align_bytes = 4096U;                                                                                // | || [A.4.1] R1_A    ||
  cap.regions[1].region_code = (uint8_t)OMNI_LMK_TEXT_CODE;                                                          // | || [A.4.1] R1_C    ||
  cap.regions[1].perm_mask = (uint8_t)OMNI_LMK_PERM_RX;                                                              // | || [A.4.1] R1_P    ||
  cap.regions[1].cache_class = (uint8_t)OMNI_LMK_CACHE_WB;                                                           // | || [A.4.1] R1_K    ||
  cap.regions[2].base_phys = 0x00080000ULL;                                                                          // | || [A.4.1] R2_B    ||
  cap.regions[2].byte_len = 0x00001000ULL;                                                                           // | || [A.4.1] R2_L    ||
  cap.regions[2].align_bytes = 64U;                                                                                  // | || [A.4.1] R2_A    ||
  cap.regions[2].region_code = (uint8_t)OMNI_LMK_REGBANK_SRAM;                                                       // | || [A.4.1] R2_C    ||
  cap.regions[2].perm_mask = (uint8_t)OMNI_LMK_PERM_RW;                                                              // | || [A.4.1] R2_P    ||
  cap.regions[2].cache_class = (uint8_t)OMNI_LMK_CACHE_WB;                                                           // | || [A.4.1] R2_K    ||
  cap.regions[3].base_phys = 0x00200000ULL;                                                                          // | || [A.4.1] R3_B    ||
  cap.regions[3].byte_len = (uint64_t)OMNI_LMK_STAGE2_ARENA_PAGE_CEIL;                                               // | || [A.4.1] R3_L    ||
  cap.regions[3].align_bytes = 4096U;                                                                                // | || [A.4.1] R3_A    ||
  cap.regions[3].region_code = (uint8_t)OMNI_LMK_STACK_ARENA;                                                        // | || [A.4.1] R3_C    ||
  cap.regions[3].perm_mask = (uint8_t)OMNI_LMK_PERM_RW;                                                              // | || [A.4.1] R3_P    ||
  cap.regions[3].cache_class = (uint8_t)OMNI_LMK_CACHE_WB;                                                           // | || [A.4.1] R3_K    ||
  cap.regions[4].base_phys = 0x00100000ULL;                                                                          // | || [A.4.1] R4_B    ||
  cap.regions[4].byte_len = 0x00001000ULL;                                                                           // | || [A.4.1] R4_L    ||
  cap.regions[4].align_bytes = 512U;                                                                                 // | || [A.4.1] R4_A    ||
  cap.regions[4].region_code = (uint8_t)OMNI_LMK_FLIGHT_RING;                                                        // | || [A.4.1] R4_C    ||
  cap.regions[4].perm_mask = (uint8_t)OMNI_LMK_PERM_RW;                                                              // | || [A.4.1] R4_P    ||
  cap.regions[4].cache_class = (uint8_t)OMNI_LMK_CACHE_PERSIST_WARM;                                                 // | || [A.4.1] R4_K    ||
  cap.regions[5].base_phys = 0xFEE00000ULL;                                                                          // | || [A.4.1] R5_B    ||
  cap.regions[5].byte_len = 0x00001000ULL;                                                                           // | || [A.4.1] R5_L    ||
  cap.regions[5].align_bytes = 4096U;                                                                                // | || [A.4.1] R5_A    ||
  cap.regions[5].region_code = (uint8_t)OMNI_LMK_MMIO_SURFACE;                                                       // | || [A.4.1] R5_C    ||
  cap.regions[5].perm_mask = (uint8_t)OMNI_LMK_PERM_RW;                                                              // | || [A.4.1] R5_P    ||
  cap.regions[5].cache_class = (uint8_t)OMNI_LMK_CACHE_UC_MMIO;                                                      // | || [A.4.1] R5_K    ||
  cap.capsule_domain_phys = 0x00090000ULL;                                                                           // | || [A.4.1] C_DM    ||
  cap.vx02_rom_phys = (uint64_t)OMNI_LMK_PHYS_VX02_ROM;                                                              // | || [A.4.1] C_VX    ||
  cap.firmware_root_phys = 0x000E0000ULL;                                                                            // | || [A.4.1] C_FR    ||
  ok = ok && (omni_isa_syndrome_pack_canonical(                                                                      // | || [A.4.1] E_SY1   ||
                  (uint8_t)OMNI_SENTINEL_PROCEED, (uint8_t)OMNI_ARCH_X86_64, true,                                   // | || [A.4.1] E_SY2   ||
                  (uint8_t)OMNI_REG_PRIV_SUPERVISOR, 0x0465U, 0x0001U, 0x0000U, &syn, &err)                          // | || [A.4.1] E_SY2B  ||
              == OMNI_ISA_SYNDROME_PROCEED);                                                                         // | || [A.4.1] E_SY3   ||
  cap.trap_syndrome64 = syn.raw_word;                                                                                // | || [A.4.1] C_SY    ||
  cap.online_cpus = 4U;                                                                                              // | || [A.4.1] C_CP    ||
  cap.numa_nodes = 1U;                                                                                               // | || [A.4.1] C_NM    ||
  cap.reset_cause = (uint8_t)OMNI_LMK_RESET_COLD_POWER_ON;                                                           // | || [A.4.1] C_RS    ||
  cap.module_count = 2U;                                                                                             // | || [A.4.1] C_MD    ||
  cap.active_landmarks_mask = (uint8_t)OMNI_LMK_HND_CUMULATIVE_MASK;                                                 // | || [A.4.1] C_MS    ||
  cap.wx_fence_mask = 0x3FU;                                                                                         // | || [A.4.1] C_WX    ||
  ok = ok && (omni_lmk_handoff_capsule_seal(&cap, &err) == OMNI_LMK_HND_PROCEED);                                    // | || [A.4.1] E_CS    ||
  ok = ok && (omni_lmk_handoff_bind_aligned_regbank(                                                                 // | || [A.4.1] E_BN1   ||
                  &cap, &abank, (uint8_t)OMNI_REG_PRIV_SUPERVISOR,                                                   // | || [A.4.1] E_BN2   ||
                  (const omnicode_lmk_handoff_cfg_t *)OMNI_NULL, &err) == OMNI_LMK_HND_PROCEED);                     // | || [A.4.1] E_BN3   ||
  ok = ok && omni_regbank_read(&abank.bank, (int8_t)OMNI_LMK_CSR_GROUND_SLOT, &r1)                                   // | || [A.4.1] E_RD1   ||
      && (r1 == 0x00200000ULL)                                                                                       // | || [A.4.1] E_RD1B  ||
      && omni_regbank_read(&abank.bank, (int8_t)OMNI_LMK_CSR_SYNDROME_SLOT, &r4)                                     // | || [A.4.1] E_RD4   ||
      && (r4 == syn.raw_word)                                                                                        // | || [A.4.1] E_RD4B  ||
      && omni_regbank_read(&abank.bank, (int8_t)OMNI_LMK_CSR_SHIELD_SLOT, &r5)                                       // | || [A.4.1] E_RD5   ||
      && ((r5 >> 32) == 0x3FULL);                                                                                    // | || [A.4.1] E_RD5B  ||
  ok = ok && (omni_lmk_handoff_scrub_on_abort(&cap, &err) == OMNI_LMK_HND_AWAIT)                                     // | || [A.4.1] E_SC1   ||
      && (err == (uint16_t)OMNI_LMK_HND_ERR_SCRUB_AWAIT) && (cap.capsule_fnv1a64 == 0ULL);                           // | || [A.4.1] E_SC2   ||
  return ok ? OMNI_LMK_HND_PROCEED : OMNI_LMK_HND_HALT;                                                            // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: DAR Fault-Localization Table (0x0465..0x046A) ]---------------------------------------------------- | || [A.4.2] DAR     ||
// || | DAR_MAP 1: sec=A.1 | target=handoff.h:O.3 | res=R20 | code=T0.F4C.HANDOFF.VOID_REV | 0xFF                       | || [A.4.2] DAR_1   ||
// || | DAR_MAP 2: sec=A.2 | target=handoff.h:B.1 | res=R20 | code=T0.F4C.HANDOFF.CAP_HI16_OR_LOCK_BREACH | 0xF3        | || [A.4.2] DAR_2   ||
// || | DAR_MAP 3: sec=A.3 | target=handoff.h:B.2 | res=R15 | code=T0.F4C.HANDOFF.CSR_PRIV_OR_CAPSULE_BOUNDS | 0xF9     | || [A.4.2] DAR_3   ||
// || | DAR_MAP 4: sec=A.4 | target=landmarks.h   | res=R5  | code=T0.F4C.HANDOFF.SCRUBBED_OR_AWAIT_HOLD | 0xF5         | || [A.4.2] DAR_4   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis & Composite Leaf 6 Arbiter | Z=0 PROOF ]---------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Macro CPI- clarity, composite audit_verdict() & VALID+SOUND Proof Sheet summary.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Meets A.1..A.4 cleanly in O(1) over 6 sealed joints ahead of Block 5 20B Flight Card synthesis.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exports macro_clarity(), audit_verdict() & self_audit() feeding Block 5 C.1 directly.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Macro Clarity, Composite Audit Verdict & Self-Audit Arbiter ]-------------------------------------- | || [A.5.1] PROOF   ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_cpi_signal                                                        // | || [A.5.1] FN_MAC  ||
omni_lmk_hnd_macro_clarity(void) OMNI_NOEXCEPT {                                                                     // | || [A.5.1] FN_MAC2 ||
  const enum omnicode_lmk_hnd_status g = omni_lmk_hnd_t4_meet(                                                       // | || [A.5.1] MC_1    ||
      omni_lmk_hnd_sec1_always_pass(),                                                                               // | || [A.5.1] MC_2    ||
      omni_lmk_hnd_t4_meet(omni_lmk_hnd_sec2_never_fail(), omni_lmk_hnd_edge_probe()));                              // | || [A.5.1] MC_3    ||
  if ((g == OMNI_LMK_HND_PROCEED) && (OMNI_LMK_HANDOFF_CFG_INJECTED > 0)) {                                          // | || [A.5.1] MC_INJ  ||
    return OMNI_LMK_HND_CPI_CATCH;                                                                                   // | || [A.5.1] MC_INJ2 ||
  }                                                                                                                  // | || [A.5.1] MC_INJ3 ||
  return omni_lmk_hnd_si_to_cpi(g);                                                                                // ==| || [A.5.1] MC_RET  ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_audit_verdict(                                // | || [A.5.1] FN_VRD  ||
    const omnicode_lmk_handoff_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.5.1] ARG_VRD ||
  const enum omnicode_lmk_hnd_status s1 = omni_lmk_hnd_sec1_always_pass();                                           // | || [A.5.1] V_S1    ||
  const enum omnicode_lmk_hnd_status s2 = omni_lmk_hnd_sec2_never_fail();                                            // | || [A.5.1] V_S2    ||
  const enum omnicode_lmk_hnd_status s4 = omni_lmk_hnd_edge_probe();                                                 // | || [A.5.1] V_S4    ||
  const enum omnicode_lmk_hnd_status g = omni_lmk_hnd_t4_meet(s1, omni_lmk_hnd_t4_meet(s2, s4));                     // | || [A.5.1] V_G     ||
  const enum omnicode_lmk_hnd_status s3 = omni_lmk_hnd_triad_gate_core_(                                             // | || [A.5.1] V_S3A   ||
      cfg, OMNI_LMK_HND_SRC_DATA, (g >= OMNI_LMK_HND_AWAIT),                                                         // | || [A.5.1] V_S3B   ||
      (omnicode_lmk_handoff_cfg_t *)OMNI_NULL,                                                                       // | || [A.5.1] V_S3B2  ||
      (omnicode_lmk_hnd_source_t *)OMNI_NULL, (uint16_t *)OMNI_NULL);                                                // | || [A.5.1] V_S3C   ||
  const enum omnicode_lmk_hnd_status m =                                                                             // | || [A.5.1] V_M1    ||
      ((g == OMNI_LMK_HND_PROCEED) && (OMNI_LMK_HANDOFF_CFG_INJECTED > 0)) ? OMNI_LMK_HND_AWAIT : g;                 // | || [A.5.1] V_M2    ||
  return omni_lmk_hnd_t4_meet(m, s3);                                                                              // ==| || [A.5.1] V_RET   ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status                                                            // | || [A.5.1] FN_SA   ||
omni_lmk_hnd_self_audit(void) OMNI_NOEXCEPT {                                                                        // | || [A.5.1] FN_SA2  ||
  const omnicode_lmk_handoff_cfg_t d = omni_lmk_handoff_default_cfg();                                               // | || [A.5.1] SA_CF   ||
  return omni_lmk_hnd_audit_verdict(&d);                                                                           // ==| || [A.5.1] SA_RET  ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies that all four zero-page boot structures fit inside 512 bytes, dirty           : || [A.6] HUMAN     ||
// ||   :   capability masks halt immediately, four CSRs bind cleanly, and abort scrubs leave zero residue behind.      : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: 4x4 freestanding capstone bench pinning 9 static asserts (incl 512B     : || [A.6] ENGINE    ||
// ||   :   zero-page budget), 6-way upstream tripwire, HALT-over-NULL, RegBank bind, scrub & VALID/SOUND Proof Sheet.  : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY] [EXEC] : 20B Flight Card, Sandwich-Effect omni_lmk_handoff_execute() & is_ready().               | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT]     : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail walk.                | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]      : PROOF_CARD, HEADER_ID, SEALED=1 latch & extern "C" closure.                             | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]      : Commit Gate Law (pass_on/rest; zero-mutation fault) & @closing_contract.                | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS]     : Dual-Audience WHY, 4 twin-rail witnesses & Triadic 3rd Key (WEB).                       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] 20B Flight Card, Sandwich-Effect Execution & Readiness Probe | Z=0 PLAY ]----------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, gates execute() via Block 4 & exports omni_lmk_handoff_is_ready().     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures capstone baton 0x7F passes forward only after 512B budget, baton/capsule & CSR checks clear.| || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, enforces HALT-over-Null-Sink dominance & emits 20B Flight Card.         | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich Execution & Readiness Probe ]----------------------------- | || [C.1.1] EXEC    ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_hnd_flight_card_resolved_(                        // | || [C.1.1] FN_FCR1 ||
    const omnicode_lmk_handoff_cfg_t *cfg, omnicode_lmk_hnd_source_t caller_src,                                     // | || [C.1.1] FN_FCR2 ||
    omnicode_lmk_handoff_cfg_t *OMNI_RESTRICT out_res,                                                               // | || [C.1.1] FN_FCR3 ||
    omnicode_lmk_hnd_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_FCR4 ||
    omnicode_lmk_handoff_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FCR5 ||
  omnicode_lmk_handoff_cfg_t res = omni_lmk_handoff_default_cfg();                                                   // | || [C.1.1] RES_CF  ||
  omnicode_lmk_hnd_source_t src = OMNI_LMK_HND_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  uint16_t err = 0U;                                                                                                 // | || [C.1.1] RES_ER  ||
  const enum omnicode_lmk_hnd_status s1 = omni_lmk_hnd_sec1_always_pass();                                           // | || [C.1.1] S1      ||
  const enum omnicode_lmk_hnd_status s2 = omni_lmk_hnd_sec2_never_fail();                                            // | || [C.1.1] S2      ||
  const enum omnicode_lmk_hnd_status s4 = omni_lmk_hnd_edge_probe();                                                 // | || [C.1.1] S4      ||
  const enum omnicode_lmk_hnd_status g = omni_lmk_hnd_t4_meet(s1, omni_lmk_hnd_t4_meet(s2, s4));                     // | || [C.1.1] GND     ||
  const enum omnicode_lmk_hnd_status s3 = omni_lmk_hnd_triad_gate_core_(                                             // | || [C.1.1] S3_1    ||
      cfg, caller_src, (g >= OMNI_LMK_HND_AWAIT), &res, &src, &err);                                                 // | || [C.1.1] S3_2    ||
  const enum omnicode_lmk_hnd_cpi_signal mcpi =                                                                      // | || [C.1.1] MC_1    ||
      ((g == OMNI_LMK_HND_PROCEED) && (OMNI_LMK_HANDOFF_CFG_INJECTED > 0))                                           // | || [C.1.1] MC_2    ||
      ? OMNI_LMK_HND_CPI_CATCH : omni_lmk_hnd_si_to_cpi(g);                                                          // | || [C.1.1] MC_3    ||
  const enum omnicode_lmk_hnd_status fin = omni_lmk_hnd_t4_meet(omni_lmk_hnd_cpi_to_si(mcpi), s3);                   // | || [C.1.1] FIN     ||
  const uint8_t cmt = (fin >= OMNI_LMK_HND_AWAIT) ? 1U : 0U;                                                         // | || [C.1.1] CMT     ||
  const uint8_t btn = (cmt != 0U) ? (uint8_t)OMNI_LMK_HND_CUMULATIVE_MASK : 0U;                                      // | || [C.1.1] BTN     ||
  if (out_card == OMNI_NULL) { return omni_lmk_hnd_t4_meet(fin, OMNI_LMK_HND_ROLLBACK); }                            // | || [C.1.1] NUL_C   ||
  if (cmt != 0U) {                                                                                                   // | || [C.1.1] W_OK    ||
    if (out_res != OMNI_NULL) { *out_res = res; }                                                                    // | || [C.1.1] W_CF    ||
    if (out_src != OMNI_NULL) { *out_src = src; }                                                                    // | || [C.1.1] W_SR    ||
  }                                                                                                                  // | || [C.1.1] E_WOK   ||
  out_card->interface_rev = (uint32_t)OMNI_LMK_HANDOFF_INTERFACE_REV;                                                // | || [C.1.1] C_RV    ||
  out_card->leaf_bit = (uint16_t)OMNI_LMK_HND_LEAF_BIT;                                                              // | || [C.1.1] C_BT    ||
  out_card->err_code = err;                                                                                          // | || [C.1.1] C_ER    ||
  out_card->mode_mask = res.mode_mask;                                                                               // | || [C.1.1] C_MD    ||
  out_card->source = (uint8_t)src;                                                                                   // | || [C.1.1] C_SR    ||
  out_card->strict_csr = res.strict_csr_bind;                                                                        // | || [C.1.1] C_CS    ||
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
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_flight_card_from(                         // | || [C.1.1] FN_FCF1 ||
    const omnicode_lmk_handoff_cfg_t *cfg, omnicode_lmk_hnd_source_t caller_src,                                     // | || [C.1.1] FN_FCF2 ||
    omnicode_lmk_handoff_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FCF3 ||
  return omni_lmk_hnd_flight_card_resolved_(                                                                         // | || [C.1.1] FCF_1   ||
      cfg, caller_src, (omnicode_lmk_handoff_cfg_t *)OMNI_NULL,                                                      // | || [C.1.1] FCF_2   ||
      (omnicode_lmk_hnd_source_t *)OMNI_NULL, out_card);                                                           // ==| || [C.1.1] FCF_3   ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_flight_card(                              // | || [C.1.1] FN_FC1  ||
    const omnicode_lmk_handoff_cfg_t *cfg,                                                                           // | || [C.1.1] FN_FC2  ||
    omnicode_lmk_handoff_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FC3  ||
  return omni_lmk_handoff_flight_card_from(cfg, OMNI_LMK_HND_SRC_DATA, out_card);                                  // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_execute_from(                             // | || [C.1.1] FN_EF1  ||
    const omnicode_lmk_handoff_cfg_t *cfg, omnicode_lmk_hnd_source_t caller_src,                                     // | || [C.1.1] FN_EF2  ||
    omnicode_lmk_handoff_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [C.1.1] FN_EF3  ||
    omnicode_lmk_hnd_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EF4  ||
    omnicode_lmk_handoff_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_EF5  ||
  omnicode_lmk_handoff_cfg_t res = omni_lmk_handoff_default_cfg();                                                   // | || [C.1.1] EX_CF   ||
  omnicode_lmk_hnd_source_t src = OMNI_LMK_HND_SRC_FALLBACK;                                                         // | || [C.1.1] EX_SR   ||
  omnicode_lmk_handoff_flight_card_t card;                                                                           // | || [C.1.1] EX_CD   ||
  const enum omnicode_lmk_hnd_status st =                                                                            // | || [C.1.1] EX_ST1  ||
      omni_lmk_hnd_flight_card_resolved_(cfg, caller_src, &res, &src, &card);                                        // | || [C.1.1] EX_ST2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NL   ||
    const enum omnicode_lmk_hnd_status fin = omni_lmk_hnd_t4_meet(st, OMNI_LMK_HND_ROLLBACK);                        // | || [C.1.1] EX_NF   ||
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
OMNI_NODISCARD static inline enum omnicode_lmk_hnd_status omni_lmk_handoff_execute(                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_lmk_handoff_cfg_t *cfg, omnicode_lmk_handoff_cfg_t *OMNI_RESTRICT out_cfg,                        // | || [C.1.1] FN_EX2  ||
    omnicode_lmk_hnd_source_t *OMNI_RESTRICT out_src,                                                                // | || [C.1.1] FN_EX3  ||
    omnicode_lmk_handoff_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_EX4  ||
  return omni_lmk_handoff_execute_from(cfg, OMNI_LMK_HND_SRC_DATA, out_cfg, out_src, out_card);                    // ==| || [C.1.1] EX_GO   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline bool omni_lmk_handoff_is_ready(void) OMNI_NOEXCEPT {                                    // | || [C.1.1] FN_RDY  ||
  const omnicode_lmk_handoff_cfg_t d = omni_lmk_handoff_default_cfg();                                               // | || [C.1.1] RD_CF   ||
  omnicode_lmk_handoff_flight_card_t c;                                                                              // | || [C.1.1] RD_CD   ||
  return (omni_lmk_handoff_flight_card(&d, &c) >= OMNI_LMK_HND_AWAIT)                                                // | || [C.1.1] RD_OK1  ||
      && (c.commit_ok != 0U) && (c.baton_mask == (uint8_t)OMNI_LMK_HND_CUMULATIVE_MASK);                           // ==| || [C.1.1] RD_OK2  ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 6 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 64B baton, 256B capsule & CSR bind ok; baton 0x7F )    | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR/CATCH : AWAIT:0 -> abort scrub, fallback or narrowed mode; 0x046A )       | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR/THROW : ROLLBACK:-1 -> bad seal, capsule, CSR priv or cfg; 0x0467..69 )   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> dirty hi16, zero-page, void rev or lock; 0x0465..0x0466 )  | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail   : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT).       | || [C.2.2] DBL_RL  ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X on faults.     | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & SEALED=1 Latch, and Extern-C Closure | Z=0 RECORD ]--------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 6 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives landmarks.h, Track 2 boot & ASM TUs verifiable Leaf 6 identity & clean C++ closure.           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATON=0x7F -> landmarks.h                                   | || [C.3.1] PC_BAT  ||
#define OMNI_LMK_HANDOFF_HEADER_ID "omnicode.track0.bedrock.landmarks.handoff.h"                                     // | || [C.3.1] SEAL_ID ||
#define OMNI_LMK_HANDOFF_SEALED OMNI_U_CONST(1)                                                                    // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x7F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving the 64B baton, 256B capsule, 512B zero-page pin &  : || [C.5] HUMAN     ||
// ||   :   4-CSR RegBank bind stand sound before passing capstone baton 0x7F to landmarks.h.                           : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over 6 cross-floor sealed joints,   : || [C.5] ENGINE    ||
// ||   :   exporting OMNI_LMK_HANDOFF_HEADER_ID/SEALED and closing extern "C" ahead of landmarks/landmarks.h.          : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 64B baton, 256B capsule & CSR bind ok, baton 0x7F out.       : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; abort scrub, fallback or narrowed mode (0x046A).         : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad seal, capsule, CSR priv or cfg (0x0467..0x0469).  : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; dirty hi16, zero-page, void rev or SEAL_LOCK disarm (0465..66).  : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Matthew 16:14 (open:WEB) [C97.123[000+-]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "They said, "Some say John the Baptizer, some, Elijah, and others, Jeremiah, or one of the prophets.""      : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_LANDMARKS_HANDOFF_H */
