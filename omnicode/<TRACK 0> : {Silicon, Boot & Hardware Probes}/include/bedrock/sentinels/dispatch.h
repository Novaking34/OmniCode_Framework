// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 2A Leaf 1 Sentinel Sub-Band & T4 O(1) Dispatch (C/C++/ASM)   | OUTER HULL   || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 2A Leaf 1 Four-Band Bounds, Enums & O(1) ROM Seed Dispatch ]==================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/sentinels/dispatch.h               | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.sentinels.dispatch.h                                                     | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 2A Leaf 1 (4-Band Partition, T4/Band Enums & O(1) Seed LUT Dispatch)     | ||                 ||
// || | @archetype     bedrock_header | atomic_sentinel_leaf_1                                                          | ||                 ||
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
// || | @role          Expose Sub-Band Bounds, T4/Band Enums & O(1) Recoverability/T4/Band Seed Dispatch                | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2A Leaf 1)                              | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 Freestanding                                              | ||                 ||
// || | @scale         O(1) 13-slot ROM seed lookup indexed directly by `(byte_val - 243U)`                             | ||                 ||
// || | @seams         in: prelude.h, sentinels/codes.h | out: sentinels/table.h, sentinels.h                           | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | ||                 ||
// || |                2. Depends strictly on prelude.h + sentinels/codes.h; ZERO reverse #include of scan.h.           | ||                 ||
// || |                3. Sub-bands 4+1+7+1=13 tile 243..255 with zero gap; 0xFF locks OMNI_T4_HALT & non-recoverable.  | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Samuel 18:25                                                                                 : || [KJV 0] ANCHOR  ||
// ||   :   "And the watchman cried, and told the king. And the king said, If he be alone, there is tidings in his"     : ||                 ||
// ||   :   "mouth. And he came apace, and drew near." [C34.241[++++0]]                                                 : ||                 ||
// ||   : @scripture_web 2 Kings 11:7                                                                                   : || [WEB +1] LIGHT  ||
// ||   :   "The two companies of you, even all who go forth on the Sabbath, shall keep the watch of the house of"      : ||                 ||
// ||   :   "Yahweh about the king." [C40.116[00-++]]                                                                   : ||                 ||
// ||   : @principle     Each out-of-band sentinel routes in O(1) to its exact sub-band, recoverability & T4 state      : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:25ceb81e57cb6ba72fc59bd1:e286c39c9618441238ac7c84984b0aa1a94c245ee1449263      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Groups the 13 stop codes into 4 clean teams (verdicts, escape, traps, null) and      : || [M.8] HUMAN     ||
// ||   :     answers immediately whether a byte halts or allows recovery cleanly.                                      : ||                 ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2A Leaf 1 holding ASM band macros, omnicode_t4_state,    : || [M.8] ENGINE    ||
// ||   :     omnicode_sentinel_band, band_spec_t, sentinel_seed_t, and single-source O(1) seed dispatchers.            : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Band Bounds, Enums & Seed Struct  | [Z:+1] OPN     || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Band Pins | O.4 Enums/PODs | O.5 Model | O.6 Gate                  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_SENTINELS_DISPATCH_H                                                                 // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_SENTINELS_DISPATCH_H                                                                 // | || [PIN] GUARD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Prelude & Leaf 0 Intake + Extern C Firewall | Z=0 FIREWALL ]-------------------------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                         // | || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Four Sub-Band Partition Constants | Z=0 PINS ]------------------------------------------------+ || [O.3] BANDS     ||
/** @brief Count of contiguous functional sentinel sub-bands (4). */                                                 // | || [O.3] DOC_BCNT  ||
#define OMNI_TRYTE5_BAND_COUNT OMNI_U_CONST(4)                                                                       // | || [O.3] BCNT      ||
/** @brief First byte of T4 Verdict sub-band (243). */                                                               // | || [O.3] DOC_BT40  ||
#define OMNI_BAND_T4_MIN OMNI_U_CONST(243)                                                                           // | || [O.3] BT4_MIN   ||
/** @brief Last byte of T4 Verdict sub-band (246). */                                                                // | || [O.3] DOC_BT41  ||
#define OMNI_BAND_T4_MAX OMNI_U_CONST(246)                                                                           // | || [O.3] BT4_MAX   ||
/** @brief Slot count inside T4 Verdict sub-band (4). */                                                             // | || [O.3] DOC_BT4C  ||
#define OMNI_BAND_T4_COUNT OMNI_U_CONST(4)                                                                           // | || [O.3] BT4_CNT   ||
/** @brief Byte assigned to cross-domain escape sub-band (247). */                                                   // | || [O.3] DOC_BESC  ||
#define OMNI_BAND_ESCAPE_BYTE OMNI_U_CONST(247)                                                                      // | || [O.3] BESC_BYT  ||
/** @brief Slot count inside cross-domain escape sub-band (1). */                                                    // | || [O.3] DOC_BESCC ||
#define OMNI_BAND_ESCAPE_COUNT OMNI_U_CONST(1)                                                                       // | || [O.3] BESC_CNT  ||
/** @brief First byte of Hardware Trap sub-band (248). */                                                            // | || [O.3] DOC_BTR0  ||
#define OMNI_BAND_TRAPS_MIN OMNI_U_CONST(248)                                                                        // | || [O.3] BTR_MIN   ||
/** @brief Last byte of Hardware Trap sub-band (254). */                                                             // | || [O.3] DOC_BTR1  ||
#define OMNI_BAND_TRAPS_MAX OMNI_U_CONST(254)                                                                        // | || [O.3] BTR_MAX   ||
/** @brief Slot count inside Hardware Trap sub-band (7). */                                                          // | || [O.3] DOC_BTRC  ||
#define OMNI_BAND_TRAPS_COUNT OMNI_U_CONST(7)                                                                        // | || [O.3] BTR_CNT   ||
/** @brief Byte assigned to universal FaithNet NULL anchor (255). */                                                 // | || [O.3] DOC_BNUL  ||
#define OMNI_BAND_NULL_BYTE OMNI_U_CONST(255)                                                                        // | || [O.3] BNUL_BYT  ||
/** @brief Slot count inside universal NULL anchor sub-band (1). */                                                  // | || [O.3] DOC_BNULC ||
#define OMNI_BAND_NULL_COUNT OMNI_U_CONST(1)                                                                         // | || [O.3] BNUL_CNT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Domain Ontology - T4, Band Enums, BandSpec & Seed Descriptor POD | Z=0 ONTOLOGY ]----------------------+ || [O.4] ONTOLOGY  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
/** @brief Balanced ternary quad-state execution verdict tokens (T4). */                                             // | || [O.4] DOC_T4E   ||
enum omnicode_t4_state {                                                                                             // | || [O.4] EN_T4     ||
  OMNI_T4_HALT = 0,     /**< Hard tripwire halt (NULL:HALT). */                                                      // | || [NULL] HALT     ||
  OMNI_T4_ROLLBACK = 1, /**< Active fault or breach (-1:ROLLBACK). */                                                // | || [-1] ROLLBACK   ||
  OMNI_T4_AWAIT = 2,    /**< Neutral review or clock pause (0:AWAIT). */                                             // | || [0] AWAIT       ||
  OMNI_T4_PROCEED = 3   /**< Cleared forward execution (+1:PROCEED). */                                              // | || [+1] PROCEED    ||
};                                                                                                                   // | || [O.4] EN_T4_END ||
/** @brief Contiguous functional sub-band classification within 243..255. */                                         // | || [O.4] DOC_BNDE  ||
enum omnicode_sentinel_band {                                                                                        // | || [O.4] EN_BAND   ||
  OMNI_BAND_T4_VERDICTS = 0,    /**< Bytes 243..246 quad-state verdicts. */                                          // | || [O.4] BN_T4     ||
  OMNI_BAND_DOMAIN_ESCAPE = 1,  /**< Byte 247 cross-domain UTF-8 escape. */                                          // | || [O.4] BN_ESC    ||
  OMNI_BAND_HARDWARE_TRAPS = 2, /**< Bytes 248..254 hardware/host trap codes. */                                     // | || [O.4] BN_TRAP   ||
  OMNI_BAND_NULL_ANCHOR = 3     /**< Byte 255 FaithNet 0xFF NULL anchor. */                                          // | || [O.4] BN_NULL   ||
};                                                                                                                   // | || [O.4] EN_BND_EN ||
/** @brief Declarative sub-band descriptor covering [byte_min, byte_max]. */                                         // | || [O.4] DOC_BSPEC ||
struct omnicode_sentinel_band_spec {                                                                                 // | || [O.4] ST_BSPEC  ||
  uint8_t band;       /**< Logical sub-band ID (0..3). */                                                            // | || [O.4] BS_BAND   ||
  uint8_t byte_min;   /**< Inclusive low byte (243..255). */                                                         // | || [O.4] BS_MIN    ||
  uint8_t byte_max;   /**< Inclusive high byte (243..255). */                                                        // | || [O.4] BS_MAX    ||
  uint8_t slot_count; /**< Slots inside [byte_min, byte_max]. */                                                     // | || [O.4] BS_CNT    ||
};                                                                                                                   // | || [O.4] ST_BS_END ||
typedef struct omnicode_sentinel_band_spec omnicode_sentinel_band_spec_t;                                            // | || [O.4] TD_BSPEC  ||
/** @brief Compact ROM seed row driving canonical fill and O(1) lookup without duplication. */                       // | || [O.4] DOC_SEED  ||
struct omnicode_sentinel_seed {                                                                                      // | || [O.4] ST_SEED   ||
  uint8_t byte_dec;    /**< Sentinel byte (243..255). */                                                             // | || [O.4] SD_DEC    ||
  uint8_t band;        /**< Owning sub-band enum byte (0..3). */                                                     // | || [O.4] SD_BAND   ||
  uint8_t t4_state;    /**< Associated OMNI_T4_* state (0..3). */                                                    // | || [O.4] SD_T4     ||
  bool recoverable;    /**< True when recovery without hard HALT holds. */                                           // | || [O.4] SD_REC    ||
  const char *symbol;  /**< Symbolic identifier string. */                                                           // | || [O.4] SD_SYM    ||
  const char *c_macro; /**< Canonical C/C++ macro identifier string. */                                              // | || [O.4] SD_MAC    ||
};                                                                                                                   // | || [O.4] ST_SD_END ||
typedef struct omnicode_sentinel_seed omnicode_sentinel_seed_t;                                                      // | || [O.4] TD_SEED   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Routes every control byte cleanly by team (verdict, escape, trap, null) in 1 step.     : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Single-source 13-row ROM seed LUT drives O(1) lookups & table.h build.  : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|rooms=O.1..O.6                                     : || [O.6] POSTURE2  ||
// ||   : Sub-band bounds, T4/band enums & seed schema settled; yielding custody to Block 3 O(1) LUT dispatchers.       : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | O(1) Seed LUT & T4/Band Dispatch          | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Seed Table LUT | [B.2] O(1) Classifiers | [B.3] WHY & Contract                    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.3) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   ROM Seed LUT  : `omni_sentinel_seed_at` direct index (243..255) over static 13-row LUT.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> O(1) Classify : `is_recoverable`, `t4_state`, `band_for_byte` deriving directly from B.1.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   WHY & Contract: Single-source Y-Space dispatch without heavy SentinelTable container copy.   | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Single-Source 13-Row ROM Seed Table Lookup | Z=0 SEED LUT ]-----------------------------------+ || [B.1] SEED_LUT  ||
/// @brief Returns ROM seed descriptor for sentinel byte 243..255, or OMNI_NULL if payload.                          // | || [B.1] DOC_SEED1 ||
/// @note Everyday: Looks up rule card (verdict, team, retry flag) for a stop byte in 1 read.                        // | || [B.1] DOC_SEED2 ||
/// @note Systems: Single-source static const seed LUT avoiding duplicate switches in C.                             // | || [B.1] DOC_SEED3 ||
/// @param[in] byte_val Candidate byte value (0..255).                                                               // | || [B.1] DOC_SEED4 ||
/// @return Pointer to static ROM descriptor or OMNI_NULL when byte_val is 0..242 payload.                           // | || [B.1] DOC_SEED5 ||
OMNI_NODISCARD static inline const omnicode_sentinel_seed_t *                                                        // | || [B.1] FN_SEED_A ||
omni_sentinel_seed_at(uint8_t byte_val) OMNI_NOEXCEPT {                                                              // | || [B.1] FN_SEED_B ||
  static const omnicode_sentinel_seed_t seeds[OMNI_TRYTE5_SENTINEL_COUNT] = {                                        // | || [B.1] SD_ARR    ||
      {243U, (uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_T4_HALT, false,                                           // | || [B.1] SD_F3A    ||
       "HALT", "OMNI_SENTINEL_HALT"},                                                                                // | || [B.1] SD_F3B    ||
      {244U, (uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_T4_ROLLBACK, true,                                        // | || [B.1] SD_F4A    ||
       "ROLLBACK", "OMNI_SENTINEL_ROLLBACK"},                                                                        // | || [B.1] SD_F4B    ||
      {245U, (uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_T4_AWAIT, true,                                           // | || [B.1] SD_F5A    ||
       "AWAIT", "OMNI_SENTINEL_AWAIT"},                                                                              // | || [B.1] SD_F5B    ||
      {246U, (uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_T4_PROCEED, true,                                         // | || [B.1] SD_F6A    ||
       "PROCEED", "OMNI_SENTINEL_PROCEED"},                                                                          // | || [B.1] SD_F6B    ||
      {247U, (uint8_t)OMNI_BAND_DOMAIN_ESCAPE, (uint8_t)OMNI_T4_AWAIT, true,                                         // | || [B.1] SD_F7A    ||
       "ESCAPE_DOMAIN", "OMNI_SENTINEL_ESCAPE_DOMAIN"},                                                              // | || [B.1] SD_F7B    ||
      {248U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_ROLLBACK, true,                                     // | || [B.1] SD_F8A    ||
       "TRAP_BUS", "OMNI_TRAP_BUS"},                                                                                 // | || [B.1] SD_F8B    ||
      {249U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_ROLLBACK, true,                                     // | || [B.1] SD_F9A    ||
       "TRAP_BOUNDS", "OMNI_TRAP_BOUNDS"},                                                                           // | || [B.1] SD_F9B    ||
      {250U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_AWAIT, true,                                        // | || [B.1] SD_FAA    ||
       "TRAP_IRQ_PREEMPT", "OMNI_TRAP_IRQ_PREEMPT"},                                                                 // | || [B.1] SD_FAB    ||
      {251U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_ROLLBACK, true,                                     // | || [B.1] SD_FBA    ||
       "TRAP_PARITY_CRC", "OMNI_TRAP_PARITY_CRC"},                                                                   // | || [B.1] SD_FBB    ||
      {252U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_HALT, false,                                        // | || [B.1] SD_FCA    ||
       "TRAP_WATCHDOG", "OMNI_TRAP_WATCHDOG"},                                                                       // | || [B.1] SD_FCB    ||
      {253U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_AWAIT, true,                                        // | || [B.1] SD_FDA    ||
       "TRAP_THERMAL_POWER", "OMNI_TRAP_THERMAL_POWER"},                                                             // | || [B.1] SD_FDB    ||
      {254U, (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_T4_AWAIT, true,                                        // | || [B.1] SD_FEA    ||
       "TRAP_RESERVED", "OMNI_TRAP_RESERVED"},                                                                       // | || [B.1] SD_FEB    ||
      {255U, (uint8_t)OMNI_BAND_NULL_ANCHOR, (uint8_t)OMNI_T4_HALT, false,                                           // | || [B.1] SD_FFA    ||
       "TRIT_NULL_SENTINEL", "OMNI_SENTINEL_NULL"}                                                                   // | || [B.1] SD_FFB    ||
  };                                                                                                                 // | || [B.1] SD_END    ||
  if (byte_val < (uint8_t)OMNI_TRYTE5_SENTINEL_MIN) {                                                                // | || [B.1] SD_CHK    ||
    return OMNI_NULL;                                                                                                // | || [B.1] SD_NULL   ||
  }                                                                                                                  // | || [B.1] SD_ECHK   ||
  return &seeds[(size_t)(byte_val - (uint8_t)OMNI_TRYTE5_SENTINEL_MIN)];                                             // | || [B.1] SD_RET    ||
}                                                                                                                    // | || [B.1] END_SEED  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> O(1) Recoverability, T4 Verdict & Band Dispatchers | Z=0 DISPATCH ]-------------------------+ || [B.2] DISPATCH  ||
/// @brief Returns true when sentinel byte_val admits recovery/rollback without hard HALT.                           // | || [B.2] DOC_REC1  ||
/// @note Everyday: Tells handlers whether software may retry safely or must halt early.                             // | || [B.2] DOC_REC2  ||
/// @note Systems: Queries seed LUT cleanly; payload 0..242 and 0xF3/0xFC/0xFF return false.                         // | || [B.2] DOC_REC3  ||
/// @param[in] byte_val Candidate byte value (0..255).                                                               // | || [B.2] DOC_REC4  ||
/// @return True iff byte_val is a recoverable sentinel in 243..255.                                                 // | || [B.2] DOC_REC5  ||
OMNI_NODISCARD static inline bool omni_sentinel_is_recoverable(uint8_t byte_val) OMNI_NOEXCEPT {                     // | || [B.2] FN_REC    ||
  const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(byte_val);                                               // | || [B.2] REC_LK    ||
  return (s != OMNI_NULL) && s->recoverable;                                                                         // | || [B.2] REC_RET   ||
}                                                                                                                    // | || [B.2] END_REC   ||
/// @brief Maps sentinel byte_val (243..255) to its associated T4 verdict enum byte in O(1).                         // | || [B.2] DOC_T4A   ||
/// @note Everyday: Converts raw signal code to HALT (0), ROLLBACK (1), AWAIT (2), or PROCEED (3).                   // | || [B.2] DOC_T4B   ||
/// @note Systems: Defaults fail-closed to OMNI_T4_HALT for payload octets 0..242.                                   // | || [B.2] DOC_T4C   ||
/// @param[in] byte_val Candidate byte value (0..255).                                                               // | || [B.2] DOC_T4D   ||
/// @return Canonical omnicode_t4_state enum byte (0..3).                                                            // | || [B.2] DOC_T4E   ||
OMNI_NODISCARD static inline uint8_t omni_sentinel_t4_state(uint8_t byte_val) OMNI_NOEXCEPT {                        // | || [B.2] FN_T4     ||
  const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(byte_val);                                               // | || [B.2] T4_LK     ||
  return (s != OMNI_NULL) ? s->t4_state : (uint8_t)OMNI_T4_HALT;                                                     // | || [B.2] T4_RET    ||
}                                                                                                                    // | || [B.2] END_T4FN  ||
/// @brief Maps sentinel byte_val (243..255) to owning band (0..3), or NULL_ANCHOR on payload.                       // | || [B.2] DOC_BA    ||
/// @note Everyday: Looks up which functional signal band owns byte_val cleanly in constant time.                    // | || [B.2] DOC_BB    ||
/// @note Systems: Returns omnicode_sentinel_band (0..3); preserves NULL_ANCHOR fallback parity.                     // | || [B.2] DOC_BC    ||
/// @param[in] byte_val Candidate byte value (0..255).                                                               // | || [B.2] DOC_BD    ||
/// @return Band index (0..3) matching omnicode_sentinel_band.                                                       // | || [B.2] DOC_BE    ||
OMNI_NODISCARD static inline uint8_t omni_sentinel_band_for_byte(uint8_t byte_val) OMNI_NOEXCEPT {                   // | || [B.2] FN_BND    ||
  const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(byte_val);                                               // | || [B.2] BND_LK    ||
  return (s != OMNI_NULL) ? s->band : (uint8_t)OMNI_BAND_NULL_ANCHOR;                                                // | || [B.2] BND_RET   ||
}                                                                                                                    // | || [B.2] END_BFN   ||
// Shared scan-free ASCII trim + literal lookup table avoiding any upward scan/ coupling.                            // | || [B.2] CMT_LKUP  ||
static inline bool omni_dispatch_lookup_bytes_(                                                                      // | || [B.2] FN_LKUP1  ||
    const char *ptr, size_t len, const char *const *keys, const uint8_t *vals,                                       // | || [B.2] FN_LKUP2  ||
    size_t count, uint8_t *out) OMNI_NOEXCEPT {                                                                      // | || [B.2] FN_LKUP3  ||
  size_t start = 0U;                                                                                                 // | || [B.2] LK_ST     ||
  size_t end = len;                                                                                                  // | || [B.2] LK_EN     ||
  size_t k = 0U;                                                                                                     // | || [B.2] LK_K      ||
  if (ptr == OMNI_NULL || keys == OMNI_NULL || vals == OMNI_NULL || out == OMNI_NULL) {                              // | || [B.2] LK_NULL   ||
    return false;                                                                                                    // | || [B.2] LK_RETN   ||
  }                                                                                                                  // | || [B.2] LK_ENDN   ||
  while (start < end &&                                                                                              // | || [B.2] LK_TL1    ||
         (ptr[start] == ' ' || ptr[start] == '\t' || ptr[start] == '\r')) {                                          // | || [B.2] LK_TL2    ||
    start += 1U;                                                                                                     // | || [B.2] LK_TINC   ||
  }                                                                                                                  // | || [B.2] LK_ETRL   ||
  while (end > start &&                                                                                              // | || [B.2] LK_TR1    ||
         (ptr[end - 1U] == ' ' || ptr[end - 1U] == '\t' || ptr[end - 1U] == '\r')) {                                 // | || [B.2] LK_TR2    ||
    end -= 1U;                                                                                                       // | || [B.2] LK_TDEC   ||
  }                                                                                                                  // | || [B.2] LK_ETRR   ||
  for (k = 0U; k < count; ++k) {                                                                                     // | || [B.2] LK_KLP    ||
    const char *lit = keys[k];                                                                                       // | || [B.2] LK_LIT    ||
    size_t i = 0U;                                                                                                   // | || [B.2] LK_I      ||
    bool match = true;                                                                                               // | || [B.2] LK_MT     ||
    while (lit[i] != '\0') {                                                                                         // | || [B.2] LK_CLP    ||
      if (start + i >= end || ptr[start + i] != lit[i]) {                                                            // | || [B.2] LK_CDIF   ||
        match = false;                                                                                               // | || [B.2] LK_CMIS   ||
        break;                                                                                                       // | || [B.2] LK_CBRK   ||
      }                                                                                                              // | || [B.2] LK_ECDF   ||
      i += 1U;                                                                                                       // | || [B.2] LK_CI     ||
    }                                                                                                                // | || [B.2] LK_ECLP   ||
    if (match && (start + i) == end) {                                                                               // | || [B.2] LK_HIT    ||
      *out = vals[k];                                                                                                // | || [B.2] LK_OUT    ||
      return true;                                                                                                   // | || [B.2] LK_OK     ||
    }                                                                                                                // | || [B.2] LK_EHIT   ||
  }                                                                                                                  // | || [B.2] LK_EKLP   ||
  return false;                                                                                                      // | || [B.2] LK_NONE   ||
}                                                                                                                    // | || [B.2] END_LKUP  ||
/// @brief Parses T4 verdict token byte span ("NULL:HALT".."+1:PROCEED") cleanly with zero scan dep.                 // | || [B.2] DOC_T4B1  ||
/// @return True iff trimmed span matched a canonical T4 state token and `*out` is valid.                            // | || [B.2] DOC_T4B2  ||
OMNI_NODISCARD static inline bool omni_parse_t4_token_bytes(                                                         // | || [B.2] FN_T4B    ||
    const char *ptr, size_t len, uint8_t *out) OMNI_NOEXCEPT {                                                       // | || [B.2] T4B_P     ||
  const char *const keys[4] = {"NULL:HALT", "-1:ROLLBACK", "0:AWAIT", "+1:PROCEED"};                                 // | || [B.2] T4B_KEYS  ||
  const uint8_t vals[4] = {                                                                                          // | || [B.2] T4B_VALA  ||
      (uint8_t)OMNI_T4_HALT, (uint8_t)OMNI_T4_ROLLBACK,                                                              // | || [B.2] T4B_VALB  ||
      (uint8_t)OMNI_T4_AWAIT, (uint8_t)OMNI_T4_PROCEED};                                                             // | || [B.2] T4B_VALC  ||
  return omni_dispatch_lookup_bytes_(ptr, len, keys, vals, 4U, out);                                                 // | || [B.2] T4B_CALL  ||
}                                                                                                                    // | || [B.2] END_T4B   ||
/// @brief Parses sentinel sub-band ID bytes ("t4_verdicts".."null_anchor") cleanly.                                 // | || [B.2] DOC_BID1  ||
/// @return True iff trimmed span matched a canonical sentinel sub-band ID cleanly.                                  // | || [B.2] DOC_BID2  ||
OMNI_NODISCARD static inline bool omni_parse_band_id_bytes(                                                          // | || [B.2] FN_BIDB   ||
    const char *ptr, size_t len, uint8_t *out) OMNI_NOEXCEPT {                                                       // | || [B.2] BIDB_P    ||
  const char *const keys[4] = {"t4_verdicts", "domain_escape", "hardware_traps", "null_anchor"};                     // | || [B.2] BIDB_K    ||
  const uint8_t vals[4] = {                                                                                          // | || [B.2] BIDB_VA   ||
      (uint8_t)OMNI_BAND_T4_VERDICTS, (uint8_t)OMNI_BAND_DOMAIN_ESCAPE,                                              // | || [B.2] BIDB_VB   ||
      (uint8_t)OMNI_BAND_HARDWARE_TRAPS, (uint8_t)OMNI_BAND_NULL_ANCHOR};                                            // | || [B.2] BIDB_VC   ||
  return omni_dispatch_lookup_bytes_(ptr, len, keys, vals, 4U, out);                                                 // | || [B.2] BIDB_CALL ||
}                                                                                                                    // | || [B.2] END_BIDB  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.3: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.3 WHY  ||
// ||   : For Everyday Builders: Keeps O(1) verdict & band dispatch tiny so signal routing needs no large table copies. : || [B.3] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure Y-Space seed LUT decoupling dispatch from table.h fixed-cstr init. : || [B.3] ENGINE    ||
// ||   : @body_contract archetype=operational|subsystems=3|zero_heap=true|omni_null=true|no_leak=true                  : || [B.3] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Dispatch DAR Bench      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Dispatch DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]---------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static Band Calipers  : 3 OMNI_STATIC_ASSERT pins lock 4 bands & 4+1+7+1=13 sum cleanly.     | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `omni_sentinels_dispatch_self_audit` proves all 13 seed slots.       | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : Live OMNI_TRIPWIRE & dispatch triad gate (+1/0/-1/NULL).             | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Contract Handshake    : Clean Leaf 1 DAR closure before table.h & Closing.                   | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Three Compile-Time Band Sum & Boundary Pins | Z=0 CALIBERS ]----------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_B1    ||
    OMNI_TRYTE5_BAND_COUNT == OMNI_U_CONST(4),                                                                       // | || [A.1] PIN_B1C   ||
    sentinels_dispatch_band_count_pin, "Tryte5 sentinel plane must stay partitioned into 4 bands"                    // | || [A.1] PIN_B1M   ||
);                                                                                                                 // ==| || [A.1] PIN_B1E   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_B2    ||
    (OMNI_BAND_T4_COUNT + OMNI_BAND_ESCAPE_COUNT + OMNI_BAND_TRAPS_COUNT                                             // | || [A.1] PIN_B2A   ||
     + OMNI_BAND_NULL_COUNT) == OMNI_TRYTE5_SENTINEL_COUNT,                                                          // | || [A.1] PIN_B2B   ||
    sentinels_dispatch_band_sum_pin, "4 + 1 + 7 + 1 sentinel sub-bands must sum to 13 slots cleanly"                 // | || [A.1] PIN_B2M   ||
);                                                                                                                 // ==| || [A.1] PIN_B2E   ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_B3    ||
    ((OMNI_BAND_T4_MAX + 1U) == OMNI_BAND_ESCAPE_BYTE)                                                               // | || [A.1] PIN_B3C1  ||
        && ((OMNI_BAND_TRAPS_MAX + 1U) == OMNI_BAND_NULL_BYTE),                                                      // | || [A.1] PIN_B3C2  ||
    sentinels_dispatch_contiguous_bands_pin, "Sub-bands must abut without byte gaps across 243..255"                 // | || [A.1] PIN_B3M   ||
);                                                                                                                 // ==| || [A.1] PIN_B3E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Non-Destructive Dispatch Seed LUT Self-Audit | Z=0 RUNTIME PROBE ]--------------------------+ || [A.2] AUDIT     ||
/// @brief Verify all 13 seed LUT slots, OMNI_NULL payload rejection & 0xFF HALT lock cleanly.                       // | || [A.2] DOC_SA1   ||
/// @note Everyday: Probes every control code 243..255 plus payload 0..242 to lock routing.                          // | || [A.2] DOC_SA2   ||
/// @note Systems: Stack-only audit checking seed_at, recoverable, t4_state & band_for_byte.                         // | || [A.2] DOC_SA3   ||
/// @return True iff seed table and all O(1) classifiers verify cleanly.                                             // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_sentinels_dispatch_self_audit(void) OMNI_NOEXCEPT {                           // | || [A.2] FN_SELF   ||
  uint8_t code = (uint8_t)OMNI_TRYTE5_SENTINEL_MIN;                                                                  // | || [A.2] SA_CODE   ||
  if (omni_sentinel_seed_at(0U) != OMNI_NULL || omni_sentinel_seed_at(242U) != OMNI_NULL) {                          // | || [A.2] SA_PAY    ||
    return false;                                                                                                    // | || [A.2] SA_RP     ||
  }                                                                                                                  // | || [A.2] SA_EP     ||
  if (omni_sentinel_is_recoverable(OMNI_SENTINEL_NULL)                                                               // | || [A.2] SA_FFA    ||
      || omni_sentinel_t4_state(OMNI_SENTINEL_NULL) != (uint8_t)OMNI_T4_HALT) {                                      // | || [A.2] SA_FFB    ||
    return false;                                                                                                    // | || [A.2] SA_RFF    ||
  }                                                                                                                  // | || [A.2] SA_EFF    ||
  for (code = (uint8_t)OMNI_TRYTE5_SENTINEL_MIN; code < (uint8_t)OMNI_TRYTE5_SENTINEL_MAX; ++code) {                 // | || [A.2] SA_LP     ||
    const omnicode_sentinel_seed_t *s = omni_sentinel_seed_at(code);                                                 // | || [A.2] SA_GET    ||
    if (s == OMNI_NULL || s->byte_dec != code                                                                        // | || [A.2] SA_CHK1   ||
        || omni_sentinel_is_recoverable(code) != s->recoverable                                                      // | || [A.2] SA_CHK2   ||
        || omni_sentinel_t4_state(code) != s->t4_state                                                               // | || [A.2] SA_CHK3   ||
        || omni_sentinel_band_for_byte(code) != s->band) {                                                           // | || [A.2] SA_CHK4   ||
      return false;                                                                                                  // | || [A.2] SA_RL     ||
    }                                                                                                                // | || [A.2] SA_EC     ||
  }                                                                                                                  // | || [A.2] SA_ELP    ||
  {                                                                                                                  // | || [A.2] SA_BYT1   ||
    uint8_t dec_t4 = 0U;                                                                                             // | || [A.2] SA_DT4    ||
    uint8_t dec_bd = 0U;                                                                                             // | || [A.2] SA_DBD    ||
    if (!omni_parse_t4_token_bytes(" +1:PROCEED ", 12U, &dec_t4) ||                                                  // | || [A.2] SA_T4OK1  ||
        dec_t4 != (uint8_t)OMNI_T4_PROCEED ||                                                                        // | || [A.2] SA_T4OK2  ||
        omni_parse_t4_token_bytes("bad", 3U, &dec_t4) ||                                                             // | || [A.2] SA_T4FL1  ||
        omni_parse_t4_token_bytes("+1:PROCEED", 10U, OMNI_NULL)) {                                                   // | || [A.2] SA_T4FL2  ||
      return false;                                                                                                  // | || [A.2] SA_T4ER   ||
    }                                                                                                                // | || [A.2] SA_T4EN   ||
    if (!omni_parse_band_id_bytes("null_anchor", 11U, &dec_bd) ||                                                    // | || [A.2] SA_BDOK1  ||
        dec_bd != (uint8_t)OMNI_BAND_NULL_ANCHOR ||                                                                  // | || [A.2] SA_BDOK2  ||
        omni_parse_band_id_bytes("bad", 3U, &dec_bd) ||                                                              // | || [A.2] SA_BDFL1  ||
        omni_parse_band_id_bytes("null_anchor", 11U, OMNI_NULL)) {                                                   // | || [A.2] SA_BDFL2  ||
      return false;                                                                                                  // | || [A.2] SA_BDER   ||
    }                                                                                                                // | || [A.2] SA_BDEN   ||
  }                                                                                                                  // | || [A.2] SA_BYT2   ||
  return true;                                                                                                       // | || [A.2] SELF_DONE ||
}                                                                                                                    // | || [A.2] END_SELF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Dispatch Catch / Throw / Tripwire Interlock | AUDIT --> CLOSING ]------------------------------+ || [A.3] TRIAD     ||
// ||   + - [ Signal Triad & DAR Cell (+1/0/-1/NULL) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] TRIAD    ||
// ||   : Catch: recoverable await | Throw: payload OMNI_NULL | Tripwire: OMNI_TRIPWIRE_GATE (+1/0/-1/NULL)             : || [A.3] SIGNALS   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    ((uint8_t)OMNI_T4_HALT == 0U) && ((uint8_t)OMNI_T4_PROCEED == 3U),                                               // | || [A.3] WIRE_2    ||
    sentinels_dispatch_t4_enum_wire,                                                                                 // | || [A.3] WIRE_3    ||
    "Tripwire: OMNI_T4_HALT=0 and OMNI_T4_PROCEED=3 must hold across C and Rust"                                     // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Route byte through dispatch Catch / Throw / Tripwire triad (+1, 0, -1, NULL=-2).                          // | || [A.3] DOC_TG1   ||
/// @param[in] byte_val Candidate byte value (0..255).                                                               // | || [A.3] DOC_TG2   ||
/// @return +1 (PROCEED), 0 (other sentinel), -1 (payload rollback), or -2 (halt on drift).                          // | || [A.3] DOC_TG3   ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3] FN_TG1    ||
omni_sentinels_dispatch_triad_gate(uint8_t byte_val) OMNI_NOEXCEPT {                                                 // | || [A.3] FN_TG2    ||
  const omnicode_sentinel_seed_t *s;                                                                                 // | || [A.3] VAR_SEED  ||
  OMNI_TRIPWIRE_GATE(omni_sentinels_dispatch_self_audit(), -2);                                                      // | || [A.3] TG_WIRE   ||
  s = omni_sentinel_seed_at(byte_val);                                                                               // | || [A.3] TG_LUT    ||
  OMNI_THROW_IF(s == OMNI_NULL, -1);                                                                                 // | || [A.3] TG_THROW  ||
  return OMNI_CATCH_OR(s->t4_state == (uint8_t)OMNI_T4_PROCEED, 1, 0);                                               // | || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] TG_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Dual WHY & @audit_contract Handshake | Z=0 EMERGENCE ]----------------------------------------+ || [A.4] EMERGE    ||
// ||   : For Everyday Builders: Confirms all 13 control signals map cleanly to their teams & stop rules before load.   : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 4 compile checks (3 asserts + 1 wire) & dispatch self-audit.      : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=4             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & T4 WEB ECHO | AUDIT --> CLOSING | Dispatch Epilogue    | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Closing Index | [C.1] Identity & T4 | [C.2] Polyglot Close | [C.3] WHY & Contract | [C.4] WEB  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.4) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] Header Seal & Quad-State T4 Switch : OMNI_SENTINELS_DISPATCH_HEADER_ID & 4 T4 switch states.            | || [C.0] ITEM_1    ||
// || | - [C.2] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 !__ASSEMBLER__ & extern "C" cleanly before table.h.     | || [C.0] ITEM_2    ||
// || | - [C.3] Dual WHY & @closing_contract       : Readable sign-off & zero Block 1..4 leakage.                       | || [C.0] ITEM_3    ||
// || | - [C.4] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_4    ||
// || | - [EXEC] [OMITTED] Pure Atomic Leaf Header : Leaf exports no main() entrypoint.                                 | || [C.0] ITEM_OMIT ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.1] PORT      ||
/** @brief Canonical Track 0 Floor 2A Leaf 1 identity seal matching Block 1 @id. */                                  // | || [C.1] DOC_ID    ||
#define OMNI_SENTINELS_DISPATCH_HEADER_ID "omnicode.track0.bedrock.sentinels.dispatch.h"                             // | || [C.1] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 4 sub-bands 4+1+7+1=13 & O(1) ROM seed LUT dispatch cleanly )              | || [C.1] POS_1     ||
// || | - await    : 0:AWAIT      ( Recoverable/awaiting sentinel signal paused safely for caller handling )            | || [C.1] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Payload byte returned OMNI_NULL by seed LUT without out-of-bounds read )            | || [C.1] POS_3     ||
// || | - halt     : NULL:HALT    ( Unrecoverable HALT/Watchdog/0xFF or mismatched T4 discriminant abort )              | || [C.1] POS_4     ||
// || | - batons   : bedrock/sentinels/table.h | bedrock/sentinels/sentinels.h | readers/sentinels.h                    | || [C.1] CONSUMERS ||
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
// ||   : For Everyday Builders: Confirms band rules and verdict routing seal cleanly before building full 13-row table.: || [C.3] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Pops extern "C" + !__ASSEMBLER__ cleanly before sentinels/table.h.       : || [C.3] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.3] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.3] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.4] 3RD_KEY   ||
// ||   : @scripture_third_key Luke 13:22 (open:WEB) [C105.33[-0-+-]]                                                   : || [C.4] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SENTINELS_DISPATCH_H */
