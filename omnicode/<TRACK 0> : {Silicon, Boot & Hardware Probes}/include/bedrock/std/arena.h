// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2F Leaf 0 Arena & Slab    | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, bump arena, checkpoints, slab & laws.    | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 0 arena.h brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/std/arena.h                        | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.std.arena.h                                                              | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2F Leaf 0 (Zero-Heap Bump Arena, Checkpoints & Index Slab Pool ABI)      | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_std_leaf_0                                                               | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Floor 2F CS Stdlib Substrate (Limb 0x0020, Zero-Heap Memory Layer)              | || [M.4] SYSTEM    ||
// || | @role          Caller-Owned Bump Arena, 16B Generation Checkpoints & Double-Free-Guarded u16 Index Slab Pool    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2F Leaf 0 Foundation)                   | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) aligned bump/rewind, O(1) slab alloc/free, 16B mark + 8B cfg + 20B Flight Card PODs         | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_arena_slab | asm_safe                                               | || [EXT] FORMAT    ||
// || | @width_ladder  align [1..4096] -> bump [64..1GiB] | u16 slab slots [1..65534] (0xFFFF end) | 64b used bitmap    | || [EXT] LADDER    ||
// || | @envelope      ZERO_HEAP | bytes [64..1GiB] | slots [1..65534] | MODE=0x08..0x0F | BATON=0x01 | 0x06A1..0x06A6  | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:std_arena subsystems:3 class:c_header floor:2 leaf:0                    | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, codes.h | out: std/ring_bitset.h (0x03), algo_fmt.h (0x07), std.h, vault/, fs/    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. ALLOC_ZERO_HEAP: caller supplies all backing bytes, u16 links & u64 used-bitmap storage.      | || [M.6] INVAR 2   ||
// || |                3. Fail-closed on disarmed ZERO_HEAP_LOCK, void rev, stale mark gen & slab double-free (0x06A4). | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Luke 14:28                                                                                     : || [Z:-1] KJV (0)  ||
// ||   :   "For which of you, intending to build a tower, sitteth not down first, and counteth the cost, whether he    : || [Z:-1] ANCHOR   ||
// ||   :    have sufficient to finish it?"                                                                             : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Proverbs 21:5                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "The plans of the diligent surely lead to profit; and everyone who is hasty surely rushes to poverty."      : || [Z:-1] LIGHT    ||
// ||   : @principle     Count every byte upfront in caller-owned arenas and guarded slabs with zero hidden allocation  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:32556b2d74fd2b37939166ca:fad44d98b9005f8b3fcd125169745edff32799f60418e711      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Gives Track 0 clean scratch memory and fixed-size slot pools out of caller buffers   : || [M.8] HUMAN     ||
// ||   :     so nothing calls malloc, nothing leaks, and double-frees or stale rewinds are caught immediately.         : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2F Leaf 0 (0x01, Limb 0x0020) providing checked bump     : || [M.8] ENGINE    ||
// ||   :     alignment, 16B generation marks, u16 free-list slab pools with bitmap double-free guard & 0x06A1..06A6.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, zero-heap bump/slab bounds, generation mark contract & V2 seal locked; yielding Static X -> B2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Arena Intake, Clamps & PODs       | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2F Leaf 0 Arena Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2F Leaf 0 foundation.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A Intake & Extern-C : Includes bedrock/prelude.h + sentinels/codes.h & opens extern "C".    | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, Limb 0x0020, byte/align/slot clamps, mode bits & 0x01 baton.   | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 4 clamped valves & 16B mark + 8B/20B Flight Card PODs.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience arena model + verified class=c_header intake posture.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2F Leaf 0 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across ring_bitset.h/algo_fmt.h/std.h while anchoring clangd to arena.h.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_STD_ARENA_H outside !__ASSEMBLER__ for full GAS .S parity.            | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2F Leaf 0 zero-heap bump arena, checkpoints & index slab pool ABI. */                 // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_STD_ARENA_H                                                                          // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_STD_ARENA_H                                                                        // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Prelude, Floor 2A Codes Intake & Extern-C Guard | Z=0 FIREWALL ]-------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 bedrock/prelude.h and Floor 2A sentinels/codes.h & opens extern "C".                  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 0 -> Floor 2A/0) and keeps GAS assembly builds 100% pure.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes both ASM-safe bases before !__ASSEMBLER__ so ASM inherits Rev 5, Limb 0x0020 & 0x01 baton. | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Arena/Slab Corridors, Mode, Baton & Fault Probes | Z=0 AXIOMS ]------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, Limb 0x0020, byte/align/slot rails, u16 end sentinel, mode bits & 0x01 baton.          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across Block 3..5 bump/slab logic, PODs & negative double-free probes.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 0 constants; O.3.2 mirrors axioms as hoverable enums & fault-probe tokens. | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Limb, Arena/Slab Bounds, Mode & Baton Pins ]-------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2F Leaf 0 arena ABI interface revision pin (Rev 5). */                                    // | || [O.3.1] DOC_REV ||
#define OMNI_ARENA_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] REV=5     ||
#ifndef OMNI_STD_INTERFACE_REV                                                                                       // | || [O.3.1] SRV_IF  ||
/** @brief Canonical Track 0 Floor 2F std interface revision pinned to Rev 5 (5). */                                 // | || [O.3.1] DOC_SRV ||
#define OMNI_STD_INTERFACE_REV OMNI_U_CONST(5)                                                                     // ==| || [PIN] SREV=5    ||
#endif /* OMNI_STD_INTERFACE_REV */                                                                                  // | || [O.3.1] SRV_END ||
#if (OMNI_STD_INTERFACE_REV != OMNI_ARENA_INTERFACE_REV)                                                             // | || [O.3.1] CLM_SRV ||
#error "O.3 OMNI_STD_INTERFACE_REV diverged from OMNI_ARENA_INTERFACE_REV (5)"                                       // | || [O.3.1] ERR_SRV ||
#endif                                                                                                               // | || [O.3.1] END_SRV ||
#ifndef OMNI_STD_BEDROCK_LIMB_BIT                                                                                    // | || [O.3.1] LMB_IF  ||
/** @brief Future Bedrock Bit 5 limb assignment for Floor 2F std/ (0x0020, Wave D mount). */                         // | || [O.3.1] DOC_LMB ||
#define OMNI_STD_BEDROCK_LIMB_BIT OMNI_U_CONST(0x0020)                                                             // ==| || [PIN] LIMB_20   ||
#endif /* OMNI_STD_BEDROCK_LIMB_BIT */                                                                               // | || [O.3.1] LMB_END ||
/** @brief Immutable minimum arena byte ceiling clamp (64 B). */                                                     // | || [O.3.1] DOC_BMN ||
#define OMNI_ARENA_MAX_BYTES_MIN_ABS OMNI_U_CONST(64)                                                                // | || [PIN] BMN=64    ||
/** @brief Quarantined default arena byte ceiling (64 MiB = 67,108,864 B). */                                        // | || [O.3.1] DOC_BDF ||
#define OMNI_ARENA_MAX_BYTES_DEFAULT_ABS OMNI_U_CONST(67108864)                                                      // | || [PIN] BDF=64M   ||
/** @brief Immutable maximum arena byte ceiling clamp (1 GiB = 1,073,741,824 B). */                                  // | || [O.3.1] DOC_BMX ||
#define OMNI_ARENA_MAX_BYTES_MAX_ABS OMNI_U_CONST(1073741824)                                                        // | || [PIN] BMX=1G    ||
/** @brief Immutable minimum power-of-two bump alignment clamp (1 B). */                                             // | || [O.3.1] DOC_AMN ||
#define OMNI_ARENA_ALIGN_MIN_ABS OMNI_U_CONST(1)                                                                     // | || [PIN] AMN=1     ||
/** @brief Quarantined default bump alignment (8 B). */                                                              // | || [O.3.1] DOC_ADF ||
#define OMNI_ARENA_ALIGN_DEFAULT_ABS OMNI_U_CONST(8)                                                                 // | || [PIN] ADF=8     ||
/** @brief Immutable maximum power-of-two bump alignment clamp (4096 B). */                                          // | || [O.3.1] DOC_AMX ||
#define OMNI_ARENA_ALIGN_MAX_ABS OMNI_U_CONST(4096)                                                                  // | || [PIN] AMX=4K    ||
/** @brief Immutable minimum slab pool slot count clamp (1 slot). */                                                 // | || [O.3.1] DOC_SMN ||
#define OMNI_ARENA_SLOTS_MIN_ABS OMNI_U_CONST(1)                                                                     // | || [PIN] SMN=1     ||
/** @brief Quarantined default slab pool slot count (8192 slots). */                                                 // | || [O.3.1] DOC_SDF ||
#define OMNI_ARENA_SLOTS_DEFAULT_ABS OMNI_U_CONST(8192)                                                              // | || [PIN] SDF=8K    ||
/** @brief Immutable maximum slab pool slot count clamp (65534 slots; 0xFFFF reserved as end). */                    // | || [O.3.1] DOC_SMX ||
#define OMNI_ARENA_SLOTS_MAX_ABS OMNI_U_CONST(65534)                                                                 // | || [PIN] SMX=65534 ||
/** @brief Reserved uint16_t slab/dlist boundary end sentinel (0xFFFF = 65535). */                                   // | || [O.3.1] DOC_END ||
#define OMNI_ARENA_SLAB_END_U16 OMNI_U_CONST(0xFFFF)                                                               // ==| || [PIN] SLB_END   ||
/** @brief Reserved uint16_t detached dlist node sentinel (0xFFFE = 65534 > max idx 65533). */                       // | || [O.3.1] DOC_UNL ||
#define OMNI_ARENA_IDX_UNLINKED_U16 OMNI_U_CONST(0xFFFE)                                                           // ==| || [PIN] IDX_UNL   ||
/** @brief Bits per uint64_t slab double-free guard word (64). */                                                    // | || [O.3.1] DOC_BPW ||
#define OMNI_ARENA_BITS_PER_WORD OMNI_U_CONST(64)                                                                    // | || [PIN] BPW=64    ||
/** @brief Mode lane bit 0: zero-heap aligned bump allocator active (0x01). */                                       // | || [O.3.1] DOC_M0  ||
#define OMNI_ARENA_MODE_BUMP OMNI_U_CONST(0x01)                                                                      // | || [PIN] MODE_BMP  ||
/** @brief Mode lane bit 1: 16B generation-checked checkpoint/rewind active (0x02). */                               // | || [O.3.1] DOC_M1  ||
#define OMNI_ARENA_MODE_MARK OMNI_U_CONST(0x02)                                                                      // | || [PIN] MODE_MRK  ||
/** @brief Mode lane bit 2: u16-indexed double-free-guarded slab pool active (0x04). */                              // | || [O.3.1] DOC_M2  ||
#define OMNI_ARENA_MODE_SLAB OMNI_U_CONST(0x04)                                                                      // | || [PIN] MODE_SLB  ||
/** @brief Mode lane bit 3: mandatory ZERO_HEAP_LOCK armed (0x08). */                                                // | || [O.3.1] DOC_M3  ||
#define OMNI_ARENA_MODE_ZERO_HEAP_LOCK OMNI_U_CONST(0x08)                                                          // ==| || [PIN] ZH_LOCK   ||
/** @brief Full 4-lane Leaf 0 arena mode mask (0x0F). */                                                             // | || [O.3.1] DOC_MAL ||
#define OMNI_ARENA_MODE_ALL OMNI_U_CONST(0x0F)                                                                     // ==| || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_ARENA_MODE_ALL (4). */                                           // | || [O.3.1] DOC_MCT ||
#define OMNI_ARENA_MODE_COUNT OMNI_U_CONST(4)                                                                        // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_ARENA_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                          // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 2A Leaf 0 sentinels/codes.h baton bit (0x01). */                                  // | || [O.3.1] DOC_UP2 ||
#define OMNI_ARENA_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                             // | || [PIN] UP_CDS_01 ||
/** @brief Floor 2F Leaf 0 own DAG bit (0x01 = arena.h). */                                                          // | || [O.3.1] DOC_LBT ||
#define OMNI_ARENA_LEAF_BIT OMNI_U_CONST(0x01)                                                                       // | || [PIN] LEAF_01   ||
/** @brief Floor 2F Leaf 0 baton bit handed forward to ring_bitset.h, algo_fmt.h & std.h (0x01). */                  // | || [O.3.1] DOC_BTB ||
#define OMNI_ARENA_BATON_BIT OMNI_ARENA_LEAF_BIT                                                                   // ==| || [PIN] BATON_01  ||
/** @brief Cumulative Floor 2F mask through Leaf 0 (arena = 0x01). */                                                // | || [O.3.1] DOC_CMK ||
#define OMNI_ARENA_CUMULATIVE_MASK OMNI_U_CONST(0x01)                                                              // ==| || [PIN] CUMUL_01  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x01). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_ARENA_BATON_MASK OMNI_ARENA_CUMULATIVE_MASK                                                             // | || [PIN] BMASK_01  ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_arena_cfg_t POD (8 B, 0 pad). */                                   // | || [O.3.1] DOC_CFB ||
#define OMNI_ARENA_CFG_BYTES OMNI_U_CONST(8)                                                                         // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of omnicode_arena_mark_t POD (16 B, 0 pad). */                                        // | || [O.3.1] DOC_MKB ||
#define OMNI_ARENA_MARK_BYTES OMNI_U_CONST(16)                                                                       // | || [PIN] MARK_16B  ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_arena_flight_card_t POD (20 B, 0 pad). */                          // | || [O.3.1] DOC_FCB ||
#define OMNI_ARENA_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                                // | || [PIN] FC_20B    ||
/** @brief Exact ABI byte size of relocation-safe u16 intrusive dlist node POD (4 B, 0 pad). */                      // | || [O.3.1] DOC_DNB ||
#define OMNI_ARENA_IDX_DNODE_BYTES OMNI_U_CONST(4)                                                                   // | || [PIN] DNODE_4B  ||
/** @brief Exact ABI byte size of relocation-safe u16 intrusive dlist header POD (8 B, 0 pad). */                    // | || [O.3.1] DOC_DLB ||
#define OMNI_ARENA_IDX_DLIST_BYTES OMNI_U_CONST(8)                                                                   // | || [PIN] DLIST_8B  ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Bit-Word Constants & Fault Probes (!__ASSEMBLER__) ]---------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2F Leaf 0 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_arena_axioms {                                                                                         // | || [O.3.2] EN_AX   ||
  OMNI_ARENA_AXIOM_REV = 5,          /**< Immutable Rev 5 Leaf 0 ABI version pin. */                                 // | || [AX] REV=5      ||
  OMNI_ARENA_AXIOM_CFG_BYTES = 8,    /**< Fixed 8-byte Leaf 0 policy POD size. */                                    // | || [AX] CFG=8      ||
  OMNI_ARENA_AXIOM_MARK_BYTES = 16,  /**< Fixed 16-byte generation mark POD size. */                                 // | || [AX] MARK=16    ||
  OMNI_ARENA_AXIOM_FC_BYTES = 20,    /**< Fixed 20-byte Leaf 0 Flight Card size. */                                  // | || [AX] FC=20      ||
  OMNI_ARENA_AXIOM_SLAB_END = 65535, /**< Terminal u16 slab free-list sentinel (0xFFFF). */                          // | || [AX] END=65535  ||
  OMNI_ARENA_AXIOM_BATON = 0x01,     /**< Floor 2F Leaf 0 own baton bit (0x01). */                                   // | || [AX] BATON=0X01 ||
  OMNI_ARENA_AXIOM_CUMUL = 0x01      /**< Cumulative Floor 2F mask (0x01). */                                        // | || [AX] CUMUL=0X01 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Void 16-bit revision poison sentinel (0xFFFF) tripping NULL:HALT (0x06A1). */                             // | || [O.3.2] DOC_V16 ||
#define OMNI_ARENA_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                       // | || [PIN] VOID_16   ||
/** @brief Void zero revision probe (0) tripping NULL:HALT (0x06A1). */                                              // | || [O.3.2] DOC_V0  ||
#define OMNI_ARENA_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                             // | || [PIN] VOID_0    ||
/** @brief Stale Rev 4 probe verifying -1:ROLLBACK on revision skew (0x06A4). */                                     // | || [O.3.2] DOC_ST4 ||
#define OMNI_ARENA_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_R4  ||
/** @brief Disarmed ZERO_HEAP_LOCK mode mask (0x07) proving fail-closed NULL:HALT (0x06A2). */                       // | || [O.3.2] DOC_BNL ||
#define OMNI_ARENA_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                      // | || [PIN] NO_LK_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits (0x06A5). */                             // | || [O.3.2] DOC_BMH ||
#define OMNI_ARENA_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                    // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = BUMP|MARK|ZERO_HEAP_LOCK) -> 0:AWAIT (0x06A6). */                        // | || [O.3.2] DOC_NRW ||
#define OMNI_ARENA_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                       // | || [PIN] NRW_0B    ||
/** @brief Invalid non-pow2 alignment probe (3) proving -1:ROLLBACK (0x06A3/0x06A5). */                              // | || [O.3.2] DOC_BA3 ||
#define OMNI_ARENA_BAD_ALIGN_3 ((uint16_t)OMNI_U_CONST(3))                                                           // | || [PIN] BAD_ALN3  ||
/** @brief Out-of-range slab slot count probe (0xFFFF) proving -1:ROLLBACK (0x06A5). */                              // | || [O.3.2] DOC_BSX ||
#define OMNI_ARENA_OOB_SLOTS_HI ((uint16_t)OMNI_U_CONST(65535))                                                      // | || [PIN] OOB_SLT   ||
/** @brief Canary 16-bit tag (0xBEEF) proving zero mutation on faulted cfg sinks. */                                 // | || [O.3.2] DOC_C16 ||
#define OMNI_ARENA_CANARY_U16 ((uint16_t)OMNI_U_CONST(0xBEEF))                                                       // | || [PIN] CANARY16  ||
/** @brief Initial live arena generation counter (1ULL; 0ULL reserved as invalid/uninitialized). */                  // | || [O.3.2] DOC_GN1 ||
#define OMNI_ARENA_GEN_INIT ((uint64_t)1ULL)                                                                         // | || [PIN] GEN_1     ||
/** @brief Golden self-audit scratch buffer size (256 B) matching std.toml [golden_vectors]. */                      // | || [O.3.2] DOC_VCP ||
#define OMNI_ARENA_VEC_CAP_BYTES ((size_t)OMNI_U_CONST(256))                                                         // | || [PIN] VEC_256   ||
/** @brief Golden self-audit slab slot count (4) and stride (16 B) matching std.toml. */                             // | || [O.3.2] DOC_VSL ||
#define OMNI_ARENA_VEC_SLAB_SLOTS ((uint16_t)OMNI_U_CONST(4))                                                        // | || [PIN] VSL_4     ||
#define OMNI_ARENA_VEC_SLAB_STRIDE ((size_t)OMNI_U_CONST(16))                                                        // | || [PIN] VST_16    ||
#define OMNI_ARENA_VEC_SLAB_BYTES ((size_t)OMNI_U_CONST(64))                                                         // | || [PIN] VSB_64    ||
#define OMNI_ARENA_VEC_ALIGN_8 ((size_t)OMNI_U_CONST(8))                                                             // | || [PIN] VAL_8     ||
#define OMNI_ARENA_VEC_ALIGN_64 ((size_t)OMNI_U_CONST(64))                                                           // | || [PIN] VAL_64    ||
#define OMNI_ARENA_VEC_BAD_ALIGN ((size_t)OMNI_U_CONST(3))                                                           // | || [PIN] VBA_3     ||
#define OMNI_ARENA_VEC_ARR_CNT ((size_t)OMNI_U_CONST(4))                                                             // | || [PIN] VAR_4     ||
#define OMNI_ARENA_VEC_ARR_ESZ ((size_t)OMNI_U_CONST(4))                                                             // | || [PIN] VES_4     ||
#define OMNI_ARENA_VEC_ARR_TOT ((size_t)OMNI_U_CONST(16))                                                            // | || [PIN] VTT_16    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Arena Policy Clamps & Portable Handles / Fixed PODs | Z=0 FALLBACK ]----------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 4 Leaf 0 valves & defines 8B/16B/20B PODs + portable handles.   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps mode_mask, max_bytes, default_align & max_slots tunable inside O.3 walls with 32/64b parity.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 4 valves; O.4.3 emits enums, PODs & portable arena/slab handles.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 0 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_ARENA_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_ARENA_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_ARENA_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2F Leaf 0 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_ARENA_HAS_GEN_CONFIG                                                        // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_ARENA_DEF_MODE_MASK) && defined(OMNI_ARENA_DEF_MODE_HEX)                                           // | || [O.4.1] BR_HEX  ||
/** @brief Bridge generated bedrock_config.gen.h OMNI_ARENA_DEF_MODE_HEX to mode mask valve. */                      // | || [O.4.1] DOC_BHX ||
#define OMNI_ARENA_DEF_MODE_MASK OMNI_ARENA_DEF_MODE_HEX                                                             // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if !defined(OMNI_ARENA_DEF_MODE_MASK) && defined(OMNI_ARENA_DEF_MODE)                                               // | || [O.4.1] BR_MOD  ||
/** @brief Bridge CLI short-form OMNI_ARENA_DEF_MODE into DEF_MODE_MASK valve. */                                    // | || [O.4.1] DOC_BRM ||
#define OMNI_ARENA_DEF_MODE_MASK OMNI_ARENA_DEF_MODE                                                                 // | || [O.4.1] SET_BRM ||
#endif                                                                                                               // | || [O.4.1] END_BRM ||
#if (OMNI_ARENA_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_ARENA_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_ARENA_DEF_MODE_MASK) || defined(OMNI_ARENA_MAX_BYTES)                                             // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or MAX_BYTES override was set. */                        // | || [O.4.1] DOC_IN2 ||
#define OMNI_ARENA_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_ARENA_DEFAULT_ALIGN) || defined(OMNI_ARENA_MAX_SLOTS)                                             // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D DEFAULT_ALIGN or MAX_SLOTS override was set. */                        // | || [O.4.1] DOC_IN3 ||
#define OMNI_ARENA_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 arena fallback defaults apply. */                      // | || [O.4.1] DOC_IN0 ||
#define OMNI_ARENA_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Arena Policy Valves & Immutable O.3 Axiom Clamps ]------------------------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_ARENA_DEF_MODE_MASK                                                                                     // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 0 mode mask (default 0x0F; bit 3 ZERO_HEAP_LOCK mandatory). */                   // | || [O.4.2] DOC_MOD ||
#define OMNI_ARENA_DEF_MODE_MASK OMNI_ARENA_MODE_ALL                                                                 // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_ARENA_DEF_MODE_MASK */                                                                                // | || [O.4.2] END_MOD ||
#ifndef OMNI_ARENA_MAX_BYTES                                                                                         // | || [O.4.2] IF_BYT  ||
/** @brief Quarantined max bump arena capacity (default 64 MiB, clamped [64..1GiB]). */                              // | || [O.4.2] DOC_BYT ||
#define OMNI_ARENA_MAX_BYTES OMNI_ARENA_MAX_BYTES_DEFAULT_ABS                                                        // | || [DFLT] BYT=64M  ||
#endif /* OMNI_ARENA_MAX_BYTES */                                                                                    // | || [O.4.2] END_BYT ||
#ifndef OMNI_ARENA_DEFAULT_ALIGN                                                                                     // | || [O.4.2] IF_ALN  ||
/** @brief Quarantined default pow2 bump alignment (default 8 B, clamped [1..4096]). */                              // | || [O.4.2] DOC_ALN ||
#define OMNI_ARENA_DEFAULT_ALIGN OMNI_ARENA_ALIGN_DEFAULT_ABS                                                        // | || [DFLT] ALN=8    ||
#endif /* OMNI_ARENA_DEFAULT_ALIGN */                                                                                // | || [O.4.2] END_ALN ||
#ifndef OMNI_ARENA_MAX_SLOTS                                                                                         // | || [O.4.2] IF_SLT  ||
/** @brief Quarantined max slab pool slot count (default 8192, clamped [1..65534]). */                               // | || [O.4.2] DOC_SLT ||
#define OMNI_ARENA_MAX_SLOTS OMNI_ARENA_SLOTS_DEFAULT_ABS                                                            // | || [DFLT] SLT=8K   ||
#endif /* OMNI_ARENA_MAX_SLOTS */                                                                                    // | || [O.4.2] END_SLT ||
#if (OMNI_ARENA_DEF_MODE_MASK > OMNI_ARENA_MODE_ALL)                                                                 // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_ARENA_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                              // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_ARENA_DEF_MODE_MASK & OMNI_ARENA_MODE_ZERO_HEAP_LOCK) != OMNI_ARENA_MODE_ZERO_HEAP_LOCK)                  // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_ARENA_DEF_MODE_MASK disarmed mandatory bit 3 OMNI_ARENA_MODE_ZERO_HEAP_LOCK (0x08)"                 // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_ARENA_MAX_BYTES < OMNI_ARENA_MAX_BYTES_MIN_ABS)                                                            // | || [O.4.2] CLM_BYL ||
#error "O.4 OMNI_ARENA_MAX_BYTES below O.3 floor (64)"                                                               // | || [O.4.2] ERR_BYL ||
#endif                                                                                                               // | || [O.4.2] END_CBL ||
#if (OMNI_ARENA_MAX_BYTES > OMNI_ARENA_MAX_BYTES_MAX_ABS)                                                            // | || [O.4.2] CLM_BYH ||
#error "O.4 OMNI_ARENA_MAX_BYTES exceeded O.3 ceiling (1073741824)"                                                  // | || [O.4.2] ERR_BYH ||
#endif                                                                                                               // | || [O.4.2] END_CBH ||
#if (OMNI_ARENA_DEFAULT_ALIGN < OMNI_ARENA_ALIGN_MIN_ABS)                                                            // | || [O.4.2] CLM_ALL ||
#error "O.4 OMNI_ARENA_DEFAULT_ALIGN below O.3 floor (1)"                                                            // | || [O.4.2] ERR_ALL ||
#endif                                                                                                               // | || [O.4.2] END_CAL ||
#if (OMNI_ARENA_DEFAULT_ALIGN > OMNI_ARENA_ALIGN_MAX_ABS)                                                            // | || [O.4.2] CLM_ALH ||
#error "O.4 OMNI_ARENA_DEFAULT_ALIGN exceeded O.3 ceiling (4096)"                                                    // | || [O.4.2] ERR_ALH ||
#endif                                                                                                               // | || [O.4.2] END_CAH ||
#if (((OMNI_ARENA_DEFAULT_ALIGN) & ((OMNI_ARENA_DEFAULT_ALIGN) - 1U)) != 0U)                                         // | || [O.4.2] CLM_AP2 ||
#error "O.4 OMNI_ARENA_DEFAULT_ALIGN must be a power of two"                                                         // | || [O.4.2] ERR_AP2 ||
#endif                                                                                                               // | || [O.4.2] END_CP2 ||
#if (OMNI_ARENA_MAX_SLOTS < OMNI_ARENA_SLOTS_MIN_ABS)                                                                // | || [O.4.2] CLM_SLL ||
#error "O.4 OMNI_ARENA_MAX_SLOTS below O.3 floor (1)"                                                                // | || [O.4.2] ERR_SLL ||
#endif                                                                                                               // | || [O.4.2] END_CSL ||
#if (OMNI_ARENA_MAX_SLOTS > OMNI_ARENA_SLOTS_MAX_ABS)                                                                // | || [O.4.2] CLM_SLH ||
#error "O.4 OMNI_ARENA_MAX_SLOTS exceeded O.3 ceiling (65534)"                                                       // | || [O.4.2] ERR_SLH ||
#endif                                                                                                               // | || [O.4.2] END_CSH ||
// || | ---[ O.4.3: Twin-Rail Enums, 8B/16B/20B Fixed PODs, Portable Handles & Provenance Helpers ]-------------------  | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_arena_source OMNI_ENUM_U32 {                                                                   // | || [O.4.3] SRC_ENM ||
  OMNI_ARENA_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                    // | || [O.4.3] SRC_FLB ||
  OMNI_ARENA_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                                // | || [O.4.3] SRC_CFG ||
  OMNI_ARENA_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                     // | || [O.4.3] SRC_DAT ||
  OMNI_ARENA_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                    // | || [O.4.3] SRC_CFD ||
} omnicode_arena_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI status for Floor 2F Leaf 0 arena & slab operations (+1/0/-1/-2). */                        // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_arena_status {                                                                                 // | || [O.4.3] ST_ENUM ||
  OMNI_ARENA_PROCEED = 1,   /**< +1:PROCEED: full 0x0F mode, valid alloc/free & Rev 5 ok. */                         // | || [+1] PROCEED    ||
  OMNI_ARENA_AWAIT = 0,     /**< 0:AWAIT: fallback or narrowed mode holding calmly (0x06A6). */                      // | || [0] AWAIT       ||
  OMNI_ARENA_ROLLBACK = -1, /**< -1:ROLLBACK: OOM, bad align, stale mark, double-free or OOB cfg. */                 // | || [-1] ROLLBACK   ||
  OMNI_ARENA_HALT = -2      /**< NULL:HALT (-2): ZERO_HEAP_LOCK off, void rev or upstream err. */                    // | || [NULL] HALT     ||
} omnicode_arena_status_t;                                                                                           // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_arena_cpi_signal {                                                                             // | || [O.4.3] CPI_ENM ||
  OMNI_ARENA_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Floor 2F Leaf 0 arena ground clear. */                      // | || [+1] CPI_CLEAR  ||
  OMNI_ARENA_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected config or narrowed lanes. */                   // | || [0] CPI_CATCH   ||
  OMNI_ARENA_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on OOM/double-free/rev fault. */                 // | || [-1] CPI_THROW  ||
  OMNI_ARENA_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on void/ZERO_HEAP_LOCK. */                    // | || [NULL] CPI_TRIP ||
} omnicode_arena_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Leaf 0 arena policy card (2B align, 0 pad, #[repr(C)] ready). */                        // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_arena_cfg {                                                                                  // | || [O.4.3] CFG_STR ||
  uint16_t interface_rev; /**< Interface rev pinned to Rev 5 (bytes 0..1). */                                        // | || [POD] REV       ||
  uint16_t max_slots;     /**< Max slab pool slot bound in [1..65534] (bytes 2..3). */                               // | || [POD] MAX_SLT   ||
  uint16_t default_align; /**< Default pow2 bump align in [1..4096] (bytes 4..5). */                                 // | || [POD] DEF_ALN   ||
  uint8_t mode_mask;      /**< Active 4-lane mask in 0x08..0x0F (byte 6). */                                         // | || [POD] MODE_MSK  ||
  uint8_t reserved_pad;   /**< Zero-initialized ABI pad byte (byte 7). */                                            // | || [POD] PAD_ZERO  ||
} omnicode_arena_cfg_t;                                                                                            // ==| || [POD] END_CFG   ||
/** @brief Stack-only 16B POD bump arena checkpoint with generation guard (0 pad). */                                // | || [O.4.3] DOC_MRK ||
typedef struct omnicode_arena_mark {                                                                                 // | || [O.4.3] MRK_STR ||
  uint64_t offset;     /**< Saved byte offset inside caller backing buffer (bytes 0..7). */                          // | || [POD] MRK_OFF   ||
  uint64_t generation; /**< Saved arena generation; mismatch rejects stale rewind (bytes 8..15). */                  // | || [POD] MRK_GEN   ||
} omnicode_arena_mark_t;                                                                                           // ==| || [POD] END_MRK   ||
/** @brief Portable caller-owned zero-heap bump arena handle (size scales with pointer width). */                    // | || [O.4.3] DOC_ARN ||
typedef struct omnicode_arena {                                                                                      // | || [O.4.3] ARN_STR ||
  uint8_t *base;       /**< Caller-owned backing byte buffer (never freed by Track 0). */                            // | || [HDL] ARN_BASE  ||
  size_t cap;          /**< Backing buffer capacity in bytes (bounded [1..1GiB]). */                                 // | || [HDL] ARN_CAP   ||
  size_t offset;       /**< Monotonic current bump offset within [0..cap]. */                                        // | || [HDL] ARN_OFF   ||
  uint64_t generation; /**< Monotonic reset epoch (>= 1 when live; invalidates stale marks). */                      // | || [HDL] ARN_GEN   ||
} omnicode_arena_t;                                                                                                // ==| || [HDL] END_ARN   ||
/** @brief Portable caller-owned u16-indexed fixed-stride slab pool with double-free guard. */                       // | || [O.4.3] DOC_SLB ||
typedef struct omnicode_slab_pool {                                                                                  // | || [O.4.3] SLB_STR ||
  uint8_t *backing;    /**< Caller-owned contiguous backing memory (stride * slot_count B). */                       // | || [HDL] SLB_BAK   ||
  uint16_t *next_idx;  /**< Caller-owned u16 intrusive free-list array (slot_count entries). */                      // | || [HDL] SLB_NXT   ||
  uint64_t *used_bits; /**< Caller-owned u64 occupancy bitmap (ceil(slot_count/64) words). */                        // | || [HDL] SLB_USE   ||
  size_t stride;       /**< Exact byte stride per fixed slab slot (>= 1 B). */                                       // | || [HDL] SLB_STR   ||
  uint16_t slot_count; /**< Total slots governed by this pool ([1..65534]). */                                       // | || [HDL] SLB_CNT   ||
  uint16_t free_head;  /**< Head free slot index, or 0xFFFF when exhausted. */                                       // | || [HDL] SLB_HED   ||
  uint16_t used_count; /**< Currently allocated slot count in [0..slot_count]. */                                    // | || [HDL] SLB_USD   ||
  uint16_t bit_words;  /**< Number of u64 words in caller used_bits array. */                                        // | || [HDL] SLB_WRD   ||
} omnicode_slab_pool_t;                                                                                            // ==| || [HDL] END_SLB   ||
/** @brief Stack-only 4B POD u16 intrusive doubly-linked node (0 raw pointers; 0xFFFE detached). */                  // | || [O.4.3] DOC_DN  ||
typedef struct omnicode_idx_dnode {                                                                                  // | || [O.4.3] DN_STR  ||
  uint16_t prev; /**< Previous slot idx, 0xFFFF at head, or 0xFFFE when unlinked (bytes 0..1). */                    // | || [POD] DN_PRV    ||
  uint16_t next; /**< Next slot idx, 0xFFFF at tail, or 0xFFFE when unlinked (bytes 2..3). */                        // | || [POD] DN_NXT    ||
} omnicode_idx_dnode_t;                                                                                            // ==| || [POD] END_DN    ||
/** @brief Stack-only 8B POD u16 intrusive doubly-linked list head/tail over shared node table. */                   // | || [O.4.3] DOC_DL  ||
typedef struct omnicode_idx_dlist {                                                                                  // | || [O.4.3] DL_STR  ||
  uint16_t head;  /**< Head slot idx, or 0xFFFF when empty (bytes 0..1). */                                          // | || [POD] DL_HED    ||
  uint16_t tail;  /**< Tail slot idx, or 0xFFFF when empty (bytes 2..3). */                                          // | || [POD] DL_TAL    ||
  uint16_t count; /**< Live linked node count in [0..cap] (bytes 4..5). */                                           // | || [POD] DL_CNT    ||
  uint16_t cap;   /**< Governed node table capacity in [1..65534] (bytes 6..7). */                                   // | || [POD] DL_CAP    ||
} omnicode_idx_dlist_t;                                                                                            // ==| || [POD] END_DL    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 0 arena posture & 0x01 baton. */                             // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_arena_flight_card {                                                                          // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev (Rev 5, bytes 0..3). */                                                 // | || [FC] INTF_REV   ||
  uint16_t max_slots;     /**< Resolved max slab slots (bytes 4..5). */                                              // | || [FC] MAX_SLT    ||
  uint16_t default_align; /**< Resolved default pow2 alignment (bytes 6..7). */                                      // | || [FC] DEF_ALN    ||
  uint8_t mode_mask;      /**< Resolved active mode mask (0x08..0x0F, byte 8). */                                    // | || [FC] MODE_MASK  ||
  uint8_t upstream_mask;  /**< Verified upstream codes baton (0x01, byte 9). */                                      // | || [FC] UPS_MASK   ||
  uint8_t source;         /**< Provenance tag (0..3, byte 10). */                                                    // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit latch (1=pass/rest, 0=refused, byte 11). */                                    // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 caliper & upstream verdict (byte 12). */                                  // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 bump/slab & fault verdict (byte 13). */                                   // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad verdict (byte 14). */                                  // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 emergence verdict (byte 15). */                                           // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- ground clarity (+1/0/-1/-2, byte 16). */                                   // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI control state (+1/0/-1/-2, byte 17). */                                     // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Composite gate meet(macro, micro) (byte 18). */                                       // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 2F baton (0x01, byte 19). */                                         // | || [FC] BATON_MSK  ||
} omnicode_arena_flight_card_t;                                                                                    // ==| || [FC] END_FC     ||
/** @brief Internal compiled-default field aliases avoiding backslash continuations. */                              // | || [O.4.3] DOC_DAL ||
#define OMNI_ARENA_DFLT_REV ((uint16_t)OMNI_ARENA_INTERFACE_REV)                                                     // | || [O.4.3] D_REV   ||
#define OMNI_ARENA_DFLT_SLT ((uint16_t)OMNI_ARENA_MAX_SLOTS)                                                         // | || [O.4.3] D_SLT   ||
#define OMNI_ARENA_DFLT_ALN ((uint16_t)OMNI_ARENA_DEFAULT_ALIGN)                                                     // | || [O.4.3] D_ALN   ||
#define OMNI_ARENA_DFLT_MOD ((uint8_t)OMNI_ARENA_DEF_MODE_MASK)                                                      // | || [O.4.3] D_MOD   ||
#define OMNI_ARENA_DFLT_PAD ((uint8_t)0U)                                                                            // | || [O.4.3] D_PAD   ||
#define OMNI_ARENA_DFLT_HI OMNI_ARENA_DFLT_REV, OMNI_ARENA_DFLT_SLT, OMNI_ARENA_DFLT_ALN                             // | || [O.4.3] D_HI    ||
#define OMNI_ARENA_DFLT_LO OMNI_ARENA_DFLT_MOD, OMNI_ARENA_DFLT_PAD                                                  // | || [O.4.3] D_LO    ||
/** @brief Compiled active Leaf 0 arena policy card initializer (O.4.1/O.4.2). */                                    // | || [O.4.3] DOC_INI ||
#define OMNI_ARENA_DEFAULT_CFG {OMNI_ARENA_DFLT_HI, OMNI_ARENA_DFLT_LO}                                              // | || [O.4.3] DFLT_CF ||
/** @brief Baseline survival fallback field aliases pinned directly to O.3 rails. */                                 // | || [O.4.3] DOC_FBL ||
#define OMNI_ARENA_FB_SLT ((uint16_t)OMNI_ARENA_SLOTS_DEFAULT_ABS)                                                   // | || [O.4.3] FB_SLT  ||
#define OMNI_ARENA_FB_ALN ((uint16_t)OMNI_ARENA_ALIGN_DEFAULT_ABS)                                                   // | || [O.4.3] FB_ALN  ||
#define OMNI_ARENA_FB_MOD ((uint8_t)OMNI_ARENA_MODE_ALL)                                                             // | || [O.4.3] FB_MOD  ||
#define OMNI_ARENA_FB_HI OMNI_ARENA_DFLT_REV, OMNI_ARENA_FB_SLT, OMNI_ARENA_FB_ALN                                   // | || [O.4.3] FB_HI   ||
#define OMNI_ARENA_FB_LO OMNI_ARENA_FB_MOD, OMNI_ARENA_DFLT_PAD                                                      // | || [O.4.3] FB_LO   ||
/** @brief Pure baseline survival fallback arena POD initializer (O.3 defaults). */                                  // | || [O.4.3] DOC_FBC ||
#define OMNI_ARENA_FALLBACK_CFG {OMNI_ARENA_FB_HI, OMNI_ARENA_FB_LO}                                                 // | || [O.4.3] FLBK_CF ||
/** @brief Return compiled active 8B Floor 2F Leaf 0 arena policy card. */                                           // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_arena_cfg_t omni_arena_default_cfg(void) OMNI_NOEXCEPT {                       // | || [O.4.3] FN_DCF  ||
  const omnicode_arena_cfg_t c = OMNI_ARENA_DEFAULT_CFG;                                                             // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return pure baseline 8B survival fallback arena policy card. */                                           // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_arena_cfg_t omni_arena_fallback_cfg(void) OMNI_NOEXCEPT {                      // | || [O.4.3] FN_FCF  ||
  const omnicode_arena_cfg_t c = OMNI_ARENA_FALLBACK_CFG;                                                            // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_arena_source_is_valid(                                                        // | || [O.4.3] FN_SV   ||
    omnicode_arena_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_ARENA_SRC_CONFIG_DATA;                                            // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_arena_source_is_fallback(                                                     // | || [O.4.3] FN_SF   ||
    omnicode_arena_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SF  ||
  return src == OMNI_ARENA_SRC_FALLBACK;                                                                           // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief True iff valid provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                          // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_arena_source_has_config(                                                      // | || [O.4.3] FN_SC   ||
    omnicode_arena_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SC  ||
  return omni_arena_source_is_valid(src)                                                                             // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_ARENA_SRC_CONFIG) != 0U);                                        // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_arena_source_has_data(                                                        // | || [O.4.3] FN_SD   ||
    omnicode_arena_source_t src) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] ARG_SD  ||
  return omni_arena_source_is_valid(src)                                                                             // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_ARENA_SRC_DATA) != 0U);                                          // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Carves aligned slices out of caller buffers and recycles fixed-size slots with instant : || [O.5] HUMAN     ||
// ||   :   checks against running out of space, stale checkpoint rewinds, or freeing the same slot twice.              : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Locks ALLOC_ZERO_HEAP, pow2 align [1..4096], 16B generation marks,      : || [O.5] ENGINE    ||
// ||   :   u16 free-list slab pools with u64 occupancy bitmaps & 8B/20B Flight Card PODs in freestanding C/C++/ASM.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Floor 0/2A intake, ZERO_HEAP_LOCK & 8B/16B/20B PODs locked; yielding cleanly to Block 3 Body.                 : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Bump Arena, Slab Pool & T4 Policy         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Bump Arena & Marks | [B.2] u16 Index Slab Pool | [B.3] T4 Policy | [B.4] WHY        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only zero-heap bump arena & fixed slab engine (zero malloc/float). | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Bump Arena  : Init, checked pow2 alloc/alloc_zero, 16B checkpoint/rewind, reset & remaining. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Slab Pool   : Caller-owned u16 free-list slab init, alloc & double-free-guarded free.        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x06A1..0x06A6 cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Caller-Owned Zero-Heap Bump Arena & Generation Checkpoints | Z=0 BUMP ]-----------------------+ || [B.1] BUMP      ||
// || | DOC: WHAT - Initializes caller backing buffers, allocates pow2-aligned spans & tracks 16B generation marks.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Overflow-checked alignment + monotonic generation stop silent overrun and stale rewind corruption.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses prelude/bits.h omni_align_up_size/omni_add_size_checked & prelude/bytes.h omni_zero_bytes.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Bump Arena Init, Checked Aligned Alloc, Checkpoint, Rewind, Reset & Remaining ]-------------------- | || [B.1.1] BUMP    ||
/** @brief True iff pow2 align lies inside immutable O.3 bounds [1..4096]. */                                        // | || [B.1.1] DOC_AV  ||
OMNI_NODISCARD static inline bool omni_arena_align_is_valid(size_t align_bytes) OMNI_NOEXCEPT {                      // | || [B.1.1] FN_AV   ||
  return (align_bytes >= (size_t)OMNI_ARENA_ALIGN_MIN_ABS)                                                           // | || [B.1.1] AV_LO   ||
      && (align_bytes <= (size_t)OMNI_ARENA_ALIGN_MAX_ABS)                                                           // | || [B.1.1] AV_HI   ||
      && omni_is_pow2_size(align_bytes);                                                                           // ==| || [B.1.1] AV_P2   ||
}                                                                                                                    // | || [B.1.1] END_AV  ||
/** @brief Initialize zero-heap bump arena over caller backing buffer (cap in [1..1GiB]). */                         // | || [B.1.1] DOC_IN  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_init(                                             // | || [B.1.1] FN_IN1  ||
    omnicode_arena_t *OMNI_RESTRICT arena, void *backing, size_t cap_bytes) OMNI_NOEXCEPT {                          // | || [B.1.1] FN_IN2  ||
  if ((arena == OMNI_NULL) || (backing == OMNI_NULL)) { return OMNI_ARENA_ROLLBACK; }                                // | || [B.1.1] IN_NUL  ||
  if ((cap_bytes == 0U) || (cap_bytes > (size_t)OMNI_ARENA_MAX_BYTES_MAX_ABS)) {                                     // | || [B.1.1] IN_CAP  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] IN_CRB  ||
  }                                                                                                                  // | || [B.1.1] IN_ECP  ||
  arena->base = (uint8_t *)backing;                                                                                  // | || [B.1.1] IN_BAS  ||
  arena->cap = cap_bytes;                                                                                            // | || [B.1.1] IN_SET  ||
  arena->offset = 0U;                                                                                                // | || [B.1.1] IN_OFF  ||
  arena->generation = OMNI_ARENA_GEN_INIT;                                                                           // | || [B.1.1] IN_GEN  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] IN_OK   ||
}                                                                                                                    // | || [B.1.1] END_IN  ||
/** @brief Allocate size_bytes aligned to pow2 align_bytes from bump arena (atomic on fault). */                     // | || [B.1.1] DOC_AL  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_alloc(                                            // | || [B.1.1] FN_AL1  ||
    omnicode_arena_t *OMNI_RESTRICT arena, size_t size_bytes, size_t align_bytes,                                    // | || [B.1.1] FN_AL2  ||
    void **OMNI_RESTRICT out_ptr) OMNI_NOEXCEPT {                                                                    // | || [B.1.1] FN_AL3  ||
  size_t aligned_off = 0U;                                                                                           // | || [B.1.1] AL_AOF  ||
  size_t next_off = 0U;                                                                                              // | || [B.1.1] AL_NOF  ||
  if ((arena == OMNI_NULL) || (arena->base == OMNI_NULL) || (out_ptr == OMNI_NULL)) {                                // | || [B.1.1] AL_NUL  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] AL_NRB  ||
  }                                                                                                                  // | || [B.1.1] AL_ENL  ||
  if ((arena->generation == 0ULL) || (arena->offset > arena->cap)                                                    // | || [B.1.1] AL_ST1  ||
      || (size_bytes == 0U) || !omni_arena_align_is_valid(align_bytes)) {                                            // | || [B.1.1] AL_ST2  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] AL_SRB  ||
  }                                                                                                                  // | || [B.1.1] AL_EST  ||
  if (omni_align_up_size(arena->offset, align_bytes, &aligned_off) != OMNI_BITS_PROCEED) {                           // | || [B.1.1] AL_ALN  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] AL_ARB  ||
  }                                                                                                                  // | || [B.1.1] AL_EAL  ||
  if ((omni_add_size_checked(aligned_off, size_bytes, &next_off) != OMNI_BITS_PROCEED)                               // | || [B.1.1] AL_ADD  ||
      || (next_off > arena->cap)) {                                                                                  // | || [B.1.1] AL_CAP  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] AL_CRB  ||
  }                                                                                                                  // | || [B.1.1] AL_EAD  ||
  arena->offset = next_off;                                                                                          // | || [B.1.1] AL_CMT  ||
  *out_ptr = (void *)(arena->base + aligned_off);                                                                    // | || [B.1.1] AL_WR   ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] AL_OK   ||
}                                                                                                                    // | || [B.1.1] END_AL  ||
/** @brief Allocate aligned bump slice and zero-fill every byte via prelude/bytes.h. */                              // | || [B.1.1] DOC_AZ  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_alloc_zero(                                       // | || [B.1.1] FN_AZ1  ||
    omnicode_arena_t *OMNI_RESTRICT arena, size_t size_bytes, size_t align_bytes,                                    // | || [B.1.1] FN_AZ2  ||
    void **OMNI_RESTRICT out_ptr) OMNI_NOEXCEPT {                                                                    // | || [B.1.1] FN_AZ3  ||
  void *ptr = OMNI_NULL;                                                                                             // | || [B.1.1] AZ_PTR  ||
  const enum omnicode_arena_status st = omni_arena_alloc(arena, size_bytes, align_bytes, &ptr);                      // | || [B.1.1] AZ_GO   ||
  if (st != OMNI_ARENA_PROCEED) { return st; }                                                                       // | || [B.1.1] AZ_ERR  ||
  omni_zero_bytes(ptr, size_bytes);                                                                                  // | || [B.1.1] AZ_ZRO  ||
  *out_ptr = ptr;                                                                                                    // | || [B.1.1] AZ_WR   ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] AZ_OK   ||
}                                                                                                                    // | || [B.1.1] END_AZ  ||
/** @brief Capture 16B generation-stamped arena checkpoint for bounded nested rewind. */                             // | || [B.1.1] DOC_CP  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_checkpoint(                                       // | || [B.1.1] FN_CP1  ||
    const omnicode_arena_t *arena, omnicode_arena_mark_t *OMNI_RESTRICT out_mark) OMNI_NOEXCEPT {                    // | || [B.1.1] FN_CP2  ||
  if ((arena == OMNI_NULL) || (out_mark == OMNI_NULL) || (arena->base == OMNI_NULL)                                  // | || [B.1.1] CP_NUL  ||
      || (arena->generation == 0ULL) || (arena->offset > arena->cap)) {                                              // | || [B.1.1] CP_INV  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] CP_RBK  ||
  }                                                                                                                  // | || [B.1.1] CP_END  ||
  out_mark->offset = (uint64_t)arena->offset;                                                                        // | || [B.1.1] CP_OFF  ||
  out_mark->generation = arena->generation;                                                                          // | || [B.1.1] CP_GEN  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] CP_OK   ||
}                                                                                                                    // | || [B.1.1] END_CP  ||
/** @brief Rewind arena to a matching-generation checkpoint; rejects stale/forward marks. */                         // | || [B.1.1] DOC_RW  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_rewind(                                           // | || [B.1.1] FN_RW1  ||
    omnicode_arena_t *OMNI_RESTRICT arena, const omnicode_arena_mark_t *mark) OMNI_NOEXCEPT {                        // | || [B.1.1] FN_RW2  ||
  if ((arena == OMNI_NULL) || (mark == OMNI_NULL) || (arena->base == OMNI_NULL)) {                                   // | || [B.1.1] RW_NUL  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] RW_NRB  ||
  }                                                                                                                  // | || [B.1.1] RW_ENL  ||
  if ((arena->generation == 0ULL) || (mark->generation != arena->generation)                                         // | || [B.1.1] RW_GEN  ||
      || (mark->offset > (uint64_t)arena->offset)) {                                                                 // | || [B.1.1] RW_OFF  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] RW_GRB  ||
  }                                                                                                                  // | || [B.1.1] RW_EGN  ||
  arena->offset = (size_t)mark->offset;                                                                              // | || [B.1.1] RW_SET  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] RW_OK   ||
}                                                                                                                    // | || [B.1.1] END_RW  ||
/** @brief Reset bump offset to 0, optionally scrub used bytes & bump generation epoch. */                           // | || [B.1.1] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_reset(                                            // | || [B.1.1] FN_RS1  ||
    omnicode_arena_t *OMNI_RESTRICT arena, bool zero_scrub) OMNI_NOEXCEPT {                                          // | || [B.1.1] FN_RS2  ||
  uint64_t next_gen = 0ULL;                                                                                          // | || [B.1.1] RS_NG   ||
  if ((arena == OMNI_NULL) || (arena->base == OMNI_NULL)                                                             // | || [B.1.1] RS_NUL  ||
      || (arena->generation == 0ULL) || (arena->offset > arena->cap)) {                                              // | || [B.1.1] RS_INV  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] RS_RBK  ||
  }                                                                                                                  // | || [B.1.1] RS_END  ||
  if (zero_scrub && (arena->offset > 0U)) { omni_zero_bytes(arena->base, arena->offset); }                           // | || [B.1.1] RS_SCR  ||
  arena->offset = 0U;                                                                                                // | || [B.1.1] RS_ZRO  ||
  next_gen = arena->generation + 1ULL;                                                                               // | || [B.1.1] RS_INC  ||
  arena->generation = (next_gen == 0ULL) ? OMNI_ARENA_GEN_INIT : next_gen;                                           // | || [B.1.1] RS_WRP  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] RS_OK   ||
}                                                                                                                    // | || [B.1.1] END_RS  ||
/** @brief Query remaining unallocated bytes in bump arena without mutating state. */                                // | || [B.1.1] DOC_RM  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_remaining(                                        // | || [B.1.1] FN_RM1  ||
    const omnicode_arena_t *arena, size_t *OMNI_RESTRICT out_bytes) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_RM2  ||
  if ((arena == OMNI_NULL) || (out_bytes == OMNI_NULL) || (arena->base == OMNI_NULL)                                 // | || [B.1.1] RM_NUL  ||
      || (arena->generation == 0ULL) || (arena->offset > arena->cap)) {                                              // | || [B.1.1] RM_INV  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] RM_RBK  ||
  }                                                                                                                  // | || [B.1.1] RM_END  ||
  *out_bytes = arena->cap - arena->offset;                                                                           // | || [B.1.1] RM_WR   ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] RM_OK   ||
}                                                                                                                    // | || [B.1.1] END_RM  ||
/** @brief Query currently allocated byte offset in bump arena without mutating state. */                            // | || [B.1.1] DOC_US  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_used(                                             // | || [B.1.1] FN_US1  ||
    const omnicode_arena_t *arena, size_t *OMNI_RESTRICT out_bytes) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_US2  ||
  if ((arena == OMNI_NULL) || (out_bytes == OMNI_NULL)) { return OMNI_ARENA_HALT; }                                  // | || [B.1.1] US_HLT  ||
  if ((arena->base == OMNI_NULL) || (arena->generation == 0ULL) || (arena->offset > arena->cap)) {                   // | || [B.1.1] US_INV  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] US_RBK  ||
  }                                                                                                                  // | || [B.1.1] US_END  ||
  *out_bytes = arena->offset;                                                                                        // | || [B.1.1] US_WR   ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] US_OK   ||
}                                                                                                                    // | || [B.1.1] END_US  ||
/** @brief Allocate overflow-checked array (count * elem_size) aligned to align_bytes. */                            // | || [B.1.1] DOC_AA  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_alloc_array(                                      // | || [B.1.1] FN_AA1  ||
    omnicode_arena_t *OMNI_RESTRICT arena, size_t count, size_t elem_size,                                           // | || [B.1.1] FN_AA2  ||
    size_t align_bytes, void **OMNI_RESTRICT out_ptr) OMNI_NOEXCEPT {                                                // | || [B.1.1] FN_AA3  ||
  size_t total_bytes = 0U;                                                                                           // | || [B.1.1] AA_TOT  ||
  if ((arena == OMNI_NULL) || (out_ptr == OMNI_NULL)) { return OMNI_ARENA_HALT; }                                    // | || [B.1.1] AA_HLT  ||
  if ((count == 0U) || (elem_size == 0U)                                                                             // | || [B.1.1] AA_CHK1 ||
      || (omni_mul_size_checked(count, elem_size, &total_bytes) != OMNI_BITS_PROCEED)) {                             // | || [B.1.1] AA_CHK2 ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] AA_RBK  ||
  }                                                                                                                  // | || [B.1.1] AA_ECK  ||
  return omni_arena_alloc(arena, total_bytes, align_bytes, out_ptr);                                               // ==| || [B.1.1] AA_GO   ||
}                                                                                                                    // | || [B.1.1] END_AA  ||
/** @brief Allocate overflow-checked aligned array and zero-fill every allocated byte. */                            // | || [B.1.1] DOC_AAZ ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_alloc_array_zero(                                 // | || [B.1.1] FN_AAZ1 ||
    omnicode_arena_t *OMNI_RESTRICT arena, size_t count, size_t elem_size,                                           // | || [B.1.1] FN_AAZ2 ||
    size_t align_bytes, void **OMNI_RESTRICT out_ptr) OMNI_NOEXCEPT {                                                // | || [B.1.1] FN_AAZ3 ||
  size_t total_bytes = 0U;                                                                                           // | || [B.1.1] AAZ_TOT ||
  void *ptr = OMNI_NULL;                                                                                             // | || [B.1.1] AAZ_PTR ||
  enum omnicode_arena_status st;                                                                                     // | || [B.1.1] AAZ_ST  ||
  if ((arena == OMNI_NULL) || (out_ptr == OMNI_NULL)) { return OMNI_ARENA_HALT; }                                    // | || [B.1.1] AAZ_HLT ||
  if ((count == 0U) || (elem_size == 0U)                                                                             // | || [B.1.1] AAZ_CK1 ||
      || (omni_mul_size_checked(count, elem_size, &total_bytes) != OMNI_BITS_PROCEED)) {                             // | || [B.1.1] AAZ_CK2 ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] AAZ_RBK ||
  }                                                                                                                  // | || [B.1.1] AAZ_ECK ||
  st = omni_arena_alloc_array(arena, count, elem_size, align_bytes, &ptr);                                           // | || [B.1.1] AAZ_GO  ||
  if (st != OMNI_ARENA_PROCEED) { return st; }                                                                       // | || [B.1.1] AAZ_ERR ||
  omni_zero_bytes(ptr, total_bytes);                                                                                 // | || [B.1.1] AAZ_ZRO ||
  *out_ptr = ptr;                                                                                                    // | || [B.1.1] AAZ_WR  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] AAZ_OK  ||
}                                                                                                                    // | || [B.1.1] END_AAZ ||
/** @brief Carve isolated zero-scrubbed child sub-arena for suspended Scene-Reel frames. */                          // | || [B.1.1] DOC_SUB ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_sub_init(                                         // | || [B.1.1] FN_SUB1 ||
    omnicode_arena_t *OMNI_RESTRICT parent, size_t sub_cap_bytes, size_t align_bytes,                                // | || [B.1.1] FN_SUB2 ||
    omnicode_arena_t *OMNI_RESTRICT out_child) OMNI_NOEXCEPT {                                                       // | || [B.1.1] FN_SUB3 ||
  void *sub_mem = OMNI_NULL;                                                                                         // | || [B.1.1] SUB_MEM ||
  enum omnicode_arena_status st;                                                                                     // | || [B.1.1] SUB_ST  ||
  if ((parent == OMNI_NULL) || (out_child == OMNI_NULL)) { return OMNI_ARENA_HALT; }                                 // | || [B.1.1] SUB_HLT ||
  if ((sub_cap_bytes < (size_t)OMNI_ARENA_MAX_BYTES_MIN_ABS)                                                         // | || [B.1.1] SUB_MN  ||
      || (sub_cap_bytes > (size_t)OMNI_ARENA_MAX_BYTES_MAX_ABS)) {                                                   // | || [B.1.1] SUB_MX  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] SUB_CRB ||
  }                                                                                                                  // | || [B.1.1] SUB_ECK ||
  st = omni_arena_alloc_zero(parent, sub_cap_bytes, align_bytes, &sub_mem);                                          // | || [B.1.1] SUB_AL  ||
  if (st != OMNI_ARENA_PROCEED) { return st; }                                                                       // | || [B.1.1] SUB_ERR ||
  return omni_arena_init(out_child, sub_mem, sub_cap_bytes);                                                       // ==| || [B.1.1] SUB_OK  ||
}                                                                                                                    // | || [B.1.1] END_SUB ||
/** @brief True iff [ptr, ptr+len) lies strictly inside arena live region [base, base+offset). */                    // | || [B.1.1] DOC_CS  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_contains_span(                                    // | || [B.1.1] FN_CS1  ||
    const omnicode_arena_t *arena, const void *ptr, size_t len,                                                      // | || [B.1.1] FN_CS2  ||
    bool *OMNI_RESTRICT out_ok) OMNI_NOEXCEPT {                                                                      // | || [B.1.1] FN_CS3  ||
  uintptr_t base_u = 0U;                                                                                             // | || [B.1.1] CS_BU   ||
  uintptr_t ptr_u = 0U;                                                                                              // | || [B.1.1] CS_PU   ||
  uintptr_t rel_u = 0U;                                                                                              // | || [B.1.1] CS_RU   ||
  if ((arena == OMNI_NULL) || (out_ok == OMNI_NULL)) { return OMNI_ARENA_HALT; }                                     // | || [B.1.1] CS_HLT  ||
  if ((arena->base == OMNI_NULL) || (arena->generation == 0ULL) || (arena->offset > arena->cap)) {                   // | || [B.1.1] CS_INV  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] CS_RBK  ||
  }                                                                                                                  // | || [B.1.1] CS_EIV  ||
  base_u = (uintptr_t)arena->base;                                                                                   // | || [B.1.1] CS_BS   ||
  ptr_u = (uintptr_t)ptr;                                                                                            // | || [B.1.1] CS_PS   ||
  if ((ptr == OMNI_NULL) || (ptr_u < base_u)) {                                                                      // | || [B.1.1] CS_LO   ||
    *out_ok = false;                                                                                                 // | || [B.1.1] CS_FL1  ||
    return OMNI_ARENA_PROCEED;                                                                                       // | || [B.1.1] CS_RT1  ||
  }                                                                                                                  // | || [B.1.1] CS_ELO  ||
  rel_u = ptr_u - base_u;                                                                                            // | || [B.1.1] CS_REL  ||
  if ((rel_u > (uintptr_t)arena->offset) || (len > (arena->offset - (size_t)rel_u))) {                               // | || [B.1.1] CS_HI   ||
    *out_ok = false;                                                                                                 // | || [B.1.1] CS_FL2  ||
    return OMNI_ARENA_PROCEED;                                                                                       // | || [B.1.1] CS_RT2  ||
  }                                                                                                                  // | || [B.1.1] CS_EHI  ||
  *out_ok = true;                                                                                                    // | || [B.1.1] CS_TR   ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] CS_OK   ||
}                                                                                                                    // | || [B.1.1] END_CS  ||
/** @brief Rewind arena to mark only if mark->offset >= frozen_floor->offset (KV prefix guard). */                   // | || [B.1.1] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_rewind_floor(                                     // | || [B.1.1] FN_RF1  ||
    omnicode_arena_t *OMNI_RESTRICT arena, const omnicode_arena_mark_t *mark,                                        // | || [B.1.1] FN_RF2  ||
    const omnicode_arena_mark_t *frozen_floor) OMNI_NOEXCEPT {                                                       // | || [B.1.1] FN_RF3  ||
  if ((arena == OMNI_NULL) || (mark == OMNI_NULL) || (frozen_floor == OMNI_NULL)) {                                  // | || [B.1.1] RF_NUL  ||
    return OMNI_ARENA_HALT;                                                                                          // | || [B.1.1] RF_HLT  ||
  }                                                                                                                  // | || [B.1.1] RF_ENL  ||
  if ((arena->base == OMNI_NULL) || (arena->generation == 0ULL) || (arena->offset > arena->cap)                      // | || [B.1.1] RF_CK1  ||
      || (mark->generation != arena->generation) || (frozen_floor->generation != arena->generation)                  // | || [B.1.1] RF_CK2  ||
      || (frozen_floor->offset > (uint64_t)arena->offset) || (mark->offset < frozen_floor->offset)                   // | || [B.1.1] RF_CK3  ||
      || (mark->offset > (uint64_t)arena->offset)) {                                                                 // | || [B.1.1] RF_CK4  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.1.1] RF_RBK  ||
  }                                                                                                                  // | || [B.1.1] RF_ECK  ||
  arena->offset = (size_t)mark->offset;                                                                              // | || [B.1.1] RF_SET  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.1.1] RF_OK   ||
}                                                                                                                    // | || [B.1.1] END_RF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Caller-Owned u16-Indexed Slab Pool With Double-Free Guard | Z=0 SLAB ]----------------------+ || [B.2] SLAB      ||
// || | DOC: WHAT - Manages fixed-stride slots via caller u16 free-list and u64 occupancy bitmap (0 heap).              | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives O(1) deterministic slot reuse while trapping double-free, OOB, or misaligned free (0x06A4).   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Validates slot pointer arithmetic & occupancy bit before scrubbing and pushing slot to free_head.   | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Slab Occupancy Word Helper, Pool Init, O(1) Alloc & Double-Free-Guarded Free ]--------------------- | || [B.2.1] SLAB    ||
/** @brief Compute required u64 occupancy bitmap words for slot_count (ceil(n / 64)). */                             // | || [B.2.1] DOC_SW  ||
OMNI_NODISCARD static inline uint16_t omni_slab_pool_words_for_slots(                                                // | || [B.2.1] FN_SW1  ||
    uint16_t slot_count) OMNI_NOEXCEPT {                                                                             // | || [B.2.1] FN_SW2  ||
  const uint32_t bpw = (uint32_t)OMNI_ARENA_BITS_PER_WORD;                                                           // | || [B.2.1] SW_BPW  ||
  if (slot_count == 0U) { return 0U; }                                                                               // | || [B.2.1] SW_ZRO  ||
  return (uint16_t)(((uint32_t)slot_count + (bpw - 1U)) / bpw);                                                    // ==| || [B.2.1] SW_RET  ||
}                                                                                                                    // | || [B.2.1] END_SW  ||
/** @brief Initialize u16-indexed fixed-stride slab pool over caller-owned buffers. */                               // | || [B.2.1] DOC_SI  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_slab_pool_init(                                         // | || [B.2.1] FN_SI1  ||
    omnicode_slab_pool_t *OMNI_RESTRICT pool, void *backing, size_t backing_bytes,                                   // | || [B.2.1] FN_SI2  ||
    size_t stride, uint16_t slot_count, uint16_t *OMNI_RESTRICT next_idx_buf,                                        // | || [B.2.1] FN_SI3  ||
    uint64_t *OMNI_RESTRICT used_bits_buf, uint16_t used_words) OMNI_NOEXCEPT {                                      // | || [B.2.1] FN_SI4  ||
  size_t need_bytes = 0U;                                                                                            // | || [B.2.1] SI_NB   ||
  uint16_t req_words = 0U;                                                                                           // | || [B.2.1] SI_RW   ||
  uint16_t i = 0U;                                                                                                   // | || [B.2.1] SI_I    ||
  if ((pool == OMNI_NULL) || (backing == OMNI_NULL)                                                                  // | || [B.2.1] SI_NL1  ||
      || (next_idx_buf == OMNI_NULL) || (used_bits_buf == OMNI_NULL)) {                                              // | || [B.2.1] SI_NL2  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SI_NRB  ||
  }                                                                                                                  // | || [B.2.1] SI_ENL  ||
  if ((stride == 0U) || (slot_count < (uint16_t)OMNI_ARENA_SLOTS_MIN_ABS)                                            // | || [B.2.1] SI_BD1  ||
      || (slot_count > (uint16_t)OMNI_ARENA_SLOTS_MAX_ABS)) {                                                        // | || [B.2.1] SI_BD2  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SI_BRB  ||
  }                                                                                                                  // | || [B.2.1] SI_EBD  ||
  req_words = omni_slab_pool_words_for_slots(slot_count);                                                            // | || [B.2.1] SI_CAL  ||
  if ((used_words < req_words)                                                                                       // | || [B.2.1] SI_WRD  ||
      || (omni_mul_size_checked(stride, (size_t)slot_count, &need_bytes) != OMNI_BITS_PROCEED)                       // | || [B.2.1] SI_MUL  ||
      || (need_bytes > backing_bytes)) {                                                                             // | || [B.2.1] SI_CAP  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SI_CRB  ||
  }                                                                                                                  // | || [B.2.1] SI_EWR  ||
  for (i = 0U; i < slot_count; ++i) {                                                                                // | || [B.2.1] SI_LP1  ||
    next_idx_buf[i] = ((uint32_t)i + 1U < (uint32_t)slot_count)                                                      // | || [B.2.1] SI_LK1  ||
        ? (uint16_t)(i + 1U) : (uint16_t)OMNI_ARENA_SLAB_END_U16;                                                    // | || [B.2.1] SI_LK2  ||
  }                                                                                                                  // | || [B.2.1] SI_EL1  ||
  omni_zero_bytes(used_bits_buf, (size_t)req_words * sizeof(uint64_t));                                              // | || [B.2.1] SI_LP2  ||
  pool->backing = (uint8_t *)backing;                                                                                // | || [B.2.1] SI_SBK  ||
  pool->next_idx = next_idx_buf;                                                                                     // | || [B.2.1] SI_SNX  ||
  pool->used_bits = used_bits_buf;                                                                                   // | || [B.2.1] SI_SUB  ||
  pool->stride = stride;                                                                                             // | || [B.2.1] SI_SST  ||
  pool->slot_count = slot_count;                                                                                     // | || [B.2.1] SI_SSC  ||
  pool->free_head = 0U;                                                                                              // | || [B.2.1] SI_SHD  ||
  pool->used_count = 0U;                                                                                             // | || [B.2.1] SI_SUC  ||
  pool->bit_words = req_words;                                                                                       // | || [B.2.1] SI_SBW  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.1] SI_OK   ||
}                                                                                                                    // | || [B.2.1] END_SI  ||
/** @brief Pop one fixed-stride slot from slab pool in O(1) and mark occupancy bitmap. */                            // | || [B.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_slab_pool_alloc(                                        // | || [B.2.1] FN_SA1  ||
    omnicode_slab_pool_t *OMNI_RESTRICT pool, void **OMNI_RESTRICT out_slot,                                         // | || [B.2.1] FN_SA2  ||
    uint16_t *OMNI_RESTRICT out_idx) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_SA3  ||
  uint16_t idx = 0U;                                                                                                 // | || [B.2.1] SA_IDX  ||
  uint16_t w_i = 0U;                                                                                                 // | || [B.2.1] SA_WI   ||
  uint64_t bit = 0ULL;                                                                                               // | || [B.2.1] SA_BIT  ||
  if ((pool == OMNI_NULL) || (out_slot == OMNI_NULL) || (pool->backing == OMNI_NULL)                                 // | || [B.2.1] SA_NL1  ||
      || (pool->next_idx == OMNI_NULL) || (pool->used_bits == OMNI_NULL) || (pool->stride == 0U)) {                  // | || [B.2.1] SA_NL2  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SA_NRB  ||
  }                                                                                                                  // | || [B.2.1] SA_ENL  ||
  idx = pool->free_head;                                                                                             // | || [B.2.1] SA_HD   ||
  if ((idx == (uint16_t)OMNI_ARENA_SLAB_END_U16) || (idx >= pool->slot_count)) {                                     // | || [B.2.1] SA_FUL  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SA_FRB  ||
  }                                                                                                                  // | || [B.2.1] SA_EFL  ||
  w_i = (uint16_t)((uint32_t)idx / (uint32_t)OMNI_ARENA_BITS_PER_WORD);                                              // | || [B.2.1] SA_WCL  ||
  bit = 1ULL << ((uint32_t)idx % (uint32_t)OMNI_ARENA_BITS_PER_WORD);                                                // | || [B.2.1] SA_BCL  ||
  if ((w_i >= pool->bit_words) || ((pool->used_bits[w_i] & bit) != 0ULL)) {                                          // | || [B.2.1] SA_PAR  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SA_PRB  ||
  }                                                                                                                  // | || [B.2.1] SA_EPR  ||
  pool->used_bits[w_i] |= bit;                                                                                       // | || [B.2.1] SA_SET  ||
  pool->free_head = pool->next_idx[idx];                                                                             // | || [B.2.1] SA_POP  ||
  pool->next_idx[idx] = (uint16_t)OMNI_ARENA_SLAB_END_U16;                                                           // | || [B.2.1] SA_DET  ||
  pool->used_count = (uint16_t)(pool->used_count + 1U);                                                              // | || [B.2.1] SA_INC  ||
  *out_slot = (void *)(pool->backing + ((size_t)idx * pool->stride));                                                // | || [B.2.1] SA_WR   ||
  if (out_idx != OMNI_NULL) { *out_idx = idx; }                                                                      // | || [B.2.1] SA_WIX  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.1] SA_OK   ||
}                                                                                                                    // | || [B.2.1] END_SA  ||
/** @brief Return slab slot by u16 handle in O(1), scrub bytes & guard double-free (0x06A4). */                      // | || [B.2.1] DOC_SFI ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_slab_pool_free_idx(                                     // | || [B.2.1] FN_SFI1 ||
    omnicode_slab_pool_t *OMNI_RESTRICT pool, uint16_t idx) OMNI_NOEXCEPT {                                          // | || [B.2.1] FN_SFI2 ||
  uint16_t w_i = 0U;                                                                                                 // | || [B.2.1] SFI_WI  ||
  uint64_t bit = 0ULL;                                                                                               // | || [B.2.1] SFI_BIT ||
  if ((pool == OMNI_NULL) || (pool->backing == OMNI_NULL) || (pool->next_idx == OMNI_NULL)                           // | || [B.2.1] SFI_NL1 ||
      || (pool->used_bits == OMNI_NULL) || (pool->stride == 0U)) {                                                   // | || [B.2.1] SFI_NL2 ||
    return OMNI_ARENA_HALT;                                                                                          // | || [B.2.1] SFI_HLT ||
  }                                                                                                                  // | || [B.2.1] SFI_ENL ||
  if ((idx >= pool->slot_count) || (pool->used_count == 0U)) {                                                       // | || [B.2.1] SFI_OOB ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SFI_ORB ||
  }                                                                                                                  // | || [B.2.1] SFI_EOB ||
  w_i = (uint16_t)((uint32_t)idx / (uint32_t)OMNI_ARENA_BITS_PER_WORD);                                              // | || [B.2.1] SFI_WCL ||
  bit = 1ULL << ((uint32_t)idx % (uint32_t)OMNI_ARENA_BITS_PER_WORD);                                                // | || [B.2.1] SFI_BCL ||
  if ((w_i >= pool->bit_words) || ((pool->used_bits[w_i] & bit) == 0ULL)) {                                          // | || [B.2.1] SFI_DFR ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SFI_DRB ||
  }                                                                                                                  // | || [B.2.1] SFI_EDF ||
  pool->used_bits[w_i] &= ~bit;                                                                                      // | || [B.2.1] SFI_CLR ||
  omni_zero_bytes(pool->backing + ((size_t)idx * pool->stride), pool->stride);                                       // | || [B.2.1] SFI_ZRO ||
  pool->next_idx[idx] = pool->free_head;                                                                             // | || [B.2.1] SFI_PSH ||
  pool->free_head = idx;                                                                                             // | || [B.2.1] SFI_SHD ||
  pool->used_count = (uint16_t)(pool->used_count - 1U);                                                              // | || [B.2.1] SFI_DEC ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.1] SFI_OK  ||
}                                                                                                                    // | || [B.2.1] END_SFI ||
/** @brief Return slab slot to pool, scrub bytes & reject double-free/OOB/unaligned (0x06A4). */                     // | || [B.2.1] DOC_SF  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_slab_pool_free(                                         // | || [B.2.1] FN_SF1  ||
    omnicode_slab_pool_t *OMNI_RESTRICT pool, void *slot_ptr) OMNI_NOEXCEPT {                                        // | || [B.2.1] FN_SF2  ||
  const uint8_t *slot_b = (const uint8_t *)slot_ptr;                                                                 // | || [B.2.1] SF_SB   ||
  size_t total_bytes = 0U;                                                                                           // | || [B.2.1] SF_TOT  ||
  size_t rel_off = 0U;                                                                                               // | || [B.2.1] SF_OFF  ||
  uint16_t idx = 0U;                                                                                                 // | || [B.2.1] SF_IDX  ||
  if ((pool == OMNI_NULL) || (slot_ptr == OMNI_NULL) || (pool->backing == OMNI_NULL)                                 // | || [B.2.1] SF_NL1  ||
      || (pool->next_idx == OMNI_NULL) || (pool->used_bits == OMNI_NULL) || (pool->stride == 0U)) {                  // | || [B.2.1] SF_NL2  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SF_NRB  ||
  }                                                                                                                  // | || [B.2.1] SF_ENL  ||
  if (omni_mul_size_checked(pool->stride, (size_t)pool->slot_count, &total_bytes)                                    // | || [B.2.1] SF_MUL  ||
      != OMNI_BITS_PROCEED) {                                                                                        // | || [B.2.1] SF_ML2  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SF_MRB  ||
  }                                                                                                                  // | || [B.2.1] SF_EML  ||
  if ((slot_b < pool->backing) || (slot_b >= (pool->backing + total_bytes))) {                                       // | || [B.2.1] SF_OOB  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.1] SF_ORB  ||
  }                                                                                                                  // | || [B.2.1] SF_EOB  ||
  rel_off = (size_t)(slot_b - pool->backing);                                                                        // | || [B.2.1] SF_REL  ||
  if ((rel_off % pool->stride) != 0U) { return OMNI_ARENA_ROLLBACK; }                                                // | || [B.2.1] SF_ALN  ||
  idx = (uint16_t)(rel_off / pool->stride);                                                                          // | || [B.2.1] SF_IXC  ||
  return omni_slab_pool_free_idx(pool, idx);                                                                       // ==| || [B.2.1] SF_OK   ||
}                                                                                                                    // | || [B.2.1] END_SF  ||
/** @brief Inspect whether slab pool slot idx is currently allocated via occupancy bitmap. */                        // | || [B.2.1] DOC_SIU ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_slab_pool_is_used(                                      // | || [B.2.1] FN_SIU1 ||
    const omnicode_slab_pool_t *pool, uint16_t idx,                                                                  // | || [B.2.1] FN_SIU2 ||
    bool *OMNI_RESTRICT out_used) OMNI_NOEXCEPT {                                                                    // | || [B.2.1] FN_SIU3 ||
  uint16_t w_i = 0U;                                                                                                 // | || [B.2.1] SIU_WI  ||
  uint64_t bit = 0ULL;                                                                                               // | || [B.2.1] SIU_BIT ||
  if ((pool == OMNI_NULL) || (out_used == OMNI_NULL) || (pool->backing == OMNI_NULL)                                 // | || [B.2.1] SIU_NL1 ||
      || (pool->used_bits == OMNI_NULL) || (pool->stride == 0U)) {                                                   // | || [B.2.1] SIU_NL2 ||
    return OMNI_ARENA_HALT;                                                                                          // | || [B.2.1] SIU_HLT ||
  }                                                                                                                  // | || [B.2.1] SIU_ENL ||
  if (idx >= pool->slot_count) { return OMNI_ARENA_ROLLBACK; }                                                       // | || [B.2.1] SIU_OOB ||
  w_i = (uint16_t)((uint32_t)idx / (uint32_t)OMNI_ARENA_BITS_PER_WORD);                                              // | || [B.2.1] SIU_WCL ||
  bit = 1ULL << ((uint32_t)idx % (uint32_t)OMNI_ARENA_BITS_PER_WORD);                                                // | || [B.2.1] SIU_BCL ||
  if (w_i >= pool->bit_words) { return OMNI_ARENA_HALT; }                                                            // | || [B.2.1] SIU_PAR ||
  *out_used = ((pool->used_bits[w_i] & bit) != 0ULL);                                                                // | || [B.2.1] SIU_WR  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.1] SIU_OK  ||
}                                                                                                                    // | || [B.2.1] END_SIU ||
/** @brief Resolve live allocated slab slot index to its backing pointer (ROLLBACK if free/OOB). */                  // | || [B.2.1] DOC_SGP ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_slab_pool_get_ptr(                                      // | || [B.2.1] FN_SGP1 ||
    const omnicode_slab_pool_t *pool, uint16_t idx,                                                                  // | || [B.2.1] FN_SGP2 ||
    void **OMNI_RESTRICT out_slot) OMNI_NOEXCEPT {                                                                   // | || [B.2.1] FN_SGP3 ||
  bool used = false;                                                                                                 // | || [B.2.1] SGP_USD ||
  enum omnicode_arena_status st;                                                                                     // | || [B.2.1] SGP_ST  ||
  if ((pool == OMNI_NULL) || (out_slot == OMNI_NULL) || (pool->backing == OMNI_NULL)                                 // | || [B.2.1] SGP_NL1 ||
      || (pool->used_bits == OMNI_NULL) || (pool->stride == 0U)) {                                                   // | || [B.2.1] SGP_NL2 ||
    return OMNI_ARENA_HALT;                                                                                          // | || [B.2.1] SGP_HLT ||
  }                                                                                                                  // | || [B.2.1] SGP_ENL ||
  st = omni_slab_pool_is_used(pool, idx, &used);                                                                     // | || [B.2.1] SGP_CHK ||
  if (st != OMNI_ARENA_PROCEED) { return st; }                                                                       // | || [B.2.1] SGP_ERR ||
  if (!used) { return OMNI_ARENA_ROLLBACK; }                                                                         // | || [B.2.1] SGP_FRE ||
  *out_slot = (void *)(pool->backing + ((size_t)idx * pool->stride));                                                // | || [B.2.1] SGP_WR  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.1] SGP_OK  ||
}                                                                                                                    // | || [B.2.1] END_SGP ||
// || | ---[ B.2.2: Relocation-Safe u16 Intrusive Doubly-Linked Lists (Scene-Reel & Slab Queues) ]--------------------  | || [B.2.2] DLIST   ||
/** @brief Initialize u16 intrusive dlist node table to detached 0xFFFE state (0 raw pointers). */                   // | || [B.2.2] DOC_DNI ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_idx_dnodes_init(                                        // | || [B.2.2] FN_DNI1 ||
    omnicode_idx_dnode_t *nodes, uint16_t cap) OMNI_NOEXCEPT {                                                       // | || [B.2.2] FN_DNI2 ||
  const uint16_t unl = (uint16_t)OMNI_ARENA_IDX_UNLINKED_U16;                                                        // | || [B.2.2] DNI_UNL ||
  uint16_t i = 0U;                                                                                                   // | || [B.2.2] DNI_I   ||
  if (nodes == OMNI_NULL) { return OMNI_ARENA_HALT; }                                                                // | || [B.2.2] DNI_HLT ||
  if ((cap < (uint16_t)OMNI_ARENA_SLOTS_MIN_ABS) || (cap > (uint16_t)OMNI_ARENA_SLOTS_MAX_ABS)) {                    // | || [B.2.2] DNI_CAP ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.2] DNI_RBK ||
  }                                                                                                                  // | || [B.2.2] DNI_ECP ||
  for (i = 0U; i < cap; ++i) {                                                                                       // | || [B.2.2] DNI_LP  ||
    nodes[i].prev = unl;                                                                                             // | || [B.2.2] DNI_PRV ||
    nodes[i].next = unl;                                                                                             // | || [B.2.2] DNI_NXT ||
  }                                                                                                                  // | || [B.2.2] DNI_ELP ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.2] DNI_OK  ||
}                                                                                                                    // | || [B.2.2] END_DNI ||
/** @brief Initialize an empty 8B u16 dlist header (shareable across Popped/Level/Sunk reels). */                    // | || [B.2.2] DOC_DLI ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_idx_dlist_init(                                         // | || [B.2.2] FN_DLI1 ||
    omnicode_idx_dlist_t *list, uint16_t cap) OMNI_NOEXCEPT {                                                        // | || [B.2.2] FN_DLI2 ||
  if (list == OMNI_NULL) { return OMNI_ARENA_HALT; }                                                                 // | || [B.2.2] DLI_HLT ||
  if ((cap < (uint16_t)OMNI_ARENA_SLOTS_MIN_ABS) || (cap > (uint16_t)OMNI_ARENA_SLOTS_MAX_ABS)) {                    // | || [B.2.2] DLI_CAP ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.2] DLI_RBK ||
  }                                                                                                                  // | || [B.2.2] DLI_ECP ||
  list->head = (uint16_t)OMNI_ARENA_SLAB_END_U16;                                                                    // | || [B.2.2] DLI_HD  ||
  list->tail = (uint16_t)OMNI_ARENA_SLAB_END_U16;                                                                    // | || [B.2.2] DLI_TL  ||
  list->count = 0U;                                                                                                  // | || [B.2.2] DLI_CNT ||
  list->cap = cap;                                                                                                   // | || [B.2.2] DLI_SCP ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.2] DLI_OK  ||
}                                                                                                                    // | || [B.2.2] END_DLI ||
/** @brief Query whether node idx is currently linked in any u16 intrusive dlist. */                                 // | || [B.2.2] DOC_DLQ ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_idx_dlist_is_linked(                                    // | || [B.2.2] FN_DLQ1 ||
    const omnicode_idx_dnode_t *nodes, uint16_t cap, uint16_t idx,                                                   // | || [B.2.2] FN_DLQ2 ||
    bool *OMNI_RESTRICT out_linked) OMNI_NOEXCEPT {                                                                  // | || [B.2.2] FN_DLQ3 ||
  const uint16_t unl = (uint16_t)OMNI_ARENA_IDX_UNLINKED_U16;                                                        // | || [B.2.2] DLQ_UNL ||
  if ((nodes == OMNI_NULL) || (out_linked == OMNI_NULL)) { return OMNI_ARENA_HALT; }                                 // | || [B.2.2] DLQ_HLT ||
  if ((cap < (uint16_t)OMNI_ARENA_SLOTS_MIN_ABS) || (cap > (uint16_t)OMNI_ARENA_SLOTS_MAX_ABS)                       // | || [B.2.2] DLQ_CP1 ||
      || (idx >= cap)) {                                                                                             // | || [B.2.2] DLQ_CP2 ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.2] DLQ_RBK ||
  }                                                                                                                  // | || [B.2.2] DLQ_ECP ||
  *out_linked = (nodes[idx].prev != unl) && (nodes[idx].next != unl);                                                // | || [B.2.2] DLQ_WR  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.2] DLQ_OK  ||
}                                                                                                                    // | || [B.2.2] END_DLQ ||
/** @brief Append detached slot idx to tail of u16 intrusive dlist in O(1) (traps double-link). */                   // | || [B.2.2] DOC_DPB ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_idx_dlist_push_back(                                    // | || [B.2.2] FN_DPB1 ||
    omnicode_idx_dlist_t *OMNI_RESTRICT list, omnicode_idx_dnode_t *OMNI_RESTRICT nodes,                             // | || [B.2.2] FN_DPB2 ||
    uint16_t idx) OMNI_NOEXCEPT {                                                                                    // | || [B.2.2] FN_DPB3 ||
  const uint16_t nil = (uint16_t)OMNI_ARENA_SLAB_END_U16;                                                            // | || [B.2.2] DPB_NIL ||
  const uint16_t unl = (uint16_t)OMNI_ARENA_IDX_UNLINKED_U16;                                                        // | || [B.2.2] DPB_UNL ||
  if ((list == OMNI_NULL) || (nodes == OMNI_NULL)) { return OMNI_ARENA_HALT; }                                       // | || [B.2.2] DPB_HLT ||
  if ((list->cap < (uint16_t)OMNI_ARENA_SLOTS_MIN_ABS)                                                               // | || [B.2.2] DPB_CP1 ||
      || (list->cap > (uint16_t)OMNI_ARENA_SLOTS_MAX_ABS) || (idx >= list->cap)                                      // | || [B.2.2] DPB_CP2 ||
      || (list->count >= list->cap) || (nodes[idx].prev != unl) || (nodes[idx].next != unl)) {                       // | || [B.2.2] DPB_CP3 ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.2] DPB_RBK ||
  }                                                                                                                  // | || [B.2.2] DPB_ECP ||
  nodes[idx].prev = list->tail;                                                                                      // | || [B.2.2] DPB_PRV ||
  nodes[idx].next = nil;                                                                                             // | || [B.2.2] DPB_NXT ||
  if (list->tail != nil) {                                                                                           // | || [B.2.2] DPB_TL  ||
    if (list->tail >= list->cap) { return OMNI_ARENA_ROLLBACK; }                                                     // | || [B.2.2] DPB_TBD ||
    nodes[list->tail].next = idx;                                                                                    // | || [B.2.2] DPB_TNX ||
  } else {                                                                                                           // | || [B.2.2] DPB_ELS ||
    list->head = idx;                                                                                                // | || [B.2.2] DPB_SHD ||
  }                                                                                                                  // | || [B.2.2] DPB_ETL ||
  list->tail = idx;                                                                                                  // | || [B.2.2] DPB_STL ||
  list->count = (uint16_t)(list->count + 1U);                                                                        // | || [B.2.2] DPB_INC ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.2] DPB_OK  ||
}                                                                                                                    // | || [B.2.2] END_DPB ||
/** @brief Prepend detached slot idx to head of u16 intrusive dlist in O(1) (traps double-link). */                  // | || [B.2.2] DOC_DPF ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_idx_dlist_push_front(                                   // | || [B.2.2] FN_DPF1 ||
    omnicode_idx_dlist_t *OMNI_RESTRICT list, omnicode_idx_dnode_t *OMNI_RESTRICT nodes,                             // | || [B.2.2] FN_DPF2 ||
    uint16_t idx) OMNI_NOEXCEPT {                                                                                    // | || [B.2.2] FN_DPF3 ||
  const uint16_t nil = (uint16_t)OMNI_ARENA_SLAB_END_U16;                                                            // | || [B.2.2] DPF_NIL ||
  const uint16_t unl = (uint16_t)OMNI_ARENA_IDX_UNLINKED_U16;                                                        // | || [B.2.2] DPF_UNL ||
  if ((list == OMNI_NULL) || (nodes == OMNI_NULL)) { return OMNI_ARENA_HALT; }                                       // | || [B.2.2] DPF_HLT ||
  if ((list->cap < (uint16_t)OMNI_ARENA_SLOTS_MIN_ABS)                                                               // | || [B.2.2] DPF_CP1 ||
      || (list->cap > (uint16_t)OMNI_ARENA_SLOTS_MAX_ABS) || (idx >= list->cap)                                      // | || [B.2.2] DPF_CP2 ||
      || (list->count >= list->cap) || (nodes[idx].prev != unl) || (nodes[idx].next != unl)) {                       // | || [B.2.2] DPF_CP3 ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.2] DPF_RBK ||
  }                                                                                                                  // | || [B.2.2] DPF_ECP ||
  nodes[idx].prev = nil;                                                                                             // | || [B.2.2] DPF_PRV ||
  nodes[idx].next = list->head;                                                                                      // | || [B.2.2] DPF_NXT ||
  if (list->head != nil) {                                                                                           // | || [B.2.2] DPF_HD  ||
    if (list->head >= list->cap) { return OMNI_ARENA_ROLLBACK; }                                                     // | || [B.2.2] DPF_HBD ||
    nodes[list->head].prev = idx;                                                                                    // | || [B.2.2] DPF_HPR ||
  } else {                                                                                                           // | || [B.2.2] DPF_ELS ||
    list->tail = idx;                                                                                                // | || [B.2.2] DPF_STL ||
  }                                                                                                                  // | || [B.2.2] DPF_EHD ||
  list->head = idx;                                                                                                  // | || [B.2.2] DPF_SHD ||
  list->count = (uint16_t)(list->count + 1U);                                                                        // | || [B.2.2] DPF_INC ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.2] DPF_OK  ||
}                                                                                                                    // | || [B.2.2] END_DPF ||
/** @brief Unlink slot idx from u16 intrusive dlist in O(1) (traps wrong-list & double-unlink). */                   // | || [B.2.2] DOC_DRM ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_idx_dlist_remove(                                       // | || [B.2.2] FN_DRM1 ||
    omnicode_idx_dlist_t *OMNI_RESTRICT list, omnicode_idx_dnode_t *OMNI_RESTRICT nodes,                             // | || [B.2.2] FN_DRM2 ||
    uint16_t idx) OMNI_NOEXCEPT {                                                                                    // | || [B.2.2] FN_DRM3 ||
  const uint16_t nil = (uint16_t)OMNI_ARENA_SLAB_END_U16;                                                            // | || [B.2.2] DRM_NIL ||
  const uint16_t unl = (uint16_t)OMNI_ARENA_IDX_UNLINKED_U16;                                                        // | || [B.2.2] DRM_UNL ||
  uint16_t prv = 0U;                                                                                                 // | || [B.2.2] DRM_PRV ||
  uint16_t nxt = 0U;                                                                                                 // | || [B.2.2] DRM_NXT ||
  if ((list == OMNI_NULL) || (nodes == OMNI_NULL)) { return OMNI_ARENA_HALT; }                                       // | || [B.2.2] DRM_HLT ||
  if ((list->cap < (uint16_t)OMNI_ARENA_SLOTS_MIN_ABS)                                                               // | || [B.2.2] DRM_CP1 ||
      || (list->cap > (uint16_t)OMNI_ARENA_SLOTS_MAX_ABS) || (idx >= list->cap)                                      // | || [B.2.2] DRM_CP2 ||
      || (list->count == 0U)) {                                                                                      // | || [B.2.2] DRM_CP3 ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.2] DRM_RBK ||
  }                                                                                                                  // | || [B.2.2] DRM_ECP ||
  prv = nodes[idx].prev;                                                                                             // | || [B.2.2] DRM_LP  ||
  nxt = nodes[idx].next;                                                                                             // | || [B.2.2] DRM_LN  ||
  if ((prv == unl) || (nxt == unl)) { return OMNI_ARENA_ROLLBACK; }                                                  // | || [B.2.2] DRM_UN1 ||
  if ((prv == nil) && (list->head != idx)) { return OMNI_ARENA_ROLLBACK; }                                           // | || [B.2.2] DRM_WH  ||
  if ((nxt == nil) && (list->tail != idx)) { return OMNI_ARENA_ROLLBACK; }                                           // | || [B.2.2] DRM_WT  ||
  if ((prv != nil) && ((prv >= list->cap) || (nodes[prv].next != idx))) {                                            // | || [B.2.2] DRM_PB  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.2] DRM_PRB ||
  }                                                                                                                  // | || [B.2.2] DRM_EPB ||
  if ((nxt != nil) && ((nxt >= list->cap) || (nodes[nxt].prev != idx))) {                                            // | || [B.2.2] DRM_NB  ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.2] DRM_NRB ||
  }                                                                                                                  // | || [B.2.2] DRM_ENB ||
  if (prv != nil) {                                                                                                  // | || [B.2.2] DRM_SP  ||
    nodes[prv].next = nxt;                                                                                           // | || [B.2.2] DRM_SP1 ||
  } else {                                                                                                           // | || [B.2.2] DRM_SP2 ||
    list->head = nxt;                                                                                                // | || [B.2.2] DRM_SP3 ||
  }                                                                                                                  // | || [B.2.2] DRM_ESP ||
  if (nxt != nil) {                                                                                                  // | || [B.2.2] DRM_SN  ||
    nodes[nxt].prev = prv;                                                                                           // | || [B.2.2] DRM_SN1 ||
  } else {                                                                                                           // | || [B.2.2] DRM_SN2 ||
    list->tail = prv;                                                                                                // | || [B.2.2] DRM_SN3 ||
  }                                                                                                                  // | || [B.2.2] DRM_ESN ||
  nodes[idx].prev = unl;                                                                                             // | || [B.2.2] DRM_RP  ||
  nodes[idx].next = unl;                                                                                             // | || [B.2.2] DRM_RN  ||
  list->count = (uint16_t)(list->count - 1U);                                                                        // | || [B.2.2] DRM_DEC ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.2] DRM_OK  ||
}                                                                                                                    // | || [B.2.2] END_DRM ||
/** @brief Pop head slot idx from u16 intrusive dlist in O(1) (0:AWAIT when empty, -2 on NULL). */                   // | || [B.2.2] DOC_DPO ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_idx_dlist_pop_front(                                    // | || [B.2.2] FN_DPO1 ||
    omnicode_idx_dlist_t *OMNI_RESTRICT list, omnicode_idx_dnode_t *OMNI_RESTRICT nodes,                             // | || [B.2.2] FN_DPO2 ||
    uint16_t *OMNI_RESTRICT out_idx) OMNI_NOEXCEPT {                                                                 // | || [B.2.2] FN_DPO3 ||
  uint16_t hd = 0U;                                                                                                  // | || [B.2.2] DPO_HD  ||
  enum omnicode_arena_status st;                                                                                     // | || [B.2.2] DPO_ST  ||
  if ((list == OMNI_NULL) || (nodes == OMNI_NULL) || (out_idx == OMNI_NULL)) {                                       // | || [B.2.2] DPO_NUL ||
    return OMNI_ARENA_HALT;                                                                                          // | || [B.2.2] DPO_HLT ||
  }                                                                                                                  // | || [B.2.2] DPO_ENL ||
  if ((list->cap < (uint16_t)OMNI_ARENA_SLOTS_MIN_ABS)                                                               // | || [B.2.2] DPO_CP1 ||
      || (list->cap > (uint16_t)OMNI_ARENA_SLOTS_MAX_ABS)) {                                                         // | || [B.2.2] DPO_CP2 ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.2] DPO_RBK ||
  }                                                                                                                  // | || [B.2.2] DPO_ECP ||
  if (list->count == 0U) { return OMNI_ARENA_AWAIT; }                                                                // | || [B.2.2] DPO_EMP ||
  hd = list->head;                                                                                                   // | || [B.2.2] DPO_RD  ||
  st = omni_idx_dlist_remove(list, nodes, hd);                                                                       // | || [B.2.2] DPO_RM  ||
  if (st != OMNI_ARENA_PROCEED) { return st; }                                                                       // | || [B.2.2] DPO_ERR ||
  *out_idx = hd;                                                                                                     // | || [B.2.2] DPO_WR  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.2] DPO_OK  ||
}                                                                                                                    // | || [B.2.2] END_DPO ||
/** @brief Pop tail slot idx from u16 intrusive dlist in O(1) (0:AWAIT when empty, -2 on NULL). */                   // | || [B.2.2] DOC_DPK ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_idx_dlist_pop_back(                                     // | || [B.2.2] FN_DPK1 ||
    omnicode_idx_dlist_t *OMNI_RESTRICT list, omnicode_idx_dnode_t *OMNI_RESTRICT nodes,                             // | || [B.2.2] FN_DPK2 ||
    uint16_t *OMNI_RESTRICT out_idx) OMNI_NOEXCEPT {                                                                 // | || [B.2.2] FN_DPK3 ||
  uint16_t tl = 0U;                                                                                                  // | || [B.2.2] DPK_TL  ||
  enum omnicode_arena_status st;                                                                                     // | || [B.2.2] DPK_ST  ||
  if ((list == OMNI_NULL) || (nodes == OMNI_NULL) || (out_idx == OMNI_NULL)) {                                       // | || [B.2.2] DPK_NUL ||
    return OMNI_ARENA_HALT;                                                                                          // | || [B.2.2] DPK_HLT ||
  }                                                                                                                  // | || [B.2.2] DPK_ENL ||
  if ((list->cap < (uint16_t)OMNI_ARENA_SLOTS_MIN_ABS)                                                               // | || [B.2.2] DPK_CP1 ||
      || (list->cap > (uint16_t)OMNI_ARENA_SLOTS_MAX_ABS)) {                                                         // | || [B.2.2] DPK_CP2 ||
    return OMNI_ARENA_ROLLBACK;                                                                                      // | || [B.2.2] DPK_RBK ||
  }                                                                                                                  // | || [B.2.2] DPK_ECP ||
  if (list->count == 0U) { return OMNI_ARENA_AWAIT; }                                                                // | || [B.2.2] DPK_EMP ||
  tl = list->tail;                                                                                                   // | || [B.2.2] DPK_RD  ||
  st = omni_idx_dlist_remove(list, nodes, tl);                                                                       // | || [B.2.2] DPK_RM  ||
  if (st != OMNI_ARENA_PROCEED) { return st; }                                                                       // | || [B.2.2] DPK_ERR ||
  *out_idx = tl;                                                                                                     // | || [B.2.2] DPK_WR  ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.2.2] DPK_OK  ||
}                                                                                                                    // | || [B.2.2] END_DPK ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Twin-Rail Meet Lattice, Policy Validator & 1x Resolver Core | Z=0 POLICY ]--------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Maps CPI-<->-SI rails, enforces HALT > ROLLBACK dominance & validates 8B omnicode_arena_cfg_t.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures disarmed 0x08 ZERO_HEAP_LOCK or void rev trips NULL:HALT even on NULL output sinks.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 provides meet & rail transducers; B.3.2 validates cfg before writing OMNI_RESTRICT sinks.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Lattice & CPI- <-> -SI Twin-Rail Transducers ]--------------------------------------------- | || [B.3.1] LATTICE ||
/** @brief Monotone T4 meet-semilattice: HALT (-2) < ROLLBACK (-1) < AWAIT (0) < PROCEED (+1). */                    // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_t4_meet(                                          // | || [B.3.1] FN_MT1  ||
    enum omnicode_arena_status a, enum omnicode_arena_status b) OMNI_NOEXCEPT {                                      // | || [B.3.1] FN_MT2  ||
  if ((a == OMNI_ARENA_HALT) || (b == OMNI_ARENA_HALT)                                                               // | || [B.3.1] MT_H1   ||
      || ((int)a < (int)OMNI_ARENA_ROLLBACK) || ((int)b < (int)OMNI_ARENA_ROLLBACK)) {                               // | || [B.3.1] MT_H2   ||
    return OMNI_ARENA_HALT;                                                                                          // | || [B.3.1] MT_HR   ||
  }                                                                                                                  // | || [B.3.1] MT_HE   ||
  if ((a == OMNI_ARENA_ROLLBACK) || (b == OMNI_ARENA_ROLLBACK)) { return OMNI_ARENA_ROLLBACK; }                      // | || [B.3.1] MT_RB   ||
  if ((a == OMNI_ARENA_AWAIT) || (b == OMNI_ARENA_AWAIT)) { return OMNI_ARENA_AWAIT; }                               // | || [B.3.1] MT_AW   ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Translate a -SI Leaf 0 status into its CPI- clarity rail value. */                                        // | || [B.3.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_arena_cpi_signal omni_arena_si_to_cpi(                                    // | || [B.3.1] FN_S2C  ||
    enum omnicode_arena_status st) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_ARENA_PROCEED, OMNI_ARENA_CPI_CLEAR);                                                     // | || [B.3.1] S2C_CL  ||
  if (st == OMNI_ARENA_AWAIT) { return OMNI_ARENA_CPI_CATCH; }                                                       // | || [B.3.1] S2C_CT  ||
  OMNI_THROW_IF(st == OMNI_ARENA_ROLLBACK, OMNI_ARENA_CPI_THROW);                                                    // | || [B.3.1] S2C_TH  ||
  return OMNI_ARENA_CPI_TRIP;                                                                                      // ==| || [B.3.1] S2C_TR  ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI control rail value. */                              // | || [B.3.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_cpi_to_si(                                        // | || [B.3.1] FN_C2S  ||
    enum omnicode_arena_cpi_signal sig) OMNI_NOEXCEPT {                                                              // | || [B.3.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_ARENA_CPI_CLEAR, OMNI_ARENA_PROCEED);                                                    // | || [B.3.1] C2S_PR  ||
  if (sig == OMNI_ARENA_CPI_CATCH) { return OMNI_ARENA_AWAIT; }                                                      // | || [B.3.1] C2S_AW  ||
  OMNI_THROW_IF(sig == OMNI_ARENA_CPI_THROW, OMNI_ARENA_ROLLBACK);                                                   // | || [B.3.1] C2S_RB  ||
  return OMNI_ARENA_HALT;                                                                                          // ==| || [B.3.1] C2S_HL  ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
/** @brief Project ground meet status onto Macro CPI- rail (injected config -> 0:CATCH). */                          // | || [B.3.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_arena_cpi_signal omni_arena_macro_from_ground(                            // | || [B.3.1] FN_MFG  ||
    enum omnicode_arena_status s_ground) OMNI_NOEXCEPT {                                                             // | || [B.3.1] ARG_MFG ||
  if ((s_ground == OMNI_ARENA_PROCEED) && (OMNI_ARENA_CFG_INJECTED > 0)) {                                           // | || [B.3.1] MFG_INJ ||
    return OMNI_ARENA_CPI_CATCH;                                                                                     // | || [B.3.1] MFG_CAT ||
  }                                                                                                                  // | || [B.3.1] MFG_END ||
  return omni_arena_si_to_cpi(s_ground);                                                                           // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: Atomic Leaf 0 Policy Card Validator & Single-Pass Resolver (0x06A1..0x06A6) ]---------------------- | || [B.3.2] RESOLVE ||
/** @brief Validate 8B Leaf 0 arena policy card (void/no-lock -> HALT; OOB/stale -> ROLLBACK). */                    // | || [B.3.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_validate_cfg(                                     // | || [B.3.2] FN_VAL  ||
    const omnicode_arena_cfg_t *cfg) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] ARG_VAL ||
  bool poison = false;                                                                                               // | || [B.3.2] V_PSN   ||
  bool bad_cfg = false;                                                                                              // | || [B.3.2] V_BAD   ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_ARENA_ROLLBACK);                                                              // | || [B.3.2] V_NUL   ||
  poison = (cfg->interface_rev == OMNI_ARENA_VOID_REV0)                                                              // | || [B.3.2] V_P1    ||
      || (cfg->interface_rev == OMNI_ARENA_VOID_REV16)                                                               // | || [B.3.2] V_P1B   ||
      || ((cfg->mode_mask & (uint8_t)OMNI_ARENA_MODE_ZERO_HEAP_LOCK) == 0U);                                         // | || [B.3.2] V_P2    ||
  OMNI_TRIPWIRE_GATE(!poison, OMNI_ARENA_HALT);                                                                      // | || [B.3.2] V_HLT   ||
  bad_cfg = (cfg->interface_rev != (uint16_t)OMNI_ARENA_INTERFACE_REV)                                               // | || [B.3.2] V_B1    ||
      || (cfg->mode_mask > (uint8_t)OMNI_ARENA_MODE_ALL) || (cfg->reserved_pad != 0U)                                // | || [B.3.2] V_B2    ||
      || (cfg->max_slots < (uint16_t)OMNI_ARENA_SLOTS_MIN_ABS)                                                       // | || [B.3.2] V_B3    ||
      || (cfg->max_slots > (uint16_t)OMNI_ARENA_SLOTS_MAX_ABS)                                                       // | || [B.3.2] V_B4    ||
      || !omni_arena_align_is_valid((size_t)cfg->default_align);                                                     // | || [B.3.2] V_B5    ||
  OMNI_THROW_IF(bad_cfg, OMNI_ARENA_ROLLBACK);                                                                       // | || [B.3.2] V_RBK   ||
  OMNI_CLEAR_IF(cfg->mode_mask == (uint8_t)OMNI_ARENA_MODE_ALL, OMNI_ARENA_PROCEED);                                 // | || [B.3.2] V_PRD   ||
  return OMNI_ARENA_AWAIT;                                                                                         // ==| || [B.3.2] V_AWT   ||
}                                                                                                                    // | || [B.3.2] END_VAL ||
/** @brief Resolve Leaf 0 policy card atomically with Null-Sink Dominance & provenance tracking. */                  // | || [B.3.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_resolve_cfg_from(                                 // | || [B.3.2] FN_RSF1 ||
    const omnicode_arena_cfg_t *cfg,                                                                                 // | || [B.3.2] FN_RSF2 ||
    omnicode_arena_source_t caller_src,                                                                              // | || [B.3.2] FN_RSF3 ||
    omnicode_arena_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.3.2] FN_RSF4 ||
    omnicode_arena_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.3.2] FN_RSF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RSF6 ||
  const omnicode_arena_cfg_t def_cfg = OMNI_ARENA_DEFAULT_CFG;                                                       // | || [B.3.2] R_DEF   ||
  const omnicode_arena_cfg_t *const chosen = (cfg != OMNI_NULL) ? cfg : &def_cfg;                                    // | || [B.3.2] R_CHS   ||
  const omnicode_arena_source_t flb_src = OMNI_CATCH_OR(                                                             // | || [B.3.2] R_FS1   ||
      OMNI_ARENA_CFG_INJECTED > 0, OMNI_ARENA_SRC_CONFIG, OMNI_ARENA_SRC_FALLBACK);                                  // | || [B.3.2] R_FS2   ||
  omnicode_arena_source_t eff_src = flb_src;                                                                         // | || [B.3.2] R_ES1   ||
  enum omnicode_arena_status st = omni_arena_validate_cfg(chosen);                                                   // | || [B.3.2] R_VAL   ||
  OMNI_TRIPWIRE_GATE(st != OMNI_ARENA_HALT, OMNI_ARENA_HALT);                                                        // | || [B.3.2] R_HLT   ||
  OMNI_THROW_IF(st == OMNI_ARENA_ROLLBACK, OMNI_ARENA_ROLLBACK);                                                     // | || [B.3.2] R_RBK   ||
  OMNI_THROW_IF((out_cfg == OMNI_NULL) || !omni_arena_source_is_valid(caller_src),                                   // | || [B.3.2] R_NUL   ||
                OMNI_ARENA_ROLLBACK);                                                                                // | || [B.3.2] R_NLB   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.2] R_ES2   ||
    eff_src = (caller_src == OMNI_ARENA_SRC_FALLBACK) ? OMNI_ARENA_SRC_DATA : caller_src;                            // | || [B.3.2] R_ES3   ||
  }                                                                                                                  // | || [B.3.2] R_ES4   ||
  if ((cfg == OMNI_NULL) || omni_arena_source_has_config(eff_src)) {                                                 // | || [B.3.2] R_CFG   ||
    st = omni_arena_t4_meet(st, OMNI_ARENA_AWAIT);                                                                   // | || [B.3.2] R_AWT   ||
  }                                                                                                                  // | || [B.3.2] R_ECF   ||
  *out_cfg = *chosen;                                                                                                // | || [B.3.2] R_WCF   ||
  if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                  // | || [B.3.2] R_WSR   ||
  return st;                                                                                                       // ==| || [B.3.2] R_RET   ||
}                                                                                                                    // | || [B.3.2] END_RSF ||
/** @brief Resolve Leaf 0 policy card with default SRC_DATA provenance on caller overrides. */                       // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_resolve_cfg(                                      // | || [B.3.2] FN_RS1  ||
    const omnicode_arena_cfg_t *cfg,                                                                                 // | || [B.3.2] FN_RS2  ||
    omnicode_arena_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.3.2] FN_RS3  ||
    omnicode_arena_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.3.2] FN_RS4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RS5  ||
  return omni_arena_resolve_cfg_from(cfg, OMNI_ARENA_SRC_DATA, out_cfg, out_src);                                  // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns caller byte arrays into safe scratch memory and slot pools with zero malloc and  : || [B.4] HUMAN     ||
// ||   :   instant detection of out-of-space requests, stale rewinds, or double frees.                                 : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline ALLOC_ZERO_HEAP bump allocator, 16B generation marks,       : || [B.4] ENGINE    ||
// ||   :   u16 free-list slab pools with u64 bitmap double-free guard & 1x T4 resolver aligned to 0x06A1..0x06A6.      : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 Arena 4x4 Bench  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2F Leaf 0 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 12 static POD/mask/rev calipers + live sec1_always_pass(bool) check.          | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Bump align 1/8/64, stale rewind, slab double-free & 0x06A1..0x06A6 traps.     | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate & zero-mutation canary verification.         | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward baton 0x01 check for ring_bitset.h/algo_fmt.h, 4-Signal Quad & DAR.   | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Macro CPI- clarity, composite audit_verdict() & VALID+SOUND proof summary.    | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=13, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Upstream Check) | Z=0 VERIFY ]-----------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 8B cfg, 16B mark, 20B Flight Card, 4B/8B dlist PODs, Rev 5 & Floor 0/2A readiness.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any struct padding, bit-width skew, or upstream seal drift at compile time on 32/64-bit.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 12 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.              | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 12 calipers & Floor 0/2A ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT upstream fail. | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_ARENA_INTERFACE_REV == 5U, arena_rev5, "Leaf 0 arena must lock Rev 5");                      // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_arena_cfg_t) == OMNI_ARENA_CFG_BYTES,                                             // | || [A.1.1] SA_02   ||
                   arena_cfg8, "arena cfg 8 B");                                                                     // | || [A.1.1] SA_02B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_arena_mark_t) == OMNI_ARENA_MARK_BYTES,                                           // | || [A.1.1] SA_03   ||
                   arena_mk16, "arena mark 16 B");                                                                   // | || [A.1.1] SA_03B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_arena_flight_card_t) == OMNI_ARENA_FLIGHT_CARD_BYTES,                             // | || [A.1.1] SA_04   ||
                   arena_fc20, "arena fc 20 B");                                                                     // | || [A.1.1] SA_04B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_idx_dnode_t) == OMNI_ARENA_IDX_DNODE_BYTES,                                       // | || [A.1.1] SA_DN4  ||
                   arena_dn4, "idx dnode 4 B");                                                                      // | || [A.1.1] SA_DN4B ||
OMNI_STATIC_ASSERT(sizeof(omnicode_idx_dlist_t) == OMNI_ARENA_IDX_DLIST_BYTES,                                       // | || [A.1.1] SA_DL8  ||
                   arena_dl8, "idx dlist 8 B");                                                                      // | || [A.1.1] SA_DL8B ||
OMNI_STATIC_ASSERT(sizeof(omnicode_arena_t) >= (sizeof(void *) + sizeof(uint64_t)),                                  // | || [A.1.1] SA_05   ||
                   arena_hdl, "arena handle portable");                                                              // | || [A.1.1] SA_05B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_slab_pool_t) >= (3U * sizeof(void *)),                                            // | || [A.1.1] SA_06   ||
                   slab_hdl, "slab handle portable");                                                                // | || [A.1.1] SA_06B  ||
OMNI_STATIC_ASSERT(OMNI_ARENA_MODE_ALL == 0x0FU, arena_m0f, "arena mode mask must be 0x0F");                         // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_ARENA_MODE_ZERO_HEAP_LOCK == 0x08U, arena_zhl, "ZERO_HEAP_LOCK == 0x08");                    // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_ARENA_BATON_BIT == 0x01U, arena_b01, "arena baton bit must be 0x01");                        // | || [A.1.1] SA_09   ||
OMNI_STATIC_ASSERT(OMNI_ARENA_SRC_CONFIG_DATA == 3, arena_src3, "CONFIG_DATA == 3");                                 // | || [A.1.1] SA_10   ||
OMNI_TRIPWIRE(OMNI_PRELUDE_ACTIVE_MASK == OMNI_ARENA_UPSTREAM_PRELUDE_MASK, arena_pre, "0xFF");                      // | || [A.1.1] TRP_11  ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
/** @brief Live Section 1 probe confirming Leaf 0 default cfg, bounds & Floor 0/2A upstreams. */                     // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_sec1_always_pass(                                 // | || [A.1.2] FN_S1   ||
    bool allow_injected_proceed) OMNI_NOEXCEPT {                                                                     // | || [A.1.2] ARG_S1  ||
  const omnicode_arena_cfg_t d = OMNI_ARENA_DEFAULT_CFG;                                                             // | || [A.1.2] S1_CFG  ||
  const enum omnicode_arena_status vst = omni_arena_validate_cfg(&d);                                                // | || [A.1.2] S1_VAL  ||
  const uint32_t pre_m = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                         // | || [A.1.2] S1_PRE  ||
  const bool injected = (OMNI_ARENA_CFG_INJECTED > 0);                                                               // | || [A.1.2] S1_INJ  ||
  const bool up_ok = (pre_m == (uint32_t)OMNI_ARENA_UPSTREAM_PRELUDE_MASK)                                           // | || [A.1.2] S1_UP1  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.2] S1_UP2  ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_ARENA_UPSTREAM_CODES_BIT);                                // | || [A.1.2] S1_UP3  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_ARENA_HALT);                                                                        // | || [A.1.2] S1_TRP  ||
  if (vst < OMNI_ARENA_AWAIT) { return vst; }                                                                        // | || [A.1.2] S1_FLT  ||
  if ((injected && !allow_injected_proceed) || (vst == OMNI_ARENA_AWAIT)) {                                          // | || [A.1.2] S1_REQ  ||
    return OMNI_ARENA_AWAIT;                                                                                         // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_EREQ ||
  return OMNI_ARENA_PROCEED;                                                                                       // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Bump, Generation, Slab & Fault Bench) | Z=0 VALIDATE ]--------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs live bump 1/8/64 align, stale gen rewind, slab reuse + double-free & 0x06A1..0x06A6 traps.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero heap use, exact alignment offsets & zero mutation on faulted sinks or double frees.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive stack-only self-audit exercising golden arena/slab vectors and negative branches.   | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED bump/slab & traps pass | 0:AWAIT held | -1:ROLLBACK fault | NULL:HALT invariant breach.     | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Bump Arena, Generation Rewind, Slab Double-Free & Config Fault Probe ]------------------------ | || [A.2.1] LIVE_S2 ||
/** @brief Live Section 2 self-audit verifying bump align, gen marks, slab double-free & traps. */                   // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_arena_status                                                              // | || [A.2.1] FN_S2   ||
omni_arena_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2B  ||
  uint8_t arena_buf[OMNI_ARENA_VEC_CAP_BYTES];                                                                       // | || [A.2.1] A_BUF   ||
  uint8_t slab_buf[OMNI_ARENA_VEC_SLAB_BYTES];                                                                       // | || [A.2.1] S_BUF   ||
  uint16_t slab_links[OMNI_ARENA_VEC_SLAB_SLOTS];                                                                    // | || [A.2.1] S_LNK   ||
  uint64_t slab_bits[1];                                                                                             // | || [A.2.1] S_BIT   ||
  omnicode_arena_t arn;                                                                                              // | || [A.2.1] A_HDL   ||
  omnicode_arena_t sub_arn;                                                                                          // | || [A.2.1] A_SUB   ||
  omnicode_arena_mark_t mk;                                                                                          // | || [A.2.1] A_MRK   ||
  omnicode_arena_mark_t flr_mk;                                                                                      // | || [A.2.1] A_FLR   ||
  omnicode_slab_pool_t slb;                                                                                          // | || [A.2.1] S_HDL   ||
  omnicode_idx_dnode_t dl_nodes[OMNI_ARENA_VEC_SLAB_SLOTS];                                                          // | || [A.2.1] DL_NDS  ||
  omnicode_idx_dlist_t dl_lvl;                                                                                       // | || [A.2.1] DL_LVL  ||
  uint16_t dl_pop = 0U;                                                                                              // | || [A.2.1] DL_POP  ||
  omnicode_arena_cfg_t probe = OMNI_ARENA_FALLBACK_CFG;                                                              // | || [A.2.1] PRB_CF  ||
  omnicode_arena_cfg_t sink = {OMNI_ARENA_STALE_REV4, OMNI_ARENA_CANARY_U16, 8U, 0x0DU, 0U};                         // | || [A.2.1] SNK_CF  ||
  omnicode_arena_source_t *const no_src = (omnicode_arena_source_t *)OMNI_NULL;                                      // | || [A.2.1] NO_SRC  ||
  omnicode_arena_cfg_t *const no_cfg = (omnicode_arena_cfg_t *)OMNI_NULL;                                            // | || [A.2.1] NO_CFG  ||
  void *p1 = OMNI_NULL;                                                                                              // | || [A.2.1] P1      ||
  void *p2 = OMNI_NULL;                                                                                              // | || [A.2.1] P2      ||
  void *p3 = OMNI_NULL;                                                                                              // | || [A.2.1] P3      ||
  void *p_arr = OMNI_NULL;                                                                                           // | || [A.2.1] P_ARR   ||
  void *s0 = OMNI_NULL;                                                                                              // | || [A.2.1] S0      ||
  void *s_lu = OMNI_NULL;                                                                                            // | || [A.2.1] S_LU    ||
  uint16_t s0_idx = 0U;                                                                                              // | || [A.2.1] S0_I    ||
  size_t rem = 0U;                                                                                                   // | || [A.2.1] REM     ||
  size_t used_b = 0U;                                                                                                // | || [A.2.1] USD_B   ||
  bool s_used = false;                                                                                               // | || [A.2.1] S_USD   ||
  bool sp_ok = false;                                                                                                // | || [A.2.1] SP_OK   ||
  bool bump_ok = false;                                                                                              // | || [A.2.1] BMP_OK  ||
  bool slab_ok = false;                                                                                              // | || [A.2.1] SLB_OK  ||
  bool flt_ok = false;                                                                                               // | || [A.2.1] FLT_OK  ||
  omni_zero_bytes(&arn, sizeof(arn));                                                                                // | || [A.2.1] Z_ARN   ||
  omni_zero_bytes(&sub_arn, sizeof(sub_arn));                                                                        // | || [A.2.1] Z_SUB   ||
  omni_zero_bytes(&mk, sizeof(mk));                                                                                  // | || [A.2.1] Z_MRK   ||
  omni_zero_bytes(&flr_mk, sizeof(flr_mk));                                                                          // | || [A.2.1] Z_FLR   ||
  omni_zero_bytes(&slb, sizeof(slb));                                                                                // | || [A.2.1] Z_SLB   ||
  omni_zero_bytes(dl_nodes, sizeof(dl_nodes));                                                                       // | || [A.2.1] Z_DLN   ||
  omni_zero_bytes(&dl_lvl, sizeof(dl_lvl));                                                                          // | || [A.2.1] Z_DLL   ||
  bump_ok = (omni_arena_init(&arn, arena_buf, sizeof(arena_buf)) == OMNI_ARENA_PROCEED)                              // | || [A.2.1] B_IN    ||
      && (omni_arena_alloc(&arn, 1U, 1U, &p1) == OMNI_ARENA_PROCEED)                                                 // | || [A.2.1] B_A1    ||
      && ((size_t)((uint8_t *)p1 - arena_buf) == 0U)                                                                 // | || [A.2.1] B_O1    ||
      && (omni_arena_checkpoint(&arn, &mk) == OMNI_ARENA_PROCEED)                                                    // | || [A.2.1] B_CP    ||
      && (omni_arena_alloc_zero(&arn, OMNI_ARENA_VEC_ALIGN_8, OMNI_ARENA_VEC_ALIGN_8, &p2)                           // | || [A.2.1] B_A8A   ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [A.2.1] B_A8B   ||
      && ((size_t)((uint8_t *)p2 - arena_buf) == OMNI_ARENA_VEC_ALIGN_8)                                             // | || [A.2.1] B_O8    ||
      && (omni_arena_checkpoint(&arn, &flr_mk) == OMNI_ARENA_PROCEED)                                                // | || [A.2.1] B_FLR   ||
      && (omni_arena_contains_span(&arn, p2, OMNI_ARENA_VEC_ALIGN_8, &sp_ok) == OMNI_ARENA_PROCEED)                  // | || [A.2.1] B_CS1   ||
      && sp_ok                                                                                                       // | || [A.2.1] B_CS1B  ||
      && (omni_arena_contains_span(&arn, (const void *)(arena_buf + OMNI_ARENA_VEC_ALIGN_64), 1U,                    // | || [A.2.1] B_CS2A  ||
                                   &sp_ok) == OMNI_ARENA_PROCEED) && !sp_ok                                          // | || [A.2.1] B_CS2B  ||
      && (omni_arena_alloc(&arn, OMNI_ARENA_VEC_SLAB_STRIDE, OMNI_ARENA_VEC_ALIGN_64, &p3)                           // | || [A.2.1] B_A64A  ||
          == OMNI_ARENA_PROCEED)                                                                                     // | || [A.2.1] B_A64B  ||
      && ((size_t)((uint8_t *)p3 - arena_buf) == OMNI_ARENA_VEC_ALIGN_64)                                            // | || [A.2.1] B_O64   ||
      && (omni_arena_rewind_floor(&arn, &mk, &flr_mk) == OMNI_ARENA_ROLLBACK)                                        // | || [A.2.1] B_RFB   ||
      && (omni_arena_rewind_floor(&arn, &flr_mk, &flr_mk) == OMNI_ARENA_PROCEED)                                     // | || [A.2.1] B_RFG   ||
      && (arn.offset == (size_t)flr_mk.offset)                                                                       // | || [A.2.1] B_RFO   ||
      && (omni_arena_alloc(&arn, 1U, OMNI_ARENA_VEC_BAD_ALIGN, &p3) == OMNI_ARENA_ROLLBACK)                          // | || [A.2.1] B_BA3   ||
      && (omni_arena_alloc(&arn, OMNI_ARENA_VEC_CAP_BYTES, 1U, &p3) == OMNI_ARENA_ROLLBACK)                          // | || [A.2.1] B_OOM   ||
      && (omni_arena_rewind(&arn, &mk) == OMNI_ARENA_PROCEED) && (arn.offset == 1U)                                  // | || [A.2.1] B_RWD   ||
      && (omni_arena_reset(&arn, true) == OMNI_ARENA_PROCEED)                                                        // | || [A.2.1] B_RST   ||
      && (omni_arena_rewind(&arn, &mk) == OMNI_ARENA_ROLLBACK)                                                       // | || [A.2.1] B_STL   ||
      && (omni_arena_remaining(&arn, &rem) == OMNI_ARENA_PROCEED)                                                    // | || [A.2.1] B_REM   ||
      && (rem == OMNI_ARENA_VEC_CAP_BYTES)                                                                           // | || [A.2.1] B_REM2  ||
      && (omni_arena_used(&arn, &used_b) == OMNI_ARENA_PROCEED) && (used_b == 0U)                                    // | || [A.2.1] B_USD0  ||
      && (omni_arena_alloc_array_zero(&arn, OMNI_ARENA_VEC_ARR_CNT, OMNI_ARENA_VEC_ARR_ESZ,                          // | || [A.2.1] B_AAZ1  ||
                                      OMNI_ARENA_VEC_ALIGN_8, &p_arr) == OMNI_ARENA_PROCEED)                         // | || [A.2.1] B_AAZ2  ||
      && omni_ct_is_zero(p_arr, OMNI_ARENA_VEC_ARR_TOT)                                                              // | || [A.2.1] B_AAZ3  ||
      && (omni_arena_used(&arn, &used_b) == OMNI_ARENA_PROCEED)                                                      // | || [A.2.1] B_USD1  ||
      && (used_b == OMNI_ARENA_VEC_ARR_TOT)                                                                          // | || [A.2.1] B_USD2  ||
      && (omni_arena_alloc_array(&arn, ~(size_t)0U, OMNI_ARENA_VEC_ARR_ESZ,                                          // | || [A.2.1] B_AOV1  ||
                                 OMNI_ARENA_VEC_ALIGN_8, &p_arr) == OMNI_ARENA_ROLLBACK)                             // | || [A.2.1] B_AOV2  ||
      && (omni_arena_sub_init(&arn, (size_t)OMNI_ARENA_MAX_BYTES_MIN_ABS, OMNI_ARENA_VEC_ALIGN_8,                    // | || [A.2.1] B_SUB1  ||
                              &sub_arn) == OMNI_ARENA_PROCEED)                                                       // | || [A.2.1] B_SUB2  ||
      && (omni_arena_reset(&sub_arn, true) == OMNI_ARENA_PROCEED);                                                   // | || [A.2.1] B_SUB3  ||
  slab_ok = (omni_slab_pool_init(&slb, slab_buf, sizeof(slab_buf), OMNI_ARENA_VEC_SLAB_STRIDE,                       // | || [A.2.1] S_IN1   ||
                 OMNI_ARENA_VEC_SLAB_SLOTS, slab_links, slab_bits, 1U) == OMNI_ARENA_PROCEED)                        // | || [A.2.1] S_IN2   ||
      && (omni_slab_pool_alloc(&slb, &s0, &s0_idx) == OMNI_ARENA_PROCEED) && (s0_idx == 0U)                          // | || [A.2.1] S_AL0   ||
      && (omni_slab_pool_is_used(&slb, s0_idx, &s_used) == OMNI_ARENA_PROCEED) && s_used                             // | || [A.2.1] S_IU1   ||
      && (omni_slab_pool_get_ptr(&slb, s0_idx, &s_lu) == OMNI_ARENA_PROCEED) && (s_lu == s0)                         // | || [A.2.1] S_GP1   ||
      && (omni_idx_dnodes_init(dl_nodes, OMNI_ARENA_VEC_SLAB_SLOTS) == OMNI_ARENA_PROCEED)                           // | || [A.2.1] DL_IN1  ||
      && (omni_idx_dlist_init(&dl_lvl, OMNI_ARENA_VEC_SLAB_SLOTS) == OMNI_ARENA_PROCEED)                             // | || [A.2.1] DL_IN2  ||
      && (omni_idx_dlist_push_back(&dl_lvl, dl_nodes, s0_idx) == OMNI_ARENA_PROCEED)                                 // | || [A.2.1] DL_PB   ||
      && (omni_idx_dlist_push_back(&dl_lvl, dl_nodes, s0_idx) == OMNI_ARENA_ROLLBACK)                                // | || [A.2.1] DL_DUP  ||
      && (omni_idx_dlist_pop_front(&dl_lvl, dl_nodes, &dl_pop) == OMNI_ARENA_PROCEED)                                // | || [A.2.1] DL_PF1  ||
      && (dl_pop == s0_idx)                                                                                          // | || [A.2.1] DL_PF2  ||
      && (omni_idx_dlist_pop_front(&dl_lvl, dl_nodes, &dl_pop) == OMNI_ARENA_AWAIT)                                  // | || [A.2.1] DL_EMP  ||
      && (omni_idx_dlist_push_front(&dl_lvl, dl_nodes, s0_idx) == OMNI_ARENA_PROCEED)                                // | || [A.2.1] DL_PFR  ||
      && (omni_idx_dlist_pop_back(&dl_lvl, dl_nodes, &dl_pop) == OMNI_ARENA_PROCEED)                                 // | || [A.2.1] DL_PK1  ||
      && (dl_pop == s0_idx)                                                                                          // | || [A.2.1] DL_PK2  ||
      && (omni_idx_dlist_pop_back(&dl_lvl, dl_nodes, &dl_pop) == OMNI_ARENA_AWAIT)                                   // | || [A.2.1] DL_PK3  ||
      && (omni_slab_pool_free_idx(&slb, s0_idx) == OMNI_ARENA_PROCEED)                                               // | || [A.2.1] S_FR0   ||
      && (omni_slab_pool_is_used(&slb, s0_idx, &s_used) == OMNI_ARENA_PROCEED) && !s_used                            // | || [A.2.1] S_IU0   ||
      && (omni_slab_pool_get_ptr(&slb, s0_idx, &s_lu) == OMNI_ARENA_ROLLBACK)                                        // | || [A.2.1] S_GP0   ||
      && (omni_slab_pool_free(&slb, s0) == OMNI_ARENA_ROLLBACK)                                                      // | || [A.2.1] S_DFR   ||
      && (omni_slab_pool_free(&slb, (void *)(slab_buf + 1U)) == OMNI_ARENA_ROLLBACK);                                // | || [A.2.1] S_MAL   ||
  probe.interface_rev = OMNI_ARENA_VOID_REV0;                                                                        // | || [A.2.1] F_VD0   ||
  flt_ok = (omni_arena_resolve_cfg(&probe, &sink, no_src) == OMNI_ARENA_HALT);                                       // | || [A.2.1] F_CHK1  ||
  probe = omni_arena_fallback_cfg();                                                                                 // | || [A.2.1] F_RST1  ||
  probe.mode_mask = OMNI_ARENA_POISON_NO_LOCK;                                                                       // | || [A.2.1] F_NLK   ||
  flt_ok = flt_ok && (omni_arena_resolve_cfg(&probe, &sink, no_src) == OMNI_ARENA_HALT)                              // | || [A.2.1] F_CHK2  ||
      && (omni_arena_resolve_cfg(&probe, no_cfg, no_src) == OMNI_ARENA_HALT);                                        // | || [A.2.1] F_HOVN  ||
  probe = omni_arena_fallback_cfg();                                                                                 // | || [A.2.1] F_RST2  ||
  probe.interface_rev = OMNI_ARENA_STALE_REV4;                                                                       // | || [A.2.1] F_ST4   ||
  flt_ok = flt_ok && (omni_arena_resolve_cfg(&probe, &sink, no_src) == OMNI_ARENA_ROLLBACK);                         // | || [A.2.1] F_CHK3  ||
  probe = omni_arena_fallback_cfg();                                                                                 // | || [A.2.1] F_RST3  ||
  probe.mode_mask = OMNI_ARENA_POISON_HIGH_MODE;                                                                     // | || [A.2.1] F_MHI   ||
  flt_ok = flt_ok && (omni_arena_resolve_cfg(&probe, &sink, no_src) == OMNI_ARENA_ROLLBACK);                         // | || [A.2.1] F_CHK4  ||
  probe = omni_arena_fallback_cfg();                                                                                 // | || [A.2.1] F_RST4  ||
  probe.default_align = OMNI_ARENA_BAD_ALIGN_3;                                                                      // | || [A.2.1] F_BA3   ||
  flt_ok = flt_ok && (omni_arena_resolve_cfg(&probe, &sink, no_src) == OMNI_ARENA_ROLLBACK);                         // | || [A.2.1] F_CHK5  ||
  probe = omni_arena_fallback_cfg();                                                                                 // | || [A.2.1] F_RST5  ||
  probe.max_slots = OMNI_ARENA_OOB_SLOTS_HI;                                                                         // | || [A.2.1] F_SLH   ||
  flt_ok = flt_ok && (omni_arena_resolve_cfg(&probe, &sink, no_src) == OMNI_ARENA_ROLLBACK)                          // | || [A.2.1] F_CHK6  ||
      && (sink.max_slots == OMNI_ARENA_CANARY_U16);                                                                  // | || [A.2.1] F_CNRY  ||
  probe = omni_arena_fallback_cfg();                                                                                 // | || [A.2.1] F_RST6  ||
  probe.mode_mask = OMNI_ARENA_NARROWED_MODE;                                                                        // | || [A.2.1] F_NRW   ||
  flt_ok = flt_ok && (omni_arena_validate_cfg(&probe) == OMNI_ARENA_AWAIT);                                          // | || [A.2.1] F_CHK7  ||
  return (bump_ok && slab_ok && flt_ok) ? OMNI_ARENA_PROCEED : OMNI_ARENA_HALT;                                    // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Quad-state T4 self-audit joining Section 1 & Section 2 via meet (+1/0/-1/-2). */                          // | || [A.2.1] DOC_T4A ||
OMNI_NODISCARD static inline enum omnicode_arena_status                                                              // | || [A.2.1] FN_T4A  ||
omni_arena_t4_self_audit(void) OMNI_NOEXCEPT {                                                                       // | || [A.2.1] FN_T4AB ||
  return omni_arena_t4_meet(omni_arena_sec1_always_pass(true), omni_arena_sec2_never_fail());                      // ==| || [A.2.1] T4A_RET ||
}                                                                                                                    // | || [A.2.1] END_T4A ||
/** @brief Boolean Leaf 0 self-audit returning true iff T4 self-audit reaches >= 0:AWAIT. */                         // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_arena_self_audit(void) OMNI_NOEXCEPT {                                        // | || [A.2.1] FN_SA   ||
  return omni_arena_t4_self_audit() >= OMNI_ARENA_AWAIT;                                                           // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Triad Gate | Z=0 ASSERTIONS ]----------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Evaluates caller cfg + 2-bit provenance against live Section 2 self-audit in 1 pass.                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates Micro -SI execution control cleanly from Macro CPI- ground clarity without re-resolving.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Single-pass triad_gate_core_ resolves cfg once and hands resolved cfg/src up to Flight Card.        | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 0x0F/bounds ok | 0:AWAIT fallback/narrow | -1:ROLLBACK bad cfg | NULL:HALT lock breach.     | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Single-Pass Live Triad Gate Core ]----------------------------------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Single-pass Section 3 live triad gate returning resolved cfg & provenance. */                             // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_triad_gate_core_(                                 // | || [A.3.1] FN_TGC1 ||
    const omnicode_arena_cfg_t *cfg,                                                                                 // | || [A.3.1] FN_TGC2 ||
    omnicode_arena_source_t caller_src,                                                                              // | || [A.3.1] FN_TGC3 ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC4 ||
    omnicode_arena_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [A.3.1] FN_TGC5 ||
    omnicode_arena_source_t *OMNI_RESTRICT out_src                                                                   // | || [A.3.1] FN_TGC6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC7 ||
  omnicode_arena_cfg_t tmp_cfg = OMNI_ARENA_DEFAULT_CFG;                                                             // | || [A.3.1] TG_CFG  ||
  omnicode_arena_source_t tmp_src = OMNI_ARENA_SRC_FALLBACK;                                                         // | || [A.3.1] TG_SRC  ||
  enum omnicode_arena_status rst;                                                                                    // | || [A.3.1] TG_ST   ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_ARENA_HALT);                                                                      // | || [A.3.1] TG_TRP  ||
  rst = omni_arena_resolve_cfg_from(cfg, caller_src, &tmp_cfg, &tmp_src);                                            // | || [A.3.1] TG_RES  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_ARENA_HALT, OMNI_ARENA_HALT);                                                       // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_ARENA_ROLLBACK, OMNI_ARENA_ROLLBACK);                                                    // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_ARENA_PROCEED, OMNI_ARENA_PROCEED);                                                      // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_ARENA_AWAIT, OMNI_ARENA_AWAIT, OMNI_ARENA_HALT);                                // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller arena policy card. */                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_triad_gate(                                       // | || [A.3.1] FN_TG   ||
    const omnicode_arena_cfg_t *cfg) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] ARG_TG  ||
  return omni_arena_triad_gate_core_(                                                                                // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_ARENA_SRC_DATA, omni_arena_sec2_never_fail() == OMNI_ARENA_PROCEED,                                  // | || [A.3.1] TG_DL2  ||
      (omnicode_arena_cfg_t *)OMNI_NULL, (omnicode_arena_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] TG_DL3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies forward 0x01 baton readiness for ring_bitset.h/algo_fmt.h, 4-Signal Quad & DAR_MAP.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 exports deterministic slab sizing & 0x01 baton cleanly one layer up without cycles. | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes slab word count math & baton bits; A.4.2 maps all 4 signals & DAR_MAP to std.toml.     | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x01 & slab word calc ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.| || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton Emergence Probe ]------------------------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking forward 0x01 baton & slab occupancy word math. */                      // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_edge_probe(void) OMNI_NOEXCEPT {                  // | || [A.4.1] FN_EDG  ||
  const bool ok = ((uint32_t)OMNI_ARENA_BATON_BIT == 0x01U)                                                          // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_ARENA_CUMULATIVE_MASK == 0x01U)                                                             // | || [A.4.1] E_OK2   ||
      && (omni_slab_pool_words_for_slots(1U) == 1U)                                                                  // | || [A.4.1] E_OK3   ||
      && (omni_slab_pool_words_for_slots((uint16_t)OMNI_ARENA_BITS_PER_WORD) == 1U)                                  // | || [A.4.1] E_OK4   ||
      && (omni_slab_pool_words_for_slots((uint16_t)(OMNI_ARENA_BITS_PER_WORD + 1U)) == 2U);                          // | || [A.4.1] E_OK5   ||
  return ok ? OMNI_ARENA_PROCEED : OMNI_ARENA_HALT;                                                                // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x06A1..0x06A6) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> zero-heap bump/slab, 0x01 baton & 0x0F mode clean | 0:CATCH -> fallback/narrow (06A6)  | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> OOM/align/double-free/OOB cfg (0x06A3..06A5) | NULL:TRIP -> void/ZERO_HEAP (06A1..A2)  | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=arena.h:O.3..O.4    | res=R20 | code=T0.F2F.ARENA.ZERO_HEAP_LOCK_BREACH | 0xF3      | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=arena.h:B.1..B.2    | res=R10 | code=T0.F2F.ARENA.VOID_REV | 0xFF                   | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=arena.h:B.3..cfg    | res=R15 | code=T0.F2F.ARENA.SLAB_DOUBLE_FREE_OR_PARITY | 0xFB | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=ring_bitset+algo    | res=R5  | code=T0.F2F.ARENA.EXHAUSTED_OR_ALIGN_TRAP | 0xF9    | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Macro Clarity, Audit Verdict & Proof Sheet | Z=0 PROOF_SHEET ]---------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Macro CPI- clarity, composite audit_verdict() & Valid/Sound proof sheet summary.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 Flight Card & downstream ring_bitset.h one clean ground verdict over Floor 0/2A + L0. | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Checks Floor 0/2A readiness once and meets A.1..A.4 verdicts without redundant self-audit passes.   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Upstream Readiness Helper, Macro Clarity & Composite Audit Verdict ]------------------------------- | || [A.5.1] PROOF   ||
/** @brief Internal O(1) cross-ladder baton probe (Floor 0 0xFF & Floor 2A 0x01). */                                 // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_arena_upstreams_ready_(void) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_UPR  ||
  const uint32_t pre_m = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                         // | || [A.5.1] UPR_0   ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1A  ||
      && (pre_m == (uint32_t)OMNI_ARENA_UPSTREAM_PRELUDE_MASK)                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_ARENA_UPSTREAM_CODES_BIT);                              // ==| || [A.5.1] UPR_3   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & Floor 0/2A upstreams on CPI- rail. */                 // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_arena_cpi_signal                                                          // | || [A.5.1] RET_MAC ||
omni_arena_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_arena_upstreams_ready_();                                                                  // | || [A.5.1] MAC_UP  ||
  enum omnicode_arena_status s24;                                                                                    // | || [A.5.1] MAC_24  ||
  enum omnicode_arena_status s_ground;                                                                               // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_ARENA_CPI_TRIP);                                                                    // | || [A.5.1] MAC_TRP ||
  s24 = omni_arena_t4_meet(omni_arena_sec2_never_fail(), omni_arena_edge_probe());                                   // | || [A.5.1] MAC_C1  ||
  s_ground = omni_arena_t4_meet(omni_arena_sec1_always_pass(true), s24);                                             // | || [A.5.1] MAC_CGN ||
  return omni_arena_macro_from_ground(s_ground);                                                                   // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 arena proof sections & Twin-Rail ground via T4 meet-lattice. */                             // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_audit_verdict(                                    // | || [A.5.1] FN_VRD  ||
    const omnicode_arena_cfg_t *cfg) OMNI_NOEXCEPT {                                                                 // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_arena_upstreams_ready_();                                                                  // | || [A.5.1] VRD_UP  ||
  const enum omnicode_arena_status s1 = OMNI_CATCH_OR(                                                               // | || [A.5.1] RUN_S1A ||
      up_ok, omni_arena_sec1_always_pass(true), OMNI_ARENA_HALT);                                                    // | || [A.5.1] RUN_S1B ||
  const enum omnicode_arena_status s2 = omni_arena_sec2_never_fail();                                                // | || [A.5.1] RUN_S2  ||
  const enum omnicode_arena_status s3 = omni_arena_triad_gate_core_(                                                 // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_ARENA_SRC_DATA, s2 == OMNI_ARENA_PROCEED,                                                            // | || [A.5.1] RUN_S3B ||
      (omnicode_arena_cfg_t *)OMNI_NULL, (omnicode_arena_source_t *)OMNI_NULL);                                      // | || [A.5.1] RUN_S3C ||
  const enum omnicode_arena_status s4 = omni_arena_edge_probe();                                                     // | || [A.5.1] RUN_S4  ||
  const enum omnicode_arena_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                    // | || [A.5.1] VRD_M1  ||
      up_ok, omni_arena_macro_from_ground(omni_arena_t4_meet(s1, omni_arena_t4_meet(s2, s4))),                       // | || [A.5.1] VRD_M2  ||
      OMNI_ARENA_CPI_TRIP);                                                                                          // | || [A.5.1] VRD_M3  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_arena_t4_meet(omni_arena_cpi_to_si(macro_cpi), s3), OMNI_ARENA_HALT);                            // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves caller scratch arenas, rewind checkpoints, and slot pools never corrupt memory  : || [A.6] HUMAN     ||
// ||   :   or silently accept double-frees before queues, bitsets, or filesystems build on top of them.                : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 0 4x4 bench pinning 12 static calipers, 1 OMNI_TRIPWIRE,      : || [A.6] ENGINE    ||
// ||   :   bump 1/8/64 align, sub-arena, u16 dlist, slab double-free trap, 0x06A1..0x06A6, Macro CPI- & DAR_MAP.       : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=13 | self_audit=true            : || [A.6] CONTRACT+ ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (0x01 baton -> ring_bitset.h).| || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Arena Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready().  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes forward only after bump/slab traps & Floor 0/2A upstreams clear.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & exports omni_arena_is_ready().             | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 0 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_flight_card_resolved_(                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_arena_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_arena_source_t caller_src,                                                                              // | || [C.1.1] FN_FCR2S||
    omnicode_arena_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [C.1.1] FN_FCR3 ||
    omnicode_arena_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_FCR4 ||
    omnicode_arena_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_arena_cfg_t res_cfg = OMNI_ARENA_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_arena_source_t res_src = OMNI_ARENA_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_arena_upstreams_ready_();                                                                  // | || [C.1.1] UP_OK   ||
  const enum omnicode_arena_status s1 = OMNI_CATCH_OR(                                                               // | || [C.1.1] RUN_S1A ||
      up_ok, omni_arena_sec1_always_pass(true), OMNI_ARENA_HALT);                                                    // | || [C.1.1] RUN_S1B ||
  const enum omnicode_arena_status s2 = omni_arena_sec2_never_fail();                                                // | || [C.1.1] RUN_S2  ||
  const enum omnicode_arena_status s3 = omni_arena_triad_gate_core_(                                                 // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_ARENA_PROCEED, &res_cfg, &res_src);                                                // | || [C.1.1] RUN_S3B ||
  const enum omnicode_arena_status s4 = omni_arena_edge_probe();                                                     // | || [C.1.1] RUN_S4  ||
  const enum omnicode_arena_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                    // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_arena_macro_from_ground(omni_arena_t4_meet(s1, omni_arena_t4_meet(s2, s4))),                       // | || [C.1.1] RUN_MC2 ||
      OMNI_ARENA_CPI_TRIP);                                                                                          // | || [C.1.1] RUN_MC3 ||
  const enum omnicode_arena_status final_st = OMNI_CATCH_OR(                                                         // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_arena_t4_meet(omni_arena_cpi_to_si(macro_cpi), s3), OMNI_ARENA_HALT);                              // | || [C.1.1] TWIN_M2 ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_arena_t4_meet(final_st, OMNI_ARENA_ROLLBACK);                                                        // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_ARENA_AWAIT)) {                                                                     // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_ARENA_CUMULATIVE_MASK;                                                                // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_ARENA_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->max_slots = res_cfg.max_slots;                                                                           // | || [C.1.1] ST_SLT  ||
  out_card->default_align = res_cfg.default_align;                                                                   // | || [C.1.1] ST_ALN  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_ARENA_UPSTREAM_CODES_BIT;                                                  // | || [C.1.1] ST_UPM  ||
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
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_flight_card_from(                                 // | || [C.1.1] FN_FCF1 ||
    const omnicode_arena_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCF2 ||
    omnicode_arena_source_t caller_src,                                                                              // | || [C.1.1] FN_FCF3 ||
    omnicode_arena_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_arena_flight_card_resolved_(cfg, caller_src,                                                           // | || [C.1.1] FCF_DL1 ||
      (omnicode_arena_cfg_t *)OMNI_NULL, (omnicode_arena_source_t *)OMNI_NULL, out_card);                          // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 0 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x01 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_flight_card(                                      // | || [C.1.1] FN_FC1  ||
    const omnicode_arena_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_arena_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_arena_flight_card_from(cfg, OMNI_ARENA_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_execute_from(                                     // | || [C.1.1] FN_EF1  ||
    const omnicode_arena_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_arena_source_t caller_src,                                                                              // | || [C.1.1] FN_EF2S ||
    omnicode_arena_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EF3  ||
    omnicode_arena_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF4  ||
    omnicode_arena_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_arena_flight_card_t card;                                                                                 // | || [C.1.1] EX_CRD  ||
  omnicode_arena_cfg_t res_cfg = OMNI_ARENA_DEFAULT_CFG;                                                             // | || [C.1.1] EX_RCF  ||
  omnicode_arena_source_t res_src = OMNI_ARENA_SRC_FALLBACK;                                                         // | || [C.1.1] EX_RSR  ||
  const enum omnicode_arena_status card_st =                                                                         // | || [C.1.1] EX_BL1  ||
      omni_arena_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                                  // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_ARENA_HALT);                                                // | || [C.1.1] EX_WHL  ||
    const enum omnicode_arena_status final_st = omni_arena_t4_meet(card_st, OMNI_ARENA_ROLLBACK);                    // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_ARENA_HALT, OMNI_ARENA_ROLLBACK);                           // | || [C.1.1] EX_NM1  ||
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
OMNI_NODISCARD static inline enum omnicode_arena_status omni_arena_execute(                                          // | || [C.1.1] FN_EX1  ||
    const omnicode_arena_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_arena_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [C.1.1] FN_EX3  ||
    omnicode_arena_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_arena_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_arena_execute_from(cfg, OMNI_ARENA_SRC_DATA, out_cfg, out_src, out_card);                            // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 0 Flight Card commits baton 0x01 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_arena_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_arena_cfg_t act_cfg = OMNI_ARENA_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_arena_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_arena_status st = omni_arena_flight_card(&act_cfg, &card);                                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_ARENA_AWAIT) && (card.commit_ok != 0U)                                                          // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_ARENA_CUMULATIVE_MASK);                                                 // ==| || [C.1.1] RDY_OK2 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, valid bump/slab & Rev 5 ok; b=0x01 )        | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback or narrowed mode; b=0x01 )             | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> OOM, bad align, stale mark, double-free )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> ZERO_HEAP_LOCK off, void rev or Floor 0/2A breach )        | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives ring_bitset.h (0x03), algo_fmt.h (0x07), std.h & ASM TUs verifiable identity & C++ closure.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[ring_bitset.h, algo_fmt.h, std.h, vault/, fs/]      | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2F Leaf 0 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_ARENA_HEADER_ID "omnicode.track0.bedrock.std.arena.h"                                                   // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2F Leaf 0 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_ARENA_SEALED OMNI_U_CONST(1)                                                                          // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving every caller-owned scratch arena, rewind mark, and : || [C.5] HUMAN     ||
// ||   :   fixed slot pool enforces zero-heap bounds cleanly before passing baton 0x01 upward to ring_bitset.h.        : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Floor 0/2A readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly ahead of std/ring_bitset.h. : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, bump/slab invariants ok, baton 0x01 out.          : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback or narrowed mode rests cleanly.        : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; OOM, bad align, stale mark or double-free refused.    : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; ZERO_HEAP_LOCK off, void rev or Floor 0/2A breach locked.        : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Ezra 4:20 (open:WEB) [C49.225[++0--]]                                                    : || [C.5] 3RD_KEY   ||
// ||   :   "There have been mighty kings also over Jerusalem, who have ruled over all [the country] beyond the River;" : || [C.5] THIRD_TXT ||
// ||   :   "and tribute, custom, and toll, was paid to them."                                                          : || [C.5] THIRD_TX2 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_STD_ARENA_H */
