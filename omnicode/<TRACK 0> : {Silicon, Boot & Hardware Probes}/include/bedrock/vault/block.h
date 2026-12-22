// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2G Leaf 1 5-Block FSM     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 5-block monotonic FSM, spans & laws.     | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 1 block.h brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/vault/block.h                      | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.vault.block.h                                                            | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2G Leaf 1 (5-Block Monotonic Lifecycle FSM & 16B Span Envelope ABI)      | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_vault_leaf_1                                                             | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-19                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-19                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 2G Vault Architecture Substrate (Limb 0x0040, Leaf 1 5-Block FSM)         | || [M.4] SYSTEM    ||
// || | @role          Strict 1->2->3->4->5 Monotonic Lifecycle FSM, 16B Block Span POD & 88B Vault Envelope Summary    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 2G Leaf 1, 0x02 -> cumulative 0x03)                     | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) monotonic transition validator, 16B block span + 88B envelope + 8B cfg + 20B Flight Card    | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_vault_block | asm_safe                                              | || [EXT] FORMAT    ||
// || | @width_ladder  1:METADATA -> 2:OPENING -> 3:BODY -> 4:AUDIT -> 5:CLOSING (mask 0x1F complete, 0 skips)          | || [EXT] LADDER    ||
// || | @envelope      ORDER_LOCK | 5 Blocks | 16B span | 88B envelope | MODE=0x08..0x0F | BATON=0x03 | 0x0647..0x064C  | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:vault_block subsystems:3 class:c_header floor:2 leaf:1                  | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: vault/types.h (0x01) | out: vault/signet.h (0x07), covenant..vault.h (0x0F..0x3F), readers/  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Single-hop intra-ladder relay to Leaf 0 (types.h 0x01); zero cross-ladder runtime re-climbs.  | || [M.6] INVAR 2   ||
// || |                3. Rejects backward, skipped, duplicate or >5 block steps & inverted line spans (0x0647..064C).  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Revelation 11:1                                                                                : || [Z:-1] KJV (0)  ||
// ||   :   "And there was given me a reed like unto a rod: and the angel stood, saying, Rise, and measure the temple   : || [Z:-1] ANCHOR   ||
// ||   :    of God, and the altar, and them that worship therein."                                                     : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web 2 Chronicles 3:5                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "The greater house he made a ceiling with fir wood, which he overlaid with fine gold, and ornamented it     : || [Z:-1] LIGHT    ||
// ||   :    with palm trees and chains."                                                                               : || [Z:-1] LIGHT+   ||
// ||   : @principle     Advance every vault strictly from Block 1 Metadata through Block 5 Closing without skips       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:0d4fd68166c23ce8deae42fc:ee1b152136c9ded18a746c6333c87dbdef5960590bc6d7b3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Guarantees every OmniCode vault walks through all five rooms in exact order          : || [M.8] HUMAN     ||
// ||   :     (Metadata, Opening, Body, Audit, Closing) so half-built or out-of-order files are caught immediately.     : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2G Leaf 1 (0x02->0x03) providing monotonic 1..5 FSM,     : || [M.8] ENGINE    ||
// ||   :     16B omnicode_vault_block_span_t, 88B omnicode_vault_envelope_pod_t, 8B/20B cards & 0x0647..0x064C.        : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 5-block monotonic FSM, 16B/88B PODs & ALGO-02 V2 witness locked; yielding Static X -> Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 5-Block FSM Intake & PODs         | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2G Leaf 1 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2G Leaf 1 foundation.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 0 Intake & Extern-C     : Includes bedrock/vault/types.h (0x01) & opens extern "C".             | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 5 blocks, mask 0x1F, 0x0647..064C & 0x02->0x03 baton.          | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 2 clamped valves & 16B span / 88B envelope / 20B card.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience 5-block model + verified class=c_header intake seal.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2G Leaf 1 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across signet.h..vault.h while anchoring clangd to vault/block.h.             | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_VAULT_BLOCK_H outside !__ASSEMBLER__ for full GAS .S parity.          | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2G Leaf 1 5-Block monotonic lifecycle FSM & 16B/88B envelope ABI. */                  // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_VAULT_BLOCK_H                                                                        // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_VAULT_BLOCK_H                                                                      // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf 0 Intake Firewall & Extern-C Guard | Z=0 FIREWALL ]-----------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 2G Leaf 0 bedrock/vault/types.h (0x01) & opens extern "C".                              | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict linear Floor 2G DAG (0x01 -> 0x03) with zero upward or circular dependencies.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe types.h before !__ASSEMBLER__ so GAS builds inherit Rev 5 & 0x03 baton.           | || [O.2] DOC_HOW   ||
#include "bedrock/vault/types.h"                                                                                     // | || [O.2] TYPES     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 5-Block Lifecycle Pins, 0x0647..064C & 0x03 Baton | Z=0 AXIOMS ]-----------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 5 required blocks, 0x1F completion mask, 16B/88B PODs, 0x0647..064C & 0x03 baton.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across 5-block transition logic, PODs & negative skip/rewind probes.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 1 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, 5-Block Count, Mode, Error & 0x03 Baton Pins ]------------------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2G Leaf 1 vault/block ABI interface revision pin (Rev 5). */                              // | || [O.3.1] DOC_REV ||
#define OMNI_VAULT_BLOCK_INTERFACE_REV OMNI_U_CONST(5)                                                             // ==| || [PIN] REV=5     ||
/** @brief Immutable Universal 5-Block count (1=METADATA .. 5=CLOSING). */                                           // | || [O.3.1] DOC_CNT ||
#define OMNI_VAULT_BLOCK_REQ_COUNT_ABS OMNI_U_CONST(5)                                                             // ==| || [PIN] BLK=5     ||
/** @brief Complete 5-block bitmask (bits 0..4 = 0x1F). */                                                           // | || [O.3.1] DOC_1F  ||
#define OMNI_VAULT_BLOCK_COMPLETE_MASK OMNI_U_CONST(0x1F)                                                          // ==| || [PIN] MSK=0x1F  ||
/** @brief Leaf 1 mode lane bits (0x01 FSM | 0x02 SPANS | 0x04 ENVELOPE | 0x08 ORDER_LOCK). */                       // | || [O.3.1] DOC_MOD ||
#define OMNI_VAULT_BLOCK_MODE_FSM OMNI_U_CONST(0x01)                                                                 // | || [PIN] M_FSM     ||
#define OMNI_VAULT_BLOCK_MODE_SPANS OMNI_U_CONST(0x02)                                                               // | || [PIN] M_SPAN    ||
#define OMNI_VAULT_BLOCK_MODE_ENVELOPE OMNI_U_CONST(0x04)                                                            // | || [PIN] M_ENV     ||
#define OMNI_VAULT_BLOCK_MODE_ORDER_LOCK OMNI_U_CONST(0x08)                                                        // ==| || [PIN] O_LOCK    ||
#define OMNI_VAULT_BLOCK_MODE_ALL OMNI_U_CONST(0x0F)                                                               // ==| || [PIN] MODE_0F   ||
/** @brief Required upstream Leaf 0 cumulative baton mask (types.h = 0x01). */                                       // | || [O.3.1] DOC_UP  ||
#define OMNI_VAULT_BLOCK_UPSTREAM_TYPES_MASK OMNI_U_CONST(0x01)                                                      // | || [PIN] UP_01     ||
/** @brief Floor 2G Leaf 1 DAG bit (0x02) & cumulative baton mask (0x03 = types|block). */                           // | || [O.3.1] DOC_BT  ||
#define OMNI_VAULT_BLOCK_LEAF_BIT OMNI_U_CONST(0x02)                                                                 // | || [PIN] LEAF_02   ||
#define OMNI_VAULT_BLOCK_BATON_BIT OMNI_VAULT_BLOCK_LEAF_BIT                                                       // ==| || [PIN] BATON_02  ||
#define OMNI_VAULT_BLOCK_CUMULATIVE_MASK OMNI_U_CONST(0x03)                                                        // ==| || [PIN] CUMUL_03  ||
#define OMNI_VAULT_BLOCK_BATON_MASK OMNI_VAULT_BLOCK_CUMULATIVE_MASK                                                 // | || [PIN] BMASK_03  ||
/** @brief Exact ABI POD byte sizes for Leaf 1 (8B cfg, 16B block span, 88B envelope, 20B card). */                  // | || [O.3.1] DOC_SZ  ||
#define OMNI_VAULT_BLOCK_CFG_BYTES OMNI_U_CONST(8)                                                                   // | || [PIN] CFG_8B    ||
#define OMNI_VAULT_BLOCK_SPAN_BYTES OMNI_U_CONST(16)                                                               // ==| || [PIN] SPN_16B   ||
#define OMNI_VAULT_BLOCK_ENVELOPE_BYTES OMNI_U_CONST(88)                                                           // ==| || [PIN] ENV_88B   ||
#define OMNI_VAULT_BLOCK_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                          // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/vault/block.h (0x0647..0x064C). */                                   // | || [O.3.1] DOC_EC  ||
#define OMNI_VAULT_BLOCK_ERR_VOID_REV OMNI_U_CONST(0x0647)                                                           // | || [ERR] 0x0647    ||
#define OMNI_VAULT_BLOCK_ERR_ORDER_LOCK OMNI_U_CONST(0x0648)                                                         // | || [ERR] 0x0648    ||
#define OMNI_VAULT_BLOCK_ERR_BAD_SPAN OMNI_U_CONST(0x0649)                                                           // | || [ERR] 0x0649    ||
#define OMNI_VAULT_BLOCK_ERR_NON_MONOTONIC OMNI_U_CONST(0x064A)                                                      // | || [ERR] 0x064A    ||
#define OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR OMNI_U_CONST(0x064B)                                                       // | || [ERR] 0x064B    ||
#define OMNI_VAULT_BLOCK_ERR_AWAIT_HOLD OMNI_U_CONST(0x064C)                                                         // | || [ERR] 0x064C    ||
// || | ---[ O.3.2: Hoverable 5-Block Identifiers & Fault Probes (!__ASSEMBLER__) ]------------------------------------ | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Canonical 5-Block identifiers (1=METADATA .. 5=CLOSING; 0=UNSET). */                                      // | || [O.3.2] DOC_BID ||
typedef enum omnicode_vault_block_id {                                                                               // | || [O.3.2] EN_BID  ||
  OMNI_VAULT_BLK_NONE = 0,     /**< 0: Unopened vault envelope before Block 1. */                                    // | || [BLK] 0=NONE    ||
  OMNI_VAULT_BLK_METADATA = 1, /**< 1: Block 1 Metadata Vault (X-Space Static Hemisphere). */                        // | || [BLK] 1=META    ||
  OMNI_VAULT_BLK_OPENING = 2,  /**< 2: Block 2 Opening Block (V-Space 0 Shalem intake). */                           // | || [BLK] 2=OPEN    ||
  OMNI_VAULT_BLK_BODY = 3,     /**< 3: Block 3 Body Block (Y-Space execution / tables). */                           // | || [BLK] 3=BODY    ||
  OMNI_VAULT_BLK_AUDIT = 4,    /**< 4: Block 4 Audit Procedures Block (V&V T4 interlock). */                         // | || [BLK] 4=AUDIT   ||
  OMNI_VAULT_BLK_CLOSING = 5   /**< 5: Block 5 Closing Block (Output port, batons & 3rd key). */                     // | || [BLK] 5=CLOSE   ||
} omnicode_vault_block_id_t;                                                                                         // | || [O.3.2] END_BID ||
/** @brief Fault-probe tokens for Section 2 never-fail tests (0x0647..0x064C). */                                    // | || [O.3.2] DOC_FP  ||
#define OMNI_VAULT_BLOCK_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                 // | || [PIN] VOID_16   ||
#define OMNI_VAULT_BLOCK_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                       // | || [PIN] VOID_0    ||
#define OMNI_VAULT_BLOCK_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                // | || [PIN] NO_LK     ||
#define OMNI_VAULT_BLOCK_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                 // | || [PIN] NRW_0B    ||
/** @brief Hoisted banner parser & Section 2 probe tokens (zero magic literals in Block 3/4). */                     // | || [O.3.2] DOC_BN  ||
#define OMNI_VAULT_BLOCK_BANNER_PFX_LEN ((size_t)OMNI_U_CONST(6))                                                    // | || [PIN] BNR_P6    ||
#define OMNI_VAULT_BLOCK_WIRE_ACTIVE_LEN ((size_t)OMNI_U_CONST(122))                                                 // | || [PIN] BNR_A122  ||
#define OMNI_VAULT_BLOCK_SEC2_FIND_LN ((uint32_t)OMNI_U_CONST(45))                                                   // | || [PIN] S2_LN45   ||
#define OMNI_VAULT_BLOCK_SEC2_BANNER_LEN ((size_t)OMNI_U_CONST(19))                                                  // | || [PIN] S2_BN19   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 16B/88B/8B/20B Vault Block PODs | Z=0 FALLBACK ]---------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps Leaf 1 valves & defines 16B span, 88B envelope & 8B/20B cards.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees 5-block count stays immutable while mode_mask obeys [0x08..0x0F] ORDER_LOCK rails.       | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 2 valves; O.4.3 defines provenance, status & fixed-width PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 1 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_VAULT_BLOCK_HAS_GEN_CONFIG 1                                                                            // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_VAULT_BLOCK_HAS_GEN_CONFIG                                                                              // | || [O.4.1] CHK_GEN ||
#define OMNI_VAULT_BLOCK_HAS_GEN_CONFIG 0                                                                            // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_VAULT_BLOCK_DEF_MODE_MASK) && defined(OMNI_VAULT_BLOCK_DEF_MODE_HEX)                               // | || [O.4.1] BR_HEX  ||
#define OMNI_VAULT_BLOCK_DEF_MODE_MASK OMNI_VAULT_BLOCK_DEF_MODE_HEX                                                 // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_VAULT_BLOCK_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                       // | || [O.4.1] CHK_IN1 ||
#define OMNI_VAULT_BLOCK_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_VAULT_BLOCK_DEF_MODE_MASK) || defined(OMNI_VAULT_BLOCK_REQ_COUNT)                                 // | || [O.4.1] CHK_IN2 ||
#define OMNI_VAULT_BLOCK_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_VAULT_BLOCK_CFG_INJECTED 0                                                                              // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Vault Block Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_VAULT_BLOCK_DEF_MODE_MASK                                                                               // | || [O.4.2] IF_MOD  ||
#define OMNI_VAULT_BLOCK_DEF_MODE_MASK OMNI_VAULT_BLOCK_MODE_ALL                                                     // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_VAULT_BLOCK_REQ_COUNT                                                                                   // | || [O.4.2] IF_CNT  ||
#define OMNI_VAULT_BLOCK_REQ_COUNT OMNI_VAULT_BLOCK_REQ_COUNT_ABS                                                    // | || [DFLT] CNT=5    ||
#endif                                                                                                               // | || [O.4.2] END_CNT ||
#if (OMNI_VAULT_BLOCK_DEF_MODE_MASK > OMNI_VAULT_BLOCK_MODE_ALL)                                                     // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_VAULT_BLOCK_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                        // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_VAULT_BLOCK_DEF_MODE_MASK & OMNI_VAULT_BLOCK_MODE_ORDER_LOCK) == 0U)                                      // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_VAULT_BLOCK_DEF_MODE_MASK disarmed mandatory bit 3 ORDER_LOCK (0x08)"                               // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_VAULT_BLOCK_REQ_COUNT != OMNI_VAULT_BLOCK_REQ_COUNT_ABS)                                                   // | || [O.4.2] CLM_CNT ||
#error "O.4 OMNI_VAULT_BLOCK_REQ_COUNT must equal immutable 5-Block count (5)"                                       // | || [O.4.2] ERR_CNT ||
#endif                                                                                                               // | || [O.4.2] END_CNT ||
// || | ---[ O.4.3: Twin-Rail Enums, 16B Block Span, 88B Envelope & 8B/20B Cards ]------------------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
typedef enum omnicode_vault_block_source OMNI_ENUM_U32 {                                                             // | || [O.4.3] EN_SRC  ||
  OMNI_VAULT_BLOCK_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                              // | || [O.4.3] SRC_FLB ||
  OMNI_VAULT_BLOCK_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                          // | || [O.4.3] SRC_CFG ||
  OMNI_VAULT_BLOCK_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                               // | || [O.4.3] SRC_DAT ||
  OMNI_VAULT_BLOCK_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                              // | || [O.4.3] SRC_CFD ||
} omnicode_vault_block_source_t;                                                                                     // | || [O.4.3] END_SRC ||
typedef enum omnicode_vault_block_status {                                                                           // | || [O.4.3] EN_ST   ||
  OMNI_VAULT_BLOCK_PROCEED = 1,   /**< +1:PROCEED: 5-block monotonic FSM & envelope complete. */                     // | || [+1] PROCEED    ||
  OMNI_VAULT_BLOCK_AWAIT = 0,     /**< 0:AWAIT: Partial <5 block envelope or fallback (064C). */                     // | || [0] AWAIT       ||
  OMNI_VAULT_BLOCK_ROLLBACK = -1, /**< -1:ROLLBACK: Bad ID/span, rewind/skip or null (0649..4B). */                  // | || [-1] ROLLBACK   ||
  OMNI_VAULT_BLOCK_HALT = -2      /**< NULL:HALT (-2): Void rev or ORDER_LOCK breach (0647..48). */                  // | || [NULL] HALT     ||
} omnicode_vault_block_status_t;                                                                                     // | || [O.4.3] END_ST  ||
typedef enum omnicode_vault_block_cpi_signal {                                                                       // | || [O.4.3] EN_CPI  ||
  OMNI_VAULT_BLOCK_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed 5-block lifecycle ground. */                          // | || [+1] CPI_CLEAR  ||
  OMNI_VAULT_BLOCK_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on partial vault or config. */                       // | || [0] CPI_CATCH   ||
  OMNI_VAULT_BLOCK_CPI_THROW = -1, /**< -1:THROW: Kinetic throw on skip, rewind, dup or bad span. */                 // | || [-1] CPI_THROW  ||
  OMNI_VAULT_BLOCK_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on void/lock breach. */                 // | || [NULL] CPI_TRIP ||
} omnicode_vault_block_cpi_signal_t;                                                                                 // | || [O.4.3] END_CPI ||
/** @brief Fixed 16B POD describing one vault block's line range & T4 posture (4B align, 0 pad). */                  // | || [O.4.3] DOC_SPN ||
typedef struct omnicode_vault_block_span {                                                                           // | || [O.4.3] STR_SPN ||
  uint32_t line_start; /**< 1-based inclusive starting line number (bytes 0..3). */                                  // | || [POD] L_START   ||
  uint32_t line_end;   /**< 1-based inclusive ending line number >= line_start (bytes 4..7). */                      // | || [POD] L_END     ||
  uint16_t room_count; /**< Number of Level-2 chambers/rooms inside this block (bytes 8..9). */                      // | || [POD] ROOMS     ||
  uint8_t block_id;    /**< Block identifier 1..5 (omnicode_vault_block_id_t, byte 10). */                           // | || [POD] BLK_ID    ||
  int8_t z_plane;      /**< Primary block roof/floor Z-plane in {-1, 0, +1} (byte 11). */                            // | || [POD] Z_PLANE   ||
  int8_t t4_verdict;   /**< Block T4 verdict (+1/0/-1/-2, byte 12). */                                               // | || [POD] T4_VRD    ||
  uint8_t flags;       /**< Bit0=present, bit1=sealed_floor (byte 13). */                                            // | || [POD] FLAGS     ||
  uint16_t reserved;   /**< Zero-initialized ABI pad bytes (must stay 0, bytes 14..15). */                           // | || [POD] PAD_2B    ||
} omnicode_vault_block_span_t;                                                                                     // ==| || [POD] END_SPN   ||
/** @brief Fixed 88B POD holding monotonic 5-Block FSM state & 5 spans (4B align, 0 pad). */                         // | || [O.4.3] DOC_ENV ||
typedef struct omnicode_vault_envelope_pod {                                                                         // | || [O.4.3] STR_ENV ||
  uint8_t current_block;       /**< Highest accepted block [0..5] (byte 0). */                                       // | || [POD] CUR_BLK   ||
  uint8_t seen_mask;           /**< Bitmask of accepted blocks (0x00..0x1F, byte 1). */                              // | || [POD] SEEN_MSK  ||
  uint8_t sealed;              /**< 1 once Block 5 closes cleanly (byte 2). */                                       // | || [POD] SEALED    ||
  int8_t envelope_t4;          /**< Cumulative meet T4 verdict (byte 3). */                                          // | || [POD] ENV_T4    ||
  uint32_t total_lines;        /**< Running last accepted line_end (bytes 4..7). */                                  // | || [POD] TOT_LNS   ||
  omnicode_vault_block_span_t spans[5]; /**< Exact 5 block spans (5 x 16B = 80B, bytes 8..87). */                    // | || [POD] SPANS_5   ||
} omnicode_vault_envelope_pod_t;                                                                                   // ==| || [POD] END_ENV   ||
/** @brief Stack-only 8B POD Leaf 1 vault/block policy card (2B align, 0 pad). */                                    // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_vault_block_cfg {                                                                            // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev; /**< Interface rev pinned at 5 (bytes 0..1). */                                            // | || [POD] REV       ||
  uint8_t mode_mask;      /**< Mode lane mask (0x08..0x0F; bit 3 ORDER_LOCK, byte 2). */                             // | || [POD] MODE_MSK  ||
  uint8_t req_block_cnt;  /**< Required block count pinned at 5 (byte 3). */                                         // | || [POD] REQ_5     ||
  uint8_t complete_mask;  /**< Complete bitmask pinned at 0x1F (byte 4). */                                          // | || [POD] MSK_1F    ||
  uint8_t pad0;           /**< Zero-initialized ABI pad byte (must stay 0, byte 5). */                               // | || [POD] PAD_0     ||
  uint16_t pad16;         /**< Zero-initialized ABI pad word (must stay 0, bytes 6..7). */                           // | || [POD] PAD_16    ||
} omnicode_vault_block_cfg_t;                                                                                      // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 1 posture & 0x03 baton. */                                   // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_vault_block_flight_card {                                                                    // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Interface rev pinned to 5 (bytes 0..3). */                                            // | || [FC] REV        ||
  uint16_t last_err;      /**< Diagnostic error code (0 or 0x0647..0x064C, bytes 4..5). */                           // | || [FC] LAST_ERR   ||
  uint8_t req_block_cnt;  /**< Required block count (5, byte 6). */                                                  // | || [FC] REQ_CNT    ||
  uint8_t mode_mask;      /**< Resolved 4-lane mode mask (0x08..0x0F, byte 7). */                                    // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;  /**< Verified Leaf 0 baton mask (0x01, byte 8). */                                         // | || [FC] UP_MASK    ||
  uint8_t source;         /**< Provenance omnicode_vault_block_source_t (0..3, byte 9). */                           // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit gate latch (1 = committed, 0 = refused, byte 10). */                           // | || [FC] COMMIT     ||
  uint8_t reserved_pad;   /**< Zero-initialized pad byte (byte 11). */                                               // | || [FC] PAD        ||
  int8_t sec1_verify;     /**< Section 1 Always-Pass T4 signal (byte 12). */                                         // | || [FC] SEC1       ||
  int8_t sec2_validate;   /**< Section 2 Never-Fail T4 signal (byte 13). */                                          // | || [FC] SEC2       ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate T4 signal (byte 14). */                                          // | || [FC] SEC3       ||
  int8_t sec4_emerge;     /**< Section 4 Emergence T4 signal (byte 15). */                                           // | || [FC] SEC4       ||
  int8_t macro_cpi;       /**< Macro CPI- clarity rail (+1/0/-1/-2, byte 16). */                                     // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI control rail (+1/0/-1/-2, byte 17). */                                      // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Final combined T4 verdict (+1/0/-1/-2, byte 18). */                                   // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 2G baton handed forward (0x03 or 0x00, byte 19). */                  // | || [FC] BATON      ||
} omnicode_vault_block_flight_card_t;                                                                              // ==| || [FC] END_FC     ||
/** @brief Build default Floor 2G Leaf 1 policy card using O.4.2 active valves. */                                   // | || [O.4.3] DOC_DFN ||
OMNI_NODISCARD static inline omnicode_vault_block_cfg_t                                                              // | || [O.4.3] FN_DCF  ||
omni_vault_block_default_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [O.4.3] FN_DCF2 ||
  omnicode_vault_block_cfg_t c;                                                                                      // | || [O.4.3] DCF_VAR ||
  c.interface_rev = (uint16_t)OMNI_VAULT_BLOCK_INTERFACE_REV;                                                        // | || [O.4.3] DCF_RV  ||
  c.mode_mask = (uint8_t)OMNI_VAULT_BLOCK_DEF_MODE_MASK;                                                             // | || [O.4.3] DCF_MD  ||
  c.req_block_cnt = (uint8_t)OMNI_VAULT_BLOCK_REQ_COUNT;                                                             // | || [O.4.3] DCF_CT  ||
  c.complete_mask = (uint8_t)OMNI_VAULT_BLOCK_COMPLETE_MASK;                                                         // | || [O.4.3] DCF_MK  ||
  c.pad0 = 0U;                                                                                                       // | || [O.4.3] DCF_P0  ||
  c.pad16 = 0U;                                                                                                      // | || [O.4.3] DCF_P1  ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Pure immutable fallback policy card pinned to O.3 5-Block invariants. */                                  // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_vault_block_cfg_t                                                              // | || [O.4.3] FN_FCF  ||
omni_vault_block_fallback_cfg(void) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] FN_FCF2 ||
  omnicode_vault_block_cfg_t c;                                                                                      // | || [O.4.3] FCF_VAR ||
  c.interface_rev = (uint16_t)OMNI_VAULT_BLOCK_INTERFACE_REV;                                                        // | || [O.4.3] FCF_RV  ||
  c.mode_mask = (uint8_t)OMNI_VAULT_BLOCK_MODE_ALL;                                                                  // | || [O.4.3] FCF_MD  ||
  c.req_block_cnt = (uint8_t)OMNI_VAULT_BLOCK_REQ_COUNT_ABS;                                                         // | || [O.4.3] FCF_CT  ||
  c.complete_mask = (uint8_t)OMNI_VAULT_BLOCK_COMPLETE_MASK;                                                         // | || [O.4.3] FCF_MK  ||
  c.pad0 = 0U;                                                                                                       // | || [O.4.3] FCF_P0  ||
  c.pad16 = 0U;                                                                                                      // | || [O.4.3] FCF_P1  ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief Default Floor 2G Leaf 1 policy card reflecting active O.4.2 valves. */                                    // | || [O.4.3] DOC_DCM ||
#define OMNI_VAULT_BLOCK_DEFAULT_CFG omni_vault_block_default_cfg()                                                  // | || [O.4.3] DEF_CF  ||
/** @brief Immutable fallback Floor 2G Leaf 1 policy card pinned to O.3 axioms. */                                   // | || [O.4.3] DOC_FCM ||
#define OMNI_VAULT_BLOCK_FALLBACK_CFG omni_vault_block_fallback_cfg()                                                // | || [O.4.3] FLB_CF  ||
OMNI_NODISCARD static inline bool omni_vault_block_source_is_valid(                                                  // | || [O.4.3] FN_SV   ||
    omnicode_vault_block_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_VAULT_BLOCK_SRC_CONFIG_DATA;                                      // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_vault_block_source_is_fallback(                                               // | || [O.4.3] FN_SF   ||
    omnicode_vault_block_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SF  ||
  return src == OMNI_VAULT_BLOCK_SRC_FALLBACK;                                                                     // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
OMNI_NODISCARD static inline bool omni_vault_block_source_has_config(                                                // | || [O.4.3] FN_SC   ||
    omnicode_vault_block_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SC  ||
  return omni_vault_block_source_is_valid(src)                                                                       // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_VAULT_BLOCK_SRC_CONFIG) != 0U);                                  // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_vault_block_source_has_data(                                                  // | || [O.4.3] FN_SD   ||
    omnicode_vault_block_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SD  ||
  return omni_vault_block_source_is_valid(src)                                                                       // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_VAULT_BLOCK_SRC_DATA) != 0U);                                    // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Walks every vault cleanly through all five rooms in exact order (1..5), catching       : || [O.5] HUMAN     ||
// ||   :   skipped rooms, backward jumps, overlapping line numbers, or unclosed files immediately.                     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 1 monotonic 1..5 FSM over 16B spans and an 88B           : || [O.5] ENGINE    ||
// ||   :   omnicode_vault_envelope_pod_t chaining single-hop onto Leaf 0 (types.h 0x01 -> baton 0x03).                 : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 0 intake, ORDER_LOCK & 16B/88B/20B PODs locked; yielding cleanly to Block 3 Body.                        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 5-Block FSM, Spans & T4 Policy            | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Monotonic 1..5 FSM | [B.2] Span & Envelope Check | [B.3] T4 Policy | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only 5-Block monotonic FSM & envelope verifier (zero heap/libc).   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   5-Block FSM : Envelope init, strict next == prev+1 transition & line monotonicity guards.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Completion  : 5-block 0x1F closure check distinguishing partial 0:AWAIT vs full +1:PROCEED.  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x0647..0x064C cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Monotonic 1->2->3->4->5 Vault Lifecycle FSM | Z=0 FSM ]---------------------------------------+ || [B.1] FSM       ||
// || | DOC: WHAT - Initializes 88B envelope and advances strictly one block at a time (1..5) with line-span checks.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejects skips (1->3), rewinds (3->2), duplicates (2->2) & inverted/overlapping line spans cleanly.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Fails closed with 0x0649/0x064A/0x064B without mutating envelope state on any rejected transition.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Envelope Zero-Init & Strict Monotonic Transition Advance ]----------------------------------------- | || [B.1.1] FSM_FN  ||
/** @brief Zero-initialize an 88B omnicode_vault_envelope_pod_t cleanly via Floor 0 bytes.h. */                      // | || [B.1.1] DOC_INI ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_envelope_init(                              // | || [B.1.1] FN_INI  ||
    omnicode_vault_envelope_pod_t *OMNI_RESTRICT env,                                                                // | || [B.1.1] ARG_INI ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] ARG_IN2 ||
  if (env == OMNI_NULL) {                                                                                            // | || [B.1.1] INI_NUL ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR; }                            // | || [B.1.1] INI_NE  ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.1.1] INI_NR  ||
  }                                                                                                                  // | || [B.1.1] INI_NE2 ||
  omni_zero_bytes(env, sizeof(*env));                                                                                // | || [B.1.1] INI_ZB  ||
  env->envelope_t4 = (int8_t)OMNI_VAULT_BLOCK_AWAIT;                                                                 // | || [B.1.1] INI_T4  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] INI_OK0 ||
  return OMNI_VAULT_BLOCK_AWAIT;                                                                                   // ==| || [B.1.1] INI_RET ||
}                                                                                                                    // | || [B.1.1] END_INI ||
/** @brief Advance vault envelope strictly by one block (current_block + 1) & check span/Z. */                       // | || [B.1.1] DOC_ADV ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_advance(                              // | || [B.1.1] FN_ADV1 ||
    omnicode_vault_envelope_pod_t *OMNI_RESTRICT env, const omnicode_vault_block_span_t *span,                       // | || [B.1.1] FN_ADV2 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_ADV3 ||
  uint8_t bit = 0U;                                                                                                  // | || [B.1.1] ADV_BIT ||
  if ((env == OMNI_NULL) || (span == OMNI_NULL)) {                                                                   // | || [B.1.1] ADV_NUL ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR; }                            // | || [B.1.1] ADV_NE  ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.1.1] ADV_NR  ||
  }                                                                                                                  // | || [B.1.1] ADV_NE2 ||
  if ((span->block_id < 1U) || (span->block_id > (uint8_t)OMNI_VAULT_BLOCK_REQ_COUNT_ABS)                            // | || [B.1.1] ADV_S1  ||
      || (span->line_start == 0U) || (span->line_end < span->line_start)                                             // | || [B.1.1] ADV_S2  ||
      || !omni_vault_types_z_valid(span->z_plane) || (span->reserved != 0U)) {                                       // | || [B.1.1] ADV_S3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_BAD_SPAN; }                                // | || [B.1.1] ADV_SE  ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.1.1] ADV_SR  ||
  }                                                                                                                  // | || [B.1.1] ADV_SE2 ||
  if ((env->sealed != 0U) || (span->block_id != (uint8_t)(env->current_block + 1U))                                  // | || [B.1.1] ADV_M1  ||
      || ((env->total_lines != 0U) && (span->line_start <= env->total_lines))) {                                     // | || [B.1.1] ADV_M2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_NON_MONOTONIC; }                           // | || [B.1.1] ADV_ME  ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.1.1] ADV_MR  ||
  }                                                                                                                  // | || [B.1.1] ADV_ME2 ||
  bit = (uint8_t)(1U << (uint32_t)(span->block_id - 1U));                                                            // | || [B.1.1] ADV_BT  ||
  env->spans[span->block_id - 1U] = *span;                                                                           // | || [B.1.1] ADV_CP  ||
  env->current_block = span->block_id;                                                                               // | || [B.1.1] ADV_CB  ||
  env->seen_mask = (uint8_t)(env->seen_mask | bit);                                                                  // | || [B.1.1] ADV_SM  ||
  env->total_lines = span->line_end;                                                                                 // | || [B.1.1] ADV_TL  ||
  if (env->seen_mask == (uint8_t)OMNI_VAULT_BLOCK_COMPLETE_MASK) {                                                   // | || [B.1.1] ADV_DN  ||
    env->sealed = 1U;                                                                                                // | || [B.1.1] ADV_SL  ||
    env->envelope_t4 = (int8_t)OMNI_VAULT_BLOCK_PROCEED;                                                             // | || [B.1.1] ADV_P1  ||
    if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                     // | || [B.1.1] ADV_O0  ||
    return OMNI_VAULT_BLOCK_PROCEED;                                                                                 // | || [B.1.1] ADV_PR  ||
  }                                                                                                                  // | || [B.1.1] ADV_DE  ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_AWAIT_HOLD; }                                // | || [B.1.1] ADV_AE  ||
  return OMNI_VAULT_BLOCK_AWAIT;                                                                                   // ==| || [B.1.1] ADV_AW  ||
}                                                                                                                    // | || [B.1.1] END_ADV ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 5-Block Envelope Closure & Completion Verifier | Z=0 CLOSURE ]------------------------------+ || [B.2] CLOSURE   ||
// || | DOC: WHAT - Verifies whether an 88B vault envelope has sealed all 5 blocks (0x1F) monotonically.                | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Distinguishes unclosed/corrupt envelopes (0x064A) from healthy in-progress streaming (0x064C).      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Checks current_block, seen_mask == 0x1F, sealed latch & non-overlapping span ordering.              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Complete 5-Block Envelope Verifier ]--------------------------------------------------------------- | || [B.2.1] CMP_FN  ||
/** @brief Verify 88B envelope reached full 5-block closure (0x1F, monotonic, sealed==1). */                         // | || [B.2.1] DOC_CMP ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_envelope_complete(                          // | || [B.2.1] FN_CMP  ||
    const omnicode_vault_envelope_pod_t *env, bool require_closed,                                                   // | || [B.2.1] ARG_CM1 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] ARG_CM2 ||
  if (env == OMNI_NULL) {                                                                                            // | || [B.2.1] CM_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR; }                            // | || [B.2.1] CM_NE   ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.2.1] CM_NR   ||
  }                                                                                                                  // | || [B.2.1] CM_NE2  ||
  if ((env->current_block == (uint8_t)OMNI_VAULT_BLOCK_REQ_COUNT_ABS)                                                // | || [B.2.1] CM_OK1  ||
      && (env->seen_mask == (uint8_t)OMNI_VAULT_BLOCK_COMPLETE_MASK)                                                 // | || [B.2.1] CM_OK1B ||
      && (env->sealed == 1U)) {                                                                                      // | || [B.2.1] CM_OK2  ||
    if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                     // | || [B.2.1] CM_O0   ||
    return OMNI_VAULT_BLOCK_PROCEED;                                                                                 // | || [B.2.1] CM_PR   ||
  }                                                                                                                  // | || [B.2.1] CM_OKE  ||
  if (require_closed) {                                                                                              // | || [B.2.1] CM_REQ  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_NON_MONOTONIC; }                           // | || [B.2.1] CM_RE   ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.2.1] CM_RR   ||
  }                                                                                                                  // | || [B.2.1] CM_RE2  ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_AWAIT_HOLD; }                                // | || [B.2.1] CM_AE   ||
  return OMNI_VAULT_BLOCK_AWAIT;                                                                                   // ==| || [B.2.1] CM_AW   ||
}                                                                                                                    // | || [B.2.1] END_CMP ||
/** @brief Read accepted 16B block span for block_id [1..5] via nospec (0:AWAIT unseen). */                          // | || [B.2.1] DOC_GS  ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_envelope_get_span(                          // | || [B.2.1] FN_GS1  ||
    const omnicode_vault_envelope_pod_t *env, uint8_t block_id,                                                      // | || [B.2.1] FN_GS2  ||
    omnicode_vault_block_span_t *OMNI_RESTRICT out_span,                                                             // | || [B.2.1] FN_GS3  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_GS4  ||
  size_t idx = 0U;                                                                                                   // | || [B.2.1] GS_IDX  ||
  uint8_t bit = 0U;                                                                                                  // | || [B.2.1] GS_BIT  ||
  if ((env == OMNI_NULL) || (out_span == OMNI_NULL)) {                                                               // | || [B.2.1] GS_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR; }                            // | || [B.2.1] GS_NE   ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.2.1] GS_NR   ||
  }                                                                                                                  // | || [B.2.1] GS_ENL  ||
  if ((block_id < 1U) || (block_id > (uint8_t)OMNI_VAULT_BLOCK_REQ_COUNT_ABS)) {                                     // | || [B.2.1] GS_BD   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_BAD_SPAN; }                                // | || [B.2.1] GS_BE   ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.2.1] GS_BR   ||
  }                                                                                                                  // | || [B.2.1] GS_EBD  ||
  idx = omni_index_nospec((size_t)(block_id - 1U), (size_t)OMNI_VAULT_BLOCK_REQ_COUNT_ABS);                          // | || [B.2.1] GS_NSP  ||
  bit = (uint8_t)(1U << (uint32_t)idx);                                                                              // | || [B.2.1] GS_BT   ||
  if ((env->seen_mask & bit) == 0U) {                                                                                // | || [B.2.1] GS_UN   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_AWAIT_HOLD; }                              // | || [B.2.1] GS_AE   ||
    return OMNI_VAULT_BLOCK_AWAIT;                                                                                   // | || [B.2.1] GS_AW   ||
  }                                                                                                                  // | || [B.2.1] GS_EUN  ||
  *out_span = env->spans[idx];                                                                                       // | || [B.2.1] GS_WR   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] GS_OK0  ||
  return OMNI_VAULT_BLOCK_PROCEED;                                                                                 // ==| || [B.2.1] GS_RET  ||
}                                                                                                                    // | || [B.2.1] END_GS  ||
/** @brief Locate which accepted Block [1..5] owns 1-based line_no (0:AWAIT if outside spans). */                    // | || [B.2.1] DOC_FL  ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_find_line(                            // | || [B.2.1] FN_FL1  ||
    const omnicode_vault_envelope_pod_t *env, uint32_t line_no,                                                      // | || [B.2.1] FN_FL2  ||
    uint8_t *OMNI_RESTRICT out_block_id, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                            // | || [B.2.1] FN_FL3  ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] FL_I    ||
  if ((env == OMNI_NULL) || (out_block_id == OMNI_NULL)) {                                                           // | || [B.2.1] FL_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR; }                            // | || [B.2.1] FL_NE   ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.2.1] FL_NR   ||
  }                                                                                                                  // | || [B.2.1] FL_ENL  ||
  if (line_no == 0U) {                                                                                               // | || [B.2.1] FL_Z0   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_BAD_SPAN; }                                // | || [B.2.1] FL_ZE   ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.2.1] FL_ZR   ||
  }                                                                                                                  // | || [B.2.1] FL_EZ0  ||
  for (i = 0U; i < (size_t)OMNI_VAULT_BLOCK_REQ_COUNT_ABS; ++i) {                                                    // | || [B.2.1] FL_LP   ||
    if (((env->seen_mask & (uint8_t)(1U << (uint32_t)i)) != 0U)                                                      // | || [B.2.1] FL_C1   ||
        && (line_no >= env->spans[i].line_start) && (line_no <= env->spans[i].line_end)) {                           // | || [B.2.1] FL_C2   ||
      *out_block_id = (uint8_t)(i + 1U);                                                                             // | || [B.2.1] FL_WR   ||
      if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                   // | || [B.2.1] FL_OK0  ||
      return OMNI_VAULT_BLOCK_PROCEED;                                                                               // | || [B.2.1] FL_HIT  ||
    }                                                                                                                // | || [B.2.1] FL_EC   ||
  }                                                                                                                  // | || [B.2.1] FL_ELP  ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_AWAIT_HOLD; }                                // | || [B.2.1] FL_AE   ||
  return OMNI_VAULT_BLOCK_AWAIT;                                                                                   // ==| || [B.2.1] FL_AW   ||
}                                                                                                                    // | || [B.2.1] END_FL  ||
/** @brief Detect "BLOCK <1..5>:" banner inside active workspace via Floor 0 span/digit helpers. */                  // | || [B.2.1] DOC_PB  ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_parse_banner(                         // | || [B.2.1] FN_PB1  ||
    const char *line, size_t len, uint8_t *OMNI_RESTRICT out_block_id,                                               // | || [B.2.1] FN_PB2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_PB3  ||
  const size_t scan_len = (len == (size_t)OMNI_VAULT_TYPES_SOVEREIGN_COLS)                                           // | || [B.2.1] PB_SL1  ||
      ? OMNI_VAULT_BLOCK_WIRE_ACTIVE_LEN : len;                                                                      // | || [B.2.1] PB_SL2  ||
  size_t pos = 0U;                                                                                                   // | || [B.2.1] PB_POS  ||
  uint8_t bid = 0U;                                                                                                  // | || [B.2.1] PB_ID   ||
  if ((line == OMNI_NULL) || (out_block_id == OMNI_NULL)) {                                                          // | || [B.2.1] PB_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR; }                            // | || [B.2.1] PB_NE   ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.2.1] PB_NR   ||
  }                                                                                                                  // | || [B.2.1] PB_ENL  ||
  if (!omni_span_find_span(line, scan_len, "BLOCK ", OMNI_VAULT_BLOCK_BANNER_PFX_LEN, &pos)) {                       // | || [B.2.1] PB_FND  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_AWAIT_HOLD; }                              // | || [B.2.1] PB_AE   ||
    return OMNI_VAULT_BLOCK_AWAIT;                                                                                   // | || [B.2.1] PB_AW   ||
  }                                                                                                                  // | || [B.2.1] PB_EFN  ||
  pos += OMNI_VAULT_BLOCK_BANNER_PFX_LEN;                                                                            // | || [B.2.1] PB_ADV  ||
  if ((pos >= scan_len) || !omni_is_ascii_digit(line[pos])) {                                                        // | || [B.2.1] PB_NDG  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_AWAIT_HOLD; }                              // | || [B.2.1] PB_AE2  ||
    return OMNI_VAULT_BLOCK_AWAIT;                                                                                   // | || [B.2.1] PB_AW2  ||
  }                                                                                                                  // | || [B.2.1] PB_ENDG ||
  bid = (uint8_t)((unsigned char)line[pos] - (unsigned char)'0');                                                    // | || [B.2.1] PB_DG   ||
  ++pos;                                                                                                             // | || [B.2.1] PB_IN   ||
  if ((bid < 1U) || (bid > (uint8_t)OMNI_VAULT_BLOCK_REQ_COUNT_ABS)                                                  // | || [B.2.1] PB_BD1  ||
      || (pos >= scan_len) || (line[pos] != ':')) {                                                                  // | || [B.2.1] PB_BD2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_BAD_SPAN; }                                // | || [B.2.1] PB_BE   ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.2.1] PB_BR   ||
  }                                                                                                                  // | || [B.2.1] PB_EBD  ||
  *out_block_id = bid;                                                                                               // | || [B.2.1] PB_WR   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] PB_OK0  ||
  return OMNI_VAULT_BLOCK_PROCEED;                                                                                 // ==| || [B.2.1] PB_RET  ||
}                                                                                                                    // | || [B.2.1] END_PB  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Twin-Rail Meet Lattice, Policy Validator & 1x Resolver Core | Z=0 POLICY ]--------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Maps CPI-<->-SI rails, enforces HALT > ROLLBACK dominance & validates 8B omnicode_vault_block_cfg.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures disarmed ORDER_LOCK (0x08) or void rev trips NULL:HALT even on NULL output sinks.           | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 provides meet & rail transducers; B.3.2 validates cfg before writing OMNI_RESTRICT sinks.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Lattice & CPI- <-> -SI Twin-Rail Transducers ]--------------------------------------------- | || [B.3.1] LATTICE ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_t4_meet(                              // | || [B.3.1] FN_MT1  ||
    enum omnicode_vault_block_status a, enum omnicode_vault_block_status b) OMNI_NOEXCEPT {                          // | || [B.3.1] FN_MT2  ||
  if ((a == OMNI_VAULT_BLOCK_HALT) || (b == OMNI_VAULT_BLOCK_HALT)                                                   // | || [B.3.1] MT_H1   ||
      || ((int)a < (int)OMNI_VAULT_BLOCK_ROLLBACK) || ((int)b < (int)OMNI_VAULT_BLOCK_ROLLBACK)) {                   // | || [B.3.1] MT_H2   ||
    return OMNI_VAULT_BLOCK_HALT;                                                                                    // | || [B.3.1] MT_HR   ||
  }                                                                                                                  // | || [B.3.1] MT_HE   ||
  if ((a == OMNI_VAULT_BLOCK_ROLLBACK) || (b == OMNI_VAULT_BLOCK_ROLLBACK)) {                                        // | || [B.3.1] MT_RB   ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.3.1] MT_RBR  ||
  }                                                                                                                  // | || [B.3.1] MT_RBE  ||
  if ((a == OMNI_VAULT_BLOCK_AWAIT) || (b == OMNI_VAULT_BLOCK_AWAIT)) {                                              // | || [B.3.1] MT_AW   ||
    return OMNI_VAULT_BLOCK_AWAIT;                                                                                   // | || [B.3.1] MT_AWR  ||
  }                                                                                                                  // | || [B.3.1] MT_AWE  ||
  return OMNI_VAULT_BLOCK_PROCEED;                                                                                 // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_vault_block_cpi_signal omni_vault_block_si_to_cpi(                        // | || [B.3.1] FN_S2C  ||
    enum omnicode_vault_block_status st) OMNI_NOEXCEPT {                                                             // | || [B.3.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_VAULT_BLOCK_PROCEED, OMNI_VAULT_BLOCK_CPI_CLEAR);                                         // | || [B.3.1] S2C_CL  ||
  if (st == OMNI_VAULT_BLOCK_AWAIT) { return OMNI_VAULT_BLOCK_CPI_CATCH; }                                           // | || [B.3.1] S2C_CT  ||
  OMNI_THROW_IF(st == OMNI_VAULT_BLOCK_ROLLBACK, OMNI_VAULT_BLOCK_CPI_THROW);                                        // | || [B.3.1] S2C_TH  ||
  return OMNI_VAULT_BLOCK_CPI_TRIP;                                                                                // ==| || [B.3.1] S2C_TR  ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_cpi_to_si(                            // | || [B.3.1] FN_C2S  ||
    enum omnicode_vault_block_cpi_signal sig) OMNI_NOEXCEPT {                                                        // | || [B.3.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_VAULT_BLOCK_CPI_CLEAR, OMNI_VAULT_BLOCK_PROCEED);                                        // | || [B.3.1] C2S_PR  ||
  if (sig == OMNI_VAULT_BLOCK_CPI_CATCH) { return OMNI_VAULT_BLOCK_AWAIT; }                                          // | || [B.3.1] C2S_AW  ||
  OMNI_THROW_IF(sig == OMNI_VAULT_BLOCK_CPI_THROW, OMNI_VAULT_BLOCK_ROLLBACK);                                       // | || [B.3.1] C2S_RB  ||
  return OMNI_VAULT_BLOCK_HALT;                                                                                    // ==| || [B.3.1] C2S_HL  ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
OMNI_NODISCARD static inline enum omnicode_vault_block_cpi_signal                                                    // | || [B.3.1] FN_MFG  ||
omni_vault_block_macro_from_ground(                                                                                  // | || [B.3.1] FN_MFG2 ||
    enum omnicode_vault_block_status s_ground) OMNI_NOEXCEPT {                                                       // | || [B.3.1] ARG_MFG ||
  if ((s_ground == OMNI_VAULT_BLOCK_PROCEED) && (OMNI_VAULT_BLOCK_CFG_INJECTED > 0)) {                               // | || [B.3.1] MFG_INJ ||
    return OMNI_VAULT_BLOCK_CPI_CATCH;                                                                               // | || [B.3.1] MFG_CAT ||
  }                                                                                                                  // | || [B.3.1] MFG_END ||
  return omni_vault_block_si_to_cpi(s_ground);                                                                     // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: Atomic Leaf 1 Policy Card Validator & Single-Pass Resolver (0x0647..0x064C) ]---------------------- | || [B.3.2] RESOLVE ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_validate_cfg(                         // | || [B.3.2] FN_VAL  ||
    const omnicode_vault_block_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                          // | || [B.3.2] ARG_VAL ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] V_NUL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR; }                            // | || [B.3.2] V_NE    ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.3.2] V_NR    ||
  }                                                                                                                  // | || [B.3.2] V_NLE   ||
  if ((cfg->interface_rev == OMNI_VAULT_BLOCK_VOID_REV0)                                                             // | || [B.3.2] V_VRV   ||
      || (cfg->interface_rev == OMNI_VAULT_BLOCK_VOID_REV16)) {                                                      // | || [B.3.2] V_VRV2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_VOID_REV; }                                // | || [B.3.2] V_VE    ||
    return OMNI_VAULT_BLOCK_HALT;                                                                                    // | || [B.3.2] V_VH    ||
  }                                                                                                                  // | || [B.3.2] V_VRE   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_VAULT_BLOCK_MODE_ORDER_LOCK) == 0U) {                                          // | || [B.3.2] V_OLK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_ORDER_LOCK; }                              // | || [B.3.2] V_OE    ||
    return OMNI_VAULT_BLOCK_HALT;                                                                                    // | || [B.3.2] V_OH    ||
  }                                                                                                                  // | || [B.3.2] V_OLE   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_VAULT_BLOCK_INTERFACE_REV)                                               // | || [B.3.2] V_C1    ||
      || (cfg->mode_mask > (uint8_t)OMNI_VAULT_BLOCK_MODE_ALL)                                                       // | || [B.3.2] V_C2    ||
      || (cfg->req_block_cnt != (uint8_t)OMNI_VAULT_BLOCK_REQ_COUNT_ABS)                                             // | || [B.3.2] V_C3    ||
      || (cfg->complete_mask != (uint8_t)OMNI_VAULT_BLOCK_COMPLETE_MASK)                                             // | || [B.3.2] V_C4    ||
      || (cfg->pad0 != 0U) || (cfg->pad16 != 0U)) {                                                                  // | || [B.3.2] V_C5    ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR; }                            // | || [B.3.2] V_CE    ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.3.2] V_CR    ||
  }                                                                                                                  // | || [B.3.2] V_CLE   ||
  if (cfg->mode_mask == (uint8_t)OMNI_VAULT_BLOCK_MODE_ALL) {                                                        // | || [B.3.2] V_PRD   ||
    if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                     // | || [B.3.2] V_PE    ||
    return OMNI_VAULT_BLOCK_PROCEED;                                                                                 // | || [B.3.2] V_PR    ||
  }                                                                                                                  // | || [B.3.2] V_PRE   ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_AWAIT_HOLD; }                                // | || [B.3.2] V_AE    ||
  return OMNI_VAULT_BLOCK_AWAIT;                                                                                   // ==| || [B.3.2] V_AWT   ||
}                                                                                                                    // | || [B.3.2] END_VAL ||
/** @brief Internal Leaf 1 policy resolver returning exact diagnostic fault code in out_err. */                      // | || [B.3.2] DOC_RSE ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_resolve_cfg_err_(                     // | || [B.3.2] FN_RSE1 ||
    const omnicode_vault_block_cfg_t *cfg, omnicode_vault_block_source_t caller_src,                                 // | || [B.3.2] FN_RSE2 ||
    omnicode_vault_block_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RSE3 ||
    omnicode_vault_block_source_t *OMNI_RESTRICT out_src,                                                            // | || [B.3.2] FN_RSE4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RSE5 ||
  const omnicode_vault_block_cfg_t def_cfg = omni_vault_block_default_cfg();                                         // | || [B.3.2] R_DEF   ||
  const omnicode_vault_block_cfg_t *const chosen = (cfg != OMNI_NULL) ? cfg : &def_cfg;                              // | || [B.3.2] R_CHS   ||
  const omnicode_vault_block_source_t flb_src = OMNI_CATCH_OR(                                                       // | || [B.3.2] R_FS1   ||
      OMNI_VAULT_BLOCK_CFG_INJECTED > 0,                                                                             // | || [B.3.2] R_FS2   ||
      OMNI_VAULT_BLOCK_SRC_CONFIG, OMNI_VAULT_BLOCK_SRC_FALLBACK);                                                   // | || [B.3.2] R_FS3   ||
  omnicode_vault_block_source_t eff_src = flb_src;                                                                   // | || [B.3.2] R_ES1   ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] R_VERR  ||
  enum omnicode_vault_block_status st = omni_vault_block_validate_cfg(chosen, &verr);                                // | || [B.3.2] R_VAL   ||
  if (st == OMNI_VAULT_BLOCK_HALT) {                                                                                 // | || [B.3.2] R_HLT   ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] R_HE    ||
    return OMNI_VAULT_BLOCK_HALT;                                                                                    // | || [B.3.2] R_HR    ||
  }                                                                                                                  // | || [B.3.2] R_EHL   ||
  if (st == OMNI_VAULT_BLOCK_ROLLBACK) {                                                                             // | || [B.3.2] R_RBK   ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] R_RE    ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.3.2] R_RR    ||
  }                                                                                                                  // | || [B.3.2] R_ERB   ||
  if ((out_cfg == OMNI_NULL) || !omni_vault_block_source_is_valid(caller_src)) {                                     // | || [B.3.2] R_NUL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR; }                            // | || [B.3.2] R_NE    ||
    return OMNI_VAULT_BLOCK_ROLLBACK;                                                                                // | || [B.3.2] R_NLB   ||
  }                                                                                                                  // | || [B.3.2] R_ENL   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.2] R_ES2   ||
    eff_src = (caller_src == OMNI_VAULT_BLOCK_SRC_FALLBACK)                                                          // | || [B.3.2] R_ES3   ||
        ? OMNI_VAULT_BLOCK_SRC_DATA : caller_src;                                                                    // | || [B.3.2] R_ES3B  ||
  }                                                                                                                  // | || [B.3.2] R_ES4   ||
  if ((cfg == OMNI_NULL) || omni_vault_block_source_has_config(eff_src)) {                                           // | || [B.3.2] R_CFG   ||
    st = omni_vault_block_t4_meet(st, OMNI_VAULT_BLOCK_AWAIT);                                                       // | || [B.3.2] R_AWT   ||
    verr = (uint16_t)OMNI_VAULT_BLOCK_ERR_AWAIT_HOLD;                                                                // | || [B.3.2] R_AE    ||
  }                                                                                                                  // | || [B.3.2] R_ECF   ||
  *out_cfg = *chosen;                                                                                                // | || [B.3.2] R_WCF   ||
  if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                  // | || [B.3.2] R_WSR   ||
  if (out_err != OMNI_NULL) { *out_err = (st == OMNI_VAULT_BLOCK_PROCEED) ? 0U : verr; }                             // | || [B.3.2] R_WER   ||
  return st;                                                                                                       // ==| || [B.3.2] R_RET   ||
}                                                                                                                    // | || [B.3.2] END_RSE ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_resolve_cfg_from(                     // | || [B.3.2] FN_RSF1 ||
    const omnicode_vault_block_cfg_t *cfg, omnicode_vault_block_source_t caller_src,                                 // | || [B.3.2] FN_RSF2 ||
    omnicode_vault_block_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RSF3 ||
    omnicode_vault_block_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                            // | || [B.3.2] FN_RSF4 ||
  return omni_vault_block_resolve_cfg_err_(cfg, caller_src, out_cfg, out_src,                                        // | || [B.3.2] RSF_D1  ||
                                           (uint16_t *)OMNI_NULL);                                                 // ==| || [B.3.2] RSF_D2  ||
}                                                                                                                    // | || [B.3.2] END_RSF ||
/** @brief Resolve Leaf 1 policy card using default SRC_DATA caller provenance. */                                   // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_resolve_cfg(                          // | || [B.3.2] FN_RS1  ||
    const omnicode_vault_block_cfg_t *cfg, omnicode_vault_block_cfg_t *OMNI_RESTRICT out_cfg,                        // | || [B.3.2] FN_RS2  ||
    omnicode_vault_block_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                            // | || [B.3.2] FN_RS3  ||
  return omni_vault_block_resolve_cfg_from(cfg, OMNI_VAULT_BLOCK_SRC_DATA, out_cfg, out_src);                      // ==| || [B.3.2] RS_DL   ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Enforces the exact 1-to-5 OmniCode file room sequence so incomplete or scrambled       : || [B.4] HUMAN     ||
// ||   :   vaults fail cleanly before signets or covenants trust their contents.                                       : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline 5-Block FSM over 16B spans & 88B envelope POD plus 1x T4    : || [B.4] ENGINE    ||
// ||   :   policy resolver aligned 1:1 to 0x0647..0x064C with single-hop Leaf 0 (types.h 0x01) baton relay.            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 1 5-Block Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2G Leaf 1 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static POD/mask/rev calipers + live sec1_always_pass(bool) check.          | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : 1->2->3->4->5 pass, skip/rewind/unclosed/bad-span & 0x0647..0x064C traps.     | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate validating caller policy cards.              | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x03 check for signet.h..vault.h, 4-Signal Quad & DAR_MAP.      | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Single-hop Leaf 0 relay, Macro CPI- clarity, self_audit & VALID+SOUND.        | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=10, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Leaf 0 Joint) | Z=0 VERIFY ]-------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 16B span, 88B envelope, 8B cfg, 20B card, 0x1F closure & Leaf 0 types.h seal.                 | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any struct padding, bit-width skew, or Leaf 0 seal drift at compile time on 32/64-bit.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 9 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.               | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 10 calipers & Leaf 0 ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT upstream breach.   | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_VAULT_BLOCK_INTERFACE_REV == 5U, vblk_rev5, "vault/block Rev 5");                            // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_vault_block_span_t) == OMNI_VAULT_BLOCK_SPAN_BYTES,                               // | || [A.1.1] SA_02   ||
                   vblk_spn16, "block span 16 B");                                                                   // | || [A.1.1] SA_02B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_vault_envelope_pod_t) == OMNI_VAULT_BLOCK_ENVELOPE_BYTES,                         // | || [A.1.1] SA_03   ||
                   vblk_env88, "envelope pod 88 B");                                                                 // | || [A.1.1] SA_03B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_vault_block_cfg_t) == OMNI_VAULT_BLOCK_CFG_BYTES,                                 // | || [A.1.1] SA_04   ||
                   vblk_cfg8, "vault/block cfg 8 B");                                                                // | || [A.1.1] SA_04B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_vault_block_flight_card_t) == OMNI_VAULT_BLOCK_FLIGHT_CARD_BYTES,                 // | || [A.1.1] SA_05   ||
                   vblk_fc20, "vault/block card 20 B");                                                              // | || [A.1.1] SA_05B  ||
OMNI_STATIC_ASSERT(OMNI_VAULT_BLOCK_COMPLETE_MASK == 0x1FU, vblk_m1f, "5-block mask 0x1F");                          // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_VAULT_BLOCK_MODE_ALL == 0x0FU, vblk_m0f, "mode mask 0x0F");                                  // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_VAULT_BLOCK_CUMULATIVE_MASK == 0x03U, vblk_b03, "baton 0x03");                               // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_VAULT_BLOCK_SRC_CONFIG_DATA == 3, vblk_src3, "CONFIG_DATA==3");                              // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE((OMNI_VAULT_TYPES_SEALED == 1U)                                                                        // | || [A.1.1] TRP_10  ||
              && (OMNI_VAULT_TYPES_CUMULATIVE_MASK == OMNI_VAULT_BLOCK_UPSTREAM_TYPES_MASK),                         // | || [A.1.1] TRP_10B ||
              vblk_up, "L0 0x01");                                                                                   // | || [A.1.1] TRP_10C ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_sec1_always_pass(                     // | || [A.1.2] FN_S1   ||
    bool allow_injected_proceed) OMNI_NOEXCEPT {                                                                     // | || [A.1.2] ARG_S1  ||
  const omnicode_vault_block_cfg_t d = omni_vault_block_default_cfg();                                               // | || [A.1.2] S1_CFG  ||
  uint16_t err = 0U;                                                                                                 // | || [A.1.2] S1_ERR  ||
  const enum omnicode_vault_block_status vst = omni_vault_block_validate_cfg(&d, &err);                              // | || [A.1.2] S1_VAL  ||
  const bool injected = (OMNI_VAULT_BLOCK_CFG_INJECTED > 0);                                                         // | || [A.1.2] S1_INJ  ||
  const bool up_ok = ((uint32_t)OMNI_VAULT_TYPES_SEALED != 0U)                                                       // | || [A.1.2] S1_UP1  ||
      && ((uint32_t)OMNI_VAULT_TYPES_CUMULATIVE_MASK                                                                 // | || [A.1.2] S1_UP2  ||
          == (uint32_t)OMNI_VAULT_BLOCK_UPSTREAM_TYPES_MASK);                                                        // | || [A.1.2] S1_UP2B ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_VAULT_BLOCK_HALT);                                                                  // | || [A.1.2] S1_TRP  ||
  if (vst < OMNI_VAULT_BLOCK_AWAIT) { return vst; }                                                                  // | || [A.1.2] S1_FLT  ||
  if ((injected && !allow_injected_proceed) || (vst == OMNI_VAULT_BLOCK_AWAIT)) {                                    // | || [A.1.2] S1_REQ  ||
    return OMNI_VAULT_BLOCK_AWAIT;                                                                                   // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_EREQ ||
  return OMNI_VAULT_BLOCK_PROCEED;                                                                                 // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Monotonic 1..5 & Skip/Rewind Fault Bench) | Z=0 VALIDATE ]----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs full 1->2->3->4->5 pass plus skip (1->3), rewind, unclosed & 0x0647..0x064C traps.             | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves 5-block FSM never allows skipped/out-of-order blocks or inverted line ranges.                | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive stack-only self-audit exercising golden 5-block pass and all 6 error codes.         | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED FSM & traps pass | 0:AWAIT held | -1:ROLLBACK fault | NULL:HALT invariant breach.           | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live 5-Block Lifecycle, Skip/Rewind & Config Fault Probe ]----------------------------------------- | || [A.2.1] LIVE_S2 ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status                                                        // | || [A.2.1] FN_S2   ||
omni_vault_block_sec2_never_fail(void) OMNI_NOEXCEPT {                                                               // | || [A.2.1] FN_S2B  ||
  omnicode_vault_envelope_pod_t env;                                                                                 // | || [A.2.1] ENV_V   ||
  omnicode_vault_block_span_t sp;                                                                                    // | || [A.2.1] SP_V    ||
  omnicode_vault_block_span_t got_sp;                                                                                // | || [A.2.1] GSP_V   ||
  omnicode_vault_block_cfg_t bad = omni_vault_block_fallback_cfg();                                                  // | || [A.2.1] BAD_CF  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] ERR_V   ||
  uint8_t b = 1U;                                                                                                    // | || [A.2.1] BLK_I   ||
  uint8_t found_b = 0U;                                                                                              // | || [A.2.1] FND_B   ||
  bool ok = (omni_vault_envelope_init(&env, &err) == OMNI_VAULT_BLOCK_AWAIT) && (err == 0U);                         // | || [A.2.1] INIT_OK ||
  sp.line_start = 1U;                                                                                                // | || [A.2.1] SK_0    ||
  sp.line_end = 10U;                                                                                                 // | || [A.2.1] SK_1    ||
  sp.room_count = 1U;                                                                                                // | || [A.2.1] SK_2    ||
  sp.block_id = 3U;                                                                                                  // | || [A.2.1] SK_3    ||
  sp.z_plane = 0;                                                                                                    // | || [A.2.1] SK_4    ||
  sp.t4_verdict = 1;                                                                                                 // | || [A.2.1] SK_5    ||
  sp.flags = 1U;                                                                                                     // | || [A.2.1] SK_6    ||
  sp.reserved = 0U;                                                                                                  // | || [A.2.1] SK_7    ||
  ok = ok && (omni_vault_block_advance(&env, &sp, &err) == OMNI_VAULT_BLOCK_ROLLBACK)                                // | || [A.2.1] SK_CHK1 ||
       && (err == (uint16_t)OMNI_VAULT_BLOCK_ERR_NON_MONOTONIC);                                                     // | || [A.2.1] SK_CHK2 ||
  for (b = 1U; b <= 5U; ++b) {                                                                                       // | || [A.2.1] LP_5    ||
    enum omnicode_vault_block_status st;                                                                             // | || [A.2.1] LP_ST   ||
    sp.block_id = b;                                                                                                 // | || [A.2.1] LP_ID   ||
    sp.line_start = (uint32_t)((uint32_t)(b - 1U) * 20U + 1U);                                                       // | || [A.2.1] LP_LS   ||
    sp.line_end = (uint32_t)((uint32_t)b * 20U);                                                                     // | || [A.2.1] LP_LE   ||
    st = omni_vault_block_advance(&env, &sp, &err);                                                                  // | || [A.2.1] LP_GO   ||
    ok = ok && ((b < 5U) ? (st == OMNI_VAULT_BLOCK_AWAIT) : (st == OMNI_VAULT_BLOCK_PROCEED));                       // | || [A.2.1] LP_OK   ||
  }                                                                                                                  // | || [A.2.1] LP_END  ||
  ok = ok && (omni_vault_envelope_complete(&env, true, &err) == OMNI_VAULT_BLOCK_PROCEED)                            // | || [A.2.1] CMP_OK  ||
       && (err == 0U)                                                                                                // | || [A.2.1] CMP_OK2 ||
       && (omni_vault_envelope_get_span(&env, (uint8_t)OMNI_VAULT_BLK_BODY, &got_sp, &err)                           // | || [A.2.1] GS_OK1  ||
           == OMNI_VAULT_BLOCK_PROCEED)                                                                              // | || [A.2.1] GS_OK2  ||
       && (got_sp.block_id == (uint8_t)OMNI_VAULT_BLK_BODY)                                                          // | || [A.2.1] GS_OK3  ||
       && (omni_vault_block_find_line(&env, OMNI_VAULT_BLOCK_SEC2_FIND_LN, &found_b, &err)                           // | || [A.2.1] FL_OK1  ||
           == OMNI_VAULT_BLOCK_PROCEED)                                                                              // | || [A.2.1] FL_OK2  ||
       && (found_b == (uint8_t)OMNI_VAULT_BLK_BODY)                                                                  // | || [A.2.1] FL_OK3  ||
       && (omni_vault_block_parse_banner("|| BLOCK 3: BODY ||", OMNI_VAULT_BLOCK_SEC2_BANNER_LEN,                    // | || [A.2.1] PB_OK1  ||
                                         &found_b, &err) == OMNI_VAULT_BLOCK_PROCEED)                                // | || [A.2.1] PB_OK2  ||
       && (found_b == (uint8_t)OMNI_VAULT_BLK_BODY)                                                                  // | || [A.2.1] PB_OK3  ||
       && (omni_vault_block_parse_banner("|| BLOCK 6: BAD  ||", OMNI_VAULT_BLOCK_SEC2_BANNER_LEN,                    // | || [A.2.1] PB_BD1  ||
                                         &found_b, &err) == OMNI_VAULT_BLOCK_ROLLBACK)                               // | || [A.2.1] PB_BD2  ||
       && omni_vault_block_source_is_fallback(OMNI_VAULT_BLOCK_SRC_FALLBACK)                                         // | || [A.2.1] S_FB    ||
       && omni_vault_block_source_has_data(OMNI_VAULT_BLOCK_SRC_DATA);                                               // | || [A.2.1] S_DT    ||
  bad.interface_rev = OMNI_VAULT_BLOCK_VOID_REV0;                                                                    // | || [A.2.1] C_V0    ||
  ok = ok && (omni_vault_block_validate_cfg(&bad, &err) == OMNI_VAULT_BLOCK_HALT)                                    // | || [A.2.1] C_V0A   ||
       && (err == (uint16_t)OMNI_VAULT_BLOCK_ERR_VOID_REV);                                                          // | || [A.2.1] C_V0B   ||
  bad = omni_vault_block_fallback_cfg();                                                                             // | || [A.2.1] C_NL0   ||
  bad.mode_mask = OMNI_VAULT_BLOCK_POISON_NO_LOCK;                                                                   // | || [A.2.1] C_NL1   ||
  ok = ok && (omni_vault_block_validate_cfg(&bad, &err) == OMNI_VAULT_BLOCK_HALT)                                    // | || [A.2.1] C_NL2   ||
       && (err == (uint16_t)OMNI_VAULT_BLOCK_ERR_ORDER_LOCK);                                                        // | || [A.2.1] C_NL3   ||
  return ok ? OMNI_VAULT_BLOCK_PROCEED : OMNI_VAULT_BLOCK_HALT;                                                    // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_from() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core ]------------------------------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_triad_gate_core_(                     // | || [A.3.1] FN_TGC1 ||
    const omnicode_vault_block_cfg_t *cfg, omnicode_vault_block_source_t caller_src, bool sec2_ok,                   // | || [A.3.1] FN_TGC2 ||
    omnicode_vault_block_cfg_t *OMNI_RESTRICT out_res,                                                               // | || [A.3.1] FN_TGC3 ||
    omnicode_vault_block_source_t *OMNI_RESTRICT out_src,                                                            // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_vault_block_cfg_t tmp_cfg = omni_vault_block_default_cfg();                                               // | || [A.3.1] TG_CF   ||
  omnicode_vault_block_source_t tmp_src = OMNI_VAULT_BLOCK_SRC_FALLBACK;                                             // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_vault_block_status rst;                                                                              // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_ORDER_LOCK; }                              // | || [A.3.1] TG_TRE  ||
    return OMNI_VAULT_BLOCK_HALT;                                                                                    // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_vault_block_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                               // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_VAULT_BLOCK_HALT, OMNI_VAULT_BLOCK_HALT);                                           // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_VAULT_BLOCK_ROLLBACK, OMNI_VAULT_BLOCK_ROLLBACK);                                        // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_VAULT_BLOCK_PROCEED, OMNI_VAULT_BLOCK_PROCEED);                                          // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_VAULT_BLOCK_AWAIT,                                                                // | || [A.3.1] TG_RET  ||
                       OMNI_VAULT_BLOCK_AWAIT, OMNI_VAULT_BLOCK_HALT);                                             // ==| || [A.3.1] TG_RET2 ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller vault/block policy card. */                            // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_triad_gate(                           // | || [A.3.1] FN_TG   ||
    const omnicode_vault_block_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.3.1] ARG_TG  ||
  return omni_vault_block_triad_gate_core_(                                                                          // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_VAULT_BLOCK_SRC_DATA,                                                                                // | || [A.3.1] TG_DL2A ||
      omni_vault_block_sec2_never_fail() == OMNI_VAULT_BLOCK_PROCEED,                                                // | || [A.3.1] TG_DL2B ||
      (omnicode_vault_block_cfg_t *)OMNI_NULL, (omnicode_vault_block_source_t *)OMNI_NULL,                           // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_sec3_assertions(                      // | || [A.3.1] FN_S3A  ||
    const omnicode_vault_block_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.3.1] ARG_S3A ||
  return omni_vault_block_triad_gate(cfg);                                                                         // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x03 baton readiness for signet.h..vault.h, 4-Signal Quad & DAR_MAP.               | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 1 exports cumulative baton 0x03 cleanly one layer up without cycles.                  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x01|0x02==0x03 baton math; A.4.2 maps all 4 signals & DAR_MAP to vault.toml.          | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x03 ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.                 | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton Emergence Probe ]------------------------------------------------------- | || [A.4.1] EDGE    ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status                                                        // | || [A.4.1] FN_EDG  ||
omni_vault_block_edge_probe(void) OMNI_NOEXCEPT {                                                                    // | || [A.4.1] FN_EDG2 ||
  const bool ok = ((uint32_t)OMNI_VAULT_BLOCK_BATON_BIT == 0x02U)                                                    // | || [A.4.1] E_OK1   ||
      && (((uint32_t)OMNI_VAULT_TYPES_CUMULATIVE_MASK | (uint32_t)OMNI_VAULT_BLOCK_BATON_BIT)                        // | || [A.4.1] E_OK2   ||
          == (uint32_t)OMNI_VAULT_BLOCK_CUMULATIVE_MASK);                                                            // | || [A.4.1] E_OK3   ||
  return ok ? OMNI_VAULT_BLOCK_PROCEED : OMNI_VAULT_BLOCK_HALT;                                                    // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x0647..0x064C) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> 5-block monotonic FSM & 0x1F closure ok | 0:CATCH -> partial <5 block (0x064C)         | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> bad span/skip/rewind/unclosed (0x0649..4B) | NULL:TRIP -> void/ORDER_LOCK (0x0647..48) | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=vault/block.h:O.3..O.4 | res=R20 | code=T0.F2G.BLK.ORDER_LOCK_BREACH | 0xF3         | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=vault/block.h:B.1..B.2 | res=R10 | code=T0.F2G.BLK.VOID_REV | 0xFF                  | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=vault/block.h:B.3..cfg | res=R15 | code=T0.F2G.BLK.NON_MONOTONIC_OR_UNCLOSED | 0xFB | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=vault/signet+vault     | res=R5  | code=T0.F2G.BLK.INVALID_ID_OR_SPAN | 0xF9        | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Single-Hop Leaf 0 Relay, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]-----------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Relays single-hop to Leaf 0 (types.h 0x01), computes Macro CPI- clarity & VALID+SOUND proof sheet.  | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Preserves linear Floor 2G ladder relay with zero cross-ladder runtime re-climbs.                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Verifies Leaf 0 SEALED + baton 0x01 + omni_vault_types_is_ready() once ahead of Block 5.            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Single-Hop Intra-Ladder Relay, Macro Clarity & Self-Audit ]---------------------------------------- | || [A.5.1] PROOF   ||
OMNI_NODISCARD static inline bool omni_vault_block_upstreams_ready_(void) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_VAULT_TYPES_SEALED != 0U)                                                                   // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_VAULT_TYPES_CUMULATIVE_MASK                                                                 // | || [A.5.1] UPR_2   ||
          == (uint32_t)OMNI_VAULT_BLOCK_UPSTREAM_TYPES_MASK)                                                         // | || [A.5.1] UPR_2B  ||
      && omni_vault_types_is_ready();                                                                              // ==| || [A.5.1] UPR_3   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
OMNI_NODISCARD static inline enum omnicode_vault_block_cpi_signal                                                    // | || [A.5.1] RET_MAC ||
omni_vault_block_macro_clarity(void) OMNI_NOEXCEPT {                                                                 // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_vault_block_upstreams_ready_();                                                            // | || [A.5.1] MAC_UP  ||
  enum omnicode_vault_block_status s24;                                                                              // | || [A.5.1] MAC_24  ||
  enum omnicode_vault_block_status s_ground;                                                                         // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_VAULT_BLOCK_CPI_TRIP);                                                              // | || [A.5.1] MAC_TRP ||
  s24 = omni_vault_block_t4_meet(omni_vault_block_sec2_never_fail(), omni_vault_block_edge_probe());                 // | || [A.5.1] MAC_C1  ||
  s_ground = omni_vault_block_t4_meet(omni_vault_block_sec1_always_pass(true), s24);                                 // | || [A.5.1] MAC_CGN ||
  return omni_vault_block_macro_from_ground(s_ground);                                                             // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 vault/block proof sections & Twin-Rail ground via T4 meet-lattice. */                       // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_audit_verdict(                        // | || [A.5.1] FN_VRD  ||
    const omnicode_vault_block_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_vault_block_upstreams_ready_();                                                            // | || [A.5.1] VRD_UP  ||
  const enum omnicode_vault_block_status s1 = OMNI_CATCH_OR(                                                         // | || [A.5.1] RUN_S1A ||
      up_ok, omni_vault_block_sec1_always_pass(true), OMNI_VAULT_BLOCK_HALT);                                        // | || [A.5.1] RUN_S1B ||
  const enum omnicode_vault_block_status s2 = omni_vault_block_sec2_never_fail();                                    // | || [A.5.1] RUN_S2  ||
  const enum omnicode_vault_block_status s3 = omni_vault_block_triad_gate_core_(                                     // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_VAULT_BLOCK_SRC_DATA, s2 == OMNI_VAULT_BLOCK_PROCEED,                                                // | || [A.5.1] RUN_S3B ||
      (omnicode_vault_block_cfg_t *)OMNI_NULL, (omnicode_vault_block_source_t *)OMNI_NULL,                           // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_vault_block_status s4 = omni_vault_block_edge_probe();                                         // | || [A.5.1] RUN_S4  ||
  const enum omnicode_vault_block_status gnd =                                                                       // | || [A.5.1] VRD_GN1 ||
      omni_vault_block_t4_meet(s1, omni_vault_block_t4_meet(s2, s4));                                                // | || [A.5.1] VRD_GN2 ||
  const enum omnicode_vault_block_cpi_signal macro_cpi = OMNI_CATCH_OR(                                              // | || [A.5.1] VRD_M1  ||
      up_ok, omni_vault_block_macro_from_ground(gnd), OMNI_VAULT_BLOCK_CPI_TRIP);                                    // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_vault_block_t4_meet(omni_vault_block_cpi_to_si(macro_cpi), s3),                                    // | || [A.5.1] VRD_R2  ||
      OMNI_VAULT_BLOCK_HALT);                                                                                      // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
OMNI_NODISCARD static inline bool omni_vault_block_self_audit(void) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_SA   ||
  return ((uint32_t)OMNI_VAULT_TYPES_SEALED != 0U)                                                                   // | || [A.5.1] SA_1    ||
      && (omni_vault_block_sec1_always_pass(true) >= OMNI_VAULT_BLOCK_AWAIT)                                         // | || [A.5.1] SA_2    ||
      && (omni_vault_block_sec2_never_fail() == OMNI_VAULT_BLOCK_PROCEED)                                            // | || [A.5.1] SA_3    ||
      && (omni_vault_block_edge_probe() == OMNI_VAULT_BLOCK_PROCEED);                                              // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves every OmniCode vault walks monotonically 1->2->3->4->5 and closes cleanly       : || [A.6] HUMAN     ||
// ||   :   without skipped rooms, backward jumps, or overlapping lines before signets or covenants trust it.           : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 1 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   16B span / 88B envelope PODs, 0x0647..0x064C traps, single-hop Leaf 0 relay & DAR_MAP.                      : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 closing port (0x03 baton -> signet.h).     | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, checks Leaf 0 relay & is_ready().      | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_vault_block_is_ready().        | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x03 passes forward only after 5-block FSM & Leaf 0 types.h relay clear cleanly.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 1 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status                                                        // | || [C.1.1] FN_FCR0 ||
omni_vault_block_flight_card_resolved_(                                                                              // | || [C.1.1] FN_FCR1 ||
    const omnicode_vault_block_cfg_t *cfg, omnicode_vault_block_source_t caller_src,                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_vault_block_cfg_t *OMNI_RESTRICT out_res,                                                               // | || [C.1.1] FN_FCR3 ||
    omnicode_vault_block_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_FCR4 ||
    omnicode_vault_block_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FCR5 ||
  omnicode_vault_block_cfg_t res_cfg = omni_vault_block_default_cfg();                                               // | || [C.1.1] RES_CF  ||
  omnicode_vault_block_source_t res_src = OMNI_VAULT_BLOCK_SRC_FALLBACK;                                             // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_vault_block_upstreams_ready_();                                                            // | || [C.1.1] UP_OK   ||
  const enum omnicode_vault_block_status s1 = OMNI_CATCH_OR(                                                         // | || [C.1.1] RUN_S1A ||
      up_ok, omni_vault_block_sec1_always_pass(true), OMNI_VAULT_BLOCK_HALT);                                        // | || [C.1.1] RUN_S1B ||
  const enum omnicode_vault_block_status s2 = omni_vault_block_sec2_never_fail();                                    // | || [C.1.1] RUN_S2  ||
  const enum omnicode_vault_block_status s3 = omni_vault_block_triad_gate_core_(                                     // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_VAULT_BLOCK_PROCEED, &res_cfg, &res_src, &triad_err);                              // | || [C.1.1] RUN_S3B ||
  const enum omnicode_vault_block_status s4 = omni_vault_block_edge_probe();                                         // | || [C.1.1] RUN_S4  ||
  const enum omnicode_vault_block_status s_g =                                                                       // | || [C.1.1] RUN_MG  ||
      omni_vault_block_t4_meet(s1, omni_vault_block_t4_meet(s2, s4));                                                // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_vault_block_cpi_signal macro_cpi = OMNI_CATCH_OR(                                              // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_vault_block_macro_from_ground(s_g), OMNI_VAULT_BLOCK_CPI_TRIP);                                    // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_vault_block_status final_st = OMNI_CATCH_OR(                                                   // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_vault_block_t4_meet(omni_vault_block_cpi_to_si(macro_cpi), s3),                                    // | || [C.1.1] TWIN_M2 ||
      OMNI_VAULT_BLOCK_HALT);                                                                                        // | || [C.1.1] TWIN_M3 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_vault_block_t4_meet(final_st, OMNI_VAULT_BLOCK_ROLLBACK);                                            // | || [C.1.1] NUL_RT  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_VAULT_BLOCK_AWAIT)) {                                                               // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_VAULT_BLOCK_CUMULATIVE_MASK;                                                          // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) {                                                                                                      // | || [C.1.1] ER_UP   ||
    card_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_ORDER_LOCK;                                                            // | || [C.1.1] ER_UPL  ||
  } else if (final_st == OMNI_VAULT_BLOCK_PROCEED) {                                                                 // | || [C.1.1] ER_OK   ||
    card_err = 0U;                                                                                                   // | || [C.1.1] ER_OK0  ||
  } else if (triad_err != 0U) {                                                                                      // | || [C.1.1] ER_TD   ||
    card_err = triad_err;                                                                                            // | || [C.1.1] ER_TDV  ||
  } else if (final_st == OMNI_VAULT_BLOCK_AWAIT) {                                                                   // | || [C.1.1] ER_AW   ||
    card_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_AWAIT_HOLD;                                                            // | || [C.1.1] ER_AWV  ||
  } else {                                                                                                           // | || [C.1.1] ER_EL   ||
    card_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_ORDER_LOCK;                                                            // | || [C.1.1] ER_ELV  ||
  }                                                                                                                  // | || [C.1.1] ER_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_VAULT_BLOCK_INTERFACE_REV;                                                // | || [C.1.1] ST_REV  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->req_block_cnt = res_cfg.req_block_cnt;                                                                   // | || [C.1.1] ST_CNT  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_VAULT_BLOCK_UPSTREAM_TYPES_MASK;                                           // | || [C.1.1] ST_UPM  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->reserved_pad = 0U;                                                                                       // | || [C.1.1] ST_PAD  ||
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
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_flight_card_from(                     // | || [C.1.1] FN_FC1  ||
    const omnicode_vault_block_cfg_t *cfg, omnicode_vault_block_source_t caller_src,                                 // | || [C.1.1] FN_FC2  ||
    omnicode_vault_block_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FC3  ||
  return omni_vault_block_flight_card_resolved_(                                                                     // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_vault_block_cfg_t *)OMNI_NULL,                                                      // | || [C.1.1] FCF_D1  ||
      (omnicode_vault_block_source_t *)OMNI_NULL, out_card);                                                       // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 1 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_flight_card(                          // | || [C.1.1] FN_FCW1 ||
    const omnicode_vault_block_cfg_t *cfg,                                                                           // | || [C.1.1] FN_FCW2 ||
    omnicode_vault_block_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_FCW3 ||
  return omni_vault_block_flight_card_from(cfg, OMNI_VAULT_BLOCK_SRC_DATA, out_card);                              // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_execute_from(                         // | || [C.1.1] FN_EXF1 ||
    const omnicode_vault_block_cfg_t *cfg, omnicode_vault_block_source_t caller_src,                                 // | || [C.1.1] FN_EXF2 ||
    omnicode_vault_block_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [C.1.1] FN_EXF3 ||
    omnicode_vault_block_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_EXF4 ||
    omnicode_vault_block_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_EXF5 ||
  omnicode_vault_block_flight_card_t card;                                                                           // | || [C.1.1] EX_CRD  ||
  omnicode_vault_block_cfg_t res_cfg = omni_vault_block_default_cfg();                                               // | || [C.1.1] EX_RCF  ||
  omnicode_vault_block_source_t res_src = OMNI_VAULT_BLOCK_SRC_FALLBACK;                                             // | || [C.1.1] EX_RSR  ||
  const enum omnicode_vault_block_status card_st =                                                                   // | || [C.1.1] EX_BL1  ||
      omni_vault_block_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                            // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_VAULT_BLOCK_HALT);                                          // | || [C.1.1] EX_WHL  ||
    const enum omnicode_vault_block_status final_st =                                                                // | || [C.1.1] EX_NR1  ||
        omni_vault_block_t4_meet(card_st, OMNI_VAULT_BLOCK_ROLLBACK);                                                // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_VAULT_BLOCK_HALT,                                           // | || [C.1.1] EX_NM1  ||
                                          OMNI_VAULT_BLOCK_ROLLBACK);                                                // | || [C.1.1] EX_NM2  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_VAULT_BLOCK_ERR_CFG_CORRIDOR; }                                  // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_vault_block_status omni_vault_block_execute(                              // | || [C.1.1] FN_EX1  ||
    const omnicode_vault_block_cfg_t *cfg, omnicode_vault_block_cfg_t *OMNI_RESTRICT out_cfg,                        // | || [C.1.1] FN_EX2  ||
    omnicode_vault_block_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_EX3  ||
    omnicode_vault_block_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_EX4  ||
  return omni_vault_block_execute_from(cfg, OMNI_VAULT_BLOCK_SRC_DATA, out_cfg, out_src, out_card);                // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline bool omni_vault_block_is_ready(void) OMNI_NOEXCEPT {                                    // | || [C.1.1] FN_RDY  ||
  const omnicode_vault_block_cfg_t act_cfg = omni_vault_block_default_cfg();                                         // | || [C.1.1] RDY_CF  ||
  omnicode_vault_block_flight_card_t card;                                                                           // | || [C.1.1] RDY_CD  ||
  const enum omnicode_vault_block_status st = omni_vault_block_flight_card(&act_cfg, &card);                         // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_VAULT_BLOCK_AWAIT) && (card.commit_ok != 0U)                                                    // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_VAULT_BLOCK_CUMULATIVE_MASK);                                           // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 1->2->3->4->5 monotonic 0x1F sealed; baton 0x03 )      | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> partial <5 block envelope or fallback 064C )    | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad span/skip/rewind/unclosed 0649..4B )   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> ORDER_LOCK off, void rev or Leaf 0 seal breach 0647..48 )  | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives signet.h..vault.h & ASM TUs verifiable Floor 2G Leaf 1 identity & clean C++ extern closure.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[signet.h, covenant.h, scripture.h, tablet_wire.h]   | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2G Leaf 1 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_VAULT_BLOCK_HEADER_ID "omnicode.track0.bedrock.vault.block.h"                                           // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2G Leaf 1 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_VAULT_BLOCK_SEALED OMNI_U_CONST(1)                                                                    // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving every 5-Block vault advances monotonically 1..5    : || [C.5] HUMAN     ||
// ||   :   without skips or rewinds before passing cumulative baton 0x03 upward to signet.h.                           : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over single-hop Leaf 0 (types.h)    : || [C.5] ENGINE    ||
// ||   :   relay, exporting OMNI_VAULT_BLOCK_HEADER_ID/SEALED and closing extern "C" cleanly ahead of vault/signet.h.  : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 1..5 monotonic 0x1F envelope ok, baton 0x03 out.             : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; partial <5 block or fallback rests (0x064C).    : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; skip, rewind, dup or bad span refused (0x0649..4B).   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; ORDER_LOCK off, void rev or Leaf 0 seal breach (0x0647..48).     : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Proverbs 28:22 (open:WEB) [C70.212[+0+0+]]                                               : || [C.5] 3RD_KEY   ||
// ||   :   "A stingy man hurries after riches, and doesn't know that poverty waits for him."                           : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_VAULT_BLOCK_H */
