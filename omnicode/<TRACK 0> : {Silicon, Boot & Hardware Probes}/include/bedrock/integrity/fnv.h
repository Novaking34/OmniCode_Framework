// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2D Leaf 0 FNV-1a Hash ABI | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, FNV-1a 32/64 & XOR folds, seams & laws.  | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 0 FNV-1a brief.    | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/integrity/fnv.h                    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.integrity.fnv.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2D Leaf 0 (Non-Cryptographic FNV-1a 32/64 & XOR-Fold Tagging ABI)        | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_integrity_leaf_0                                                         | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Floor 2D Integrity Substrate (Non-Crypto Fast Fingerprint Layer)                | || [M.4] SYSTEM    ||
// || | @role          Compute Deterministic FNV-1a 32/64 Streaming/LE-Word Hashes & 64->32->16 XOR Fold Tags           | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2D Leaf 0 Foundation)                   | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(n) byte-streaming FNV-1a 32/64, O(1) LE word/fold helpers, 16B state + 8B/20B Flight Card PODs | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_fnv1a | asm_safe                                                    | || [EXT] FORMAT    ||
// || | @width_ladder  8b octet -> 32b FNV-1a (0x811C9DC5) -> 64b FNV-1a (0xCBF29CE484222325) -> 32b/16b XOR fold       | || [EXT] LADDER    ||
// || | @envelope      NON-CRYPTO | span [64..1GiB] | MODE=0x08..0x0F | BATON=0x01/0x01 | errors 0x02C1..0x02C6         | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:integrity_fnv subsystems:3 class:c_header floor:2 leaf:0                | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h (bits.h), codes.h | out: integrity/crc.h (0x03), integrity.h (0x07), landmarks/    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Strictly non-cryptographic fast tagger; dogfoods prelude/bits.h LE stores (zero duplication). | || [M.6] INVAR 2   ||
// || |                3. Fail-closed on disarmed NULL_LOCK, void rev, span overflow, null ptr & zero-mutation sinks.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 29:14                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "The king that faithfully judgeth the poor, his throne shall be established for ever."                      : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Genesis 41:42                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Pharaoh took off his signet ring from his hand, and put it on Joseph's hand, and arrayed him in robes of"  : || [Z:-1] LIGHT    ||
// ||   :   "fine linen, and put a gold chain about his neck,"                                                          : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C70.228[++00-]] (Proverbs 29:14) | [C5.22[--+00]] (Genesis 41:42) dual-witness anchor         : || [Z:-1] COORD    ||
// ||   : @principle     Stamp every deterministic FNV-1a tag faithfully with bounded spans and zero silent drift       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:9302a2040b37c1f3ae75af41:2629d5473190752f7d48cb83126261515ae1d19eb2bb2d92      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Computes fast, repeatable fingerprints (FNV-1a 32-bit and 64-bit) for tables, watch  : || [M.8] HUMAN     ||
// ||   :     policies, and boot handoff records without dynamic memory, while clearly marking itself non-cryptographic.: || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2D Leaf 0 (0x01) providing IETF FNV-1a 32/64 streaming,  : || [M.8] ENGINE    ||
// ||   :     LE word updates via prelude/bits.h, XOR folds, 16B state POD, 8B/20B Flight Cards & 0x02C1..0x02C6 traps. : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, FNV-1a 32/64 non-crypto scope, bounded span rails & V2 seal locked; yielding Static X -> Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | FNV-1a Intake, Clamps & PODs      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2D Leaf 0 FNV-1a Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]---------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2D Leaf 0 foundation.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A Intake & Extern-C : Includes bedrock/prelude.h + sentinels/codes.h & opens extern "C".    | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, IETF FNV-1a 32/64 basis/primes, 0x01 baton & fault probes.     | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 2 clamped valves & 16B state + 8B/20B Flight Card PODs.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience FNV-1a model + verified class=c_header intake posture.  | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2D Leaf 0 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across crc.h/seal.h/integrity.h while anchoring clangd to one FNV-1a root.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_INTEGRITY_FNV_H outside !__ASSEMBLER__ for full GAS .S parity.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2D Leaf 0 freestanding FNV-1a 32/64 hash & XOR-fold ABI. */                           // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_INTEGRITY_FNV_H                                                                      // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_INTEGRITY_FNV_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes Intake & Extern-C Guard | Z=0 FIREWALL ]-------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 bedrock/prelude.h (bits.h) and Floor 2A sentinels/codes.h & opens extern "C".         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 0 -> Floor 2A/0) and keeps GAS assembly builds 100% pure.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes both ASM-safe bases before !__ASSEMBLER__ so ASM inherits Rev 5 & 0x01 baton axioms.       | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, FNV-1a 32/64 Constants, Mode & Baton Axioms | Z=0 AXIOMS ]-----------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, IETF FNV-1a 32/64 basis/primes, span clamps, mode bits, 0x01 baton & ground vectors.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across Block 3..5 hash loops, folds, POD calipers & adversarial traps.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 0 constants; O.3.2 mirrors axioms as hoverable enums, 64b consts & probes. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, FNV-1a 32-Bit, Span Clamp, Mode & Baton Pins ]------------------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2D Leaf 0 FNV-1a ABI interface revision pin (Rev 5). */                                   // | || [O.3.1] DOC_REV ||
#define OMNI_FNV_INTERFACE_REV OMNI_U_CONST(5)                                                                     // ==| || [PIN] REV=5     ||
#ifndef OMNI_INTEGRITY_INTERFACE_REV                                                                                 // | || [O.3.1] IRV_IF  ||
/** @brief Canonical Track 0 Floor 2D integrity interface revision pinned to Rev 5 (5). */                           // | || [O.3.1] DOC_IRV ||
#define OMNI_INTEGRITY_INTERFACE_REV OMNI_U_CONST(5)                                                               // ==| || [PIN] IREV=5    ||
#endif /* OMNI_INTEGRITY_INTERFACE_REV */                                                                            // | || [O.3.1] IRV_END ||
#if (OMNI_INTEGRITY_INTERFACE_REV != OMNI_FNV_INTERFACE_REV)                                                         // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_INTEGRITY_INTERFACE_REV diverged from OMNI_FNV_INTERFACE_REV (5)"                                   // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
/** @brief IETF FNV-1a 32-bit offset basis (0x811C9DC5 = 2166136261). */                                             // | || [O.3.1] DOC_B32 ||
#define OMNI_FNV32_OFFSET_BASIS OMNI_U_CONST(0x811C9DC5)                                                           // ==| || [PIN] FNV32_B   ||
/** @brief IETF FNV-1a 32-bit prime (0x01000193 = 16777619). */                                                      // | || [O.3.1] DOC_P32 ||
#define OMNI_FNV32_PRIME OMNI_U_CONST(0x01000193)                                                                  // ==| || [PIN] FNV32_P   ||
/** @brief Immutable minimum span-cap clamp for FNV-1a checked hashing (64 B). */                                    // | || [O.3.1] DOC_SMN ||
#define OMNI_FNV_SPAN_MIN_ABS OMNI_U_CONST(64)                                                                       // | || [PIN] SMN=64    ||
/** @brief Immutable maximum span-cap clamp for FNV-1a checked hashing (1 GiB). */                                   // | || [O.3.1] DOC_SMX ||
#define OMNI_FNV_SPAN_MAX_ABS OMNI_U_CONST(1073741824)                                                               // | || [PIN] SMX=1G    ||
/** @brief Quarantined default FNV-1a single-shot span ceiling (64 MiB). */                                          // | || [O.3.1] DOC_SDF ||
#define OMNI_FNV_SPAN_DEFAULT_ABS OMNI_U_CONST(67108864)                                                             // | || [PIN] SDF=64M   ||
/** @brief Mode lane bit 0: 32-bit FNV-1a streaming & word hashing active (0x01). */                                 // | || [O.3.1] DOC_M0  ||
#define OMNI_FNV_MODE_32 OMNI_U_CONST(0x01)                                                                          // | || [PIN] MODE_32   ||
/** @brief Mode lane bit 1: 64-bit FNV-1a streaming & word hashing active (0x02). */                                 // | || [O.3.1] DOC_M1  ||
#define OMNI_FNV_MODE_64 OMNI_U_CONST(0x02)                                                                          // | || [PIN] MODE_64   ||
/** @brief Mode lane bit 2: 64->32 & 32->16 XOR-fold helpers active (0x04). */                                       // | || [O.3.1] DOC_M2  ||
#define OMNI_FNV_MODE_FOLD OMNI_U_CONST(0x04)                                                                        // | || [PIN] MODE_FLD  ||
/** @brief Mode lane bit 3: mandatory NULL_LOCK & span-cap trap armed (0x08). */                                     // | || [O.3.1] DOC_M3  ||
#define OMNI_FNV_MODE_NULL_LOCK OMNI_U_CONST(0x08)                                                                 // ==| || [PIN] NULL_LCK  ||
/** @brief Full 4-lane Leaf 0 FNV-1a mode mask (0x0F). */                                                            // | || [O.3.1] DOC_MAL ||
#define OMNI_FNV_MODE_ALL OMNI_U_CONST(0x0F)                                                                       // ==| || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_FNV_MODE_ALL (4). */                                             // | || [O.3.1] DOC_MCT ||
#define OMNI_FNV_MODE_COUNT OMNI_U_CONST(4)                                                                          // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_FNV_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                            // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 2A Leaf 0 sentinels/codes.h baton bit (0x01). */                                  // | || [O.3.1] DOC_UP2 ||
#define OMNI_FNV_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                               // | || [PIN] UP_CDS_01 ||
/** @brief Floor 2D Leaf 0 own DAG bit (0x01 = fnv.h). */                                                            // | || [O.3.1] DOC_LBT ||
#define OMNI_FNV_LEAF_BIT OMNI_U_CONST(0x01)                                                                         // | || [PIN] LEAF_01   ||
/** @brief Floor 2D Leaf 0 baton bit handed forward to crc.h, seal.h & integrity.h (0x01). */                        // | || [O.3.1] DOC_BTB ||
#define OMNI_FNV_BATON_BIT OMNI_FNV_LEAF_BIT                                                                       // ==| || [PIN] BATON_01  ||
/** @brief Cumulative Floor 2D mask through Leaf 0 (fnv = 0x01). */                                                  // | || [O.3.1] DOC_CMK ||
#define OMNI_FNV_CUMULATIVE_MASK OMNI_U_CONST(0x01)                                                                // ==| || [PIN] CUMUL_01  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x01). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_FNV_BATON_MASK OMNI_FNV_CUMULATIVE_MASK                                                                 // | || [PIN] BMASK_01  ||
/** @brief Exact ABI byte size of dual-width omnicode_fnv_state_t POD (16 B, 0 pad). */                              // | || [O.3.1] DOC_STB ||
#define OMNI_FNV_STATE_BYTES OMNI_U_CONST(16)                                                                        // | || [PIN] ST_16B    ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_fnv_cfg_t POD (8 B, 0 pad). */                                     // | || [O.3.1] DOC_CFB ||
#define OMNI_FNV_CFG_BYTES OMNI_U_CONST(8)                                                                           // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_fnv_flight_card_t POD (20 B, 0 pad). */                            // | || [O.3.1] DOC_FCB ||
#define OMNI_FNV_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                  // | || [PIN] FC_20B    ||
/** @brief Bit shift (32) used in 64-to-32 XOR folding. */                                                           // | || [O.3.1] DOC_S32 ||
#define OMNI_FNV_FOLD_SHIFT_32 OMNI_U_CONST(32)                                                                      // | || [PIN] SH_32     ||
/** @brief Bit shift (16) used in 32-to-16 XOR folding. */                                                           // | || [O.3.1] DOC_S16 ||
#define OMNI_FNV_FOLD_SHIFT_16 OMNI_U_CONST(16)                                                                      // | || [PIN] SH_16     ||
/** @brief Low 16-bit mask (0xFFFF) used in 32-to-16 XOR folding. */                                                 // | || [O.3.1] DOC_M16 ||
#define OMNI_FNV_MASK_LOW16 OMNI_U_CONST(0xFFFF)                                                                     // | || [PIN] LO_16     ||
/** @brief Byte width of a single octet update (1 B). */                                                             // | || [O.3.1] DOC_W1  ||
#define OMNI_FNV_WORD_U8_BYTES OMNI_U_CONST(1)                                                                       // | || [PIN] W1B       ||
/** @brief Byte width of a little-endian uint16_t word update (2 B). */                                              // | || [O.3.1] DOC_W2  ||
#define OMNI_FNV_WORD_U16_BYTES OMNI_U_CONST(2)                                                                      // | || [PIN] W2B       ||
/** @brief Byte width of a little-endian uint32_t word update (4 B). */                                              // | || [O.3.1] DOC_W4  ||
#define OMNI_FNV_WORD_U32_BYTES OMNI_U_CONST(4)                                                                      // | || [PIN] W4B       ||
/** @brief Byte width of a little-endian uint64_t word update (8 B). */                                              // | || [O.3.1] DOC_W8  ||
#define OMNI_FNV_WORD_U64_BYTES OMNI_U_CONST(8)                                                                      // | || [PIN] W8B       ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 64-Bit Constants, Poison Probes & IETF Vectors (!__ASSEMBLER__) ]--------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2D Leaf 0 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_fnv_axioms {                                                                                           // | || [O.3.2] EN_AX   ||
  OMNI_FNV_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 0 ABI version pin. */                                    // | || [AX] REV=5      ||
  OMNI_FNV_AXIOM_STATE_BYTES = 16,/**< Fixed 16-byte dual-width FNV state POD size. */                               // | || [AX] ST=16      ||
  OMNI_FNV_AXIOM_CFG_BYTES = 8,   /**< Fixed 8-byte Leaf 0 policy POD size. */                                       // | || [AX] CFG=8      ||
  OMNI_FNV_AXIOM_FC_BYTES = 20,   /**< Fixed 20-byte Leaf 0 Flight Card size. */                                     // | || [AX] FC=20      ||
  OMNI_FNV_AXIOM_SPAN_MIN = 64,   /**< Immutable lower span clamp (64 B). */                                         // | || [AX] SMN=64     ||
  OMNI_FNV_AXIOM_BATON = 0x01,    /**< Floor 2D Leaf 0 own baton bit (0x01). */                                      // | || [AX] BATON=0X01 ||
  OMNI_FNV_AXIOM_CUMUL = 0x01     /**< Cumulative Floor 2D mask (0x01). */                                           // | || [AX] CUMUL=0X01 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief IETF FNV-1a 64-bit offset basis (0xCBF29CE484222325). */                                                  // | || [O.3.2] DOC_B64 ||
#define OMNI_FNV64_OFFSET_BASIS ((uint64_t)0xCBF29CE484222325ULL)                                                  // ==| || [PIN] FNV64_B   ||
/** @brief IETF FNV-1a 64-bit prime (0x00000100000001B3 = 1099511628211). */                                         // | || [O.3.2] DOC_P64 ||
#define OMNI_FNV64_PRIME ((uint64_t)0x00000100000001B3ULL)                                                         // ==| || [PIN] FNV64_P   ||
/** @brief Low 32-bit mask (0xFFFFFFFF) used in 64-to-32 XOR folding. */                                             // | || [O.3.2] DOC_M32 ||
#define OMNI_FNV_MASK_LOW32 ((uint64_t)0xFFFFFFFFULL)                                                                // | || [PIN] LO_32     ||
/** @brief Void 16-bit revision poison sentinel (0xFFFF) tripping NULL:HALT (0x02C1). */                             // | || [O.3.2] DOC_V16 ||
#define OMNI_FNV_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                         // | || [PIN] VOID_16   ||
/** @brief Void zero revision probe (0) tripping NULL:HALT (0x02C1). */                                              // | || [O.3.2] DOC_V0  ||
#define OMNI_FNV_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                               // | || [PIN] VOID_0    ||
/** @brief Stale Rev 4 probe verifying -1:ROLLBACK on revision skew (0x02C3). */                                     // | || [O.3.2] DOC_ST4 ||
#define OMNI_FNV_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                              // | || [PIN] STALE_R4  ||
/** @brief Disarmed NULL_LOCK mode mask (0x07) proving fail-closed NULL:HALT (0x02C2). */                            // | || [O.3.2] DOC_BNL ||
#define OMNI_FNV_POISON_NO_NULL_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                   // | || [PIN] NO_NL_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits (0x02C3). */                             // | || [O.3.2] DOC_BMH ||
#define OMNI_FNV_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                      // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = 32|64|NULL_LOCK) -> 0:AWAIT (0x02C6). */                                 // | || [O.3.2] DOC_NRW ||
#define OMNI_FNV_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                         // | || [PIN] NRW_0B    ||
/** @brief Undersized span probe (32 < 64) proving -1:ROLLBACK (0x02C4). */                                          // | || [O.3.2] DOC_SLO ||
#define OMNI_FNV_OOB_SPAN_LOW ((uint32_t)OMNI_U_CONST(32))                                                           // | || [PIN] OOB_32    ||
/** @brief Oversized span probe (1GiB + 1) proving -1:ROLLBACK (0x02C4). */                                          // | || [O.3.2] DOC_SHI ||
#define OMNI_FNV_OOB_SPAN_HIGH ((uint32_t)0x40000001UL)                                                              // | || [PIN] OOB_HI    ||
/** @brief Canary sentinel tag (0xFA015EEDUL) proving zero mutation on faulted sinks. */                             // | || [O.3.2] DOC_CNY ||
#define OMNI_FNV_CANARY_TAG ((uint32_t)0xFA015EEDUL)                                                                 // | || [PIN] CANARY    ||
/** @brief Canonical IETF FNV-1a 32-bit digest of "a" (0xE40C292C). */                                               // | || [O.3.2] DOC_V1  ||
#define OMNI_FNV_VEC32_A ((uint32_t)0xE40C292CUL)                                                                    // | || [PIN] V32_A     ||
/** @brief Canonical IETF FNV-1a 32-bit digest of "foobar" (0xBF9CF968). */                                          // | || [O.3.2] DOC_V2  ||
#define OMNI_FNV_VEC32_FOOBAR ((uint32_t)0xBF9CF968UL)                                                               // | || [PIN] V32_FOO   ||
/** @brief Canonical IETF FNV-1a 64-bit digest of "a" (0xAF63DC4C8601EC8C). */                                       // | || [O.3.2] DOC_V3  ||
#define OMNI_FNV_VEC64_A ((uint64_t)0xAF63DC4C8601EC8CULL)                                                           // | || [PIN] V64_A     ||
/** @brief Canonical IETF FNV-1a 64-bit digest of "foobar" (0x85944171F73967E8). */                                  // | || [O.3.2] DOC_V4  ||
#define OMNI_FNV_VEC64_FOOBAR ((uint64_t)0x85944171F73967E8ULL)                                                      // | || [PIN] V64_FOO   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, FNV-1a Policy Clamps & 16B/8B/20B Twin-Rail PODs | Z=0 FALLBACK ]-------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 2 Leaf 0 valves & defines 16B state + 8B/20B Flight Card PODs.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask & max_span_bytes tunable inside O.3 walls with 100% C/Rust ABI parity.              | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps mode/span; O.4.3 emits enums, state POD & 8B/20B cards.           | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 0 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_FNV_HAS_GEN_CONFIG 1                                                                                    // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_FNV_HAS_GEN_CONFIG                                                                                      // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_FNV_HAS_GEN_CONFIG 0                                                                                    // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2D Leaf 0 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_FNV_HAS_GEN_CONFIG                                                          // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_FNV_DEF_MODE_MASK) && defined(OMNI_FNV_DEF_MODE_HEX)                                               // | || [O.4.1] BR_HEX  ||
/** @brief Bridge generated bedrock_config.gen.h OMNI_FNV_DEF_MODE_HEX to mode mask valve. */                        // | || [O.4.1] DOC_BHX ||
#define OMNI_FNV_DEF_MODE_MASK OMNI_FNV_DEF_MODE_HEX                                                                 // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if !defined(OMNI_FNV_DEF_MODE_MASK) && defined(OMNI_FNV_DEF_MODE)                                                   // | || [O.4.1] BR_MOD  ||
/** @brief Bridge CLI short-form OMNI_FNV_DEF_MODE into DEF_MODE_MASK valve. */                                      // | || [O.4.1] DOC_BRM ||
#define OMNI_FNV_DEF_MODE_MASK OMNI_FNV_DEF_MODE                                                                     // | || [O.4.1] SET_BRM ||
#endif                                                                                                               // | || [O.4.1] END_BRM ||
#if (OMNI_FNV_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                               // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_FNV_CFG_INJECTED 1                                                                                      // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_FNV_DEF_MODE_MASK) || defined(OMNI_FNV_MAX_SPAN_BYTES)                                            // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or MAX_SPAN_BYTES override was set. */                   // | || [O.4.1] DOC_IN2 ||
#define OMNI_FNV_CFG_INJECTED 1                                                                                      // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 FNV-1a fallback defaults apply. */                     // | || [O.4.1] DOC_IN0 ||
#define OMNI_FNV_CFG_INJECTED 0                                                                                      // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined FNV-1a Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------------ | || [O.4.2] CLAMPS  ||
#ifndef OMNI_FNV_DEF_MODE_MASK                                                                                       // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 0 mode mask (default 0x0F; bit 3 NULL_LOCK mandatory). */                        // | || [O.4.2] DOC_MOD ||
#define OMNI_FNV_DEF_MODE_MASK OMNI_FNV_MODE_ALL                                                                     // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_FNV_DEF_MODE_MASK */                                                                                  // | || [O.4.2] END_MOD ||
#ifndef OMNI_FNV_MAX_SPAN_BYTES                                                                                      // | || [O.4.2] IF_SPN  ||
/** @brief Quarantined max single-shot checked byte span (default 64 MiB, clamped [64..1GiB]). */                    // | || [O.4.2] DOC_SPN ||
#define OMNI_FNV_MAX_SPAN_BYTES OMNI_FNV_SPAN_DEFAULT_ABS                                                            // | || [DFLT] SPN=64M  ||
#endif /* OMNI_FNV_MAX_SPAN_BYTES */                                                                                 // | || [O.4.2] END_SPN ||
#if (OMNI_FNV_DEF_MODE_MASK > OMNI_FNV_MODE_ALL)                                                                     // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_FNV_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                                // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_FNV_DEF_MODE_MASK & OMNI_FNV_MODE_NULL_LOCK) != OMNI_FNV_MODE_NULL_LOCK)                                  // | || [O.4.2] CLM_NLK ||
#error "O.4 OMNI_FNV_DEF_MODE_MASK disarmed mandatory bit 3 OMNI_FNV_MODE_NULL_LOCK (0x08)"                          // | || [O.4.2] ERR_NLK ||
#endif                                                                                                               // | || [O.4.2] END_CNL ||
#if (OMNI_FNV_MAX_SPAN_BYTES < OMNI_FNV_SPAN_MIN_ABS)                                                                // | || [O.4.2] CLM_SLO ||
#error "O.4 OMNI_FNV_MAX_SPAN_BYTES fell below O.3 floor (64 B)"                                                     // | || [O.4.2] ERR_SLO ||
#endif                                                                                                               // | || [O.4.2] END_CSL ||
#if (OMNI_FNV_MAX_SPAN_BYTES > OMNI_FNV_SPAN_MAX_ABS)                                                                // | || [O.4.2] CLM_SHI ||
#error "O.4 OMNI_FNV_MAX_SPAN_BYTES exceeded O.3 ceiling (1 GiB)"                                                    // | || [O.4.2] ERR_SHI ||
#endif                                                                                                               // | || [O.4.2] END_CSH ||
// || | ---[ O.4.3: Twin-Rail Enums, 16B FNV State POD, 8B/20B Flight Card & Provenance Helpers ]---------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_fnv_source {                                                                                   // | || [O.4.3] SRC_ENM ||
  OMNI_FNV_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                      // | || [O.4.3] SRC_FLB ||
  OMNI_FNV_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                                  // | || [O.4.3] SRC_CFG ||
  OMNI_FNV_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                       // | || [O.4.3] SRC_DAT ||
  OMNI_FNV_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                      // | || [O.4.3] SRC_CFD ||
} omnicode_fnv_source_t;                                                                                             // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI status for Floor 2D Leaf 0 FNV-1a resolution & checks (+1/0/-1/-2). */                     // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_fnv_status {                                                                                   // | || [O.4.3] ST_ENUM ||
  OMNI_FNV_PROCEED = 1,   /**< +1:PROCEED: full 0x0F mode, valid span & Rev 5 verified. */                           // | || [+1] PROCEED    ||
  OMNI_FNV_AWAIT = 0,     /**< 0:AWAIT: fallback or narrowed mode holding calmly (0x02C6). */                        // | || [0] AWAIT       ||
  OMNI_FNV_ROLLBACK = -1, /**< -1:ROLLBACK: stale rev, OOB span, bad mode or null sink. */                           // | || [-1] ROLLBACK   ||
  OMNI_FNV_HALT = -2      /**< NULL:HALT (-2): disarmed NULL_LOCK, void rev or upstream breach. */                   // | || [NULL] HALT     ||
} omnicode_fnv_status_t;                                                                                             // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_fnv_cpi_signal {                                                                               // | || [O.4.3] CPI_ENM ||
  OMNI_FNV_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Floor 2D Leaf 0 FNV-1a ground clear. */                       // | || [+1] CPI_CLEAR  ||
  OMNI_FNV_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected config or narrowed lanes. */                     // | || [0] CPI_CATCH   ||
  OMNI_FNV_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on span/rev/null violation. */                     // | || [-1] CPI_THROW  ||
  OMNI_FNV_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on void/NULL_LOCK breach. */                    // | || [NULL] CPI_TRIP ||
} omnicode_fnv_cpi_signal_t;                                                                                         // | || [O.4.3] CPI_END ||
/** @brief Stack-only 16B dual-width FNV-1a streaming accumulator (8B align, 0 pad). */                              // | || [O.4.3] DOC_STT ||
typedef struct omnicode_fnv_state {                                                                                  // | || [O.4.3] STT_STR ||
  uint64_t hash64;    /**< Running 64-bit FNV-1a state (bytes 0..7). */                                              // | || [POD] HASH64    ||
  uint32_t hash32;    /**< Running 32-bit FNV-1a state (bytes 8..11). */                                             // | || [POD] HASH32    ||
  uint32_t bytes_fed; /**< Total octets streamed so far (bytes 12..15). */                                           // | || [POD] BYTES_FED ||
} omnicode_fnv_state_t;                                                                                            // ==| || [POD] END_STT   ||
/** @brief Stack-only 8B POD Leaf 0 FNV-1a policy card (4B align, 0 pad, #[repr(C)] ready). */                       // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_fnv_cfg {                                                                                    // | || [O.4.3] CFG_STR ||
  uint32_t max_span_bytes; /**< Checked byte cap clamped [64..1GiB] (bytes 0..3). */                                 // | || [POD] MAX_SPAN  ||
  uint16_t interface_rev;  /**< Interface rev pinned to Rev 5 (bytes 4..5). */                                       // | || [POD] REV       ||
  uint8_t mode_mask;       /**< Active 4-lane mask in 0x08..0x0F (byte 6). */                                        // | || [POD] MODE_MSK  ||
  uint8_t reserved_pad;    /**< Zero-initialized ABI pad byte (byte 7). */                                           // | || [POD] PAD_ZERO  ||
} omnicode_fnv_cfg_t;                                                                                              // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 0 FNV-1a posture & 0x01 baton. */                            // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_fnv_flight_card {                                                                            // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;  /**< Interface rev (Rev 5, bytes 0..3). */                                                // | || [FC] INTF_REV   ||
  uint32_t max_span_bytes; /**< Resolved span ceiling (bytes 4..7). */                                               // | || [FC] MAX_SPAN   ||
  uint8_t mode_mask;       /**< Resolved active mode mask (0x08..0x0F, byte 8). */                                   // | || [FC] MODE_MASK  ||
  uint8_t upstream_mask;   /**< Verified upstream codes baton (0x01, byte 9). */                                     // | || [FC] UPS_MASK   ||
  uint8_t source;          /**< Provenance tag (0..3, byte 10). */                                                   // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Commit latch (1=pass/rest, 0=refused, byte 11). */                                   // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;      /**< Block 4 A.1 caliper & upstream verdict (byte 12). */                                 // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;    /**< Block 4 A.2 IETF vector & fault verdict (byte 13). */                                // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;       /**< Block 4 A.3 live 4-Signal Quad verdict (byte 14). */                                 // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 emergence verdict (byte 15). */                                          // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;        /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                                  // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI control state (+1/0/-1/-2, byte 17). */                                    // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Composite gate meet(macro, micro) (byte 18). */                                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Cumulative Floor 2D baton (0x01, byte 19). */                                        // | || [FC] BATON_MSK  ||
} omnicode_fnv_flight_card_t;                                                                                      // ==| || [FC] END_FC     ||
/** @brief Internal compiled-default field aliases avoiding backslash continuations. */                              // | || [O.4.3] DOC_DAL ||
#define OMNI_FNV_DFLT_SPN ((uint32_t)OMNI_FNV_MAX_SPAN_BYTES)                                                        // | || [O.4.3] D_SPN   ||
#define OMNI_FNV_DFLT_REV ((uint16_t)OMNI_FNV_INTERFACE_REV)                                                         // | || [O.4.3] D_REV   ||
#define OMNI_FNV_DFLT_MOD ((uint8_t)OMNI_FNV_DEF_MODE_MASK)                                                          // | || [O.4.3] D_MOD   ||
#define OMNI_FNV_DFLT_PAD ((uint8_t)0U)                                                                              // | || [O.4.3] D_PAD   ||
#define OMNI_FNV_DFLT_HI OMNI_FNV_DFLT_SPN, OMNI_FNV_DFLT_REV                                                        // | || [O.4.3] D_HI    ||
#define OMNI_FNV_DFLT_LO OMNI_FNV_DFLT_MOD, OMNI_FNV_DFLT_PAD                                                        // | || [O.4.3] D_LO    ||
/** @brief Compiled active Leaf 0 FNV-1a policy card initializer (O.4.1/O.4.2). */                                   // | || [O.4.3] DOC_INI ||
#define OMNI_FNV_DEFAULT_CFG {OMNI_FNV_DFLT_HI, OMNI_FNV_DFLT_LO}                                                    // | || [O.4.3] DFLT_CF ||
/** @brief Baseline survival fallback field aliases pinned directly to O.3 rails. */                                 // | || [O.4.3] DOC_FBL ||
#define OMNI_FNV_FB_SPN ((uint32_t)OMNI_FNV_SPAN_DEFAULT_ABS)                                                        // | || [O.4.3] FB_SPN  ||
#define OMNI_FNV_FB_MOD ((uint8_t)OMNI_FNV_MODE_ALL)                                                                 // | || [O.4.3] FB_MOD  ||
#define OMNI_FNV_FB_HI OMNI_FNV_FB_SPN, OMNI_FNV_DFLT_REV                                                            // | || [O.4.3] FB_HI   ||
#define OMNI_FNV_FB_LO OMNI_FNV_FB_MOD, OMNI_FNV_DFLT_PAD                                                            // | || [O.4.3] FB_LO   ||
/** @brief Pure baseline survival fallback FNV-1a POD initializer (O.3 defaults). */                                 // | || [O.4.3] DOC_FBC ||
#define OMNI_FNV_FALLBACK_CFG {OMNI_FNV_FB_HI, OMNI_FNV_FB_LO}                                                       // | || [O.4.3] FLBK_CF ||
/** @brief Return compiled active 8B Floor 2D Leaf 0 FNV-1a policy card. */                                          // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_fnv_cfg_t omni_fnv_default_cfg(void) OMNI_NOEXCEPT {                           // | || [O.4.3] FN_DCF  ||
  const omnicode_fnv_cfg_t c = OMNI_FNV_DEFAULT_CFG;                                                                 // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return pure baseline 8B survival fallback FNV-1a policy card. */                                          // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_fnv_cfg_t omni_fnv_fallback_cfg(void) OMNI_NOEXCEPT {                          // | || [O.4.3] FN_FCF  ||
  const omnicode_fnv_cfg_t c = OMNI_FNV_FALLBACK_CFG;                                                                // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_fnv_source_is_valid(                                                          // | || [O.4.3] FN_SV   ||
    omnicode_fnv_source_t src) OMNI_NOEXCEPT {                                                                       // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_FNV_SRC_CONFIG_DATA;                                              // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_fnv_source_is_fallback(                                                       // | || [O.4.3] FN_SF   ||
    omnicode_fnv_source_t src) OMNI_NOEXCEPT {                                                                       // | || [O.4.3] ARG_SF  ||
  return src == OMNI_FNV_SRC_FALLBACK;                                                                             // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_fnv_source_has_config(                                                        // | || [O.4.3] FN_SC   ||
    omnicode_fnv_source_t src) OMNI_NOEXCEPT {                                                                       // | || [O.4.3] ARG_SC  ||
  return omni_fnv_source_is_valid(src)                                                                               // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_FNV_SRC_CONFIG) != 0U);                                          // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_fnv_source_has_data(                                                          // | || [O.4.3] FN_SD   ||
    omnicode_fnv_source_t src) OMNI_NOEXCEPT {                                                                       // | || [O.4.3] ARG_SD  ||
  return omni_fnv_source_is_valid(src)                                                                               // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_FNV_SRC_DATA) != 0U);                                            // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: FNV-1a works like a fast stamp press: every byte XORs in and multiplies by a fixed     : || [O.5] HUMAN     ||
// ||   :   prime so matching inputs produce matching tags, while never pretending to replace cryptographic SHA-256.    : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Locks IETF FNV-1a 32/64 basis/primes, [64..1GiB] span bounds, mandatory : || [O.5] ENGINE    ||
// ||   :   0x08 NULL_LOCK, 16B dual-width state & 8B/20B Flight Card PODs in pure C99..C++23/ASM freestanding headers. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Floor 0/2A intake, FNV-1a constants, clamped span rails & 16B/8B/20B PODs locked; yielding to Block 3 Body.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | FNV-1a 32/64, Folds & T4 Policy           | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] FNV-1a 32/64 & Words | [B.2] State, Checked & Folds | [B.3] T4 & Policy | [B.4] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header           : Pure header-only freestanding FNV-1a engine (zero heap, zero libc, ASM-safe).   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   FNV Core   : IETF FNV-1a 32/64 init, byte update, single-shot & LE u32/u64 word feeding.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> State/Fold : 16B dual-width accumulator, span-checked API & 64->32 / 32->16 XOR folding.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy  : Meet-lattice, CPI<->SI map, 0x02C1..0x02C6 cfg validator & 1x resolver core.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY   : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] IETF FNV-1a 32/64 Streaming, Single-Shot & LE Word Helpers | Z=0 CORE ]-----------------------+ || [B.1] FNV_CORE  ||
// || | DOC: WHAT - Provides FNV-1a 32/64 init, streaming update, single-shot & endian-independent LE word hashing.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives Watchman, FlightRecorder & Landmarks OMNI05LM deterministic hashes across big/little CPUs.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - XOR-then-multiply per octet; LE word helpers dogfood prelude/bits.h omni_store_le{32,64}_unaligned. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: 32-Bit FNV-1a Streaming, Single-Shot & Little-Endian Word Feeders ]-------------------------------- | || [B.1.1] FNV32   ||
/** @brief Return canonical IETF FNV-1a 32-bit initial offset basis (0x811C9DC5). */                                 // | || [B.1.1] DOC_I32 ||
OMNI_NODISCARD static inline uint32_t omni_fnv1a32_init(void) OMNI_NOEXCEPT {                                        // | || [B.1.1] FN_I32  ||
  return (uint32_t)OMNI_FNV32_OFFSET_BASIS;                                                                        // ==| || [B.1.1] RET_I32 ||
}                                                                                                                    // | || [B.1.1] END_I32 ||
/** @brief Feed arbitrary byte slice into running 32-bit FNV-1a state (null/zero-len safe). */                       // | || [B.1.1] DOC_U32 ||
OMNI_NODISCARD static inline uint32_t omni_fnv1a32_update(                                                           // | || [B.1.1] FN_U32A ||
    uint32_t hash, const void *data, size_t len) OMNI_NOEXCEPT {                                                     // | || [B.1.1] FN_U32B ||
  const uint8_t *p = (const uint8_t *)data;                                                                          // | || [B.1.1] U32_PTR ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] U32_IDX ||
  if ((p == OMNI_NULL) || (len == 0U)) {                                                                             // | || [B.1.1] U32_NUL ||
    return hash;                                                                                                     // | || [B.1.1] U32_NOP ||
  }                                                                                                                  // | || [B.1.1] U32_ENL ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.1.1] U32_LP  ||
    hash ^= (uint32_t)p[i];                                                                                          // | || [B.1.1] U32_XOR ||
    hash *= (uint32_t)OMNI_FNV32_PRIME;                                                                              // | || [B.1.1] U32_MUL ||
  }                                                                                                                  // | || [B.1.1] U32_ELP ||
  return hash;                                                                                                     // ==| || [B.1.1] U32_RET ||
}                                                                                                                    // | || [B.1.1] END_U32 ||
/** @brief Compute single-shot 32-bit FNV-1a hash over a byte slice. */                                              // | || [B.1.1] DOC_B32 ||
OMNI_NODISCARD static inline uint32_t omni_fnv1a32_bytes(                                                            // | || [B.1.1] FN_B32  ||
    const void *data, size_t len) OMNI_NOEXCEPT {                                                                    // | || [B.1.1] ARG_B32 ||
  return omni_fnv1a32_update(omni_fnv1a32_init(), data, len);                                                      // ==| || [B.1.1] RET_B32 ||
}                                                                                                                    // | || [B.1.1] END_B32 ||
/** @brief Feed one octet into 32-bit FNV-1a state. */                                                               // | || [B.1.1] DOC_W08 ||
OMNI_NODISCARD static inline uint32_t omni_fnv1a32_u8(uint32_t hash, uint8_t v) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_W08  ||
  return omni_fnv1a32_update(hash, &v, (size_t)OMNI_FNV_WORD_U8_BYTES);                                            // ==| || [B.1.1] W08_RET ||
}                                                                                                                    // | || [B.1.1] END_W08 ||
/** @brief Feed a uint16_t in portable little-endian byte order into 32-bit FNV-1a state. */                         // | || [B.1.1] DOC_W16 ||
OMNI_NODISCARD static inline uint32_t omni_fnv1a32_u16_le(uint32_t hash, uint16_t v) OMNI_NOEXCEPT {                 // | || [B.1.1] FN_W16  ||
  uint8_t le[OMNI_FNV_WORD_U16_BYTES];                                                                               // | || [B.1.1] W16_BUF ||
  omni_store_le16_unaligned(le, v);                                                                                  // | || [B.1.1] W16_STR ||
  return omni_fnv1a32_update(hash, le, sizeof(le));                                                                // ==| || [B.1.1] W16_RET ||
}                                                                                                                    // | || [B.1.1] END_W16 ||
/** @brief Feed a uint32_t in portable little-endian byte order into 32-bit FNV-1a state. */                         // | || [B.1.1] DOC_W32 ||
OMNI_NODISCARD static inline uint32_t omni_fnv1a32_u32_le(uint32_t hash, uint32_t v) OMNI_NOEXCEPT {                 // | || [B.1.1] FN_W32  ||
  uint8_t le[OMNI_FNV_WORD_U32_BYTES];                                                                               // | || [B.1.1] W32_BUF ||
  omni_store_le32_unaligned(le, v);                                                                                  // | || [B.1.1] W32_STR ||
  return omni_fnv1a32_update(hash, le, sizeof(le));                                                                // ==| || [B.1.1] W32_RET ||
}                                                                                                                    // | || [B.1.1] END_W32 ||
/** @brief Feed a uint64_t in portable little-endian byte order into 32-bit FNV-1a state. */                         // | || [B.1.1] DOC_W64 ||
OMNI_NODISCARD static inline uint32_t omni_fnv1a32_u64_le(uint32_t hash, uint64_t v) OMNI_NOEXCEPT {                 // | || [B.1.1] FN_W64  ||
  uint8_t le[OMNI_FNV_WORD_U64_BYTES];                                                                               // | || [B.1.1] W64_BUF ||
  omni_store_le64_unaligned(le, v);                                                                                  // | || [B.1.1] W64_STR ||
  return omni_fnv1a32_update(hash, le, sizeof(le));                                                                // ==| || [B.1.1] W64_RET ||
}                                                                                                                    // | || [B.1.1] END_W64 ||
// || | ---[ B.1.2: 64-Bit FNV-1a Streaming, Single-Shot & Little-Endian Word Feeders ]-------------------------------- | || [B.1.2] FNV64   ||
/** @brief Return canonical IETF FNV-1a 64-bit initial offset basis (0xCBF29CE484222325). */                         // | || [B.1.2] DOC_I64 ||
OMNI_NODISCARD static inline uint64_t omni_fnv1a64_init(void) OMNI_NOEXCEPT {                                        // | || [B.1.2] FN_I64  ||
  return OMNI_FNV64_OFFSET_BASIS;                                                                                  // ==| || [B.1.2] RET_I64 ||
}                                                                                                                    // | || [B.1.2] END_I64 ||
/** @brief Feed arbitrary byte slice into running 64-bit FNV-1a state (null/zero-len safe). */                       // | || [B.1.2] DOC_U64 ||
OMNI_NODISCARD static inline uint64_t omni_fnv1a64_update(                                                           // | || [B.1.2] FN_U64A ||
    uint64_t hash, const void *data, size_t len) OMNI_NOEXCEPT {                                                     // | || [B.1.2] FN_U64B ||
  const uint8_t *p = (const uint8_t *)data;                                                                          // | || [B.1.2] U64_PTR ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] U64_IDX ||
  if ((p == OMNI_NULL) || (len == 0U)) {                                                                             // | || [B.1.2] U64_NUL ||
    return hash;                                                                                                     // | || [B.1.2] U64_NOP ||
  }                                                                                                                  // | || [B.1.2] U64_ENL ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.1.2] U64_LP  ||
    hash ^= (uint64_t)p[i];                                                                                          // | || [B.1.2] U64_XOR ||
    hash *= OMNI_FNV64_PRIME;                                                                                        // | || [B.1.2] U64_MUL ||
  }                                                                                                                  // | || [B.1.2] U64_ELP ||
  return hash;                                                                                                     // ==| || [B.1.2] U64_RET ||
}                                                                                                                    // | || [B.1.2] END_U64 ||
/** @brief Compute single-shot 64-bit FNV-1a hash over a byte slice. */                                              // | || [B.1.2] DOC_B64 ||
OMNI_NODISCARD static inline uint64_t omni_fnv1a64_bytes(                                                            // | || [B.1.2] FN_B64  ||
    const void *data, size_t len) OMNI_NOEXCEPT {                                                                    // | || [B.1.2] ARG_B64 ||
  return omni_fnv1a64_update(omni_fnv1a64_init(), data, len);                                                      // ==| || [B.1.2] RET_B64 ||
}                                                                                                                    // | || [B.1.2] END_B64 ||
/** @brief Feed one octet into 64-bit FNV-1a state. */                                                               // | || [B.1.2] DOC_L08 ||
OMNI_NODISCARD static inline uint64_t omni_fnv1a64_u8(uint64_t hash, uint8_t v) OMNI_NOEXCEPT {                      // | || [B.1.2] FN_L08  ||
  return omni_fnv1a64_update(hash, &v, (size_t)OMNI_FNV_WORD_U8_BYTES);                                            // ==| || [B.1.2] L08_RET ||
}                                                                                                                    // | || [B.1.2] END_L08 ||
/** @brief Feed a uint16_t in portable little-endian byte order into 64-bit FNV-1a state. */                         // | || [B.1.2] DOC_L16 ||
OMNI_NODISCARD static inline uint64_t omni_fnv1a64_u16_le(uint64_t hash, uint16_t v) OMNI_NOEXCEPT {                 // | || [B.1.2] FN_L16  ||
  uint8_t le[OMNI_FNV_WORD_U16_BYTES];                                                                               // | || [B.1.2] L16_BUF ||
  omni_store_le16_unaligned(le, v);                                                                                  // | || [B.1.2] L16_STR ||
  return omni_fnv1a64_update(hash, le, sizeof(le));                                                                // ==| || [B.1.2] L16_RET ||
}                                                                                                                    // | || [B.1.2] END_L16 ||
/** @brief Feed a uint32_t in portable little-endian byte order into 64-bit FNV-1a state. */                         // | || [B.1.2] DOC_L32 ||
OMNI_NODISCARD static inline uint64_t omni_fnv1a64_u32_le(uint64_t hash, uint32_t v) OMNI_NOEXCEPT {                 // | || [B.1.2] FN_L32  ||
  uint8_t le[OMNI_FNV_WORD_U32_BYTES];                                                                               // | || [B.1.2] L32_BUF ||
  omni_store_le32_unaligned(le, v);                                                                                  // | || [B.1.2] L32_STR ||
  return omni_fnv1a64_update(hash, le, sizeof(le));                                                                // ==| || [B.1.2] L32_RET ||
}                                                                                                                    // | || [B.1.2] END_L32 ||
/** @brief Feed a uint64_t in portable little-endian byte order into 64-bit FNV-1a state. */                         // | || [B.1.2] DOC_L64 ||
OMNI_NODISCARD static inline uint64_t omni_fnv1a64_u64_le(uint64_t hash, uint64_t v) OMNI_NOEXCEPT {                 // | || [B.1.2] FN_L64  ||
  uint8_t le[OMNI_FNV_WORD_U64_BYTES];                                                                               // | || [B.1.2] L64_BUF ||
  omni_store_le64_unaligned(le, v);                                                                                  // | || [B.1.2] L64_STR ||
  return omni_fnv1a64_update(hash, le, sizeof(le));                                                                // ==| || [B.1.2] L64_RET ||
}                                                                                                                    // | || [B.1.2] END_L64 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Dual-Width 16B State, Span-Checked Hash & XOR Folding | Z=0 STATE_FOLD ]--------------------+ || [B.2] STATE     ||
// || | DOC: WHAT - Manages 16B dual-width FNV state, span-bounded checked hashing & 64->32 / 32->16 XOR folds.         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces [64..1GiB] bounds & zero-mutation fault sinks (0x02C4/0x02C5) while folding tags cleanly.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 folds bits O(1); B.2.2 validates pointers/spans before mutating state or caller output sinks. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: 64->32 and 32->16 XOR-Fold Compression Helpers ]--------------------------------------------------- | || [B.2.1] FOLDS   ||
/** @brief XOR-fold a 64-bit FNV-1a hash down to 32 bits ((h >> 32) ^ (h & 0xFFFFFFFF)). */                          // | || [B.2.1] DOC_F32 ||
OMNI_NODISCARD static inline uint32_t omni_fnv_fold64_to_32(uint64_t hash64) OMNI_NOEXCEPT {                         // | || [B.2.1] FN_F32  ||
  return (uint32_t)((hash64 >> OMNI_FNV_FOLD_SHIFT_32) ^ (hash64 & OMNI_FNV_MASK_LOW32));                          // ==| || [B.2.1] RET_F32 ||
}                                                                                                                    // | || [B.2.1] END_F32 ||
/** @brief XOR-fold a 32-bit FNV-1a hash down to 16 bits ((h >> 16) ^ (h & 0xFFFF)). */                              // | || [B.2.1] DOC_F16 ||
OMNI_NODISCARD static inline uint16_t omni_fnv_fold32_to_16(uint32_t hash32) OMNI_NOEXCEPT {                         // | || [B.2.1] FN_F16  ||
  const uint32_t folded = (hash32 >> OMNI_FNV_FOLD_SHIFT_16) ^ hash32;                                               // | || [B.2.1] F16_TMP ||
  return (uint16_t)(folded & (uint32_t)OMNI_FNV_MASK_LOW16);                                                       // ==| || [B.2.1] RET_F16 ||
}                                                                                                                    // | || [B.2.1] END_F16 ||
// || | ---[ B.2.2: 16B Dual-Width State Lifecycle & Span-Bounded Checked Hash APIs ]---------------------------------- | || [B.2.2] CHECKED ||
/** @brief Initialize 16B dual-width FNV-1a accumulator (returns -1:ROLLBACK on null sink). */                       // | || [B.2.2] DOC_STI ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_state_init(                                           // | || [B.2.2] FN_STI  ||
    omnicode_fnv_state_t *st) OMNI_NOEXCEPT {                                                                        // | || [B.2.2] ARG_STI ||
  if (st == OMNI_NULL) {                                                                                             // | || [B.2.2] STI_NUL ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] STI_RBK ||
  }                                                                                                                  // | || [B.2.2] STI_ENL ||
  st->hash64 = OMNI_FNV64_OFFSET_BASIS;                                                                              // | || [B.2.2] STI_H64 ||
  st->hash32 = (uint32_t)OMNI_FNV32_OFFSET_BASIS;                                                                    // | || [B.2.2] STI_H32 ||
  st->bytes_fed = 0U;                                                                                                // | || [B.2.2] STI_LEN ||
  return OMNI_FNV_PROCEED;                                                                                         // ==| || [B.2.2] STI_OK  ||
}                                                                                                                    // | || [B.2.2] END_STI ||
/** @brief Stream a bounded byte slice into both 32-bit & 64-bit FNV-1a lanes (0x02C4/0x02C5). */                    // | || [B.2.2] DOC_STU ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_state_update(                                         // | || [B.2.2] FN_STU1 ||
    omnicode_fnv_state_t *st, const void *data, size_t len, uint32_t max_span) OMNI_NOEXCEPT {                       // | || [B.2.2] FN_STU2 ||
  uint64_t next_fed = 0U;                                                                                            // | || [B.2.2] STU_NXT ||
  if (st == OMNI_NULL) {                                                                                             // | || [B.2.2] STU_NS  ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] STU_NR1 ||
  }                                                                                                                  // | || [B.2.2] STU_ENS ||
  if ((max_span < (uint32_t)OMNI_FNV_SPAN_MIN_ABS)                                                                   // | || [B.2.2] STU_SP1 ||
      || (max_span > (uint32_t)OMNI_FNV_SPAN_MAX_ABS)) {                                                             // | || [B.2.2] STU_SPN ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] STU_SRB ||
  }                                                                                                                  // | || [B.2.2] STU_ESP ||
  if ((len > 0U) && (data == OMNI_NULL)) {                                                                           // | || [B.2.2] STU_ND  ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] STU_NR2 ||
  }                                                                                                                  // | || [B.2.2] STU_END ||
  if ((omni_add_u64_checked((uint64_t)st->bytes_fed, (uint64_t)len, &next_fed) != OMNI_BITS_PROCEED)                 // | || [B.2.2] STU_OV1 ||
      || (next_fed > (uint64_t)max_span)) {                                                                          // | || [B.2.2] STU_OV2 ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] STU_OVR ||
  }                                                                                                                  // | || [B.2.2] STU_EOV ||
  st->hash32 = omni_fnv1a32_update(st->hash32, data, len);                                                           // | || [B.2.2] STU_H32 ||
  st->hash64 = omni_fnv1a64_update(st->hash64, data, len);                                                           // | || [B.2.2] STU_H64 ||
  st->bytes_fed = (uint32_t)next_fed;                                                                                // | || [B.2.2] STU_CNT ||
  return OMNI_FNV_PROCEED;                                                                                         // ==| || [B.2.2] STU_OK  ||
}                                                                                                                    // | || [B.2.2] END_STU ||
/** @brief Stream one octet into both 32-bit & 64-bit lanes of omnicode_fnv_state_t. */                              // | || [B.2.2] DOC_SU8 ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_state_u8(                                             // | || [B.2.2] FN_SU8A ||
    omnicode_fnv_state_t *st, uint8_t v, uint32_t max_span) OMNI_NOEXCEPT {                                          // | || [B.2.2] FN_SU8B ||
  return omni_fnv_state_update(st, &v, (size_t)OMNI_FNV_WORD_U8_BYTES, max_span);                                  // ==| || [B.2.2] SU8_RET ||
}                                                                                                                    // | || [B.2.2] END_SU8 ||
/** @brief Stream a little-endian uint16_t into both lanes of omnicode_fnv_state_t. */                               // | || [B.2.2] DOC_S16 ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_state_u16_le(                                         // | || [B.2.2] FN_S16A ||
    omnicode_fnv_state_t *st, uint16_t v, uint32_t max_span) OMNI_NOEXCEPT {                                         // | || [B.2.2] FN_S16B ||
  uint8_t le[OMNI_FNV_WORD_U16_BYTES];                                                                               // | || [B.2.2] S16_BUF ||
  omni_store_le16_unaligned(le, v);                                                                                  // | || [B.2.2] S16_STR ||
  return omni_fnv_state_update(st, le, sizeof(le), max_span);                                                      // ==| || [B.2.2] S16_RET ||
}                                                                                                                    // | || [B.2.2] END_S16 ||
/** @brief Stream a little-endian uint32_t into both lanes of omnicode_fnv_state_t. */                               // | || [B.2.2] DOC_S32 ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_state_u32_le(                                         // | || [B.2.2] FN_S32A ||
    omnicode_fnv_state_t *st, uint32_t v, uint32_t max_span) OMNI_NOEXCEPT {                                         // | || [B.2.2] FN_S32B ||
  uint8_t le[OMNI_FNV_WORD_U32_BYTES];                                                                               // | || [B.2.2] S32_BUF ||
  omni_store_le32_unaligned(le, v);                                                                                  // | || [B.2.2] S32_STR ||
  return omni_fnv_state_update(st, le, sizeof(le), max_span);                                                      // ==| || [B.2.2] S32_RET ||
}                                                                                                                    // | || [B.2.2] END_S32 ||
/** @brief Stream a little-endian uint64_t into both lanes of omnicode_fnv_state_t. */                               // | || [B.2.2] DOC_S64 ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_state_u64_le(                                         // | || [B.2.2] FN_S64A ||
    omnicode_fnv_state_t *st, uint64_t v, uint32_t max_span) OMNI_NOEXCEPT {                                         // | || [B.2.2] FN_S64B ||
  uint8_t le[OMNI_FNV_WORD_U64_BYTES];                                                                               // | || [B.2.2] S64_BUF ||
  omni_store_le64_unaligned(le, v);                                                                                  // | || [B.2.2] S64_STR ||
  return omni_fnv_state_update(st, le, sizeof(le), max_span);                                                      // ==| || [B.2.2] S64_RET ||
}                                                                                                                    // | || [B.2.2] END_S64 ||
/** @brief Checked single-shot 32-bit FNV-1a enforcing span bounds & non-null sinks (0x02C4/5). */                   // | || [B.2.2] DOC_C32 ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv1a32_checked(                                          // | || [B.2.2] FN_C32A ||
    const void *data, size_t len, uint32_t max_span, uint32_t *out_hash) OMNI_NOEXCEPT {                             // | || [B.2.2] FN_C32B ||
  if ((out_hash == OMNI_NULL) || ((len > 0U) && (data == OMNI_NULL))) {                                              // | || [B.2.2] C32_NUL ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] C32_NRB ||
  }                                                                                                                  // | || [B.2.2] C32_ENL ||
  if ((max_span < (uint32_t)OMNI_FNV_SPAN_MIN_ABS) || (max_span > (uint32_t)OMNI_FNV_SPAN_MAX_ABS)                   // | || [B.2.2] C32_SP1 ||
      || (len > (size_t)max_span)) {                                                                                 // | || [B.2.2] C32_SP2 ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] C32_SRB ||
  }                                                                                                                  // | || [B.2.2] C32_ESP ||
  *out_hash = omni_fnv1a32_bytes(data, len);                                                                         // | || [B.2.2] C32_WR  ||
  return OMNI_FNV_PROCEED;                                                                                         // ==| || [B.2.2] C32_OK  ||
}                                                                                                                    // | || [B.2.2] END_C32 ||
/** @brief Checked single-shot 64-bit FNV-1a enforcing span bounds & non-null sinks (0x02C4/5). */                   // | || [B.2.2] DOC_C64 ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv1a64_checked(                                          // | || [B.2.2] FN_C64A ||
    const void *data, size_t len, uint32_t max_span, uint64_t *out_hash) OMNI_NOEXCEPT {                             // | || [B.2.2] FN_C64B ||
  if ((out_hash == OMNI_NULL) || ((len > 0U) && (data == OMNI_NULL))) {                                              // | || [B.2.2] C64_NUL ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] C64_NRB ||
  }                                                                                                                  // | || [B.2.2] C64_ENL ||
  if ((max_span < (uint32_t)OMNI_FNV_SPAN_MIN_ABS) || (max_span > (uint32_t)OMNI_FNV_SPAN_MAX_ABS)                   // | || [B.2.2] C64_SP1 ||
      || (len > (size_t)max_span)) {                                                                                 // | || [B.2.2] C64_SP2 ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] C64_SRB ||
  }                                                                                                                  // | || [B.2.2] C64_ESP ||
  *out_hash = omni_fnv1a64_bytes(data, len);                                                                         // | || [B.2.2] C64_WR  ||
  return OMNI_FNV_PROCEED;                                                                                         // ==| || [B.2.2] C64_OK  ||
}                                                                                                                    // | || [B.2.2] END_C64 ||
/** @brief Hash buf[0..total_len-4] with FNV-1a 32 and write trailing LE32 (e.g. 32B @+28). */                       // | || [B.2.2] DOC_T3S ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv1a32_seal_trailing(                                    // | || [B.2.2] FN_T3S1 ||
    void *buf, size_t total_len) OMNI_NOEXCEPT {                                                                     // | || [B.2.2] FN_T3S2 ||
  uint8_t *p = (uint8_t *)buf;                                                                                       // | || [B.2.2] T3S_P   ||
  const size_t w4 = (size_t)OMNI_FNV_WORD_U32_BYTES;                                                                 // | || [B.2.2] T3S_W4  ||
  uint32_t h = 0U;                                                                                                   // | || [B.2.2] T3S_H   ||
  if ((p == OMNI_NULL) || (total_len < w4) || (total_len > (size_t)OMNI_FNV_SPAN_MAX_ABS)) {                         // | || [B.2.2] T3S_CHK ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] T3S_RBK ||
  }                                                                                                                  // | || [B.2.2] T3S_ECK ||
  h = omni_fnv1a32_bytes(p, total_len - w4);                                                                         // | || [B.2.2] T3S_RUN ||
  omni_store_le32_unaligned(p + (total_len - w4), h);                                                                // | || [B.2.2] T3S_STR ||
  return OMNI_FNV_PROCEED;                                                                                         // ==| || [B.2.2] T3S_OK  ||
}                                                                                                                    // | || [B.2.2] END_T3S ||
/** @brief Verify trailing LE32 FNV-1a 32 seal over buf[0..total_len-4] without mutation. */                         // | || [B.2.2] DOC_T3V ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv1a32_verify_trailing(                                  // | || [B.2.2] FN_T3V1 ||
    const void *buf, size_t total_len) OMNI_NOEXCEPT {                                                               // | || [B.2.2] FN_T3V2 ||
  const uint8_t *p = (const uint8_t *)buf;                                                                           // | || [B.2.2] T3V_P   ||
  const size_t w4 = (size_t)OMNI_FNV_WORD_U32_BYTES;                                                                 // | || [B.2.2] T3V_W4  ||
  uint32_t calc = 0U;                                                                                                // | || [B.2.2] T3V_CLC ||
  uint32_t want = 0U;                                                                                                // | || [B.2.2] T3V_WNT ||
  if ((p == OMNI_NULL) || (total_len < w4) || (total_len > (size_t)OMNI_FNV_SPAN_MAX_ABS)) {                         // | || [B.2.2] T3V_CHK ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] T3V_RBK ||
  }                                                                                                                  // | || [B.2.2] T3V_ECK ||
  calc = omni_fnv1a32_bytes(p, total_len - w4);                                                                      // | || [B.2.2] T3V_RUN ||
  want = omni_load_le32_unaligned(p + (total_len - w4));                                                             // | || [B.2.2] T3V_LD  ||
  return (calc == want) ? OMNI_FNV_PROCEED : OMNI_FNV_ROLLBACK;                                                    // ==| || [B.2.2] T3V_RET ||
}                                                                                                                    // | || [B.2.2] END_T3V ||
/** @brief Hash buf[0..total_len-8] with FNV-1a 64 and write trailing LE64 (e.g. 64B @+56). */                       // | || [B.2.2] DOC_T6S ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv1a64_seal_trailing(                                    // | || [B.2.2] FN_T6S1 ||
    void *buf, size_t total_len) OMNI_NOEXCEPT {                                                                     // | || [B.2.2] FN_T6S2 ||
  uint8_t *p = (uint8_t *)buf;                                                                                       // | || [B.2.2] T6S_P   ||
  const size_t w8 = (size_t)OMNI_FNV_WORD_U64_BYTES;                                                                 // | || [B.2.2] T6S_W8  ||
  uint64_t h = 0U;                                                                                                   // | || [B.2.2] T6S_H   ||
  if ((p == OMNI_NULL) || (total_len < w8) || (total_len > (size_t)OMNI_FNV_SPAN_MAX_ABS)) {                         // | || [B.2.2] T6S_CHK ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] T6S_RBK ||
  }                                                                                                                  // | || [B.2.2] T6S_ECK ||
  h = omni_fnv1a64_bytes(p, total_len - w8);                                                                         // | || [B.2.2] T6S_RUN ||
  omni_store_le64_unaligned(p + (total_len - w8), h);                                                                // | || [B.2.2] T6S_STR ||
  return OMNI_FNV_PROCEED;                                                                                         // ==| || [B.2.2] T6S_OK  ||
}                                                                                                                    // | || [B.2.2] END_T6S ||
/** @brief Verify trailing LE64 FNV-1a 64 seal over buf[0..total_len-8] without mutation. */                         // | || [B.2.2] DOC_T6V ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv1a64_verify_trailing(                                  // | || [B.2.2] FN_T6V1 ||
    const void *buf, size_t total_len) OMNI_NOEXCEPT {                                                               // | || [B.2.2] FN_T6V2 ||
  const uint8_t *p = (const uint8_t *)buf;                                                                           // | || [B.2.2] T6V_P   ||
  const size_t w8 = (size_t)OMNI_FNV_WORD_U64_BYTES;                                                                 // | || [B.2.2] T6V_W8  ||
  uint64_t calc = 0U;                                                                                                // | || [B.2.2] T6V_CLC ||
  uint64_t want = 0U;                                                                                                // | || [B.2.2] T6V_WNT ||
  if ((p == OMNI_NULL) || (total_len < w8) || (total_len > (size_t)OMNI_FNV_SPAN_MAX_ABS)) {                         // | || [B.2.2] T6V_CHK ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.2.2] T6V_RBK ||
  }                                                                                                                  // | || [B.2.2] T6V_ECK ||
  calc = omni_fnv1a64_bytes(p, total_len - w8);                                                                      // | || [B.2.2] T6V_RUN ||
  want = omni_load_le64_unaligned(p + (total_len - w8));                                                             // | || [B.2.2] T6V_LD  ||
  return (calc == want) ? OMNI_FNV_PROCEED : OMNI_FNV_ROLLBACK;                                                    // ==| || [B.2.2] T6V_RET ||
}                                                                                                                    // | || [B.2.2] END_T6V ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} T4 Meet-Lattice, Policy Validation & 1x Resolver Core | Z=0 POLICY ]--------------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Implements T4 meet-lattice, CPI<->SI maps, 0x02C1..0x02C6 cfg checks & single-pass resolver.        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps HALT (-2) dominant over ROLLBACK (-1) and guarantees zero mutation of caller sinks on fault.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 maps T4 lattice; B.3.2 validates cfg cards & resolves provenance in one core routine.         | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Lattice & Twin-Rail (CPI- <-> -SI) Converters ]-------------------------------------------- | || [B.3.1] T4_MAP  ||
/** @brief T4 meet-lattice returning minimum severity (HALT < ROLLBACK < AWAIT < PROCEED). */                        // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_t4_meet(                                              // | || [B.3.1] FN_MT1  ||
    enum omnicode_fnv_status a, enum omnicode_fnv_status b) OMNI_NOEXCEPT {                                          // | || [B.3.1] FN_MT2  ||
  if ((a <= OMNI_FNV_HALT) || (b <= OMNI_FNV_HALT)) {                                                                // | || [B.3.1] MT_HLT  ||
    return OMNI_FNV_HALT;                                                                                            // | || [B.3.1] MT_HR   ||
  }                                                                                                                  // | || [B.3.1] MT_HE   ||
  if ((a <= OMNI_FNV_ROLLBACK) || (b <= OMNI_FNV_ROLLBACK)) {                                                        // | || [B.3.1] MT_RBK  ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_RE   ||
  if ((a <= OMNI_FNV_AWAIT) || (b <= OMNI_FNV_AWAIT)) {                                                              // | || [B.3.1] MT_AWT  ||
    return OMNI_FNV_AWAIT;                                                                                           // | || [B.3.1] MT_AR   ||
  }                                                                                                                  // | || [B.3.1] MT_AE   ||
  return OMNI_FNV_PROCEED;                                                                                         // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Project CPI- perceptual rail (+1/0/-1/-2) onto -SI execution rail (+1/0/-1/-2). */                        // | || [B.3.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_cpi_to_si(                                            // | || [B.3.1] FN_C2S  ||
    enum omnicode_fnv_cpi_signal sig) OMNI_NOEXCEPT {                                                                // | || [B.3.1] ARG_C2S ||
  if (sig == OMNI_FNV_CPI_CLEAR) { return OMNI_FNV_PROCEED; }                                                        // | || [B.3.1] C2S_P1  ||
  if (sig == OMNI_FNV_CPI_CATCH) { return OMNI_FNV_AWAIT; }                                                          // | || [B.3.1] C2S_0   ||
  if (sig == OMNI_FNV_CPI_THROW) { return OMNI_FNV_ROLLBACK; }                                                       // | || [B.3.1] C2S_N1  ||
  return OMNI_FNV_HALT;                                                                                            // ==| || [B.3.1] C2S_NL  ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
/** @brief Project -SI execution rail (+1/0/-1/-2) onto CPI- perceptual rail (+1/0/-1/-2). */                        // | || [B.3.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_fnv_cpi_signal omni_fnv_si_to_cpi(                                        // | || [B.3.1] FN_S2C  ||
    enum omnicode_fnv_status st) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] ARG_S2C ||
  if (st == OMNI_FNV_PROCEED) { return OMNI_FNV_CPI_CLEAR; }                                                         // | || [B.3.1] S2C_P1  ||
  if (st == OMNI_FNV_AWAIT) { return OMNI_FNV_CPI_CATCH; }                                                           // | || [B.3.1] S2C_0   ||
  if (st == OMNI_FNV_ROLLBACK) { return OMNI_FNV_CPI_THROW; }                                                        // | || [B.3.1] S2C_N1  ||
  return OMNI_FNV_CPI_TRIP;                                                                                        // ==| || [B.3.1] S2C_NL  ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
/** @brief Project ground status onto Macro CPI- rail (downgrading injected builds to CATCH). */                     // | || [B.3.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_fnv_cpi_signal omni_fnv_macro_from_ground(                                // | || [B.3.1] FN_MFG  ||
    enum omnicode_fnv_status s_ground) OMNI_NOEXCEPT {                                                               // | || [B.3.1] ARG_MFG ||
  if ((s_ground == OMNI_FNV_PROCEED) && (OMNI_FNV_CFG_INJECTED > 0)) {                                               // | || [B.3.1] MFG_INJ ||
    return OMNI_FNV_CPI_CATCH;                                                                                       // | || [B.3.1] MFG_CAT ||
  }                                                                                                                  // | || [B.3.1] MFG_EIF ||
  return omni_fnv_si_to_cpi(s_ground);                                                                             // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: Policy Card Validator (0x02C1..0x02C6) & Single-Pass Provenance Resolver ]------------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate an 8B FNV-1a policy card strictly across all 6 Leaf 0 error branches. */                         // | || [B.3.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_validate_cfg(                                         // | || [B.3.2] FN_VAL  ||
    const omnicode_fnv_cfg_t *cfg) OMNI_NOEXCEPT {                                                                   // | || [B.3.2] ARG_VAL ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] V_NUL   ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.3.2] V_NRB   ||
  }                                                                                                                  // | || [B.3.2] V_ENL   ||
  if ((cfg->interface_rev == OMNI_FNV_VOID_REV0) || (cfg->interface_rev == OMNI_FNV_VOID_REV16)                      // | || [B.3.2] V_VD1   ||
      || (cfg->reserved_pad == (uint8_t)OMNI_CODE_TRIT_NULL_SENTINEL)) {                                             // | || [B.3.2] V_VD2   ||
    return OMNI_FNV_HALT;                                                                                            // | || [B.3.2] V_H02C1 ||
  }                                                                                                                  // | || [B.3.2] V_EVD   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_FNV_MODE_NULL_LOCK) != (uint8_t)OMNI_FNV_MODE_NULL_LOCK) {                     // | || [B.3.2] V_NLK   ||
    return OMNI_FNV_HALT;                                                                                            // | || [B.3.2] V_H02C2 ||
  }                                                                                                                  // | || [B.3.2] V_ENK   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_FNV_INTERFACE_REV)                                                       // | || [B.3.2] V_ST1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_FNV_MODE_ALL) || (cfg->reserved_pad != 0U)) {                               // | || [B.3.2] V_ST2   ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.3.2] V_R02C3 ||
  }                                                                                                                  // | || [B.3.2] V_EST   ||
  if ((cfg->max_span_bytes < (uint32_t)OMNI_FNV_SPAN_MIN_ABS)                                                        // | || [B.3.2] V_SP1   ||
      || (cfg->max_span_bytes > (uint32_t)OMNI_FNV_SPAN_MAX_ABS)) {                                                  // | || [B.3.2] V_SP2   ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.3.2] V_R02C4 ||
  }                                                                                                                  // | || [B.3.2] V_ESP   ||
  if ((cfg->mode_mask != (uint8_t)OMNI_FNV_MODE_ALL)                                                                 // | || [B.3.2] V_NRW   ||
      || (cfg->max_span_bytes < (uint32_t)OMNI_FNV_SPAN_DEFAULT_ABS)) {                                              // | || [B.3.2] V_NRW2  ||
    return OMNI_FNV_AWAIT;                                                                                           // | || [B.3.2] V_A02C6 ||
  }                                                                                                                  // | || [B.3.2] V_ENW   ||
  return OMNI_FNV_PROCEED;                                                                                         // ==| || [B.3.2] V_OK    ||
}                                                                                                                    // | || [B.3.2] END_VAL ||
/** @brief Single-pass Leaf 0 policy & 2-bit provenance resolver (zero mutation on fault). */                        // | || [B.3.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_resolve_cfg_from(                                     // | || [B.3.2] FN_RSF1 ||
    const omnicode_fnv_cfg_t *cfg,                                                                                   // | || [B.3.2] FN_RSF2 ||
    omnicode_fnv_source_t caller_src,                                                                                // | || [B.3.2] FN_RSF3 ||
    omnicode_fnv_cfg_t *OMNI_RESTRICT out_cfg,                                                                       // | || [B.3.2] FN_RSF4 ||
    omnicode_fnv_source_t *OMNI_RESTRICT out_src                                                                     // | || [B.3.2] FN_RSF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RSF6 ||
  const bool injected = (OMNI_FNV_CFG_INJECTED > 0);                                                                 // | || [B.3.2] R_INJ   ||
  omnicode_fnv_cfg_t eff = OMNI_FNV_DEFAULT_CFG;                                                                     // | || [B.3.2] R_EFF   ||
  omnicode_fnv_source_t src = injected ? OMNI_FNV_SRC_CONFIG : OMNI_FNV_SRC_FALLBACK;                                // | || [B.3.2] R_SRC   ||
  enum omnicode_fnv_status st = OMNI_FNV_AWAIT;                                                                      // | || [B.3.2] R_ST    ||
  if (!omni_fnv_source_is_valid(caller_src)) {                                                                       // | || [B.3.2] R_BSRC  ||
    return OMNI_FNV_ROLLBACK;                                                                                        // | || [B.3.2] R_BRBK  ||
  }                                                                                                                  // | || [B.3.2] R_EBS   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.2] R_HAS   ||
    eff = *cfg;                                                                                                      // | || [B.3.2] R_CPY   ||
    src = omni_fnv_source_is_fallback(caller_src) ? OMNI_FNV_SRC_DATA : caller_src;                                  // | || [B.3.2] R_CSRC  ||
    st = omni_fnv_validate_cfg(&eff);                                                                                // | || [B.3.2] R_VAL   ||
    if ((st == OMNI_FNV_PROCEED) && (src != OMNI_FNV_SRC_DATA)) {                                                    // | || [B.3.2] R_HOLD  ||
      st = OMNI_FNV_AWAIT;                                                                                           // | || [B.3.2] R_AWT   ||
    }                                                                                                                // | || [B.3.2] R_EHLD  ||
  } else {                                                                                                           // | || [B.3.2] R_ELSE  ||
    st = omni_fnv_validate_cfg(&eff);                                                                                // | || [B.3.2] R_DVAL  ||
    if (st == OMNI_FNV_PROCEED) {                                                                                    // | || [B.3.2] R_DHLD  ||
      st = OMNI_FNV_AWAIT;                                                                                           // | || [B.3.2] R_DAWT  ||
    }                                                                                                                // | || [B.3.2] R_EDH   ||
  }                                                                                                                  // | || [B.3.2] R_EHAS  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] R_NUL   ||
    return omni_fnv_t4_meet(st, OMNI_FNV_ROLLBACK);                                                                  // | || [B.3.2] R_NRB   ||
  }                                                                                                                  // | || [B.3.2] R_ENL   ||
  if (st < OMNI_FNV_AWAIT) {                                                                                         // | || [B.3.2] R_FLT   ||
    return st;                                                                                                       // | || [B.3.2] R_FRET  ||
  }                                                                                                                  // | || [B.3.2] R_EFLT  ||
  *out_cfg = eff;                                                                                                    // | || [B.3.2] R_WCF   ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.3.2] R_WS1   ||
    *out_src = src;                                                                                                  // | || [B.3.2] R_WS2   ||
  }                                                                                                                  // | || [B.3.2] R_WS3   ||
  return st;                                                                                                       // ==| || [B.3.2] R_RET   ||
}                                                                                                                    // | || [B.3.2] END_RSF ||
/** @brief Resolve Leaf 0 policy card with default SRC_DATA provenance on caller overrides. */                       // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_resolve_cfg(                                          // | || [B.3.2] FN_RS1  ||
    const omnicode_fnv_cfg_t *cfg,                                                                                   // | || [B.3.2] FN_RS2  ||
    omnicode_fnv_cfg_t *OMNI_RESTRICT out_cfg,                                                                       // | || [B.3.2] FN_RS3  ||
    omnicode_fnv_source_t *OMNI_RESTRICT out_src                                                                     // | || [B.3.2] FN_RS4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RS5  ||
  return omni_fnv_resolve_cfg_from(cfg, OMNI_FNV_SRC_DATA, out_cfg, out_src);                                      // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Gives every lower and higher floor fast, repeatable 32-bit and 64-bit tags plus safe   : || [B.4] HUMAN     ||
// ||   :   length limits so invalid buffers stop cleanly without changing caller outputs.                              : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline FNV-1a 32/64 engine dogfooding prelude/bits.h LE stores,    : || [B.4] ENGINE    ||
// ||   :   16B dual state, 64->32->16 XOR folds, T4 meet-lattice & 1x resolver aligned 1:1 to error codes 0x02C1..C6.  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 FNV 4x4 Bench    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2D Leaf 0 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static POD/mask/rev calipers + live sec1_always_pass(bool) check.          | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : IETF "", "a", "foobar", "OMNI05LM" streaming/LE-word + 0x02C1..C6 fault bench.| || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate & zero-mutation canary verification.         | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x01 check for crc.h/landmarks, 4-Signal Quad & DAR_MAP table.  | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Macro CPI- clarity, composite audit_verdict() & VALID+SOUND proof summary.    | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=11, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Upstream Check) | Z=0 VERIFY ]-----------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 16B state, 8B cfg, 20B Flight Card, Rev 5, mode/baton pins & live Floor 0/2A readiness.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any struct padding, bit-width skew, or upstream seal drift at compile time before link.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 10 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.              | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 10 calipers & Floor 0/2A ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT upstream fail. | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_FNV_INTERFACE_REV == 5U, fnv_rev5, "Leaf 0 FNV must lock Rev 5");                            // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fnv_state_t) == OMNI_FNV_STATE_BYTES, fnv_st16, "fnv 16 B");                      // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fnv_cfg_t) == OMNI_FNV_CFG_BYTES, fnv_cfg8, "fnv 8 B");                           // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA_04A  ||
    sizeof(omnicode_fnv_flight_card_t) == OMNI_FNV_FLIGHT_CARD_BYTES, fnv_fc20, "fnv fc 20 B");                      // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_FNV_MODE_ALL == 0x0FU, fnv_m0f, "fnv mode mask must be 0x0F");                               // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_FNV_MODE_NULL_LOCK == 0x08U, fnv_nlk, "fnv NULL_LOCK must be bit 3 (0x08)");                 // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_FNV_BATON_BIT == 0x01U, fnv_b01, "fnv baton bit must be 0x01");                              // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_FNV_CUMULATIVE_MASK == 0x01U, fnv_c01, "fnv cumulative mask must be 0x01");                  // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_FNV_SRC_CONFIG_DATA == 3, fnv_src3, "fnv provenance CONFIG_DATA must be 3");                 // | || [A.1.1] SA_09   ||
OMNI_STATIC_ASSERT(OMNI_FNV_SPAN_MIN_ABS < OMNI_FNV_SPAN_MAX_ABS, fnv_spn, "fnv span min < max");                    // | || [A.1.1] SA_10   ||
OMNI_TRIPWIRE(OMNI_PRELUDE_ACTIVE_MASK == OMNI_FNV_UPSTREAM_PRELUDE_MASK, fnv_pre, "prelude 0xFF");                  // | || [A.1.1] TRP_11  ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
/** @brief Live Section 1 probe confirming Leaf 0 default cfg, bounds & Floor 0/2A upstreams. */                     // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_sec1_always_pass(                                     // | || [A.1.2] FN_S1   ||
    bool allow_injected_proceed) OMNI_NOEXCEPT {                                                                     // | || [A.1.2] ARG_S1  ||
  const omnicode_fnv_cfg_t d = OMNI_FNV_DEFAULT_CFG;                                                                 // | || [A.1.2] S1_CFG  ||
  const enum omnicode_fnv_status vst = omni_fnv_validate_cfg(&d);                                                    // | || [A.1.2] S1_VAL  ||
  const uint32_t pre_m = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                         // | || [A.1.2] S1_PRE  ||
  const bool injected = (OMNI_FNV_CFG_INJECTED > 0);                                                                 // | || [A.1.2] S1_INJ  ||
  const bool up_ok = (pre_m == (uint32_t)OMNI_FNV_UPSTREAM_PRELUDE_MASK)                                             // | || [A.1.2] S1_UP1  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.2] S1_UP2  ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_FNV_UPSTREAM_CODES_BIT);                                  // | || [A.1.2] S1_UP3  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_FNV_HALT);                                                                          // | || [A.1.2] S1_TRP  ||
  if (vst < OMNI_FNV_AWAIT) { return vst; }                                                                          // | || [A.1.2] S1_FLT  ||
  if ((injected && !allow_injected_proceed) || (vst == OMNI_FNV_AWAIT)) {                                            // | || [A.1.2] S1_REQ  ||
    return OMNI_FNV_AWAIT;                                                                                           // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_EREQ ||
  return OMNI_FNV_PROCEED;                                                                                         // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (IETF Vectors & Fault-Injection Bench) | Z=0 VALIDATE ]--------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs live IETF FNV-1a 32/64 vectors ("", "a", "foobar", "OMNI05LM") & 0x02C1..C6 fault traps.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero polynomial drift, streaming == LE-word parity & zero-mutation on faulted sinks.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive stack-only self-audit exercising every positive vector and every negative branch.   | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED IETF vectors & traps pass | 0:AWAIT held | -1:ROLLBACK fault | NULL:HALT vector/sink drift. | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live IETF Vector Parity & Adversarial Fault-Injection Probe ]-------------------------------------- | || [A.2.1] LIVE_S2 ||
/** @brief Live Section 2 self-audit verifying IETF vectors, streaming, folds & fault traps. */                      // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_sec2_never_fail(void) OMNI_NOEXCEPT {                 // | || [A.2.1] FN_S2   ||
  const uint8_t s_a[1] = {'a'};                                                                                      // | || [A.2.1] V_A     ||
  const uint8_t s_foo[6] = {'f', 'o', 'o', 'b', 'a', 'r'};                                                           // | || [A.2.1] V_FOO   ||
  const uint8_t s_lm[8] = {'O', 'M', 'N', 'I', '0', '5', 'L', 'M'};                                                  // | || [A.2.1] V_LM    ||
  const uint64_t lm_word = omni_load_le64_unaligned(s_lm);                                                           // | || [A.2.1] V_LMW   ||
  const uint32_t lm_lo = omni_load_le32_unaligned(s_lm);                                                             // | || [A.2.1] V_LMLO  ||
  const uint32_t lm_hi = omni_load_le32_unaligned(s_lm + OMNI_FNV_WORD_U32_BYTES);                                   // | || [A.2.1] V_LMHI  ||
  omnicode_fnv_state_t st;                                                                                           // | || [A.2.1] ST_VAR  ||
  omnicode_fnv_cfg_t probe = OMNI_FNV_FALLBACK_CFG;                                                                  // | || [A.2.1] PRB_CF  ||
  omnicode_fnv_cfg_t sink = {OMNI_FNV_CANARY_TAG, OMNI_FNV_STALE_REV4, 0x0DU, 0U};                                   // | || [A.2.1] SNK_CF  ||
  uint64_t out64 = 0ULL;                                                                                             // | || [A.2.1] OUT64   ||
  uint32_t out32 = OMNI_FNV_CANARY_TAG;                                                                              // | || [A.2.1] OUT32   ||
  const uint64_t f64_lm = omni_fnv1a64_bytes(s_lm, sizeof(s_lm));                                                    // | || [A.2.1] F64_LM  ||
  const uint32_t f32_lm = omni_fnv1a32_bytes(s_lm, sizeof(s_lm));                                                    // | || [A.2.1] F32_LM  ||
  const uint32_t sp_min = (uint32_t)OMNI_FNV_SPAN_MIN_ABS;                                                           // | || [A.2.1] SP_MIN  ||
  omnicode_fnv_source_t *const no_src = (omnicode_fnv_source_t *)OMNI_NULL;                                          // | || [A.2.1] NO_SRC  ||
  omnicode_fnv_cfg_t *const no_cfg = (omnicode_fnv_cfg_t *)OMNI_NULL;                                                // | || [A.2.1] NO_CFG  ||
  bool vec_ok = false;                                                                                               // | || [A.2.1] VEC_OK  ||
  bool st_ok = false;                                                                                                // | || [A.2.1] ST_OK   ||
  bool flt_ok = false;                                                                                               // | || [A.2.1] FLT_OK  ||
  vec_ok = (omni_fnv1a32_bytes(OMNI_NULL, 0U) == (uint32_t)OMNI_FNV32_OFFSET_BASIS)                                  // | || [A.2.1] CHK_E32 ||
      && (omni_fnv1a32_bytes(s_a, sizeof(s_a)) == OMNI_FNV_VEC32_A)                                                  // | || [A.2.1] CHK_A32 ||
      && (omni_fnv1a32_bytes(s_foo, sizeof(s_foo)) == OMNI_FNV_VEC32_FOOBAR)                                         // | || [A.2.1] CHK_F32 ||
      && (omni_fnv1a64_bytes(OMNI_NULL, 0U) == OMNI_FNV64_OFFSET_BASIS)                                              // | || [A.2.1] CHK_E64 ||
      && (omni_fnv1a64_bytes(s_a, sizeof(s_a)) == OMNI_FNV_VEC64_A)                                                  // | || [A.2.1] CHK_A64 ||
      && (omni_fnv1a64_bytes(s_foo, sizeof(s_foo)) == OMNI_FNV_VEC64_FOOBAR)                                         // | || [A.2.1] CHK_F64 ||
      && (omni_fnv1a64_u64_le(omni_fnv1a64_init(), lm_word) == f64_lm)                                               // | || [A.2.1] CHK_LM8 ||
      && (omni_fnv1a32_u32_le(omni_fnv1a32_u32_le(omni_fnv1a32_init(), lm_lo), lm_hi) == f32_lm)                     // | || [A.2.1] CHK_LM4 ||
      && (omni_fnv_fold64_to_32(OMNI_FNV_VEC64_FOOBAR)                                                               // | || [A.2.1] CHK_FL1 ||
          == ((uint32_t)(OMNI_FNV_VEC64_FOOBAR >> 32U) ^ (uint32_t)OMNI_FNV_VEC64_FOOBAR))                           // | || [A.2.1] CHK_FL2 ||
      && (omni_fnv_fold32_to_16(OMNI_FNV_VEC32_FOOBAR)                                                               // | || [A.2.1] CHK_FL3 ||
          == (uint16_t)((OMNI_FNV_VEC32_FOOBAR >> 16U) ^ (OMNI_FNV_VEC32_FOOBAR & 0xFFFFU)));                        // | || [A.2.1] CHK_FL4 ||
  st_ok = (omni_fnv_state_init(&st) == OMNI_FNV_PROCEED)                                                             // | || [A.2.1] ST_1    ||
      && (omni_fnv_state_update(&st, s_foo, 3U, sp_min) == OMNI_FNV_PROCEED)                                         // | || [A.2.1] ST_2    ||
      && (omni_fnv_state_update(&st, s_foo + 3U, 3U, sp_min) == OMNI_FNV_PROCEED)                                    // | || [A.2.1] ST_3    ||
      && (st.hash32 == OMNI_FNV_VEC32_FOOBAR) && (st.hash64 == OMNI_FNV_VEC64_FOOBAR)                                // | || [A.2.1] ST_4    ||
      && (st.bytes_fed == 6U)                                                                                        // | || [A.2.1] ST_5    ||
      && (omni_fnv1a64_checked(s_foo, 6U, sp_min, &out64) == OMNI_FNV_PROCEED)                                       // | || [A.2.1] ST_6    ||
      && (out64 == OMNI_FNV_VEC64_FOOBAR);                                                                           // | || [A.2.1] ST_7    ||
  probe.interface_rev = OMNI_FNV_VOID_REV0;                                                                          // | || [A.2.1] F_VD0   ||
  flt_ok = (omni_fnv_resolve_cfg(&probe, &sink, no_src) == OMNI_FNV_HALT);                                           // | || [A.2.1] F_CHK1  ||
  probe = omni_fnv_fallback_cfg();                                                                                   // | || [A.2.1] F_RST1  ||
  probe.mode_mask = OMNI_FNV_POISON_NO_NULL_LOCK;                                                                    // | || [A.2.1] F_NLK   ||
  flt_ok = flt_ok && (omni_fnv_resolve_cfg(&probe, &sink, no_src) == OMNI_FNV_HALT)                                  // | || [A.2.1] F_CHK2  ||
      && (omni_fnv_resolve_cfg(&probe, no_cfg, no_src) == OMNI_FNV_HALT);                                            // | || [A.2.1] F_HOVN1 ||
  probe = omni_fnv_fallback_cfg();                                                                                   // | || [A.2.1] F_RST2  ||
  probe.interface_rev = OMNI_FNV_STALE_REV4;                                                                         // | || [A.2.1] F_ST4   ||
  flt_ok = flt_ok && (omni_fnv_resolve_cfg(&probe, &sink, no_src) == OMNI_FNV_ROLLBACK);                             // | || [A.2.1] F_CHK3  ||
  probe = omni_fnv_fallback_cfg();                                                                                   // | || [A.2.1] F_RST3  ||
  probe.mode_mask = OMNI_FNV_POISON_HIGH_MODE;                                                                       // | || [A.2.1] F_MHI   ||
  flt_ok = flt_ok && (omni_fnv_resolve_cfg(&probe, &sink, no_src) == OMNI_FNV_ROLLBACK);                             // | || [A.2.1] F_CHK4  ||
  probe = omni_fnv_fallback_cfg();                                                                                   // | || [A.2.1] F_RST4  ||
  probe.max_span_bytes = OMNI_FNV_OOB_SPAN_LOW;                                                                      // | || [A.2.1] F_SLO   ||
  flt_ok = flt_ok && (omni_fnv_resolve_cfg(&probe, &sink, no_src) == OMNI_FNV_ROLLBACK);                             // | || [A.2.1] F_CHK5  ||
  probe.max_span_bytes = OMNI_FNV_OOB_SPAN_HIGH;                                                                     // | || [A.2.1] F_SHI   ||
  flt_ok = flt_ok && (omni_fnv_resolve_cfg(&probe, &sink, no_src) == OMNI_FNV_ROLLBACK)                              // | || [A.2.1] F_CHK6  ||
      && (omni_fnv1a32_checked(OMNI_NULL, 4U, sp_min, &out32) == OMNI_FNV_ROLLBACK)                                  // | || [A.2.1] F_CHK7  ||
      && (omni_fnv1a32_checked(s_foo, 65U, sp_min, &out32) == OMNI_FNV_ROLLBACK)                                     // | || [A.2.1] F_CHK8  ||
      && (out32 == OMNI_FNV_CANARY_TAG) && (sink.max_span_bytes == OMNI_FNV_CANARY_TAG);                             // | || [A.2.1] F_CNRY  ||
  probe = omni_fnv_fallback_cfg();                                                                                   // | || [A.2.1] F_RST5  ||
  probe.mode_mask = OMNI_FNV_NARROWED_MODE;                                                                          // | || [A.2.1] F_NRW   ||
  flt_ok = flt_ok && (omni_fnv_validate_cfg(&probe) == OMNI_FNV_AWAIT);                                              // | || [A.2.1] F_CHK9  ||
  {                                                                                                                  // | || [A.2.1] TRL_OPN ||
    uint8_t rec32[32];                                                                                               // | || [A.2.1] TRL_R32 ||
    uint8_t rec64[64];                                                                                               // | || [A.2.1] TRL_R64 ||
    size_t k = 0U;                                                                                                   // | || [A.2.1] TRL_K   ||
    for (k = 0U; k < sizeof(rec32); ++k) { rec32[k] = (uint8_t)(k + 1U); }                                           // | || [A.2.1] TRL_I32 ||
    for (k = 0U; k < sizeof(rec64); ++k) { rec64[k] = (uint8_t)(k + 7U); }                                           // | || [A.2.1] TRL_I64 ||
    st_ok = st_ok && (omni_fnv1a32_seal_trailing(rec32, sizeof(rec32)) == OMNI_FNV_PROCEED)                          // | || [A.2.1] TRL_S32 ||
        && (omni_fnv1a32_verify_trailing(rec32, sizeof(rec32)) == OMNI_FNV_PROCEED)                                  // | || [A.2.1] TRL_V32 ||
        && (omni_fnv1a64_seal_trailing(rec64, sizeof(rec64)) == OMNI_FNV_PROCEED)                                    // | || [A.2.1] TRL_S64 ||
        && (omni_fnv1a64_verify_trailing(rec64, sizeof(rec64)) == OMNI_FNV_PROCEED);                                 // | || [A.2.1] TRL_V64 ||
    rec32[0] ^= 0x01U;                                                                                               // | || [A.2.1] TRL_F32 ||
    rec64[0] ^= 0x01U;                                                                                               // | || [A.2.1] TRL_F64 ||
    st_ok = st_ok && (omni_fnv1a32_verify_trailing(rec32, sizeof(rec32)) == OMNI_FNV_ROLLBACK)                       // | || [A.2.1] TRL_B32 ||
        && (omni_fnv1a64_verify_trailing(rec64, sizeof(rec64)) == OMNI_FNV_ROLLBACK);                                // | || [A.2.1] TRL_B64 ||
  }                                                                                                                  // | || [A.2.1] TRL_CLS ||
  return (vec_ok && st_ok && flt_ok) ? OMNI_FNV_PROCEED : OMNI_FNV_HALT;                                           // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Quad-state T4 self-audit joining Section 1 & Section 2 via meet (+1/0/-1/-2). */                          // | || [A.2.1] DOC_T4A ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_t4_self_audit(void) OMNI_NOEXCEPT {                   // | || [A.2.1] FN_T4A  ||
  return omni_fnv_t4_meet(omni_fnv_sec1_always_pass(true), omni_fnv_sec2_never_fail());                            // ==| || [A.2.1] T4A_RET ||
}                                                                                                                    // | || [A.2.1] END_T4A ||
/** @brief Boolean Leaf 0 self-audit returning true iff T4 self-audit reaches >= 0:AWAIT. */                         // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_fnv_self_audit(void) OMNI_NOEXCEPT {                                          // | || [A.2.1] FN_SA   ||
  return omni_fnv_t4_self_audit() >= OMNI_FNV_AWAIT;                                                               // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Triad Gate | Z=0 ASSERTIONS ]----------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Evaluates caller cfg + 2-bit provenance against live Section 2 self-audit in 1 pass.                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates Micro -SI execution control cleanly from Macro CPI- ground clarity without re-resolving.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Single-pass triad_gate_core_ resolves cfg once and hands resolved cfg/src up to Flight Card.        | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 0x0F/span ok | 0:AWAIT fallback/narrow | -1:ROLLBACK bad rev/span | NULL:HALT lock breach.  | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Single-Pass Live Triad Gate Core ]----------------------------------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Single-pass Section 3 live triad gate returning resolved cfg & provenance. */                             // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_triad_gate_core_(                                     // | || [A.3.1] FN_TGC1 ||
    const omnicode_fnv_cfg_t *cfg,                                                                                   // | || [A.3.1] FN_TGC2 ||
    omnicode_fnv_source_t caller_src,                                                                                // | || [A.3.1] FN_TGC3 ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC4 ||
    omnicode_fnv_cfg_t *OMNI_RESTRICT out_res,                                                                       // | || [A.3.1] FN_TGC5 ||
    omnicode_fnv_source_t *OMNI_RESTRICT out_src                                                                     // | || [A.3.1] FN_TGC6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC7 ||
  omnicode_fnv_cfg_t tmp_cfg = OMNI_FNV_DEFAULT_CFG;                                                                 // | || [A.3.1] TG_CFG  ||
  omnicode_fnv_source_t tmp_src = OMNI_FNV_SRC_FALLBACK;                                                             // | || [A.3.1] TG_SRC  ||
  enum omnicode_fnv_status rst;                                                                                      // | || [A.3.1] TG_ST   ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_FNV_HALT);                                                                        // | || [A.3.1] TG_TRP  ||
  rst = omni_fnv_resolve_cfg_from(cfg, caller_src, &tmp_cfg, &tmp_src);                                              // | || [A.3.1] TG_RES  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_FNV_HALT, OMNI_FNV_HALT);                                                           // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_FNV_ROLLBACK, OMNI_FNV_ROLLBACK);                                                        // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_FNV_PROCEED, OMNI_FNV_PROCEED);                                                          // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_FNV_AWAIT, OMNI_FNV_AWAIT, OMNI_FNV_HALT);                                      // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller FNV-1a policy card. */                                 // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_triad_gate(                                           // | || [A.3.1] FN_TG   ||
    const omnicode_fnv_cfg_t *cfg) OMNI_NOEXCEPT {                                                                   // | || [A.3.1] ARG_TG  ||
  return omni_fnv_triad_gate_core_(                                                                                  // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_FNV_SRC_DATA, omni_fnv_sec2_never_fail() == OMNI_FNV_PROCEED,                                        // | || [A.3.1] TG_DL2  ||
      (omnicode_fnv_cfg_t *)OMNI_NULL, (omnicode_fnv_source_t *)OMNI_NULL);                                        // ==| || [A.3.1] TG_DL3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x01 baton readiness for crc.h/landmarks, 4-Signal Quad & DAR_MAP coordinates.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 exports deterministic tags cleanly one layer up without circular dependencies.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes cross-width baton parity; A.4.2 maps all 4 signals and DAR_MAP to integrity.toml.      | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x01 & folds ok | 0:AWAIT reserved | -1:ROLLBACK drift | NULL:HALT emergence err.     | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton Emergence Probe ]------------------------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking forward 0x01 baton & cross-width fold parity. */                       // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_edge_probe(void) OMNI_NOEXCEPT {                      // | || [A.4.1] FN_EDG  ||
  const uint8_t tag[4] = {'O', 'M', 'N', 'I'};                                                                       // | || [A.4.1] E_TAG   ||
  const uint64_t h64 = omni_fnv1a64_bytes(tag, sizeof(tag));                                                         // | || [A.4.1] E_H64   ||
  const uint32_t f32 = omni_fnv_fold64_to_32(h64);                                                                   // | || [A.4.1] E_F32   ||
  const uint16_t f16 = omni_fnv_fold32_to_16(f32);                                                                   // | || [A.4.1] E_F16   ||
  const bool ok = ((uint32_t)OMNI_FNV_BATON_BIT == 0x01U)                                                            // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_FNV_CUMULATIVE_MASK == 0x01U)                                                               // | || [A.4.1] E_OK2   ||
      && (h64 != OMNI_FNV64_OFFSET_BASIS) && ((f32 != 0U) || (f16 != 0U));                                           // | || [A.4.1] E_OK3   ||
  return ok ? OMNI_FNV_PROCEED : OMNI_FNV_HALT;                                                                    // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x02C1..0x02C6) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> IETF vectors, 0x01 baton & 0x0F mode clean | 0:CATCH -> fallback/narrowed (0x02C6)     | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> stale rev/mode/span/null (0x02C3..0x02C5) | NULL:TRIP -> void/NULL_LOCK (0x02C1..C2)   | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=fnv.h:O.3..O.4     | res=R20 | code=T0.F2D.FNV.ERR_DISARMED_NULL_LOCK | 0xF3        | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=fnv.h:B.1..B.2     | res=R10 | code=T0.F2D.FNV.ERR_VOID_REV_OR_POISON | 0xFF        | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=fnv.h:B.3..cfg     | res=R15 | code=T0.F2D.FNV.ERR_STALE_REV_OR_MODE | 0xFB         | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=crc.h+landmarks    | res=R5  | code=T0.F2D.FNV.ERR_SPAN_CAP_OVERFLOW | 0xF9         | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Macro Clarity, Audit Verdict & Proof Sheet | Z=0 PROOF_SHEET ]---------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Macro CPI- clarity, composite audit_verdict() & Valid/Sound proof sheet summary.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 Flight Card & downstream crc.h one clean ground-truth verdict over Floor 0/2A + FNV.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Checks Floor 0/2A readiness once and meets A.1..A.4 verdicts without redundant self-audit passes.   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Upstream Readiness Helper, Macro Clarity & Composite Audit Verdict ]------------------------------- | || [A.5.1] PROOF   ||
/** @brief Internal O(1) cross-ladder baton probe (Floor 0 0xFF & Floor 2A 0x01). */                                 // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_fnv_upstreams_ready_(void) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_UPR  ||
  const uint32_t pre_m = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                         // | || [A.5.1] UPR_0   ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1A  ||
      && (pre_m == (uint32_t)OMNI_FNV_UPSTREAM_PRELUDE_MASK)                                                         // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_FNV_UPSTREAM_CODES_BIT);                                // ==| || [A.5.1] UPR_3   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & Floor 0/2A upstreams on CPI- rail. */                 // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_fnv_cpi_signal                                                            // | || [A.5.1] RET_MAC ||
omni_fnv_macro_clarity(void) OMNI_NOEXCEPT {                                                                         // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_fnv_upstreams_ready_();                                                                    // | || [A.5.1] MAC_UP  ||
  enum omnicode_fnv_status s24;                                                                                      // | || [A.5.1] MAC_24  ||
  enum omnicode_fnv_status s_ground;                                                                                 // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_FNV_CPI_TRIP);                                                                      // | || [A.5.1] MAC_TRP ||
  s24 = omni_fnv_t4_meet(omni_fnv_sec2_never_fail(), omni_fnv_edge_probe());                                         // | || [A.5.1] MAC_C1  ||
  s_ground = omni_fnv_t4_meet(omni_fnv_sec1_always_pass(true), s24);                                                 // | || [A.5.1] MAC_CGN ||
  return omni_fnv_macro_from_ground(s_ground);                                                                     // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 FNV-1a proof sections & Twin-Rail ground via T4 meet-lattice. */                            // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_audit_verdict(                                        // | || [A.5.1] FN_VRD  ||
    const omnicode_fnv_cfg_t *cfg) OMNI_NOEXCEPT {                                                                   // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_fnv_upstreams_ready_();                                                                    // | || [A.5.1] VRD_UP  ||
  const enum omnicode_fnv_status s1 = OMNI_CATCH_OR(                                                                 // | || [A.5.1] RUN_S1A ||
      up_ok, omni_fnv_sec1_always_pass(true), OMNI_FNV_HALT);                                                        // | || [A.5.1] RUN_S1B ||
  const enum omnicode_fnv_status s2 = omni_fnv_sec2_never_fail();                                                    // | || [A.5.1] RUN_S2  ||
  const enum omnicode_fnv_status s3 = omni_fnv_triad_gate_core_(                                                     // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_FNV_SRC_DATA, s2 == OMNI_FNV_PROCEED,                                                                // | || [A.5.1] RUN_S3B ||
      (omnicode_fnv_cfg_t *)OMNI_NULL, (omnicode_fnv_source_t *)OMNI_NULL);                                          // | || [A.5.1] RUN_S3C ||
  const enum omnicode_fnv_status s4 = omni_fnv_edge_probe();                                                         // | || [A.5.1] RUN_S4  ||
  const enum omnicode_fnv_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                      // | || [A.5.1] VRD_M1  ||
      up_ok, omni_fnv_macro_from_ground(omni_fnv_t4_meet(s1, omni_fnv_t4_meet(s2, s4))),                             // | || [A.5.1] VRD_M2  ||
      OMNI_FNV_CPI_TRIP);                                                                                            // | || [A.5.1] VRD_M3  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_fnv_t4_meet(omni_fnv_cpi_to_si(macro_cpi), s3), OMNI_FNV_HALT);                                  // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves every FNV-1a fingerprint matches published test vectors and rejects bad buffers : || [A.6] HUMAN     ||
// ||   :   before crc.h, Watchman, or Landmarks rely on it.                                                            : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 0 4x4 bench pinning 10 static calipers, 1 OMNI_TRIPWIRE,      : || [A.6] ENGINE    ||
// ||   :   IETF "", "a", "foobar", "OMNI05LM" parity, 0x02C1..0x02C6 traps, Macro CPI- & DAR_MAP coordinates.          : || [A.6] ENGINE+   ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (0x01 baton -> crc.h).        | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect FNV-1a Execution & 20B Flight Card | Z=0 EXECUTION ]---------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready().  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes forward only after IETF vectors, bounds & Floor 0/2A upstreams clear.     | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & exports omni_fnv_is_ready().               | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 0 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_flight_card_resolved_(                                // | || [C.1.1] FN_FCR1 ||
    const omnicode_fnv_cfg_t *cfg,                                                                                   // | || [C.1.1] FN_FCR2 ||
    omnicode_fnv_source_t caller_src,                                                                                // | || [C.1.1] FN_FCR2S||
    omnicode_fnv_cfg_t *OMNI_RESTRICT out_res,                                                                       // | || [C.1.1] FN_FCR3 ||
    omnicode_fnv_source_t *OMNI_RESTRICT out_src,                                                                    // | || [C.1.1] FN_FCR4 ||
    omnicode_fnv_flight_card_t *OMNI_RESTRICT out_card                                                               // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_fnv_cfg_t res_cfg = OMNI_FNV_DEFAULT_CFG;                                                                 // | || [C.1.1] RES_CF  ||
  omnicode_fnv_source_t res_src = OMNI_FNV_SRC_FALLBACK;                                                             // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_fnv_upstreams_ready_();                                                                    // | || [C.1.1] UP_OK   ||
  const enum omnicode_fnv_status s1 = OMNI_CATCH_OR(                                                                 // | || [C.1.1] RUN_S1A ||
      up_ok, omni_fnv_sec1_always_pass(true), OMNI_FNV_HALT);                                                        // | || [C.1.1] RUN_S1B ||
  const enum omnicode_fnv_status s2 = omni_fnv_sec2_never_fail();                                                    // | || [C.1.1] RUN_S2  ||
  const enum omnicode_fnv_status s3 = omni_fnv_triad_gate_core_(                                                     // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_FNV_PROCEED, &res_cfg, &res_src);                                                  // | || [C.1.1] RUN_S3B ||
  const enum omnicode_fnv_status s4 = omni_fnv_edge_probe();                                                         // | || [C.1.1] RUN_S4  ||
  const enum omnicode_fnv_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                      // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_fnv_macro_from_ground(omni_fnv_t4_meet(s1, omni_fnv_t4_meet(s2, s4))),                             // | || [C.1.1] RUN_MC2 ||
      OMNI_FNV_CPI_TRIP);                                                                                            // | || [C.1.1] RUN_MC3 ||
  const enum omnicode_fnv_status final_st = OMNI_CATCH_OR(                                                           // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_fnv_t4_meet(omni_fnv_cpi_to_si(macro_cpi), s3), OMNI_FNV_HALT);                                    // | || [C.1.1] TWIN_M2 ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_fnv_t4_meet(final_st, OMNI_FNV_ROLLBACK);                                                            // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_FNV_AWAIT)) {                                                                       // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_FNV_CUMULATIVE_MASK;                                                                  // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_FNV_INTERFACE_REV;                                                        // | || [C.1.1] ST_REV  ||
  out_card->max_span_bytes = res_cfg.max_span_bytes;                                                                 // | || [C.1.1] ST_SPN  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_FNV_UPSTREAM_CODES_BIT;                                                    // | || [C.1.1] ST_UPM  ||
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
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_flight_card_from(                                     // | || [C.1.1] FN_FCF1 ||
    const omnicode_fnv_cfg_t *cfg,                                                                                   // | || [C.1.1] FN_FCF2 ||
    omnicode_fnv_source_t caller_src,                                                                                // | || [C.1.1] FN_FCF3 ||
    omnicode_fnv_flight_card_t *OMNI_RESTRICT out_card                                                               // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_fnv_flight_card_resolved_(cfg, caller_src,                                                             // | || [C.1.1] FCF_DL1 ||
      (omnicode_fnv_cfg_t *)OMNI_NULL, (omnicode_fnv_source_t *)OMNI_NULL, out_card);                              // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 0 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x01 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_flight_card(                                          // | || [C.1.1] FN_FC1  ||
    const omnicode_fnv_cfg_t *cfg,                                                                                   // | || [C.1.1] FN_FC2  ||
    omnicode_fnv_flight_card_t *OMNI_RESTRICT out_card                                                               // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_fnv_flight_card_from(cfg, OMNI_FNV_SRC_DATA, out_card);                                              // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_execute_from(                                         // | || [C.1.1] FN_EF1  ||
    const omnicode_fnv_cfg_t *cfg,                                                                                   // | || [C.1.1] FN_EF2  ||
    omnicode_fnv_source_t caller_src,                                                                                // | || [C.1.1] FN_EF2S ||
    omnicode_fnv_cfg_t *OMNI_RESTRICT out_cfg,                                                                       // | || [C.1.1] FN_EF3  ||
    omnicode_fnv_source_t *OMNI_RESTRICT out_src,                                                                    // | || [C.1.1] FN_EF4  ||
    omnicode_fnv_flight_card_t *OMNI_RESTRICT out_card                                                               // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_fnv_flight_card_t card;                                                                                   // | || [C.1.1] EX_CRD  ||
  omnicode_fnv_cfg_t res_cfg = OMNI_FNV_DEFAULT_CFG;                                                                 // | || [C.1.1] EX_RCF  ||
  omnicode_fnv_source_t res_src = OMNI_FNV_SRC_FALLBACK;                                                             // | || [C.1.1] EX_RSR  ||
  const enum omnicode_fnv_status card_st =                                                                           // | || [C.1.1] EX_BL1  ||
      omni_fnv_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                    // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_FNV_HALT);                                                  // | || [C.1.1] EX_WHL  ||
    const enum omnicode_fnv_status final_st = omni_fnv_t4_meet(card_st, OMNI_FNV_ROLLBACK);                          // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_FNV_HALT, OMNI_FNV_ROLLBACK);                               // | || [C.1.1] EX_NM1  ||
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
OMNI_NODISCARD static inline enum omnicode_fnv_status omni_fnv_execute(                                              // | || [C.1.1] FN_EX1  ||
    const omnicode_fnv_cfg_t *cfg,                                                                                   // | || [C.1.1] FN_EX2  ||
    omnicode_fnv_cfg_t *OMNI_RESTRICT out_cfg,                                                                       // | || [C.1.1] FN_EX3  ||
    omnicode_fnv_source_t *OMNI_RESTRICT out_src,                                                                    // | || [C.1.1] FN_EX4  ||
    omnicode_fnv_flight_card_t *OMNI_RESTRICT out_card                                                               // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_fnv_execute_from(cfg, OMNI_FNV_SRC_DATA, out_cfg, out_src, out_card);                                // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 0 Flight Card commits baton 0x01 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_fnv_is_ready(void) OMNI_NOEXCEPT {                                            // | || [C.1.1] FN_RDY  ||
  const omnicode_fnv_cfg_t act_cfg = OMNI_FNV_DEFAULT_CFG;                                                           // | || [C.1.1] RDY_CF  ||
  omnicode_fnv_flight_card_t card;                                                                                   // | || [C.1.1] RDY_CD  ||
  const enum omnicode_fnv_status st = omni_fnv_flight_card(&act_cfg, &card);                                         // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_FNV_AWAIT) && (card.commit_ok != 0U)                                                            // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_FNV_CUMULATIVE_MASK);                                                   // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, valid span & IETF vectors ok; b=0x01 )      | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback or narrowed mode; b=0x01 )             | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, OOB span, null sink; b=0 )      | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> NULL_LOCK off, void rev or Floor 0/2A upstream breach )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives crc.h (0x03), integrity.h (0x07), landmarks/ & ASM TUs verifiable identity & C++ closure.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[crc.h, integrity.h, landmarks/handoff.h, watchman]  | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2D Leaf 0 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_FNV_HEADER_ID "omnicode.track0.bedrock.integrity.fnv.h"                                                 // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2D Leaf 0 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_FNV_SEALED OMNI_U_CONST(1)                                                                            // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving every FNV-1a 32/64 fingerprint and XOR fold agrees : || [C.5] HUMAN     ||
// ||   :   without heap or libc before passing baton 0x01 upward to crc.h, integrity.h, and boot handoffs.             : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Floor 0/2A readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly ahead of integrity/crc.h.   : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, valid span & IETF vectors ok, baton 0x01 out.     : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback or narrowed mode rests cleanly.        : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, OOB span, bad mode or null sink refused.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; NULL_LOCK off, void rev or Floor 0/2A upstream breach locked.    : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Numbers 6:6 (open:WEB) [C15.184[+-+00]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "All the days that he separates himself to Yahweh he shall not go near a dead body."                        : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_INTEGRITY_FNV_H */
