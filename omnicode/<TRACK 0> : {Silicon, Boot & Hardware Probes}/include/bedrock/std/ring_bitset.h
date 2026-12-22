// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2F Leaf 1 Ring & Bitset   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, SPSC ring, SeqLatch, doorbell & bitset.  | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 1 ring_bitset.h.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/std/ring_bitset.h                  | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.std.ring_bitset.h                                                        | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2F Leaf 1 (Pow2 SPSC Ring, SeqLatch, 64b Doorbell & u64 Bitset ABI)      | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_std_leaf_1                                                               | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Floor 2F CS Stdlib Substrate (Limb 0x0020, Lock-Free Sync & Bitset Layer)       | || [M.4] SYSTEM    ||
// || | @role          Floor-0-Ordered Pow2 SPSC Ring, Bounded SeqLatch, 64b Atomic Doorbell & Fixed-Word Bitset        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2F Leaf 1 Sync Layer)                   | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | lock_free | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) SPSC/doorbell, bounded SeqLatch retries [1..1024], O(W) bitset [1..64]x64b, 16B/8B/8B/20B   | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_ring_bitset | asm_safe                                              | || [EXT] FORMAT    ||
// || | @width_ladder  SPSC pow2 [2..32768] (u32 wrap) | SeqLatch 64b | Doorbell 64b | Bitset [1..64]x64b = 4096 bits   | || [EXT] LADDER    ||
// || | @envelope      LOCK_FREE | cap [2..32768] | retries [1..1024] | MODE=0x08..0x0F | BATON=0x02/0x03 | 0x06A7..AC  | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:std_ring_bitset subsystems:3 class:c_header floor:2 leaf:1              | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, codes.h, std/arena.h (0x01) | out: std/algo_fmt.h (0x07), std.h, faithnet, fs/    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Strictly uses Floor 0 prelude/order.h acq/rel atomics & prelude/bits.h popcount64/ctz64.      | || [M.6] INVAR 2   ||
// || |                3. Fail-closed on disarmed ORDER_LOCK, non-pow2 cap, torn SeqLatch, OOB bit & Leaf 0 breach.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Corinthians 14:33                                                                            : || [Z:-1] KJV (0)  ||
// ||   :   "For God is not the author of confusion, but of peace, as in all churches of the saints."                   : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Ecclesiastes 4:9                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "Two are better than one, because they have a good reward for their labor."                                 : || [Z:-1] LIGHT    ||
// ||   : @principle     Lock-free producer-consumer rings, versioned latches, and bit tables coordinate cleanly        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:33a2734d8eb3ee109203cd09:ff7e134c94bce1ba6671d97676321f820777cb95fe7ff5d0      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides lock-free one-writer/one-reader queues, tear-free snapshot latches, 64-bit  : || [M.8] HUMAN     ||
// ||   :     wakeup doorbells, and fast bit tables without OS mutexes or heap allocation.                              : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2F Leaf 1 (0x02->0x03, Limb 0x0020) delivering 16B SPSC  : || [M.8] ENGINE    ||
// ||   :     ring cursors, 8B SeqLatch, 8B atomic doorbell, u64-word bitset scans (popcount/ffs/ffz) & 0x06A7..06AC.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, Floor-0 atomic order discipline, 0x03 baton & V2 seal locked; yielding Static X -> Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Ring/Bitset Clamps & PODs         | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2F Leaf 1 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2F Leaf 1 sync layer.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A/L0 & Extern-C     : Includes prelude.h, codes.h, std/arena.h (0x01) & opens extern "C".   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, pow2 cap [2..32768], retries [1..1024], words [1..64], 0x03.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 4 valves & 8B cfg + 16B ring + 8B latch/db + 20B card.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience sync model + verified class=c_header intake posture.    | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2F Leaf 1 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across algo_fmt.h/std.h while anchoring clangd to ring_bitset.h.              | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_STD_RING_BITSET_H outside !__ASSEMBLER__ for full GAS .S parity.      | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2F Leaf 1 pow2 SPSC ring, SeqLatch, 64b doorbell & u64 bitset ABI. */                 // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_STD_RING_BITSET_H                                                                    // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_STD_RING_BITSET_H                                                                  // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0/2A/Leaf 0 Intake & Extern-C Guard | Z=0 FIREWALL ]---------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 prelude.h, Floor 2A codes.h & Leaf 0 std/arena.h (0x01) & opens extern "C".           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict linear DAG (Leaf 1 -> Leaf 0 -> Floor 2A/0) and preserves pure GAS .S builds.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all 3 ASM-safe bases before !__ASSEMBLER__ so ASM inherits Rev 5 & 0x03 cumulative mask.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/std/arena.h"                                                                                       // | || [O.2] ARENA     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Ring/SeqLatch/Bitset Bounds, Mode & Baton | Z=0 AXIOMS ]-------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, ring pow2 [2..32768], retries [1..1024], bitset [1..64], mode bits & 0x02/0x03 baton.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across Block 3..5 SPSC/SeqLatch/doorbell/bitset ops & negative probes.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 1 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Ring/SeqLatch/Bitset Bounds, Mode & Baton Pins ]---------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2F Leaf 1 ring_bitset ABI interface revision pin (Rev 5). */                              // | || [O.3.1] DOC_REV ||
#define OMNI_RING_BITSET_INTERFACE_REV OMNI_U_CONST(5)                                                             // ==| || [PIN] REV=5     ||
#if (OMNI_STD_INTERFACE_REV != OMNI_RING_BITSET_INTERFACE_REV)                                                       // | || [O.3.1] CLM_SRV ||
#error "O.3 OMNI_STD_INTERFACE_REV diverged from OMNI_RING_BITSET_INTERFACE_REV (5)"                                 // | || [O.3.1] ERR_SRV ||
#endif                                                                                                               // | || [O.3.1] END_SRV ||
/** @brief Immutable minimum power-of-two SPSC ring capacity clamp (2 slots). */                                     // | || [O.3.1] DOC_RMN ||
#define OMNI_RING_CAP_MIN_ABS OMNI_U_CONST(2)                                                                        // | || [PIN] RMN=2     ||
/** @brief Quarantined default power-of-two SPSC ring capacity (4096 slots). */                                      // | || [O.3.1] DOC_RDF ||
#define OMNI_RING_CAP_DEFAULT_ABS OMNI_U_CONST(4096)                                                                 // | || [PIN] RDF=4096  ||
/** @brief Immutable maximum power-of-two SPSC ring capacity clamp (32768 slots, u16-safe). */                       // | || [O.3.1] DOC_RMX ||
#define OMNI_RING_CAP_MAX_ABS OMNI_U_CONST(32768)                                                                    // | || [PIN] RMX=32768 ||
/** @brief Immutable minimum SeqLatch bounded snapshot retry clamp (1). */                                           // | || [O.3.1] DOC_SMN ||
#define OMNI_SEQLATCH_RETRIES_MIN_ABS OMNI_U_CONST(1)                                                                // | || [PIN] SMN=1     ||
/** @brief Quarantined default SeqLatch bounded snapshot retry ceiling (128). */                                     // | || [O.3.1] DOC_SDF ||
#define OMNI_SEQLATCH_RETRIES_DEFAULT_ABS OMNI_U_CONST(128)                                                          // | || [PIN] SDF=128   ||
/** @brief Immutable maximum SeqLatch bounded snapshot retry clamp (4096). */                                        // | || [O.3.1] DOC_SMX ||
#define OMNI_SEQLATCH_RETRIES_MAX_ABS OMNI_U_CONST(4096)                                                             // | || [PIN] SMX=4096  ||
/** @brief Immutable minimum 64-bit word count per fixed bitset (1 word = 64 bits). */                               // | || [O.3.1] DOC_BMN ||
#define OMNI_BITSET_WORDS_MIN_ABS OMNI_U_CONST(1)                                                                    // | || [PIN] BMN=1     ||
/** @brief Quarantined default 64-bit word count per fixed bitset (64 words = 4096 bits). */                         // | || [O.3.1] DOC_BDF ||
#define OMNI_BITSET_WORDS_DEFAULT_ABS OMNI_U_CONST(64)                                                               // | || [PIN] BDF=64    ||
/** @brief Immutable maximum 64-bit word count per fixed bitset (128 words = 8192 bits). */                          // | || [O.3.1] DOC_BMX ||
#define OMNI_BITSET_WORDS_MAX_ABS OMNI_U_CONST(128)                                                                  // | || [PIN] BMX=128   ||
/** @brief Bits per uint64_t word in bitset & atomic doorbell (64). */                                               // | || [O.3.1] DOC_BPW ||
#define OMNI_RING_BITSET_BITS_PER_WORD OMNI_U_CONST(64)                                                              // | || [PIN] BPW=64    ||
/** @brief Mode lane bit 0: pow2 SPSC ring cursor & u64 FIFO active (0x01). */                                       // | || [O.3.1] DOC_M0  ||
#define OMNI_RING_BITSET_MODE_RING OMNI_U_CONST(0x01)                                                                // | || [PIN] MODE_RNG  ||
/** @brief Mode lane bit 1: 64-bit SeqLatch & bounded snapshot active (0x02). */                                     // | || [O.3.1] DOC_M1  ||
#define OMNI_RING_BITSET_MODE_SEQLATCH OMNI_U_CONST(0x02)                                                            // | || [PIN] MODE_SEQ  ||
/** @brief Mode lane bit 2: 64b doorbell & fixed u64 bitset ops active (0x04). */                                    // | || [O.3.1] DOC_M2  ||
#define OMNI_RING_BITSET_MODE_DOORBELL_BITSET OMNI_U_CONST(0x04)                                                     // | || [PIN] MODE_DBB  ||
/** @brief Mode lane bit 3: mandatory ORDER_LOCK armed (0x08). */                                                    // | || [O.3.1] DOC_M3  ||
#define OMNI_RING_BITSET_MODE_ORDER_LOCK OMNI_U_CONST(0x08)                                                        // ==| || [PIN] ORD_LOCK  ||
/** @brief Full 4-lane Leaf 1 ring_bitset mode mask (0x0F). */                                                       // | || [O.3.1] DOC_MAL ||
#define OMNI_RING_BITSET_MODE_ALL OMNI_U_CONST(0x0F)                                                               // ==| || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_RING_BITSET_MODE_ALL (4). */                                     // | || [O.3.1] DOC_MCT ||
#define OMNI_RING_BITSET_MODE_COUNT OMNI_U_CONST(4)                                                                  // | || [PIN] MODES=4   ||
/** @brief Required upstream Leaf 0 arena.h cumulative mask (0x01). */                                               // | || [O.3.1] DOC_UP0 ||
#define OMNI_RING_BITSET_UPSTREAM_ARENA_MASK OMNI_U_CONST(0x01)                                                      // | || [PIN] UP_ARN_01 ||
/** @brief Floor 2F Leaf 1 own DAG bit (0x02 = ring_bitset.h). */                                                    // | || [O.3.1] DOC_LBT ||
#define OMNI_RING_BITSET_LEAF_BIT OMNI_U_CONST(0x02)                                                                 // | || [PIN] LEAF_02   ||
/** @brief Floor 2F Leaf 1 baton bit handed forward to algo_fmt.h & std.h (0x02). */                                 // | || [O.3.1] DOC_BTB ||
#define OMNI_RING_BITSET_BATON_BIT OMNI_RING_BITSET_LEAF_BIT                                                       // ==| || [PIN] BATON_02  ||
/** @brief Cumulative Floor 2F mask through Leaf 1 (arena|ring_bitset = 0x03). */                                    // | || [O.3.1] DOC_CMK ||
#define OMNI_RING_BITSET_CUMULATIVE_MASK OMNI_U_CONST(0x03)                                                        // ==| || [PIN] CUMUL_03  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x03). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_RING_BITSET_BATON_MASK OMNI_RING_BITSET_CUMULATIVE_MASK                                                 // | || [PIN] BMASK_03  ||
/** @brief Exact ABI byte size of omnicode_ring_bitset_cfg_t POD (8 B, 0 pad). */                                    // | || [O.3.1] DOC_CFB ||
#define OMNI_RING_BITSET_CFG_BYTES OMNI_U_CONST(8)                                                                   // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of omnicode_spsc_ring_t POD (16 B, 0 pad). */                                         // | || [O.3.1] DOC_RGB ||
#define OMNI_SPSC_RING_BYTES OMNI_U_CONST(16)                                                                        // | || [PIN] RING_16B  ||
/** @brief Exact ABI byte size of omnicode_seqlatch_t POD (8 B, 0 pad). */                                           // | || [O.3.1] DOC_SQB ||
#define OMNI_SEQLATCH_BYTES OMNI_U_CONST(8)                                                                          // | || [PIN] SEQL_8B   ||
/** @brief Exact ABI byte size of omnicode_doorbell_t POD (8 B, 0 pad). */                                           // | || [O.3.1] DOC_DBB ||
#define OMNI_DOORBELL_BYTES OMNI_U_CONST(8)                                                                          // | || [PIN] DOOR_8B   ||
/** @brief Exact ABI byte size of omnicode_ring_bitset_flight_card_t POD (20 B, 0 pad). */                           // | || [O.3.1] DOC_FCB ||
#define OMNI_RING_BITSET_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                          // | || [PIN] FC_20B    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Golden Vectors & Fault Probes (!__ASSEMBLER__) ]-------------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2F Leaf 1 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_ring_bitset_axioms {                                                                                   // | || [O.3.2] EN_AX   ||
  OMNI_RING_BITSET_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 1 ABI version pin. */                            // | || [AX] REV=5      ||
  OMNI_RING_BITSET_AXIOM_CFG_BYTES = 8,   /**< Fixed 8-byte Leaf 1 policy POD size. */                               // | || [AX] CFG=8      ||
  OMNI_RING_BITSET_AXIOM_RING_BYTES = 16, /**< Fixed 16-byte SPSC ring cursor POD size. */                           // | || [AX] RING=16    ||
  OMNI_RING_BITSET_AXIOM_SEQ_BYTES = 8,   /**< Fixed 8-byte SeqLatch POD size. */                                    // | || [AX] SEQ=8      ||
  OMNI_RING_BITSET_AXIOM_DB_BYTES = 8,    /**< Fixed 8-byte atomic doorbell POD size. */                             // | || [AX] DB=8       ||
  OMNI_RING_BITSET_AXIOM_FC_BYTES = 20,   /**< Fixed 20-byte Leaf 1 Flight Card size. */                             // | || [AX] FC=20      ||
  OMNI_RING_BITSET_AXIOM_BATON = 0x02,    /**< Floor 2F Leaf 1 own baton bit (0x02). */                              // | || [AX] BATON=0X02 ||
  OMNI_RING_BITSET_AXIOM_CUMUL = 0x03     /**< Cumulative Floor 2F mask (0x03). */                                   // | || [AX] CUMUL=0X03 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Void 16-bit revision poison sentinel (0xFFFF) tripping NULL:HALT (0x06A7). */                             // | || [O.3.2] DOC_V16 ||
#define OMNI_RING_BITSET_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                 // | || [PIN] VOID_16   ||
/** @brief Void zero revision probe (0) tripping NULL:HALT (0x06A7). */                                              // | || [O.3.2] DOC_V0  ||
#define OMNI_RING_BITSET_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                       // | || [PIN] VOID_0    ||
/** @brief Stale Rev 4 probe verifying -1:ROLLBACK on revision skew (0x06AA). */                                     // | || [O.3.2] DOC_ST4 ||
#define OMNI_RING_BITSET_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                      // | || [PIN] STALE_R4  ||
/** @brief Disarmed ORDER_LOCK mode mask (0x07) proving fail-closed NULL:HALT (0x06A8). */                           // | || [O.3.2] DOC_BNL ||
#define OMNI_RING_BITSET_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                // | || [PIN] NO_LK_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits (0x06AB). */                             // | || [O.3.2] DOC_BMH ||
#define OMNI_RING_BITSET_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                              // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = RING|SEQLATCH|ORDER_LOCK) -> 0:AWAIT (0x06AC). */                        // | || [O.3.2] DOC_NRW ||
#define OMNI_RING_BITSET_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                 // | || [PIN] NRW_0B    ||
/** @brief Invalid non-pow2 ring capacity probe (3) proving -1:ROLLBACK (0x06A9/0x06AB). */                          // | || [O.3.2] DOC_BC3 ||
#define OMNI_RING_BITSET_BAD_CAP_3 ((uint16_t)OMNI_U_CONST(3))                                                       // | || [PIN] BAD_CAP3  ||
/** @brief Out-of-range SeqLatch retry probe (4097 > 4096) proving -1:ROLLBACK (0x06AB). */                          // | || [O.3.2] DOC_BSR ||
#define OMNI_RING_BITSET_OOB_RETRIES ((uint16_t)OMNI_U_CONST(4097))                                                  // | || [PIN] OOB_RTR   ||
/** @brief Out-of-range bitset word count probe (129 > 128) proving -1:ROLLBACK (0x06AB). */                         // | || [O.3.2] DOC_BBW ||
#define OMNI_RING_BITSET_OOB_WORDS ((uint8_t)OMNI_U_CONST(129))                                                      // | || [PIN] OOB_WRD   ||
/** @brief Canary 16-bit tag (0xCAFE) proving zero mutation on faulted cfg sinks. */                                 // | || [O.3.2] DOC_C16 ||
#define OMNI_RING_BITSET_CANARY_U16 ((uint16_t)OMNI_U_CONST(0xCAFE))                                                 // | || [PIN] CANARY16  ||
/** @brief Golden self-audit witnesses matching std.toml [golden_vectors]. */                                        // | || [O.3.2] DOC_VEC ||
#define OMNI_RING_VEC_CAP ((uint32_t)OMNI_U_CONST(4))                                                                // | || [PIN] VEC_CAP4  ||
#define OMNI_RING_VEC_WRAP_HEAD ((uint32_t)0xFFFFFFFEUL)                                                             // | || [PIN] VEC_WRP   ||
#define OMNI_DOORBELL_VEC_BIT0 ((uint64_t)0x01ULL)                                                                   // | || [PIN] VEC_DB0   ||
#define OMNI_DOORBELL_VEC_BIT2 ((uint64_t)0x04ULL)                                                                   // | || [PIN] VEC_DB2   ||
#define OMNI_DOORBELL_VEC_BIT2_IDX ((uint32_t)OMNI_U_CONST(2))                                                       // | || [PIN] VEC_DB2I  ||
#define OMNI_DOORBELL_VEC_MASK ((uint64_t)0x05ULL)                                                                   // | || [PIN] VEC_DBM   ||
#define OMNI_BITSET_VEC_WORDS ((size_t)OMNI_U_CONST(2))                                                              // | || [PIN] VEC_BSW   ||
#define OMNI_BITSET_VEC_B0 ((uint32_t)OMNI_U_CONST(2))                                                               // | || [PIN] VEC_B2    ||
#define OMNI_BITSET_VEC_B1 ((uint32_t)OMNI_U_CONST(65))                                                              // | || [PIN] VEC_B65   ||
#define OMNI_BITSET_VEC_B2 ((uint32_t)OMNI_U_CONST(127))                                                             // | || [PIN] VEC_B127  ||
#define OMNI_BITSET_VEC_POP ((uint32_t)OMNI_U_CONST(3))                                                              // | || [PIN] VEC_POP3  ||
#define OMNI_BITSET_VEC_OOB ((uint32_t)OMNI_U_CONST(128))                                                            // | || [PIN] VEC_OOB   ||
#define OMNI_BITSET_VEC_RUN_START ((uint32_t)OMNI_U_CONST(60))                                                       // | || [PIN] VEC_RST   ||
#define OMNI_BITSET_VEC_RUN_LEN ((uint32_t)OMNI_U_CONST(8))                                                          // | || [PIN] VEC_RLN   ||
#define OMNI_BITSET_VEC_FILL_BITS ((uint32_t)OMNI_U_CONST(70))                                                       // | || [PIN] VEC_F70   ||
#define OMNI_RING_VEC_BYTES_STRIDE ((size_t)OMNI_U_CONST(4))                                                         // | || [PIN] VEC_STR4  ||
#define OMNI_RING_VEC_BYTES_VAL ((uint32_t)0x11223344UL)                                                             // | || [PIN] VEC_BVAL  ||
#define OMNI_SEQLATCH_ODD_BIT ((uint64_t)1ULL)                                                                       // | || [PIN] SEQ_ODD   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Ring/Bitset Policy Clamps & 8B/16B/20B Fixed PODs | Z=0 FALLBACK ]------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 4 Leaf 1 valves & defines 8B/16B/8B/8B/20B fixed-width PODs.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps ring cap, SeqLatch retries & bitset words tunable inside O.3 walls with 32/64-bit ABI parity. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 4 valves; O.4.3 emits enums, PODs & provenance helpers.           | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 1 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_RING_BITSET_HAS_GEN_CONFIG 1                                                                            // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_RING_BITSET_HAS_GEN_CONFIG                                                                              // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_RING_BITSET_HAS_GEN_CONFIG 0                                                                            // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2F Leaf 1 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_RING_BITSET_HAS_GEN_CONFIG                                                  // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_RING_BITSET_DEF_MODE_MASK) && defined(OMNI_RING_BITSET_DEF_MODE_HEX)                               // | || [O.4.1] BR_HEX  ||
/** @brief Bridge generated bedrock_config.gen.h OMNI_RING_BITSET_DEF_MODE_HEX to mode mask. */                      // | || [O.4.1] DOC_BHX ||
#define OMNI_RING_BITSET_DEF_MODE_MASK OMNI_RING_BITSET_DEF_MODE_HEX                                                 // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if !defined(OMNI_RING_BITSET_DEF_MODE_MASK) && defined(OMNI_RING_BITSET_DEF_MODE)                                   // | || [O.4.1] BR_MOD  ||
/** @brief Bridge CLI short-form OMNI_RING_BITSET_DEF_MODE into DEF_MODE_MASK valve. */                              // | || [O.4.1] DOC_BRM ||
#define OMNI_RING_BITSET_DEF_MODE_MASK OMNI_RING_BITSET_DEF_MODE                                                     // | || [O.4.1] SET_BRM ||
#endif                                                                                                               // | || [O.4.1] END_BRM ||
#if (OMNI_RING_BITSET_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                       // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_RING_BITSET_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_RING_BITSET_DEF_MODE_MASK) || defined(OMNI_RING_MAX_CAP_POW2)                                     // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or RING_MAX_CAP_POW2 was set. */                         // | || [O.4.1] DOC_IN2 ||
#define OMNI_RING_BITSET_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_SEQLATCH_MAX_RETRIES) || defined(OMNI_BITSET_MAX_WORDS)                                           // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D SEQLATCH_MAX_RETRIES or BITSET_MAX_WORDS was set. */                   // | || [O.4.1] DOC_IN3 ||
#define OMNI_RING_BITSET_CFG_INJECTED 1                                                                              // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 ring_bitset fallback applies. */                       // | || [O.4.1] DOC_IN0 ||
#define OMNI_RING_BITSET_CFG_INJECTED 0                                                                              // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Ring/Bitset Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_RING_BITSET_DEF_MODE_MASK                                                                               // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 1 mode mask (default 0x0F; bit 3 ORDER_LOCK mandatory). */                       // | || [O.4.2] DOC_MOD ||
#define OMNI_RING_BITSET_DEF_MODE_MASK OMNI_RING_BITSET_MODE_ALL                                                     // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_RING_BITSET_DEF_MODE_MASK */                                                                          // | || [O.4.2] END_MOD ||
#ifndef OMNI_RING_MAX_CAP_POW2                                                                                       // | || [O.4.2] IF_CAP  ||
/** @brief Quarantined max pow2 SPSC ring capacity (default 4096, clamped [2..32768]). */                            // | || [O.4.2] DOC_CAP ||
#define OMNI_RING_MAX_CAP_POW2 OMNI_RING_CAP_DEFAULT_ABS                                                             // | || [DFLT] CAP=4096 ||
#endif /* OMNI_RING_MAX_CAP_POW2 */                                                                                  // | || [O.4.2] END_CAP ||
#ifndef OMNI_SEQLATCH_MAX_RETRIES                                                                                    // | || [O.4.2] IF_RTR  ||
/** @brief Quarantined max SeqLatch snapshot retry ceiling (default 128, clamped [1..4096]). */                      // | || [O.4.2] DOC_RTR ||
#define OMNI_SEQLATCH_MAX_RETRIES OMNI_SEQLATCH_RETRIES_DEFAULT_ABS                                                  // | || [DFLT] RTR=128  ||
#endif /* OMNI_SEQLATCH_MAX_RETRIES */                                                                               // | || [O.4.2] END_RTR ||
#ifndef OMNI_BITSET_MAX_WORDS                                                                                        // | || [O.4.2] IF_WRD  ||
/** @brief Quarantined max 64-bit word count per fixed bitset (default 64, clamped [1..128]). */                     // | || [O.4.2] DOC_WRD ||
#define OMNI_BITSET_MAX_WORDS OMNI_BITSET_WORDS_DEFAULT_ABS                                                          // | || [DFLT] WRD=64   ||
#endif /* OMNI_BITSET_MAX_WORDS */                                                                                   // | || [O.4.2] END_WRD ||
#if (OMNI_RING_BITSET_DEF_MODE_MASK > OMNI_RING_BITSET_MODE_ALL)                                                     // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_RING_BITSET_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                        // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_RING_BITSET_DEF_MODE_MASK & OMNI_RING_BITSET_MODE_ORDER_LOCK) == 0U)                                      // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_RING_BITSET_DEF_MODE_MASK disarmed mandatory bit 3 ORDER_LOCK (0x08)"                               // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_RING_MAX_CAP_POW2 < OMNI_RING_CAP_MIN_ABS)                                                                 // | || [O.4.2] CLM_CPL ||
#error "O.4 OMNI_RING_MAX_CAP_POW2 below O.3 floor (2)"                                                              // | || [O.4.2] ERR_CPL ||
#endif                                                                                                               // | || [O.4.2] END_CPL ||
#if (OMNI_RING_MAX_CAP_POW2 > OMNI_RING_CAP_MAX_ABS)                                                                 // | || [O.4.2] CLM_CPH ||
#error "O.4 OMNI_RING_MAX_CAP_POW2 exceeded O.3 ceiling (32768)"                                                     // | || [O.4.2] ERR_CPH ||
#endif                                                                                                               // | || [O.4.2] END_CPH ||
#if (((OMNI_RING_MAX_CAP_POW2) & ((OMNI_RING_MAX_CAP_POW2) - 1U)) != 0U)                                             // | || [O.4.2] CLM_CP2 ||
#error "O.4 OMNI_RING_MAX_CAP_POW2 must be a power of two"                                                           // | || [O.4.2] ERR_CP2 ||
#endif                                                                                                               // | || [O.4.2] END_CP2 ||
#if (OMNI_SEQLATCH_MAX_RETRIES < OMNI_SEQLATCH_RETRIES_MIN_ABS)                                                      // | || [O.4.2] CLM_RLO ||
#error "O.4 OMNI_SEQLATCH_MAX_RETRIES below O.3 floor (1)"                                                           // | || [O.4.2] ERR_RLO ||
#endif                                                                                                               // | || [O.4.2] END_CRL ||
#if (OMNI_SEQLATCH_MAX_RETRIES > OMNI_SEQLATCH_RETRIES_MAX_ABS)                                                      // | || [O.4.2] CLM_RHI ||
#error "O.4 OMNI_SEQLATCH_MAX_RETRIES exceeded O.3 ceiling (4096)"                                                   // | || [O.4.2] ERR_RHI ||
#endif                                                                                                               // | || [O.4.2] END_CRH ||
#if (OMNI_BITSET_MAX_WORDS < OMNI_BITSET_WORDS_MIN_ABS)                                                              // | || [O.4.2] CLM_WRL ||
#error "O.4 OMNI_BITSET_MAX_WORDS below O.3 floor (1)"                                                               // | || [O.4.2] ERR_WRL ||
#endif                                                                                                               // | || [O.4.2] END_CWL ||
#if (OMNI_BITSET_MAX_WORDS > OMNI_BITSET_WORDS_MAX_ABS)                                                              // | || [O.4.2] CLM_WRH ||
#error "O.4 OMNI_BITSET_MAX_WORDS exceeded O.3 ceiling (128)"                                                        // | || [O.4.2] ERR_WRH ||
#endif                                                                                                               // | || [O.4.2] END_CWH ||
// || | ---[ O.4.3: Twin-Rail Enums, 8B/16B/8B/8B/20B Fixed PODs & Provenance Helpers ]-------------------------------  | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_ring_bitset_source OMNI_ENUM_U32 {                                                             // | || [O.4.3] SRC_ENM ||
  OMNI_RING_BITSET_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                              // | || [O.4.3] SRC_FLB ||
  OMNI_RING_BITSET_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                          // | || [O.4.3] SRC_CFG ||
  OMNI_RING_BITSET_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                               // | || [O.4.3] SRC_DAT ||
  OMNI_RING_BITSET_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                              // | || [O.4.3] SRC_CFD ||
} omnicode_ring_bitset_source_t;                                                                                     // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI status for Floor 2F Leaf 1 ring/SeqLatch/doorbell/bitset (+1/0/-1/-2). */                  // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_ring_bitset_status {                                                                           // | || [O.4.3] ST_ENUM ||
  OMNI_RING_BITSET_PROCEED = 1,   /**< +1:PROCEED: full 0x0F mode, sync/bitset op & Rev 5 ok. */                     // | || [+1] PROCEED    ||
  OMNI_RING_BITSET_AWAIT = 0,     /**< 0:AWAIT: empty pop, bit miss, fallback or narrow (0x06AC). */                 // | || [0] AWAIT       ||
  OMNI_RING_BITSET_ROLLBACK = -1, /**< -1:ROLLBACK: full ring, non-pow2, contention or OOB bit. */                   // | || [-1] ROLLBACK   ||
  OMNI_RING_BITSET_HALT = -2      /**< NULL:HALT (-2): ORDER_LOCK off, void rev or Leaf 0 err. */                    // | || [NULL] HALT     ||
} omnicode_ring_bitset_status_t;                                                                                     // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_ring_bitset_cpi_signal {                                                                       // | || [O.4.3] CPI_ENM ||
  OMNI_RING_BITSET_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Floor 2F Leaf 1 sync ground clear. */                 // | || [+1] CPI_CLEAR  ||
  OMNI_RING_BITSET_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on empty/miss/injected config. */                    // | || [0] CPI_CATCH   ||
  OMNI_RING_BITSET_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on full/OOB/contention. */                 // | || [-1] CPI_THROW  ||
  OMNI_RING_BITSET_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on void/ORDER_LOCK. */                  // | || [NULL] CPI_TRIP ||
} omnicode_ring_bitset_cpi_signal_t;                                                                                 // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Leaf 1 ring_bitset policy card (2B align, 0 pad, #[repr(C)] ready). */                  // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_ring_bitset_cfg {                                                                            // | || [O.4.3] CFG_STR ||
  uint16_t interface_rev;        /**< Interface rev pinned to Rev 5 (bytes 0..1). */                                 // | || [POD] REV       ||
  uint16_t max_ring_cap;         /**< Max pow2 ring capacity in [2..32768] (bytes 2..3). */                          // | || [POD] MAX_CAP   ||
  uint16_t max_seqlatch_retries; /**< Max SeqLatch retries in [1..1024] (bytes 4..5). */                             // | || [POD] MAX_RTR   ||
  uint8_t mode_mask;             /**< Active 4-lane mask in 0x08..0x0F (byte 6). */                                  // | || [POD] MODE_MSK  ||
  uint8_t max_bitset_words;      /**< Max u64 words per fixed bitset in [1..64] (byte 7). */                         // | || [POD] MAX_WRD   ||
} omnicode_ring_bitset_cfg_t;                                                                                      // ==| || [POD] END_CFG   ||
/** @brief Stack-only 16B POD lock-free power-of-two SPSC ring cursor (0 pad). */                                    // | || [O.4.3] DOC_RNG ||
typedef struct omnicode_spsc_ring {                                                                                  // | || [O.4.3] RNG_STR ||
  uint32_t head;     /**< Producer monotonic write cursor (u32 wrap-safe, bytes 0..3). */                            // | || [POD] RNG_HED   ||
  uint32_t tail;     /**< Consumer monotonic read cursor (u32 wrap-safe, bytes 4..7). */                             // | || [POD] RNG_TAL   ||
  uint32_t capacity; /**< Power-of-two slot capacity in [2..32768] (bytes 8..11). */                                 // | || [POD] RNG_CAP   ||
  uint32_t mask;     /**< Precomputed (capacity - 1) index wrap mask (bytes 12..15). */                              // | || [POD] RNG_MSK   ||
} omnicode_spsc_ring_t;                                                                                            // ==| || [POD] END_RNG   ||
/** @brief Stack-only 8B POD versioned sequence latch (odd=writing, even=stable, 0 pad). */                          // | || [O.4.3] DOC_SEQ ||
typedef struct omnicode_seqlatch {                                                                                   // | || [O.4.3] SEQ_STR ||
  uint64_t seq; /**< Monotonic sequence counter (LSB=1 while writer mutates payload, bytes 0..7). */                 // | || [POD] SEQ_CTR   ||
} omnicode_seqlatch_t;                                                                                             // ==| || [POD] END_SEQ   ||
/** @brief Stack-only 8B POD 64-bit atomic coalescing doorbell mask (0 pad). */                                      // | || [O.4.3] DOC_DB  ||
typedef struct omnicode_doorbell {                                                                                   // | || [O.4.3] DB_STR  ||
  uint64_t pending_mask; /**< Atomic 64-bit pending signal bitmask (bytes 0..7). */                                  // | || [POD] DB_MSK    ||
} omnicode_doorbell_t;                                                                                             // ==| || [POD] END_DB    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 1 sync posture & 0x03 baton. */                              // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_ring_bitset_flight_card {                                                                    // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;        /**< Interface rev (Rev 5, bytes 0..3). */                                          // | || [FC] INTF_REV   ||
  uint16_t max_ring_cap;         /**< Resolved max pow2 ring capacity (bytes 4..5). */                               // | || [FC] MAX_CAP    ||
  uint16_t max_seqlatch_retries; /**< Resolved SeqLatch retry limit (bytes 6..7). */                                 // | || [FC] MAX_RTR    ||
  uint8_t mode_mask;             /**< Resolved active mode mask (0x08..0x0F, byte 8). */                             // | || [FC] MODE_MASK  ||
  uint8_t upstream_mask;         /**< Verified upstream Leaf 0 arena baton (0x01, byte 9). */                        // | || [FC] UPS_MASK   ||
  uint8_t source;                /**< Provenance tag (0..3, byte 10). */                                             // | || [FC] SOURCE     ||
  uint8_t commit_ok;             /**< Commit latch (1=pass/rest, 0=refused, byte 11). */                             // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;            /**< Block 4 A.1 caliper & upstream verdict (byte 12). */                           // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;          /**< Block 4 A.2 ring/latch/bitset fault verdict (byte 13). */                      // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;             /**< Block 4 A.3 live 4-Signal Quad verdict (byte 14). */                           // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;            /**< Block 4 A.4 emergence verdict (byte 15). */                                    // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;              /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                            // | || [FC] MACRO_CPI  ||
  int8_t micro_si;               /**< Micro -SI control state (+1/0/-1/-2, byte 17). */                              // | || [FC] MICRO_SI   ||
  int8_t final_t4;               /**< Composite gate meet(macro, micro) (byte 18). */                                // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;            /**< Cumulative Floor 2F baton (0x03, byte 19). */                                  // | || [FC] BATON_MSK  ||
} omnicode_ring_bitset_flight_card_t;                                                                              // ==| || [FC] END_FC     ||
/** @brief Internal compiled-default field aliases avoiding backslash continuations. */                              // | || [O.4.3] DOC_DAL ||
#define OMNI_RBS_DFLT_REV ((uint16_t)OMNI_RING_BITSET_INTERFACE_REV)                                                 // | || [O.4.3] D_REV   ||
#define OMNI_RBS_DFLT_CAP ((uint16_t)OMNI_RING_MAX_CAP_POW2)                                                         // | || [O.4.3] D_CAP   ||
#define OMNI_RBS_DFLT_RTR ((uint16_t)OMNI_SEQLATCH_MAX_RETRIES)                                                      // | || [O.4.3] D_RTR   ||
#define OMNI_RBS_DFLT_MOD ((uint8_t)OMNI_RING_BITSET_DEF_MODE_MASK)                                                  // | || [O.4.3] D_MOD   ||
#define OMNI_RBS_DFLT_WRD ((uint8_t)OMNI_BITSET_MAX_WORDS)                                                           // | || [O.4.3] D_WRD   ||
#define OMNI_RBS_DFLT_HI OMNI_RBS_DFLT_REV, OMNI_RBS_DFLT_CAP, OMNI_RBS_DFLT_RTR                                     // | || [O.4.3] D_HI    ||
#define OMNI_RBS_DFLT_LO OMNI_RBS_DFLT_MOD, OMNI_RBS_DFLT_WRD                                                        // | || [O.4.3] D_LO    ||
/** @brief Compiled active Leaf 1 ring_bitset policy card initializer (O.4.1/O.4.2). */                              // | || [O.4.3] DOC_INI ||
#define OMNI_RING_BITSET_DEFAULT_CFG {OMNI_RBS_DFLT_HI, OMNI_RBS_DFLT_LO}                                            // | || [O.4.3] DFLT_CF ||
/** @brief Baseline survival fallback field aliases pinned directly to O.3 rails. */                                 // | || [O.4.3] DOC_FBL ||
#define OMNI_RBS_FB_CAP ((uint16_t)OMNI_RING_CAP_DEFAULT_ABS)                                                        // | || [O.4.3] FB_CAP  ||
#define OMNI_RBS_FB_RTR ((uint16_t)OMNI_SEQLATCH_RETRIES_DEFAULT_ABS)                                                // | || [O.4.3] FB_RTR  ||
#define OMNI_RBS_FB_MOD ((uint8_t)OMNI_RING_BITSET_MODE_ALL)                                                         // | || [O.4.3] FB_MOD  ||
#define OMNI_RBS_FB_WRD ((uint8_t)OMNI_BITSET_WORDS_DEFAULT_ABS)                                                     // | || [O.4.3] FB_WRD  ||
#define OMNI_RBS_FB_HI OMNI_RBS_DFLT_REV, OMNI_RBS_FB_CAP, OMNI_RBS_FB_RTR                                           // | || [O.4.3] FB_HI   ||
#define OMNI_RBS_FB_LO OMNI_RBS_FB_MOD, OMNI_RBS_FB_WRD                                                              // | || [O.4.3] FB_LO   ||
/** @brief Pure baseline survival fallback ring_bitset POD initializer (O.3 defaults). */                            // | || [O.4.3] DOC_FBC ||
#define OMNI_RING_BITSET_FALLBACK_CFG {OMNI_RBS_FB_HI, OMNI_RBS_FB_LO}                                               // | || [O.4.3] FLBK_CF ||
/** @brief Return compiled active 8B Floor 2F Leaf 1 ring_bitset policy card. */                                     // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_ring_bitset_cfg_t                                                              // | || [O.4.3] RT_DCF  ||
omni_ring_bitset_default_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [O.4.3] FN_DCF  ||
  const omnicode_ring_bitset_cfg_t c = OMNI_RING_BITSET_DEFAULT_CFG;                                                 // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return pure baseline 8B survival fallback ring_bitset policy card. */                                     // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_ring_bitset_cfg_t                                                              // | || [O.4.3] RT_FCF  ||
omni_ring_bitset_fallback_cfg(void) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] FN_FCF  ||
  const omnicode_ring_bitset_cfg_t c = OMNI_RING_BITSET_FALLBACK_CFG;                                                // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_ring_bitset_source_is_valid(                                                  // | || [O.4.3] FN_SV   ||
    omnicode_ring_bitset_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_RING_BITSET_SRC_CONFIG_DATA;                                      // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_ring_bitset_source_is_fallback(                                               // | || [O.4.3] FN_SF   ||
    omnicode_ring_bitset_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SF  ||
  return src == OMNI_RING_BITSET_SRC_FALLBACK;                                                                     // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_ring_bitset_source_has_config(                                                // | || [O.4.3] FN_SC   ||
    omnicode_ring_bitset_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SC  ||
  return omni_ring_bitset_source_is_valid(src)                                                                       // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_RING_BITSET_SRC_CONFIG) != 0U);                                  // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_ring_bitset_source_has_data(                                                  // | || [O.4.3] FN_SD   ||
    omnicode_ring_bitset_source_t src) OMNI_NOEXCEPT {                                                               // | || [O.4.3] ARG_SD  ||
  return omni_ring_bitset_source_is_valid(src)                                                                       // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_RING_BITSET_SRC_DATA) != 0U);                                    // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Moves data between a producer and consumer without locks, guards shared snapshots from : || [O.5] HUMAN     ||
// ||   :   half-written reads, coalesces 64 wakeup flags, and scans bit tables for first set/zero slots cleanly.       : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Locks pow2 SPSC cap [2..32768] (u32 wrap), SeqLatch retries [1..1024],  : || [O.5] ENGINE    ||
// ||   :   64b doorbell, [1..64]-word bitset & mandatory 0x08 ORDER_LOCK over Floor 0 prelude/order.h + bits.h.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Floor 0/2A/Leaf 0 intake, ORDER_LOCK & 8B/16B/8B/8B/20B PODs locked; yielding cleanly to Block 3 Body.        : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | SPSC Ring, SeqLatch, Doorbell & Bitset    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Pow2 SPSC Ring | [B.2] SeqLatch & Doorbell | [B.3] Bitset & T4 Policy | [B.4] WHY   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only lock-free sync & bitset engine (Floor 0 order.h & bits.h).    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   SPSC Ring   : Pow2 cursor init, count/space, try_push/pop, commit & u64 convenience FIFO.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> SeqLatch/DB : 64b versioned SeqLatch + bounded byte snapshot & 64b atomic doorbell.          | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Bitset & T4 : Fixed u64-word bitset (set/clear/test/count/ffs/ffz) + 0x06A7..06AC policy.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Floor-0-Ordered Power-of-Two SPSC Ring Cursor & u64 FIFO | Z=0 SPSC ]-------------------------+ || [B.1] SPSC      ||
// || | DOC: WHAT - Manages lock-free single-producer/single-consumer ring indices & u64 payloads with u32 wrap safety. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Uses unsigned modular (head - tail) + acq/rel barriers so 32-bit wraparound never drops a slot.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Calls prelude/order.h atomic load/store (rlx/acq/rel) & prelude/bits.h omni_is_pow2_u32.            | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: SPSC Ring Init, Count/Space, Try-Index, Commit & u64 Push/Pop ]------------------------------------ | || [B.1.1] SPSC    ||
/** @brief True iff cap is a power-of-two within immutable O.3 bounds [2..32768]. */                                 // | || [B.1.1] DOC_CV  ||
OMNI_NODISCARD static inline bool omni_spsc_ring_cap_is_valid(uint32_t cap) OMNI_NOEXCEPT {                          // | || [B.1.1] FN_CV   ||
  return (cap >= (uint32_t)OMNI_RING_CAP_MIN_ABS)                                                                    // | || [B.1.1] CV_LO   ||
      && (cap <= (uint32_t)OMNI_RING_CAP_MAX_ABS) && omni_is_pow2_u32(cap);                                        // ==| || [B.1.1] CV_HI   ||
}                                                                                                                    // | || [B.1.1] END_CV  ||
/** @brief Initialize 16B pow2 SPSC ring cursor with capacity in [2..32768]. */                                      // | || [B.1.1] DOC_IN  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_spsc_ring_init(                                   // | || [B.1.1] FN_IN1  ||
    omnicode_spsc_ring_t *OMNI_RESTRICT ring, uint32_t capacity) OMNI_NOEXCEPT {                                     // | || [B.1.1] FN_IN2  ||
  if ((ring == OMNI_NULL) || !omni_spsc_ring_cap_is_valid(capacity)) {                                               // | || [B.1.1] IN_CHK  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.1.1] IN_RBK  ||
  }                                                                                                                  // | || [B.1.1] IN_END  ||
  omni_atomic_store_rlx_u32(&ring->head, 0U);                                                                        // | || [B.1.1] IN_HD   ||
  omni_atomic_store_rlx_u32(&ring->tail, 0U);                                                                        // | || [B.1.1] IN_TL   ||
  ring->capacity = capacity;                                                                                         // | || [B.1.1] IN_CAP  ||
  ring->mask = capacity - 1U;                                                                                        // | || [B.1.1] IN_MSK  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.1.1] IN_OK   ||
}                                                                                                                    // | || [B.1.1] END_IN  ||
/** @brief Return current occupied item count (head - tail) using acquire loads. */                                  // | || [B.1.1] DOC_CT  ||
OMNI_NODISCARD static inline uint32_t omni_spsc_ring_count(                                                          // | || [B.1.1] FN_CT1  ||
    const omnicode_spsc_ring_t *ring) OMNI_NOEXCEPT {                                                                // | || [B.1.1] FN_CT2  ||
  uint32_t hd = 0U;                                                                                                  // | || [B.1.1] CT_HD   ||
  uint32_t tl = 0U;                                                                                                  // | || [B.1.1] CT_TL   ||
  if (ring == OMNI_NULL) { return 0U; }                                                                              // | || [B.1.1] CT_NUL  ||
  hd = omni_atomic_load_acq_u32(&ring->head);                                                                        // | || [B.1.1] CT_LH   ||
  tl = omni_atomic_load_acq_u32(&ring->tail);                                                                        // | || [B.1.1] CT_LT   ||
  return (uint32_t)(hd - tl);                                                                                      // ==| || [B.1.1] CT_RET  ||
}                                                                                                                    // | || [B.1.1] END_CT  ||
/** @brief Return current free slot count (capacity - count) without underflow. */                                   // | || [B.1.1] DOC_SP  ||
OMNI_NODISCARD static inline uint32_t omni_spsc_ring_space(                                                          // | || [B.1.1] FN_SP1  ||
    const omnicode_spsc_ring_t *ring) OMNI_NOEXCEPT {                                                                // | || [B.1.1] FN_SP2  ||
  uint32_t used = 0U;                                                                                                // | || [B.1.1] SP_USD  ||
  if ((ring == OMNI_NULL) || (ring->capacity == 0U)) { return 0U; }                                                  // | || [B.1.1] SP_NUL  ||
  used = omni_spsc_ring_count(ring);                                                                                 // | || [B.1.1] SP_GET  ||
  return (used >= ring->capacity) ? 0U : (ring->capacity - used);                                                  // ==| || [B.1.1] SP_RET  ||
}                                                                                                                    // | || [B.1.1] END_SP  ||
/** @brief Producer slot reservation: writes slot index or returns -1:ROLLBACK when full. */                         // | || [B.1.1] DOC_TP  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_spsc_ring_try_push_idx(                           // | || [B.1.1] FN_TP1  ||
    const omnicode_spsc_ring_t *ring, uint32_t *OMNI_RESTRICT out_idx) OMNI_NOEXCEPT {                               // | || [B.1.1] FN_TP2  ||
  uint32_t hd = 0U;                                                                                                  // | || [B.1.1] TP_HD   ||
  uint32_t tl = 0U;                                                                                                  // | || [B.1.1] TP_TL   ||
  if ((ring == OMNI_NULL) || (out_idx == OMNI_NULL) || !omni_spsc_ring_cap_is_valid(ring->capacity)                  // | || [B.1.1] TP_NL1  ||
      || (ring->mask != (ring->capacity - 1U))) {                                                                    // | || [B.1.1] TP_NL2  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.1.1] TP_NRB  ||
  }                                                                                                                  // | || [B.1.1] TP_ENL  ||
  hd = omni_atomic_load_rlx_u32(&ring->head);                                                                        // | || [B.1.1] TP_LH   ||
  tl = omni_atomic_load_acq_u32(&ring->tail);                                                                        // | || [B.1.1] TP_LT   ||
  if ((uint32_t)(hd - tl) >= ring->capacity) { return OMNI_RING_BITSET_ROLLBACK; }                                   // | || [B.1.1] TP_FUL  ||
  *out_idx = hd & ring->mask;                                                                                        // | || [B.1.1] TP_WR   ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.1.1] TP_OK   ||
}                                                                                                                    // | || [B.1.1] END_TP  ||
/** @brief Producer commit: release-stores head + 1 after payload write completes. */                                // | || [B.1.1] DOC_CP  ||
static inline void omni_spsc_ring_commit_push(omnicode_spsc_ring_t *ring) OMNI_NOEXCEPT {                            // | || [B.1.1] FN_CP   ||
  uint32_t hd = 0U;                                                                                                  // | || [B.1.1] CP_HD   ||
  if (ring == OMNI_NULL) { return; }                                                                                 // | || [B.1.1] CP_NUL  ||
  hd = omni_atomic_load_rlx_u32(&ring->head);                                                                        // | || [B.1.1] CP_LH   ||
  omni_atomic_store_rel_u32(&ring->head, (uint32_t)(hd + 1U));                                                       // | || [B.1.1] CP_ST   ||
}                                                                                                                    // | || [B.1.1] END_CP  ||
/** @brief Consumer slot claim: writes slot index or returns 0:AWAIT when empty (0x06AC). */                         // | || [B.1.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_spsc_ring_try_pop_idx(                            // | || [B.1.1] FN_TG1  ||
    const omnicode_spsc_ring_t *ring, uint32_t *OMNI_RESTRICT out_idx) OMNI_NOEXCEPT {                               // | || [B.1.1] FN_TG2  ||
  uint32_t hd = 0U;                                                                                                  // | || [B.1.1] TG_HD   ||
  uint32_t tl = 0U;                                                                                                  // | || [B.1.1] TG_TL   ||
  if ((ring == OMNI_NULL) || (out_idx == OMNI_NULL) || !omni_spsc_ring_cap_is_valid(ring->capacity)                  // | || [B.1.1] TG_NL1  ||
      || (ring->mask != (ring->capacity - 1U))) {                                                                    // | || [B.1.1] TG_NL2  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.1.1] TG_NRB  ||
  }                                                                                                                  // | || [B.1.1] TG_ENL  ||
  tl = omni_atomic_load_rlx_u32(&ring->tail);                                                                        // | || [B.1.1] TG_LT   ||
  hd = omni_atomic_load_acq_u32(&ring->head);                                                                        // | || [B.1.1] TG_LH   ||
  if (hd == tl) { return OMNI_RING_BITSET_AWAIT; }                                                                   // | || [B.1.1] TG_EMP  ||
  *out_idx = tl & ring->mask;                                                                                        // | || [B.1.1] TG_WR   ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.1.1] TG_OK   ||
}                                                                                                                    // | || [B.1.1] END_TG  ||
/** @brief Consumer commit: release-stores tail + 1 after payload read completes. */                                 // | || [B.1.1] DOC_CG  ||
static inline void omni_spsc_ring_commit_pop(omnicode_spsc_ring_t *ring) OMNI_NOEXCEPT {                             // | || [B.1.1] FN_CG   ||
  uint32_t tl = 0U;                                                                                                  // | || [B.1.1] CG_TL   ||
  if (ring == OMNI_NULL) { return; }                                                                                 // | || [B.1.1] CG_NUL  ||
  tl = omni_atomic_load_rlx_u32(&ring->tail);                                                                        // | || [B.1.1] CG_LT   ||
  omni_atomic_store_rel_u32(&ring->tail, (uint32_t)(tl + 1U));                                                       // | || [B.1.1] CG_ST   ||
}                                                                                                                    // | || [B.1.1] END_CG  ||
/** @brief Push one uint64_t value into caller-owned ring slot array with release commit. */                         // | || [B.1.1] DOC_PU  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_spsc_ring_push_u64(                               // | || [B.1.1] FN_PU1  ||
    omnicode_spsc_ring_t *OMNI_RESTRICT ring,                                                                        // | || [B.1.1] FN_PU2  ||
    uint64_t *OMNI_RESTRICT slots, uint64_t val) OMNI_NOEXCEPT {                                                     // | || [B.1.1] FN_PU3  ||
  uint32_t idx = 0U;                                                                                                 // | || [B.1.1] PU_IDX  ||
  enum omnicode_ring_bitset_status st;                                                                               // | || [B.1.1] PU_ST   ||
  if ((ring == OMNI_NULL) || (slots == OMNI_NULL)) { return OMNI_RING_BITSET_ROLLBACK; }                             // | || [B.1.1] PU_NUL  ||
  st = omni_spsc_ring_try_push_idx(ring, &idx);                                                                      // | || [B.1.1] PU_TRY  ||
  if (st != OMNI_RING_BITSET_PROCEED) { return st; }                                                                 // | || [B.1.1] PU_ERR  ||
  slots[idx] = val;                                                                                                  // | || [B.1.1] PU_WR   ||
  omni_spsc_ring_commit_push(ring);                                                                                  // | || [B.1.1] PU_CMT  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.1.1] PU_OK   ||
}                                                                                                                    // | || [B.1.1] END_PU  ||
/** @brief Pop one uint64_t value from caller-owned ring slot array (0:AWAIT when empty). */                         // | || [B.1.1] DOC_PO  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_spsc_ring_pop_u64(                                // | || [B.1.1] FN_PO1  ||
    omnicode_spsc_ring_t *OMNI_RESTRICT ring, const uint64_t *OMNI_RESTRICT slots,                                   // | || [B.1.1] FN_PO2  ||
    uint64_t *OMNI_RESTRICT out_val) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_PO3  ||
  uint32_t idx = 0U;                                                                                                 // | || [B.1.1] PO_IDX  ||
  enum omnicode_ring_bitset_status st;                                                                               // | || [B.1.1] PO_ST   ||
  if ((ring == OMNI_NULL) || (slots == OMNI_NULL) || (out_val == OMNI_NULL)) {                                       // | || [B.1.1] PO_NUL  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.1.1] PO_NRB  ||
  }                                                                                                                  // | || [B.1.1] PO_ENL  ||
  st = omni_spsc_ring_try_pop_idx(ring, &idx);                                                                       // | || [B.1.1] PO_TRY  ||
  if (st != OMNI_RING_BITSET_PROCEED) { return st; }                                                                 // | || [B.1.1] PO_ERR  ||
  *out_val = slots[idx];                                                                                             // | || [B.1.1] PO_RD   ||
  omni_spsc_ring_commit_pop(ring);                                                                                   // | || [B.1.1] PO_CMT  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.1.1] PO_OK   ||
}                                                                                                                    // | || [B.1.1] END_PO  ||
/** @brief Push one fixed-stride byte record into SPSC ring (0:AWAIT when full, -2 on NULL). */                      // | || [B.1.1] DOC_PB  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_spsc_ring_push_bytes(                             // | || [B.1.1] FN_PB1  ||
    omnicode_spsc_ring_t *OMNI_RESTRICT ring, void *OMNI_RESTRICT slots_base,                                        // | || [B.1.1] FN_PB2  ||
    size_t stride, const void *elem) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_PB3  ||
  size_t total_bytes = 0U;                                                                                           // | || [B.1.1] PB_TOT  ||
  uint32_t hd = 0U;                                                                                                  // | || [B.1.1] PB_HD   ||
  uint32_t tl = 0U;                                                                                                  // | || [B.1.1] PB_TL   ||
  uint32_t idx = 0U;                                                                                                 // | || [B.1.1] PB_IDX  ||
  if ((ring == OMNI_NULL) || (slots_base == OMNI_NULL) || (elem == OMNI_NULL)) {                                     // | || [B.1.1] PB_NUL  ||
    return OMNI_RING_BITSET_HALT;                                                                                    // | || [B.1.1] PB_HLT  ||
  }                                                                                                                  // | || [B.1.1] PB_ENL  ||
  if ((stride == 0U) || !omni_spsc_ring_cap_is_valid(ring->capacity)                                                 // | || [B.1.1] PB_BD1  ||
      || (ring->mask != (ring->capacity - 1U))                                                                       // | || [B.1.1] PB_BD2  ||
      || (omni_mul_size_checked((size_t)ring->capacity, stride, &total_bytes)                                        // | || [B.1.1] PB_BD3A ||
          != OMNI_BITS_PROCEED)) {                                                                                   // | || [B.1.1] PB_BD3B ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.1.1] PB_RBK  ||
  }                                                                                                                  // | || [B.1.1] PB_EBD  ||
  hd = omni_atomic_load_rlx_u32(&ring->head);                                                                        // | || [B.1.1] PB_LH   ||
  tl = omni_atomic_load_acq_u32(&ring->tail);                                                                        // | || [B.1.1] PB_LT   ||
  if ((uint32_t)(hd - tl) >= ring->capacity) { return OMNI_RING_BITSET_AWAIT; }                                      // | || [B.1.1] PB_FUL  ||
  idx = hd & ring->mask;                                                                                             // | || [B.1.1] PB_CAL  ||
  if (omni_memcpy_bytes(((uint8_t *)slots_base) + ((size_t)idx * stride), elem, stride)                              // | || [B.1.1] PB_CP1  ||
      != OMNI_BYTES_PROCEED) {                                                                                       // | || [B.1.1] PB_CP2  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.1.1] PB_CRB  ||
  }                                                                                                                  // | || [B.1.1] PB_ECP  ||
  omni_spsc_ring_commit_push(ring);                                                                                  // | || [B.1.1] PB_CMT  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.1.1] PB_OK   ||
}                                                                                                                    // | || [B.1.1] END_PB  ||
/** @brief Pop one fixed-stride byte record from SPSC ring (0:AWAIT when empty, -2 on NULL). */                      // | || [B.1.1] DOC_GB  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_spsc_ring_pop_bytes(                              // | || [B.1.1] FN_GB1  ||
    omnicode_spsc_ring_t *OMNI_RESTRICT ring, const void *OMNI_RESTRICT slots_base,                                  // | || [B.1.1] FN_GB2  ||
    size_t stride, void *OMNI_RESTRICT out_elem) OMNI_NOEXCEPT {                                                     // | || [B.1.1] FN_GB3  ||
  size_t total_bytes = 0U;                                                                                           // | || [B.1.1] GB_TOT  ||
  uint32_t idx = 0U;                                                                                                 // | || [B.1.1] GB_IDX  ||
  enum omnicode_ring_bitset_status st;                                                                               // | || [B.1.1] GB_ST   ||
  if ((ring == OMNI_NULL) || (slots_base == OMNI_NULL) || (out_elem == OMNI_NULL)) {                                 // | || [B.1.1] GB_NUL  ||
    return OMNI_RING_BITSET_HALT;                                                                                    // | || [B.1.1] GB_HLT  ||
  }                                                                                                                  // | || [B.1.1] GB_ENL  ||
  if ((stride == 0U) || !omni_spsc_ring_cap_is_valid(ring->capacity)                                                 // | || [B.1.1] GB_BD1  ||
      || (ring->mask != (ring->capacity - 1U))                                                                       // | || [B.1.1] GB_BD2  ||
      || (omni_mul_size_checked((size_t)ring->capacity, stride, &total_bytes)                                        // | || [B.1.1] GB_BD3A ||
          != OMNI_BITS_PROCEED)) {                                                                                   // | || [B.1.1] GB_BD3B ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.1.1] GB_RBK  ||
  }                                                                                                                  // | || [B.1.1] GB_EBD  ||
  st = omni_spsc_ring_try_pop_idx(ring, &idx);                                                                       // | || [B.1.1] GB_TRY  ||
  if (st != OMNI_RING_BITSET_PROCEED) { return st; }                                                                 // | || [B.1.1] GB_ERR  ||
  if (omni_memcpy_bytes(out_elem, ((const uint8_t *)slots_base) + ((size_t)idx * stride), stride)                    // | || [B.1.1] GB_CP1  ||
      != OMNI_BYTES_PROCEED) {                                                                                       // | || [B.1.1] GB_CP2  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.1.1] GB_CRB  ||
  }                                                                                                                  // | || [B.1.1] GB_ECP  ||
  omni_spsc_ring_commit_pop(ring);                                                                                   // | || [B.1.1] GB_CMT  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.1.1] GB_OK   ||
}                                                                                                                    // | || [B.1.1] END_GB  ||
/** @brief Peek front fixed-stride byte record without advancing tail (0:AWAIT when empty). */                       // | || [B.1.1] DOC_PK  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_spsc_ring_peek_bytes(                             // | || [B.1.1] FN_PK1  ||
    const omnicode_spsc_ring_t *ring, const void *slots_base,                                                        // | || [B.1.1] FN_PK2  ||
    size_t stride, void *OMNI_RESTRICT out_elem) OMNI_NOEXCEPT {                                                     // | || [B.1.1] FN_PK3  ||
  size_t total_bytes = 0U;                                                                                           // | || [B.1.1] PK_TOT  ||
  uint32_t idx = 0U;                                                                                                 // | || [B.1.1] PK_IDX  ||
  enum omnicode_ring_bitset_status st;                                                                               // | || [B.1.1] PK_ST   ||
  if ((ring == OMNI_NULL) || (slots_base == OMNI_NULL) || (out_elem == OMNI_NULL)) {                                 // | || [B.1.1] PK_NUL  ||
    return OMNI_RING_BITSET_HALT;                                                                                    // | || [B.1.1] PK_HLT  ||
  }                                                                                                                  // | || [B.1.1] PK_ENL  ||
  if ((stride == 0U) || !omni_spsc_ring_cap_is_valid(ring->capacity)                                                 // | || [B.1.1] PK_BD1  ||
      || (ring->mask != (ring->capacity - 1U))                                                                       // | || [B.1.1] PK_BD2  ||
      || (omni_mul_size_checked((size_t)ring->capacity, stride, &total_bytes)                                        // | || [B.1.1] PK_BD3A ||
          != OMNI_BITS_PROCEED)) {                                                                                   // | || [B.1.1] PK_BD3B ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.1.1] PK_RBK  ||
  }                                                                                                                  // | || [B.1.1] PK_EBD  ||
  st = omni_spsc_ring_try_pop_idx(ring, &idx);                                                                       // | || [B.1.1] PK_TRY  ||
  if (st != OMNI_RING_BITSET_PROCEED) { return st; }                                                                 // | || [B.1.1] PK_ERR  ||
  if (omni_memcpy_bytes(out_elem, ((const uint8_t *)slots_base) + ((size_t)idx * stride), stride)                    // | || [B.1.1] PK_CP1  ||
      != OMNI_BYTES_PROCEED) {                                                                                       // | || [B.1.1] PK_CP2  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.1.1] PK_CRB  ||
  }                                                                                                                  // | || [B.1.1] PK_ECP  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.1.1] PK_OK   ||
}                                                                                                                    // | || [B.1.1] END_PK  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 64-Bit SeqLatch (Torn-Read Guard) & 64-Bit Atomic Doorbell | Z=0 SYNC ]---------------------+ || [B.2] SYNC      ||
// || | DOC: WHAT - Implements odd/even SeqLatch bounded snapshot copies & 64-bit atomic raise/poll/drain doorbells.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero unbounded spin loops: SeqLatch caps retries in [1..1024] and fails closed with -1:ROLLBACK.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Uses prelude/order.h acq/rel loads, stores, fetch_or, exchange & omni_cpu_relax().                  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: SeqLatch Version Protocol, Bounded Snapshot & 64-Bit Atomic Doorbell ]----------------------------- | || [B.2.1] SYNC    ||
/** @brief Initialize 8B SeqLatch sequence counter to stable even state (0). */                                      // | || [B.2.1] DOC_QI  ||
static inline void omni_seqlatch_init(omnicode_seqlatch_t *latch) OMNI_NOEXCEPT {                                    // | || [B.2.1] FN_QI   ||
  if (latch == OMNI_NULL) { return; }                                                                                // | || [B.2.1] QI_NUL  ||
  omni_atomic_store_rel_u64(&latch->seq, 0ULL);                                                                      // | || [B.2.1] QI_ST   ||
}                                                                                                                    // | || [B.2.1] END_QI  ||
/** @brief Writer enter: advances even sequence to odd (writer-active) with release barrier. */                      // | || [B.2.1] DOC_QB  ||
static inline void omni_seqlatch_write_begin(omnicode_seqlatch_t *latch) OMNI_NOEXCEPT {                             // | || [B.2.1] FN_QB   ||
  uint64_t cur = 0ULL;                                                                                               // | || [B.2.1] QB_CUR  ||
  if (latch == OMNI_NULL) { return; }                                                                                // | || [B.2.1] QB_NUL  ||
  cur = omni_atomic_load_rlx_u64(&latch->seq);                                                                       // | || [B.2.1] QB_LD   ||
  omni_atomic_store_rel_u64(&latch->seq, cur + 1ULL);                                                                // | || [B.2.1] QB_ST   ||
  omni_compiler_barrier();                                                                                           // | || [B.2.1] QB_BAR  ||
}                                                                                                                    // | || [B.2.1] END_QB  ||
/** @brief Writer exit: advances odd sequence to next even (stable) with release store. */                           // | || [B.2.1] DOC_QC  ||
static inline void omni_seqlatch_write_commit(omnicode_seqlatch_t *latch) OMNI_NOEXCEPT {                            // | || [B.2.1] FN_QC   ||
  uint64_t cur = 0ULL;                                                                                               // | || [B.2.1] QC_CUR  ||
  if (latch == OMNI_NULL) { return; }                                                                                // | || [B.2.1] QC_NUL  ||
  omni_compiler_barrier();                                                                                           // | || [B.2.1] QC_BAR  ||
  cur = omni_atomic_load_rlx_u64(&latch->seq);                                                                       // | || [B.2.1] QC_LD   ||
  omni_atomic_store_rel_u64(&latch->seq, cur + 1ULL);                                                                // | || [B.2.1] QC_ST   ||
}                                                                                                                    // | || [B.2.1] END_QC  ||
/** @brief Reader begin: acquire-loads sequence counter (LSB==1 indicates active writer). */                         // | || [B.2.1] DOC_QR  ||
OMNI_NODISCARD static inline uint64_t omni_seqlatch_read_begin(                                                      // | || [B.2.1] FN_QR1  ||
    const omnicode_seqlatch_t *latch) OMNI_NOEXCEPT {                                                                // | || [B.2.1] FN_QR2  ||
  if (latch == OMNI_NULL) { return OMNI_SEQLATCH_ODD_BIT; }                                                          // | || [B.2.1] QR_NUL  ||
  return omni_atomic_load_acq_u64(&latch->seq);                                                                    // ==| || [B.2.1] QR_LD   ||
}                                                                                                                    // | || [B.2.1] END_QR  ||
/** @brief Reader verify: returns true if snapshot must retry (odd start or seq changed). */                         // | || [B.2.1] DOC_QT  ||
OMNI_NODISCARD static inline bool omni_seqlatch_read_retry(                                                          // | || [B.2.1] FN_QT1  ||
    const omnicode_seqlatch_t *latch, uint64_t start_seq) OMNI_NOEXCEPT {                                            // | || [B.2.1] FN_QT2  ||
  uint64_t end_seq = 0ULL;                                                                                           // | || [B.2.1] QT_END  ||
  if ((latch == OMNI_NULL) || ((start_seq & OMNI_SEQLATCH_ODD_BIT) != 0ULL)) { return true; }                        // | || [B.2.1] QT_ODD  ||
  omni_compiler_barrier();                                                                                           // | || [B.2.1] QT_BAR  ||
  end_seq = omni_atomic_load_acq_u64(&latch->seq);                                                                   // | || [B.2.1] QT_LD   ||
  return end_seq != start_seq;                                                                                     // ==| || [B.2.1] QT_RET  ||
}                                                                                                                    // | || [B.2.1] END_QT  ||
/** @brief Tear-free bounded snapshot copy under SeqLatch (max_retries in [1..1024]). */                             // | || [B.2.1] DOC_QS  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_seqlatch_snapshot_bytes(                          // | || [B.2.1] FN_QS1  ||
    const omnicode_seqlatch_t *latch, const void *src, void *OMNI_RESTRICT dst,                                      // | || [B.2.1] FN_QS2  ||
    size_t len, uint16_t max_retries) OMNI_NOEXCEPT {                                                                // | || [B.2.1] FN_QS3  ||
  uint16_t attempt = 0U;                                                                                             // | || [B.2.1] QS_ATT  ||
  if ((latch == OMNI_NULL) || (src == OMNI_NULL) || (dst == OMNI_NULL) || (len == 0U)                                // | || [B.2.1] QS_NL1  ||
      || (max_retries < (uint16_t)OMNI_SEQLATCH_RETRIES_MIN_ABS)                                                     // | || [B.2.1] QS_NL2  ||
      || (max_retries > (uint16_t)OMNI_SEQLATCH_RETRIES_MAX_ABS)) {                                                  // | || [B.2.1] QS_NL3  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.2.1] QS_NRB  ||
  }                                                                                                                  // | || [B.2.1] QS_ENL  ||
  for (attempt = 0U; attempt < max_retries; ++attempt) {                                                             // | || [B.2.1] QS_LP   ||
    const uint64_t s0 = omni_seqlatch_read_begin(latch);                                                             // | || [B.2.1] QS_S0   ||
    if ((s0 & OMNI_SEQLATCH_ODD_BIT) != 0ULL) {                                                                      // | || [B.2.1] QS_ODD  ||
      omni_cpu_relax();                                                                                              // | || [B.2.1] QS_RLX  ||
      continue;                                                                                                      // | || [B.2.1] QS_CNT  ||
    }                                                                                                                // | || [B.2.1] QS_EOD  ||
    if (omni_memcpy_bytes(dst, src, len) != OMNI_BYTES_PROCEED) {                                                    // | || [B.2.1] QS_CPY  ||
      return OMNI_RING_BITSET_ROLLBACK;                                                                              // | || [B.2.1] QS_CRB  ||
    }                                                                                                                // | || [B.2.1] QS_ECP  ||
    if (!omni_seqlatch_read_retry(latch, s0)) { return OMNI_RING_BITSET_PROCEED; }                                   // | || [B.2.1] QS_OK   ||
    omni_cpu_relax();                                                                                                // | || [B.2.1] QS_RL2  ||
  }                                                                                                                  // | || [B.2.1] QS_ELP  ||
  return OMNI_RING_BITSET_ROLLBACK;                                                                                // ==| || [B.2.1] QS_FAIL ||
}                                                                                                                    // | || [B.2.1] END_QS  ||
/** @brief Initialize 8B atomic doorbell pending mask to 0. */                                                       // | || [B.2.1] DOC_DI  ||
static inline void omni_doorbell_init(omnicode_doorbell_t *db) OMNI_NOEXCEPT {                                       // | || [B.2.1] FN_DI   ||
  if (db == OMNI_NULL) { return; }                                                                                   // | || [B.2.1] DI_NUL  ||
  omni_atomic_store_rel_u64(&db->pending_mask, 0ULL);                                                                // | || [B.2.1] DI_ST   ||
}                                                                                                                    // | || [B.2.1] END_DI  ||
/** @brief Atomically OR signal bits into doorbell and return previous pending mask. */                              // | || [B.2.1] DOC_DR  ||
OMNI_NODISCARD static inline uint64_t omni_doorbell_raise(                                                           // | || [B.2.1] FN_DR1  ||
    omnicode_doorbell_t *db, uint64_t bits) OMNI_NOEXCEPT {                                                          // | || [B.2.1] FN_DR2  ||
  if (db == OMNI_NULL) { return 0ULL; }                                                                              // | || [B.2.1] DR_NUL  ||
  return omni_atomic_fetch_or_acq_rel_u64(&db->pending_mask, bits);                                                // ==| || [B.2.1] DR_OR   ||
}                                                                                                                    // | || [B.2.1] END_DR  ||
/** @brief Non-destructively acquire-load pending doorbell bits. */                                                  // | || [B.2.1] DOC_DP  ||
OMNI_NODISCARD static inline uint64_t omni_doorbell_poll(                                                            // | || [B.2.1] FN_DP1  ||
    const omnicode_doorbell_t *db) OMNI_NOEXCEPT {                                                                   // | || [B.2.1] FN_DP2  ||
  if (db == OMNI_NULL) { return 0ULL; }                                                                              // | || [B.2.1] DP_NUL  ||
  return omni_atomic_load_acq_u64(&db->pending_mask);                                                              // ==| || [B.2.1] DP_LD   ||
}                                                                                                                    // | || [B.2.1] END_DP  ||
/** @brief Atomically swap pending doorbell mask to 0 and return all drained bits. */                                // | || [B.2.1] DOC_DD  ||
OMNI_NODISCARD static inline uint64_t omni_doorbell_drain(omnicode_doorbell_t *db) OMNI_NOEXCEPT {                   // | || [B.2.1] FN_DD   ||
  if (db == OMNI_NULL) { return 0ULL; }                                                                              // | || [B.2.1] DD_NUL  ||
  return omni_atomic_exchange_acq_rel_u64(&db->pending_mask, 0ULL);                                                // ==| || [B.2.1] DD_SWP  ||
}                                                                                                                    // | || [B.2.1] END_DD  ||
/** @brief Lock-free claim & clear lowest pending doorbell bit [0..63] (0:AWAIT when empty). */                      // | || [B.2.1] DOC_DC  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_doorbell_claim_lowest(                            // | || [B.2.1] FN_DC1  ||
    omnicode_doorbell_t *db, uint32_t *OMNI_RESTRICT out_bit) OMNI_NOEXCEPT {                                        // | || [B.2.1] FN_DC2  ||
  uint32_t attempt = 0U;                                                                                             // | || [B.2.1] DC_ATT  ||
  if ((db == OMNI_NULL) || (out_bit == OMNI_NULL)) { return OMNI_RING_BITSET_HALT; }                                 // | || [B.2.1] DC_HLT  ||
  for (attempt = 0U; attempt < (uint32_t)OMNI_RING_BITSET_BITS_PER_WORD; ++attempt) {                                // | || [B.2.1] DC_LP   ||
    const uint64_t cur = omni_atomic_load_acq_u64(&db->pending_mask);                                                // | || [B.2.1] DC_CUR  ||
    uint32_t bit = 0U;                                                                                               // | || [B.2.1] DC_BIT  ||
    uint64_t mask = 0ULL;                                                                                            // | || [B.2.1] DC_MSK  ||
    uint64_t prev = 0ULL;                                                                                            // | || [B.2.1] DC_PRV  ||
    if (cur == 0ULL) { return OMNI_RING_BITSET_AWAIT; }                                                              // | || [B.2.1] DC_EMP  ||
    bit = (uint32_t)omni_ctz64(cur);                                                                                 // | || [B.2.1] DC_CTZ  ||
    mask = 1ULL << bit;                                                                                              // | || [B.2.1] DC_SHF  ||
    prev = omni_atomic_fetch_and_acq_rel_u64(&db->pending_mask, ~mask);                                              // | || [B.2.1] DC_AND  ||
    if ((prev & mask) != 0ULL) {                                                                                     // | || [B.2.1] DC_WIN  ||
      *out_bit = bit;                                                                                                // | || [B.2.1] DC_WR   ||
      return OMNI_RING_BITSET_PROCEED;                                                                               // | || [B.2.1] DC_OK   ||
    }                                                                                                                // | || [B.2.1] DC_EWN  ||
    omni_cpu_relax();                                                                                                // | || [B.2.1] DC_RLX  ||
  }                                                                                                                  // | || [B.2.1] DC_ELP  ||
  return OMNI_RING_BITSET_ROLLBACK;                                                                                // ==| || [B.2.1] DC_RBK  ||
}                                                                                                                    // | || [B.2.1] END_DC  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Fixed u64-Word Bitset & Twin-Rail Policy Resolver (0x06A7..0x06AC) | Z=0 BITSET ]-------------+ || [B.3] BITSET_T4 ||
// || | DOC: WHAT - Provides bounded [1..64]-word u64 bitset ops (set/clear/test/count/ffs/ffz) + Leaf 1 T4 resolver.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Uses prelude/bits.h omni_popcount64/omni_ctz64 for deterministic O(W) bit scans with zero UB.       | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 implements bitset ops; B.3.2 pins meet-lattice, rail maps & atomic 8B cfg resolver.           | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Fixed u64-Word Bitset Operations (Zero, Set, Clear, Test, Count, FFS & FFZ) ]---------------------- | || [B.3.1] BITSET  ||
/** @brief True iff word count lies inside immutable O.3 bitset bounds [1..64]. */                                   // | || [B.3.1] DOC_WV  ||
OMNI_NODISCARD static inline bool omni_bitset_words_valid(size_t word_count) OMNI_NOEXCEPT {                         // | || [B.3.1] FN_WV   ||
  return (word_count >= (size_t)OMNI_BITSET_WORDS_MIN_ABS)                                                           // | || [B.3.1] WV_LO   ||
      && (word_count <= (size_t)OMNI_BITSET_WORDS_MAX_ABS);                                                        // ==| || [B.3.1] WV_HI   ||
}                                                                                                                    // | || [B.3.1] END_WV  ||
/** @brief Zero all word_count 64-bit words of caller-owned fixed bitset via omni_zero_bytes. */                     // | || [B.3.1] DOC_BZ  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_zero(                                      // | || [B.3.1] FN_BZ1  ||
    uint64_t *OMNI_RESTRICT words, size_t word_count) OMNI_NOEXCEPT {                                                // | || [B.3.1] FN_BZ2  ||
  if ((words == OMNI_NULL) || !omni_bitset_words_valid(word_count)) {                                                // | || [B.3.1] BZ_CHK  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] BZ_RBK  ||
  }                                                                                                                  // | || [B.3.1] BZ_END  ||
  omni_zero_bytes(words, word_count * sizeof(uint64_t));                                                             // | || [B.3.1] BZ_LP   ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] BZ_OK   ||
}                                                                                                                    // | || [B.3.1] END_BZ  ||
/** @brief Set bit_idx inside [0 .. word_count*64 - 1] (OOB -> -1:ROLLBACK 0x06A9). */                               // | || [B.3.1] DOC_BS  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_set(                                       // | || [B.3.1] FN_BS1  ||
    uint64_t *OMNI_RESTRICT words, size_t word_count, uint32_t bit_idx) OMNI_NOEXCEPT {                              // | || [B.3.1] FN_BS2  ||
  const uint32_t bpw = (uint32_t)OMNI_RING_BITSET_BITS_PER_WORD;                                                     // | || [B.3.1] BS_BPW  ||
  size_t w_i = 0U;                                                                                                   // | || [B.3.1] BS_WI   ||
  if ((words == OMNI_NULL) || !omni_bitset_words_valid(word_count)) {                                                // | || [B.3.1] BS_CHK  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] BS_RBK  ||
  }                                                                                                                  // | || [B.3.1] BS_END  ||
  w_i = (size_t)(bit_idx / bpw);                                                                                     // | || [B.3.1] BS_WCL  ||
  if (w_i >= word_count) { return OMNI_RING_BITSET_ROLLBACK; }                                                       // | || [B.3.1] BS_OOB  ||
  words[w_i] |= (1ULL << (bit_idx % bpw));                                                                           // | || [B.3.1] BS_OR   ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] BS_OK   ||
}                                                                                                                    // | || [B.3.1] END_BS  ||
/** @brief Clear bit_idx inside [0 .. word_count*64 - 1] (OOB -> -1:ROLLBACK 0x06A9). */                             // | || [B.3.1] DOC_BC  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_clear(                                     // | || [B.3.1] FN_BC1  ||
    uint64_t *OMNI_RESTRICT words, size_t word_count, uint32_t bit_idx) OMNI_NOEXCEPT {                              // | || [B.3.1] FN_BC2  ||
  const uint32_t bpw = (uint32_t)OMNI_RING_BITSET_BITS_PER_WORD;                                                     // | || [B.3.1] BC_BPW  ||
  size_t w_i = 0U;                                                                                                   // | || [B.3.1] BC_WI   ||
  if ((words == OMNI_NULL) || !omni_bitset_words_valid(word_count)) {                                                // | || [B.3.1] BC_CHK  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] BC_RBK  ||
  }                                                                                                                  // | || [B.3.1] BC_END  ||
  w_i = (size_t)(bit_idx / bpw);                                                                                     // | || [B.3.1] BC_WCL  ||
  if (w_i >= word_count) { return OMNI_RING_BITSET_ROLLBACK; }                                                       // | || [B.3.1] BC_OOB  ||
  words[w_i] &= ~(1ULL << (bit_idx % bpw));                                                                          // | || [B.3.1] BC_AND  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] BC_OK   ||
}                                                                                                                    // | || [B.3.1] END_BC  ||
/** @brief Test bit_idx inside [0 .. word_count*64 - 1] and write boolean result to out_is_set. */                   // | || [B.3.1] DOC_BT  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_test(                                      // | || [B.3.1] FN_BT1  ||
    const uint64_t *words, size_t word_count, uint32_t bit_idx,                                                      // | || [B.3.1] FN_BT2  ||
    bool *OMNI_RESTRICT out_is_set) OMNI_NOEXCEPT {                                                                  // | || [B.3.1] FN_BT3  ||
  const uint32_t bpw = (uint32_t)OMNI_RING_BITSET_BITS_PER_WORD;                                                     // | || [B.3.1] BT_BPW  ||
  size_t w_i = 0U;                                                                                                   // | || [B.3.1] BT_WI   ||
  if ((words == OMNI_NULL) || (out_is_set == OMNI_NULL) || !omni_bitset_words_valid(word_count)) {                   // | || [B.3.1] BT_CHK  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] BT_RBK  ||
  }                                                                                                                  // | || [B.3.1] BT_ECH  ||
  w_i = (size_t)(bit_idx / bpw);                                                                                     // | || [B.3.1] BT_WCL  ||
  if (w_i >= word_count) { return OMNI_RING_BITSET_ROLLBACK; }                                                       // | || [B.3.1] BT_OOB  ||
  *out_is_set = ((words[w_i] & (1ULL << (bit_idx % bpw))) != 0ULL);                                                  // | || [B.3.1] BT_WR   ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] BT_OK   ||
}                                                                                                                    // | || [B.3.1] END_BT  ||
/** @brief Count total set bits across word_count u64 words via prelude/bits.h omni_popcount64. */                   // | || [B.3.1] DOC_BP  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_count(                                     // | || [B.3.1] FN_BP1  ||
    const uint64_t *words, size_t word_count, uint32_t *OMNI_RESTRICT out_count) OMNI_NOEXCEPT {                     // | || [B.3.1] FN_BP2  ||
  size_t i = 0U;                                                                                                     // | || [B.3.1] BP_I    ||
  uint32_t acc = 0U;                                                                                                 // | || [B.3.1] BP_ACC  ||
  if ((words == OMNI_NULL) || (out_count == OMNI_NULL) || !omni_bitset_words_valid(word_count)) {                    // | || [B.3.1] BP_CHK  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] BP_RBK  ||
  }                                                                                                                  // | || [B.3.1] BP_ECH  ||
  for (i = 0U; i < word_count; ++i) { acc += (uint32_t)omni_popcount64(words[i]); }                                  // | || [B.3.1] BP_LP   ||
  *out_count = acc;                                                                                                  // | || [B.3.1] BP_WR   ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] BP_OK   ||
}                                                                                                                    // | || [B.3.1] END_BP  ||
/** @brief Find lowest set bit index via omni_ctz64; returns 0:AWAIT (0x06AC) if all bits are 0. */                  // | || [B.3.1] DOC_FS  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_ffs(                                       // | || [B.3.1] FN_FS1  ||
    const uint64_t *words, size_t word_count, uint32_t *OMNI_RESTRICT out_bit) OMNI_NOEXCEPT {                       // | || [B.3.1] FN_FS2  ||
  const uint32_t bpw = (uint32_t)OMNI_RING_BITSET_BITS_PER_WORD;                                                     // | || [B.3.1] FS_BPW  ||
  size_t i = 0U;                                                                                                     // | || [B.3.1] FS_I    ||
  if ((words == OMNI_NULL) || (out_bit == OMNI_NULL) || !omni_bitset_words_valid(word_count)) {                      // | || [B.3.1] FS_CHK  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] FS_RBK  ||
  }                                                                                                                  // | || [B.3.1] FS_ECH  ||
  for (i = 0U; i < word_count; ++i) {                                                                                // | || [B.3.1] FS_LP   ||
    if (words[i] != 0ULL) {                                                                                          // | || [B.3.1] FS_HIT  ||
      *out_bit = ((uint32_t)i * bpw) + (uint32_t)omni_ctz64(words[i]);                                               // | || [B.3.1] FS_WR   ||
      return OMNI_RING_BITSET_PROCEED;                                                                               // | || [B.3.1] FS_OK   ||
    }                                                                                                                // | || [B.3.1] FS_EHT  ||
  }                                                                                                                  // | || [B.3.1] FS_ELP  ||
  return OMNI_RING_BITSET_AWAIT;                                                                                   // ==| || [B.3.1] FS_AWT  ||
}                                                                                                                    // | || [B.3.1] END_FS  ||
/** @brief Find lowest zero bit index via omni_ctz64(~w); returns 0:AWAIT (0x06AC) if all 1s. */                     // | || [B.3.1] DOC_FZ  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_ffz(                                       // | || [B.3.1] FN_FZ1  ||
    const uint64_t *words, size_t word_count, uint32_t *OMNI_RESTRICT out_bit) OMNI_NOEXCEPT {                       // | || [B.3.1] FN_FZ2  ||
  const uint32_t bpw = (uint32_t)OMNI_RING_BITSET_BITS_PER_WORD;                                                     // | || [B.3.1] FZ_BPW  ||
  size_t i = 0U;                                                                                                     // | || [B.3.1] FZ_I    ||
  if ((words == OMNI_NULL) || (out_bit == OMNI_NULL) || !omni_bitset_words_valid(word_count)) {                      // | || [B.3.1] FZ_CHK  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] FZ_RBK  ||
  }                                                                                                                  // | || [B.3.1] FZ_ECH  ||
  for (i = 0U; i < word_count; ++i) {                                                                                // | || [B.3.1] FZ_LP   ||
    const uint64_t inv = ~words[i];                                                                                  // | || [B.3.1] FZ_INV  ||
    if (inv != 0ULL) {                                                                                               // | || [B.3.1] FZ_HIT  ||
      *out_bit = ((uint32_t)i * bpw) + (uint32_t)omni_ctz64(inv);                                                    // | || [B.3.1] FZ_WR   ||
      return OMNI_RING_BITSET_PROCEED;                                                                               // | || [B.3.1] FZ_OK   ||
    }                                                                                                                // | || [B.3.1] FZ_EHT  ||
  }                                                                                                                  // | || [B.3.1] FZ_ELP  ||
  return OMNI_RING_BITSET_AWAIT;                                                                                   // ==| || [B.3.1] FZ_AWT  ||
}                                                                                                                    // | || [B.3.1] END_FZ  ||
/** @brief Fill [0..valid_bits) to 1 and clear trailing bits above valid_bits to 0. */                               // | || [B.3.1] DOC_FL  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_fill(                                      // | || [B.3.1] FN_FL1  ||
    uint64_t *OMNI_RESTRICT words, size_t word_count, uint32_t valid_bits) OMNI_NOEXCEPT {                           // | || [B.3.1] FN_FL2  ||
  const uint32_t bpw = (uint32_t)OMNI_RING_BITSET_BITS_PER_WORD;                                                     // | || [B.3.1] FL_BPW  ||
  size_t full_words = 0U;                                                                                            // | || [B.3.1] FL_FW   ||
  uint32_t rem_bits = 0U;                                                                                            // | || [B.3.1] FL_RM   ||
  size_t i = 0U;                                                                                                     // | || [B.3.1] FL_I    ||
  if (words == OMNI_NULL) { return OMNI_RING_BITSET_HALT; }                                                          // | || [B.3.1] FL_HLT  ||
  if (!omni_bitset_words_valid(word_count) || (valid_bits > ((uint32_t)word_count * bpw))) {                         // | || [B.3.1] FL_CHK  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] FL_RBK  ||
  }                                                                                                                  // | || [B.3.1] FL_ECH  ||
  full_words = (size_t)(valid_bits / bpw);                                                                           // | || [B.3.1] FL_FWC  ||
  rem_bits = valid_bits % bpw;                                                                                       // | || [B.3.1] FL_RMC  ||
  for (i = 0U; i < word_count; ++i) {                                                                                // | || [B.3.1] FL_LP   ||
    if (i < full_words) {                                                                                            // | || [B.3.1] FL_ALL  ||
      words[i] = ~(uint64_t)0ULL;                                                                                    // | || [B.3.1] FL_W1   ||
    } else if ((i == full_words) && (rem_bits > 0U)) {                                                               // | || [B.3.1] FL_PRT  ||
      words[i] = (1ULL << rem_bits) - 1ULL;                                                                          // | || [B.3.1] FL_WP   ||
    } else {                                                                                                         // | || [B.3.1] FL_ELS  ||
      words[i] = 0ULL;                                                                                               // | || [B.3.1] FL_W0   ||
    }                                                                                                                // | || [B.3.1] FL_EIF  ||
  }                                                                                                                  // | || [B.3.1] FL_ELP  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] FL_OK   ||
}                                                                                                                    // | || [B.3.1] END_FL  ||
/** @brief Write true to *out_any iff at least one bit across word_count u64 words is set. */                        // | || [B.3.1] DOC_AN  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_any(                                       // | || [B.3.1] FN_AN1  ||
    const uint64_t *words, size_t word_count, bool *OMNI_RESTRICT out_any) OMNI_NOEXCEPT {                           // | || [B.3.1] FN_AN2  ||
  size_t i = 0U;                                                                                                     // | || [B.3.1] AN_I    ||
  if ((words == OMNI_NULL) || (out_any == OMNI_NULL)) { return OMNI_RING_BITSET_HALT; }                              // | || [B.3.1] AN_HLT  ||
  if (!omni_bitset_words_valid(word_count)) { return OMNI_RING_BITSET_ROLLBACK; }                                    // | || [B.3.1] AN_RBK  ||
  for (i = 0U; i < word_count; ++i) {                                                                                // | || [B.3.1] AN_LP   ||
    if (words[i] != 0ULL) {                                                                                          // | || [B.3.1] AN_HIT  ||
      *out_any = true;                                                                                               // | || [B.3.1] AN_TR   ||
      return OMNI_RING_BITSET_PROCEED;                                                                               // | || [B.3.1] AN_OK1  ||
    }                                                                                                                // | || [B.3.1] AN_EHT  ||
  }                                                                                                                  // | || [B.3.1] AN_ELP  ||
  *out_any = false;                                                                                                  // | || [B.3.1] AN_FL   ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] AN_OK   ||
}                                                                                                                    // | || [B.3.1] END_AN  ||
/** @brief Find first contiguous run of run_len zero bits within [0..total_bits) (0:AWAIT miss). */                  // | || [B.3.1] DOC_ZR  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_find_zero_run(                             // | || [B.3.1] FN_ZR1  ||
    const uint64_t *words, size_t word_count, uint32_t total_bits,                                                   // | || [B.3.1] FN_ZR2  ||
    uint32_t run_len, uint32_t *OMNI_RESTRICT out_start_bit) OMNI_NOEXCEPT {                                         // | || [B.3.1] FN_ZR3  ||
  const uint32_t bpw = (uint32_t)OMNI_RING_BITSET_BITS_PER_WORD;                                                     // | || [B.3.1] ZR_BPW  ||
  uint32_t b = 0U;                                                                                                   // | || [B.3.1] ZR_B    ||
  uint32_t run_start = 0U;                                                                                           // | || [B.3.1] ZR_ST   ||
  uint32_t cur_run = 0U;                                                                                             // | || [B.3.1] ZR_CUR  ||
  if ((words == OMNI_NULL) || (out_start_bit == OMNI_NULL)) { return OMNI_RING_BITSET_HALT; }                        // | || [B.3.1] ZR_HLT  ||
  if (!omni_bitset_words_valid(word_count) || (total_bits > ((uint32_t)word_count * bpw))                            // | || [B.3.1] ZR_CK1  ||
      || (run_len == 0U)) {                                                                                          // | || [B.3.1] ZR_CK2  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] ZR_RBK  ||
  }                                                                                                                  // | || [B.3.1] ZR_ECK  ||
  if (run_len > total_bits) { return OMNI_RING_BITSET_AWAIT; }                                                       // | || [B.3.1] ZR_LNG  ||
  while (b < total_bits) {                                                                                           // | || [B.3.1] ZR_LP   ||
    const size_t w_i = (size_t)(b / bpw);                                                                            // | || [B.3.1] ZR_WI   ||
    const uint32_t bit_off = b % bpw;                                                                                // | || [B.3.1] ZR_BO   ||
    if ((bit_off == 0U) && (words[w_i] == ~(uint64_t)0ULL)) {                                                        // | || [B.3.1] ZR_SKP  ||
      cur_run = 0U;                                                                                                  // | || [B.3.1] ZR_SR0  ||
      b = ((total_bits - b) > bpw) ? (b + bpw) : total_bits;                                                         // | || [B.3.1] ZR_ADV  ||
      continue;                                                                                                      // | || [B.3.1] ZR_CNT  ||
    }                                                                                                                // | || [B.3.1] ZR_ESK  ||
    if ((words[w_i] & (1ULL << bit_off)) == 0ULL) {                                                                  // | || [B.3.1] ZR_ZRO  ||
      if (cur_run == 0U) { run_start = b; }                                                                          // | || [B.3.1] ZR_MRK  ||
      ++cur_run;                                                                                                     // | || [B.3.1] ZR_INC  ||
      if (cur_run == run_len) {                                                                                      // | || [B.3.1] ZR_HIT  ||
        *out_start_bit = run_start;                                                                                  // | || [B.3.1] ZR_WR   ||
        return OMNI_RING_BITSET_PROCEED;                                                                             // | || [B.3.1] ZR_OK   ||
      }                                                                                                              // | || [B.3.1] ZR_EHT  ||
    } else {                                                                                                         // | || [B.3.1] ZR_ONE  ||
      cur_run = 0U;                                                                                                  // | || [B.3.1] ZR_RST  ||
    }                                                                                                                // | || [B.3.1] ZR_EZR  ||
    ++b;                                                                                                             // | || [B.3.1] ZR_NB   ||
  }                                                                                                                  // | || [B.3.1] ZR_ELP  ||
  return OMNI_RING_BITSET_AWAIT;                                                                                   // ==| || [B.3.1] ZR_MIS  ||
}                                                                                                                    // | || [B.3.1] END_ZR  ||
/** @brief Set contiguous bit range [start_bit .. start_bit + bit_len) inside bitset bounds. */                      // | || [B.3.1] DOC_SR  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_set_range(                                 // | || [B.3.1] FN_SR1  ||
    uint64_t *OMNI_RESTRICT words, size_t word_count,                                                                // | || [B.3.1] FN_SR2  ||
    uint32_t start_bit, uint32_t bit_len) OMNI_NOEXCEPT {                                                            // | || [B.3.1] FN_SR3  ||
  const uint32_t bpw = (uint32_t)OMNI_RING_BITSET_BITS_PER_WORD;                                                     // | || [B.3.1] SR_BPW  ||
  uint32_t max_bits = 0U;                                                                                            // | || [B.3.1] SR_MAX  ||
  uint32_t k = 0U;                                                                                                   // | || [B.3.1] SR_K    ||
  if (words == OMNI_NULL) { return OMNI_RING_BITSET_HALT; }                                                          // | || [B.3.1] SR_HLT  ||
  if (!omni_bitset_words_valid(word_count)) { return OMNI_RING_BITSET_ROLLBACK; }                                    // | || [B.3.1] SR_WRD  ||
  max_bits = (uint32_t)word_count * bpw;                                                                             // | || [B.3.1] SR_MB   ||
  if ((start_bit > max_bits) || (bit_len > (max_bits - start_bit))) {                                                // | || [B.3.1] SR_OOB  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] SR_RBK  ||
  }                                                                                                                  // | || [B.3.1] SR_EOB  ||
  for (k = 0U; k < bit_len; ++k) {                                                                                   // | || [B.3.1] SR_LP   ||
    const uint32_t b = start_bit + k;                                                                                // | || [B.3.1] SR_B    ||
    words[(size_t)(b / bpw)] |= (1ULL << (b % bpw));                                                                 // | || [B.3.1] SR_OR   ||
  }                                                                                                                  // | || [B.3.1] SR_ELP  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] SR_OK   ||
}                                                                                                                    // | || [B.3.1] END_SR  ||
/** @brief Clear contiguous bit range [start_bit .. start_bit + bit_len) inside bitset bounds. */                    // | || [B.3.1] DOC_CR  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_clear_range(                               // | || [B.3.1] FN_CR1  ||
    uint64_t *OMNI_RESTRICT words, size_t word_count,                                                                // | || [B.3.1] FN_CR2  ||
    uint32_t start_bit, uint32_t bit_len) OMNI_NOEXCEPT {                                                            // | || [B.3.1] FN_CR3  ||
  const uint32_t bpw = (uint32_t)OMNI_RING_BITSET_BITS_PER_WORD;                                                     // | || [B.3.1] CR_BPW  ||
  uint32_t max_bits = 0U;                                                                                            // | || [B.3.1] CR_MAX  ||
  uint32_t k = 0U;                                                                                                   // | || [B.3.1] CR_K    ||
  if (words == OMNI_NULL) { return OMNI_RING_BITSET_HALT; }                                                          // | || [B.3.1] CR_HLT  ||
  if (!omni_bitset_words_valid(word_count)) { return OMNI_RING_BITSET_ROLLBACK; }                                    // | || [B.3.1] CR_WRD  ||
  max_bits = (uint32_t)word_count * bpw;                                                                             // | || [B.3.1] CR_MB   ||
  if ((start_bit > max_bits) || (bit_len > (max_bits - start_bit))) {                                                // | || [B.3.1] CR_OOB  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.1] CR_RBK  ||
  }                                                                                                                  // | || [B.3.1] CR_EOB  ||
  for (k = 0U; k < bit_len; ++k) {                                                                                   // | || [B.3.1] CR_LP   ||
    const uint32_t b = start_bit + k;                                                                                // | || [B.3.1] CR_B    ||
    words[(size_t)(b / bpw)] &= ~(1ULL << (b % bpw));                                                                // | || [B.3.1] CR_AND  ||
  }                                                                                                                  // | || [B.3.1] CR_ELP  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] CR_OK   ||
}                                                                                                                    // | || [B.3.1] END_CR  ||
/** @brief Write true to *out_subset iff every set bit in sub_words is also set in super_words. */                   // | || [B.3.1] DOC_SB  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_is_subset(                                 // | || [B.3.1] FN_SB1  ||
    const uint64_t *sub_words, const uint64_t *super_words, size_t word_count,                                       // | || [B.3.1] FN_SB2  ||
    bool *OMNI_RESTRICT out_subset) OMNI_NOEXCEPT {                                                                  // | || [B.3.1] FN_SB3  ||
  size_t i = 0U;                                                                                                     // | || [B.3.1] SB_I    ||
  if ((sub_words == OMNI_NULL) || (super_words == OMNI_NULL) || (out_subset == OMNI_NULL)) {                         // | || [B.3.1] SB_NUL  ||
    return OMNI_RING_BITSET_HALT;                                                                                    // | || [B.3.1] SB_HLT  ||
  }                                                                                                                  // | || [B.3.1] SB_ENL  ||
  if (!omni_bitset_words_valid(word_count)) { return OMNI_RING_BITSET_ROLLBACK; }                                    // | || [B.3.1] SB_WRD  ||
  for (i = 0U; i < word_count; ++i) {                                                                                // | || [B.3.1] SB_LP   ||
    if ((sub_words[i] & (~super_words[i])) != 0ULL) {                                                                // | || [B.3.1] SB_MIS  ||
      *out_subset = false;                                                                                           // | || [B.3.1] SB_FL   ||
      return OMNI_RING_BITSET_PROCEED;                                                                               // | || [B.3.1] SB_OK0  ||
    }                                                                                                                // | || [B.3.1] SB_EMS  ||
  }                                                                                                                  // | || [B.3.1] SB_ELP  ||
  *out_subset = true;                                                                                                // | || [B.3.1] SB_TR   ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] SB_OK   ||
}                                                                                                                    // | || [B.3.1] END_SB  ||
/** @brief Write true to *out_disjoint iff a_words and b_words share zero overlapping set bits. */                   // | || [B.3.1] DOC_DJ  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_bitset_disjoint(                                  // | || [B.3.1] FN_DJ1  ||
    const uint64_t *a_words, const uint64_t *b_words, size_t word_count,                                             // | || [B.3.1] FN_DJ2  ||
    bool *OMNI_RESTRICT out_disjoint) OMNI_NOEXCEPT {                                                                // | || [B.3.1] FN_DJ3  ||
  size_t i = 0U;                                                                                                     // | || [B.3.1] DJ_I    ||
  if ((a_words == OMNI_NULL) || (b_words == OMNI_NULL) || (out_disjoint == OMNI_NULL)) {                             // | || [B.3.1] DJ_NUL  ||
    return OMNI_RING_BITSET_HALT;                                                                                    // | || [B.3.1] DJ_HLT  ||
  }                                                                                                                  // | || [B.3.1] DJ_ENL  ||
  if (!omni_bitset_words_valid(word_count)) { return OMNI_RING_BITSET_ROLLBACK; }                                    // | || [B.3.1] DJ_WRD  ||
  for (i = 0U; i < word_count; ++i) {                                                                                // | || [B.3.1] DJ_LP   ||
    if ((a_words[i] & b_words[i]) != 0ULL) {                                                                         // | || [B.3.1] DJ_HIT  ||
      *out_disjoint = false;                                                                                         // | || [B.3.1] DJ_FL   ||
      return OMNI_RING_BITSET_PROCEED;                                                                               // | || [B.3.1] DJ_OK0  ||
    }                                                                                                                // | || [B.3.1] DJ_EHT  ||
  }                                                                                                                  // | || [B.3.1] DJ_ELP  ||
  *out_disjoint = true;                                                                                              // | || [B.3.1] DJ_TR   ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.1] DJ_OK   ||
}                                                                                                                    // | || [B.3.1] END_DJ  ||
// || | ---[ B.3.2: T4 Meet-Lattice, Rail Transducers & Atomic Policy Card Resolver (0x06A7..0x06AC) ]----------------  | || [B.3.2] POLICY  ||
/** @brief Monotone T4 meet-semilattice: HALT (-2) < ROLLBACK (-1) < AWAIT (0) < PROCEED (+1). */                    // | || [B.3.2] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_t4_meet(                              // | || [B.3.2] FN_MT1  ||
    enum omnicode_ring_bitset_status a, enum omnicode_ring_bitset_status b) OMNI_NOEXCEPT {                          // | || [B.3.2] FN_MT2  ||
  if ((a == OMNI_RING_BITSET_HALT) || (b == OMNI_RING_BITSET_HALT)                                                   // | || [B.3.2] MT_H1   ||
      || ((int)a < (int)OMNI_RING_BITSET_ROLLBACK) || ((int)b < (int)OMNI_RING_BITSET_ROLLBACK)) {                   // | || [B.3.2] MT_H2   ||
    return OMNI_RING_BITSET_HALT;                                                                                    // | || [B.3.2] MT_HR   ||
  }                                                                                                                  // | || [B.3.2] MT_HE   ||
  if ((a == OMNI_RING_BITSET_ROLLBACK) || (b == OMNI_RING_BITSET_ROLLBACK)) {                                        // | || [B.3.2] MT_RB1  ||
    return OMNI_RING_BITSET_ROLLBACK;                                                                                // | || [B.3.2] MT_RB2  ||
  }                                                                                                                  // | || [B.3.2] MT_RBE  ||
  if ((a == OMNI_RING_BITSET_AWAIT) || (b == OMNI_RING_BITSET_AWAIT)) {                                              // | || [B.3.2] MT_AW1  ||
    return OMNI_RING_BITSET_AWAIT;                                                                                   // | || [B.3.2] MT_AW2  ||
  }                                                                                                                  // | || [B.3.2] MT_AWE  ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [B.3.2] MT_RET  ||
}                                                                                                                    // | || [B.3.2] END_MT  ||
/** @brief Translate a -SI Leaf 1 status into its CPI- clarity rail value. */                                        // | || [B.3.2] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_cpi_signal omni_ring_bitset_si_to_cpi(                        // | || [B.3.2] FN_S2C  ||
    enum omnicode_ring_bitset_status st) OMNI_NOEXCEPT {                                                             // | || [B.3.2] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_RING_BITSET_PROCEED, OMNI_RING_BITSET_CPI_CLEAR);                                         // | || [B.3.2] S2C_CL  ||
  if (st == OMNI_RING_BITSET_AWAIT) { return OMNI_RING_BITSET_CPI_CATCH; }                                           // | || [B.3.2] S2C_CT  ||
  OMNI_THROW_IF(st == OMNI_RING_BITSET_ROLLBACK, OMNI_RING_BITSET_CPI_THROW);                                        // | || [B.3.2] S2C_TH  ||
  return OMNI_RING_BITSET_CPI_TRIP;                                                                                // ==| || [B.3.2] S2C_TR  ||
}                                                                                                                    // | || [B.3.2] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI control rail value. */                              // | || [B.3.2] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_cpi_to_si(                            // | || [B.3.2] FN_C2S  ||
    enum omnicode_ring_bitset_cpi_signal sig) OMNI_NOEXCEPT {                                                        // | || [B.3.2] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_RING_BITSET_CPI_CLEAR, OMNI_RING_BITSET_PROCEED);                                        // | || [B.3.2] C2S_PR  ||
  if (sig == OMNI_RING_BITSET_CPI_CATCH) { return OMNI_RING_BITSET_AWAIT; }                                          // | || [B.3.2] C2S_AW  ||
  OMNI_THROW_IF(sig == OMNI_RING_BITSET_CPI_THROW, OMNI_RING_BITSET_ROLLBACK);                                       // | || [B.3.2] C2S_RB  ||
  return OMNI_RING_BITSET_HALT;                                                                                    // ==| || [B.3.2] C2S_HL  ||
}                                                                                                                    // | || [B.3.2] END_C2S ||
/** @brief Project ground meet status onto Macro CPI- rail (injected config -> 0:CATCH). */                          // | || [B.3.2] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_cpi_signal                                                    // | || [B.3.2] RET_MFG ||
omni_ring_bitset_macro_from_ground(                                                                                  // | || [B.3.2] FN_MFG  ||
    enum omnicode_ring_bitset_status s_ground) OMNI_NOEXCEPT {                                                       // | || [B.3.2] ARG_MFG ||
  if ((s_ground == OMNI_RING_BITSET_PROCEED) && (OMNI_RING_BITSET_CFG_INJECTED > 0)) {                               // | || [B.3.2] MFG_IF  ||
    return OMNI_RING_BITSET_CPI_CATCH;                                                                               // | || [B.3.2] MFG_INJ ||
  }                                                                                                                  // | || [B.3.2] MFG_EN  ||
  return omni_ring_bitset_si_to_cpi(s_ground);                                                                     // ==| || [B.3.2] MFG_RET ||
}                                                                                                                    // | || [B.3.2] END_MFG ||
/** @brief Validate 8B Leaf 1 ring_bitset policy card (void/no-lock -> HALT; OOB -> ROLLBACK). */                    // | || [B.3.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_validate_cfg(                         // | || [B.3.2] FN_VAL  ||
    const omnicode_ring_bitset_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [B.3.2] ARG_VAL ||
  bool poison = false;                                                                                               // | || [B.3.2] V_PSN   ||
  bool bad_cfg = false;                                                                                              // | || [B.3.2] V_BAD   ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_RING_BITSET_ROLLBACK);                                                        // | || [B.3.2] V_NUL   ||
  poison = (cfg->interface_rev == OMNI_RING_BITSET_VOID_REV0)                                                        // | || [B.3.2] V_P1    ||
      || (cfg->interface_rev == OMNI_RING_BITSET_VOID_REV16)                                                         // | || [B.3.2] V_P1B   ||
      || ((cfg->mode_mask & (uint8_t)OMNI_RING_BITSET_MODE_ORDER_LOCK) == 0U);                                       // | || [B.3.2] V_P2    ||
  OMNI_TRIPWIRE_GATE(!poison, OMNI_RING_BITSET_HALT);                                                                // | || [B.3.2] V_HLT   ||
  bad_cfg = (cfg->interface_rev != (uint16_t)OMNI_RING_BITSET_INTERFACE_REV)                                         // | || [B.3.2] V_B1    ||
      || (cfg->mode_mask > (uint8_t)OMNI_RING_BITSET_MODE_ALL)                                                       // | || [B.3.2] V_B2    ||
      || !omni_spsc_ring_cap_is_valid((uint32_t)cfg->max_ring_cap)                                                   // | || [B.3.2] V_B3    ||
      || (cfg->max_seqlatch_retries < (uint16_t)OMNI_SEQLATCH_RETRIES_MIN_ABS)                                       // | || [B.3.2] V_B4    ||
      || (cfg->max_seqlatch_retries > (uint16_t)OMNI_SEQLATCH_RETRIES_MAX_ABS)                                       // | || [B.3.2] V_B5    ||
      || !omni_bitset_words_valid((size_t)cfg->max_bitset_words);                                                    // | || [B.3.2] V_B6    ||
  OMNI_THROW_IF(bad_cfg, OMNI_RING_BITSET_ROLLBACK);                                                                 // | || [B.3.2] V_RBK   ||
  OMNI_CLEAR_IF(cfg->mode_mask == (uint8_t)OMNI_RING_BITSET_MODE_ALL, OMNI_RING_BITSET_PROCEED);                     // | || [B.3.2] V_PRD   ||
  return OMNI_RING_BITSET_AWAIT;                                                                                   // ==| || [B.3.2] V_AWT   ||
}                                                                                                                    // | || [B.3.2] END_VAL ||
/** @brief Resolve Leaf 1 policy card atomically with Null-Sink Dominance & provenance tracking. */                  // | || [B.3.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_resolve_cfg_from(                     // | || [B.3.2] FN_RSF1 ||
    const omnicode_ring_bitset_cfg_t *cfg,                                                                           // | || [B.3.2] FN_RSF2 ||
    omnicode_ring_bitset_source_t caller_src,                                                                        // | || [B.3.2] FN_RSF3 ||
    omnicode_ring_bitset_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RSF4 ||
    omnicode_ring_bitset_source_t *OMNI_RESTRICT out_src                                                             // | || [B.3.2] FN_RSF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RSF6 ||
  const omnicode_ring_bitset_cfg_t def_cfg = OMNI_RING_BITSET_DEFAULT_CFG;                                           // | || [B.3.2] R_DEF   ||
  const omnicode_ring_bitset_cfg_t *const chosen = (cfg != OMNI_NULL) ? cfg : &def_cfg;                              // | || [B.3.2] R_CHS   ||
  const omnicode_ring_bitset_source_t flb_src = OMNI_CATCH_OR(                                                       // | || [B.3.2] R_FS1   ||
      OMNI_RING_BITSET_CFG_INJECTED > 0,                                                                             // | || [B.3.2] R_FS2   ||
      OMNI_RING_BITSET_SRC_CONFIG, OMNI_RING_BITSET_SRC_FALLBACK);                                                   // | || [B.3.2] R_FS3   ||
  omnicode_ring_bitset_source_t eff_src = flb_src;                                                                   // | || [B.3.2] R_ES1   ||
  enum omnicode_ring_bitset_status st = omni_ring_bitset_validate_cfg(chosen);                                       // | || [B.3.2] R_VAL   ||
  OMNI_TRIPWIRE_GATE(st != OMNI_RING_BITSET_HALT, OMNI_RING_BITSET_HALT);                                            // | || [B.3.2] R_HLT   ||
  OMNI_THROW_IF(st == OMNI_RING_BITSET_ROLLBACK, OMNI_RING_BITSET_ROLLBACK);                                         // | || [B.3.2] R_RBK   ||
  OMNI_THROW_IF((out_cfg == OMNI_NULL) || !omni_ring_bitset_source_is_valid(caller_src),                             // | || [B.3.2] R_NUL   ||
                OMNI_RING_BITSET_ROLLBACK);                                                                          // | || [B.3.2] R_NLB   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.2] R_ES2   ||
    eff_src = (caller_src == OMNI_RING_BITSET_SRC_FALLBACK)                                                          // | || [B.3.2] R_ES3A  ||
                  ? OMNI_RING_BITSET_SRC_DATA                                                                        // | || [B.3.2] R_ES3B  ||
                  : caller_src;                                                                                      // | || [B.3.2] R_ES3C  ||
  }                                                                                                                  // | || [B.3.2] R_ES4   ||
  if ((cfg == OMNI_NULL) || omni_ring_bitset_source_has_config(eff_src)) {                                           // | || [B.3.2] R_CFG   ||
    st = omni_ring_bitset_t4_meet(st, OMNI_RING_BITSET_AWAIT);                                                       // | || [B.3.2] R_AWT   ||
  }                                                                                                                  // | || [B.3.2] R_ECF   ||
  *out_cfg = *chosen;                                                                                                // | || [B.3.2] R_WCF   ||
  if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                  // | || [B.3.2] R_WSR   ||
  return st;                                                                                                       // ==| || [B.3.2] R_RET   ||
}                                                                                                                    // | || [B.3.2] END_RSF ||
/** @brief Resolve Leaf 1 policy card with default SRC_DATA provenance on caller overrides. */                       // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_resolve_cfg(                          // | || [B.3.2] FN_RS1  ||
    const omnicode_ring_bitset_cfg_t *cfg,                                                                           // | || [B.3.2] FN_RS2  ||
    omnicode_ring_bitset_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [B.3.2] FN_RS3  ||
    omnicode_ring_bitset_source_t *OMNI_RESTRICT out_src                                                             // | || [B.3.2] FN_RS4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RS5  ||
  return omni_ring_bitset_resolve_cfg_from(cfg, OMNI_RING_BITSET_SRC_DATA, out_cfg, out_src);                      // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Coordinates producer-consumer rings, tear-free snapshots, 64-bit doorbells & bit       : || [B.4] HUMAN     ||
// ||   :   tables safely with bounded retries and zero hidden OS locks or heap calls.                                  : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline Floor-0-ordered SPSC ring, bounded SeqLatch, 64b doorbell,  : || [B.4] ENGINE    ||
// ||   :   u64 bitset scans (popcount/ffs/ffz) & 1x T4 resolver aligned to 0x06A7..0x06AC.                             : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 1 Sync 4x4 Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2F Leaf 1 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static POD/mask/rev calipers + live sec1_always_pass(bool) check.          | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : SPSC wrap+full/empty, SeqLatch odd skew, doorbell, bitset & 0x06A7..0x06AC.   | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate & zero-mutation canary verification.         | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x03 check for algo_fmt.h/std.h, 4-Signal Quad & DAR_MAP.       | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Macro CPI- clarity, composite audit_verdict() & VALID+SOUND proof summary.    | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=11, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Upstream Check) | Z=0 VERIFY ]-----------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 8B cfg, 16B ring, 8B SeqLatch/doorbell, 20B card, Rev 5 & live Leaf 0 arena.h readiness.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any struct padding, bit-width skew, or Leaf 0 seal drift at compile time before link.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 10 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.              | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 10 calipers & Leaf 0 ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT upstream fail.     | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_RING_BITSET_INTERFACE_REV == 5U, rbs_rev5, "Leaf 1 must lock Rev 5");                        // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_ring_bitset_cfg_t) == OMNI_RING_BITSET_CFG_BYTES,                                 // | || [A.1.1] SA_02   ||
                   rbs_cfg8, "ring_bitset cfg 8 B");                                                                 // | || [A.1.1] SA_02B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_spsc_ring_t) == OMNI_SPSC_RING_BYTES,                                             // | || [A.1.1] SA_03   ||
                   rbs_rng16, "spsc_ring 16 B");                                                                     // | || [A.1.1] SA_03B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_seqlatch_t) == OMNI_SEQLATCH_BYTES,                                               // | || [A.1.1] SA_04   ||
                   rbs_seq8, "seqlatch 8 B");                                                                        // | || [A.1.1] SA_04B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_doorbell_t) == OMNI_DOORBELL_BYTES,                                               // | || [A.1.1] SA_05   ||
                   rbs_db8, "doorbell 8 B");                                                                         // | || [A.1.1] SA_05B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_ring_bitset_flight_card_t) == OMNI_RING_BITSET_FLIGHT_CARD_BYTES,                 // | || [A.1.1] SA_06   ||
                   rbs_fc20, "ring_bitset fc 20 B");                                                                 // | || [A.1.1] SA_06B  ||
OMNI_STATIC_ASSERT(OMNI_RING_BITSET_MODE_ALL == 0x0FU, rbs_m0f, "mode mask must be 0x0F");                           // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_RING_BITSET_MODE_ORDER_LOCK == 0x08U, rbs_olk, "ORDER_LOCK == 0x08");                        // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_RING_BITSET_CUMULATIVE_MASK == 0x03U, rbs_c03, "cum mask == 0x03");                          // | || [A.1.1] SA_09   ||
OMNI_STATIC_ASSERT(OMNI_RING_BITSET_SRC_CONFIG_DATA == 3, rbs_src3, "CONFIG_DATA == 3");                             // | || [A.1.1] SA_10   ||
OMNI_TRIPWIRE(OMNI_ARENA_SEALED == 1U, rbs_arn_seal, "Leaf 0 arena.h must seal before Leaf 1");                      // | || [A.1.1] TRP_11  ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
/** @brief Live Section 1 probe confirming Leaf 1 default cfg, bounds & Leaf 0 arena upstream. */                    // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_sec1_always_pass(                     // | || [A.1.2] FN_S1   ||
    bool allow_injected_proceed) OMNI_NOEXCEPT {                                                                     // | || [A.1.2] ARG_S1  ||
  const omnicode_ring_bitset_cfg_t d = OMNI_RING_BITSET_DEFAULT_CFG;                                                 // | || [A.1.2] S1_CFG  ||
  const enum omnicode_ring_bitset_status vst = omni_ring_bitset_validate_cfg(&d);                                    // | || [A.1.2] S1_VAL  ||
  const bool injected = (OMNI_RING_BITSET_CFG_INJECTED > 0);                                                         // | || [A.1.2] S1_INJ  ||
  const bool up_ok = ((uint32_t)OMNI_ARENA_SEALED != 0U)                                                             // | || [A.1.2] S1_UP1  ||
      && ((uint32_t)OMNI_ARENA_CUMULATIVE_MASK == (uint32_t)OMNI_RING_BITSET_UPSTREAM_ARENA_MASK);                   // | || [A.1.2] S1_UP2  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_RING_BITSET_HALT);                                                                  // | || [A.1.2] S1_TRP  ||
  if (vst < OMNI_RING_BITSET_AWAIT) { return vst; }                                                                  // | || [A.1.2] S1_FLT  ||
  if ((injected && !allow_injected_proceed) || (vst == OMNI_RING_BITSET_AWAIT)) {                                    // | || [A.1.2] S1_REQ  ||
    return OMNI_RING_BITSET_AWAIT;                                                                                   // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_EREQ ||
  return OMNI_RING_BITSET_PROCEED;                                                                                 // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Ring Wrap, SeqLatch, Doorbell, Bitset & Faults) | Z=0 VALIDATE ]----+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs SPSC u32-wrap + full/empty, SeqLatch snapshot/odd-skew, doorbell, bitset & 0x06A7..0x06AC.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves wrap-safe FIFO, bounded retry termination, bit scans & zero mutation on faulted cfg sinks.   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive stack-only self-audit exercising golden sync/bitset vectors and negative branches.  | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED sync/bitset & traps pass | 0:AWAIT held | -1:ROLLBACK fault | NULL:HALT invariant breach.   | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live SPSC Wrap, SeqLatch, Doorbell, Bitset & Config Fault Probe ]---------------------------------- | || [A.2.1] LIVE_S2 ||
/** @brief Live Section 2 self-audit verifying SPSC wrap, SeqLatch, doorbell, bitset & traps. */                     // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status                                                        // | || [A.2.1] FN_S2   ||
omni_ring_bitset_sec2_never_fail(void) OMNI_NOEXCEPT {                                                               // | || [A.2.1] FN_S2B  ||
  omnicode_spsc_ring_t rng;                                                                                          // | || [A.2.1] R_HDL   ||
  omnicode_spsc_ring_t brng;                                                                                         // | || [A.2.1] BR_HDL  ||
  uint64_t rslots[OMNI_RING_VEC_CAP];                                                                                // | || [A.2.1] R_SLT   ||
  uint32_t bslots[OMNI_RING_VEC_CAP];                                                                                // | || [A.2.1] B_SLT   ||
  uint32_t b_in = OMNI_RING_VEC_BYTES_VAL;                                                                           // | || [A.2.1] B_IN    ||
  uint32_t b_pk = 0U;                                                                                                // | || [A.2.1] B_PK    ||
  uint32_t b_out = 0U;                                                                                               // | || [A.2.1] B_OUT   ||
  omnicode_seqlatch_t slt;                                                                                           // | || [A.2.1] Q_HDL   ||
  omnicode_doorbell_t db;                                                                                            // | || [A.2.1] D_HDL   ||
  uint64_t bwords[OMNI_BITSET_VEC_WORDS];                                                                            // | || [A.2.1] B_WRD   ||
  uint64_t bsub[OMNI_BITSET_VEC_WORDS];                                                                              // | || [A.2.1] B_SUB   ||
  omnicode_ring_bitset_cfg_t probe = OMNI_RING_BITSET_FALLBACK_CFG;                                                  // | || [A.2.1] PRB_CF  ||
  omnicode_ring_bitset_cfg_t sink = OMNI_RING_BITSET_FALLBACK_CFG;                                                   // | || [A.2.1] SNK_CF  ||
  omnicode_ring_bitset_source_t *const no_src = (omnicode_ring_bitset_source_t *)OMNI_NULL;                          // | || [A.2.1] NO_SRC  ||
  omnicode_ring_bitset_cfg_t *const no_cfg = (omnicode_ring_bitset_cfg_t *)OMNI_NULL;                                // | || [A.2.1] NO_CFG  ||
  uint64_t v_pop = 0ULL;                                                                                             // | || [A.2.1] V_POP   ||
  uint64_t snap_src = OMNI_DOORBELL_VEC_MASK;                                                                        // | || [A.2.1] Q_SRC   ||
  uint64_t snap_dst = 0ULL;                                                                                          // | || [A.2.1] Q_DST   ||
  uint32_t b_cnt = 0U;                                                                                               // | || [A.2.1] B_CNT   ||
  uint32_t b_ffs = 0U;                                                                                               // | || [A.2.1] B_FFS   ||
  uint32_t b_ffz = 0U;                                                                                               // | || [A.2.1] B_FFZ   ||
  uint32_t b_run = 0U;                                                                                               // | || [A.2.1] B_RUN   ||
  uint32_t db_bit = 0U;                                                                                              // | || [A.2.1] DB_BIT  ||
  bool b_t = false;                                                                                                  // | || [A.2.1] B_TST   ||
  bool b_any = false;                                                                                                // | || [A.2.1] B_ANY   ||
  bool b_rel = false;                                                                                                // | || [A.2.1] B_REL   ||
  bool ring_ok = false;                                                                                              // | || [A.2.1] R_OK    ||
  bool sync_ok = false;                                                                                              // | || [A.2.1] S_OK    ||
  bool bit_ok = false;                                                                                               // | || [A.2.1] B_OK    ||
  bool flt_ok = false;                                                                                               // | || [A.2.1] F_OK    ||
  sink.max_ring_cap = OMNI_RING_BITSET_CANARY_U16;                                                                   // | || [A.2.1] SNK_CN  ||
  omni_zero_bytes(&rng, sizeof(rng));                                                                                // | || [A.2.1] Z_RNG   ||
  omni_zero_bytes(&brng, sizeof(brng));                                                                              // | || [A.2.1] Z_BRG   ||
  omni_zero_bytes(rslots, sizeof(rslots));                                                                           // | || [A.2.1] Z_SLT   ||
  omni_zero_bytes(bslots, sizeof(bslots));                                                                           // | || [A.2.1] Z_BSL   ||
  omni_zero_bytes(&slt, sizeof(slt));                                                                                // | || [A.2.1] Z_SEQ   ||
  omni_zero_bytes(&db, sizeof(db));                                                                                  // | || [A.2.1] Z_DB    ||
  ring_ok = (omni_spsc_ring_init(&rng, (uint32_t)OMNI_RING_BITSET_BAD_CAP_3)                                         // | || [A.2.1] R_BAD   ||
             == OMNI_RING_BITSET_ROLLBACK)                                                                           // | || [A.2.1] R_BAD2  ||
      && (omni_spsc_ring_init(&rng, OMNI_RING_VEC_CAP) == OMNI_RING_BITSET_PROCEED)                                  // | || [A.2.1] R_INI   ||
      && (omni_spsc_ring_pop_u64(&rng, rslots, &v_pop) == OMNI_RING_BITSET_AWAIT);                                   // | || [A.2.1] R_EMP   ||
  omni_atomic_store_rlx_u32(&rng.head, OMNI_RING_VEC_WRAP_HEAD);                                                     // | || [A.2.1] R_WH    ||
  omni_atomic_store_rlx_u32(&rng.tail, OMNI_RING_VEC_WRAP_HEAD);                                                     // | || [A.2.1] R_WT    ||
  ring_ok = ring_ok && (omni_spsc_ring_push_u64(&rng, rslots, 11ULL) == OMNI_RING_BITSET_PROCEED)                    // | || [A.2.1] R_P1    ||
      && (omni_spsc_ring_push_u64(&rng, rslots, 22ULL) == OMNI_RING_BITSET_PROCEED)                                  // | || [A.2.1] R_P2    ||
      && (omni_spsc_ring_push_u64(&rng, rslots, 33ULL) == OMNI_RING_BITSET_PROCEED)                                  // | || [A.2.1] R_P3    ||
      && (omni_spsc_ring_push_u64(&rng, rslots, 44ULL) == OMNI_RING_BITSET_PROCEED)                                  // | || [A.2.1] R_P4    ||
      && (omni_spsc_ring_push_u64(&rng, rslots, 55ULL) == OMNI_RING_BITSET_ROLLBACK)                                 // | || [A.2.1] R_FUL   ||
      && (omni_spsc_ring_count(&rng) == OMNI_RING_VEC_CAP) && (omni_spsc_ring_space(&rng) == 0U)                     // | || [A.2.1] R_CNT   ||
      && (omni_spsc_ring_pop_u64(&rng, rslots, &v_pop) == OMNI_RING_BITSET_PROCEED)                                  // | || [A.2.1] R_G1    ||
      && (v_pop == 11ULL)                                                                                            // | || [A.2.1] R_G1V   ||
      && (omni_spsc_ring_pop_u64(&rng, rslots, &v_pop) == OMNI_RING_BITSET_PROCEED)                                  // | || [A.2.1] R_G2    ||
      && (v_pop == 22ULL)                                                                                            // | || [A.2.1] R_G2V   ||
      && (omni_spsc_ring_init(&brng, OMNI_RING_VEC_CAP) == OMNI_RING_BITSET_PROCEED)                                 // | || [A.2.1] RB_INI  ||
      && (omni_spsc_ring_peek_bytes(&brng, bslots, OMNI_RING_VEC_BYTES_STRIDE, &b_pk)                                // | || [A.2.1] RB_PE1  ||
          == OMNI_RING_BITSET_AWAIT)                                                                                 // | || [A.2.1] RB_PE2  ||
      && (omni_spsc_ring_push_bytes(&brng, bslots, OMNI_RING_VEC_BYTES_STRIDE, &b_in)                                // | || [A.2.1] RB_PS1  ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [A.2.1] RB_PS2  ||
      && (omni_spsc_ring_peek_bytes(&brng, bslots, OMNI_RING_VEC_BYTES_STRIDE, &b_pk)                                // | || [A.2.1] RB_PK1  ||
          == OMNI_RING_BITSET_PROCEED) && (b_pk == b_in)                                                             // | || [A.2.1] RB_PK2  ||
      && (omni_spsc_ring_pop_bytes(&brng, bslots, OMNI_RING_VEC_BYTES_STRIDE, &b_out)                                // | || [A.2.1] RB_PP1  ||
          == OMNI_RING_BITSET_PROCEED) && (b_out == b_in)                                                            // | || [A.2.1] RB_PP2  ||
      && (omni_spsc_ring_pop_bytes(&brng, bslots, OMNI_RING_VEC_BYTES_STRIDE, &b_out)                                // | || [A.2.1] RB_EM1  ||
          == OMNI_RING_BITSET_AWAIT);                                                                                // | || [A.2.1] RB_EM2  ||
  omni_seqlatch_init(&slt);                                                                                          // | || [A.2.1] Q_INI   ||
  omni_seqlatch_write_begin(&slt);                                                                                   // | || [A.2.1] Q_WB    ||
  sync_ok = (omni_seqlatch_snapshot_bytes(&slt, &snap_src, &snap_dst, sizeof(snap_src), 2U)                          // | || [A.2.1] Q_ODD1  ||
      == OMNI_RING_BITSET_ROLLBACK);                                                                                 // | || [A.2.1] Q_ODD2  ||
  omni_seqlatch_write_commit(&slt);                                                                                  // | || [A.2.1] Q_WC    ||
  sync_ok = sync_ok                                                                                                  // | || [A.2.1] Q_OK0   ||
      && (omni_seqlatch_snapshot_bytes(&slt, &snap_src, &snap_dst, sizeof(snap_src), 4U)                             // | || [A.2.1] Q_OK1   ||
          == OMNI_RING_BITSET_PROCEED) && (snap_dst == OMNI_DOORBELL_VEC_MASK);                                      // | || [A.2.1] Q_OK2   ||
  omni_doorbell_init(&db);                                                                                           // | || [A.2.1] D_INI   ||
  sync_ok = sync_ok && (omni_doorbell_raise(&db, OMNI_DOORBELL_VEC_BIT0) == 0ULL)                                    // | || [A.2.1] D_R1    ||
      && (omni_doorbell_raise(&db, OMNI_DOORBELL_VEC_BIT2) == OMNI_DOORBELL_VEC_BIT0)                                // | || [A.2.1] D_R2    ||
      && (omni_doorbell_poll(&db) == OMNI_DOORBELL_VEC_MASK)                                                         // | || [A.2.1] D_PL    ||
      && (omni_doorbell_claim_lowest(&db, &db_bit) == OMNI_RING_BITSET_PROCEED) && (db_bit == 0U)                    // | || [A.2.1] D_CL1   ||
      && (omni_doorbell_claim_lowest(&db, &db_bit) == OMNI_RING_BITSET_PROCEED)                                      // | || [A.2.1] D_CL2   ||
      && (db_bit == OMNI_DOORBELL_VEC_BIT2_IDX)                                                                      // | || [A.2.1] D_CL2V  ||
      && (omni_doorbell_claim_lowest(&db, &db_bit) == OMNI_RING_BITSET_AWAIT)                                        // | || [A.2.1] D_CL3   ||
      && (omni_doorbell_raise(&db, OMNI_DOORBELL_VEC_MASK) == 0ULL)                                                  // | || [A.2.1] D_R3    ||
      && (omni_doorbell_drain(&db) == OMNI_DOORBELL_VEC_MASK) && (omni_doorbell_poll(&db) == 0ULL);                  // | || [A.2.1] D_DR    ||
  bit_ok = (omni_bitset_zero(bwords, OMNI_BITSET_VEC_WORDS) == OMNI_RING_BITSET_PROCEED)                             // | || [A.2.1] B_ZR    ||
      && (omni_bitset_ffs(bwords, OMNI_BITSET_VEC_WORDS, &b_ffs) == OMNI_RING_BITSET_AWAIT)                          // | || [A.2.1] B_EMP   ||
      && (omni_bitset_set(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B0)                                         // | || [A.2.1] B_S0    ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [A.2.1] B_S0B   ||
      && (omni_bitset_set(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B1)                                         // | || [A.2.1] B_S1    ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [A.2.1] B_S1B   ||
      && (omni_bitset_set(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B2)                                         // | || [A.2.1] B_S2    ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [A.2.1] B_S2B   ||
      && (omni_bitset_set(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_OOB)                                        // | || [A.2.1] B_OOB   ||
          == OMNI_RING_BITSET_ROLLBACK)                                                                              // | || [A.2.1] B_OOBB  ||
      && (omni_bitset_test(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B1, &b_t)                                  // | || [A.2.1] B_TS1   ||
          == OMNI_RING_BITSET_PROCEED) && b_t                                                                        // | || [A.2.1] B_TS2   ||
      && (omni_bitset_count(bwords, OMNI_BITSET_VEC_WORDS, &b_cnt)                                                   // | || [A.2.1] B_POP   ||
          == OMNI_RING_BITSET_PROCEED) && (b_cnt == OMNI_BITSET_VEC_POP)                                             // | || [A.2.1] B_PCK   ||
      && (omni_bitset_ffs(bwords, OMNI_BITSET_VEC_WORDS, &b_ffs) == OMNI_RING_BITSET_PROCEED)                        // | || [A.2.1] B_FS1   ||
      && (b_ffs == OMNI_BITSET_VEC_B0)                                                                               // | || [A.2.1] B_FS2   ||
      && (omni_bitset_ffz(bwords, OMNI_BITSET_VEC_WORDS, &b_ffz)                                                     // | || [A.2.1] B_FZ1   ||
          == OMNI_RING_BITSET_PROCEED) && (b_ffz == 0U)                                                              // | || [A.2.1] B_FZ2   ||
      && (omni_bitset_any(bwords, OMNI_BITSET_VEC_WORDS, &b_any) == OMNI_RING_BITSET_PROCEED)                        // | || [A.2.1] B_AN1   ||
      && b_any                                                                                                       // | || [A.2.1] B_AN2   ||
      && (omni_bitset_fill(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_FILL_BITS)                                 // | || [A.2.1] B_FL1   ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [A.2.1] B_FL2   ||
      && (omni_bitset_count(bwords, OMNI_BITSET_VEC_WORDS, &b_cnt) == OMNI_RING_BITSET_PROCEED)                      // | || [A.2.1] B_FC1   ||
      && (b_cnt == OMNI_BITSET_VEC_FILL_BITS)                                                                        // | || [A.2.1] B_FC2   ||
      && (omni_bitset_clear_range(bwords, OMNI_BITSET_VEC_WORDS,                                                     // | || [A.2.1] B_CR1   ||
              OMNI_BITSET_VEC_RUN_START, OMNI_BITSET_VEC_RUN_LEN) == OMNI_RING_BITSET_PROCEED)                       // | || [A.2.1] B_CR2   ||
      && (omni_bitset_find_zero_run(bwords, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_OOB,                              // | || [A.2.1] B_ZR1   ||
              OMNI_BITSET_VEC_RUN_LEN, &b_run) == OMNI_RING_BITSET_PROCEED)                                          // | || [A.2.1] B_ZR2   ||
      && (b_run == OMNI_BITSET_VEC_RUN_START)                                                                        // | || [A.2.1] B_ZR3   ||
      && (omni_bitset_set_range(bwords, OMNI_BITSET_VEC_WORDS,                                                       // | || [A.2.1] B_SR1   ||
              OMNI_BITSET_VEC_RUN_START, OMNI_BITSET_VEC_RUN_LEN) == OMNI_RING_BITSET_PROCEED)                       // | || [A.2.1] B_SR2   ||
      && (omni_bitset_zero(bsub, OMNI_BITSET_VEC_WORDS) == OMNI_RING_BITSET_PROCEED)                                 // | || [A.2.1] B_SBZ   ||
      && (omni_bitset_set(bsub, OMNI_BITSET_VEC_WORDS, OMNI_BITSET_VEC_B0)                                           // | || [A.2.1] B_SBS1  ||
          == OMNI_RING_BITSET_PROCEED)                                                                               // | || [A.2.1] B_SBS2  ||
      && (omni_bitset_is_subset(bsub, bwords, OMNI_BITSET_VEC_WORDS, &b_rel)                                         // | || [A.2.1] B_SUB1  ||
          == OMNI_RING_BITSET_PROCEED) && b_rel                                                                      // | || [A.2.1] B_SUB2  ||
      && (omni_bitset_disjoint(bsub, bwords, OMNI_BITSET_VEC_WORDS, &b_rel)                                          // | || [A.2.1] B_DJ1   ||
          == OMNI_RING_BITSET_PROCEED) && !b_rel                                                                     // | || [A.2.1] B_DJ2   ||
      && (omni_bitset_zero(bwords, OMNI_BITSET_VEC_WORDS) == OMNI_RING_BITSET_PROCEED)                               // | || [A.2.1] B_ZAN   ||
      && (omni_bitset_disjoint(bsub, bwords, OMNI_BITSET_VEC_WORDS, &b_rel)                                          // | || [A.2.1] B_DJ3   ||
          == OMNI_RING_BITSET_PROCEED) && b_rel                                                                      // | || [A.2.1] B_DJ4   ||
      && (omni_bitset_any(bwords, OMNI_BITSET_VEC_WORDS, &b_any) == OMNI_RING_BITSET_PROCEED)                        // | || [A.2.1] B_AN0   ||
      && !b_any;                                                                                                     // | || [A.2.1] B_AN0B  ||
  probe.interface_rev = OMNI_RING_BITSET_VOID_REV0;                                                                  // | || [A.2.1] F_VD0   ||
  flt_ok = (omni_ring_bitset_resolve_cfg(&probe, &sink, no_src) == OMNI_RING_BITSET_HALT);                           // | || [A.2.1] F_CHK1  ||
  probe = omni_ring_bitset_fallback_cfg();                                                                           // | || [A.2.1] F_RST1  ||
  probe.mode_mask = OMNI_RING_BITSET_POISON_NO_LOCK;                                                                 // | || [A.2.1] F_NLK   ||
  flt_ok = flt_ok && (omni_ring_bitset_resolve_cfg(&probe, &sink, no_src) == OMNI_RING_BITSET_HALT)                  // | || [A.2.1] F_CHK2  ||
      && (omni_ring_bitset_resolve_cfg(&probe, no_cfg, no_src) == OMNI_RING_BITSET_HALT);                            // | || [A.2.1] F_HOVN  ||
  probe = omni_ring_bitset_fallback_cfg();                                                                           // | || [A.2.1] F_RST2  ||
  probe.interface_rev = OMNI_RING_BITSET_STALE_REV4;                                                                 // | || [A.2.1] F_ST4   ||
  flt_ok = flt_ok                                                                                                    // | || [A.2.1] F_CH3A  ||
      && (omni_ring_bitset_resolve_cfg(&probe, &sink, no_src) == OMNI_RING_BITSET_ROLLBACK);                         // | || [A.2.1] F_CHK3  ||
  probe = omni_ring_bitset_fallback_cfg();                                                                           // | || [A.2.1] F_RST3  ||
  probe.mode_mask = OMNI_RING_BITSET_POISON_HIGH_MODE;                                                               // | || [A.2.1] F_MHI   ||
  flt_ok = flt_ok                                                                                                    // | || [A.2.1] F_CH4A  ||
      && (omni_ring_bitset_resolve_cfg(&probe, &sink, no_src) == OMNI_RING_BITSET_ROLLBACK);                         // | || [A.2.1] F_CHK4  ||
  probe = omni_ring_bitset_fallback_cfg();                                                                           // | || [A.2.1] F_RST4  ||
  probe.max_ring_cap = OMNI_RING_BITSET_BAD_CAP_3;                                                                   // | || [A.2.1] F_BC3   ||
  flt_ok = flt_ok                                                                                                    // | || [A.2.1] F_CH5A  ||
      && (omni_ring_bitset_resolve_cfg(&probe, &sink, no_src) == OMNI_RING_BITSET_ROLLBACK);                         // | || [A.2.1] F_CHK5  ||
  probe = omni_ring_bitset_fallback_cfg();                                                                           // | || [A.2.1] F_RST5  ||
  probe.max_seqlatch_retries = OMNI_RING_BITSET_OOB_RETRIES;                                                         // | || [A.2.1] F_RTR   ||
  flt_ok = flt_ok                                                                                                    // | || [A.2.1] F_CH6A  ||
      && (omni_ring_bitset_resolve_cfg(&probe, &sink, no_src) == OMNI_RING_BITSET_ROLLBACK);                         // | || [A.2.1] F_CHK6  ||
  probe = omni_ring_bitset_fallback_cfg();                                                                           // | || [A.2.1] F_RST6  ||
  probe.max_bitset_words = OMNI_RING_BITSET_OOB_WORDS;                                                               // | || [A.2.1] F_WRD   ||
  flt_ok = flt_ok                                                                                                    // | || [A.2.1] F_CH7A  ||
      && (omni_ring_bitset_resolve_cfg(&probe, &sink, no_src) == OMNI_RING_BITSET_ROLLBACK)                          // | || [A.2.1] F_CHK7  ||
      && (sink.max_ring_cap == OMNI_RING_BITSET_CANARY_U16);                                                         // | || [A.2.1] F_CNRY  ||
  probe = omni_ring_bitset_fallback_cfg();                                                                           // | || [A.2.1] F_RST7  ||
  probe.mode_mask = OMNI_RING_BITSET_NARROWED_MODE;                                                                  // | || [A.2.1] F_NRW   ||
  flt_ok = flt_ok && (omni_ring_bitset_validate_cfg(&probe) == OMNI_RING_BITSET_AWAIT);                              // | || [A.2.1] F_CHK8  ||
  if (ring_ok && sync_ok && bit_ok && flt_ok) { return OMNI_RING_BITSET_PROCEED; }                                   // | || [A.2.1] S2_OK   ||
  return OMNI_RING_BITSET_HALT;                                                                                    // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Quad-state T4 self-audit joining Section 1 & Section 2 via meet (+1/0/-1/-2). */                          // | || [A.2.1] DOC_T4A ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status                                                        // | || [A.2.1] FN_T4A  ||
omni_ring_bitset_t4_self_audit(void) OMNI_NOEXCEPT {                                                                 // | || [A.2.1] FN_T4AB ||
  return omni_ring_bitset_t4_meet(omni_ring_bitset_sec1_always_pass(true),                                           // | || [A.2.1] T4A_1   ||
                                  omni_ring_bitset_sec2_never_fail());                                             // ==| || [A.2.1] T4A_RET ||
}                                                                                                                    // | || [A.2.1] END_T4A ||
/** @brief Boolean Leaf 1 self-audit returning true iff T4 self-audit reaches >= 0:AWAIT. */                         // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_ring_bitset_self_audit(void) OMNI_NOEXCEPT {                                  // | || [A.2.1] FN_SA   ||
  return omni_ring_bitset_t4_self_audit() >= OMNI_RING_BITSET_AWAIT;                                               // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Triad Gate | Z=0 ASSERTIONS ]----------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Evaluates caller cfg + 2-bit provenance against live Section 2 self-audit in 1 pass.                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates Micro -SI execution control cleanly from Macro CPI- ground clarity without re-resolving.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Single-pass triad_gate_core_ resolves cfg once and hands resolved cfg/src up to Flight Card.        | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 0x0F/bounds ok | 0:AWAIT fallback/narrow | -1:ROLLBACK bad cfg | NULL:HALT lock breach.     | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Single-Pass Live Triad Gate Core ]----------------------------------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Single-pass Section 3 live triad gate returning resolved cfg & provenance. */                             // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_triad_gate_core_(                     // | || [A.3.1] FN_TGC1 ||
    const omnicode_ring_bitset_cfg_t *cfg,                                                                           // | || [A.3.1] FN_TGC2 ||
    omnicode_ring_bitset_source_t caller_src,                                                                        // | || [A.3.1] FN_TGC3 ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC4 ||
    omnicode_ring_bitset_cfg_t *OMNI_RESTRICT out_res,                                                               // | || [A.3.1] FN_TGC5 ||
    omnicode_ring_bitset_source_t *OMNI_RESTRICT out_src                                                             // | || [A.3.1] FN_TGC6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC7 ||
  omnicode_ring_bitset_cfg_t tmp_cfg = OMNI_RING_BITSET_DEFAULT_CFG;                                                 // | || [A.3.1] TG_CFG  ||
  omnicode_ring_bitset_source_t tmp_src = OMNI_RING_BITSET_SRC_FALLBACK;                                             // | || [A.3.1] TG_SRC  ||
  enum omnicode_ring_bitset_status rst;                                                                              // | || [A.3.1] TG_ST   ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_RING_BITSET_HALT);                                                                // | || [A.3.1] TG_TRP  ||
  rst = omni_ring_bitset_resolve_cfg_from(cfg, caller_src, &tmp_cfg, &tmp_src);                                      // | || [A.3.1] TG_RES  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_RING_BITSET_HALT, OMNI_RING_BITSET_HALT);                                           // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_RING_BITSET_ROLLBACK, OMNI_RING_BITSET_ROLLBACK);                                        // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_RING_BITSET_PROCEED, OMNI_RING_BITSET_PROCEED);                                          // | || [A.3.1] TG_CLR  ||
  if (rst == OMNI_RING_BITSET_AWAIT) { return OMNI_RING_BITSET_AWAIT; }                                              // | || [A.3.1] TG_AWT  ||
  return OMNI_RING_BITSET_HALT;                                                                                    // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller ring_bitset policy card. */                            // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_triad_gate(                           // | || [A.3.1] FN_TG   ||
    const omnicode_ring_bitset_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.3.1] ARG_TG  ||
  const bool s2_ok = (omni_ring_bitset_sec2_never_fail() == OMNI_RING_BITSET_PROCEED);                               // | || [A.3.1] TG_S2   ||
  return omni_ring_bitset_triad_gate_core_(cfg, OMNI_RING_BITSET_SRC_DATA, s2_ok,                                    // | || [A.3.1] TG_DL1  ||
      (omnicode_ring_bitset_cfg_t *)OMNI_NULL, (omnicode_ring_bitset_source_t *)OMNI_NULL);                        // ==| || [A.3.1] TG_DL3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x03 baton readiness for algo_fmt.h/std.h, 4-Signal Quad & DAR_MAP coordinates.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 1 builds monotonically over Leaf 0 arena (0x01 | 0x02 == 0x03) without cycles.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 verifies cumulative mask & bitset ffz on saturated word; A.4.2 maps DAR_MAP to std.toml.      | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x03 & sat-ffz ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.       | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton Emergence Probe ]------------------------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking forward 0x03 baton & full-word bitset ffz hold. */                     // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status                                                        // | || [A.4.1] RET_EDG ||
omni_ring_bitset_edge_probe(void) OMNI_NOEXCEPT {                                                                    // | || [A.4.1] FN_EDG  ||
  const uint64_t all_ones[1] = {~(uint64_t)0ULL};                                                                    // | || [A.4.1] E_ONES  ||
  uint32_t out_b = 0U;                                                                                               // | || [A.4.1] E_OUT   ||
  const bool ok = ((uint32_t)OMNI_RING_BITSET_BATON_BIT == 0x02U)                                                    // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_RING_BITSET_CUMULATIVE_MASK == 0x03U)                                                       // | || [A.4.1] E_OK2   ||
      && (omni_bitset_ffz(all_ones, 1U, &out_b) == OMNI_RING_BITSET_AWAIT);                                          // | || [A.4.1] E_OK3   ||
  return ok ? OMNI_RING_BITSET_PROCEED : OMNI_RING_BITSET_HALT;                                                    // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x06A7..0x06AC) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> pow2 SPSC, SeqLatch, doorbell & bitset ok | 0:CATCH -> empty/not-found/narrow (06AC)   | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> full/non-pow2/OOB/contention (0x06A9..06AB) | NULL:TRIP -> void/ORDER_LOCK (06A7..A8)  | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=ring_bitset.h:O.3..4| res=R20 | code=T0.F2F.RING_BITSET.ORDER_LOCK_BREACH | 0xF3    | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=ring_bitset.h:B.1..3| res=R10 | code=T0.F2F.RING_BITSET.VOID_REV | 0xFF             | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=ring_cfg | res=R15 | code=T0.F2F.RING_BITSET.SEQLATCH_CONTENTION_OR_SKEW | 0xFB     | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=algo_fmt.h+std.h    | res=R5  | code=T0.F2F.RING_BITSET.CAPACITY_OR_BIT_BOUNDS|0xF9 | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Macro Clarity, Audit Verdict & Proof Sheet | Z=0 PROOF_SHEET ]---------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Macro CPI- clarity, composite audit_verdict() & Valid/Sound proof sheet summary.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 Flight Card & downstream algo_fmt.h one clean ground verdict over Leaf 0 + Leaf 1.    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Checks Leaf 0 arena readiness once and meets A.1..A.4 verdicts without redundant self-audit passes. | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Upstream Readiness Helper, Macro Clarity & Composite Audit Verdict ]------------------------------- | || [A.5.1] PROOF   ||
/** @brief Internal single-check upstream readiness probe (Leaf 0 arena.h 0x01). */                                  // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_ring_bitset_upstreams_ready_(void) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_ARENA_SEALED != 0U)                                                                         // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_ARENA_CUMULATIVE_MASK == (uint32_t)OMNI_RING_BITSET_UPSTREAM_ARENA_MASK)                    // | || [A.5.1] UPR_2   ||
      && omni_arena_is_ready();                                                                                    // ==| || [A.5.1] UPR_3   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & Leaf 0 upstream on CPI- rail. */                      // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_cpi_signal                                                    // | || [A.5.1] RET_MAC ||
omni_ring_bitset_macro_clarity(void) OMNI_NOEXCEPT {                                                                 // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_ring_bitset_upstreams_ready_();                                                            // | || [A.5.1] MAC_UP  ||
  enum omnicode_ring_bitset_status s24;                                                                              // | || [A.5.1] MAC_24  ||
  enum omnicode_ring_bitset_status s_ground;                                                                         // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_RING_BITSET_CPI_TRIP);                                                              // | || [A.5.1] MAC_TRP ||
  s24 = omni_ring_bitset_t4_meet(omni_ring_bitset_sec2_never_fail(), omni_ring_bitset_edge_probe());                 // | || [A.5.1] MAC_C1  ||
  s_ground = omni_ring_bitset_t4_meet(omni_ring_bitset_sec1_always_pass(true), s24);                                 // | || [A.5.1] MAC_CGN ||
  return omni_ring_bitset_macro_from_ground(s_ground);                                                             // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 ring_bitset proof sections & Twin-Rail ground via T4 meet-lattice. */                       // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_audit_verdict(                        // | || [A.5.1] FN_VRD  ||
    const omnicode_ring_bitset_cfg_t *cfg) OMNI_NOEXCEPT {                                                           // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_ring_bitset_upstreams_ready_();                                                            // | || [A.5.1] VRD_UP  ||
  const enum omnicode_ring_bitset_status s1 = OMNI_CATCH_OR(                                                         // | || [A.5.1] RUN_S1A ||
      up_ok, omni_ring_bitset_sec1_always_pass(true), OMNI_RING_BITSET_HALT);                                        // | || [A.5.1] RUN_S1B ||
  const enum omnicode_ring_bitset_status s2 = omni_ring_bitset_sec2_never_fail();                                    // | || [A.5.1] RUN_S2  ||
  const enum omnicode_ring_bitset_status s3 = omni_ring_bitset_triad_gate_core_(                                     // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_RING_BITSET_SRC_DATA, s2 == OMNI_RING_BITSET_PROCEED,                                                // | || [A.5.1] RUN_S3B ||
      (omnicode_ring_bitset_cfg_t *)OMNI_NULL, (omnicode_ring_bitset_source_t *)OMNI_NULL);                          // | || [A.5.1] RUN_S3C ||
  const enum omnicode_ring_bitset_status s4 = omni_ring_bitset_edge_probe();                                         // | || [A.5.1] RUN_S4  ||
  const enum omnicode_ring_bitset_status s24 = omni_ring_bitset_t4_meet(s2, s4);                                     // | || [A.5.1] VRD_24  ||
  const enum omnicode_ring_bitset_status gnd = omni_ring_bitset_t4_meet(s1, s24);                                    // | || [A.5.1] VRD_GN  ||
  const enum omnicode_ring_bitset_cpi_signal macro_cpi = OMNI_CATCH_OR(                                              // | || [A.5.1] VRD_M1  ||
      up_ok, omni_ring_bitset_macro_from_ground(gnd), OMNI_RING_BITSET_CPI_TRIP);                                    // | || [A.5.1] VRD_M2  ||
  const enum omnicode_ring_bitset_status m_si = omni_ring_bitset_cpi_to_si(macro_cpi);                               // | || [A.5.1] VRD_SI  ||
  return OMNI_CATCH_OR(up_ok, omni_ring_bitset_t4_meet(m_si, s3), OMNI_RING_BITSET_HALT);                          // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves lock-free queues handle wraparound, snapshot latches never loop forever, and    : || [A.6] HUMAN     ||
// ||   :   doorbells and bitsets report exact bits before sorting, formatting, or networking build on top of them.     : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 1 4x4 bench pinning 10 static calipers, 1 OMNI_TRIPWIRE,      : || [A.6] ENGINE    ||
// ||   :   SPSC wrap/full/empty, SeqLatch odd contention, doorbell drain, bitset scans, 0x06A7..06AC & DAR_MAP.        : || [A.6] ENGINE+   ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 closing port (0x03 baton -> algo_fmt.h).   | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Ring/Bitset Execution & 20B Flight Card | Z=0 EXECUTION ]----------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready().  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x03 passes forward only after SPSC/SeqLatch/bitset & Leaf 0 arena upstreams clear.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & exports omni_ring_bitset_is_ready().       | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 1 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status                                                        // | || [C.1.1] RET_FCR ||
omni_ring_bitset_flight_card_resolved_(                                                                              // | || [C.1.1] FN_FCR1 ||
    const omnicode_ring_bitset_cfg_t *cfg,                                                                           // | || [C.1.1] FN_FCR2 ||
    omnicode_ring_bitset_source_t caller_src,                                                                        // | || [C.1.1] FN_FCR2S||
    omnicode_ring_bitset_cfg_t *OMNI_RESTRICT out_res,                                                               // | || [C.1.1] FN_FCR3 ||
    omnicode_ring_bitset_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_FCR4 ||
    omnicode_ring_bitset_flight_card_t *OMNI_RESTRICT out_card                                                       // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_ring_bitset_cfg_t res_cfg = OMNI_RING_BITSET_DEFAULT_CFG;                                                 // | || [C.1.1] RES_CF  ||
  omnicode_ring_bitset_source_t res_src = OMNI_RING_BITSET_SRC_FALLBACK;                                             // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_ring_bitset_upstreams_ready_();                                                            // | || [C.1.1] UP_OK   ||
  const enum omnicode_ring_bitset_status s1 = OMNI_CATCH_OR(                                                         // | || [C.1.1] RUN_S1A ||
      up_ok, omni_ring_bitset_sec1_always_pass(true), OMNI_RING_BITSET_HALT);                                        // | || [C.1.1] RUN_S1B ||
  const enum omnicode_ring_bitset_status s2 = omni_ring_bitset_sec2_never_fail();                                    // | || [C.1.1] RUN_S2  ||
  const enum omnicode_ring_bitset_status s3 = omni_ring_bitset_triad_gate_core_(                                     // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_RING_BITSET_PROCEED, &res_cfg, &res_src);                                          // | || [C.1.1] RUN_S3B ||
  const enum omnicode_ring_bitset_status s4 = omni_ring_bitset_edge_probe();                                         // | || [C.1.1] RUN_S4  ||
  const enum omnicode_ring_bitset_status s24 = omni_ring_bitset_t4_meet(s2, s4);                                     // | || [C.1.1] RUN_24  ||
  const enum omnicode_ring_bitset_status gnd = omni_ring_bitset_t4_meet(s1, s24);                                    // | || [C.1.1] RUN_GN  ||
  const enum omnicode_ring_bitset_cpi_signal macro_cpi = OMNI_CATCH_OR(                                              // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_ring_bitset_macro_from_ground(gnd), OMNI_RING_BITSET_CPI_TRIP);                                    // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_ring_bitset_status m_si = omni_ring_bitset_cpi_to_si(macro_cpi);                               // | || [C.1.1] RUN_SI  ||
  const enum omnicode_ring_bitset_status final_st = OMNI_CATCH_OR(                                                   // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_ring_bitset_t4_meet(m_si, s3), OMNI_RING_BITSET_HALT);                                             // | || [C.1.1] TWIN_M2 ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_ring_bitset_t4_meet(final_st, OMNI_RING_BITSET_ROLLBACK);                                            // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_RING_BITSET_AWAIT)) {                                                               // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_RING_BITSET_CUMULATIVE_MASK;                                                          // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_RING_BITSET_INTERFACE_REV;                                                // | || [C.1.1] ST_REV  ||
  out_card->max_ring_cap = res_cfg.max_ring_cap;                                                                     // | || [C.1.1] ST_CAP  ||
  out_card->max_seqlatch_retries = res_cfg.max_seqlatch_retries;                                                     // | || [C.1.1] ST_RTR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_RING_BITSET_UPSTREAM_ARENA_MASK;                                           // | || [C.1.1] ST_UPM  ||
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
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_flight_card_from(                     // | || [C.1.1] FN_FCF1 ||
    const omnicode_ring_bitset_cfg_t *cfg,                                                                           // | || [C.1.1] FN_FCF2 ||
    omnicode_ring_bitset_source_t caller_src,                                                                        // | || [C.1.1] FN_FCF3 ||
    omnicode_ring_bitset_flight_card_t *OMNI_RESTRICT out_card                                                       // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_ring_bitset_flight_card_resolved_(                                                                     // | || [C.1.1] FCF_DL1 ||
      cfg, caller_src, (omnicode_ring_bitset_cfg_t *)OMNI_NULL,                                                      // | || [C.1.1] FCF_DL2 ||
      (omnicode_ring_bitset_source_t *)OMNI_NULL, out_card);                                                       // ==| || [C.1.1] FCF_DL3 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 1 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x03 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_flight_card(                          // | || [C.1.1] FN_FC1  ||
    const omnicode_ring_bitset_cfg_t *cfg,                                                                           // | || [C.1.1] FN_FC2  ||
    omnicode_ring_bitset_flight_card_t *OMNI_RESTRICT out_card                                                       // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_ring_bitset_flight_card_from(cfg, OMNI_RING_BITSET_SRC_DATA, out_card);                              // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_execute_from(                         // | || [C.1.1] FN_EF1  ||
    const omnicode_ring_bitset_cfg_t *cfg,                                                                           // | || [C.1.1] FN_EF2  ||
    omnicode_ring_bitset_source_t caller_src,                                                                        // | || [C.1.1] FN_EF2S ||
    omnicode_ring_bitset_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [C.1.1] FN_EF3  ||
    omnicode_ring_bitset_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_EF4  ||
    omnicode_ring_bitset_flight_card_t *OMNI_RESTRICT out_card                                                       // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_ring_bitset_flight_card_t card;                                                                           // | || [C.1.1] EX_CRD  ||
  omnicode_ring_bitset_cfg_t res_cfg = OMNI_RING_BITSET_DEFAULT_CFG;                                                 // | || [C.1.1] EX_RCF  ||
  omnicode_ring_bitset_source_t res_src = OMNI_RING_BITSET_SRC_FALLBACK;                                             // | || [C.1.1] EX_RSR  ||
  const enum omnicode_ring_bitset_status card_st =                                                                   // | || [C.1.1] EX_BL1  ||
      omni_ring_bitset_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                            // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_RING_BITSET_HALT);                                          // | || [C.1.1] EX_WHL  ||
    const enum omnicode_ring_bitset_status final_st =                                                                // | || [C.1.1] EX_NR1  ||
        omni_ring_bitset_t4_meet(card_st, OMNI_RING_BITSET_ROLLBACK);                                                // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)(was_halt ? OMNI_RING_BITSET_HALT : OMNI_RING_BITSET_ROLLBACK);                          // | || [C.1.1] EX_NM1  ||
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
OMNI_NODISCARD static inline enum omnicode_ring_bitset_status omni_ring_bitset_execute(                              // | || [C.1.1] FN_EX1  ||
    const omnicode_ring_bitset_cfg_t *cfg,                                                                           // | || [C.1.1] FN_EX2  ||
    omnicode_ring_bitset_cfg_t *OMNI_RESTRICT out_cfg,                                                               // | || [C.1.1] FN_EX3  ||
    omnicode_ring_bitset_source_t *OMNI_RESTRICT out_src,                                                            // | || [C.1.1] FN_EX4  ||
    omnicode_ring_bitset_flight_card_t *OMNI_RESTRICT out_card                                                       // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_ring_bitset_execute_from(cfg, OMNI_RING_BITSET_SRC_DATA, out_cfg, out_src, out_card);                // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 1 Flight Card commits baton 0x03 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_ring_bitset_is_ready(void) OMNI_NOEXCEPT {                                    // | || [C.1.1] FN_RDY  ||
  const omnicode_ring_bitset_cfg_t act_cfg = OMNI_RING_BITSET_DEFAULT_CFG;                                           // | || [C.1.1] RDY_CF  ||
  omnicode_ring_bitset_flight_card_t card;                                                                           // | || [C.1.1] RDY_CD  ||
  const enum omnicode_ring_bitset_status st = omni_ring_bitset_flight_card(&act_cfg, &card);                         // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_RING_BITSET_AWAIT) && (card.commit_ok != 0U)                                                    // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_RING_BITSET_CUMULATIVE_MASK);                                           // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, sync/bitset ok; b=0x03 )                    | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> empty pop, no bit, fallback/narrow; b=0x03 )    | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> full ring, non-pow2, contention, OOB bit ) | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> ORDER_LOCK off, void rev or Leaf 0 arena breach )          | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives algo_fmt.h (0x07), std.h & ASM TUs verifiable identity & C++ closure.                         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[algo_fmt.h, std.h, faithnet, fs/]                   | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2F Leaf 1 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_RING_BITSET_HEADER_ID "omnicode.track0.bedrock.std.ring_bitset.h"                                       // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2F Leaf 1 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_RING_BITSET_SEALED OMNI_U_CONST(1)                                                                    // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving lock-free rings, SeqLatches, 64-bit doorbells, and : || [C.5] HUMAN     ||
// ||   :   bitsets hold order without heap or OS mutexes before passing baton 0x03 upward to algo_fmt.h.               : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) over     : || [C.5] ENGINE    ||
// ||   :   Leaf 0 arena readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly ahead of std/algo_fmt.h.  : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, sync/bitset invariants ok, baton 0x03 out.        : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; empty/not-found/fallback rests cleanly.         : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; full ring, non-pow2, contention or OOB bit refused.   : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; ORDER_LOCK off, void rev or Leaf 0 arena breach locked.          : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Nehemiah 7:50 (open:WEB) [C51.79[-+++0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "the children of Reaiah, the children of Rezin, the children of Nekoda,"                                    : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_STD_RING_BITSET_H */
