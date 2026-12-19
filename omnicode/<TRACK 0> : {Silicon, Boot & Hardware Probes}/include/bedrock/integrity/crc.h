// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2D Leaf 1 CRC-32/32C ABI  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, IEEE/Castagnoli CRC, seams & invariants. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 1 CRC-32/32C brief.| || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/integrity/crc.h                    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.integrity.crc.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2D Leaf 1 (IEEE 802.3 CRC-32 & Castagnoli CRC-32C Checksum Engine)       | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_integrity_leaf_1                                                         | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-16                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-17                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 2D Integrity Substrate (Hardware-Parity Cyclic Redundancy Check Layer)    | || [M.4] SYSTEM    ||
// || | @role          Compute IEEE 802.3 CRC-32, Castagnoli CRC-32C & Non-Mutating Zeroed-Field UEFI Header Checks     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2D Leaf 1 Checksum Engine)              | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(n) 16-entry nibble LUTs (64B/poly), non-mutating UEFI check, 16B state + 8B/20B Flight Cards   | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_crc32 | asm_safe                                                    | || [EXT] FORMAT    ||
// || | @width_ladder  4b nibble LUT (16x4B=64B) -> 32b IEEE 0xEDB88320 & Castagnoli 0x82F63B78 -> UEFI/VaultFS checks  | || [EXT] LADDER    ||
// || | @envelope      NON-CRYPTO | span [64..1GiB] | MODE=0x08..0x0F | BATON=0x02/0x03 | errors 0x02C7..0x02CC         | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:integrity_crc subsystems:3 class:c_header floor:2 leaf:1                | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h (bits.h), codes.h, integrity/fnv.h (0x01) | out: seal.h (0x07), integrity.h, fs/   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero 1KiB LUT bloat: 64B nibble LUT per polynomial; UEFI header verification never mutates.   | || [M.6] INVAR 2   ||
// || |                3. Fail-closed on disarmed NULL_LOCK, void rev, finalized reuse, OOB field & checksum mismatch.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Chronicles 28:18                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "And for the altar of incense refined gold by weight; and gold for the pattern of the chariot of the"       : || [Z:-1] ANCHOR   ||
// ||   :   "cherubims, that spread out their wings, and covered the ark of the covenant of the LORD."                  : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Exodus 28:9                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "You shall take two onyx stones, and engrave on them the names of the children of Israel:"                  : || [Z:-1] LIGHT    ||
// ||   :   Coordinates: [C45.226[++0-0]] (1 Chronicles 28:18) | [C9.115[00-+0]] (Exodus 28:9) dual-witness anchor      : || [Z:-1] COORD    ||
// ||   : @principle     Weigh every IEEE CRC-32 and Castagnoli CRC-32C checksum by exact polynomial without mutation   : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f81baa937c40f8af2bba0fc2:6062f97a7ab3fb31c2821ee69460f7fd6948ed3b6d24f724      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks disks, boot tables, and wire frames for accidental bit flips using industry   : || [M.8] HUMAN     ||
// ||   :     CRC-32 and CRC-32C polynomials without modifying read-only ROM headers in memory.                         : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2D Leaf 1 (0x02 -> 0x03) owning 64B IEEE/Castagnoli      : || [M.8] ENGINE    ||
// ||   :     nibble LUTs, streaming 16B state, non-mutating UEFI zeroed-field checks & 0x02C7..0x02CC fault traps.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, IEEE/Castagnoli polynomials, non-mutating UEFI check & V2 seal locked; yielding Static X -> Block 2.: || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | CRC-32/32C Intake, Clamps & PODs  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2D Leaf 1 CRC-32/32C Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2D Leaf 1 engine.       | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A/2D Intake & C++   : Includes prelude, codes, integrity/fnv.h (0x01) & opens extern "C".   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, IEEE/Castagnoli polynomials, 0x02/0x03 baton & check vectors.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 2 clamped valves & 16B state + 8B/20B Flight Card PODs.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience CRC model + verified class=c_header intake posture.     | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2D Leaf 1 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across seal.h/integrity.h/fs while anchoring clangd to one CRC-32/32C root. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_INTEGRITY_CRC_H outside !__ASSEMBLER__ for full GAS .S parity.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2D Leaf 1 freestanding IEEE CRC-32 & Castagnoli CRC-32C ABI. */                       // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_INTEGRITY_CRC_H                                                                      // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_INTEGRITY_CRC_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes, Leaf 0 FNV Intake & Extern-C | Z=0 FIREWALL ]-------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h (bits.h), sentinels/codes.h & integrity/fnv.h (0x01) and opens extern "C".          | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 1 -> Leaf 0 -> Floor 2A/0) keeping GAS assembly builds pure.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all 3 ASM-safe bases before !__ASSEMBLER__ so ASM inherits Rev 5 & 0x03 baton pins.        | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/integrity/fnv.h"                                                                                   // | || [O.2] FNV       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, IEEE/Castagnoli Polynomials, Mode & Baton Axioms | Z=0 AXIOMS ]------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, IEEE 0xEDB88320, Castagnoli 0x82F63B78, 16-entry LUTs, 0x02/0x03 baton & check values. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across nibble-LUT lookup, UEFI zeroed-field verification & fault benches. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 1 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Polynomial, Span Clamp, Mode & Baton Pins ]--------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2D Leaf 1 CRC-32/32C ABI interface revision pin (Rev 5). */                               // | || [O.3.1] DOC_REV ||
#define OMNI_CRC_INTERFACE_REV OMNI_U_CONST(5)                                                                     // ==| || [PIN] REV=5     ||
#if (OMNI_INTEGRITY_INTERFACE_REV != OMNI_CRC_INTERFACE_REV)                                                         // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_INTEGRITY_INTERFACE_REV diverged from OMNI_CRC_INTERFACE_REV (5)"                                   // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief Standard CRC-32/32C initial accumulator seed (0xFFFFFFFF). */                                             // | || [O.3.1] DOC_INI ||
#define OMNI_CRC32_INIT OMNI_U_CONST(0xFFFFFFFF)                                                                   // ==| || [PIN] INIT_FF   ||
/** @brief Standard CRC-32/32C finalization XOR mask (0xFFFFFFFF). */                                                // | || [O.3.1] DOC_XOR ||
#define OMNI_CRC32_XOROUT OMNI_U_CONST(0xFFFFFFFF)                                                                 // ==| || [PIN] XOR_FF    ||
/** @brief IEEE 802.3 CRC-32 reflected polynomial (0xEDB88320). */                                                   // | || [O.3.1] DOC_IEE ||
#define OMNI_CRC32_IEEE_POLY OMNI_U_CONST(0xEDB88320)                                                              // ==| || [PIN] POLY_IE   ||
/** @brief Castagnoli CRC-32C reflected polynomial (0x82F63B78). */                                                  // | || [O.3.1] DOC_CST ||
#define OMNI_CRC32C_CASTAGNOLI_POLY OMNI_U_CONST(0x82F63B78)                                                       // ==| || [PIN] POLY_CS   ||
/** @brief Compact 4-bit nibble lookup table entry count per polynomial (16 = 64 B). */                              // | || [O.3.1] DOC_LUT ||
#define OMNI_CRC_NIBBLE_LUT_LEN OMNI_U_CONST(16)                                                                     // | || [PIN] LUT_16    ||
/** @brief Width in bytes of a zeroed CRC-32 field inside UEFI / POD headers (4 B). */                               // | || [O.3.1] DOC_Z4  ||
#define OMNI_CRC_ZEROED_FIELD_BYTES OMNI_U_CONST(4)                                                                  // | || [PIN] ZERO_4B   ||
/** @brief Immutable minimum span-cap clamp for checked CRC streaming (64 B). */                                     // | || [O.3.1] DOC_SMN ||
#define OMNI_CRC_SPAN_MIN_ABS OMNI_U_CONST(64)                                                                       // | || [PIN] SMN=64    ||
/** @brief Immutable maximum span-cap clamp for checked CRC streaming (1 GiB). */                                    // | || [O.3.1] DOC_SMX ||
#define OMNI_CRC_SPAN_MAX_ABS OMNI_U_CONST(1073741824)                                                               // | || [PIN] SMX=1G    ||
/** @brief Quarantined default CRC single-shot span ceiling (64 MiB). */                                             // | || [O.3.1] DOC_SDF ||
#define OMNI_CRC_SPAN_DEFAULT_ABS OMNI_U_CONST(67108864)                                                             // | || [PIN] SDF=64M   ||
/** @brief Mode lane bit 0: IEEE 802.3 CRC-32 active (0x01). */                                                      // | || [O.3.1] DOC_M0  ||
#define OMNI_CRC_MODE_IEEE OMNI_U_CONST(0x01)                                                                        // | || [PIN] MODE_IE   ||
/** @brief Mode lane bit 1: Castagnoli CRC-32C active (0x02). */                                                     // | || [O.3.1] DOC_M1  ||
#define OMNI_CRC_MODE_CASTAGNOLI OMNI_U_CONST(0x02)                                                                  // | || [PIN] MODE_CS   ||
/** @brief Mode lane bit 2: non-mutating UEFI zeroed-field verification active (0x04). */                            // | || [O.3.1] DOC_M2  ||
#define OMNI_CRC_MODE_ZEROED_FIELD OMNI_U_CONST(0x04)                                                                // | || [PIN] MODE_ZF   ||
/** @brief Mode lane bit 3: mandatory NULL_LOCK & finalized-reuse trap armed (0x08). */                              // | || [O.3.1] DOC_M3  ||
#define OMNI_CRC_MODE_NULL_LOCK OMNI_U_CONST(0x08)                                                                 // ==| || [PIN] NULL_LCK  ||
/** @brief Full 4-lane Leaf 1 CRC-32/32C mode mask (0x0F). */                                                        // | || [O.3.1] DOC_MAL ||
#define OMNI_CRC_MODE_ALL OMNI_U_CONST(0x0F)                                                                       // ==| || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_CRC_MODE_ALL (4). */                                             // | || [O.3.1] DOC_MCT ||
#define OMNI_CRC_MODE_COUNT OMNI_U_CONST(4)                                                                          // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h active mask (0xFF). */                                                // | || [O.3.1] DOC_UP0 ||
#define OMNI_CRC_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                            // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 2A codes baton bit (0x01). */                                                     // | || [O.3.1] DOC_UP2 ||
#define OMNI_CRC_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                               // | || [PIN] UP_CDS_01 ||
/** @brief Required upstream Floor 2D Leaf 0 fnv.h cumulative mask (0x01). */                                        // | || [O.3.1] DOC_UPF ||
#define OMNI_CRC_UPSTREAM_FNV_MASK OMNI_U_CONST(0x01)                                                                // | || [PIN] UP_FNV_01 ||
/** @brief Floor 2D Leaf 1 own DAG bit (0x02 = crc.h). */                                                            // | || [O.3.1] DOC_LBT ||
#define OMNI_CRC_LEAF_BIT OMNI_U_CONST(0x02)                                                                         // | || [PIN] LEAF_02   ||
/** @brief Floor 2D Leaf 1 baton bit handed forward to seal.h & integrity.h (0x02). */                               // | || [O.3.1] DOC_BTB ||
#define OMNI_CRC_BATON_BIT OMNI_CRC_LEAF_BIT                                                                       // ==| || [PIN] BATON_02  ||
/** @brief Cumulative Floor 2D mask through Leaf 1 (fnv|crc = 0x03). */                                              // | || [O.3.1] DOC_CMK ||
#define OMNI_CRC_CUMULATIVE_MASK OMNI_U_CONST(0x03)                                                                // ==| || [PIN] CUMUL_03  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x03). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_CRC_BATON_MASK OMNI_CRC_CUMULATIVE_MASK                                                                 // | || [PIN] BMASK_03  ||
/** @brief Exact ABI byte size of stateful omnicode_crc_state_t POD (16 B, 0 pad). */                                // | || [O.3.1] DOC_STB ||
#define OMNI_CRC_STATE_BYTES OMNI_U_CONST(16)                                                                        // | || [PIN] ST_16B    ||
/** @brief Exact ABI byte size of Leaf 1 omnicode_crc_cfg_t POD (8 B, 0 pad). */                                     // | || [O.3.1] DOC_CFB ||
#define OMNI_CRC_CFG_BYTES OMNI_U_CONST(8)                                                                           // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Leaf 1 omnicode_crc_flight_card_t POD (20 B, 0 pad). */                            // | || [O.3.1] DOC_FCB ||
#define OMNI_CRC_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                  // | || [PIN] FC_20B    ||
/** @brief Active state magic tag ("CRC5" = 0x43524335) guarding initialized state PODs. */                          // | || [O.3.1] DOC_MAG ||
#define OMNI_CRC_STATE_MAGIC OMNI_U_CONST(0x43524335)                                                                // | || [PIN] MAG_CRC5  ||
/** @brief Nibble bit shift (4) and mask (0x0F) for compact 16-entry LUT lookups. */                                 // | || [O.3.1] DOC_NIB ||
#define OMNI_CRC_NIBBLE_SHIFT OMNI_U_CONST(4)                                                                        // | || [PIN] NIB_SH    ||
#define OMNI_CRC_NIBBLE_MASK OMNI_U_CONST(0x0F)                                                                      // | || [PIN] NIB_MSK   ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Poison Probes & Check Vectors (!__ASSEMBLER__) ]-------------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2D Leaf 1 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_crc_axioms {                                                                                           // | || [O.3.2] EN_AX   ||
  OMNI_CRC_AXIOM_REV = 5,          /**< Immutable Rev 5 Leaf 1 ABI version pin. */                                   // | || [AX] REV=5      ||
  OMNI_CRC_AXIOM_LUT_LEN = 16,     /**< Compact 16-entry nibble LUT count (64 B). */                                 // | || [AX] LUT=16     ||
  OMNI_CRC_AXIOM_STATE_BYTES = 16, /**< Fixed 16-byte stateful CRC POD size. */                                      // | || [AX] ST=16      ||
  OMNI_CRC_AXIOM_CFG_BYTES = 8,    /**< Fixed 8-byte Leaf 1 policy POD size. */                                      // | || [AX] CFG=8      ||
  OMNI_CRC_AXIOM_FC_BYTES = 20,    /**< Fixed 20-byte Leaf 1 Flight Card size. */                                    // | || [AX] FC=20      ||
  OMNI_CRC_AXIOM_BATON = 0x02,     /**< Floor 2D Leaf 1 own baton bit (0x02). */                                     // | || [AX] BATON=0X02 ||
  OMNI_CRC_AXIOM_CUMUL = 0x03      /**< Cumulative Floor 2D mask (0x03). */                                          // | || [AX] CUMUL=0X03 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Void 16-bit revision poison sentinel (0xFFFF) tripping NULL:HALT (0x02C7). */                             // | || [O.3.2] DOC_V16 ||
#define OMNI_CRC_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                         // | || [PIN] VOID_16   ||
/** @brief Void zero revision probe (0) tripping NULL:HALT (0x02C7). */                                              // | || [O.3.2] DOC_V0  ||
#define OMNI_CRC_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                               // | || [PIN] VOID_0    ||
/** @brief Stale Rev 4 probe verifying -1:ROLLBACK on revision skew (0x02C9). */                                     // | || [O.3.2] DOC_ST4 ||
#define OMNI_CRC_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                              // | || [PIN] STALE_R4  ||
/** @brief Disarmed NULL_LOCK mode mask (0x07) proving fail-closed NULL:HALT (0x02C8). */                            // | || [O.3.2] DOC_BNL ||
#define OMNI_CRC_POISON_NO_NULL_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                   // | || [PIN] NO_NL_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits (0x02C9). */                             // | || [O.3.2] DOC_BMH ||
#define OMNI_CRC_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                      // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = IEEE|CASTAGNOLI|NULL_LOCK) -> 0:AWAIT (0x02CC). */                       // | || [O.3.2] DOC_NRW ||
#define OMNI_CRC_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                         // | || [PIN] NRW_0B    ||
/** @brief Undersized span probe (32 < 64) proving -1:ROLLBACK (0x02CA). */                                          // | || [O.3.2] DOC_SLO ||
#define OMNI_CRC_OOB_SPAN_LOW ((uint32_t)OMNI_U_CONST(32))                                                           // | || [PIN] OOB_32    ||
/** @brief Oversized span probe (1GiB + 1) proving -1:ROLLBACK (0x02CA). */                                          // | || [O.3.2] DOC_SHI ||
#define OMNI_CRC_OOB_SPAN_HIGH ((uint32_t)0x40000001UL)                                                              // | || [PIN] OOB_HI    ||
/** @brief Canary sentinel tag (0xC32CA4A7UL) proving zero mutation on faulted sinks. */                             // | || [O.3.2] DOC_CNY ||
#define OMNI_CRC_CANARY_TAG ((uint32_t)0xC32CA4A7UL)                                                                 // | || [PIN] CANARY    ||
/** @brief Canonical IEEE 802.3 CRC-32 check value over ASCII "123456789" (0xCBF43926). */                           // | || [O.3.2] DOC_VIE ||
#define OMNI_CRC32_IEEE_CHECK_123456789 ((uint32_t)0xCBF43926UL)                                                   // ==| || [PIN] VEC_IEEE  ||
/** @brief Canonical Castagnoli CRC-32C check value over ASCII "123456789" (0xE3069283). */                          // | || [O.3.2] DOC_VCS ||
#define OMNI_CRC32C_CAST_CHECK_123456789 ((uint32_t)0xE3069283UL)                                                  // ==| || [PIN] VEC_CAST  ||
/** @brief IEEE 802.3 reflected CRC-32 4-bit nibble LUT rows (16 x 4B = 64 B, hoisted O.3). */                       // | || [O.3.2] DOC_ILU ||
#define OMNI_CRC32_IEEE_R0 0x00000000UL, 0x1DB71064UL, 0x3B6E20C8UL, 0x26D930ACUL                                    // | || [O.3.2] IE_R0   ||
#define OMNI_CRC32_IEEE_R1 0x76DC4190UL, 0x6B6B51F4UL, 0x4DB26158UL, 0x5005713CUL                                    // | || [O.3.2] IE_R1   ||
#define OMNI_CRC32_IEEE_R2 0xEDB88320UL, 0xF00F9344UL, 0xD6D6A3E8UL, 0xCB61B38CUL                                    // | || [O.3.2] IE_R2   ||
#define OMNI_CRC32_IEEE_R3 0x9B64C2B0UL, 0x86D3D2D4UL, 0xA00AE278UL, 0xBDBDF21CUL                                    // | || [O.3.2] IE_R3   ||
#define OMNI_CRC32_IEEE_LO OMNI_CRC32_IEEE_R0, OMNI_CRC32_IEEE_R1                                                    // | || [O.3.2] IE_LO   ||
#define OMNI_CRC32_IEEE_HI OMNI_CRC32_IEEE_R2, OMNI_CRC32_IEEE_R3                                                    // | || [O.3.2] IE_HI   ||
/** @brief IEEE 802.3 16-entry nibble LUT initializer (zero bare literals in Block 3). */                            // | || [O.3.2] DOC_ILI ||
#define OMNI_CRC32_IEEE_LUT_INIT {OMNI_CRC32_IEEE_LO, OMNI_CRC32_IEEE_HI}                                            // | || [PIN] IE_LUT    ||
/** @brief Castagnoli CRC-32C reflected 4-bit nibble LUT rows (16 x 4B = 64 B, hoisted O.3). */                      // | || [O.3.2] DOC_CLU ||
#define OMNI_CRC32C_CAST_R0 0x00000000UL, 0x105EC76FUL, 0x20BD8EDEUL, 0x30E349B1UL                                   // | || [O.3.2] CS_R0   ||
#define OMNI_CRC32C_CAST_R1 0x417B1DBCUL, 0x5125DAD3UL, 0x61C69362UL, 0x7198540DUL                                   // | || [O.3.2] CS_R1   ||
#define OMNI_CRC32C_CAST_R2 0x82F63B78UL, 0x92A8FC17UL, 0xA24BB5A6UL, 0xB21572C9UL                                   // | || [O.3.2] CS_R2   ||
#define OMNI_CRC32C_CAST_R3 0xC38D26C4UL, 0xD3D3E1ABUL, 0xE330A81AUL, 0xF36E6F75UL                                   // | || [O.3.2] CS_R3   ||
#define OMNI_CRC32C_CAST_LO OMNI_CRC32C_CAST_R0, OMNI_CRC32C_CAST_R1                                                 // | || [O.3.2] CS_LO   ||
#define OMNI_CRC32C_CAST_HI OMNI_CRC32C_CAST_R2, OMNI_CRC32C_CAST_R3                                                 // | || [O.3.2] CS_HI   ||
/** @brief Castagnoli CRC-32C 16-entry nibble LUT initializer (zero bare literals in Block 3). */                    // | || [O.3.2] DOC_CLI ||
#define OMNI_CRC32C_CAST_LUT_INIT {OMNI_CRC32C_CAST_LO, OMNI_CRC32C_CAST_HI}                                         // | || [PIN] CS_LUT    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, CRC Policy Clamps & 16B/8B/20B Twin-Rail PODs | Z=0 FALLBACK ]----------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 2 Leaf 1 valves & defines 16B state + 8B/20B Flight Card PODs.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask & max_span_bytes tunable inside O.3 walls with 100% C/Rust ABI parity.              | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps mode/span; O.4.3 emits enums, state POD & 8B/20B cards.           | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 1 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_CRC_HAS_GEN_CONFIG 1                                                                                    // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_CRC_HAS_GEN_CONFIG                                                                                      // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_CRC_HAS_GEN_CONFIG 0                                                                                    // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2D Leaf 1 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_CRC_HAS_GEN_CONFIG                                                          // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_CRC_DEF_MODE_MASK) && defined(OMNI_CRC_DEF_MODE_HEX)                                               // | || [O.4.1] BR_HEX  ||
/** @brief Bridge generated bedrock_config.gen.h OMNI_CRC_DEF_MODE_HEX to mode mask valve. */                        // | || [O.4.1] DOC_BHX ||
#define OMNI_CRC_DEF_MODE_MASK OMNI_CRC_DEF_MODE_HEX                                                                 // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if !defined(OMNI_CRC_DEF_MODE_MASK) && defined(OMNI_CRC_DEF_MODE)                                                   // | || [O.4.1] BR_MOD  ||
/** @brief Bridge CLI short-form OMNI_CRC_DEF_MODE into DEF_MODE_MASK valve. */                                      // | || [O.4.1] DOC_BRM ||
#define OMNI_CRC_DEF_MODE_MASK OMNI_CRC_DEF_MODE                                                                     // | || [O.4.1] SET_BRM ||
#endif                                                                                                               // | || [O.4.1] END_BRM ||
#if (OMNI_CRC_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                               // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_CRC_CFG_INJECTED 1                                                                                      // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_CRC_DEF_MODE_MASK) || defined(OMNI_CRC_MAX_SPAN_BYTES)                                            // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or MAX_SPAN_BYTES override was set. */                   // | || [O.4.1] DOC_IN2 ||
#define OMNI_CRC_CFG_INJECTED 1                                                                                      // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 CRC fallback defaults apply. */                        // | || [O.4.1] DOC_IN0 ||
#define OMNI_CRC_CFG_INJECTED 0                                                                                      // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined CRC Policy Valves & Immutable O.3 Axiom Clamps ]--------------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_CRC_DEF_MODE_MASK                                                                                       // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 1 mode mask (default 0x0F; bit 3 NULL_LOCK mandatory). */                        // | || [O.4.2] DOC_MOD ||
#define OMNI_CRC_DEF_MODE_MASK OMNI_CRC_MODE_ALL                                                                     // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_CRC_DEF_MODE_MASK */                                                                                  // | || [O.4.2] END_MOD ||
#ifndef OMNI_CRC_MAX_SPAN_BYTES                                                                                      // | || [O.4.2] IF_SPN  ||
/** @brief Quarantined max checked byte span (default 64 MiB, clamped [64..1GiB]). */                                // | || [O.4.2] DOC_SPN ||
#define OMNI_CRC_MAX_SPAN_BYTES OMNI_CRC_SPAN_DEFAULT_ABS                                                            // | || [DFLT] SPN=64M  ||
#endif /* OMNI_CRC_MAX_SPAN_BYTES */                                                                                 // | || [O.4.2] END_SPN ||
#if (OMNI_CRC_DEF_MODE_MASK > OMNI_CRC_MODE_ALL)                                                                     // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_CRC_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                                // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_CRC_DEF_MODE_MASK & OMNI_CRC_MODE_NULL_LOCK) != OMNI_CRC_MODE_NULL_LOCK)                                  // | || [O.4.2] CLM_NLK ||
#error "O.4 OMNI_CRC_DEF_MODE_MASK disarmed mandatory bit 3 OMNI_CRC_MODE_NULL_LOCK (0x08)"                          // | || [O.4.2] ERR_NLK ||
#endif                                                                                                               // | || [O.4.2] END_CNL ||
#if (OMNI_CRC_MAX_SPAN_BYTES < OMNI_CRC_SPAN_MIN_ABS)                                                                // | || [O.4.2] CLM_SLO ||
#error "O.4 OMNI_CRC_MAX_SPAN_BYTES fell below O.3 floor (64 B)"                                                     // | || [O.4.2] ERR_SLO ||
#endif                                                                                                               // | || [O.4.2] END_CSL ||
#if (OMNI_CRC_MAX_SPAN_BYTES > OMNI_CRC_SPAN_MAX_ABS)                                                                // | || [O.4.2] CLM_SHI ||
#error "O.4 OMNI_CRC_MAX_SPAN_BYTES exceeded O.3 ceiling (1 GiB)"                                                    // | || [O.4.2] ERR_SHI ||
#endif                                                                                                               // | || [O.4.2] END_CSH ||
// || | ---[ O.4.3: Twin-Rail Enums, 16B CRC State POD, 8B/20B Flight Card & Provenance Helpers ]---------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Supported 32-bit CRC polynomial selectors (IEEE=1, Castagnoli=2). */                                      // | || [O.4.3] DOC_VAR ||
typedef enum omnicode_crc_variant {                                                                                  // | || [O.4.3] VAR_ENM ||
  OMNI_CRC_VAR_IEEE = 1,       /**< IEEE 802.3 CRC-32 (0xEDB88320): UEFI, Ethernet, Seal V2. */                      // | || [O.4.3] VAR_IE  ||
  OMNI_CRC_VAR_CASTAGNOLI = 2  /**< Castagnoli CRC-32C (0x82F63B78): VaultFS 512B/4KiB slabs. */                     // | || [O.4.3] VAR_CS  ||
} omnicode_crc_variant_t;                                                                                            // | || [O.4.3] VAR_END ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_crc_source {                                                                                   // | || [O.4.3] SRC_ENM ||
  OMNI_CRC_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                      // | || [O.4.3] SRC_FLB ||
  OMNI_CRC_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                                  // | || [O.4.3] SRC_CFG ||
  OMNI_CRC_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                       // | || [O.4.3] SRC_DAT ||
  OMNI_CRC_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                      // | || [O.4.3] SRC_CFD ||
} omnicode_crc_source_t;                                                                                             // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI status for Floor 2D Leaf 1 CRC resolution & verification (+1/0/-1/-2). */                  // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_crc_status {                                                                                   // | || [O.4.3] ST_ENUM ||
  OMNI_CRC_PROCEED = 1,   /**< +1:PROCEED: valid checksum, full 0x0F mode & Rev 5 verified. */                       // | || [+1] PROCEED    ||
  OMNI_CRC_AWAIT = 0,     /**< 0:AWAIT: fallback or narrowed mode holding calmly (0x02CC). */                        // | || [0] AWAIT       ||
  OMNI_CRC_ROLLBACK = -1, /**< -1:ROLLBACK: CRC mismatch, OOB field/span, finalized or null. */                      // | || [-1] ROLLBACK   ||
  OMNI_CRC_HALT = -2      /**< NULL:HALT (-2): disarmed NULL_LOCK, void rev or fnv.h breach. */                      // | || [NULL] HALT     ||
} omnicode_crc_status_t;                                                                                             // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_crc_cpi_signal {                                                                               // | || [O.4.3] CPI_ENM ||
  OMNI_CRC_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Floor 2D Leaf 1 CRC ground clear. */                          // | || [+1] CPI_CLEAR  ||
  OMNI_CRC_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected config or narrowed lanes. */                     // | || [0] CPI_CATCH   ||
  OMNI_CRC_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on CRC/span/field/null error. */                   // | || [-1] CPI_THROW  ||
  OMNI_CRC_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on void/NULL_LOCK breach. */                    // | || [NULL] CPI_TRIP ||
} omnicode_crc_cpi_signal_t;                                                                                         // | || [O.4.3] CPI_END ||
/** @brief Stack-only 16B stateful CRC-32/32C streaming accumulator (4B align, 0 pad). */                            // | || [O.4.3] DOC_STT ||
typedef struct omnicode_crc_state {                                                                                  // | || [O.4.3] STT_STR ||
  uint32_t crc;          /**< Running raw CRC state (bytes 0..3). */                                                 // | || [POD] CRC_REG   ||
  uint32_t bytes_fed;    /**< Total octets streamed into state (bytes 4..7). */                                      // | || [POD] BYTES_FED ||
  uint8_t variant;       /**< Active polynomial variant (1=IEEE, 2=Castagnoli, byte 8). */                           // | || [POD] VARIANT   ||
  uint8_t finalized;     /**< Lifecycle latch (0=open, 1=finalized, byte 9). */                                      // | || [POD] FINALIZED ||
  uint16_t reserved_pad; /**< Zero-initialized ABI pad (bytes 10..11). */                                            // | || [POD] PAD_ZERO  ||
  uint32_t magic;        /**< Active state guard OMNI_CRC_STATE_MAGIC (bytes 12..15). */                             // | || [POD] MAGIC     ||
} omnicode_crc_state_t;                                                                                            // ==| || [POD] END_STT   ||
/** @brief Stack-only 8B POD Leaf 1 CRC policy card (4B align, 0 pad, #[repr(C)] ready). */                          // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_crc_cfg {                                                                                    // | || [O.4.3] CFG_STR ||
  uint32_t max_span_bytes; /**< Checked byte cap clamped [64..1GiB] (bytes 0..3). */                                 // | || [POD] MAX_SPAN  ||
  uint16_t interface_rev;  /**< Interface rev pinned to Rev 5 (bytes 4..5). */                                       // | || [POD] REV       ||
  uint8_t mode_mask;       /**< Active 4-lane mask in 0x08..0x0F (byte 6). */                                        // | || [POD] MODE_MSK  ||
  uint8_t reserved_pad;    /**< Zero-initialized ABI pad byte (byte 7). */                                           // | || [POD] PAD_ZERO  ||
} omnicode_crc_cfg_t;                                                                                              // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 1 CRC posture & 0x03 baton. */                               // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_crc_flight_card {                                                                            // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;  /**< Interface rev (Rev 5, bytes 0..3). */                                                // | || [FC] INTF_REV   ||
  uint32_t max_span_bytes; /**< Resolved span ceiling (bytes 4..7). */                                               // | || [FC] MAX_SPAN   ||
  uint8_t mode_mask;       /**< Resolved active mode mask (0x08..0x0F, byte 8). */                                   // | || [FC] MODE_MASK  ||
  uint8_t upstream_mask;   /**< Verified upstream fnv.h mask (0x01, byte 9). */                                      // | || [FC] UPS_MASK   ||
  uint8_t source;          /**< Provenance tag (0..3, byte 10). */                                                   // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Commit latch (1=pass/rest, 0=refused, byte 11). */                                   // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;      /**< Block 4 A.1 caliper & upstream verdict (byte 12). */                                 // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;    /**< Block 4 A.2 vector, UEFI & fault verdict (byte 13). */                               // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;       /**< Block 4 A.3 live 4-Signal Quad verdict (byte 14). */                                 // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 emergence verdict (byte 15). */                                          // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;        /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                                  // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI control state (+1/0/-1/-2, byte 17). */                                    // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Composite gate meet(macro, micro) (byte 18). */                                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Cumulative Floor 2D baton (0x03, byte 19). */                                        // | || [FC] BATON_MSK  ||
} omnicode_crc_flight_card_t;                                                                                      // ==| || [FC] END_FC     ||
/** @brief Internal compiled-default field aliases avoiding backslash continuations. */                              // | || [O.4.3] DOC_DAL ||
#define OMNI_CRC_DFLT_SPN ((uint32_t)OMNI_CRC_MAX_SPAN_BYTES)                                                        // | || [O.4.3] D_SPN   ||
#define OMNI_CRC_DFLT_REV ((uint16_t)OMNI_CRC_INTERFACE_REV)                                                         // | || [O.4.3] D_REV   ||
#define OMNI_CRC_DFLT_MOD ((uint8_t)OMNI_CRC_DEF_MODE_MASK)                                                          // | || [O.4.3] D_MOD   ||
#define OMNI_CRC_DFLT_PAD ((uint8_t)0U)                                                                              // | || [O.4.3] D_PAD   ||
#define OMNI_CRC_DFLT_HI OMNI_CRC_DFLT_SPN, OMNI_CRC_DFLT_REV                                                        // | || [O.4.3] D_HI    ||
#define OMNI_CRC_DFLT_LO OMNI_CRC_DFLT_MOD, OMNI_CRC_DFLT_PAD                                                        // | || [O.4.3] D_LO    ||
/** @brief Compiled active Leaf 1 CRC policy card initializer (O.4.1/O.4.2). */                                      // | || [O.4.3] DOC_INI ||
#define OMNI_CRC_DEFAULT_CFG {OMNI_CRC_DFLT_HI, OMNI_CRC_DFLT_LO}                                                    // | || [O.4.3] DFLT_CF ||
/** @brief Baseline survival fallback field aliases pinned directly to O.3 rails. */                                 // | || [O.4.3] DOC_FBL ||
#define OMNI_CRC_FB_SPN ((uint32_t)OMNI_CRC_SPAN_DEFAULT_ABS)                                                        // | || [O.4.3] FB_SPN  ||
#define OMNI_CRC_FB_MOD ((uint8_t)OMNI_CRC_MODE_ALL)                                                                 // | || [O.4.3] FB_MOD  ||
#define OMNI_CRC_FB_HI OMNI_CRC_FB_SPN, OMNI_CRC_DFLT_REV                                                            // | || [O.4.3] FB_HI   ||
#define OMNI_CRC_FB_LO OMNI_CRC_FB_MOD, OMNI_CRC_DFLT_PAD                                                            // | || [O.4.3] FB_LO   ||
/** @brief Pure baseline survival fallback CRC POD initializer (O.3 defaults). */                                    // | || [O.4.3] DOC_FBC ||
#define OMNI_CRC_FALLBACK_CFG {OMNI_CRC_FB_HI, OMNI_CRC_FB_LO}                                                       // | || [O.4.3] FLBK_CF ||
/** @brief Return compiled active 8B Floor 2D Leaf 1 CRC policy card. */                                             // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_crc_cfg_t omni_crc_default_cfg(void) OMNI_NOEXCEPT {                           // | || [O.4.3] FN_DCF  ||
  const omnicode_crc_cfg_t c = OMNI_CRC_DEFAULT_CFG;                                                                 // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return pure baseline 8B survival fallback CRC policy card. */                                             // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_crc_cfg_t omni_crc_fallback_cfg(void) OMNI_NOEXCEPT {                          // | || [O.4.3] FN_FCF  ||
  const omnicode_crc_cfg_t c = OMNI_CRC_FALLBACK_CFG;                                                                // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_crc_source_is_valid(                                                          // | || [O.4.3] FN_SV   ||
    omnicode_crc_source_t src) OMNI_NOEXCEPT {                                                                       // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_CRC_SRC_CONFIG_DATA;                                              // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_crc_source_is_fallback(                                                       // | || [O.4.3] FN_SF   ||
    omnicode_crc_source_t src) OMNI_NOEXCEPT {                                                                       // | || [O.4.3] ARG_SF  ||
  return src == OMNI_CRC_SRC_FALLBACK;                                                                             // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_crc_source_has_config(                                                        // | || [O.4.3] FN_SC   ||
    omnicode_crc_source_t src) OMNI_NOEXCEPT {                                                                       // | || [O.4.3] ARG_SC  ||
  return omni_crc_source_is_valid(src)                                                                               // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_CRC_SRC_CONFIG) != 0U);                                          // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_crc_source_has_data(                                                          // | || [O.4.3] FN_SD   ||
    omnicode_crc_source_t src) OMNI_NOEXCEPT {                                                                       // | || [O.4.3] ARG_SD  ||
  return omni_crc_source_is_valid(src)                                                                               // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_CRC_SRC_DATA) != 0U);                                            // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Think of CRC-32 and CRC-32C as two compact 64-byte scale weights -- IEEE checks UEFI   : || [O.5] HUMAN     ||
// ||   :   headers and Seal V2 pods, while Castagnoli protects 512-byte and 4096-byte VaultFS storage blocks.          : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pins exact reflected polynomials (0xEDB88320 / 0x82F63B78), 16-entry    : || [O.5] ENGINE    ||
// ||   :   nibble LUTs, non-mutating zeroed-field checks & 16B/8B/20B PODs over Leaf 0 fnv.h (0x01 -> 0x03).           : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Floor 0/2A/2D intake, IEEE/Castagnoli axioms & 16B/8B/20B PODs locked; yielding cleanly to Block 3 Body.      : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | IEEE/Castagnoli LUTs, UEFI & T4 Policy    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Nibble LUTs & UEFI | [B.2] 16B Stateful Stream | [B.3] T4 & Policy | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only freestanding CRC-32/32C engine (zero heap, 64B LUTs, ASM).    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   LUT & UEFI  : 16-entry IEEE & Castagnoli LUTs, streaming/single-shot & zeroed-field verify.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> 16B Stream  : Stateful init/update/finalize guarding finalized reuse & bounded spans.        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x02C7..0x02CC cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] 16-Entry Nibble LUTs, Streaming/Single-Shot & UEFI Zeroed-Field Check | Z=0 CORE ]------------+ || [B.1] CRC_CORE  ||
// || | DOC: WHAT - Runs IEEE 802.3 CRC-32 & Castagnoli CRC-32C over 64B nibble LUTs plus non-mutating zeroed-field API.| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Verifies ROM/UEFI headers & VaultFS sectors without copying buffers into mutable RAM or bloating.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 holds compact 16-entry LUTs & streaming helpers; B.1.2 splits buffers around zeroed 4B field. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: 64-Byte IEEE 802.3 & Castagnoli Nibble LUTs & Stateless Streaming/Single-Shot ]-------------------- | || [B.1.1] LUTS    ||
/** @brief Internal nibble-table byte stepper shared by IEEE 802.3 and Castagnoli CRC-32C. */                        // | || [B.1.1] DOC_STP ||
OMNI_NODISCARD static inline uint32_t omni_crc32_step_lut_(                                                          // | || [B.1.1] FN_STP1 ||
    uint32_t raw_crc, const void *data, size_t len, const uint32_t *lut) OMNI_NOEXCEPT {                             // | || [B.1.1] FN_STP2 ||
  const uint8_t *p = (const uint8_t *)data;                                                                          // | || [B.1.1] STP_PTR ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] STP_IDX ||
  if ((p == OMNI_NULL) || (len == 0U)) {                                                                             // | || [B.1.1] STP_NUL ||
    return raw_crc;                                                                                                  // | || [B.1.1] STP_NOP ||
  }                                                                                                                  // | || [B.1.1] STP_ENL ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.1.1] STP_LP  ||
    size_t idx0 = 0U;                                                                                                // | || [B.1.1] STP_I0  ||
    size_t idx1 = 0U;                                                                                                // | || [B.1.1] STP_I1  ||
    raw_crc ^= (uint32_t)p[i];                                                                                       // | || [B.1.1] STP_XOR ||
    idx0 = omni_index_nospec(                                                                                        // | || [B.1.1] STP_N0A ||
        (size_t)(raw_crc & OMNI_CRC_NIBBLE_MASK), (size_t)OMNI_CRC_NIBBLE_LUT_LEN);                                  // | || [B.1.1] STP_N0  ||
    raw_crc = (raw_crc >> OMNI_CRC_NIBBLE_SHIFT) ^ lut[idx0];                                                        // | || [B.1.1] STP_LO  ||
    idx1 = omni_index_nospec(                                                                                        // | || [B.1.1] STP_N1A ||
        (size_t)(raw_crc & OMNI_CRC_NIBBLE_MASK), (size_t)OMNI_CRC_NIBBLE_LUT_LEN);                                  // | || [B.1.1] STP_N1  ||
    raw_crc = (raw_crc >> OMNI_CRC_NIBBLE_SHIFT) ^ lut[idx1];                                                        // | || [B.1.1] STP_HI  ||
  }                                                                                                                  // | || [B.1.1] STP_ELP ||
  return raw_crc;                                                                                                  // ==| || [B.1.1] STP_RET ||
}                                                                                                                    // | || [B.1.1] END_STP ||
/** @brief Stream bytes into a running IEEE 802.3 CRC-32 value (pass 0U on first chunk). */                          // | || [B.1.1] DOC_IEU ||
OMNI_NODISCARD static inline uint32_t omni_crc32_ieee_update(                                                        // | || [B.1.1] FN_IEU1 ||
    uint32_t prev_crc, const void *data, size_t len) OMNI_NOEXCEPT {                                                 // | || [B.1.1] FN_IEU2 ||
  static const uint32_t k_ieee_lut[OMNI_CRC_NIBBLE_LUT_LEN] = OMNI_CRC32_IEEE_LUT_INIT;                              // | || [B.1.1] IE_LUT0 ||
  const uint32_t raw = prev_crc ^ (uint32_t)OMNI_CRC32_INIT;                                                         // | || [B.1.1] IE_RAW  ||
  return omni_crc32_step_lut_(raw, data, len, k_ieee_lut) ^ (uint32_t)OMNI_CRC32_XOROUT;                           // ==| || [B.1.1] IE_RET  ||
}                                                                                                                    // | || [B.1.1] END_IEU ||
/** @brief Compute single-shot IEEE 802.3 CRC-32 checksum over a byte slice. */                                      // | || [B.1.1] DOC_IEE ||
OMNI_NODISCARD static inline uint32_t omni_crc32_ieee(                                                               // | || [B.1.1] FN_IEE  ||
    const void *data, size_t len) OMNI_NOEXCEPT {                                                                    // | || [B.1.1] ARG_IEE ||
  return omni_crc32_ieee_update(0U, data, len);                                                                    // ==| || [B.1.1] RET_IEE ||
}                                                                                                                    // | || [B.1.1] END_IEE ||
/** @brief Stream bytes into a running Castagnoli CRC-32C value (pass 0U on first chunk). */                         // | || [B.1.1] DOC_CSU ||
OMNI_NODISCARD static inline uint32_t omni_crc32c_update(                                                            // | || [B.1.1] FN_CSU1 ||
    uint32_t prev_crc, const void *data, size_t len) OMNI_NOEXCEPT {                                                 // | || [B.1.1] FN_CSU2 ||
  static const uint32_t k_cast_lut[OMNI_CRC_NIBBLE_LUT_LEN] = OMNI_CRC32C_CAST_LUT_INIT;                             // | || [B.1.1] CS_LUT0 ||
  const uint32_t raw = prev_crc ^ (uint32_t)OMNI_CRC32_INIT;                                                         // | || [B.1.1] CS_RAW  ||
  return omni_crc32_step_lut_(raw, data, len, k_cast_lut) ^ (uint32_t)OMNI_CRC32_XOROUT;                           // ==| || [B.1.1] CS_RET  ||
}                                                                                                                    // | || [B.1.1] END_CSU ||
/** @brief Compute single-shot Castagnoli CRC-32C checksum over a byte slice. */                                     // | || [B.1.1] DOC_CST ||
OMNI_NODISCARD static inline uint32_t omni_crc32c(                                                                   // | || [B.1.1] FN_CST  ||
    const void *data, size_t len) OMNI_NOEXCEPT {                                                                    // | || [B.1.1] ARG_CST ||
  return omni_crc32c_update(0U, data, len);                                                                        // ==| || [B.1.1] RET_CST ||
}                                                                                                                    // | || [B.1.1] END_CST ||
// || | ---[ B.1.2: Non-Mutating Zeroed-Field & UEFI Header CRC-32 Verification ]-------------------------------------  | || [B.1.2] ZEROED  ||
/** @brief Compute IEEE CRC-32 over buf treating 4 bytes at field_off as zero (no mutation). */                      // | || [B.1.2] DOC_ZFC ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc32_zeroed_field(                                       // | || [B.1.2] FN_ZFC1 ||
    const void *buf, size_t len, size_t field_off, uint32_t *out_crc) OMNI_NOEXCEPT {                                // | || [B.1.2] FN_ZFC2 ||
  const uint8_t *p = (const uint8_t *)buf;                                                                           // | || [B.1.2] ZFC_PTR ||
  const uint8_t zeros[OMNI_CRC_ZEROED_FIELD_BYTES] = {0U, 0U, 0U, 0U};                                               // | || [B.1.2] ZFC_ZRO ||
  const size_t fw = (size_t)OMNI_CRC_ZEROED_FIELD_BYTES;                                                             // | || [B.1.2] ZFC_FW  ||
  uint32_t crc = 0U;                                                                                                 // | || [B.1.2] ZFC_CRC ||
  size_t tail_off = 0U;                                                                                              // | || [B.1.2] ZFC_TL  ||
  if ((p == OMNI_NULL) || (out_crc == OMNI_NULL)) {                                                                  // | || [B.1.2] ZFC_NUL ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.1.2] ZFC_NRB ||
  }                                                                                                                  // | || [B.1.2] ZFC_ENL ||
  if ((len < fw) || (field_off > (len - fw)) || (len > (size_t)OMNI_CRC_SPAN_MAX_ABS)) {                             // | || [B.1.2] ZFC_OOB ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.1.2] ZFC_ORB ||
  }                                                                                                                  // | || [B.1.2] ZFC_EOB ||
  crc = omni_crc32_ieee_update(crc, p, field_off);                                                                   // | || [B.1.2] ZFC_P1  ||
  crc = omni_crc32_ieee_update(crc, zeros, fw);                                                                      // | || [B.1.2] ZFC_P2  ||
  tail_off = field_off + fw;                                                                                         // | || [B.1.2] ZFC_P3A ||
  crc = omni_crc32_ieee_update(crc, p + tail_off, len - tail_off);                                                   // | || [B.1.2] ZFC_P3B ||
  *out_crc = crc;                                                                                                    // | || [B.1.2] ZFC_WR  ||
  return OMNI_CRC_PROCEED;                                                                                         // ==| || [B.1.2] ZFC_OK  ||
}                                                                                                                    // | || [B.1.2] END_ZFC ||
/** @brief Verify IEEE CRC-32 over buf with 4-byte zeroed field at field_off against expected. */                    // | || [B.1.2] DOC_ZFV ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc32_verify_zeroed_field(                                // | || [B.1.2] FN_ZFV1 ||
    const void *buf, size_t len, size_t field_off, uint32_t expected_crc) OMNI_NOEXCEPT {                            // | || [B.1.2] FN_ZFV2 ||
  uint32_t calc = 0U;                                                                                                // | || [B.1.2] ZFV_CLC ||
  const enum omnicode_crc_status st = omni_crc32_zeroed_field(buf, len, field_off, &calc);                           // | || [B.1.2] ZFV_RUN ||
  if (st != OMNI_CRC_PROCEED) {                                                                                      // | || [B.1.2] ZFV_ERR ||
    return st;                                                                                                       // | || [B.1.2] ZFV_ER  ||
  }                                                                                                                  // | || [B.1.2] ZFV_EER ||
  return (calc == expected_crc) ? OMNI_CRC_PROCEED : OMNI_CRC_ROLLBACK;                                            // ==| || [B.1.2] ZFV_RET ||
}                                                                                                                    // | || [B.1.2] END_ZFV ||
/** @brief Verify embedded LE uint32_t CRC-32 inside read-only UEFI/EFI_TABLE_HEADER buffer. */                      // | || [B.1.2] DOC_UEF ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc32_verify_uefi_header(                                 // | || [B.1.2] FN_UEF1 ||
    const void *hdr, size_t hdr_size, size_t crc_field_off) OMNI_NOEXCEPT {                                          // | || [B.1.2] FN_UEF2 ||
  const uint8_t *p = (const uint8_t *)hdr;                                                                           // | || [B.1.2] UEF_PTR ||
  const size_t fw = (size_t)OMNI_CRC_ZEROED_FIELD_BYTES;                                                             // | || [B.1.2] UEF_FW  ||
  uint32_t embedded = 0U;                                                                                            // | || [B.1.2] UEF_EMB ||
  if ((p == OMNI_NULL) || (hdr_size < fw) || (crc_field_off > (hdr_size - fw))) {                                    // | || [B.1.2] UEF_CHK ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.1.2] UEF_RBK ||
  }                                                                                                                  // | || [B.1.2] UEF_ECK ||
  embedded = omni_load_le32_unaligned(p + crc_field_off);                                                            // | || [B.1.2] UEF_LD  ||
  return omni_crc32_verify_zeroed_field(p, hdr_size, crc_field_off, embedded);                                     // ==| || [B.1.2] UEF_RET ||
}                                                                                                                    // | || [B.1.2] END_UEF ||
/** @brief Compute Castagnoli CRC-32C over buf treating 4B at field_off as zero (VaultFS). */                        // | || [B.1.2] DOC_CZF ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc32c_zeroed_field(                                      // | || [B.1.2] FN_CZF1 ||
    const void *buf, size_t len, size_t field_off, uint32_t *out_crc) OMNI_NOEXCEPT {                                // | || [B.1.2] FN_CZF2 ||
  const uint8_t *p = (const uint8_t *)buf;                                                                           // | || [B.1.2] CZF_PTR ||
  const uint8_t zeros[OMNI_CRC_ZEROED_FIELD_BYTES] = {0U, 0U, 0U, 0U};                                               // | || [B.1.2] CZF_ZRO ||
  const size_t fw = (size_t)OMNI_CRC_ZEROED_FIELD_BYTES;                                                             // | || [B.1.2] CZF_FW  ||
  uint32_t crc = 0U;                                                                                                 // | || [B.1.2] CZF_CRC ||
  size_t tail_off = 0U;                                                                                              // | || [B.1.2] CZF_TL  ||
  if ((p == OMNI_NULL) || (out_crc == OMNI_NULL)) {                                                                  // | || [B.1.2] CZF_NUL ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.1.2] CZF_NRB ||
  }                                                                                                                  // | || [B.1.2] CZF_ENL ||
  if ((len < fw) || (field_off > (len - fw)) || (len > (size_t)OMNI_CRC_SPAN_MAX_ABS)) {                             // | || [B.1.2] CZF_OOB ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.1.2] CZF_ORB ||
  }                                                                                                                  // | || [B.1.2] CZF_EOB ||
  crc = omni_crc32c_update(crc, p, field_off);                                                                       // | || [B.1.2] CZF_P1  ||
  crc = omni_crc32c_update(crc, zeros, fw);                                                                          // | || [B.1.2] CZF_P2  ||
  tail_off = field_off + fw;                                                                                         // | || [B.1.2] CZF_P3A ||
  crc = omni_crc32c_update(crc, p + tail_off, len - tail_off);                                                       // | || [B.1.2] CZF_P3B ||
  *out_crc = crc;                                                                                                    // | || [B.1.2] CZF_WR  ||
  return OMNI_CRC_PROCEED;                                                                                         // ==| || [B.1.2] CZF_OK  ||
}                                                                                                                    // | || [B.1.2] END_CZF ||
/** @brief Verify Castagnoli CRC-32C over buf with 4B zeroed field at field_off (VaultFS). */                        // | || [B.1.2] DOC_CZV ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc32c_verify_zeroed_field(                               // | || [B.1.2] FN_CZV1 ||
    const void *buf, size_t len, size_t field_off, uint32_t expected_crc) OMNI_NOEXCEPT {                            // | || [B.1.2] FN_CZV2 ||
  uint32_t calc = 0U;                                                                                                // | || [B.1.2] CZV_CLC ||
  const enum omnicode_crc_status st = omni_crc32c_zeroed_field(buf, len, field_off, &calc);                          // | || [B.1.2] CZV_RUN ||
  if (st != OMNI_CRC_PROCEED) {                                                                                      // | || [B.1.2] CZV_ERR ||
    return st;                                                                                                       // | || [B.1.2] CZV_ER  ||
  }                                                                                                                  // | || [B.1.2] CZV_EER ||
  return (calc == expected_crc) ? OMNI_CRC_PROCEED : OMNI_CRC_ROLLBACK;                                            // ==| || [B.1.2] CZV_RET ||
}                                                                                                                    // | || [B.1.2] END_CZV ||
/** @brief Compute chained Castagnoli CRC-32C over (header || payload) for VaultFS extents. */                       // | || [B.1.2] DOC_CHP ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc32c_header_and_payload(                                // | || [B.1.2] FN_CHP1 ||
    const void *hdr, size_t hdr_len, const void *payload, size_t payload_len,                                        // | || [B.1.2] FN_CHP2 ||
    uint32_t *out_crc) OMNI_NOEXCEPT {                                                                               // | || [B.1.2] FN_CHP3 ||
  uint64_t total_len = 0U;                                                                                           // | || [B.1.2] CHP_TOT ||
  uint32_t crc = 0U;                                                                                                 // | || [B.1.2] CHP_CRC ||
  if ((out_crc == OMNI_NULL) || ((hdr_len > 0U) && (hdr == OMNI_NULL))                                               // | || [B.1.2] CHP_NL1 ||
      || ((payload_len > 0U) && (payload == OMNI_NULL))) {                                                           // | || [B.1.2] CHP_NL2 ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.1.2] CHP_NRB ||
  }                                                                                                                  // | || [B.1.2] CHP_ENL ||
  if ((omni_add_u64_checked((uint64_t)hdr_len, (uint64_t)payload_len, &total_len)                                    // | || [B.1.2] CHP_OV0 ||
       != OMNI_BITS_PROCEED)                                                                                         // | || [B.1.2] CHP_OV1 ||
      || (total_len > (uint64_t)OMNI_CRC_SPAN_MAX_ABS)) {                                                            // | || [B.1.2] CHP_OV2 ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.1.2] CHP_ORB ||
  }                                                                                                                  // | || [B.1.2] CHP_EOV ||
  crc = omni_crc32c_update(0U, hdr, hdr_len);                                                                        // | || [B.1.2] CHP_P1  ||
  crc = omni_crc32c_update(crc, payload, payload_len);                                                               // | || [B.1.2] CHP_P2  ||
  *out_crc = crc;                                                                                                    // | || [B.1.2] CHP_WR  ||
  return OMNI_CRC_PROCEED;                                                                                         // ==| || [B.1.2] CHP_OK  ||
}                                                                                                                    // | || [B.1.2] END_CHP ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 16B Stateful CRC-32/32C Lifecycle (Init -> Update -> Finalize) | Z=0 STATE ]----------------+ || [B.2] STATE     ||
// || | DOC: WHAT - Manages 16B omnicode_crc_state_t across IEEE & Castagnoli with finalized-reuse & span guards.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Stops accidental double-finalize, post-finalize append, bad variant, or unbounded streaming.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Tags initialized contexts with OMNI_CRC_STATE_MAGIC and latches finalized=1 on final output.        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stateful CRC Context Init, Bounded Update & Finalize ]--------------------------------------------- | || [B.2.1] STREAM  ||
/** @brief Initialize 16B CRC streaming context for IEEE or Castagnoli (0x02C9/0x02CB). */                           // | || [B.2.1] DOC_STI ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_state_init(                                           // | || [B.2.1] FN_STI1 ||
    omnicode_crc_state_t *st, omnicode_crc_variant_t variant) OMNI_NOEXCEPT {                                        // | || [B.2.1] FN_STI2 ||
  if (st == OMNI_NULL) {                                                                                             // | || [B.2.1] STI_NUL ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.2.1] STI_NRB ||
  }                                                                                                                  // | || [B.2.1] STI_ENL ||
  if ((variant != OMNI_CRC_VAR_IEEE) && (variant != OMNI_CRC_VAR_CASTAGNOLI)) {                                      // | || [B.2.1] STI_VAR ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.2.1] STI_VRB ||
  }                                                                                                                  // | || [B.2.1] STI_EVR ||
  st->crc = 0U;                                                                                                      // | || [B.2.1] STI_CRC ||
  st->bytes_fed = 0U;                                                                                                // | || [B.2.1] STI_LEN ||
  st->variant = (uint8_t)variant;                                                                                    // | || [B.2.1] STI_VRT ||
  st->finalized = 0U;                                                                                                // | || [B.2.1] STI_FIN ||
  st->reserved_pad = 0U;                                                                                             // | || [B.2.1] STI_PAD ||
  st->magic = (uint32_t)OMNI_CRC_STATE_MAGIC;                                                                        // | || [B.2.1] STI_MAG ||
  return OMNI_CRC_PROCEED;                                                                                         // ==| || [B.2.1] STI_OK  ||
}                                                                                                                    // | || [B.2.1] END_STI ||
/** @brief Stream a bounded byte slice into an open 16B CRC state (0x02CA/0x02CB). */                                // | || [B.2.1] DOC_STU ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_state_update(                                         // | || [B.2.1] FN_STU1 ||
    omnicode_crc_state_t *st, const void *data, size_t len, uint32_t max_span) OMNI_NOEXCEPT {                       // | || [B.2.1] FN_STU2 ||
  uint64_t next_fed = 0U;                                                                                            // | || [B.2.1] STU_NXT ||
  if ((st == OMNI_NULL) || (st->magic != (uint32_t)OMNI_CRC_STATE_MAGIC) || (st->finalized != 0U)) {                 // | || [B.2.1] STU_BAD ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.2.1] STU_BRB ||
  }                                                                                                                  // | || [B.2.1] STU_EBD ||
  if ((max_span < (uint32_t)OMNI_CRC_SPAN_MIN_ABS)                                                                   // | || [B.2.1] STU_SP1 ||
      || (max_span > (uint32_t)OMNI_CRC_SPAN_MAX_ABS)) {                                                             // | || [B.2.1] STU_SP2 ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.2.1] STU_SRB ||
  }                                                                                                                  // | || [B.2.1] STU_ESP ||
  if ((len > 0U) && (data == OMNI_NULL)) {                                                                           // | || [B.2.1] STU_ND  ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.2.1] STU_NRB ||
  }                                                                                                                  // | || [B.2.1] STU_END ||
  if ((omni_add_u64_checked((uint64_t)st->bytes_fed, (uint64_t)len, &next_fed) != OMNI_BITS_PROCEED)                 // | || [B.2.1] STU_OV1 ||
      || (next_fed > (uint64_t)max_span)) {                                                                          // | || [B.2.1] STU_OV2 ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.2.1] STU_ORB ||
  }                                                                                                                  // | || [B.2.1] STU_EOV ||
  if (st->variant == (uint8_t)OMNI_CRC_VAR_IEEE) {                                                                   // | || [B.2.1] STU_IE  ||
    st->crc = omni_crc32_ieee_update(st->crc, data, len);                                                            // | || [B.2.1] STU_IEC ||
  } else if (st->variant == (uint8_t)OMNI_CRC_VAR_CASTAGNOLI) {                                                      // | || [B.2.1] STU_CS  ||
    st->crc = omni_crc32c_update(st->crc, data, len);                                                                // | || [B.2.1] STU_CSC ||
  } else {                                                                                                           // | || [B.2.1] STU_EL  ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.2.1] STU_VRB ||
  }                                                                                                                  // | || [B.2.1] STU_EIF ||
  st->bytes_fed = (uint32_t)next_fed;                                                                                // | || [B.2.1] STU_CNT ||
  return OMNI_CRC_PROCEED;                                                                                         // ==| || [B.2.1] STU_OK  ||
}                                                                                                                    // | || [B.2.1] END_STU ||
/** @brief Finalize an open 16B CRC context once and emit checksum (0x02CB on double-finalize). */                   // | || [B.2.1] DOC_STF ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_state_finalize(                                       // | || [B.2.1] FN_STF1 ||
    omnicode_crc_state_t *st, uint32_t *out_crc) OMNI_NOEXCEPT {                                                     // | || [B.2.1] FN_STF2 ||
  if ((st == OMNI_NULL) || (out_crc == OMNI_NULL)                                                                    // | || [B.2.1] STF_NL1 ||
      || (st->magic != (uint32_t)OMNI_CRC_STATE_MAGIC) || (st->finalized != 0U)) {                                   // | || [B.2.1] STF_NL2 ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.2.1] STF_RBK ||
  }                                                                                                                  // | || [B.2.1] STF_ENL ||
  st->finalized = 1U;                                                                                                // | || [B.2.1] STF_MRK ||
  *out_crc = st->crc;                                                                                                // | || [B.2.1] STF_WR  ||
  return OMNI_CRC_PROCEED;                                                                                         // ==| || [B.2.1] STF_OK  ||
}                                                                                                                    // | || [B.2.1] END_STF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} T4 Meet-Lattice, Policy Validation & 1x Resolver Core | Z=0 POLICY ]--------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Implements T4 meet-lattice, CPI<->SI maps, 0x02C7..0x02CC cfg checks & single-pass resolver.        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps HALT (-2) dominant over ROLLBACK (-1) and guarantees zero mutation of caller sinks on fault.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 maps T4 lattice; B.3.2 validates cfg cards & resolves provenance in one core routine.         | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Lattice & Twin-Rail (CPI- <-> -SI) Converters ]-------------------------------------------- | || [B.3.1] T4_MAP  ||
/** @brief T4 meet-lattice returning minimum severity (HALT < ROLLBACK < AWAIT < PROCEED). */                        // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_t4_meet(                                              // | || [B.3.1] FN_MT1  ||
    enum omnicode_crc_status a, enum omnicode_crc_status b) OMNI_NOEXCEPT {                                          // | || [B.3.1] FN_MT2  ||
  if ((a <= OMNI_CRC_HALT) || (b <= OMNI_CRC_HALT)) {                                                                // | || [B.3.1] MT_HLT  ||
    return OMNI_CRC_HALT;                                                                                            // | || [B.3.1] MT_HR   ||
  }                                                                                                                  // | || [B.3.1] MT_HE   ||
  if ((a <= OMNI_CRC_ROLLBACK) || (b <= OMNI_CRC_ROLLBACK)) {                                                        // | || [B.3.1] MT_RBK  ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_RE   ||
  if ((a <= OMNI_CRC_AWAIT) || (b <= OMNI_CRC_AWAIT)) {                                                              // | || [B.3.1] MT_AWT  ||
    return OMNI_CRC_AWAIT;                                                                                           // | || [B.3.1] MT_AR   ||
  }                                                                                                                  // | || [B.3.1] MT_AE   ||
  return OMNI_CRC_PROCEED;                                                                                         // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Project CPI- perceptual rail (+1/0/-1/-2) onto -SI execution rail (+1/0/-1/-2). */                        // | || [B.3.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_cpi_to_si(                                            // | || [B.3.1] FN_C2S  ||
    enum omnicode_crc_cpi_signal sig) OMNI_NOEXCEPT {                                                                // | || [B.3.1] ARG_C2S ||
  if (sig == OMNI_CRC_CPI_CLEAR) { return OMNI_CRC_PROCEED; }                                                        // | || [B.3.1] C2S_P1  ||
  if (sig == OMNI_CRC_CPI_CATCH) { return OMNI_CRC_AWAIT; }                                                          // | || [B.3.1] C2S_0   ||
  if (sig == OMNI_CRC_CPI_THROW) { return OMNI_CRC_ROLLBACK; }                                                       // | || [B.3.1] C2S_N1  ||
  return OMNI_CRC_HALT;                                                                                            // ==| || [B.3.1] C2S_NL  ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
/** @brief Project -SI execution rail (+1/0/-1/-2) onto CPI- perceptual rail (+1/0/-1/-2). */                        // | || [B.3.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_crc_cpi_signal omni_crc_si_to_cpi(                                        // | || [B.3.1] FN_S2C  ||
    enum omnicode_crc_status st) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] ARG_S2C ||
  if (st == OMNI_CRC_PROCEED) { return OMNI_CRC_CPI_CLEAR; }                                                         // | || [B.3.1] S2C_P1  ||
  if (st == OMNI_CRC_AWAIT) { return OMNI_CRC_CPI_CATCH; }                                                           // | || [B.3.1] S2C_0   ||
  if (st == OMNI_CRC_ROLLBACK) { return OMNI_CRC_CPI_THROW; }                                                        // | || [B.3.1] S2C_N1  ||
  return OMNI_CRC_CPI_TRIP;                                                                                        // ==| || [B.3.1] S2C_NL  ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
/** @brief Project ground status onto Macro CPI- rail (downgrading injected builds to CATCH). */                     // | || [B.3.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_crc_cpi_signal omni_crc_macro_from_ground(                                // | || [B.3.1] FN_MFG  ||
    enum omnicode_crc_status s_ground) OMNI_NOEXCEPT {                                                               // | || [B.3.1] ARG_MFG ||
  if ((s_ground == OMNI_CRC_PROCEED) && (OMNI_CRC_CFG_INJECTED > 0)) {                                               // | || [B.3.1] MFG_INJ ||
    return OMNI_CRC_CPI_CATCH;                                                                                       // | || [B.3.1] MFG_CAT ||
  }                                                                                                                  // | || [B.3.1] MFG_EIF ||
  return omni_crc_si_to_cpi(s_ground);                                                                             // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: Policy Card Validator (0x02C7..0x02CC) & Single-Pass Provenance Resolver ]------------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate an 8B CRC policy card strictly across all 6 Leaf 1 error branches. */                            // | || [B.3.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_validate_cfg(                                         // | || [B.3.2] FN_VAL  ||
    const omnicode_crc_cfg_t *cfg) OMNI_NOEXCEPT {                                                                   // | || [B.3.2] ARG_VAL ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] V_NUL   ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.3.2] V_NRB   ||
  }                                                                                                                  // | || [B.3.2] V_ENL   ||
  if ((cfg->interface_rev == OMNI_CRC_VOID_REV0) || (cfg->interface_rev == OMNI_CRC_VOID_REV16)                      // | || [B.3.2] V_VD1   ||
      || (cfg->reserved_pad == (uint8_t)OMNI_CODE_TRIT_NULL_SENTINEL)) {                                             // | || [B.3.2] V_VD2   ||
    return OMNI_CRC_HALT;                                                                                            // | || [B.3.2] V_H02C7 ||
  }                                                                                                                  // | || [B.3.2] V_EVD   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_CRC_MODE_NULL_LOCK) != (uint8_t)OMNI_CRC_MODE_NULL_LOCK) {                     // | || [B.3.2] V_NLK   ||
    return OMNI_CRC_HALT;                                                                                            // | || [B.3.2] V_H02C8 ||
  }                                                                                                                  // | || [B.3.2] V_ENK   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_CRC_INTERFACE_REV)                                                       // | || [B.3.2] V_ST1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_CRC_MODE_ALL) || (cfg->reserved_pad != 0U)) {                               // | || [B.3.2] V_ST2   ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.3.2] V_R02C9 ||
  }                                                                                                                  // | || [B.3.2] V_EST   ||
  if ((cfg->max_span_bytes < (uint32_t)OMNI_CRC_SPAN_MIN_ABS)                                                        // | || [B.3.2] V_SP1   ||
      || (cfg->max_span_bytes > (uint32_t)OMNI_CRC_SPAN_MAX_ABS)) {                                                  // | || [B.3.2] V_SP2   ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.3.2] V_R02CA ||
  }                                                                                                                  // | || [B.3.2] V_ESP   ||
  if ((cfg->mode_mask != (uint8_t)OMNI_CRC_MODE_ALL)                                                                 // | || [B.3.2] V_NRW   ||
      || (cfg->max_span_bytes < (uint32_t)OMNI_CRC_SPAN_DEFAULT_ABS)) {                                              // | || [B.3.2] V_NRW2  ||
    return OMNI_CRC_AWAIT;                                                                                           // | || [B.3.2] V_A02CC ||
  }                                                                                                                  // | || [B.3.2] V_ENW   ||
  return OMNI_CRC_PROCEED;                                                                                         // ==| || [B.3.2] V_OK    ||
}                                                                                                                    // | || [B.3.2] END_VAL ||
/** @brief Single-pass Leaf 1 policy & 2-bit provenance resolver (zero mutation on fault). */                        // | || [B.3.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_resolve_cfg_from(                                     // | || [B.3.2] FN_RSF1 ||
    const omnicode_crc_cfg_t *cfg,                                                                                   // | || [B.3.2] FN_RSF2 ||
    omnicode_crc_source_t caller_src,                                                                                // | || [B.3.2] FN_RSF3 ||
    omnicode_crc_cfg_t *OMNI_RESTRICT out_cfg,                                                                       // | || [B.3.2] FN_RSF4 ||
    omnicode_crc_source_t *OMNI_RESTRICT out_src                                                                     // | || [B.3.2] FN_RSF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RSF6 ||
  const bool injected = (OMNI_CRC_CFG_INJECTED > 0);                                                                 // | || [B.3.2] R_INJ   ||
  omnicode_crc_cfg_t eff = OMNI_CRC_DEFAULT_CFG;                                                                     // | || [B.3.2] R_EFF   ||
  omnicode_crc_source_t src = injected ? OMNI_CRC_SRC_CONFIG : OMNI_CRC_SRC_FALLBACK;                                // | || [B.3.2] R_SRC   ||
  enum omnicode_crc_status st = OMNI_CRC_AWAIT;                                                                      // | || [B.3.2] R_ST    ||
  if (!omni_crc_source_is_valid(caller_src)) {                                                                       // | || [B.3.2] R_BSRC  ||
    return OMNI_CRC_ROLLBACK;                                                                                        // | || [B.3.2] R_BRBK  ||
  }                                                                                                                  // | || [B.3.2] R_EBS   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.2] R_HAS   ||
    eff = *cfg;                                                                                                      // | || [B.3.2] R_CPY   ||
    src = omni_crc_source_is_fallback(caller_src) ? OMNI_CRC_SRC_DATA : caller_src;                                  // | || [B.3.2] R_CSRC  ||
    st = omni_crc_validate_cfg(&eff);                                                                                // | || [B.3.2] R_VAL   ||
    if ((st == OMNI_CRC_PROCEED) && (src != OMNI_CRC_SRC_DATA)) {                                                    // | || [B.3.2] R_HOLD  ||
      st = OMNI_CRC_AWAIT;                                                                                           // | || [B.3.2] R_AWT   ||
    }                                                                                                                // | || [B.3.2] R_EHLD  ||
  } else {                                                                                                           // | || [B.3.2] R_ELSE  ||
    st = omni_crc_validate_cfg(&eff);                                                                                // | || [B.3.2] R_DVAL  ||
    if (st == OMNI_CRC_PROCEED) {                                                                                    // | || [B.3.2] R_DHLD  ||
      st = OMNI_CRC_AWAIT;                                                                                           // | || [B.3.2] R_DAWT  ||
    }                                                                                                                // | || [B.3.2] R_EDH   ||
  }                                                                                                                  // | || [B.3.2] R_EHAS  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] R_NUL   ||
    return omni_crc_t4_meet(st, OMNI_CRC_ROLLBACK);                                                                  // | || [B.3.2] R_NRB   ||
  }                                                                                                                  // | || [B.3.2] R_ENL   ||
  if (st < OMNI_CRC_AWAIT) {                                                                                         // | || [B.3.2] R_FLT   ||
    return st;                                                                                                       // | || [B.3.2] R_FRET  ||
  }                                                                                                                  // | || [B.3.2] R_EFLT  ||
  *out_cfg = eff;                                                                                                    // | || [B.3.2] R_WCF   ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.3.2] R_WSR   ||
  return st;                                                                                                       // ==| || [B.3.2] R_RET   ||
}                                                                                                                    // | || [B.3.2] END_RSF ||
/** @brief Resolve Leaf 1 policy card with default SRC_DATA provenance on caller overrides. */                       // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_resolve_cfg(                                          // | || [B.3.2] FN_RS1  ||
    const omnicode_crc_cfg_t *cfg,                                                                                   // | || [B.3.2] FN_RS2  ||
    omnicode_crc_cfg_t *OMNI_RESTRICT out_cfg,                                                                       // | || [B.3.2] FN_RS3  ||
    omnicode_crc_source_t *OMNI_RESTRICT out_src                                                                     // | || [B.3.2] FN_RS4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RS5  ||
  return omni_crc_resolve_cfg_from(cfg, OMNI_CRC_SRC_DATA, out_cfg, out_src);                                      // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Verifies read-only boot tables, disk blocks & Seal V2 pods using compact 64-byte       : || [B.4] HUMAN     ||
// ||   :   checksum tables without altering caller buffers or touching heap memory.                                    : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline IEEE 802.3 & Castagnoli CRC-32C engine with 64B nibble LUTs,: || [B.4] ENGINE    ||
// ||   :   non-mutating zeroed-field checks, 16B lifecycle state & 1x resolver aligned 1:1 to 0x02C7..0x02CC.          : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 1 CRC 4x4 Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2D Leaf 1 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static POD/mask/rev calipers + 1 tripwire + live sec1_always_pass(bool).   | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : "123456789" IEEE/Castagnoli vectors, synthetic "IBI SYST" UEFI & 0x02C7..CC.  | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate & zero-mutation canary verification.         | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x03 check for seal.h/fs, 4-Signal Quad & DAR_MAP table.        | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Macro CPI- clarity over fnv.h (0x01), audit_verdict() & VALID+SOUND summary.  | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=11, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Upstream Check) | Z=0 VERIFY ]-----------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 16B state, 8B cfg, 20B Flight Card, Rev 5, mode/baton 0x03 & live Leaf 0 fnv.h readiness.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any struct padding, bit-width skew, or upstream fnv.h drift at compile time before link.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 10 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.              | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 10 calipers & fnv.h 0x01 ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT upstream fail. | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_CRC_INTERFACE_REV == 5U, crc_rev5, "Leaf 1 CRC must lock Rev 5");                            // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_crc_state_t) == OMNI_CRC_STATE_BYTES, crc_st16, "crc 16 B");                      // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_crc_cfg_t) == OMNI_CRC_CFG_BYTES, crc_cfg8, "crc 8 B");                           // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA_04A  ||
    sizeof(omnicode_crc_flight_card_t) == OMNI_CRC_FLIGHT_CARD_BYTES, crc_fc20, "crc fc 20 B");                      // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_CRC_MODE_ALL == 0x0FU, crc_m0f, "crc mode mask must be 0x0F");                               // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_CRC_MODE_NULL_LOCK == 0x08U, crc_nlk, "crc NULL_LOCK must be 0x08");                         // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_CRC_BATON_BIT == 0x02U, crc_b02, "crc baton bit must be 0x02");                              // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_CRC_CUMULATIVE_MASK == 0x03U, crc_c03, "crc cumulative mask must be 0x03");                  // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_CRC_SRC_CONFIG_DATA == 3, crc_src3, "crc provenance CONFIG_DATA must be 3");                 // | || [A.1.1] SA_09   ||
OMNI_STATIC_ASSERT(OMNI_CRC_NIBBLE_LUT_LEN == 16U, crc_l16, "crc nibble LUT must be 16 entries");                    // | || [A.1.1] SA_10   ||
OMNI_TRIPWIRE(OMNI_FNV_CUMULATIVE_MASK == OMNI_CRC_UPSTREAM_FNV_MASK, crc_up_fnv, "fnv 0x01 req");                   // | || [A.1.1] TRP_11  ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
/** @brief Live Section 1 probe confirming Leaf 1 default cfg, bounds & Leaf 0 fnv.h readiness. */                   // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_sec1_always_pass(                                     // | || [A.1.2] FN_S1   ||
    bool allow_injected_proceed) OMNI_NOEXCEPT {                                                                     // | || [A.1.2] ARG_S1  ||
  const omnicode_crc_cfg_t d = OMNI_CRC_DEFAULT_CFG;                                                                 // | || [A.1.2] S1_CFG  ||
  const enum omnicode_crc_status vst = omni_crc_validate_cfg(&d);                                                    // | || [A.1.2] S1_VAL  ||
  const bool injected = (OMNI_CRC_CFG_INJECTED > 0);                                                                 // | || [A.1.2] S1_INJ  ||
  const bool up_ok = ((uint32_t)OMNI_FNV_SEALED != 0U)                                                               // | || [A.1.2] S1_UP1  ||
      && ((uint32_t)OMNI_FNV_CUMULATIVE_MASK == (uint32_t)OMNI_CRC_UPSTREAM_FNV_MASK);                               // | || [A.1.2] S1_UP2  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_CRC_HALT);                                                                          // | || [A.1.2] S1_TRP  ||
  if (vst < OMNI_CRC_AWAIT) { return vst; }                                                                          // | || [A.1.2] S1_FLT  ||
  if ((injected && !allow_injected_proceed) || (vst == OMNI_CRC_AWAIT)) {                                            // | || [A.1.2] S1_REQ  ||
    return OMNI_CRC_AWAIT;                                                                                           // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_EREQ ||
  return OMNI_CRC_PROCEED;                                                                                         // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Check Vectors, UEFI & Fault Bench) | Z=0 VALIDATE ]-----------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs "123456789" IEEE/Castagnoli, synthetic "IBI SYST" UEFI check, streaming & 0x02C7..CC traps.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves exact polynomials, non-mutating UEFI check, double-finalize reject & zero-mutation sinks.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Stack-only self-audit testing every positive vector and every negative branch in 1 pass.            | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED vectors & UEFI pass | 0:AWAIT held | -1:ROLLBACK fault | NULL:HALT poly/sink drift.         | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live IEEE/Castagnoli Vector, UEFI Zeroed-Field & Fault-Injection Probe ]--------------------------- | || [A.2.1] LIVE_S2 ||
/** @brief Live Section 2 self-audit verifying CRC-32/32C vectors, UEFI check & fault traps. */                      // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_sec2_never_fail(void) OMNI_NOEXCEPT {                 // | || [A.2.1] FN_S2   ||
  const uint8_t s_chk[9] = {'1', '2', '3', '4', '5', '6', '7', '8', '9'};                                            // | || [A.2.1] V_CHK   ||
  uint8_t uefi[24] = {'I', 'B', 'I', ' ', 'S', 'Y', 'S', 'T', 0U, 0U, 0x02U, 0U,                                     // | || [A.2.1] UEF_H1  ||
      24U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U, 0U};                                                              // | || [A.2.1] UEF_H2  ||
  omnicode_crc_state_t st;                                                                                           // | || [A.2.1] ST_VAR  ||
  omnicode_crc_cfg_t probe = OMNI_CRC_FALLBACK_CFG;                                                                  // | || [A.2.1] PRB_CF  ||
  omnicode_crc_cfg_t sink = {OMNI_CRC_CANARY_TAG, OMNI_CRC_STALE_REV4, 0x0DU, 0U};                                   // | || [A.2.1] SNK_CF  ||
  const uint32_t sp_min = (uint32_t)OMNI_CRC_SPAN_MIN_ABS;                                                           // | || [A.2.1] SP_MIN  ||
  omnicode_crc_source_t *const no_src = (omnicode_crc_source_t *)OMNI_NULL;                                          // | || [A.2.1] NO_SRC  ||
  omnicode_crc_cfg_t *const no_cfg = (omnicode_crc_cfg_t *)OMNI_NULL;                                                // | || [A.2.1] NO_CFG  ||
  uint32_t c_out = 0U;                                                                                               // | || [A.2.1] C_OUT   ||
  uint32_t u_crc = 0U;                                                                                               // | || [A.2.1] U_CRC   ||
  bool vec_ok = false;                                                                                               // | || [A.2.1] VEC_OK  ||
  bool uef_ok = false;                                                                                               // | || [A.2.1] UEF_OK  ||
  bool flt_ok = false;                                                                                               // | || [A.2.1] FLT_OK  ||
  vec_ok = (omni_crc32_ieee(OMNI_NULL, 0U) == 0U)                                                                    // | || [A.2.1] CHK_IE0 ||
      && (omni_crc32_ieee(s_chk, sizeof(s_chk)) == OMNI_CRC32_IEEE_CHECK_123456789)                                  // | || [A.2.1] CHK_IE9 ||
      && (omni_crc32c(OMNI_NULL, 0U) == 0U)                                                                          // | || [A.2.1] CHK_CS0 ||
      && (omni_crc32c(s_chk, sizeof(s_chk)) == OMNI_CRC32C_CAST_CHECK_123456789)                                     // | || [A.2.1] CHK_CS9 ||
      && (omni_crc_state_init(&st, OMNI_CRC_VAR_CASTAGNOLI) == OMNI_CRC_PROCEED)                                     // | || [A.2.1] ST_1    ||
      && (omni_crc_state_update(&st, s_chk, 4U, sp_min) == OMNI_CRC_PROCEED)                                         // | || [A.2.1] ST_2    ||
      && (omni_crc_state_update(&st, s_chk + 4U, 5U, sp_min) == OMNI_CRC_PROCEED)                                    // | || [A.2.1] ST_3    ||
      && (omni_crc_state_finalize(&st, &c_out) == OMNI_CRC_PROCEED)                                                  // | || [A.2.1] ST_4    ||
      && (c_out == OMNI_CRC32C_CAST_CHECK_123456789) && (st.bytes_fed == 9U)                                         // | || [A.2.1] ST_5    ||
      && (omni_crc_state_update(&st, s_chk, 1U, sp_min) == OMNI_CRC_ROLLBACK)                                        // | || [A.2.1] ST_6    ||
      && (omni_crc_state_finalize(&st, &c_out) == OMNI_CRC_ROLLBACK);                                                // | || [A.2.1] ST_7    ||
  u_crc = omni_crc32_ieee(uefi, sizeof(uefi));                                                                       // | || [A.2.1] U_CLC   ||
  omni_store_le32_unaligned(uefi + 16U, u_crc);                                                                      // | || [A.2.1] U_STR   ||
  uef_ok = (omni_crc32_verify_uefi_header(uefi, sizeof(uefi), 16U) == OMNI_CRC_PROCEED)                              // | || [A.2.1] U_OK1   ||
      && (omni_load_le32_unaligned(uefi + 16U) == u_crc)                                                             // | || [A.2.1] U_NMUT  ||
      && (omni_crc32_verify_zeroed_field(uefi, sizeof(uefi), 21U, u_crc) == OMNI_CRC_ROLLBACK);                      // | || [A.2.1] U_OOB   ||
  uefi[0] ^= 0x01U;                                                                                                  // | || [A.2.1] U_FLIP  ||
  uef_ok = uef_ok && (omni_crc32_verify_uefi_header(uefi, sizeof(uefi), 16U) == OMNI_CRC_ROLLBACK);                  // | || [A.2.1] U_BAD   ||
  {                                                                                                                  // | || [A.2.1] VFS_OPN ||
    uint32_t c_zf = 0U;                                                                                              // | || [A.2.1] VFS_ZF  ||
    uint32_t c_hp = 0U;                                                                                              // | || [A.2.1] VFS_HP  ||
    uefi[0] ^= 0x01U;                                                                                                // | || [A.2.1] VFS_RST ||
    uef_ok = uef_ok                                                                                                  // | || [A.2.1] VFS_C0  ||
        && (omni_crc32c_zeroed_field(uefi, sizeof(uefi), 16U, &c_zf) == OMNI_CRC_PROCEED)                            // | || [A.2.1] VFS_C1  ||
        && (omni_crc32c_verify_zeroed_field(uefi, sizeof(uefi), 16U, c_zf) == OMNI_CRC_PROCEED)                      // | || [A.2.1] VFS_C2  ||
        && (omni_crc32c_header_and_payload(s_chk, 4U, s_chk + 4U, 5U, &c_hp) == OMNI_CRC_PROCEED)                    // | || [A.2.1] VFS_C3  ||
        && (c_hp == OMNI_CRC32C_CAST_CHECK_123456789);                                                               // | || [A.2.1] VFS_C4  ||
  }                                                                                                                  // | || [A.2.1] VFS_CLS ||
  probe.interface_rev = OMNI_CRC_VOID_REV0;                                                                          // | || [A.2.1] F_VD0   ||
  flt_ok = (omni_crc_resolve_cfg(&probe, &sink, no_src) == OMNI_CRC_HALT);                                           // | || [A.2.1] F_CHK1  ||
  probe = omni_crc_fallback_cfg();                                                                                   // | || [A.2.1] F_RST1  ||
  probe.mode_mask = OMNI_CRC_POISON_NO_NULL_LOCK;                                                                    // | || [A.2.1] F_NLK   ||
  flt_ok = flt_ok && (omni_crc_resolve_cfg(&probe, &sink, no_src) == OMNI_CRC_HALT)                                  // | || [A.2.1] F_CHK2  ||
      && (omni_crc_resolve_cfg(&probe, no_cfg, no_src) == OMNI_CRC_HALT);                                            // | || [A.2.1] F_HOVN  ||
  probe = omni_crc_fallback_cfg();                                                                                   // | || [A.2.1] F_RST2  ||
  probe.interface_rev = OMNI_CRC_STALE_REV4;                                                                         // | || [A.2.1] F_ST4   ||
  flt_ok = flt_ok && (omni_crc_resolve_cfg(&probe, &sink, no_src) == OMNI_CRC_ROLLBACK);                             // | || [A.2.1] F_CHK3  ||
  probe = omni_crc_fallback_cfg();                                                                                   // | || [A.2.1] F_RST3  ||
  probe.mode_mask = OMNI_CRC_POISON_HIGH_MODE;                                                                       // | || [A.2.1] F_MHI   ||
  flt_ok = flt_ok && (omni_crc_resolve_cfg(&probe, &sink, no_src) == OMNI_CRC_ROLLBACK);                             // | || [A.2.1] F_CHK4  ||
  probe = omni_crc_fallback_cfg();                                                                                   // | || [A.2.1] F_RST4  ||
  probe.max_span_bytes = OMNI_CRC_OOB_SPAN_LOW;                                                                      // | || [A.2.1] F_SLO   ||
  flt_ok = flt_ok && (omni_crc_resolve_cfg(&probe, &sink, no_src) == OMNI_CRC_ROLLBACK);                             // | || [A.2.1] F_CHK5  ||
  probe.max_span_bytes = OMNI_CRC_OOB_SPAN_HIGH;                                                                     // | || [A.2.1] F_SHI   ||
  flt_ok = flt_ok && (omni_crc_resolve_cfg(&probe, &sink, no_src) == OMNI_CRC_ROLLBACK)                              // | || [A.2.1] F_CHK6  ||
      && (sink.max_span_bytes == OMNI_CRC_CANARY_TAG);                                                               // | || [A.2.1] F_CNRY  ||
  probe = omni_crc_fallback_cfg();                                                                                   // | || [A.2.1] F_RST5  ||
  probe.mode_mask = OMNI_CRC_NARROWED_MODE;                                                                          // | || [A.2.1] F_NRW   ||
  flt_ok = flt_ok && (omni_crc_validate_cfg(&probe) == OMNI_CRC_AWAIT);                                              // | || [A.2.1] F_CHK7  ||
  return (vec_ok && uef_ok && flt_ok) ? OMNI_CRC_PROCEED : OMNI_CRC_HALT;                                          // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Quad-state T4 self-audit joining Section 1 & Section 2 via meet (+1/0/-1/-2). */                          // | || [A.2.1] DOC_T4A ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_t4_self_audit(void) OMNI_NOEXCEPT {                   // | || [A.2.1] FN_T4A  ||
  return omni_crc_t4_meet(omni_crc_sec1_always_pass(true), omni_crc_sec2_never_fail());                            // ==| || [A.2.1] T4A_RET ||
}                                                                                                                    // | || [A.2.1] END_T4A ||
/** @brief Boolean Leaf 1 self-audit returning true iff T4 self-audit reaches >= 0:AWAIT. */                         // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_crc_self_audit(void) OMNI_NOEXCEPT {                                          // | || [A.2.1] FN_SA   ||
  return omni_crc_t4_self_audit() >= OMNI_CRC_AWAIT;                                                               // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Triad Gate | Z=0 ASSERTIONS ]----------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Evaluates caller cfg + 2-bit provenance against live Section 2 self-audit in 1 pass.                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates Micro -SI execution control cleanly from Macro CPI- ground clarity without re-resolving.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Single-pass triad_gate_core_ runs 4-Signal Quad gates & passes resolved cfg/src to Flight Card.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 0x0F/span ok | 0:AWAIT fallback/narrow | -1:ROLLBACK bad rev/span | NULL:HALT lock breach.  | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Single-Pass Live Triad Gate Core ]----------------------------------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Single-pass Section 3 live triad gate returning resolved cfg & provenance. */                             // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_triad_gate_core_(                                     // | || [A.3.1] FN_TGC1 ||
    const omnicode_crc_cfg_t *cfg,                                                                                   // | || [A.3.1] FN_TGC2 ||
    omnicode_crc_source_t caller_src,                                                                                // | || [A.3.1] FN_TGC3 ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC4 ||
    omnicode_crc_cfg_t *OMNI_RESTRICT out_res,                                                                       // | || [A.3.1] FN_TGC5 ||
    omnicode_crc_source_t *OMNI_RESTRICT out_src                                                                     // | || [A.3.1] FN_TGC6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC7 ||
  omnicode_crc_cfg_t tmp_cfg = OMNI_CRC_DEFAULT_CFG;                                                                 // | || [A.3.1] TG_CFG  ||
  omnicode_crc_source_t tmp_src = OMNI_CRC_SRC_FALLBACK;                                                             // | || [A.3.1] TG_SRC  ||
  enum omnicode_crc_status rst;                                                                                      // | || [A.3.1] TG_ST   ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_CRC_HALT);                                                                        // | || [A.3.1] TG_TRP  ||
  rst = omni_crc_resolve_cfg_from(cfg, caller_src, &tmp_cfg, &tmp_src);                                              // | || [A.3.1] TG_RES  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_CRC_HALT, OMNI_CRC_HALT);                                                           // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_CRC_ROLLBACK, OMNI_CRC_ROLLBACK);                                                        // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_CRC_PROCEED, OMNI_CRC_PROCEED);                                                          // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_CRC_AWAIT, OMNI_CRC_AWAIT, OMNI_CRC_HALT);                                      // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller CRC policy card. */                                    // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_triad_gate(                                           // | || [A.3.1] FN_TG   ||
    const omnicode_crc_cfg_t *cfg) OMNI_NOEXCEPT {                                                                   // | || [A.3.1] ARG_TG  ||
  return omni_crc_triad_gate_core_(                                                                                  // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_CRC_SRC_DATA, omni_crc_sec2_never_fail() == OMNI_CRC_PROCEED,                                        // | || [A.3.1] TG_DL2  ||
      (omnicode_crc_cfg_t *)OMNI_NULL, (omnicode_crc_source_t *)OMNI_NULL);                                        // ==| || [A.3.1] TG_DL3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x03 baton readiness for seal.h/VaultFS, 4-Signal Quad & DAR_MAP coordinates.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms IEEE & Castagnoli stay distinct over identical bytes before Seal V2 & VaultFS consume them.| || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes IEEE != Castagnoli & 0x03 baton; A.4.2 binds DAR_MAP to integrity.toml 0x02C7..0x02CC. | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x03 & poly separation ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emerge err.  | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton & Dual-Polynomial Separation Probe ]------------------------------------ | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking 0x03 baton & IEEE vs Castagnoli separation. */                         // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_edge_probe(void) OMNI_NOEXCEPT {                      // | || [A.4.1] FN_EDG  ||
  const uint8_t tag[8] = {'O', 'M', 'N', 'I', 'S', 'E', 'A', 'L'};                                                   // | || [A.4.1] E_TAG   ||
  const uint32_t ie = omni_crc32_ieee(tag, sizeof(tag));                                                             // | || [A.4.1] E_IE    ||
  const uint32_t cs = omni_crc32c(tag, sizeof(tag));                                                                 // | || [A.4.1] E_CS    ||
  const bool ok = ((uint32_t)OMNI_CRC_BATON_BIT == 0x02U)                                                            // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_CRC_CUMULATIVE_MASK == 0x03U) && (ie != cs) && (ie != 0U) && (cs != 0U);                    // | || [A.4.1] E_OK2   ||
  return ok ? OMNI_CRC_PROCEED : OMNI_CRC_HALT;                                                                    // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x02C7..0x02CC) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> IEEE/Castagnoli vectors, UEFI & 0x03 baton ok | 0:CATCH -> fallback/narrowed (0x02CC)  | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> CRC/rev skew, OOB field/span, finalized/null (0x02C9..CB) | NULL:TRIP -> 0x02C7..C8    | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=crc.h:O.3..O.4     | res=R20 | code=T0.F2D.CRC.ERR_DISARMED_NULL_LOCK | 0xF3        | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=crc.h:B.1..B.2     | res=R10 | code=T0.F2D.CRC.ERR_VOID_REV_OR_POISON | 0xFF        | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=crc.h:B.3..cfg     | res=R15 | code=T0.F2D.CRC.ERR_CHECKSUM_OR_REV_SKEW | 0xFB      | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=seal.h+vaultfs     | res=R5  | code=T0.F2D.CRC.ERR_SPAN_OR_FIELD_OOB | 0xF9         | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Macro Clarity, Audit Verdict & Proof Sheet | Z=0 PROOF_SHEET ]---------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Macro CPI- clarity over Leaf 0 fnv.h (0x01), audit_verdict() & VALID/SOUND proof sheet. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 Flight Card & downstream seal.h one clean ground-truth verdict over fnv + crc (0x03). | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Checks Leaf 0 fnv.h readiness once (covering Floor 0/2A) and meets all four proof sections cleanly. | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Upstream Readiness Helper, Macro Clarity & Composite Audit Verdict ]------------------------------- | || [A.5.1] PROOF   ||
/** @brief Internal single-check upstream readiness probe (Leaf 0 fnv.h 0x01). */                                    // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_crc_upstreams_ready_(void) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_FNV_SEALED != 0U)                                                                           // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_FNV_CUMULATIVE_MASK == (uint32_t)OMNI_CRC_UPSTREAM_FNV_MASK)                                // | || [A.5.1] UPR_2   ||
      && omni_fnv_is_ready();                                                                                      // ==| || [A.5.1] UPR_3   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & Leaf 0 fnv.h (0x01). */                               // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_crc_cpi_signal                                                            // | || [A.5.1] RET_MAC ||
omni_crc_macro_clarity(void) OMNI_NOEXCEPT {                                                                         // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_crc_upstreams_ready_();                                                                    // | || [A.5.1] MAC_UP  ||
  enum omnicode_crc_status s24;                                                                                      // | || [A.5.1] MAC_24  ||
  enum omnicode_crc_status s_ground;                                                                                 // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_CRC_CPI_TRIP);                                                                      // | || [A.5.1] MAC_TRP ||
  s24 = omni_crc_t4_meet(omni_crc_sec2_never_fail(), omni_crc_edge_probe());                                         // | || [A.5.1] MAC_C1  ||
  s_ground = omni_crc_t4_meet(omni_crc_sec1_always_pass(true), s24);                                                 // | || [A.5.1] MAC_CGN ||
  return omni_crc_macro_from_ground(s_ground);                                                                     // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 CRC proof sections & Twin-Rail ground via T4 meet-lattice. */                               // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_audit_verdict(                                        // | || [A.5.1] FN_VRD  ||
    const omnicode_crc_cfg_t *cfg) OMNI_NOEXCEPT {                                                                   // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_crc_upstreams_ready_();                                                                    // | || [A.5.1] VRD_UP  ||
  const enum omnicode_crc_status s1 = OMNI_CATCH_OR(                                                                 // | || [A.5.1] RUN_S1A ||
      up_ok, omni_crc_sec1_always_pass(true), OMNI_CRC_HALT);                                                        // | || [A.5.1] RUN_S1B ||
  const enum omnicode_crc_status s2 = omni_crc_sec2_never_fail();                                                    // | || [A.5.1] RUN_S2  ||
  const enum omnicode_crc_status s3 = omni_crc_triad_gate_core_(                                                     // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_CRC_SRC_DATA, s2 == OMNI_CRC_PROCEED,                                                                // | || [A.5.1] RUN_S3B ||
      (omnicode_crc_cfg_t *)OMNI_NULL, (omnicode_crc_source_t *)OMNI_NULL);                                          // | || [A.5.1] RUN_S3C ||
  const enum omnicode_crc_status s4 = omni_crc_edge_probe();                                                         // | || [A.5.1] RUN_S4  ||
  const enum omnicode_crc_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                      // | || [A.5.1] VRD_M1  ||
      up_ok, omni_crc_macro_from_ground(omni_crc_t4_meet(s1, omni_crc_t4_meet(s2, s4))),                             // | || [A.5.1] VRD_M2  ||
      OMNI_CRC_CPI_TRIP);                                                                                            // | || [A.5.1] VRD_M3  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_crc_t4_meet(omni_crc_cpi_to_si(macro_cpi), s3), OMNI_CRC_HALT);                                  // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms IEEE CRC-32, Castagnoli CRC-32C & UEFI header verification match standard     : || [A.6] HUMAN     ||
// ||   :   check values and trap corrupt data before seal.h or VaultFS trust them.                                     : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 1 4x4 bench pinning 10 static calipers, 1 OMNI_TRIPWIRE,      : || [A.6] ENGINE    ||
// ||   :   "123456789" IEEE/Castagnoli parity, non-mutating UEFI check, 0x02C7..0x02CC traps & fnv.h 0x01 gate.        : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 closing port (0x03 baton -> seal.h).       | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect CRC Execution & 20B Flight Card | Z=0 EXECUTION ]------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready().  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x03 passes forward only after IEEE/Castagnoli vectors, UEFI check & fnv.h clear.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & exports omni_crc_is_ready().               | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 1 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_flight_card_resolved_(                                // | || [C.1.1] FN_FCR1 ||
    const omnicode_crc_cfg_t *cfg,                                                                                   // | || [C.1.1] FN_FCR2 ||
    omnicode_crc_source_t caller_src,                                                                                // | || [C.1.1] FN_FCR2S||
    omnicode_crc_cfg_t *OMNI_RESTRICT out_res,                                                                       // | || [C.1.1] FN_FCR3 ||
    omnicode_crc_source_t *OMNI_RESTRICT out_src,                                                                    // | || [C.1.1] FN_FCR4 ||
    omnicode_crc_flight_card_t *OMNI_RESTRICT out_card                                                               // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_crc_cfg_t res_cfg = OMNI_CRC_DEFAULT_CFG;                                                                 // | || [C.1.1] RES_CF  ||
  omnicode_crc_source_t res_src = OMNI_CRC_SRC_FALLBACK;                                                             // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_crc_upstreams_ready_();                                                                    // | || [C.1.1] UP_OK   ||
  const enum omnicode_crc_status s1 = OMNI_CATCH_OR(                                                                 // | || [C.1.1] RUN_S1A ||
      up_ok, omni_crc_sec1_always_pass(true), OMNI_CRC_HALT);                                                        // | || [C.1.1] RUN_S1B ||
  const enum omnicode_crc_status s2 = omni_crc_sec2_never_fail();                                                    // | || [C.1.1] RUN_S2  ||
  const enum omnicode_crc_status s3 = omni_crc_triad_gate_core_(                                                     // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_CRC_PROCEED, &res_cfg, &res_src);                                                  // | || [C.1.1] RUN_S3B ||
  const enum omnicode_crc_status s4 = omni_crc_edge_probe();                                                         // | || [C.1.1] RUN_S4  ||
  const enum omnicode_crc_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                      // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_crc_macro_from_ground(omni_crc_t4_meet(s1, omni_crc_t4_meet(s2, s4))),                             // | || [C.1.1] RUN_MC2 ||
      OMNI_CRC_CPI_TRIP);                                                                                            // | || [C.1.1] RUN_MC3 ||
  const enum omnicode_crc_status final_st = OMNI_CATCH_OR(                                                           // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_crc_t4_meet(omni_crc_cpi_to_si(macro_cpi), s3), OMNI_CRC_HALT);                                    // | || [C.1.1] TWIN_M2 ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_crc_t4_meet(final_st, OMNI_CRC_ROLLBACK);                                                            // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_CRC_AWAIT)) {                                                                       // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_CRC_CUMULATIVE_MASK;                                                                  // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_CRC_INTERFACE_REV;                                                        // | || [C.1.1] ST_REV  ||
  out_card->max_span_bytes = res_cfg.max_span_bytes;                                                                 // | || [C.1.1] ST_SPN  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_CRC_UPSTREAM_FNV_MASK;                                                     // | || [C.1.1] ST_UPM  ||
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
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_flight_card_from(                                     // | || [C.1.1] FN_FCF1 ||
    const omnicode_crc_cfg_t *cfg,                                                                                   // | || [C.1.1] FN_FCF2 ||
    omnicode_crc_source_t caller_src,                                                                                // | || [C.1.1] FN_FCF3 ||
    omnicode_crc_flight_card_t *OMNI_RESTRICT out_card                                                               // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_crc_flight_card_resolved_(cfg, caller_src,                                                             // | || [C.1.1] FCF_DL1 ||
      (omnicode_crc_cfg_t *)OMNI_NULL, (omnicode_crc_source_t *)OMNI_NULL, out_card);                              // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 1 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x03 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_flight_card(                                          // | || [C.1.1] FN_FC1  ||
    const omnicode_crc_cfg_t *cfg,                                                                                   // | || [C.1.1] FN_FC2  ||
    omnicode_crc_flight_card_t *OMNI_RESTRICT out_card                                                               // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_crc_flight_card_from(cfg, OMNI_CRC_SRC_DATA, out_card);                                              // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_execute_from(                                         // | || [C.1.1] FN_EF1  ||
    const omnicode_crc_cfg_t *cfg,                                                                                   // | || [C.1.1] FN_EF2  ||
    omnicode_crc_source_t caller_src,                                                                                // | || [C.1.1] FN_EF2S ||
    omnicode_crc_cfg_t *OMNI_RESTRICT out_cfg,                                                                       // | || [C.1.1] FN_EF3  ||
    omnicode_crc_source_t *OMNI_RESTRICT out_src,                                                                    // | || [C.1.1] FN_EF4  ||
    omnicode_crc_flight_card_t *OMNI_RESTRICT out_card                                                               // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_crc_flight_card_t card;                                                                                   // | || [C.1.1] EX_CRD  ||
  omnicode_crc_cfg_t res_cfg = OMNI_CRC_DEFAULT_CFG;                                                                 // | || [C.1.1] EX_RCF  ||
  omnicode_crc_source_t res_src = OMNI_CRC_SRC_FALLBACK;                                                             // | || [C.1.1] EX_RSR  ||
  const enum omnicode_crc_status card_st =                                                                           // | || [C.1.1] EX_BL1  ||
      omni_crc_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                    // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_CRC_HALT);                                                  // | || [C.1.1] EX_WHL  ||
    const enum omnicode_crc_status final_st = omni_crc_t4_meet(card_st, OMNI_CRC_ROLLBACK);                          // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_CRC_HALT, OMNI_CRC_ROLLBACK);                               // | || [C.1.1] EX_NM1  ||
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
OMNI_NODISCARD static inline enum omnicode_crc_status omni_crc_execute(                                              // | || [C.1.1] FN_EX1  ||
    const omnicode_crc_cfg_t *cfg,                                                                                   // | || [C.1.1] FN_EX2  ||
    omnicode_crc_cfg_t *OMNI_RESTRICT out_cfg,                                                                       // | || [C.1.1] FN_EX3  ||
    omnicode_crc_source_t *OMNI_RESTRICT out_src,                                                                    // | || [C.1.1] FN_EX4  ||
    omnicode_crc_flight_card_t *OMNI_RESTRICT out_card                                                               // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_crc_execute_from(cfg, OMNI_CRC_SRC_DATA, out_cfg, out_src, out_card);                                // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 1 Flight Card commits baton 0x03 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_crc_is_ready(void) OMNI_NOEXCEPT {                                            // | || [C.1.1] FN_RDY  ||
  const omnicode_crc_cfg_t act_cfg = OMNI_CRC_DEFAULT_CFG;                                                           // | || [C.1.1] RDY_CF  ||
  omnicode_crc_flight_card_t card;                                                                                   // | || [C.1.1] RDY_CD  ||
  const enum omnicode_crc_status st = omni_crc_flight_card(&act_cfg, &card);                                         // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_CRC_AWAIT) && (card.commit_ok != 0U)                                                            // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_CRC_CUMULATIVE_MASK);                                                   // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, IEEE/Castagnoli & fnv.h ok; b=0x03 )        | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback or narrowed mode; b=0x03 )             | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> CRC skew, OOB field, finalized, null )     | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> NULL_LOCK off, void rev or Leaf 0 fnv.h 0x01 breach )      | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives seal.h (0x07), integrity.h, VaultFS & ASM TUs verifiable identity and clean C++ closure.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[seal.h, integrity.h, vaultfs/, uefi_boot]           | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2D Leaf 1 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_CRC_HEADER_ID "omnicode.track0.bedrock.integrity.crc.h"                                                 // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2D Leaf 1 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_CRC_SEALED OMNI_U_CONST(1)                                                                            // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving IEEE CRC-32, Castagnoli CRC-32C & UEFI header      : || [C.5] HUMAN     ||
// ||   :   checks match ground truth before passing baton 0x03 upward to seal.h, integrity.h & VaultFS sectors.        : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Leaf 0 fnv.h (0x01) readiness, exporting HEADER_ID/SEALED and closing extern "C" ahead of integrity/seal.h. : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, IEEE/Castagnoli & fnv.h ok, baton 0x03 out.       : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback or narrowed mode rests cleanly.        : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; CRC/rev skew, OOB field, finalized or null refused.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; NULL_LOCK off, void rev or Leaf 0 fnv.h 0x01 breach locked.      : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Jeremiah 24:6 (open:WEB) [C80.94[0-000]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "For I will set my eyes on them for good, and I will bring them again to this land: and I will build"       : || [C.5] THIRD_TXT ||
// ||   :   "them, and not pull them down; and I will plant them, and not pluck them up."                               : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_INTEGRITY_CRC_H */
