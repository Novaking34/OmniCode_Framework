// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 1 12B ChassisProbe       | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, stratum, width ladder, seams & laws.     | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect 12B ChassisProbe brief. | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/chassis/probe.h                    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.chassis.probe.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 1 Chassis Leaf 3 (12B ChassisProbe ABI, 8B/20B PODs & Twin-Rail Gate)    | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_chassis_leaf_3                                                           | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-10                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          12B Host ChassisProbe POD, Composite Leaf Audit, 8B/20B Probe PODs & Twin-Rail Execution Gate    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 1 Leaf 3 12B ChassisProbe & Twin-Rail Baton 0x08)       | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) zero-heap 12B POD population, composite 0x07 leaf audit & quad-state T4 probe gates         | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       OMNICODE_ENHANCEMENT                                                                             | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | asm_safe_pins | chassis_probe_12b_abi                                            | || [EXT] FORMAT    ||
// || | @width_ladder  8B cfg <=> 12B ChassisProbe <=> 20B Flight Card (0x01|0x02|0x04 -> baton 0x08)                   | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | -1:ROLLBACK | 0:AWAIT (32b/partial/step) | +1:PROCEED (64b nominal, baton 0x08) | || [EXT] ENVELOPE  ||
// || | @tags          domain:chassis subsystem:probe subsystems:3 class:c_header floor:1 leaf:3                        | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/chassis/{target,view,cells}.h | out: chassis.h, bedrock.h, probe.rs                  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Composes target+view+cells (0x07) & prelude (0xFF) outside !__ASSEMBLER__; zero libc headers. | || [M.6] INVAR 2   ||
// || |                3. 12B omnicode_chassis_probe_t (0 pad), 8B cfg & 20B Flight Card match Rust/CGO byte-for-byte.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Peter 1:7                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "That the trial of your faith, being much more precious than of gold that perisheth, though it be tried with: || [Z:-1] ANCHOR   ||
// ||   :    fire, might be found unto praise and honour and glory at the appearing of Jesus Christ:" [C125.6]          : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web Exodus 16:4                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "Then said Yahweh to Moses, \"Behold, I will rain bread from the sky for you, and the people shall go out   : || [Z:-1] LIGHT    ||
// ||   :    and gather a day's portion every day, that I may test them, whether they will walk in my law, or not.\""   : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C125.6[---+-]] (1 Peter 1:7) | [C8.7[---+0]] (Exodus 16:4)                                    : || [Z:-1] COORDS   ||
// ||   : @principle     Live 12B chassis probing passes four-way self-audit fire before yielding output to callers     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:5526db9c58535e3464ca5b83:928762566db5cc006ec94ebdd2ad2c80450dfcd1a4dbb0d2      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Gathers CPU, OS, pointer width, language dialect & safe screen limits into one exact : || [M.8] HUMAN     ||
// ||   :     12-byte hardware nameplate only after every Floor 1 and Floor 0 safety check clears cleanly.              : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Floor 1 Leaf 3 owning omnicode_chassis_status, 12B ChassisProbe POD,  : || [M.8] ENGINE    ||
// ||   :     8B/20B Probe policy & Flight Card PODs, composite 0x07 self-audit, 4-Signal Quad & Block 5 [EXEC] ports.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 12B ChassisProbe ABI, W^X/zero-heap safety & V2 witness locked; yielding Static Hemisphere X->B2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 12B ChassisProbe & 8B/20B PODs   | [Z:+1] THRESHOLD|| [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 1 Leaf 3 Probe Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..C++23 + ASM Floor 1 Leaf 3 probe leaf. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 0..2 Intake & Extern-C  : Mounts target+view+cells (0x07) & opens C++ extern "C" under !ASM.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 12B/8B/20B POD sizes, 0x08 baton, 0x07/0xFF seals & sentinels. | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, boot_tier/require_64bit clamps, T4 enums & 12B/8B/20B.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience probe model + verified class=c_header intake posture.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 1 Leaf 3 once-guard matched at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across staged chassis.h loads while giving clangd a clean document root.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_CHASSIS_PROBE_H cleanly outside !__ASSEMBLER__ for GAS .S parity.     | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 1 Leaf 3 12B ChassisProbe POD, 8B/20B PODs & Twin-Rail T4 gates. */                   // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_CHASSIS_PROBE_H                                                                      // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_CHASSIS_PROBE_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Upward Leaf 0..2 Intake (target + view + cells) & Extern-C Baton | Z=0 FIREWALL ]----------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls Floor 1 leaves 0..2 (target+view+cells = 0x07) & opens C++ extern "C" inside !__ASSEMBLER__.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 3 -> Leaves 0..2 -> Floor 0 prelude.h) while keeping GAS .S pure.| || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes Leaves 0..2 before !__ASSEMBLER__ so ASM inherits Rev 5, 0x07 leaf pins & 0xFF prelude.    | || [O.2] DOC_HOW   ||
#include "bedrock/chassis/target.h"                                                                                  // | || [O.2] INC_TGT   ||
#include "bedrock/chassis/view.h"                                                                                    // | || [O.2] INC_VIEW  ||
#include "bedrock/chassis/cells.h"                                                                                   // | || [O.2] INC_CELLS ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 12B/8B/20B POD Sizes, 0x08 Baton & Fault Sentinels | Z=0 AXIOMS ]----------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 12B probe / 8B cfg / 20B card widths, 0x08 baton, 0x07/0xFF masks & fault sentinels.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees packed C/Rust/Go/ASM binary ABI layout with zero bare magic numbers in Blocks 3..5.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe scalar constants; O.3.2 mirrors hoverable enums + void/corridor fault probes.   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, POD Sizes, Upstream Masks & Baton Pins ]-------------------------------| || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 1 Leaf 3 Probe ABI interface revision pin (Rev 5). */                                     // | || [O.3.1] DOC_PRV ||
#define OMNI_PROBE_INTERFACE_REV OMNI_U_CONST(5)                                                                   // ==| || [PIN] P_REV=5   ||
#ifndef OMNI_CHASSIS_INTERFACE_REV                                                                                   // | || [O.3.1] IRV_IF  ||
/** @brief Track 0 Floor 1 silicon chassis interface revision clamped strictly to Rev 5. */                          // | || [O.3.1] DOC_IRV ||
#define OMNI_CHASSIS_INTERFACE_REV OMNI_U_CONST(5)                                                                 // ==| || [PIN] CHAS_REV5 ||
#endif /* OMNI_CHASSIS_INTERFACE_REV */                                                                              // | || [O.3.1] IRV_END ||
#if (OMNI_CHASSIS_INTERFACE_REV != OMNI_PROBE_INTERFACE_REV)                                                         // | || [O.3.1] CHK_REV ||
#error "O.3 OMNI_CHASSIS_INTERFACE_REV diverged from Rev 5 probe pin"                                                // | || [O.3.1] ERR_REV ||
#endif                                                                                                               // | || [O.3.1] END_CHK ||
/** @brief Fixed wire/ABI byte size of omnicode_chassis_probe_t (12 B, zero padding holes). */                       // | || [O.3.1] DOC_P12 ||
#define OMNI_CHASSIS_PROBE_BYTES OMNI_U_CONST(12)                                                                  // ==| || [PIN] PROBE_12B ||
/** @brief Fixed wire/ABI byte size of omnicode_probe_cfg_t (8 B, zero padding holes). */                            // | || [O.3.1] DOC_C8  ||
#define OMNI_PROBE_CFG_BYTES OMNI_U_CONST(8)                                                                       // ==| || [PIN] CFG_8B    ||
/** @brief Fixed wire/ABI byte size of omnicode_probe_flight_card_t (20 B, zero padding). */                         // | || [O.3.1] DOC_F20 ||
#define OMNI_PROBE_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                              // ==| || [PIN] FC_20B    ||
/** @brief Floor 1 Leaf 3 cumulative baton bit (0x08 = probe.h). */                                                  // | || [O.3.1] DOC_BT8 ||
#define OMNI_PROBE_BATON_BIT OMNI_U_CONST(8)                                                                       // ==| || [PIN] BATON_08  ||
/** @brief Required upstream Floor 1 leaves mask (target 0x01 | view 0x02 | cells 0x04 = 0x07). */                   // | || [O.3.1] DOC_ULM ||
#define OMNI_PROBE_UPSTREAM_LEAVES_MASK OMNI_U_CONST(7)                                                            // ==| || [PIN] UP_0x07   ||
/** @brief Required upstream Floor 0 prelude bitmask (0xFF = all 8 Floor 0 leaves active). */                        // | || [O.3.1] DOC_UPM ||
#define OMNI_PROBE_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(255)                                                         // ==| || [PIN] UP_0xFF   ||
/** @brief Maximum valid boolean value for hosted_env / require_64bit fields (1). */                                 // | || [O.3.1] DOC_HMX ||
#define OMNI_PROBE_HOSTED_MAX OMNI_U_CONST(1)                                                                        // | || [PIN] BOOL_MAX1 ||
/** @brief Maximum valid boolean value for endian_little field (1=LE, 0=BE). */                                      // | || [O.3.1] DOC_EMX ||
#define OMNI_PROBE_ENDIAN_MAX OMNI_U_CONST(1)                                                                        // | || [PIN] END_MAX1  ||
// || | ---[ O.3.2: Hoverable C/C++ Axiom Enum Mirrors & Named Void / Fault-Probe Sentinels ]-------------------------  | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Host C/C++ total active standard tier sum verified positive at compile time. */                           // | || [O.3.2] DOC_STD ||
#define OMNI_CHASSIS_STD_SUM (OMNI_C_STD_TIER + OMNI_CXX_STD_TIER)                                                 // ==| || [PIN] STD_SUM   ||
/** @brief Hoverable C/C++ enum mirrors of Floor 1 Leaf 3 probe ABI axioms. */                                       // | || [O.3.2] DOC_AXE ||
enum omnicode_chassis_probe_axioms {                                                                                 // | || [O.3.2] EN_OPN  ||
  OMNI_PROBE_AXIOM_REV = 5,           /**< Mirror of OMNI_PROBE_INTERFACE_REV (Rev 5). */                            // | || [O.3.2] AX_REV  ||
  OMNI_PROBE_AXIOM_BYTES = 12,        /**< Mirror of OMNI_CHASSIS_PROBE_BYTES (12 B). */                             // | || [O.3.2] AX_P12  ||
  OMNI_PROBE_AXIOM_CFG_BYTES = 8,     /**< Mirror of OMNI_PROBE_CFG_BYTES (8 B). */                                  // | || [O.3.2] AX_C8   ||
  OMNI_PROBE_AXIOM_CARD_BYTES = 20,   /**< Mirror of OMNI_PROBE_FLIGHT_CARD_BYTES (20 B). */                         // | || [O.3.2] AX_F20  ||
  OMNI_PROBE_AXIOM_BATON = 8,         /**< Mirror of OMNI_PROBE_BATON_BIT (0x08). */                                 // | || [O.3.2] AX_BT8  ||
  OMNI_PROBE_AXIOM_LEAVES_MASK = 7,   /**< Mirror of OMNI_PROBE_UPSTREAM_LEAVES_MASK (0x07). */                      // | || [O.3.2] AX_UP7  ||
  OMNI_PROBE_AXIOM_PRELUDE_MASK = 255  /**< Mirror of OMNI_PROBE_UPSTREAM_PRELUDE_MASK (0xFF). */                    // | || [O.3.2] AX_UPFF ||
};                                                                                                                   // | || [O.3.2] EN_END  ||
/** @brief 32-bit all-ones poison sentinel trapping corrupt version_tag fields as NULL:HALT. */                      // | || [O.3.2] DOC_V32 ||
#define OMNI_PROBE_VOID_REV32 ((uint32_t)0xFFFFFFFFUL)                                                               // | || [PIN] VOID_R32  ||
/** @brief 16-bit all-ones poison sentinel trapping corrupt viewport bounds as NULL:HALT. */                         // | || [O.3.2] DOC_V16 ||
#define OMNI_PROBE_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                         // | || [PIN] VOID_U16  ||
/** @brief 8-bit all-ones poison sentinel trapping corrupt probe/cfg bytes as NULL:HALT. */                          // | || [O.3.2] DOC_V8  ||
#define OMNI_PROBE_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                             // | || [PIN] VOID_U8   ||
/** @brief Stale Rev 4 tag probe constant for -1:ROLLBACK version skew verification. */                              // | || [O.3.2] DOC_ST4 ||
#define OMNI_PROBE_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                            // | || [PIN] STALE_R4  ||
/** @brief Out-of-corridor architecture ID probe constant (7 > OMNI_ARCH_RISCV32). */                                // | || [O.3.2] DOC_BA7 ||
#define OMNI_PROBE_BAD_ARCH7 ((uint8_t)OMNI_U_CONST(7))                                                              // | || [PIN] BAD_ARC7  ||
/** @brief Out-of-corridor platform ID probe constant (5 > OMNI_PLAT_UEFI). */                                       // | || [O.3.2] DOC_BP5 ||
#define OMNI_PROBE_BAD_PLAT5 ((uint8_t)OMNI_U_CONST(5))                                                              // | || [PIN] BAD_PLT5  ||
/** @brief Non-rung pointer width probe constant (48b not in {32, 64}) for fault tests. */                           // | || [O.3.2] DOC_B48 ||
#define OMNI_PROBE_BAD_PTR48 ((uint8_t)OMNI_U_CONST(48))                                                             // | || [PIN] BAD_PTR48 ||
/** @brief Out-of-corridor boolean probe constant (2 > 1) for endian/hosted/req64 tests. */                          // | || [O.3.2] DOC_BB2 ||
#define OMNI_PROBE_BAD_BOOL2 ((uint8_t)OMNI_U_CONST(2))                                                              // | || [PIN] BAD_BL2   ||
/** @brief Out-of-corridor boot tier probe constant (3 > OMNI_TIER_MAX). */                                          // | || [O.3.2] DOC_BT3 ||
#define OMNI_PROBE_BAD_TIER3 ((uint8_t)OMNI_U_CONST(3))                                                              // | || [PIN] BAD_TR3   ||
/** @brief Out-of-corridor upstream leaves mask probe constant (8 > 0x07). */                                        // | || [O.3.2] DOC_BM8 ||
#define OMNI_PROBE_BAD_MASK8 ((uint8_t)OMNI_U_CONST(8))                                                              // | || [PIN] BAD_MSK8  ||
/** @brief Valid partial upstream leaves mask probe constant (0x03 = target|view -> AWAIT). */                       // | || [O.3.2] DOC_PM3 ||
#define OMNI_PROBE_PARTIAL_MASK3 ((uint8_t)OMNI_U_CONST(3))                                                          // | || [PIN] PART_MK3  ||
/** @brief Off-by-one below-rescue column probe constant (79 < 80). */                                               // | || [O.3.2] DOC_C79 ||
#define OMNI_PROBE_BAD_COLS79 ((uint16_t)OMNI_U_CONST(79))                                                           // | || [PIN] BAD_CL79  ||
/** @brief Off-by-one below-content column edge probe constant (120 < 121). */                                       // | || [O.3.2] DOC_120 ||
#define OMNI_PROBE_EDGE_COLS120 ((uint16_t)OMNI_U_CONST(120))                                                        // | || [PIN] EDG_CL120 ||
/** @brief Off-by-one below-sovereign column probe constant (142 < 143). */                                          // | || [O.3.2] DOC_142 ||
#define OMNI_PROBE_BAD_COLS142 ((uint16_t)OMNI_U_CONST(142))                                                         // | || [PIN] BAD_CL142 ||
/** @brief Off-by-one below-ideal row edge probe constant (39 < 40). */                                              // | || [O.3.2] DOC_R39 ||
#define OMNI_PROBE_EDGE_ROWS39 ((uint16_t)OMNI_U_CONST(39))                                                          // | || [PIN] EDG_RW39  ||
/** @brief Synthetic ISO C11 dialect tag (11) used inside non-destructive split-brain tests. */                      // | || [O.3.2] DOC_S11 ||
#define OMNI_PROBE_SYNTH_C11 ((uint8_t)OMNI_U_CONST(11))                                                             // | || [PIN] SYN_C11   ||
/** @brief Synthetic ISO C++20 dialect tag (20) used inside non-destructive split-brain tests. */                    // | || [O.3.2] DOC_S20 ||
#define OMNI_PROBE_SYNTH_CXX20 ((uint8_t)OMNI_U_CONST(20))                                                           // | || [PIN] SYN_CXX20 ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Boot/64-Bit Policy Clamps & 12B/8B/20B Probe POD Ontology | Z=0 FALLBACK ]----------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config, clamps boot_tier & require_64bit, and defines T4 + 12B/8B/20B Probe PODs.    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors boot policy, Twin-Rail status enums & zero-pad binary ABI cards before Block 3 gates run.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves via #error; O.4.3 binds T4 enums, 12B/8B/20B PODs & fwd.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Probe Override Latch) ]------------------------------- | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_PROBE_HAS_GEN_CONFIG 1                                                                                  // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_PROBE_HAS_GEN_CONFIG                                                                                    // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_PROBE_HAS_GEN_CONFIG 0                                                                                  // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BG  ||
/** @brief Shared bedrock generated-config latch mirrored from OMNI_PROBE_HAS_GEN_CONFIG. */                         // | || [O.4.1] DOC_BG  ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_PROBE_HAS_GEN_CONFIG                                                        // | || [O.4.1] SET_BG  ||
#endif                                                                                                               // | || [O.4.1] END_BG  ||
#if (OMNI_PROBE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                             // | || [O.4.1] CHK_IN0 ||
/** @brief Compile-time provenance: 1 when generated config header override applied. */                              // | || [O.4.1] DOC_IN0 ||
#define OMNI_PROBE_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON0 ||
#elif defined(OMNI_CHASSIS_BOOT_TIER)                                                                                // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated config or BOOT_TIER override applied. */                        // | || [O.4.1] DOC_IN1 ||
#define OMNI_PROBE_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_PROBE_REQUIRE_64BIT)                                                                              // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when OMNI_PROBE_REQUIRE_64BIT override applied. */                             // | || [O.4.1] DOC_IN2 ||
#define OMNI_PROBE_CFG_INJECTED 1                                                                                    // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 probe defaults apply. */                               // | || [O.4.1] DOC_IN0 ||
#define OMNI_PROBE_CFG_INJECTED 0                                                                                    // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Boot-Tier & 64-Bit Enforcement Policy Valves with Corridor Clamps ]-------------------  | || [O.4.2] CLAMPS  ||
#ifndef OMNI_CHASSIS_BOOT_TIER                                                                                       // | || [O.4.2] CHK_BT  ||
/** @brief Initial conservative boot elasticity tier placed inside probe.default_tier at t=0. */                     // | || [O.4.2] DOC_BT  ||
#define OMNI_CHASSIS_BOOT_TIER OMNI_TIER_MIN                                                                         // | || [DFLT] TIER=0   ||
#endif /* OMNI_CHASSIS_BOOT_TIER */                                                                                  // | || [O.4.2] END_BT  ||
#ifndef OMNI_PROBE_REQUIRE_64BIT                                                                                     // | || [O.4.2] CHK_64  ||
/** @brief Overridable 64-bit host pointer requirement (0=allow 32b AWAIT, 1=enforce 64b). */                        // | || [O.4.2] DOC_64  ||
#define OMNI_PROBE_REQUIRE_64BIT OMNI_U_CONST(0)                                                                     // | || [DFLT] REQ64=0  ||
#endif /* OMNI_PROBE_REQUIRE_64BIT */                                                                                // | || [O.4.2] END_64  ||
#if ((OMNI_CHASSIS_BOOT_TIER + 0) < 0) || (OMNI_CHASSIS_BOOT_TIER > OMNI_TIER_MAX)                                   // | || [O.4.2] CLM_BT  ||
#error "O.4.2 OMNI_CHASSIS_BOOT_TIER must stay within [OMNI_TIER_MIN..OMNI_TIER_MAX] (0..2)"                         // | || [O.4.2] ERR_BT  ||
#endif                                                                                                               // | || [O.4.2] END_CBT ||
#if ((OMNI_PROBE_REQUIRE_64BIT + 0) < 0) || (OMNI_PROBE_REQUIRE_64BIT > OMNI_PROBE_HOSTED_MAX)                       // | || [O.4.2] CLM_64  ||
#error "O.4.2 OMNI_PROBE_REQUIRE_64BIT must stay within {0, 1}"                                                      // | || [O.4.2] ERR_64  ||
#endif                                                                                                               // | || [O.4.2] END_C64 ||
#if (OMNI_PROBE_REQUIRE_64BIT == 1) && (OMNI_PTR_BITS != OMNI_TARGET_PTR_ABS_MAX)                                    // | || [O.4.2] CLM_P64 ||
#error "O.4.2 OMNI_PROBE_REQUIRE_64BIT=1 forbids compiling on non-64-bit targets"                                    // | || [O.4.2] ERR_P64 ||
#endif                                                                                                               // | || [O.4.2] END_P64 ||
// || | ---[ O.4.3: Provenance, Twin-Rail (CPI- <-> -SI), 12B Probe, 8B Cfg & 20B Flight Card PODs ]------------------  | || [O.4.3] POD_ONT ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Provenance tag identifying where Leaf 3 probe policy values originated. */                                // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_probe_source {                                                                                 // | || [O.4.3] SRC_OPN ||
  OMNI_PROBE_SRC_FALLBACK = 0, /**< Pure Block 2 O.4.2 conservative defaults (boot_tier=0). */                       // | || [O.4.3] SRC_0   ||
  OMNI_PROBE_SRC_CONFIG = 1,      /**< Generated bedrock_config.gen.h or -D override injection. */                   // | || [O.4.3] SRC_1   ||
  OMNI_PROBE_SRC_DATA = 2,        /**< Caller-supplied 8B omnicode_probe_cfg_t policy card. */                       // | || [O.4.3] SRC_2   ||
  OMNI_PROBE_SRC_CONFIG_DATA = 3  /**< Config-seeded + data-hydrated (SRC_CONFIG|SRC_DATA). */                       // | || [O.4.3] SRC_3   ||
} omnicode_probe_source_t;                                                                                           // | || [O.4.3] SRC_END ||
/**
 * @brief Quad-state T4 outcome from Floor 1 chassis probes, gates & Micro -SI rail.
 * @note Everyday: Tells if hardware passed (+1), stepped down (0), failed (-1), or halted (-2).
 * @note Systems: Signed T4 status (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT) for C/C++.
 */                                                                                                                  // | || [O.4.3] DOC_ST  ||
enum omnicode_chassis_status {                                                                                       // | || [O.4.3] EN_OPEN ||
  OMNI_CHAS_PROCEED = 1,   /**< Nominal +1:PROCEED: 64-bit host, 0x07 leaves & ABI verified. */                    // ==| || [+1] PROCEED    ||
  OMNI_CHAS_AWAIT = 0,     /**< Balanced 0:AWAIT: safe 32b/unknown/partial fallback active. */                       // | || [0] AWAIT       ||
  OMNI_CHAS_ROLLBACK = -1, /**< Reject -1:ROLLBACK: invalid width, null sink or corridor drift. */                   // | || [-1] ROLLBACK   ||
  OMNI_CHAS_HALT = -2      /**< Fail-closed NULL:HALT: void/poison/split-brain or seal breach. */                    // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4.3] EN_END  ||
/** @brief Canonical typedef alias for enum omnicode_chassis_status (-SI status rail). */                            // | || [O.4.3] DOC_STA ||
typedef enum omnicode_chassis_status omnicode_chassis_status_t;                                                      // | || [O.4.3] ST_TYPE ||
/** @brief Macro CPI- ground clarity rail paired monotonically with Micro -SI status. */                             // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_probe_cpi_signal {                                                                             // | || [O.4.3] CPI_OPN ||
  OMNI_PROBE_CPI_CLEAR = 1,  /**< +1:CLEAR -- ground probe axioms, 0x07 & 0xFF seals clear. */                     // ==| || [+1] CLEAR      ||
  OMNI_PROBE_CPI_CATCH = 0,  /**<  0:CATCH -- fallback, override or degraded host held calmly. */                    // | || [0] CATCH       ||
  OMNI_PROBE_CPI_THROW = -1, /**< -1:THROW -- recoverable probe corridor or policy fault. */                         // | || [-1] THROW      ||
  OMNI_PROBE_CPI_TRIP = -2   /**< NULL:TRIP -- void/poison/split-brain or seal breach locked. */                     // | || [NULL] TRIP     ||
} omnicode_probe_cpi_signal_t;                                                                                       // | || [O.4.3] CPI_END ||
/**
 * @brief Fixed 12-byte compile-time host chassis descriptor (0 padding holes).
 * @note Everyday: Stores host CPU, OS/mode, pointer size, dialect & screen column bounds.
 * @note Systems: Matches C++, Rust ChassisProbe, Go CGO & ASM byte offsets 0..11 identically.
 */                                                                                                                  // | || [O.4.3] DOC_STR ||
struct omnicode_chassis_probe {                                                                                      // | || [O.4.3] CHAS_ST ||
  uint8_t arch_id;         /**< Host CPU ISA ID (OMNI_ARCH_* constant; byte offset 0). */                            // | || [O.4.3] F_ARCH  ||
  uint8_t plat_id;         /**< Host OS/firmware ID (OMNI_PLAT_* constant; byte offset 1). */                        // | || [O.4.3] F_PLAT  ||
  uint8_t ptr_bits;        /**< Native pointer bit width (32 or 64; byte offset 2). */                               // | || [O.4.3] F_PTR   ||
  uint8_t endian_little;   /**< Byte order flag (1=little-endian, 0=big-endian; byte offset 3). */                   // | || [O.4.3] F_END   ||
  uint8_t c_std_tier;      /**< Active ISO C tier (23/17/11/9 or 0 in C++; byte offset 4). */                        // | || [O.4.3] F_CSTD  ||
  uint8_t cxx_std_tier;    /**< Active ISO C++ tier (23/20/17/11 or 0 in C; byte offset 5). */                       // | || [O.4.3] F_CXX   ||
  uint8_t hosted_env;      /**< Host flag (1=hosted OS, 0=bare/UEFI; byte offset 6). */                              // | || [O.4.3] F_HOST  ||
  uint8_t default_tier;    /**< Boot elasticity tier (OMNI_TIER_MIN at t=0; byte offset 7). */                       // | || [O.4.3] F_TIER  ||
  uint16_t view_cols_min;  /**< Safe narrowest operator view column ceiling (80; bytes 8..9). */                     // | || [O.4.3] F_VMIN  ||
  uint16_t view_cols_max;  /**< Wide Option A Sovereign Vault ceiling (143; bytes 10..11). */                        // | || [O.4.3] F_VMAX  ||
};                                                                                                                   // | || [O.4.3] END_STR ||
/** @brief Canonical typedef alias for 12-byte struct omnicode_chassis_probe. */                                     // | || [O.4.3] DOC_PTD ||
typedef struct omnicode_chassis_probe omnicode_chassis_probe_t;                                                      // | || [O.4.3] TYPEDEF ||
/** @brief Fixed 8-byte stack-only Floor 1 Leaf 3 probe policy card (0 padding holes). */                            // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_probe_cfg {                                                                                  // | || [O.4.3] CFG_OPN ||
  uint32_t version_tag;          /**< Expected OMNI_PROBE_INTERFACE_REV (5; 0/0xFFFFFFFF=HALT). */                   // | || [O.4.3] CF_REV  ||
  uint8_t boot_tier;             /**< Requested boot tier [0..2] (0xFF=HALT, >2=ROLLBACK). */                        // | || [O.4.3] CF_BT   ||
  uint8_t require_64bit;         /**< 64-bit host gate {0,1} (0xFF=HALT, >1=ROLLBACK). */                            // | || [O.4.3] CF_R64  ||
  uint8_t expected_leaves_mask;  /**< Upstream leaves mask (0x07 nominal, 1..6 AWAIT, 0/>7 RBK). */                  // | || [O.4.3] CF_LVS  ||
  uint8_t reserved_zero;         /**< Reserved zero pad byte (0 nominal, 0xFF HALT, !=0 RBK). */                     // | || [O.4.3] CF_RSV  ||
} omnicode_probe_cfg_t;                                                                                              // | || [O.4.3] CFG_END ||
/** @brief Fixed 20-byte stack-only Leaf 3 Flight Card capturing 4-room proof & Twin-Rail state. */                  // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_probe_flight_card {                                                                          // | || [O.4.3] FC_OPN  ||
  uint32_t interface_rev;  /**< Active Leaf 3 probe ABI revision (5; bytes 0..3). */                                 // | || [O.4.3] FC_REV  ||
  uint16_t active_cols_max;/**< Active Sovereign column ceiling (143; bytes 4..5). */                                // | || [O.4.3] FC_COLS ||
  uint8_t arch_id;         /**< Verified host CPU ISA ID (0..6; byte 6). */                                          // | || [O.4.3] FC_ARC  ||
  uint8_t plat_id;         /**< Verified host OS/firmware ID (0..4; byte 7). */                                      // | || [O.4.3] FC_PLT  ||
  uint8_t ptr_bits;        /**< Verified host pointer width (32 or 64; byte 8). */                                   // | || [O.4.3] FC_PTR  ||
  uint8_t boot_tier;       /**< Resolved cold-boot elasticity tier (0..2; byte 9). */                                // | || [O.4.3] FC_BT   ||
  uint8_t source;          /**< Resolved 2-bit provenance (0..3; byte 10). */                                        // | || [O.4.3] FC_SRC  ||
  uint8_t commit_ok;       /**< 1 iff Sandwich gate approved commit & baton 0x08 (byte 11). */                       // | || [O.4.3] FC_CMT  ||
  int8_t sec1_verify;      /**< Block 4 A.1 Always-Pass T4 verdict (byte 12). */                                     // | || [O.4.3] FC_S1   ||
  int8_t sec2_validate;    /**< Block 4 A.2 Never-Fail T4 verdict (byte 13). */                                      // | || [O.4.3] FC_S2   ||
  int8_t sec3_triad;       /**< Block 4 A.3 Signal-Quad Triad T4 verdict (byte 14). */                               // | || [O.4.3] FC_S3   ||
  int8_t sec4_emerge;      /**< Block 4 A.4 Edge-Emergence T4 verdict (byte 15). */                                  // | || [O.4.3] FC_S4   ||
  int8_t macro_cpi;        /**< Macro CPI- ground clarity signal (+1/0/-1/-2; byte 16). */                           // | || [O.4.3] FC_MAC  ||
  int8_t micro_si;         /**< Micro -SI request control verdict (+1/0/-1/-2; byte 17). */                          // | || [O.4.3] FC_MIC  ||
  int8_t final_t4;         /**< Combined Twin-Rail T4 meet verdict (+1/0/-1/-2; byte 18). */                         // | || [O.4.3] FC_FIN  ||
  uint8_t baton_mask;      /**< Leaf 3 baton latch: 0x08 on commit_ok==1 else 0x00 (byte 19). */                     // | || [O.4.3] FC_BTN  ||
} omnicode_probe_flight_card_t;                                                                                      // | || [O.4.3] FC_END  ||
/** @brief Internal symbolic rev helper keeping OMNI_PROBE_DEFAULT_CFG under 100 columns. */                         // | || [O.4.3] DOC_PRV ||
#define OMNI_P_RV ((uint32_t)OMNI_PROBE_INTERFACE_REV)                                                               // | || [O.4.3] PRV_U32 ||
/** @brief Internal symbolic boot-tier helper keeping OMNI_PROBE_DEFAULT_CFG under 100 columns. */                   // | || [O.4.3] DOC_PBT ||
#define OMNI_P_BT ((uint8_t)OMNI_CHASSIS_BOOT_TIER)                                                                  // | || [O.4.3] PBT_U8  ||
/** @brief Internal symbolic 64-bit gate helper keeping OMNI_PROBE_DEFAULT_CFG under 100 columns. */                 // | || [O.4.3] DOC_P64 ||
#define OMNI_P_64 ((uint8_t)OMNI_PROBE_REQUIRE_64BIT)                                                                // | || [O.4.3] P64_U8  ||
/** @brief Internal symbolic upstream-leaves mask helper for OMNI_PROBE_DEFAULT_CFG. */                              // | || [O.4.3] DOC_PLM ||
#define OMNI_P_LM ((uint8_t)OMNI_PROBE_UPSTREAM_LEAVES_MASK)                                                         // | || [O.4.3] PLM_U8  ||
/** @brief Aggregate initializer yielding Leaf 3's active 8B omnicode_probe_cfg_t policy card. */                    // | || [O.4.3] DOC_DFC ||
#define OMNI_PROBE_DEFAULT_CFG { OMNI_P_RV, OMNI_P_BT, OMNI_P_64, OMNI_P_LM, (uint8_t)0U }                           // | || [O.4.3] DFL_CFG ||
/** @brief Internal symbolic fallback boot tier (0=MIN) inside OMNI_PROBE_FALLBACK_CFG. */                           // | || [O.4.3] DOC_FBT ||
#define OMNI_P_FBT ((uint8_t)OMNI_TIER_MIN)                                                                          // | || [O.4.3] PFBT_U8 ||
/** @brief Immutable in-file fallback POD baseline (Rev 5, boot_tier=0, req64=0, leaves=0x07). */                    // | || [O.4.3] DOC_FLB ||
#define OMNI_PROBE_FALLBACK_CFG { OMNI_P_RV, OMNI_P_FBT, (uint8_t)0U, OMNI_P_LM, (uint8_t)0U }                       // | || [O.4.3] FLB_CFG ||
/** @brief Return true iff src is a valid 2-bit probe provenance tag (0..3). */                                      // | || [O.4.3] DOC_SVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SVL  ||
omni_probe_source_is_valid(omnicode_probe_source_t src) OMNI_NOEXCEPT {                                              // | || [O.4.3] FN_SVL  ||
  return (unsigned int)src <= (unsigned int)OMNI_PROBE_SRC_CONFIG_DATA;                                            // ==| || [O.4.3] SVL_RET ||
}                                                                                                                    // | || [O.4.3] END_SVL ||
/** @brief Return true iff src is pure in-file fallback (neither config nor data bit set). */                        // | || [O.4.3] DOC_SFB ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SFB  ||
omni_probe_source_is_fallback(omnicode_probe_source_t src) OMNI_NOEXCEPT {                                           // | || [O.4.3] FN_SFB  ||
  return src == OMNI_PROBE_SRC_FALLBACK;                                                                           // ==| || [O.4.3] SFB_RET ||
}                                                                                                                    // | || [O.4.3] END_SFB ||
/** @brief Return true iff src carries config bit (SRC_CONFIG or SRC_CONFIG_DATA). */                                // | || [O.4.3] DOC_SCG ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SCG  ||
omni_probe_source_has_config(omnicode_probe_source_t src) OMNI_NOEXCEPT {                                            // | || [O.4.3] FN_SCG  ||
  return omni_probe_source_is_valid(src)                                                                             // | || [O.4.3] SCG_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_PROBE_SRC_CONFIG)) != 0U);                                    // ==| || [O.4.3] SCG_RET ||
}                                                                                                                    // | || [O.4.3] END_SCG ||
/** @brief Return true iff src carries data bit (SRC_DATA or SRC_CONFIG_DATA). */                                    // | || [O.4.3] DOC_SDT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.4.3] RT_SDT  ||
omni_probe_source_has_data(omnicode_probe_source_t src) OMNI_NOEXCEPT {                                              // | || [O.4.3] FN_SDT  ||
  return omni_probe_source_is_valid(src)                                                                             // | || [O.4.3] SDT_VLD ||
      && ((((unsigned int)src) & ((unsigned int)OMNI_PROBE_SRC_DATA)) != 0U);                                      // ==| || [O.4.3] SDT_RET ||
}                                                                                                                    // | || [O.4.3] END_SDT ||
/** @brief Return compiled active probe policy card (config-injected or fallback). */                                // | || [O.4.3] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_probe_cfg_t                                                                    // | || [O.4.3] RT_DCF  ||
omni_probe_default_cfg(void) OMNI_NOEXCEPT {                                                                         // | || [O.4.3] FN_DCF  ||
  const omnicode_probe_cfg_t cfg = OMNI_PROBE_DEFAULT_CFG;                                                           // | || [O.4.3] DCF_VAL ||
  return cfg;                                                                                                      // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
/** @brief Return immutable in-file fallback probe policy card (ignores O.4.1 valves). */                            // | || [O.4.3] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_probe_cfg_t                                                                    // | || [O.4.3] RT_FCF  ||
omni_probe_fallback_cfg(void) OMNI_NOEXCEPT {                                                                        // | || [O.4.3] FN_FCF  ||
  const omnicode_probe_cfg_t cfg = OMNI_PROBE_FALLBACK_CFG;                                                          // | || [O.4.3] FCF_VAL ||
  return cfg;                                                                                                      // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/**
 * @brief Forward declaration of Block 5 C.1 compile-time 12B host chassis probe procedure.
 * @note Systems: Enables top-down C/C++ Block 4 audits while C.1 definitions dwell in Block 5.
 * @return Fixed 12-byte omnicode_chassis_probe_t populated from Floor 1 O.3/O.4 pins.
 */                                                                                                                  // | || [O.4.3] FWD_DOC ||
OMNI_NODISCARD static inline omnicode_chassis_probe_t                                                                // | || [O.4.3] FWD_RET ||
omni_chassis_probe_compile_time(void) OMNI_NOEXCEPT;                                                                 // | || [O.4.3] FWD_DCL ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Combines CPU/OS target rules, viewport limits & silicon cell sizes into one 12-byte    : || [O.5] HUMAN     ||
// ||   :   nameplate plus a 20-byte safety Flight Card proving every lower Floor 1 piece signed off cleanly.           : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 1 Leaf 3 over 0x07 leaves &     : || [O.5] ENGINE    ||
// ||   :   0xFF Floor 0 prelude: ASM-safe sizes/masks, boot/64b policy clamps, Twin-Rail enums & 12B/8B/20B PODs.      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 1 Leaf 3); yielding across OPENING --> BODY to descriptor & T4 probe cogs. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 12B Probe Coherence, Policy & T4 Cogs      | [Z:+1] BODY   || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] 12B Probe & 0x07 | [B.2] Policy & Resolve | [B.3] Meet & Gates | [B.4] Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 1 Leaf 3 12B descriptor evaluators, 0x07 leaves & T4 policy cogs.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   12B Probe & 0x07   : Quad-state descriptor evaluator (B.1.1) & 0x07 leaf cohesion (B.1.2).   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Guard & Resolver   : 8B probe cfg validator (B.2.1) & atomic OMNI_RESTRICT resolver (B.2.2). | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Meet & T4 Gates    : Monotone t4_meet, paired host/cfg evaluator & protocol_status (B.3.1).  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract: Pure Y-Space boundary yielding cleanly to Block 4 live Probe bench.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] 12B ChassisProbe Coherence & Upstream 0x07 Leaves Composition | Z=0 COHERENCE ]---------------+ || [B.1] COHERENCE ||
// || | DOC: WHAT - Evaluates 12B omnicode_chassis_probe_t across all 4 T4 states (B.1.1) & 0x07/0xFF cohesion (B.1.2). | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Traps void, 0xFF/0xFFFF poison & C+C++ split-brain as HALT (-2) instead of collapsing into bool.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 routes descriptor checks via Signal Quad; B.1.2 verifies Leaves 0..2 seals + live audits.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Quad-State 12B ChassisProbe Evaluator & Backward-Compatible Bool Validator ]----------------------- | || [B.1.1] EVAL12B ||
/**
 * @brief Evaluate a 12-byte host probe descriptor across the full quad-state T4 lattice.
 * @note Everyday: Rates a 12B nameplate as +1 nominal 64b, 0 safe step-down, -1 bad, or -2 halt.
 * @note Systems: Traps void/0xFF/0xFFFF/split-brain (-2), corridor drift (-1), 32b/unk/tier (0).
 * @param[in] p Pointer to 12B omnicode_chassis_probe_t descriptor (OMNI_NULL -> -1 ROLLBACK).
 * @return Quad-state enum omnicode_chassis_status (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT).
 */                                                                                                                  // | || [B.1.1] DOC_EVD ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [B.1.1] RET_EVD ||
omni_probe_eval_descriptor(const omnicode_chassis_probe_t *p) OMNI_NOEXCEPT {                                        // | || [B.1.1] FN_EVD  ||
  bool no_void;                                                                                                      // | || [B.1.1] VAR_NV  ||
  bool no_psn_a;                                                                                                     // | || [B.1.1] VAR_PA  ||
  bool no_psn_b;                                                                                                     // | || [B.1.1] VAR_PB  ||
  bool no_split;                                                                                                     // | || [B.1.1] VAR_SP  ||
  bool bad_a;                                                                                                        // | || [B.1.1] VAR_BA  ||
  bool bad_b;                                                                                                        // | || [B.1.1] VAR_BB  ||
  bool nominal;                                                                                                      // | || [B.1.1] VAR_NM  ||
  OMNI_THROW_IF(p == OMNI_NULL, OMNI_CHAS_ROLLBACK);                                                                 // | || [B.1.1] NUL_THW ||
  no_void = (p->ptr_bits != 0U) && (p->view_cols_min != 0U) && (p->view_cols_max != 0U);                             // | || [B.1.1] CHK_NV  ||
  no_psn_a = (p->arch_id != OMNI_PROBE_VOID_U8) && (p->plat_id != OMNI_PROBE_VOID_U8)                                // | || [B.1.1] CHK_PA1 ||
      && (p->ptr_bits != OMNI_PROBE_VOID_U8) && (p->endian_little != OMNI_PROBE_VOID_U8)                             // | || [B.1.1] CHK_PA2 ||
      && (p->c_std_tier != OMNI_PROBE_VOID_U8) && (p->cxx_std_tier != OMNI_PROBE_VOID_U8);                           // | || [B.1.1] CHK_PA3 ||
  no_psn_b = (p->hosted_env != OMNI_PROBE_VOID_U8) && (p->default_tier != OMNI_PROBE_VOID_U8)                        // | || [B.1.1] CHK_PB1 ||
      && (p->view_cols_min != OMNI_PROBE_VOID_U16) && (p->view_cols_max != OMNI_PROBE_VOID_U16);                     // | || [B.1.1] CHK_PB2 ||
  no_split = !((p->c_std_tier != 0U) && (p->cxx_std_tier != 0U));                                                    // | || [B.1.1] CHK_SPL ||
  OMNI_TRIPWIRE_GATE(no_void && no_psn_a && no_psn_b && no_split, OMNI_CHAS_HALT);                                   // | || [B.1.1] HLT_GT  ||
  bad_a = (p->arch_id > (uint8_t)OMNI_ARCH_MAX) || (p->plat_id > (uint8_t)OMNI_PLAT_MAX)                             // | || [B.1.1] BAD_A1  ||
      || !OMNI_TARGET_IS_RUNG_PTR_BITS((unsigned int)p->ptr_bits)                                                    // | || [B.1.1] BAD_A2  ||
      || (p->endian_little > (uint8_t)OMNI_PROBE_ENDIAN_MAX);                                                        // | || [B.1.1] BAD_A3  ||
  bad_b = ((p->c_std_tier == 0U) && (p->cxx_std_tier == 0U))                                                         // | || [B.1.1] BAD_B1  ||
      || (p->hosted_env > (uint8_t)OMNI_PROBE_HOSTED_MAX)                                                            // | || [B.1.1] BAD_B2A ||
      || (p->default_tier > (uint8_t)OMNI_TIER_MAX)                                                                  // | || [B.1.1] BAD_B2B ||
      || (p->view_cols_min != (uint16_t)OMNI_VIEW_COLS_RESCUE)                                                       // | || [B.1.1] BAD_B3  ||
      || (p->view_cols_max != (uint16_t)OMNI_VIEW_COLS_SOVEREIGN);                                                   // | || [B.1.1] BAD_B4  ||
  OMNI_THROW_IF(bad_a || bad_b, OMNI_CHAS_ROLLBACK);                                                                 // | || [B.1.1] RBK_THW ||
  nominal = (p->arch_id != (uint8_t)OMNI_ARCH_UNKNOWN)                                                               // | || [B.1.1] NOM_A   ||
      && (p->ptr_bits == (uint8_t)OMNI_TARGET_PTR_ABS_MAX)                                                           // | || [B.1.1] NOM_B   ||
      && (p->default_tier == (uint8_t)OMNI_TIER_MIN);                                                                // | || [B.1.1] NOM_C   ||
  OMNI_CLEAR_IF(nominal, OMNI_CHAS_PROCEED);                                                                         // | || [B.1.1] CLR_PRD ||
  return OMNI_CHAS_AWAIT;                                                                                          // ==| || [B.1.1] RET_AWT ||
}                                                                                                                    // | || [B.1.1] END_EVD ||
/**
 * @brief Return true when a 12-byte host probe descriptor satisfies all Floor 1 ABI bounds.
 * @note Everyday: Verifies pointer width, language detection & screen column bounds on a 12B card.
 * @note Systems: Pure Y-Space wrapper delegating to quad-state omni_probe_eval_descriptor().
 * @param[in] probe Host probe descriptor to validate.
 * @return True iff descriptor evaluates to >= 0:AWAIT (zero void, poison, split or corridor drift).
 */                                                                                                                  // | || [B.1.1] DOC_PV  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.1] FN_PV1  ||
omni_chassis_probe_is_valid(omnicode_chassis_probe_t probe) OMNI_NOEXCEPT {                                          // | || [B.1.1] FN_PV2  ||
  return (omni_probe_eval_descriptor(&probe) >= OMNI_CHAS_AWAIT);                                                  // ==| || [B.1.1] PV_RET  ||
}                                                                                                                    // | || [B.1.1] END_PV  ||
/** @brief Volatile-scrub all 12 bytes of a host probe descriptor cleanly (OMNI_NULL-safe). */                       // | || [B.1.1] DOC_CLR ||
static inline void omni_chassis_probe_clear(omnicode_chassis_probe_t *p) OMNI_NOEXCEPT {                             // | || [B.1.1] FN_CLR  ||
  if (p != OMNI_NULL) { omni_memzero_fixed(p, sizeof(*p)); }                                                         // | || [B.1.1] CLR_ZM  ||
}                                                                                                                    // | || [B.1.1] END_CLR ||
/** @brief Constant-time byte-exact equality over two 12B ChassisProbe descriptors. */                               // | || [B.1.1] DOC_EQ  ||
OMNI_NODISCARD static inline bool omni_chassis_probe_ct_equal(                                                       // | || [B.1.1] FN_EQ1  ||
    const omnicode_chassis_probe_t *a, const omnicode_chassis_probe_t *b) OMNI_NOEXCEPT {                            // | || [B.1.1] FN_EQ2  ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) { return false; }                                                        // | || [B.1.1] EQ_NUL  ||
  return omni_ct_bytes_eq(                                                                                           // | || [B.1.1] EQ_RT1  ||
      (const uint8_t *)(const void *)a, (const uint8_t *)(const void *)b, sizeof(*a));                             // ==| || [B.1.1] EQ_RET  ||
}                                                                                                                    // | || [B.1.1] END_EQ  ||
// || | ---[ B.1.2: Upstream Floor 1 Leaves Mask (0x07) & Composite Self-Check Cohesion ]-----------------------------  | || [B.1.2] LEAVES  ||
/** @brief Compute active upstream Floor 1 leaf seal mask (target 0x01 | view 0x02 | cells 0x04). */                 // | || [B.1.2] DOC_MSK ||
OMNI_NODISCARD static inline uint8_t omni_probe_active_leaves_mask(void) OMNI_NOEXCEPT {                             // | || [B.1.2] FN_MSK  ||
  uint8_t mask = 0U;                                                                                                 // | || [B.1.2] VAR_MK  ||
  if ((uint32_t)OMNI_CHASSIS_TARGET_SEALED != 0U) {                                                                  // | || [B.1.2] MK_TGT  ||
    mask = (uint8_t)(mask | (uint8_t)OMNI_TARGET_BATON_BIT);                                                         // | || [B.1.2] OR_01   ||
  }                                                                                                                  // | || [B.1.2] END_01  ||
  if ((uint32_t)OMNI_CHASSIS_VIEW_SEALED != 0U) {                                                                    // | || [B.1.2] MK_VW   ||
    mask = (uint8_t)(mask | (uint8_t)OMNI_VIEW_BATON_BIT);                                                           // | || [B.1.2] OR_02   ||
  }                                                                                                                  // | || [B.1.2] END_02  ||
  if ((uint32_t)OMNI_CHASSIS_CELLS_SEALED != 0U) {                                                                   // | || [B.1.2] MK_CLS  ||
    mask = (uint8_t)(mask | (uint8_t)OMNI_CELLS_BATON_BIT);                                                          // | || [B.1.2] OR_04   ||
  }                                                                                                                  // | || [B.1.2] END_04  ||
  return mask;                                                                                                     // ==| || [B.1.2] RET_MK  ||
}                                                                                                                    // | || [B.1.2] END_MSK ||
/**
 * @brief Return true when Floor 0 (0xFF) & Floor 1 leaves 0..2 (target, view, cells) pass cleanly.
 * @note Everyday: Confirms CPU/OS target, screen rules & silicon cell sizes agree before boot.
 * @note Systems: Checks 0xFF/0x07 seal latches plus target, view & cells non-destructive audits.
 * @return True iff Floor 0 and all three lower Floor 1 leaves pass verification cleanly.
 */                                                                                                                  // | || [B.1.2] DOC_LV  ||
OMNI_NODISCARD static inline bool omni_chassis_leaves_ok(void) OMNI_NOEXCEPT {                                       // | || [B.1.2] FN_LV   ||
  const uint32_t pre_seal = (uint32_t)OMNI_PRELUDE_SEALED;                                                           // | || [B.1.2] PRE_SL  ||
  const uint32_t pre_mask = (uint32_t)OMNI_PRELUDE_ACTIVE_MASK;                                                      // | || [B.1.2] PRE_MK  ||
  const uint8_t lvs_mask = omni_probe_active_leaves_mask();                                                          // | || [B.1.2] LVS_MK  ||
  const bool seals_ok = (pre_seal != 0U)                                                                             // | || [B.1.2] SL_OK1  ||
      && (pre_mask == (uint32_t)OMNI_PROBE_UPSTREAM_PRELUDE_MASK)                                                    // | || [B.1.2] SL_OK2  ||
      && (lvs_mask == (uint8_t)OMNI_PROBE_UPSTREAM_LEAVES_MASK);                                                     // | || [B.1.2] SL_OK3  ||
  return seals_ok && omni_target_is_ready()                                                                          // | || [B.1.2] LV_RT1  ||
      && omni_view_is_ready()                                                                                        // | || [B.1.2] LV_RT2  ||
      && omni_cells_is_ready();                                                                                    // ==| || [B.1.2] LV_RT3  ||
}                                                                                                                    // | || [B.1.2] END_LV  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 8B Probe Policy Guard & Atomic Validate-Before-Write Resolver | Z=0 POLICY ]----------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Validates 8B omnicode_probe_cfg_t cards (B.2.1) & resolves policy/provenance atomically (B.2.2).    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Rejects poison/corridor faults before writing any OMNI_RESTRICT caller sink so faults stay atomic.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 guards void/0xFF (-2) & corridor (-1); B.2.2 commits fallback/data cards after validation.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stack-Only 8B Probe Policy Validator ]------------------------------------------------------------- | || [B.2.1] VALIDAT ||
/**
 * @brief Validate an 8-byte Floor 1 Leaf 3 probe policy card across the quad-state T4 lattice.
 * @param[in] cfg Borrowed pointer to omnicode_probe_cfg_t (OMNI_NULL -> -1 ROLLBACK).
 * @return PROCEED (+1), ROLLBACK (-1 stale/tier/bool/mask/pad/32b-req64), or HALT (-2 void/0xFF).
 */                                                                                                                  // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [B.2.1] RET_VAL ||
omni_probe_validate_cfg(const omnicode_probe_cfg_t *cfg) OMNI_NOEXCEPT {                                             // | || [B.2.1] FN_VAL  ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  bool bad_a;                                                                                                        // | || [B.2.1] VAR_BA  ||
  bool bad_b;                                                                                                        // | || [B.2.1] VAR_BB  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_CHAS_ROLLBACK);                                                               // | || [B.2.1] NUL_THW ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_PROBE_VOID_REV32)                                  // | || [B.2.1] HL_1    ||
      && (cfg->boot_tier != OMNI_PROBE_VOID_U8) && (cfg->require_64bit != OMNI_PROBE_VOID_U8)                        // | || [B.2.1] HL_2    ||
      && (cfg->expected_leaves_mask != OMNI_PROBE_VOID_U8)                                                           // | || [B.2.1] HL_3    ||
      && (cfg->reserved_zero != OMNI_PROBE_VOID_U8);                                                                 // | || [B.2.1] HL_4    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_CHAS_HALT);                                                                       // | || [B.2.1] HLT_GT  ||
  bad_a = (cfg->version_tag != (uint32_t)OMNI_PROBE_INTERFACE_REV)                                                   // | || [B.2.1] BAD_A1  ||
      || (cfg->boot_tier > (uint8_t)OMNI_TIER_MAX)                                                                   // | || [B.2.1] BAD_A2  ||
      || (cfg->require_64bit > (uint8_t)OMNI_PROBE_HOSTED_MAX);                                                      // | || [B.2.1] BAD_A3  ||
  bad_b = (cfg->expected_leaves_mask == 0U)                                                                          // | || [B.2.1] BAD_B1  ||
      || (cfg->expected_leaves_mask > (uint8_t)OMNI_PROBE_UPSTREAM_LEAVES_MASK)                                      // | || [B.2.1] BAD_B2  ||
      || (cfg->reserved_zero != 0U)                                                                                  // | || [B.2.1] BAD_B3  ||
      || ((cfg->require_64bit != 0U)                                                                                 // | || [B.2.1] BAD_B4A ||
          && ((uint8_t)OMNI_PTR_BITS != (uint8_t)OMNI_TARGET_PTR_ABS_MAX));                                          // | || [B.2.1] BAD_B4B ||
  OMNI_THROW_IF(bad_a || bad_b, OMNI_CHAS_ROLLBACK);                                                                 // | || [B.2.1] RBK_THW ||
  return OMNI_CHAS_PROCEED;                                                                                        // ==| || [B.2.1] OK_RET  ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
// || | ---[ B.2.2: Validate-Before-Write Probe Policy & Provenance Resolver ]----------------------------------------- | || [B.2.2] RESOLVE ||
/**
 * @brief Resolve Leaf 3 probe policy card with explicit 2-bit caller provenance into sinks.
 * @param[in] raw_cfg Optional caller policy card (OMNI_NULL selects Block 2 fallback/config).
 * @param[in] caller_src Provenance tag (0..3) stamped verbatim when raw_cfg is non-NULL.
 * @param[out] out_cfg Non-null, non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for 2-bit provenance (0..3).
 * @return PROCEED (+1 nominal 64b/0x07/tier0), AWAIT (0 fallback/partial/tier>0/32b), -1, -2.
 */                                                                                                                  // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_chassis_status omni_probe_resolve_cfg_from(                               // | || [B.2.2] FN_RF1  ||
    const omnicode_probe_cfg_t *raw_cfg,                                                                             // | || [B.2.2] PF_RAW  ||
    omnicode_probe_source_t caller_src,                                                                              // | || [B.2.2] PF_CSR  ||
    omnicode_probe_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] PF_OUT  ||
    omnicode_probe_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] PF_SRC  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FNF_BDY ||
  const omnicode_probe_cfg_t def_cfg = OMNI_PROBE_DEFAULT_CFG;                                                       // | || [B.2.2] DEF_CFG ||
  const bool injected = (OMNI_PROBE_CFG_INJECTED > 0);                                                               // | || [B.2.2] INJ_FLG ||
  enum omnicode_chassis_status v_st;                                                                                 // | || [B.2.2] VAR_VST ||
  bool nominal;                                                                                                      // | || [B.2.2] VAR_NOM ||
  if ((out_cfg == OMNI_NULL) || !omni_probe_source_is_valid(caller_src)) {                                           // | || [B.2.2] SINK_IF ||
    OMNI_TRIPWIRE_GATE(                                                                                              // | || [B.2.2] SNK_W1  ||
        (raw_cfg == OMNI_NULL) || (omni_probe_validate_cfg(raw_cfg) != OMNI_CHAS_HALT),                              // | || [B.2.2] SNK_W2  ||
        OMNI_CHAS_HALT);                                                                                             // | || [B.2.2] SNK_W3  ||
    return OMNI_CHAS_ROLLBACK;                                                                                       // | || [B.2.2] SINK_RB ||
  }                                                                                                                  // | || [B.2.2] SINK_EN ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.2] FLB_IF  ||
    v_st = omni_probe_validate_cfg(&def_cfg);                                                                        // | || [B.2.2] FLB_VAL ||
    OMNI_TRIPWIRE_GATE(v_st != OMNI_CHAS_HALT, OMNI_CHAS_HALT);                                                      // | || [B.2.2] FLB_HLT ||
    OMNI_THROW_IF(v_st != OMNI_CHAS_PROCEED, v_st);                                                                  // | || [B.2.2] FLB_THW ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.2] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] FLB_SR1 ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_PROBE_SRC_CONFIG, OMNI_PROBE_SRC_FALLBACK);                            // | || [B.2.2] FLB_SR2 ||
    }                                                                                                                // | || [B.2.2] FLB_SR3 ||
    return OMNI_CHAS_AWAIT;                                                                                        // ==| || [B.2.2] FLB_AWT ||
  }                                                                                                                  // | || [B.2.2] FLB_EN  ||
  v_st = omni_probe_validate_cfg(raw_cfg);                                                                           // | || [B.2.2] RUN_VAL ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_CHAS_HALT, OMNI_CHAS_HALT);                                                        // | || [B.2.2] VAL_HLT ||
  OMNI_THROW_IF(v_st != OMNI_CHAS_PROCEED, v_st);                                                                    // | || [B.2.2] VAL_THW ||
  {                                                                                                                  // | || [B.2.2] EFF_BLK ||
    const omnicode_probe_source_t eff_src = OMNI_CATCH_OR(                                                           // | || [B.2.2] EFF_1   ||
        caller_src == OMNI_PROBE_SRC_FALLBACK, OMNI_PROBE_SRC_DATA, caller_src);                                     // | || [B.2.2] EFF_2   ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.2.2] WRT_CFG ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] SRC_IF  ||
      *out_src = eff_src;                                                                                            // | || [B.2.2] SRC_DAT ||
    }                                                                                                                // | || [B.2.2] SRC_EN  ||
    nominal = (raw_cfg->expected_leaves_mask == (uint8_t)OMNI_PROBE_UPSTREAM_LEAVES_MASK)                            // | || [B.2.2] NOM_1   ||
        && (raw_cfg->boot_tier == (uint8_t)OMNI_TIER_MIN)                                                            // | || [B.2.2] NOM_2   ||
        && ((uint8_t)OMNI_PTR_BITS == (uint8_t)OMNI_TARGET_PTR_ABS_MAX)                                              // | || [B.2.2] NOM_3   ||
        && ((uint8_t)OMNI_ARCH_ID != (uint8_t)OMNI_ARCH_UNKNOWN)                                                     // | || [B.2.2] NOM_4   ||
        && !omni_probe_source_has_config(eff_src);                                                                   // | || [B.2.2] NOM_CFG ||
    OMNI_CLEAR_IF(nominal, OMNI_CHAS_PROCEED);                                                                       // | || [B.2.2] CLR_OUT ||
  }                                                                                                                  // | || [B.2.2] EFF_END ||
  return OMNI_CHAS_AWAIT;                                                                                          // ==| || [B.2.2] T4_AWT  ||
}                                                                                                                    // | || [B.2.2] END_RSF ||
/**
 * @brief Resolve Leaf 3 probe policy card and provenance atomically into caller stack sinks.
 * @param[in] raw_cfg Optional caller policy card (OMNI_NULL selects Block 2 fallback card).
 * @param[out] out_cfg Non-null, non-aliasing sink written ONLY after validation clears.
 * @param[out] out_src Optional non-aliasing sink for fallback/config/data provenance.
 * @return PROCEED (+1 nominal 64b/0x07/tier0), AWAIT (0 fallback/partial/tier>0/32b), -1, -2.
 */                                                                                                                  // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_chassis_status omni_probe_resolve_cfg(                                    // | || [B.2.2] FN_RES1 ||
    const omnicode_probe_cfg_t *raw_cfg,                                                                             // | || [B.2.2] P_RAW   ||
    omnicode_probe_cfg_t *OMNI_RESTRICT out_cfg,                                                                     // | || [B.2.2] P_OUT   ||
    omnicode_probe_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.2.2] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_BODY ||
  return omni_probe_resolve_cfg_from(raw_cfg, OMNI_PROBE_SRC_DATA, out_cfg, out_src);                              // ==| || [B.2.2] RES_DL  ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Monotone T4 Meet, Paired Host/Policy Evaluator & Protocol Selector | Z=0 DISPATCH ]-----------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Exposes monotone t4_meet, paired 12B+8B host evaluator & stack-only protocol_status selector.       | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Covers all 4 T4 states (+1/0/-1/-2) so policy mismatches and 32b/64b gates never collapse silently. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 composes B.1 descriptor checks & B.2 policy resolver into pure header-only gates.             | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet Semilattice, Paired 12B Descriptor / 8B Policy Gate & Protocol Selector ]------------------ | || [B.3.1] SELECT  ||
/** @brief Combine two T4 chassis probe states via meet-semilattice (-2 < -1 < 0 < +1). */                           // | || [B.3.1] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [B.3.1] RET_MET ||
omni_probe_t4_meet(enum omnicode_chassis_status a, enum omnicode_chassis_status b) OMNI_NOEXCEPT {                   // | || [B.3.1] FN_MET  ||
  if (((int)a <= (int)OMNI_CHAS_HALT) || ((int)b <= (int)OMNI_CHAS_HALT)) {                                          // | || [B.3.1] MT_HLT  ||
    return OMNI_CHAS_HALT;                                                                                           // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_CHAS_ROLLBACK) || ((int)b == (int)OMNI_CHAS_ROLLBACK)) {                                  // | || [B.3.1] MT_RBK  ||
    return OMNI_CHAS_ROLLBACK;                                                                                       // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_CHAS_AWAIT) || ((int)b == (int)OMNI_CHAS_AWAIT)) {                                        // | || [B.3.1] MT_AWT  ||
    return OMNI_CHAS_AWAIT;                                                                                          // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_CHAS_PROCEED;                                                                                        // ==| || [B.3.1] MET_MIN ||
}                                                                                                                    // | || [B.3.1] END_MET ||
/**
 * @brief Evaluate paired (12B ChassisProbe descriptor, 8B policy card) across the T4 lattice.
 * @param[in] p Pointer to 12B omnicode_chassis_probe_t descriptor.
 * @param[in] cfg Pointer to 8B omnicode_probe_cfg_t policy card.
 * @return +1 PROCEED, 0 AWAIT (32b/unknown/partial/tier>0), -1 ROLLBACK (req64/tier skew), or -2.
 */                                                                                                                  // | || [B.3.1] DOC_EVH ||
OMNI_NODISCARD static inline enum omnicode_chassis_status omni_probe_eval_host_with_cfg(                             // | || [B.3.1] RET_EVH ||
    const omnicode_chassis_probe_t *p, const omnicode_probe_cfg_t *cfg                                               // | || [B.3.1] PRM_EVH ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_EVH  ||
  const enum omnicode_chassis_status d_st = omni_probe_eval_descriptor(p);                                           // | || [B.3.1] EVH_DST ||
  const enum omnicode_chassis_status c_st = omni_probe_validate_cfg(cfg);                                            // | || [B.3.1] EVH_CST ||
  bool req_fail;                                                                                                     // | || [B.3.1] EVH_RFL ||
  OMNI_TRIPWIRE_GATE((d_st != OMNI_CHAS_HALT) && (c_st != OMNI_CHAS_HALT), OMNI_CHAS_HALT);                          // | || [B.3.1] EVH_HLT ||
  OMNI_THROW_IF((d_st == OMNI_CHAS_ROLLBACK) || (c_st == OMNI_CHAS_ROLLBACK), OMNI_CHAS_ROLLBACK);                   // | || [B.3.1] EVH_RBK ||
  req_fail = ((cfg->require_64bit != 0U) && (p->ptr_bits != (uint8_t)OMNI_TARGET_PTR_ABS_MAX))                       // | || [B.3.1] EVH_64  ||
      || (p->default_tier != cfg->boot_tier);                                                                        // | || [B.3.1] EVH_TR  ||
  OMNI_THROW_IF(req_fail, OMNI_CHAS_ROLLBACK);                                                                       // | || [B.3.1] EVH_THW ||
  if ((cfg->expected_leaves_mask < (uint8_t)OMNI_PROBE_UPSTREAM_LEAVES_MASK)                                         // | || [B.3.1] EVH_LM  ||
      || (cfg->boot_tier > (uint8_t)OMNI_TIER_MIN)) {                                                                // | || [B.3.1] EVH_BT  ||
    return OMNI_CHAS_AWAIT;                                                                                          // | || [B.3.1] EVH_AWT ||
  }                                                                                                                  // | || [B.3.1] EVH_EA  ||
  return d_st;                                                                                                     // ==| || [B.3.1] EVH_RET ||
}                                                                                                                    // | || [B.3.1] END_EVH ||
/** @brief Populate compiled host baseline 12B probe & stamp fallback/config provenance. */                          // | || [B.3.1] DOC_HFB ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [B.3.1] RET_HFB ||
omni_probe_host_fallback(                                                                                            // | || [B.3.1] FN_HFB1 ||
    omnicode_chassis_probe_t *OMNI_RESTRICT out_probe,                                                               // | || [B.3.1] FN_HFB2 ||
    omnicode_probe_source_t *OMNI_RESTRICT out_src                                                                   // | || [B.3.1] FN_HFB3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_HFB4 ||
  const omnicode_chassis_probe_t host_p = omni_chassis_probe_compile_time();                                         // | || [B.3.1] HFB_PR  ||
  const bool injected = (OMNI_PROBE_CFG_INJECTED > 0);                                                               // | || [B.3.1] HFB_INJ ||
  const enum omnicode_chassis_status d_st = omni_probe_eval_descriptor(&host_p);                                     // | || [B.3.1] HFB_EV  ||
  OMNI_TRIPWIRE_GATE(d_st != OMNI_CHAS_HALT, OMNI_CHAS_HALT);                                                        // | || [B.3.1] HFB_HL  ||
  OMNI_THROW_IF((out_probe == OMNI_NULL) || (d_st < OMNI_CHAS_AWAIT), OMNI_CHAS_ROLLBACK);                           // | || [B.3.1] HFB_RB  ||
  *out_probe = host_p;                                                                                               // | || [B.3.1] HFB_WR  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [B.3.1] HFB_S1  ||
    *out_src = OMNI_CATCH_OR(injected, OMNI_PROBE_SRC_CONFIG, OMNI_PROBE_SRC_FALLBACK);                              // | || [B.3.1] HFB_S2  ||
  }                                                                                                                  // | || [B.3.1] HFB_S3  ||
  return OMNI_CHAS_AWAIT;                                                                                          // ==| || [B.3.1] HFB_RET ||
}                                                                                                                    // | || [B.3.1] END_HFB ||
/**
 * @brief Hydrate 12B host probe from a Floor 5 profile reader & combine 2-bit provenance (|).
 * @param[in] loaded_probe Optional reader-hydrated 12B probe (OMNI_NULL falls back to host).
 * @param[in] profile_src Provenance of loaded_probe (0..3; e.g. SRC_DATA from data/profiles/).
 * @param[in] cfg Optional 8B probe policy card (OMNI_NULL uses DEFAULT_CFG).
 * @param[in] cfg_src Provenance of cfg (0..3; e.g. SRC_CONFIG from config/).
 * @param[out] out_probe Non-null sink written ONLY after full paired validation clears.
 * @param[out] out_combined_src Optional sink receiving (eff_profile_src | resolved_cfg_src).
 * @return +1 PROCEED, 0 AWAIT (fallback/step-down), -1 ROLLBACK, or -2 HALT.
 */                                                                                                                  // | || [B.3.1] DOC_PFP ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [B.3.1] RET_PFP ||
omni_probe_from_profile(                                                                                             // | || [B.3.1] FN_PFP1 ||
    const omnicode_chassis_probe_t *loaded_probe,                                                                    // | || [B.3.1] FN_PFP2 ||
    omnicode_probe_source_t profile_src,                                                                             // | || [B.3.1] FN_PFP3 ||
    const omnicode_probe_cfg_t *cfg,                                                                                 // | || [B.3.1] FN_PFP4 ||
    omnicode_probe_source_t cfg_src,                                                                                 // | || [B.3.1] FN_PFP5 ||
    omnicode_chassis_probe_t *OMNI_RESTRICT out_probe,                                                               // | || [B.3.1] FN_PFP6 ||
    omnicode_probe_source_t *OMNI_RESTRICT out_combined_src                                                          // | || [B.3.1] FN_PFP7 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_PFP8 ||
  const bool injected = (OMNI_PROBE_CFG_INJECTED > 0);                                                               // | || [B.3.1] PFP_INJ ||
  omnicode_probe_cfg_t res_cfg;                                                                                      // | || [B.3.1] PFP_RCF ||
  omnicode_probe_source_t res_cfg_src = OMNI_PROBE_SRC_FALLBACK;                                                     // | || [B.3.1] PFP_RCS ||
  omnicode_chassis_probe_t cand;                                                                                     // | || [B.3.1] PFP_CND ||
  omnicode_probe_source_t eff_psrc;                                                                                  // | || [B.3.1] PFP_EPS ||
  enum omnicode_chassis_status cfg_st;                                                                               // | || [B.3.1] PFP_CST ||
  enum omnicode_chassis_status pair_st;                                                                              // | || [B.3.1] PFP_PST ||
  enum omnicode_chassis_status comb_st;                                                                              // | || [B.3.1] PFP_CMB ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.3.1] PFP_H1  ||
      (loaded_probe == OMNI_NULL) || (omni_probe_eval_descriptor(loaded_probe) != OMNI_CHAS_HALT),                   // | || [B.3.1] PFP_H2  ||
      OMNI_CHAS_HALT);                                                                                               // | || [B.3.1] PFP_H3  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.3.1] PFP_H4  ||
      (cfg == OMNI_NULL) || (omni_probe_validate_cfg(cfg) != OMNI_CHAS_HALT), OMNI_CHAS_HALT);                       // | || [B.3.1] PFP_H5  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.1] PFP_R1  ||
      (out_probe == OMNI_NULL) || !omni_probe_source_is_valid(profile_src)                                           // | || [B.3.1] PFP_R2  ||
          || !omni_probe_source_is_valid(cfg_src),                                                                   // | || [B.3.1] PFP_R3  ||
      OMNI_CHAS_ROLLBACK);                                                                                           // | || [B.3.1] PFP_R4  ||
  cfg_st = omni_probe_resolve_cfg_from(cfg, cfg_src, &res_cfg, &res_cfg_src);                                        // | || [B.3.1] PFP_RES ||
  OMNI_TRIPWIRE_GATE(cfg_st != OMNI_CHAS_HALT, OMNI_CHAS_HALT);                                                      // | || [B.3.1] PFP_CH  ||
  OMNI_THROW_IF(cfg_st < OMNI_CHAS_AWAIT, cfg_st);                                                                   // | || [B.3.1] PFP_CR  ||
  if (loaded_probe != OMNI_NULL) {                                                                                   // | || [B.3.1] PFP_IF  ||
    cand = *loaded_probe;                                                                                            // | || [B.3.1] PFP_LD  ||
    eff_psrc = profile_src;                                                                                          // | || [B.3.1] PFP_PS  ||
  } else {                                                                                                           // | || [B.3.1] PFP_EL  ||
    cand = omni_chassis_probe_compile_time();                                                                        // | || [B.3.1] PFP_FB  ||
    cand.default_tier = res_cfg.boot_tier;                                                                           // | || [B.3.1] PFP_BT  ||
    eff_psrc = OMNI_CATCH_OR(injected, OMNI_PROBE_SRC_CONFIG, OMNI_PROBE_SRC_FALLBACK);                              // | || [B.3.1] PFP_FS  ||
  }                                                                                                                  // | || [B.3.1] PFP_EN  ||
  pair_st = omni_probe_eval_host_with_cfg(&cand, &res_cfg);                                                          // | || [B.3.1] PFP_EV  ||
  OMNI_TRIPWIRE_GATE(pair_st != OMNI_CHAS_HALT, OMNI_CHAS_HALT);                                                     // | || [B.3.1] PFP_PH  ||
  OMNI_THROW_IF(pair_st < OMNI_CHAS_AWAIT, pair_st);                                                                 // | || [B.3.1] PFP_PR  ||
  comb_st = omni_probe_t4_meet(cfg_st, pair_st);                                                                     // | || [B.3.1] PFP_MT  ||
  if (loaded_probe == OMNI_NULL) {                                                                                   // | || [B.3.1] PFP_AW1 ||
    comb_st = omni_probe_t4_meet(comb_st, OMNI_CHAS_AWAIT);                                                          // | || [B.3.1] PFP_AW2 ||
  }                                                                                                                  // | || [B.3.1] PFP_AW3 ||
  *out_probe = cand;                                                                                                 // | || [B.3.1] PFP_WP  ||
  if (out_combined_src != OMNI_NULL) {                                                                               // | || [B.3.1] PFP_WS1 ||
    *out_combined_src =                                                                                              // | || [B.3.1] PFP_WS2 ||
        (omnicode_probe_source_t)((unsigned int)eff_psrc | (unsigned int)res_cfg_src);                               // | || [B.3.1] PFP_WS3 ||
  }                                                                                                                  // | || [B.3.1] PFP_WS4 ||
  return comb_st;                                                                                                  // ==| || [B.3.1] PFP_RET ||
}                                                                                                                    // | || [B.3.1] END_PFP ||
/** @brief Evaluate pure quad-state T4 probe status (+1/0/-1/-2) over an optional policy card. */                    // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [B.3.1] RET_PRO ||
omni_probe_protocol_status(const omnicode_probe_cfg_t *cfg) OMNI_NOEXCEPT {                                          // | || [B.3.1] FN_PRO  ||
  omnicode_probe_cfg_t resolved;                                                                                     // | || [B.3.1] CFG_LOC ||
  omnicode_probe_source_t src;                                                                                       // | || [B.3.1] SRC_LOC ||
  return omni_probe_resolve_cfg(cfg, &resolved, &src);                                                             // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Keeps 12-byte hardware card inspection and policy checks honest so corrupt bytes,      : || [B.4] HUMAN     ||
// ||   :   split languages, or missing lower leaves are caught before any caller memory is written.                    : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space lowering quad-state 12B descriptor evaluation, 0x07/0xFF   : || [B.4] ENGINE    ||
// ||   :   leaf cohesion, atomic OMNI_RESTRICT 8B policy resolution, monotone t4_meet & paired host/policy checks.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 BENCH | AUDIT --> CLOSING | 12B ChassisProbe 4x4 Bench   | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad | [A.4] Emerge | [A.5] Proof | [A.6] WHY   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & 12B ChassisProbe 4x4 Bench Map (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]-------------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header   : Freestanding Floor 1 Leaf 3 4x4 probe bench (zero heap, ASM-safe, OMNI_NULL).           | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   : 9 static calipers (12B/8B/20B PODs, single dialect, T4, 0x07/0xFF/0x08) & live intake.  | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] : Poison/split-brain inversion (-2), 12B/8B corridor drift (-1), step (0) & sink canary.  | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    : Build OMNI_TRIPWIRE + live 4-Signal Quad interlock (`omni_probe_triad_gate` & legacy).  | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   : Cross-leaf view/slab cuts, 12B edges, t4_meet laws, triad convergence & DAR_MAP cards.  | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    : Twin-Rail transducers (`si<->cpi`), Macro CPI- clarity, Proof Sheet & 4-room arbiter.   | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      : Dual-Audience WHY & 20-key `@audit_contract` sealing Block 4 prior to Block 5 Closing.  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers & 0x07/0xFF Intake) | Z=0 CALIBERS ]-----------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 9 OMNI_STATIC_ASSERT ABI calipers (A.1.1) and checks live 0x07 leaves + 12B probe (A.1.2).    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops 12B/8B/20B layout or seal drift at compile time and verifies live lower leaves at runtime.    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 pins POD sizes, T4 order & seals; A.1.2 runs omni_probe_sec1_always_pass() across host pins.  | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (0xFF+0x07 ready + 64b known ISA + tier 0) | 0=AWAIT (32b/unk ISA, tier>0, override)    | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (12B descriptor or 8B cfg corridor drift) | NULL=HALT (0xFF/0x07 seal or void breach)  | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Nine Compile-Time 12B/8B/20B POD, Dialect, T4 Lattice & 0x07/0xFF/0x08 Seal Calipers ]------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P12_OPN ||
    sizeof(omnicode_chassis_probe_t) == (size_t)OMNI_CHASSIS_PROBE_BYTES,                                            // | || [A.1.1] P12_SZ  ||
    chassis_probe_pod_size_12b_pin, "omnicode_chassis_probe_t must be 12 bytes with zero pad"                        // | || [A.1.1] P12_MSG ||
);                                                                                                                 // ==| || [A.1.1] P12_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] POD_OPN ||
    (sizeof(omnicode_probe_cfg_t) == (size_t)OMNI_PROBE_CFG_BYTES)                                                   // | || [A.1.1] POD_A   ||
        && (sizeof(omnicode_probe_flight_card_t) == (size_t)OMNI_PROBE_FLIGHT_CARD_BYTES),                           // | || [A.1.1] POD_B   ||
    chassis_probe_cfg_and_card_pin, "Probe cfg (8B) & Flight Card (20B) must carry zero pad"                         // | || [A.1.1] POD_MSG ||
);                                                                                                                 // ==| || [A.1.1] POD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] STD_OPN ||
    (OMNI_CHASSIS_STD_SUM > OMNI_U_CONST(0))                                                                         // | || [A.1.1] STD_A   ||
        && !((OMNI_C_STD_TIER > OMNI_U_CONST(0)) && (OMNI_CXX_STD_TIER > OMNI_U_CONST(0))),                          // | || [A.1.1] STD_B   ||
    chassis_probe_active_std_pin, "Exactly one ISO C or C++ dialect tier must stay positive"                         // | || [A.1.1] STD_MSG ||
);                                                                                                                 // ==| || [A.1.1] STD_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SI_OPN  ||
    (OMNI_CHAS_HALT == -2) && (OMNI_CHAS_ROLLBACK == -1)                                                             // | || [A.1.1] SI_NEG  ||
        && (OMNI_CHAS_AWAIT == 0) && (OMNI_CHAS_PROCEED == 1)                                                        // | || [A.1.1] SI_POS  ||
        && (OMNI_PROBE_SRC_FALLBACK == 0) && (OMNI_PROBE_SRC_CONFIG == 1)                                            // | || [A.1.1] SI_SR0  ||
        && (OMNI_PROBE_SRC_DATA == 2) && (OMNI_PROBE_SRC_CONFIG_DATA == 3),                                          // | || [A.1.1] SI_SR1  ||
    chassis_probe_si_lattice_pin,                                                                                    // | || [A.1.1] SI_ID   ||
    "-SI T4 lattice (-2..+1) and 2-bit provenance (0..3) must stay pinned"                                           // | || [A.1.1] SI_MSG  ||
);                                                                                                                 // ==| || [A.1.1] SI_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] CPI_OPN ||
    (OMNI_PROBE_CPI_TRIP == -2) && (OMNI_PROBE_CPI_THROW == -1)                                                      // | || [A.1.1] CPI_NEG ||
        && (OMNI_PROBE_CPI_CATCH == 0) && (OMNI_PROBE_CPI_CLEAR == 1),                                               // | || [A.1.1] CPI_POS ||
    chassis_probe_cpi_lattice_pin, "CPI- quad lattice order (-2 < -1 < 0 < +1) must stay pinned"                     // | || [A.1.1] CPI_MSG ||
);                                                                                                                 // ==| || [A.1.1] CPI_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] LVS_OPN ||
    (OMNI_CHASSIS_TARGET_SEALED == OMNI_U_CONST(1))                                                                  // | || [A.1.1] LVS_A   ||
        && (OMNI_CHASSIS_VIEW_SEALED == OMNI_U_CONST(1))                                                             // | || [A.1.1] LVS_B   ||
        && (OMNI_CHASSIS_CELLS_SEALED == OMNI_U_CONST(1))                                                            // | || [A.1.1] LVS_C   ||
        && ((OMNI_TARGET_BATON_BIT | OMNI_VIEW_BATON_BIT | OMNI_CELLS_BATON_BIT)                                     // | || [A.1.1] LVS_D1  ||
            == OMNI_PROBE_UPSTREAM_LEAVES_MASK),                                                                     // | || [A.1.1] LVS_D2  ||
    chassis_probe_upstream_leaves_pin, "Leaves 0..2 seals & 0x07 cumulative mask must hold"                          // | || [A.1.1] LVS_MSG ||
);                                                                                                                 // ==| || [A.1.1] LVS_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] PRE_OPN ||
    (OMNI_PRELUDE_SEALED == OMNI_U_CONST(1))                                                                         // | || [A.1.1] PRE_A   ||
        && (OMNI_PRELUDE_ACTIVE_MASK == OMNI_PROBE_UPSTREAM_PRELUDE_MASK)                                            // | || [A.1.1] PRE_B   ||
        && (OMNI_PROBE_BATON_BIT == OMNI_U_CONST(8)),                                                                // | || [A.1.1] PRE_C   ||
    chassis_probe_prelude_and_baton_pin, "Floor 0 0xFF seal & Leaf 3 baton 0x08 must hold"                           // | || [A.1.1] PRE_MSG ||
);                                                                                                                 // ==| || [A.1.1] PRE_PIN ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] VW_OPN  ||
    (OMNI_VIEW_COLS_RESCUE == OMNI_U_CONST(80))                                                                      // | || [A.1.1] VW_A    ||
        && (OMNI_VIEW_COLS_SOVEREIGN == OMNI_U_CONST(143))                                                           // | || [A.1.1] VW_B    ||
        && ((OMNI_VIEW_COLS_SOVEREIGN + OMNI_U_CONST(1)) == OMNI_U_CONST(144)),                                      // | || [A.1.1] VW_C    ||
    chassis_probe_view_vault_pin, "Probe view bounds 80..143 (+1 LF = 144B) must stay pinned"                        // | || [A.1.1] VW_MSG  ||
);                                                                                                                 // ==| || [A.1.1] VW_PIN  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] COR_OPN ||
    (OMNI_CHASSIS_BOOT_TIER <= OMNI_TIER_MAX) && (OMNI_ARCH_ID <= OMNI_ARCH_MAX)                                     // | || [A.1.1] COR_A   ||
        && (OMNI_PLAT_ID <= OMNI_PLAT_MAX) && OMNI_TARGET_IS_RUNG_PTR_BITS(OMNI_PTR_BITS),                           // | || [A.1.1] COR_B   ||
    chassis_probe_host_corridor_pin, "Boot tier, arch/plat IDs & 32/64b ptr must stay in bounds"                     // | || [A.1.1] COR_MSG ||
);                                                                                                                 // ==| || [A.1.1] COR_PIN ||
// || | ---[ A.1.2: Section 1 Always-Pass Intake & Live 0x07/0xFF Upstream Leaf Evaluator ]---------------------------  | || [A.1.2] SEC1_EV ||
/** @brief Check Section 1 Leaf 3 health, 0x07/0xFF seals & 12B compile-time probe. @return T4. */                   // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.1.2] RET_S1  ||
omni_probe_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                             // | || [A.1.2] FN_S1   ||
  const omnicode_probe_cfg_t def_cfg = OMNI_PROBE_DEFAULT_CFG;                                                       // | || [A.1.2] S1_DEF  ||
  const omnicode_chassis_probe_t host_p = omni_chassis_probe_compile_time();                                         // | || [A.1.2] S1_HST  ||
  const uint32_t rev = (uint32_t)OMNI_CHASSIS_INTERFACE_REV;                                                         // | || [A.1.2] S1_REV  ||
  const bool injected = (OMNI_PROBE_CFG_INJECTED > 0);                                                               // | || [A.1.2] S1_INJ  ||
  const bool seals_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                        // | || [A.1.2] S1_SL1  ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_PROBE_UPSTREAM_PRELUDE_MASK)                          // | || [A.1.2] S1_SL2  ||
      && (omni_probe_active_leaves_mask() == (uint8_t)OMNI_PROBE_UPSTREAM_LEAVES_MASK);                              // | || [A.1.2] S1_SL3  ||
  const bool base_ok = (rev == (uint32_t)OMNI_PROBE_AXIOM_REV) && seals_ok;                                          // | || [A.1.2] S1_BS   ||
  const enum omnicode_chassis_status d_st = omni_probe_eval_descriptor(&host_p);                                     // | || [A.1.2] S1_DST  ||
  const enum omnicode_chassis_status c_st = omni_probe_validate_cfg(&def_cfg);                                       // | || [A.1.2] S1_CST  ||
  const enum omnicode_chassis_status p_st = omni_probe_eval_host_with_cfg(&host_p, &def_cfg);                        // | || [A.1.2] S1_PST  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.1.2] S1_HL1  ||
      base_ok && (d_st != OMNI_CHAS_HALT) && (c_st != OMNI_CHAS_HALT) && (p_st != OMNI_CHAS_HALT),                   // | || [A.1.2] S1_HL2  ||
      OMNI_CHAS_HALT);                                                                                               // | || [A.1.2] S1_HL3  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.1.2] S1_RB1  ||
      (d_st == OMNI_CHAS_ROLLBACK) || (c_st != OMNI_CHAS_PROCEED) || (p_st == OMNI_CHAS_ROLLBACK),                   // | || [A.1.2] S1_RB2  ||
      OMNI_CHAS_ROLLBACK);                                                                                           // | || [A.1.2] S1_RB3  ||
  OMNI_CLEAR_IF((p_st == OMNI_CHAS_PROCEED) && (!injected || allow_injected_proceed),                                // | || [A.1.2] S1_CL1  ||
      OMNI_CHAS_PROCEED);                                                                                            // | || [A.1.2] S1_CL2  ||
  return OMNI_CHAS_AWAIT;                                                                                          // ==| || [A.1.2] S1_AWT  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Poison/Split-Brain, Drift & Atomic Sinks) | Z=0 NEVER_FAIL ]--------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void/0xFF/split-brain (-2), 12B/8B drift (-1), step-downs (0) & OMNI_RESTRICT canaries.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Block 3 separates HALT, ROLLBACK & AWAIT without mutating caller stack memory on faults.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only sec2_never_fail(), T4 probe_self_audit() & legacy omni_chassis_self_audit().  | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (HALT==-2, ROLLBACK==-1, AWAIT==0 & sinks clean) | 0=AWAIT (step-down hold active)      | || [A.2] T4_COND1  ||
// || | T4_COND A.2+ -1=ROLLBACK (fault class skew) | NULL=HALT (poison/split passed >=0 or mutated caller stack sink)  | || [A.2] T4_COND2  ||
// || | ---[ A.2.1: Stack-Only Fault Inversion, Atomic Sink Guard & Composite Self-Audit Bridge ]---------------------- | || [A.2.1] AUDIT   ||
/** @brief Probe -2 HALT, -1 ROLLBACK & 0 AWAIT traps across 12B/8B PODs + atomic sinks. */                          // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.2.1] RET_S2  ||
omni_probe_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                     // | || [A.2.1] FN_S2   ||
  const omnicode_probe_cfg_t seed = OMNI_PROBE_DEFAULT_CFG;                                                          // | || [A.2.1] SEED    ||
  const omnicode_chassis_probe_t good_p = omni_chassis_probe_compile_time();                                         // | || [A.2.1] GOOD_P  ||
  omnicode_probe_cfg_t guard_cfg = seed;                                                                             // | || [A.2.1] GRD_CF  ||
  omnicode_probe_cfg_t tmp_cfg = seed;                                                                               // | || [A.2.1] TMP_CF  ||
  omnicode_probe_source_t guard_src = OMNI_PROBE_SRC_DATA;                                                           // | || [A.2.1] GRD_SR  ||
  omnicode_probe_cfg_t c_zero;                                                                                       // | || [A.2.1] CZ_DCL  ||
  omnicode_probe_cfg_t c_psn;                                                                                        // | || [A.2.1] CP_DCL  ||
  omnicode_probe_cfg_t c_bad;                                                                                        // | || [A.2.1] CB_DCL  ||
  omnicode_probe_cfg_t c_part;                                                                                       // | || [A.2.1] C3_DCL  ||
  omnicode_probe_cfg_t c_tier1;                                                                                      // | || [A.2.1] CT_DCL  ||
  omnicode_probe_cfg_t c_req64;                                                                                      // | || [A.2.1] C6_DCL  ||
  omnicode_chassis_probe_t p_mut;                                                                                    // | || [A.2.1] PM_DCL  ||
  bool hlt_cfg;                                                                                                      // | || [A.2.1] HLT_CF  ||
  bool hlt_prb;                                                                                                      // | || [A.2.1] HLT_PR  ||
  bool rbk_cfg;                                                                                                      // | || [A.2.1] RBK_CF  ||
  bool rbk_prb_a;                                                                                                    // | || [A.2.1] RBK_PA  ||
  bool rbk_prb_b;                                                                                                    // | || [A.2.1] RBK_PB  ||
  bool awt_ok;                                                                                                       // | || [A.2.1] AWT_OK  ||
  bool sink_ok;                                                                                                      // | || [A.2.1] SNK_OK  ||
  c_zero.version_tag = 0U; c_zero.boot_tier = 0U; c_zero.require_64bit = 0U;                                         // | || [A.2.1] CZ_1    ||
  c_zero.expected_leaves_mask = 0U; c_zero.reserved_zero = 0U;                                                       // | || [A.2.1] CZ_2    ||
  c_psn = seed; c_psn.version_tag = OMNI_PROBE_VOID_REV32;                                                           // | || [A.2.1] CP_REV  ||
  hlt_cfg = (omni_probe_validate_cfg(&c_zero) == OMNI_CHAS_HALT)                                                     // | || [A.2.1] HC_1    ||
      && (omni_probe_validate_cfg(&c_psn) == OMNI_CHAS_HALT);                                                        // | || [A.2.1] HC_2    ||
  c_psn = seed; c_psn.boot_tier = OMNI_PROBE_VOID_U8;                                                                // | || [A.2.1] CP_BT   ||
  hlt_cfg = hlt_cfg && (omni_probe_validate_cfg(&c_psn) == OMNI_CHAS_HALT);                                          // | || [A.2.1] HC_3    ||
  c_psn = seed; c_psn.require_64bit = OMNI_PROBE_VOID_U8;                                                            // | || [A.2.1] CP_64   ||
  hlt_cfg = hlt_cfg && (omni_probe_validate_cfg(&c_psn) == OMNI_CHAS_HALT);                                          // | || [A.2.1] HC_4    ||
  c_psn = seed; c_psn.expected_leaves_mask = OMNI_PROBE_VOID_U8;                                                     // | || [A.2.1] CP_LM   ||
  hlt_cfg = hlt_cfg && (omni_probe_validate_cfg(&c_psn) == OMNI_CHAS_HALT);                                          // | || [A.2.1] HC_5    ||
  c_psn = seed; c_psn.reserved_zero = OMNI_PROBE_VOID_U8;                                                            // | || [A.2.1] CP_RS   ||
  hlt_cfg = hlt_cfg && (omni_probe_validate_cfg(&c_psn) == OMNI_CHAS_HALT);                                          // | || [A.2.1] HC_6    ||
  p_mut = good_p; p_mut.ptr_bits = 0U; p_mut.view_cols_min = 0U; p_mut.view_cols_max = 0U;                           // | || [A.2.1] PZ_SET  ||
  hlt_prb = (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_HALT)                                                   // | || [A.2.1] HP_1    ||
      && !omni_chassis_probe_is_valid(p_mut);                                                                        // | || [A.2.1] HP_1B   ||
  p_mut = good_p; p_mut.arch_id = OMNI_PROBE_VOID_U8;                                                                // | || [A.2.1] PA_SET  ||
  hlt_prb = hlt_prb && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_HALT);                                       // | || [A.2.1] HP_2    ||
  p_mut = good_p; p_mut.view_cols_max = OMNI_PROBE_VOID_U16;                                                         // | || [A.2.1] PV_SET  ||
  hlt_prb = hlt_prb && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_HALT);                                       // | || [A.2.1] HP_3    ||
  p_mut = good_p; p_mut.c_std_tier = OMNI_PROBE_SYNTH_C11;                                                           // | || [A.2.1] PS_SET1 ||
  p_mut.cxx_std_tier = OMNI_PROBE_SYNTH_CXX20;                                                                       // | || [A.2.1] PS_SET2 ||
  hlt_prb = hlt_prb && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_HALT)                                        // | || [A.2.1] HP_4    ||
      && !omni_chassis_probe_is_valid(p_mut);                                                                        // | || [A.2.1] HP_4B   ||
  OMNI_TRIPWIRE_GATE(hlt_cfg && hlt_prb, OMNI_CHAS_HALT);                                                            // | || [A.2.1] HLT_ALL ||
  c_bad = seed; c_bad.version_tag = OMNI_PROBE_STALE_REV4;                                                           // | || [A.2.1] CB_REV  ||
  rbk_cfg = (omni_probe_validate_cfg(OMNI_NULL) == OMNI_CHAS_ROLLBACK)                                               // | || [A.2.1] RC_NUL  ||
      && (omni_probe_validate_cfg(&c_bad) == OMNI_CHAS_ROLLBACK);                                                    // | || [A.2.1] RC_REV  ||
  c_bad = seed; c_bad.boot_tier = OMNI_PROBE_BAD_TIER3;                                                              // | || [A.2.1] CB_BT   ||
  rbk_cfg = rbk_cfg && (omni_probe_validate_cfg(&c_bad) == OMNI_CHAS_ROLLBACK);                                      // | || [A.2.1] RC_BT   ||
  c_bad = seed; c_bad.require_64bit = OMNI_PROBE_BAD_BOOL2;                                                          // | || [A.2.1] CB_64   ||
  rbk_cfg = rbk_cfg && (omni_probe_validate_cfg(&c_bad) == OMNI_CHAS_ROLLBACK);                                      // | || [A.2.1] RC_64   ||
  c_bad = seed; c_bad.expected_leaves_mask = 0U;                                                                     // | || [A.2.1] CB_M0   ||
  rbk_cfg = rbk_cfg && (omni_probe_validate_cfg(&c_bad) == OMNI_CHAS_ROLLBACK);                                      // | || [A.2.1] RC_M0   ||
  c_bad = seed; c_bad.expected_leaves_mask = OMNI_PROBE_BAD_MASK8;                                                   // | || [A.2.1] CB_M8   ||
  rbk_cfg = rbk_cfg && (omni_probe_validate_cfg(&c_bad) == OMNI_CHAS_ROLLBACK);                                      // | || [A.2.1] RC_M8   ||
  c_bad = seed; c_bad.reserved_zero = (uint8_t)OMNI_PROBE_HOSTED_MAX;                                                // | || [A.2.1] CB_RS   ||
  rbk_cfg = rbk_cfg && (omni_probe_validate_cfg(&c_bad) == OMNI_CHAS_ROLLBACK);                                      // | || [A.2.1] RC_RS   ||
  p_mut = good_p; p_mut.arch_id = OMNI_PROBE_BAD_ARCH7;                                                              // | || [A.2.1] PB_A7   ||
  rbk_prb_a = (omni_probe_eval_descriptor(OMNI_NULL) == OMNI_CHAS_ROLLBACK)                                          // | || [A.2.1] RP_NUL  ||
      && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_ROLLBACK);                                                 // | || [A.2.1] RP_A4   ||
  p_mut = good_p; p_mut.plat_id = OMNI_PROBE_BAD_PLAT5;                                                              // | || [A.2.1] PB_P5   ||
  rbk_prb_a = rbk_prb_a && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_ROLLBACK);                               // | || [A.2.1] RP_P5   ||
  p_mut = good_p; p_mut.ptr_bits = OMNI_PROBE_BAD_PTR48;                                                             // | || [A.2.1] PB_48   ||
  rbk_prb_a = rbk_prb_a && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_ROLLBACK);                               // | || [A.2.1] RP_48   ||
  p_mut = good_p; p_mut.endian_little = OMNI_PROBE_BAD_BOOL2;                                                        // | || [A.2.1] PB_EN   ||
  rbk_prb_a = rbk_prb_a && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_ROLLBACK);                               // | || [A.2.1] RP_EN   ||
  p_mut = good_p; p_mut.c_std_tier = 0U; p_mut.cxx_std_tier = 0U;                                                    // | || [A.2.1] PB_LN   ||
  rbk_prb_a = rbk_prb_a && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_ROLLBACK);                               // | || [A.2.1] RP_LN   ||
  p_mut = good_p; p_mut.hosted_env = OMNI_PROBE_BAD_BOOL2;                                                           // | || [A.2.1] PB_HS   ||
  rbk_prb_b = (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_ROLLBACK);                                            // | || [A.2.1] RP_HS   ||
  p_mut = good_p; p_mut.default_tier = OMNI_PROBE_BAD_TIER3;                                                         // | || [A.2.1] PB_T3   ||
  rbk_prb_b = rbk_prb_b && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_ROLLBACK);                               // | || [A.2.1] RP_T3   ||
  p_mut = good_p; p_mut.view_cols_min = OMNI_PROBE_BAD_COLS79;                                                       // | || [A.2.1] PB_79   ||
  rbk_prb_b = rbk_prb_b && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_ROLLBACK);                               // | || [A.2.1] RP_79   ||
  p_mut = good_p; p_mut.view_cols_max = OMNI_PROBE_BAD_COLS142;                                                      // | || [A.2.1] PB_142  ||
  rbk_prb_b = rbk_prb_b && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_ROLLBACK);                               // | || [A.2.1] RP_142  ||
  c_req64 = seed; c_req64.require_64bit = (uint8_t)OMNI_PROBE_HOSTED_MAX;                                            // | || [A.2.1] C6_SET  ||
  p_mut = good_p; p_mut.ptr_bits = (uint8_t)OMNI_TARGET_PTR_ABS_MIN;                                                 // | || [A.2.1] P32_SET ||
  rbk_prb_b = rbk_prb_b                                                                                              // | || [A.2.1] RP_64A  ||
      && (omni_probe_eval_host_with_cfg(&p_mut, &c_req64) == OMNI_CHAS_ROLLBACK);                                    // | || [A.2.1] RP_64B  ||
  c_tier1 = seed; c_tier1.boot_tier = (uint8_t)OMNI_TIER_IDEAL;                                                      // | || [A.2.1] CT_SET  ||
  c_part = seed; c_part.expected_leaves_mask = OMNI_PROBE_PARTIAL_MASK3;                                             // | || [A.2.1] C3_SET  ||
  awt_ok = (omni_probe_resolve_cfg(OMNI_NULL, &tmp_cfg, OMNI_NULL) == OMNI_CHAS_AWAIT)                               // | || [A.2.1] AW_FLB  ||
      && (omni_probe_resolve_cfg(&c_part, &tmp_cfg, OMNI_NULL) == OMNI_CHAS_AWAIT)                                   // | || [A.2.1] AW_PRT  ||
      && (omni_probe_resolve_cfg(&c_tier1, &tmp_cfg, OMNI_NULL) == OMNI_CHAS_AWAIT)                                  // | || [A.2.1] AW_TR1  ||
      && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_AWAIT)                                                     // | || [A.2.1] AW_32B  ||
      && omni_chassis_probe_is_valid(p_mut);                                                                         // | || [A.2.1] AW_32V  ||
  p_mut = good_p; p_mut.default_tier = (uint8_t)OMNI_TIER_MAX;                                                       // | || [A.2.1] P2_SET  ||
  rbk_prb_b = rbk_prb_b                                                                                              // | || [A.2.1] RP_TMA  ||
      && (omni_probe_eval_host_with_cfg(&p_mut, &c_tier1) == OMNI_CHAS_ROLLBACK);                                    // | || [A.2.1] RP_TMB  ||
  p_mut = good_p; p_mut.arch_id = (uint8_t)OMNI_ARCH_UNKNOWN;                                                        // | || [A.2.1] PU_SET  ||
  awt_ok = awt_ok && (omni_probe_eval_descriptor(&p_mut) == OMNI_CHAS_AWAIT)                                         // | || [A.2.1] AW_UNK  ||
      && omni_chassis_probe_is_valid(p_mut);                                                                         // | || [A.2.1] AW_UKV  ||
  sink_ok = (omni_probe_resolve_cfg(&c_zero, &guard_cfg, &guard_src) == OMNI_CHAS_HALT)                              // | || [A.2.1] SK_HLT  ||
      && (omni_probe_resolve_cfg(&c_bad, &guard_cfg, &guard_src) == OMNI_CHAS_ROLLBACK)                              // | || [A.2.1] SK_RBK  ||
      && (omni_probe_resolve_cfg(&seed, OMNI_NULL, &guard_src) == OMNI_CHAS_ROLLBACK)                                // | || [A.2.1] SK_NUL  ||
      && (omni_probe_resolve_cfg(&c_zero, OMNI_NULL, &guard_src) == OMNI_CHAS_HALT)                                  // | || [A.2.1] SK_NH   ||
      && (guard_cfg.version_tag == seed.version_tag) && (guard_cfg.boot_tier == seed.boot_tier)                      // | || [A.2.1] SK_CN1  ||
      && (guard_cfg.expected_leaves_mask == seed.expected_leaves_mask)                                               // | || [A.2.1] SK_CN2  ||
      && (guard_src == OMNI_PROBE_SRC_DATA);                                                                         // | || [A.2.1] SK_CN3  ||
  OMNI_TRIPWIRE_GATE(sink_ok, OMNI_CHAS_HALT);                                                                       // | || [A.2.1] SK_GT   ||
  OMNI_THROW_IF(!rbk_cfg || !rbk_prb_a || !rbk_prb_b || !awt_ok, OMNI_CHAS_ROLLBACK);                                // | || [A.2.1] S2_THW  ||
  return OMNI_CHAS_PROCEED;                                                                                        // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Execute quad-state Leaf 3 self-audit meeting Section 1 intake & Section 2 traps. */                       // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.2.1] RET_SA  ||
omni_probe_self_audit(void) OMNI_NOEXCEPT {                                                                          // | || [A.2.1] FN_SA   ||
  const enum omnicode_chassis_status s1 = omni_probe_sec1_always_pass(true);                                         // | || [A.2.1] RUN_S1  ||
  const enum omnicode_chassis_status s2 = omni_probe_sec2_never_fail();                                              // | || [A.2.1] RUN_S2  ||
  return omni_probe_t4_meet(s1, s2);                                                                               // ==| || [A.2.1] MEET_SA ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
/**
 * @brief Run non-destructive Floor 1 self-audit verifying leaves 0..2 and 12B host probe.
 * @note Everyday: Checks target, viewport, cell math & host card bounds before upper tracks boot.
 * @note Systems: Invoked by bedrock.h OMNI_BEDROCK_AUDIT_CORE & Block 5 C.1 execute_probe.
 * @return Boolean verdict true on clean Floor 1 calibration, false on any invariant drift.
 */                                                                                                                  // | || [A.2.1] DOC_LEG ||
OMNI_NODISCARD static inline bool omni_chassis_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2.1] FN_LEG  ||
  return omni_chassis_leaves_ok()                                                                                    // | || [A.2.1] LEG_LV  ||
      && (omni_probe_sec2_never_fail() == OMNI_CHAS_PROCEED)                                                         // | || [A.2.1] LEG_S2  ||
      && (omni_probe_sec1_always_pass(true) >= OMNI_CHAS_AWAIT);                                                   // ==| || [A.2.1] LEG_S1  ||
}                                                                                                                    // | || [A.2.1] END_LEG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & Signal Quad Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live probe provenance + cacheline-corridor gating via 4-Signal Quad.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating catches stale config, 0xFF poison & bad corridors live.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE + OMNI_TRIPWIRE_GATE -> OMNI_THROW_IF -> OMNI_CLEAR_IF -> OMNI_CATCH_OR.   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (64b nominal & 0x07/SRC_DATA) | 0=AWAIT (OMNI_NULL fallback, partial 1..6, tier>0, 32b) | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, stale rev, corridor breach) | NULL=HALT (seal/audit fault, poison)  | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Live Provenance Interlock & Cacheline Triad Gate ]-------------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_CHASSIS_BOOT_TIER <= OMNI_TIER_MAX)                                                                        // | || [A.3.1] WIRE_2A ||
        && (OMNI_PROBE_REQUIRE_64BIT <= OMNI_PROBE_HOSTED_MAX)                                                       // | || [A.3.1] WIRE_2B ||
        && (OMNI_PROBE_BATON_BIT == OMNI_U_CONST(8))                                                                 // | || [A.3.1] WIRE_2C ||
        && (OMNI_CHASSIS_PROBE_BYTES == OMNI_U_CONST(12)),                                                           // | || [A.3.1] WIRE_2D ||
    chassis_probe_boot_tier_wire,                                                                                    // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 1 probe boot tier, req64, 12B POD & baton 0x08 invariants must hold"                            // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Internal triad-gate core reusing caller-verified sec2_never_fail status once. */                          // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.3.1] RET_TGC ||
omni_probe_triad_gate_core_(                                                                                         // | || [A.3.1] FN_TGC1 ||
    const omnicode_probe_cfg_t *probe_cfg,                                                                           // | || [A.3.1] FN_TGC2 ||
    omnicode_probe_source_t caller_src,                                                                              // | || [A.3.1] FN_TCS  ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_T2B  ||
    omnicode_probe_cfg_t *OMNI_RESTRICT out_res,                                                                     // | || [A.3.1] FN_TGC3 ||
    omnicode_probe_source_t *OMNI_RESTRICT out_src                                                                   // | || [A.3.1] FN_TGC4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC5 ||
  const omnicode_probe_cfg_t def_cfg = OMNI_PROBE_DEFAULT_CFG;                                                       // | || [A.3.1] DEF_CF  ||
  const omnicode_chassis_probe_t host_p = omni_chassis_probe_compile_time();                                         // | || [A.3.1] HST_P   ||
  const bool injected = (OMNI_PROBE_CFG_INJECTED > 0);                                                               // | || [A.3.1] INJ_FLG ||
  const omnicode_probe_source_t exp_flb = OMNI_CATCH_OR(                                                             // | || [A.3.1] EXP_F1  ||
      injected, OMNI_PROBE_SRC_CONFIG, OMNI_PROBE_SRC_FALLBACK);                                                     // | || [A.3.1] EXP_F2  ||
  const bool seals_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                        // | || [A.3.1] SL_OK1  ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_PROBE_UPSTREAM_PRELUDE_MASK)                          // | || [A.3.1] SL_OK2  ||
      && (omni_probe_active_leaves_mask() == (uint8_t)OMNI_PROBE_UPSTREAM_LEAVES_MASK);                              // | || [A.3.1] SL_OK3  ||
  omnicode_probe_cfg_t resolved;                                                                                     // | || [A.3.1] RES_CF  ||
  omnicode_probe_source_t src = OMNI_PROBE_SRC_FALLBACK;                                                             // | || [A.3.1] RES_SR  ||
  enum omnicode_chassis_status st;                                                                                   // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.3.1] S3_HL1  ||
      seals_ok && sec2_ok && (omni_probe_eval_descriptor(&host_p) >= OMNI_CHAS_AWAIT),                               // | || [A.3.1] S3_HL2  ||
      OMNI_CHAS_HALT);                                                                                               // | || [A.3.1] S3_HL4  ||
  st = omni_probe_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                          // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_CHAS_HALT, OMNI_CHAS_HALT);                                                          // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_CHAS_ROLLBACK, OMNI_CHAS_ROLLBACK);                                                       // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    const omnicode_probe_source_t exp_d = OMNI_CATCH_OR(                                                             // | || [A.3.1] EXP_D1  ||
        caller_src == OMNI_PROBE_SRC_FALLBACK, OMNI_PROBE_SRC_DATA, caller_src);                                     // | || [A.3.1] EXP_D2  ||
    prov_ok = (src == exp_d) && (resolved.version_tag == probe_cfg->version_tag)                                     // | || [A.3.1] PRV_D1  ||
        && (resolved.boot_tier == probe_cfg->boot_tier)                                                              // | || [A.3.1] PRV_D2  ||
        && (resolved.require_64bit == probe_cfg->require_64bit)                                                      // | || [A.3.1] PRV_D3  ||
        && (resolved.expected_leaves_mask == probe_cfg->expected_leaves_mask)                                        // | || [A.3.1] PRV_D4  ||
        && (resolved.reserved_zero == probe_cfg->reserved_zero);                                                     // | || [A.3.1] PRV_D5  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (resolved.version_tag == def_cfg.version_tag)                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.boot_tier == def_cfg.boot_tier)                                                                 // | || [A.3.1] PRV_F2  ||
        && (resolved.require_64bit == def_cfg.require_64bit)                                                         // | || [A.3.1] PRV_F3  ||
        && (resolved.expected_leaves_mask == def_cfg.expected_leaves_mask)                                           // | || [A.3.1] PRV_F4  ||
        && (resolved.reserved_zero == def_cfg.reserved_zero);                                                        // | || [A.3.1] PRV_F5  ||
  }                                                                                                                  // | || [A.3.1] PRV_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_CHAS_ROLLBACK);                                                                       // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) {                                                                                        // | || [A.3.1] WR_CF1  ||
    *out_res = resolved;                                                                                             // | || [A.3.1] WR_CF2  ||
  }                                                                                                                  // | || [A.3.1] WR_CF3  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [A.3.1] WR_SR1  ||
    *out_src = src;                                                                                                  // | || [A.3.1] WR_SR2  ||
  }                                                                                                                  // | || [A.3.1] WR_SR3  ||
  OMNI_CLEAR_IF(st == OMNI_CHAS_PROCEED, OMNI_CHAS_PROCEED);                                                         // | || [A.3.1] CLR_RET ||
  return OMNI_CATCH_OR(st == OMNI_CHAS_PROCEED, OMNI_CHAS_PROCEED, OMNI_CHAS_AWAIT);                               // ==| || [A.3.1] CAT_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/**
 * @brief Run live relational provenance assertions through Leaf 3's 4-Signal Quad interlock gate.
 * @param[in] probe_cfg Optional borrowed 8B probe policy card (OMNI_NULL selects fallback card).
 * @return PROCEED (+1 nominal 64b/0x07), AWAIT (0 fallback/partial/tier>0/32b), -1, or -2 HALT.
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.3.1] RET_TG  ||
omni_probe_triad_gate(const omnicode_probe_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                         // | || [A.3.1] FN_TG   ||
  return omni_probe_triad_gate_core_(                                                                                // | || [A.3.1] TG_GO1  ||
      probe_cfg, OMNI_PROBE_SRC_DATA, omni_probe_sec2_never_fail() == OMNI_CHAS_PROCEED,                             // | || [A.3.1] TG_GO2  ||
      (omnicode_probe_cfg_t *)OMNI_NULL, (omnicode_probe_source_t *)OMNI_NULL);                                    // ==| || [A.3.1] TG_GO3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Section 3 alias delegating live Leaf 3 assertions to omni_probe_triad_gate(). */                          // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.3.1] RET_S3  ||
omni_probe_sec3_assertions(const omnicode_probe_cfg_t *probe_cfg) OMNI_NOEXCEPT {                                    // | || [A.3.1] FN_S3   ||
  return omni_probe_triad_gate(probe_cfg);                                                                         // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/**
 * @brief Evaluate hardware cacheline width via Floor 1 Catch / Throw / Tripwire triad gate.
 * @note Everyday: Rates cacheline size as ideal (+1), fallback (0), bad (-1), or halt (-2).
 * @note Systems: Guards omni_chassis_self_audit() once, then calls omni_cells_eval_cacheline().
 * @param[in] line_bytes Target CPU L1/L2 cache line width in bytes (32, 64, or 128).
 * @return Enumerated quad-state omnicode_chassis_status T4 gate verdict.
 */                                                                                                                  // | || [A.3.1] DOC_LTG ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.3.1] RET_LTG ||
omni_chassis_triad_gate(uint16_t line_bytes) OMNI_NOEXCEPT {                                                         // | || [A.3.1] FN_LTG  ||
  OMNI_TRIPWIRE_GATE(omni_chassis_self_audit(), OMNI_CHAS_HALT);                                                     // | || [A.3.1] LTG_HLT ||
  return (enum omnicode_chassis_status)omni_cells_eval_cacheline(line_bytes);                                      // ==| || [A.3.1] LTG_RET ||
}                                                                                                                    // | || [A.3.1] END_LTG ||
// || | Clear (+1) / Catch (0): OMNI_CLEAR_IF + OMNI_CATCH_OR | Throw (-1): OMNI_THROW_IF | Tripwire (-2): GATE/WIRE.   | || [A.3.1] SIG_SUM ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Edge Corridor & DAR Map | Z=0 EMERGENCE ]-------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes cross-leaf view/slab/stride cuts, t4_meet laws, 4-state triad convergence & DAR_MAP cards.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates 5x duplicate self_audit loops while keeping 100% live boundary falsification coverage.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 verifies pure leaf evaluators + triad_gate; A.4.2 binds DAR_MAP to error_codes.toml cards.    | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (all cross-leaf cuts, t4_meet & triad states pass) | 0=AWAIT (none; crisp edge verdict) | || [A.4] T4_COND1  ||
// || | T4_COND A.4+ -1=ROLLBACK (edge/corridor mismatch) | NULL=HALT (poison triad_gate failed to trip or 0x07 broken) | || [A.4] T4_COND2  ||
// || | ---[ A.4.1: Cross-Leaf Boundary Edge Probe, T4 Meet Law Check & Legacy Edge Bridge ]--------------------------- | || [A.4.1] EDGE    ||
/** @brief Probe cross-leaf view/slab/cacheline cuts, t4_meet laws & 4-state triad convergence. */                   // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.4.1] RET_EP  ||
omni_probe_edge_probe(void) OMNI_NOEXCEPT {                                                                          // | || [A.4.1] FN_EP   ||
  const omnicode_probe_cfg_t act_cfg = OMNI_PROBE_DEFAULT_CFG;                                                       // | || [A.4.1] ACT_CFG ||
  const enum omnicode_chassis_status exp_act = OMNI_CATCH_OR(                                                        // | || [A.4.1] EXP_A1  ||
      (act_cfg.boot_tier == (uint8_t)OMNI_TIER_MIN)                                                                  // | || [A.4.1] EXP_A2  ||
          && ((uint8_t)OMNI_PTR_BITS == (uint8_t)OMNI_TARGET_PTR_ABS_MAX)                                            // | || [A.4.1] EXP_A3  ||
          && ((uint8_t)OMNI_ARCH_ID != (uint8_t)OMNI_ARCH_UNKNOWN),                                                  // | || [A.4.1] EXP_A4  ||
      OMNI_CHAS_PROCEED, OMNI_CHAS_AWAIT);                                                                           // | || [A.4.1] EXP_A5  ||
  const omnicode_probe_cfg_t *const n_in = (const omnicode_probe_cfg_t *)OMNI_NULL;                                  // | || [A.4.1] NUL_IN  ||
  omnicode_probe_cfg_t *const n_cfg = (omnicode_probe_cfg_t *)OMNI_NULL;                                             // | || [A.4.1] NUL_CF  ||
  omnicode_probe_source_t *const n_src = (omnicode_probe_source_t *)OMNI_NULL;                                       // | || [A.4.1] NUL_SR  ||
  omnicode_probe_cfg_t psn_cfg = act_cfg;                                                                            // | || [A.4.1] PSN_CF  ||
  omnicode_probe_cfg_t part_cfg = act_cfg;                                                                           // | || [A.4.1] PRT_CF  ||
  omnicode_probe_cfg_t bad_cfg = act_cfg;                                                                            // | || [A.4.1] BAD_CF  ||
  bool views_ok;                                                                                                     // | || [A.4.1] VW_OK   ||
  bool rows_ok;                                                                                                      // | || [A.4.1] RW_OK   ||
  bool slabs_ok;                                                                                                     // | || [A.4.1] SB_OK   ||
  bool cl_ok;                                                                                                        // | || [A.4.1] CL_OK   ||
  bool meet_ok;                                                                                                      // | || [A.4.1] MT_OK   ||
  bool gate_ok;                                                                                                      // | || [A.4.1] GT_OK   ||
  psn_cfg.version_tag = OMNI_PROBE_VOID_REV32;                                                                       // | || [A.4.1] SET_PSN ||
  part_cfg.expected_leaves_mask = OMNI_PROBE_PARTIAL_MASK3;                                                          // | || [A.4.1] SET_PRT ||
  bad_cfg.boot_tier = OMNI_PROBE_BAD_TIER3;                                                                          // | || [A.4.1] SET_BAD ||
  views_ok = (omni_chassis_select_view_cols(0U) == (uint16_t)OMNI_VIEW_COLS_RESCUE)                                  // | || [A.4.1] VW_0    ||
      && (omni_chassis_select_view_cols(OMNI_PROBE_BAD_COLS79) == (uint16_t)OMNI_VIEW_COLS_RESCUE)                   // | || [A.4.1] VW_79   ||
      && (omni_chassis_select_view_cols((uint16_t)OMNI_VIEW_COLS_COMPACT)                                            // | || [A.4.1] VW_100A ||
          == (uint16_t)OMNI_VIEW_COLS_COMPACT)                                                                       // | || [A.4.1] VW_100B ||
      && (omni_chassis_select_view_cols(OMNI_PROBE_EDGE_COLS120)                                                     // | || [A.4.1] VW_120A ||
          == (uint16_t)OMNI_VIEW_COLS_COMPACT)                                                                       // | || [A.4.1] VW_120B ||
      && (omni_chassis_select_view_cols((uint16_t)OMNI_VIEW_COLS_CONTENT)                                            // | || [A.4.1] VW_121A ||
          == (uint16_t)OMNI_VIEW_COLS_CONTENT)                                                                       // | || [A.4.1] VW_121B ||
      && (omni_chassis_select_view_cols(OMNI_PROBE_BAD_COLS142)                                                      // | || [A.4.1] VW_142A ||
          == (uint16_t)OMNI_VIEW_COLS_CONTENT)                                                                       // | || [A.4.1] VW_142B ||
      && (omni_chassis_select_view_cols((uint16_t)OMNI_VIEW_COLS_SOVEREIGN)                                          // | || [A.4.1] VW_143A ||
          == (uint16_t)OMNI_VIEW_COLS_SOVEREIGN);                                                                    // | || [A.4.1] VW_143B ||
  rows_ok = (omni_chassis_select_view_rows(0U) == (uint16_t)OMNI_VIEW_ROWS_MIN)                                      // | || [A.4.1] RW_0    ||
      && (omni_chassis_select_view_rows((uint16_t)OMNI_VIEW_ROWS_MIN)                                                // | || [A.4.1] RW_24A  ||
          == (uint16_t)OMNI_VIEW_ROWS_MIN)                                                                           // | || [A.4.1] RW_24B  ||
      && (omni_chassis_select_view_rows((uint16_t)OMNI_VIEW_ROWS_VGA)                                                // | || [A.4.1] RW_25A  ||
          == (uint16_t)OMNI_VIEW_ROWS_VGA)                                                                           // | || [A.4.1] RW_25B  ||
      && (omni_chassis_select_view_rows(OMNI_PROBE_EDGE_ROWS39) == (uint16_t)OMNI_VIEW_ROWS_VGA)                     // | || [A.4.1] RW_39   ||
      && (omni_chassis_select_view_rows((uint16_t)OMNI_VIEW_ROWS_IDEAL)                                              // | || [A.4.1] RW_40A  ||
          == (uint16_t)OMNI_VIEW_ROWS_IDEAL);                                                                        // | || [A.4.1] RW_40B  ||
  slabs_ok = (omni_silicon_slab_bytes((uint16_t)OMNI_CACHELINE_BYTES_MIN)                                            // | || [A.4.1] SB_32A  ||
          == (uint16_t)OMNI_VAULT_SLAB_BYTES_MIN)                                                                    // | || [A.4.1] SB_32B  ||
      && (omni_silicon_slab_bytes((uint16_t)OMNI_CACHELINE_BYTES_MAX)                                                // | || [A.4.1] SB_128A ||
          == (uint16_t)OMNI_VAULT_SLAB_BYTES_MAX)                                                                    // | || [A.4.1] SB_128B ||
      && (omni_silicon_regbank_stride((uint16_t)OMNI_CACHELINE_BYTES_MIN)                                            // | || [A.4.1] RB_32A  ||
          == (uint16_t)OMNI_REGBANK_STRIDE_BYTES_MIN)                                                                // | || [A.4.1] RB_32B  ||
      && (omni_silicon_regbank_stride((uint16_t)OMNI_CACHELINE_BYTES_MAX)                                            // | || [A.4.1] RB_128A ||
          == (uint16_t)OMNI_REGBANK_STRIDE_BYTES);                                                                   // | || [A.4.1] RB_128B ||
  cl_ok = (omni_cells_eval_cacheline((uint16_t)OMNI_CACHELINE_BYTES) == OMNI_CELLS_PROCEED)                          // | || [A.4.1] CL_64   ||
      && (omni_cells_eval_cacheline((uint16_t)OMNI_CACHELINE_BYTES_MIN) == OMNI_CELLS_AWAIT)                         // | || [A.4.1] CL_32   ||
      && (omni_cells_eval_cacheline((uint16_t)OMNI_CACHELINE_BYTES_MAX) == OMNI_CELLS_AWAIT)                         // | || [A.4.1] CL_128  ||
      && (omni_cells_eval_cacheline(OMNI_CELLS_BAD_CL48) == OMNI_CELLS_ROLLBACK)                                     // | || [A.4.1] CL_48   ||
      && (omni_cells_eval_cacheline(0U) == OMNI_CELLS_HALT)                                                          // | || [A.4.1] CL_0    ||
      && (omni_cells_eval_cacheline(OMNI_PROBE_VOID_U16) == OMNI_CELLS_HALT);                                        // | || [A.4.1] CL_FFFF ||
  meet_ok = (omni_probe_t4_meet(OMNI_CHAS_PROCEED, OMNI_CHAS_HALT) == OMNI_CHAS_HALT)                                // | || [A.4.1] M_HLT   ||
      && (omni_probe_t4_meet(OMNI_CHAS_AWAIT, OMNI_CHAS_ROLLBACK) == OMNI_CHAS_ROLLBACK)                             // | || [A.4.1] M_RBK   ||
      && (omni_probe_t4_meet(OMNI_CHAS_PROCEED, OMNI_CHAS_AWAIT) == OMNI_CHAS_AWAIT)                                 // | || [A.4.1] M_AWT   ||
      && (omni_probe_t4_meet(OMNI_CHAS_PROCEED, OMNI_CHAS_PROCEED) == OMNI_CHAS_PROCEED);                            // | || [A.4.1] M_PRD   ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.4.1] EDG_HL1 ||
      omni_probe_triad_gate_core_(&psn_cfg, OMNI_PROBE_SRC_DATA, true, n_cfg, n_src)                                 // | || [A.4.1] EDG_HL2 ||
          == OMNI_CHAS_HALT,                                                                                         // | || [A.4.1] EDG_HLB ||
      OMNI_CHAS_HALT);                                                                                               // | || [A.4.1] EDG_HL3 ||
  gate_ok =                                                                                                          // | || [A.4.1] G_OPN   ||
      (omni_probe_triad_gate_core_(&act_cfg, OMNI_PROBE_SRC_DATA, true, n_cfg, n_src) == exp_act)                    // | || [A.4.1] G_ACT   ||
      && (omni_probe_triad_gate_core_(n_in, OMNI_PROBE_SRC_DATA, true, n_cfg, n_src)                                 // | || [A.4.1] G_NUL1  ||
          == OMNI_CHAS_AWAIT)                                                                                        // | || [A.4.1] G_NUL2  ||
      && (omni_probe_triad_gate_core_(&part_cfg, OMNI_PROBE_SRC_DATA, true, n_cfg, n_src)                            // | || [A.4.1] G_PRT1  ||
          == OMNI_CHAS_AWAIT)                                                                                        // | || [A.4.1] G_PRT2  ||
      && (omni_probe_triad_gate_core_(&bad_cfg, OMNI_PROBE_SRC_DATA, true, n_cfg, n_src)                             // | || [A.4.1] G_BAD1  ||
          == OMNI_CHAS_ROLLBACK)                                                                                     // | || [A.4.1] G_BAD2  ||
      && (omni_probe_triad_gate_core_(n_in, OMNI_PROBE_SRC_DATA, false, n_cfg, n_src)                                // | || [A.4.1] G_SEC1  ||
          == OMNI_CHAS_HALT);                                                                                        // | || [A.4.1] G_SEC2  ||
  return OMNI_CATCH_OR(views_ok && rows_ok && slabs_ok && cl_ok && meet_ok && gate_ok,                               // | || [A.4.1] EDG_OK  ||
      OMNI_CHAS_PROCEED, OMNI_CHAS_ROLLBACK);                                                                      // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
/**
 * @brief Run non-destructive Floor 1 boundary edge probe across viewport, slabs & triad gates.
 * @note Everyday: Confirms lower leaves & off-by-one screen/memory boundaries pass cleanly.
 * @note Systems: Checks omni_chassis_leaves_ok() once then executes omni_probe_edge_probe().
 * @return Enumerated quad-state verdict OMNI_CHAS_PROCEED (+1), ROLLBACK (-1), or HALT (-2).
 */                                                                                                                  // | || [A.4.1] DOC_LEG ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.4.1] LEG_RET ||
omni_chassis_edge_probe(void) OMNI_NOEXCEPT {                                                                        // | || [A.4.1] LEG_FN  ||
  OMNI_TRIPWIRE_GATE(omni_chassis_leaves_ok(), OMNI_CHAS_HALT);                                                      // | || [A.4.1] LEG_LVS ||
  return omni_probe_edge_probe();                                                                                  // ==| || [A.4.1] LEG_GO  ||
}                                                                                                                    // | || [A.4.1] END_LEG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=probe.h:O.3..O.4    | res=R20 | code=T0.F1.PROBE.ERR_VOID_OR_POISON_CFG | 0xFF      | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=probe.h:B.1..B.2    | res=R10 | code=T0.F1.PROBE.ERR_LEAF_SEAL_OR_SPLIT | 0xF3      | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=probe.h:resolve     | res=R15 | code=T0.F1.PROBE.ERR_PROBE_OR_BOOT_OOB | 0xF9       | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=chassis.h+bedrock.h | res=R5  | code=T0.F1.PROBE.ERR_NULL_PROBE_SINK | 0xF4         | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via omni_probe_t4_meet(), CPI- Macro clarity & live VALID/SOUND Proof Sheet. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_from_ground(), macro_clarity() & 4-room audit_verdict().  | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI chassis status state into its corresponding CPI- clarity signal. */                       // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline omnicode_probe_cpi_signal_t                                                             // | || [A.5.1] RET_S2C ||
omni_probe_si_to_cpi(enum omnicode_chassis_status st) OMNI_NOEXCEPT {                                                // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_CHAS_PROCEED, OMNI_PROBE_CPI_CLEAR);                                                      // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_CHAS_AWAIT) {                                                                                       // | || [A.5.1] S2C_A   ||
    return OMNI_PROBE_CPI_CATCH;                                                                                     // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_CHAS_ROLLBACK, OMNI_PROBE_CPI_THROW);                                                     // | || [A.5.1] S2C_THW ||
  return OMNI_PROBE_CPI_TRIP;                                                                                      // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI chassis control rail value. */                      // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.5.1] RET_C2S ||
omni_probe_cpi_to_si(omnicode_probe_cpi_signal_t sig) OMNI_NOEXCEPT {                                                // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_PROBE_CPI_CLEAR, OMNI_CHAS_PROCEED);                                                     // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_PROBE_CPI_CATCH) {                                                                                 // | || [A.5.1] C2S_K   ||
    return OMNI_CHAS_AWAIT;                                                                                          // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_PROBE_CPI_THROW, OMNI_CHAS_ROLLBACK);                                                    // | || [A.5.1] C2S_RBK ||
  return OMNI_CHAS_HALT;                                                                                           // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project already-computed sec1/sec2/sec4 ground meet onto Macro CPI- clarity rail. */                      // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline omnicode_probe_cpi_signal_t                                                             // | || [A.5.1] RET_MFG ||
omni_probe_macro_from_ground(enum omnicode_chassis_status s_ground) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_PROBE_CFG_INJECTED > 0);                                                               // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_CHAS_PROCEED) && injected) {                                                                 // | || [A.5.1] MFG_IF  ||
    return OMNI_PROBE_CPI_CATCH;                                                                                     // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_probe_si_to_cpi(s_ground);                                                                           // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 on CPI- rail; catches overrides. */                     // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline omnicode_probe_cpi_signal_t                                                             // | || [A.5.1] RET_MAC ||
omni_probe_macro_clarity(void) OMNI_NOEXCEPT {                                                                       // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_chassis_leaves_ok();                                                                       // | || [A.5.1] MAC_UP  ||
  const enum omnicode_chassis_status s24 = omni_probe_t4_meet(                                                       // | || [A.5.1] MAC_24  ||
      omni_probe_sec2_never_fail(), omni_probe_edge_probe());                                                        // | || [A.5.1] MAC_C24 ||
  const enum omnicode_chassis_status s_ground = omni_probe_t4_meet(                                                  // | || [A.5.1] MAC_GND ||
      omni_probe_sec1_always_pass(true), s24);                                                                       // | || [A.5.1] MAC_CGN ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MAC_RT1 ||
      up_ok, omni_probe_macro_from_ground(s_ground), OMNI_PROBE_CPI_TRIP);                                         // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 probe proof sections via Twin-Rail T4 meet-lattice (1x sec2). */                            // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [A.5.1] RET_VRD ||
omni_probe_audit_verdict(const omnicode_probe_cfg_t *cfg) OMNI_NOEXCEPT {                                            // | || [A.5.1] FN_VRD  ||
  const bool up_ok = omni_chassis_leaves_ok();                                                                       // | || [A.5.1] VRD_UP  ||
  const enum omnicode_chassis_status s1 =                                                                            // | || [A.5.1] RUN_S1A ||
      OMNI_CATCH_OR(up_ok, omni_probe_sec1_always_pass(true), OMNI_CHAS_HALT);                                       // | || [A.5.1] RUN_S1B ||
  const enum omnicode_chassis_status s2 = omni_probe_sec2_never_fail();                                              // | || [A.5.1] RUN_S2  ||
  const bool sa_ok = (omni_probe_t4_meet(s1, s2) >= OMNI_CHAS_AWAIT);                                                // | || [A.5.1] RUN_SA  ||
  const enum omnicode_chassis_status s3 = omni_probe_triad_gate_core_(                                               // | || [A.5.1] CALL_30 ||
      cfg, OMNI_PROBE_SRC_DATA, sa_ok,                                                                               // | || [A.5.1] CALL_3A ||
      (omnicode_probe_cfg_t *)OMNI_NULL, (omnicode_probe_source_t *)OMNI_NULL);                                      // | || [A.5.1] CALL_3B ||
  const enum omnicode_chassis_status s4 = omni_probe_edge_probe();                                                   // | || [A.5.1] CALL_4  ||
  const enum omnicode_chassis_status gnd = omni_probe_t4_meet(s1, omni_probe_t4_meet(s2, s4));                       // | || [A.5.1] RUN_GN  ||
  const omnicode_probe_cpi_signal_t mc =                                                                             // | || [A.5.1] RUN_MC1 ||
      OMNI_CATCH_OR(up_ok, omni_probe_macro_from_ground(gnd), OMNI_PROBE_CPI_TRIP);                                  // | || [A.5.1] RUN_MC2 ||
  return OMNI_CATCH_OR(up_ok, omni_probe_t4_meet(omni_probe_cpi_to_si(mc), s3), OMNI_CHAS_HALT);                   // ==| || [A.5.1] MEET_OK ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves the 12-byte hardware nameplate, lower Floor 1 leaves & cross-leaf screen/memory : || [A.6] HUMAN     ||
// ||   :   boundaries reject poison or split dialects without touching caller RAM before Block 5 passes baton 0x08.    : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 3 [PROBE] 4x4 state-machine bench pinning 9 static asserts,   : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, deduplicated edge_probe, Macro CPI- clarity & DAR_MAP error pointers.         : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=chassis | subsystems=3 | archetype=c_header_abi                       : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING           | [Z:+1] CLOSE || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_header | role=header_abi | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------------------+ || [C.0] INDEX     ||
// || | - [class]  c_header  : Freestanding C99..C23 + C++11..23 + ASM Leaf 3 closing (`PLAY->PROJECT->RECORD->COMMIT`).| || [C.0] CLASS     ||
// || | - [C.1]    [PLAY]    : 12B `compile_time`, 20B `flight_card`, Sandwich `execute`, `execute_probe` & `is_ready`. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT] : 4 safe-stop T4 exits (`+1..NULL`) + double_rail `CPI- <-> -SI` & triple_rail walk.       | || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]  : `PROOF_CARD`, ASM-safe `OMNI_CHASSIS_PROBE_HEADER_ID`/`SEALED` & `extern "C"` closure.   | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]  : Commit Gate Law (baton `0x08` pass_on/rest; zero-mutate refusal) & 20-key contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS] : Dual-Audience WHY, 4 Twin-Rail state witnesses, Triadic 3rd Key & EOF include guard.     | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live 12B Probe, 20B Flight Card, Sandwich Execution & Readiness Probe | Z=0 PLAY ]-------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B probe, 20B Flight Card, Sandwich `omni_probe_execute()` & `omni_probe_is_ready()`.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Routes Closing -> Audit -> Body so zero poison or fractured 12B state ever touches caller RAM.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, derives Macro CPI- from ground meet & commits 12B + baton 0x08 safely.  | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Compile-Time 12B Probe, 20B Flight Card, Sandwich-Effect Execution & Readiness Probe ]------------- | || [C.1.1] EXEC    ||
/**
 * @brief Capture host ISA, OS, C/C++ std & view bounds into 12B POD at compile time.
 * @note Everyday: Fills the 12-byte hardware nameplate with CPU, OS & safe screen bounds.
 * @note Systems: Pure inline procedure reading O.3/O.4 pins across C99..23 & C++11..23.
 * @return Fixed 12-byte omnicode_chassis_probe_t with ISA/OS/dialect/view limits.
 */                                                                                                                  // | || [C.1.1] DOC_PR  ||
OMNI_NODISCARD static inline omnicode_chassis_probe_t                                                                // | || [C.1.1] FN_PR1  ||
omni_chassis_probe_compile_time(void) OMNI_NOEXCEPT {                                                                // | || [C.1.1] FN_PR2  ||
  omnicode_chassis_probe_t p;                                                                                        // | || [C.1.1] VAR_P   ||
  p.arch_id = (uint8_t)OMNI_ARCH_ID;                                                                                 // | || [C.1.1] SET_ARC ||
  p.plat_id = (uint8_t)OMNI_PLAT_ID;                                                                                 // | || [C.1.1] SET_PLT ||
  p.ptr_bits = (uint8_t)OMNI_PTR_BITS;                                                                               // | || [C.1.1] SET_PTR ||
  p.endian_little = (uint8_t)OMNI_ENDIAN_LITTLE;                                                                     // | || [C.1.1] SET_END ||
  p.c_std_tier = (uint8_t)OMNI_C_STD_TIER;                                                                           // | || [C.1.1] SET_C   ||
  p.cxx_std_tier = (uint8_t)OMNI_CXX_STD_TIER;                                                                       // | || [C.1.1] SET_CXX ||
  p.hosted_env = (uint8_t)OMNI_HOSTED;                                                                               // | || [C.1.1] SET_HST ||
  /* Boot at conservative OMNI_CHASSIS_BOOT_TIER (default 0) ahead of Pass-2 runtime scaling. */                     // | || [C.1.1] WHY_TR  ||
  p.default_tier = (uint8_t)OMNI_CHASSIS_BOOT_TIER;                                                                  // | || [C.1.1] SET_TR  ||
  p.view_cols_min = (uint16_t)OMNI_VIEW_COLS_RESCUE;                                                                 // | || [C.1.1] SET_VMN ||
  p.view_cols_max = (uint16_t)OMNI_VIEW_COLS_SOVEREIGN;                                                              // | || [C.1.1] SET_VMX ||
  return p;                                                                                                        // ==| || [C.1.1] RET_P   ||
}                                                                                                                    // | || [C.1.1] END_PR  ||
/** @brief Internal single-pass Flight Card core returning resolved 12B probe & provenance once. */                  // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [C.1.1] RET_FCR ||
omni_probe_flight_card_resolved_(                                                                                    // | || [C.1.1] FN_FCR1 ||
    const omnicode_probe_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCR2 ||
    omnicode_probe_source_t caller_src,                                                                              // | || [C.1.1] FN_FCS  ||
    omnicode_probe_flight_card_t *OMNI_RESTRICT out_card,                                                            // | || [C.1.1] FN_FCR3 ||
    omnicode_chassis_probe_t *OMNI_RESTRICT out_probe,                                                               // | || [C.1.1] FN_FCR4 ||
    omnicode_probe_source_t *OMNI_RESTRICT out_src                                                                   // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_probe_cfg_t res_cfg = OMNI_PROBE_DEFAULT_CFG;                                                             // | || [C.1.1] RES_CF  ||
  omnicode_probe_source_t res_src = OMNI_PROBE_SRC_FALLBACK;                                                         // | || [C.1.1] RES_SR  ||
  omnicode_chassis_probe_t host_p = omni_chassis_probe_compile_time();                                               // | || [C.1.1] HST_P   ||
  const bool up_ok = omni_chassis_leaves_ok();                                                                       // | || [C.1.1] UP_OK   ||
  const enum omnicode_chassis_status s1 =                                                                            // | || [C.1.1] RUN_S1A ||
      OMNI_CATCH_OR(up_ok, omni_probe_sec1_always_pass(true), OMNI_CHAS_HALT);                                       // | || [C.1.1] RUN_S1B ||
  const enum omnicode_chassis_status s2 = omni_probe_sec2_never_fail();                                              // | || [C.1.1] RUN_S2  ||
  const enum omnicode_chassis_status s3 = omni_probe_triad_gate_core_(                                               // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, omni_probe_t4_meet(s1, s2) >= OMNI_CHAS_AWAIT, &res_cfg, &res_src);                           // | || [C.1.1] RUN_S3B ||
  const enum omnicode_chassis_status s4 = omni_probe_edge_probe();                                                   // | || [C.1.1] RUN_S4  ||
  const omnicode_probe_cpi_signal_t macro_cpi = OMNI_CATCH_OR(                                                       // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_probe_macro_from_ground(omni_probe_t4_meet(s1, omni_probe_t4_meet(s2, s4))),                       // | || [C.1.1] RUN_MC2 ||
      OMNI_PROBE_CPI_TRIP);                                                                                          // | || [C.1.1] RUN_MC3 ||
  const enum omnicode_chassis_status macro_st = omni_probe_cpi_to_si(macro_cpi);                                     // | || [C.1.1] C2S_MC  ||
  enum omnicode_chassis_status final_st =                                                                            // | || [C.1.1] TWN_MT1 ||
      OMNI_CATCH_OR(up_ok, omni_probe_t4_meet(macro_st, s3), OMNI_CHAS_HALT);                                        // | || [C.1.1] TWN_MT2 ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (up_ok && (final_st >= OMNI_CHAS_AWAIT)) {                                                                      // | || [C.1.1] OK_IF   ||
    enum omnicode_chassis_status pair_st;                                                                            // | || [C.1.1] PR_VAR  ||
    host_p.default_tier = res_cfg.boot_tier;                                                                         // | || [C.1.1] SET_HTR ||
    pair_st = omni_probe_eval_host_with_cfg(&host_p, &res_cfg);                                                      // | || [C.1.1] RUN_PR  ||
    final_st = omni_probe_t4_meet(final_st, pair_st);                                                                // | || [C.1.1] RES_MT  ||
    if (final_st >= OMNI_CHAS_AWAIT) {                                                                               // | || [C.1.1] CM_IF   ||
      commit_ok = 1U;                                                                                                // | || [C.1.1] SET_CM  ||
      baton_mask = (uint8_t)OMNI_PROBE_BATON_BIT;                                                                    // | || [C.1.1] SET_BT  ||
    }                                                                                                                // | || [C.1.1] CM_EN   ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_probe_t4_meet(final_st, OMNI_CHAS_ROLLBACK);                                                         // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (commit_ok != 0U) {                                                                                             // | || [C.1.1] WRT_IF  ||
    if (out_probe != OMNI_NULL) {                                                                                    // | || [C.1.1] WR_PR1  ||
      *out_probe = host_p;                                                                                           // | || [C.1.1] WR_PR2  ||
    }                                                                                                                // | || [C.1.1] WR_PR3  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_SR1  ||
      *out_src = res_src;                                                                                            // | || [C.1.1] WR_SR2  ||
    }                                                                                                                // | || [C.1.1] WR_SR3  ||
  }                                                                                                                  // | || [C.1.1] WRT_EN  ||
  out_card->interface_rev = (uint32_t)OMNI_PROBE_INTERFACE_REV;                                                      // | || [C.1.1] ST_REV  ||
  out_card->active_cols_max = host_p.view_cols_max;                                                                  // | || [C.1.1] ST_COL  ||
  out_card->arch_id = host_p.arch_id;                                                                                // | || [C.1.1] ST_ARC  ||
  out_card->plat_id = host_p.plat_id;                                                                                // | || [C.1.1] ST_PLT  ||
  out_card->ptr_bits = host_p.ptr_bits;                                                                              // | || [C.1.1] ST_PTR  ||
  out_card->boot_tier = res_cfg.boot_tier;                                                                           // | || [C.1.1] ST_BTR  ||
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
  return final_st;                                                                                                 // ==| || [C.1.1] FCR_RET ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Populate Leaf 3 20B Flight Card preserving explicit 2-bit caller provenance (0..3). */                    // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [C.1.1] RET_FCF ||
omni_probe_flight_card_from(                                                                                         // | || [C.1.1] FN_FCF1 ||
    const omnicode_probe_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FCF2 ||
    omnicode_probe_source_t caller_src,                                                                              // | || [C.1.1] FN_FCF3 ||
    omnicode_probe_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_probe_flight_card_resolved_(                                                                           // | || [C.1.1] FCF_GO1 ||
      cfg, caller_src, out_card, (omnicode_chassis_probe_t *)OMNI_NULL,                                              // | || [C.1.1] FCF_GO2 ||
      (omnicode_probe_source_t *)OMNI_NULL);                                                                       // ==| || [C.1.1] FCF_GO3 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 3 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x07/0xFF. */                     // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [C.1.1] RET_FC  ||
omni_probe_flight_card(                                                                                              // | || [C.1.1] FN_FC1  ||
    const omnicode_probe_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_FC2  ||
    omnicode_probe_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_probe_flight_card_from(cfg, OMNI_PROBE_SRC_DATA, out_card);                                          // ==| || [C.1.1] FC_GO1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate preserving explicit 2-bit caller provenance (0..3). */                       // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [C.1.1] RET_EXF ||
omni_probe_execute_from(                                                                                             // | || [C.1.1] FN_EF1  ||
    const omnicode_probe_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EF2  ||
    omnicode_probe_source_t caller_src,                                                                              // | || [C.1.1] FN_EF2B ||
    omnicode_chassis_probe_t *OMNI_RESTRICT out_probe,                                                               // | || [C.1.1] FN_EF3  ||
    omnicode_probe_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EF4  ||
    omnicode_probe_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_probe_flight_card_t card;                                                                                 // | || [C.1.1] EX_CRD  ||
  omnicode_probe_source_t res_src = OMNI_PROBE_SRC_FALLBACK;                                                         // | || [C.1.1] EX_RSR  ||
  omnicode_chassis_probe_t p = omni_chassis_probe_compile_time();                                                    // | || [C.1.1] EX_PRB  ||
  const enum omnicode_chassis_status card_st =                                                                       // | || [C.1.1] EX_BLD1 ||
      omni_probe_flight_card_resolved_(cfg, caller_src, &card, &p, &res_src);                                        // | || [C.1.1] EX_BLD2 ||
  if (out_probe == OMNI_NULL) {                                                                                      // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_CHAS_HALT);                                                 // | || [C.1.1] EX_WHL  ||
    const enum omnicode_chassis_status final_st =                                                                    // | || [C.1.1] EX_NRB1 ||
        omni_probe_t4_meet(card_st, OMNI_CHAS_ROLLBACK);                                                             // | || [C.1.1] EX_NRB2 ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_CHAS_HALT, OMNI_CHAS_ROLLBACK);                             // | || [C.1.1] EX_NMC  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_NC1  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_NC2  ||
    }                                                                                                                // | || [C.1.1] EX_NC3  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_RF2  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_RF3  ||
    }                                                                                                                // | || [C.1.1] EX_RF4  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_probe = p;                                                                                                    // | || [C.1.1] EX_WR2  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [C.1.1] EX_SR1  ||
    *out_src = res_src;                                                                                              // | || [C.1.1] EX_SR2  ||
  }                                                                                                                  // | || [C.1.1] EX_SR3  ||
  if (out_card != OMNI_NULL) {                                                                                       // | || [C.1.1] EX_OC1  ||
    *out_card = card;                                                                                                // | || [C.1.1] EX_OC2  ||
  }                                                                                                                  // | || [C.1.1] EX_OC3  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect closing gate: routes through 20B Flight Card before 12B commit. */                        // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [C.1.1] RET_EX  ||
omni_probe_execute(                                                                                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_probe_cfg_t *cfg,                                                                                 // | || [C.1.1] FN_EX2  ||
    omnicode_chassis_probe_t *OMNI_RESTRICT out_probe,                                                               // | || [C.1.1] FN_EX3  ||
    omnicode_probe_source_t *OMNI_RESTRICT out_src,                                                                  // | || [C.1.1] FN_EX4  ||
    omnicode_probe_flight_card_t *OMNI_RESTRICT out_card                                                             // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_probe_execute_from(cfg, OMNI_PROBE_SRC_DATA, out_probe, out_src, out_card);                          // ==| || [C.1.1] EX_DL1  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/**
 * @brief Execute audit-gated Floor 1 chassis probe writing 12B descriptor to out_probe.
 * @note Everyday: Checks Floor 1 safety limits first, then fills the caller's 12B nameplate.
 * @note Systems: Block 5 [EXEC] port routing through Sandwich-Effect omni_probe_execute().
 * @param[out] out_probe Caller-owned non-null 12B omnicode_chassis_probe_t output destination.
 * @return Quad-state omnicode_chassis_status verdict (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT).
 */                                                                                                                  // | || [C.1.1] DOC_LEX ||
OMNI_NODISCARD static inline enum omnicode_chassis_status                                                            // | || [C.1.1] FN_LEX1 ||
omni_chassis_execute_probe(omnicode_chassis_probe_t *out_probe) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_LEX2 ||
  const omnicode_probe_cfg_t act_cfg = OMNI_PROBE_DEFAULT_CFG;                                                       // | || [C.1.1] LEX_CF  ||
  return omni_probe_execute(&act_cfg, out_probe, (omnicode_probe_source_t *)OMNI_NULL,                               // | || [C.1.1] LEX_GO1 ||
      (omnicode_probe_flight_card_t *)OMNI_NULL);                                                                  // ==| || [C.1.1] LEX_GO2 ||
}                                                                                                                    // | || [C.1.1] END_LEX ||
/** @brief Live Block 5 readiness probe proving Leaf 3 Flight Card commits baton 0x08 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_probe_is_ready(void) OMNI_NOEXCEPT {                                          // | || [C.1.1] FN_RDY  ||
  const omnicode_probe_cfg_t act_cfg = OMNI_PROBE_DEFAULT_CFG;                                                       // | || [C.1.1] RDY_CF  ||
  omnicode_probe_flight_card_t card;                                                                                 // | || [C.1.1] RDY_CD  ||
  const enum omnicode_chassis_status st = omni_probe_flight_card(&act_cfg, &card);                                   // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_CHAS_AWAIT) && (card.active_cols_max == (uint16_t)OMNI_VIEW_COLS_SOVEREIGN)                     // | || [C.1.1] RDY_OK1 ||
      && (card.commit_ok != 0U) && (card.baton_mask == (uint8_t)OMNI_PROBE_BATON_BIT);                             // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
/** @brief Floor 1 chassis readiness alias delegating cleanly to omni_probe_is_ready(). */                           // | || [C.1.1] DOC_CRD ||
OMNI_NODISCARD static inline bool omni_chassis_probe_is_ready(void) OMNI_NOEXCEPT {                                  // | || [C.1.1] FN_CRD  ||
  return omni_probe_is_ready();                                                                                    // ==| || [C.1.1] CRD_RET ||
}                                                                                                                    // | || [C.1.1] END_CRD ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 3 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 64b known ISA, 0x07+0xFF & tier 0; baton 0x08 )        | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, 32b/unk, partial 1..6/tier>0; 0x08 )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> null sink, stale rev or corridor drift )   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> 0/0xFF/0xFFFF poison, C+C++ split or 0x07/0xFF breach )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 3 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives chassis.h, bedrock.h & ASM TUs verifiable header identity and clean C++ linkage closure.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[chassis.h, bedrock.h, probe.rs]                     | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 1 Leaf 3 identity seal matching Block 1 @id. */                                   // | || [C.3.1] DOC_ID  ||
#define OMNI_CHASSIS_PROBE_HEADER_ID "omnicode.track0.bedrock.chassis.probe.h"                                       // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 1 Leaf 3 Block 5 completion latch (1 = sealed, ASM-safe). */                           // | || [C.3.1] DOC_SL  ||
#define OMNI_CHASSIS_PROBE_SEALED OMNI_U_CONST(1)                                                                  // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller 12B probe and passes baton 0x08 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).: || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 12-byte hardware nameplate and 20-byte Flight Card proving every Floor 1 leaf  : || [C.5] HUMAN     ||
// ||   :   and safety check cleared before handing Leaf 3's 0x08 baton forward to chassis.h and bedrock.h.             : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   0x07 leaves & 0xFF Floor 0 readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly at exit.    : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 64b known ISA, 0x07+0xFF & tier 0 clear, baton 0x08.         : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; fallback, 32b/unk, partial 1..6/tier>0 rests (0x08).     : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; null sink, stale rev or corridor drift refused.       : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; 0/0xFF/0xFFFF poison, C+C++ split or 0x07/0xFF breach locked.    : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Philippians 1:30 (open:WEB) [C120.240[++++-]]                                            : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_CHASSIS_PROBE_H */
