// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | Track 0 Floor 1 Leaf 3 12B ChassisProbe & T4 Triad Gate (C/C++/ASM)   | [Z:+1] OUTER HULL || [Z:+1] SOVEREIGN||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +===[ FILE:IDENTITY | Track 0 Floor 1 Leaf 3 12-Byte ChassisProbe POD & Audit-Gated Execution ]===================+ || [Z:+1] IDENTITY ||
// ||                                                                                                                     ||                 ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & LAYER | M.3: VERSION & LIFECYCLE ]----------------------------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | ||                 ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/chassis/probe.h                    | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.2 ID    ||
// || | @id            omnicode.track0.bedrock.chassis.probe.h                                                          | ||                 ||
// || | @group         track0.bedrock.headers                                                                           | ||                 ||
// || | @layer         Track 0 Layer 1 - Floor 1 Leaf 3 (12B ChassisProbe ABI, Triad Gate, Edge Probe & Exec Port)      | ||                 ||
// || | @archetype     bedrock_header | atomic_chassis_leaf_3                                                           | ||                 ||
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
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | ||                 ||
// || | @role          12-Byte Host ChassisProbe POD, Composite Self-Audit, Triad Gate & Audit-Gated Execution Port     | ||                 ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 1 Leaf 3)                               | ||                 ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [ | ] M.5 SCALE ||
// || | @chassis       zero-deps | ASM + C99..C23 + C++20..23 + Rust #[repr(C)] + Go CGO                                | ||                 ||
// || | @scale         O(1) zero-heap 12B POD population & composite Floor 1 self-audit gate                            | ||                 ||
// || | @seams         in: chassis/{target,view,cells}.h | out: chassis/chassis.h, bedrock.h, chassis/probe.rs          | ||                 ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B; <=100 code body).                     | ||                 ||
// || |                2. Composes target.h + view.h + cells.h outside !__ASSEMBLER__; zero libc headers.               | ||                 ||
// || |                3. 12B omnicode_chassis_probe_t (0 pad bytes) matches Rust ChassisProbe & Go CGO identically.    | ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Peter 1:7                                                                                    : || [KJV 0] ANCHOR  ||
// ||   :   "That the trial of your faith, being much more precious than of gold that perisheth, though it be tried with: ||                 ||
// ||   :    fire, might be found unto praise and honour and glory at the appearing of Jesus Christ:" [C125.6]          : ||                 ||
// ||   : @scripture_web Exodus 16:4                                                                                    : || [WEB +1] LIGHT  ||
// ||   :   "Then said Yahweh to Moses, \"Behold, I will rain bread from the sky for you, and the people shall go out   : ||                 ||
// ||   :    and gather a day's portion every day, that I may test them, whether they will walk in my law, or not.\""   : ||                 ||
// ||   :   Coordinates: [C125.6[---+-]] (1 Peter 1:7) | [C8.7[---+0]] (Exodus 16:4)                                    : ||                 ||
// ||   : @principle     Live 12B chassis probing passes four-way self-audit fire before yielding output to callers     : ||                 ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:54b9f2427163c762e08b42b9:4a50727838ee063b84c5987bf76fc507544916d71bc4d1a9      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : ||                 ||
// ||   :   For Everyday Builders: Gathers CPU, OS, pointer width, dialect, and screen limits into one compact 12-byte  : || [M.8] HUMAN     ||
// ||   :     hardware ID card only after every Floor 1 safety self-check passes.                                       : ||                 ||
// ||   :   For Systems Programmers & Architects: Floor 1 Leaf 3 owning omnicode_chassis_status, 12B ChassisProbe POD,  : || [M.8] ENGINE    ||
// ||   :     composite omni_chassis_self_audit(), T4 triad/edge gates, and Block 5 [EXEC] probe procedures.            : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 12B ChassisProbe Schema & Triad | [Z:+1] THRESHOLD || [Z:+1] OPENING  ||
// || Level 2 Chambers: O.1 Guard | O.2 Firewall | O.3 Pins | O.4 Envelope | O.5 Host | O.6 Domain | O.7 Model | O.8 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ O.1: Header Once-Guard | Z=0 THRESHOLD ]--------------------------------------------------------------------+ || [O.1] GUARD     ||
#ifndef OMNICODE_TRACK0_BEDROCK_CHASSIS_PROBE_H                                                                      // | || [O.1] ONCE      ||
#define OMNICODE_TRACK0_BEDROCK_CHASSIS_PROBE_H                                                                      // | || [PIN] GUARD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.2: Upward Leaf Intake (target + view + cells) & Extern C Firewall | Z=0 FIREWALL ]------------------------+ || [O.2] FIREWALL  ||
#include "bedrock/chassis/target.h"                                                                                  // | || [O.2] INC_TGT   ||
#include "bedrock/chassis/view.h"                                                                                    // | || [O.2] INC_VIEW  ||
#include "bedrock/chassis/cells.h"                                                                                   // | || [O.2] INC_CELLS ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                       // ==| || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] EXTERN_OP ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_OP_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.3: ASM-Safe Probe ABI Width Pin | Z=0 PINS ]--------------------------------------------------------------+ || [REQ] O.3 PINS  ||
/** @brief Fixed wire/ABI byte size of omnicode_chassis_probe_t (12 B, zero padding holes). */                       // | || [O.3] DOC_PB12  ||
#define OMNI_CHASSIS_PROBE_BYTES OMNI_U_CONST(12)                                                                    // | || [O.3] PROBE_12B ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.4: Elastic Initial Boot Tier Envelope | Z=0 ENVELOPE ]----------------------------------------------------+ || [O.4] ENVELOPE  ||
/** @brief Initial conservative boot elasticity tier placed inside probe.default_tier at t=0. */                     // | || [O.4] DOC_BT    ||
#ifndef OMNI_CHASSIS_BOOT_TIER                                                                                       // | || [O.4] CHK_BT    ||
#define OMNI_CHASSIS_BOOT_TIER OMNI_TIER_MIN                                                                         // | || [O.4] SET_BT    ||
#endif /* OMNI_CHASSIS_BOOT_TIER */                                                                                  // | || [O.4] END_BT    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.5: Static Probe Field Anchor | Z=0 HOST ]-----------------------------------------------------------------+ || [O.5] HOST      ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.5] NO_ASM    ||
/** @brief Host C/C++ total active standard tier sum verified positive at compile time. */                           // | || [O.5] DOC_ST    ||
#define OMNI_CHASSIS_STD_SUM (OMNI_C_STD_TIER + OMNI_CXX_STD_TIER)                                                   // | || [O.5] STD_SUM   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.5] END_ASM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ O.6: Domain Ontology - Quad-State Status Enum & 12B ChassisProbe POD | Z=0 ONTOLOGY ]-----------------------+ || [O.6] ONTOLOGY  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.6] NO_ASM    ||
/// @brief Quad-state T4 outcome from Floor 1 chassis probes and gates.                                              // | || [O.6] DOC_ENUM1 ||
/// @note Everyday: Tells if hardware passed (+1), fell back (0), failed (-1), or halted (-2).                       // | || [O.6] DOC_ENUM2 ||
/// @note Systems: Signed T4 status (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT) for C/C++.                           // | || [O.6] DOC_ENUM3 ||
enum omnicode_chassis_status {                                                                                       // | || [O.6] EN_OPEN   ||
  OMNI_CHAS_PROCEED = 1,   /**< Nominal +1:PROCEED: ideal silicon & ABI bounds verified. */                        // ==| || [+1] PROCEED    ||
  OMNI_CHAS_AWAIT = 0,     /**< Balanced 0:AWAIT: safe degraded 32B/128B fallback active. */                         // | || [0] AWAIT       ||
  OMNI_CHAS_ROLLBACK = -1, /**< Reject -1:ROLLBACK: invalid width or recoverable fault. */                           // | || [-1] ROLLBACK   ||
  OMNI_CHAS_HALT = -2      /**< Fail-closed NULL:HALT: chassis tripwire locked. */                                   // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.6] EN_CLOSE  ||
/// @brief Fixed 12-byte compile-time host chassis descriptor (0 padding holes).                                     // | || [O.6] DOC_STR1  ||
/// @note Everyday: Stores host CPU, OS/mode, pointer size, and screen column bounds.                                // | || [O.6] DOC_STR2  ||
/// @note Systems: Matches C++, Rust ChassisProbe, Go CGO & ASM byte offsets 0..11.                                  // | || [O.6] DOC_STR3  ||
struct omnicode_chassis_probe {                                                                                      // | || [O.6] CHASSIS_S ||
  uint8_t arch_id;         /**< Host CPU ISA ID (OMNI_ARCH_* constant; byte offset 0). */                            // | || [O.6] F_ARCH    ||
  uint8_t plat_id;         /**< Host OS/firmware ID (OMNI_PLAT_* constant; byte offset 1). */                        // | || [O.6] F_PLAT    ||
  uint8_t ptr_bits;        /**< Native pointer bit width (32 or 64; byte offset 2). */                               // | || [O.6] F_PTR     ||
  uint8_t endian_little;   /**< Byte order flag (1=little-endian, 0=big-endian; byte offset 3). */                   // | || [O.6] F_END     ||
  uint8_t c_std_tier;      /**< Active ISO C tier (23/17/11/9 or 0 in C++; byte offset 4). */                        // | || [O.6] F_CSTD    ||
  uint8_t cxx_std_tier;    /**< Active ISO C++ tier (23/20/17/11 or 0 in C; byte offset 5). */                       // | || [O.6] F_CXXSTD  ||
  uint8_t hosted_env;      /**< Host flag (1=hosted OS, 0=bare/UEFI; byte offset 6). */                              // | || [O.6] F_HOSTED  ||
  uint8_t default_tier;    /**< Boot elasticity tier (OMNI_TIER_MIN at t=0; byte offset 7). */                       // | || [O.6] F_TIER    ||
  uint16_t view_cols_min;  /**< Safe narrowest operator view column ceiling (80; bytes 8..9). */                     // | || [O.6] F_VMIN    ||
  uint16_t view_cols_max;  /**< Wide Option A Sovereign Vault ceiling (143; bytes 10..11). */                        // | || [O.6] F_VMAX    ||
};                                                                                                                   // | || [O.6] END_STR   ||
typedef struct omnicode_chassis_probe omnicode_chassis_probe_t;                                                      // | || [O.6] TYPEDEF   ||
/// @brief Forward declaration of Block 5 C.1 compile-time 12B host chassis probe procedure.                         // | || [O.6] FWD_DOC1  ||
/// @note Systems: Enables top-down C/C++ Block 4 audits while C.1 definitions live in Block 5.                      // | || [O.6] FWD_DOC2  ||
OMNI_NODISCARD static inline omnicode_chassis_probe_t                                                                // | || [O.6] FWD_RET   ||
omni_chassis_probe_compile_time(void) OMNI_NOEXCEPT;                                                                 // | || [O.6] FWD_DECL  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.6] END_ASM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.7: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.7 MODEL||
// ||   : For Everyday Builders: Combines target CPU/OS, screen limits, and silicon cell rules into one 12B card.       : || [O.7] HUMAN     ||
// ||   : For Systems Programmers & Architects: Composes Floor 1 Leaves 0..2 so pure Y-Space checks run before [EXEC].  : || [O.7] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ O.8: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.8 GATE ||
// ||   : @intake_posture wx_safe=true|zero_deps=true|zero_heap=true|freestanding=true                                  : || [O.8] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true|extern_c=true|asm_safe=true|chambers=O.1..O.8|omit=none                        : || [O.8] POSTURE2  ||
// ||   : 12B ChassisProbe schema & T4 enum settled; yielding cleanly to Block 3 validation rules.                      : ||                 ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Pure Probe Coherence & Validation Rules   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order | [B.1] Probe Coherence Rule | [B.2] Floor 1 Leaf Cohesion | [B.3] WHY & Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.3) | Z=0 NAVIGATION MAP ]--------------------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   Probe Coherence    : `omni_chassis_probe_is_valid` checks 12B POD invariants cleanly.        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Leaves Coherence   : `omni_chassis_leaves_ok` composes target + view + cells leaf audits.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   WHY & Contract     : Pure Y-Space validator boundary; live [EXEC] probes dwell in Block 5.   | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Pure 12B ChassisProbe Validation Rule | Z=0 COHERENCE ]---------------------------------------+ || [B.1] PROBE_CHK ||
/// @brief Return true when a 12-byte host probe descriptor satisfies all Floor 1 ABI bounds.                        // | || [B.1] DOC_PV1   ||
/// @note Everyday: Verifies pointer width, language detection & screen column bounds on a 12B card.                 // | || [B.1] DOC_PV2   ||
/// @note Systems: Pure Y-Space validator rejecting 0/corrupt probe fields before Block 5 outputs.                   // | || [B.1] DOC_PV3   ||
/// @param[in] probe Host probe descriptor to validate.                                                              // | || [B.1] DOC_PV4   ||
/// @return True when every probe field lies inside Floor 1 ABI corridors.                                           // | || [B.1] DOC_PV5   ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1] FN_PV1    ||
omni_chassis_probe_is_valid(omnicode_chassis_probe_t probe) OMNI_NOEXCEPT {                                          // | || [B.1] FN_PV2    ||
  const bool ptr_ok = (probe.ptr_bits == (uint8_t)32U) || (probe.ptr_bits == (uint8_t)64U);                          // | || [B.1] PV_PTR    ||
  const bool lang_ok = (probe.c_std_tier != (uint8_t)0U) || (probe.cxx_std_tier != (uint8_t)0U);                     // | || [B.1] PV_LANG   ||
  const bool cols_ok = (probe.view_cols_min == (uint16_t)OMNI_VIEW_COLS_RESCUE)                                      // | || [B.1] PV_VMIN   ||
      && (probe.view_cols_max == (uint16_t)OMNI_VIEW_COLS_SOVEREIGN);                                                // | || [B.1] PV_VMAX   ||
  const bool arch_ok = (probe.arch_id <= (uint8_t)OMNI_ARCH_RISCV64)                                                 // | || [B.1] PV_ARCH   ||
      && (probe.plat_id <= (uint8_t)OMNI_PLAT_UEFI);                                                                 // | || [B.1] PV_PLAT   ||
  return ptr_ok && lang_ok && cols_ok && arch_ok;                                                                    // | || [B.1] PV_RET    ||
}                                                                                                                    // | || [B.1] END_PV    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ B.2: <Triangle> Composite Floor 1 Leaves Self-Check Rule | Z=0 COHESION ]-----------------------------------+ || [B.2] LEAVES_OK ||
/// @brief Return true when Floor 1 leaves 0..2 (target, view, cells) all pass self-audit cleanly.                   // | || [B.2] DOC_LV1   ||
/// @note Everyday: Confirms CPU/OS target, screen rules, and silicon cell sizes agree before boot.                  // | || [B.2] DOC_LV2   ||
/// @note Systems: Composes target, view & cells self-audits without mutating hardware state.                        // | || [B.2] DOC_LV3   ||
/// @return True iff all three lower Floor 1 leaves pass non-destructive verification.                               // | || [B.2] DOC_LV4   ||
OMNI_NODISCARD static inline bool omni_chassis_leaves_ok(void) OMNI_NOEXCEPT {                                       // | || [B.2] FN_LV     ||
  return omni_chassis_target_self_audit() && omni_chassis_view_self_audit()                                          // | || [B.2] LV_RET_A  ||
      && omni_chassis_cells_self_audit();                                                                            // | || [B.2] LV_RET_B  ||
}                                                                                                                    // | || [B.2] END_LV    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||                                                                                                                     ||                 ||
// ||   + - [ B.3: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.3 WHY  ||
// ||   : For Everyday Builders: Keeps probe checks cleanly separate from the C.1 functions that create hardware cards. : || [B.3] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pure Y-Space validator rules over target/view/cells without [EXEC] leak.: || [B.3] ENGINE    ||
// ||   : @body_contract archetype=operational|subsystems=3|zero_heap=true|omni_null=true|no_leak=true                  : || [B.3] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Probe ABI & Triad Gate  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] QA Index | [A.1] Static Pins | [A.2] Self-Audit | [A.3] Signal Triad | [A.4] Emergence & Edge  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ A.0: QA INDEX & Probe DAR Cell Map (A.0 -> A.1..A.4) | Z=0 BENCH ]------------------------------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Static ABI Calipers   : 3 OMNI_STATIC_ASSERT pins locking 12B POD, T4 status & std sum > 0.  | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] Non-Destructive Audit : `omni_chassis_self_audit` composes leaves 0..2 & 12B probe check.    | || [A.0] ITEM_2    ||
// || | - [A.3] [TRIAD]    Catch/Throw/Tripwire  : Live OMNI_TRIPWIRE & `omni_chassis_triad_gate` (+1/0/-1/-2 T4).      | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   Edge Probe & Contract : Boundary falsification, A.4..A.N seam & @audit_contract truth.       | || [A.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Three Compile-Time 12B ChassisProbe & T4 Pins | Z=0 CALIBERS ]--------------------------------+ || [A.1] PINS      ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_SZ_1  ||
    sizeof(omnicode_chassis_probe_t) == (size_t)OMNI_CHASSIS_PROBE_BYTES,                                            // | || [A.1] PIN_SZ_2  ||
    chassis_probe_pod_size_12b_pin, "omnicode_chassis_probe_t must be 12 bytes with zero pad"                        // | || [A.1] PIN_SZ_3  ||
);                                                                                                                 // ==| || [A.1] PIN_SZ_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_T4_1  ||
    ((int)OMNI_CHAS_PROCEED == 1) && ((int)OMNI_CHAS_HALT == -2),                                                    // | || [A.1] PIN_T4_2  ||
    chassis_probe_t4_enum_pin, "Quad-state chassis enum must pin PROCEED=+1 and HALT=-2"                             // | || [A.1] PIN_T4_3  ||
);                                                                                                                 // ==| || [A.1] PIN_T4_E  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_ST_1  ||
    OMNI_CHASSIS_STD_SUM > OMNI_U_CONST(0),                                                                          // | || [A.1] PIN_ST_2  ||
    chassis_probe_active_std_pin, "At least one ISO C or C++ dialect tier must stay positive"                        // | || [A.1] PIN_ST_3  ||
);                                                                                                                 // ==| || [A.1] PIN_ST_E  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.2: [VALIDATE] Composite Floor 1 Chassis Self-Audit Probe | Z=0 RUNTIME PROBE ]----------------------------+ || [A.2] AUDIT     ||
/// @brief Run non-destructive Floor 1 self-audit verifying leaves 0..2 and 12B host probe.                          // | || [A.2] DOC_SA1   ||
/// @note Everyday: Checks target, viewport, cell math & host card bounds before upper tracks boot.                  // | || [A.2] DOC_SA2   ||
/// @note Systems: Invoked by bedrock.h OMNI_BEDROCK_AUDIT_CORE & Block 5 C.1 execute_probe.                         // | || [A.2] DOC_SA3   ||
/// @return Boolean verdict true on clean Floor 1 calibration, false on any invariant drift.                         // | || [A.2] DOC_SA4   ||
OMNI_NODISCARD static inline bool omni_chassis_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2] FN_SELF   ||
  const omnicode_chassis_probe_t probe = omni_chassis_probe_compile_time();                                          // | || [A.2] GET_PRB   ||
  OMNI_THROW_IF(!omni_chassis_leaves_ok(), false);                                                                   // | || [A.2] TH_LVS    ||
  OMNI_THROW_IF(!omni_chassis_probe_is_valid(probe), false);                                                         // | || [A.2] TH_PRB    ||
  return true;                                                                                                       // | || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] END_SELF  ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.3: [TRIAD] Catch / Throw / Tripwire Signal Triad & T4 Interlock | AUDIT --> CLOSING ]---------------------+ || [A.3] TRIAD     ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_CHASSIS_BOOT_TIER == OMNI_TIER_MIN),                                                                       // | || [A.3] WIRE_2    ||
    chassis_probe_boot_tier_wire,                                                                                    // | || [A.3] WIRE_3    ||
    "Tripwire: ChassisProbe boot default_tier must start conservatively at OMNI_TIER_MIN (0)"                        // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/// @brief Evaluate hardware cacheline width via Floor 1 Catch / Throw / Tripwire triad gate.                        // | || [A.3] DOC_TG1   ||
/// @note Everyday: Rates cacheline size as ideal (+1), fallback (0), bad (-1), or halt.                             // | || [A.3] DOC_TG2   ||
/// @note Systems: Runs OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CATCH_OR cleanly.                                // | || [A.3] DOC_TG3   ||
/// @param[in] line_bytes Target CPU L1/L2 cache line width in bytes (32, 64, or 128).                               // | || [A.3] DOC_TG4   ||
/// @return Enumerated quad-state omnicode_chassis_status T4 gate verdict.                                           // | || [A.3] DOC_TG5   ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.3] TRIAD_RET ||
omni_chassis_triad_gate(uint16_t line_bytes) OMNI_NOEXCEPT {                                                         // | || [A.3] TRIAD_FN  ||
  uint8_t cls;                                                                                                       // | || [A.3] VAR_CLS   ||
  /* Guard baseline chassis health via fail-closed tripwire before trusting caller width input. */                   // | || [A.3] WHY_TRIP  ||
  OMNI_TRIPWIRE_GATE(omni_chassis_self_audit(), OMNI_CHAS_HALT);                                                     // | || [A.3] GATE_WIRE ||
  cls = omni_silicon_classify_cacheline(line_bytes);                                                                 // | || [A.3] GET_CLS   ||
  OMNI_THROW_IF(cls == (uint8_t)OMNI_TIER_NULL, OMNI_CHAS_ROLLBACK);                                                 // | || [A.3] THROW_BAD ||
  return OMNI_CATCH_OR(cls == (uint8_t)OMNI_TIER_IDEAL, OMNI_CHAS_PROCEED, OMNI_CHAS_AWAIT);                         // | || [A.3] CATCH_OR  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ A.4: [EMERGE] Composite Edge Corridor Probe, Dual WHY & @audit_contract | Z=0 EMERGENCE ]-------------------+ || [A.4] EMERGE    ||
/// @brief Run non-destructive boundary edge probe across viewport steps, slabs & triad gate.                        // | || [A.4] DOC_EG1   ||
/// @note Everyday: Tests off-by-one screen columns (79/120/142) and bad memory widths.                              // | || [A.4] DOC_EG2   ||
/// @note Systems: Probes 4 view rungs, 32/128B slabs/strides & triad +1/0/-1 convergence.                           // | || [A.4] DOC_EG3   ||
/// @return Enumerated quad-state verdict OMNI_CHAS_PROCEED (+1) or OMNI_CHAS_ROLLBACK (-1).                         // | || [A.4] DOC_EG4   ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.4] EDGE_RET  ||
omni_chassis_edge_probe(void) OMNI_NOEXCEPT {                                                                        // | || [A.4] EDGE      ||
  const bool views_ok = (omni_chassis_select_view_cols(0U) == 80U)                                                   // | || [A.4] VW_0      ||
      && (omni_chassis_select_view_cols(79U) == 80U)                                                                 // | || [A.4] VW_79     ||
      && (omni_chassis_select_view_cols(100U) == 100U)                                                               // | || [A.4] VW_100    ||
      && (omni_chassis_select_view_cols(120U) == 100U)                                                               // | || [A.4] VW_120    ||
      && (omni_chassis_select_view_cols(121U) == 121U)                                                               // | || [A.4] VW_121    ||
      && (omni_chassis_select_view_cols(142U) == 121U)                                                               // | || [A.4] VW_142    ||
      && (omni_chassis_select_view_cols(143U) == 143U);                                                              // | || [A.4] VW_143    ||
  const bool rows_ok = (omni_chassis_select_view_rows(0U) == 24U)                                                    // | || [A.4] RW_0      ||
      && (omni_chassis_select_view_rows(24U) == 24U) && (omni_chassis_select_view_rows(25U) == 25U)                  // | || [A.4] RW_25     ||
      && (omni_chassis_select_view_rows(39U) == 25U) && (omni_chassis_select_view_rows(40U) == 40U);                 // | || [A.4] RW_40     ||
  const bool slabs_ok = (omni_silicon_slab_bytes(32U) == 288U)                                                       // | || [A.4] SB_32     ||
      && (omni_silicon_slab_bytes(128U) == 1152U) && (omni_silicon_regbank_stride(32U) == 224U)                      // | || [A.4] RB_32     ||
      && (omni_silicon_regbank_stride(128U) == 256U);                                                                // | || [A.4] RB_128    ||
  const bool triad_ok = (omni_chassis_triad_gate(64U) == OMNI_CHAS_PROCEED)                                          // | || [A.4] TR_64     ||
      && (omni_chassis_triad_gate(32U) == OMNI_CHAS_AWAIT)                                                           // | || [A.4] TR_32     ||
      && (omni_chassis_triad_gate(128U) == OMNI_CHAS_AWAIT)                                                          // | || [A.4] TR_128    ||
      && (omni_chassis_triad_gate(48U) == OMNI_CHAS_ROLLBACK);                                                       // | || [A.4] TR_48     ||
  return (views_ok && rows_ok && slabs_ok && triad_ok && omni_chassis_self_audit())                                  // | || [A.4] EDGE_GATE ||
      ? OMNI_CHAS_PROCEED : OMNI_CHAS_ROLLBACK;                                                                      // | || [A.4] EDGE_RET2 ||
}                                                                                                                    // | || [A.4] EDGE_END  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ Dual WHY & @audit_contract Handshake | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] WHY      ||
// ||   : For Everyday Builders: Runs static POD pins, composite leaf checks & triad gates cleanly before Block 5.      : || [A.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Locks 4 compile checks (3 asserts + 1 wire) & composite Floor 1 audit.  : || [A.4] ENGINE    ||
// ||   : @audit_contract archetype=c_header_abi|verify=static_asserts|validate=self_audit|static_asserts=4             : || [A.4] CONTRACT  ||
// ||   : @audit_contract+ self_audit=true|signal_triad=true|t4_tripwires=true|bounds_checked=true|dar_cell=true        : || [A.4] CONTRACT+ ||
// ||   : @audit_contract+ zero_heap=true|non_destructive=true|no_leak=true|omni_null=true                              : || [A.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] EXEC PORT, T4 SWITCH & WEB ECHO | AUDIT --> CLOSING | Probe Epilogue | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Exec | [C.2] Seal & T4 | [C.3] Polyglot Close | [C.4] WHY | [C.5] WEB            || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     ||                 ||
// || +---[ C.0: CLOSING INDEX & Form-Aware Output Map (C.0 -> C.1..C.5) | Z=0 BENCH ]----------------------------------+ || [C.0] INDEX     ||
// || | - [C.1] [EXEC] Exec Procedures             : `omni_chassis_probe_compile_time`, `omni_chassis_execute_probe`.   | || [C.0] ITEM_1    ||
// || | - [C.2] Header Seal & Quad-State T4 Switch : OMNI_CHASSIS_PROBE_HEADER_ID & 4 T4 states (+1/0/-1/NULL).         | || [C.0] ITEM_2    ||
// || | - [C.3] Polyglot Extern-C & ASM Guard Pop  : Closes O.2 extern "C" cleanly inside !__ASSEMBLER__ before EOF.    | || [C.0] ITEM_3    ||
// || | - [C.4] Dual WHY & @closing_contract       : Readable sign-off, @closing_contract & zero Block 1..4 leakage.    | || [C.0] ITEM_4    ||
// || | - [C.5] Triadic 3rd Key & EOF Guard Close  : Final #endif at logical EOF below hull.                            | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.1: [EXEC] Host Chassis Probing & Audit-Gated Execution Procedures | Z=0 EXEC ]----------------------------+ || [C.1] EXEC      ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_EXEC1   ||
/// @brief Capture host ISA, OS, C/C++ std & view bounds into 12B POD at compile time.                               // | || [C.1] DOC_PR1   ||
/// @note Everyday: Fills the 12-byte hardware card with CPU, OS & safe screen bounds.                               // | || [C.1] DOC_PR2   ||
/// @note Systems: Pure inline procedure reading O.3/O.4 pins across C99..23 & C++20..23.                            // | || [C.1] DOC_PR3   ||
/// @return Fixed 12-byte omnicode_chassis_probe_t with ISA/OS/view limits.                                          // | || [C.1] DOC_PR4   ||
OMNI_NODISCARD static inline omnicode_chassis_probe_t                                                                // | || [C.1] FN_PR1    ||
omni_chassis_probe_compile_time(void) OMNI_NOEXCEPT {                                                                // | || [C.1] FN_PR2    ||
  omnicode_chassis_probe_t p;                                                                                        // | || [C.1] VAR_P     ||
  p.arch_id = (uint8_t)OMNI_ARCH_ID;                                                                                 // | || [C.1] SET_ARCH  ||
  p.plat_id = (uint8_t)OMNI_PLAT_ID;                                                                                 // | || [C.1] SET_PLAT  ||
  p.ptr_bits = (uint8_t)OMNI_PTR_BITS;                                                                               // | || [C.1] SET_PTR   ||
  p.endian_little = (uint8_t)OMNI_ENDIAN_LITTLE;                                                                     // | || [C.1] SET_END   ||
  p.c_std_tier = (uint8_t)OMNI_C_STD_TIER;                                                                           // | || [C.1] SET_C     ||
  p.cxx_std_tier = (uint8_t)OMNI_CXX_STD_TIER;                                                                       // | || [C.1] SET_CXX   ||
  p.hosted_env = (uint8_t)OMNI_HOSTED;                                                                               // | || [C.1] SET_HOST  ||
  /* Boot at MIN (-1 lens) so upper tracks scale up only after host checks pass. */                                  // | || [C.1] WHY_TIER  ||
  p.default_tier = (uint8_t)OMNI_CHASSIS_BOOT_TIER;                                                                  // | || [C.1] SET_TIER  ||
  p.view_cols_min = (uint16_t)OMNI_VIEW_COLS_RESCUE;                                                                 // | || [C.1] SET_VMIN  ||
  p.view_cols_max = (uint16_t)OMNI_VIEW_COLS_SOVEREIGN;                                                              // | || [C.1] SET_VMAX  ||
  return p;                                                                                                          // | || [C.1] RET_P     ||
}                                                                                                                    // | || [C.1] END_PR    ||
/// @brief Execute audit-gated Floor 1 chassis probe writing 12B descriptor to out_probe.                            // | || [C.1] DOC_EX1   ||
/// @note Everyday: Checks Floor 1 safety limits first, then fills the caller's 12B hardware card.                   // | || [C.1] DOC_EX2   ||
/// @note Systems: Block 5 [EXEC] procedure calling Block 4 self_audit with zero DAR macro leaks.                    // | || [C.1] DOC_EX3   ||
/// @param[out] out_probe Caller-owned non-null 12B omnicode_chassis_probe_t output destination.                     // | || [C.1] DOC_EX4   ||
/// @return Quad-state omnicode_chassis_status verdict (+1 PROCEED, -1 ROLLBACK, or -2 HALT).                        // | || [C.1] DOC_EX5   ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [C.1] FN_EX1    ||
omni_chassis_execute_probe(omnicode_chassis_probe_t *out_probe) OMNI_NOEXCEPT {                                      // | || [C.1] FN_EX2    ||
  if (out_probe == OMNI_NULL) {                                                                                      // | || [C.1] EX_NULL   ||
    return OMNI_CHAS_ROLLBACK;                                                                                       // | || [C.1] EX_RB     ||
  }                                                                                                                  // | || [C.1] EX_ENDN   ||
  /* Sandwich Effect: invoke Block 4 self-audit gate before writing live probe output. */                            // | || [C.1] WHY_SAND  ||
  if (!omni_chassis_self_audit()) {                                                                                  // | || [C.1] EX_GATE   ||
    return OMNI_CHAS_HALT;                                                                                           // | || [C.1] EX_HALT   ||
  }                                                                                                                  // | || [C.1] EX_ENDG   ||
  *out_probe = omni_chassis_probe_compile_time();                                                                    // | || [C.1] EX_STORE  ||
  return OMNI_CHAS_PROCEED;                                                                                          // | || [C.1] EX_OK     ||
}                                                                                                                    // | || [C.1] END_EX    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_EXEC2   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.2: Header Identity Seal, Quad-State T4 Switch & Batons | Z=0 PORT ]---------------------------------------+ || [C.2] PORT      ||
/** @brief Canonical Track 0 Floor 1 Leaf 3 identity seal matching Block 1 @id. */                                   // | || [C.2] DOC_ID    ||
#define OMNI_CHASSIS_PROBE_HEADER_ID "omnicode.track0.bedrock.chassis.probe.h"                                       // | || [C.2] SEAL_ID   ||
// || | - proceed  : +1:PROCEED   ( Verified 12B ChassisProbe POD, composite leaf audit & triad/edge gates )            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Degraded MIN fallback active cleanly while Pass-2 capabilities await calibration )  | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Null out_probe pointer or invalid cacheline width trapped cleanly )                 | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken 12B POD size or leaf self-audit failure aborts execution closed )            | || [C.2] POS_4     ||
// || | - batons   : bedrock/chassis/chassis.h | bedrock.h | chassis/probe.rs | c_chassis_test.c                        | || [C.2] CONSUMERS ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// || +---[ C.3: Polyglot Extern-C & Assembler Firewall Closure | Z=0 CLOSURE ]-----------------------------------------+ || [C.3] CPP_ASM   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_OPEN    ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
}                                                                                                                    // | || [C++] EXTERN_CL ||
#endif /* __cplusplus */                                                                                             // | || [C++] EXTERN_EN ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_CLOSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.4: Dual-Audience Closing WHY & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - + || [C.4] WHY_SEAL  ||
// ||   : For Everyday Builders: Confirms 12B probe card assembly and safety gates seal cleanly before boot.            : || [C.4] HUMAN     ||
// ||   : For Systems Programmers & Consumers: Closes extern "C", hosts C.1 [EXEC] probe ports & leaks zero Block 1..4. : || [C.4] ENGINE    ||
// ||   : @closing_contract archetype=c_header|seal_macro=true|guard_close=true|extern_c_close=true                     : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ t4_positions=4|third_key=true|zero_heap=true|no_leak=true                                  : || [C.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// ||   + - [ C.5: TRIADIC 3RD KEY WITNESS (OPEN:WEB)    | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - + || [C.5] 3RD_KEY   ||
// ||   : @scripture_third_key Philippians 1:30 (open:WEB) [C120.240[++++-]]                                            : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + ||                 ||
// ||                                                                                                                     ||                 ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CHASSIS_PROBE_H */
