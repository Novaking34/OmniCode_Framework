// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2A 13-Slot SentinelTable | [Z:+1] META     || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, 13-slot POD envelope & seams.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect SentinelTable POD brief.| || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/sentinels/table.h                  | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.sentinels.table.h                                                        | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2A Leaf 2 (13-Slot SentinelTable POD, Canonical Init & Parity Verifier)  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_sentinel_leaf_2                                                          | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-12                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Tryte5 Out-of-Band Control Plane                                                | || [M.4] SYSTEM    ||
// || | @role          Own 62B SentinelSpec, 834B SentinelTable, Canonical/Zero Init, Verifier & 8B/20B Table PODs      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2A Leaf 2 Table Verification Manifold)  | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) entry_for_byte (`b - 243`), O(13) canonical fill & O(13^2) uniqueness/contiguity/0xFF proof | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | asm_safe_pins | table_verify_corridor                                            | || [EXT] FORMAT    ||
// || | @width_ladder  62B sentinel_spec_t | 834B sentinel_table_t | 8B table_cfg_t | 20B table_flight_card_t           | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT | 13 SLOTS (243..255) | 24B SYM / 32B MAC | MASK=0x08..0x0F | BATON=0x04 (CUM=0x07)    | || [EXT] ENVELOPE  ||
// || | @tags          domain:sentinels subsystem:table subsystems:3 class:c_header floor:2 leaf:2                      | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, prelude/bytes.h, sentinels/{codes,dispatch}.h | out: sentinels.h, readers/sent.h  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Delegates span/copy/scrub to prelude/bytes.h & bands/seeds to dispatch.h; zero libc headers.  | || [M.6] INVAR 2   ||
// || |                3. Preserves 62B/834B C-ABI layouts matching Rust SentinelTable; 0xFF tamper fails closed HALT.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 40:4                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "And thou shalt bring in the table, and set in order the things that are to be set in order upon it; and"   : || [Z:-1] ANCHOR   ||
// ||   :   "thou shalt bring in the candlestick, and light the lamps thereof." [C11.38[-00-+]]                         : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Psalms 108:1                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "<<A Song. A Psalm by David.>> My heart is steadfast, God. I will sing and I will make music with my soul." : || [Z:-1] LIGHT    ||
// ||   :   [C64.191[+0--+]]                                                                                            : || [Z:-1] LIGHT+   ||
// ||   : @principle     All 13 Tryte5 sentinel rows stand in fixed contiguous table order with unique macros & 0xFF    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:fe0f878a25a12808c4b16b20:accd4f2074f7b9202077a26b7ea96bc9bf5a62847ca3d48a      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Builds and checks the complete 13-slot Tryte5 sentinel table so disk blueprints and  : || [M.8] HUMAN     ||
// ||   :     compiled C/Rust tables stay 100% locked together without heap memory or string library bloat.             : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2A Leaf 2 owning 62B/834B SentinelSpec/Table PODs,       : || [M.8] ENGINE    ||
// ||   :     Floor 0 bytes.h delegation, Leaf 1 band/seed builders, O(1) entry lookup & 8B/20B Twin-Rail Table PODs.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 13-slot 62B/834B POD geometry, W^X/zero-heap safety & V2 seal locked; yielding Static Hemisphere X. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Table Pins, Valves & 62B/834B PODs | [Z:+1] THRESH || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2A Leaf 2 Table Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2A Leaf 2 table leaf.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Prelude/Bytes/L0/L1 Firewall : Includes prelude, bytes, codes (0x01), dispatch (0x02) & extern "C".  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 24B/32B caps, verify bits, 62B/834B/8B/20B sizes & baton 0x04. | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 table valves + clamps, 62B/834B PODs & 8B/20B cards.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience 13-slot table model + verified class=c_header posture.  | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2A Leaf 2 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across sentinels.h/readers/bedrock while giving clangd a clean doc root.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_SENTINELS_TABLE_H outside !__ASSEMBLER__ for GAS .S parity.           | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2A Leaf 2 13-slot SentinelTable POD, builder & 8B/20B cards. */                       // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_SENTINELS_TABLE_H                                                                    // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_SENTINELS_TABLE_H                                                                  // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Prelude, Bytes & Lower Sentinel Leaves Intake + Extern-C Baton | Z=0 FIREWALL ]------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h, prelude/bytes.h, codes.h (0x01) & dispatch.h (0x02), opening extern "C" (!ASM).    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 2 -> Leaf 1 -> Leaf 0 -> Floor 0) while keeping GAS .S pure.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all 4 headers outside !__ASSEMBLER__ so ASM inherits Rev 5, caps, sizes & 0x07 mask pins.  | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/prelude/bytes.h"                                                                                   // | || [O.2] BYTES     ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/sentinels/dispatch.h"                                                                              // | || [O.2] DISPATCH  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Cap, Verify-Bit, 62B/834B/8B/20B POD & Baton Axioms | Z=0 AXIOMS ]---------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 24B/32B string caps, 0x0F verify bits, 62B/834B/8B/20B POD footprints & baton 0x04.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 13-slot table geometry immutable across ASM, C99..C23 & C++11..23 with zero magic offsets.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe table/POD/baton axioms; O.3.2 mirrors axioms as hoverable enums & fault tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, String Caps, Verify Bits, POD Sizes & Cumulative Baton Pins ]--------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2A Leaf 2 Table ABI interface revision pin (Rev 5). */                                    // | || [O.3.1] DOC_TRV ||
#define OMNI_TABLE_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] T_REV=5   ||
#if (OMNI_TABLE_INTERFACE_REV != OMNI_DISPATCH_INTERFACE_REV)                                                        // | || [O.3.1] CHK_RV1 ||
#error "O.3 OMNI_TABLE_INTERFACE_REV diverged from Leaf 1 dispatch.h Rev 5 pin"                                      // | || [O.3.1] ERR_RV1 ||
#endif                                                                                                               // | || [O.3.1] END_CK1 ||
#if (OMNI_TABLE_INTERFACE_REV != OMNI_CODES_INTERFACE_REV)                                                           // | || [O.3.1] CHK_RV2 ||
#error "O.3 OMNI_TABLE_INTERFACE_REV diverged from Leaf 0 codes.h Rev 5 pin"                                         // | || [O.3.1] ERR_RV2 ||
#endif                                                                                                               // | || [O.3.1] END_CK2 ||
/** @brief Fixed capacity (24 B) for sentinel symbolic identifier string. */                                         // | || [O.3.1] DOC_SYC ||
#define OMNI_SENTINEL_SYMBOL_CAP OMNI_U_CONST(24)                                                                  // ==| || [PIN] SYMCAP=24 ||
/** @brief Fixed capacity (32 B) for sentinel C macro identifier string. */                                          // | || [O.3.1] DOC_MAC ||
#define OMNI_SENTINEL_MACRO_CAP OMNI_U_CONST(32)                                                                   // ==| || [PIN] MACCAP=32 ||
/** @brief Dense 0-based table slot index of universal FaithNet 0xFF NULL anchor (12). */                            // | || [O.3.1] DOC_NIX ||
#define OMNI_SENTINEL_NULL_SLOT_IDX OMNI_U_CONST(12)                                                               // ==| || [PIN] NSLOT=12  ||
/** @brief Verify bit 0: Tryte5 radix/data/sentinel/bridge scalar header verification (0x01). */                     // | || [O.3.1] DOC_VB0 ||
#define OMNI_TABLE_VERIFY_BIT_HEADER OMNI_U_CONST(0x01)                                                              // | || [PIN] VBIT_HDR  ||
/** @brief Verify bit 1: 4 contiguous bands (sum=13) & 13 entry range/band containment (0x02). */                    // | || [O.3.1] DOC_VB1 ||
#define OMNI_TABLE_VERIFY_BIT_BANDS OMNI_U_CONST(0x02)                                                               // | || [PIN] VBIT_BND  ||
/** @brief Verify bit 2: O(13^2) pairwise uniqueness of symbol & c_macro across 13 slots (0x04). */                  // | || [O.3.1] DOC_VB2 ||
#define OMNI_TABLE_VERIFY_BIT_UNIQUENESS OMNI_U_CONST(0x04)                                                          // | || [PIN] VBIT_UNQ  ||
/** @brief Verify bit 3: mandatory FaithNet 0xFF NULL anchor lock at slot 12 (0x08). */                              // | || [O.3.1] DOC_VB3 ||
#define OMNI_TABLE_VERIFY_BIT_NULL_LOCK OMNI_U_CONST(0x08)                                                         // ==| || [PIN] NULL_LOCK ||
/** @brief Full 4-lane verification mask combining HEADER|BANDS|UNIQUENESS|NULL_LOCK (0x0F). */                      // | || [O.3.1] DOC_VMA ||
#define OMNI_TABLE_VERIFY_MASK_ALL OMNI_U_CONST(0x0F)                                                              // ==| || [PIN] MASK_0X0F ||
/** @brief Exact stack-only byte footprint of omnicode_sentinel_spec_t (62 bytes when bool==1B). */                  // | || [O.3.1] DOC_S62 ||
#define OMNI_SENTINEL_SPEC_BYTES OMNI_U_CONST(62)                                                                    // | || [PIN] SPEC_62B  ||
/** @brief Exact stack-only byte footprint of omnicode_sentinel_table_t (834B when bool==1B). */                     // | || [O.3.1] DOC_T83 ||
#define OMNI_SENTINEL_TABLE_BYTES OMNI_U_CONST(834)                                                                  // | || [PIN] TBL_834B  ||
/** @brief Exact stack-only byte footprint of omnicode_table_cfg_t (8 bytes, 0 pad). */                              // | || [O.3.1] DOC_CF8 ||
#define OMNI_TABLE_CFG_BYTES OMNI_U_CONST(8)                                                                         // | || [PIN] CFG_8B    ||
/** @brief Exact stack-only byte footprint of omnicode_table_flight_card_t (20 bytes, 0 pad). */                     // | || [O.3.1] DOC_FC2 ||
#define OMNI_TABLE_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
/** @brief Canonical Floor 2A Leaf 2 atomic baton bit (0x04 = 13-slot table POD & verifier). */                      // | || [O.3.1] DOC_BTN ||
#define OMNI_TABLE_BATON_BIT OMNI_U_CONST(4)                                                                       // ==| || [PIN] BATON_04  ||
/** @brief Upstream Floor 2A Leaf 0..1 mask required beneath Leaf 2 (codes 0x01 | dispatch 0x02). */                 // | || [O.3.1] DOC_UPL ||
#define OMNI_TABLE_UPSTREAM_LEAVES_MASK OMNI_U_CONST(3)                                                              // | || [PIN] UP_0X03   ||
/** @brief Cumulative Floor 2A stage mask after Leaf 0..2 complete (0x01|0x02|0x04 = 0x07). */                       // | || [O.3.1] DOC_CUM ||
#define OMNI_TABLE_CUMULATIVE_MASK OMNI_U_CONST(7)                                                                 // ==| || [PIN] CUM_0X07  ||
/** @brief Upstream Floor 0 prelude.h frontier mask beneath Floor 2A sentinels (0xFF = 255). */                      // | || [O.3.1] DOC_UPP ||
#define OMNI_TABLE_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(255)                                                           // | || [PIN] UP_0XFF   ||
// || | ---[ O.3.2: Hoverable Table Axiom Enum Mirrors, Fault Tokens & NULL Anchor Literals (!__ASSEMBLER__) ]--------- | || [O.3.2] AX_MIR  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Typed compile-time mirror of O.3.1 table, cap, verify, POD & baton pins for clangd. */                    // | || [O.3.2] DOC_AXE ||
enum omnicode_sentinels_table_axioms {                                                                               // | || [O.3.2] AX_OPN  ||
  OMNI_TABLE_AXIOM_REV = 5,         /**< Floor 2A Leaf 2 Rev 5 ABI pin (INTERFACE_REV). */                           // | || [O.3.2] AX_REV  ||
  OMNI_TABLE_AXIOM_SLOTS = 13,      /**< Contiguous Tryte5 sentinel table slot count (13). */                        // | || [O.3.2] AX_SLT  ||
  OMNI_TABLE_AXIOM_SYM_CAP = 24,    /**< Fixed symbol buffer byte capacity (24 B). */                                // | || [O.3.2] AX_SYM  ||
  OMNI_TABLE_AXIOM_MAC_CAP = 32,    /**< Fixed c_macro buffer byte capacity (32 B). */                               // | || [O.3.2] AX_MAC  ||
  OMNI_TABLE_AXIOM_NULL_IDX = 12,   /**< Final dense slot index for 0xFF NULL anchor (12). */                        // | || [O.3.2] AX_NIX  ||
  OMNI_TABLE_AXIOM_MASK_ALL = 15,   /**< Full 4-lane verify mask HEADER|BANDS|UNIQ|NULL (0x0F). */                   // | || [O.3.2] AX_MSK  ||
  OMNI_TABLE_AXIOM_SPEC_BYTES = 62, /**< Stack-only SentinelSpec POD byte size (62 B). */                            // | || [O.3.2] AX_S62  ||
  OMNI_TABLE_AXIOM_TBL_BYTES = 834, /**< Stack-only SentinelTable POD byte size (834 B). */                          // | || [O.3.2] AX_T834 ||
  OMNI_TABLE_AXIOM_CFG_BYTES = 8,   /**< Stack-only table_cfg POD byte size (8 B, 0 pad). */                         // | || [O.3.2] AX_CF8  ||
  OMNI_TABLE_AXIOM_FC_BYTES = 20,   /**< Stack-only Flight Card POD byte size (20 B, 0 pad). */                      // | || [O.3.2] AX_FC20 ||
  OMNI_TABLE_AXIOM_BATON_BIT = 4,   /**< Floor 2A Leaf 2 atomic baton bit (0x04). */                                 // | || [O.3.2] AX_BT04 ||
  OMNI_TABLE_AXIOM_UP_MASK = 3,     /**< Upstream Floor 2A Leaf 0..1 mask (0x03). */                                 // | || [O.3.2] AX_UP03 ||
  OMNI_TABLE_AXIOM_CUM_MASK = 7     /**< Cumulative Floor 2A stage mask Leaf 0..2 (0x07). */                         // | || [O.3.2] AX_CM07 ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief 8-bit void/poison sentinel (0xFF = OMNI_SENTINEL_NULL). */                                                // | || [O.3.2] DOC_V8  ||
#define OMNI_TABLE_VOID_U8 ((uint8_t)OMNI_SENTINEL_NULL)                                                             // | || [PIN] VOID8     ||
/** @brief 16-bit void/poison ABI revision tag sentinel (0xFFFF). */                                                 // | || [O.3.2] DOC_V16 ||
#define OMNI_TABLE_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                       // | || [PIN] VOID16    ||
/** @brief Canonical stale ABI revision probe constant (Rev 4 != Rev 5) for fault tests. */                          // | || [O.3.2] DOC_RV4 ||
#define OMNI_TABLE_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_RV4 ||
/** @brief Disarmed NULL_LOCK probe mask (0x07: missing bit 3 -> fail-closed HALT). */                               // | || [O.3.2] DOC_M07 ||
#define OMNI_TABLE_DISARMED_MASK_07 ((uint8_t)OMNI_U_CONST(0x07))                                                    // | || [PIN] DISARM_07 ||
/** @brief Narrowed valid probe mask (0x0B: HEADER|BANDS|NULL_LOCK without UNIQUENESS -> AWAIT). */                  // | || [O.3.2] DOC_M0B ||
#define OMNI_TABLE_NARROW_MASK_0B ((uint8_t)OMNI_U_CONST(0x0B))                                                      // | || [PIN] NARROW_0B ||
/** @brief Out-of-corridor probe mask (0x1F > 0x0F with NULL_LOCK armed -> ROLLBACK). */                             // | || [O.3.2] DOC_M1F ||
#define OMNI_TABLE_OVER_MASK_1F ((uint8_t)OMNI_U_CONST(0x1F))                                                        // | || [PIN] OVER_1F   ||
/** @brief Canonical non-boolean policy probe constant (2 > 1 -> ROLLBACK). */                                       // | || [O.3.2] DOC_BB2 ||
#define OMNI_TABLE_BAD_BOOL2 ((uint8_t)OMNI_U_CONST(2))                                                              // | || [PIN] BAD_BL2   ||
/** @brief Invalid sentinel-count pin probe constant (12 != 13 -> ROLLBACK). */                                      // | || [O.3.2] DOC_C12 ||
#define OMNI_TABLE_BAD_SLOT_CNT12 ((uint8_t)OMNI_U_CONST(12))                                                        // | || [PIN] BAD_SC12  ||
/** @brief Invalid symbol-cap pin probe constant (25 != 24 -> ROLLBACK). */                                          // | || [O.3.2] DOC_Y25 ||
#define OMNI_TABLE_BAD_SYM_CAP25 ((uint8_t)OMNI_U_CONST(25))                                                         // | || [PIN] BAD_SY25  ||
/** @brief Invalid macro-cap pin probe constant (33 != 32 -> ROLLBACK). */                                           // | || [O.3.2] DOC_K33 ||
#define OMNI_TABLE_BAD_MAC_CAP33 ((uint8_t)OMNI_U_CONST(33))                                                         // | || [PIN] BAD_MK33  ||
/** @brief Out-of-range T4 state probe constant (9 > OMNI_T4_PROCEED -> ROLLBACK). */                                // | || [O.3.2] DOC_T49 ||
#define OMNI_TABLE_BAD_T4_STATE9 ((uint8_t)OMNI_U_CONST(9))                                                          // | || [PIN] BAD_T49   ||
/** @brief Canonical symbol literal anchored to FaithNet 0xFF NULL slot 12. */                                       // | || [O.3.2] DOC_NSY ||
#define OMNI_SENTINEL_NULL_SYMBOL_LIT "TRIT_NULL_SENTINEL"                                                           // | || [PIN] NULL_SYM  ||
/** @brief Canonical C macro literal anchored to FaithNet 0xFF NULL slot 12. */                                      // | || [O.3.2] DOC_NMK ||
#define OMNI_SENTINEL_NULL_MACRO_LIT "OMNI_SENTINEL_NULL"                                                            // | || [PIN] NULL_MAC  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Table Policy Clamps & 62B/834B/8B/20B Twin-Rail POD Ontology | Z=0 FALLBACK ]-------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 2 policy valves & defines 62B/834B + 8B/20B Table PODs.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Steers verify lanes, seed parity & scrub posture safely while 13-slot 0xFF geometry stays immutable.| || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps mask 0x08..0x0F & bools; O.4.3 emits preserved & Twin-Rail PODs.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_TABLE_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_TABLE_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_TABLE_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2A Leaf 2 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_TABLE_HAS_GEN_CONFIG                                                        // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_TABLE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_TABLE_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_TABLE_DEF_VERIFY_MASK) || defined(OMNI_TABLE_STRICT_SEED_PARITY)                                  // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_VERIFY_MASK or STRICT_SEED_PARITY applied. */                      // | || [O.4.1] DOC_IN2 ||
#define OMNI_TABLE_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_TABLE_SCRUB_ON_ZERO)                                                                              // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D SCRUB_ON_ZERO override applied. */                                     // | || [O.4.1] DOC_IN3 ||
#define OMNI_TABLE_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 table fallback defaults apply. */                      // | || [O.4.1] DOC_IN0 ||
#define OMNI_TABLE_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Table Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_TABLE_DEF_VERIFY_MASK                                                                                   // | || [O.4.2] IF_MSK  ||
/** @brief Quarantined default 4-lane verify mask (default 0x0F; bit 3 NULL_LOCK mandatory). */                      // | || [O.4.2] DOC_MSK ||
#define OMNI_TABLE_DEF_VERIFY_MASK OMNI_TABLE_VERIFY_MASK_ALL                                                        // | || [DFLT] MSK=0X0F ||
#endif /* OMNI_TABLE_DEF_VERIFY_MASK */                                                                              // | || [O.4.2] END_MSK ||
#ifndef OMNI_TABLE_STRICT_SEED_PARITY                                                                                // | || [O.4.2] IF_PAR  ||
/** @brief Quarantined seed-parity valve (1 = require 13-slot ROM parity; 0 = structural only). */                   // | || [O.4.2] DOC_PAR ||
#define OMNI_TABLE_STRICT_SEED_PARITY OMNI_U_CONST(1)                                                                // | || [DFLT] PAR=1    ||
#endif /* OMNI_TABLE_STRICT_SEED_PARITY */                                                                           // | || [O.4.2] END_PAR ||
#ifndef OMNI_TABLE_SCRUB_ON_ZERO                                                                                     // | || [O.4.2] IF_SCR  ||
/** @brief Quarantined wipe valve (1 = volatile omni_memzero_fixed on zero; 0 = field zero only). */                 // | || [O.4.2] DOC_SCR ||
#define OMNI_TABLE_SCRUB_ON_ZERO OMNI_U_CONST(1)                                                                     // | || [DFLT] SCR=1    ||
#endif /* OMNI_TABLE_SCRUB_ON_ZERO */                                                                                // | || [O.4.2] END_SCR ||
#if (((OMNI_TABLE_DEF_VERIFY_MASK) & OMNI_TABLE_VERIFY_BIT_NULL_LOCK) == OMNI_U_CONST(0))                            // | || [O.4.2] CLM_NLK ||
#error "O.4 OMNI_TABLE_DEF_VERIFY_MASK must keep bit 3 (0x08 NULL_LOCK) armed"                                       // | || [O.4.2] ERR_NLK ||
#endif                                                                                                               // | || [O.4.2] END_CNL ||
#if ((OMNI_TABLE_DEF_VERIFY_MASK) > OMNI_TABLE_VERIFY_MASK_ALL)                                                      // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_TABLE_DEF_VERIFY_MASK exceeded O.3 4-bit ceiling (0x0F)"                                            // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_TABLE_STRICT_SEED_PARITY) > OMNI_U_CONST(1))                                                              // | || [O.4.2] CLM_PAR ||
#error "O.4 OMNI_TABLE_STRICT_SEED_PARITY must stay within boolean corridor [0, 1]"                                  // | || [O.4.2] ERR_PAR ||
#endif                                                                                                               // | || [O.4.2] END_CPR ||
#if ((OMNI_TABLE_SCRUB_ON_ZERO) > OMNI_U_CONST(1))                                                                   // | || [O.4.2] CLM_SCR ||
#error "O.4 OMNI_TABLE_SCRUB_ON_ZERO must stay within boolean corridor [0, 1]"                                       // | || [O.4.2] ERR_SCR ||
#endif                                                                                                               // | || [O.4.2] END_CSC ||
// || | ---[ O.4.3: Preserved 62B/834B SentinelTable PODs & Twin-Rail 8B/20B Table POD Ontology (!__ASSEMBLER__) ]----- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Fixed-capacity descriptor record for one Tryte5 sentinel slot (62B when bool==1B). */                     // | || [O.4.3] DOC_SSP ||
struct omnicode_sentinel_spec {                                                                                      // | || [O.4.3] ST_SSP  ||
  uint8_t byte_dec;                      /**< Sentinel byte (243..255). */                                           // | || [O.4.3] SS_DEC  ||
  uint8_t band;                          /**< Owning functional sub-band (0..3). */                                  // | || [O.4.3] SS_BND  ||
  uint8_t t4_state;                      /**< Associated T4 judgment state (0..3). */                                // | || [O.4.3] SS_T4   ||
  bool recoverable;                      /**< True if recovery without hard HALT holds. */                           // | || [O.4.3] SS_REC  ||
  uint8_t symbol_len;                    /**< Active byte length of symbol[]. */                                     // | || [O.4.3] SS_SYML ||
  char symbol[OMNI_SENTINEL_SYMBOL_CAP]; /**< Symbolic identifier string. */                                         // | || [O.4.3] SS_SYM  ||
  uint8_t c_macro_len;                   /**< Active byte length of c_macro[]. */                                    // | || [O.4.3] SS_MACL ||
  char c_macro[OMNI_SENTINEL_MACRO_CAP]; /**< Canonical C/C++ macro name. */                                         // | || [O.4.3] SS_MAC  ||
};                                                                                                                   // | || [O.4.3] ST_SSPE ||
typedef struct omnicode_sentinel_spec omnicode_sentinel_spec_t;                                                    // ==| || [O.4.3] TD_SSP  ||
/** @brief Complete 13-slot Tryte5 sentinel contract mirroring Rust SentinelTable (834B). */                         // | || [O.4.3] DOC_STB ||
struct omnicode_sentinel_table {                                                                                     // | || [O.4.3] ST_STB  ||
  uint8_t trits_per_tryte;                                       /**< Packed trits (5). */                           // | || [O.4.3] ST_TRT  ||
  uint16_t radix_states;                                         /**< Tryte5 radix (243). */                         // | || [O.4.3] ST_RAD  ||
  uint8_t data_byte_min;                                         /**< Low payload byte (0). */                       // | || [O.4.3] ST_DMN  ||
  uint8_t data_byte_max;                                         /**< High payload byte (242). */                    // | || [O.4.3] ST_DMX  ||
  uint8_t sentinel_byte_min;                                     /**< Low sentinel (243). */                         // | || [O.4.3] ST_SMN  ||
  uint8_t sentinel_byte_max;                                     /**< High sentinel (255). */                        // | || [O.4.3] ST_SMX  ||
  uint8_t binary_bridge_trits;                                   /**< Bridge trits (6). */                           // | || [O.4.3] ST_BTR  ||
  uint16_t binary_bridge_states;                                 /**< Bridge states (729). */                        // | || [O.4.3] ST_BST  ||
  omnicode_sentinel_band_spec_t bands[OMNI_TRYTE5_BAND_COUNT];   /**< 4 band partitions. */                          // | || [O.4.3] ST_BND  ||
  omnicode_sentinel_spec_t entries[OMNI_TRYTE5_SENTINEL_COUNT];  /**< 13 sentinel records. */                        // | || [O.4.3] ST_ENT  ||
};                                                                                                                   // | || [O.4.3] ST_STBE ||
typedef struct omnicode_sentinel_table omnicode_sentinel_table_t;                                                  // ==| || [O.4.3] TD_STB  ||
/** @brief 2-bit orthogonal provenance tag (00=FALLBACK, 01=CONFIG, 10=DATA, 11=CONFIG_DATA). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_table_source OMNI_ENUM_U32 {                                                                   // | || [O.4.3] SRC_ENM ||
  OMNI_TABLE_SRC_FALLBACK = 0,   /**< Pure Block 2 O.4.2 default card applied (0:AWAIT). */                          // | || [O.4.3] SRC_FLB ||
  OMNI_TABLE_SRC_CONFIG = 1,     /**< Config bit: O.4.1 generated header or -D override. */                          // | || [O.4.3] SRC_CFG ||
  OMNI_TABLE_SRC_DATA = 2,       /**< Data bit: explicit caller policy card (+1 or 0). */                            // | || [O.4.3] SRC_DAT ||
  OMNI_TABLE_SRC_CONFIG_DATA = 3 /**< Composite: config | data (both bits active, 0:AWAIT). */                       // | || [O.4.3] SRC_CDT ||
} omnicode_table_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 2 Table resolution, verification & gates. */                       // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_table_status {                                                                                 // | || [O.4.3] ST_ENUM ||
  OMNI_TABLE_HALT = -2,     /**< Fail-closed NULL:HALT (-2): poison, void or 0xFF breach. */                         // | || [NULL] T_HALT   ||
  OMNI_TABLE_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, corridor skew, dup or gap. */                        // | || [-1] T_ROLLBACK ||
  OMNI_TABLE_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, partial mask or step-down. */                           // | || [0] T_AWAIT     ||
  OMNI_TABLE_PROCEED = 1    /**< Nominal +1:PROCEED: strict 0x0F + seed parity + scrub clear. */                     // | || [+1] T_PROCEED  ||
} omnicode_table_status_t;                                                                                           // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual clarity rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP -2). */                     // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_table_cpi_signal {                                                                             // | || [O.4.3] CPI_ENM ||
  OMNI_TABLE_CPI_TRIP = -2,  /**< NULL:TRIP (-2): mandatory breaker or upstream breach. */                           // | || [NULL] CPI_TRP  ||
  OMNI_TABLE_CPI_THROW = -1, /**< -1:THROW: kinetic boundary refusal on drift or skew. */                            // | || [-1] CPI_THW    ||
  OMNI_TABLE_CPI_CATCH = 0,  /**< 0:CATCH: conscious pause on injected O.4.1 config override. */                     // | || [0] CPI_CAT     ||
  OMNI_TABLE_CPI_CLEAR = 1   /**< +1:CLEAR: unobstructed 13-slot table ground & Leaf 0..1 OK. */                     // | || [+1] CPI_CLR    ||
} omnicode_table_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Leaf 2 Table policy card (2B align, 0 pad, #[repr(C)] ABI ready). */                    // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_table_cfg {                                                                                  // | || [O.4.3] CFG_STR ||
  uint16_t interface_rev;     /**< Interface rev matching OMNI_TABLE_INTERFACE_REV (bytes 0..1). */                  // | || [POD] REV       ||
  uint8_t verify_mask;        /**< Active 4-lane verify mask 0x08..0x0F (NULL_LOCK=0x08, b2). */                     // | || [POD] VER_MSK   ||
  uint8_t strict_seed_parity; /**< 1 = require 13-slot ROM parity; 0 = structural only (byte 3). */                  // | || [POD] SEED_PAR  ||
  uint8_t scrub_on_zero;      /**< 1 = volatile omni_memzero_fixed; 0 = field zero only (byte 4). */                 // | || [POD] SCRUB_Z   ||
  uint8_t sentinel_count_pin; /**< Immutable sentinel slot count pin (must equal 13, byte 5). */                     // | || [POD] CNT_PIN   ||
  uint8_t symbol_cap_pin;     /**< Immutable symbol buffer capacity pin (must equal 24, byte 6). */                  // | || [POD] SYM_PIN   ||
  uint8_t macro_cap_pin;      /**< Immutable c_macro buffer capacity pin (must equal 32, byte 7). */                 // | || [POD] MAC_PIN   ||
} omnicode_table_cfg_t;                                                                                            // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 2 verification, 0x03 up & 0x04 baton. */                     // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_table_flight_card {                                                                          // | || [O.4.3] FC_STR  ||
  uint16_t interface_rev;     /**< Interface rev matching OMNI_TABLE_INTERFACE_REV (bytes 0..1). */                  // | || [FC] INTF_REV   ||
  int8_t si_status;           /**< Micro -SI execution control state (+1/0/-1/-2, byte 2). */                        // | || [FC] SI_STAT    ||
  int8_t cpi_signal;          /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 3). */                     // | || [FC] CPI_SIG    ||
  int8_t sec1_status;         /**< Block 4 A.1 static/table caliber verdict (byte 4). */                             // | || [FC] SEC1_ST    ||
  int8_t sec2_status;         /**< Block 4 A.2 fault-inversion & canary verdict (byte 5). */                         // | || [FC] SEC2_ST    ||
  int8_t sec3_gate;           /**< Block 4 A.3 live provenance triad_gate verdict (byte 6). */                       // | || [FC] SEC3_GT    ||
  int8_t sec4_status;         /**< Block 4 A.4 13-slot/tamper/valve emergence verdict (byte 7). */                   // | || [FC] SEC4_ST    ||
  uint8_t source;             /**< 2-bit provenance omnicode_table_source_t (0..3, byte 8). */                       // | || [FC] SOURCE     ||
  uint8_t active_verify_mask; /**< Resolved active verify mask in 0x08..0x0F (byte 9). */                            // | || [FC] VER_MSK    ||
  uint8_t strict_seed_parity; /**< Resolved strict seed parity valve in [0, 1] (byte 10). */                         // | || [FC] SEED_PAR   ||
  uint8_t scrub_on_zero;      /**< Resolved volatile scrub-on-zero valve in [0, 1] (byte 11). */                     // | || [FC] SCRUB_Z    ||
  uint8_t sentinel_count;     /**< Verified Tryte5 sentinel slot count (13, byte 12). */                             // | || [FC] S_CNT      ||
  uint8_t symbol_cap;         /**< Verified symbol buffer byte capacity (24, byte 13). */                            // | || [FC] SYM_CAP    ||
  uint8_t macro_cap;          /**< Verified c_macro buffer byte capacity (32, byte 14). */                           // | || [FC] MAC_CAP    ||
  uint8_t baton_mask;         /**< Floor 2A Leaf 2 atomic baton (0x04 on commit, else 0, b15). */                    // | || [FC] BATON_MSK  ||
  uint8_t upstream_mask;      /**< Upstream Leaf 0..1 mask (0x03 when ready, else 0, b16). */                        // | || [FC] UP_MASK    ||
  uint8_t commit_ok;          /**< Closing commit latch (1=pass_on/rest, 0=refused, b17). */                         // | || [FC] COMMIT_OK  ||
  uint8_t reserved_pad0;      /**< Explicit ABI zero-pad byte 18 (must equal 0). */                                  // | || [FC] PAD0       ||
  uint8_t reserved_pad1;      /**< Explicit ABI zero-pad byte 19 (must equal 0). */                                  // | || [FC] PAD1       ||
} omnicode_table_flight_card_t;                                                                                    // ==| || [FC] END_FC     ||
/** @brief Compiled Table POD initializer fragment 1 (Rev 5 & default 0x0F verify mask). */                          // | || [O.4.3] DOC_TH  ||
#define OMNI_TB_HEAD (uint16_t)OMNI_TABLE_AXIOM_REV, (uint8_t)OMNI_TABLE_DEF_VERIFY_MASK                             // | || [O.4.3] TB_HEAD ||
/** @brief Compiled Table POD initializer fragment 2 (seed parity & scrub-on-zero valves). */                        // | || [O.4.3] DOC_TP  ||
#define OMNI_TB_POL (uint8_t)OMNI_TABLE_STRICT_SEED_PARITY, (uint8_t)OMNI_TABLE_SCRUB_ON_ZERO                        // | || [O.4.3] TB_POL  ||
/** @brief Compiled Table POD initializer fragment 3 (13 sentinel slots & 24B symbol cap). */                        // | || [O.4.3] DOC_T1  ||
#define OMNI_TB_P1 (uint8_t)OMNI_TRYTE5_SENTINEL_COUNT, (uint8_t)OMNI_SENTINEL_SYMBOL_CAP                            // | || [O.4.3] TB_P1   ||
/** @brief Compiled Table POD initializer fragment 4 (32B c_macro capacity pin). */                                  // | || [O.4.3] DOC_T2  ||
#define OMNI_TB_P2 (uint8_t)OMNI_SENTINEL_MACRO_CAP                                                                  // | || [O.4.3] TB_P2   ||
/** @brief Compiled default POD initializer built from O.3 pins & O.4.2 table valves. */                             // | || [O.4.3] DOC_INI ||
#define OMNI_TABLE_DEFAULT_CFG {OMNI_TB_HEAD, OMNI_TB_POL, OMNI_TB_P1, OMNI_TB_P2}                                 // ==| || [O.4.3] DFLT_CF ||
/** @brief Pure-O.3 fallback fragment 1 (Rev 5 & 0x0F verify mask). */                                               // | || [O.4.3] DOC_FBH ||
#define OMNI_TB_FBH (uint16_t)OMNI_TABLE_AXIOM_REV, (uint8_t)OMNI_TABLE_VERIFY_MASK_ALL                              // | || [O.4.3] TB_FBH  ||
/** @brief Pure-O.3 fallback fragment 2 (strict seed parity=1 & scrub-on-zero=1). */                                 // | || [O.4.3] DOC_FBP ||
#define OMNI_TB_FBP (uint8_t)OMNI_U_CONST(1), (uint8_t)OMNI_U_CONST(1)                                               // | || [O.4.3] TB_FBP  ||
/** @brief Immutable pure-O.3 table fallback POD independent of -D overrides. */                                     // | || [O.4.3] DOC_FB  ||
#define OMNI_TABLE_FALLBACK_CFG {OMNI_TB_FBH, OMNI_TB_FBP, OMNI_TB_P1, OMNI_TB_P2}                                 // ==| || [O.4.3] FB_CFG  ||
/** @brief Return true iff table provenance tag lies within 2-bit corridor [0..3]. */                                // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RET_SV  ||
omni_table_source_is_valid(omnicode_table_source_t s) OMNI_NOEXCEPT {                                                // | || [O.4.3] FN_SV   ||
  return (unsigned int)s <= (unsigned int)OMNI_TABLE_SRC_CONFIG_DATA;                                              // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief Return true iff table provenance tag equals pure in-file FALLBACK (0). */                                 // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RET_SF  ||
omni_table_source_is_fallback(omnicode_table_source_t s) OMNI_NOEXCEPT {                                             // | || [O.4.3] FN_SF   ||
  return s == OMNI_TABLE_SRC_FALLBACK;                                                                             // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief Return true iff table provenance tag carries the config bit (bit 0). */                                   // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RET_SC  ||
omni_table_source_has_config(omnicode_table_source_t s) OMNI_NOEXCEPT {                                              // | || [O.4.3] FN_SC   ||
  return omni_table_source_is_valid(s)                                                                               // | || [O.4.3] SC_CHK1 ||
      && (((unsigned int)s & (unsigned int)OMNI_TABLE_SRC_CONFIG) != 0U);                                          // ==| || [O.4.3] SC_RET  ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief Return true iff table provenance tag carries the data bit (bit 1). */                                     // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RET_SD  ||
omni_table_source_has_data(omnicode_table_source_t s) OMNI_NOEXCEPT {                                                // | || [O.4.3] FN_SD   ||
  return omni_table_source_is_valid(s)                                                                               // | || [O.4.3] SD_CHK1 ||
      && (((unsigned int)s & (unsigned int)OMNI_TABLE_SRC_DATA) != 0U);                                            // ==| || [O.4.3] SD_RET  ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
/** @brief Return compiled default Leaf 2 table policy POD (O.4.2 active valves). */                                 // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_table_cfg_t omni_table_default_cfg(void) OMNI_NOEXCEPT {                       // | || [O.4.3] FN_DCF  ||
  const omnicode_table_cfg_t c = OMNI_TABLE_DEFAULT_CFG;                                                             // | || [O.4.3] DCF_V   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return immutable pure-O.3 Leaf 2 table fallback POD independent of -D overrides. */                       // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_table_cfg_t omni_table_fallback_cfg(void) OMNI_NOEXCEPT {                      // | || [O.4.3] FN_FCF  ||
  const omnicode_table_cfg_t c = OMNI_TABLE_FALLBACK_CFG;                                                            // | || [O.4.3] FCF_V   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Assembles the complete 13-slot hardware stop-sign book in fixed caller memory cleanly, : || [O.5] HUMAN     ||
// ||   :   wipes unused bytes safely, and halts hard if anyone tampers with the final 0xFF master stop lock.           : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 2A Leaf 2 above Leaf 0 (0x01)   : || [O.5] ENGINE    ||
// ||   :   and Leaf 1 (0x02): 62B/834B PODs, 0x08..0x0F verify valves, 8B/20B Flight Cards & baton 0x04 (cum 0x07).    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 2A Leaf 2); yielding across OPENING --> BODY to table builders & verifier. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | SentinelTable Builders, Policy & Verifier  | [Z:+1] BODY   || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Init/Spans/Lookup | [B.2] Policy/Zero | [B.3] Meet & Verifier | [B.4] Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 2A Leaf 2 table builders, span delegation, policy & verifier cogs.     | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Init, Spans & Lookup: Entry/zero/canonical builders (B.1.1) & bytes.h spans + O(1) (B.1.2).  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Policy & Scrub Zero : 8B cfg validator (B.2.1) & atomic resolver + cfg zeroer (B.2.2).       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Meet & Verifier     : Monotone t4_meet, policy eval_table, protocol_status & is_valid (B31). | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract : Pure Y-Space boundary yielding cleanly to Block 4 live table QA bench. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Zero-Heap Table Builders, Floor 0 Span Delegation & O(1) Lookup | Z=0 BUILDERS ]--------------+ || [B.1] BUILDERS  ||
// || | DOC: WHAT - Builds entries/tables from Leaf 1 bands+seeds (B.1.1) & delegates spans/equality/lookup (B.1.2).    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero duplicated band arrays or string loops: reuses Floor 0 bytes.h + Leaf 1 single-source ROM.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 copies via omni_copy_cstr_fixed & fills via band_spec_at/seed_at; B.1.2 delegates fixed eq.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Sentinel Entry Populator, Volatile/Field Zero Initializer & Canonical Table Builder ]-------------- | || [B.1.1] INIT    ||
/**
 * @brief Populate one sentinel spec slot safely using Floor 0 omni_copy_cstr_fixed (NULL-safe).
 * @param[out] dst Destination slot pointer (returns immediately when OMNI_NULL).
 * @param[in] byte_dec Sentinel byte code (243..255).
 * @param[in] band Owning functional sub-band (0..3).
 * @param[in] symbol Symbolic identifier string (may be OMNI_NULL for zeroing).
 * @param[in] c_macro Canonical C/C++ macro identifier string (may be OMNI_NULL for zeroing).
 * @param[in] t4_state Associated OMNI_T4_* state (0..3).
 * @param[in] recoverable True if DAR recovery without hard HALT holds.
 */                                                                                                                  // | || [B.1.1] DOC_SET ||
static inline void omni_set_sentinel_entry(                                                                          // | || [B.1.1] FN_SET  ||
    omnicode_sentinel_spec_t *dst,                                                                                   // | || [B.1.1] ST_P1   ||
    uint8_t byte_dec,                                                                                                // | || [B.1.1] ST_P2   ||
    uint8_t band,                                                                                                    // | || [B.1.1] ST_P3   ||
    const char *symbol,                                                                                              // | || [B.1.1] ST_P4   ||
    const char *c_macro,                                                                                             // | || [B.1.1] ST_P5   ||
    uint8_t t4_state,                                                                                                // | || [B.1.1] ST_P6   ||
    bool recoverable) OMNI_NOEXCEPT {                                                                                // | || [B.1.1] ST_P7   ||
  if (dst == OMNI_NULL) {                                                                                            // | || [B.1.1] ST_NULL ||
    return;                                                                                                          // | || [B.1.1] ST_RET0 ||
  }                                                                                                                  // | || [B.1.1] ST_ENDN ||
  dst->byte_dec = byte_dec;                                                                                          // | || [B.1.1] ST_DEC  ||
  dst->band = band;                                                                                                  // | || [B.1.1] ST_BAND ||
  dst->t4_state = t4_state;                                                                                          // | || [B.1.1] ST_T4   ||
  dst->recoverable = recoverable;                                                                                    // | || [B.1.1] ST_REC  ||
  dst->symbol_len = omni_copy_cstr_fixed(dst->symbol, OMNI_SENTINEL_SYMBOL_CAP, symbol);                             // | || [B.1.1] ST_SYM  ||
  dst->c_macro_len = omni_copy_cstr_fixed(dst->c_macro, OMNI_SENTINEL_MACRO_CAP, c_macro);                           // | || [B.1.1] ST_MAC  ||
}                                                                                                                    // | || [B.1.1] END_SET ||
/** @brief Internal non-volatile zeroer delegating scrub_on_zero=0 posture to Floor 0 bytes.h. */                    // | || [B.1.1] DOC_ZRF ||
static inline void omni_sentinel_table_zero_fields_(omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                  // | || [B.1.1] FN_ZRF  ||
  omni_zero_bytes(out, sizeof(*out));                                                                                // | || [B.1.1] ZRF_ZB  ||
}                                                                                                                    // | || [B.1.1] END_ZRF ||
/** @brief Zero-initialize a 13-slot SentinelTable safely (volatile scrub when default valve=1). */                  // | || [B.1.1] DOC_ZRO ||
static inline void omni_sentinel_table_zero(omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                          // | || [B.1.1] FN_ZRO  ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1.1] ZR_NULL ||
    return;                                                                                                          // | || [B.1.1] ZR_RET0 ||
  }                                                                                                                  // | || [B.1.1] ZR_ENDN ||
  if ((unsigned int)OMNI_TABLE_SCRUB_ON_ZERO != 0U) {                                                                // | || [B.1.1] ZR_IFSC ||
    omni_memzero_fixed(out, sizeof(*out));                                                                           // | || [B.1.1] ZR_SCRB ||
  } else {                                                                                                           // | || [B.1.1] ZR_ELSE ||
    omni_sentinel_table_zero_fields_(out);                                                                           // | || [B.1.1] ZR_FLDS ||
  }                                                                                                                  // | || [B.1.1] ZR_EIF  ||
}                                                                                                                    // | || [B.1.1] END_ZRO ||
/** @brief Fill out with canonical 13-slot Tryte5 sentinel contract from Leaf 1 ROM seeds. */                        // | || [B.1.1] DOC_CAN ||
static inline void omni_sentinel_table_canonical(omnicode_sentinel_table_t *out) OMNI_NOEXCEPT {                     // | || [B.1.1] FN_CAN  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] CN_I    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1.1] CN_NULL ||
    return;                                                                                                          // | || [B.1.1] CN_RET0 ||
  }                                                                                                                  // | || [B.1.1] CN_ENDN ||
  out->trits_per_tryte = (uint8_t)OMNI_TRYTE5_TRITS;                                                                 // | || [B.1.1] CN_TRIT ||
  out->radix_states = (uint16_t)OMNI_TRYTE5_RADIX;                                                                   // | || [B.1.1] CN_RAD  ||
  out->data_byte_min = (uint8_t)OMNI_TRYTE5_DATA_MIN;                                                                // | || [B.1.1] CN_DMIN ||
  out->data_byte_max = (uint8_t)OMNI_TRYTE5_DATA_MAX;                                                                // | || [B.1.1] CN_DMAX ||
  out->sentinel_byte_min = (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;                                                        // | || [B.1.1] CN_SMIN ||
  out->sentinel_byte_max = (uint8_t)OMNI_TRYTE5_SENTINEL_MAX;                                                        // | || [B.1.1] CN_SMAX ||
  out->binary_bridge_trits = (uint8_t)OMNI_TRYTE5_BRIDGE_TRITS;                                                      // | || [B.1.1] CN_BRTR ||
  out->binary_bridge_states = (uint16_t)OMNI_TRYTE5_BRIDGE_STATES;                                                   // | || [B.1.1] CN_BRST ||
  for (i = 0U; i < (size_t)OMNI_TRYTE5_BAND_COUNT; ++i) {                                                            // | || [B.1.1] CN_BLP  ||
    if (omni_dispatch_band_spec_at((uint8_t)i, &out->bands[i]) != OMNI_DISPATCH_PROCEED) {                           // | || [B.1.1] CN_BGET ||
      out->bands[i].band = 0U;                                                                                       // | || [B.1.1] CN_BF0  ||
      out->bands[i].byte_min = 0U;                                                                                   // | || [B.1.1] CN_BF1  ||
      out->bands[i].byte_max = 0U;                                                                                   // | || [B.1.1] CN_BF2  ||
      out->bands[i].slot_count = 0U;                                                                                 // | || [B.1.1] CN_BF3  ||
    }                                                                                                                // | || [B.1.1] CN_EBGT ||
  }                                                                                                                  // | || [B.1.1] CN_EBLP ||
  for (i = 0U; i < (size_t)OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                        // | || [B.1.1] CN_ELP  ||
    const uint8_t code = (uint8_t)((unsigned int)OMNI_TRYTE5_SENTINEL_MIN + (unsigned int)i);                        // | || [B.1.1] CN_CODE ||
    const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(code);                                                 // | || [B.1.1] CN_SEED ||
    if (s == OMNI_NULL) {                                                                                            // | || [B.1.1] CN_CHK  ||
      continue;                                                                                                      // | || [B.1.1] CN_CONT ||
    }                                                                                                                // | || [B.1.1] CN_ECHK ||
    omni_set_sentinel_entry(&out->entries[i], s->byte_dec, s->band, s->symbol,                                       // | || [B.1.1] CN_SET1 ||
                            s->c_macro, s->t4_state, s->recoverable);                                                // | || [B.1.1] CN_SET2 ||
  }                                                                                                                  // | || [B.1.1] CN_EELP ||
}                                                                                                                    // | || [B.1.1] END_CAN ||
// || | ---[ B.1.2: Floor 0 bytes.h Span Delegation, O(1) Rust-Parity Entry Lookup & Deep POD Equality ]--------------- | || [B.1.2] SPANS   ||
/** @brief Return O(1) SentinelSpec pointer for byte_val (243..255), or OMNI_NULL on data. */                        // | || [B.1.2] DOC_EFB ||
OMNI_NODISCARD static inline const omnicode_sentinel_spec_t *omni_sentinel_table_entry_for_byte(                     // | || [B.1.2] FN_EFB  ||
    const omnicode_sentinel_table_t *t, uint8_t byte_val) OMNI_NOEXCEPT {                                            // | || [B.1.2] EFB_P   ||
  if ((t == OMNI_NULL) || !omni_is_sentinel_byte(byte_val)) {                                                        // | || [B.1.2] EFB_CHK ||
    return (const omnicode_sentinel_spec_t *)OMNI_NULL;                                                              // | || [B.1.2] EFB_NUL ||
  }                                                                                                                  // | || [B.1.2] EFB_ECH ||
  {                                                                                                                  // | || [B.1.2] EFB_NOP ||
    const size_t raw_idx = (size_t)(byte_val - (uint8_t)OMNI_TRYTE5_SENTINEL_MIN);                                   // | || [B.1.2] EFB_RAW ||
    const size_t idx = omni_index_nospec(raw_idx, (size_t)OMNI_TRYTE5_SENTINEL_COUNT);                               // | || [B.1.2] EFB_NSP ||
    return &t->entries[idx];                                                                                       // ==| || [B.1.2] EFB_RET ||
  }                                                                                                                  // | || [B.1.2] EFB_NCL ||
}                                                                                                                    // | || [B.1.2] END_EFB ||
/** @brief Compare two omnicode_sentinel_spec_t slots over fields and bounded byte spans cleanly. */                 // | || [B.1.2] DOC_SEQ ||
OMNI_NODISCARD static inline bool omni_sentinel_spec_equal(                                                          // | || [B.1.2] FN_SEQ  ||
    const omnicode_sentinel_spec_t *x, const omnicode_sentinel_spec_t *y) OMNI_NOEXCEPT {                            // | || [B.1.2] SEQ_P   ||
  if ((x == OMNI_NULL) || (y == OMNI_NULL)) {                                                                        // | || [B.1.2] SEQ_NUL ||
    return false;                                                                                                    // | || [B.1.2] SEQ_RT0 ||
  }                                                                                                                  // | || [B.1.2] SEQ_ENL ||
  if ((x->byte_dec != y->byte_dec) || (x->band != y->band)                                                           // | || [B.1.2] SEQ_SC1 ||
      || (x->t4_state != y->t4_state) || (x->recoverable != y->recoverable)) {                                       // | || [B.1.2] SEQ_SC2 ||
    return false;                                                                                                    // | || [B.1.2] SEQ_SCR ||
  }                                                                                                                  // | || [B.1.2] SEQ_ESC ||
  if ((x->symbol_len > (uint8_t)OMNI_SENTINEL_SYMBOL_CAP)                                                            // | || [B.1.2] SEQ_CP1 ||
      || (y->symbol_len > (uint8_t)OMNI_SENTINEL_SYMBOL_CAP)                                                         // | || [B.1.2] SEQ_CP2 ||
      || (x->c_macro_len > (uint8_t)OMNI_SENTINEL_MACRO_CAP)                                                         // | || [B.1.2] SEQ_CP3 ||
      || (y->c_macro_len > (uint8_t)OMNI_SENTINEL_MACRO_CAP)) {                                                      // | || [B.1.2] SEQ_CP4 ||
    return false;                                                                                                    // | || [B.1.2] SEQ_CPR ||
  }                                                                                                                  // | || [B.1.2] SEQ_ECP ||
  return omni_fixed_bytes_eq(x->symbol, x->symbol_len, y->symbol, y->symbol_len)                                     // | || [B.1.2] SEQ_SYM ||
      && omni_fixed_bytes_eq(x->c_macro, x->c_macro_len, y->c_macro, y->c_macro_len);                              // ==| || [B.1.2] SEQ_MAC ||
}                                                                                                                    // | || [B.1.2] END_SEQ ||
/** @brief Compare two full 13-slot SentinelTables field-by-field with OMNI_NULL protection. */                      // | || [B.1.2] DOC_TEQ ||
OMNI_NODISCARD static inline bool omni_sentinel_tables_equal(                                                        // | || [B.1.2] FN_TEQ  ||
    const omnicode_sentinel_table_t *a, const omnicode_sentinel_table_t *b) OMNI_NOEXCEPT {                          // | || [B.1.2] TEQ_P   ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] TEQ_I   ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.1.2] TEQ_NUL ||
    return false;                                                                                                    // | || [B.1.2] TEQ_RT0 ||
  }                                                                                                                  // | || [B.1.2] TEQ_ENL ||
  if ((a->trits_per_tryte != b->trits_per_tryte) || (a->radix_states != b->radix_states)                             // | || [B.1.2] TEQ_H1  ||
      || (a->data_byte_min != b->data_byte_min) || (a->data_byte_max != b->data_byte_max)                            // | || [B.1.2] TEQ_H2  ||
      || (a->sentinel_byte_min != b->sentinel_byte_min)                                                              // | || [B.1.2] TEQ_H3  ||
      || (a->sentinel_byte_max != b->sentinel_byte_max)                                                              // | || [B.1.2] TEQ_H4  ||
      || (a->binary_bridge_trits != b->binary_bridge_trits)                                                          // | || [B.1.2] TEQ_H5  ||
      || (a->binary_bridge_states != b->binary_bridge_states)) {                                                     // | || [B.1.2] TEQ_H6  ||
    return false;                                                                                                    // | || [B.1.2] TEQ_HRT ||
  }                                                                                                                  // | || [B.1.2] TEQ_EHD ||
  for (i = 0U; i < (size_t)OMNI_TRYTE5_BAND_COUNT; ++i) {                                                            // | || [B.1.2] TEQ_BLP ||
    if ((a->bands[i].band != b->bands[i].band) || (a->bands[i].byte_min != b->bands[i].byte_min)                     // | || [B.1.2] TEQ_B1  ||
        || (a->bands[i].byte_max != b->bands[i].byte_max)                                                            // | || [B.1.2] TEQ_B2  ||
        || (a->bands[i].slot_count != b->bands[i].slot_count)) {                                                     // | || [B.1.2] TEQ_B3  ||
      return false;                                                                                                  // | || [B.1.2] TEQ_BRT ||
    }                                                                                                                // | || [B.1.2] TEQ_EB  ||
  }                                                                                                                  // | || [B.1.2] TEQ_EBL ||
  for (i = 0U; i < (size_t)OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                        // | || [B.1.2] TEQ_ELP ||
    if (!omni_sentinel_spec_equal(&a->entries[i], &b->entries[i])) {                                                 // | || [B.1.2] TEQ_ECM ||
      return false;                                                                                                  // | || [B.1.2] TEQ_ERT ||
    }                                                                                                                // | || [B.1.2] TEQ_EE  ||
  }                                                                                                                  // | || [B.1.2] TEQ_EEL ||
  return true;                                                                                                     // ==| || [B.1.2] TEQ_OK  ||
}                                                                                                                    // | || [B.1.2] END_TEQ ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 8B Table Policy Validator, Atomic Resolver & Config-Aware Scrub Zeroer | Z=0 POLICY ]-------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Validates 8B table_cfg cards (B.2.1), resolves atomically & runs policy-steered zeroing (B.2.2).    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods triad.h 4-Signal Quad: disarming 0x08 NULL_LOCK halts (-2) & faults never mutate sinks.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 checks poison/NULL_LOCK -> corridor -> strict/await; B.2.2 commits OMNI_RESTRICT sinks last.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Only 8B Table Policy Validator (+1 Strict / 0 Step-Down / -1 Skew / -2 HALT) ]--------------- | || [B.2.1] VALID   ||
/** @brief Validate 8B table policy card (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT 0x08). */                        // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_table_status                                                              // | || [B.2.1] RET_VAL ||
omni_table_validate_cfg(const omnicode_table_cfg_t *cfg) OMNI_NOEXCEPT {                                             // | || [B.2.1] FN_VAL  ||
  unsigned int vmask;                                                                                                // | || [B.2.1] VAR_VM  ||
  unsigned int null_bit;                                                                                             // | || [B.2.1] VAR_NB  ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  bool skewed;                                                                                                       // | || [B.2.1] VAR_SK  ||
  bool full_strict;                                                                                                  // | || [B.2.1] VAR_FS  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_TABLE_ROLLBACK);                                                              // | || [B.2.1] NUL_THW ||
  vmask = (unsigned int)cfg->verify_mask;                                                                            // | || [B.2.1] GET_VM  ||
  null_bit = (unsigned int)OMNI_TABLE_VERIFY_BIT_NULL_LOCK;                                                          // | || [B.2.1] GET_NB  ||
  healthy = (cfg->interface_rev != 0U) && (cfg->interface_rev != OMNI_TABLE_VOID_REV16)                              // | || [B.2.1] HL_1    ||
      && (cfg->verify_mask != 0U) && (cfg->verify_mask != OMNI_TABLE_VOID_U8)                                        // | || [B.2.1] HL_2    ||
      && ((vmask & null_bit) != 0U) && (cfg->strict_seed_parity != OMNI_TABLE_VOID_U8)                               // | || [B.2.1] HL_3    ||
      && (cfg->scrub_on_zero != OMNI_TABLE_VOID_U8)                                                                  // | || [B.2.1] HL_4    ||
      && (cfg->sentinel_count_pin != 0U) && (cfg->sentinel_count_pin != OMNI_TABLE_VOID_U8)                          // | || [B.2.1] HL_5    ||
      && (cfg->symbol_cap_pin != 0U) && (cfg->symbol_cap_pin != OMNI_TABLE_VOID_U8)                                  // | || [B.2.1] HL_6    ||
      && (cfg->macro_cap_pin != 0U) && (cfg->macro_cap_pin != OMNI_TABLE_VOID_U8);                                   // | || [B.2.1] HL_7    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_TABLE_HALT);                                                                      // | || [B.2.1] HLT_GT  ||
  skewed = (cfg->interface_rev != (uint16_t)OMNI_TABLE_INTERFACE_REV)                                                // | || [B.2.1] SK_1    ||
      || (vmask > (unsigned int)OMNI_TABLE_VERIFY_MASK_ALL)                                                          // | || [B.2.1] SK_2    ||
      || (cfg->strict_seed_parity > 1U) || (cfg->scrub_on_zero > 1U)                                                 // | || [B.2.1] SK_3    ||
      || (cfg->sentinel_count_pin != (uint8_t)OMNI_TRYTE5_SENTINEL_COUNT)                                            // | || [B.2.1] SK_4    ||
      || (cfg->symbol_cap_pin != (uint8_t)OMNI_SENTINEL_SYMBOL_CAP)                                                  // | || [B.2.1] SK_5    ||
      || (cfg->macro_cap_pin != (uint8_t)OMNI_SENTINEL_MACRO_CAP);                                                   // | || [B.2.1] SK_6    ||
  OMNI_THROW_IF(skewed, OMNI_TABLE_ROLLBACK);                                                                        // | || [B.2.1] BAD_THW ||
  full_strict = (vmask == (unsigned int)OMNI_TABLE_VERIFY_MASK_ALL)                                                  // | || [B.2.1] FS_1    ||
      && (cfg->strict_seed_parity == 1U) && (cfg->scrub_on_zero == 1U);                                              // | || [B.2.1] FS_2    ||
  OMNI_CLEAR_IF(full_strict, OMNI_TABLE_PROCEED);                                                                    // | || [B.2.1] OK_CLR  ||
  return OMNI_TABLE_AWAIT;                                                                                         // ==| || [B.2.1] AWT_RET ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
// || | ---[ B.2.2: Validate-Before-Write Atomic Policy Resolver & Config-Aware Scrub Zeroer ]------------------------- | || [B.2.2] RESOLVE ||
/** @brief Resolve Leaf 2 table policy card with explicit 2-bit caller provenance into sinks. */                     // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_resolve_cfg_from(                                 // | || [B.2.2] FN_RF1  ||
    const omnicode_table_cfg_t *raw_cfg,                                                                             // | || [B.2.2] RF_P1   ||
    omnicode_table_source_t caller_src,                                                                              // | || [B.2.2] RF_CSR  ||
    omnicode_table_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] RF_P2   ||
    omnicode_table_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] RF_P3   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] RF_OPN  ||
  const omnicode_table_cfg_t def_cfg = OMNI_TABLE_DEFAULT_CFG;                                                       // | || [B.2.2] DEF_CF  ||
  const bool injected = (OMNI_TABLE_CFG_INJECTED > 0);                                                               // | || [B.2.2] INJ_FLG ||
  enum omnicode_table_status st;                                                                                     // | || [B.2.2] VAR_ST  ||
  if ((out_cfg == OMNI_NULL) || !omni_table_source_is_valid(caller_src)) {                                           // | || [B.2.2] SNK_IF  ||
    if (raw_cfg != OMNI_NULL) {                                                                                      // | || [B.2.2] SNK_RAW ||
      OMNI_TRIPWIRE_GATE(omni_table_validate_cfg(raw_cfg) != OMNI_TABLE_HALT, OMNI_TABLE_HALT);                      // | || [B.2.2] SNK_HLT ||
    }                                                                                                                // | || [B.2.2] SNK_ERW ||
    return OMNI_TABLE_ROLLBACK;                                                                                      // | || [B.2.2] SNK_RBK ||
  }                                                                                                                  // | || [B.2.2] SNK_END ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.2] DEF_IF  ||
    st = omni_table_validate_cfg(&def_cfg);                                                                          // | || [B.2.2] DEF_VAL ||
    OMNI_TRIPWIRE_GATE(st != OMNI_TABLE_HALT, OMNI_TABLE_HALT);                                                      // | || [B.2.2] DEF_HLT ||
    OMNI_THROW_IF(st == OMNI_TABLE_ROLLBACK, OMNI_TABLE_ROLLBACK);                                                   // | || [B.2.2] DEF_RBK ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.2] DEF_WCF ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] DEF_SIF ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_TABLE_SRC_CONFIG, OMNI_TABLE_SRC_FALLBACK);                            // | || [B.2.2] DEF_WSR ||
    }                                                                                                                // | || [B.2.2] DEF_SEN ||
    return OMNI_TABLE_AWAIT;                                                                                         // | || [B.2.2] DEF_RET ||
  }                                                                                                                  // | || [B.2.2] DEF_END ||
  st = omni_table_validate_cfg(raw_cfg);                                                                             // | || [B.2.2] RAW_VAL ||
  OMNI_TRIPWIRE_GATE(st != OMNI_TABLE_HALT, OMNI_TABLE_HALT);                                                        // | || [B.2.2] RAW_HLT ||
  OMNI_THROW_IF(st == OMNI_TABLE_ROLLBACK, OMNI_TABLE_ROLLBACK);                                                     // | || [B.2.2] RAW_RBK ||
  {                                                                                                                  // | || [B.2.2] EFF_BLK ||
    const omnicode_table_source_t eff_src = OMNI_CATCH_OR(                                                           // | || [B.2.2] EFF_1   ||
        caller_src == OMNI_TABLE_SRC_FALLBACK, OMNI_TABLE_SRC_DATA, caller_src);                                     // | || [B.2.2] EFF_2   ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.2.2] RAW_WCF ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.2.2] RAW_WSR ||
    if (omni_table_source_has_config(eff_src)) {                                                                     // | || [B.2.2] CFG_IF  ||
      return OMNI_TABLE_AWAIT;                                                                                       // | || [B.2.2] CFG_AWT ||
    }                                                                                                                // | || [B.2.2] CFG_EN  ||
  }                                                                                                                  // | || [B.2.2] EFF_END ||
  return st;                                                                                                       // ==| || [B.2.2] RAW_RET ||
}                                                                                                                    // | || [B.2.2] END_RSF ||
/**
 * @brief Resolve Leaf 2 table policy card and provenance atomically into caller stack sinks.
 * @param[in] raw_cfg Optional caller policy card (OMNI_NULL selects Block 2 O.4.2 fallback card).
 * @param[out] out_cfg Mandatory non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for FALLBACK/CONFIG/DATA provenance.
 * @return +1:PROCEED (strict caller), 0:AWAIT (fallback/step-down), -1:ROLLBACK, or -2:HALT.
 */                                                                                                                  // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_resolve_cfg(                                      // | || [B.2.2] FN_RES  ||
    const omnicode_table_cfg_t *raw_cfg,                                                                             // | || [B.2.2] RES_P1  ||
    omnicode_table_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] RES_P2  ||
    omnicode_table_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] RES_P3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] RES_OPN ||
  return omni_table_resolve_cfg_from(raw_cfg, OMNI_TABLE_SRC_DATA, out_cfg, out_src);                              // ==| || [B.2.2] RES_DL  ||
}                                                                                                                    // | || [B.2.2] END_RES ||
/** @brief Zero a 13-slot SentinelTable under explicit policy cfg (volatile scrub vs field zero). */                 // | || [B.2.2] DOC_ZCF ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_sentinel_table_zero_with_cfg(                           // | || [B.2.2] FN_ZCF  ||
    omnicode_sentinel_table_t *out, const omnicode_table_cfg_t *cfg) OMNI_NOEXCEPT {                                 // | || [B.2.2] ZCF_P   ||
  const omnicode_table_cfg_t def_cfg = OMNI_TABLE_DEFAULT_CFG;                                                       // | || [B.2.2] ZCF_DEF ||
  const omnicode_table_cfg_t *act = (cfg != OMNI_NULL) ? cfg : &def_cfg;                                             // | || [B.2.2] ZCF_ACT ||
  const enum omnicode_table_status cfg_st = omni_table_validate_cfg(act);                                            // | || [B.2.2] ZCF_VAL ||
  OMNI_TRIPWIRE_GATE(cfg_st != OMNI_TABLE_HALT, OMNI_TABLE_HALT);                                                    // | || [B.2.2] ZCF_HLT ||
  OMNI_THROW_IF((out == OMNI_NULL) || (cfg_st == OMNI_TABLE_ROLLBACK), OMNI_TABLE_ROLLBACK);                         // | || [B.2.2] ZCF_RBK ||
  if (act->scrub_on_zero != 0U) {                                                                                    // | || [B.2.2] ZCF_SC1 ||
    omni_memzero_fixed(out, sizeof(*out));                                                                           // | || [B.2.2] ZCF_SCR ||
  } else {                                                                                                           // | || [B.2.2] ZCF_EL  ||
    omni_sentinel_table_zero_fields_(out);                                                                           // | || [B.2.2] ZCF_FLD ||
  }                                                                                                                  // | || [B.2.2] ZCF_EIF ||
  return cfg_st;                                                                                                   // ==| || [B.2.2] ZCF_RET ||
}                                                                                                                    // | || [B.2.2] END_ZCF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Monotone T4 Meet, Policy-Aware Table Verifier & Rust-Parity is_valid | Z=0 VERIFIER ]---------+ || [B.3] VERIFIER  ||
// || | DOC: WHAT - Computes T4 meet, evaluates 13-slot tables under cfg & exposes preserved omni_sentinel_table_is_val.| || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates populated 0xFF anchor breaches (-2 HALT) from zeroed/structural/seed drift (-1 ROLLBACK). | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 runs single-source eval_table_valid_ shared by eval_table(), protocol_status() & is_valid().  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Monotone T4 Meet, Single-Source Policy Table Evaluator, Protocol Status & Preserved is_valid ]----- | || [B.3.1] GATE    ||
/** @brief Monotone T4 meet: HALT(-2) < ROLLBACK(-1) < AWAIT(0) < PROCEED(+1). */                                    // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_t4_meet(                                          // | || [B.3.1] FN_MT   ||
    enum omnicode_table_status a, enum omnicode_table_status b) OMNI_NOEXCEPT {                                      // | || [B.3.1] MT_P    ||
  if (((int)a <= (int)OMNI_TABLE_HALT) || ((int)b <= (int)OMNI_TABLE_HALT)) {                                        // | || [B.3.1] MT_HLT  ||
    return OMNI_TABLE_HALT;                                                                                          // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_TABLE_ROLLBACK) || ((int)b == (int)OMNI_TABLE_ROLLBACK)) {                                // | || [B.3.1] MT_RBK  ||
    return OMNI_TABLE_ROLLBACK;                                                                                      // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_TABLE_AWAIT) || ((int)b == (int)OMNI_TABLE_AWAIT)) {                                      // | || [B.3.1] MT_AWT  ||
    return OMNI_TABLE_AWAIT;                                                                                         // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_TABLE_PROCEED;                                                                                       // ==| || [B.3.1] MT_PRD  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief O(1) 0xFF NULL anchor invariant check on populated SentinelTable (false = -2:HALT). */                    // | || [B.3.1] DOC_ANC ||
OMNI_NODISCARD static inline bool omni_table_null_anchor_ok_(                                                        // | || [B.3.1] FN_ANC1 ||
    const omnicode_sentinel_table_t *t) OMNI_NOEXCEPT {                                                              // | || [B.3.1] FN_ANC2 ||
  const size_t null_idx = (size_t)OMNI_SENTINEL_NULL_SLOT_IDX;                                                       // | || [B.3.1] ANC_IDX ||
  const omnicode_sentinel_spec_t *ns;                                                                                // | || [B.3.1] ANC_NS  ||
  bool populated;                                                                                                    // | || [B.3.1] ANC_POP ||
  if (t == OMNI_NULL) { return true; }                                                                               // | || [B.3.1] ANC_NUL ||
  populated = (t->trits_per_tryte != 0U) || (t->radix_states != 0U)                                                  // | || [B.3.1] ANC_P1  ||
      || (t->entries[0].byte_dec != 0U) || (t->entries[null_idx].byte_dec != 0U);                                    // | || [B.3.1] ANC_P2  ||
  if (!populated) { return true; }                                                                                   // | || [B.3.1] ANC_EMP ||
  ns = &t->entries[null_idx];                                                                                        // | || [B.3.1] ANC_GET ||
  return (ns->byte_dec == (uint8_t)OMNI_SENTINEL_NULL)                                                               // | || [B.3.1] ANC_C1  ||
      && (ns->band == (uint8_t)OMNI_BAND_NULL_ANCHOR) && !ns->recoverable                                            // | || [B.3.1] ANC_C2  ||
      && (ns->t4_state == (uint8_t)OMNI_T4_HALT)                                                                     // | || [B.3.1] ANC_C3  ||
      && omni_fixed_matches_lit(ns->symbol, ns->symbol_len, OMNI_SENTINEL_NULL_SYMBOL_LIT)                           // | || [B.3.1] ANC_C4  ||
      && omni_fixed_matches_lit(ns->c_macro, ns->c_macro_len, OMNI_SENTINEL_NULL_MACRO_LIT);                       // ==| || [B.3.1] ANC_C5  ||
}                                                                                                                    // | || [B.3.1] END_ANC ||
/** @brief Core table evaluator with pre-validated cfg (0xFF HALT vs structural ROLLBACK). */                        // | || [B.3.1] DOC_EVV ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_eval_table_valid_(                                // | || [B.3.1] FN_EVV  ||
    const omnicode_sentinel_table_t *t, const omnicode_table_cfg_t *cfg) OMNI_NOEXCEPT {                             // | || [B.3.1] EVV_P   ||
  const unsigned int vmask = (unsigned int)cfg->verify_mask;                                                         // | || [B.3.1] EVV_VM  ||
  const size_t null_idx = (size_t)OMNI_SENTINEL_NULL_SLOT_IDX;                                                       // | || [B.3.1] EVV_NIX ||
  size_t i = 0U;                                                                                                     // | || [B.3.1] EVV_I   ||
  size_t j = 0U;                                                                                                     // | || [B.3.1] EVV_J   ||
  bool populated;                                                                                                    // | || [B.3.1] EVV_POP ||
  bool full_strict;                                                                                                  // | || [B.3.1] EVV_FS  ||
  OMNI_THROW_IF(t == OMNI_NULL, OMNI_TABLE_ROLLBACK);                                                                // | || [B.3.1] EVV_NUL ||
  populated = (t->trits_per_tryte != 0U) || (t->radix_states != 0U)                                                  // | || [B.3.1] EVV_P1  ||
      || (t->entries[0].byte_dec != 0U) || (t->entries[null_idx].byte_dec != 0U);                                    // | || [B.3.1] EVV_P2  ||
  OMNI_THROW_IF(!populated, OMNI_TABLE_ROLLBACK);                                                                    // | || [B.3.1] EVV_EMP ||
  OMNI_TRIPWIRE_GATE(omni_table_null_anchor_ok_(t), OMNI_TABLE_HALT);                                                // | || [B.3.1] EVV_HLT ||
  if ((vmask & (unsigned int)OMNI_TABLE_VERIFY_BIT_HEADER) != 0U) {                                                  // | || [B.3.1] EVV_HIF ||
    const bool hdr_ok = (t->trits_per_tryte == (uint8_t)OMNI_TRYTE5_TRITS)                                           // | || [B.3.1] EVV_H1  ||
        && (t->radix_states == (uint16_t)OMNI_TRYTE5_RADIX)                                                          // | || [B.3.1] EVV_H2  ||
        && (t->data_byte_min == (uint8_t)OMNI_TRYTE5_DATA_MIN)                                                       // | || [B.3.1] EVV_H3  ||
        && (t->data_byte_max == (uint8_t)OMNI_TRYTE5_DATA_MAX)                                                       // | || [B.3.1] EVV_H4  ||
        && (t->sentinel_byte_min == (uint8_t)OMNI_TRYTE5_SENTINEL_MIN)                                               // | || [B.3.1] EVV_H5  ||
        && (t->sentinel_byte_max == (uint8_t)OMNI_TRYTE5_SENTINEL_MAX)                                               // | || [B.3.1] EVV_H6  ||
        && (t->binary_bridge_trits == (uint8_t)OMNI_TRYTE5_BRIDGE_TRITS)                                             // | || [B.3.1] EVV_H7  ||
        && (t->binary_bridge_states == (uint16_t)OMNI_TRYTE5_BRIDGE_STATES);                                         // | || [B.3.1] EVV_H8  ||
    OMNI_THROW_IF(!hdr_ok, OMNI_TABLE_ROLLBACK);                                                                     // | || [B.3.1] EVV_HTW ||
  }                                                                                                                  // | || [B.3.1] EVV_HE  ||
  if ((vmask & (unsigned int)OMNI_TABLE_VERIFY_BIT_BANDS) != 0U) {                                                   // | || [B.3.1] EVV_BIF ||
    uint8_t cursor = (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;                                                              // | || [B.3.1] EVV_CUR ||
    unsigned int slot_sum = 0U;                                                                                      // | || [B.3.1] EVV_SUM ||
    for (i = 0U; i < (size_t)OMNI_TRYTE5_BAND_COUNT; ++i) {                                                          // | || [B.3.1] EVV_BLP ||
      const omnicode_sentinel_band_spec_t *b = &t->bands[i];                                                         // | || [B.3.1] EVV_BPT ||
      const unsigned int span = (unsigned int)(b->byte_max - b->byte_min) + 1U;                                      // | || [B.3.1] EVV_SPN ||
      OMNI_THROW_IF((b->band != (uint8_t)i) || (b->byte_min != cursor)                                               // | || [B.3.1] EVV_BC1 ||
                        || (b->byte_max < b->byte_min) || (span != (unsigned int)b->slot_count),                     // | || [B.3.1] EVV_BC2 ||
                    OMNI_TABLE_ROLLBACK);                                                                            // | || [B.3.1] EVV_BT1 ||
      slot_sum += (unsigned int)b->slot_count;                                                                       // | || [B.3.1] EVV_ADD ||
      if (i + 1U < (size_t)OMNI_TRYTE5_BAND_COUNT) {                                                                 // | || [B.3.1] EVV_ADV ||
        OMNI_THROW_IF(b->byte_max == (uint8_t)OMNI_TRYTE5_SENTINEL_MAX, OMNI_TABLE_ROLLBACK);                        // | || [B.3.1] EVV_WRP ||
        cursor = (uint8_t)((unsigned int)b->byte_max + 1U);                                                          // | || [B.3.1] EVV_INC ||
      } else {                                                                                                       // | || [B.3.1] EVV_BEL ||
        OMNI_THROW_IF(b->byte_max != (uint8_t)OMNI_TRYTE5_SENTINEL_MAX, OMNI_TABLE_ROLLBACK);                        // | || [B.3.1] EVV_BMX ||
      }                                                                                                              // | || [B.3.1] EVV_EAD ||
    }                                                                                                                // | || [B.3.1] EVV_EBL ||
    OMNI_THROW_IF(slot_sum != (unsigned int)OMNI_TRYTE5_SENTINEL_COUNT, OMNI_TABLE_ROLLBACK);                        // | || [B.3.1] EVV_S13 ||
    for (i = 0U; i < (size_t)OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                      // | || [B.3.1] EVV_ELP ||
      const omnicode_sentinel_spec_t *e = &t->entries[i];                                                            // | || [B.3.1] EVV_EPT ||
      const uint8_t exp_b = (uint8_t)((unsigned int)OMNI_TRYTE5_SENTINEL_MIN + (unsigned int)i);                     // | || [B.3.1] EVV_EXP ||
      size_t b_idx;                                                                                                  // | || [B.3.1] EVV_BID ||
      OMNI_THROW_IF((e->byte_dec != exp_b) || (e->band >= (uint8_t)OMNI_TRYTE5_BAND_COUNT)                           // | || [B.3.1] EVV_EC1 ||
                        || (e->t4_state > (uint8_t)OMNI_T4_PROCEED) || (e->symbol_len == 0U)                         // | || [B.3.1] EVV_EC2 ||
                        || (e->symbol_len > (uint8_t)OMNI_SENTINEL_SYMBOL_CAP)                                       // | || [B.3.1] EVV_EC3 ||
                        || (e->c_macro_len == 0U)                                                                    // | || [B.3.1] EVV_EC4 ||
                        || (e->c_macro_len > (uint8_t)OMNI_SENTINEL_MACRO_CAP),                                      // | || [B.3.1] EVV_EC5 ||
                    OMNI_TABLE_ROLLBACK);                                                                            // | || [B.3.1] EVV_ET1 ||
      b_idx = omni_index_nospec((size_t)e->band, (size_t)OMNI_TRYTE5_BAND_COUNT);                                    // | || [B.3.1] EVV_NSP ||
      OMNI_THROW_IF((exp_b < t->bands[b_idx].byte_min) || (exp_b > t->bands[b_idx].byte_max),                        // | || [B.3.1] EVV_EC6 ||
                    OMNI_TABLE_ROLLBACK);                                                                            // | || [B.3.1] EVV_ET2 ||
    }                                                                                                                // | || [B.3.1] EVV_EEL ||
  }                                                                                                                  // | || [B.3.1] EVV_BE  ||
  if ((vmask & (unsigned int)OMNI_TABLE_VERIFY_BIT_UNIQUENESS) != 0U) {                                              // | || [B.3.1] EVV_UIF ||
    for (i = 0U; i < (size_t)OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                      // | || [B.3.1] EVV_UL1 ||
      const omnicode_sentinel_spec_t *e = &t->entries[i];                                                            // | || [B.3.1] EVV_UE1 ||
      OMNI_THROW_IF((e->symbol_len == 0U) || (e->symbol_len > (uint8_t)OMNI_SENTINEL_SYMBOL_CAP)                     // | || [B.3.1] EVV_UC1 ||
                        || (e->c_macro_len == 0U)                                                                    // | || [B.3.1] EVV_UC2 ||
                        || (e->c_macro_len > (uint8_t)OMNI_SENTINEL_MACRO_CAP),                                      // | || [B.3.1] EVV_UC3 ||
                    OMNI_TABLE_ROLLBACK);                                                                            // | || [B.3.1] EVV_UT1 ||
      for (j = i + 1U; j < (size_t)OMNI_TRYTE5_SENTINEL_COUNT; ++j) {                                                // | || [B.3.1] EVV_UL2 ||
        const omnicode_sentinel_spec_t *o = &t->entries[j];                                                          // | || [B.3.1] EVV_UE2 ||
        const bool dup = omni_fixed_bytes_eq(e->symbol, e->symbol_len, o->symbol, o->symbol_len)                     // | || [B.3.1] EVV_USY ||
            || omni_fixed_bytes_eq(e->c_macro, e->c_macro_len, o->c_macro, o->c_macro_len);                          // | || [B.3.1] EVV_UMK ||
        OMNI_THROW_IF(dup, OMNI_TABLE_ROLLBACK);                                                                     // | || [B.3.1] EVV_UT2 ||
      }                                                                                                              // | || [B.3.1] EVV_EU2 ||
    }                                                                                                                // | || [B.3.1] EVV_EU1 ||
  }                                                                                                                  // | || [B.3.1] EVV_UE  ||
  if (cfg->strict_seed_parity != 0U) {                                                                               // | || [B.3.1] EVV_SIF ||
    for (i = 0U; i < (size_t)OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                      // | || [B.3.1] EVV_SLP ||
      const uint8_t exp_b = (uint8_t)((unsigned int)OMNI_TRYTE5_SENTINEL_MIN + (unsigned int)i);                     // | || [B.3.1] EVV_SXP ||
      const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(exp_b);                                              // | || [B.3.1] EVV_SSD ||
      const omnicode_sentinel_spec_t *e = &t->entries[i];                                                            // | || [B.3.1] EVV_SEP ||
      OMNI_TRIPWIRE_GATE(s != OMNI_NULL, OMNI_TABLE_HALT);                                                           // | || [B.3.1] EVV_SNL ||
      OMNI_THROW_IF((e->byte_dec != s->byte_dec) || (e->band != s->band)                                             // | || [B.3.1] EVV_SC1 ||
                        || (e->t4_state != s->t4_state) || (e->recoverable != s->recoverable)                        // | || [B.3.1] EVV_SC2 ||
                        || !omni_fixed_matches_lit(e->symbol, e->symbol_len, s->symbol)                              // | || [B.3.1] EVV_SC3 ||
                        || !omni_fixed_matches_lit(e->c_macro, e->c_macro_len, s->c_macro),                          // | || [B.3.1] EVV_SC4 ||
                    OMNI_TABLE_ROLLBACK);                                                                            // | || [B.3.1] EVV_STW ||
    }                                                                                                                // | || [B.3.1] EVV_ESL ||
  }                                                                                                                  // | || [B.3.1] EVV_SE  ||
  full_strict = (vmask == (unsigned int)OMNI_TABLE_VERIFY_MASK_ALL)                                                  // | || [B.3.1] EVV_FS1 ||
      && (cfg->strict_seed_parity == 1U) && (cfg->scrub_on_zero == 1U);                                              // | || [B.3.1] EVV_FS2 ||
  OMNI_CLEAR_IF(full_strict, OMNI_TABLE_PROCEED);                                                                    // | || [B.3.1] EVV_CLR ||
  return OMNI_TABLE_AWAIT;                                                                                         // ==| || [B.3.1] EVV_AWT ||
}                                                                                                                    // | || [B.3.1] END_EVV ||
/** @brief Evaluate a 13-slot SentinelTable under optional policy cfg (OMNI_NULL=default). */                        // | || [B.3.1] DOC_EVT ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_eval_table(                                       // | || [B.3.1] FN_EVT  ||
    const omnicode_sentinel_table_t *t, const omnicode_table_cfg_t *cfg) OMNI_NOEXCEPT {                             // | || [B.3.1] EVT_P   ||
  const omnicode_table_cfg_t def_cfg = OMNI_TABLE_DEFAULT_CFG;                                                       // | || [B.3.1] EVT_DEF ||
  const omnicode_table_cfg_t *act = (cfg != OMNI_NULL) ? cfg : &def_cfg;                                             // | || [B.3.1] EVT_ACT ||
  const enum omnicode_table_status cfg_st = omni_table_validate_cfg(act);                                            // | || [B.3.1] EVT_VAL ||
  OMNI_TRIPWIRE_GATE(cfg_st != OMNI_TABLE_HALT, OMNI_TABLE_HALT);                                                    // | || [B.3.1] EVT_HLT ||
  OMNI_THROW_IF(cfg_st == OMNI_TABLE_ROLLBACK, OMNI_TABLE_ROLLBACK);                                                 // | || [B.3.1] EVT_RBK ||
  return omni_table_eval_table_valid_(t, act);                                                                     // ==| || [B.3.1] EVT_RUN ||
}                                                                                                                    // | || [B.3.1] END_EVT ||
/** @brief Hydrate canonical 13-slot fallback SentinelTable & stamp fallback/config provenance. */                   // | || [B.3.1] DOC_TFB ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_sentinel_table_fallback(                                // | || [B.3.1] FN_TFB1 ||
    omnicode_sentinel_table_t *OMNI_RESTRICT out_table,                                                              // | || [B.3.1] FN_TFB2 ||
    omnicode_table_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.3.1] FN_TFB3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_TFB4 ||
  const bool injected = (OMNI_TABLE_CFG_INJECTED > 0);                                                               // | || [B.3.1] TFB_INJ ||
  OMNI_THROW_IF(out_table == OMNI_NULL, OMNI_TABLE_ROLLBACK);                                                        // | || [B.3.1] TFB_NUL ||
  omni_sentinel_table_canonical(out_table);                                                                          // | || [B.3.1] TFB_CAN ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.3.1] TFB_S1  ||
    *out_src = OMNI_CATCH_OR(injected, OMNI_TABLE_SRC_CONFIG, OMNI_TABLE_SRC_FALLBACK);                              // | || [B.3.1] TFB_S2  ||
  }                                                                                                                  // | || [B.3.1] TFB_S3  ||
  return OMNI_TABLE_AWAIT;                                                                                         // ==| || [B.3.1] TFB_RET ||
}                                                                                                                    // | || [B.3.1] END_TFB ||
/** @brief Evaluate reader-hydrated SentinelTable & compose 2-bit table|cfg provenance. */                           // | || [B.3.1] DOC_EVF ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_eval_table_from(                                  // | || [B.3.1] FN_EVF1 ||
    const omnicode_sentinel_table_t *tbl,                                                                            // | || [B.3.1] FN_EVF2 ||
    omnicode_table_source_t tbl_src,                                                                                 // | || [B.3.1] FN_EVF3 ||
    const omnicode_table_cfg_t *cfg,                                                                                 // | || [B.3.1] FN_EVF4 ||
    omnicode_table_source_t cfg_src,                                                                                 // | || [B.3.1] FN_EVF5 ||
    omnicode_table_source_t *OMNI_RESTRICT out_combined_src                                                          // | || [B.3.1] FN_EVF6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_EVF7 ||
  omnicode_table_cfg_t res_cfg;                                                                                      // | || [B.3.1] EVF_RCF ||
  omnicode_table_source_t res_csrc = OMNI_TABLE_SRC_FALLBACK;                                                        // | || [B.3.1] EVF_RCS ||
  omnicode_table_source_t comb_src;                                                                                  // | || [B.3.1] EVF_CS  ||
  enum omnicode_table_status cfg_st;                                                                                 // | || [B.3.1] EVF_CST ||
  enum omnicode_table_status tbl_st;                                                                                 // | || [B.3.1] EVF_TST ||
  enum omnicode_table_status comb_st;                                                                                // | || [B.3.1] EVF_MST ||
  OMNI_TRIPWIRE_GATE(omni_table_null_anchor_ok_(tbl), OMNI_TABLE_HALT);                                              // | || [B.3.1] EVF_H3  ||
  cfg_st = omni_table_resolve_cfg_from(cfg, cfg_src, &res_cfg, &res_csrc);                                           // | || [B.3.1] EVF_RES ||
  OMNI_TRIPWIRE_GATE(cfg_st != OMNI_TABLE_HALT, OMNI_TABLE_HALT);                                                    // | || [B.3.1] EVF_CH  ||
  OMNI_THROW_IF(!omni_table_source_is_valid(tbl_src), OMNI_TABLE_ROLLBACK);                                          // | || [B.3.1] EVF_R1  ||
  OMNI_THROW_IF(cfg_st < OMNI_TABLE_AWAIT, cfg_st);                                                                  // | || [B.3.1] EVF_CR  ||
  tbl_st = omni_table_eval_table_valid_(tbl, &res_cfg);                                                              // | || [B.3.1] EVF_EV  ||
  OMNI_TRIPWIRE_GATE(tbl_st != OMNI_TABLE_HALT, OMNI_TABLE_HALT);                                                    // | || [B.3.1] EVF_TH  ||
  OMNI_THROW_IF(tbl_st < OMNI_TABLE_AWAIT, tbl_st);                                                                  // | || [B.3.1] EVF_TR  ||
  comb_src = (omnicode_table_source_t)((unsigned int)tbl_src | (unsigned int)res_csrc);                              // | || [B.3.1] EVF_OR  ||
  comb_st = omni_table_t4_meet(cfg_st, tbl_st);                                                                      // | || [B.3.1] EVF_MT  ||
  if ((tbl_src != OMNI_TABLE_SRC_DATA) || omni_table_source_has_config(comb_src)) {                                  // | || [B.3.1] EVF_AW1 ||
    comb_st = omni_table_t4_meet(comb_st, OMNI_TABLE_AWAIT);                                                         // | || [B.3.1] EVF_AW2 ||
  }                                                                                                                  // | || [B.3.1] EVF_AW3 ||
  if (out_combined_src != OMNI_NULL) { *out_combined_src = comb_src; }                                               // | || [B.3.1] EVF_WSR ||
  return comb_st;                                                                                                  // ==| || [B.3.1] EVF_RET ||
}                                                                                                                    // | || [B.3.1] END_EVF ||
/** @brief Report live Leaf 2 protocol posture for optional caller policy cfg (+1/0/-1/-2). */                       // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_table_status                                                              // | || [B.3.1] RET_PRO ||
omni_table_protocol_status(const omnicode_table_cfg_t *cfg) OMNI_NOEXCEPT {                                          // | || [B.3.1] FN_PRO  ||
  omnicode_table_cfg_t resolved;                                                                                     // | || [B.3.1] PRO_CF  ||
  omnicode_table_source_t src = OMNI_TABLE_SRC_FALLBACK;                                                             // | || [B.3.1] PRO_SR  ||
  return omni_table_resolve_cfg(cfg, &resolved, &src);                                                             // ==| || [B.3.1] PRO_RET ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
/** @brief Preserved Rust-parity SentinelTable structural verifier (HEADER|BANDS|UNIQ|0xFF). */                      // | || [B.3.1] DOC_ISV ||
OMNI_NODISCARD static inline bool omni_sentinel_table_is_valid(                                                      // | || [B.3.1] FN_ISV  ||
    const omnicode_sentinel_table_t *t) OMNI_NOEXCEPT {                                                              // | || [B.3.1] ISV_P   ||
  const omnicode_table_cfg_t struct_cfg = {                                                                          // | || [B.3.1] ISV_CF1 ||
      (uint16_t)OMNI_TABLE_AXIOM_REV, (uint8_t)OMNI_TABLE_VERIFY_MASK_ALL, 0U, 1U,                                   // | || [B.3.1] ISV_CF2 ||
      (uint8_t)OMNI_TRYTE5_SENTINEL_COUNT, (uint8_t)OMNI_SENTINEL_SYMBOL_CAP,                                        // | || [B.3.1] ISV_CF3 ||
      (uint8_t)OMNI_SENTINEL_MACRO_CAP};                                                                             // | || [B.3.1] ISV_CF4 ||
  return omni_table_eval_table_valid_(t, &struct_cfg) >= OMNI_TABLE_AWAIT;                                         // ==| || [B.3.1] ISV_RET ||
}                                                                                                                    // | || [B.3.1] END_ISV ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps 13-slot table builders, safe wipes, span compares & tamper verifiers in one      : || [B.4] HUMAN     ||
// ||   :   zero-heap drawer so disk blueprints and compiled tables agree slot for slot without string library bloat.   : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Reuses Floor 0 bytes.h + Leaf 1 band_spec_at/seed_at single-source ROM, : || [B.4] ENGINE    ||
// ||   :   separating populated 0xFF breaches (-2 HALT) from structural/zeroed/seed drift (-1 ROLLBACK) cleanly.       : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   : All 3 Leaf 2 Table Body subsystems settled; yielding cleanly across BODY --> AUDIT to Block 4 4x4 QA bench.   : || [B.4] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | 4x4 Table State Machine   | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & 4x4 Table Bench Map (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]----+ || [A.0] QA_INDEX  ||
// || | - [class]   c_header   : Freestanding Floor 2A Leaf 2 4x4 state-machine bench (9 static asserts + 1 tripwire).  | || [A.0] HOST_CLS  ||
// || | - [A.1]     [VERIFY]   Section 1 Always Pass : 9 OMNI_STATIC_ASSERT pins + O(1) omni_table_sec1_always_pass().  | || [A.0] ITEM_1    ||
// || | - [A.2]     [VALIDATE] Section 2 Never Fail  : Fault-inversion canaries, omni_table_self_audit & legacy audit.  | || [A.0] ITEM_2    ||
// || | - [A.3]     [TRIAD]    Section 3 Assertions  : OMNI_TRIPWIRE #10, triad_gate_core_, triad_gate & legacy gate.   | || [A.0] ITEM_3    ||
// || | - [A.4]     [EMERGE]   Section 4 Emergence   : 13-slot/scrub/0xFF/dup/valve sweep & DAR_MAP -> error_codes.toml.| || [A.0] ITEM_4    ||
// || | - [A.5]     [PROOF]    Proof Sheet & Clarity : Twin-Rail transducers, Macro CPI- clarity & 4-room audit_verdict.| || [A.0] ITEM_5    ||
// || | - [A.6]     [WHY]      Dual WHY & Contract   : Dual rationale & 22-key @audit_contract yielding to Block 5.     | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (9 Compile-Time Pins + O(1) Table Calibers) | Z=0 VERIFY ]------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 compile-time POD/cap/verify/baton pins and O(1) runtime table_sec1_always_pass().           | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any ABI revision drift, cap change, 62B/834B/8B/20B layout skew or baton mismatch halts compile.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 fires 9 OMNI_STATIC_ASSERT pins plus O(1) omni_table_sec1_always_pass(emit_ok).               | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (Rev 5, 24B/32B, 62B/834B/8B/20B & 0x03|0x04=0x07 clear) | 0=AWAIT (step-down def_cfg)  | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (emit_ok false or def_cfg skew) | NULL=HALT (compile pin fail or upstream unsealed)    | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time Table/POD/Baton Pins & O(1) Nominal Runtime Verifier ]--------------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PIN1_1  ||
    (OMNI_TABLE_INTERFACE_REV == OMNI_U_CONST(5))                                                                    // | || [A.1.1] PIN1_2A ||
        && (OMNI_TABLE_INTERFACE_REV == OMNI_DISPATCH_INTERFACE_REV)                                                 // | || [A.1.1] PIN1_2B ||
        && (OMNI_TABLE_INTERFACE_REV == OMNI_CODES_INTERFACE_REV),                                                   // | || [A.1.1] PIN1_2C ||
    omni_table_rev_pin, "Leaf 2 table.h Rev 5 must match Leaf 0 codes.h and Leaf 1 dispatch.h"                       // | || [A.1.1] PIN1_3  ||
);                                                                                                                 // ==| || [A.1.1] PIN1_4  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PIN2_1  ||
    (OMNI_SENTINEL_SYMBOL_CAP == OMNI_U_CONST(24)) && (OMNI_SENTINEL_MACRO_CAP == OMNI_U_CONST(32))                  // | || [A.1.1] PIN2_2A ||
        && (OMNI_SENTINEL_NULL_SLOT_IDX == OMNI_U_CONST(12)),                                                        // | || [A.1.1] PIN2_2B ||
    sentinels_table_caps_pin, "Fixed sentinel caps 24B/32B and 0xFF slot index 12 must hold"                         // | || [A.1.1] PIN2_3  ||
);                                                                                                                 // ==| || [A.1.1] PIN2_4  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PIN3_1  ||
    ((OMNI_TABLE_VERIFY_BIT_HEADER | OMNI_TABLE_VERIFY_BIT_BANDS                                                     // | || [A.1.1] PIN3_2A ||
      | OMNI_TABLE_VERIFY_BIT_UNIQUENESS | OMNI_TABLE_VERIFY_BIT_NULL_LOCK)                                          // | || [A.1.1] PIN3_2B ||
     == OMNI_TABLE_VERIFY_MASK_ALL)                                                                                  // | || [A.1.1] PIN3_2C ||
        && (OMNI_TABLE_VERIFY_BIT_NULL_LOCK == OMNI_U_CONST(0x08)),                                                  // | || [A.1.1] PIN3_2D ||
    omni_table_verify_mask_pin, "4-lane table verify mask must equal 0x0F with 0x08 NULL_LOCK"                       // | || [A.1.1] PIN3_3  ||
);                                                                                                                 // ==| || [A.1.1] PIN3_4  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PIN4_1  ||
    (((OMNI_TABLE_DEF_VERIFY_MASK) & OMNI_TABLE_VERIFY_BIT_NULL_LOCK) != OMNI_U_CONST(0))                            // | || [A.1.1] PIN4_2A ||
        && ((OMNI_TABLE_DEF_VERIFY_MASK) <= OMNI_TABLE_VERIFY_MASK_ALL)                                              // | || [A.1.1] PIN4_2B ||
        && ((OMNI_TABLE_STRICT_SEED_PARITY) <= OMNI_U_CONST(1))                                                      // | || [A.1.1] PIN4_2C ||
        && ((OMNI_TABLE_SCRUB_ON_ZERO) <= OMNI_U_CONST(1)),                                                          // | || [A.1.1] PIN4_2D ||
    omni_table_def_policy_pin, "Default table policy valves must obey 0x08..0x0F & [0,1] clamps"                     // | || [A.1.1] PIN4_3  ||
);                                                                                                                 // ==| || [A.1.1] PIN4_4  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PIN5_1  ||
    sizeof(omnicode_sentinel_table_t) >=                                                                             // | || [A.1.1] PIN5_2A ||
        (OMNI_TRYTE5_SENTINEL_COUNT * sizeof(omnicode_sentinel_spec_t)),                                             // | || [A.1.1] PIN5_2B ||
    sentinels_table_slots_fit_pin, "SentinelTable POD must hold all 13 SentinelSpec entries"                         // | || [A.1.1] PIN5_3  ||
);                                                                                                                 // ==| || [A.1.1] PIN5_4  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PIN6_1  ||
    (sizeof(bool) != 1U)                                                                                             // | || [A.1.1] PIN6_2A ||
        || ((sizeof(omnicode_sentinel_spec_t) == OMNI_SENTINEL_SPEC_BYTES)                                           // | || [A.1.1] PIN6_2B ||
            && (sizeof(omnicode_sentinel_table_t) == OMNI_SENTINEL_TABLE_BYTES)),                                    // | || [A.1.1] PIN6_2C ||
    omni_table_pod_exact_pin, "SentinelSpec must pack 62B and SentinelTable 834B when bool==1B"                      // | || [A.1.1] PIN6_3  ||
);                                                                                                                 // ==| || [A.1.1] PIN6_4  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PIN7_1  ||
    sizeof(omnicode_table_cfg_t) == OMNI_TABLE_CFG_BYTES,                                                            // | || [A.1.1] PIN7_2  ||
    omni_table_cfg_pod_pin, "omnicode_table_cfg_t must stay exact 8B stack-only POD (0 pad)"                         // | || [A.1.1] PIN7_3  ||
);                                                                                                                 // ==| || [A.1.1] PIN7_4  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PIN8_1  ||
    sizeof(omnicode_table_flight_card_t) == OMNI_TABLE_FLIGHT_CARD_BYTES,                                            // | || [A.1.1] PIN8_2  ||
    omni_table_flight_card_pod_pin, "omnicode_table_flight_card_t must stay exact 20B POD"                           // | || [A.1.1] PIN8_3  ||
);                                                                                                                 // ==| || [A.1.1] PIN8_4  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PIN9_1  ||
    (OMNI_TABLE_BATON_BIT == OMNI_U_CONST(4))                                                                        // | || [A.1.1] PIN9_2A ||
        && (OMNI_TABLE_UPSTREAM_LEAVES_MASK == OMNI_U_CONST(3))                                                      // | || [A.1.1] PIN9_2B ||
        && ((OMNI_TABLE_UPSTREAM_LEAVES_MASK | OMNI_TABLE_BATON_BIT) == OMNI_TABLE_CUMULATIVE_MASK)                  // | || [A.1.1] PIN9_2C ||
        && (OMNI_TABLE_CUMULATIVE_MASK == OMNI_U_CONST(7))                                                           // | || [A.1.1] PIN9_2D ||
        && (OMNI_TABLE_SRC_FALLBACK == 0) && (OMNI_TABLE_SRC_CONFIG == 1)                                            // | || [A.1.1] PIN9_S0 ||
        && (OMNI_TABLE_SRC_DATA == 2) && (OMNI_TABLE_SRC_CONFIG_DATA == 3),                                          // | || [A.1.1] PIN9_S1 ||
    omni_table_baton_pin,                                                                                            // | || [A.1.1] PIN9_ID ||
    "Leaf 2 baton 0x04 over 0x03 (0x07) & 2-bit provenance (0..3) must hold"                                         // | || [A.1.1] PIN9_3  ||
);                                                                                                                 // ==| || [A.1.1] PIN9_4  ||
/** @brief O(1) nominal verifier proving Rev 5, caps, default cfg & upstream Floor 0/2A seals. */                    // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_table_status                                                              // | || [A.1.1] RET_S1  ||
omni_table_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                             // | || [A.1.1] FN_S1   ||
  const omnicode_table_cfg_t def_cfg = OMNI_TABLE_DEFAULT_CFG;                                                       // | || [A.1.1] DEF_CF  ||
  const enum omnicode_table_status def_st = omni_table_validate_cfg(&def_cfg);                                       // | || [A.1.1] DEF_ST  ||
  const bool injected = (OMNI_TABLE_CFG_INJECTED > 0);                                                               // | || [A.1.1] S1_INJ  ||
  const bool seals_ok = ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                // | || [A.1.1] SL_1    ||
      && ((uint32_t)OMNI_SENTINELS_DISPATCH_SEALED != 0U)                                                            // | || [A.1.1] SL_2    ||
      && ((uint32_t)OMNI_PRELUDE_BYTES_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                        // | || [A.1.1] SL_3    ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_TABLE_UPSTREAM_PRELUDE_MASK)                          // | || [A.1.1] SL_4    ||
      && (OMNI_TABLE_INTERFACE_REV == OMNI_DISPATCH_INTERFACE_REV)                                                   // | || [A.1.1] SL_5    ||
      && (OMNI_TABLE_INTERFACE_REV == OMNI_CODES_INTERFACE_REV);                                                     // | || [A.1.1] SL_6    ||
  const bool caps_ok = (OMNI_SENTINEL_SYMBOL_CAP == (uint8_t)OMNI_TABLE_AXIOM_SYM_CAP)                               // | || [A.1.1] CP_1    ||
      && (OMNI_SENTINEL_MACRO_CAP == (uint8_t)OMNI_TABLE_AXIOM_MAC_CAP)                                              // | || [A.1.1] CP_2    ||
      && (OMNI_SENTINEL_NULL_SLOT_IDX == (uint8_t)OMNI_TABLE_AXIOM_NULL_IDX);                                        // | || [A.1.1] CP_3    ||
  OMNI_TRIPWIRE_GATE(seals_ok && caps_ok && (def_st != OMNI_TABLE_HALT), OMNI_TABLE_HALT);                           // | || [A.1.1] S1_HLT  ||
  OMNI_THROW_IF(def_st == OMNI_TABLE_ROLLBACK, OMNI_TABLE_ROLLBACK);                                                 // | || [A.1.1] S1_THW  ||
  OMNI_CLEAR_IF((def_st == OMNI_TABLE_PROCEED) && (!injected || allow_injected_proceed),                             // | || [A.1.1] S1_CL1  ||
      OMNI_TABLE_PROCEED);                                                                                           // | || [A.1.1] S1_CL2  ||
  return OMNI_TABLE_AWAIT;                                                                                         // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault-Inversion Canaries & Composite Self-Audit) | Z=0 VALIDATE ]---+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects every HALT/ROLLBACK/AWAIT cfg fault, checks canary sinks & runs preserved self_audit().     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves bad configs never mutate caller cfg/table sinks and all 3 Floor 2A leaves verify cleanly.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs sec2_never_fail(), quad-state table_self_audit() & preserved omni_sentinels_self_audit().| || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (all HALT/ROLLBACK/AWAIT traps & canaries hold) | 0=AWAIT (reserved)                    | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (corridor/step-down trap escaped) | NULL=HALT (poison/unlock/canary sink corrupted)    | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault-Inversion Canaries, Quad-State Self-Audit & Preserved Floor 2A Self-Audit ]------- | || [A.2.1] AUDIT   ||
/** @brief Negative fault-inversion bench proving HALT, ROLLBACK, AWAIT & zero sink mutation. */                     // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_table_status                                                              // | || [A.2.1] RET_S2  ||
omni_table_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2   ||
  const uint16_t rev5 = (uint16_t)OMNI_TABLE_AXIOM_REV;                                                              // | || [A.2.1] REV5    ||
  const uint8_t m_all = (uint8_t)OMNI_TABLE_VERIFY_MASK_ALL;                                                         // | || [A.2.1] M_ALL   ||
  const uint8_t cnt13 = (uint8_t)OMNI_TRYTE5_SENTINEL_COUNT;                                                         // | || [A.2.1] CNT13   ||
  const uint8_t sym24 = (uint8_t)OMNI_SENTINEL_SYMBOL_CAP;                                                           // | || [A.2.1] SYM24   ||
  const uint8_t mac32 = (uint8_t)OMNI_SENTINEL_MACRO_CAP;                                                            // | || [A.2.1] MAC32   ||
  const omnicode_table_cfg_t base_cfg = OMNI_TABLE_DEFAULT_CFG;                                                      // | || [A.2.1] BASE_CF ||
  omnicode_table_cfg_t seed;                                                                                         // | || [A.2.1] SEED_CF ||
  omnicode_table_cfg_t guard_cfg;                                                                                    // | || [A.2.1] GRD_CF  ||
  omnicode_table_cfg_t tmp_cfg;                                                                                      // | || [A.2.1] TMP_CF  ||
  omnicode_table_cfg_t disarm_m;                                                                                     // | || [A.2.1] DSR_CF  ||
  omnicode_table_cfg_t psn_rev;                                                                                      // | || [A.2.1] PRV_CF  ||
  omnicode_table_cfg_t psn_msk;                                                                                      // | || [A.2.1] PMK_CF  ||
  omnicode_table_cfg_t psn_par;                                                                                      // | || [A.2.1] PPR_CF  ||
  omnicode_table_cfg_t psn_scr;                                                                                      // | || [A.2.1] PSC_CF  ||
  omnicode_table_cfg_t psn_cnt;                                                                                      // | || [A.2.1] PCN_CF  ||
  omnicode_table_cfg_t psn_sym;                                                                                      // | || [A.2.1] PSY_CF  ||
  omnicode_table_cfg_t psn_mac;                                                                                      // | || [A.2.1] PMAC_CF ||
  omnicode_table_cfg_t stale_rev;                                                                                    // | || [A.2.1] STL_CF  ||
  omnicode_table_cfg_t over_msk;                                                                                     // | || [A.2.1] OVR_CF  ||
  omnicode_table_cfg_t bad_par;                                                                                      // | || [A.2.1] BPR_CF  ||
  omnicode_table_cfg_t bad_scr;                                                                                      // | || [A.2.1] BSC_CF  ||
  omnicode_table_cfg_t bad_cnt;                                                                                      // | || [A.2.1] BCN_CF  ||
  omnicode_table_cfg_t bad_sym;                                                                                      // | || [A.2.1] BSY_CF  ||
  omnicode_table_cfg_t bad_mac;                                                                                      // | || [A.2.1] BMA_CF  ||
  omnicode_table_cfg_t narrow_m;                                                                                     // | || [A.2.1] NRW_CF  ||
  omnicode_table_cfg_t par_off;                                                                                      // | || [A.2.1] POF_CF  ||
  omnicode_table_cfg_t scr_off;                                                                                      // | || [A.2.1] SOF_CF  ||
  const bool injected = (OMNI_TABLE_CFG_INJECTED > 0);                                                               // | || [A.2.1] INJ_FLG ||
  const omnicode_table_source_t exp_flb = OMNI_CATCH_OR(                                                             // | || [A.2.1] EXP_F1  ||
      injected, OMNI_TABLE_SRC_CONFIG, OMNI_TABLE_SRC_FALLBACK);                                                     // | || [A.2.1] EXP_F2  ||
  omnicode_sentinel_table_t guard_tbl;                                                                               // | || [A.2.1] GRD_TBL ||
  omnicode_table_source_t guard_src = OMNI_TABLE_SRC_DATA;                                                           // | || [A.2.1] GRD_SR  ||
  omnicode_table_source_t tmp_src = OMNI_TABLE_SRC_FALLBACK;                                                         // | || [A.2.1] TMP_SR  ||
  bool hlt_a;                                                                                                        // | || [A.2.1] HLT_A   ||
  bool hlt_b;                                                                                                        // | || [A.2.1] HLT_B   ||
  bool rbk_a;                                                                                                        // | || [A.2.1] RBK_A   ||
  bool rbk_b;                                                                                                        // | || [A.2.1] RBK_B   ||
  bool awt_ok;                                                                                                       // | || [A.2.1] AWT_OK  ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  seed.interface_rev = rev5; seed.verify_mask = m_all; seed.strict_seed_parity = 1U;                                 // | || [A.2.1] SD_1    ||
  seed.scrub_on_zero = 1U; seed.sentinel_count_pin = cnt13; seed.symbol_cap_pin = sym24;                             // | || [A.2.1] SD_2    ||
  seed.macro_cap_pin = mac32;                                                                                        // | || [A.2.1] SD_3    ||
  guard_cfg = seed;                                                                                                  // | || [A.2.1] GD_INIT ||
  omni_sentinel_table_canonical(&guard_tbl);                                                                         // | || [A.2.1] GT_INIT ||
  disarm_m = seed; disarm_m.verify_mask = OMNI_TABLE_DISARMED_MASK_07;                                               // | || [A.2.1] MK_DSR  ||
  psn_rev = seed; psn_rev.interface_rev = OMNI_TABLE_VOID_REV16;                                                     // | || [A.2.1] MK_PRV  ||
  psn_msk = seed; psn_msk.verify_mask = OMNI_TABLE_VOID_U8;                                                          // | || [A.2.1] MK_PMK  ||
  psn_par = seed; psn_par.strict_seed_parity = OMNI_TABLE_VOID_U8;                                                   // | || [A.2.1] MK_PPR  ||
  psn_scr = seed; psn_scr.scrub_on_zero = OMNI_TABLE_VOID_U8;                                                        // | || [A.2.1] MK_PSC  ||
  psn_cnt = seed; psn_cnt.sentinel_count_pin = OMNI_TABLE_VOID_U8;                                                   // | || [A.2.1] MK_PCN  ||
  psn_sym = seed; psn_sym.symbol_cap_pin = OMNI_TABLE_VOID_U8;                                                       // | || [A.2.1] MK_PSY  ||
  psn_mac = seed; psn_mac.macro_cap_pin = OMNI_TABLE_VOID_U8;                                                        // | || [A.2.1] MK_PMAC ||
  stale_rev = seed; stale_rev.interface_rev = OMNI_TABLE_STALE_REV4;                                                 // | || [A.2.1] MK_STL  ||
  over_msk = seed; over_msk.verify_mask = OMNI_TABLE_OVER_MASK_1F;                                                   // | || [A.2.1] MK_OVR  ||
  bad_par = seed; bad_par.strict_seed_parity = OMNI_TABLE_BAD_BOOL2;                                                 // | || [A.2.1] MK_BPR  ||
  bad_scr = seed; bad_scr.scrub_on_zero = OMNI_TABLE_BAD_BOOL2;                                                      // | || [A.2.1] MK_BSC  ||
  bad_cnt = seed; bad_cnt.sentinel_count_pin = OMNI_TABLE_BAD_SLOT_CNT12;                                            // | || [A.2.1] MK_BCN  ||
  bad_sym = seed; bad_sym.symbol_cap_pin = OMNI_TABLE_BAD_SYM_CAP25;                                                 // | || [A.2.1] MK_BSY  ||
  bad_mac = seed; bad_mac.macro_cap_pin = OMNI_TABLE_BAD_MAC_CAP33;                                                  // | || [A.2.1] MK_BMAC ||
  narrow_m = seed; narrow_m.verify_mask = OMNI_TABLE_NARROW_MASK_0B;                                                 // | || [A.2.1] MK_NRW  ||
  par_off = seed; par_off.strict_seed_parity = 0U;                                                                   // | || [A.2.1] MK_POF  ||
  scr_off = seed; scr_off.scrub_on_zero = 0U;                                                                        // | || [A.2.1] MK_SOF  ||
  hlt_a = (omni_table_validate_cfg(&disarm_m) == OMNI_TABLE_HALT)                                                    // | || [A.2.1] HL_0    ||
      && (omni_table_validate_cfg(&psn_rev) == OMNI_TABLE_HALT)                                                      // | || [A.2.1] HL_1    ||
      && (omni_table_validate_cfg(&psn_msk) == OMNI_TABLE_HALT)                                                      // | || [A.2.1] HL_2    ||
      && (omni_table_validate_cfg(&psn_par) == OMNI_TABLE_HALT)                                                      // | || [A.2.1] HL_3    ||
      && (omni_table_validate_cfg(&psn_scr) == OMNI_TABLE_HALT)                                                      // | || [A.2.1] HL_4    ||
      && (omni_table_validate_cfg(&psn_cnt) == OMNI_TABLE_HALT)                                                      // | || [A.2.1] HL_5    ||
      && (omni_table_validate_cfg(&psn_sym) == OMNI_TABLE_HALT)                                                      // | || [A.2.1] HL_6    ||
      && (omni_table_validate_cfg(&psn_mac) == OMNI_TABLE_HALT);                                                     // | || [A.2.1] HL_7    ||
  hlt_b = (omni_table_resolve_cfg(&disarm_m, (omnicode_table_cfg_t *)OMNI_NULL, &tmp_src)                            // | || [A.2.1] HL_8A   ||
           == OMNI_TABLE_HALT)                                                                                       // | || [A.2.1] HL_8B   ||
      && (omni_table_resolve_cfg(&disarm_m, &guard_cfg, &guard_src) == OMNI_TABLE_HALT)                              // | || [A.2.1] HL_10   ||
      && (omni_sentinel_table_zero_with_cfg((omnicode_sentinel_table_t *)OMNI_NULL, &disarm_m)                       // | || [A.2.1] HL_11A  ||
          == OMNI_TABLE_HALT)                                                                                        // | || [A.2.1] HL_11B  ||
      && (omni_sentinel_table_zero_with_cfg(&guard_tbl, &disarm_m) == OMNI_TABLE_HALT);                              // | || [A.2.1] HL_12   ||
  OMNI_TRIPWIRE_GATE(hlt_a && hlt_b, OMNI_TABLE_HALT);                                                               // | || [A.2.1] HL_GT   ||
  rbk_a = (omni_table_validate_cfg((const omnicode_table_cfg_t *)OMNI_NULL) == OMNI_TABLE_ROLLBACK)                  // | || [A.2.1] RB_0    ||
      && (omni_table_validate_cfg(&stale_rev) == OMNI_TABLE_ROLLBACK)                                                // | || [A.2.1] RB_1    ||
      && (omni_table_validate_cfg(&over_msk) == OMNI_TABLE_ROLLBACK)                                                 // | || [A.2.1] RB_2    ||
      && (omni_table_validate_cfg(&bad_par) == OMNI_TABLE_ROLLBACK)                                                  // | || [A.2.1] RB_3    ||
      && (omni_table_validate_cfg(&bad_scr) == OMNI_TABLE_ROLLBACK)                                                  // | || [A.2.1] RB_4    ||
      && (omni_table_validate_cfg(&bad_cnt) == OMNI_TABLE_ROLLBACK)                                                  // | || [A.2.1] RB_5    ||
      && (omni_table_validate_cfg(&bad_sym) == OMNI_TABLE_ROLLBACK)                                                  // | || [A.2.1] RB_6    ||
      && (omni_table_validate_cfg(&bad_mac) == OMNI_TABLE_ROLLBACK);                                                 // | || [A.2.1] RB_7    ||
  rbk_b = (omni_table_resolve_cfg(&base_cfg, (omnicode_table_cfg_t *)OMNI_NULL, &tmp_src)                            // | || [A.2.1] RB_8A   ||
           == OMNI_TABLE_ROLLBACK)                                                                                   // | || [A.2.1] RB_8B   ||
      && (omni_table_resolve_cfg(&stale_rev, &guard_cfg, &guard_src) == OMNI_TABLE_ROLLBACK)                         // | || [A.2.1] RB_8C   ||
      && (omni_sentinel_table_zero_with_cfg((omnicode_sentinel_table_t *)OMNI_NULL, &seed)                           // | || [A.2.1] RB_9A   ||
          == OMNI_TABLE_ROLLBACK)                                                                                    // | || [A.2.1] RB_9B   ||
      && (omni_sentinel_table_zero_with_cfg(&guard_tbl, &stale_rev) == OMNI_TABLE_ROLLBACK);                         // | || [A.2.1] RB_9    ||
  awt_ok = (omni_table_resolve_cfg(&seed, &tmp_cfg, (omnicode_table_source_t *)OMNI_NULL)                            // | || [A.2.1] AW_0A   ||
            == OMNI_TABLE_PROCEED)                                                                                   // | || [A.2.1] AW_0B   ||
      && (omni_table_resolve_cfg((const omnicode_table_cfg_t *)OMNI_NULL, &tmp_cfg, &tmp_src)                        // | || [A.2.1] AW_F1   ||
          == OMNI_TABLE_AWAIT)                                                                                       // | || [A.2.1] AW_F2   ||
      && (tmp_src == exp_flb)                                                                                        // | || [A.2.1] AW_F3   ||
      && (omni_table_resolve_cfg(&narrow_m, &tmp_cfg, &tmp_src) == OMNI_TABLE_AWAIT)                                 // | || [A.2.1] AW_1    ||
      && (tmp_src == OMNI_TABLE_SRC_DATA)                                                                            // | || [A.2.1] AW_2    ||
      && (omni_table_resolve_cfg(&par_off, &tmp_cfg, &tmp_src) == OMNI_TABLE_AWAIT)                                  // | || [A.2.1] AW_3    ||
      && (tmp_src == OMNI_TABLE_SRC_DATA)                                                                            // | || [A.2.1] AW_4    ||
      && (omni_table_resolve_cfg(&scr_off, &tmp_cfg, &tmp_src) == OMNI_TABLE_AWAIT)                                  // | || [A.2.1] AW_5    ||
      && (tmp_src == OMNI_TABLE_SRC_DATA);                                                                           // | || [A.2.1] AW_6    ||
  sink_ok = (guard_cfg.interface_rev == seed.interface_rev)                                                          // | || [A.2.1] CN_1    ||
      && (guard_cfg.verify_mask == seed.verify_mask)                                                                 // | || [A.2.1] CN_2    ||
      && (guard_cfg.sentinel_count_pin == seed.sentinel_count_pin)                                                   // | || [A.2.1] CN_3A   ||
      && (guard_src == OMNI_TABLE_SRC_DATA)                                                                          // | || [A.2.1] CN_3B   ||
      && (guard_tbl.trits_per_tryte == (uint8_t)OMNI_TRYTE5_TRITS)                                                   // | || [A.2.1] CN_4    ||
      && (guard_tbl.entries[OMNI_SENTINEL_NULL_SLOT_IDX].byte_dec == (uint8_t)OMNI_SENTINEL_NULL);                   // | || [A.2.1] CN_5    ||
  OMNI_TRIPWIRE_GATE(sink_ok, OMNI_TABLE_HALT);                                                                      // | || [A.2.1] CN_GT   ||
  OMNI_THROW_IF(!rbk_a || !rbk_b || !awt_ok, OMNI_TABLE_ROLLBACK);                                                   // | || [A.2.1] S2_THW  ||
  return OMNI_TABLE_PROCEED;                                                                                       // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Quad-state Leaf 2 self-audit combining Section 1 and Section 2 via T4 meet. */                            // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_table_status                                                              // | || [A.2.1] RET_SA  ||
omni_table_self_audit(void) OMNI_NOEXCEPT {                                                                          // | || [A.2.1] FN_SA   ||
  return omni_table_t4_meet(omni_table_sec1_always_pass(true), omni_table_sec2_never_fail());                      // ==| || [A.2.1] SA_MT   ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/** @brief Preserved composite Floor 2A self-audit proving Leaves 0..2, table invariants & traps. */                 // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool omni_sentinels_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2.1] FN_LEG  ||
  omnicode_sentinel_table_t tbl;                                                                                     // | || [A.2.1] LG_TBL  ||
  omnicode_sentinel_table_t bad;                                                                                     // | || [A.2.1] LG_BAD  ||
  size_t i = 0U;                                                                                                     // | || [A.2.1] LG_I    ||
  if (((unsigned int)OMNI_SENTINELS_CODES_SEALED == 0U)                                                              // | || [A.2.1] LG_LV1  ||
      || ((unsigned int)OMNI_SENTINELS_DISPATCH_SEALED == 0U)                                                        // | || [A.2.1] LG_LV2  ||
      || (omni_table_self_audit() < OMNI_TABLE_AWAIT)) {                                                             // | || [A.2.1] LG_LVS2 ||
    return false;                                                                                                    // | || [A.2.1] LG_RF1  ||
  }                                                                                                                  // | || [A.2.1] LG_ELV  ||
  if (omni_copy_cstr_fixed((char *)OMNI_NULL, 8U, "x") != 0U) {                                                      // | || [A.2.1] LG_CPY  ||
    return false;                                                                                                    // | || [A.2.1] LG_RF2  ||
  }                                                                                                                  // | || [A.2.1] LG_ECP  ||
  omni_sentinel_table_zero((omnicode_sentinel_table_t *)OMNI_NULL);                                                  // | || [A.2.1] LG_ZNL  ||
  omni_sentinel_table_canonical((omnicode_sentinel_table_t *)OMNI_NULL);                                             // | || [A.2.1] LG_CNL  ||
  if (omni_sentinel_table_is_valid((const omnicode_sentinel_table_t *)OMNI_NULL)) {                                  // | || [A.2.1] LG_VNL  ||
    return false;                                                                                                    // | || [A.2.1] LG_RF3  ||
  }                                                                                                                  // | || [A.2.1] LG_EVN  ||
  omni_sentinel_table_canonical(&tbl);                                                                               // | || [A.2.1] LG_CAN  ||
  if (!omni_sentinel_table_is_valid(&tbl)) {                                                                         // | || [A.2.1] LG_VAL  ||
    return false;                                                                                                    // | || [A.2.1] LG_RF4  ||
  }                                                                                                                  // | || [A.2.1] LG_EVL  ||
  for (i = 0U; i < (size_t)OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                        // | || [A.2.1] LG_LP   ||
    const uint8_t code = tbl.entries[i].byte_dec;                                                                    // | || [A.2.1] LG_CD   ||
    const omnicode_sentinel_spec_t *found = omni_sentinel_table_entry_for_byte(&tbl, code);                          // | || [A.2.1] LG_EFB  ||
    if ((found != &tbl.entries[i])                                                                                   // | || [A.2.1] LG_P0   ||
        || (omni_sentinel_is_recoverable(code) != tbl.entries[i].recoverable)                                        // | || [A.2.1] LG_P1   ||
        || (omni_sentinel_t4_state(code) != tbl.entries[i].t4_state)                                                 // | || [A.2.1] LG_P2   ||
        || (omni_sentinel_band_for_byte(code) != tbl.entries[i].band)) {                                             // | || [A.2.1] LG_P3   ||
      return false;                                                                                                  // | || [A.2.1] LG_RF5  ||
    }                                                                                                                // | || [A.2.1] LG_EP   ||
  }                                                                                                                  // | || [A.2.1] LG_ELP  ||
  bad = tbl;                                                                                                         // | || [A.2.1] LG_M1C  ||
  bad.entries[OMNI_SENTINEL_NULL_SLOT_IDX].recoverable = true;                                                       // | || [A.2.1] LG_M1S  ||
  if (omni_sentinel_table_is_valid(&bad)                                                                             // | || [A.2.1] LG_M1K  ||
      || (omni_table_eval_table(&bad, (const omnicode_table_cfg_t *)OMNI_NULL)                                       // | || [A.2.1] LG_M1H1 ||
          != OMNI_TABLE_HALT)) {                                                                                     // | || [A.2.1] LG_M1H2 ||
    return false;                                                                                                    // | || [A.2.1] LG_RF6  ||
  }                                                                                                                  // | || [A.2.1] LG_EM1  ||
  bad = tbl;                                                                                                         // | || [A.2.1] LG_M2C  ||
  bad.entries[1].c_macro_len = omni_copy_cstr_fixed(                                                                 // | || [A.2.1] LG_M2S1 ||
      bad.entries[1].c_macro, OMNI_SENTINEL_MACRO_CAP, "OMNI_SENTINEL_HALT");                                        // | || [A.2.1] LG_M2S2 ||
  if (omni_sentinel_table_is_valid(&bad)) {                                                                          // | || [A.2.1] LG_M2K  ||
    return false;                                                                                                    // | || [A.2.1] LG_RF7  ||
  }                                                                                                                  // | || [A.2.1] LG_EM2  ||
  if (!omni_sentinel_tables_equal(&tbl, &tbl) || omni_sentinel_tables_equal(&tbl, &bad)                              // | || [A.2.1] LG_EQ1  ||
      || omni_sentinel_tables_equal(&tbl, (const omnicode_sentinel_table_t *)OMNI_NULL)) {                           // | || [A.2.1] LG_EQ2  ||
    return false;                                                                                                    // | || [A.2.1] LG_RF8  ||
  }                                                                                                                  // | || [A.2.1] LG_EEQ  ||
  return true;                                                                                                     // ==| || [A.2.1] LG_OK   ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Quad Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE #10 and runs live provenance + preserved table triad gating via 4-Signal Quad.  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating catches disarmed 0x08 locks, poison & stale configs live.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE + triad_gate_core_ (1x sec2) -> triad_gate & legacy table triad gate.      | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0x0F strict + seed parity + scrub + SRC_DATA) | 0=AWAIT (OMNI_NULL/step-down policy)   | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, stale rev, corridor skew) | NULL=HALT (audit fault or void/unlock)  | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire #10, Fast Provenance Core Gate & Preserved Table Triad Gate ]---------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_SENTINEL_NULL == OMNI_BAND_NULL_BYTE) && (OMNI_TABLE_INTERFACE_REV == OMNI_U_CONST(5))                     // | || [A.3.1] WIRE_2A ||
        && (OMNI_TABLE_BATON_BIT == OMNI_U_CONST(4))                                                                 // | || [A.3.1] WIRE_2B ||
        && (OMNI_TABLE_CUMULATIVE_MASK == OMNI_U_CONST(7)),                                                          // | || [A.3.1] WIRE_2C ||
    sentinels_table_null_anchor_wire,                                                                                // | || [A.3.1] WIRE_3  ||
    "Tripwire: FaithNet 0xFF anchor, Rev 5, baton 0x04 & cumulative mask 0x07 must hold"                             // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Core triad gate taking precomputed sec2_ok & explicit 2-bit caller provenance. */                         // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_triad_gate_core_(                                 // | || [A.3.1] FN_TGC  ||
    const omnicode_table_cfg_t *probe_cfg,                                                                           // | || [A.3.1] TGC_AG0 ||
    omnicode_table_source_t caller_src, bool sec2_ok,                                                                // | || [A.3.1] TGC_AG1 ||
    omnicode_table_cfg_t *OMNI_RESTRICT out_res, omnicode_table_source_t *OMNI_RESTRICT out_src                      // | || [A.3.1] TGC_AG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] TGC_OPN ||
  const omnicode_table_cfg_t def_cfg = OMNI_TABLE_DEFAULT_CFG;                                                       // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_TABLE_CFG_INJECTED > 0);                                                               // | || [A.3.1] INJ_FLG ||
  const omnicode_table_source_t exp_flb = OMNI_CATCH_OR(                                                             // | || [A.3.1] EXP_F1  ||
      injected, OMNI_TABLE_SRC_CONFIG, OMNI_TABLE_SRC_FALLBACK);                                                     // | || [A.3.1] EXP_F2  ||
  const bool seals_ok = ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                // | || [A.3.1] SL_OK1  ||
      && ((uint32_t)OMNI_SENTINELS_DISPATCH_SEALED != 0U)                                                            // | || [A.3.1] SL_OK2  ||
      && ((uint32_t)OMNI_PRELUDE_BYTES_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                        // | || [A.3.1] SL_OK3  ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_TABLE_UPSTREAM_PRELUDE_MASK);                         // | || [A.3.1] SL_OK4  ||
  omnicode_table_cfg_t resolved;                                                                                     // | || [A.3.1] RES_CF  ||
  omnicode_table_source_t src = OMNI_TABLE_SRC_FALLBACK;                                                             // | || [A.3.1] RES_SR  ||
  enum omnicode_table_status st;                                                                                     // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(seals_ok && sec2_ok, OMNI_TABLE_HALT);                                                          // | || [A.3.1] S3_HLT  ||
  st = omni_table_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                          // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_TABLE_HALT, OMNI_TABLE_HALT);                                                        // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_TABLE_ROLLBACK, OMNI_TABLE_ROLLBACK);                                                     // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    const omnicode_table_source_t exp_src = OMNI_CATCH_OR(                                                           // | || [A.3.1] EXP_S1  ||
        caller_src == OMNI_TABLE_SRC_FALLBACK, OMNI_TABLE_SRC_DATA, caller_src);                                     // | || [A.3.1] EXP_S2  ||
    prov_ok = (src == exp_src) && (resolved.interface_rev == probe_cfg->interface_rev)                               // | || [A.3.1] PRV_D1  ||
        && (resolved.verify_mask == probe_cfg->verify_mask)                                                          // | || [A.3.1] PRV_D2  ||
        && (resolved.strict_seed_parity == probe_cfg->strict_seed_parity)                                            // | || [A.3.1] PRV_D3  ||
        && (resolved.scrub_on_zero == probe_cfg->scrub_on_zero)                                                      // | || [A.3.1] PRV_D4  ||
        && (resolved.sentinel_count_pin == probe_cfg->sentinel_count_pin)                                            // | || [A.3.1] PRV_D5  ||
        && (resolved.symbol_cap_pin == probe_cfg->symbol_cap_pin)                                                    // | || [A.3.1] PRV_D6  ||
        && (resolved.macro_cap_pin == probe_cfg->macro_cap_pin);                                                     // | || [A.3.1] PRV_D7  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.interface_rev == def_cfg.interface_rev)                                  // | || [A.3.1] PRV_F1  ||
        && (resolved.verify_mask == def_cfg.verify_mask)                                                             // | || [A.3.1] PRV_F2  ||
        && (resolved.strict_seed_parity == def_cfg.strict_seed_parity)                                               // | || [A.3.1] PRV_F3  ||
        && (resolved.scrub_on_zero == def_cfg.scrub_on_zero)                                                         // | || [A.3.1] PRV_F4  ||
        && (resolved.sentinel_count_pin == def_cfg.sentinel_count_pin)                                               // | || [A.3.1] PRV_F5  ||
        && (resolved.symbol_cap_pin == def_cfg.symbol_cap_pin)                                                       // | || [A.3.1] PRV_F6  ||
        && (resolved.macro_cap_pin == def_cfg.macro_cap_pin);                                                        // | || [A.3.1] PRV_F7  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_TABLE_ROLLBACK);                                                                      // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_TABLE_PROCEED, OMNI_TABLE_PROCEED);                                                       // | || [A.3.1] CLR_RET ||
  return OMNI_TABLE_AWAIT;                                                                                         // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Run live relational provenance assertions through Leaf 2's 4-Signal Quad interlock. */                    // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_table_status                                                              // | || [A.3.1] RET_TG  ||
omni_table_triad_gate(const omnicode_table_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                         // | || [A.3.1] FN_TG   ||
  const bool sec2_ok = (omni_table_sec2_never_fail() == OMNI_TABLE_PROCEED);                                         // | || [A.3.1] TG_S2   ||
  return omni_table_triad_gate_core_(probe_cfg, OMNI_TABLE_SRC_DATA, sec2_ok,                                        // | || [A.3.1] TG_CA1  ||
      (omnicode_table_cfg_t *)OMNI_NULL, (omnicode_table_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] TG_CA2  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Section 3 alias delegating live table assertions to omni_table_triad_gate(). */                           // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_table_status                                                              // | || [A.3.1] RET_S3  ||
omni_table_sec3_assertions(const omnicode_table_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                    // | || [A.3.1] FN_S3   ||
  return omni_table_triad_gate(probe_cfg);                                                                         // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/**
 * @brief Validate caller SentinelTable via preserved Catch / Throw / Tripwire triad (+1/0/-1/-2).
 * @param[in] tbl Candidate table pointer (OMNI_NULL catches to 0:AWAIT).
 * @return +1 (valid), 0 (OMNI_NULL await), -1 (corrupt rollback), or -2 (halt on audit failure).
 */                                                                                                                  // | || [A.3.1] DOC_LTG ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3.1] RET_LTG ||
omni_sentinels_table_triad_gate(const omnicode_sentinel_table_t *tbl) OMNI_NOEXCEPT {                                // | || [A.3.1] FN_LTG  ||
  OMNI_TRIPWIRE_GATE(omni_sentinels_self_audit(), (int)OMNI_TABLE_HALT);                                             // | || [A.3.1] LTG_HLT ||
  if (tbl == OMNI_NULL) {                                                                                            // | || [A.3.1] LTG_NUL ||
    return (int)OMNI_TABLE_AWAIT;                                                                                    // | || [A.3.1] LTG_AWT ||
  }                                                                                                                  // | || [A.3.1] LTG_ENL ||
  OMNI_THROW_IF(!omni_sentinel_table_is_valid(tbl), (int)OMNI_TABLE_ROLLBACK);                                       // | || [A.3.1] LTG_THW ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.3.1] LTG_CA1 ||
      tbl->entries[OMNI_SENTINEL_NULL_SLOT_IDX].byte_dec == (uint8_t)OMNI_SENTINEL_NULL,                             // | || [A.3.1] LTG_CA2 ||
      (int)OMNI_TABLE_PROCEED, (int)OMNI_TABLE_ROLLBACK);                                                          // ==| || [A.3.1] LTG_CA3 ||
}                                                                                                                    // | || [A.3.1] END_LTG ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3.1] SIG_SUM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, 13-Slot/Tamper/Valve Sweep & DAR_MAP | Z=0 EMERGENCE ]------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Sweeps canonical/zeroed tables, entry_for_byte, 0xFF HALT, dup/gap/seed traps, valves & DAR_MAP.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Uncaught 13-slot, scrub, uniqueness or 0xFF drift breaks sentinels.h, readers/sentinels & bedrock.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs stack-only omni_table_edge_probe(); A.4.2 binds DAR_MAP to error_codes/sentinels.toml.   | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (canonical, scrub, 13 lookups, 0xFF HALT & valves clear) | 0=AWAIT (step-down)          | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (table/scrub/uniqueness/valve skew) | NULL=HALT (0xFF tamper or poison bypassed gate)  | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Full 13-Slot, Scrub-Zero, 0xFF HALT, Structural/Seed Drift, Valve & 1-Layer-Up Convergence Probe ]- | || [A.4.1] EDGE    ||
/** @brief Sweep canonical/zeroed tables, 13 lookups, 0xFF HALT, structural/seed drift & valves. */                  // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_table_status                                                              // | || [A.4.1] RET_EDG ||
omni_table_edge_probe(void) OMNI_NOEXCEPT {                                                                          // | || [A.4.1] FN_EDG  ||
  const uint16_t rev5 = (uint16_t)OMNI_TABLE_AXIOM_REV;                                                              // | || [A.4.1] REV5    ||
  const uint8_t m_all = (uint8_t)OMNI_TABLE_VERIFY_MASK_ALL;                                                         // | || [A.4.1] M_ALL   ||
  const uint8_t cnt13 = (uint8_t)OMNI_TRYTE5_SENTINEL_COUNT;                                                         // | || [A.4.1] CNT13   ||
  const uint8_t sym24 = (uint8_t)OMNI_SENTINEL_SYMBOL_CAP;                                                           // | || [A.4.1] SYM24   ||
  const uint8_t mac32 = (uint8_t)OMNI_SENTINEL_MACRO_CAP;                                                            // | || [A.4.1] MAC32   ||
  const size_t n_idx = (size_t)OMNI_SENTINEL_NULL_SLOT_IDX;                                                          // | || [A.4.1] N_IDX   ||
  const omnicode_table_cfg_t act_cfg = OMNI_TABLE_DEFAULT_CFG;                                                       // | || [A.4.1] ACT_CF  ||
  const enum omnicode_table_status exp_act = omni_table_validate_cfg(&act_cfg);                                      // | || [A.4.1] EXP_AC  ||
  omnicode_table_cfg_t strict_cfg;                                                                                   // | || [A.4.1] STR_CF  ||
  omnicode_table_cfg_t par_off;                                                                                      // | || [A.4.1] POF_CF  ||
  omnicode_table_cfg_t scr_off;                                                                                      // | || [A.4.1] SOF_CF  ||
  omnicode_table_cfg_t narrow_cfg;                                                                                   // | || [A.4.1] NRW_CF  ||
  omnicode_table_cfg_t bad_cfg;                                                                                      // | || [A.4.1] BAD_CF  ||
  omnicode_table_cfg_t psn_cfg;                                                                                      // | || [A.4.1] PSN_CF  ||
  omnicode_sentinel_table_t tbl;                                                                                     // | || [A.4.1] TBL_OK  ||
  omnicode_sentinel_table_t z_tbl;                                                                                   // | || [A.4.1] TBL_ZR  ||
  omnicode_sentinel_table_t mut;                                                                                     // | || [A.4.1] TBL_MT  ||
  enum omnicode_table_status psn_st;                                                                                 // | || [A.4.1] PSN_ST  ||
  size_t i = 0U;                                                                                                     // | || [A.4.1] IDX_I   ||
  bool can_ok;                                                                                                       // | || [A.4.1] CAN_OK  ||
  bool zero_ok;                                                                                                      // | || [A.4.1] ZRO_OK  ||
  bool ff_ok;                                                                                                        // | || [A.4.1] FF_OK   ||
  bool drift_ok;                                                                                                     // | || [A.4.1] DRF_OK  ||
  bool valve_ok;                                                                                                     // | || [A.4.1] VLV_OK  ||
  bool eq_ok;                                                                                                        // | || [A.4.1] EQ_OK   ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MET_OK  ||
  bool gate_ok;                                                                                                      // | || [A.4.1] GAT_OK  ||
  bool all_ok;                                                                                                       // | || [A.4.1] ALL_OK  ||
  strict_cfg.interface_rev = rev5; strict_cfg.verify_mask = m_all;                                                   // | || [A.4.1] ST_1    ||
  strict_cfg.strict_seed_parity = 1U; strict_cfg.scrub_on_zero = 1U;                                                 // | || [A.4.1] ST_2    ||
  strict_cfg.sentinel_count_pin = cnt13; strict_cfg.symbol_cap_pin = sym24;                                          // | || [A.4.1] ST_3    ||
  strict_cfg.macro_cap_pin = mac32;                                                                                  // | || [A.4.1] ST_4    ||
  par_off = strict_cfg; par_off.strict_seed_parity = 0U;                                                             // | || [A.4.1] PO_1    ||
  scr_off = strict_cfg; scr_off.scrub_on_zero = 0U;                                                                  // | || [A.4.1] SO_1    ||
  narrow_cfg = strict_cfg; narrow_cfg.verify_mask = OMNI_TABLE_NARROW_MASK_0B;                                       // | || [A.4.1] NR_1    ||
  bad_cfg = strict_cfg; bad_cfg.verify_mask = OMNI_TABLE_OVER_MASK_1F;                                               // | || [A.4.1] BD_1    ||
  psn_cfg = strict_cfg; psn_cfg.verify_mask = OMNI_TABLE_DISARMED_MASK_07;                                           // | || [A.4.1] PN_1    ||
  omni_sentinel_table_canonical(&tbl);                                                                               // | || [A.4.1] BLD_CN  ||
  can_ok = (omni_table_eval_table(&tbl, &strict_cfg) == OMNI_TABLE_PROCEED)                                          // | || [A.4.1] CN_CK1  ||
      && omni_sentinel_table_is_valid(&tbl)                                                                          // | || [A.4.1] CN_CK2  ||
      && (omni_sentinel_table_entry_for_byte(&tbl, 0U) == OMNI_NULL)                                                 // | || [A.4.1] CN_CK3  ||
      && (omni_sentinel_table_entry_for_byte(&tbl, (uint8_t)OMNI_TRYTE5_DATA_MAX) == OMNI_NULL)                      // | || [A.4.1] CN_CK4  ||
      && (omni_sentinel_table_entry_for_byte((const omnicode_sentinel_table_t *)OMNI_NULL,                           // | || [A.4.1] CN_CK5  ||
                                             (uint8_t)OMNI_SENTINEL_NULL) == OMNI_NULL);                             // | || [A.4.1] CN_CK6  ||
  for (i = 0U; i < (size_t)OMNI_TRYTE5_SENTINEL_COUNT; ++i) {                                                        // | || [A.4.1] LP_13   ||
    const uint8_t code = (uint8_t)((unsigned int)OMNI_TRYTE5_SENTINEL_MIN + (unsigned int)i);                        // | || [A.4.1] U8_CD   ||
    const omnicode_sentinel_spec_t *sp = omni_sentinel_table_entry_for_byte(&tbl, code);                             // | || [A.4.1] SP_GET  ||
    const omnicode_sentinel_seed_t *sd = omni_sentinel_seed_at(code);                                                // | || [A.4.1] SD_GET  ||
    if ((sp != &tbl.entries[i]) || (sd == OMNI_NULL) || (sp->byte_dec != sd->byte_dec)                               // | || [A.4.1] CK_S1   ||
        || (sp->band != sd->band) || (sp->t4_state != sd->t4_state)                                                  // | || [A.4.1] CK_S2A  ||
        || (sp->recoverable != sd->recoverable)                                                                      // | || [A.4.1] CK_S2B  ||
        || !omni_fixed_matches_lit(sp->symbol, sp->symbol_len, sd->symbol)                                           // | || [A.4.1] CK_S3   ||
        || !omni_fixed_matches_lit(sp->c_macro, sp->c_macro_len, sd->c_macro)) {                                     // | || [A.4.1] CK_S4   ||
      can_ok = false;                                                                                                // | || [A.4.1] BAD_CN  ||
    }                                                                                                                // | || [A.4.1] ECK_S   ||
  }                                                                                                                  // | || [A.4.1] END_13  ||
  z_tbl = tbl;                                                                                                       // | || [A.4.1] ZR_CP1  ||
  zero_ok = (omni_sentinel_table_zero_with_cfg(&z_tbl, &strict_cfg) == OMNI_TABLE_PROCEED)                           // | || [A.4.1] ZR_SC1  ||
      && (z_tbl.trits_per_tryte == 0U) && (z_tbl.entries[n_idx].byte_dec == 0U)                                      // | || [A.4.1] ZR_SC2  ||
      && (omni_table_eval_table(&z_tbl, &strict_cfg) == OMNI_TABLE_ROLLBACK)                                         // | || [A.4.1] ZR_SC3  ||
      && !omni_sentinel_table_is_valid(&z_tbl);                                                                      // | || [A.4.1] ZR_SC4  ||
  z_tbl = tbl;                                                                                                       // | || [A.4.1] ZR_CP2  ||
  zero_ok = zero_ok && (omni_sentinel_table_zero_with_cfg(&z_tbl, &scr_off) == OMNI_TABLE_AWAIT)                     // | || [A.4.1] ZR_SF1  ||
      && (z_tbl.radix_states == 0U)                                                                                  // | || [A.4.1] ZR_SF2A ||
      && (omni_table_eval_table(&z_tbl, &strict_cfg) == OMNI_TABLE_ROLLBACK);                                        // | || [A.4.1] ZR_SF2B ||
  mut = tbl; mut.entries[n_idx].recoverable = true;                                                                  // | || [A.4.1] FF_M1   ||
  ff_ok = (omni_table_eval_table(&mut, &strict_cfg) == OMNI_TABLE_HALT)                                              // | || [A.4.1] FF_C1A  ||
      && !omni_sentinel_table_is_valid(&mut);                                                                        // | || [A.4.1] FF_C1B  ||
  mut = tbl; mut.entries[n_idx].t4_state = (uint8_t)OMNI_T4_AWAIT;                                                   // | || [A.4.1] FF_M2   ||
  ff_ok = ff_ok && (omni_table_eval_table(&mut, &strict_cfg) == OMNI_TABLE_HALT);                                    // | || [A.4.1] FF_C2   ||
  mut = tbl;                                                                                                         // | || [A.4.1] FF_M3A  ||
  mut.entries[n_idx].c_macro_len = omni_copy_cstr_fixed(                                                             // | || [A.4.1] FF_M3B  ||
      mut.entries[n_idx].c_macro, OMNI_SENTINEL_MACRO_CAP, "BAD_NULL_MACRO");                                        // | || [A.4.1] FF_M3C  ||
  ff_ok = ff_ok && (omni_table_eval_table(&mut, &strict_cfg) == OMNI_TABLE_HALT);                                    // | || [A.4.1] FF_C3   ||
  OMNI_TRIPWIRE_GATE(ff_ok, OMNI_TABLE_HALT);                                                                        // | || [A.4.1] FF_GT   ||
  mut = tbl; mut.radix_states = 0U;                                                                                  // | || [A.4.1] DR_H1   ||
  drift_ok = (omni_table_eval_table(&mut, &strict_cfg) == OMNI_TABLE_ROLLBACK);                                      // | || [A.4.1] DR_H2   ||
  mut = tbl; mut.bands[0].slot_count = 3U;                                                                           // | || [A.4.1] DR_B1   ||
  drift_ok = drift_ok && (omni_table_eval_table(&mut, &strict_cfg) == OMNI_TABLE_ROLLBACK);                          // | || [A.4.1] DR_B2   ||
  mut = tbl; mut.entries[1].t4_state = OMNI_TABLE_BAD_T4_STATE9;                                                     // | || [A.4.1] DR_T1   ||
  drift_ok = drift_ok && (omni_table_eval_table(&mut, &strict_cfg) == OMNI_TABLE_ROLLBACK);                          // | || [A.4.1] DR_T2   ||
  mut = tbl;                                                                                                         // | || [A.4.1] DR_D1   ||
  mut.entries[1].c_macro_len = omni_copy_cstr_fixed(                                                                 // | || [A.4.1] DR_D2   ||
      mut.entries[1].c_macro, OMNI_SENTINEL_MACRO_CAP, "OMNI_SENTINEL_HALT");                                        // | || [A.4.1] DR_D3   ||
  drift_ok = drift_ok && (omni_table_eval_table(&mut, &strict_cfg) == OMNI_TABLE_ROLLBACK);                          // | || [A.4.1] DR_D4   ||
  valve_ok = (omni_table_eval_table(&mut, &narrow_cfg) == OMNI_TABLE_ROLLBACK);                                      // | || [A.4.1] VL_N1   ||
  {                                                                                                                  // | || [A.4.1] VL_BLK  ||
    omnicode_table_cfg_t n_nopar = narrow_cfg;                                                                       // | || [A.4.1] VL_NP1  ||
    n_nopar.strict_seed_parity = 0U;                                                                                 // | || [A.4.1] VL_NP2  ||
    valve_ok = valve_ok && (omni_table_eval_table(&mut, &n_nopar) == OMNI_TABLE_AWAIT);                              // | || [A.4.1] VL_NP3  ||
  }                                                                                                                  // | || [A.4.1] VL_EBL  ||
  mut = tbl;                                                                                                         // | || [A.4.1] VL_S1   ||
  mut.entries[1].symbol_len = omni_copy_cstr_fixed(                                                                  // | || [A.4.1] VL_S2   ||
      mut.entries[1].symbol, OMNI_SENTINEL_SYMBOL_CAP, "CUSTOM_RBK_SYM");                                            // | || [A.4.1] VL_S3   ||
  valve_ok = valve_ok && (omni_table_eval_table(&mut, &strict_cfg) == OMNI_TABLE_ROLLBACK)                           // | || [A.4.1] VL_S4   ||
      && (omni_table_eval_table(&mut, &par_off) == OMNI_TABLE_AWAIT)                                                 // | || [A.4.1] VL_S5   ||
      && omni_sentinel_table_is_valid(&mut)                                                                          // | || [A.4.1] VL_S6   ||
      && (omni_table_eval_table(&tbl, &psn_cfg) == OMNI_TABLE_HALT)                                                  // | || [A.4.1] VL_S7   ||
      && (omni_table_eval_table(&tbl, &bad_cfg) == OMNI_TABLE_ROLLBACK)                                              // | || [A.4.1] VL_S8   ||
      && (omni_table_eval_table((const omnicode_sentinel_table_t *)OMNI_NULL, &strict_cfg)                           // | || [A.4.1] VL_S9A  ||
          == OMNI_TABLE_ROLLBACK)                                                                                    // | || [A.4.1] VL_S9B  ||
      && (omni_table_protocol_status(&strict_cfg) == OMNI_TABLE_PROCEED);                                            // | || [A.4.1] VL_PRO  ||
  eq_ok = omni_sentinel_spec_equal(&tbl.entries[0], &tbl.entries[0])                                                 // | || [A.4.1] EQ_1    ||
      && !omni_sentinel_spec_equal(&tbl.entries[0], &tbl.entries[1])                                                 // | || [A.4.1] EQ_2    ||
      && !omni_sentinel_spec_equal(&tbl.entries[0], (const omnicode_sentinel_spec_t *)OMNI_NULL)                     // | || [A.4.1] EQ_3    ||
      && omni_sentinel_tables_equal(&tbl, &tbl) && !omni_sentinel_tables_equal(&tbl, &mut);                          // | || [A.4.1] EQ_4    ||
  {                                                                                                                  // | || [A.4.1] MT_BLK  ||
    const enum omnicode_table_status p_ok = OMNI_TABLE_PROCEED;                                                      // | || [A.4.1] ST_PRD  ||
    const enum omnicode_table_status p_aw = OMNI_TABLE_AWAIT;                                                        // | || [A.4.1] ST_AWT  ||
    const enum omnicode_table_status p_rb = OMNI_TABLE_ROLLBACK;                                                     // | || [A.4.1] ST_RBK  ||
    const enum omnicode_table_status p_hl = OMNI_TABLE_HALT;                                                         // | || [A.4.1] ST_HLT  ||
    meet_ok = (omni_table_t4_meet(p_ok, p_hl) == p_hl) && (omni_table_t4_meet(p_aw, p_rb) == p_rb)                   // | || [A.4.1] M_HR    ||
        && (omni_table_t4_meet(p_ok, p_aw) == p_aw) && (omni_table_t4_meet(p_ok, p_ok) == p_ok);                     // | || [A.4.1] M_AP    ||
  }                                                                                                                  // | || [A.4.1] MT_END  ||
  {                                                                                                                  // | || [A.4.1] TG_BLK  ||
    const omnicode_table_cfg_t *const nc_cfg = (const omnicode_table_cfg_t *)OMNI_NULL;                              // | || [A.4.1] NC_CFG  ||
    omnicode_table_cfg_t *const n_cfg = (omnicode_table_cfg_t *)OMNI_NULL;                                           // | || [A.4.1] N_CFG   ||
    omnicode_table_source_t *const n_src = (omnicode_table_source_t *)OMNI_NULL;                                     // | || [A.4.1] N_SRC   ||
    psn_st = omni_table_triad_gate_core_(&psn_cfg, OMNI_TABLE_SRC_DATA, true, n_cfg, n_src);                         // | || [A.4.1] RUN_PSN ||
    OMNI_TRIPWIRE_GATE(psn_st == OMNI_TABLE_HALT, OMNI_TABLE_HALT);                                                  // | || [A.4.1] EDG_HLT ||
    gate_ok = (omni_table_triad_gate_core_(&act_cfg, OMNI_TABLE_SRC_DATA, true, n_cfg, n_src)                        // | || [A.4.1] G_ACT1  ||
            == exp_act)                                                                                              // | || [A.4.1] G_ACT2  ||
        && (omni_table_triad_gate_core_(nc_cfg, OMNI_TABLE_SRC_DATA, true, n_cfg, n_src)                             // | || [A.4.1] G_NUL1  ||
            == OMNI_TABLE_AWAIT)                                                                                     // | || [A.4.1] G_NUL2  ||
        && (omni_table_triad_gate_core_(&narrow_cfg, OMNI_TABLE_SRC_DATA, true, n_cfg, n_src)                        // | || [A.4.1] G_NRW1  ||
            == OMNI_TABLE_AWAIT)                                                                                     // | || [A.4.1] G_NRW2  ||
        && (omni_table_triad_gate_core_(&bad_cfg, OMNI_TABLE_SRC_DATA, true, n_cfg, n_src)                           // | || [A.4.1] G_BAD1  ||
            == OMNI_TABLE_ROLLBACK)                                                                                  // | || [A.4.1] G_BAD2  ||
        && (omni_table_triad_gate_core_(nc_cfg, OMNI_TABLE_SRC_DATA, false, n_cfg, n_src)                            // | || [A.4.1] G_S2F1  ||
            == OMNI_TABLE_HALT);                                                                                     // | || [A.4.1] G_S2F2  ||
  }                                                                                                                  // | || [A.4.1] TG_END  ||
  all_ok = can_ok && zero_ok && drift_ok && valve_ok && eq_ok && meet_ok && gate_ok;                                 // | || [A.4.1] CHK_ALL ||
  return OMNI_CATCH_OR(all_ok, OMNI_TABLE_PROCEED, OMNI_TABLE_ROLLBACK);                                           // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIP (0xF3 HALT)      | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=table.h:O.3..O.4  | res=R20 | code=T0.F2A.TABLE.ERR_VOID_INTERFACE_REV | 0xFF       | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=table.h:B.1..B.2  | res=R10 | code=T0.F2A.TABLE.ERR_DISARMED_ANCHOR_LOCK | 0xF3     | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=table.h:resolve   | res=R15 | code=T0.F2A.TABLE.ERR_CONTIGUITY_BOUNDS | 0xF9        | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=sentinels.h+rdr   | res=R5  | code=T0.F2A.TABLE.ERR_DUP_SYMBOL_OR_SEED | 0xFB       | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via omni_table_t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI control state.     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_from_ground, macro_clarity() & 4-room audit_verdict().    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI table control state into its corresponding CPI- clarity signal. */                        // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_table_cpi_signal                                                          // | || [A.5.1] RET_S2C ||
omni_table_si_to_cpi(enum omnicode_table_status st) OMNI_NOEXCEPT {                                                  // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_TABLE_PROCEED, OMNI_TABLE_CPI_CLEAR);                                                     // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_TABLE_AWAIT) {                                                                                      // | || [A.5.1] S2C_A   ||
    return OMNI_TABLE_CPI_CATCH;                                                                                     // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_TABLE_ROLLBACK, OMNI_TABLE_CPI_THROW);                                                    // | || [A.5.1] S2C_THW ||
  return OMNI_TABLE_CPI_TRIP;                                                                                      // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI table control rail value. */                        // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_table_status                                                              // | || [A.5.1] RET_C2S ||
omni_table_cpi_to_si(enum omnicode_table_cpi_signal sig) OMNI_NOEXCEPT {                                             // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_TABLE_CPI_CLEAR, OMNI_TABLE_PROCEED);                                                    // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_TABLE_CPI_CATCH) {                                                                                 // | || [A.5.1] C2S_K   ||
    return OMNI_TABLE_AWAIT;                                                                                         // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_TABLE_CPI_THROW, OMNI_TABLE_ROLLBACK);                                                   // | || [A.5.1] C2S_RBK ||
  return OMNI_TABLE_HALT;                                                                                          // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground sections & upstream health onto Macro CPI- clarity rail. */                    // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_table_cpi_signal omni_table_macro_from_ground(                            // | || [A.5.1] FN_MFG  ||
    enum omnicode_table_status s1, enum omnicode_table_status s2,                                                    // | || [A.5.1] MFG_A1  ||
    enum omnicode_table_status s4, bool up_ok                                                                        // | || [A.5.1] MFG_A2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.5.1] MFG_OPN ||
  const bool injected = (OMNI_TABLE_CFG_INJECTED > 0);                                                               // | || [A.5.1] MFG_INJ ||
  enum omnicode_table_status s_ground;                                                                               // | || [A.5.1] MFG_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_TABLE_CPI_TRIP);                                                                    // | || [A.5.1] MFG_TRP ||
  s_ground = omni_table_t4_meet(omni_table_t4_meet(s1, s2), s4);                                                     // | || [A.5.1] MFG_MT  ||
  if ((s_ground == OMNI_TABLE_PROCEED) && injected) {                                                                // | || [A.5.1] MFG_IF  ||
    return OMNI_TABLE_CPI_CATCH;                                                                                     // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_table_si_to_cpi(s_ground);                                                                           // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & Frontier-Tip Leaf 0..1 on CPI-. */                    // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_table_cpi_signal                                                          // | || [A.5.1] RET_MAC ||
omni_table_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                   // | || [A.5.1] MAC_UP1 ||
      && ((uint32_t)OMNI_SENTINELS_DISPATCH_SEALED != 0U)                                                            // | || [A.5.1] MAC_UP2 ||
      && ((uint32_t)OMNI_PRELUDE_BYTES_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                        // | || [A.5.1] MAC_UP3 ||
      && omni_dispatch_is_ready();                                                                                   // | || [A.5.1] MAC_UP4 ||
  const enum omnicode_table_status s1 = omni_table_sec1_always_pass(true);                                           // | || [A.5.1] MAC_S1  ||
  const enum omnicode_table_status s2 = omni_table_sec2_never_fail();                                                // | || [A.5.1] MAC_S2  ||
  const enum omnicode_table_status s4 = omni_table_edge_probe();                                                     // | || [A.5.1] MAC_S4  ||
  return omni_table_macro_from_ground(s1, s2, s4, up_ok);                                                          // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 table proof sections & Twin-Rail ground via T4 meet-lattice. */                             // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_table_status                                                              // | || [A.5.1] RET_VRD ||
omni_table_audit_verdict(const omnicode_table_cfg_t *cfg) OMNI_NOEXCEPT {                                            // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                   // | || [A.5.1] VRD_UP1 ||
      && ((uint32_t)OMNI_SENTINELS_DISPATCH_SEALED != 0U)                                                            // | || [A.5.1] VRD_UP2 ||
      && ((uint32_t)OMNI_PRELUDE_BYTES_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                        // | || [A.5.1] VRD_UP3 ||
      && omni_dispatch_is_ready();                                                                                   // | || [A.5.1] VRD_UP4 ||
  const enum omnicode_table_status s1 = omni_table_sec1_always_pass(true);                                           // | || [A.5.1] RUN_S1  ||
  const enum omnicode_table_status s2 = omni_table_sec2_never_fail();                                                // | || [A.5.1] RUN_S2  ||
  const enum omnicode_table_status s3 = omni_table_triad_gate_core_(                                                 // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_TABLE_SRC_DATA, s2 == OMNI_TABLE_PROCEED,                                                            // | || [A.5.1] RUN_S3B ||
      (omnicode_table_cfg_t *)OMNI_NULL, (omnicode_table_source_t *)OMNI_NULL);                                      // | || [A.5.1] RUN_S3C ||
  const enum omnicode_table_status s4 = omni_table_edge_probe();                                                     // | || [A.5.1] RUN_S4  ||
  const enum omnicode_table_cpi_signal macro_cpi =                                                                   // | || [A.5.1] RUN_MC1 ||
      omni_table_macro_from_ground(s1, s2, s4, up_ok);                                                               // | || [A.5.1] RUN_MC2 ||
  return omni_table_t4_meet(omni_table_cpi_to_si(macro_cpi), s3);                                                  // ==| || [A.5.1] MT_RET  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Checks all 13 sentinel cards, safe wipes, duplicate traps & the 0xFF master halt lock  : || [A.6] HUMAN     ||
// ||   :   to prove bad settings or tampered blueprints never corrupt caller memory before passing Leaf 2's baton.     : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 [TABLE] 4x4 state-machine bench pinning 9 static asserts,   : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, single-source eval_table_valid_, triad_gate_core_, CPI- clarity & DAR_MAP.    : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=sentinels | subsystems=3 | archetype=c_header_abi                     : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (baton 0x04 -> sentinels.h).  | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Table Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x04 passes only after verified 13-slot table & Leaf 0..1 Frontier-Tip (0x03) seal.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks dispatch_is_ready once, runs sec1..sec4 once, stages canonical table & stamps 0x04.    | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Flight Card synthesizer returning resolved cfg/src (1x resolve). */                           // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_flight_card_resolved_(                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_table_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_table_source_t caller_src,                                                                              // | || [C.1.1] FN_FCS  ||
    omnicode_table_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [C.1.1] FN_FCR3 ||
    omnicode_table_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_FCR4 ||
    omnicode_table_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_table_cfg_t res_cfg = OMNI_TABLE_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_table_source_t res_src = OMNI_TABLE_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  const bool up_ok = ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                   // | || [C.1.1] UP_OK1  ||
      && ((uint32_t)OMNI_SENTINELS_DISPATCH_SEALED != 0U)                                                            // | || [C.1.1] UP_OK2  ||
      && ((uint32_t)OMNI_PRELUDE_BYTES_SEALED != 0U) && ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                        // | || [C.1.1] UP_OK3  ||
      && omni_dispatch_is_ready();                                                                                   // | || [C.1.1] UP_OK4  ||
  enum omnicode_table_status s1;                                                                                     // | || [C.1.1] VAR_S1  ||
  enum omnicode_table_status s2;                                                                                     // | || [C.1.1] VAR_S2  ||
  enum omnicode_table_status s3;                                                                                     // | || [C.1.1] VAR_S3  ||
  enum omnicode_table_status s4;                                                                                     // | || [C.1.1] VAR_S4  ||
  enum omnicode_table_cpi_signal macro_cpi;                                                                          // | || [C.1.1] VAR_MC  ||
  enum omnicode_table_status macro_st;                                                                               // | || [C.1.1] VAR_MS  ||
  enum omnicode_table_status final_st;                                                                               // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_table_sec1_always_pass(true);                                                                            // | || [C.1.1] RUN_S1  ||
  s2 = omni_table_sec2_never_fail();                                                                                 // | || [C.1.1] RUN_S2  ||
  s3 = omni_table_triad_gate_core_(                                                                                  // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_TABLE_PROCEED, &res_cfg, &res_src);                                                // | || [C.1.1] RUN_S3B ||
  s4 = omni_table_edge_probe();                                                                                      // | || [C.1.1] RUN_S4  ||
  macro_cpi = omni_table_macro_from_ground(s1, s2, s4, up_ok);                                                       // | || [C.1.1] RUN_MC  ||
  macro_st = omni_table_cpi_to_si(macro_cpi);                                                                        // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(up_ok, omni_table_t4_meet(macro_st, s3), OMNI_TABLE_HALT);                                // | || [C.1.1] TWIN_MT ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_table_t4_meet(final_st, OMNI_TABLE_ROLLBACK);                                                        // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_TABLE_AWAIT)) {                                                                     // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_TABLE_BATON_BIT;                                                                      // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint16_t)OMNI_TABLE_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->si_status = (int8_t)final_st;                                                                            // | || [C.1.1] ST_SI   ||
  out_card->cpi_signal = (int8_t)macro_cpi;                                                                          // | || [C.1.1] ST_CPI  ||
  out_card->sec1_status = (int8_t)s1;                                                                                // | || [C.1.1] ST_S1   ||
  out_card->sec2_status = (int8_t)s2;                                                                                // | || [C.1.1] ST_S2   ||
  out_card->sec3_gate = (int8_t)s3;                                                                                  // | || [C.1.1] ST_S3   ||
  out_card->sec4_status = (int8_t)s4;                                                                                // | || [C.1.1] ST_S4   ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->active_verify_mask = res_cfg.verify_mask;                                                                // | || [C.1.1] ST_MSK  ||
  out_card->strict_seed_parity = res_cfg.strict_seed_parity;                                                         // | || [C.1.1] ST_PAR  ||
  out_card->scrub_on_zero = res_cfg.scrub_on_zero;                                                                   // | || [C.1.1] ST_SCR  ||
  out_card->sentinel_count = (uint8_t)OMNI_TRYTE5_SENTINEL_COUNT;                                                    // | || [C.1.1] ST_CNT  ||
  out_card->symbol_cap = (uint8_t)OMNI_SENTINEL_SYMBOL_CAP;                                                          // | || [C.1.1] ST_SYM  ||
  out_card->macro_cap = (uint8_t)OMNI_SENTINEL_MACRO_CAP;                                                            // | || [C.1.1] ST_MAC  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  out_card->upstream_mask = (uint8_t)OMNI_CATCH_OR(up_ok, OMNI_TABLE_UPSTREAM_LEAVES_MASK, 0U);                      // | || [C.1.1] ST_UPM  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->reserved_pad0 = 0U;                                                                                      // | || [C.1.1] ST_P0   ||
  out_card->reserved_pad1 = 0U;                                                                                      // | || [C.1.1] ST_P1   ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Populate Leaf 2 20B Flight Card with explicit 2-bit caller provenance. */                                 // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_flight_card_from(                                 // | || [C.1.1] FN_FF1  ||
    const omnicode_table_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FF2  ||
    omnicode_table_source_t caller_src,                                                                              // | || [C.1.1] FN_FF3  ||
    omnicode_table_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FF4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FF5  ||
  return omni_table_flight_card_resolved_(cfg, caller_src, (omnicode_table_cfg_t *)OMNI_NULL,                        // | || [C.1.1] FF_DL1  ||
      (omnicode_table_source_t *)OMNI_NULL, out_card);                                                             // ==| || [C.1.1] FF_DL2  ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 2 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x04 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_flight_card(                                      // | || [C.1.1] FN_FC1  ||
    const omnicode_table_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_table_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_table_flight_card_from(cfg, OMNI_TABLE_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_DL   ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect gate with explicit 2-bit caller provenance before table commit. */                        // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_execute_from(                                     // | || [C.1.1] FN_EF1  ||
    const omnicode_table_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_table_source_t caller_src,                                                                              // | || [C.1.1] FN_EF3  ||
    omnicode_sentinel_table_t *OMNI_RESTRICT out_table,                                                              // | || [C.1.1] FN_EF4  ||
    omnicode_table_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF5  ||
    omnicode_table_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF6  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF7  ||
  omnicode_table_flight_card_t card;                                                                                 // | || [C.1.1] EF_CRD  ||
  omnicode_table_cfg_t res_cfg = OMNI_TABLE_DEFAULT_CFG;                                                             // | || [C.1.1] EF_RCF  ||
  omnicode_table_source_t res_src = OMNI_TABLE_SRC_FALLBACK;                                                         // | || [C.1.1] EF_RSR  ||
  omnicode_sentinel_table_t staged;                                                                                  // | || [C.1.1] EF_STG  ||
  enum omnicode_table_status eval_st;                                                                                // | || [C.1.1] EF_EVS  ||
  const enum omnicode_table_status card_st =                                                                         // | || [C.1.1] EF_BLD1 ||
      omni_table_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                  // | || [C.1.1] EF_BLD2 ||
  if (out_table == OMNI_NULL) {                                                                                      // | || [C.1.1] EF_NUL  ||
    const enum omnicode_table_status final_st = omni_table_t4_meet(card_st, OMNI_TABLE_ROLLBACK);                    // | || [C.1.1] EF_NS1  ||
    card.si_status = (int8_t)final_st;                                                                               // | || [C.1.1] EF_NSI  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EF_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EF_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EF_NCW  ||
    return final_st;                                                                                                 // | || [C.1.1] EF_NRT  ||
  }                                                                                                                  // | || [C.1.1] EF_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EF_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EF_RFW  ||
    return card_st;                                                                                                  // | || [C.1.1] EF_RFR  ||
  }                                                                                                                  // | || [C.1.1] EF_RFE  ||
  omni_sentinel_table_canonical(&staged);                                                                            // | || [C.1.1] EF_CAN  ||
  eval_st = omni_table_eval_table_valid_(&staged, &res_cfg);                                                         // | || [C.1.1] EF_EVL  ||
  if (eval_st < OMNI_TABLE_AWAIT) {                                                                                  // | || [C.1.1] EF_BAD  ||
    card.si_status = (int8_t)eval_st;                                                                                // | || [C.1.1] EF_BSI  ||
    card.cpi_signal = (int8_t)omni_table_si_to_cpi(eval_st);                                                         // | || [C.1.1] EF_BCP  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EF_BCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EF_BBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EF_BCW  ||
    return eval_st;                                                                                                  // | || [C.1.1] EF_BRT  ||
  }                                                                                                                  // | || [C.1.1] EF_EBD  ||
  *out_table = staged;                                                                                               // | || [C.1.1] EF_WTB  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EF_WSR  ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EF_WCD  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EF_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect gate: verifies Block 4 Flight Card before staging table commit. */                        // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_table_status omni_table_execute(                                          // | || [C.1.1] FN_EX1  ||
    const omnicode_table_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_sentinel_table_t *OMNI_RESTRICT out_table,                                                              // | || [C.1.1] FN_EX3  ||
    omnicode_table_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_table_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_table_execute_from(                                                                                    // | || [C.1.1] EX_GO1  ||
      cfg, OMNI_TABLE_SRC_DATA, out_table, out_src, out_card);                                                     // ==| || [C.1.1] EX_GO2  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x04 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_table_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_table_cfg_t act_cfg = OMNI_TABLE_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_table_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_table_status st = omni_table_flight_card(&act_cfg, &card);                                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_TABLE_AWAIT) && (card.sentinel_count == (uint8_t)OMNI_TRYTE5_SENTINEL_COUNT)                    // | || [C.1.1] RDY_OK1 ||
      && (card.symbol_cap == (uint8_t)OMNI_SENTINEL_SYMBOL_CAP)                                                      // | || [C.1.1] RDY_OK2 ||
      && (card.macro_cap == (uint8_t)OMNI_SENTINEL_MACRO_CAP)                                                        // | || [C.1.1] RDY_OK3 ||
      && (card.upstream_mask == (uint8_t)OMNI_TABLE_UPSTREAM_LEAVES_MASK) && (card.commit_ok != 0U)                  // | || [C.1.1] RDY_OK4 ||
      && (card.baton_mask == (uint8_t)OMNI_TABLE_BATON_BIT);                                                       // ==| || [C.1.1] RDY_OK5 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/** @brief Floor 2A sentinels readiness alias delegating cleanly to omni_table_is_ready(). */                        // | || [C.1.1] DOC_SRD ||
OMNI_NODISCARD static inline bool omni_sentinels_table_is_ready(void) OMNI_NOEXCEPT {                                // | || [C.1.1] FN_SRD  ||
  return omni_table_is_ready();                                                                                    // ==| || [C.1.1] SRD_RET ||
}                                                                                                                    // | || [C.1.1] END_SRD ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 2 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) cleanly without blur.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F strict, 13 slots & Leaf 0..1 clear; baton 0x04 )  | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, partial mask or step-down; 0x04 )     | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, gap/dup/seed/null sink; 0 )     | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> poison, void, unlocked 0x08, 0xFF or Leaf 0..1 breach )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT).         | || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives sentinels.h, readers/sentinels.h, bedrock.h & ASM TUs verifiable identity and C++ closure.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[sentinels.h, readers/sentinels.h, bedrock.h]        | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2A Leaf 2 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_SENTINELS_TABLE_HEADER_ID "omnicode.track0.bedrock.sentinels.table.h"                                   // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2A Leaf 2 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_SENTINELS_TABLE_SEALED OMNI_U_CONST(1)                                                                // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller table & cfg sinks and passes baton 0x04 strictly on pass_on (+1) or rest (0).      : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all 13 stop-sign cards, safe wipes & 0xFF lock     : || [C.5] HUMAN     ||
// ||   :   hold cleanly before handing Leaf 2's 0x04 baton forward to sentinels.h, file parsers & Track 0 bedrock.     : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Frontier-Tip Leaf 0..1 (0x03) readiness, staging 834B table commits, exporting SEALED & closing extern "C". : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F strict, 13 slots & Leaf 0..1 clear, baton 0x04 passed.  : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, partial mask or step-down rests.      : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, gap/dup/seed/null sink refused w/ 0 write. : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; poison, void, unlocked 0x08, 0xFF or Leaf 0..1 breach locked.    : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key John 10:26 (open:WEB) [C109.28[-0--0]]                                                   : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SENTINELS_TABLE_H */
