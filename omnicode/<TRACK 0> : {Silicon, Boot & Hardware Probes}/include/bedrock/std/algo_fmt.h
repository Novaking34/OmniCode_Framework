// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2F Leaf 2 Algo & Fmt      | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, bsearch/sort, SplitMix64 & atomic fmt.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 2 algo_fmt.h.      | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/std/algo_fmt.h                     | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.std.algo_fmt.h                                                           | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2F Leaf 2 (Search, O(1)-Stack Sort, SplitMix64 & Atomic Fmt Buffer ABI)  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_std_leaf_2                                                               | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Floor 2F CS Stdlib Substrate (Limb 0x0020, Search/Sort, PRNG & Atomic Fmt)      | || [M.4] SYSTEM    ||
// || | @role          Bounded Binary Search, Insertion/Heapsort, SplitMix64 PRNG & Atomic-Rollback ASCII Formatter     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2F Capstone Leaf 2)                     | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(log n) bsearch, O(n log n) O(1)-stack heapsort, O(1) SplitMix64, atomic fmt_buf [16..32768]    | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_algo_fmt | asm_safe                                                 | || [EXT] FORMAT    ||
// || | @width_ladder  Sort [1..32768] | SplitMix64 8B | FmtBuf [16..32768] | Cfg 8B | FlightCard 20B (32/64-bit safe)  | || [EXT] LADDER    ||
// || | @envelope      O1_STACK | sort [1..32768] | fmt [16..32768] | MODE=0x08..0x0F | BATON=0x04/0x07 | 0x06AD..06B3  | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:std_algo_fmt subsystems:3 class:c_header floor:2 leaf:2                 | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, codes.h, std/arena.h, std/ring_bitset.h (0x03) | out: std.h (0x07), fs/, vault/   | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero recursion in heapsort, zero libc stdio/stdlib, and atomic NUL rollback on fmt overflow.  | || [M.6] INVAR 2   ||
// || |                3. Fail-closed on disarmed BOUND_LOCK, void rev, bad comparator, or Leaf 1 ring_bitset breach.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 25:2                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "It is the glory of God to conceal a thing: but the honour of kings is to search out a matter."             : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Job 28:25                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "He establishes the force of the wind. Yes, he measures out the waters by measure."                         : || [Z:-1] LIGHT    ||
// ||   : @principle     Bounded O(1)-stack sorting, SplitMix64 streams, and atomic-rollback formatters hold fast       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:399bac4c7ea0d2c3cbf06909:789a933b8bc4bde4ae6328c52f7a5769b90a626cd733aea1      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides fast sorting and searching, repeatable random numbers, and safe text        : || [M.8] HUMAN     ||
// ||   :     building that never overflows a buffer or leaves half-written strings behind, all without libc or heap.   : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Capstone Floor 2F Leaf 2 (0x04->0x07, Limb 0x0020) pairing binary     : || [M.8] ENGINE    ||
// ||   :     search, stable insertion sort, iterative O(1)-stack heapsort, SplitMix64 & atomic fmt_buf (0x06AD..06B3). : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, O(1)-stack sorting, SplitMix64 vectors, atomic fmt rollback & 0x07 baton locked; yielding -> B2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Algo/Fmt Clamps & PODs            | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2F Leaf 2 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2F Capstone Leaf 2.     | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/2A/L0..L1 Firewall   : Includes prelude.h, codes.h, arena.h, ring_bitset.h & extern "C".     | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, sort [1..32768], fmt [16..32768], SplitMix64 & baton 0x07.     | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 valves & 8B cfg + 8B prng + fmt_buf + 20B Flight Card. | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience algo/fmt model + verified class=c_header intake gate.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2F Leaf 2 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across std.h while anchoring clangd hover directly to algo_fmt.h.             | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_STD_ALGO_FMT_H outside !__ASSEMBLER__ for full GAS .S parity.         | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2F Leaf 2 search/sort, SplitMix64 PRNG & atomic fmt_buf ABI. */                       // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_STD_ALGO_FMT_H                                                                       // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_STD_ALGO_FMT_H                                                                     // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0/2A/Leaf 0..1 Intake & Extern-C Guard | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 0 prelude.h, Floor 2A codes.h, Leaf 0 arena.h & Leaf 1 ring_bitset.h + extern "C".      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict linear DAG (Leaf 2 -> Leaf 1 -> Leaf 0 -> Floor 2A/0) and pure GAS .S parity.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all 4 ASM-safe bases before !__ASSEMBLER__ so ASM inherits Rev 5 & 0x07 cumulative mask.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/std/arena.h"                                                                                       // | || [O.2] ARENA     ||
#include "bedrock/std/ring_bitset.h"                                                                                 // | || [O.2] RING_BS   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Sort/Fmt Bounds, SplitMix64 Constants, Mode & Baton | Z=0 AXIOMS ]---------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, sort [1..32768], fmt [16..32768], mode bits, baton 0x04/0x07 & SplitMix64 constants.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across Block 3..5 search/sort, PRNG, atomic formatter & fault benches.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe Leaf 2 constants; O.3.2 mirrors axioms, golden vectors & fault-probe tokens.    | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Sort/Fmt Bounds, Mode & Capstone Baton Pins ]------------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2F Leaf 2 algo_fmt ABI interface revision pin (Rev 5). */                                 // | || [O.3.1] DOC_REV ||
#define OMNI_ALGO_FMT_INTERFACE_REV OMNI_U_CONST(5)                                                                // ==| || [PIN] REV=5     ||
#if (OMNI_STD_INTERFACE_REV != OMNI_ALGO_FMT_INTERFACE_REV)                                                          // | || [O.3.1] CLM_SRV ||
#error "O.3 OMNI_STD_INTERFACE_REV diverged from OMNI_ALGO_FMT_INTERFACE_REV (5)"                                    // | || [O.3.1] ERR_SRV ||
#endif                                                                                                               // | || [O.3.1] END_SRV ||
/** @brief Immutable minimum bounded sort element ceiling clamp (1 element). */                                      // | || [O.3.1] DOC_SMN ||
#define OMNI_ALGO_SORT_ELEMS_MIN_ABS OMNI_U_CONST(1)                                                                 // | || [PIN] SMN=1     ||
/** @brief Quarantined default bounded sort element ceiling (32768 elements). */                                     // | || [O.3.1] DOC_SDF ||
#define OMNI_ALGO_SORT_ELEMS_DEFAULT_ABS OMNI_U_CONST(32768)                                                         // | || [PIN] SDF=32768 ||
/** @brief Immutable maximum bounded sort element ceiling clamp (65535 elements, u16-safe). */                       // | || [O.3.1] DOC_SMX ||
#define OMNI_ALGO_SORT_ELEMS_MAX_ABS OMNI_U_CONST(65535)                                                             // | || [PIN] SMX=65535 ||
/** @brief Immutable minimum policy fmt buffer capacity ceiling clamp (16 bytes). */                                 // | || [O.3.1] DOC_FMN ||
#define OMNI_FMT_BUF_BYTES_MIN_ABS OMNI_U_CONST(16)                                                                  // | || [PIN] FMN=16    ||
/** @brief Quarantined default policy fmt buffer capacity ceiling (16384 bytes). */                                  // | || [O.3.1] DOC_FDF ||
#define OMNI_FMT_BUF_BYTES_DEFAULT_ABS OMNI_U_CONST(16384)                                                           // | || [PIN] FDF=16384 ||
/** @brief Immutable maximum fmt buffer capacity clamp (65535 bytes, u16-safe). */                                   // | || [O.3.1] DOC_FMX ||
#define OMNI_FMT_BUF_BYTES_MAX_ABS OMNI_U_CONST(65535)                                                               // | || [PIN] FMX=65535 ||
/** @brief Mode lane bit 0: binary search, insertion sort & heapsort active (0x01). */                               // | || [O.3.1] DOC_M0  ||
#define OMNI_ALGO_FMT_MODE_SEARCH_SORT OMNI_U_CONST(0x01)                                                            // | || [PIN] MODE_SRT  ||
/** @brief Mode lane bit 1: SplitMix64 deterministic PRNG stream active (0x02). */                                   // | || [O.3.1] DOC_M1  ||
#define OMNI_ALGO_FMT_MODE_SPLITMIX64 OMNI_U_CONST(0x02)                                                             // | || [PIN] MODE_RNG  ||
/** @brief Mode lane bit 2: atomic-rollback ASCII fmt_buf operations active (0x04). */                               // | || [O.3.1] DOC_M2  ||
#define OMNI_ALGO_FMT_MODE_FMT_BUF OMNI_U_CONST(0x04)                                                                // | || [PIN] MODE_FMT  ||
/** @brief Mode lane bit 3: mandatory BOUND_LOCK armed (0x08). */                                                    // | || [O.3.1] DOC_M3  ||
#define OMNI_ALGO_FMT_MODE_BOUND_LOCK OMNI_U_CONST(0x08)                                                           // ==| || [PIN] BND_LOCK  ||
/** @brief Full 4-lane Leaf 2 algo_fmt mode mask (0x0F). */                                                          // | || [O.3.1] DOC_MAL ||
#define OMNI_ALGO_FMT_MODE_ALL OMNI_U_CONST(0x0F)                                                                  // ==| || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_ALGO_FMT_MODE_ALL (4). */                                        // | || [O.3.1] DOC_MCT ||
#define OMNI_ALGO_FMT_MODE_COUNT OMNI_U_CONST(4)                                                                     // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 2F cumulative mask (arena|ring_bitset = 0x03). */                                 // | || [O.3.1] DOC_UP1 ||
#define OMNI_ALGO_FMT_UPSTREAM_MASK OMNI_U_CONST(0x03)                                                               // | || [PIN] UP_03     ||
/** @brief Floor 2F Leaf 2 own DAG bit (0x04 = algo_fmt.h). */                                                       // | || [O.3.1] DOC_LBT ||
#define OMNI_ALGO_FMT_LEAF_BIT OMNI_U_CONST(0x04)                                                                    // | || [PIN] LEAF_04   ||
/** @brief Floor 2F Leaf 2 capstone baton bit handed forward to std.h hub (0x04). */                                 // | || [O.3.1] DOC_BTB ||
#define OMNI_ALGO_FMT_BATON_BIT OMNI_ALGO_FMT_LEAF_BIT                                                             // ==| || [PIN] BATON_04  ||
/** @brief Cumulative Floor 2F mask through capstone Leaf 2 (arena|ring_bitset|algo_fmt = 0x07). */                  // | || [O.3.1] DOC_CMK ||
#define OMNI_ALGO_FMT_CUMULATIVE_MASK OMNI_U_CONST(0x07)                                                           // ==| || [PIN] CUMUL_07  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x07). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_ALGO_FMT_BATON_MASK OMNI_ALGO_FMT_CUMULATIVE_MASK                                                       // | || [PIN] BMASK_07  ||
/** @brief Exact ABI byte size of omnicode_algo_fmt_cfg_t POD (8 B, 0 pad). */                                       // | || [O.3.1] DOC_CFB ||
#define OMNI_ALGO_FMT_CFG_BYTES OMNI_U_CONST(8)                                                                      // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of omnicode_splitmix64_t POD (8 B, 0 pad). */                                         // | || [O.3.1] DOC_PRB ||
#define OMNI_SPLITMIX64_BYTES OMNI_U_CONST(8)                                                                        // | || [PIN] PRNG_8B   ||
/** @brief Exact ABI byte size of omnicode_algo_fmt_flight_card_t POD (20 B, 0 pad). */                              // | || [O.3.1] DOC_FCB ||
#define OMNI_ALGO_FMT_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                             // | || [PIN] FC_20B    ||
// || | ---[ O.3.2: Hoverable Axioms, SplitMix64 Constants, Fmt Constants & Fault Probes (!__ASSEMBLER__) ]-----------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 2F Leaf 2 axioms for IDE tooling. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_algo_fmt_axioms {                                                                                      // | || [O.3.2] EN_AX   ||
  OMNI_ALGO_FMT_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 2 ABI version pin. */                               // | || [AX] REV=5      ||
  OMNI_ALGO_FMT_AXIOM_CFG_BYTES = 8,   /**< Fixed 8-byte Leaf 2 policy POD size. */                                  // | || [AX] CFG=8      ||
  OMNI_ALGO_FMT_AXIOM_PRNG_BYTES = 8,  /**< Fixed 8-byte SplitMix64 state POD size. */                               // | || [AX] PRNG=8     ||
  OMNI_ALGO_FMT_AXIOM_FC_BYTES = 20,   /**< Fixed 20-byte Leaf 2 Flight Card size. */                                // | || [AX] FC=20      ||
  OMNI_ALGO_FMT_AXIOM_BATON = 0x04,    /**< Floor 2F Leaf 2 own baton bit (0x04). */                                 // | || [AX] BATON=0X04 ||
  OMNI_ALGO_FMT_AXIOM_CUMUL = 0x07     /**< Cumulative Floor 2F mask (0x07). */                                      // | || [AX] CUMUL=0X07 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Symbolic size_t and integer zero/one/two constants eliminating bare Block 3 literals. */                  // | || [O.3.2] DOC_SYM ||
#define OMNI_ALGO_ZERO_SZ ((size_t)OMNI_U_CONST(0))                                                                  // | || [PIN] SZ_0      ||
#define OMNI_ALGO_ONE_SZ ((size_t)OMNI_U_CONST(1))                                                                   // | || [PIN] SZ_1      ||
#define OMNI_ALGO_TWO_SZ ((size_t)OMNI_U_CONST(2))                                                                   // | || [PIN] SZ_2      ||
#define OMNI_ALGO_ZERO_U32 ((uint32_t)OMNI_U_CONST(0))                                                               // | || [PIN] U32_0     ||
#define OMNI_ALGO_ONE_U32 ((uint32_t)OMNI_U_CONST(1))                                                                // | || [PIN] U32_1     ||
#define OMNI_ALGO_MAX_U32 ((uint32_t)0xFFFFFFFFUL)                                                                   // | || [PIN] U32_MAX   ||
#define OMNI_ALGO_ZERO_U64 ((uint64_t)0ULL)                                                                          // | || [PIN] U64_0     ||
#define OMNI_ALGO_ONE_U64 ((uint64_t)1ULL)                                                                           // | || [PIN] U64_1     ||
#define OMNI_ALGO_ZERO_I64 ((int64_t)0)                                                                              // | || [PIN] I64_0     ||
#define OMNI_ALGO_ONE_I64 ((int64_t)1)                                                                               // | || [PIN] I64_1     ||
/** @brief Canonical Steele/Lea/Flood SplitMix64 mixing constants & bounded retry ceiling. */                        // | || [O.3.2] DOC_SM  ||
#define OMNI_SPLITMIX64_GAMMA ((uint64_t)0x9E3779B97F4A7C15ULL)                                                      // | || [PIN] SM_GAMMA  ||
#define OMNI_SPLITMIX64_MUL1 ((uint64_t)0xBF58476D1CE4E5B9ULL)                                                       // | || [PIN] SM_MUL1   ||
#define OMNI_SPLITMIX64_MUL2 ((uint64_t)0x94D049BB133111EBULL)                                                       // | || [PIN] SM_MUL2   ||
#define OMNI_SPLITMIX64_SHIFT1 ((unsigned int)OMNI_U_CONST(30))                                                      // | || [PIN] SM_SH1    ||
#define OMNI_SPLITMIX64_SHIFT2 ((unsigned int)OMNI_U_CONST(27))                                                      // | || [PIN] SM_SH2    ||
#define OMNI_SPLITMIX64_SHIFT3 ((unsigned int)OMNI_U_CONST(31))                                                      // | || [PIN] SM_SH3    ||
#define OMNI_SPLITMIX64_MAX_RETRIES ((uint32_t)OMNI_U_CONST(64))                                                     // | || [PIN] SM_RTR    ||
/** @brief Formatter ASCII/width/flag constants eliminating bare Block 3 literals. */                                // | || [O.3.2] DOC_FCN ||
#define OMNI_FMT_NUL_CHAR '\0'                                                                                       // | || [PIN] FMT_NUL   ||
#define OMNI_FMT_MINUS_CHAR '-'                                                                                      // | || [PIN] FMT_MNS   ||
#define OMNI_FMT_DEC_TMP_CAP ((size_t)OMNI_U_CONST(24))                                                              // | || [PIN] FMT_DTMP  ||
#define OMNI_ALGO_SWAP_CHUNK_BYTES ((size_t)OMNI_U_CONST(16))                                                        // | || [PIN] SWP_16B   ||
#define OMNI_FMT_HEX8_CHARS ((size_t)OMNI_U_CONST(2))                                                                // | || [PIN] FMT_H8C   ||
#define OMNI_FMT_HEX16_BYTES ((size_t)OMNI_U_CONST(2))                                                               // | || [PIN] FMT_H16B  ||
#define OMNI_FMT_HEX16_CHARS ((size_t)OMNI_U_CONST(4))                                                               // | || [PIN] FMT_H16C  ||
#define OMNI_FMT_HEX32_BYTES ((size_t)OMNI_U_CONST(4))                                                               // | || [PIN] FMT_H32B  ||
#define OMNI_FMT_HEX32_CHARS ((size_t)OMNI_U_CONST(8))                                                               // | || [PIN] FMT_H32C  ||
#define OMNI_FMT_HEX64_BYTES ((size_t)OMNI_U_CONST(8))                                                               // | || [PIN] FMT_H64B  ||
#define OMNI_FMT_HEX64_CHARS ((size_t)OMNI_U_CONST(16))                                                              // | || [PIN] FMT_H64C  ||
#define OMNI_FMT_BITS_PER_BYTE ((unsigned int)OMNI_U_CONST(8))                                                       // | || [PIN] FMT_BPB   ||
#define OMNI_FMT_BYTE_MASK ((uint64_t)0xFFULL)                                                                       // | || [PIN] FMT_BMSK  ||
#define OMNI_FMT_FLAG_INITIALIZED ((uint32_t)OMNI_U_CONST(1))                                                        // | || [PIN] FMT_FINI  ||
#define OMNI_FMT_FLAG_TRUNCATED ((uint32_t)OMNI_U_CONST(2))                                                          // | || [PIN] FMT_FTRC  ||
#define OMNI_FMT_INT64_MIN_VAL ((int64_t)(-9223372036854775807LL - 1LL))                                             // | || [PIN] FMT_IMIN  ||
/** @brief Void 16-bit revision poison sentinel (0xFFFF) tripping NULL:HALT (0x06AD). */                             // | || [O.3.2] DOC_V16 ||
#define OMNI_ALGO_FMT_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                    // | || [PIN] VOID_16   ||
/** @brief Void zero revision probe (0) tripping NULL:HALT (0x06AD). */                                              // | || [O.3.2] DOC_V0  ||
#define OMNI_ALGO_FMT_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                          // | || [PIN] VOID_0    ||
/** @brief Stale Rev 4 probe verifying -1:ROLLBACK on revision skew (0x06B1). */                                     // | || [O.3.2] DOC_ST4 ||
#define OMNI_ALGO_FMT_STALE_REV4 ((uint16_t)OMNI_U_CONST(4))                                                         // | || [PIN] STALE_R4  ||
/** @brief Disarmed BOUND_LOCK mode mask (0x07) proving fail-closed NULL:HALT (0x06AE). */                           // | || [O.3.2] DOC_BNL ||
#define OMNI_ALGO_FMT_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                   // | || [PIN] NO_LK_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits (0x06B2). */                             // | || [O.3.2] DOC_BMH ||
#define OMNI_ALGO_FMT_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                 // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = SORT|SPLITMIX64|BOUND_LOCK) -> 0:AWAIT (0x06B3). */                      // | || [O.3.2] DOC_NRW ||
#define OMNI_ALGO_FMT_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                    // | || [PIN] NRW_0B    ||
/** @brief Out-of-range sort ceiling probe (0 < 1) proving -1:ROLLBACK (0x06B2). */                                  // | || [O.3.2] DOC_BSR ||
#define OMNI_ALGO_FMT_OOB_SORT ((uint16_t)OMNI_U_CONST(0))                                                           // | || [PIN] OOB_SRT   ||
/** @brief Out-of-range fmt buffer ceiling probe (8 < 16) proving -1:ROLLBACK (0x06B2). */                           // | || [O.3.2] DOC_BFM ||
#define OMNI_ALGO_FMT_OOB_FMT ((uint16_t)OMNI_U_CONST(8))                                                            // | || [PIN] OOB_FMT   ||
/** @brief Canary 16-bit tag (0xBEEF) proving zero mutation on faulted cfg sinks. */                                 // | || [O.3.2] DOC_C16 ||
#define OMNI_ALGO_FMT_CANARY_U16 ((uint16_t)OMNI_U_CONST(0xBEEF))                                                    // | || [PIN] CANARY16  ||
/** @brief Published SplitMix64 & ASCII golden vectors matching std.toml [golden_vectors]. */                        // | || [O.3.2] DOC_VEC ||
#define OMNI_SPLITMIX64_VEC_SEED0 ((uint64_t)0ULL)                                                                   // | || [PIN] VEC_S0    ||
#define OMNI_SPLITMIX64_VEC_S0_STEP1 ((uint64_t)0xE220A8397B1DCDAFULL)                                               // | || [PIN] VEC_S0_1  ||
#define OMNI_SPLITMIX64_VEC_S0_STEP2 ((uint64_t)0x6E789E6AA1B965F4ULL)                                               // | || [PIN] VEC_S0_2  ||
#define OMNI_SPLITMIX64_VEC_SEED1 ((uint64_t)0x123456789ABCDEF0ULL)                                                  // | || [PIN] VEC_S1    ||
#define OMNI_SPLITMIX64_VEC_S1_STEP1 ((uint64_t)0x161922C645CE50E8ULL)                                               // | || [PIN] VEC_S1_1  ||
#define OMNI_SPLITMIX64_VEC_S1_STEP2 ((uint64_t)0xAD760CAFA1697B60ULL)                                               // | || [PIN] VEC_S1_2  ||
#define OMNI_FMT_VEC_INT64_MIN_STR "-9223372036854775808"                                                            // | || [PIN] VEC_IMNS  ||
#define OMNI_FMT_VEC_INT64_MIN_LEN ((size_t)OMNI_U_CONST(20))                                                        // | || [PIN] VEC_IMNL  ||
#define OMNI_FMT_VEC_HEX32_IN ((uint32_t)0x1234ABCDUL)                                                               // | || [PIN] VEC_H32I  ||
#define OMNI_FMT_VEC_HEX32_STR "1234abcd"                                                                            // | || [PIN] VEC_H32S  ||
#define OMNI_FMT_VEC_HEX8_IN ((uint8_t)OMNI_U_CONST(0xAB))                                                           // | || [PIN] VEC_H8I   ||
#define OMNI_FMT_VEC_HEX16_IN ((uint16_t)OMNI_U_CONST(0xCDEF))                                                       // | || [PIN] VEC_H16I  ||
#define OMNI_FMT_VEC_HEX_COMBO_STR "abcdef0102"                                                                      // | || [PIN] VEC_HCS   ||
#define OMNI_FMT_VEC_HEX_COMBO_LEN ((size_t)OMNI_U_CONST(10))                                                        // | || [PIN] VEC_HCL   ||
#define OMNI_ALGO_VEC_LB_IDX ((size_t)OMNI_U_CONST(3))                                                               // | || [PIN] VEC_LBI   ||
#define OMNI_ALGO_VEC_UB_IDX ((size_t)OMNI_U_CONST(5))                                                               // | || [PIN] VEC_UBI   ||
#define OMNI_ALGO_VEC_COUNT ((size_t)OMNI_U_CONST(6))                                                                // | || [PIN] VEC_CNT6  ||
#define OMNI_ALGO_VEC_SMALL_BUF ((size_t)OMNI_U_CONST(8))                                                            // | || [PIN] VEC_SBUF  ||
#define OMNI_ALGO_VEC_MED_BUF ((size_t)OMNI_U_CONST(32))                                                             // | || [PIN] VEC_MBUF  ||
#define OMNI_FMT_PAD_U32_MAX_WIDTH ((size_t)OMNI_BYTES_DEC_U32_MAX_DIGITS)                                           // | || [PIN] PAD_MAX   ||
#define OMNI_FMT_VEC_PAD_VAL ((uint32_t)OMNI_U_CONST(89))                                                            // | || [PIN] VEC_PV89  ||
#define OMNI_FMT_VEC_PAD_W4 ((size_t)OMNI_U_CONST(4))                                                                // | || [PIN] VEC_PW4   ||
#define OMNI_FMT_VEC_PAD_STR "0089"                                                                                  // | || [PIN] VEC_PS4   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Algo/Fmt Policy Clamps & 8B/20B PODs + Fmt Handle | Z=0 FALLBACK ]------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 Leaf 2 valves & defines 8B cfg/prng, fmt_buf & 20B card.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps sort & fmt limits tunable inside O.3 walls with portable 32/64-bit ABI and 0 heap calls.      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 3 valves; O.4.3 emits enums, PODs, comparator & helpers.          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_ALGO_FMT_HAS_GEN_CONFIG 1                                                                               // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_ALGO_FMT_HAS_GEN_CONFIG                                                                                 // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_ALGO_FMT_HAS_GEN_CONFIG 0                                                                               // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2F Leaf 2 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_ALGO_FMT_HAS_GEN_CONFIG                                                     // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_ALGO_FMT_DEF_MODE_MASK) && defined(OMNI_ALGO_FMT_DEF_MODE_HEX)                                     // | || [O.4.1] BR_HEX  ||
/** @brief Bridge generated bedrock_config.gen.h OMNI_ALGO_FMT_DEF_MODE_HEX to mode mask. */                         // | || [O.4.1] DOC_BHX ||
#define OMNI_ALGO_FMT_DEF_MODE_MASK OMNI_ALGO_FMT_DEF_MODE_HEX                                                       // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if !defined(OMNI_ALGO_FMT_DEF_MODE_MASK) && defined(OMNI_ALGO_FMT_DEF_MODE)                                         // | || [O.4.1] BR_MOD  ||
/** @brief Bridge CLI short-form OMNI_ALGO_FMT_DEF_MODE into DEF_MODE_MASK valve. */                                 // | || [O.4.1] DOC_BRM ||
#define OMNI_ALGO_FMT_DEF_MODE_MASK OMNI_ALGO_FMT_DEF_MODE                                                           // | || [O.4.1] SET_BRM ||
#endif                                                                                                               // | || [O.4.1] END_BRM ||
#if (OMNI_ALGO_FMT_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                          // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_ALGO_FMT_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_ALGO_FMT_DEF_MODE_MASK) || defined(OMNI_ALGO_MAX_SORT_ELEMS)                                      // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or ALGO_MAX_SORT_ELEMS was set. */                       // | || [O.4.1] DOC_IN2 ||
#define OMNI_ALGO_FMT_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_FMT_MAX_BUF_BYTES)                                                                                // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D FMT_MAX_BUF_BYTES override was supplied. */                            // | || [O.4.1] DOC_IN3 ||
#define OMNI_ALGO_FMT_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 algo_fmt fallback defaults apply. */                   // | || [O.4.1] DOC_IN0 ||
#define OMNI_ALGO_FMT_CFG_INJECTED 0                                                                                 // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Algo/Fmt Policy Valves & Immutable O.3 Axiom Clamps ]---------------------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_ALGO_FMT_DEF_MODE_MASK                                                                                  // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 2 mode mask (default 0x0F; bit 3 BOUND_LOCK mandatory). */                       // | || [O.4.2] DOC_MOD ||
#define OMNI_ALGO_FMT_DEF_MODE_MASK OMNI_ALGO_FMT_MODE_ALL                                                           // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_ALGO_FMT_DEF_MODE_MASK */                                                                             // | || [O.4.2] END_MOD ||
#ifndef OMNI_ALGO_MAX_SORT_ELEMS                                                                                     // | || [O.4.2] IF_SRT  ||
/** @brief Quarantined max bounded sort element ceiling (default 32768, clamped [1..65535]). */                      // | || [O.4.2] DOC_SRT ||
#define OMNI_ALGO_MAX_SORT_ELEMS OMNI_ALGO_SORT_ELEMS_DEFAULT_ABS                                                    // | || [DFLT] SRT=32K  ||
#endif /* OMNI_ALGO_MAX_SORT_ELEMS */                                                                                // | || [O.4.2] END_SRT ||
#ifndef OMNI_FMT_MAX_BUF_BYTES                                                                                       // | || [O.4.2] IF_FMT  ||
/** @brief Quarantined max fmt buffer capacity ceiling (default 16384, clamped [16..65535]). */                      // | || [O.4.2] DOC_FMT ||
#define OMNI_FMT_MAX_BUF_BYTES OMNI_FMT_BUF_BYTES_DEFAULT_ABS                                                        // | || [DFLT] FMT=16K  ||
#endif /* OMNI_FMT_MAX_BUF_BYTES */                                                                                  // | || [O.4.2] END_FMT ||
#if (OMNI_ALGO_FMT_DEF_MODE_MASK > OMNI_ALGO_FMT_MODE_ALL)                                                           // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_ALGO_FMT_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                           // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_ALGO_FMT_DEF_MODE_MASK & OMNI_ALGO_FMT_MODE_BOUND_LOCK) != OMNI_ALGO_FMT_MODE_BOUND_LOCK)                 // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_ALGO_FMT_DEF_MODE_MASK disarmed mandatory bit 3 BOUND_LOCK (0x08)"                                  // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_ALGO_MAX_SORT_ELEMS < OMNI_ALGO_SORT_ELEMS_MIN_ABS)                                                        // | || [O.4.2] CLM_SLO ||
#error "O.4 OMNI_ALGO_MAX_SORT_ELEMS below O.3 floor (1)"                                                            // | || [O.4.2] ERR_SLO ||
#endif                                                                                                               // | || [O.4.2] END_CSL ||
#if (OMNI_ALGO_MAX_SORT_ELEMS > OMNI_ALGO_SORT_ELEMS_MAX_ABS)                                                        // | || [O.4.2] CLM_SHI ||
#error "O.4 OMNI_ALGO_MAX_SORT_ELEMS exceeded O.3 ceiling (65535)"                                                   // | || [O.4.2] ERR_SHI ||
#endif                                                                                                               // | || [O.4.2] END_CSH ||
#if (OMNI_FMT_MAX_BUF_BYTES < OMNI_FMT_BUF_BYTES_MIN_ABS)                                                            // | || [O.4.2] CLM_FLO ||
#error "O.4 OMNI_FMT_MAX_BUF_BYTES below O.3 floor (16)"                                                             // | || [O.4.2] ERR_FLO ||
#endif                                                                                                               // | || [O.4.2] END_CFL ||
#if (OMNI_FMT_MAX_BUF_BYTES > OMNI_FMT_BUF_BYTES_MAX_ABS)                                                            // | || [O.4.2] CLM_FHI ||
#error "O.4 OMNI_FMT_MAX_BUF_BYTES exceeded O.3 ceiling (65535)"                                                     // | || [O.4.2] ERR_FHI ||
#endif                                                                                                               // | || [O.4.2] END_CFH ||
// || | ---[ O.4.3: Twin-Rail Enums, Comparator, 8B/20B Fixed PODs, Fmt Handle & Provenance Helpers ]-----------------  | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Orthogonal 2-bit provenance bitmask (FALLBACK=0, CONFIG=1, DATA=2, CONFIG_DATA=3). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_algo_fmt_source OMNI_ENUM_U32 {                                                                // | || [O.4.3] SRC_ENM ||
  OMNI_ALGO_FMT_SRC_FALLBACK = 0,    /**< Pure O.4.2 survival fallback (0:AWAIT). */                                 // | || [O.4.3] SRC_FLB ||
  OMNI_ALGO_FMT_SRC_CONFIG = 1,      /**< Config bit: header/-D or config/ (0:AWAIT). */                             // | || [O.4.3] SRC_CFG ||
  OMNI_ALGO_FMT_SRC_DATA = 2,        /**< Data bit: caller or data/abi/ payload. */                                  // | || [O.4.3] SRC_DAT ||
  OMNI_ALGO_FMT_SRC_CONFIG_DATA = 3  /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                 // | || [O.4.3] SRC_CFD ||
} omnicode_algo_fmt_source_t;                                                                                        // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI status for Floor 2F Leaf 2 search/sort, PRNG & fmt_buf (+1/0/-1/-2). */                    // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_algo_fmt_status {                                                                              // | || [O.4.3] ST_ENUM ||
  OMNI_ALGO_FMT_PROCEED = 1,   /**< +1:PROCEED: search hit, sort/PRNG/fmt write & Rev 5 ok. */                       // | || [+1] PROCEED    ||
  OMNI_ALGO_FMT_AWAIT = 0,     /**< 0:AWAIT: bsearch miss, fallback or narrowed mode (0x06B3). */                    // | || [0] AWAIT       ||
  OMNI_ALGO_FMT_ROLLBACK = -1, /**< -1:ROLLBACK: sort span, fmt truncation, bad cmp or cfg. */                       // | || [-1] ROLLBACK   ||
  OMNI_ALGO_FMT_HALT = -2      /**< NULL:HALT (-2): disarmed BOUND_LOCK, void rev or Leaf 1 err. */                  // | || [NULL] HALT     ||
} omnicode_algo_fmt_status_t;                                                                                        // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_algo_fmt_cpi_signal {                                                                          // | || [O.4.3] CPI_ENM ||
  OMNI_ALGO_FMT_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Floor 2F Leaf 2 algo/fmt ground. */                      // | || [+1] CPI_CLEAR  ||
  OMNI_ALGO_FMT_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on miss/fallback/injected config. */                    // | || [0] CPI_CATCH   ||
  OMNI_ALGO_FMT_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on overflow/bad span. */                      // | || [-1] CPI_THROW  ||
  OMNI_ALGO_FMT_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed tripwire on void/BOUND_LOCK. */                     // | || [NULL] CPI_TRIP ||
} omnicode_algo_fmt_cpi_signal_t;                                                                                    // | || [O.4.3] CPI_END ||
/** @brief Context-bearing total-order comparator for bounded search & sort (<0, 0, >0). */                          // | || [O.4.3] DOC_CMP ||
typedef int (*omnicode_cmp_fn_t)(const void *a, const void *b, void *ctx);                                         // ==| || [O.4.3] CMP_FN  ||
/** @brief Stack-only 8B POD Leaf 2 algo_fmt policy card (2B align, 0 pad, #[repr(C)] ready). */                     // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_algo_fmt_cfg {                                                                               // | || [O.4.3] CFG_STR ||
  uint16_t interface_rev;  /**< Interface rev pinned to OMNI_ALGO_FMT_INTERFACE_REV=5 (0..1). */                     // | || [POD] REV       ||
  uint16_t max_sort_elems; /**< Bounded sort element ceiling [1..32768] (bytes 2..3). */                             // | || [POD] MAX_SRT   ||
  uint16_t max_fmt_bytes;  /**< Bounded fmt buffer byte ceiling [16..32768] (bytes 4..5). */                         // | || [POD] MAX_FMT   ||
  uint8_t mode_mask;       /**< Active 4-lane mode mask (0x08..0x0F, byte 6). */                                     // | || [POD] MODE_MSK  ||
  uint8_t reserved_pad;    /**< Zero-initialized ABI pad byte (must stay 0, byte 7). */                              // | || [POD] PAD_Z     ||
} omnicode_algo_fmt_cfg_t;                                                                                         // ==| || [POD] END_CFG   ||
/** @brief Stack-only 8B POD SplitMix64 deterministic PRNG state (0 pad, #[repr(C)] ready). */                       // | || [O.4.3] DOC_PRN ||
typedef struct omnicode_splitmix64 {                                                                                 // | || [O.4.3] PRN_STR ||
  uint64_t state; /**< Internal 64-bit SplitMix64 state word stepped by golden gamma (0..7). */                      // | || [POD] SM_STATE  ||
} omnicode_splitmix64_t;                                                                                           // ==| || [POD] END_PRN   ||
/** @brief Caller-owned bounded ASCII formatter handle with atomic overflow rollback. */                             // | || [O.4.3] DOC_FBF ||
typedef struct omnicode_fmt_buf {                                                                                    // | || [O.4.3] FBF_STR ||
  char *buf;                /**< Caller-owned NUL-terminated ASCII backing buffer (0 heap). */                       // | || [HDL] FB_BUF    ||
  size_t cap;               /**< Total buffer capacity in bytes including NUL [1..32768]. */                         // | || [HDL] FB_CAP    ||
  size_t len;               /**< Active written length excluding NUL (always < cap). */                              // | || [HDL] FB_LEN    ||
  uint32_t truncated_count; /**< Saturating counter of rolled-back overflow writes. */                               // | || [HDL] FB_TRUNC  ||
  uint32_t flags;           /**< State bitmask (OMNI_FMT_FLAG_INITIALIZED / TRUNCATED). */                           // | || [HDL] FB_FLAGS  ||
} omnicode_fmt_buf_t;                                                                                              // ==| || [HDL] END_FBF   ||
/** @brief Stack-only 20B POD Flight Card carrying Floor 2F Leaf 2 posture & 0x07 baton. */                          // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_algo_fmt_flight_card {                                                                       // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;  /**< Interface rev (OMNI_ALGO_FMT_INTERFACE_REV=5, bytes 0..3). */                        // | || [FC] INTF_REV   ||
  uint16_t max_sort_elems; /**< Active sort element ceiling [1..32768] (bytes 4..5). */                              // | || [FC] MAX_SRT    ||
  uint16_t max_fmt_bytes;  /**< Active fmt buffer ceiling [16..32768] (bytes 6..7). */                               // | || [FC] MAX_FMT    ||
  uint8_t mode_mask;       /**< Active 4-lane mode mask (0x08..0x0F, byte 8). */                                     // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;   /**< Required upstream arena|ring_bitset mask (0x03, byte 9). */                          // | || [FC] UP_MASK    ||
  uint8_t source;          /**< Provenance omnicode_algo_fmt_source_t (0..3, byte 10). */                            // | || [FC] SOURCE     ||
  uint8_t commit_ok;       /**< Commit latch (1=pass_on/rest, 0=refused/locked, byte 11). */                         // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;      /**< Block 4 A.1 static & upstream verdict {-2,0,+1} (byte 12). */                        // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;    /**< Block 4 A.2 golden/adversarial bench verdict (byte 13). */                           // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;       /**< Block 4 A.3 live 4-Signal Quad triad verdict (byte 14). */                           // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 forward 0x07 baton emergence verdict (byte 15). */                       // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;        /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                       // | || [FC] MACRO_CPI  ||
  int8_t micro_si;         /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                          // | || [FC] MICRO_SI   ||
  int8_t final_t4;         /**< Twin-rail composite meet(macro_cpi, micro_si) (byte 18). */                          // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;      /**< Cumulative Floor 2F baton (0x07 on commit_ok=1, byte 19). */                         // | || [FC] BATON_MSK  ||
} omnicode_algo_fmt_flight_card_t;                                                                                 // ==| || [FC] END_FC     ||
/** @brief Short internal initializer aliases (zero backslash continuations). */                                     // | || [O.4.3] DOC_INI ||
#define OMNI_AFM_DFLT_REV ((uint16_t)OMNI_ALGO_FMT_AXIOM_REV)                                                        // | || [O.4.3] D_REV   ||
#define OMNI_AFM_DFLT_SRT ((uint16_t)OMNI_ALGO_MAX_SORT_ELEMS)                                                       // | || [O.4.3] D_SRT   ||
#define OMNI_AFM_DFLT_FMT ((uint16_t)OMNI_FMT_MAX_BUF_BYTES)                                                         // | || [O.4.3] D_FMT   ||
#define OMNI_AFM_DFLT_MOD ((uint8_t)OMNI_ALGO_FMT_DEF_MODE_MASK)                                                     // | || [O.4.3] D_MOD   ||
#define OMNI_AFM_DFLT_PAD ((uint8_t)0U)                                                                              // | || [O.4.3] D_PAD   ||
#define OMNI_AFM_FB_SRT ((uint16_t)OMNI_ALGO_SORT_ELEMS_DEFAULT_ABS)                                                 // | || [O.4.3] FB_SRT  ||
#define OMNI_AFM_FB_FMT ((uint16_t)OMNI_FMT_BUF_BYTES_DEFAULT_ABS)                                                   // | || [O.4.3] FB_FMT  ||
#define OMNI_AFM_FB_MOD ((uint8_t)OMNI_ALGO_FMT_MODE_ALL)                                                            // | || [O.4.3] FB_MOD  ||
#define OMNI_AFM_DFLT_HI OMNI_AFM_DFLT_REV, OMNI_AFM_DFLT_SRT, OMNI_AFM_DFLT_FMT                                     // | || [O.4.3] D_HI    ||
#define OMNI_AFM_DFLT_LO OMNI_AFM_DFLT_MOD, OMNI_AFM_DFLT_PAD                                                        // | || [O.4.3] D_LO    ||
#define OMNI_AFM_FB_HI OMNI_AFM_DFLT_REV, OMNI_AFM_FB_SRT, OMNI_AFM_FB_FMT                                           // | || [O.4.3] FB_HI   ||
#define OMNI_AFM_FB_LO OMNI_AFM_FB_MOD, OMNI_AFM_DFLT_PAD                                                            // | || [O.4.3] FB_LO   ||
/** @brief Compiled active Leaf 2 algo_fmt policy card initializer. */                                               // | || [O.4.3] DOC_DCF ||
#define OMNI_ALGO_FMT_DEFAULT_CFG {OMNI_AFM_DFLT_HI, OMNI_AFM_DFLT_LO}                                               // | || [O.4.3] DFLT_CF ||
/** @brief Pure baseline O.3 survival fallback Leaf 2 policy card initializer. */                                    // | || [O.4.3] DOC_FCF ||
#define OMNI_ALGO_FMT_FALLBACK_CFG {OMNI_AFM_FB_HI, OMNI_AFM_FB_LO}                                                  // | || [O.4.3] FLBK_CF ||
/** @brief Return active compiled 8B Leaf 2 algo_fmt policy card. */                                                 // | || [O.4.3] DOC_GDC ||
OMNI_NODISCARD static inline omnicode_algo_fmt_cfg_t omni_algo_fmt_default_cfg(void) OMNI_NOEXCEPT {                 // | || [O.4.3] FN_GDC  ||
  const omnicode_algo_fmt_cfg_t c = OMNI_ALGO_FMT_DEFAULT_CFG;                                                       // | || [O.4.3] GDC_C   ||
  return c;                                                                                                        // ==| || [O.4.3] GDC_RET ||
}                                                                                                                    // | || [O.4.3] END_GDC ||
/** @brief Return pure O.3 baseline survival fallback 8B Leaf 2 policy card. */                                      // | || [O.4.3] DOC_GFC ||
OMNI_NODISCARD static inline omnicode_algo_fmt_cfg_t                                                                 // | || [O.4.3] RET_GFC ||
omni_algo_fmt_fallback_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [O.4.3] FN_GFC  ||
  const omnicode_algo_fmt_cfg_t c = OMNI_ALGO_FMT_FALLBACK_CFG;                                                      // | || [O.4.3] GFC_C   ||
  return c;                                                                                                        // ==| || [O.4.3] GFC_RET ||
}                                                                                                                    // | || [O.4.3] END_GFC ||
/** @brief True iff provenance tag lies within the 2-bit bitmask corridor [0..3]. */                                 // | || [O.4.3] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_algo_fmt_source_is_valid(                                                     // | || [O.4.3] FN_SV   ||
    omnicode_algo_fmt_source_t src) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_ALGO_FMT_SRC_CONFIG_DATA;                                         // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance is pure Block 2 O.4.2 survival fallback (0). */                                       // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_algo_fmt_source_is_fallback(                                                  // | || [O.4.3] FN_SF   ||
    omnicode_algo_fmt_source_t src) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] ARG_SF  ||
  return src == OMNI_ALGO_FMT_SRC_FALLBACK;                                                                        // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
/** @brief True iff provenance carries the config bit (CONFIG=1 or CONFIG_DATA=3). */                                // | || [O.4.3] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_algo_fmt_source_has_config(                                                   // | || [O.4.3] FN_SC   ||
    omnicode_algo_fmt_source_t src) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] ARG_SC  ||
  return omni_algo_fmt_source_is_valid(src)                                                                          // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_ALGO_FMT_SRC_CONFIG) != 0U);                                     // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_algo_fmt_source_has_data(                                                     // | || [O.4.3] FN_SD   ||
    omnicode_algo_fmt_source_t src) OMNI_NOEXCEPT {                                                                  // | || [O.4.3] ARG_SD  ||
  return omni_algo_fmt_source_is_valid(src)                                                                          // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_ALGO_FMT_SRC_DATA) != 0U);                                       // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
/** @brief Translate -SI status into corresponding CPI- perceptual signal. */                                        // | || [O.4.3] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_cpi_signal omni_algo_fmt_si_to_cpi(                              // | || [O.4.3] FN_S2C  ||
    enum omnicode_algo_fmt_status st) OMNI_NOEXCEPT {                                                                // | || [O.4.3] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_ALGO_FMT_PROCEED, OMNI_ALGO_FMT_CPI_CLEAR);                                               // | || [O.4.3] S2C_CLR ||
  if (st == OMNI_ALGO_FMT_AWAIT) { return OMNI_ALGO_FMT_CPI_CATCH; }                                                 // | || [O.4.3] S2C_CAT ||
  OMNI_THROW_IF(st == OMNI_ALGO_FMT_ROLLBACK, OMNI_ALGO_FMT_CPI_THROW);                                              // | || [O.4.3] S2C_THW ||
  return OMNI_ALGO_FMT_CPI_TRIP;                                                                                   // ==| || [O.4.3] S2C_TRP ||
}                                                                                                                    // | || [O.4.3] END_S2C ||
/** @brief Translate CPI- perceptual signal into monotone -SI status value. */                                       // | || [O.4.3] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_cpi_to_si(                                  // | || [O.4.3] FN_C2S  ||
    enum omnicode_algo_fmt_cpi_signal sig) OMNI_NOEXCEPT {                                                           // | || [O.4.3] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_ALGO_FMT_CPI_CLEAR, OMNI_ALGO_FMT_PROCEED);                                              // | || [O.4.3] C2S_PRD ||
  if (sig == OMNI_ALGO_FMT_CPI_CATCH) { return OMNI_ALGO_FMT_AWAIT; }                                                // | || [O.4.3] C2S_AWT ||
  OMNI_THROW_IF(sig == OMNI_ALGO_FMT_CPI_THROW, OMNI_ALGO_FMT_ROLLBACK);                                             // | || [O.4.3] C2S_RBK ||
  return OMNI_ALGO_FMT_HALT;                                                                                       // ==| || [O.4.3] C2S_HLT ||
}                                                                                                                    // | || [O.4.3] END_C2S ||
/** @brief Project ground meet onto Macro CPI- clarity rail (injected -> CATCH). */                                  // | || [O.4.3] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_cpi_signal omni_algo_fmt_macro_from_ground(                      // | || [O.4.3] FN_MFG  ||
    enum omnicode_algo_fmt_status s_ground) OMNI_NOEXCEPT {                                                          // | || [O.4.3] ARG_MFG ||
  if ((s_ground == OMNI_ALGO_FMT_PROCEED) && (OMNI_ALGO_FMT_CFG_INJECTED > 0)) {                                     // | || [O.4.3] MFG_INJ ||
    return OMNI_ALGO_FMT_CPI_CATCH;                                                                                  // | || [O.4.3] MFG_CAT ||
  }                                                                                                                  // | || [O.4.3] MFG_END ||
  return omni_algo_fmt_si_to_cpi(s_ground);                                                                        // ==| || [O.4.3] MFG_RET ||
}                                                                                                                    // | || [O.4.3] END_MFG ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Gives you bounded search, stable and worst-case fast sorting, deterministic random     : || [O.5] HUMAN     ||
// ||   :   numbers, and safe ASCII formatting that rolls back cleanly instead of writing partial text on overflow.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pins Rev 5, sort [1..32768], fmt [16..32768], SplitMix64 constants,     : || [O.5] ENGINE    ||
// ||   :   8B cfg/prng PODs, caller-owned fmt_buf handle, 20B Flight Card & capstone baton 0x04 -> 0x07 ahead of B3.   : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 2 algo/fmt bounds, SplitMix64 constants & 0x07 baton locked; yielding cleanly to Block 3 operations.     : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Search/Sort, SplitMix64 & Atomic Fmt      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Search & O(1)-Stack Sort | [B.2] SplitMix64 | [B.3] Atomic Fmt & Policy | [B.4] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Algo/Fmt Pipeline Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 MAP ]-----------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Pure inline C99..C23 / C++11..23 search/sort, SplitMix64 & atomic fmt (0 heap, 0 libc).   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Search & Sort  : omni_bsearch_slice, omni_insertion_sort_slice & iterative heapsort_slice.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> SplitMix64 PRNG: omni_splitmix64_seed, next_u64 & bounded rejection-sampled next_range.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Atomic Fmt/Cfg : fmt_buf init/reset/put_{char,slice,cstr,u64,i64,hex32,hex64,pad} + T4 cfg.  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY/Gate  : Plain-English & systems summary + @body_contract yielding to Block 4.       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Bounded Binary Search, Insertion Sort & Iterative O(1)-Stack Heapsort | Z=0 SEARCH_SORT ]-----+ || [B.1] SORT      ||
// || | DOC: WHAT - Implements O(log n) binary search, stable insertion sort & O(1)-stack iterative heapsort.           | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates libc qsort/bsearch stack recursion & worst-case O(n^2) quicksort attacks on bare metal.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Uses byte-wise swaps & overflow-checked stride math over [1..32768] caller-owned contiguous slices. | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Byte-Swap Helper, Bounded Binary Search, Insertion Sort & Iterative Heapsort ]--------------------- | || [B.1.1] SORT_FN ||
/** @brief Internal O(1)-stack 16B-chunked element swap (safe across arbitrary alignment). */                        // | || [B.1.1] DOC_SWP ||
static inline void omni_algo_swap_bytes_(                                                                            // | || [B.1.1] FN_SWP1 ||
    uint8_t *pa, uint8_t *pb, size_t elem_size) OMNI_NOEXCEPT {                                                      // | || [B.1.1] FN_SWP2 ||
  uint8_t chunk[OMNI_ALGO_SWAP_CHUNK_BYTES];                                                                         // | || [B.1.1] SWP_CHK ||
  size_t off = OMNI_ALGO_ZERO_SZ;                                                                                    // | || [B.1.1] SWP_OFF ||
  if (pa == pb) { return; }                                                                                          // | || [B.1.1] SWP_EQ  ||
  while ((elem_size - off) >= OMNI_ALGO_SWAP_CHUNK_BYTES) {                                                          // | || [B.1.1] SWP_LP1 ||
    if ((omni_memcpy_bytes(chunk, pa + off, OMNI_ALGO_SWAP_CHUNK_BYTES) != OMNI_BYTES_PROCEED)                       // | || [B.1.1] SWP_C1  ||
        || (omni_memcpy_bytes(pa + off, pb + off, OMNI_ALGO_SWAP_CHUNK_BYTES)                                        // | || [B.1.1] SWP_C2A ||
            != OMNI_BYTES_PROCEED)                                                                                   // | || [B.1.1] SWP_C2B ||
        || (omni_memcpy_bytes(pb + off, chunk, OMNI_ALGO_SWAP_CHUNK_BYTES) != OMNI_BYTES_PROCEED)) {                 // | || [B.1.1] SWP_C3  ||
      return;                                                                                                        // | || [B.1.1] SWP_RT  ||
    }                                                                                                                // | || [B.1.1] SWP_EC  ||
    off += OMNI_ALGO_SWAP_CHUNK_BYTES;                                                                               // | || [B.1.1] SWP_ADV ||
  }                                                                                                                  // | || [B.1.1] SWP_EN1 ||
  for (; off < elem_size; ++off) {                                                                                   // | || [B.1.1] SWP_LP  ||
    const uint8_t tmp = pa[off];                                                                                     // | || [B.1.1] SWP_T   ||
    pa[off] = pb[off];                                                                                               // | || [B.1.1] SWP_A   ||
    pb[off] = tmp;                                                                                                   // | || [B.1.1] SWP_B   ||
  }                                                                                                                  // | || [B.1.1] SWP_EN  ||
}                                                                                                                    // | || [B.1.1] END_SWP ||
/** @brief Bounded binary search on sorted slice (+1 hit + *out_idx, 0 miss, -1 bad args/span). */                   // | || [B.1.1] DOC_BS  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_bsearch_slice(                                       // | || [B.1.1] FN_BS1  ||
    const void *base, size_t count, size_t elem_size,                                                                // | || [B.1.1] FN_BS2  ||
    const void *key, omnicode_cmp_fn_t cmp, void *ctx,                                                               // | || [B.1.1] FN_BS3  ||
    size_t *OMNI_RESTRICT out_idx) OMNI_NOEXCEPT {                                                                   // | || [B.1.1] FN_BS4  ||
  const uint8_t *bytes = (const uint8_t *)base;                                                                      // | || [B.1.1] BS_BYT  ||
  size_t total_bytes = OMNI_ALGO_ZERO_SZ;                                                                            // | || [B.1.1] BS_TOT  ||
  size_t lo = OMNI_ALGO_ZERO_SZ;                                                                                     // | || [B.1.1] BS_LO   ||
  size_t hi = count;                                                                                                 // | || [B.1.1] BS_HI   ||
  OMNI_THROW_IF((key == OMNI_NULL) || (cmp == OMNI_NULL) || (out_idx == OMNI_NULL)                                   // | || [B.1.1] BS_NUL  ||
                    || (elem_size == OMNI_ALGO_ZERO_SZ)                                                              // | || [B.1.1] BS_ESZ  ||
                    || (count > (size_t)OMNI_ALGO_SORT_ELEMS_MAX_ABS),                                               // | || [B.1.1] BS_MAX  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] BS_RB1  ||
  if (count == OMNI_ALGO_ZERO_SZ) { return OMNI_ALGO_FMT_AWAIT; }                                                    // | || [B.1.1] BS_EMP  ||
  OMNI_THROW_IF((base == OMNI_NULL)                                                                                  // | || [B.1.1] BS_BAS  ||
                    || (omni_mul_size_checked(count, elem_size, &total_bytes) != OMNI_BITS_PROCEED),                 // | || [B.1.1] BS_MUL  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] BS_RB2  ||
  while (lo < hi) {                                                                                                  // | || [B.1.1] BS_LP   ||
    const size_t mid = lo + ((hi - lo) >> OMNI_ALGO_ONE_SZ);                                                         // | || [B.1.1] BS_MID  ||
    const int rel = cmp(bytes + (mid * elem_size), key, ctx);                                                        // | || [B.1.1] BS_CMP  ||
    if (rel == 0) {                                                                                                  // | || [B.1.1] BS_HIT  ||
      *out_idx = mid;                                                                                                // | || [B.1.1] BS_WR   ||
      return OMNI_ALGO_FMT_PROCEED;                                                                                  // | || [B.1.1] BS_OK   ||
    }                                                                                                                // | || [B.1.1] BS_EH   ||
    if (rel < 0) {                                                                                                   // | || [B.1.1] BS_LT   ||
      lo = mid + OMNI_ALGO_ONE_SZ;                                                                                   // | || [B.1.1] BS_LUP  ||
    } else {                                                                                                         // | || [B.1.1] BS_GT   ||
      hi = mid;                                                                                                      // | || [B.1.1] BS_HUP  ||
    }                                                                                                                // | || [B.1.1] BS_EL   ||
  }                                                                                                                  // | || [B.1.1] BS_ELP  ||
  return OMNI_ALGO_FMT_AWAIT;                                                                                      // ==| || [B.1.1] BS_MIS  ||
}                                                                                                                    // | || [B.1.1] END_BS  ||
/** @brief Lower bound on sorted slice: writes first idx in [0..count] where base[idx] >= key. */                    // | || [B.1.1] DOC_LB  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_lower_bound_slice(                                   // | || [B.1.1] FN_LB1  ||
    const void *key, const void *base, size_t count, size_t elem_size,                                               // | || [B.1.1] FN_LB2  ||
    omnicode_cmp_fn_t cmp, void *ctx, size_t *OMNI_RESTRICT out_idx) OMNI_NOEXCEPT {                                 // | || [B.1.1] FN_LB3  ||
  const uint8_t *bytes = (const uint8_t *)base;                                                                      // | || [B.1.1] LB_BYT  ||
  size_t total_bytes = OMNI_ALGO_ZERO_SZ;                                                                            // | || [B.1.1] LB_TOT  ||
  size_t lo = OMNI_ALGO_ZERO_SZ;                                                                                     // | || [B.1.1] LB_LO   ||
  size_t hi = count;                                                                                                 // | || [B.1.1] LB_HI   ||
  OMNI_THROW_IF((key == OMNI_NULL) || (cmp == OMNI_NULL) || (out_idx == OMNI_NULL)                                   // | || [B.1.1] LB_NUL  ||
                    || (elem_size == OMNI_ALGO_ZERO_SZ)                                                              // | || [B.1.1] LB_ESZ  ||
                    || (count > (size_t)OMNI_ALGO_SORT_ELEMS_MAX_ABS),                                               // | || [B.1.1] LB_MAX  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] LB_RB1  ||
  if (count == OMNI_ALGO_ZERO_SZ) {                                                                                  // | || [B.1.1] LB_EMP  ||
    *out_idx = OMNI_ALGO_ZERO_SZ;                                                                                    // | || [B.1.1] LB_Z0   ||
    return OMNI_ALGO_FMT_PROCEED;                                                                                    // | || [B.1.1] LB_ZOK  ||
  }                                                                                                                  // | || [B.1.1] LB_EEM  ||
  OMNI_THROW_IF((base == OMNI_NULL)                                                                                  // | || [B.1.1] LB_BAS  ||
                    || (omni_mul_size_checked(count, elem_size, &total_bytes) != OMNI_BITS_PROCEED),                 // | || [B.1.1] LB_MUL  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] LB_RB2  ||
  while (lo < hi) {                                                                                                  // | || [B.1.1] LB_LP   ||
    const size_t mid = lo + ((hi - lo) >> OMNI_ALGO_ONE_SZ);                                                         // | || [B.1.1] LB_MID  ||
    if (cmp(bytes + (mid * elem_size), key, ctx) < 0) {                                                              // | || [B.1.1] LB_LT   ||
      lo = mid + OMNI_ALGO_ONE_SZ;                                                                                   // | || [B.1.1] LB_LUP  ||
    } else {                                                                                                         // | || [B.1.1] LB_GE   ||
      hi = mid;                                                                                                      // | || [B.1.1] LB_HUP  ||
    }                                                                                                                // | || [B.1.1] LB_EL   ||
  }                                                                                                                  // | || [B.1.1] LB_ELP  ||
  *out_idx = lo;                                                                                                     // | || [B.1.1] LB_WR   ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.1.1] LB_OK   ||
}                                                                                                                    // | || [B.1.1] END_LB  ||
/** @brief Upper bound on sorted slice: writes first idx in [0..count] where base[idx] > key. */                     // | || [B.1.1] DOC_UB  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_upper_bound_slice(                                   // | || [B.1.1] FN_UB1  ||
    const void *key, const void *base, size_t count, size_t elem_size,                                               // | || [B.1.1] FN_UB2  ||
    omnicode_cmp_fn_t cmp, void *ctx, size_t *OMNI_RESTRICT out_idx) OMNI_NOEXCEPT {                                 // | || [B.1.1] FN_UB3  ||
  const uint8_t *bytes = (const uint8_t *)base;                                                                      // | || [B.1.1] UB_BYT  ||
  size_t total_bytes = OMNI_ALGO_ZERO_SZ;                                                                            // | || [B.1.1] UB_TOT  ||
  size_t lo = OMNI_ALGO_ZERO_SZ;                                                                                     // | || [B.1.1] UB_LO   ||
  size_t hi = count;                                                                                                 // | || [B.1.1] UB_HI   ||
  OMNI_THROW_IF((key == OMNI_NULL) || (cmp == OMNI_NULL) || (out_idx == OMNI_NULL)                                   // | || [B.1.1] UB_NUL  ||
                    || (elem_size == OMNI_ALGO_ZERO_SZ)                                                              // | || [B.1.1] UB_ESZ  ||
                    || (count > (size_t)OMNI_ALGO_SORT_ELEMS_MAX_ABS),                                               // | || [B.1.1] UB_MAX  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] UB_RB1  ||
  if (count == OMNI_ALGO_ZERO_SZ) {                                                                                  // | || [B.1.1] UB_EMP  ||
    *out_idx = OMNI_ALGO_ZERO_SZ;                                                                                    // | || [B.1.1] UB_Z0   ||
    return OMNI_ALGO_FMT_PROCEED;                                                                                    // | || [B.1.1] UB_ZOK  ||
  }                                                                                                                  // | || [B.1.1] UB_EEM  ||
  OMNI_THROW_IF((base == OMNI_NULL)                                                                                  // | || [B.1.1] UB_BAS  ||
                    || (omni_mul_size_checked(count, elem_size, &total_bytes) != OMNI_BITS_PROCEED),                 // | || [B.1.1] UB_MUL  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] UB_RB2  ||
  while (lo < hi) {                                                                                                  // | || [B.1.1] UB_LP   ||
    const size_t mid = lo + ((hi - lo) >> OMNI_ALGO_ONE_SZ);                                                         // | || [B.1.1] UB_MID  ||
    if (cmp(bytes + (mid * elem_size), key, ctx) <= 0) {                                                             // | || [B.1.1] UB_LE   ||
      lo = mid + OMNI_ALGO_ONE_SZ;                                                                                   // | || [B.1.1] UB_LUP  ||
    } else {                                                                                                         // | || [B.1.1] UB_GT   ||
      hi = mid;                                                                                                      // | || [B.1.1] UB_HUP  ||
    }                                                                                                                // | || [B.1.1] UB_EL   ||
  }                                                                                                                  // | || [B.1.1] UB_ELP  ||
  *out_idx = lo;                                                                                                     // | || [B.1.1] UB_WR   ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.1.1] UB_OK   ||
}                                                                                                                    // | || [B.1.1] END_UB  ||
/** @brief Linear non-decreasing order check over bounded slice (writes *out_sorted). */                             // | || [B.1.1] DOC_SO  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_is_sorted_slice(                                     // | || [B.1.1] FN_SO1  ||
    const void *base, size_t count, size_t elem_size,                                                                // | || [B.1.1] FN_SO2  ||
    omnicode_cmp_fn_t cmp, void *ctx, bool *OMNI_RESTRICT out_sorted) OMNI_NOEXCEPT {                                // | || [B.1.1] FN_SO3  ||
  const uint8_t *bytes = (const uint8_t *)base;                                                                      // | || [B.1.1] SO_BYT  ||
  size_t total_bytes = OMNI_ALGO_ZERO_SZ;                                                                            // | || [B.1.1] SO_TOT  ||
  size_t i = OMNI_ALGO_ZERO_SZ;                                                                                      // | || [B.1.1] SO_I    ||
  OMNI_THROW_IF((cmp == OMNI_NULL) || (out_sorted == OMNI_NULL) || (elem_size == OMNI_ALGO_ZERO_SZ)                  // | || [B.1.1] SO_BAD  ||
                    || (count > (size_t)OMNI_ALGO_SORT_ELEMS_MAX_ABS),                                               // | || [B.1.1] SO_MAX  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] SO_RB1  ||
  if (count <= OMNI_ALGO_ONE_SZ) {                                                                                   // | || [B.1.1] SO_TRV  ||
    OMNI_THROW_IF((count == OMNI_ALGO_ONE_SZ) && (base == OMNI_NULL), OMNI_ALGO_FMT_ROLLBACK);                       // | || [B.1.1] SO_TNU  ||
    *out_sorted = true;                                                                                              // | || [B.1.1] SO_TTR  ||
    return OMNI_ALGO_FMT_PROCEED;                                                                                    // | || [B.1.1] SO_TOK  ||
  }                                                                                                                  // | || [B.1.1] SO_ETV  ||
  OMNI_THROW_IF((base == OMNI_NULL)                                                                                  // | || [B.1.1] SO_BAS  ||
                    || (omni_mul_size_checked(count, elem_size, &total_bytes) != OMNI_BITS_PROCEED),                 // | || [B.1.1] SO_MUL  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] SO_RB2  ||
  for (i = OMNI_ALGO_ONE_SZ; i < count; ++i) {                                                                       // | || [B.1.1] SO_LP   ||
    if (cmp(bytes + ((i - OMNI_ALGO_ONE_SZ) * elem_size), bytes + (i * elem_size), ctx) > 0) {                       // | || [B.1.1] SO_INV  ||
      *out_sorted = false;                                                                                           // | || [B.1.1] SO_FL   ||
      return OMNI_ALGO_FMT_PROCEED;                                                                                  // | || [B.1.1] SO_FOK  ||
    }                                                                                                                // | || [B.1.1] SO_EIV  ||
  }                                                                                                                  // | || [B.1.1] SO_ELP  ||
  *out_sorted = true;                                                                                                // | || [B.1.1] SO_TR   ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.1.1] SO_OK   ||
}                                                                                                                    // | || [B.1.1] END_SO  ||
/** @brief Stable in-place O(1)-stack insertion sort over a bounded contiguous slice. */                             // | || [B.1.1] DOC_IS  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_insertion_sort_slice(                                // | || [B.1.1] FN_IS1  ||
    void *base, size_t count, size_t elem_size,                                                                      // | || [B.1.1] FN_IS2  ||
    omnicode_cmp_fn_t cmp, void *ctx) OMNI_NOEXCEPT {                                                                // | || [B.1.1] FN_IS3  ||
  uint8_t *bytes = (uint8_t *)base;                                                                                  // | || [B.1.1] IS_BYT  ||
  size_t total_bytes = OMNI_ALGO_ZERO_SZ;                                                                            // | || [B.1.1] IS_TOT  ||
  size_t i = OMNI_ALGO_ZERO_SZ;                                                                                      // | || [B.1.1] IS_I    ||
  OMNI_THROW_IF((cmp == OMNI_NULL) || (elem_size == OMNI_ALGO_ZERO_SZ)                                               // | || [B.1.1] IS_BAD  ||
                    || (count > (size_t)OMNI_ALGO_SORT_ELEMS_MAX_ABS),                                               // | || [B.1.1] IS_MAX  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] IS_RB1  ||
  if (count <= OMNI_ALGO_ONE_SZ) {                                                                                   // | || [B.1.1] IS_TRV  ||
    OMNI_THROW_IF((count == OMNI_ALGO_ONE_SZ) && (base == OMNI_NULL), OMNI_ALGO_FMT_ROLLBACK);                       // | || [B.1.1] IS_TNU  ||
    return OMNI_ALGO_FMT_PROCEED;                                                                                    // | || [B.1.1] IS_TOK  ||
  }                                                                                                                  // | || [B.1.1] IS_ETV  ||
  OMNI_THROW_IF((base == OMNI_NULL)                                                                                  // | || [B.1.1] IS_BAS  ||
                    || (omni_mul_size_checked(count, elem_size, &total_bytes) != OMNI_BITS_PROCEED),                 // | || [B.1.1] IS_MUL  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] IS_RB2  ||
  for (i = OMNI_ALGO_ONE_SZ; i < count; ++i) {                                                                       // | || [B.1.1] IS_OUT  ||
    size_t j = i;                                                                                                    // | || [B.1.1] IS_J    ||
    while (j > OMNI_ALGO_ZERO_SZ) {                                                                                  // | || [B.1.1] IS_IN   ||
      uint8_t *prev = bytes + ((j - OMNI_ALGO_ONE_SZ) * elem_size);                                                  // | || [B.1.1] IS_PRV  ||
      uint8_t *curr = bytes + (j * elem_size);                                                                       // | || [B.1.1] IS_CUR  ||
      if (cmp(prev, curr, ctx) <= 0) { break; }                                                                      // | || [B.1.1] IS_ORD  ||
      omni_algo_swap_bytes_(prev, curr, elem_size);                                                                  // | || [B.1.1] IS_SWP  ||
      --j;                                                                                                           // | || [B.1.1] IS_DEC  ||
    }                                                                                                                // | || [B.1.1] IS_EIN  ||
  }                                                                                                                  // | || [B.1.1] IS_EOU  ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.1.1] IS_OK   ||
}                                                                                                                    // | || [B.1.1] END_IS  ||
/** @brief Internal iterative max-heap sift-down (O(1) stack, zero recursion). */                                    // | || [B.1.1] DOC_SF  ||
static inline void omni_heapsort_sift_down_(                                                                         // | || [B.1.1] FN_SF1  ||
    uint8_t *bytes, size_t root, size_t end, size_t elem_size,                                                       // | || [B.1.1] FN_SF2  ||
    omnicode_cmp_fn_t cmp, void *ctx) OMNI_NOEXCEPT {                                                                // | || [B.1.1] FN_SF3  ||
  size_t cur = root;                                                                                                 // | || [B.1.1] SF_CUR  ||
  while (((cur * OMNI_ALGO_TWO_SZ) + OMNI_ALGO_ONE_SZ) < end) {                                                      // | || [B.1.1] SF_LP   ||
    const size_t left = (cur * OMNI_ALGO_TWO_SZ) + OMNI_ALGO_ONE_SZ;                                                 // | || [B.1.1] SF_LFT  ||
    const size_t right = left + OMNI_ALGO_ONE_SZ;                                                                    // | || [B.1.1] SF_RGT  ||
    size_t best = cur;                                                                                               // | || [B.1.1] SF_BST  ||
    if (cmp(bytes + (best * elem_size), bytes + (left * elem_size), ctx) < 0) { best = left; }                       // | || [B.1.1] SF_CL   ||
    if ((right < end) && (cmp(bytes + (best * elem_size), bytes + (right * elem_size), ctx) < 0)) {                  // | || [B.1.1] SF_CR1  ||
      best = right;                                                                                                  // | || [B.1.1] SF_CR2  ||
    }                                                                                                                // | || [B.1.1] SF_CR3  ||
    if (best == cur) { break; }                                                                                      // | || [B.1.1] SF_BRK  ||
    omni_algo_swap_bytes_(bytes + (cur * elem_size), bytes + (best * elem_size), elem_size);                         // | || [B.1.1] SF_SWP  ||
    cur = best;                                                                                                      // | || [B.1.1] SF_ADV  ||
  }                                                                                                                  // | || [B.1.1] SF_ELP  ||
}                                                                                                                    // | || [B.1.1] END_SF  ||
/** @brief Iterative O(n log n) worst-case, O(1)-stack heapsort over bounded contiguous slice. */                    // | || [B.1.1] DOC_HS  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_heapsort_slice(                                      // | || [B.1.1] FN_HS1  ||
    void *base, size_t count, size_t elem_size,                                                                      // | || [B.1.1] FN_HS2  ||
    omnicode_cmp_fn_t cmp, void *ctx) OMNI_NOEXCEPT {                                                                // | || [B.1.1] FN_HS3  ||
  uint8_t *bytes = (uint8_t *)base;                                                                                  // | || [B.1.1] HS_BYT  ||
  size_t total_bytes = OMNI_ALGO_ZERO_SZ;                                                                            // | || [B.1.1] HS_TOT  ||
  size_t idx = OMNI_ALGO_ZERO_SZ;                                                                                    // | || [B.1.1] HS_IDX  ||
  OMNI_THROW_IF((cmp == OMNI_NULL) || (elem_size == OMNI_ALGO_ZERO_SZ)                                               // | || [B.1.1] HS_BAD  ||
                    || (count > (size_t)OMNI_ALGO_SORT_ELEMS_MAX_ABS),                                               // | || [B.1.1] HS_MAX  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] HS_RB1  ||
  if (count <= OMNI_ALGO_ONE_SZ) {                                                                                   // | || [B.1.1] HS_TRV  ||
    OMNI_THROW_IF((count == OMNI_ALGO_ONE_SZ) && (base == OMNI_NULL), OMNI_ALGO_FMT_ROLLBACK);                       // | || [B.1.1] HS_TNU  ||
    return OMNI_ALGO_FMT_PROCEED;                                                                                    // | || [B.1.1] HS_TOK  ||
  }                                                                                                                  // | || [B.1.1] HS_ETV  ||
  OMNI_THROW_IF((base == OMNI_NULL)                                                                                  // | || [B.1.1] HS_BAS  ||
                    || (omni_mul_size_checked(count, elem_size, &total_bytes) != OMNI_BITS_PROCEED),                 // | || [B.1.1] HS_MUL  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.1.1] HS_RB2  ||
  idx = count >> OMNI_ALGO_ONE_SZ;                                                                                   // | || [B.1.1] HS_BLD  ||
  while (idx > OMNI_ALGO_ZERO_SZ) {                                                                                  // | || [B.1.1] HS_BLP  ||
    --idx;                                                                                                           // | || [B.1.1] HS_BDC  ||
    omni_heapsort_sift_down_(bytes, idx, count, elem_size, cmp, ctx);                                                // | || [B.1.1] HS_BSF  ||
  }                                                                                                                  // | || [B.1.1] HS_EBL  ||
  idx = count - OMNI_ALGO_ONE_SZ;                                                                                    // | || [B.1.1] HS_EXT  ||
  while (idx > OMNI_ALGO_ZERO_SZ) {                                                                                  // | || [B.1.1] HS_ELP  ||
    omni_algo_swap_bytes_(bytes, bytes + (idx * elem_size), elem_size);                                              // | || [B.1.1] HS_ESW  ||
    omni_heapsort_sift_down_(bytes, OMNI_ALGO_ZERO_SZ, idx, elem_size, cmp, ctx);                                    // | || [B.1.1] HS_ESF  ||
    --idx;                                                                                                           // | || [B.1.1] HS_EDC  ||
  }                                                                                                                  // | || [B.1.1] HS_EEX  ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.1.1] HS_OK   ||
}                                                                                                                    // | || [B.1.1] END_HS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> SplitMix64 Deterministic PRNG & Bounded Range Sampler | Z=0 PRNG ]--------------------------+ || [B.2] PRNG      ||
// || | DOC: WHAT - Implements SplitMix64 seed, next_u64 & bounded unbiased range draw [0..bound-1].                    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Supplies deterministic non-crypto PRNG streams for fuzzing, simulation & hashing without libc rand. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Steps 64-bit state by golden gamma, mixes with Stafford 13 constants & caps range retries at 64.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: SplitMix64 Seed, Next U64 & Bounded Rejection-Sampled Range ]-------------------------------------- | || [B.2.1] PRNG_FN ||
/** @brief Seed an 8B SplitMix64 state POD with an explicit 64-bit seed. */                                          // | || [B.2.1] DOC_SD  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_splitmix64_seed(                                     // | || [B.2.1] FN_SD   ||
    omnicode_splitmix64_t *prng, uint64_t seed) OMNI_NOEXCEPT {                                                      // | || [B.2.1] ARG_SD  ||
  OMNI_THROW_IF(prng == OMNI_NULL, OMNI_ALGO_FMT_ROLLBACK);                                                          // | || [B.2.1] SD_NUL  ||
  prng->state = seed;                                                                                                // | || [B.2.1] SD_SET  ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.2.1] SD_OK   ||
}                                                                                                                    // | || [B.2.1] END_SD  ||
/** @brief Advance SplitMix64 state by golden gamma and emit next deterministic uint64_t. */                         // | || [B.2.1] DOC_NX  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_splitmix64_next_u64(                                 // | || [B.2.1] FN_NX   ||
    omnicode_splitmix64_t *prng, uint64_t *OMNI_RESTRICT out_val) OMNI_NOEXCEPT {                                    // | || [B.2.1] ARG_NX  ||
  uint64_t z = OMNI_ALGO_ZERO_U64;                                                                                   // | || [B.2.1] NX_Z    ||
  OMNI_THROW_IF((prng == OMNI_NULL) || (out_val == OMNI_NULL), OMNI_ALGO_FMT_ROLLBACK);                              // | || [B.2.1] NX_NUL  ||
  prng->state += OMNI_SPLITMIX64_GAMMA;                                                                              // | || [B.2.1] NX_ADD  ||
  z = prng->state;                                                                                                   // | || [B.2.1] NX_LD   ||
  z = (z ^ (z >> OMNI_SPLITMIX64_SHIFT1)) * OMNI_SPLITMIX64_MUL1;                                                    // | || [B.2.1] NX_M1   ||
  z = (z ^ (z >> OMNI_SPLITMIX64_SHIFT2)) * OMNI_SPLITMIX64_MUL2;                                                    // | || [B.2.1] NX_M2   ||
  *out_val = z ^ (z >> OMNI_SPLITMIX64_SHIFT3);                                                                      // | || [B.2.1] NX_OUT  ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.2.1] NX_OK   ||
}                                                                                                                    // | || [B.2.1] END_NX  ||
/** @brief Draw bounded integer in [0, bound) via bounded rejection sampling (rejects bound==0). */                  // | || [B.2.1] DOC_RG  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_splitmix64_next_range(                               // | || [B.2.1] FN_RG1  ||
    omnicode_splitmix64_t *prng, uint64_t bound,                                                                     // | || [B.2.1] FN_RG2  ||
    uint64_t *OMNI_RESTRICT out_val) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_RG3  ||
  uint64_t threshold = OMNI_ALGO_ZERO_U64;                                                                           // | || [B.2.1] RG_THR  ||
  uint64_t sample = OMNI_ALGO_ZERO_U64;                                                                              // | || [B.2.1] RG_SMP  ||
  uint32_t attempt = OMNI_ALGO_ZERO_U32;                                                                             // | || [B.2.1] RG_ATT  ||
  OMNI_THROW_IF((prng == OMNI_NULL) || (out_val == OMNI_NULL) || (bound == OMNI_ALGO_ZERO_U64),                      // | || [B.2.1] RG_BAD  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.2.1] RG_RBK  ||
  if (bound == OMNI_ALGO_ONE_U64) {                                                                                  // | || [B.2.1] RG_ONE  ||
    if (omni_splitmix64_next_u64(prng, &sample) != OMNI_ALGO_FMT_PROCEED) {                                          // | || [B.2.1] RG_O1   ||
      return OMNI_ALGO_FMT_ROLLBACK;                                                                                 // | || [B.2.1] RG_O1B  ||
    }                                                                                                                // | || [B.2.1] RG_O1E  ||
    *out_val = OMNI_ALGO_ZERO_U64;                                                                                   // | || [B.2.1] RG_O2   ||
    return OMNI_ALGO_FMT_PROCEED;                                                                                    // | || [B.2.1] RG_O3   ||
  }                                                                                                                  // | || [B.2.1] RG_EO   ||
  threshold = (OMNI_ALGO_ZERO_U64 - bound) % bound;                                                                  // | || [B.2.1] RG_THS  ||
  for (attempt = OMNI_ALGO_ZERO_U32; attempt < OMNI_SPLITMIX64_MAX_RETRIES; ++attempt) {                             // | || [B.2.1] RG_LP   ||
    if (omni_splitmix64_next_u64(prng, &sample) != OMNI_ALGO_FMT_PROCEED) {                                          // | || [B.2.1] RG_DRW  ||
      return OMNI_ALGO_FMT_ROLLBACK;                                                                                 // | || [B.2.1] RG_DRB  ||
    }                                                                                                                // | || [B.2.1] RG_DRE  ||
    if (sample >= threshold) {                                                                                       // | || [B.2.1] RG_HIT  ||
      *out_val = sample % bound;                                                                                     // | || [B.2.1] RG_OUT  ||
      return OMNI_ALGO_FMT_PROCEED;                                                                                  // | || [B.2.1] RG_OK   ||
    }                                                                                                                // | || [B.2.1] RG_EH   ||
  }                                                                                                                  // | || [B.2.1] RG_ELP  ||
  *out_val = sample % bound;                                                                                         // | || [B.2.1] RG_FLB  ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.2.1] RG_FOK  ||
}                                                                                                                    // | || [B.2.1] END_RG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Atomic-Rollback ASCII Formatter & T4 Policy Resolver | Z=0 FMT_POLICY ]-----------------------+ || [B.3] FMT_POL   ||
// || | DOC: WHAT - Implements atomic-rollback fmt_buf (char/slice/cstr/u64/i64/hex/pad) & Leaf 2 T4 cfg resolver.      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees NUL-terminated outputs with zero partial-write corruption and fail-closed policy cards.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 mounts fmt_buf over Floor 0 prelude/bytes.h; B.3.2 mounts t4_meet/validate/resolve_cfg.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Caller-Owned Atomic-Rollback ASCII Formatter Operations ]------------------------------------------ | || [B.3.1] FMT_FN  ||
/** @brief Internal coherence check for an initialized omnicode_fmt_buf_t handle. */                                 // | || [B.3.1] DOC_COH ||
OMNI_NODISCARD static inline bool omni_fmt_buf_is_coherent_(                                                         // | || [B.3.1] FN_COH  ||
    const omnicode_fmt_buf_t *fb) OMNI_NOEXCEPT {                                                                    // | || [B.3.1] ARG_COH ||
  return (fb != OMNI_NULL) && (fb->buf != OMNI_NULL) && (fb->cap >= OMNI_ALGO_ONE_SZ)                                // | || [B.3.1] COH_1   ||
      && (fb->cap <= (size_t)OMNI_FMT_BUF_BYTES_MAX_ABS) && (fb->len < fb->cap)                                      // | || [B.3.1] COH_2   ||
      && ((fb->flags & OMNI_FMT_FLAG_INITIALIZED) != OMNI_ALGO_ZERO_U32);                                          // ==| || [B.3.1] COH_3   ||
}                                                                                                                    // | || [B.3.1] END_COH ||
/** @brief Internal overflow handler: restores prior len & NUL, bumps truncated_count. */                            // | || [B.3.1] DOC_TRN ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_buf_record_trunc_(                               // | || [B.3.1] FN_TRN  ||
    omnicode_fmt_buf_t *fb, size_t prior_len) OMNI_NOEXCEPT {                                                        // | || [B.3.1] ARG_TRN ||
  fb->len = prior_len;                                                                                               // | || [B.3.1] TRN_LEN ||
  fb->buf[prior_len] = OMNI_FMT_NUL_CHAR;                                                                            // | || [B.3.1] TRN_NUL ||
  if (fb->truncated_count < OMNI_ALGO_MAX_U32) { ++fb->truncated_count; }                                            // | || [B.3.1] TRN_INC ||
  fb->flags |= OMNI_FMT_FLAG_TRUNCATED;                                                                              // | || [B.3.1] TRN_FLG ||
  return OMNI_ALGO_FMT_ROLLBACK;                                                                                   // ==| || [B.3.1] TRN_RET ||
}                                                                                                                    // | || [B.3.1] END_TRN ||
/** @brief Initialize caller-owned NUL-terminated ASCII formatter handle (cap [1..32768]). */                        // | || [B.3.1] DOC_INI ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_buf_init(                                        // | || [B.3.1] FN_INI  ||
    omnicode_fmt_buf_t *fb, char *backing, size_t cap) OMNI_NOEXCEPT {                                               // | || [B.3.1] ARG_INI ||
  OMNI_THROW_IF((fb == OMNI_NULL) || (backing == OMNI_NULL) || (cap < OMNI_ALGO_ONE_SZ)                              // | || [B.3.1] INI_BAD ||
                    || (cap > (size_t)OMNI_FMT_BUF_BYTES_MAX_ABS),                                                   // | || [B.3.1] INI_MAX ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.3.1] INI_RBK ||
  fb->buf = backing;                                                                                                 // | || [B.3.1] INI_BUF ||
  fb->cap = cap;                                                                                                     // | || [B.3.1] INI_CAP ||
  fb->len = OMNI_ALGO_ZERO_SZ;                                                                                       // | || [B.3.1] INI_LEN ||
  fb->truncated_count = OMNI_ALGO_ZERO_U32;                                                                          // | || [B.3.1] INI_TRC ||
  fb->flags = OMNI_FMT_FLAG_INITIALIZED;                                                                             // | || [B.3.1] INI_FLG ||
  fb->buf[OMNI_ALGO_ZERO_SZ] = OMNI_FMT_NUL_CHAR;                                                                    // | || [B.3.1] INI_NUL ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.3.1] INI_OK  ||
}                                                                                                                    // | || [B.3.1] END_INI ||
/** @brief Reset an initialized formatter handle back to empty NUL-terminated state. */                              // | || [B.3.1] DOC_RST ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_buf_reset(                                       // | || [B.3.1] FN_RST  ||
    omnicode_fmt_buf_t *fb) OMNI_NOEXCEPT {                                                                          // | || [B.3.1] ARG_RST ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] RST_COH ||
  fb->len = OMNI_ALGO_ZERO_SZ;                                                                                       // | || [B.3.1] RST_LEN ||
  fb->truncated_count = OMNI_ALGO_ZERO_U32;                                                                          // | || [B.3.1] RST_TRC ||
  fb->flags = OMNI_FMT_FLAG_INITIALIZED;                                                                             // | || [B.3.1] RST_FLG ||
  fb->buf[OMNI_ALGO_ZERO_SZ] = OMNI_FMT_NUL_CHAR;                                                                    // | || [B.3.1] RST_NUL ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.3.1] RST_OK  ||
}                                                                                                                    // | || [B.3.1] END_RST ||
/** @brief Atomically append a byte slice or roll back to prior len & NUL on overflow (0x06B0). */                   // | || [B.3.1] DOC_PSL ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_slice(                                       // | || [B.3.1] FN_PSL  ||
    omnicode_fmt_buf_t *fb, const char *data, size_t len) OMNI_NOEXCEPT {                                            // | || [B.3.1] ARG_PSL ||
  size_t prior_len = OMNI_ALGO_ZERO_SZ;                                                                              // | || [B.3.1] PSL_PR  ||
  size_t avail = OMNI_ALGO_ZERO_SZ;                                                                                  // | || [B.3.1] PSL_AV  ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] PSL_COH ||
  if (len == OMNI_ALGO_ZERO_SZ) { return OMNI_ALGO_FMT_PROCEED; }                                                    // | || [B.3.1] PSL_ZR  ||
  OMNI_THROW_IF(data == OMNI_NULL, OMNI_ALGO_FMT_ROLLBACK);                                                          // | || [B.3.1] PSL_NUL ||
  prior_len = fb->len;                                                                                               // | || [B.3.1] PSL_LP  ||
  avail = (fb->cap - prior_len) - OMNI_ALGO_ONE_SZ;                                                                  // | || [B.3.1] PSL_AVS ||
  if (len > avail) { return omni_fmt_buf_record_trunc_(fb, prior_len); }                                             // | || [B.3.1] PSL_OVF ||
  if (omni_memcpy_bytes(fb->buf + prior_len, data, len) != OMNI_BYTES_PROCEED) {                                     // | || [B.3.1] PSL_CP1 ||
    return omni_fmt_buf_record_trunc_(fb, prior_len);                                                                // | || [B.3.1] PSL_CP2 ||
  }                                                                                                                  // | || [B.3.1] PSL_CP3 ||
  fb->len = prior_len + len;                                                                                         // | || [B.3.1] PSL_AD  ||
  fb->buf[fb->len] = OMNI_FMT_NUL_CHAR;                                                                              // | || [B.3.1] PSL_NT  ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.3.1] PSL_OK  ||
}                                                                                                                    // | || [B.3.1] END_PSL ||
/** @brief Atomically append one ASCII character or roll back on overflow (0x06B0). */                               // | || [B.3.1] DOC_PCH ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_char(                                        // | || [B.3.1] FN_PCH  ||
    omnicode_fmt_buf_t *fb, char ch) OMNI_NOEXCEPT {                                                                 // | || [B.3.1] ARG_PCH ||
  return omni_fmt_put_slice(fb, &ch, OMNI_ALGO_ONE_SZ);                                                            // ==| || [B.3.1] PCH_DL  ||
}                                                                                                                    // | || [B.3.1] END_PCH ||
/** @brief Atomically append a NUL-terminated string using bounded omni_cstr_nlen(). */                              // | || [B.3.1] DOC_PCS ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_cstr(                                        // | || [B.3.1] FN_PCS  ||
    omnicode_fmt_buf_t *fb, const char *cstr) OMNI_NOEXCEPT {                                                        // | || [B.3.1] ARG_PCS ||
  size_t avail = OMNI_ALGO_ZERO_SZ;                                                                                  // | || [B.3.1] PCS_AV  ||
  size_t n = OMNI_ALGO_ZERO_SZ;                                                                                      // | || [B.3.1] PCS_N   ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb) || (cstr == OMNI_NULL), OMNI_ALGO_FMT_ROLLBACK);                      // | || [B.3.1] PCS_BAD ||
  avail = (fb->cap - fb->len) - OMNI_ALGO_ONE_SZ;                                                                    // | || [B.3.1] PCS_AVS ||
  n = omni_cstr_nlen(cstr, avail + OMNI_ALGO_ONE_SZ);                                                                // | || [B.3.1] PCS_LEN ||
  if (n > avail) { return omni_fmt_buf_record_trunc_(fb, fb->len); }                                                 // | || [B.3.1] PCS_OVF ||
  return omni_fmt_put_slice(fb, cstr, n);                                                                          // ==| || [B.3.1] PCS_DL  ||
}                                                                                                                    // | || [B.3.1] END_PCS ||
/** @brief Atomically append unsigned decimal uint64_t via Floor 0 omni_dec_write_u64(). */                          // | || [B.3.1] DOC_PU6 ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_u64(                                         // | || [B.3.1] FN_PU6  ||
    omnicode_fmt_buf_t *fb, uint64_t val) OMNI_NOEXCEPT {                                                            // | || [B.3.1] ARG_PU6 ||
  char tmp[OMNI_FMT_DEC_TMP_CAP];                                                                                    // | || [B.3.1] PU6_TMP ||
  size_t n = OMNI_ALGO_ZERO_SZ;                                                                                      // | || [B.3.1] PU6_N   ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] PU6_COH ||
  if (!omni_dec_write_u64(tmp, sizeof(tmp), val, &n)) { return OMNI_ALGO_FMT_ROLLBACK; }                             // | || [B.3.1] PU6_DEC ||
  return omni_fmt_put_slice(fb, tmp, n);                                                                           // ==| || [B.3.1] PU6_DL  ||
}                                                                                                                    // | || [B.3.1] END_PU6 ||
/** @brief Atomically append signed decimal int64_t (zero UB on INT64_MIN, atomic rollback). */                      // | || [B.3.1] DOC_PI6 ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_i64(                                         // | || [B.3.1] FN_PI6  ||
    omnicode_fmt_buf_t *fb, int64_t val) OMNI_NOEXCEPT {                                                             // | || [B.3.1] ARG_PI6 ||
  char tmp[OMNI_FMT_DEC_TMP_CAP];                                                                                    // | || [B.3.1] PI6_TMP ||
  uint64_t mag = OMNI_ALGO_ZERO_U64;                                                                                 // | || [B.3.1] PI6_MAG ||
  size_t n = OMNI_ALGO_ZERO_SZ;                                                                                      // | || [B.3.1] PI6_N   ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] PI6_COH ||
  if (val >= OMNI_ALGO_ZERO_I64) { return omni_fmt_put_u64(fb, (uint64_t)val); }                                     // | || [B.3.1] PI6_POS ||
  mag = ((uint64_t)(-(val + OMNI_ALGO_ONE_I64))) + OMNI_ALGO_ONE_U64;                                                // | || [B.3.1] PI6_NEG ||
  tmp[OMNI_ALGO_ZERO_SZ] = OMNI_FMT_MINUS_CHAR;                                                                      // | || [B.3.1] PI6_MNS ||
  if (!omni_dec_write_u64(tmp + OMNI_ALGO_ONE_SZ, sizeof(tmp) - OMNI_ALGO_ONE_SZ, mag, &n)) {                        // | || [B.3.1] PI6_DC1 ||
    return OMNI_ALGO_FMT_ROLLBACK;                                                                                   // | || [B.3.1] PI6_DC2 ||
  }                                                                                                                  // | || [B.3.1] PI6_DC3 ||
  return omni_fmt_put_slice(fb, tmp, n + OMNI_ALGO_ONE_SZ);                                                        // ==| || [B.3.1] PI6_DL  ||
}                                                                                                                    // | || [B.3.1] END_PI6 ||
/** @brief Atomically append 8 lowercase hex characters for uint32_t (MSB-first). */                                 // | || [B.3.1] DOC_H32 ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_hex_u32(                                     // | || [B.3.1] FN_H32  ||
    omnicode_fmt_buf_t *fb, uint32_t val) OMNI_NOEXCEPT {                                                            // | || [B.3.1] ARG_H32 ||
  char tmp[OMNI_FMT_HEX32_CHARS];                                                                                    // | || [B.3.1] H32_TMP ||
  size_t b = OMNI_ALGO_ZERO_SZ;                                                                                      // | || [B.3.1] H32_B   ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] H32_COH ||
  for (b = OMNI_ALGO_ZERO_SZ; b < OMNI_FMT_HEX32_BYTES; ++b) {                                                       // | || [B.3.1] H32_LP  ||
    const unsigned int sh = (unsigned int)((OMNI_FMT_HEX32_BYTES - OMNI_ALGO_ONE_SZ - b)                             // | || [B.3.1] H32_SH1 ||
                                           * (size_t)OMNI_FMT_BITS_PER_BYTE);                                        // | || [B.3.1] H32_SH2 ||
    const uint8_t byte_val = (uint8_t)(((uint64_t)val >> sh) & OMNI_FMT_BYTE_MASK);                                  // | || [B.3.1] H32_BV  ||
    if (!omni_hex_encode_byte_lower(byte_val, tmp + (b * OMNI_ALGO_TWO_SZ))) {                                       // | || [B.3.1] H32_ENC ||
      return OMNI_ALGO_FMT_ROLLBACK;                                                                                 // | || [B.3.1] H32_RBK ||
    }                                                                                                                // | || [B.3.1] H32_END ||
  }                                                                                                                  // | || [B.3.1] H32_ELP ||
  return omni_fmt_put_slice(fb, tmp, OMNI_FMT_HEX32_CHARS);                                                        // ==| || [B.3.1] H32_DL  ||
}                                                                                                                    // | || [B.3.1] END_H32 ||
/** @brief Atomically append 16 lowercase hex characters for uint64_t (MSB-first). */                                // | || [B.3.1] DOC_H64 ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_hex_u64(                                     // | || [B.3.1] FN_H64  ||
    omnicode_fmt_buf_t *fb, uint64_t val) OMNI_NOEXCEPT {                                                            // | || [B.3.1] ARG_H64 ||
  char tmp[OMNI_FMT_HEX64_CHARS];                                                                                    // | || [B.3.1] H64_TMP ||
  size_t b = OMNI_ALGO_ZERO_SZ;                                                                                      // | || [B.3.1] H64_B   ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] H64_COH ||
  for (b = OMNI_ALGO_ZERO_SZ; b < OMNI_FMT_HEX64_BYTES; ++b) {                                                       // | || [B.3.1] H64_LP  ||
    const unsigned int sh = (unsigned int)((OMNI_FMT_HEX64_BYTES - OMNI_ALGO_ONE_SZ - b)                             // | || [B.3.1] H64_SH1 ||
                                           * (size_t)OMNI_FMT_BITS_PER_BYTE);                                        // | || [B.3.1] H64_SH2 ||
    const uint8_t byte_val = (uint8_t)((val >> sh) & OMNI_FMT_BYTE_MASK);                                            // | || [B.3.1] H64_BV  ||
    if (!omni_hex_encode_byte_lower(byte_val, tmp + (b * OMNI_ALGO_TWO_SZ))) {                                       // | || [B.3.1] H64_ENC ||
      return OMNI_ALGO_FMT_ROLLBACK;                                                                                 // | || [B.3.1] H64_RBK ||
    }                                                                                                                // | || [B.3.1] H64_END ||
  }                                                                                                                  // | || [B.3.1] H64_ELP ||
  return omni_fmt_put_slice(fb, tmp, OMNI_FMT_HEX64_CHARS);                                                        // ==| || [B.3.1] H64_DL  ||
}                                                                                                                    // | || [B.3.1] END_H64 ||
/** @brief Atomically append count repeated ASCII pad bytes or roll back on overflow (0x06B0). */                    // | || [B.3.1] DOC_PAD ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_pad(                                         // | || [B.3.1] FN_PAD  ||
    omnicode_fmt_buf_t *fb, char pad_ch, size_t count) OMNI_NOEXCEPT {                                               // | || [B.3.1] ARG_PAD ||
  size_t prior_len = OMNI_ALGO_ZERO_SZ;                                                                              // | || [B.3.1] PAD_PR  ||
  size_t avail = OMNI_ALGO_ZERO_SZ;                                                                                  // | || [B.3.1] PAD_AV  ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] PAD_COH ||
  if (count == OMNI_ALGO_ZERO_SZ) { return OMNI_ALGO_FMT_PROCEED; }                                                  // | || [B.3.1] PAD_ZR  ||
  prior_len = fb->len;                                                                                               // | || [B.3.1] PAD_LP  ||
  avail = (fb->cap - prior_len) - OMNI_ALGO_ONE_SZ;                                                                  // | || [B.3.1] PAD_AVS ||
  if (count > avail) { return omni_fmt_buf_record_trunc_(fb, prior_len); }                                           // | || [B.3.1] PAD_OVF ||
  if (omni_memset_bytes(fb->buf + prior_len, (uint8_t)pad_ch, count) != OMNI_BYTES_PROCEED) {                        // | || [B.3.1] PAD_MS1 ||
    return omni_fmt_buf_record_trunc_(fb, prior_len);                                                                // | || [B.3.1] PAD_MS2 ||
  }                                                                                                                  // | || [B.3.1] PAD_MS3 ||
  fb->len = prior_len + count;                                                                                       // | || [B.3.1] PAD_AD  ||
  fb->buf[fb->len] = OMNI_FMT_NUL_CHAR;                                                                              // | || [B.3.1] PAD_NT  ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.3.1] PAD_OK  ||
}                                                                                                                    // | || [B.3.1] END_PAD ||
/** @brief Query available content bytes remaining in formatter buffer (cap - 1 - len). */                           // | || [B.3.1] DOC_REM ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_buf_remaining(                                   // | || [B.3.1] FN_REM1 ||
    const omnicode_fmt_buf_t *fb, size_t *OMNI_RESTRICT out_avail) OMNI_NOEXCEPT {                                   // | || [B.3.1] FN_REM2 ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb) || (out_avail == OMNI_NULL), OMNI_ALGO_FMT_ROLLBACK);                 // | || [B.3.1] REM_BAD ||
  *out_avail = (fb->cap - fb->len) - OMNI_ALGO_ONE_SZ;                                                               // | || [B.3.1] REM_WR  ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.3.1] REM_OK  ||
}                                                                                                                    // | || [B.3.1] END_REM ||
/** @brief Atomically append 2 lowercase hex characters for uint8_t (atomic rollback). */                            // | || [B.3.1] DOC_H8  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_hex_u8(                                      // | || [B.3.1] FN_H8   ||
    omnicode_fmt_buf_t *OMNI_RESTRICT fb, uint8_t val) OMNI_NOEXCEPT {                                               // | || [B.3.1] ARG_H8  ||
  char tmp[OMNI_FMT_HEX8_CHARS];                                                                                     // | || [B.3.1] H8_TMP  ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] H8_COH  ||
  if (!omni_hex_encode_byte_lower(val, tmp)) { return OMNI_ALGO_FMT_ROLLBACK; }                                      // | || [B.3.1] H8_ENC  ||
  return omni_fmt_put_slice(fb, tmp, OMNI_FMT_HEX8_CHARS);                                                         // ==| || [B.3.1] H8_DL   ||
}                                                                                                                    // | || [B.3.1] END_H8  ||
/** @brief Atomically append 4 lowercase hex characters for uint16_t (MSB-first, rollback). */                       // | || [B.3.1] DOC_H16 ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_hex_u16(                                     // | || [B.3.1] FN_H16  ||
    omnicode_fmt_buf_t *OMNI_RESTRICT fb, uint16_t val) OMNI_NOEXCEPT {                                              // | || [B.3.1] ARG_H16 ||
  uint8_t raw[OMNI_FMT_HEX16_BYTES];                                                                                 // | || [B.3.1] H16_RAW ||
  char tmp[OMNI_FMT_HEX16_CHARS];                                                                                    // | || [B.3.1] H16_TMP ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] H16_COH ||
  raw[OMNI_ALGO_ZERO_SZ] = (uint8_t)(((uint32_t)val >> OMNI_FMT_BITS_PER_BYTE)                                       // | || [B.3.1] H16_HIA ||
                                     & OMNI_FMT_BYTE_MASK);                                                          // | || [B.3.1] H16_HIB ||
  raw[OMNI_ALGO_ONE_SZ] = (uint8_t)((uint32_t)val & OMNI_FMT_BYTE_MASK);                                             // | || [B.3.1] H16_LO  ||
  if (omni_hex_encode_bytes_lower(raw, OMNI_FMT_HEX16_BYTES, tmp, OMNI_FMT_HEX16_CHARS)                              // | || [B.3.1] H16_EN1 ||
      != OMNI_BYTES_PROCEED) {                                                                                       // | || [B.3.1] H16_EN2 ||
    return OMNI_ALGO_FMT_ROLLBACK;                                                                                   // | || [B.3.1] H16_RBK ||
  }                                                                                                                  // | || [B.3.1] H16_EEN ||
  return omni_fmt_put_slice(fb, tmp, OMNI_FMT_HEX16_CHARS);                                                        // ==| || [B.3.1] H16_DL  ||
}                                                                                                                    // | || [B.3.1] END_H16 ||
/** @brief Atomically append 2*len lowercase hex chars for bytes[0..len) (HALT on NULL/len>0). */                    // | || [B.3.1] DOC_HBY ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_hex_bytes(                                   // | || [B.3.1] FN_HBY1 ||
    omnicode_fmt_buf_t *OMNI_RESTRICT fb, const uint8_t *bytes, size_t len) OMNI_NOEXCEPT {                          // | || [B.3.1] FN_HBY2 ||
  size_t prior_len = OMNI_ALGO_ZERO_SZ;                                                                              // | || [B.3.1] HBY_PR  ||
  size_t avail = OMNI_ALGO_ZERO_SZ;                                                                                  // | || [B.3.1] HBY_AV  ||
  size_t need = OMNI_ALGO_ZERO_SZ;                                                                                   // | || [B.3.1] HBY_ND  ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] HBY_COH ||
  if (len == OMNI_ALGO_ZERO_SZ) { return OMNI_ALGO_FMT_PROCEED; }                                                    // | || [B.3.1] HBY_Z0  ||
  OMNI_TRIPWIRE_GATE(bytes != OMNI_NULL, OMNI_ALGO_FMT_HALT);                                                        // | || [B.3.1] HBY_HLT ||
  prior_len = fb->len;                                                                                               // | || [B.3.1] HBY_LP  ||
  avail = (fb->cap - prior_len) - OMNI_ALGO_ONE_SZ;                                                                  // | || [B.3.1] HBY_AVS ||
  if ((omni_mul_size_checked(len, OMNI_ALGO_TWO_SZ, &need) != OMNI_BITS_PROCEED)                                     // | || [B.3.1] HBY_OV1 ||
      || (need > avail)) {                                                                                           // | || [B.3.1] HBY_OV2 ||
    return omni_fmt_buf_record_trunc_(fb, prior_len);                                                                // | || [B.3.1] HBY_TRN ||
  }                                                                                                                  // | || [B.3.1] HBY_EOV ||
  if (omni_hex_encode_bytes_lower(bytes, len, fb->buf + prior_len, avail) != OMNI_BYTES_PROCEED) {                   // | || [B.3.1] HBY_EN1 ||
    return omni_fmt_buf_record_trunc_(fb, prior_len);                                                                // | || [B.3.1] HBY_EN2 ||
  }                                                                                                                  // | || [B.3.1] HBY_EEN ||
  fb->len = prior_len + need;                                                                                        // | || [B.3.1] HBY_AD  ||
  fb->buf[fb->len] = OMNI_FMT_NUL_CHAR;                                                                              // | || [B.3.1] HBY_NT  ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.3.1] HBY_OK  ||
}                                                                                                                    // | || [B.3.1] END_HBY ||
/** @brief Atomically append fixed width [1..10] zero-padded ASCII u32 via prelude/bytes.h. */                       // | || [B.3.1] DOC_PU3 ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_fmt_put_u32_pad0(                                    // | || [B.3.1] FN_PU31 ||
    omnicode_fmt_buf_t *OMNI_RESTRICT fb, uint32_t val, size_t width) OMNI_NOEXCEPT {                                // | || [B.3.1] FN_PU32 ||
  char tmp[OMNI_FMT_PAD_U32_MAX_WIDTH];                                                                              // | || [B.3.1] PU3_TMP ||
  size_t avail = OMNI_ALGO_ZERO_SZ;                                                                                  // | || [B.3.1] PU3_AV  ||
  OMNI_THROW_IF(!omni_fmt_buf_is_coherent_(fb), OMNI_ALGO_FMT_ROLLBACK);                                             // | || [B.3.1] PU3_COH ||
  OMNI_THROW_IF((width == OMNI_ALGO_ZERO_SZ) || (width > OMNI_FMT_PAD_U32_MAX_WIDTH),                                // | || [B.3.1] PU3_W1  ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.3.1] PU3_W2  ||
  avail = (fb->cap - fb->len) - OMNI_ALGO_ONE_SZ;                                                                    // | || [B.3.1] PU3_AVS ||
  if (width > avail) { return omni_fmt_buf_record_trunc_(fb, fb->len); }                                             // | || [B.3.1] PU3_OVF ||
  if (!omni_dec_write_fixed_u32(tmp, width, val)) { return OMNI_ALGO_FMT_ROLLBACK; }                                 // | || [B.3.1] PU3_WR  ||
  return omni_fmt_put_slice(fb, tmp, width);                                                                       // ==| || [B.3.1] PU3_DL  ||
}                                                                                                                    // | || [B.3.1] END_PU3 ||
// || | ---[ B.3.2: Leaf 2 T4 Meet-Semilattice, Policy Card Validation & Atomic Resolver ]----------------------------  | || [B.3.2] POLICY  ||
/** @brief Monotone T4 meet-semilattice: HALT (-2) < ROLLBACK (-1) < AWAIT (0) < PROCEED (+1). */                    // | || [B.3.2] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_t4_meet(                                    // | || [B.3.2] FN_MT1  ||
    enum omnicode_algo_fmt_status a, enum omnicode_algo_fmt_status b) OMNI_NOEXCEPT {                                // | || [B.3.2] FN_MT2  ||
  if ((a == OMNI_ALGO_FMT_HALT) || (b == OMNI_ALGO_FMT_HALT)                                                         // | || [B.3.2] MT_H1   ||
      || ((int)a < (int)OMNI_ALGO_FMT_ROLLBACK) || ((int)b < (int)OMNI_ALGO_FMT_ROLLBACK)) {                         // | || [B.3.2] MT_H2   ||
    return OMNI_ALGO_FMT_HALT;                                                                                       // | || [B.3.2] MT_HR   ||
  }                                                                                                                  // | || [B.3.2] MT_HE   ||
  if ((a == OMNI_ALGO_FMT_ROLLBACK) || (b == OMNI_ALGO_FMT_ROLLBACK)) {                                              // | || [B.3.2] MT_RB1  ||
    return OMNI_ALGO_FMT_ROLLBACK;                                                                                   // | || [B.3.2] MT_RB2  ||
  }                                                                                                                  // | || [B.3.2] MT_RBE  ||
  if ((a == OMNI_ALGO_FMT_AWAIT) || (b == OMNI_ALGO_FMT_AWAIT)) { return OMNI_ALGO_FMT_AWAIT; }                      // | || [B.3.2] MT_AW   ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [B.3.2] MT_MIN  ||
}                                                                                                                    // | || [B.3.2] END_MT  ||
/** @brief Validate 8B Leaf 2 policy card (void/NO_LOCK -> HALT; out-of-corridor -> ROLLBACK). */                    // | || [B.3.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_validate_cfg(                               // | || [B.3.2] FN_VAL  ||
    const omnicode_algo_fmt_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [B.3.2] ARG_VAL ||
  bool poison = false;                                                                                               // | || [B.3.2] V_PSN   ||
  bool bad_cfg = false;                                                                                              // | || [B.3.2] V_BAD   ||
  uint32_t sort_lim = 0U;                                                                                            // | || [B.3.2] V_SLIM  ||
  uint32_t fmt_lim = 0U;                                                                                             // | || [B.3.2] V_FLIM  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_ALGO_FMT_ROLLBACK);                                                           // | || [B.3.2] V_NUL   ||
  sort_lim = (uint32_t)cfg->max_sort_elems;                                                                          // | || [B.3.2] V_SSET  ||
  fmt_lim = (uint32_t)cfg->max_fmt_bytes;                                                                            // | || [B.3.2] V_FSET  ||
  poison = (cfg->interface_rev == OMNI_ALGO_FMT_VOID_REV0)                                                           // | || [B.3.2] V_P1    ||
      || (cfg->interface_rev == OMNI_ALGO_FMT_VOID_REV16)                                                            // | || [B.3.2] V_P1B   ||
      || ((cfg->mode_mask & (uint8_t)OMNI_ALGO_FMT_MODE_BOUND_LOCK) == 0U);                                          // | || [B.3.2] V_P2    ||
  OMNI_TRIPWIRE_GATE(!poison, OMNI_ALGO_FMT_HALT);                                                                   // | || [B.3.2] V_HLT   ||
  bad_cfg = (cfg->interface_rev != (uint16_t)OMNI_ALGO_FMT_AXIOM_REV)                                                // | || [B.3.2] V_B1    ||
      || (cfg->reserved_pad != (uint8_t)0U)                                                                          // | || [B.3.2] V_B1B   ||
      || (cfg->mode_mask > (uint8_t)OMNI_ALGO_FMT_MODE_ALL)                                                          // | || [B.3.2] V_B2    ||
      || (sort_lim < (uint32_t)OMNI_ALGO_SORT_ELEMS_MIN_ABS)                                                         // | || [B.3.2] V_B3    ||
      || (sort_lim > (uint32_t)OMNI_ALGO_SORT_ELEMS_MAX_ABS)                                                         // | || [B.3.2] V_B4    ||
      || (fmt_lim < (uint32_t)OMNI_FMT_BUF_BYTES_MIN_ABS)                                                            // | || [B.3.2] V_B5    ||
      || (fmt_lim > (uint32_t)OMNI_FMT_BUF_BYTES_MAX_ABS);                                                           // | || [B.3.2] V_B6    ||
  OMNI_THROW_IF(bad_cfg, OMNI_ALGO_FMT_ROLLBACK);                                                                    // | || [B.3.2] V_RBK   ||
  OMNI_CLEAR_IF(cfg->mode_mask == (uint8_t)OMNI_ALGO_FMT_MODE_ALL, OMNI_ALGO_FMT_PROCEED);                           // | || [B.3.2] V_PRD   ||
  return OMNI_ALGO_FMT_AWAIT;                                                                                      // ==| || [B.3.2] V_AWT   ||
}                                                                                                                    // | || [B.3.2] END_VAL ||
/** @brief Resolve Leaf 2 policy card atomically with Null-Sink Dominance & provenance tracking. */                  // | || [B.3.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_resolve_cfg_from(                           // | || [B.3.2] FN_RSF1 ||
    const omnicode_algo_fmt_cfg_t *cfg,                                                                              // | || [B.3.2] FN_RSF2 ||
    omnicode_algo_fmt_source_t caller_src,                                                                           // | || [B.3.2] FN_RSF3 ||
    omnicode_algo_fmt_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RSF4 ||
    omnicode_algo_fmt_source_t *OMNI_RESTRICT out_src                                                                // | || [B.3.2] FN_RSF5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RSF6 ||
  const omnicode_algo_fmt_cfg_t def_cfg = OMNI_ALGO_FMT_DEFAULT_CFG;                                                 // | || [B.3.2] R_DEF   ||
  const omnicode_algo_fmt_cfg_t *const chosen = (cfg != OMNI_NULL) ? cfg : &def_cfg;                                 // | || [B.3.2] R_CHS   ||
  const omnicode_algo_fmt_source_t flb_src = OMNI_CATCH_OR(                                                          // | || [B.3.2] R_FS1   ||
      OMNI_ALGO_FMT_CFG_INJECTED > 0, OMNI_ALGO_FMT_SRC_CONFIG, OMNI_ALGO_FMT_SRC_FALLBACK);                         // | || [B.3.2] R_FS2   ||
  omnicode_algo_fmt_source_t eff_src = flb_src;                                                                      // | || [B.3.2] R_ES1   ||
  enum omnicode_algo_fmt_status st = omni_algo_fmt_validate_cfg(chosen);                                             // | || [B.3.2] R_VAL   ||
  OMNI_TRIPWIRE_GATE(st != OMNI_ALGO_FMT_HALT, OMNI_ALGO_FMT_HALT);                                                  // | || [B.3.2] R_HLT   ||
  OMNI_THROW_IF(st == OMNI_ALGO_FMT_ROLLBACK, OMNI_ALGO_FMT_ROLLBACK);                                               // | || [B.3.2] R_RBK   ||
  OMNI_THROW_IF((out_cfg == OMNI_NULL) || !omni_algo_fmt_source_is_valid(caller_src),                                // | || [B.3.2] R_NUL   ||
                OMNI_ALGO_FMT_ROLLBACK);                                                                             // | || [B.3.2] R_NLB   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.2] R_ES2   ||
    eff_src = (caller_src == OMNI_ALGO_FMT_SRC_FALLBACK) ? OMNI_ALGO_FMT_SRC_DATA : caller_src;                      // | || [B.3.2] R_ES3   ||
  }                                                                                                                  // | || [B.3.2] R_ES4   ||
  if ((cfg == OMNI_NULL) || omni_algo_fmt_source_has_config(eff_src)) {                                              // | || [B.3.2] R_CFG   ||
    st = omni_algo_fmt_t4_meet(st, OMNI_ALGO_FMT_AWAIT);                                                             // | || [B.3.2] R_AWT   ||
  }                                                                                                                  // | || [B.3.2] R_ECF   ||
  *out_cfg = *chosen;                                                                                                // | || [B.3.2] R_WCF   ||
  if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                  // | || [B.3.2] R_WSR   ||
  return st;                                                                                                       // ==| || [B.3.2] R_RET   ||
}                                                                                                                    // | || [B.3.2] END_RSF ||
/** @brief Resolve Leaf 2 policy card with default SRC_DATA provenance on caller overrides. */                       // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_resolve_cfg(                                // | || [B.3.2] FN_RS1  ||
    const omnicode_algo_fmt_cfg_t *cfg,                                                                              // | || [B.3.2] FN_RS2  ||
    omnicode_algo_fmt_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.3.2] FN_RS3  ||
    omnicode_algo_fmt_source_t *OMNI_RESTRICT out_src                                                                // | || [B.3.2] FN_RS4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RS5  ||
  return omni_algo_fmt_resolve_cfg_from(cfg, OMNI_ALGO_FMT_SRC_DATA, out_cfg, out_src);                            // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Sorts and searches fixed arrays cleanly, generates repeatable numbers, and formats     : || [B.4] HUMAN     ||
// ||   :   text safely with guaranteed NUL termination and full rollback if a write ever runs out of room.             : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline O(log n) bsearch, stable insertion sort, iterative O(1)     : || [B.4] ENGINE    ||
// ||   :   heapsort, SplitMix64, atomic fmt_buf over Floor 0 bytes.h & 1x T4 policy resolver (0x06AD..0x06B3).         : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 2 Algo/Fmt Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2F Leaf 2 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static POD/mask/rev calipers + live sec1_always_pass(bool) check.          | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : Sort/bsearch, SplitMix64 golden seeds, INT64_MIN, fmt rollback & 0x06AD..B3.  | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate & zero-mutation canary verification.         | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Capstone baton 0x07 check for std.h hub, 4-Signal Quad & DAR_MAP.             | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Macro CPI- clarity, composite audit_verdict() & VALID+SOUND proof summary.    | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=11, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Upstream Check) | Z=0 VERIFY ]-----------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 8B cfg/prng, portable fmt_buf, 20B card, Rev 5, baton 0x07 & live Leaf 1 ring_bitset check.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any struct padding, bit-width skew, or Leaf 1 seal drift at compile time before link.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 10 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.              | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 10 calipers & Leaf 1 ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT upstream fail.     | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_ALGO_FMT_INTERFACE_REV == 5U, afm_rev5, "Leaf 2 must lock Rev 5");                           // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_algo_fmt_cfg_t) == OMNI_ALGO_FMT_CFG_BYTES,                                       // | || [A.1.1] SA_02   ||
                   afm_cfg8, "algo_fmt cfg 8 B");                                                                    // | || [A.1.1] SA_02B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_splitmix64_t) == OMNI_SPLITMIX64_BYTES,                                           // | || [A.1.1] SA_03   ||
                   afm_prng8, "splitmix64 8 B");                                                                     // | || [A.1.1] SA_03B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_fmt_buf_t) >= (sizeof(void *) + sizeof(size_t)),                                  // | || [A.1.1] SA_04   ||
                   afm_fbuf, "fmt_buf portable handle");                                                             // | || [A.1.1] SA_04B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_algo_fmt_flight_card_t) == OMNI_ALGO_FMT_FLIGHT_CARD_BYTES,                       // | || [A.1.1] SA_05   ||
                   afm_fc20, "algo_fmt fc 20 B");                                                                    // | || [A.1.1] SA_05B  ||
OMNI_STATIC_ASSERT(OMNI_ALGO_FMT_MODE_ALL == 0x0FU, afm_m0f, "mode mask must be 0x0F");                              // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_ALGO_FMT_MODE_BOUND_LOCK == 0x08U, afm_blk, "BOUND_LOCK == 0x08");                           // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_ALGO_FMT_UPSTREAM_MASK == 0x03U, afm_u03, "upstream mask == 0x03");                          // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_ALGO_FMT_CUMULATIVE_MASK == 0x07U, afm_c07, "cum mask == 0x07");                             // | || [A.1.1] SA_09   ||
OMNI_STATIC_ASSERT(OMNI_ALGO_FMT_SRC_CONFIG_DATA == 3, afm_src3, "CONFIG_DATA == 3");                                // | || [A.1.1] SA_10   ||
OMNI_TRIPWIRE(OMNI_RING_BITSET_SEALED == 1U, afm_rbs_seal, "Leaf 1 ring_bitset.h must seal first");                  // | || [A.1.1] TRP_11  ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
/** @brief Live Section 1 probe confirming Leaf 2 default cfg, bounds & Leaf 1 ring_bitset seal. */                  // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_sec1_always_pass(                           // | || [A.1.2] FN_S1   ||
    bool allow_injected_proceed) OMNI_NOEXCEPT {                                                                     // | || [A.1.2] ARG_S1  ||
  const omnicode_algo_fmt_cfg_t def_cfg = OMNI_ALGO_FMT_DEFAULT_CFG;                                                 // | || [A.1.2] S1_DEF  ||
  const bool seals_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                        // | || [A.1.2] S1_PRE  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.2] S1_COD  ||
      && ((uint32_t)OMNI_ARENA_SEALED != 0U) && ((uint32_t)OMNI_RING_BITSET_SEALED != 0U);                           // | || [A.1.2] S1_UP   ||
  const enum omnicode_algo_fmt_status v_st = omni_algo_fmt_validate_cfg(&def_cfg);                                   // | || [A.1.2] S1_VAL  ||
  OMNI_TRIPWIRE_GATE(seals_ok && (v_st != OMNI_ALGO_FMT_HALT), OMNI_ALGO_FMT_HALT);                                  // | || [A.1.2] S1_HLT  ||
  OMNI_THROW_IF(v_st == OMNI_ALGO_FMT_ROLLBACK, OMNI_ALGO_FMT_ROLLBACK);                                             // | || [A.1.2] S1_RBK  ||
  if ((!allow_injected_proceed && (OMNI_ALGO_FMT_CFG_INJECTED > 0))                                                  // | || [A.1.2] S1_INJ  ||
      || (v_st == OMNI_ALGO_FMT_AWAIT)) {                                                                            // | || [A.1.2] S1_IN2  ||
    return OMNI_ALGO_FMT_AWAIT;                                                                                      // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_ENDI ||
  return OMNI_ALGO_FMT_PROCEED;                                                                                    // ==| || [A.1.2] S1_OK   ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Sort/PRNG/Fmt Golden & Fault-Inversion Bench) | Z=0 VALIDATE ]------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Runs heapsort, insertion sort, bsearch, SplitMix64 vectors, INT64_MIN, fmt rollback & 0x06AD..B3.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves O(1)-stack sort, PRNG vectors & atomic formatter rollback live without external harness.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Uses tiny stack arrays & canary cfg sink; returns +1 only when every vector & trap passes.          | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all vectors/traps ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT invariant failed.       | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Internal Self-Audit Comparator & Live Golden/Fault Inversion Bench ]------------------------------- | || [A.2.1] BENCH   ||
/** @brief Internal signed int32 ascending comparator used by Leaf 2 Section 2 self-audit. */                        // | || [A.2.1] DOC_CMI ||
static inline int omni_algo_fmt_cmp_i32_(const void *a, const void *b, void *ctx) OMNI_NOEXCEPT {                    // | || [A.2.1] FN_CMI  ||
  const int32_t va = *(const int32_t *)a;                                                                            // | || [A.2.1] CMI_A   ||
  const int32_t vb = *(const int32_t *)b;                                                                            // | || [A.2.1] CMI_B   ||
  (void)ctx;                                                                                                         // | || [A.2.1] CMI_CTX ||
  if (va < vb) { return -1; }                                                                                        // | || [A.2.1] CMI_LT  ||
  if (va > vb) { return 1; }                                                                                         // | || [A.2.1] CMI_GT  ||
  return 0;                                                                                                        // ==| || [A.2.1] CMI_EQ  ||
}                                                                                                                    // | || [A.2.1] END_CMI ||
/** @brief Live Section 2 bench testing sort/bsearch, SplitMix64 golden seeds, atomic fmt & cfg. */                  // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status                                                           // | || [A.2.1] RET_S2  ||
omni_algo_fmt_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_S2   ||
  int32_t h_arr[OMNI_ALGO_VEC_COUNT] = {42, -7, 19, 0, 19, -100};                                                    // | || [A.2.1] H_ARR   ||
  int32_t i_arr[OMNI_ALGO_VEC_COUNT] = {9, 3, -5, 3, 1, -5};                                                         // | || [A.2.1] I_ARR   ||
  const int32_t hit_k = 19;                                                                                          // | || [A.2.1] HIT_K   ||
  const int32_t mis_k = 77;                                                                                          // | || [A.2.1] MIS_K   ||
  size_t found_i = OMNI_ALGO_ZERO_SZ;                                                                                // | || [A.2.1] FND_I   ||
  size_t lb_i = OMNI_ALGO_ZERO_SZ;                                                                                   // | || [A.2.1] LB_I    ||
  size_t ub_i = OMNI_ALGO_ZERO_SZ;                                                                                   // | || [A.2.1] UB_I    ||
  size_t f_rem = OMNI_ALGO_ZERO_SZ;                                                                                  // | || [A.2.1] F_REM   ||
  bool is_srt = false;                                                                                               // | || [A.2.1] IS_SRT  ||
  const uint8_t hx_pair[OMNI_FMT_HEX16_BYTES] = {0x01U, 0x02U};                                                      // | || [A.2.1] HX_PR   ||
  omnicode_splitmix64_t prng;                                                                                        // | || [A.2.1] PRN_VAR ||
  uint64_t r1 = OMNI_ALGO_ZERO_U64;                                                                                  // | || [A.2.1] R1      ||
  uint64_t r2 = OMNI_ALGO_ZERO_U64;                                                                                  // | || [A.2.1] R2      ||
  uint64_t r3 = OMNI_ALGO_ZERO_U64;                                                                                  // | || [A.2.1] R3      ||
  uint64_t r4 = OMNI_ALGO_ZERO_U64;                                                                                  // | || [A.2.1] R4      ||
  char mbuf[OMNI_ALGO_VEC_MED_BUF];                                                                                  // | || [A.2.1] MBUF    ||
  char sbuf[OMNI_ALGO_VEC_SMALL_BUF];                                                                                // | || [A.2.1] SBUF    ||
  omnicode_fmt_buf_t fb;                                                                                             // | || [A.2.1] FB_VAR  ||
  omnicode_algo_fmt_cfg_t probe = omni_algo_fmt_fallback_cfg();                                                      // | || [A.2.1] CFG_PRB ||
  omnicode_algo_fmt_cfg_t sink = omni_algo_fmt_fallback_cfg();                                                       // | || [A.2.1] CFG_SNK ||
  omnicode_algo_fmt_cfg_t *const no_cfg = (omnicode_algo_fmt_cfg_t *)OMNI_NULL;                                      // | || [A.2.1] NO_CFG  ||
  omnicode_algo_fmt_source_t *const no_src = (omnicode_algo_fmt_source_t *)OMNI_NULL;                                // | || [A.2.1] NO_SRC  ||
  bool srt_ok = false;                                                                                               // | || [A.2.1] SRT_OK  ||
  bool rng_ok = false;                                                                                               // | || [A.2.1] RNG_OK  ||
  bool fmt_ok = false;                                                                                               // | || [A.2.1] FMT_OK  ||
  bool flt_ok = false;                                                                                               // | || [A.2.1] FLT_OK  ||
  sink.max_sort_elems = OMNI_ALGO_FMT_CANARY_U16;                                                                    // | || [A.2.1] SET_CNR ||
  omni_zero_bytes(&prng, sizeof(prng));                                                                              // | || [A.2.1] Z_PRN   ||
  omni_zero_bytes(&fb, sizeof(fb));                                                                                  // | || [A.2.1] Z_FB    ||
  omni_zero_bytes(mbuf, sizeof(mbuf));                                                                               // | || [A.2.1] Z_MB    ||
  omni_zero_bytes(sbuf, sizeof(sbuf));                                                                               // | || [A.2.1] Z_SB    ||
  srt_ok = (omni_heapsort_slice(h_arr, OMNI_ALGO_VEC_COUNT, sizeof(int32_t),                                         // | || [A.2.1] S_HS1   ||
                                omni_algo_fmt_cmp_i32_, OMNI_NULL) == OMNI_ALGO_FMT_PROCEED)                         // | || [A.2.1] S_HS2   ||
      && (h_arr[0] == -100) && (h_arr[1] == -7) && (h_arr[2] == 0) && (h_arr[3] == 19)                               // | || [A.2.1] S_HS3   ||
      && (h_arr[4] == 19) && (h_arr[5] == 42)                                                                        // | || [A.2.1] S_HS4   ||
      && (omni_insertion_sort_slice(i_arr, OMNI_ALGO_VEC_COUNT, sizeof(int32_t),                                     // | || [A.2.1] S_IS1   ||
                                    omni_algo_fmt_cmp_i32_, OMNI_NULL) == OMNI_ALGO_FMT_PROCEED)                     // | || [A.2.1] S_IS2   ||
      && (i_arr[0] == -5) && (i_arr[1] == -5) && (i_arr[5] == 9)                                                     // | || [A.2.1] S_IS3   ||
      && (omni_bsearch_slice(h_arr, OMNI_ALGO_VEC_COUNT, sizeof(int32_t), &hit_k,                                    // | || [A.2.1] S_BS1   ||
                             omni_algo_fmt_cmp_i32_, OMNI_NULL, &found_i) == OMNI_ALGO_FMT_PROCEED)                  // | || [A.2.1] S_BS2   ||
      && (h_arr[found_i] == hit_k)                                                                                   // | || [A.2.1] S_BS3   ||
      && (omni_bsearch_slice(h_arr, OMNI_ALGO_VEC_COUNT, sizeof(int32_t), &mis_k,                                    // | || [A.2.1] S_BM1   ||
                             omni_algo_fmt_cmp_i32_, OMNI_NULL, &found_i) == OMNI_ALGO_FMT_AWAIT)                    // | || [A.2.1] S_BM2   ||
      && (omni_is_sorted_slice(h_arr, OMNI_ALGO_VEC_COUNT, sizeof(int32_t),                                          // | || [A.2.1] S_SO1   ||
                               omni_algo_fmt_cmp_i32_, OMNI_NULL, &is_srt) == OMNI_ALGO_FMT_PROCEED)                 // | || [A.2.1] S_SO2   ||
      && is_srt                                                                                                      // | || [A.2.1] S_SO3   ||
      && (omni_lower_bound_slice(&hit_k, h_arr, OMNI_ALGO_VEC_COUNT, sizeof(int32_t),                                // | || [A.2.1] S_LB1   ||
                                 omni_algo_fmt_cmp_i32_, OMNI_NULL, &lb_i) == OMNI_ALGO_FMT_PROCEED)                 // | || [A.2.1] S_LB2   ||
      && (lb_i == OMNI_ALGO_VEC_LB_IDX)                                                                              // | || [A.2.1] S_LB3   ||
      && (omni_upper_bound_slice(&hit_k, h_arr, OMNI_ALGO_VEC_COUNT, sizeof(int32_t),                                // | || [A.2.1] S_UB1   ||
                                 omni_algo_fmt_cmp_i32_, OMNI_NULL, &ub_i) == OMNI_ALGO_FMT_PROCEED)                 // | || [A.2.1] S_UB2   ||
      && (ub_i == OMNI_ALGO_VEC_UB_IDX)                                                                              // | || [A.2.1] S_UB3   ||
      && (omni_heapsort_slice(h_arr, OMNI_ALGO_VEC_COUNT, OMNI_ALGO_ZERO_SZ,                                         // | || [A.2.1] S_EB1   ||
                              omni_algo_fmt_cmp_i32_, OMNI_NULL) == OMNI_ALGO_FMT_ROLLBACK);                         // | || [A.2.1] S_EB2   ||
  rng_ok = (omni_splitmix64_seed(&prng, OMNI_SPLITMIX64_VEC_SEED0) == OMNI_ALGO_FMT_PROCEED)                         // | || [A.2.1] R_S0    ||
      && (omni_splitmix64_next_u64(&prng, &r1) == OMNI_ALGO_FMT_PROCEED)                                             // | || [A.2.1] R_S0_1  ||
      && (r1 == OMNI_SPLITMIX64_VEC_S0_STEP1)                                                                        // | || [A.2.1] R_S0_1V ||
      && (omni_splitmix64_next_u64(&prng, &r2) == OMNI_ALGO_FMT_PROCEED)                                             // | || [A.2.1] R_S0_2  ||
      && (r2 == OMNI_SPLITMIX64_VEC_S0_STEP2)                                                                        // | || [A.2.1] R_S0_2V ||
      && (omni_splitmix64_seed(&prng, OMNI_SPLITMIX64_VEC_SEED1) == OMNI_ALGO_FMT_PROCEED)                           // | || [A.2.1] R_S1    ||
      && (omni_splitmix64_next_u64(&prng, &r3) == OMNI_ALGO_FMT_PROCEED)                                             // | || [A.2.1] R_S1_1  ||
      && (r3 == OMNI_SPLITMIX64_VEC_S1_STEP1)                                                                        // | || [A.2.1] R_S1_1V ||
      && (omni_splitmix64_next_range(&prng, OMNI_ALGO_ZERO_U64, &r4) == OMNI_ALGO_FMT_ROLLBACK)                      // | || [A.2.1] R_BND0  ||
      && (omni_splitmix64_next_range(&prng, 100ULL, &r4) == OMNI_ALGO_FMT_PROCEED) && (r4 < 100ULL);                 // | || [A.2.1] R_BND1  ||
  fmt_ok = (omni_fmt_buf_init(&fb, mbuf, sizeof(mbuf)) == OMNI_ALGO_FMT_PROCEED)                                     // | || [A.2.1] F_INI   ||
      && (omni_fmt_put_i64(&fb, OMNI_FMT_INT64_MIN_VAL) == OMNI_ALGO_FMT_PROCEED)                                    // | || [A.2.1] F_IMIN  ||
      && (fb.len == OMNI_FMT_VEC_INT64_MIN_LEN)                                                                      // | || [A.2.1] F_ILEN  ||
      && omni_span_bytes_eq(mbuf, OMNI_FMT_VEC_INT64_MIN_STR, OMNI_FMT_VEC_INT64_MIN_LEN)                            // | || [A.2.1] F_IEQ   ||
      && (omni_fmt_buf_reset(&fb) == OMNI_ALGO_FMT_PROCEED)                                                          // | || [A.2.1] F_RST   ||
      && (omni_fmt_put_hex_u32(&fb, OMNI_FMT_VEC_HEX32_IN) == OMNI_ALGO_FMT_PROCEED)                                 // | || [A.2.1] F_H32   ||
      && (fb.len == OMNI_FMT_HEX32_CHARS)                                                                            // | || [A.2.1] F_HLEN  ||
      && omni_span_bytes_eq(mbuf, OMNI_FMT_VEC_HEX32_STR, OMNI_FMT_HEX32_CHARS)                                      // | || [A.2.1] F_HEQ   ||
      && (omni_fmt_buf_reset(&fb) == OMNI_ALGO_FMT_PROCEED)                                                          // | || [A.2.1] F_RST2  ||
      && (omni_fmt_buf_remaining(&fb, &f_rem) == OMNI_ALGO_FMT_PROCEED)                                              // | || [A.2.1] F_RM1   ||
      && (f_rem == (OMNI_ALGO_VEC_MED_BUF - OMNI_ALGO_ONE_SZ))                                                       // | || [A.2.1] F_RM2   ||
      && (omni_fmt_put_hex_u8(&fb, OMNI_FMT_VEC_HEX8_IN) == OMNI_ALGO_FMT_PROCEED)                                   // | || [A.2.1] F_H8    ||
      && (omni_fmt_put_hex_u16(&fb, OMNI_FMT_VEC_HEX16_IN) == OMNI_ALGO_FMT_PROCEED)                                 // | || [A.2.1] F_H16   ||
      && (omni_fmt_put_hex_bytes(&fb, hx_pair, OMNI_FMT_HEX16_BYTES) == OMNI_ALGO_FMT_PROCEED)                       // | || [A.2.1] F_HBY   ||
      && (fb.len == OMNI_FMT_VEC_HEX_COMBO_LEN)                                                                      // | || [A.2.1] F_HCL   ||
      && omni_span_bytes_eq(mbuf, OMNI_FMT_VEC_HEX_COMBO_STR, OMNI_FMT_VEC_HEX_COMBO_LEN)                            // | || [A.2.1] F_HCEQ  ||
      && (omni_fmt_put_hex_bytes(&fb, (const uint8_t *)OMNI_NULL, OMNI_ALGO_ONE_SZ)                                  // | || [A.2.1] F_HNL1  ||
          == OMNI_ALGO_FMT_HALT)                                                                                     // | || [A.2.1] F_HNL2  ||
      && (omni_fmt_buf_init(&fb, sbuf, sizeof(sbuf)) == OMNI_ALGO_FMT_PROCEED)                                       // | || [A.2.1] F_SINI  ||
      && (omni_fmt_put_cstr(&fb, "ok:") == OMNI_ALGO_FMT_PROCEED)                                                    // | || [A.2.1] F_SOK   ||
      && (omni_fmt_put_i64(&fb, OMNI_FMT_INT64_MIN_VAL) == OMNI_ALGO_FMT_ROLLBACK)                                   // | || [A.2.1] F_SOVF  ||
      && (fb.len == 3U) && (sbuf[3] == OMNI_FMT_NUL_CHAR) && (fb.truncated_count == 1U)                              // | || [A.2.1] F_SRBK  ||
      && (omni_fmt_put_u32_pad0(&fb, OMNI_FMT_VEC_PAD_VAL, OMNI_ALGO_ONE_SZ)                                         // | || [A.2.1] F_PDW1  ||
          == OMNI_ALGO_FMT_ROLLBACK) && (fb.len == 3U)                                                               // | || [A.2.1] F_PDLN  ||
      && (omni_fmt_put_u32_pad0(&fb, OMNI_FMT_VEC_PAD_VAL, OMNI_FMT_VEC_PAD_W4)                                      // | || [A.2.1] F_PD4A  ||
          == OMNI_ALGO_FMT_PROCEED)                                                                                  // | || [A.2.1] F_PD4B  ||
      && omni_span_bytes_eq(sbuf + 3U, OMNI_FMT_VEC_PAD_STR, OMNI_FMT_VEC_PAD_W4)                                    // | || [A.2.1] F_PDEQ  ||
      && omni_algo_fmt_source_is_fallback(OMNI_ALGO_FMT_SRC_FALLBACK)                                                // | || [A.2.1] F_SFB   ||
      && omni_algo_fmt_source_has_data(OMNI_ALGO_FMT_SRC_DATA);                                                      // | || [A.2.1] F_SDT   ||
  probe.interface_rev = OMNI_ALGO_FMT_VOID_REV0;                                                                     // | || [A.2.1] C_VD0   ||
  flt_ok = (omni_algo_fmt_resolve_cfg(&probe, &sink, no_src) == OMNI_ALGO_FMT_HALT);                                 // | || [A.2.1] C_CHK1  ||
  probe = omni_algo_fmt_fallback_cfg();                                                                              // | || [A.2.1] C_RST1  ||
  probe.mode_mask = OMNI_ALGO_FMT_POISON_NO_LOCK;                                                                    // | || [A.2.1] C_NLK   ||
  flt_ok = flt_ok && (omni_algo_fmt_resolve_cfg(&probe, &sink, no_src) == OMNI_ALGO_FMT_HALT)                        // | || [A.2.1] C_CHK2  ||
      && (omni_algo_fmt_resolve_cfg(&probe, no_cfg, no_src) == OMNI_ALGO_FMT_HALT);                                  // | || [A.2.1] C_HOVN  ||
  probe = omni_algo_fmt_fallback_cfg();                                                                              // | || [A.2.1] C_RST2  ||
  probe.interface_rev = OMNI_ALGO_FMT_STALE_REV4;                                                                    // | || [A.2.1] C_ST4   ||
  flt_ok = flt_ok && (omni_algo_fmt_resolve_cfg(&probe, &sink, no_src) == OMNI_ALGO_FMT_ROLLBACK);                   // | || [A.2.1] C_CHK3  ||
  probe = omni_algo_fmt_fallback_cfg();                                                                              // | || [A.2.1] C_RST3  ||
  probe.mode_mask = OMNI_ALGO_FMT_POISON_HIGH_MODE;                                                                  // | || [A.2.1] C_MHI   ||
  flt_ok = flt_ok && (omni_algo_fmt_resolve_cfg(&probe, &sink, no_src) == OMNI_ALGO_FMT_ROLLBACK);                   // | || [A.2.1] C_CHK4  ||
  probe = omni_algo_fmt_fallback_cfg();                                                                              // | || [A.2.1] C_RST4  ||
  probe.max_sort_elems = OMNI_ALGO_FMT_OOB_SORT;                                                                     // | || [A.2.1] C_SRT   ||
  flt_ok = flt_ok && (omni_algo_fmt_resolve_cfg(&probe, &sink, no_src) == OMNI_ALGO_FMT_ROLLBACK);                   // | || [A.2.1] C_CHK5  ||
  probe = omni_algo_fmt_fallback_cfg();                                                                              // | || [A.2.1] C_RST5  ||
  probe.max_fmt_bytes = OMNI_ALGO_FMT_OOB_FMT;                                                                       // | || [A.2.1] C_FMT   ||
  flt_ok = flt_ok && (omni_algo_fmt_resolve_cfg(&probe, &sink, no_src) == OMNI_ALGO_FMT_ROLLBACK)                    // | || [A.2.1] C_CHK6  ||
      && (sink.max_sort_elems == OMNI_ALGO_FMT_CANARY_U16);                                                          // | || [A.2.1] C_CNRY  ||
  probe = omni_algo_fmt_fallback_cfg();                                                                              // | || [A.2.1] C_RST6  ||
  probe.mode_mask = OMNI_ALGO_FMT_NARROWED_MODE;                                                                     // | || [A.2.1] C_NRW   ||
  flt_ok = flt_ok && (omni_algo_fmt_validate_cfg(&probe) == OMNI_ALGO_FMT_AWAIT);                                    // | || [A.2.1] C_CHK7  ||
  return (srt_ok && rng_ok && fmt_ok && flt_ok) ? OMNI_ALGO_FMT_PROCEED : OMNI_ALGO_FMT_HALT;                      // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Quad-state T4 self-audit joining Section 1 & Section 2 via meet (+1/0/-1/-2). */                          // | || [A.2.1] DOC_T4A ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status                                                           // | || [A.2.1] RET_T4A ||
omni_algo_fmt_t4_self_audit(void) OMNI_NOEXCEPT {                                                                    // | || [A.2.1] FN_T4A  ||
  return omni_algo_fmt_t4_meet(omni_algo_fmt_sec1_always_pass(true),                                                 // | || [A.2.1] T4A_1   ||
                               omni_algo_fmt_sec2_never_fail());                                                   // ==| || [A.2.1] T4A_RET ||
}                                                                                                                    // | || [A.2.1] END_T4A ||
/** @brief Boolean Leaf 2 self-audit returning true iff T4 self-audit reaches >= 0:AWAIT. */                         // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_algo_fmt_self_audit(void) OMNI_NOEXCEPT {                                     // | || [A.2.1] FN_SA   ||
  return omni_algo_fmt_t4_self_audit() >= OMNI_ALGO_FMT_AWAIT;                                                     // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Triad Gate | Z=0 ASSERTIONS ]----------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Evaluates caller cfg + 2-bit provenance against live Section 2 self-audit in 1 pass.                | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates Micro -SI execution control cleanly from Macro CPI- ground clarity without re-resolving.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Single-pass triad_gate_core_ resolves cfg once and hands resolved cfg/src up to Flight Card.        | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 0x0F/bounds ok | 0:AWAIT fallback/narrow | -1:ROLLBACK bad cfg | NULL:HALT lock breach.     | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Single-Pass Live Triad Gate Core ]----------------------------------------------------------------- | || [A.3.1] TRIAD   ||
/** @brief Single-pass Section 3 live triad gate returning resolved cfg & provenance. */                             // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_triad_gate_core_(                           // | || [A.3.1] FN_TGC1 ||
    const omnicode_algo_fmt_cfg_t *cfg,                                                                              // | || [A.3.1] FN_TGC2 ||
    omnicode_algo_fmt_source_t caller_src,                                                                           // | || [A.3.1] FN_TGC3 ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC4 ||
    omnicode_algo_fmt_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [A.3.1] FN_TGC5 ||
    omnicode_algo_fmt_source_t *OMNI_RESTRICT out_src                                                                // | || [A.3.1] FN_TGC6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC7 ||
  omnicode_algo_fmt_cfg_t tmp_cfg = OMNI_ALGO_FMT_DEFAULT_CFG;                                                       // | || [A.3.1] TG_CFG  ||
  omnicode_algo_fmt_source_t tmp_src = OMNI_ALGO_FMT_SRC_FALLBACK;                                                   // | || [A.3.1] TG_SRC  ||
  enum omnicode_algo_fmt_status rst;                                                                                 // | || [A.3.1] TG_ST   ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_ALGO_FMT_HALT);                                                                   // | || [A.3.1] TG_TRP  ||
  rst = omni_algo_fmt_resolve_cfg_from(cfg, caller_src, &tmp_cfg, &tmp_src);                                         // | || [A.3.1] TG_RES  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_ALGO_FMT_HALT, OMNI_ALGO_FMT_HALT);                                                 // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_ALGO_FMT_ROLLBACK, OMNI_ALGO_FMT_ROLLBACK);                                              // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_ALGO_FMT_PROCEED, OMNI_ALGO_FMT_PROCEED);                                                // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_ALGO_FMT_AWAIT, OMNI_ALGO_FMT_AWAIT, OMNI_ALGO_FMT_HALT);                       // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller algo_fmt policy card. */                               // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_triad_gate(                                 // | || [A.3.1] FN_TG   ||
    const omnicode_algo_fmt_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.3.1] ARG_TG  ||
  return omni_algo_fmt_triad_gate_core_(                                                                             // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_ALGO_FMT_SRC_DATA, omni_algo_fmt_sec2_never_fail() == OMNI_ALGO_FMT_PROCEED,                         // | || [A.3.1] TG_DL2  ||
      (omnicode_algo_fmt_cfg_t *)OMNI_NULL, (omnicode_algo_fmt_source_t *)OMNI_NULL);                              // ==| || [A.3.1] TG_DL3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies capstone 0x07 baton readiness for std.h hub, 4-Signal Quad & DAR_MAP coordinates.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 2 closes the 3-leaf Floor 2F DAG (0x03 | 0x04 == 0x07) without cycles.                | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 verifies cumulative mask & fmt_put_pad/hex_u64; A.4.2 maps DAR_MAP to error_codes/std.toml.   | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x07 & fmt pad/hex64 ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT err.           | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Capstone Baton Emergence Probe ]------------------------------------------------------ | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking capstone 0x07 baton & hex64/pad formatter seam. */                     // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status                                                           // | || [A.4.1] RET_EDG ||
omni_algo_fmt_edge_probe(void) OMNI_NOEXCEPT {                                                                       // | || [A.4.1] FN_EDG  ||
  char pbuf[OMNI_ALGO_VEC_MED_BUF];                                                                                  // | || [A.4.1] E_BUF   ||
  omnicode_fmt_buf_t fb;                                                                                             // | || [A.4.1] E_FB    ||
  bool ok = false;                                                                                                   // | || [A.4.1] E_OK    ||
  omni_zero_bytes(pbuf, sizeof(pbuf));                                                                               // | || [A.4.1] E_ZB    ||
  omni_zero_bytes(&fb, sizeof(fb));                                                                                  // | || [A.4.1] E_ZF    ||
  ok = ((uint32_t)OMNI_ALGO_FMT_BATON_BIT == 0x04U)                                                                  // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_ALGO_FMT_CUMULATIVE_MASK == 0x07U)                                                          // | || [A.4.1] E_OK1B  ||
      && (omni_fmt_buf_init(&fb, pbuf, sizeof(pbuf)) == OMNI_ALGO_FMT_PROCEED)                                       // | || [A.4.1] E_OK2   ||
      && (omni_fmt_put_pad(&fb, '0', 2U) == OMNI_ALGO_FMT_PROCEED)                                                   // | || [A.4.1] E_OK3   ||
      && (omni_fmt_put_hex_u64(&fb, OMNI_SPLITMIX64_VEC_SEED1) == OMNI_ALGO_FMT_PROCEED)                             // | || [A.4.1] E_OK4   ||
      && (fb.len == 18U) && (pbuf[0] == '0') && (pbuf[1] == '0')                                                     // | || [A.4.1] E_OK5   ||
      && (pbuf[2] == '1') && (pbuf[17] == '0');                                                                      // | || [A.4.1] E_OK5B  ||
  return ok ? OMNI_ALGO_FMT_PROCEED : OMNI_ALGO_FMT_HALT;                                                          // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x06AD..0x06B3) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> sort, bsearch hit, SplitMix64 & fmt ok | 0:CATCH -> bsearch miss/narrow (0x06B3)       | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> sort span/fmt trunc/bad cmp (0x06AF..B2) | NULL:TRIP -> void/BOUND_LOCK (0x06AD..AE)   | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=algo_fmt.h:O.3..4   | res=R20 | code=T0.F2F.ALGO_FMT.BOUND_LOCK_BREACH | 0xF3       | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=algo_fmt.h:B.1..3   | res=R10 | code=T0.F2F.ALGO_FMT.VOID_REV | 0xFF                | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=algo_fmt.h:fmt_buf  | res=R15 | code=T0.F2F.ALGO_FMT.FMT_BUFFER_TRUNCATED | 0xF9    | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=std.h        | res=R5  | code=T0.F2F.ALGO_FMT.SORT_SPAN_OR_ELEM_OVERFLOW | 0xF9     | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Macro Clarity, Audit Verdict & Proof Sheet | Z=0 PROOF_SHEET ]---------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Macro CPI- clarity, composite audit_verdict() & Valid/Sound proof sheet summary.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives Block 5 Flight Card & Floor 2F std.h hub one clean capstone ground verdict over 0x07.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Checks Leaf 1 ring_bitset readiness once and meets A.1..A.4 verdicts without redundant sweeps.      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Upstream Readiness Helper, Macro Clarity & Composite Audit Verdict ]------------------------------- | || [A.5.1] PROOF   ||
/** @brief Internal single-check upstream readiness probe (Leaf 1 ring_bitset.h 0x03). */                            // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_algo_fmt_upstreams_ready_(void) OMNI_NOEXCEPT {                               // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_RING_BITSET_SEALED != 0U)                                                                   // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_RING_BITSET_CUMULATIVE_MASK == (uint32_t)OMNI_ALGO_FMT_UPSTREAM_MASK)                       // | || [A.5.1] UPR_2   ||
      && omni_ring_bitset_is_ready();                                                                              // ==| || [A.5.1] UPR_3   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/edge & Leaf 1 upstream on CPI- rail. */                      // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_cpi_signal                                                       // | || [A.5.1] RET_MAC ||
omni_algo_fmt_macro_clarity(void) OMNI_NOEXCEPT {                                                                    // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_algo_fmt_upstreams_ready_();                                                               // | || [A.5.1] MAC_UP  ||
  enum omnicode_algo_fmt_status s24;                                                                                 // | || [A.5.1] MAC_24  ||
  enum omnicode_algo_fmt_status s_ground;                                                                            // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_ALGO_FMT_CPI_TRIP);                                                                 // | || [A.5.1] MAC_TRP ||
  s24 = omni_algo_fmt_t4_meet(omni_algo_fmt_sec2_never_fail(), omni_algo_fmt_edge_probe());                          // | || [A.5.1] MAC_C1  ||
  s_ground = omni_algo_fmt_t4_meet(omni_algo_fmt_sec1_always_pass(true), s24);                                       // | || [A.5.1] MAC_CGN ||
  return omni_algo_fmt_macro_from_ground(s_ground);                                                                // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 algo_fmt proof sections & Twin-Rail ground via T4 meet-lattice. */                          // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_audit_verdict(                              // | || [A.5.1] FN_VRD  ||
    const omnicode_algo_fmt_cfg_t *cfg) OMNI_NOEXCEPT {                                                              // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_algo_fmt_upstreams_ready_();                                                               // | || [A.5.1] VRD_UP  ||
  const enum omnicode_algo_fmt_status s1 = OMNI_CATCH_OR(                                                            // | || [A.5.1] RUN_S1A ||
      up_ok, omni_algo_fmt_sec1_always_pass(true), OMNI_ALGO_FMT_HALT);                                              // | || [A.5.1] RUN_S1B ||
  const enum omnicode_algo_fmt_status s2 = omni_algo_fmt_sec2_never_fail();                                          // | || [A.5.1] RUN_S2  ||
  const enum omnicode_algo_fmt_status s3 = omni_algo_fmt_triad_gate_core_(                                           // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_ALGO_FMT_SRC_DATA, s2 == OMNI_ALGO_FMT_PROCEED,                                                      // | || [A.5.1] RUN_S3B ||
      (omnicode_algo_fmt_cfg_t *)OMNI_NULL, (omnicode_algo_fmt_source_t *)OMNI_NULL);                                // | || [A.5.1] RUN_S3C ||
  const enum omnicode_algo_fmt_status s4 = omni_algo_fmt_edge_probe();                                               // | || [A.5.1] RUN_S4  ||
  const enum omnicode_algo_fmt_status s24 = omni_algo_fmt_t4_meet(s2, s4);                                           // | || [A.5.1] VRD_24  ||
  const enum omnicode_algo_fmt_status gnd = omni_algo_fmt_t4_meet(s1, s24);                                          // | || [A.5.1] VRD_GN  ||
  const enum omnicode_algo_fmt_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                 // | || [A.5.1] VRD_M1  ||
      up_ok, omni_algo_fmt_macro_from_ground(gnd), OMNI_ALGO_FMT_CPI_TRIP);                                          // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_algo_fmt_t4_meet(omni_algo_fmt_cpi_to_si(macro_cpi), s3), OMNI_ALGO_FMT_HALT);                   // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves sorting handles duplicates and negatives, SplitMix64 matches published values,  : || [A.6] HUMAN     ||
// ||   :   and text formatting rolls back cleanly on overflow without leaking partial strings or heap allocations.     : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 4x4 bench pinning 10 static calipers, 1 OMNI_TRIPWIRE,      : || [A.6] ENGINE    ||
// ||   :   heapsort/insertion/bsearch, SplitMix64 vectors, INT64_MIN, atomic fmt rollback, 0x06AD..06B3 & DAR_MAP.     : || [A.6] ENGINE+   ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (0x07 baton -> std.h hub).    | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Algo/Fmt Execution & 20B Flight Card | Z=0 EXECUTION ]-------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready().  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures capstone baton 0x07 passes to std.h only after Leaf 0..2 proofs & upstreams clear.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & exports omni_algo_fmt_is_ready().          | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 2 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_flight_card_resolved_(                      // | || [C.1.1] FN_FCR1 ||
    const omnicode_algo_fmt_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FCR2 ||
    omnicode_algo_fmt_source_t caller_src,                                                                           // | || [C.1.1] FN_FCR2S||
    omnicode_algo_fmt_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [C.1.1] FN_FCR3 ||
    omnicode_algo_fmt_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_FCR4 ||
    omnicode_algo_fmt_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_algo_fmt_cfg_t res_cfg = OMNI_ALGO_FMT_DEFAULT_CFG;                                                       // | || [C.1.1] RES_CF  ||
  omnicode_algo_fmt_source_t res_src = OMNI_ALGO_FMT_SRC_FALLBACK;                                                   // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_algo_fmt_upstreams_ready_();                                                               // | || [C.1.1] UP_OK   ||
  const enum omnicode_algo_fmt_status s1 = OMNI_CATCH_OR(                                                            // | || [C.1.1] RUN_S1A ||
      up_ok, omni_algo_fmt_sec1_always_pass(true), OMNI_ALGO_FMT_HALT);                                              // | || [C.1.1] RUN_S1B ||
  const enum omnicode_algo_fmt_status s2 = omni_algo_fmt_sec2_never_fail();                                          // | || [C.1.1] RUN_S2  ||
  const enum omnicode_algo_fmt_status s3 = omni_algo_fmt_triad_gate_core_(                                           // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_ALGO_FMT_PROCEED, &res_cfg, &res_src);                                             // | || [C.1.1] RUN_S3B ||
  const enum omnicode_algo_fmt_status s4 = omni_algo_fmt_edge_probe();                                               // | || [C.1.1] RUN_S4  ||
  const enum omnicode_algo_fmt_status s24 = omni_algo_fmt_t4_meet(s2, s4);                                           // | || [C.1.1] RUN_24  ||
  const enum omnicode_algo_fmt_status gnd = omni_algo_fmt_t4_meet(s1, s24);                                          // | || [C.1.1] RUN_GN  ||
  const enum omnicode_algo_fmt_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                 // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_algo_fmt_macro_from_ground(gnd), OMNI_ALGO_FMT_CPI_TRIP);                                          // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_algo_fmt_status final_st = OMNI_CATCH_OR(                                                      // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_algo_fmt_t4_meet(omni_algo_fmt_cpi_to_si(macro_cpi), s3), OMNI_ALGO_FMT_HALT);                     // | || [C.1.1] TWIN_M2 ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_algo_fmt_t4_meet(final_st, OMNI_ALGO_FMT_ROLLBACK);                                                  // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_ALGO_FMT_AWAIT)) {                                                                  // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_ALGO_FMT_CUMULATIVE_MASK;                                                             // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_ALGO_FMT_INTERFACE_REV;                                                   // | || [C.1.1] ST_REV  ||
  out_card->max_sort_elems = res_cfg.max_sort_elems;                                                                 // | || [C.1.1] ST_SRT  ||
  out_card->max_fmt_bytes = res_cfg.max_fmt_bytes;                                                                   // | || [C.1.1] ST_FMT  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_ALGO_FMT_UPSTREAM_MASK;                                                    // | || [C.1.1] ST_UPM  ||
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
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_flight_card_from(                           // | || [C.1.1] FN_FCF1 ||
    const omnicode_algo_fmt_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FCF2 ||
    omnicode_algo_fmt_source_t caller_src,                                                                           // | || [C.1.1] FN_FCF3 ||
    omnicode_algo_fmt_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_algo_fmt_flight_card_resolved_(cfg, caller_src,                                                        // | || [C.1.1] FCF_DL1 ||
      (omnicode_algo_fmt_cfg_t *)OMNI_NULL, (omnicode_algo_fmt_source_t *)OMNI_NULL, out_card);                    // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 2 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x07 baton. */                    // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_flight_card(                                // | || [C.1.1] FN_FC1  ||
    const omnicode_algo_fmt_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FC2  ||
    omnicode_algo_fmt_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_algo_fmt_flight_card_from(cfg, OMNI_ALGO_FMT_SRC_DATA, out_card);                                    // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_execute_from(                               // | || [C.1.1] FN_EF1  ||
    const omnicode_algo_fmt_cfg_t *cfg,                                                                              // | || [C.1.1] FN_EF2  ||
    omnicode_algo_fmt_source_t caller_src,                                                                           // | || [C.1.1] FN_EF2S ||
    omnicode_algo_fmt_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] FN_EF3  ||
    omnicode_algo_fmt_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EF4  ||
    omnicode_algo_fmt_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_algo_fmt_flight_card_t card;                                                                              // | || [C.1.1] EX_CRD  ||
  omnicode_algo_fmt_cfg_t res_cfg = OMNI_ALGO_FMT_DEFAULT_CFG;                                                       // | || [C.1.1] EX_RCF  ||
  omnicode_algo_fmt_source_t res_src = OMNI_ALGO_FMT_SRC_FALLBACK;                                                   // | || [C.1.1] EX_RSR  ||
  const enum omnicode_algo_fmt_status card_st =                                                                      // | || [C.1.1] EX_BL1  ||
      omni_algo_fmt_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                               // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_ALGO_FMT_HALT);                                             // | || [C.1.1] EX_WHL  ||
    const enum omnicode_algo_fmt_status final_st =                                                                   // | || [C.1.1] EX_NR1  ||
        omni_algo_fmt_t4_meet(card_st, OMNI_ALGO_FMT_ROLLBACK);                                                      // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_ALGO_FMT_HALT, OMNI_ALGO_FMT_ROLLBACK);                     // | || [C.1.1] EX_NM1  ||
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
/** @brief Sandwich-Effect closing gate routing through Block 4 Flight Card before commit. */                        // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_algo_fmt_status omni_algo_fmt_execute(                                    // | || [C.1.1] FN_EX1  ||
    const omnicode_algo_fmt_cfg_t *cfg,                                                                              // | || [C.1.1] FN_EX2  ||
    omnicode_algo_fmt_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] FN_EX3  ||
    omnicode_algo_fmt_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EX4  ||
    omnicode_algo_fmt_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_algo_fmt_execute_from(cfg, OMNI_ALGO_FMT_SRC_DATA, out_cfg, out_src, out_card);                      // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x07 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_algo_fmt_is_ready(void) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_RDY  ||
  const omnicode_algo_fmt_cfg_t act_cfg = OMNI_ALGO_FMT_DEFAULT_CFG;                                                 // | || [C.1.1] RDY_CF  ||
  omnicode_algo_fmt_flight_card_t card;                                                                              // | || [C.1.1] RDY_CD  ||
  const enum omnicode_algo_fmt_status st = omni_algo_fmt_flight_card(&act_cfg, &card);                               // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_ALGO_FMT_AWAIT) && (card.commit_ok != 0U)                                                       // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_ALGO_FMT_CUMULATIVE_MASK);                                              // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes & Downstream Baton Consumers ]-----------------------| || [C.1.2] OMITTED ||
// || | [OMITTED] Pure header-only Floor 2F Leaf 2 exports zero .c TUs; 0x07 capstone baton -> std.h, fs/, vault/.      | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) cleanly via meet.         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, sort/PRNG/fmt ok; pass baton 0x07 )         | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> bsearch miss, fallback or narrowed 0x06B3 )     | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> sort span, fmt trunc, bad cmp 0x06AF..B2 ) | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> void rev, disarmed BOUND_LOCK or Leaf 1 breach 0x06AD..AE) | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Completion Latches, and Extern-C Closure | Z=0 RECORD ]----------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports HEADER_ID/SEALED & closes extern "C".        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives std.h hub and GAS/NASM probes an ASM-safe 0x07 capstone latch while closing C++ cleanly.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + HEADER_ID + OMNI_ALGO_FMT_SEALED; C.3.2 closes extern "C" under !ASM.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & ASM-Safe Completion Latch ]------------------------------ | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[std.h (0x07), fs/, vault/, cornerstone]             | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2F Leaf 2 header identity seal matching Block 1 @id. */                           // | || [C.3.1] DOC_ID  ||
#define OMNI_ALGO_FMT_HEADER_ID "omnicode.track0.bedrock.std.algo_fmt.h"                                             // | || [C.3.1] SEAL_ID ||
/** @brief ASM-safe Floor 2F Leaf 2 completion latch proving capstone algo_fmt.h sealed cleanly. */                  // | || [C.3.1] DOC_SL  ||
#define OMNI_ALGO_FMT_SEALED OMNI_U_CONST(1)                                                                       // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: C++ Extern-C Linkage Closure (!__ASSEMBLER__) ]---------------------------------------------------  | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_CLS ||
}                                                                                                                    // | || [C++] END_EXT   ||
#endif                                                                                                               // | || [C++] END_CPP   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.3.2] ASM_END ||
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
// ||   : WHY Everyday Builders: Search, O(1)-stack sorting, repeatable SplitMix64 streams & atomic ASCII formatting    : || [C.5] HUMAN     ||
// ||   :   are sealed cleanly without libc, recursion, or heap calls, ready for Floor 2F std.h hub to close 0x07.      : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Capstone Leaf 2 (0x04->0x07) binds 11 static calipers, 0x06AD..06B3 DAR : || [C.5] ENGINE    ||
// ||   :   and 20B Flight Card, exporting HEADER_ID/SEALED and closing extern "C" cleanly ahead of std/std.h.          : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, sort/PRNG/fmt ok, capstone baton 0x07 out.        : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; bsearch miss, fallback or narrow mode (0x06B3). : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; sort span, fmt trunc or bad cfg refused (0x06AF..B2). : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; BOUND_LOCK off, void rev or Leaf 1 breach locked (0x06AD..06AE). : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key 2 Chronicles 2:5 (open:WEB) [C46.40[-0000]]                                              : || [C.5] 3RD_KEY   ||
// ||   :   "The house which I build is great; for great is our God above all gods."                                    : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_STD_ALGO_FMT_H */
