// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2A Leaf 0 Tryte5 Alphabet & Sentinel Byte Codes (0xF3..0xFF) | OUTER HULL   || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 2A Leaf 0 Tryte5 Radix 243 & Control Byte Alphabet (codes.h) ]================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/sentinels/codes.h                  | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.sentinels.codes.h                                                        | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 2A Leaf 0 (Tryte5 Radix 0..242 vs Control Plane 243..255 Byte Codes)     | ||                 ||
// || | @archetype     bedrock_header | atomic_sentinel_leaf_0                                                          | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.3 VER   ||
// || | @version       0.1.3-dev                                                                                        | ||                 ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | ||                 ||
// || | @interface_rev Rev 5                                                                                            | ||                 ||
// || | @created       2026-11-27                                                                                       | ||                 ||
// || | @updated       2026-11-27                                                                                       | ||                 ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | ||                 ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS ]----------------------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Tryte5 Out-of-Band Control Plane                                                | ||                 ||
// || | @role          Isolate 0..242 Payload Radix, Binary Bridge & 0xF3..0xFF Sentinel Byte Pins Below Dispatch/Table | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2A Leaf 0)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 Freestanding                                              | ||                 ||
// || | @scale         O(1) branchless byte-plane predicate (`<= 242` data vs `>= 243` sentinel control)                | ||                 ||
// || | @seams         in: bedrock/prelude.h | out: sentinels/{dispatch,table}.h, sentinels.h, scan.h                   | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | ||                 ||
// || |                2. Depends strictly on Floor 0 prelude.h; ZERO reverse #include of scan.h or upper layers.       | ||                 ||
// || |                3. Payload 0..242 (3^5=243) & out-of-band sentinels 243..255 cleanly partition all 256 octets.   | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Samuel 18:24                                                                                 : || [KJV 0] ANCHOR  ||
// ||   :   "And David sat between the two gates: and the watchman went up to the roof over the gate unto the wall,"    : ||                 ||
// ||   :   [C34.240[++++-]]                                                                                            : ||                 ||
// ||   : @scripture_web 2 Kings 11:6                                                                                   : || [WEB +1] LIGHT  ||
// ||   :   "A third part shall be at the gate Sur; and a third part at the gate behind the guard: so shall you keep"   : ||                 ||
// ||   :   "the watch of the house, and be a barrier." [C40.115[00-+0]]                                                : ||                 ||
// ||   : @principle     Tryte5 sentinel bytes stay guarded above the payload gate so control codes never blur as data  : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d9e47f4d09107668ce1cef3f:39b3f99fca38319490d2c6ffc8300cd18606fdf925632eb5      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Reserves byte values 243..255 as dedicated stop lights above regular data (0..242)   : || [M.8] HUMAN     ||
// ||   :     so scanner inputs can inspect exact trap bytes cleanly without loading full descriptor tables.            : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2A Leaf 0 isolating ASM/C/C++ Tryte5 radix bounds, 13    : || [M.8] ENGINE    ||
// ||   :     sentinel byte constants (0xF3..0xFF), and O(1) plane classifiers from dispatch LUT and SentinelTable pods.: ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tryte5 Radix & 0xF3..0xFF Codes    | [Z:+1] OPN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Radix & Codes | O.4 OMIT | O.5 Model | O.6 Gate                    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_SENTINELS_CODES_H                                                                    // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_SENTINELS_CODES_H                                                                    // | || [PIN] GUARD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Floor 0 Prelude Intake & Extern C Firewall | Z=0 FIREWALL ]--------------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                         // | || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Tryte5 Radix, Bridge & 0xF3..0xFF Sentinel Byte Pins | Z=0 PINS ]-----------------------------+ || [O.3] PINS      ||
/** @brief Track 0 Floor 2A sentinels ABI revision pinned to Rev 5. */                                               // | || [O.3] DOC_REV   ||
#define OMNI_SENTINELS_INTERFACE_REV OMNI_U_CONST(5)                                                                 // | || [O.3] REV5      ||
/** @brief Balanced trits packed per Tryte5 byte (5). */                                                             // | || [O.3] DOC_TRITS ||
#define OMNI_TRYTE5_TRITS OMNI_U_CONST(5)                                                                            // | || [O.3] TRITS     ||
/** @brief Payload states per Tryte5 byte (3^5 = 243). */                                                            // | || [O.3] DOC_RADIX ||
#define OMNI_TRYTE5_RADIX OMNI_U_CONST(243)                                                                          // | || [O.3] RADIX     ||
/** @brief Minimum signed balanced 5-trit value (-121). */                                                           // | || [O.3] DOC_SMIN  ||
#define OMNI_TRYTE5_SIGNED_MIN (-121)                                                                                // | || [O.3] SMIN      ||
/** @brief Maximum signed balanced 5-trit value (+121). */                                                           // | || [O.3] DOC_SMAX  ||
#define OMNI_TRYTE5_SIGNED_MAX 121                                                                                   // | || [O.3] SMAX      ||
/** @brief Lowest Tryte5 data payload byte (0). */                                                                   // | || [O.3] DOC_DMIN  ||
#define OMNI_TRYTE5_DATA_MIN OMNI_U_CONST(0)                                                                         // | || [O.3] DMIN      ||
/** @brief Highest Tryte5 data payload byte (242). */                                                                // | || [O.3] DOC_DMAX  ||
#define OMNI_TRYTE5_DATA_MAX OMNI_U_CONST(242)                                                                       // | || [O.3] DMAX      ||
/** @brief Lowest reserved sentinel control byte (243 / 0xF3). */                                                    // | || [O.3] DOC_STMIN ||
#define OMNI_TRYTE5_SENTINEL_MIN OMNI_U_CONST(243)                                                                   // | || [O.3] STMIN     ||
/** @brief Highest reserved sentinel control byte (255 / 0xFF). */                                                   // | || [O.3] DOC_STMAX ||
#define OMNI_TRYTE5_SENTINEL_MAX OMNI_U_CONST(255)                                                                   // | || [O.3] STMAX     ||
/** @brief Total contiguous out-of-band sentinel bytes (13). */                                                      // | || [O.3] DOC_SCNT  ||
#define OMNI_TRYTE5_SENTINEL_COUNT OMNI_U_CONST(13)                                                                  // | || [O.3] SCNT      ||
/** @brief Balanced trits needed for lossless binary bridge (6). */                                                  // | || [O.3] DOC_BRTR  ||
#define OMNI_TRYTE5_BRIDGE_TRITS OMNI_U_CONST(6)                                                                     // | || [O.3] BRTR      ||
/** @brief Balanced states in 6-trit lossless binary bridge (3^6 = 729). */                                          // | || [O.3] DOC_BRST  ||
#define OMNI_TRYTE5_BRIDGE_STATES OMNI_U_CONST(729)                                                                  // | || [O.3] BRST      ||
/** @brief Sentinel 243 (0xF3): immediate protective halt on unrecoverable breach. */                                // | || [O.3] DOC_F3    ||
#define OMNI_SENTINEL_HALT OMNI_U_CONST(0xF3)                                                                        // | || [O.3] CODE_F3   ||
/** @brief Sentinel 244 (0xF4): active contradiction; revert step and repair. */                                     // | || [O.3] DOC_F4    ||
#define OMNI_SENTINEL_ROLLBACK OMNI_U_CONST(0xF4)                                                                    // | || [O.3] CODE_F4   ||
/** @brief Sentinel 245 (0xF5): neutral pause awaiting review or clock alignment. */                                 // | || [O.3] DOC_F5    ||
#define OMNI_SENTINEL_AWAIT OMNI_U_CONST(0xF5)                                                                       // | || [O.3] CODE_F5   ||
/** @brief Sentinel 246 (0xF6): prerequisites verified; forward progression cleared. */                              // | || [O.3] DOC_F6    ||
#define OMNI_SENTINEL_PROCEED OMNI_U_CONST(0xF6)                                                                     // | || [O.3] CODE_F6   ||
/** @brief Sentinel 247 (0xF7): cross-domain escape guarding VX02/UTF-8 headers. */                                  // | || [O.3] DOC_F7    ||
#define OMNI_SENTINEL_ESCAPE_DOMAIN OMNI_U_CONST(0xF7)                                                               // | || [O.3] CODE_F7   ||
/** @brief Trap 248 (0xF8): MMIO, PCI, UART, or bus alignment/ack fault. */                                          // | || [O.3] DOC_F8    ||
#define OMNI_TRAP_BUS OMNI_U_CONST(0xF8)                                                                             // | || [O.3] CODE_F8   ||
/** @brief Trap 249 (0xF9): arena, ring-queue, or register bounds ceiling breach. */                                 // | || [O.3] DOC_F9    ||
#define OMNI_TRAP_BOUNDS OMNI_U_CONST(0xF9)                                                                          // | || [O.3] CODE_F9   ||
/** @brief Trap 250 (0xFA): asynchronous hardware IRQ or cooperative yield. */                                       // | || [O.3] DOC_FA    ||
#define OMNI_TRAP_IRQ_PREEMPT OMNI_U_CONST(0xFA)                                                                     // | || [O.3] CODE_FA   ||
/** @brief Trap 251 (0xFB): FNV-1a checksum, ECC, or wire-sector CRC failure. */                                     // | || [O.3] DOC_FB    ||
#define OMNI_TRAP_PARITY_CRC OMNI_U_CONST(0xFB)                                                                      // | || [O.3] CODE_FB   ||
/** @brief Trap 252 (0xFC): monotonic clock stall or watchdog loop trip. */                                          // | || [O.3] DOC_FC    ||
#define OMNI_TRAP_WATCHDOG OMNI_U_CONST(0xFC)                                                                        // | || [O.3] CODE_FC   ||
/** @brief Trap 253 (0xFD): battery critical, thermal ceiling, or power throttle. */                                 // | || [O.3] DOC_FD    ||
#define OMNI_TRAP_THERMAL_POWER OMNI_U_CONST(0xFD)                                                                   // | || [O.3] CODE_FD   ||
/** @brief Trap 254 (0xFE): reserved future hardware fault slot. */                                                  // | || [O.3] DOC_FE    ||
#define OMNI_TRAP_RESERVED OMNI_U_CONST(0xFE)                                                                        // | || [O.3] CODE_FE   ||
/** @brief Sentinel 255 (0xFF): universal Void/NULL matching FaithNet 0xFF. */                                       // | || [O.3] DOC_FF    ||
#define OMNI_SENTINEL_NULL OMNI_U_CONST(0xFF)                                                                        // | || [O.3] CODE_FF   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: [OMITTED] Domain Ontology & POD Structs | Z=0 DEFERRED TO dispatch.h & table.h ]-----------------------+ || [O.4] OMITTED   ||
// ||   : T4/Band dispatch LUT & SentinelTable POD structs belong cleanly in Leaf 1 (dispatch.h) and Leaf 2 (table.h).  : ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Defines the boundary between normal packed data (0..242) and sentinel codes (243..255).: || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure ASM/C/C++ numeric gate keeping lower Floor 2 primitives acyclic.   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|rooms=O.1..O.6|omit=O.4                            : || [O.6] POSTURE2  ||
// ||   : Radix 243 bounds & 13 sentinel byte pins locked across ASM/C/C++; yielding to Block 3 plane predicates.       : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | O(1) Tryte5 Plane Predicates             | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Payload vs Sentinel Predicates | [B.2] WHY & Contract                             || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.2) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square] Payload & Sentinel Predicates : `omni_is_tryte5_data`, `omni_is_data_byte`, `is_sentinel_byte`.| || [B.0] ITEM_1    ||
// || | - [B.2] {Circle} WHY & @body_contract          : Pure Y-Space boundary checks without LUT or table overhead.    | || [B.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] O(1) Tryte5 Payload vs Sentinel Control Plane Predicates | Z=0 PLANE GATE ]-------------------+ || [B.1] PLANE     ||
/// @brief Returns true when byte_val falls in the packed Tryte5 payload range (0..242).                             // | || [B.1] DOC_TRY1  ||
/// @note Everyday: Checks whether a byte carries normal data instead of a reserved stop code.                       // | || [B.1] DOC_TRY2  ||
/// @note Systems: Branchless check against OMNI_TRYTE5_DATA_MAX (242) matching is_tryte5_data.                      // | || [B.1] DOC_TRY3  ||
/// @param[in] byte_val Candidate byte value (0..255).                                                               // | || [B.1] DOC_TRY4  ||
/// @return True iff byte_val lies in 0..=242 (valid Tryte5 data payload).                                           // | || [B.1] DOC_TRY5  ||
OMNI_NODISCARD static inline bool omni_is_tryte5_data(uint8_t byte_val) OMNI_NOEXCEPT {                              // | || [B.1] FN_TRY5   ||
  return byte_val <= (uint8_t)OMNI_TRYTE5_DATA_MAX;                                                                  // | || [B.1] RET_TRY5  ||
}                                                                                                                    // | || [B.1] END_TRY5  ||
/// @brief Returns true when byte_val is valid data payload (alias for omni_is_tryte5_data).                         // | || [B.1] DOC_DAT1  ||
/// @note Everyday: Confirms byte_val belongs safely inside the regular data range (0..242).                         // | || [B.1] DOC_DAT2  ||
/// @note Systems: Matches Rust `is_data_byte(b)` directly atop Leaf 0 pins.                                         // | || [B.1] DOC_DAT3  ||
/// @param[in] byte_val Candidate byte value (0..255).                                                               // | || [B.1] DOC_DAT4  ||
/// @return True iff byte_val <= OMNI_TRYTE5_DATA_MAX (242).                                                         // | || [B.1] DOC_DAT5  ||
OMNI_NODISCARD static inline bool omni_is_data_byte(uint8_t byte_val) OMNI_NOEXCEPT {                                // | || [B.1] FN_DATA   ||
  return omni_is_tryte5_data(byte_val);                                                                              // | || [B.1] RET_DATA  ||
}                                                                                                                    // | || [B.1] END_DATA  ||
/// @brief Returns true when byte_val belongs to the out-of-band sentinel plane (243..255).                          // | || [B.1] DOC_SNT1  ||
/// @note Everyday: Detects stop lights, escapes & fault traps separate from regular data.                           // | || [B.1] DOC_SNT2  ||
/// @note Systems: Disjoint complement of omni_is_tryte5_data (`>= 243 / 0xF3`).                                     // | || [B.1] DOC_SNT3  ||
/// @param[in] byte_val Candidate byte value (0..255).                                                               // | || [B.1] DOC_SNT4  ||
/// @return True iff byte_val lies in 243..=255 (out-of-band sentinel plane).                                        // | || [B.1] DOC_SNT5  ||
OMNI_NODISCARD static inline bool omni_is_sentinel_byte(uint8_t byte_val) OMNI_NOEXCEPT {                            // | || [B.1] FN_SENT   ||
  return byte_val >= (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;                                                              // | || [B.1] RET_SENT  ||
}                                                                                                                    // | || [B.1] END_SENT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.2: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.2 WHY  ||
// ||   : For Everyday Builders: Keeps payload-vs-sentinel rules compact so every byte gate checks cleanly in 1 step.   : || [B.2] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure Y-Space constants & branchless predicates without scan or LUT deps.: || [B.2] ENGINE    ||
// ||   : @body_contract archetype=operational|subsystems=2|zero_heap=true|omni_null=true|no_leak=true                  : || [B.2] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Radix Pins & Triad Gate | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Codes DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static Radix Calipers : 5 OMNI_STATIC_ASSERT pins lock 0..242 vs 243..255, 256 & 0xFF.       | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `omni_sentinels_codes_self_audit` proves clean byte partition.       | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : Live OMNI_TRIPWIRE & codes triad gate (+1/0/-1/NULL).                | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Contract Handshake    : Clean Leaf 0 DAR closure before dispatch.h & Closing.                | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Five Compile-Time Tryte5 Alphabet & 0xFF Parity Pins | Z=0 CALIBERS ]-------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA1_OPEN  ||
    (OMNI_TRYTE5_DATA_MAX + 1U) == OMNI_TRYTE5_SENTINEL_MIN,                                                         // | || [A.1] SA1_COND  ||
    codes_tryte5_disjoint_split,                                                                                     // | || [A.1] SA1_NAME  ||
    "Tryte5 payload range 0..242 must abut sentinel range 243..255 cleanly"                                          // | || [A.1] SA1_MSG   ||
);                                                                                                                 // ==| || [A.1] SA1_END   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA2_OPEN  ||
    (OMNI_TRYTE5_SENTINEL_MAX - OMNI_TRYTE5_SENTINEL_MIN + 1U) == OMNI_TRYTE5_SENTINEL_COUNT,                        // | || [A.1] SA2_COND  ||
    codes_tryte5_sentinel_span,                                                                                      // | || [A.1] SA2_NAME  ||
    "Sentinel plane 243..255 must occupy exactly 13 bytes"                                                           // | || [A.1] SA2_MSG   ||
);                                                                                                                 // ==| || [A.1] SA2_END   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA3_OPEN  ||
    OMNI_SENTINEL_NULL == 0xFFU,                                                                                     // | || [A.1] SA3_COND  ||
    codes_tryte5_faithnet_null_parity,                                                                               // | || [A.1] SA3_NAME  ||
    "Sentinel 255 (0xFF) must match FaithNet TritNullSentinel exactly"                                               // | || [A.1] SA3_MSG   ||
);                                                                                                                 // ==| || [A.1] SA3_END   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA4_OPEN  ||
    (OMNI_TRYTE5_RADIX + OMNI_TRYTE5_SENTINEL_COUNT) == 256U,                                                        // | || [A.1] SA4_COND  ||
    codes_tryte5_full_byte_partition,                                                                                // | || [A.1] SA4_NAME  ||
    "Tryte5 243 data states plus 13 sentinels must fill all 256 byte slots"                                          // | || [A.1] SA4_MSG   ||
);                                                                                                                 // ==| || [A.1] SA4_END   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] SA5_OPEN  ||
    (OMNI_TRYTE5_SIGNED_MAX - OMNI_TRYTE5_SIGNED_MIN + 1) == (int)OMNI_TRYTE5_RADIX,                                 // | || [A.1] SA5_COND  ||
    codes_tryte5_signed_symmetry,                                                                                    // | || [A.1] SA5_NAME  ||
    "Balanced Tryte5 signed bounds [-121..+121] must span 243 states cleanly"                                        // | || [A.1] SA5_MSG   ||
);                                                                                                                 // ==| || [A.1] SA5_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Codes Partition Self-Audit | Z=0 RUNTIME PROBE ]----------------------------+ || [A.2] AUDIT     ||
/// @brief Verify compiled Tryte5 payload vs sentinel boundary predicates cleanly.                                   // | || [A.2] DOC_SA1   ||
/// @note Everyday: Checks 242/243 seam and 0xFF null sentinel without heap memory.                                  // | || [A.2] DOC_SA2   ||
/// @note Systems: Audits omni_is_tryte5_data, omni_is_data_byte & omni_is_sentinel_byte.                            // | || [A.2] DOC_SA3   ||
/// @return True when payload 0..242 and sentinel 243..255 partition checks pass cleanly.                            // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_sentinels_codes_self_audit(void) OMNI_NOEXCEPT {                              // | || [A.2] FN_SELF   ||
  const bool data_ok = omni_is_tryte5_data(0U) && omni_is_data_byte(242U)                                            // | || [A.2] CHK_DAT1  ||
      && !omni_is_tryte5_data(243U) && !omni_is_data_byte(255U);                                                     // | || [A.2] CHK_DAT2  ||
  const bool sent_ok = !omni_is_sentinel_byte(0U) && !omni_is_sentinel_byte(242U)                                    // | || [A.2] CHK_SNT1  ||
      && omni_is_sentinel_byte(243U) && omni_is_sentinel_byte(255U);                                                 // | || [A.2] CHK_SNT2  ||
  return data_ok && sent_ok;                                                                                         // | || [A.2] SELF_DONE ||
}                                                                                                                    // | || [A.2] END_SELF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Byte Gate Catch / Throw / Tripwire Interlock | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch: 243..255 | Throw: payload byte | Tripwire: OMNI_TRIPWIRE_GATE (+1/0/-1/NULL)                           : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_SENTINELS_INTERFACE_REV == OMNI_U_CONST(5)) && (OMNI_SENTINEL_HALT == 0xF3U),                              // | || [A.3] WIRE_2    ||
    sentinels_codes_rev_wire,                                                                                        // | || [A.3] WIRE_3    ||
    "Tripwire: Floor 2A codes header must pin Rev 5 and HALT=0xF3 cleanly"                                           // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Rate byte against sentinel gate via Catch / Throw / Tripwire (+1, 0, -1, NULL=-2).                        // | || [A.3] DOC_TG1   ||
/// @param[in] byte_val Candidate byte value (0..255).                                                               // | || [A.3] DOC_TG2   ||
/// @return +1 (PROCEED), 0 (other sentinel await), -1 (payload rollback), or -2 (halt on drift).                    // | || [A.3] DOC_TG3   ||
OMNI_NODISCARD static inline int omni_sentinels_codes_triad_gate(uint8_t byte_val) OMNI_NOEXCEPT {                   // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(omni_sentinels_codes_self_audit(), -2);                                                         // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(!omni_is_sentinel_byte(byte_val), -1);                                                               // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(byte_val == (uint8_t)OMNI_SENTINEL_PROCEED, 1, 0);                                            // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] TG_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms 0..242 data bytes never collide with 243..255 stop codes before loading LUTs. : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 6 compile checks (5 asserts + 1 wire) & codes self-audit cleanly. : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=6             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Codes Epilogue       | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Identity & T4 | [C.2] Polyglot Close | [C.3] WHY & Contract | [C.4] WEB  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.4) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Header Seal & Quad-State T4 Switch : OMNI_SENTINELS_CODES_HEADER_ID & 4 T4 switch states.               | || [C.0] ITEM_1    ||
// || | - [C.2] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before dispatch.h.  | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_4    ||
// || | - [EXEC] [OMITTED] Pure Atomic Leaf Header : Leaf exports no main() entrypoint.                                 | || [C.0] ITEM_OMIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.1] PORT      ||
/** @brief Canonical Track 0 Floor 2A Leaf 0 identity seal matching Block 1 @id. */                                  // | || [C.1] DOC_ID    ||
#define OMNI_SENTINELS_CODES_HEADER_ID "omnicode.track0.bedrock.sentinels.codes.h"                                   // | || [C.1] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified Tryte5 0..242 vs 243..255 partition & 0xF3..0xFF byte pins cleanly )       | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Other out-of-band sentinel code safely paused for dispatch.h routing )              | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Payload octet 0..242 rejected by sentinel triad gate cleanly )                      | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( Corrupted 0xF3..0xFF byte constant or 256-slot radix parity drift )                 | || [C.1] POS_4     ||
// || | - batons   : sentinels/dispatch.h | sentinels/table.h | sentinels.h | scan.h                                    | || [C.1] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.2] CPP_ASM   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C++] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.3: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.3] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms data/sentinel boundary pins seal cleanly before sub-band and table layers.    : || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly before dispatch.h & table.h.    : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.4] 3RD_KEY   ||
// ||   : @scripture_third_key 1 Chronicles 2:49 (open:WEB) [C42.151[0+0+0]]                                            : || [C.4] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SENTINELS_CODES_H */
