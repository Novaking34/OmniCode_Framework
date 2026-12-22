// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 4E Leaf 1 Quiesce Fence   | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 0x5342 fence, watchdog park & depth<=16. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 1 quiesce.h.       | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/sabbath/quiesce.h                  | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.sabbath.quiesce.h                                                        | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 4E Leaf 1 (32B 0x5342 Quiesce Fence, Watchdog Park & Recursion<=16 ABI)  | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_sabbath_leaf_1                                                           | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-21                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 4E Sabbath Substrate (Limb 0x2000, Leaf 1 Quiesce Fence ABI)              | || [M.4] SYSTEM    ||
// || | @role          32B CRC-32C 0x5342 Quiesce Fence, Watchdog Park, CoW/NVMe Sync Barrier & Bounded Depth <= 16     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 4E Leaf 1, Baton 0x02 -> 0x03)                          | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(1) 32B fence CRC-32C seal/verify & recursion depth guard; 8B cfg + 20B card; 0 syscalls        | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_sabbath_quiesce | asm_safe                                          | || [EXT] FORMAT    ||
// || | @width_ladder  Depth [0..16] | 32B 0x5342 Fence | 8B cfg | 20B Flight Card | 0x04B7..0x04BC                     | || [EXT] LADDER    ||
// || | @envelope      FENCE_LOCK | Limb 0x2000 | MAGIC=0x5342 | BATON=0x03 | 0x04B7..0x04BC                            | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:sabbath_quiesce subsystems:3 class:c_header floor:4 leaf:1              | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: sabbath/lifecycle.h | out: sabbath/sabbath.h                                                 | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Depth > 16 triggers NULL:HALT (0x04B8); unparked watchdog/timeout triggers NULL:HALT (0x04B9).| || [M.6] INVAR 2   ||
// || |                3. Dirty pending_writes > 0 or unflushed CoW/NVMe triggers -1:ROLLBACK (0x04BA) before rest.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Numbers 25:12                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Wherefore say, Behold, I give unto him my covenant of peace:"                                              : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web Isaiah 62:1                                                                                    : || [Z:-1] WEB (+1) ||
// ||   :   "For Zion's sake will I not hold my peace, and for Jerusalem's sake I will not rest, until her              : || [Z:-1] LIGHT    ||
// ||   :    righteousness go forth as brightness, and her salvation as a lamp that burns."                             : || [Z:-1] LIGHT+   ||
// ||   : @principle     Seal every CoW flush, watchdog park and recursion bound before entering peaceful rest          : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:8adfca7bf625d5df89e90ba7:fff5f3e5173b0a91c30dd92816cea028aec8d8d8cf7e62cf      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Confirms watchdogs are parked, disk writes are flushed, and nested loops stop within : || [M.8] HUMAN     ||
// ||   :     16 levels so resting or shutting down never leaves torn files or infinite spirals.                        : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 4E Leaf 1 (0x02 -> 0x03) locking the 32B CRC-32C 0x5342  : || [M.8] ENGINE    ||
// ||   :     quiesce fence, bounded recursion step gate (<=16), watchdog/timeout HALT & 0x04B7..0x04BC error routing.  : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 0x5342 quiesce fence law, depth<=16 wall & V2 seal locked; yielding Static X cleanly to Block 2.    : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Quiesce Fence Intake & 32B POD    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 4E Leaf 1 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 Sabbath Quiesce ABI.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Once-Guard  : Hoverable @file docstring + OMNICODE_TRACK0_BEDROCK_SABBATH_QUIESCE_H.| || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 0 Intake Firewall       : Mounts sabbath/lifecycle.h and opens C++ extern "C" under !ASM.       | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 0x5342 magic, depth<=16, timeout<=10s, baton 0x03 & 0x04B7..BC.| || [O.0] ITEM_3    ||
// || | - [O.4]    Config, Clamps & PODs        : Config seam, FENCE_LOCK clamp, 32B fence + 8B cfg + 20B card PODs.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience quiesce model + verified @intake_posture gate.          | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Include Once-Guard | Z=0 THRESHOLD ]----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and OMNICODE_TRACK0_BEDROCK_SABBATH_QUIESCE_H once-guard.              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents duplicate POD/helper definitions across C/C++ headers while remaining ASM-includable.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Defines the canonical header guard immediately ahead of the Leaf 0 firewall.                        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 4E Leaf 1 Sabbath Quiesce (0x5342 Flush Fence & Depth <= 16). */                      // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_SABBATH_QUIESCE_H                                                                    // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_SABBATH_QUIESCE_H                                                                  // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Sibling Leaf 0 Firewall (sabbath/lifecycle.h) | Z=0 FIREWALL ]-----------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts Leaf 0 sabbath/lifecycle.h and opens the extern "C" linkage frame under !__ASSEMBLER__.      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict bottom-up Leaf 0 (0x01) -> Leaf 1 (0x02) DAG ordering without cyclic includes.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes lifecycle.h first so Rev 5, Floor 2E ticks & CRC-32C helpers stand sealed prior to O.3.    | || [O.2] DOC_HOW   ||
#include "bedrock/sabbath/lifecycle.h"                                                                               // | || [O.2] LIFECYC   ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 0x5342 Magic, Depth<=16, Timeout & 0x04B7..0x04BC | Z=0 AXIOMS ]-----------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 0x5342 magic, recursion<=16, flush timeout 16..10000 ms, baton 0x03 & 0x04B7..0x04BC.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across fence sealing, depth stepping & Zero-Brick watchdog/CoW guards.    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe integer macros; O.3.2 mirrors hoverable axioms and golden fault-probe tokens.   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, 0x5342 Magic, Depth<=16, Timeout & Error Band Pins ]------------------ | || [O.3.1] AXIOMS  ||
#define OMNI_SABBATH_QUIESCE_INTERFACE_REV OMNI_U_CONST(5)                                                         // ==| || [PIN] LREV=5    ||
#if (OMNI_SABBATH_INTERFACE_REV != OMNI_SABBATH_QUIESCE_INTERFACE_REV)                                               // | || [O.3.1] CLM_IRV ||
#error "O.3 OMNI_SABBATH_INTERFACE_REV diverged from OMNI_SABBATH_QUIESCE_INTERFACE_REV (5)"                         // | || [O.3.1] ERR_IRV ||
#endif                                                                                                               // | || [O.3.1] END_IRV ||
#define OMNI_SABBATH_QUIESCE_FENCE_MAGIC OMNI_U_CONST(0x5342)                                                      // ==| || [PIN] MAG_SB    ||
#define OMNI_SABBATH_QUIESCE_MIN_RECURSION_ABS OMNI_U_CONST(1)                                                       // | || [PIN] DEP_MN    ||
#define OMNI_SABBATH_QUIESCE_MAX_RECURSION_ABS OMNI_U_CONST(16)                                                    // ==| || [PIN] DEP_16    ||
#define OMNI_SABBATH_QUIESCE_TIMEOUT_MIN_ABS OMNI_U_CONST(16)                                                        // | || [PIN] TMO_MN    ||
#define OMNI_SABBATH_QUIESCE_TIMEOUT_DEF_ABS OMNI_U_CONST(500)                                                       // | || [PIN] TMO_DF    ||
#define OMNI_SABBATH_QUIESCE_TIMEOUT_MAX_ABS OMNI_U_CONST(10000)                                                   // ==| || [PIN] TMO_MX    ||
#define OMNI_SABBATH_QUIESCE_CRC_SPAN_BYTES OMNI_U_CONST(28)                                                       // ==| || [PIN] CRC_28B   ||
#define OMNI_SABBATH_QUIESCE_MODE_WATCHDOG OMNI_U_CONST(0x01)                                                        // | || [PIN] M_WDG     ||
#define OMNI_SABBATH_QUIESCE_MODE_COW OMNI_U_CONST(0x02)                                                             // | || [PIN] M_COW     ||
#define OMNI_SABBATH_QUIESCE_MODE_NVME OMNI_U_CONST(0x04)                                                            // | || [PIN] M_NVM     ||
#define OMNI_SABBATH_QUIESCE_MODE_FENCE_LOCK OMNI_U_CONST(0x08)                                                    // ==| || [PIN] FN_LOCK   ||
#define OMNI_SABBATH_QUIESCE_MODE_ALL OMNI_U_CONST(0x0F)                                                           // ==| || [PIN] MODE_0F   ||
#define OMNI_SABBATH_QUIESCE_LEAF_BIT OMNI_U_CONST(0x02)                                                             // | || [PIN] LEAF_02   ||
#define OMNI_SABBATH_QUIESCE_BATON_BIT OMNI_SABBATH_QUIESCE_LEAF_BIT                                               // ==| || [PIN] BATON_02  ||
#define OMNI_SABBATH_QUIESCE_UPSTREAM_MASK OMNI_U_CONST(0x01)                                                        // | || [PIN] UP_01     ||
#define OMNI_SABBATH_QUIESCE_CUMULATIVE_MASK OMNI_U_CONST(0x03)                                                    // ==| || [PIN] CUMUL_03  ||
#define OMNI_SABBATH_QUIESCE_BATON_MASK OMNI_SABBATH_QUIESCE_CUMULATIVE_MASK                                         // | || [PIN] BMASK_03  ||
#define OMNI_QUIESCE_FENCE_BYTES OMNI_U_CONST(32)                                                                  // ==| || [PIN] FNC_32B   ||
#define OMNI_SABBATH_QUIESCE_CFG_BYTES OMNI_U_CONST(8)                                                               // | || [PIN] CFG_8B    ||
#define OMNI_SABBATH_QUIESCE_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                      // | || [PIN] FC_20B    ||
#define OMNI_SABBATH_QUIESCE_ERR_VOID_REV OMNI_U_CONST(0x04B7)                                                       // | || [ERR] 0x04B7    ||
#define OMNI_SABBATH_QUIESCE_ERR_RECURSION_OR_LOCK OMNI_U_CONST(0x04B8)                                              // | || [ERR] 0x04B8    ||
#define OMNI_SABBATH_QUIESCE_ERR_WATCHDOG_OR_FLUSH_TIMEOUT OMNI_U_CONST(0x04B9)                                      // | || [ERR] 0x04B9    ||
#define OMNI_SABBATH_QUIESCE_ERR_DIRTY_COW_OR_NVME OMNI_U_CONST(0x04BA)                                              // | || [ERR] 0x04BA    ||
#define OMNI_SABBATH_QUIESCE_ERR_CFG_CORRIDOR OMNI_U_CONST(0x04BB)                                                   // | || [ERR] 0x04BB    ||
#define OMNI_SABBATH_QUIESCE_ERR_DRAIN_AWAIT_HOLD OMNI_U_CONST(0x04BC)                                               // | || [ERR] 0x04BC    ||
// || | ---[ O.3.2: Hoverable Leaf 1 Axiom Enumeration & Fault-Probe Constants (!__ASSEMBLER__) ]---------------------- | || [O.3.2] AX_ENUM ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
enum omnicode_sabbath_quiesce_axioms {                                                                               // | || [O.3.2] EN_AX   ||
  OMNI_SABBATH_QUIESCE_AXIOM_REV = 5,          /**< Immutable Rev 5 Leaf 1 ABI version pin. */                       // | || [AX] REV=5      ||
  OMNI_SABBATH_QUIESCE_AXIOM_DEPTH = 16,       /**< Maximum bounded quiesce recursion depth (16). */                 // | || [AX] DEP=16     ||
  OMNI_SABBATH_QUIESCE_AXIOM_MAGIC = 0x5342,   /**< ASCII 16-bit fence magic "SB" (0x5342). */                       // | || [AX] MAG=5342   ||
  OMNI_SABBATH_QUIESCE_AXIOM_FNC_B = 32,       /**< Fixed 32B omnicode_quiesce_fence_t size. */                      // | || [AX] FNC=32     ||
  OMNI_SABBATH_QUIESCE_AXIOM_CFG_B = 8,        /**< Fixed 8B Leaf 1 policy POD size. */                              // | || [AX] CFG=8      ||
  OMNI_SABBATH_QUIESCE_AXIOM_FC_B = 20,        /**< Fixed 20B Leaf 1 Flight Card size. */                            // | || [AX] FC=20      ||
  OMNI_SABBATH_QUIESCE_AXIOM_BATON = 0x03      /**< Cumulative Floor 4E Leaf 1 baton (0x03). */                      // | || [AX] BATON=0X03 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
#define OMNI_SABBATH_QUIESCE_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                             // | || [PIN] VOID_16   ||
#define OMNI_SABBATH_QUIESCE_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                   // | || [PIN] VOID_0    ||
#define OMNI_SABBATH_QUIESCE_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                            // | || [PIN] NO_LK     ||
#define OMNI_SABBATH_QUIESCE_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                             // | || [PIN] NRW_0B    ||
#define OMNI_SABBATH_QUIESCE_GOLDEN_TICKET ((uint64_t)0x534200004E02CAFEULL)                                         // | || [PIN] GOLD_TK   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 32B/8B/20B Quiesce Fence PODs | Z=0 FALLBACK ]-----------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes generated config, enforces FENCE_LOCK & depth<=16 clamps, and defines 32B/8B/20B PODs.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps survival defaults fail-closed even when no external bedrock_config.gen.h is mounted.          | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps mode/depth/timeout; O.4.3 exports PODs and provenance helpers.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 1 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_SABBATH_QUIESCE_HAS_GEN_CONFIG 1                                                                        // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_SABBATH_QUIESCE_HAS_GEN_CONFIG                                                                          // | || [O.4.1] CHK_GEN ||
#define OMNI_SABBATH_QUIESCE_HAS_GEN_CONFIG 0                                                                        // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_SABBATH_QUIESCE_DEF_MODE_MASK) && defined(OMNI_SABBATH_QUIESCE_DEF_MODE_HEX)                       // | || [O.4.1] BR_HEX  ||
#define OMNI_SABBATH_QUIESCE_DEF_MODE_MASK OMNI_SABBATH_QUIESCE_DEF_MODE_HEX                                         // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_SABBATH_QUIESCE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                   // | || [O.4.1] CHK_IN1 ||
#define OMNI_SABBATH_QUIESCE_CFG_INJECTED 1                                                                          // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_SABBATH_QUIESCE_DEF_MODE_MASK) || defined(OMNI_SABBATH_QUIESCE_MAX_RECURSION)                     // | || [O.4.1] CHK_IN2 ||
#define OMNI_SABBATH_QUIESCE_CFG_INJECTED 1                                                                          // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_SABBATH_QUIESCE_FLUSH_TIMEOUT_MS)                                                                 // | || [O.4.1] CHK_IN3 ||
#define OMNI_SABBATH_QUIESCE_CFG_INJECTED 1                                                                          // | || [O.4.1] INJ_3A  ||
#elif defined(OMNI_SABBATH_QUIESCE_REQUIRE_WATCHDOG_PARK)                                                            // | || [O.4.1] CHK_IN4 ||
#define OMNI_SABBATH_QUIESCE_CFG_INJECTED 1                                                                          // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_SABBATH_QUIESCE_CFG_INJECTED 0                                                                          // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Survival Defaults & Compile-Time FENCE_LOCK/Depth/Timeout Clamps ]--------------------- | || [O.4.2] RUNGS   ||
#ifndef OMNI_SABBATH_QUIESCE_DEF_MODE_MASK                                                                           // | || [O.4.2] IF_MOD  ||
#define OMNI_SABBATH_QUIESCE_DEF_MODE_MASK OMNI_SABBATH_QUIESCE_MODE_ALL                                             // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_SABBATH_QUIESCE_MAX_RECURSION                                                                           // | || [O.4.2] IF_REC  ||
#define OMNI_SABBATH_QUIESCE_MAX_RECURSION OMNI_SABBATH_QUIESCE_MAX_RECURSION_ABS                                    // | || [DFLT] REC=16   ||
#endif                                                                                                               // | || [O.4.2] END_REC ||
#ifndef OMNI_SABBATH_QUIESCE_FLUSH_TIMEOUT_MS                                                                        // | || [O.4.2] IF_TMO  ||
#define OMNI_SABBATH_QUIESCE_FLUSH_TIMEOUT_MS OMNI_SABBATH_QUIESCE_TIMEOUT_DEF_ABS                                   // | || [DFLT] TMO=500  ||
#endif                                                                                                               // | || [O.4.2] END_TMO ||
#ifndef OMNI_SABBATH_QUIESCE_REQUIRE_WATCHDOG_PARK                                                                   // | || [O.4.2] IF_WDG  ||
#define OMNI_SABBATH_QUIESCE_REQUIRE_WATCHDOG_PARK OMNI_U_CONST(1)                                                   // | || [DFLT] WDG=1    ||
#endif                                                                                                               // | || [O.4.2] END_WDG ||
#if (OMNI_SABBATH_QUIESCE_DEF_MODE_MASK > OMNI_SABBATH_QUIESCE_MODE_ALL)                                             // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_SABBATH_QUIESCE_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                    // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_SABBATH_QUIESCE_DEF_MODE_MASK & OMNI_SABBATH_QUIESCE_MODE_FENCE_LOCK) == 0U)                              // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_SABBATH_QUIESCE_DEF_MODE_MASK disarmed mandatory bit 3 FENCE_LOCK (0x08)"                           // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_SABBATH_QUIESCE_MAX_RECURSION < OMNI_SABBATH_QUIESCE_MIN_RECURSION_ABS)                                    // | || [O.4.2] CLM_DL  ||
#error "O.4 OMNI_SABBATH_QUIESCE_MAX_RECURSION fell below O.3 floor (1)"                                             // | || [O.4.2] ERR_DL  ||
#endif                                                                                                               // | || [O.4.2] END_CDL ||
#if (OMNI_SABBATH_QUIESCE_MAX_RECURSION > OMNI_SABBATH_QUIESCE_MAX_RECURSION_ABS)                                    // | || [O.4.2] CLM_DH  ||
#error "O.4 OMNI_SABBATH_QUIESCE_MAX_RECURSION exceeded O.3 ceiling (16)"                                            // | || [O.4.2] ERR_DH  ||
#endif                                                                                                               // | || [O.4.2] END_CDH ||
#if (OMNI_SABBATH_QUIESCE_FLUSH_TIMEOUT_MS < OMNI_SABBATH_QUIESCE_TIMEOUT_MIN_ABS)                                   // | || [O.4.2] CLM_TL  ||
#error "O.4 OMNI_SABBATH_QUIESCE_FLUSH_TIMEOUT_MS fell below O.3 floor (16 ms)"                                      // | || [O.4.2] ERR_TL  ||
#endif                                                                                                               // | || [O.4.2] END_CTL ||
#if (OMNI_SABBATH_QUIESCE_FLUSH_TIMEOUT_MS > OMNI_SABBATH_QUIESCE_TIMEOUT_MAX_ABS)                                   // | || [O.4.2] CLM_TH  ||
#error "O.4 OMNI_SABBATH_QUIESCE_FLUSH_TIMEOUT_MS exceeded O.3 ceiling (10000 ms)"                                   // | || [O.4.2] ERR_TH  ||
#endif                                                                                                               // | || [O.4.2] END_CTH ||
#if (OMNI_SABBATH_QUIESCE_REQUIRE_WATCHDOG_PARK > OMNI_U_CONST(1))                                                   // | || [O.4.2] CLM_WD  ||
#error "O.4 OMNI_SABBATH_QUIESCE_REQUIRE_WATCHDOG_PARK must be 0 or 1"                                               // | || [O.4.2] ERR_WD  ||
#endif                                                                                                               // | || [O.4.2] END_CWD ||
// || | ---[ O.4.3: Twin-Rail Enums, 32B/8B/20B Quiesce POD Ontology & Provenance Helpers (!__ASSEMBLER__) ]----------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
typedef enum omnicode_sabbath_quiesce_source OMNI_ENUM_U32 {                                                         // | || [O.4.3] EN_SRC  ||
  OMNI_SABBATH_QUIESCE_SRC_FALLBACK = 0,                                                                             // | || [O.4.3] SRC_FLB ||
  OMNI_SABBATH_QUIESCE_SRC_CONFIG = 1,                                                                               // | || [O.4.3] SRC_CFG ||
  OMNI_SABBATH_QUIESCE_SRC_DATA = 2,                                                                                 // | || [O.4.3] SRC_DAT ||
  OMNI_SABBATH_QUIESCE_SRC_CONFIG_DATA = 3                                                                           // | || [O.4.3] SRC_CFD ||
} omnicode_sabbath_quiesce_source_t;                                                                                 // | || [O.4.3] END_SRC ||
typedef enum omnicode_sabbath_quiesce_status {                                                                       // | || [O.4.3] EN_ST   ||
  OMNI_SABBATH_QUIESCE_PROCEED = 1,                                                                                  // | || [+1] PROCEED    ||
  OMNI_SABBATH_QUIESCE_AWAIT = 0,                                                                                    // | || [0] AWAIT       ||
  OMNI_SABBATH_QUIESCE_ROLLBACK = -1,                                                                                // | || [-1] ROLLBACK   ||
  OMNI_SABBATH_QUIESCE_HALT = -2                                                                                     // | || [NULL] HALT     ||
} omnicode_sabbath_quiesce_status_t;                                                                                 // | || [O.4.3] END_ST  ||
typedef enum omnicode_sabbath_quiesce_cpi_signal {                                                                   // | || [O.4.3] EN_CPI  ||
  OMNI_SABBATH_QUIESCE_CPI_CLEAR = 1,                                                                                // | || [+1] CPI_CLEAR  ||
  OMNI_SABBATH_QUIESCE_CPI_CATCH = 0,                                                                                // | || [0] CPI_CATCH   ||
  OMNI_SABBATH_QUIESCE_CPI_THROW = -1,                                                                               // | || [-1] CPI_THROW  ||
  OMNI_SABBATH_QUIESCE_CPI_TRIP = -2                                                                                 // | || [NULL] CPI_TRIP ||
} omnicode_sabbath_quiesce_cpi_signal_t;                                                                             // | || [O.4.3] END_CPI ||
/** @brief Portable 32B CRC-32C sealed 0x5342 quiesce fence POD (8B align, 0 pad). */                                // | || [O.4.3] DOC_FNC ||
typedef struct omnicode_quiesce_fence {                                                                              // | || [O.4.3] STR_FNC ||
  uint64_t flush_ticket;   /**< Non-zero quiesce drain ticket linking lifecycle.h (0..7). */                         // | || [POD] FN_TK     ||
  uint32_t elapsed_ms;     /**< Observed drain elapsed time in ms (8..11). */                                        // | || [POD] FN_EL     ||
  uint32_t pending_writes; /**< Remaining dirty write count (must be 0 on seal, 12..15). */                          // | || [POD] FN_PW     ||
  uint32_t fence_seq;      /**< Monotonic quiesce fence sequence counter (16..19). */                                // | || [POD] FN_SQ     ||
  uint16_t fence_magic;    /**< 16-bit ASCII magic "SB" 0x5342 (20..21). */                                          // | || [POD] FN_MG     ||
  uint8_t recursion_depth; /**< Current nested quiesce recursion depth [0..16] (byte 22). */                         // | || [POD] FN_DP     ||
  uint8_t watchdog_parked; /**< Watchdog cleanly parked latch 0/1 (byte 23). */                                      // | || [POD] FN_WD     ||
  uint8_t cow_flushed;            /**< VaultFS CoW slabs flushed latch 0/1 (byte 24). */                             // | || [POD] FN_CW     ||
  uint8_t nvme_synced;            /**< Non-volatile storage synced latch 0/1 (byte 25). */                           // | || [POD] FN_NV     ||
  uint8_t reel_journal_synced;    /**< Scene-Reel & dream journal synced 0/1 (byte 26). */                           // | || [POD] FN_RJ     ||
  uint8_t actuator_atonia_parked; /**< External actuators / motor atonia parked 0/1 (byte 27). */                    // | || [POD] FN_AT     ||
  uint32_t crc32c;                /**< Castagnoli CRC-32C over bytes 0..27 (28..31). */                              // | || [POD] FN_CR     ||
} omnicode_quiesce_fence_t;                                                                                        // ==| || [POD] END_FNC   ||
/** @brief Portable 8B Leaf 1 Quiesce policy card POD (2B align, 0 pad). */                                          // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_sabbath_quiesce_cfg {                                                                        // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev;         /**< Pinned Rev 5 ABI interface revision (0..1). */                                // | || [POD] CF_REV    ||
  uint16_t flush_timeout_ms;      /**< Drain flush timeout ceiling [16..10000] ms (2..3). */                         // | || [POD] CF_TMO    ||
  uint8_t mode_mask;              /**< Active 4-lane mask 0x08..0x0F (byte 4). */                                    // | || [POD] CF_MOD    ||
  uint8_t max_recursion;          /**< Bounded recursion ceiling [1..16] (byte 5). */                                // | || [POD] CF_REC    ||
  uint8_t require_watchdog_park;  /**< Mandatory watchdog park enforcement 0/1 (byte 6). */                          // | || [POD] CF_WDG    ||
  uint8_t reserved_pad;           /**< Zero-initialized ABI pad byte (byte 7). */                                    // | || [POD] CF_PAD    ||
} omnicode_sabbath_quiesce_cfg_t;                                                                                  // ==| || [POD] END_CFG   ||
/** @brief Portable 20B Leaf 1 Flight Card carrying Twin-Rail posture & 0x03 baton (4B align). */                    // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_sabbath_quiesce_flight_card {                                                                // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev;    /**< Interface rev (Rev 5, bytes 0..3). */                                              // | || [FC] REV        ||
  uint16_t flush_timeout_ms; /**< Resolved flush timeout ms (bytes 4..5). */                                         // | || [FC] TMO        ||
  uint16_t last_err;         /**< Exact Rank-0 error 0x04B7..0x04BC or 0 (bytes 6..7). */                            // | || [FC] ERR        ||
  uint8_t mode_mask;         /**< Resolved mode mask 0x08..0x0F (byte 8). */                                         // | || [FC] MODE       ||
  uint8_t max_recursion;     /**< Resolved recursion ceiling (byte 9). */                                            // | || [FC] REC        ||
  uint8_t source;            /**< Provenance tag 0..3 (byte 10). */                                                  // | || [FC] SRC        ||
  uint8_t commit_ok;         /**< Commit latch 1=pass/rest, 0=refused (byte 11). */                                  // | || [FC] CMT        ||
  int8_t sec1_verify;        /**< Block 4 A.1 caliper verdict (byte 12). */                                          // | || [FC] S1         ||
  int8_t sec2_validate;      /**< Block 4 A.2 fault-inversion verdict (byte 13). */                                  // | || [FC] S2         ||
  int8_t sec3_triad;         /**< Block 4 A.3 triad gate verdict (byte 14). */                                       // | || [FC] S3         ||
  int8_t sec4_emerge;        /**< Block 4 A.4 emergence verdict (byte 15). */                                        // | || [FC] S4         ||
  int8_t macro_cpi;          /**< Macro CPI- clarity (+1/0/-1/-2, byte 16). */                                       // | || [FC] MAC        ||
  int8_t micro_si;           /**< Micro -SI control (+1/0/-1/-2, byte 17). */                                        // | || [FC] MIC        ||
  int8_t final_t4;           /**< Composite meet(macro, micro) (byte 18). */                                         // | || [FC] FIN        ||
  uint8_t baton_mask;        /**< Cumulative Floor 4E baton 0x03 (byte 19). */                                       // | || [FC] BTN        ||
} omnicode_sabbath_quiesce_flight_card_t;                                                                          // ==| || [FC] END_FC     ||
#define OMNI_SQ_RV_ ((uint16_t)OMNI_SABBATH_QUIESCE_INTERFACE_REV)                                                   // | || [O.4.3] Q_RV    ||
#define OMNI_SQ_TO_ ((uint16_t)OMNI_SABBATH_QUIESCE_FLUSH_TIMEOUT_MS)                                                // | || [O.4.3] Q_TO    ||
#define OMNI_SQ_MD_ ((uint8_t)OMNI_SABBATH_QUIESCE_DEF_MODE_MASK)                                                    // | || [O.4.3] Q_MD    ||
#define OMNI_SQ_MR_ ((uint8_t)OMNI_SABBATH_QUIESCE_MAX_RECURSION)                                                    // | || [O.4.3] Q_MR    ||
#define OMNI_SQ_WP_ ((uint8_t)OMNI_SABBATH_QUIESCE_REQUIRE_WATCHDOG_PARK)                                            // | || [O.4.3] Q_WP    ||
#define OMNI_SQ_FT_ ((uint16_t)OMNI_SABBATH_QUIESCE_TIMEOUT_DEF_ABS)                                                 // | || [O.4.3] Q_FT    ||
#define OMNI_SQ_FA_ ((uint8_t)OMNI_SABBATH_QUIESCE_MODE_ALL)                                                         // | || [O.4.3] Q_FA    ||
#define OMNI_SQ_FR_ ((uint8_t)OMNI_SABBATH_QUIESCE_MAX_RECURSION_ABS)                                                // | || [O.4.3] Q_FR    ||
#define OMNI_SABBATH_QUIESCE_DFLT_HI OMNI_SQ_RV_, OMNI_SQ_TO_                                                        // | || [O.4.3] D_HI    ||
#define OMNI_SABBATH_QUIESCE_DFLT_LO OMNI_SQ_MD_, OMNI_SQ_MR_                                                        // | || [O.4.3] D_LO    ||
#define OMNI_SABBATH_QUIESCE_DFLT_TL OMNI_SQ_WP_, ((uint8_t)0U)                                                      // | || [O.4.3] D_TL    ||
#define OMNI_SQ_D0_ OMNI_SABBATH_QUIESCE_DFLT_HI                                                                     // | || [O.4.3] D_0     ||
#define OMNI_SQ_D1_ OMNI_SABBATH_QUIESCE_DFLT_LO                                                                     // | || [O.4.3] D_1     ||
#define OMNI_SQ_D2_ OMNI_SABBATH_QUIESCE_DFLT_TL                                                                     // | || [O.4.3] D_2     ||
#define OMNI_SABBATH_QUIESCE_DEFAULT_CFG {OMNI_SQ_D0_, OMNI_SQ_D1_, OMNI_SQ_D2_}                                     // | || [O.4.3] D_CF    ||
#define OMNI_SABBATH_QUIESCE_FB_HI OMNI_SQ_RV_, OMNI_SQ_FT_                                                          // | || [O.4.3] F_HI    ||
#define OMNI_SABBATH_QUIESCE_FB_LO OMNI_SQ_FA_, OMNI_SQ_FR_                                                          // | || [O.4.3] F_LO    ||
#define OMNI_SABBATH_QUIESCE_FB_TL ((uint8_t)1U), ((uint8_t)0U)                                                      // | || [O.4.3] F_TL    ||
#define OMNI_SQ_F0_ OMNI_SABBATH_QUIESCE_FB_HI                                                                       // | || [O.4.3] F_0     ||
#define OMNI_SQ_F1_ OMNI_SABBATH_QUIESCE_FB_LO                                                                       // | || [O.4.3] F_1     ||
#define OMNI_SQ_F2_ OMNI_SABBATH_QUIESCE_FB_TL                                                                       // | || [O.4.3] F_2     ||
#define OMNI_SABBATH_QUIESCE_FALLBACK_CFG {OMNI_SQ_F0_, OMNI_SQ_F1_, OMNI_SQ_F2_}                                    // | || [O.4.3] F_CF    ||
OMNI_NODISCARD static inline omnicode_sabbath_quiesce_cfg_t                                                          // | || [O.4.3] FN_DCF1 ||
omni_sabbath_quiesce_default_cfg(void) OMNI_NOEXCEPT {                                                               // | || [O.4.3] FN_DCF  ||
  const omnicode_sabbath_quiesce_cfg_t c = OMNI_SABBATH_QUIESCE_DEFAULT_CFG;                                         // | || [O.4.3] DCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
OMNI_NODISCARD static inline omnicode_sabbath_quiesce_cfg_t                                                          // | || [O.4.3] FN_FCF1 ||
omni_sabbath_quiesce_fallback_cfg(void) OMNI_NOEXCEPT {                                                              // | || [O.4.3] FN_FCF  ||
  const omnicode_sabbath_quiesce_cfg_t c = OMNI_SABBATH_QUIESCE_FALLBACK_CFG;                                        // | || [O.4.3] FCF_C   ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
OMNI_NODISCARD static inline bool omni_sabbath_quiesce_source_is_valid(                                              // | || [O.4.3] FN_SV   ||
    omnicode_sabbath_quiesce_source_t src) OMNI_NOEXCEPT {                                                           // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_SABBATH_QUIESCE_SRC_CONFIG_DATA;                                  // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
OMNI_NODISCARD static inline bool omni_sabbath_quiesce_source_has_config(                                            // | || [O.4.3] FN_SC   ||
    omnicode_sabbath_quiesce_source_t src) OMNI_NOEXCEPT {                                                           // | || [O.4.3] ARG_SC  ||
  return omni_sabbath_quiesce_source_is_valid(src)                                                                   // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_SABBATH_QUIESCE_SRC_CONFIG) != 0U);                              // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Parks watchdogs, flushes storage & caps recursion at 16 before entering Sabbath rest.  : || [O.5] HUMAN     ||
// ||   : For Systems Programmers & Architects: Pins 32B 0x5342 CRC-32C fence, depth<=16 & 0x04B7..0x04BC error band.   : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 0 sealed & O.4 clamps verified; yielding across OPENING --> BODY to 0x5342 fence & depth<=16 engine.     : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Quiesce Fence, Depth Wall & T4 Policy     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 0x5342 Fence Seal/Verify | [B.2] Recursion Depth Wall | [B.3] Policy | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Quiesce Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 ORG CHART ]-----------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   0x5342 Fence Engine  : Checks watchdog/CoW/NVMe/reel/atonia & seals/verifies 32B CRC-32C.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Bounded Depth Wall   : Steps quiesce recursion strictly within [0..max_recursion <= 16].     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Meet & Cfg Policy : T4 lattice meet, Twin-Rail transducers & fail-closed cfg resolver.    | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] 32B 0x5342 Quiesce Fence Seal & Verification | Z=0 FENCE ]------------------------------------+ || [B.1] FENCE     ||
// || | DOC: WHAT - Validates watchdog park, timeout, CoW/NVMe/reel/atonia latches & seals/verifies 32B 0x5342 fences.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents torn disks, unparked hardware watchdogs or tampered quiesce records from entering rest.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 enforces HALT on depth/watchdog/CRC breach & ROLLBACK on dirty writes with 0 heap bytes.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Zero-Brick Drain Invariant Checker, 0x5342 Fence Sealer & CRC-32C Verifier ]----------------------- | || [B.1.1] ENGINE  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_validate_cfg(                 // | || [B.1.1] FWD_1   ||
    const omnicode_sabbath_quiesce_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT;                       // | || [B.1.1] FWD_2   ||
/** @brief Fence invariants: recursion<=max, watchdog park, timeout & clean CoW/NVMe. */                             // | || [B.1.1] DOC_CK  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status                                                    // | || [B.1.1] FN_CK0  ||
omni_sabbath_quiesce_check_fields_(                                                                                  // | || [B.1.1] FN_CK1  ||
    const omnicode_quiesce_fence_t *fnc, const omnicode_sabbath_quiesce_cfg_t *cfg,                                  // | || [B.1.1] FN_CK2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_CK3  ||
  if (fnc->recursion_depth > cfg->max_recursion) {                                                                   // | || [B.1.1] CK_REC  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_RECURSION_OR_LOCK; }                   // | || [B.1.1] CK_RCE  ||
    return OMNI_SABBATH_QUIESCE_HALT;                                                                                // | || [B.1.1] CK_RCH  ||
  }                                                                                                                  // | || [B.1.1] CK_ERC  ||
  if (((cfg->require_watchdog_park != 0U) && (fnc->watchdog_parked == 0U))                                           // | || [B.1.1] CK_WD1  ||
      || (fnc->elapsed_ms > (uint32_t)cfg->flush_timeout_ms)) {                                                      // | || [B.1.1] CK_WD2  ||
    if (out_err != OMNI_NULL) {                                                                                      // | || [B.1.1] CK_WDE0 ||
      *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_WATCHDOG_OR_FLUSH_TIMEOUT;                                       // | || [B.1.1] CK_WDE  ||
    }                                                                                                                // | || [B.1.1] CK_WDE2 ||
    return OMNI_SABBATH_QUIESCE_HALT;                                                                                // | || [B.1.1] CK_WDH  ||
  }                                                                                                                  // | || [B.1.1] CK_EWD  ||
  if ((fnc->flush_ticket == 0ULL) || (fnc->pending_writes != 0U) || (fnc->cow_flushed == 0U)                         // | || [B.1.1] CK_DR1  ||
      || (fnc->nvme_synced == 0U) || (fnc->reel_journal_synced == 0U)                                                // | || [B.1.1] CK_DR2A ||
      || (fnc->actuator_atonia_parked == 0U)) {                                                                      // | || [B.1.1] CK_DR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_DIRTY_COW_OR_NVME; }                   // | || [B.1.1] CK_DRE  ||
    return OMNI_SABBATH_QUIESCE_ROLLBACK;                                                                            // | || [B.1.1] CK_DRR  ||
  }                                                                                                                  // | || [B.1.1] CK_EDR  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] CK_E0   ||
  return OMNI_SABBATH_QUIESCE_PROCEED;                                                                             // ==| || [B.1.1] CK_OK   ||
}                                                                                                                    // | || [B.1.1] END_CK  ||
/** @brief Seal a 32B 0x5342 quiesce fence after recursion, watchdog, timeout & CoW/NVMe checks. */                  // | || [B.1.1] DOC_SL  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_seal_fence(                   // | || [B.1.1] FN_SL1  ||
    omnicode_quiesce_fence_t *fnc, const omnicode_sabbath_quiesce_cfg_t *cfg,                                        // | || [B.1.1] FN_SL2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_SL3  ||
  uint16_t cerr = 0U;                                                                                                // | || [B.1.1] SL_CE   ||
  enum omnicode_sabbath_quiesce_status cst;                                                                          // | || [B.1.1] SL_CS   ||
  enum omnicode_sabbath_quiesce_status fst;                                                                          // | || [B.1.1] SL_FS   ||
  if ((fnc == OMNI_NULL) || (cfg == OMNI_NULL)) {                                                                    // | || [B.1.1] SL_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_CFG_CORRIDOR; }                        // | || [B.1.1] SL_NLE  ||
    return OMNI_SABBATH_QUIESCE_ROLLBACK;                                                                            // | || [B.1.1] SL_NLR  ||
  }                                                                                                                  // | || [B.1.1] SL_ENL  ||
  cst = omni_sabbath_quiesce_validate_cfg(cfg, &cerr);                                                               // | || [B.1.1] SL_VC   ||
  if (cst < OMNI_SABBATH_QUIESCE_AWAIT) {                                                                            // | || [B.1.1] SL_VCE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.1.1] SL_VCW  ||
    return cst;                                                                                                      // | || [B.1.1] SL_VCR  ||
  }                                                                                                                  // | || [B.1.1] SL_EVC  ||
  fst = omni_sabbath_quiesce_check_fields_(fnc, cfg, &cerr);                                                         // | || [B.1.1] SL_CK   ||
  if (fst != OMNI_SABBATH_QUIESCE_PROCEED) {                                                                         // | || [B.1.1] SL_CKE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.1.1] SL_CKW  ||
    return fst;                                                                                                      // | || [B.1.1] SL_CKR  ||
  }                                                                                                                  // | || [B.1.1] SL_ECK  ||
  fnc->fence_magic = (uint16_t)OMNI_SABBATH_QUIESCE_FENCE_MAGIC;                                                     // | || [B.1.1] SL_MG   ||
  fnc->crc32c = omni_crc32c((const void *)fnc, (size_t)OMNI_SABBATH_QUIESCE_CRC_SPAN_BYTES);                         // | || [B.1.1] SL_CRC  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] SL_E0   ||
  return OMNI_SABBATH_QUIESCE_PROCEED;                                                                             // ==| || [B.1.1] SL_OK   ||
}                                                                                                                    // | || [B.1.1] END_SL  ||
/** @brief Verify a 32B 0x5342 quiesce fence against magic, CRC-32C & Zero-Brick drain fields. */                    // | || [B.1.1] DOC_VR  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_verify_fence(                 // | || [B.1.1] FN_VR1  ||
    const omnicode_quiesce_fence_t *fnc, const omnicode_sabbath_quiesce_cfg_t *cfg,                                  // | || [B.1.1] FN_VR2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.1.1] FN_VR3  ||
  uint16_t cerr = 0U;                                                                                                // | || [B.1.1] VR_CE   ||
  uint32_t expected_crc = 0U;                                                                                        // | || [B.1.1] VR_CRC  ||
  enum omnicode_sabbath_quiesce_status cst;                                                                          // | || [B.1.1] VR_CS   ||
  if ((fnc == OMNI_NULL) || (cfg == OMNI_NULL)) {                                                                    // | || [B.1.1] VR_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_CFG_CORRIDOR; }                        // | || [B.1.1] VR_NLE  ||
    return OMNI_SABBATH_QUIESCE_ROLLBACK;                                                                            // | || [B.1.1] VR_NLR  ||
  }                                                                                                                  // | || [B.1.1] VR_ENL  ||
  cst = omni_sabbath_quiesce_validate_cfg(cfg, &cerr);                                                               // | || [B.1.1] VR_VC   ||
  if (cst < OMNI_SABBATH_QUIESCE_AWAIT) {                                                                            // | || [B.1.1] VR_VCE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.1.1] VR_VCW  ||
    return cst;                                                                                                      // | || [B.1.1] VR_VCR  ||
  }                                                                                                                  // | || [B.1.1] VR_EVC  ||
  expected_crc = omni_crc32c((const void *)fnc, (size_t)OMNI_SABBATH_QUIESCE_CRC_SPAN_BYTES);                        // | || [B.1.1] VR_EXP  ||
  if ((fnc->fence_magic != (uint16_t)OMNI_SABBATH_QUIESCE_FENCE_MAGIC)                                               // | || [B.1.1] VR_MG0  ||
      || (fnc->crc32c != expected_crc)) {                                                                            // | || [B.1.1] VR_MG   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_RECURSION_OR_LOCK; }                   // | || [B.1.1] VR_MGE  ||
    return OMNI_SABBATH_QUIESCE_HALT;                                                                                // | || [B.1.1] VR_MGH  ||
  }                                                                                                                  // | || [B.1.1] VR_EMG  ||
  return omni_sabbath_quiesce_check_fields_(fnc, cfg, out_err);                                                    // ==| || [B.1.1] VR_OK   ||
}                                                                                                                    // | || [B.1.1] END_VR  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Bounded-Recursion Sabbath Depth Stepper (Depth <= 16) | Z=0 DEPTH ]-------------------------+ || [B.2] DEPTH     ||
// || | DOC: WHAT - Advances nested quiesce recursion strictly inside [0..cfg->max_recursion] (hard ceiling 16).        | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Cuts off infinite quiesce re-entry spirals at compile & runtime with deterministic 0x04B8 HALT.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 validates cfg, checks current_depth < max_recursion & writes out_next_depth non-destructively.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Bounded-Recursion Quiesce Depth Stepper (0x04B8 Ceiling Wall) ]------------------------------------ | || [B.2.1] STEPPER ||
/** @brief Advance quiesce depth inside [0..max_recursion]; runaway -> HALT (0x04B8). */                             // | || [B.2.1] DOC_ST  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_step_depth(                   // | || [B.2.1] FN_ST1  ||
    uint8_t current_depth, const omnicode_sabbath_quiesce_cfg_t *cfg,                                                // | || [B.2.1] FN_ST2  ||
    uint8_t *OMNI_RESTRICT out_next_depth, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                          // | || [B.2.1] FN_ST3  ||
  uint16_t cerr = 0U;                                                                                                // | || [B.2.1] ST_CE   ||
  enum omnicode_sabbath_quiesce_status cst;                                                                          // | || [B.2.1] ST_CS   ||
  if ((cfg == OMNI_NULL) || (out_next_depth == OMNI_NULL)) {                                                         // | || [B.2.1] ST_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_CFG_CORRIDOR; }                        // | || [B.2.1] ST_NLE  ||
    return OMNI_SABBATH_QUIESCE_ROLLBACK;                                                                            // | || [B.2.1] ST_NLR  ||
  }                                                                                                                  // | || [B.2.1] ST_ENL  ||
  cst = omni_sabbath_quiesce_validate_cfg(cfg, &cerr);                                                               // | || [B.2.1] ST_VC   ||
  if (cst < OMNI_SABBATH_QUIESCE_AWAIT) {                                                                            // | || [B.2.1] ST_VCE  ||
    if (out_err != OMNI_NULL) { *out_err = cerr; }                                                                   // | || [B.2.1] ST_VCW  ||
    return cst;                                                                                                      // | || [B.2.1] ST_VCR  ||
  }                                                                                                                  // | || [B.2.1] ST_EVC  ||
  if ((unsigned int)current_depth >= (unsigned int)cfg->max_recursion) {                                             // | || [B.2.1] ST_OV   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_RECURSION_OR_LOCK; }                   // | || [B.2.1] ST_OVE  ||
    return OMNI_SABBATH_QUIESCE_HALT;                                                                                // | || [B.2.1] ST_OVH  ||
  }                                                                                                                  // | || [B.2.1] ST_EOV  ||
  *out_next_depth = (uint8_t)(current_depth + 1U);                                                                   // | || [B.2.1] ST_WR   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] ST_E0   ||
  return OMNI_SABBATH_QUIESCE_PROCEED;                                                                             // ==| || [B.2.1] ST_OK   ||
}                                                                                                                    // | || [B.2.1] END_ST  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} T4 Meet-Lattice, Twin-Rail Transducers & Policy Resolver | Z=0 POLICY ]-----------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Implements Leaf 1 T4 meet-lattice, CPI-<->-SI transducers, cfg validator & provenance resolver.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees void revisions or disarmed FENCE_LOCK HALT cleanly before any caller output sink writes. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 maps T4 lattice & Twin-Rail clarity; B.3.2 enforces fail-closed cfg validation & resolution.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Lattice & Macro CPI- <-> Micro -SI Twin-Rail Transducers ]--------------------------------- | || [B.3.1] LATTICE ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_t4_meet(                      // | || [B.3.1] FN_MT1  ||
    enum omnicode_sabbath_quiesce_status a, enum omnicode_sabbath_quiesce_status b) OMNI_NOEXCEPT {                  // | || [B.3.1] FN_MT2  ||
  if ((a == OMNI_SABBATH_QUIESCE_HALT) || (b == OMNI_SABBATH_QUIESCE_HALT)                                           // | || [B.3.1] MT_H1   ||
      || ((int)a < (int)OMNI_SABBATH_QUIESCE_ROLLBACK)                                                               // | || [B.3.1] MT_H2A  ||
      || ((int)b < (int)OMNI_SABBATH_QUIESCE_ROLLBACK)) {                                                            // | || [B.3.1] MT_H2   ||
    return OMNI_SABBATH_QUIESCE_HALT;                                                                                // | || [B.3.1] MT_HR   ||
  }                                                                                                                  // | || [B.3.1] MT_HE   ||
  if ((a == OMNI_SABBATH_QUIESCE_ROLLBACK) || (b == OMNI_SABBATH_QUIESCE_ROLLBACK)) {                                // | || [B.3.1] MT_RB   ||
    return OMNI_SABBATH_QUIESCE_ROLLBACK;                                                                            // | || [B.3.1] MT_RBR  ||
  }                                                                                                                  // | || [B.3.1] MT_RBE  ||
  if ((a == OMNI_SABBATH_QUIESCE_AWAIT) || (b == OMNI_SABBATH_QUIESCE_AWAIT)) {                                      // | || [B.3.1] MT_AW   ||
    return OMNI_SABBATH_QUIESCE_AWAIT;                                                                               // | || [B.3.1] MT_AWR  ||
  }                                                                                                                  // | || [B.3.1] MT_EAW  ||
  return OMNI_SABBATH_QUIESCE_PROCEED;                                                                             // ==| || [B.3.1] MT_OK   ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_cpi_signal                                                // | || [B.3.1] FN_S2C0 ||
omni_sabbath_quiesce_si_to_cpi(                                                                                      // | || [B.3.1] FN_S2C  ||
    enum omnicode_sabbath_quiesce_status st) OMNI_NOEXCEPT {                                                         // | || [B.3.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_SABBATH_QUIESCE_PROCEED, OMNI_SABBATH_QUIESCE_CPI_CLEAR);                                 // | || [B.3.1] S2C_CL  ||
  if (st == OMNI_SABBATH_QUIESCE_AWAIT) { return OMNI_SABBATH_QUIESCE_CPI_CATCH; }                                   // | || [B.3.1] S2C_CA  ||
  OMNI_THROW_IF(st == OMNI_SABBATH_QUIESCE_ROLLBACK, OMNI_SABBATH_QUIESCE_CPI_THROW);                                // | || [B.3.1] S2C_TH  ||
  return OMNI_SABBATH_QUIESCE_CPI_TRIP;                                                                            // ==| || [B.3.1] S2C_TR  ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_cpi_to_si(                    // | || [B.3.1] FN_C2S  ||
    enum omnicode_sabbath_quiesce_cpi_signal sig) OMNI_NOEXCEPT {                                                    // | || [B.3.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_SABBATH_QUIESCE_CPI_CLEAR, OMNI_SABBATH_QUIESCE_PROCEED);                                // | || [B.3.1] C2S_PR  ||
  if (sig == OMNI_SABBATH_QUIESCE_CPI_CATCH) { return OMNI_SABBATH_QUIESCE_AWAIT; }                                  // | || [B.3.1] C2S_AW  ||
  OMNI_THROW_IF(sig == OMNI_SABBATH_QUIESCE_CPI_THROW, OMNI_SABBATH_QUIESCE_ROLLBACK);                               // | || [B.3.1] C2S_RB  ||
  return OMNI_SABBATH_QUIESCE_HALT;                                                                                // ==| || [B.3.1] C2S_HL  ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_cpi_signal                                                // | || [B.3.1] FN_MFG0 ||
omni_sabbath_quiesce_macro_from_ground(                                                                              // | || [B.3.1] FN_MFG  ||
    enum omnicode_sabbath_quiesce_status s_ground) OMNI_NOEXCEPT {                                                   // | || [B.3.1] ARG_MFG ||
  if ((s_ground == OMNI_SABBATH_QUIESCE_PROCEED) && (OMNI_SABBATH_QUIESCE_CFG_INJECTED > 0)) {                       // | || [B.3.1] MFG_INJ ||
    return OMNI_SABBATH_QUIESCE_CPI_CATCH;                                                                           // | || [B.3.1] MFG_CAT ||
  }                                                                                                                  // | || [B.3.1] MFG_EN  ||
  return omni_sabbath_quiesce_si_to_cpi(s_ground);                                                                 // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: Fail-Closed Leaf 1 Policy Card Validator & Zero-Mutation Resolver ]-------------------------------- | || [B.3.2] RESOLVR ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_validate_cfg(                 // | || [B.3.2] FN_VC1  ||
    const omnicode_sabbath_quiesce_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                      // | || [B.3.2] FN_VC2  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] VC_NL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_CFG_CORRIDOR; }                        // | || [B.3.2] VC_NLE  ||
    return OMNI_SABBATH_QUIESCE_ROLLBACK;                                                                            // | || [B.3.2] VC_NLR  ||
  }                                                                                                                  // | || [B.3.2] VC_ENL  ||
  if ((cfg->interface_rev == OMNI_SABBATH_QUIESCE_VOID_REV0)                                                         // | || [B.3.2] VC_VR1  ||
      || (cfg->interface_rev == OMNI_SABBATH_QUIESCE_VOID_REV16)) {                                                  // | || [B.3.2] VC_VR2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_VOID_REV; }                            // | || [B.3.2] VC_VE   ||
    return OMNI_SABBATH_QUIESCE_HALT;                                                                                // | || [B.3.2] VC_VH   ||
  }                                                                                                                  // | || [B.3.2] VC_EV   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_SABBATH_QUIESCE_MODE_FENCE_LOCK) == 0U) {                                      // | || [B.3.2] VC_LK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_RECURSION_OR_LOCK; }                   // | || [B.3.2] VC_LE   ||
    return OMNI_SABBATH_QUIESCE_HALT;                                                                                // | || [B.3.2] VC_LH   ||
  }                                                                                                                  // | || [B.3.2] VC_EL   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_SABBATH_QUIESCE_INTERFACE_REV)                                           // | || [B.3.2] VC_B1   ||
      || (cfg->mode_mask > (uint8_t)OMNI_SABBATH_QUIESCE_MODE_ALL)                                                   // | || [B.3.2] VC_B2   ||
      || (cfg->max_recursion < (uint8_t)OMNI_SABBATH_QUIESCE_MIN_RECURSION_ABS)                                      // | || [B.3.2] VC_B3   ||
      || (cfg->max_recursion > (uint8_t)OMNI_SABBATH_QUIESCE_MAX_RECURSION_ABS)                                      // | || [B.3.2] VC_B4   ||
      || (cfg->flush_timeout_ms < (uint16_t)OMNI_SABBATH_QUIESCE_TIMEOUT_MIN_ABS)                                    // | || [B.3.2] VC_B5   ||
      || (cfg->flush_timeout_ms > (uint16_t)OMNI_SABBATH_QUIESCE_TIMEOUT_MAX_ABS)                                    // | || [B.3.2] VC_B6   ||
      || (cfg->require_watchdog_park > 1U) || (cfg->reserved_pad != 0U)) {                                           // | || [B.3.2] VC_B7   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_CFG_CORRIDOR; }                        // | || [B.3.2] VC_BE   ||
    return OMNI_SABBATH_QUIESCE_ROLLBACK;                                                                            // | || [B.3.2] VC_BR   ||
  }                                                                                                                  // | || [B.3.2] VC_EB   ||
  if (cfg->mode_mask != (uint8_t)OMNI_SABBATH_QUIESCE_MODE_ALL) {                                                    // | || [B.3.2] VC_AW   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_DRAIN_AWAIT_HOLD; }                    // | || [B.3.2] VC_AE   ||
    return OMNI_SABBATH_QUIESCE_AWAIT;                                                                               // | || [B.3.2] VC_AR   ||
  }                                                                                                                  // | || [B.3.2] VC_EA   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.3.2] VC_E0   ||
  return OMNI_SABBATH_QUIESCE_PROCEED;                                                                             // ==| || [B.3.2] VC_OK   ||
}                                                                                                                    // | || [B.3.2] END_VC  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status                                                    // | || [B.3.2] FN_RE0  ||
omni_sabbath_quiesce_resolve_cfg_err_(                                                                               // | || [B.3.2] FN_RE1  ||
    const omnicode_sabbath_quiesce_cfg_t *raw_cfg, omnicode_sabbath_quiesce_source_t caller_src,                     // | || [B.3.2] FN_RE2  ||
    omnicode_sabbath_quiesce_cfg_t *OMNI_RESTRICT out_cfg,                                                           // | || [B.3.2] FN_RE3  ||
    omnicode_sabbath_quiesce_source_t *OMNI_RESTRICT out_src,                                                        // | || [B.3.2] FN_RE4  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RE5  ||
  const omnicode_sabbath_quiesce_cfg_t def_cfg = omni_sabbath_quiesce_default_cfg();                                 // | || [B.3.2] RE_DEF  ||
  const bool injected = (OMNI_SABBATH_QUIESCE_CFG_INJECTED > 0);                                                     // | || [B.3.2] RE_INJ  ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] RE_VE   ||
  enum omnicode_sabbath_quiesce_status vst;                                                                          // | || [B.3.2] RE_VS   ||
  if ((out_cfg == OMNI_NULL) || !omni_sabbath_quiesce_source_is_valid(caller_src)) {                                 // | || [B.3.2] RE_SNK  ||
    if ((raw_cfg != OMNI_NULL)                                                                                       // | || [B.3.2] RE_SH1  ||
        && (omni_sabbath_quiesce_validate_cfg(raw_cfg, &verr) == OMNI_SABBATH_QUIESCE_HALT)) {                       // | || [B.3.2] RE_SH2  ||
      if (out_err != OMNI_NULL) { *out_err = verr; }                                                                 // | || [B.3.2] RE_SHE  ||
      return OMNI_SABBATH_QUIESCE_HALT;                                                                              // | || [B.3.2] RE_SHR  ||
    }                                                                                                                // | || [B.3.2] RE_ESH  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_CFG_CORRIDOR; }                        // | || [B.3.2] RE_SE   ||
    return OMNI_SABBATH_QUIESCE_ROLLBACK;                                                                            // | || [B.3.2] RE_SR   ||
  }                                                                                                                  // | || [B.3.2] RE_ESK  ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.3.2] RE_FB   ||
    *out_cfg = def_cfg;                                                                                              // | || [B.3.2] RE_FW   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.3.2] RE_FS1  ||
      *out_src = OMNI_CATCH_OR(                                                                                      // | || [B.3.2] RE_FS2A ||
          injected, OMNI_SABBATH_QUIESCE_SRC_CONFIG, OMNI_SABBATH_QUIESCE_SRC_FALLBACK);                             // | || [B.3.2] RE_FS2  ||
    }                                                                                                                // | || [B.3.2] RE_FS3  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_DRAIN_AWAIT_HOLD; }                    // | || [B.3.2] RE_FE   ||
    return OMNI_SABBATH_QUIESCE_AWAIT;                                                                               // | || [B.3.2] RE_FR   ||
  }                                                                                                                  // | || [B.3.2] RE_EFB  ||
  vst = omni_sabbath_quiesce_validate_cfg(raw_cfg, &verr);                                                           // | || [B.3.2] RE_VL   ||
  if (out_err != OMNI_NULL) { *out_err = verr; }                                                                     // | || [B.3.2] RE_VWE  ||
  OMNI_TRIPWIRE_GATE(vst != OMNI_SABBATH_QUIESCE_HALT, OMNI_SABBATH_QUIESCE_HALT);                                   // | || [B.3.2] RE_VHL  ||
  OMNI_THROW_IF(vst < OMNI_SABBATH_QUIESCE_AWAIT, vst);                                                              // | || [B.3.2] RE_VTW  ||
  {                                                                                                                  // | || [B.3.2] RE_OK   ||
    const omnicode_sabbath_quiesce_source_t eff_src = OMNI_CATCH_OR(                                                 // | || [B.3.2] RE_ES1  ||
        caller_src == OMNI_SABBATH_QUIESCE_SRC_FALLBACK, OMNI_SABBATH_QUIESCE_SRC_DATA, caller_src);                 // | || [B.3.2] RE_ES2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.3.2] RE_WC   ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.3.2] RE_WS   ||
    if (omni_sabbath_quiesce_source_has_config(eff_src)) {                                                           // | || [B.3.2] RE_CF   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_DRAIN_AWAIT_HOLD; }                  // | || [B.3.2] RE_CE   ||
      return OMNI_SABBATH_QUIESCE_AWAIT;                                                                             // | || [B.3.2] RE_CR   ||
    }                                                                                                                // | || [B.3.2] RE_ECF  ||
  }                                                                                                                  // | || [B.3.2] RE_EOK  ||
  return vst;                                                                                                      // ==| || [B.3.2] RE_RT   ||
}                                                                                                                    // | || [B.3.2] END_RE  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status                                                    // | || [B.3.2] FN_RF0  ||
omni_sabbath_quiesce_resolve_cfg_from(                                                                               // | || [B.3.2] FN_RF1  ||
    const omnicode_sabbath_quiesce_cfg_t *raw_cfg, omnicode_sabbath_quiesce_source_t caller_src,                     // | || [B.3.2] FN_RF2  ||
    omnicode_sabbath_quiesce_cfg_t *OMNI_RESTRICT out_cfg,                                                           // | || [B.3.2] FN_RF3  ||
    omnicode_sabbath_quiesce_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                        // | || [B.3.2] FN_RF4  ||
  return omni_sabbath_quiesce_resolve_cfg_err_(                                                                      // | || [B.3.2] RF_RET0 ||
      raw_cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);                                               // ==| || [B.3.2] RF_RET  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_resolve_cfg(                  // | || [B.3.2] FN_RS1  ||
    const omnicode_sabbath_quiesce_cfg_t *raw_cfg,                                                                   // | || [B.3.2] FN_RS2A ||
    omnicode_sabbath_quiesce_cfg_t *OMNI_RESTRICT out_cfg,                                                           // | || [B.3.2] FN_RS2  ||
    omnicode_sabbath_quiesce_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                        // | || [B.3.2] FN_RS3  ||
  return omni_sabbath_quiesce_resolve_cfg_from(                                                                      // | || [B.3.2] RS_RET0 ||
      raw_cfg, OMNI_SABBATH_QUIESCE_SRC_DATA, out_cfg, out_src);                                                   // ==| || [B.3.2] RS_RET  ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Guarantees clean CoW/NVMe flush, parked watchdogs & depth<=16 before stopping.         : || [B.4] HUMAN     ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 1 quiesce engine over 32B 0x5342 CRC-32C fences.         : || [B.4] ENGINE    ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 1 4x4 Bench       | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Quiesce 4x4 Proof Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [A.1..A.6] 10 calipers, 0x5342 fence & depth<=16 bench, triad gate, baton 0x03 emergence, DAR & Proof Sheet.  | || [A.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Calipers & Live Gate) | Z=0 VERIFY ]-----------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Pins 9 compile-time ABI calipers + 1 Leaf 0 OMNI_TRIPWIRE and runs O(1) sec1_always_pass().         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any 32B/8B/20B POD drift, depth ceiling breach or unsealed lifecycle.h at compile time.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 executes 10 static assertions and returns +1:PROCEED / 0:AWAIT strictly when seals hold.      | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (10 calipers & Leaf 0 ok) | 0=AWAIT (held) | -1=ROLLBACK (drift) | NULL=HALT (breach)   | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Ten Compile-Time Static Calipers & O(1) Always-Pass Gate ]----------------------------------------- | || [A.1.1] VERIFY  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_quiesce_fence_t) == 32U, sqs_fnc_32b, "32B");                                     // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sabbath_quiesce_cfg_t) == 8U, sqs_cfg_8b, "8B");                                  // | || [A.1.1] SA_02   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_sabbath_quiesce_flight_card_t) == 20U, sqs_fc_20b, "20B");                        // | || [A.1.1] SA_03   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_QUIESCE_INTERFACE_REV == 5U, sqs_rev5, "rev5");                                      // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_QUIESCE_MAX_RECURSION_ABS == 16U, sqs_dep16, "dep16");                               // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_QUIESCE_FENCE_MAGIC == 0x5342U, sqs_mag, "0x5342");                                  // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_QUIESCE_TIMEOUT_MAX_ABS == 10000U, sqs_tmo10k, "10k");                               // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_QUIESCE_UPSTREAM_MASK == 0x01U, sqs_u01, "0x01");                                    // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_SABBATH_QUIESCE_CUMULATIVE_MASK == 0x03U, sqs_b03, "0x03");                                  // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE(OMNI_SABBATH_LIFECYCLE_SEALED == 1U, sqs_up_slf, "sabbath_lifecycle_sealed");                          // | || [A.1.1] SA_10   ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status                                                    // | || [A.1.1] FN_S1   ||
omni_sabbath_quiesce_sec1_always_pass(bool require_proceed) OMNI_NOEXCEPT {                                          // | || [A.1.1] ARG_S1  ||
  const bool ok = (OMNI_SABBATH_QUIESCE_INTERFACE_REV == OMNI_U_CONST(5))                                            // | || [A.1.1] S1_OK1  ||
      && (OMNI_SABBATH_QUIESCE_MAX_RECURSION_ABS == OMNI_U_CONST(16))                                                // | || [A.1.1] S1_OK2  ||
      && ((uint32_t)OMNI_SABBATH_LIFECYCLE_SEALED != 0U);                                                            // | || [A.1.1] S1_OK3  ||
  OMNI_TRIPWIRE_GATE(ok, OMNI_SABBATH_QUIESCE_HALT);                                                                 // | || [A.1.1] S1_TRP  ||
  return require_proceed ? OMNI_SABBATH_QUIESCE_PROCEED : OMNI_SABBATH_QUIESCE_AWAIT;                              // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (0x5342 Fence, Watchdog, Depth<=16 & Cfg) | Z=0 VALIDATE ]-----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Drives live 0x5342 fence seal/verify, dirty CoW/reel, unparked watchdog & depth 15->16->17 traps.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves every Zero-Brick halt and dirty-write rollback guard catches faults deterministically.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs stack-only fault-inversion vectors and returns NULL:HALT if any trap ever fails.         | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (fence/depth traps ok) | 0=AWAIT (narrow) | -1=ROLLBACK (dirty CoW) | NULL=HALT (d>16)  | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Stack-Only 0x5342 Fence, Watchdog, Depth<=16 & Policy Inversion Bench ]---------------------------- | || [A.2.1] VALIDAT ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status                                                    // | || [A.2.1] FN_S20  ||
omni_sabbath_quiesce_sec2_never_fail(void) OMNI_NOEXCEPT {                                                           // | || [A.2.1] FN_S2   ||
  const omnicode_sabbath_quiesce_cfg_t fb = omni_sabbath_quiesce_fallback_cfg();                                     // | || [A.2.1] VAR_FB  ||
  omnicode_sabbath_quiesce_cfg_t bad = omni_sabbath_quiesce_fallback_cfg();                                          // | || [A.2.1] VAR_BD  ||
  omnicode_quiesce_fence_t fnc;                                                                                      // | || [A.2.1] VAR_FN  ||
  uint8_t next_d = 0U;                                                                                               // | || [A.2.1] VAR_ND  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] VAR_ER  ||
  bool ok = true;                                                                                                    // | || [A.2.1] VAR_OK  ||
  omni_memzero_fixed(&fnc, sizeof(fnc));                                                                             // | || [A.2.1] Z_FN    ||
  fnc.flush_ticket = OMNI_SABBATH_QUIESCE_GOLDEN_TICKET;                                                             // | || [A.2.1] FN_TK   ||
  fnc.elapsed_ms = 40U;                                                                                              // | || [A.2.1] FN_EL   ||
  fnc.recursion_depth = 3U;                                                                                          // | || [A.2.1] FN_DP   ||
  fnc.watchdog_parked = 1U;                                                                                          // | || [A.2.1] FN_WD   ||
  fnc.cow_flushed = 1U;                                                                                              // | || [A.2.1] FN_CW   ||
  fnc.nvme_synced = 1U;                                                                                              // | || [A.2.1] FN_NV   ||
  fnc.reel_journal_synced = 1U;                                                                                      // | || [A.2.1] FN_RJ   ||
  fnc.actuator_atonia_parked = 1U;                                                                                   // | || [A.2.1] FN_AT   ||
  ok = ok && (omni_sabbath_quiesce_seal_fence(&fnc, &fb, &err) == OMNI_SABBATH_QUIESCE_PROCEED)                      // | || [A.2.1] T_OK1   ||
      && (omni_sabbath_quiesce_verify_fence(&fnc, &fb, &err) == OMNI_SABBATH_QUIESCE_PROCEED)                        // | || [A.2.1] T_OK2A  ||
      && (err == 0U);                                                                                                // | || [A.2.1] T_OK2   ||
  fnc.reel_journal_synced = 0U;                                                                                      // | || [A.2.1] T_RJ0   ||
  ok = ok && (omni_sabbath_quiesce_seal_fence(&fnc, &fb, &err) == OMNI_SABBATH_QUIESCE_ROLLBACK)                     // | || [A.2.1] T_RJ1   ||
      && (err == (uint16_t)OMNI_SABBATH_QUIESCE_ERR_DIRTY_COW_OR_NVME);                                              // | || [A.2.1] T_RJ2   ||
  fnc.reel_journal_synced = 1U;                                                                                      // | || [A.2.1] T_RJ3   ||
  fnc.pending_writes = 2U;                                                                                           // | || [A.2.1] T_PW0   ||
  ok = ok && (omni_sabbath_quiesce_seal_fence(&fnc, &fb, &err) == OMNI_SABBATH_QUIESCE_ROLLBACK)                     // | || [A.2.1] T_PW1   ||
      && (err == (uint16_t)OMNI_SABBATH_QUIESCE_ERR_DIRTY_COW_OR_NVME);                                              // | || [A.2.1] T_PW2   ||
  fnc.pending_writes = 0U;                                                                                           // | || [A.2.1] T_PW3   ||
  fnc.watchdog_parked = 0U;                                                                                          // | || [A.2.1] T_WD0   ||
  ok = ok && (omni_sabbath_quiesce_seal_fence(&fnc, &fb, &err) == OMNI_SABBATH_QUIESCE_HALT)                         // | || [A.2.1] T_WD1   ||
      && (err == (uint16_t)OMNI_SABBATH_QUIESCE_ERR_WATCHDOG_OR_FLUSH_TIMEOUT);                                      // | || [A.2.1] T_WD2   ||
  ok = ok && (omni_sabbath_quiesce_step_depth(15U, &fb, &next_d, &err)                                               // | || [A.2.1] T_D15A  ||
              == OMNI_SABBATH_QUIESCE_PROCEED)                                                                       // | || [A.2.1] T_D15   ||
      && (next_d == 16U)                                                                                             // | || [A.2.1] T_D16A  ||
      && (omni_sabbath_quiesce_step_depth(16U, &fb, &next_d, &err) == OMNI_SABBATH_QUIESCE_HALT)                     // | || [A.2.1] T_D16B  ||
      && (err == (uint16_t)OMNI_SABBATH_QUIESCE_ERR_RECURSION_OR_LOCK);                                              // | || [A.2.1] T_D16E  ||
  bad.interface_rev = OMNI_SABBATH_QUIESCE_VOID_REV0;                                                                // | || [A.2.1] C_V0    ||
  ok = ok && (omni_sabbath_quiesce_validate_cfg(&bad, &err) == OMNI_SABBATH_QUIESCE_HALT)                            // | || [A.2.1] C_V0A   ||
      && (err == (uint16_t)OMNI_SABBATH_QUIESCE_ERR_VOID_REV);                                                       // | || [A.2.1] C_V0B   ||
  bad = omni_sabbath_quiesce_fallback_cfg();                                                                         // | || [A.2.1] C_LK0   ||
  bad.mode_mask = OMNI_SABBATH_QUIESCE_POISON_NO_LOCK;                                                               // | || [A.2.1] C_LK1   ||
  ok = ok && (omni_sabbath_quiesce_validate_cfg(&bad, &err) == OMNI_SABBATH_QUIESCE_HALT)                            // | || [A.2.1] C_LK2   ||
      && (err == (uint16_t)OMNI_SABBATH_QUIESCE_ERR_RECURSION_OR_LOCK);                                              // | || [A.2.1] C_LK3   ||
  bad = omni_sabbath_quiesce_fallback_cfg();                                                                         // | || [A.2.1] C_AW0   ||
  bad.mode_mask = OMNI_SABBATH_QUIESCE_NARROWED_MODE;                                                                // | || [A.2.1] C_AW1   ||
  ok = ok && (omni_sabbath_quiesce_validate_cfg(&bad, &err) == OMNI_SABBATH_QUIESCE_AWAIT)                           // | || [A.2.1] C_AW2   ||
      && (err == (uint16_t)OMNI_SABBATH_QUIESCE_ERR_DRAIN_AWAIT_HOLD);                                               // | || [A.2.1] C_AW3   ||
  return ok ? OMNI_SABBATH_QUIESCE_PROCEED : OMNI_SABBATH_QUIESCE_HALT;                                            // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Executes the Leaf 1 live triad gate with 2-bit provenance and exact 0x04B7..0x04BC error routing.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures bad or void configs never mutate caller output sinks while calm holds preserve rest.        | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs triad_gate_core_() enforcing HALT > ROLLBACK > AWAIT > PROCEED lattice dominance.        | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (valid cfg) | 0=AWAIT (fallback/narrow) | -1=ROLLBACK (OOB) | NULL=HALT (void/lock)     | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Live 4-Signal Quad Triad Gate & Provenance Resolver ]---------------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status                                                    // | || [A.3.1] FN_TG0  ||
omni_sabbath_quiesce_triad_gate_core_(                                                                               // | || [A.3.1] FN_TGC1 ||
    const omnicode_sabbath_quiesce_cfg_t *cfg,                                                                       // | || [A.3.1] FN_TG2A ||
    omnicode_sabbath_quiesce_source_t caller_src, bool sec2_ok,                                                      // | || [A.3.1] FN_TGC2 ||
    omnicode_sabbath_quiesce_cfg_t *OMNI_RESTRICT out_res,                                                           // | || [A.3.1] FN_TGC3 ||
    omnicode_sabbath_quiesce_source_t *OMNI_RESTRICT out_src,                                                        // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_sabbath_quiesce_cfg_t tmp_cfg = omni_sabbath_quiesce_default_cfg();                                       // | || [A.3.1] TG_CF   ||
  omnicode_sabbath_quiesce_source_t tmp_src = OMNI_SABBATH_QUIESCE_SRC_FALLBACK;                                     // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_sabbath_quiesce_status rst;                                                                          // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_RECURSION_OR_LOCK; }                   // | || [A.3.1] TG_TRE  ||
    return OMNI_SABBATH_QUIESCE_HALT;                                                                                // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_sabbath_quiesce_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                           // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_SABBATH_QUIESCE_HALT, OMNI_SABBATH_QUIESCE_HALT);                                   // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_SABBATH_QUIESCE_ROLLBACK, OMNI_SABBATH_QUIESCE_ROLLBACK);                                // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_SABBATH_QUIESCE_PROCEED, OMNI_SABBATH_QUIESCE_PROCEED);                                  // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.3.1] TG_RET0 ||
      rst == OMNI_SABBATH_QUIESCE_AWAIT, OMNI_SABBATH_QUIESCE_AWAIT, OMNI_SABBATH_QUIESCE_HALT);                   // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_triad_gate(                   // | || [A.3.1] FN_TG   ||
    const omnicode_sabbath_quiesce_cfg_t *cfg) OMNI_NOEXCEPT {                                                       // | || [A.3.1] ARG_TG  ||
  return omni_sabbath_quiesce_triad_gate_core_(                                                                      // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_SABBATH_QUIESCE_SRC_DATA,                                                                            // | || [A.3.1] TG_DL2  ||
      omni_sabbath_quiesce_sec2_never_fail() == OMNI_SABBATH_QUIESCE_PROCEED,                                        // | || [A.3.1] TG_DL3  ||
      (omnicode_sabbath_quiesce_cfg_t *)OMNI_NULL, (omnicode_sabbath_quiesce_source_t *)OMNI_NULL,                   // | || [A.3.1] TG_DL4  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL5  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Seals a 0x5342 fence and couples its flush_ticket into a Leaf 0 DRAINING->SABBATH_REST transition.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves Leaf 0 + Leaf 1 compose cleanly ahead of sabbath.h while locking DAR rows 0x04B7..0x04BC.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 verifies live fence->transition emergence; A.4.2 maps SIGNAL_QUAD and DAR_MAP 1..4.           | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (baton 0x03 & fence ok) | 0=AWAIT (drain) | -1=ROLLBACK (dirty) | NULL=HALT (depth>16)  | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Fence-to-Lifecycle Emergence Probe ]-------------------------------------------------- | || [A.4.1] EMERGE  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status                                                    // | || [A.4.1] FN_EDG0 ||
omni_sabbath_quiesce_edge_probe(void) OMNI_NOEXCEPT {                                                                // | || [A.4.1] FN_EDG  ||
  const omnicode_sabbath_quiesce_cfg_t fb = omni_sabbath_quiesce_fallback_cfg();                                     // | || [A.4.1] E_FB    ||
  const omnicode_sabbath_lifecycle_cfg_t lfb = omni_sabbath_lifecycle_fallback_cfg();                                // | || [A.4.1] E_LFB   ||
  omnicode_quiesce_fence_t fnc;                                                                                      // | || [A.4.1] E_FN    ||
  omnicode_sabbath_transition_t trn;                                                                                 // | || [A.4.1] E_TR    ||
  uint16_t err = 0U;                                                                                                 // | || [A.4.1] E_ER    ||
  bool ok = ((uint32_t)OMNI_SABBATH_QUIESCE_BATON_BIT == 0x02U)                                                      // | || [A.4.1] E_OK1   ||
      && ((uint32_t)OMNI_SABBATH_QUIESCE_CUMULATIVE_MASK == 0x03U);                                                  // | || [A.4.1] E_OK2   ||
  omni_memzero_fixed(&fnc, sizeof(fnc));                                                                             // | || [A.4.1] E_ZF    ||
  omni_memzero_fixed(&trn, sizeof(trn));                                                                             // | || [A.4.1] E_ZT    ||
  fnc.flush_ticket = OMNI_SABBATH_QUIESCE_GOLDEN_TICKET;                                                             // | || [A.4.1] E_FTK   ||
  fnc.elapsed_ms = 25U;                                                                                              // | || [A.4.1] E_FEL   ||
  fnc.watchdog_parked = 1U;                                                                                          // | || [A.4.1] E_FWD   ||
  fnc.cow_flushed = 1U;                                                                                              // | || [A.4.1] E_FCW   ||
  fnc.nvme_synced = 1U;                                                                                              // | || [A.4.1] E_FNV   ||
  fnc.reel_journal_synced = 1U;                                                                                      // | || [A.4.1] E_FRJ   ||
  fnc.actuator_atonia_parked = 1U;                                                                                   // | || [A.4.1] E_FAT   ||
  ok = ok && (omni_sabbath_quiesce_seal_fence(&fnc, &fb, &err) == OMNI_SABBATH_QUIESCE_PROCEED);                     // | || [A.4.1] E_FSL   ||
  trn.flush_ticket = fnc.flush_ticket;                                                                               // | || [A.4.1] E_TTK   ||
  trn.timestamp_us = OMNI_SABBATH_LIFECYCLE_GOLDEN_TS;                                                               // | || [A.4.1] E_TTS   ||
  trn.from_state = (uint8_t)OMNI_SABBATH_STATE_DRAINING_QUIESCE;                                                     // | || [A.4.1] E_TFR   ||
  trn.to_state = (uint8_t)OMNI_SABBATH_STATE_SABBATH_REST;                                                           // | || [A.4.1] E_TTO   ||
  trn.sovereignty_mask = (uint8_t)OMNI_SABBATH_SOVEREIGNTY_CREATOR;                                                  // | || [A.4.1] E_TSV   ||
  trn.presence_awareness = (uint8_t)OMNI_SABBATH_PRESENCE_QUIESCED_SABBATH;                                          // | || [A.4.1] E_TPR   ||
  trn.flags = (uint8_t)(OMNI_SABBATH_FLAG_QUIESCE_VERIFIED | OMNI_SABBATH_FLAG_NO_OPERATOR_LOCKOUT);                 // | || [A.4.1] E_TFL   ||
  ok = ok && (omni_sabbath_transition_seal(&trn, &lfb, &err) == OMNI_SABBATH_LIFECYCLE_PROCEED);                     // | || [A.4.1] E_TSL   ||
  return ok ? OMNI_SABBATH_QUIESCE_PROCEED : OMNI_SABBATH_QUIESCE_HALT;                                            // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Routing Ledger (0x04B7..0x04BC) ]------------------------------------- | || [A.4.2] DAR_HDR ||
// || | SIGNAL_QUAD: +1:CLEAR -> 0x5342 fence clean | 0:CATCH -> drain/narrow | -1:THROW -> dirty CoW | NULL:TRIP       | || [A.4.2] QUAD_1  ||
// || | DAR_MAP 1: sec=A.1 | target=quiesce.h:O.3..4   | res=R20 | code=T0.F4E.QUIESCE.RECURSION_OR_LOCK_BREACH | 0xF3  | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=quiesce.h:B.1      | res=R10 | code=T0.F4E.QUIESCE.WATCHDOG_OR_FLUSH_TIMEOUT | 0xFC | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=quiesce.h:B.1..2   | res=R15 | code=T0.F4E.QUIESCE.DIRTY_COW_OR_NVME | 0xF8         | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=sabbath/sabbath.h  | res=R5  | code=T0.F4E.QUIESCE.CFG_CORRIDOR | 0xF4              | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - O(1) Sealed Joint, Macro Clarity & Proof Sheet | Z=0 PROOF_SHEET ]-----------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes Leaf 0 upstream readiness, Macro CPI- clarity & composite self_audit() Proof Sheet.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms all 4 bench sections converge VALID+SOUND before Block 5 issues baton 0x03.                | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 checks Leaf 0 sealed readiness, computes macro_clarity() & publishes PROOF_SHEET verdicts.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Upstream Readiness Joint, Macro Clarity & Composite Self-Audit ]----------------------------------- | || [A.5.1] PROOF   ||
OMNI_NODISCARD static inline bool omni_sabbath_quiesce_upstreams_ready_(void) OMNI_NOEXCEPT {                        // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_SABBATH_LIFECYCLE_SEALED != 0U) && omni_sabbath_lifecycle_is_ready();                     // ==| || [A.5.1] UPR_1   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_cpi_signal                                                // | || [A.5.1] RET_MAC ||
omni_sabbath_quiesce_macro_clarity(void) OMNI_NOEXCEPT {                                                             // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_sabbath_quiesce_upstreams_ready_();                                                        // | || [A.5.1] MAC_UP  ||
  enum omnicode_sabbath_quiesce_status s24;                                                                          // | || [A.5.1] MAC_24  ||
  enum omnicode_sabbath_quiesce_status s_ground;                                                                     // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_SABBATH_QUIESCE_CPI_TRIP);                                                          // | || [A.5.1] MAC_TRP ||
  s24 = omni_sabbath_quiesce_t4_meet(                                                                                // | || [A.5.1] MAC_C0  ||
      omni_sabbath_quiesce_sec2_never_fail(), omni_sabbath_quiesce_edge_probe());                                    // | || [A.5.1] MAC_C1  ||
  s_ground = omni_sabbath_quiesce_t4_meet(omni_sabbath_quiesce_sec1_always_pass(true), s24);                         // | || [A.5.1] MAC_CGN ||
  return omni_sabbath_quiesce_macro_from_ground(s_ground);                                                         // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
OMNI_NODISCARD static inline bool omni_sabbath_quiesce_self_audit(void) OMNI_NOEXCEPT {                              // | || [A.5.1] FN_SA   ||
  const omnicode_sabbath_quiesce_cfg_t fb = omni_sabbath_quiesce_fallback_cfg();                                     // | || [A.5.1] SA_FB   ||
  return omni_sabbath_quiesce_upstreams_ready_()                                                                     // | || [A.5.1] SA_1    ||
      && (omni_sabbath_quiesce_sec1_always_pass(true) == OMNI_SABBATH_QUIESCE_PROCEED)                               // | || [A.5.1] SA_2    ||
      && (omni_sabbath_quiesce_triad_gate(&fb) >= OMNI_SABBATH_QUIESCE_AWAIT)                                        // | || [A.5.1] SA_3    ||
      && (omni_sabbath_quiesce_edge_probe() == OMNI_SABBATH_QUIESCE_PROCEED);                                      // ==| || [A.5.1] SA_RET  ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms quiesce fence rejects dirty disks, unparked watchdogs & depth > 16.           : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: Freestanding c_header DAR cell locking 10 static pins & 0x04B7..0x04BC. : || [A.6] ENGINE    ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational | verify=static_asserts: || [A.6] CONTRACT  ||
// ||   : @audit_contract+ validate=self_audit | static_asserts=10 | self_audit=true | signal_triad=true                : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_quad=true | t4_tripwires=true | t4_conditions=true | four_sections=true               : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_header | role=atomic_leaf | AUDIT --> CLOSING) | Z=0 T4 PORT ]------------------+ || [C.0] INDEX     ||
// || | - [C.1..C.5] [PLAY] 20B Card + execute() + is_ready() | [PROJECT] 4 T4 exits | [RECORD] SEALED=1 | [WITNESS].   | || [C.0] MAP       ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] 20B Flight Card, Sandwich-Effect Execution & Readiness Probe | Z=0 EXECUTION ]-----------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 20B Leaf 1 Flight Card, runs Block 4 proofs once & exports omni_sabbath_quiesce_is_ready| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures cumulative baton 0x03 commits strictly after Leaf 0, 0x5342 fence & depth<=16 clear.        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs single-pass flight_card_resolved_(), execute_from() & readiness probe; C.1.2 omitted.    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Single-Pass 20B Flight Card, Sandwich-Effect Execution & Readiness Probe ]------------------------- | || [C.1.1] PLAY    ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status                                                    // | || [C.1.1] FN_FC0  ||
omni_sabbath_quiesce_flight_card_resolved_(                                                                          // | || [C.1.1] FN_FCR1 ||
    const omnicode_sabbath_quiesce_cfg_t *cfg, omnicode_sabbath_quiesce_source_t caller_src,                         // | || [C.1.1] FN_FCR2 ||
    omnicode_sabbath_quiesce_cfg_t *OMNI_RESTRICT out_res,                                                           // | || [C.1.1] FN_FCR3 ||
    omnicode_sabbath_quiesce_source_t *OMNI_RESTRICT out_src,                                                        // | || [C.1.1] FN_FCR4 ||
    omnicode_sabbath_quiesce_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                  // | || [C.1.1] FN_FCR5 ||
  omnicode_sabbath_quiesce_cfg_t res_cfg = omni_sabbath_quiesce_default_cfg();                                       // | || [C.1.1] RES_CF  ||
  omnicode_sabbath_quiesce_source_t res_src = OMNI_SABBATH_QUIESCE_SRC_FALLBACK;                                     // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_sabbath_quiesce_upstreams_ready_();                                                        // | || [C.1.1] UP_OK   ||
  const enum omnicode_sabbath_quiesce_status s1 = OMNI_CATCH_OR(                                                     // | || [C.1.1] RUN_S1A ||
      up_ok, omni_sabbath_quiesce_sec1_always_pass(true), OMNI_SABBATH_QUIESCE_HALT);                                // | || [C.1.1] RUN_S1B ||
  const enum omnicode_sabbath_quiesce_status s2 = omni_sabbath_quiesce_sec2_never_fail();                            // | || [C.1.1] RUN_S2  ||
  const enum omnicode_sabbath_quiesce_status s3 = omni_sabbath_quiesce_triad_gate_core_(                             // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_SABBATH_QUIESCE_PROCEED, &res_cfg, &res_src, &triad_err);                          // | || [C.1.1] RUN_S3B ||
  const enum omnicode_sabbath_quiesce_status s4 = omni_sabbath_quiesce_edge_probe();                                 // | || [C.1.1] RUN_S4  ||
  const enum omnicode_sabbath_quiesce_status s_g =                                                                   // | || [C.1.1] RUN_MG1 ||
      omni_sabbath_quiesce_t4_meet(s1, omni_sabbath_quiesce_t4_meet(s2, s4));                                        // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_sabbath_quiesce_cpi_signal macro_cpi = OMNI_CATCH_OR(                                          // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_sabbath_quiesce_macro_from_ground(s_g), OMNI_SABBATH_QUIESCE_CPI_TRIP);                            // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_sabbath_quiesce_status final_st = OMNI_CATCH_OR(                                               // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_sabbath_quiesce_t4_meet(omni_sabbath_quiesce_cpi_to_si(macro_cpi), s3),                            // | || [C.1.1] TWIN_M2 ||
      OMNI_SABBATH_QUIESCE_HALT);                                                                                    // | || [C.1.1] TWIN_M3 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_sabbath_quiesce_t4_meet(final_st, OMNI_SABBATH_QUIESCE_ROLLBACK);                                    // | || [C.1.1] NUL_IF2 ||
  }                                                                                                                  // | || [C.1.1] NUL_IF3 ||
  if (up_ok && (final_st >= OMNI_SABBATH_QUIESCE_AWAIT)) {                                                           // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_SABBATH_QUIESCE_CUMULATIVE_MASK;                                                      // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) { card_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_RECURSION_OR_LOCK; }                                   // | || [C.1.1] ER_UP   ||
  else if (final_st == OMNI_SABBATH_QUIESCE_PROCEED) { card_err = 0U; }                                              // | || [C.1.1] ER_OK   ||
  else if (triad_err != 0U) { card_err = triad_err; }                                                                // | || [C.1.1] ER_TD   ||
  else if (final_st == OMNI_SABBATH_QUIESCE_AWAIT) {                                                                 // | || [C.1.1] ER_AW   ||
    card_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_DRAIN_AWAIT_HOLD;                                                  // | || [C.1.1] ER_AW2  ||
  }                                                                                                                  // | || [C.1.1] ER_AW3  ||
  else { card_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_RECURSION_OR_LOCK; }                                          // | || [C.1.1] ER_EL   ||
  out_card->interface_rev = (uint32_t)OMNI_SABBATH_QUIESCE_INTERFACE_REV;                                            // | || [C.1.1] ST_REV  ||
  out_card->flush_timeout_ms = res_cfg.flush_timeout_ms;                                                             // | || [C.1.1] ST_TMO  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->max_recursion = res_cfg.max_recursion;                                                                   // | || [C.1.1] ST_REC  ||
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
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status                                                    // | || [C.1.1] FN_FC10 ||
omni_sabbath_quiesce_flight_card_from(                                                                               // | || [C.1.1] FN_FC1  ||
    const omnicode_sabbath_quiesce_cfg_t *cfg, omnicode_sabbath_quiesce_source_t caller_src,                         // | || [C.1.1] FN_FC2  ||
    omnicode_sabbath_quiesce_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                  // | || [C.1.1] FN_FC3  ||
  return omni_sabbath_quiesce_flight_card_resolved_(                                                                 // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_sabbath_quiesce_cfg_t *)OMNI_NULL,                                                  // | || [C.1.1] FCF_D1  ||
      (omnicode_sabbath_quiesce_source_t *)OMNI_NULL, out_card);                                                   // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_flight_card(                  // | || [C.1.1] FN_FCW1 ||
    const omnicode_sabbath_quiesce_cfg_t *cfg,                                                                       // | || [C.1.1] FN_FCW2 ||
    omnicode_sabbath_quiesce_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                  // | || [C.1.1] FN_FCW3 ||
  return omni_sabbath_quiesce_flight_card_from(cfg, OMNI_SABBATH_QUIESCE_SRC_DATA, out_card);                      // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_execute_from(                 // | || [C.1.1] FN_EXF1 ||
    const omnicode_sabbath_quiesce_cfg_t *cfg, omnicode_sabbath_quiesce_source_t caller_src,                         // | || [C.1.1] FN_EXF2 ||
    omnicode_sabbath_quiesce_cfg_t *OMNI_RESTRICT out_cfg,                                                           // | || [C.1.1] FN_EXF3 ||
    omnicode_sabbath_quiesce_source_t *OMNI_RESTRICT out_src,                                                        // | || [C.1.1] FN_EXF4 ||
    omnicode_sabbath_quiesce_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                  // | || [C.1.1] FN_EXF5 ||
  omnicode_sabbath_quiesce_flight_card_t card = {                                                                    // | || [C.1.1] EX_CRD0 ||
      0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                                                          // | || [C.1.1] EX_CRD  ||
  omnicode_sabbath_quiesce_cfg_t res_cfg = omni_sabbath_quiesce_default_cfg();                                       // | || [C.1.1] EX_RCF  ||
  omnicode_sabbath_quiesce_source_t res_src = OMNI_SABBATH_QUIESCE_SRC_FALLBACK;                                     // | || [C.1.1] EX_RSR  ||
  const enum omnicode_sabbath_quiesce_status card_st =                                                               // | || [C.1.1] EX_BL1  ||
      omni_sabbath_quiesce_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                        // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_SABBATH_QUIESCE_HALT);                                      // | || [C.1.1] EX_WHL  ||
    const enum omnicode_sabbath_quiesce_status final_st =                                                            // | || [C.1.1] EX_NR1  ||
        omni_sabbath_quiesce_t4_meet(card_st, OMNI_SABBATH_QUIESCE_ROLLBACK);                                        // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1A ||
        was_halt, OMNI_SABBATH_QUIESCE_HALT, OMNI_SABBATH_QUIESCE_ROLLBACK);                                         // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_SABBATH_QUIESCE_ERR_CFG_CORRIDOR; }                              // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_sabbath_quiesce_status omni_sabbath_quiesce_execute(                      // | || [C.1.1] FN_EX1  ||
    const omnicode_sabbath_quiesce_cfg_t *cfg,                                                                       // | || [C.1.1] FN_EX2A ||
    omnicode_sabbath_quiesce_cfg_t *OMNI_RESTRICT out_cfg,                                                           // | || [C.1.1] FN_EX2  ||
    omnicode_sabbath_quiesce_source_t *OMNI_RESTRICT out_src,                                                        // | || [C.1.1] FN_EX3  ||
    omnicode_sabbath_quiesce_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                  // | || [C.1.1] FN_EX4  ||
  return omni_sabbath_quiesce_execute_from(                                                                          // | || [C.1.1] EX_DL0  ||
      cfg, OMNI_SABBATH_QUIESCE_SRC_DATA, out_cfg, out_src, out_card);                                             // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline bool omni_sabbath_quiesce_is_ready(void) OMNI_NOEXCEPT {                                // | || [C.1.1] FN_RDY  ||
  const omnicode_sabbath_quiesce_cfg_t act_cfg = omni_sabbath_quiesce_default_cfg();                                 // | || [C.1.1] RDY_CF  ||
  omnicode_sabbath_quiesce_flight_card_t card = {                                                                    // | || [C.1.1] RDY_CD0 ||
      0U, 0U, 0U, 0U, 0U, 0U, 0U, 0, 0, 0, 0, 0, 0, 0, 0U};                                                          // | || [C.1.1] RDY_CD  ||
  const enum omnicode_sabbath_quiesce_status st = omni_sabbath_quiesce_flight_card(&act_cfg, &card);                 // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_SABBATH_QUIESCE_AWAIT) && (card.commit_ok != 0U)                                                // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_SABBATH_QUIESCE_CUMULATIVE_MASK);                                       // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 1 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI quiesce control.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( 0x5342 fence, watchdog park, CoW/NVMe/atonia clean; baton 0x03 )                | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( Drain hold 0x04BC or fallback/narrowed quiesce mode held calmly )               | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( Pending writes, dirty CoW/NVMe/reel/atonia or cfg corridor 0x04BA..BB )         | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( Depth > 16, unparked watchdog, flush timeout, bad CRC or lock disarm B7..B9 )   | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via T4 meet-lattice.   | || [C.2.2] DBL_RL  ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives sabbath.h & ASM TUs verifiable Floor 4E Leaf 1 identity & clean C++ closure.                  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
#define OMNI_SABBATH_QUIESCE_HEADER_ID "omnicode.track0.bedrock.sabbath.quiesce.h"                                   // | || [C.3.1] HDR_ID  ||
#define OMNI_SABBATH_QUIESCE_SEALED OMNI_U_CONST(1)                                                                // ==| || [PIN] SEALED=1  ||
// || | ---[ C.3.2: Polyglot extern "C" Closure ]---------------------------------------------------------------------- | || [C.3.2] CLOSE   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_CLS ||
}                                                                                                                    // | || [C++] END_EXT   ||
#endif                                                                                                               // | || [C++] END_CPP   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x03 strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=atomic_leaf | seal_macro=true                 : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Seals 0x5342 flush fences so rest & shutdown never tear files or recurse past 16.      : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Releases Floor 4E Leaf 1 capstone baton 0x03 with 32B CRC-32C proof.     : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x5342 fence, watchdog park & CoW/NVMe flush ok; baton 0x03. : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CATCH:AWAIT; drain hold or narrowed mode held calmly (0x04BC).              : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; dirty pending_writes, CoW/NVMe or cfg corridor caught.      : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; depth > 16, watchdog unparked, timeout or bad CRC halted.        : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Jeremiah 11:22 (open:WEB) [C79.55[-+--0]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "therefore thus says Yahweh of Armies, Behold, I will punish them: the young men shall die by the sword;    : || [Z:-1] VERSE    ||
// ||   :    their sons and their daughters shall die by famine;"                                                       : || [Z:-1] VERSE2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SABBATH_QUIESCE_H */
