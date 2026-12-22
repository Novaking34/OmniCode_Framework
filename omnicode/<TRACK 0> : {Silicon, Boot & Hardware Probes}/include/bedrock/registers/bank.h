// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 3 Leaf 1 RegBank Storage  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 208B/256B storage, seams & invariants.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 3 Leaf 1 brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/registers/bank.h                   | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.registers.bank.h                                                         | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 3 Leaf 1 (208B RegBank, 256B AlignedRegBank, Opt4 & Multi-Lane R/W)      | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_registers_leaf_1                                                         | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-28                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (`omnicode_regbank_t` 208B / `omnicode_aligned_regbank_t` 256B)     | || [M.4] SYSTEM    ||
// || | @role          Own 208B/256B RegBank PODs, Nospec R/W, Priv+Opt4 Guards, Sub-Word/Pair128/DR32 & 8B/20B Cards   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 3 Leaf 1 Register Bank Storage)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) nospec 26-slot R/W inside 208B/256B (64B-aligned SMP); O(26) volatile scrub; 9984 6T SRAM   | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_pod | asm_safe                                                      | || [EXT] FORMAT    ||
// || | @width_ladder  4b/8b/16b/32b Zero-Upper/Merge | 64b Word64 | 128b Pair | DualRail32 | 208B Raw / 256B Aligned   | || [EXT] LADDER    ||
// || | @envelope      208B raw (0/104/168) | 256B align(64) | 224/256B strides | MODE=0x08..0x0F | BATON=0x02/0x03     | || [EXT] ENVELOPE  ||
// || | @tags          domain:registers subsystem:bank subsystems:3 class:c_header floor:3 leaf:1                       | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: registers/types.h (0x01) | out: registers/{table,registers}.h, bedrock/registers/bank.rs     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Exact 208B RegBank (0/104/168) & 256B 64B-aligned wrapper; zero libc & zero scan/ dependency. | || [M.6] INVAR 2   ||
// || |                3. Z0 reads 0 & drops writes; guest -1..-13 RO lock; Opt4 -8 cap48/-7 bus & atomic pair128 R/W.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Micah 7:2                                                                                      : || [Z:-1] KJV (0)  ||
// ||   :   "The good man is perished out of the earth: and there is none upright among men: they all lie in wait for"  : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web John 3:29                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "He who has the bride is the bridegroom; but the friend of the bridegroom, who stands and hears him,"       : || [Z:-1] LIGHT    ||
// ||   : @principle     Pack 26 backed register slots into exact 208B silicon storage while keeping Z0 clean zero      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:6e35b63d45b2cffbe8e31900:bab20234c828a78a96683f3c59d3c93e35d749c849cc9ad3      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Provides the 208-byte register pocket cabinet (and its 256-byte cache-isolated SMP   : || [M.8] HUMAN     ||
// ||   :     twin) with clean slot-0 discard, guest CSR locks, sub-word/128-bit/DualRail views, and volatile wipes.    : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 3 Leaf 1 owning omnicode_regbank_t, aligned 256B POD,    : || [M.8] ENGINE    ||
// ||   :     nospec R/W, Option 4 -8/-7 guards, atomic pair128/DualRail32 ops & 8B/20B Twin-Rail Cards over types.h.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 208B/256B storage pins, Option 4 -8/-7 guards, W^X & V2 seal locked; yielding X -> Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 208B/256B RegBank & 8B/20B PODs   | [Z:+1] THRESH  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & RegBank Storage Map (class=c_header | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header : Freestanding Floor 3 Leaf 1 RegBank storage header (ASM + C99..C23 + C++11..23).          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] Header Once-Guard     : Doxygen @file brief & OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H lock.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] Leaf 0 & ABI Firewall : Mounts registers/types.h (0x01) + !__ASSEMBLER__ extern "C" fence.     | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] ASM-Safe & POD Pins   : 208B/256B geometry, 4 modes, 0x02/0x03 baton & named probe vectors.    | || [O.0] ITEM_3    ||
// || | - [O.4]    Config Seam, Clamps & PODs  : 3 clamped valves, 208B RegBank, 256B AlignedRegBank & 8B/20B Cards.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Posture : Everyday/Systems model & @intake_posture yielding across OPENING->BODY.| || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Header Documentation & Idempotent Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Locks OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H once-guard before mounting registers/types.h.        | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees idempotent inclusion under registers.h staged passes (0x00 -> 0x01 -> 0x03 -> 0x07).     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Defines once-guard macro to 1 with single-line Doxygen @file brief cleanly before O.2.              | || [O.1] DOC_HOW   ||
/** @file bank.h Track 0 Floor 3 Leaf 1 208B RegBank, 256B AlignedRegBank, Opt4 & Multi-Lane R/W. */                 // | || [O.1] DOC_FILE  ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H                                                                     // | || [O.1] ONCE_IF   ||
/** @brief Header once-guard latch preventing duplicate Track 0 Floor 3 Leaf 1 mounting. */                          // | || [O.1] DOC_ONCE  ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H 1                                                                   // | || [PIN] ONCE_GRD  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 3 Leaf 0 Dependency & Extern-C Polyglot Firewall | Z=0 FIREWALL ]--------------------------------+ || [REQ] O.2 FENCE ||
// || | DOC: WHAT - Mounts Floor 3 Leaf 0 registers/types.h (0x01) and opens !__ASSEMBLER__ extern "C" linkage.         | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Floor 3 Leaf 1 isolated above types.h with zero chassis/, scan/, readers/, or libc coupling.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes bedrock/registers/types.h first, then opens C++ extern "C" fence closed cleanly in C.3.    | || [O.2] DOC_HOW   ||
#include "bedrock/registers/types.h"                                                                                 // | || [O.2] TYPES_H   ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.2] INTEGR_H  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                         // | || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: ASM-Safe Storage Pins, 4-Lane Modes, Leaf 1 Baton & Named Probe Vectors | Z=0 AXIOMS ]-----------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, 208B/256B strides, 4 modes, 0x02/0x03 baton & all named test/canary vectors.            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero bare numeric literals reach Block 3 or Block 4; GAS & C/C++ share one single source of truth.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 exports ASM-safe macros; O.3.2 mirrors hoverable axioms & typed 64-bit/32-bit probes.         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Storage Geometry, 4-Lane Modes, Uniform 4-Macro Baton & POD Size Pins ]------------------- | || [O.3.1] ASM_PIN ||
/** @brief Canonical Track 0 Floor 3 Leaf 1 Register Bank ABI revision (Rev 5). */                                   // | || [O.3.1] DOC_REV ||
#define OMNI_REG_BANK_INTERFACE_REV OMNI_U_CONST(5)                                                                // ==| || [PIN] REV=5     ||
/** @brief Word byte stride separating consecutive stored RegBank slots (8 bytes). */                                // | || [O.3.1] DOC_STR ||
#define OMNI_REG_BANK_WORD_STRIDE OMNI_REG_WORD_BYTES                                                                // | || [PIN] STRIDE=8  ||
/** @brief Stored RegBank span in bytes matching OMNI_REGBANK_SIZE_BYTES (208 bytes). */                             // | || [O.3.1] DOC_SPN ||
#define OMNI_REG_BANK_BYTE_SPAN OMNI_REGBANK_SIZE_BYTES                                                            // ==| || [PIN] SPAN=208  ||
/** @brief Pure integer alignment literal (64) legal in C99 aligned, C11 _Alignas & C23/C++. */                      // | || [O.3.1] DOC_A64 ||
#define OMNI_REG_BANK_ALIGN64 64                                                                                     // | || [PIN] ALIGN=64  ||
/** @brief Cache-isolated AlignedRegBank span in bytes (4 * 64B = 256 bytes). */                                     // | || [O.3.1] DOC_A25 ||
#define OMNI_REG_BANK_ALIGNED_BYTES OMNI_REG_BANK_STRIDE_IDEAL_BYTES                                               // ==| || [PIN] ALN=256B  ||
/** @brief Mode lane bit 0: 208B/256B nospec storage R/W and volatile scrub active (0x01). */                        // | || [O.3.1] DOC_M0  ||
#define OMNI_REG_BANK_MODE_STORAGE OMNI_U_CONST(0x01)                                                                // | || [PIN] MODE_STG  ||
/** @brief Mode lane bit 1: guest CSR RO lock & Option 4 @-8 cap48 / @-7 bus guards (0x02). */                       // | || [O.3.1] DOC_M1  ||
#define OMNI_REG_BANK_MODE_PRIV_OPT4 OMNI_U_CONST(0x02)                                                              // | || [PIN] MODE_PRV  ||
/** @brief Mode lane bit 2: 4..64b sub-word, atomic 128b pair & DualRail32 views active (0x04). */                   // | || [O.3.1] DOC_M2  ||
#define OMNI_REG_BANK_MODE_SUBWORD_PAIR OMNI_U_CONST(0x04)                                                           // | || [PIN] MODE_SWP  ||
/** @brief Mode lane bit 3: mandatory Z0 zero-sink read-0 / drop-write lock (0x08). */                               // | || [O.3.1] DOC_M3  ||
#define OMNI_REG_BANK_MODE_Z0_LOCK OMNI_U_CONST(0x08)                                                              // ==| || [PIN] Z0_LOCK   ||
/** @brief Full 4-lane Floor 3 Leaf 1 Register Bank mode mask (0x0F). */                                             // | || [O.3.1] DOC_MAL ||
#define OMNI_REG_BANK_MODE_ALL OMNI_U_CONST(0x0F)                                                                    // | || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_REG_BANK_MODE_ALL (4). */                                        // | || [O.3.1] DOC_MCT ||
#define OMNI_REG_BANK_MODE_COUNT OMNI_U_CONST(4)                                                                     // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 3 Leaf 0 types.h baton mask (0x01). */                                            // | || [O.3.1] DOC_UP0 ||
#define OMNI_REG_BANK_UPSTREAM_TYPES_MASK OMNI_REG_TYPES_BATON_MASK                                                  // | || [PIN] UP_TYP_01 ||
/** @brief Floor 3 Leaf 1 own DAG bit (0x02 = bank.h). */                                                            // | || [O.3.1] DOC_LBT ||
#define OMNI_REG_BANK_LEAF_BIT OMNI_U_CONST(0x02)                                                                    // | || [PIN] LEAF_02   ||
/** @brief Floor 3 Leaf 1 baton bit handed forward to table.h & registers.h (0x02). */                               // | || [O.3.1] DOC_BTB ||
#define OMNI_REG_BANK_BATON_BIT OMNI_REG_BANK_LEAF_BIT                                                             // ==| || [PIN] BATON_02  ||
/** @brief Cumulative Floor 3 mask through Leaf 1 (types | bank = 0x03). */                                          // | || [O.3.1] DOC_CMK ||
#define OMNI_REG_BANK_CUMULATIVE_MASK (OMNI_REG_TYPES_BATON_MASK | OMNI_REG_BANK_LEAF_BIT)                           // | || [PIN] CUMUL_03  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x03). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_REG_BANK_BATON_MASK OMNI_REG_BANK_CUMULATIVE_MASK                                                     // ==| || [PIN] BMASK_03  ||
/** @brief Exact ABI byte size of Leaf 1 omnicode_reg_bank_cfg_t POD (8 B). */                                       // | || [O.3.1] DOC_CFB ||
#define OMNI_REG_BANK_CFG_BYTES OMNI_U_CONST(8)                                                                      // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Leaf 1 omnicode_reg_bank_flight_card_t POD (20 B). */                              // | || [O.3.1] DOC_FCB ||
#define OMNI_REG_BANK_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                             // | || [PIN] FC_20B    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, Indexing Bases & Named Probe Sentinels (!__ASSEMBLER__) ]----------------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 3 Leaf 1 storage axioms for IDE tooling. */                      // | || [O.3.2] DOC_AX  ||
enum omnicode_reg_bank_axioms {                                                                                      // | || [O.3.2] EN_AX   ||
  OMNI_REG_BANK_AXIOM_REV = 5,          /**< Immutable Rev 5 Leaf 1 ABI version pin. */                              // | || [AX] REV=5      ||
  OMNI_REG_BANK_AXIOM_RAW_BYTES = 208,  /**< Packed 26x8B omnicode_regbank_t span in bytes. */                       // | || [AX] RAW=208    ||
  OMNI_REG_BANK_AXIOM_ALN_BYTES = 256,  /**< 64B-aligned omnicode_aligned_regbank_t span. */                         // | || [AX] ALN=256    ||
  OMNI_REG_BANK_AXIOM_ALIGN64 = 64,     /**< Ideal SMP cacheline alignment boundary (64 B). */                       // | || [AX] ALIGN=64   ||
  OMNI_REG_BANK_AXIOM_PAD_BYTES = 48,   /**< Explicit tail padding bytes (208 + 48 = 256). */                        // | || [AX] PAD=48     ||
  OMNI_REG_BANK_AXIOM_SRAM_6T = 9984,   /**< 6T SRAM transistors per 208B RegBank (208*8*6). */                      // | || [AX] SRAM=9984  ||
  OMNI_REG_BANK_AXIOM_CFG_BYTES = 8,    /**< Fixed 8-byte Leaf 1 policy POD size. */                                 // | || [AX] CFG=8      ||
  OMNI_REG_BANK_AXIOM_FC_BYTES = 20,    /**< Fixed 20-byte Leaf 1 Flight Card POD size. */                           // | || [AX] FC=20      ||
  OMNI_REG_BANK_AXIOM_LEAF_BIT = 0x02,  /**< Floor 3 Leaf 1 DAG bit (bank.h). */                                     // | || [AX] LEAF=0X02  ||
  OMNI_REG_BANK_AXIOM_BATON = 0x03      /**< Cumulative Floor 3 baton (types | bank = 0x03). */                      // | || [AX] BATON=0X03 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Signed index origin for exec[0..12] array mapping (+1 -> index 0). */                                     // | || [O.3.2] DOC_EXB ||
#define OMNI_REG_BANK_EXEC_BASE 1                                                                                    // | || [PIN] EXEC_BS=1 ||
/** @brief Negated index origin for csr[0..7] array mapping (-1 -> index 0). */                                      // | || [O.3.2] DOC_CSB ||
#define OMNI_REG_BANK_CSR_BASE 1                                                                                     // | || [PIN] CSR_BS=1  ||
/** @brief Negated index origin for ext[0..4] array mapping (-9 -> index 0). */                                      // | || [O.3.2] DOC_ETB ||
#define OMNI_REG_BANK_EXT_BASE 9                                                                                     // | || [PIN] EXT_BS=9  ||
/** @brief Bit shift separating low 32b pos and high 32b neg inside DualRail32 64b slot (32). */                     // | || [O.3.2] DOC_DSH ||
#define OMNI_REG_BANK_DR32_SHIFT OMNI_U_CONST(32)                                                                    // | || [PIN] DR32_SH32 ||
/** @brief Low 32-bit lane mask for DualRail32 pos/neg packing into 64-bit register slots. */                        // | || [O.3.2] DOC_DLM ||
#define OMNI_REG_BANK_DR32_LO_MASK ((uint64_t)0xFFFFFFFFULL)                                                         // | || [PIN] DR32_MASK ||
/** @brief Alignment mask checking 64-byte power-of-two divisibility (63 = 0x3F). */                                 // | || [O.3.2] DOC_A6M ||
#define OMNI_REG_BANK_ALIGN64_MASK OMNI_U_CONST(63)                                                                  // | || [PIN] ALN_MSK63 ||
/** @brief Count of canonical RegBank cacheline tiers (32B, 64B, 128B = 3). */                                       // | || [O.3.2] DOC_CLT ||
#define OMNI_REG_BANK_CACHELINE_TIERS OMNI_U_CONST(3)                                                                // | || [PIN] CL_TIER=3 ||
/** @brief Cacheline LUT slot index for 128B wide tier (2). */                                                       // | || [O.3.2] DOC_CS2 ||
#define OMNI_REG_BANK_CACHELINE_SLOT_MAX OMNI_U_CONST(2)                                                             // | || [PIN] CL_SLT2   ||
/** @brief Void 8-bit poison sentinel (0xFF) tripping NULL:HALT in validation probes. */                             // | || [O.3.2] DOC_V8  ||
#define OMNI_REG_BANK_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                          // | || [PIN] VOID_U8   ||
/** @brief Void 32-bit revision poison sentinel (0xFFFFFFFF) tripping NULL:HALT. */                                  // | || [O.3.2] DOC_V32 ||
#define OMNI_REG_BANK_VOID_REV32 ((uint32_t)0xFFFFFFFFUL)                                                            // | || [PIN] VOID_U32  ||
/** @brief Stale Rev 4 version probe verifying -1:ROLLBACK on revision skew. */                                      // | || [O.3.2] DOC_ST4 ||
#define OMNI_REG_BANK_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                         // | || [PIN] STALE_R4  ||
/** @brief Disarmed Z0_LOCK mode mask (0x07) proving fail-closed -2:HALT. */                                         // | || [O.3.2] DOC_BNL ||
#define OMNI_REG_BANK_POISON_NO_Z0_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                // | || [PIN] NO_Z0_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits. */                                      // | || [O.3.2] DOC_BMH ||
#define OMNI_REG_BANK_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                 // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = STORAGE|PRIV_OPT4|Z0_LOCK) yielding 0:AWAIT. */                          // | || [O.3.2] DOC_NRW ||
#define OMNI_REG_BANK_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                    // | || [PIN] NRW_0B    ||
/** @brief Invalid boolean flag probe (2) proving -1:ROLLBACK on non-binary flags. */                                // | || [O.3.2] DOC_BFL ||
#define OMNI_REG_BANK_BAD_BOOL_FLAG ((uint8_t)OMNI_U_CONST(2))                                                       // | || [PIN] BAD_BL2   ||
/** @brief Invalid non-pow2 cacheline probe (48 B) verifying stride/count return 0. */                               // | || [O.3.2] DOC_C48 ||
#define OMNI_REG_BANK_BAD_CL48 ((uint16_t)OMNI_U_CONST(48))                                                          // | || [PIN] BAD_CL48  ||
/** @brief Invalid non-pow2 cacheline probe (96 B) verifying aligned_stride returns 0. */                            // | || [O.3.2] DOC_C96 ||
#define OMNI_REG_BANK_BAD_CL96 ((uint16_t)OMNI_U_CONST(96))                                                          // | || [PIN] BAD_CL96  ||
/** @brief Probe payload for Z0 silent discard verification (0xCAFE). */                                             // | || [O.3.2] DOC_PZ0 ||
#define OMNI_REG_BANK_PROBE_Z0_VAL ((uint64_t)0xCAFEULL)                                                             // | || [PIN] PRB_Z0    ||
/** @brief Probe payload for @it (+4) execution slot round-trip verification (42). */                                // | || [O.3.2] DOC_PIT ||
#define OMNI_REG_BANK_PROBE_IT_VAL ((uint64_t)42ULL)                                                                 // | || [PIN] PRB_IT    ||
/** @brief Probe payload for @yourself/@clock (-6) CSR slot round-trip verification (0x1234). */                     // | || [O.3.2] DOC_PCS ||
#define OMNI_REG_BANK_PROBE_CSR_VAL ((uint64_t)0x1234ULL)                                                            // | || [PIN] PRB_CSR   ||
/** @brief Probe payload for @us/@power (-13) ext slot round-trip verification (0xBEEF). */                          // | || [O.3.2] DOC_PEX ||
#define OMNI_REG_BANK_PROBE_EXT_VAL ((uint64_t)0xBEEFULL)                                                            // | || [PIN] PRB_EXT   ||
/** @brief Probe payload for AlignedRegBank @this (+1) round-trip verification (77). */                              // | || [O.3.2] DOC_PAL ||
#define OMNI_REG_BANK_PROBE_ALN_VAL ((uint64_t)77ULL)                                                                // | || [PIN] PRB_ALN   ||
/** @brief Probe low 64-bit word for paired 128-bit adjacent-slot round-trip checks. */                              // | || [O.3.2] DOC_PPL ||
#define OMNI_REG_BANK_PROBE_PAIR_LO ((uint64_t)0x1122334455667788ULL)                                                // | || [PIN] PRB_P12L  ||
/** @brief Probe high 64-bit word for paired 128-bit adjacent-slot round-trip checks. */                             // | || [O.3.2] DOC_PPH ||
#define OMNI_REG_BANK_PROBE_PAIR_HI ((uint64_t)0x99AABBCCDDEEFF00ULL)                                                // | || [PIN] PRB_P12H  ||
/** @brief Clean DualRail32 pos bitmask disjoint from NEG probe for 64b register round-trip. */                      // | || [O.3.2] DOC_DP  ||
#define OMNI_REG_BANK_PROBE_DR32_POS ((uint32_t)0x00010005UL)                                                        // | || [PIN] DR32_POS  ||
/** @brief Clean DualRail32 neg bitmask disjoint from POS probe for 64b register round-trip. */                      // | || [O.3.2] DOC_DN  ||
#define OMNI_REG_BANK_PROBE_DR32_NEG ((uint32_t)0x00020008UL)                                                        // | || [PIN] DR32_NEG  ||
/** @brief Dirty DualRail32 mask sharing bit 0 with POS (11=NULL contradiction probe). */                            // | || [O.3.2] DOC_DD  ||
#define OMNI_REG_BANK_PROBE_DR32_DIRTY ((uint32_t)0x00010001UL)                                                      // | || [PIN] DR32_DRT  ||
/** @brief Canary sentinel tag (0xC0DEC0DEUL) proving zero mutation on faulted cfg sinks. */                         // | || [O.3.2] DOC_CNY ||
#define OMNI_REG_BANK_CANARY_TAG ((uint32_t)0xC0DEC0DEUL)                                                            // | || [PIN] CANARY    ||
/** @brief Canary 64-bit sentinel word proving zero mutation on faulted read outputs. */                             // | || [O.3.2] DOC_C64 ||
#define OMNI_REG_BANK_CANARY_U64 ((uint64_t)0xC0DEC0DE5A5AA5A5ULL)                                                   // | || [PIN] CANARY64  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamped Bank Policy Valves, 208B/256B RegBank & 8B/20B PODs | Z=0 FALLBACK ]--------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps 3 bank valves & defines 208B/256B RegBank + 8B/20B Twin-Rail PODs.            | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact 208B C/Rust RegBank ABI while elevating 256B 64B-aligned SMP & Option 4 guards.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps valves; O.4.3 defines structs, enums & default/fallback PODs.     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 1 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_REG_BANK_HAS_GEN_CONFIG 1                                                                               // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_REG_BANK_HAS_GEN_CONFIG                                                                                 // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_REG_BANK_HAS_GEN_CONFIG 0                                                                               // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if (OMNI_REG_BANK_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                          // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_REG_BANK_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_REG_BANK_DEF_MODE_MASK) || defined(OMNI_REG_BANK_ENFORCE_BUS_ALIGN)                               // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or ENFORCE_BUS_ALIGN set. */                             // | || [O.4.1] DOC_IN2 ||
#define OMNI_REG_BANK_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_REG_BANK_SCRUB_ON_RESET) || (OMNI_REG_TYPES_CFG_INJECTED > 0)                                     // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D SCRUB_ON_RESET or inherited Leaf 0 override set. */                    // | || [O.4.1] DOC_IN3 ||
#define OMNI_REG_BANK_CFG_INJECTED 1                                                                                 // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 register bank fallback applies. */                     // | || [O.4.1] DOC_IN0 ||
#define OMNI_REG_BANK_CFG_INJECTED 0                                                                                 // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Register Bank Policy Valves & Immutable O.3 Axiom Clamps ]----------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_REG_BANK_DEF_MODE_MASK                                                                                  // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 1 mode mask (default 0x0F; bit 3 Z0_LOCK mandatory). */                          // | || [O.4.2] DOC_MOD ||
#define OMNI_REG_BANK_DEF_MODE_MASK OMNI_REG_BANK_MODE_ALL                                                           // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_REG_BANK_DEF_MODE_MASK */                                                                             // | || [O.4.2] END_MOD ||
#ifndef OMNI_REG_BANK_ENFORCE_BUS_ALIGN                                                                              // | || [O.4.2] IF_BUS  ||
/** @brief Enforce Option 4 @-7 them/bus 8B alignment & non-void check on writes (default 1). */                     // | || [O.4.2] DOC_BUS ||
#define OMNI_REG_BANK_ENFORCE_BUS_ALIGN OMNI_U_CONST(1)                                                              // | || [DFLT] BUS=1    ||
#endif /* OMNI_REG_BANK_ENFORCE_BUS_ALIGN */                                                                         // | || [O.4.2] END_BUS ||
#ifndef OMNI_REG_BANK_SCRUB_ON_RESET                                                                                 // | || [O.4.2] IF_SCR  ||
/** @brief Use volatile omni_memzero_fixed on omni_regbank_reset (default 1, clamped [0..1]). */                     // | || [O.4.2] DOC_SCR ||
#define OMNI_REG_BANK_SCRUB_ON_RESET OMNI_U_CONST(1)                                                                 // | || [DFLT] SCR=1    ||
#endif /* OMNI_REG_BANK_SCRUB_ON_RESET */                                                                            // | || [O.4.2] END_SCR ||
#if (((OMNI_REG_BANK_DEF_MODE_MASK) & OMNI_REG_BANK_MODE_Z0_LOCK) == OMNI_U_CONST(0))                                // | || [O.4.2] CLM_Z0  ||
#error "O.4 OMNI_REG_BANK_DEF_MODE_MASK must keep bit 3 (0x08 Z0_LOCK) armed"                                        // | || [O.4.2] ERR_Z0  ||
#endif                                                                                                               // | || [O.4.2] END_CZ0 ||
#if ((OMNI_REG_BANK_DEF_MODE_MASK) > OMNI_REG_BANK_MODE_ALL)                                                         // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_REG_BANK_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                           // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_REG_BANK_ENFORCE_BUS_ALIGN) > OMNI_U_CONST(1))                                                            // | || [O.4.2] CLM_BUS ||
#error "O.4 OMNI_REG_BANK_ENFORCE_BUS_ALIGN must lie in [0..1]"                                                      // | || [O.4.2] ERR_BUS ||
#endif                                                                                                               // | || [O.4.2] END_CBS ||
#if ((OMNI_REG_BANK_SCRUB_ON_RESET) > OMNI_U_CONST(1))                                                               // | || [O.4.2] CLM_SCR ||
#error "O.4 OMNI_REG_BANK_SCRUB_ON_RESET must lie in [0..1]"                                                         // | || [O.4.2] ERR_SCR ||
#endif                                                                                                               // | || [O.4.2] END_CSC ||
#if (OMNI_REG_ENFORCE_CAP48_ZERO > 0) && (OMNI_REG_BANK_ENFORCE_BUS_ALIGN > 0)                                       // | || [O.4.2] OPT4_IF ||
/** @brief Composite default Option 4 guard valve (1 when both cap48 and bus-align are active). */                   // | || [O.4.2] DOC_O41 ||
#define OMNI_REG_BANK_OPT4_DEFAULT OMNI_U_CONST(1)                                                                   // | || [DFLT] OPT4=1   ||
#else                                                                                                                // | || [O.4.2] OPT4_EL ||
/** @brief Composite default Option 4 guard valve (0 when either cap48 or bus-align is relaxed). */                  // | || [O.4.2] DOC_O40 ||
#define OMNI_REG_BANK_OPT4_DEFAULT OMNI_U_CONST(0)                                                                   // | || [DFLT] OPT4=0   ||
#endif                                                                                                               // | || [O.4.2] OPT4_EN ||
// || | ---[ O.4.3: 208B RegBank, 256B AlignedRegBank & 8B/20B Twin-Rail Flight Card PODs (!__ASSEMBLER__) ]----------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Packed 208B C/Rust ABI snapshot storing all 26 non-zero register slots (0/104/168). */                    // | || [O.4.3] DOC_BNK ||
struct omnicode_regbank {                                                                                            // | || [O.4.3] ST_BANK ||
  uint64_t exec[OMNI_REG_EXEC_COUNT]; /**< Positive execution/pronoun slots +1..+13 (104 B). */                      // | || [O.4.3] BK_EXEC ||
  uint64_t csr[OMNI_REG_CSR_COUNT];   /**< Negative silicon CSR slots -1..-8 (64 B). */                              // | || [O.4.3] BK_CSR  ||
  uint64_t ext[OMNI_REG_EXT_COUNT];   /**< Negative reserved extension lanes -9..-13 (40 B). */                      // | || [O.4.3] BK_EXT  ||
};                                                                                                                   // | || [O.4.3] BK_END  ||
typedef struct omnicode_regbank omnicode_regbank_t;                                                                // ==| || [O.4.3] TD_BANK ||
/** @brief Cache-isolated 256-byte (4 * 64B) SMP wrapper matching Rust AlignedRegBank 1:1. */                        // | || [O.4.3] DOC_ABK ||
struct omnicode_aligned_regbank {                                                                                    // | || [O.4.3] ST_ABK  ||
  OMNI_ALIGNAS(OMNI_REG_BANK_ALIGN64) omnicode_regbank_t bank; /**< Inner 208B RegBank @ off 0. */                   // | || [O.4.3] ABK_BNK ||
  uint8_t pad[OMNI_REG_BANK_PAD_IDEAL_BYTES];                  /**< Explicit 48B tail pad (256B). */                 // | || [O.4.3] ABK_PAD ||
};                                                                                                                   // | || [O.4.3] ABK_END ||
typedef struct omnicode_aligned_regbank omnicode_aligned_regbank_t;                                                // ==| || [O.4.3] TD_ABK  ||
/** @brief 2-bit orthogonal provenance tag (00=FALLBACK, 01=CONFIG, 10=DATA, 11=CONFIG_DATA). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_reg_bank_source OMNI_ENUM_U32 {                                                                // | || [O.4.3] SRC_ENM ||
  OMNI_REG_BANK_SRC_FALLBACK = 0,   /**< Block 2 O.4.2 fallback defaults (0:AWAIT baseline). */                      // | || [O.4.3] SRC_FLB ||
  OMNI_REG_BANK_SRC_CONFIG = 1,     /**< Config bit: O.4.1 generated header or -D override. */                       // | || [O.4.3] SRC_CFG ||
  OMNI_REG_BANK_SRC_DATA = 2,       /**< Data bit: explicit caller Leaf 1 policy card. */                            // | || [O.4.3] SRC_DAT ||
  OMNI_REG_BANK_SRC_CONFIG_DATA = 3 /**< Composite: config | data (both bits active, 0:AWAIT). */                    // | || [O.4.3] SRC_CDT ||
} omnicode_reg_bank_source_t;                                                                                        // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 1 RegBank resolution, writes & gates (+1..-2). */                  // | || [O.4.3] DOC_T4S ||
typedef enum omnicode_reg_bank_status {                                                                              // | || [O.4.3] ST_ENUM ||
  OMNI_REG_BANK_PROCEED = 1,   /**< Nominal +1:PROCEED: storage, Opt4, lanes & Z0 lock ok. */                        // | || [+1] PROCEED    ||
  OMNI_REG_BANK_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback or narrowed mode hold. */                             // | || [0] AWAIT       ||
  OMNI_REG_BANK_ROLLBACK = -1, /**< Reject -1:ROLLBACK: priv/Opt4/pair/lane/OOB/NULL fault. */                       // | || [-1] ROLLBACK   ||
  OMNI_REG_BANK_HALT = -2      /**< Fail-closed NULL:HALT (-2): Z0_LOCK off, void or 0xF3. */                        // | || [NULL] HALT     ||
} omnicode_reg_bank_status_t;                                                                                        // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_reg_bank_cpi_signal {                                                                          // | || [O.4.3] CPI_ENM ||
  OMNI_REG_BANK_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Leaf 0 (0x01) ground & 208B/256B ok. */                  // | || [+1] CPI_CLEAR  ||
  OMNI_REG_BANK_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or narrow. */                      // | || [0] CPI_CATCH   ||
  OMNI_REG_BANK_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on priv/Opt4/pair reject. */                  // | || [-1] CPI_THROW  ||
  OMNI_REG_BANK_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory breaker on void or lock disarm. */                    // | || [NULL] CPI_TRIP ||
} omnicode_reg_bank_cpi_signal_t;                                                                                    // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Leaf 1 RegBank policy card (4B align, 0 pad, #[repr(C)] ready). */                      // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_reg_bank_cfg {                                                                               // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;       /**< Interface rev matching OMNI_REG_BANK_INTERFACE_REV (0..3). */                     // | || [POD] VERSION   ||
  uint8_t mode_mask;          /**< Active Leaf 1 mode mask in [0x08..0x0F] (byte 4). */                              // | || [POD] MODE_MSK  ||
  uint8_t guest_csr_readonly; /**< Guest-mode RO lock on -1..-13 CSRs [0..1] (byte 5). */                            // | || [POD] CSR_RO    ||
  uint8_t enforce_option4;    /**< Option 4 @-8 cap48 & @-7 bus guard [0..1] (byte 6). */                            // | || [POD] OPT4_ENF  ||
  uint8_t subword_zero_upper; /**< Sub-word write Zero-Upper default [0..1] (byte 7). */                             // | || [POD] ZERO_UP   ||
} omnicode_reg_bank_cfg_t;                                                                                         // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying 208B/256B pins, 0x01 upstream & 0x03 baton. */                    // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_reg_bank_flight_card {                                                                       // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev matching OMNI_REG_BANK_INTERFACE_REV (0..3). */                         // | || [FC] INTF_REV   ||
  uint16_t regbank_bytes; /**< Packed RegBank ABI footprint == 208 bytes (bytes 4..5). */                            // | || [FC] BANK_208   ||
  uint16_t aligned_bytes; /**< Cache-isolated AlignedRegBank span == 256 bytes (bytes 6..7). */                      // | || [FC] ALN_256    ||
  uint8_t mode_mask;      /**< Resolved Leaf 1 mode mask in [0x08..0x0F] (byte 8). */                                // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;  /**< Active upstream Leaf 0 types baton 0x01 (byte 9). */                                  // | || [FC] UP_MASK    ||
  uint8_t source;         /**< Provenance omnicode_reg_bank_source_t (0..3, byte 10). */                             // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                          // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 static/geometry caliber verdict (byte 12). */                             // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                        // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                       // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 stride/pair128/DualRail emergence verdict (byte 15). */                   // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                        // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                           // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 3 baton (0x03 on commit_ok=1, else 0, byte 19). */                   // | || [FC] BATON_MSK  ||
} omnicode_reg_bank_flight_card_t;                                                                                 // ==| || [FC] END_FC     ||
/** @brief Internal short alias for Rev 5 axiom inside single-line default POD initializer. */                       // | || [O.4.3] DOC_SR1 ||
#define OMNI_RB_R OMNI_REG_BANK_AXIOM_REV                                                                            // | || [O.4.3] SH_REV  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_REG_BANK_DEF_MODE_MASK. */                                      // | || [O.4.3] DOC_SR2 ||
#define OMNI_RB_M ((uint8_t)OMNI_REG_BANK_DEF_MODE_MASK)                                                             // | || [O.4.3] SH_MOD  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_REG_GUEST_CSR_READONLY. */                                      // | || [O.4.3] DOC_SR3 ||
#define OMNI_RB_G ((uint8_t)OMNI_REG_GUEST_CSR_READONLY)                                                             // | || [O.4.3] SH_CSR  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_REG_BANK_OPT4_DEFAULT. */                                       // | || [O.4.3] DOC_SR4 ||
#define OMNI_RB_O ((uint8_t)OMNI_REG_BANK_OPT4_DEFAULT)                                                              // | || [O.4.3] SH_OPT4 ||
/** @brief Internal narrowing-safe u8 alias for OMNI_REG_SUBWORD_ZERO_UPPER. */                                      // | || [O.4.3] DOC_SR5 ||
#define OMNI_RB_Z ((uint8_t)OMNI_REG_SUBWORD_ZERO_UPPER)                                                             // | || [O.4.3] SH_ZUP  ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 register bank valves. */                         // | || [O.4.3] DOC_INI ||
#define OMNI_REG_BANK_DEFAULT_CFG {OMNI_RB_R, OMNI_RB_M, OMNI_RB_G, OMNI_RB_O, OMNI_RB_Z}                            // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline u8 aliases for un-overridden survival fallback policy card. */                          // | || [O.4.3] DOC_FB  ||
#define OMNI_RB_FM ((uint8_t)OMNI_REG_BANK_MODE_ALL)                                                                 // | || [O.4.3] FB_MOD  ||
#define OMNI_RB_FG ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_CSR  ||
#define OMNI_RB_FO ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_OPT4 ||
#define OMNI_RB_FZ ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_ZUP  ||
/** @brief Pure baseline survival fallback POD initializer pinned directly to O.3 ideal rails. */                    // | || [O.4.3] DOC_FBC ||
#define OMNI_REG_BANK_FALLBACK_CFG {OMNI_RB_R, OMNI_RB_FM, OMNI_RB_FG, OMNI_RB_FO, OMNI_RB_FZ}                       // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Houses all 26 backed 64-bit register pockets in 208B (and a 256B cache-isolated SMP    : || [O.5] HUMAN     ||
// ||   :   cabinet) while keeping Z0 clean zero and enforcing guest CSR locks, Option 4 guards & sub-word widths.      : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 3 Leaf 1 atop types.h (0x01):   : || [O.5] ENGINE    ||
// ||   :   exact 0/104/168 offsets, 64B-aligned 256B struct, 3 clamped valves, 0x02/0x03 baton & 8B/20B Flight Cards.  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : 208B/256B RegBank PODs, 4-lane modes, 0x02/0x03 baton & 3 clamped valves verified; yielding OPENING --> BODY. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Nospec Bank, Opt4 & Multi-Lane Ops       | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Bank/Aligned/Strides | [B.2] Policy/Opt4 | [B.3] SubWord/Pair/DR32 | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Operational Leaf 1 Cogs (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   Bank, Aligned & Stride : init/scrub/reset, nospec R/W, 256B wrapper & 224/256B strides.      | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Policy & Opt4 Gate     : t4_meet, validate/resolve_cfg & priv/Opt4 write_checked.            | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   SubWord, Pair & DR32   : default/fallback_cfg, 4..64b, atomic 128b pair & DualRail32 views.  | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY & Contract    : Z=-1 stewardship summary & 6-key @body_contract (subsystems=3).     | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Zero-Heap Bank Lifecycle, Nospec 64-Bit R/W, Aligned Wrapper & Strides | Z=0 COGS ]-----------+ || [B.1] BANK_OPS  ||
// || | DOC: WHAT - Zeroes/scrubs 208B/256B banks, runs nospec 64b R/W & maps 32/64/128B cachelines to strides/counts.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves raw supervisor R/W & Z0 drop while hardening array indexing & volatile zeroing cleanly.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 implements 208B lifecycle & nospec R/W; B.1.2 wraps 256B AlignedRegBank & silicon strides.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Zero-Heap 208B RegBank Init, Volatile Scrub, Reset & Nospec 64-Bit Read/Write ]-------------------- | || [B.1.1] CORE    ||
/** @brief Zero-initialize all 26 RAM-backed register slots inside a 208B RegBank cleanly. */                        // | || [B.1.1] DOC_INI ||
static inline void omni_regbank_init(omnicode_regbank_t *bank) OMNI_NOEXCEPT {                                       // | || [B.1.1] FN_INI  ||
  if (bank == OMNI_NULL) {                                                                                           // | || [B.1.1] IN_NUL  ||
    return;                                                                                                          // | || [B.1.1] IN_RET  ||
  }                                                                                                                  // | || [B.1.1] IN_ENL  ||
  omni_zero_bytes(bank, sizeof(*bank));                                                                              // | || [B.1.1] IN_ZRO  ||
}                                                                                                                    // | || [B.1.1] END_INI ||
/** @brief Volatile-scrub all 208 bytes of a RegBank via omni_memzero_fixed (no dead-store). */                      // | || [B.1.1] DOC_SCR ||
static inline void omni_regbank_scrub(omnicode_regbank_t *bank) OMNI_NOEXCEPT {                                      // | || [B.1.1] FN_SCR  ||
  if (bank == OMNI_NULL) {                                                                                           // | || [B.1.1] SC_NUL  ||
    return;                                                                                                          // | || [B.1.1] SC_RET  ||
  }                                                                                                                  // | || [B.1.1] SC_ENL  ||
  omni_memzero_fixed(bank, sizeof(*bank));                                                                           // | || [B.1.1] SC_WIP  ||
}                                                                                                                    // | || [B.1.1] END_SCR ||
/** @brief Reset RegBank using volatile scrub when OMNI_REG_BANK_SCRUB_ON_RESET is enabled. */                       // | || [B.1.1] DOC_RST ||
static inline void omni_regbank_reset(omnicode_regbank_t *bank) OMNI_NOEXCEPT {                                      // | || [B.1.1] FN_RST  ||
#if (OMNI_REG_BANK_SCRUB_ON_RESET > 0)                                                                               // | || [B.1.1] RS_IF   ||
  omni_regbank_scrub(bank);                                                                                          // | || [B.1.1] RS_SCR  ||
#else                                                                                                                // | || [B.1.1] RS_EL   ||
  omni_regbank_init(bank);                                                                                           // | || [B.1.1] RS_INI  ||
#endif                                                                                                               // | || [B.1.1] RS_END  ||
}                                                                                                                    // | || [B.1.1] END_RST ||
/** @brief Constant-time byte-exact equality over two zero-padding 208B RegBank snapshots. */                        // | || [B.1.1] DOC_CEQ ||
OMNI_NODISCARD static inline bool omni_regbank_ct_equal(                                                             // | || [B.1.1] FN_CEQ1 ||
    const omnicode_regbank_t *a, const omnicode_regbank_t *b                                                         // | || [B.1.1] FN_CEQ2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_CEQ3 ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.1.1] CEQ_NUL ||
    return false;                                                                                                    // | || [B.1.1] CEQ_RF  ||
  }                                                                                                                  // | || [B.1.1] CEQ_ENL ||
  return omni_ct_bytes_eq(                                                                                           // | || [B.1.1] CEQ_R1  ||
      (const uint8_t *)(const void *)a, (const uint8_t *)(const void *)b, sizeof(*a));                             // ==| || [B.1.1] CEQ_RET ||
}                                                                                                                    // | || [B.1.1] END_CEQ ||
/** @brief Compute endian-independent LE FNV-1a64 digest over all 26 backed RegBank slots. */                        // | || [B.1.1] DOC_FNV ||
OMNI_NODISCARD static inline uint64_t                                                                                // | || [B.1.1] RET_FNV ||
omni_regbank_fnv1a64(const omnicode_regbank_t *bank) OMNI_NOEXCEPT {                                                 // | || [B.1.1] FN_FNV  ||
  uint64_t h = omni_fnv1a64_init();                                                                                  // | || [B.1.1] FNV_ST  ||
  size_t i;                                                                                                          // | || [B.1.1] FNV_I   ||
  if (bank == OMNI_NULL) { return (uint64_t)0U; }                                                                    // | || [B.1.1] FNV_NUL ||
  for (i = 0U; i < (size_t)OMNI_REG_EXEC_COUNT; ++i) { h = omni_fnv1a64_u64_le(h, bank->exec[i]); }                  // | || [B.1.1] FNV_EX  ||
  for (i = 0U; i < (size_t)OMNI_REG_CSR_COUNT; ++i) { h = omni_fnv1a64_u64_le(h, bank->csr[i]); }                    // | || [B.1.1] FNV_CS  ||
  for (i = 0U; i < (size_t)OMNI_REG_EXT_COUNT; ++i) { h = omni_fnv1a64_u64_le(h, bank->ext[i]); }                    // | || [B.1.1] FNV_XT  ||
  return h;                                                                                                        // ==| || [B.1.1] FNV_RET ||
}                                                                                                                    // | || [B.1.1] END_FNV ||
/** @brief Compute endian-independent LE CRC32C (Castagnoli) checksum over 26 RegBank slots. */                      // | || [B.1.1] DOC_CRC ||
OMNI_NODISCARD static inline uint32_t                                                                                // | || [B.1.1] RET_CRC ||
omni_regbank_crc32c(const omnicode_regbank_t *bank) OMNI_NOEXCEPT {                                                  // | || [B.1.1] FN_CRC  ||
  uint32_t crc = (uint32_t)0U;                                                                                       // | || [B.1.1] CRC_ST  ||
  uint8_t le8[OMNI_REG_WORD_BYTES];                                                                                  // | || [B.1.1] CRC_BUF ||
  size_t i;                                                                                                          // | || [B.1.1] CRC_I   ||
  if (bank == OMNI_NULL) { return (uint32_t)0U; }                                                                    // | || [B.1.1] CRC_NUL ||
  for (i = 0U; i < (size_t)OMNI_REG_EXEC_COUNT; ++i) {                                                               // | || [B.1.1] CRC_ELP ||
    omni_store_le64_unaligned(le8, bank->exec[i]);                                                                   // | || [B.1.1] CRC_EST ||
    crc = omni_crc32c_update(crc, le8, sizeof(le8));                                                                 // | || [B.1.1] CRC_EUP ||
  }                                                                                                                  // | || [B.1.1] CRC_EEL ||
  for (i = 0U; i < (size_t)OMNI_REG_CSR_COUNT; ++i) {                                                                // | || [B.1.1] CRC_CLP ||
    omni_store_le64_unaligned(le8, bank->csr[i]);                                                                    // | || [B.1.1] CRC_CST ||
    crc = omni_crc32c_update(crc, le8, sizeof(le8));                                                                 // | || [B.1.1] CRC_CUP ||
  }                                                                                                                  // | || [B.1.1] CRC_ECL ||
  for (i = 0U; i < (size_t)OMNI_REG_EXT_COUNT; ++i) {                                                                // | || [B.1.1] CRC_XLP ||
    omni_store_le64_unaligned(le8, bank->ext[i]);                                                                    // | || [B.1.1] CRC_XST ||
    crc = omni_crc32c_update(crc, le8, sizeof(le8));                                                                 // | || [B.1.1] CRC_XUP ||
  }                                                                                                                  // | || [B.1.1] CRC_EXL ||
  return crc;                                                                                                      // ==| || [B.1.1] CRC_RET ||
}                                                                                                                    // | || [B.1.1] END_CRC ||
/** @brief Compute canonical LE SHA-256 fingerprint over all 26 RegBank slots & scrub locals. */                     // | || [B.1.1] DOC_FP  ||
OMNI_NODISCARD static inline bool omni_regbank_fingerprint(                                                          // | || [B.1.1] FN_FP1  ||
    const omnicode_regbank_t *bank,                                                                                  // | || [B.1.1] FN_FP2  ||
    uint8_t out_sha256[OMNI_SHA256_DIGEST_BYTES]                                                                     // | || [B.1.1] FN_FP3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_FP4  ||
  omnicode_sha256_ctx_t ctx;                                                                                         // | || [B.1.1] FP_CTX  ||
  omnicode_sha256_digest_t dig;                                                                                      // | || [B.1.1] FP_DIG  ||
  uint8_t le8[OMNI_REG_WORD_BYTES];                                                                                  // | || [B.1.1] FP_BUF  ||
  size_t i;                                                                                                          // | || [B.1.1] FP_I    ||
  bool ok = true;                                                                                                    // | || [B.1.1] FP_OK   ||
  if ((bank == OMNI_NULL) || (out_sha256 == OMNI_NULL)) { return false; }                                            // | || [B.1.1] FP_NUL  ||
  if (omni_sha256_init(&ctx) != OMNI_SEAL_PROCEED) { return false; }                                                 // | || [B.1.1] FP_INI  ||
  for (i = 0U; ok && (i < (size_t)OMNI_REG_EXEC_COUNT); ++i) {                                                       // | || [B.1.1] FP_ELP  ||
    omni_store_le64_unaligned(le8, bank->exec[i]);                                                                   // | || [B.1.1] FP_EST  ||
    ok = (omni_sha256_update(&ctx, le8, sizeof(le8)) == OMNI_SEAL_PROCEED);                                          // | || [B.1.1] FP_EUP  ||
  }                                                                                                                  // | || [B.1.1] FP_EEL  ||
  for (i = 0U; ok && (i < (size_t)OMNI_REG_CSR_COUNT); ++i) {                                                        // | || [B.1.1] FP_CLP  ||
    omni_store_le64_unaligned(le8, bank->csr[i]);                                                                    // | || [B.1.1] FP_CST  ||
    ok = (omni_sha256_update(&ctx, le8, sizeof(le8)) == OMNI_SEAL_PROCEED);                                          // | || [B.1.1] FP_CUP  ||
  }                                                                                                                  // | || [B.1.1] FP_ECL  ||
  for (i = 0U; ok && (i < (size_t)OMNI_REG_EXT_COUNT); ++i) {                                                        // | || [B.1.1] FP_XLP  ||
    omni_store_le64_unaligned(le8, bank->ext[i]);                                                                    // | || [B.1.1] FP_XST  ||
    ok = (omni_sha256_update(&ctx, le8, sizeof(le8)) == OMNI_SEAL_PROCEED);                                          // | || [B.1.1] FP_XUP  ||
  }                                                                                                                  // | || [B.1.1] FP_EXL  ||
  ok = ok && (omni_sha256_finalize(&ctx, &dig) == OMNI_SEAL_PROCEED);                                                // | || [B.1.1] FP_FIN  ||
  ok = ok && (omni_memcpy_bytes(out_sha256, dig.bytes, sizeof(dig.bytes)) == OMNI_BYTES_PROCEED);                    // | || [B.1.1] FP_CPY  ||
  omni_sha256_ctx_scrub(&ctx);                                                                                       // | || [B.1.1] FP_SC1  ||
  omni_memzero_fixed(&dig, sizeof(dig));                                                                             // | || [B.1.1] FP_SC3  ||
  omni_memzero_fixed(le8, sizeof(le8));                                                                              // | || [B.1.1] FP_SC2  ||
  return ok;                                                                                                       // ==| || [B.1.1] FP_RET  ||
}                                                                                                                    // | || [B.1.1] END_FP  ||
/** @brief Read slot (-13..+13) with nospec clamp; Z0 reads 0, OOB or NULL returns false cleanly. */                 // | || [B.1.1] DOC_RD  ||
OMNI_NODISCARD static inline bool omni_regbank_read(                                                                 // | || [B.1.1] FN_RD1  ||
    const omnicode_regbank_t *bank,                                                                                  // | || [B.1.1] FN_RD2  ||
    int8_t index,                                                                                                    // | || [B.1.1] FN_RD3  ||
    uint64_t *out_val                                                                                                // | || [B.1.1] FN_RD4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_RD5  ||
  if ((bank == OMNI_NULL) || (out_val == OMNI_NULL)) {                                                               // | || [B.1.1] RD_NUL  ||
    return false;                                                                                                    // | || [B.1.1] RD_RF1  ||
  }                                                                                                                  // | || [B.1.1] RD_ENL  ||
  if (index == (int8_t)OMNI_REG_ZERO_SINK_INDEX) {                                                                   // | || [B.1.1] RD_Z0   ||
    *out_val = (uint64_t)0U;                                                                                         // | || [B.1.1] RD_WZ0  ||
    return true;                                                                                                     // | || [B.1.1] RD_TZ0  ||
  }                                                                                                                  // | || [B.1.1] RD_EZ0  ||
  if ((index >= (int8_t)OMNI_REG_BANK_EXEC_BASE) && (index <= (int8_t)OMNI_REG_ADDR_MAX)) {                          // | || [B.1.1] RD_EX   ||
    const size_t raw = (size_t)((int)index - OMNI_REG_BANK_EXEC_BASE);                                               // | || [B.1.1] RD_EXR  ||
    *out_val = bank->exec[omni_index_nospec(raw, (size_t)OMNI_REG_EXEC_COUNT)];                                      // | || [B.1.1] RD_EXW  ||
    return true;                                                                                                     // | || [B.1.1] RD_EXT  ||
  }                                                                                                                  // | || [B.1.1] RD_EEX  ||
  if ((index <= (int8_t)OMNI_REG_CSR_INDEX_MAX) && (index >= (int8_t)OMNI_REG_CSR_INDEX_MIN)) {                      // | || [B.1.1] RD_CS   ||
    const size_t raw = (size_t)((int)(-index) - OMNI_REG_BANK_CSR_BASE);                                             // | || [B.1.1] RD_CSR  ||
    *out_val = bank->csr[omni_index_nospec(raw, (size_t)OMNI_REG_CSR_COUNT)];                                        // | || [B.1.1] RD_CSW  ||
    return true;                                                                                                     // | || [B.1.1] RD_CST  ||
  }                                                                                                                  // | || [B.1.1] RD_ECS  ||
  if ((index <= (int8_t)OMNI_REG_EXT_INDEX_MAX) && (index >= (int8_t)OMNI_REG_EXT_INDEX_MIN)) {                      // | || [B.1.1] RD_XT   ||
    const size_t raw = (size_t)((int)(-index) - OMNI_REG_BANK_EXT_BASE);                                             // | || [B.1.1] RD_XTR  ||
    *out_val = bank->ext[omni_index_nospec(raw, (size_t)OMNI_REG_EXT_COUNT)];                                        // | || [B.1.1] RD_XTW  ||
    return true;                                                                                                     // | || [B.1.1] RD_XTT  ||
  }                                                                                                                  // | || [B.1.1] RD_EXTE ||
  return false;                                                                                                    // ==| || [B.1.1] RD_BAD  ||
}                                                                                                                    // | || [B.1.1] END_RD  ||
/** @brief Write slot (-13..+13) at supervisor level; Z0 drops silently, OOB/NULL returns false. */                  // | || [B.1.1] DOC_WR  ||
OMNI_NODISCARD static inline bool omni_regbank_write(                                                                // | || [B.1.1] FN_WR1  ||
    omnicode_regbank_t *bank,                                                                                        // | || [B.1.1] FN_WR2  ||
    int8_t index,                                                                                                    // | || [B.1.1] FN_WR3  ||
    uint64_t value                                                                                                   // | || [B.1.1] FN_WR4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] FN_WR5  ||
  if (bank == OMNI_NULL) {                                                                                           // | || [B.1.1] WR_NUL  ||
    return false;                                                                                                    // | || [B.1.1] WR_RF1  ||
  }                                                                                                                  // | || [B.1.1] WR_ENL  ||
  if (index == (int8_t)OMNI_REG_ZERO_SINK_INDEX) {                                                                   // | || [B.1.1] WR_Z0   ||
    return true;                                                                                                     // | || [B.1.1] WR_TZ0  ||
  }                                                                                                                  // | || [B.1.1] WR_EZ0  ||
  if ((index >= (int8_t)OMNI_REG_BANK_EXEC_BASE) && (index <= (int8_t)OMNI_REG_ADDR_MAX)) {                          // | || [B.1.1] WR_EX   ||
    const size_t raw = (size_t)((int)index - OMNI_REG_BANK_EXEC_BASE);                                               // | || [B.1.1] WR_EXR  ||
    bank->exec[omni_index_nospec(raw, (size_t)OMNI_REG_EXEC_COUNT)] = value;                                         // | || [B.1.1] WR_EXW  ||
    return true;                                                                                                     // | || [B.1.1] WR_EXT  ||
  }                                                                                                                  // | || [B.1.1] WR_EEX  ||
  if ((index <= (int8_t)OMNI_REG_CSR_INDEX_MAX) && (index >= (int8_t)OMNI_REG_CSR_INDEX_MIN)) {                      // | || [B.1.1] WR_CS   ||
    const size_t raw = (size_t)((int)(-index) - OMNI_REG_BANK_CSR_BASE);                                             // | || [B.1.1] WR_CSR  ||
    bank->csr[omni_index_nospec(raw, (size_t)OMNI_REG_CSR_COUNT)] = value;                                           // | || [B.1.1] WR_CSW  ||
    return true;                                                                                                     // | || [B.1.1] WR_CST  ||
  }                                                                                                                  // | || [B.1.1] WR_ECS  ||
  if ((index <= (int8_t)OMNI_REG_EXT_INDEX_MAX) && (index >= (int8_t)OMNI_REG_EXT_INDEX_MIN)) {                      // | || [B.1.1] WR_XT   ||
    const size_t raw = (size_t)((int)(-index) - OMNI_REG_BANK_EXT_BASE);                                             // | || [B.1.1] WR_XTR  ||
    bank->ext[omni_index_nospec(raw, (size_t)OMNI_REG_EXT_COUNT)] = value;                                           // | || [B.1.1] WR_XTW  ||
    return true;                                                                                                     // | || [B.1.1] WR_XTT  ||
  }                                                                                                                  // | || [B.1.1] WR_EXTE ||
  return false;                                                                                                    // ==| || [B.1.1] WR_BAD  ||
}                                                                                                                    // | || [B.1.1] END_WR  ||
// || | ---[ B.1.2: Cache-Isolated 256B AlignedRegBank Wrapper & Silicon Stride/Cacheline Helpers ]-------------------  | || [B.1.2] ALIGNED ||
/** @brief Zero-initialize full 256B omnicode_aligned_regbank_t (inner 208B bank + 48B pad). */                      // | || [B.1.2] DOC_AI  ||
static inline void omni_aligned_regbank_init(omnicode_aligned_regbank_t *abank) OMNI_NOEXCEPT {                      // | || [B.1.2] FN_AI   ||
  if (abank == OMNI_NULL) {                                                                                          // | || [B.1.2] AI_NUL  ||
    return;                                                                                                          // | || [B.1.2] AI_RET  ||
  }                                                                                                                  // | || [B.1.2] AI_ENL  ||
  omni_zero_bytes(abank, sizeof(*abank));                                                                            // | || [B.1.2] AI_ZRO  ||
}                                                                                                                    // | || [B.1.2] END_AI  ||
/** @brief Volatile-scrub full 256B omnicode_aligned_regbank_t via omni_memzero_fixed. */                            // | || [B.1.2] DOC_AS  ||
static inline void omni_aligned_regbank_scrub(omnicode_aligned_regbank_t *abank) OMNI_NOEXCEPT {                     // | || [B.1.2] FN_AS   ||
  if (abank == OMNI_NULL) {                                                                                          // | || [B.1.2] AS_NUL  ||
    return;                                                                                                          // | || [B.1.2] AS_RET  ||
  }                                                                                                                  // | || [B.1.2] AS_ENL  ||
  omni_memzero_fixed(abank, sizeof(*abank));                                                                         // | || [B.1.2] AS_WIP  ||
}                                                                                                                    // | || [B.1.2] END_AS  ||
/** @brief Reset 256B AlignedRegBank using volatile scrub when OMNI_REG_BANK_SCRUB_ON_RESET > 0. */                  // | || [B.1.2] DOC_ARS ||
static inline void omni_aligned_regbank_reset(omnicode_aligned_regbank_t *abank) OMNI_NOEXCEPT {                     // | || [B.1.2] FN_ARS  ||
#if (OMNI_REG_BANK_SCRUB_ON_RESET > 0)                                                                               // | || [B.1.2] ARS_IF  ||
  omni_aligned_regbank_scrub(abank);                                                                                 // | || [B.1.2] ARS_SCR ||
#else                                                                                                                // | || [B.1.2] ARS_EL  ||
  omni_aligned_regbank_init(abank);                                                                                  // | || [B.1.2] ARS_INI ||
#endif                                                                                                               // | || [B.1.2] ARS_END ||
}                                                                                                                    // | || [B.1.2] END_ARS ||
/** @brief Read slot (-13..+13) from a cache-isolated 256B omnicode_aligned_regbank_t cleanly. */                    // | || [B.1.2] DOC_AR  ||
OMNI_NODISCARD static inline bool omni_aligned_regbank_read(                                                         // | || [B.1.2] FN_AR1  ||
    const omnicode_aligned_regbank_t *abank,                                                                         // | || [B.1.2] FN_AR2  ||
    int8_t index,                                                                                                    // | || [B.1.2] FN_AR3  ||
    uint64_t *out_val                                                                                                // | || [B.1.2] FN_AR4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_AR5  ||
  if (abank == OMNI_NULL) {                                                                                          // | || [B.1.2] AR_NUL  ||
    return false;                                                                                                    // | || [B.1.2] AR_RF   ||
  }                                                                                                                  // | || [B.1.2] AR_ENL  ||
  return omni_regbank_read(&abank->bank, index, out_val);                                                          // ==| || [B.1.2] AR_DLG  ||
}                                                                                                                    // | || [B.1.2] END_AR  ||
/** @brief Write slot (-13..+13) into a cache-isolated 256B omnicode_aligned_regbank_t cleanly. */                   // | || [B.1.2] DOC_AW  ||
OMNI_NODISCARD static inline bool omni_aligned_regbank_write(                                                        // | || [B.1.2] FN_AW1  ||
    omnicode_aligned_regbank_t *abank,                                                                               // | || [B.1.2] FN_AW2  ||
    int8_t index,                                                                                                    // | || [B.1.2] FN_AW3  ||
    uint64_t value                                                                                                   // | || [B.1.2] FN_AW4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_AW5  ||
  if (abank == OMNI_NULL) {                                                                                          // | || [B.1.2] AW_NUL  ||
    return false;                                                                                                    // | || [B.1.2] AW_RF   ||
  }                                                                                                                  // | || [B.1.2] AW_ENL  ||
  return omni_regbank_write(&abank->bank, index, value);                                                           // ==| || [B.1.2] AW_DLG  ||
}                                                                                                                    // | || [B.1.2] END_AW  ||
/** @brief Constant-time check proving all 48 tail pad bytes of AlignedRegBank stay zero. */                         // | || [B.1.2] DOC_PZ  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.2] RET_PZ  ||
omni_aligned_regbank_pad_is_zero(const omnicode_aligned_regbank_t *abank) OMNI_NOEXCEPT {                            // | || [B.1.2] FN_PZ   ||
  if (abank == OMNI_NULL) { return false; }                                                                          // | || [B.1.2] PZ_NUL  ||
  return omni_bytes_is_all_zero(abank->pad, sizeof(abank->pad));                                                   // ==| || [B.1.2] PZ_RET  ||
}                                                                                                                    // | || [B.1.2] END_PZ  ||
/** @brief Internal cacheline-tier classifier (32->0, 64->1, 128->2, else 3) for bank LUTs. */                       // | || [B.1.2] DOC_CSL ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.1.2] RET_CSL ||
omni_regbank_cacheline_slot_(uint16_t cacheline_bytes) OMNI_NOEXCEPT {                                               // | || [B.1.2] FN_CSL  ||
  if (cacheline_bytes == (uint16_t)OMNI_REG_CACHELINE_MIN_BYTES) { return (uint8_t)0U; }                             // | || [B.1.2] CS_32   ||
  if (cacheline_bytes == (uint16_t)OMNI_REG_CACHELINE_IDEAL_BYTES) { return (uint8_t)1U; }                           // | || [B.1.2] CS_64   ||
  if (cacheline_bytes == (uint16_t)OMNI_REG_CACHELINE_MAX_BYTES) {                                                   // | || [B.1.2] CS_128A ||
    return (uint8_t)OMNI_REG_BANK_CACHELINE_SLOT_MAX;                                                                // | || [B.1.2] CS_128B ||
  }                                                                                                                  // | || [B.1.2] CS_128E ||
  return (uint8_t)OMNI_REG_BANK_CACHELINE_TIERS;                                                                   // ==| || [B.1.2] CS_BAD  ||
}                                                                                                                    // | || [B.1.2] END_CSL ||
/** @brief Return cache-aligned byte stride (224 @ 32B, 256 @ 64/128B, else 0) matching Rust. */                     // | || [B.1.2] DOC_ST  ||
OMNI_NODISCARD static inline uint16_t omni_regbank_aligned_stride(                                                   // | || [B.1.2] FN_ST1  ||
    uint16_t cacheline_bytes                                                                                         // | || [B.1.2] FN_ST2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_ST3  ||
  static const uint16_t k_strides[OMNI_REG_BANK_CACHELINE_TIERS] = {                                                 // | || [B.1.2] ST_LT0  ||
      (uint16_t)OMNI_REG_BANK_STRIDE_MIN_BYTES,                                                                      // | || [B.1.2] ST_LT0B ||
      (uint16_t)OMNI_REG_BANK_STRIDE_IDEAL_BYTES, (uint16_t)OMNI_REG_BANK_STRIDE_IDEAL_BYTES};                       // | || [B.1.2] ST_LT1  ||
  const uint8_t slot = omni_regbank_cacheline_slot_(cacheline_bytes);                                                // | || [B.1.2] ST_SL   ||
  if (slot >= (uint8_t)OMNI_REG_BANK_CACHELINE_TIERS) { return (uint16_t)0U; }                                       // | || [B.1.2] ST_R0   ||
  return k_strides[omni_index_nospec((size_t)slot, (size_t)OMNI_REG_BANK_CACHELINE_TIERS)];                        // ==| || [B.1.2] ST_RET  ||
}                                                                                                                    // | || [B.1.2] END_ST  ||
/** @brief Return cacheline count spanning 208B RegBank (7 @ 32B, 4 @ 64B, 2 @ 128B, else 0). */                     // | || [B.1.2] DOC_CL  ||
OMNI_NODISCARD static inline uint8_t omni_regbank_cacheline_count(                                                   // | || [B.1.2] FN_CL1  ||
    uint16_t cacheline_bytes                                                                                         // | || [B.1.2] FN_CL2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_CL3  ||
  static const uint8_t k_lines[OMNI_REG_BANK_CACHELINE_TIERS] = {                                                    // | || [B.1.2] CL_LT0  ||
      (uint8_t)OMNI_REG_BANK_CACHELINES_MIN,                                                                         // | || [B.1.2] CL_LT0B ||
      (uint8_t)OMNI_REG_BANK_CACHELINES_IDEAL, (uint8_t)OMNI_REG_BANK_CACHELINES_MAX};                               // | || [B.1.2] CL_LT1  ||
  const uint8_t slot = omni_regbank_cacheline_slot_(cacheline_bytes);                                                // | || [B.1.2] CL_SL   ||
  if (slot >= (uint8_t)OMNI_REG_BANK_CACHELINE_TIERS) { return (uint8_t)0U; }                                        // | || [B.1.2] CL_R0   ||
  return k_lines[omni_index_nospec((size_t)slot, (size_t)OMNI_REG_BANK_CACHELINE_TIERS)];                          // ==| || [B.1.2] CL_RET  ||
}                                                                                                                    // | || [B.1.2] END_CL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Policy Validator/Resolver & Privilege / Option-4 Checked Write Gate | Z=0 POLICY ]----------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Validates/resolves 8B bank policy PODs (Null-Sink Dominance) & guards priv + Option 4 writes.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures guest -1..-13 writes, dirty @-8 cap48, & bad @-7 bus pointers reject before bank mutation.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 locks t4_meet/validate/resolve; B.2.2 enforces Z0 drop, privilege & Option 4 word hygiene.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Monotone T4 Meet, 8B Policy Validator & Null-Sink-Dominant Atomic Resolver ]----------------------- | || [B.2.1] POLICY  ||
/** @brief Combine two Leaf 1 T4 statuses via meet-semilattice (-2 < -1 < 0 < +1). */                                // | || [B.2.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_reg_bank_t4_meet(                                    // | || [B.2.1] FN_MT1  ||
    enum omnicode_reg_bank_status a, enum omnicode_reg_bank_status b                                                 // | || [B.2.1] FN_MT2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_MT3  ||
  return OMNI_CATCH_OR(a < b, a, b);                                                                               // ==| || [B.2.1] MT_RET  ||
}                                                                                                                    // | || [B.2.1] END_MT  ||
/** @brief Validate 8B Leaf 1 bank policy POD: +1 PROCEED, -1 ROLLBACK, -2 HALT (Z0 lock/void). */                   // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status                                                           // | || [B.2.1] RET_VAL ||
omni_reg_bank_validate_cfg(const omnicode_reg_bank_cfg_t *cfg) OMNI_NOEXCEPT {                                       // | || [B.2.1] FN_VAL  ||
  unsigned int mmask;                                                                                                // | || [B.2.1] VAR_MM  ||
  unsigned int z0_bit;                                                                                               // | || [B.2.1] VAR_Z0  ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_REG_BANK_ROLLBACK);                                                           // | || [B.2.1] NUL_THW ||
  mmask = (unsigned int)cfg->mode_mask;                                                                              // | || [B.2.1] GET_MM  ||
  z0_bit = (unsigned int)OMNI_REG_BANK_MODE_Z0_LOCK;                                                                 // | || [B.2.1] GET_Z0  ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_REG_BANK_VOID_REV32)                               // | || [B.2.1] HL_1    ||
      && (cfg->mode_mask != 0U) && (cfg->mode_mask != OMNI_REG_BANK_VOID_U8)                                         // | || [B.2.1] HL_2    ||
      && (cfg->guest_csr_readonly != OMNI_REG_BANK_VOID_U8)                                                          // | || [B.2.1] HL_3    ||
      && (cfg->enforce_option4 != OMNI_REG_BANK_VOID_U8)                                                             // | || [B.2.1] HL_4    ||
      && (cfg->subword_zero_upper != OMNI_REG_BANK_VOID_U8)                                                          // | || [B.2.1] HL_5    ||
      && ((mmask & z0_bit) != 0U);                                                                                   // | || [B.2.1] HL_6    ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_REG_BANK_HALT);                                                                   // | || [B.2.1] HLT_GT  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.1] BAD_OPN ||
      (cfg->version_tag != (uint32_t)OMNI_REG_BANK_INTERFACE_REV)                                                    // | || [B.2.1] REV_CHK ||
          || (mmask > (unsigned int)OMNI_REG_BANK_MODE_ALL)                                                          // | || [B.2.1] MM_CHK  ||
          || (cfg->guest_csr_readonly > (uint8_t)OMNI_U_CONST(1))                                                    // | || [B.2.1] CSR_CHK ||
          || (cfg->enforce_option4 > (uint8_t)OMNI_U_CONST(1))                                                       // | || [B.2.1] OP4_CHK ||
          || (cfg->subword_zero_upper > (uint8_t)OMNI_U_CONST(1)),                                                   // | || [B.2.1] ZUP_CHK ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.2.1] BAD_THW ||
  OMNI_CLEAR_IF(                                                                                                     // | || [B.2.1] V_CLR1  ||
      (mmask == (unsigned int)OMNI_REG_BANK_MODE_ALL) && (cfg->guest_csr_readonly != 0U)                             // | || [B.2.1] V_CLR2  ||
          && (cfg->enforce_option4 != 0U),                                                                           // | || [B.2.1] V_CLR3  ||
      OMNI_REG_BANK_PROCEED);                                                                                        // | || [B.2.1] V_CLR4  ||
  return OMNI_REG_BANK_AWAIT;                                                                                      // ==| || [B.2.1] OK_RET  ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
/** @brief Return true iff 2-bit provenance tag lies inside [0..3]. */                                               // | || [B.2.1] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_reg_bank_source_is_valid(                                                     // | || [B.2.1] FN_SV1  ||
    omnicode_reg_bank_source_t src                                                                                   // | || [B.2.1] FN_SV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SV3  ||
  const unsigned int raw = (unsigned int)src;                                                                        // | || [B.2.1] SV_RAW  ||
  return raw <= (unsigned int)OMNI_REG_BANK_SRC_CONFIG_DATA;                                                       // ==| || [B.2.1] SV_RET  ||
}                                                                                                                    // | || [B.2.1] END_SV  ||
/** @brief Return true iff 2-bit provenance represents pure O.4.2 fallback (0). */                                   // | || [B.2.1] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_reg_bank_source_is_fallback(                                                  // | || [B.2.1] FN_SF1  ||
    omnicode_reg_bank_source_t src                                                                                   // | || [B.2.1] FN_SF2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SF3  ||
  return src == OMNI_REG_BANK_SRC_FALLBACK;                                                                        // ==| || [B.2.1] SF_RET  ||
}                                                                                                                    // | || [B.2.1] END_SF  ||
/** @brief Return true iff 2-bit provenance has the CONFIG bit (bit 0) active. */                                    // | || [B.2.1] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_reg_bank_source_has_config(                                                   // | || [B.2.1] FN_SC1  ||
    omnicode_reg_bank_source_t src                                                                                   // | || [B.2.1] FN_SC2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SC3  ||
  return omni_reg_bank_source_is_valid(src)                                                                          // | || [B.2.1] SC_C1   ||
      && ((((unsigned int)src) & (unsigned int)OMNI_REG_BANK_SRC_CONFIG) != 0U);                                   // ==| || [B.2.1] SC_RET  ||
}                                                                                                                    // | || [B.2.1] END_SC  ||
/** @brief Return true iff 2-bit provenance has the DATA bit (bit 1) active. */                                      // | || [B.2.1] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_reg_bank_source_has_data(                                                     // | || [B.2.1] FN_SD1  ||
    omnicode_reg_bank_source_t src                                                                                   // | || [B.2.1] FN_SD2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_SD3  ||
  return omni_reg_bank_source_is_valid(src)                                                                          // | || [B.2.1] SD_C1   ||
      && ((((unsigned int)src) & (unsigned int)OMNI_REG_BANK_SRC_DATA) != 0U);                                     // ==| || [B.2.1] SD_RET  ||
}                                                                                                                    // | || [B.2.1] END_SD  ||
/** @brief Resolve Leaf 1 bank policy POD with explicit 2-bit caller provenance. */                                  // | || [B.2.1] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_reg_bank_resolve_cfg_from(                           // | || [B.2.1] FN_RF1  ||
    const omnicode_reg_bank_cfg_t *raw_cfg,                                                                          // | || [B.2.1] PF_RAW  ||
    omnicode_reg_bank_source_t caller_src,                                                                           // | || [B.2.1] PF_SRC  ||
    omnicode_reg_bank_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.2.1] PF_OUT  ||
    omnicode_reg_bank_source_t *OMNI_RESTRICT out_src                                                                // | || [B.2.1] PF_OSR  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_BODY ||
  const omnicode_reg_bank_cfg_t def_cfg = OMNI_REG_BANK_DEFAULT_CFG;                                                 // | || [B.2.1] DEF_CFG ||
  const bool injected = (OMNI_REG_BANK_CFG_INJECTED > 0);                                                            // | || [B.2.1] INJ_FLG ||
  const unsigned int full_m = (unsigned int)OMNI_REG_BANK_MODE_ALL;                                                  // | || [B.2.1] FULL_M  ||
  enum omnicode_reg_bank_status v_st;                                                                                // | || [B.2.1] VAR_VST ||
  unsigned int req_m;                                                                                                // | || [B.2.1] VAR_RM  ||
  if ((out_cfg == OMNI_NULL) || !omni_reg_bank_source_is_valid(caller_src)) {                                        // | || [B.2.1] SINK_IF ||
    OMNI_TRIPWIRE_GATE(                                                                                              // | || [B.2.1] SNK_W1  ||
        (raw_cfg == OMNI_NULL) || (omni_reg_bank_validate_cfg(raw_cfg) != OMNI_REG_BANK_HALT),                       // | || [B.2.1] SNK_W2  ||
        OMNI_REG_BANK_HALT);                                                                                         // | || [B.2.1] SNK_W3  ||
    return OMNI_REG_BANK_ROLLBACK;                                                                                   // | || [B.2.1] SINK_RB ||
  }                                                                                                                  // | || [B.2.1] SINK_EN ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.1] FLB_IF  ||
    *out_cfg = def_cfg;                                                                                              // | || [B.2.1] FLB_WR  ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.1] FLB_SR1 ||
      *out_src = OMNI_CATCH_OR(injected, OMNI_REG_BANK_SRC_CONFIG, OMNI_REG_BANK_SRC_FALLBACK);                      // | || [B.2.1] FLB_SR2 ||
    }                                                                                                                // | || [B.2.1] FLB_SR3 ||
    return OMNI_REG_BANK_AWAIT;                                                                                    // ==| || [B.2.1] FLB_AWT ||
  }                                                                                                                  // | || [B.2.1] FLB_EN  ||
  v_st = omni_reg_bank_validate_cfg(raw_cfg);                                                                        // | || [B.2.1] RUN_VAL ||
  OMNI_TRIPWIRE_GATE(v_st != OMNI_REG_BANK_HALT, OMNI_REG_BANK_HALT);                                                // | || [B.2.1] VAL_HLT ||
  OMNI_THROW_IF(v_st < OMNI_REG_BANK_AWAIT, v_st);                                                                   // | || [B.2.1] VAL_THW ||
  req_m = (unsigned int)raw_cfg->mode_mask;                                                                          // | || [B.2.1] GET_RM  ||
  OMNI_THROW_IF(req_m > full_m, OMNI_REG_BANK_ROLLBACK);                                                             // | || [B.2.1] OVR_M   ||
  {                                                                                                                  // | || [B.2.1] EFF_OPN ||
    const omnicode_reg_bank_source_t eff_src = OMNI_CATCH_OR(                                                        // | || [B.2.1] EFF_S1  ||
        caller_src == OMNI_REG_BANK_SRC_FALLBACK, OMNI_REG_BANK_SRC_DATA, caller_src);                               // | || [B.2.1] EFF_S2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.2.1] WRT_CFG ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.2.1] SRC_DAT ||
    if (omni_reg_bank_source_has_config(eff_src)) { return OMNI_REG_BANK_AWAIT; }                                    // | || [B.2.1] CFG_AWT ||
  }                                                                                                                  // | || [B.2.1] EFF_END ||
  OMNI_CLEAR_IF(                                                                                                     // | || [B.2.1] CLR_1   ||
      (req_m == full_m) && (raw_cfg->guest_csr_readonly != 0U) && (raw_cfg->enforce_option4 != 0U),                  // | || [B.2.1] CLR_2   ||
      OMNI_REG_BANK_PROCEED);                                                                                        // | || [B.2.1] CLR_3   ||
  return OMNI_REG_BANK_AWAIT;                                                                                      // ==| || [B.2.1] T4_AWT  ||
}                                                                                                                    // | || [B.2.1] END_RF  ||
/** @brief Resolve Leaf 1 bank policy POD & provenance atomically with Null-Sink Dominance. */                       // | || [B.2.1] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_reg_bank_resolve_cfg(                                // | || [B.2.1] FN_RES1 ||
    const omnicode_reg_bank_cfg_t *raw_cfg,                                                                          // | || [B.2.1] P_RAW   ||
    omnicode_reg_bank_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [B.2.1] P_OUT   ||
    omnicode_reg_bank_source_t *OMNI_RESTRICT out_src                                                                // | || [B.2.1] P_SRC   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] RS_OPN  ||
  return omni_reg_bank_resolve_cfg_from(raw_cfg, OMNI_REG_BANK_SRC_DATA, out_cfg, out_src);                        // ==| || [B.2.1] RS_DL   ||
}                                                                                                                    // | || [B.2.1] END_RES ||
// || | ---[ B.2.2: Option 4 Slot Hygiene & Policy-Enforced Privilege-Gated Checked Bank Write ]----------------------  | || [B.2.2] CHECKED ||
/** @brief Internal Option 4 word check enforcing @-8 cap48 bits 48..63==0 & @-7 8B bus align. */                    // | || [B.2.2] DOC_O4W ||
OMNI_NODISCARD static inline bool omni_regbank_option4_word_ok_(                                                     // | || [B.2.2] FN_O4W1 ||
    int8_t index, uint64_t value, bool enforce_option4                                                               // | || [B.2.2] FN_O4W2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_O4W3 ||
  if (!enforce_option4) {                                                                                            // | || [B.2.2] O4_OFF  ||
    return true;                                                                                                     // | || [B.2.2] O4_RT1  ||
  }                                                                                                                  // | || [B.2.2] O4_EOFF ||
  if (omni_reg_is_option4_rights_slot(index)) {                                                                      // | || [B.2.2] O4_CAP  ||
    return omni_reg_cap48_is_clean(value);                                                                           // | || [B.2.2] O4_RCAP ||
  }                                                                                                                  // | || [B.2.2] O4_ECAP ||
  if (omni_reg_is_option4_bus_slot(index)) {                                                                         // | || [B.2.2] O4_BUS  ||
    return omni_reg_bus_ptr_is_clean(value);                                                                         // | || [B.2.2] O4_RBUS ||
  }                                                                                                                  // | || [B.2.2] O4_EBUS ||
  return true;                                                                                                     // ==| || [B.2.2] O4_OK   ||
}                                                                                                                    // | || [B.2.2] END_O4W ||
/** @brief Checked 64b write enforcing Z0 drop, guest CSR RO lock & Option 4 @-8/@-7 hygiene. */                     // | || [B.2.2] DOC_WRC ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_write_checked(                               // | || [B.2.2] FN_WRC1 ||
    omnicode_regbank_t *bank,                                                                                        // | || [B.2.2] FN_WRC2 ||
    int8_t index,                                                                                                    // | || [B.2.2] FN_WRC3 ||
    uint64_t value,                                                                                                  // | || [B.2.2] FN_WRC4 ||
    uint8_t priv_mode,                                                                                               // | || [B.2.2] FN_WRC5 ||
    const omnicode_reg_bank_cfg_t *cfg                                                                               // | || [B.2.2] FN_WRC6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_WRC7 ||
  omnicode_reg_bank_cfg_t eff = OMNI_REG_BANK_DEFAULT_CFG;                                                           // | || [B.2.2] WR_EFF  ||
  const unsigned int req_bits =                                                                                      // | || [B.2.2] WR_RQ1  ||
      (unsigned int)(OMNI_REG_BANK_MODE_STORAGE | OMNI_REG_BANK_MODE_PRIV_OPT4);                                     // | || [B.2.2] WR_RQ2  ||
  {                                                                                                                  // | || [B.2.2] WR_CIF  ||
    const enum omnicode_reg_bank_status r_st =                                                                       // | || [B.2.2] WR_CV1  ||
        omni_reg_bank_resolve_cfg(cfg, &eff, (omnicode_reg_bank_source_t *)OMNI_NULL);                               // | || [B.2.2] WR_CV2  ||
    OMNI_TRIPWIRE_GATE(r_st != OMNI_REG_BANK_HALT, OMNI_REG_BANK_HALT);                                              // | || [B.2.2] WR_CHL  ||
    OMNI_THROW_IF(r_st < OMNI_REG_BANK_AWAIT, r_st);                                                                 // | || [B.2.2] WR_CTW  ||
  }                                                                                                                  // | || [B.2.2] WR_CEN  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.2] WR_BD1  ||
      (bank == OMNI_NULL) || !omni_reg_index_is_valid(index)                                                         // | || [B.2.2] WR_BD2  ||
          || (priv_mode >= (uint8_t)OMNI_REG_PRIV_MODE_COUNT),                                                       // | || [B.2.2] WR_BD3  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.2.2] WR_BD4  ||
  if ((((unsigned int)eff.mode_mask) & req_bits) != req_bits) {                                                      // | || [B.2.2] WR_MD1  ||
    return OMNI_REG_BANK_AWAIT;                                                                                      // | || [B.2.2] WR_MDA  ||
  }                                                                                                                  // | || [B.2.2] WR_MDE  ||
  if (index == (int8_t)OMNI_REG_ZERO_SINK_INDEX) {                                                                   // | || [B.2.2] WR_Z0   ||
    return OMNI_REG_BANK_PROCEED;                                                                                    // | || [B.2.2] WR_RZ0  ||
  }                                                                                                                  // | || [B.2.2] WR_EZ0  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.2] WR_PR1  ||
      !omni_reg_can_write_slot(index, priv_mode, eff.guest_csr_readonly != 0U),                                      // | || [B.2.2] WR_PR2  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.2.2] WR_PR3  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.2] WR_O41  ||
      !omni_regbank_option4_word_ok_(index, value, eff.enforce_option4 != 0U),                                       // | || [B.2.2] WR_O42  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.2.2] WR_O43  ||
  OMNI_THROW_IF(!omni_regbank_write(bank, index, value), OMNI_REG_BANK_ROLLBACK);                                    // | || [B.2.2] WR_COM  ||
  return OMNI_REG_BANK_PROCEED;                                                                                    // ==| || [B.2.2] WR_OK   ||
}                                                                                                                    // | || [B.2.2] END_WRC ||
/** @brief Supervisor-checked write of packed @-3 its/local topology CSR word. */                                    // | || [B.2.2] DOC_WIL ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_write_its_local(                             // | || [B.2.2] FN_WIL1 ||
    omnicode_regbank_t *bank,                                                                                        // | || [B.2.2] FN_WIL2 ||
    uint8_t numa_node,                                                                                               // | || [B.2.2] FN_WIL3 ||
    uint8_t smt_sibling,                                                                                             // | || [B.2.2] FN_WIL4 ||
    uint16_t apic_id,                                                                                                // | || [B.2.2] FN_WIL5 ||
    uint16_t cpu_slot,                                                                                               // | || [B.2.2] FN_WIL6 ||
    uint16_t flags,                                                                                                  // | || [B.2.2] FN_WIL7 ||
    uint8_t priv_mode,                                                                                               // | || [B.2.2] FN_WIL8 ||
    const omnicode_reg_bank_cfg_t *cfg                                                                               // | || [B.2.2] FN_WIL9 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_WILA ||
  uint64_t packed;                                                                                                   // | || [B.2.2] WIL_PK  ||
  OMNI_THROW_IF((flags & (uint16_t)(~OMNI_REG_ITS_LOCAL_FLAG_MASK)) != 0U, OMNI_REG_BANK_ROLLBACK);                  // | || [B.2.2] WIL_FL  ||
  packed = omni_reg_pack_its_local(numa_node, smt_sibling, apic_id, cpu_slot, flags);                                // | || [B.2.2] WIL_MK  ||
  return omni_regbank_write_checked(bank, (int8_t)OMNI_REG_CSR_ITS_LOCAL, packed, priv_mode, cfg);                 // ==| || [B.2.2] WIL_GO  ||
}                                                                                                                    // | || [B.2.2] END_WIL ||
/** @brief Read and unpack @-3 its/local topology CSR word from RegBank cleanly. */                                  // | || [B.2.2] DOC_RIL ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_read_its_local(                              // | || [B.2.2] FN_RIL1 ||
    const omnicode_regbank_t *bank,                                                                                  // | || [B.2.2] FN_RIL2 ||
    uint8_t *OMNI_RESTRICT out_numa,                                                                                 // | || [B.2.2] FN_RIL3 ||
    uint8_t *OMNI_RESTRICT out_smt,                                                                                  // | || [B.2.2] FN_RIL4 ||
    uint16_t *OMNI_RESTRICT out_apic,                                                                                // | || [B.2.2] FN_RIL5 ||
    uint16_t *OMNI_RESTRICT out_cpu_slot,                                                                            // | || [B.2.2] FN_RIL6 ||
    uint16_t *OMNI_RESTRICT out_flags                                                                                // | || [B.2.2] FN_RIL7 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_RIL8 ||
  uint64_t raw = (uint64_t)0U;                                                                                       // | || [B.2.2] RIL_RW  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.2] RIL_C1  ||
      (bank == OMNI_NULL) || !omni_regbank_read(bank, (int8_t)OMNI_REG_CSR_ITS_LOCAL, &raw),                         // | || [B.2.2] RIL_C2  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.2.2] RIL_C3  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.2] RIL_U1  ||
      !omni_reg_unpack_its_local(raw, out_numa, out_smt, out_apic, out_cpu_slot, out_flags),                         // | || [B.2.2] RIL_U2  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.2.2] RIL_U3  ||
  return OMNI_REG_BANK_PROCEED;                                                                                    // ==| || [B.2.2] RIL_OK  ||
}                                                                                                                    // | || [B.2.2] END_RIL ||
/** @brief Supervisor-checked write of packed @-6 yourself/clock monotonic CSR word. */                              // | || [B.2.2] DOC_WYC ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_write_yourself_clock(                        // | || [B.2.2] FN_WYC1 ||
    omnicode_regbank_t *bank,                                                                                        // | || [B.2.2] FN_WYC2 ||
    uint64_t ticks48,                                                                                                // | || [B.2.2] FN_WYC3 ||
    uint16_t flags,                                                                                                  // | || [B.2.2] FN_WYC4 ||
    uint8_t priv_mode,                                                                                               // | || [B.2.2] FN_WYC5 ||
    const omnicode_reg_bank_cfg_t *cfg                                                                               // | || [B.2.2] FN_WYC6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_WYC7 ||
  uint64_t packed;                                                                                                   // | || [B.2.2] WYC_PK  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.2] WYC_C1  ||
      ((ticks48 >> OMNI_REG_YCLK_TICKS_BITS) != (uint64_t)0U)                                                        // | || [B.2.2] WYC_C2  ||
          || ((flags & (uint16_t)(~OMNI_REG_YCLK_FLAG_MASK)) != 0U),                                                 // | || [B.2.2] WYC_C3  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.2.2] WYC_C4  ||
  packed = omni_reg_pack_yourself_clock(ticks48, flags);                                                             // | || [B.2.2] WYC_MK  ||
  return omni_regbank_write_checked(                                                                                 // | || [B.2.2] WYC_GO1 ||
      bank, (int8_t)OMNI_REG_CSR_YOURSELF_CLOCK, packed, priv_mode, cfg);                                          // ==| || [B.2.2] WYC_GO2 ||
}                                                                                                                    // | || [B.2.2] END_WYC ||
/** @brief Read and unpack @-6 yourself/clock monotonic CSR word from RegBank cleanly. */                            // | || [B.2.2] DOC_RYC ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_read_yourself_clock(                         // | || [B.2.2] FN_RYC1 ||
    const omnicode_regbank_t *bank,                                                                                  // | || [B.2.2] FN_RYC2 ||
    uint64_t *OMNI_RESTRICT out_ticks48,                                                                             // | || [B.2.2] FN_RYC3 ||
    uint16_t *OMNI_RESTRICT out_flags                                                                                // | || [B.2.2] FN_RYC4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_RYC5 ||
  uint64_t raw = (uint64_t)0U;                                                                                       // | || [B.2.2] RYC_RW  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.2] RYC_C1  ||
      (bank == OMNI_NULL) || !omni_regbank_read(bank, (int8_t)OMNI_REG_CSR_YOURSELF_CLOCK, &raw),                    // | || [B.2.2] RYC_C2  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.2.2] RYC_C3  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.2.2] RYC_U1  ||
      !omni_reg_unpack_yourself_clock(raw, out_ticks48, out_flags), OMNI_REG_BANK_ROLLBACK);                         // | || [B.2.2] RYC_U2  ||
  return OMNI_REG_BANK_PROCEED;                                                                                    // ==| || [B.2.2] RYC_OK  ||
}                                                                                                                    // | || [B.2.2] END_RYC ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Sub-Word 4..64b, Atomic 128b Pair & DualRail32 Bank Views + Defaults | Z=0 DISPATCH ]---------+ || [B.3] MULTI_LN  ||
// || | DOC: WHAT - Exposes default/fallback_cfg, 4..64b sub-word R/W, atomic pair128, DualRail32 & protocol_status.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods Leaf 0 sub-word/pair128 rules & Floor 2C DualRail32 cleanliness with zero partial tears.   | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 supplies defaults + sub-word R/W; B.3.2 supplies atomic pair128, DualRail32 & protocol_status.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Default/Fallback Policy Cards & 4/8/16/32/64-Bit Sub-Word Bank Read/Write ]------------------------ | || [B.3.1] SUBWORD ||
/** @brief Return active Leaf 1 policy POD populated from Block 2 O.4.2 register bank valves. */                     // | || [B.3.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_reg_bank_cfg_t                                                                 // | || [B.3.1] RET_DCF ||
omni_reg_bank_default_cfg(void) OMNI_NOEXCEPT {                                                                      // | || [B.3.1] FN_DCF  ||
  const omnicode_reg_bank_cfg_t cfg = OMNI_REG_BANK_DEFAULT_CFG;                                                     // | || [B.3.1] MK_DCF  ||
  return cfg;                                                                                                      // ==| || [B.3.1] RET_DC  ||
}                                                                                                                    // | || [B.3.1] END_DCF ||
/** @brief Return pure un-overridden Leaf 1 survival fallback policy POD pinned to O.3 rails. */                     // | || [B.3.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_reg_bank_cfg_t                                                                 // | || [B.3.1] RET_FCF ||
omni_reg_bank_fallback_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] FN_FCF  ||
  const omnicode_reg_bank_cfg_t cfg = OMNI_REG_BANK_FALLBACK_CFG;                                                    // | || [B.3.1] MK_FCF  ||
  return cfg;                                                                                                      // ==| || [B.3.1] RET_FC  ||
}                                                                                                                    // | || [B.3.1] END_FCF ||
/** @brief Read masked 4/8/16/32/64b low lane from RegBank slot without mutating sink on fault. */                   // | || [B.3.1] DOC_RSW ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_read_subword(                                // | || [B.3.1] FN_RSW1 ||
    const omnicode_regbank_t *bank,                                                                                  // | || [B.3.1] FN_RSW2 ||
    int8_t index,                                                                                                    // | || [B.3.1] FN_RSW3 ||
    uint16_t lane_bits,                                                                                              // | || [B.3.1] FN_RSW4 ||
    uint64_t *OMNI_RESTRICT out_val                                                                                  // | || [B.3.1] FN_RSW5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_RSW6 ||
  const enum omnicode_reg_types_status cls = omni_reg_classify_lane_bits(lane_bits, true);                           // | || [B.3.1] RSW_CLS ||
  uint64_t full = (uint64_t)0U;                                                                                      // | || [B.3.1] RSW_FUL ||
  uint64_t mask = OMNI_REG_SUBWORD_MASK64;                                                                           // | || [B.3.1] RSW_MSK ||
  OMNI_TRIPWIRE_GATE(cls != OMNI_REG_TYPES_HALT, OMNI_REG_BANK_HALT);                                                // | || [B.3.1] RSW_HLT ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.1] RSW_BD1 ||
      (cls != OMNI_REG_TYPES_PROCEED) || (lane_bits == (uint16_t)OMNI_REG_PAIR128_BITS)                              // | || [B.3.1] RSW_BD2 ||
          || (out_val == OMNI_NULL) || !omni_regbank_read(bank, index, &full),                                       // | || [B.3.1] RSW_BD3 ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.3.1] RSW_BD4 ||
  if (lane_bits == (uint16_t)OMNI_DUAL_RAIL2_BITS) {                                                                 // | || [B.3.1] RSW_4   ||
    mask = OMNI_REG_SUBWORD_MASK4;                                                                                   // | || [B.3.1] RSW_M4  ||
  } else if (lane_bits == (uint16_t)OMNI_DUAL_RAIL4_BITS) {                                                          // | || [B.3.1] RSW_8   ||
    mask = OMNI_REG_SUBWORD_MASK8;                                                                                   // | || [B.3.1] RSW_M8  ||
  } else if (lane_bits == (uint16_t)OMNI_DUAL_RAIL8_BITS) {                                                          // | || [B.3.1] RSW_16  ||
    mask = OMNI_REG_SUBWORD_MASK16;                                                                                  // | || [B.3.1] RSW_M16 ||
  } else if (lane_bits == (uint16_t)OMNI_DUAL_RAIL16_BITS) {                                                         // | || [B.3.1] RSW_32  ||
    mask = OMNI_REG_SUBWORD_MASK32;                                                                                  // | || [B.3.1] RSW_M32 ||
  }                                                                                                                  // | || [B.3.1] RSW_EM  ||
  *out_val = full & mask;                                                                                            // | || [B.3.1] RSW_WR  ||
  return OMNI_REG_BANK_PROCEED;                                                                                    // ==| || [B.3.1] RSW_OK  ||
}                                                                                                                    // | || [B.3.1] END_RSW ||
/** @brief Write 4/8/16/32/64-bit sub-word with Zero-Upper/Merge, priv & Option 4 checks. */                         // | || [B.3.1] DOC_WSW ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_write_subword(                               // | || [B.3.1] FN_WSW1 ||
    omnicode_regbank_t *bank,                                                                                        // | || [B.3.1] FN_WSW2 ||
    int8_t index,                                                                                                    // | || [B.3.1] FN_WSW3 ||
    uint64_t sub_val,                                                                                                // | || [B.3.1] FN_WSW4 ||
    uint16_t lane_bits,                                                                                              // | || [B.3.1] FN_WSW5 ||
    uint8_t priv_mode,                                                                                               // | || [B.3.1] FN_WSW6 ||
    const omnicode_reg_bank_cfg_t *cfg                                                                               // | || [B.3.1] FN_WSW7 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_WSW8 ||
  omnicode_reg_bank_cfg_t eff = OMNI_REG_BANK_DEFAULT_CFG;                                                           // | || [B.3.1] WSW_EFF ||
  uint64_t old_word = (uint64_t)0U;                                                                                  // | || [B.3.1] WSW_OLD ||
  uint64_t next_word = (uint64_t)0U;                                                                                 // | || [B.3.1] WSW_NXT ||
  enum omnicode_reg_types_status sw_st;                                                                              // | || [B.3.1] WSW_ST  ||
  {                                                                                                                  // | || [B.3.1] WSW_CIF ||
    const enum omnicode_reg_bank_status r_st =                                                                       // | || [B.3.1] WSW_CV1 ||
        omni_reg_bank_resolve_cfg(cfg, &eff, (omnicode_reg_bank_source_t *)OMNI_NULL);                               // | || [B.3.1] WSW_CV2 ||
    OMNI_TRIPWIRE_GATE(r_st != OMNI_REG_BANK_HALT, OMNI_REG_BANK_HALT);                                              // | || [B.3.1] WSW_CHL ||
    OMNI_THROW_IF(r_st < OMNI_REG_BANK_AWAIT, r_st);                                                                 // | || [B.3.1] WSW_CTW ||
  }                                                                                                                  // | || [B.3.1] WSW_CEN ||
  sw_st = omni_reg_classify_lane_bits(lane_bits, true);                                                              // | || [B.3.1] WSW_CLS ||
  OMNI_TRIPWIRE_GATE(sw_st != OMNI_REG_TYPES_HALT, OMNI_REG_BANK_HALT);                                              // | || [B.3.1] WSW_LHL ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.1] WSW_BD1 ||
      (sw_st != OMNI_REG_TYPES_PROCEED) || (lane_bits == (uint16_t)OMNI_REG_PAIR128_BITS)                            // | || [B.3.1] WSW_BD2 ||
          || (bank == OMNI_NULL) || !omni_regbank_read(bank, index, &old_word),                                      // | || [B.3.1] WSW_BD3 ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.3.1] WSW_BD4 ||
  if ((((unsigned int)eff.mode_mask) & (unsigned int)OMNI_REG_BANK_MODE_SUBWORD_PAIR) == 0U) {                       // | || [B.3.1] WSW_MD1 ||
    return OMNI_REG_BANK_AWAIT;                                                                                      // | || [B.3.1] WSW_MDA ||
  }                                                                                                                  // | || [B.3.1] WSW_MDE ||
  sw_st = omni_reg_apply_subword_write(                                                                              // | || [B.3.1] WSW_AP1 ||
      old_word, sub_val, lane_bits, eff.subword_zero_upper != 0U, &next_word);                                       // | || [B.3.1] WSW_AP2 ||
  OMNI_TRIPWIRE_GATE(sw_st != OMNI_REG_TYPES_HALT, OMNI_REG_BANK_HALT);                                              // | || [B.3.1] WSW_AHL ||
  OMNI_THROW_IF(sw_st != OMNI_REG_TYPES_PROCEED, OMNI_REG_BANK_ROLLBACK);                                            // | || [B.3.1] WSW_ATW ||
  return omni_regbank_write_checked(bank, index, next_word, priv_mode, &eff);                                      // ==| || [B.3.1] WSW_COM ||
}                                                                                                                    // | || [B.3.1] END_WSW ||
// || | ---[ B.3.2: Atomic 128-Bit Adjacent Pair R/W, DualRail32 Slot Views & Protocol Status ]-----------------------  | || [B.3.2] PAIR_DR ||
/** @brief Read adjacent same-plane 128-bit register pair cleanly without partial sink writes. */                    // | || [B.3.2] DOC_RP  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_read_pair128(                                // | || [B.3.2] FN_RP1  ||
    const omnicode_regbank_t *bank,                                                                                  // | || [B.3.2] FN_RP2  ||
    int8_t lo_index,                                                                                                 // | || [B.3.2] FN_RP3  ||
    int8_t hi_index,                                                                                                 // | || [B.3.2] FN_RP4  ||
    uint64_t *OMNI_RESTRICT out_lo,                                                                                  // | || [B.3.2] FN_RP5  ||
    uint64_t *OMNI_RESTRICT out_hi                                                                                   // | || [B.3.2] FN_RP6  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RP7  ||
  uint64_t lo_v = (uint64_t)0U;                                                                                      // | || [B.3.2] RP_LO   ||
  uint64_t hi_v = (uint64_t)0U;                                                                                      // | || [B.3.2] RP_HI   ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.2] RP_BD1  ||
      (bank == OMNI_NULL) || (out_lo == OMNI_NULL) || (out_hi == OMNI_NULL)                                          // | || [B.3.2] RP_BD2  ||
          || !omni_reg_pair128_is_valid(lo_index, hi_index),                                                         // | || [B.3.2] RP_BD3  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.3.2] RP_BD4  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.2] RP_RD1  ||
      !omni_regbank_read(bank, lo_index, &lo_v) || !omni_regbank_read(bank, hi_index, &hi_v),                        // | || [B.3.2] RP_RD2  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.3.2] RP_RD3  ||
  *out_lo = lo_v;                                                                                                    // | || [B.3.2] RP_WLO  ||
  *out_hi = hi_v;                                                                                                    // | || [B.3.2] RP_WHI  ||
  return OMNI_REG_BANK_PROCEED;                                                                                    // ==| || [B.3.2] RP_OK   ||
}                                                                                                                    // | || [B.3.2] END_RP  ||
/** @brief Atomically write adjacent same-plane 128b pair (validates both slots before mutating). */                 // | || [B.3.2] DOC_WP  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_write_pair128(                               // | || [B.3.2] FN_WP1  ||
    omnicode_regbank_t *bank,                                                                                        // | || [B.3.2] FN_WP2  ||
    int8_t lo_index,                                                                                                 // | || [B.3.2] FN_WP3  ||
    int8_t hi_index,                                                                                                 // | || [B.3.2] FN_WP4  ||
    uint64_t lo_val,                                                                                                 // | || [B.3.2] FN_WP5  ||
    uint64_t hi_val,                                                                                                 // | || [B.3.2] FN_WP6  ||
    uint8_t priv_mode,                                                                                               // | || [B.3.2] FN_WP7  ||
    const omnicode_reg_bank_cfg_t *cfg                                                                               // | || [B.3.2] FN_WP8  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_WP9  ||
  omnicode_reg_bank_cfg_t eff = OMNI_REG_BANK_DEFAULT_CFG;                                                           // | || [B.3.2] WP_EFF  ||
  const unsigned int req_bits =                                                                                      // | || [B.3.2] WP_RQ1  ||
      (unsigned int)(OMNI_REG_BANK_MODE_STORAGE | OMNI_REG_BANK_MODE_PRIV_OPT4                                       // | || [B.3.2] WP_RQ2A ||
                     | OMNI_REG_BANK_MODE_SUBWORD_PAIR);                                                             // | || [B.3.2] WP_RQ2B ||
  {                                                                                                                  // | || [B.3.2] WP_CIF  ||
    const enum omnicode_reg_bank_status r_st =                                                                       // | || [B.3.2] WP_CV1  ||
        omni_reg_bank_resolve_cfg(cfg, &eff, (omnicode_reg_bank_source_t *)OMNI_NULL);                               // | || [B.3.2] WP_CV2  ||
    OMNI_TRIPWIRE_GATE(r_st != OMNI_REG_BANK_HALT, OMNI_REG_BANK_HALT);                                              // | || [B.3.2] WP_CHL  ||
    OMNI_THROW_IF(r_st < OMNI_REG_BANK_AWAIT, r_st);                                                                 // | || [B.3.2] WP_CTW  ||
  }                                                                                                                  // | || [B.3.2] WP_CEN  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.2] WP_BD1  ||
      (bank == OMNI_NULL) || (priv_mode >= (uint8_t)OMNI_REG_PRIV_MODE_COUNT)                                        // | || [B.3.2] WP_BD2  ||
          || !omni_reg_pair128_is_valid(lo_index, hi_index),                                                         // | || [B.3.2] WP_BD3  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.3.2] WP_BD4  ||
  if ((((unsigned int)eff.mode_mask) & req_bits) != req_bits) {                                                      // | || [B.3.2] WP_MD1  ||
    return OMNI_REG_BANK_AWAIT;                                                                                      // | || [B.3.2] WP_MDA  ||
  }                                                                                                                  // | || [B.3.2] WP_MDE  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.2] WP_PR1  ||
      !omni_reg_can_write_slot(lo_index, priv_mode, eff.guest_csr_readonly != 0U)                                    // | || [B.3.2] WP_PR2  ||
          || !omni_reg_can_write_slot(hi_index, priv_mode, eff.guest_csr_readonly != 0U),                            // | || [B.3.2] WP_PR3  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.3.2] WP_PR4  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.2] WP_O41  ||
      !omni_regbank_option4_word_ok_(lo_index, lo_val, eff.enforce_option4 != 0U)                                    // | || [B.3.2] WP_O42  ||
          || !omni_regbank_option4_word_ok_(hi_index, hi_val, eff.enforce_option4 != 0U),                            // | || [B.3.2] WP_O43  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.3.2] WP_O44  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.2] WP_CM1  ||
      !omni_regbank_write(bank, lo_index, lo_val) || !omni_regbank_write(bank, hi_index, hi_val),                    // | || [B.3.2] WP_CM2  ||
      OMNI_REG_BANK_ROLLBACK);                                                                                       // | || [B.3.2] WP_CM3  ||
  return OMNI_REG_BANK_PROCEED;                                                                                    // ==| || [B.3.2] WP_OK   ||
}                                                                                                                    // | || [B.3.2] END_WP  ||
/** @brief Unpack 32-trit DualRail32 {pos=lo32, neg=hi32} from a 64-bit RegBank slot cleanly. */                     // | || [B.3.2] DOC_RDR ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_read_dual_rail32(                            // | || [B.3.2] FN_RDR1 ||
    const omnicode_regbank_t *bank,                                                                                  // | || [B.3.2] FN_RDR2 ||
    int8_t index,                                                                                                    // | || [B.3.2] FN_RDR3 ||
    omnicode_dual_rail32_t *OMNI_RESTRICT out_rail                                                                   // | || [B.3.2] FN_RDR4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_RDR5 ||
  uint64_t raw = (uint64_t)0U;                                                                                       // | || [B.3.2] RDR_RAW ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.2] RDR_BD1 ||
      (out_rail == OMNI_NULL) || !omni_regbank_read(bank, index, &raw), OMNI_REG_BANK_ROLLBACK);                     // | || [B.3.2] RDR_BD2 ||
  out_rail->pos = (uint32_t)(raw & OMNI_REG_BANK_DR32_LO_MASK);                                                      // | || [B.3.2] RDR_POS ||
  out_rail->neg = (uint32_t)((raw >> OMNI_REG_BANK_DR32_SHIFT) & OMNI_REG_BANK_DR32_LO_MASK);                        // | || [B.3.2] RDR_NEG ||
  return OMNI_REG_BANK_PROCEED;                                                                                    // ==| || [B.3.2] RDR_OK  ||
}                                                                                                                    // | || [B.3.2] END_RDR ||
/** @brief Pack DualRail32 {pos, neg} into a 64b slot, optionally rejecting 11=NULL dirty rails. */                  // | || [B.3.2] DOC_WDR ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_regbank_write_dual_rail32(                           // | || [B.3.2] FN_WDR1 ||
    omnicode_regbank_t *bank,                                                                                        // | || [B.3.2] FN_WDR2 ||
    int8_t index,                                                                                                    // | || [B.3.2] FN_WDR3 ||
    omnicode_dual_rail32_t rail,                                                                                     // | || [B.3.2] FN_WDR4 ||
    bool reject_null,                                                                                                // | || [B.3.2] FN_WDR5 ||
    uint8_t priv_mode,                                                                                               // | || [B.3.2] FN_WDR6 ||
    const omnicode_reg_bank_cfg_t *cfg                                                                               // | || [B.3.2] FN_WDR7 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_WDR8 ||
  omnicode_reg_bank_cfg_t eff = OMNI_REG_BANK_DEFAULT_CFG;                                                           // | || [B.3.2] WDR_EFF ||
  const uint64_t packed =                                                                                            // | || [B.3.2] WDR_PK1 ||
      (((uint64_t)rail.neg) << OMNI_REG_BANK_DR32_SHIFT) | ((uint64_t)rail.pos);                                     // | || [B.3.2] WDR_PK2 ||
  {                                                                                                                  // | || [B.3.2] WDR_CIF ||
    const enum omnicode_reg_bank_status r_st =                                                                       // | || [B.3.2] WDR_CV1 ||
        omni_reg_bank_resolve_cfg(cfg, &eff, (omnicode_reg_bank_source_t *)OMNI_NULL);                               // | || [B.3.2] WDR_CV2 ||
    OMNI_TRIPWIRE_GATE(r_st != OMNI_REG_BANK_HALT, OMNI_REG_BANK_HALT);                                              // | || [B.3.2] WDR_CHL ||
    OMNI_THROW_IF(r_st < OMNI_REG_BANK_AWAIT, r_st);                                                                 // | || [B.3.2] WDR_CTW ||
  }                                                                                                                  // | || [B.3.2] WDR_CEN ||
  if ((((unsigned int)eff.mode_mask) & (unsigned int)OMNI_REG_BANK_MODE_SUBWORD_PAIR) == 0U) {                       // | || [B.3.2] WDR_MD1 ||
    return OMNI_REG_BANK_AWAIT;                                                                                      // | || [B.3.2] WDR_MDA ||
  }                                                                                                                  // | || [B.3.2] WDR_MDE ||
  OMNI_THROW_IF(reject_null && !omni_dual_rail32_is_clean(rail), OMNI_REG_BANK_ROLLBACK);                            // | || [B.3.2] WDR_NUL ||
  return omni_regbank_write_checked(bank, index, packed, priv_mode, &eff);                                         // ==| || [B.3.2] WDR_COM ||
}                                                                                                                    // | || [B.3.2] END_WDR ||
/** @brief Evaluate pure quad-state T4 status (+1/0/-1/-2) over an optional Leaf 1 policy card. */                   // | || [B.3.2] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status                                                           // | || [B.3.2] RET_PRO ||
omni_reg_bank_protocol_status(const omnicode_reg_bank_cfg_t *raw_cfg) OMNI_NOEXCEPT {                                // | || [B.3.2] FN_PRO  ||
  omnicode_reg_bank_cfg_t resolved = OMNI_REG_BANK_DEFAULT_CFG;                                                      // | || [B.3.2] PRO_RES ||
  omnicode_reg_bank_source_t src = OMNI_REG_BANK_SRC_FALLBACK;                                                       // | || [B.3.2] PRO_SRC ||
  return omni_reg_bank_resolve_cfg(raw_cfg, &resolved, &src);                                                      // ==| || [B.3.2] PRO_RET ||
}                                                                                                                    // | || [B.3.2] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_BODY    ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Keeps fast 208B/256B register storage, volatile wipes, guest CSR locks, Option 4       : || [B.4] HUMAN     ||
// ||   :   hygiene & multi-lane sub-word/128-bit/DualRail views cleanly isolated ahead of the name-lookup table.       : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap freestanding Leaf 1 uniting nospec 208B/256B R/W, 224/256B    : || [B.4] ENGINE    ||
// ||   :   strides, Null-Sink-Dominant policy resolution, atomic pair128 writes & DualRail32 slot packing over Leaf 0. : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 1 Bank 4x4 Bench   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Leaf 1 Bank 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]--------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header   : Freestanding Floor 3 Leaf 1 DAR cell (11 pins + 1 wire + Twin-Rail + Proof Sheet).      | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   : 11 OMNI_STATIC_ASSERT pins (208B/256B, align 64, 9984 6T, 0x03 baton) + sec1_always.    | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] : sec2_never_fail() (Null-Sink, Z0, guest RO, Opt4, atomic pair128, DR32) + self_audit.   | || [A.0] ITEM_2    ||
// || | - [A.3]    [ASSERT]   : OMNI_TRIPWIRE + 1x triad_gate_core_ + cfg_triad_gate & preserved bank_triad_gate.       | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   : edge_probe() (strides, clean pair128/DR32, 4-state gate) + DAR_MAP (0x0307..0x030E).    | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    : Twin-Rail si<->cpi, upstreams_ready_ (types 0x01), macro_clarity, audit_verdict & Sheet.| || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      : Dual-Audience WHY & @audit_contract (static_asserts=12) yielding across AUDIT->CLOSING. | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (11 Static Layout/6T/Baton Pins & O(1) Gate) | Z=0 ALWAYS_PASS ]------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 208B offsets, 256B align-64 wrapper, 9984 6T SRAM, 0x02/0x03 baton & 8B/20B POD sizes.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any ABI layout drift, cacheline skew, or Z0_LOCK breach fails compilation across C99..C++23.        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 11 OMNI_STATIC_ASSERT calipers + O(1) omni_reg_bank_sec1_always_pass(allow_injected_proceed). | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (11 pins + O(1) gate clear) | 0=AWAIT (injected hold) | -1/NULL (compile or -2 trap)    | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Eleven Compile-Time RegBank, AlignedRegBank, 6T SRAM, Baton & POD Calipers ]----------------------- | || [A.1.1] CALIPER ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_1A    ||
    sizeof(omnicode_regbank_t) == OMNI_REGBANK_SIZE_BYTES,                                                           // | || [A.1] PIN_1B    ||
    regbank_exact_size_208,                                                                                          // | || [A.1] PIN_1U    ||
    "omnicode_regbank_t must occupy exactly 208 bytes"                                                               // | || [A.1] PIN_1C    ||
);                                                                                                                 // ==| || [A.1] PIN_1E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_2A    ||
    offsetof(omnicode_regbank_t, exec) == OMNI_REGBANK_EXEC_OFFSET,                                                  // | || [A.1] PIN_2B    ||
    regbank_exec_offset_0,                                                                                           // | || [A.1] PIN_2U    ||
    "omnicode_regbank_t.exec must reside at byte offset 0"                                                           // | || [A.1] PIN_2C    ||
);                                                                                                                 // ==| || [A.1] PIN_2E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_3A    ||
    offsetof(omnicode_regbank_t, csr) == OMNI_REGBANK_CSR_OFFSET,                                                    // | || [A.1] PIN_3B    ||
    regbank_csr_offset_104,                                                                                          // | || [A.1] PIN_3U    ||
    "omnicode_regbank_t.csr must reside at byte offset 104"                                                          // | || [A.1] PIN_3C    ||
);                                                                                                                 // ==| || [A.1] PIN_3E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_4A    ||
    offsetof(omnicode_regbank_t, ext) == OMNI_REGBANK_EXT_OFFSET,                                                    // | || [A.1] PIN_4B    ||
    regbank_ext_offset_168,                                                                                          // | || [A.1] PIN_4U    ||
    "omnicode_regbank_t.ext must reside at byte offset 168"                                                          // | || [A.1] PIN_4C    ||
);                                                                                                                 // ==| || [A.1] PIN_4E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_5A    ||
    (sizeof(omnicode_regbank_t) * OMNI_U_CONST(2)) <= OMNI_SECTOR_SIZE_BYTES,                                        // | || [A.1] PIN_5B    ||
    regbank_fits_half_sector,                                                                                        // | || [A.1] PIN_5U    ||
    "omnicode_regbank_t must fit inside half a 512-byte sector"                                                      // | || [A.1] PIN_5C    ||
);                                                                                                                 // ==| || [A.1] PIN_5E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_6A    ||
    (sizeof(omnicode_aligned_regbank_t) == OMNI_REG_BANK_ALIGNED_BYTES)                                              // | || [A.1] PIN_6B1   ||
        && (offsetof(omnicode_aligned_regbank_t, bank) == 0U)                                                        // | || [A.1] PIN_6B2   ||
        && (offsetof(omnicode_aligned_regbank_t, pad) == OMNI_REGBANK_SIZE_BYTES),                                   // | || [A.1] PIN_6B3   ||
    aligned_regbank_exact_256,                                                                                       // | || [A.1] PIN_6U    ||
    "omnicode_aligned_regbank_t must occupy 256B with bank @ 0 and pad @ 208"                                        // | || [A.1] PIN_6C    ||
);                                                                                                                 // ==| || [A.1] PIN_6E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_7A    ||
    (OMNI_ALIGNOF(omnicode_aligned_regbank_t) >= OMNI_REG_CACHELINE_IDEAL_BYTES)                                     // | || [A.1] PIN_7B1   ||
        && ((OMNI_ALIGNOF(omnicode_aligned_regbank_t) & OMNI_REG_BANK_ALIGN64_MASK) == 0U),                          // | || [A.1] PIN_7B2   ||
    aligned_regbank_align_64,                                                                                        // | || [A.1] PIN_7U    ||
    "omnicode_aligned_regbank_t alignment must be a non-zero multiple of 64 bytes"                                   // | || [A.1] PIN_7C    ||
);                                                                                                                 // ==| || [A.1] PIN_7E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_8A    ||
    ((OMNI_REGBANK_SIZE_BYTES * OMNI_ORDER_BYTE_BITS * OMNI_REG_BANK_SRAM_6T_PER_BIT)                                // | || [A.1] PIN_8B1   ||
         == OMNI_REG_BANK_SRAM_6T_TRANSISTORS)                                                                       // | || [A.1] PIN_8B2   ||
        && ((OMNI_REG_BANK_CACHELINES_MIN * OMNI_REG_CACHELINE_MIN_BYTES)                                            // | || [A.1] PIN_8B3   ||
            == OMNI_REG_BANK_STRIDE_MIN_BYTES)                                                                       // | || [A.1] PIN_8B4   ||
        && ((OMNI_REG_BANK_CACHELINES_IDEAL * OMNI_REG_CACHELINE_IDEAL_BYTES)                                        // | || [A.1] PIN_8B5   ||
            == OMNI_REG_BANK_STRIDE_IDEAL_BYTES)                                                                     // | || [A.1] PIN_8B6   ||
        && ((OMNI_REG_BANK_CACHELINES_MAX * OMNI_REG_CACHELINE_MAX_BYTES)                                            // | || [A.1] PIN_8B7   ||
            == OMNI_REG_BANK_STRIDE_IDEAL_BYTES),                                                                    // | || [A.1] PIN_8B8   ||
    regbank_silicon_strides_6t,                                                                                      // | || [A.1] PIN_8U    ||
    "RegBank silicon pins must lock 9984 6T SRAM and 7*32=224 / 4*64=256 / 2*128=256 strides"                        // | || [A.1] PIN_8C    ||
);                                                                                                                 // ==| || [A.1] PIN_8E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_9A    ||
    (OMNI_REG_BANK_LEAF_BIT == OMNI_U_CONST(0x02))                                                                   // | || [A.1] PIN_9B0   ||
        && (OMNI_REG_BANK_BATON_BIT == OMNI_U_CONST(0x02))                                                           // | || [A.1] PIN_9B1   ||
        && (OMNI_REG_BANK_CUMULATIVE_MASK == OMNI_U_CONST(0x03))                                                     // | || [A.1] PIN_9B2   ||
        && (OMNI_REG_BANK_BATON_MASK == OMNI_U_CONST(0x03))                                                          // | || [A.1] PIN_9B3   ||
        && (OMNI_REG_BANK_UPSTREAM_TYPES_MASK == OMNI_U_CONST(0x01)),                                                // | || [A.1] PIN_9B4   ||
    reg_bank_baton_0x03_pin,                                                                                         // | || [A.1] PIN_9U    ||
    "Floor 3 Leaf 1 uniform 4-macro baton must lock 0x02/0x03 over Leaf 0 0x01"                                      // | || [A.1] PIN_9C    ||
);                                                                                                                 // ==| || [A.1] PIN_9E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_AA    ||
    (OMNI_REG_BANK_MODE_Z0_LOCK == OMNI_U_CONST(0x08))                                                               // | || [A.1] PIN_AB1   ||
        && ((OMNI_REG_BANK_DEF_MODE_MASK & OMNI_REG_BANK_MODE_Z0_LOCK) != 0U)                                        // | || [A.1] PIN_AB2   ||
        && (OMNI_REG_BANK_DEF_MODE_MASK <= OMNI_REG_BANK_MODE_ALL),                                                  // | || [A.1] PIN_AB3   ||
    reg_bank_z0_lock_pin,                                                                                            // | || [A.1] PIN_AU    ||
    "Floor 3 Leaf 1 mode corridor must hold 0x08 Z0_LOCK armed within 0x0F ceiling"                                  // | || [A.1] PIN_AC    ||
);                                                                                                                 // ==| || [A.1] PIN_AE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_BA    ||
    (sizeof(omnicode_reg_bank_cfg_t) == OMNI_REG_BANK_CFG_BYTES)                                                     // | || [A.1] PIN_BB1   ||
        && (sizeof(omnicode_reg_bank_flight_card_t) == OMNI_REG_BANK_FLIGHT_CARD_BYTES)                              // | || [A.1] PIN_BB2   ||
        && (OMNI_REG_BANK_HALT < OMNI_REG_BANK_ROLLBACK)                                                             // | || [A.1] PIN_BB3   ||
        && (OMNI_REG_BANK_ROLLBACK < OMNI_REG_BANK_AWAIT)                                                            // | || [A.1] PIN_BB4   ||
        && (OMNI_REG_BANK_AWAIT < OMNI_REG_BANK_PROCEED)                                                             // | || [A.1] PIN_BB5   ||
        && ((int)OMNI_REG_BANK_SRC_FALLBACK == 0)                                                                    // | || [A.1] PIN_BS0   ||
        && ((int)OMNI_REG_BANK_SRC_CONFIG == 1)                                                                      // | || [A.1] PIN_BS1   ||
        && ((int)OMNI_REG_BANK_SRC_DATA == 2)                                                                        // | || [A.1] PIN_BS2   ||
        && ((int)OMNI_REG_BANK_SRC_CONFIG_DATA == 3),                                                                // | || [A.1] PIN_BS3   ||
    reg_bank_pod_and_lattice_pin,                                                                                    // | || [A.1] PIN_BU    ||
    "Floor 3 Leaf 1 PODs must remain 8B/20B and obey strict -2 < -1 < 0 < +1 lattice"                                // | || [A.1] PIN_BC    ||
);                                                                                                                 // ==| || [A.1] PIN_BE    ||
/** @brief Section 1 Always-Pass O(1) caliper verifying active Leaf 1 policy & layout pins. */                       // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status                                                           // | || [A.1.1] RET_S1  ||
omni_reg_bank_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                          // | || [A.1.1] FN_S1   ||
  const omnicode_reg_bank_cfg_t def_c = OMNI_REG_BANK_DEFAULT_CFG;                                                   // | || [A.1.1] S1_DEF  ||
  const bool injected = (OMNI_REG_BANK_CFG_INJECTED > 0);                                                            // | || [A.1.1] S1_INJ  ||
  const enum omnicode_reg_bank_status v_st = omni_reg_bank_validate_cfg(&def_c);                                     // | || [A.1.1] S1_VAL  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.1.1] S1_TRP1 ||
      ((uint32_t)OMNI_PRELUDE_SEALED != 0U) && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U)                               // | || [A.1.1] S1_TRP1A||
          && ((uint32_t)OMNI_REGISTERS_TYPES_SEALED != 0U)                                                           // | || [A.1.1] S1_TRP1B||
          && (v_st >= OMNI_REG_BANK_AWAIT)                                                                           // | || [A.1.1] S1_TRP2 ||
          && (sizeof(omnicode_regbank_t) == OMNI_REGBANK_SIZE_BYTES)                                                 // | || [A.1.1] S1_TRP3 ||
          && (sizeof(omnicode_aligned_regbank_t) == OMNI_REG_BANK_ALIGNED_BYTES),                                    // | || [A.1.1] S1_TRP4 ||
      OMNI_REG_BANK_HALT);                                                                                           // | || [A.1.1] S1_TRP5 ||
  if (injected && !allow_injected_proceed) {                                                                         // | || [A.1.1] S1_AWT1 ||
    return OMNI_REG_BANK_AWAIT;                                                                                      // | || [A.1.1] S1_AWT2 ||
  }                                                                                                                  // | || [A.1.1] S1_AWTE ||
  return v_st;                                                                                                     // ==| || [A.1.1] S1_OK   ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, Opt4, Atomic Pair128 & Scrub) | Z=0 VALIDATE ]-----+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Proves Null-Sink Dominance, Z0 drop, guest CSR RO, Opt4 guards, atomic pair128, DR32 & scrub.       | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms no bad policy, privilege violation, or dirty rail can ever mutate RegBank or caller sinks. | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Runs sec2_never_fail() purely on stack & exposes preserved omni_reg_bank_self_audit(void) cleanly.  | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (all inversion & bank checks pass) | 0=AWAIT (N/A) | -1=RBK (N/A) | NULL=HALT (-2)      | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Non-Destructive Adversarial Inversion, Bank Hygiene & Preserved Self-Audit ]----------------------- | || [A.2.1] FAULTS  ||
/** @brief Section 2 Never-Fail probe proving cfg inversion, Z0 drop, priv/Opt4, pair128 & scrub. */                 // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status                                                           // | || [A.2.1] RET_S2  ||
omni_reg_bank_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_S2   ||
  const omnicode_reg_bank_cfg_t nom = OMNI_REG_BANK_FALLBACK_CFG;                                                    // | || [A.2.1] S2_NOM  ||
  omnicode_reg_bank_cfg_t v_psn = nom;                                                                               // | || [A.2.1] S2_VPS  ||
  omnicode_reg_bank_cfg_t z_psn = nom;                                                                               // | || [A.2.1] S2_ZPS  ||
  omnicode_reg_bank_cfg_t stl_c = nom;                                                                               // | || [A.2.1] S2_STL  ||
  omnicode_reg_bank_cfg_t hi_c = nom;                                                                                // | || [A.2.1] S2_HIC  ||
  omnicode_reg_bank_cfg_t bbl_c = nom;                                                                               // | || [A.2.1] S2_BBL  ||
  omnicode_reg_bank_cfg_t mrg_c = nom;                                                                               // | || [A.2.1] S2_MRG  ||
  omnicode_reg_bank_cfg_t cny_c = nom;                                                                               // | || [A.2.1] S2_CNY  ||
  omnicode_reg_bank_source_t src = OMNI_REG_BANK_SRC_DATA;                                                           // | || [A.2.1] S2_SRC  ||
  omnicode_regbank_t bank;                                                                                           // | || [A.2.1] S2_BNK  ||
  omnicode_aligned_regbank_t abank;                                                                                  // | || [A.2.1] S2_ABK  ||
  uint64_t val = OMNI_REG_BANK_CANARY_U64;                                                                           // | || [A.2.1] S2_VAL  ||
  uint64_t sw_v = OMNI_REG_BANK_CANARY_U64;                                                                          // | || [A.2.1] S2_SWV  ||
  omnicode_dual_rail32_t bad_dr;                                                                                     // | || [A.2.1] S2_BDR  ||
  bool cfg_ok;                                                                                                       // | || [A.2.1] S2_COK  ||
  bool raw_ok;                                                                                                       // | || [A.2.1] S2_ROK  ||
  bool pol_ok;                                                                                                       // | || [A.2.1] S2_POK  ||
  bool adv_ok;                                                                                                       // | || [A.2.1] S2_AOK  ||
  v_psn.version_tag = OMNI_REG_BANK_VOID_REV32;                                                                      // | || [A.2.1] MK_VPS  ||
  z_psn.mode_mask = OMNI_REG_BANK_POISON_NO_Z0_LOCK;                                                                 // | || [A.2.1] MK_ZPS  ||
  stl_c.version_tag = OMNI_REG_BANK_STALE_REV4;                                                                      // | || [A.2.1] MK_STL  ||
  hi_c.mode_mask = OMNI_REG_BANK_POISON_HIGH_MODE;                                                                   // | || [A.2.1] MK_HIC  ||
  bbl_c.enforce_option4 = OMNI_REG_BANK_BAD_BOOL_FLAG;                                                               // | || [A.2.1] MK_BBL  ||
  mrg_c.subword_zero_upper = (uint8_t)0U;                                                                            // | || [A.2.1] MK_MRG  ||
  cny_c.version_tag = OMNI_REG_BANK_CANARY_TAG;                                                                      // | || [A.2.1] MK_CNY  ||
  bad_dr.pos = OMNI_REG_BANK_PROBE_DR32_POS;                                                                         // | || [A.2.1] MK_DRP  ||
  bad_dr.neg = OMNI_REG_BANK_PROBE_DR32_DIRTY;                                                                       // | || [A.2.1] MK_DRN  ||
  cfg_ok = (omni_reg_bank_validate_cfg((const omnicode_reg_bank_cfg_t *)OMNI_NULL)                                   // | || [A.2.1] C_NL1   ||
                == OMNI_REG_BANK_ROLLBACK)                                                                           // | || [A.2.1] C_NL2   ||
      && (omni_reg_bank_validate_cfg(&v_psn) == OMNI_REG_BANK_HALT)                                                  // | || [A.2.1] C_VPS   ||
      && (omni_reg_bank_validate_cfg(&z_psn) == OMNI_REG_BANK_HALT)                                                  // | || [A.2.1] C_ZPS   ||
      && (omni_reg_bank_validate_cfg(&stl_c) == OMNI_REG_BANK_ROLLBACK)                                              // | || [A.2.1] C_STL   ||
      && (omni_reg_bank_validate_cfg(&hi_c) == OMNI_REG_BANK_ROLLBACK)                                               // | || [A.2.1] C_HIC   ||
      && (omni_reg_bank_validate_cfg(&bbl_c) == OMNI_REG_BANK_ROLLBACK)                                              // | || [A.2.1] C_BBL   ||
      && (omni_reg_bank_resolve_cfg(&z_psn, (omnicode_reg_bank_cfg_t *)OMNI_NULL, &src)                              // | || [A.2.1] C_DM1   ||
          == OMNI_REG_BANK_HALT)                                                                                     // | || [A.2.1] C_DM2   ||
      && (omni_reg_bank_resolve_cfg(&nom, (omnicode_reg_bank_cfg_t *)OMNI_NULL, &src)                                // | || [A.2.1] C_DM3   ||
          == OMNI_REG_BANK_ROLLBACK)                                                                                 // | || [A.2.1] C_DM4   ||
      && (omni_reg_bank_resolve_cfg(&stl_c, &cny_c, &src) == OMNI_REG_BANK_ROLLBACK)                                 // | || [A.2.1] C_CN1   ||
      && (cny_c.version_tag == OMNI_REG_BANK_CANARY_TAG)                                                             // | || [A.2.1] C_CN2   ||
      && (src == OMNI_REG_BANK_SRC_DATA);                                                                            // | || [A.2.1] C_CN3   ||
  omni_regbank_init(&bank);                                                                                          // | || [A.2.1] R_INIT  ||
  omni_aligned_regbank_init(&abank);                                                                                 // | || [A.2.1] A_INIT  ||
  raw_ok = omni_regbank_write(&bank, (int8_t)OMNI_REG_NONE, OMNI_REG_BANK_PROBE_Z0_VAL)                              // | || [A.2.1] R_Z0W   ||
      && omni_regbank_read(&bank, (int8_t)OMNI_REG_NONE, &val) && (val == (uint64_t)0U)                              // | || [A.2.1] R_Z0R   ||
      && omni_regbank_write(&bank, (int8_t)OMNI_REG_IT, OMNI_REG_BANK_PROBE_IT_VAL)                                  // | || [A.2.1] R_ITW   ||
      && omni_regbank_read(&bank, (int8_t)OMNI_REG_IT, &val) && (val == OMNI_REG_BANK_PROBE_IT_VAL)                  // | || [A.2.1] R_ITR   ||
      && omni_regbank_write(&bank, (int8_t)OMNI_REG_CLOCK, OMNI_REG_BANK_PROBE_CSR_VAL)                              // | || [A.2.1] R_CKW   ||
      && omni_regbank_read(&bank, (int8_t)OMNI_REG_CLOCK, &val)                                                      // | || [A.2.1] R_CKR1  ||
      && (val == OMNI_REG_BANK_PROBE_CSR_VAL)                                                                        // | || [A.2.1] R_CKR2  ||
      && omni_regbank_write(&bank, (int8_t)OMNI_REG_US, OMNI_REG_BANK_PROBE_EXT_VAL)                                 // | || [A.2.1] R_EXW   ||
      && omni_regbank_read(&bank, (int8_t)OMNI_REG_US, &val) && (val == OMNI_REG_BANK_PROBE_EXT_VAL)                 // | || [A.2.1] R_EXR   ||
      && !omni_regbank_read(&bank, OMNI_REG_TYPES_OOB_POS14, &val)                                                   // | || [A.2.1] R_OB1   ||
      && !omni_regbank_read(&bank, OMNI_REG_TYPES_OOB_NEG14, &val)                                                   // | || [A.2.1] R_OB2   ||
      && !omni_regbank_write((omnicode_regbank_t *)OMNI_NULL, (int8_t)OMNI_REG_IT, (uint64_t)1U)                     // | || [A.2.1] R_NL1   ||
      && !omni_regbank_read((const omnicode_regbank_t *)OMNI_NULL, (int8_t)OMNI_REG_IT, &val)                        // | || [A.2.1] R_NL2   ||
      && omni_aligned_regbank_write(&abank, (int8_t)OMNI_REG_THIS, OMNI_REG_BANK_PROBE_ALN_VAL)                      // | || [A.2.1] A_WR    ||
      && omni_aligned_regbank_read(&abank, (int8_t)OMNI_REG_THIS, &val)                                              // | || [A.2.1] A_RD1   ||
      && (val == OMNI_REG_BANK_PROBE_ALN_VAL);                                                                       // | || [A.2.1] A_RD2   ||
  pol_ok = (omni_regbank_write_checked(                                                                              // | || [A.2.1] P_Z0G1  ||
                &bank, (int8_t)OMNI_REG_NONE, OMNI_REG_BANK_PROBE_Z0_VAL,                                            // | || [A.2.1] P_Z0G2  ||
                (uint8_t)OMNI_REG_PRIV_GUEST, &nom) == OMNI_REG_BANK_PROCEED)                                        // | || [A.2.1] P_Z0G3  ||
      && (omni_regbank_write_checked(                                                                                // | || [A.2.1] P_GRO1  ||
              &bank, (int8_t)OMNI_REG_US, OMNI_REG_BANK_PROBE_IT_VAL,                                                // | || [A.2.1] P_GRO2  ||
              (uint8_t)OMNI_REG_PRIV_GUEST, &nom) == OMNI_REG_BANK_ROLLBACK)                                         // | || [A.2.1] P_GRO3  ||
      && omni_regbank_read(&bank, (int8_t)OMNI_REG_US, &val) && (val == OMNI_REG_BANK_PROBE_EXT_VAL)                 // | || [A.2.1] P_GRO4  ||
      && (omni_regbank_write_checked(                                                                                // | || [A.2.1] P_C4D1  ||
              &bank, (int8_t)OMNI_REG_WHOSE, OMNI_REG_TYPES_PROBE_CAP48_DIRTY,                                       // | || [A.2.1] P_C4D2  ||
              (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom) == OMNI_REG_BANK_ROLLBACK)                                    // | || [A.2.1] P_C4D3  ||
      && (omni_regbank_write_checked(                                                                                // | || [A.2.1] P_BSD1  ||
              &bank, (int8_t)OMNI_REG_THEM, OMNI_REG_TYPES_PROBE_BUS_DIRTY,                                          // | || [A.2.1] P_BSD2  ||
              (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom) == OMNI_REG_BANK_ROLLBACK)                                    // | || [A.2.1] P_BSD3  ||
      && (omni_regbank_write_checked(                                                                                // | || [A.2.1] P_BSV1  ||
              &bank, (int8_t)OMNI_REG_THEM, OMNI_REG_SUBWORD_MASK64,                                                 // | || [A.2.1] P_BSV2  ||
              (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom) == OMNI_REG_BANK_ROLLBACK)                                    // | || [A.2.1] P_BSV3  ||
      && (omni_regbank_write_checked(                                                                                // | || [A.2.1] P_C4C1  ||
              &bank, (int8_t)OMNI_REG_WHOSE, OMNI_REG_TYPES_PROBE_CAP48_CLEAN,                                       // | || [A.2.1] P_C4C2  ||
              (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom) == OMNI_REG_BANK_PROCEED)                                     // | || [A.2.1] P_C4C3  ||
      && (omni_regbank_write_checked(                                                                                // | || [A.2.1] P_BSC1  ||
              &bank, (int8_t)OMNI_REG_THEM, OMNI_REG_TYPES_PROBE_BUS_CLEAN,                                          // | || [A.2.1] P_BSC2  ||
              (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom) == OMNI_REG_BANK_PROCEED);                                    // | || [A.2.1] P_BSC3  ||
  adv_ok = (omni_regbank_write_checked(                                                                              // | || [A.2.1] SW_SD1  ||
                &bank, (int8_t)OMNI_REG_IT, OMNI_REG_TYPES_PROBE_OLD_WORD,                                           // | || [A.2.1] SW_SD2  ||
                (uint8_t)OMNI_REG_PRIV_GUEST, &nom) == OMNI_REG_BANK_PROCEED)                                        // | || [A.2.1] SW_SD3  ||
      && (omni_regbank_write_subword(                                                                                // | || [A.2.1] SW_MR1  ||
              &bank, (int8_t)OMNI_REG_IT, OMNI_REG_TYPES_PROBE_SUB_VAL,                                              // | || [A.2.1] SW_MR2  ||
              (uint16_t)OMNI_DUAL_RAIL4_BITS, (uint8_t)OMNI_REG_PRIV_GUEST, &mrg_c)                                  // | || [A.2.1] SW_MR3  ||
          == OMNI_REG_BANK_PROCEED)                                                                                  // | || [A.2.1] SW_MR4  ||
      && omni_regbank_read(&bank, (int8_t)OMNI_REG_IT, &val)                                                         // | || [A.2.1] SW_MR5  ||
      && (val == ((OMNI_REG_TYPES_PROBE_OLD_WORD & (~OMNI_REG_SUBWORD_MASK8))                                        // | || [A.2.1] SW_MR6  ||
                  | (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK8)))                                        // | || [A.2.1] SW_MR7  ||
      && (omni_regbank_write_subword(                                                                                // | || [A.2.1] SW_ZU1  ||
              &bank, (int8_t)OMNI_REG_IT, OMNI_REG_TYPES_PROBE_SUB_VAL,                                              // | || [A.2.1] SW_ZU2  ||
              (uint16_t)OMNI_DUAL_RAIL8_BITS, (uint8_t)OMNI_REG_PRIV_GUEST, &nom)                                    // | || [A.2.1] SW_ZU3  ||
          == OMNI_REG_BANK_PROCEED)                                                                                  // | || [A.2.1] SW_ZU4  ||
      && (omni_regbank_read_subword(                                                                                 // | || [A.2.1] SW_RD1  ||
              &bank, (int8_t)OMNI_REG_IT, (uint16_t)OMNI_DUAL_RAIL8_BITS, &sw_v)                                     // | || [A.2.1] SW_RD2  ||
          == OMNI_REG_BANK_PROCEED)                                                                                  // | || [A.2.1] SW_RD2B ||
      && (sw_v == (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK16))                                          // | || [A.2.1] SW_RD3  ||
      && (omni_regbank_write_pair128(                                                                                // | || [A.2.1] PR_XP1  ||
              &bank, (int8_t)OMNI_REG_WHOSE, (int8_t)OMNI_REG_ANY,                                                   // | || [A.2.1] PR_XP2  ||
              OMNI_REG_TYPES_PROBE_CAP48_CLEAN, OMNI_REG_BANK_PROBE_PAIR_HI,                                         // | || [A.2.1] PR_XP3  ||
              (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom) == OMNI_REG_BANK_ROLLBACK)                                    // | || [A.2.1] PR_XP4  ||
      && (omni_regbank_write_pair128(                                                                                // | || [A.2.1] PR_TR1  ||
              &bank, (int8_t)OMNI_REG_THEM, (int8_t)OMNI_REG_WHOSE,                                                  // | || [A.2.1] PR_TR2  ||
              (uint64_t)0U, OMNI_REG_TYPES_PROBE_CAP48_DIRTY,                                                        // | || [A.2.1] PR_TR3  ||
              (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom) == OMNI_REG_BANK_ROLLBACK)                                    // | || [A.2.1] PR_TR4  ||
      && omni_regbank_read(&bank, (int8_t)OMNI_REG_THEM, &val)                                                       // | || [A.2.1] PR_TR5  ||
      && (val == OMNI_REG_TYPES_PROBE_BUS_CLEAN)                                                                     // | || [A.2.1] PR_TR6  ||
      && (omni_regbank_write_dual_rail32(                                                                            // | || [A.2.1] DR_BD1  ||
              &bank, (int8_t)OMNI_REG_IT, bad_dr, true, (uint8_t)OMNI_REG_PRIV_GUEST, &nom)                          // | || [A.2.1] DR_BD2  ||
          == OMNI_REG_BANK_ROLLBACK);                                                                                // | || [A.2.1] DR_BD3  ||
  {                                                                                                                  // | || [A.2.1] CSR_OPN ||
    uint8_t c_nm = 0U;                                                                                               // | || [A.2.1] CSR_NM  ||
    uint8_t c_sm = 0U;                                                                                               // | || [A.2.1] CSR_SM  ||
    uint16_t c_ap = 0U;                                                                                              // | || [A.2.1] CSR_AP  ||
    uint16_t c_cp = 0U;                                                                                              // | || [A.2.1] CSR_CP  ||
    uint16_t c_fl = 0U;                                                                                              // | || [A.2.1] CSR_FL  ||
    uint64_t c_tk = (uint64_t)0U;                                                                                    // | || [A.2.1] CSR_TK  ||
    uint16_t c_yf = 0U;                                                                                              // | || [A.2.1] CSR_YF  ||
    const uint16_t lf = (uint16_t)(OMNI_REG_ITS_LOCAL_FLAG_ONLINE | OMNI_REG_ITS_LOCAL_FLAG_BSP);                    // | || [A.2.1] CSR_LF  ||
    const uint16_t yf = (uint16_t)(OMNI_REG_YCLK_FLAG_MONOTONIC | OMNI_REG_YCLK_FLAG_CALIBRATED);                    // | || [A.2.1] CSR_YCF ||
    pol_ok = pol_ok                                                                                                  // | || [A.2.1] CSR_PK0 ||
        && (omni_regbank_write_its_local(                                                                            // | || [A.2.1] CSR_ILG ||
                &bank, 1U, 2U, 7U, 3U, lf, (uint8_t)OMNI_REG_PRIV_GUEST, &nom)                                       // | || [A.2.1] CSR_IG2 ||
            == OMNI_REG_BANK_ROLLBACK)                                                                               // | || [A.2.1] CSR_IG3 ||
        && (omni_regbank_write_its_local(                                                                            // | || [A.2.1] CSR_ILD ||
                &bank, 1U, 2U, 7U, 3U, (uint16_t)0x0100U, (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom)                   // | || [A.2.1] CSR_ID2 ||
            == OMNI_REG_BANK_ROLLBACK)                                                                               // | || [A.2.1] CSR_ID3 ||
        && (omni_regbank_write_its_local(                                                                            // | || [A.2.1] CSR_ILS ||
                &bank, 1U, 2U, 7U, 3U, lf, (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom)                                  // | || [A.2.1] CSR_IS2 ||
            == OMNI_REG_BANK_PROCEED)                                                                                // | || [A.2.1] CSR_IS3 ||
        && (omni_regbank_read_its_local(&bank, &c_nm, &c_sm, &c_ap, &c_cp, &c_fl)                                    // | || [A.2.1] CSR_ILR ||
            == OMNI_REG_BANK_PROCEED)                                                                                // | || [A.2.1] CSR_IR2 ||
        && (c_nm == 1U) && (c_sm == 2U) && (c_ap == 7U) && (c_cp == 3U) && (c_fl == lf)                              // | || [A.2.1] CSR_IR3 ||
        && (omni_regbank_write_yourself_clock(                                                                       // | || [A.2.1] CSR_YCG ||
                &bank, (uint64_t)123456U, yf, (uint8_t)OMNI_REG_PRIV_GUEST, &nom)                                    // | || [A.2.1] CSR_YG2 ||
            == OMNI_REG_BANK_ROLLBACK)                                                                               // | || [A.2.1] CSR_YG3 ||
        && (omni_regbank_write_yourself_clock(                                                                       // | || [A.2.1] CSR_YCO ||
                &bank, ((uint64_t)1U << OMNI_REG_YCLK_TICKS_BITS), yf,                                               // | || [A.2.1] CSR_YO2 ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom) == OMNI_REG_BANK_ROLLBACK)                                  // | || [A.2.1] CSR_YO3 ||
        && (omni_regbank_write_yourself_clock(                                                                       // | || [A.2.1] CSR_YCS ||
                &bank, (uint64_t)123456U, yf, (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &nom)                               // | || [A.2.1] CSR_YS2 ||
            == OMNI_REG_BANK_PROCEED)                                                                                // | || [A.2.1] CSR_YS3 ||
        && (omni_regbank_read_yourself_clock(&bank, &c_tk, &c_yf) == OMNI_REG_BANK_PROCEED)                          // | || [A.2.1] CSR_YCR ||
        && (c_tk == (uint64_t)123456U) && (c_yf == yf);                                                              // | || [A.2.1] CSR_YR2 ||
  }                                                                                                                  // | || [A.2.1] CSR_CLS ||
  omni_regbank_scrub(&bank);                                                                                         // | || [A.2.1] SCR_BN  ||
  omni_aligned_regbank_reset(&abank);                                                                                // | || [A.2.1] SCR_AB  ||
  adv_ok = adv_ok && omni_regbank_read(&bank, (int8_t)OMNI_REG_IT, &val) && (val == (uint64_t)0U)                    // | || [A.2.1] SCR_C1  ||
      && omni_aligned_regbank_read(&abank, (int8_t)OMNI_REG_THIS, &val) && (val == (uint64_t)0U)                     // | || [A.2.1] SCR_C2  ||
      && omni_regbank_ct_equal(&bank, &abank.bank)                                                                   // | || [A.2.1] SCR_EQ1 ||
      && !omni_regbank_ct_equal(&bank, (const omnicode_regbank_t *)OMNI_NULL)                                        // | || [A.2.1] SCR_EQ2 ||
      && omni_aligned_regbank_pad_is_zero(&abank)                                                                    // | || [A.2.1] SCR_PZ1 ||
      && !omni_aligned_regbank_pad_is_zero((const omnicode_aligned_regbank_t *)OMNI_NULL);                           // | || [A.2.1] SCR_PZ2 ||
  {                                                                                                                  // | || [A.2.1] ATT_OPN ||
    uint8_t fp_a[OMNI_SHA256_DIGEST_BYTES];                                                                          // | || [A.2.1] ATT_FPA ||
    uint8_t fp_b[OMNI_SHA256_DIGEST_BYTES];                                                                          // | || [A.2.1] ATT_FPB ||
    const uint64_t h0 = omni_regbank_fnv1a64(&bank);                                                                 // | || [A.2.1] ATT_H0  ||
    const uint32_t c0 = omni_regbank_crc32c(&bank);                                                                  // | || [A.2.1] ATT_C0  ||
    abank.pad[0] = (uint8_t)1U;                                                                                      // | || [A.2.1] ATT_PD1 ||
    adv_ok = adv_ok && !omni_aligned_regbank_pad_is_zero(&abank)                                                     // | || [A.2.1] ATT_PD2 ||
        && (h0 != (uint64_t)0U) && (h0 == omni_regbank_fnv1a64(&abank.bank))                                         // | || [A.2.1] ATT_FNV ||
        && (omni_regbank_fnv1a64((const omnicode_regbank_t *)OMNI_NULL) == (uint64_t)0U)                             // | || [A.2.1] ATT_FNL ||
        && (c0 != (uint32_t)0U) && (c0 == omni_regbank_crc32c(&abank.bank))                                          // | || [A.2.1] ATT_CRC ||
        && (omni_regbank_crc32c((const omnicode_regbank_t *)OMNI_NULL) == (uint32_t)0U)                              // | || [A.2.1] ATT_CNL ||
        && omni_regbank_fingerprint(&bank, fp_a) && omni_regbank_fingerprint(&abank.bank, fp_b)                      // | || [A.2.1] ATT_FP1 ||
        && omni_ct_bytes_eq(fp_a, fp_b, sizeof(fp_a))                                                                // | || [A.2.1] ATT_FP2 ||
        && !omni_regbank_fingerprint((const omnicode_regbank_t *)OMNI_NULL, fp_a);                                   // | || [A.2.1] ATT_FPN ||
    omni_aligned_regbank_scrub(&abank);                                                                              // | || [A.2.1] ATT_SCB ||
  }                                                                                                                  // | || [A.2.1] ATT_END ||
  OMNI_TRIPWIRE_GATE(cfg_ok && raw_ok && pol_ok && adv_ok, OMNI_REG_BANK_HALT);                                      // | || [A.2.1] S2_TRP  ||
  return OMNI_REG_BANK_PROCEED;                                                                                    // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Preserved Leaf 1 RegBank self-audit uniting Sec 1 pins & Sec 2 inversion checks. */                       // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_reg_bank_self_audit(void) OMNI_NOEXCEPT {                                     // | || [A.2.1] FN_SA   ||
  return (omni_reg_bank_sec1_always_pass(true) >= OMNI_REG_BANK_AWAIT)                                               // | || [A.2.1] SA_1    ||
      && (omni_reg_bank_sec2_never_fail() == OMNI_REG_BANK_PROCEED);                                               // ==| || [A.2.1] SA_2    ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Triad Gates & Compile Tripwire | AUDIT --> CLOSING ]-----------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Locks 12th compile pin (OMNI_TRIPWIRE), 1x triad_gate_core_, cfg gate & preserved bank_triad_gate.  | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact registers.h / test call contract while adding full 4-Signal Quad policy gating.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Emits OMNI_TRIPWIRE + internal core gate + public cfg_triad_gate & preserved bank_triad_gate.       | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (val!=0 / full 0x0F) | 0=AWAIT (0/Z0/narrow) | -1=RBK (OOB/bad) | NULL=HALT (-2)        | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire, 1x Core Policy Gate & Preserved Bank Slot Triad Gate ]---------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (sizeof(omnicode_regbank_t) == OMNI_REGBANK_SIZE_BYTES)                                                          // | || [A.3.1] WIRE_2  ||
        && (sizeof(omnicode_aligned_regbank_t) == OMNI_REG_BANK_ALIGNED_BYTES)                                       // | || [A.3.1] WIRE_3  ||
        && (OMNI_REG_BANK_INTERFACE_REV == OMNI_U_CONST(5)),                                                         // | || [A.3.1] WIRE_4  ||
    reg_bank_208b_wire,                                                                                              // | || [A.3.1] WIRE_U  ||
    "Tripwire: Floor 3 registers/bank.h must lock 208B RegBank, 256B AlignedRegBank & Rev 5"                         // | || [A.3.1] WIRE_C  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_E  ||
/** @brief Internal 1x-eval Leaf 1 triad gate resolving optional policy POD under pre-checked s2. */                 // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_reg_bank_triad_gate_core_(                           // | || [A.3.1] FN_TGC1 ||
    const omnicode_reg_bank_cfg_t *cfg,                                                                              // | || [A.3.1] FN_TGC2 ||
    omnicode_reg_bank_source_t caller_src,                                                                           // | || [A.3.1] FN_TGCS ||
    bool s2_ok,                                                                                                      // | || [A.3.1] FN_TGC3 ||
    omnicode_reg_bank_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [A.3.1] FN_TGC4 ||
    omnicode_reg_bank_source_t *OMNI_RESTRICT out_src                                                                // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  omnicode_reg_bank_cfg_t local_cfg = OMNI_REG_BANK_DEFAULT_CFG;                                                     // | || [A.3.1] TGC_LCF ||
  omnicode_reg_bank_source_t local_src = OMNI_REG_BANK_SRC_FALLBACK;                                                 // | || [A.3.1] TGC_LSR ||
  enum omnicode_reg_bank_status res_st;                                                                              // | || [A.3.1] TGC_ST  ||
  OMNI_TRIPWIRE_GATE(s2_ok, OMNI_REG_BANK_HALT);                                                                     // | || [A.3.1] TGC_S2  ||
  res_st = omni_reg_bank_resolve_cfg_from(cfg, caller_src, &local_cfg, &local_src);                                  // | || [A.3.1] TGC_RES ||
  OMNI_TRIPWIRE_GATE(res_st != OMNI_REG_BANK_HALT, OMNI_REG_BANK_HALT);                                              // | || [A.3.1] TGC_HLT ||
  OMNI_THROW_IF(res_st == OMNI_REG_BANK_ROLLBACK, OMNI_REG_BANK_ROLLBACK);                                           // | || [A.3.1] TGC_RBK ||
  if (out_cfg != OMNI_NULL) { *out_cfg = local_cfg; }                                                                // | || [A.3.1] TGC_WCF ||
  if (out_src != OMNI_NULL) { *out_src = local_src; }                                                                // | || [A.3.1] TGC_WSR ||
  OMNI_CLEAR_IF(res_st == OMNI_REG_BANK_PROCEED, OMNI_REG_BANK_PROCEED);                                             // | || [A.3.1] TGC_CLR ||
  return OMNI_REG_BANK_AWAIT;                                                                                      // ==| || [A.3.1] TGC_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Evaluate optional Leaf 1 bank policy POD through 4-Signal Quad (+1/0/-1/-2). */                           // | || [A.3.1] DOC_CTG ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status                                                           // | || [A.3.1] RET_CTG ||
omni_reg_bank_cfg_triad_gate(const omnicode_reg_bank_cfg_t *cfg) OMNI_NOEXCEPT {                                     // | || [A.3.1] FN_CTG  ||
  return omni_reg_bank_triad_gate_core_(                                                                             // | || [A.3.1] CTG_1   ||
      cfg, OMNI_REG_BANK_SRC_DATA,                                                                                   // | || [A.3.1] CTG_1S  ||
      omni_reg_bank_sec2_never_fail() == OMNI_REG_BANK_PROCEED,                                                      // | || [A.3.1] CTG_2   ||
      (omnicode_reg_bank_cfg_t *)OMNI_NULL, (omnicode_reg_bank_source_t *)OMNI_NULL);                              // ==| || [A.3.1] CTG_3   ||
}                                                                                                                    // | || [A.3.1] END_CTG ||
/** @brief Preserved bank slot probe: +1 non-zero, 0 zero/Z0, -1 bad ptr/OOB, -2 audit fault. */                     // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline int omni_reg_bank_triad_gate(                                                           // | || [A.3.1] FN_TG1  ||
    const omnicode_regbank_t *bank,                                                                                  // | || [A.3.1] FN_TG2  ||
    int8_t index                                                                                                     // | || [A.3.1] FN_TG3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TG4  ||
  uint64_t val = (uint64_t)0U;                                                                                       // | || [A.3.1] TG_VAL  ||
  OMNI_TRIPWIRE_GATE(omni_reg_bank_self_audit(), (int)OMNI_REG_BANK_HALT);                                           // | || [A.3.1] TG_WIRE ||
  OMNI_THROW_IF(!omni_regbank_read(bank, index, &val), (int)OMNI_REG_BANK_ROLLBACK);                                 // | || [A.3.1] TG_THW  ||
  return OMNI_CATCH_OR(val != (uint64_t)0U, (int)OMNI_REG_BANK_PROCEED, (int)OMNI_REG_BANK_AWAIT);                 // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Edge Probe & DAR_MAP | Z=0 EMERGENCE ]----------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes 224/256B strides, 7/4/2 cachelines, clean pair128/DualRail32 & 4-state gate + DAR_MAP 1..4.  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 1 storage feeds table.h, registers.h & Rust bank.rs parity with zero edge drift.      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Runs stack-only omni_reg_bank_edge_probe() & links registers.toml 0x0307..0x030E across A.1..A.4.   | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (edge probes clear) | 0=AWAIT (narrowed) | -1=ROLLBACK (0xF9) | NULL=HALT (0xF3)        | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Stride, Pair128, DualRail32 & 4-State Gate Emergence Probe ]-------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe checking strides, pair128, DualRail32 & 4-state triad gate. */                  // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status                                                           // | || [A.4.1] RET_EP  ||
omni_reg_bank_edge_probe(void) OMNI_NOEXCEPT {                                                                       // | || [A.4.1] FN_EP   ||
  const omnicode_reg_bank_cfg_t flb_c = OMNI_REG_BANK_FALLBACK_CFG;                                                  // | || [A.4.1] EP_FLB  ||
  const omnicode_reg_bank_cfg_t def_c = OMNI_REG_BANK_DEFAULT_CFG;                                                   // | || [A.4.1] EP_DEF  ||
  omnicode_reg_bank_cfg_t nrw_c = flb_c;                                                                             // | || [A.4.1] EP_NRW  ||
  omnicode_reg_bank_cfg_t bad_c = flb_c;                                                                             // | || [A.4.1] EP_BAD  ||
  omnicode_reg_bank_cfg_t psn_c = flb_c;                                                                             // | || [A.4.1] EP_PSN  ||
  omnicode_regbank_t bank;                                                                                           // | || [A.4.1] EP_BNK  ||
  uint64_t r_lo = (uint64_t)0U;                                                                                      // | || [A.4.1] EP_RLO  ||
  uint64_t r_hi = (uint64_t)0U;                                                                                      // | || [A.4.1] EP_RHI  ||
  omnicode_dual_rail32_t dr_in;                                                                                      // | || [A.4.1] EP_DRI  ||
  omnicode_dual_rail32_t dr_out;                                                                                     // | || [A.4.1] EP_DRO  ||
  bool stride_ok;                                                                                                    // | || [A.4.1] EP_SOK  ||
  bool view_ok;                                                                                                      // | || [A.4.1] EP_VOK  ||
  bool gate_ok;                                                                                                      // | || [A.4.1] EP_GOK  ||
  nrw_c.mode_mask = OMNI_REG_BANK_NARROWED_MODE;                                                                     // | || [A.4.1] MK_NRW  ||
  bad_c.version_tag = OMNI_REG_BANK_STALE_REV4;                                                                      // | || [A.4.1] MK_BAD  ||
  psn_c.mode_mask = OMNI_REG_BANK_POISON_NO_Z0_LOCK;                                                                 // | || [A.4.1] MK_PSN  ||
  dr_in.pos = OMNI_REG_BANK_PROBE_DR32_POS;                                                                          // | || [A.4.1] MK_DRP  ||
  dr_in.neg = OMNI_REG_BANK_PROBE_DR32_NEG;                                                                          // | || [A.4.1] MK_DRN  ||
  dr_out.pos = (uint32_t)0U;                                                                                         // | || [A.4.1] MK_OP   ||
  dr_out.neg = (uint32_t)0U;                                                                                         // | || [A.4.1] MK_ON   ||
  omni_regbank_init(&bank);                                                                                          // | || [A.4.1] EP_INI  ||
  stride_ok =                                                                                                        // | || [A.4.1] ST_1    ||
      (omni_regbank_aligned_stride((uint16_t)OMNI_REG_CACHELINE_MIN_BYTES)                                           // | || [A.4.1] ST_2    ||
           == (uint16_t)OMNI_REG_BANK_STRIDE_MIN_BYTES)                                                              // | || [A.4.1] ST_3    ||
      && (omni_regbank_aligned_stride((uint16_t)OMNI_REG_CACHELINE_IDEAL_BYTES)                                      // | || [A.4.1] ST_4    ||
          == (uint16_t)OMNI_REG_BANK_STRIDE_IDEAL_BYTES)                                                             // | || [A.4.1] ST_5    ||
      && (omni_regbank_aligned_stride((uint16_t)OMNI_REG_CACHELINE_MAX_BYTES)                                        // | || [A.4.1] ST_6    ||
          == (uint16_t)OMNI_REG_BANK_STRIDE_IDEAL_BYTES)                                                             // | || [A.4.1] ST_7    ||
      && (omni_regbank_aligned_stride(OMNI_REG_BANK_BAD_CL48) == (uint16_t)0U)                                       // | || [A.4.1] ST_8    ||
      && (omni_regbank_aligned_stride(OMNI_REG_BANK_BAD_CL96) == (uint16_t)0U)                                       // | || [A.4.1] ST_9    ||
      && (omni_regbank_cacheline_count((uint16_t)OMNI_REG_CACHELINE_MIN_BYTES)                                       // | || [A.4.1] CL_1    ||
          == (uint8_t)OMNI_REG_BANK_CACHELINES_MIN)                                                                  // | || [A.4.1] CL_2    ||
      && (omni_regbank_cacheline_count((uint16_t)OMNI_REG_CACHELINE_IDEAL_BYTES)                                     // | || [A.4.1] CL_3    ||
          == (uint8_t)OMNI_REG_BANK_CACHELINES_IDEAL)                                                                // | || [A.4.1] CL_4    ||
      && (omni_regbank_cacheline_count((uint16_t)OMNI_REG_CACHELINE_MAX_BYTES)                                       // | || [A.4.1] CL_5    ||
          == (uint8_t)OMNI_REG_BANK_CACHELINES_MAX)                                                                  // | || [A.4.1] CL_6    ||
      && (omni_regbank_cacheline_count(OMNI_REG_BANK_BAD_CL48) == (uint8_t)0U);                                      // | || [A.4.1] CL_7    ||
  view_ok = (omni_regbank_write_pair128(                                                                             // | || [A.4.1] VW_P1   ||
                 &bank, (int8_t)OMNI_REG_IT, (int8_t)OMNI_REG_I,                                                     // | || [A.4.1] VW_P2   ||
                 OMNI_REG_BANK_PROBE_PAIR_LO, OMNI_REG_BANK_PROBE_PAIR_HI,                                           // | || [A.4.1] VW_P3   ||
                 (uint8_t)OMNI_REG_PRIV_GUEST, &flb_c) == OMNI_REG_BANK_PROCEED)                                     // | || [A.4.1] VW_P4   ||
      && (omni_regbank_read_pair128(&bank, (int8_t)OMNI_REG_IT, (int8_t)OMNI_REG_I, &r_lo, &r_hi)                    // | || [A.4.1] VW_P5   ||
          == OMNI_REG_BANK_PROCEED)                                                                                  // | || [A.4.1] VW_P6   ||
      && (r_lo == OMNI_REG_BANK_PROBE_PAIR_LO) && (r_hi == OMNI_REG_BANK_PROBE_PAIR_HI)                              // | || [A.4.1] VW_P7   ||
      && (omni_regbank_write_pair128(                                                                                // | || [A.4.1] VW_O1   ||
              &bank, (int8_t)OMNI_REG_THEM, (int8_t)OMNI_REG_WHOSE,                                                  // | || [A.4.1] VW_O2   ||
              OMNI_REG_TYPES_PROBE_BUS_CLEAN, OMNI_REG_TYPES_PROBE_CAP48_CLEAN,                                      // | || [A.4.1] VW_O3   ||
              (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &flb_c) == OMNI_REG_BANK_PROCEED)                                   // | || [A.4.1] VW_O4   ||
      && (omni_regbank_read_pair128(                                                                                 // | || [A.4.1] VW_O5A  ||
              &bank, (int8_t)OMNI_REG_THEM, (int8_t)OMNI_REG_WHOSE, &r_lo, &r_hi)                                    // | || [A.4.1] VW_O5B  ||
          == OMNI_REG_BANK_PROCEED)                                                                                  // | || [A.4.1] VW_O6   ||
      && (r_lo == OMNI_REG_TYPES_PROBE_BUS_CLEAN) && (r_hi == OMNI_REG_TYPES_PROBE_CAP48_CLEAN)                      // | || [A.4.1] VW_O7   ||
      && (omni_regbank_write_dual_rail32(                                                                            // | || [A.4.1] VW_D1   ||
              &bank, (int8_t)OMNI_REG_YOU, dr_in, true, (uint8_t)OMNI_REG_PRIV_GUEST, &flb_c)                        // | || [A.4.1] VW_D2   ||
          == OMNI_REG_BANK_PROCEED)                                                                                  // | || [A.4.1] VW_D3   ||
      && (omni_regbank_read_dual_rail32(&bank, (int8_t)OMNI_REG_YOU, &dr_out)                                        // | || [A.4.1] VW_D4A  ||
          == OMNI_REG_BANK_PROCEED)                                                                                  // | || [A.4.1] VW_D4B  ||
      && (dr_out.pos == dr_in.pos) && (dr_out.neg == dr_in.neg)                                                      // | || [A.4.1] VW_D5   ||
      && (omni_reg_bank_protocol_status(&def_c) >= OMNI_REG_BANK_AWAIT)                                              // | || [A.4.1] VW_PS1  ||
      && (omni_reg_bank_protocol_status((const omnicode_reg_bank_cfg_t *)OMNI_NULL)                                  // | || [A.4.1] VW_PS2  ||
          == OMNI_REG_BANK_AWAIT);                                                                                   // | || [A.4.1] VW_PS3  ||
  {                                                                                                                  // | || [A.4.1] GT_BLK  ||
    omnicode_reg_bank_cfg_t *const n_cfg = (omnicode_reg_bank_cfg_t *)OMNI_NULL;                                     // | || [A.4.1] N_CFG   ||
    omnicode_reg_bank_source_t *const n_src = (omnicode_reg_bank_source_t *)OMNI_NULL;                               // | || [A.4.1] N_SRC   ||
    const enum omnicode_reg_bank_status s_nom =                                                                      // | || [A.4.1] GT_NM1  ||
        omni_reg_bank_triad_gate_core_(&flb_c, OMNI_REG_BANK_SRC_DATA, true, n_cfg, n_src);                          // | || [A.4.1] GT_NM2  ||
    const enum omnicode_reg_bank_status s_nrw =                                                                      // | || [A.4.1] GT_NW1  ||
        omni_reg_bank_triad_gate_core_(&nrw_c, OMNI_REG_BANK_SRC_DATA, true, n_cfg, n_src);                          // | || [A.4.1] GT_NW2  ||
    const enum omnicode_reg_bank_status s_bad =                                                                      // | || [A.4.1] GT_BD1  ||
        omni_reg_bank_triad_gate_core_(&bad_c, OMNI_REG_BANK_SRC_DATA, true, n_cfg, n_src);                          // | || [A.4.1] GT_BD2  ||
    const enum omnicode_reg_bank_status s_psn =                                                                      // | || [A.4.1] GT_PS1  ||
        omni_reg_bank_triad_gate_core_(&psn_c, OMNI_REG_BANK_SRC_DATA, true, n_cfg, n_src);                          // | || [A.4.1] GT_PS2  ||
    gate_ok = (s_nom == OMNI_REG_BANK_PROCEED) && (s_nrw == OMNI_REG_BANK_AWAIT)                                     // | || [A.4.1] GT_OK1  ||
        && (s_bad == OMNI_REG_BANK_ROLLBACK) && (s_psn == OMNI_REG_BANK_HALT);                                       // | || [A.4.1] GT_OK2  ||
  }                                                                                                                  // | || [A.4.1] GT_END  ||
  OMNI_TRIPWIRE_GATE(stride_ok && view_ok && gate_ok, OMNI_REG_BANK_HALT);                                           // | || [A.4.1] EP_TRP  ||
  return OMNI_REG_BANK_PROCEED;                                                                                    // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: 4-Signal Quad & DAR Fault-Localization Map (data/abi/error_codes/registers.toml 0x0305..0x030A) ]-- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 RBK) | NULL:TRIPWIRE (0xF3 HALT)       | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=bank.h:O.3..O.4 | res=R20 | code=T0.F3.BANK.ERR_DISARMED_Z0_LOCK | 0xF3             | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=bank.h:B.1..B.2 | res=R10 | code=T0.F3.BANK.ERR_GUEST_CSR_PRIVILEGE | 0xF4          | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=bank.h:B.2..B.3 | res=R15 | code=T0.F3.BANK.ERR_BUS_PTR_ALIGNMENT | 0xF8            | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=table+regs+rs   | res=R5  | code=T0.F3.BANK.ERR_PAIR128_OR_CAP48_OOB | 0xF9         | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), CPI- Macro clarity (Leaf 0 0x01) & live VALID/SOUND sheet.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) decoupled from Micro -SI request control.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_from_ground, upstreams_ready_ & audit_verdict cleanly.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI register bank control state into its CPI- clarity signal. */                              // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_cpi_signal                                                       // | || [A.5.1] RET_S2C ||
omni_reg_bank_si_to_cpi(enum omnicode_reg_bank_status st) OMNI_NOEXCEPT {                                            // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_REG_BANK_PROCEED, OMNI_REG_BANK_CPI_CLEAR);                                               // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_REG_BANK_AWAIT) {                                                                                   // | || [A.5.1] S2C_A   ||
    return OMNI_REG_BANK_CPI_CATCH;                                                                                  // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_REG_BANK_ROLLBACK, OMNI_REG_BANK_CPI_THROW);                                              // | || [A.5.1] S2C_THW ||
  return OMNI_REG_BANK_CPI_TRIP;                                                                                   // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI register bank control value. */                     // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status                                                           // | || [A.5.1] RET_C2S ||
omni_reg_bank_cpi_to_si(enum omnicode_reg_bank_cpi_signal sig) OMNI_NOEXCEPT {                                       // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_REG_BANK_CPI_CLEAR, OMNI_REG_BANK_PROCEED);                                              // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_REG_BANK_CPI_CATCH) {                                                                              // | || [A.5.1] C2S_K   ||
    return OMNI_REG_BANK_AWAIT;                                                                                      // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_REG_BANK_CPI_THROW, OMNI_REG_BANK_ROLLBACK);                                             // | || [A.5.1] C2S_RBK ||
  return OMNI_REG_BANK_HALT;                                                                                       // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_cpi_signal                                                       // | || [A.5.1] RET_MFG ||
omni_reg_bank_macro_from_ground(enum omnicode_reg_bank_status s_ground) OMNI_NOEXCEPT {                              // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_REG_BANK_CFG_INJECTED > 0);                                                            // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_REG_BANK_PROCEED) && injected) {                                                             // | || [A.5.1] MFG_IF  ||
    return OMNI_REG_BANK_CPI_CATCH;                                                                                  // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_reg_bank_si_to_cpi(s_ground);                                                                        // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Live upstream gate checking prelude 0xFF, codes 0x01, trit 0x0F & Leaf 0 types 0x01. */                   // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_reg_bank_upstreams_ready_(void) OMNI_NOEXCEPT {                               // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_REG_TYPES_UPSTREAM_PRELUDE_MASK)                      // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_TRIT_SEALED != 0U)                                                                          // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_TRIT_ACTIVE_MASK == (uint32_t)OMNI_REG_TYPES_UPSTREAM_TRIT_MASK)                            // | || [A.5.1] UPR_5   ||
      && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U)                                                                     // | || [A.5.1] UPR_5B  ||
      && ((uint32_t)OMNI_INTEGRITY_ACTIVE_MASK == (uint32_t)OMNI_INTEGRITY_MASK_ALL)                                 // | || [A.5.1] UPR_5C  ||
      && ((uint32_t)OMNI_REGISTERS_TYPES_SEALED == OMNI_U_CONST(1))                                                  // | || [A.5.1] UPR_6   ||
      && ((uint32_t)OMNI_REG_TYPES_BATON_MASK == (uint32_t)OMNI_REG_BANK_UPSTREAM_TYPES_MASK)                        // | || [A.5.1] UPR_7   ||
      && omni_reg_types_is_ready();                                                                                // ==| || [A.5.1] UPR_8   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro CPI- perceptual clarity across Leaf 0 upstream & sections 1, 2 & 4. */                     // | || [A.5.1] DOC_MC  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_cpi_signal                                                       // | || [A.5.1] RET_MC  ||
omni_reg_bank_macro_clarity(void) OMNI_NOEXCEPT {                                                                    // | || [A.5.1] FN_MC   ||
  const bool up_ok = omni_reg_bank_upstreams_ready_();                                                               // | || [A.5.1] MC_UP   ||
  enum omnicode_reg_bank_status s1;                                                                                  // | || [A.5.1] MC_S1   ||
  enum omnicode_reg_bank_status s2;                                                                                  // | || [A.5.1] MC_S2   ||
  enum omnicode_reg_bank_status s4;                                                                                  // | || [A.5.1] MC_S4   ||
  if (!up_ok) {                                                                                                      // | || [A.5.1] MC_UIF  ||
    return OMNI_REG_BANK_CPI_TRIP;                                                                                   // | || [A.5.1] MC_UTRP ||
  }                                                                                                                  // | || [A.5.1] MC_UEN  ||
  s1 = omni_reg_bank_sec1_always_pass(true);                                                                         // | || [A.5.1] MC_R1   ||
  s2 = omni_reg_bank_sec2_never_fail();                                                                              // | || [A.5.1] MC_R2   ||
  s4 = omni_reg_bank_edge_probe();                                                                                   // | || [A.5.1] MC_R4   ||
  return omni_reg_bank_macro_from_ground(                                                                            // | || [A.5.1] MC_RT1  ||
      omni_reg_bank_t4_meet(s1, omni_reg_bank_t4_meet(s2, s4)));                                                   // ==| || [A.5.1] MC_RT2  ||
}                                                                                                                    // | || [A.5.1] END_MC  ||
/** @brief Synthesize Macro CPI- ground clarity with Micro -SI triad gate into final T4 verdict. */                  // | || [A.5.1] DOC_AV  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status                                                           // | || [A.5.1] RET_AV  ||
omni_reg_bank_audit_verdict(const omnicode_reg_bank_cfg_t *cfg) OMNI_NOEXCEPT {                                      // | || [A.5.1] FN_AV   ||
  const bool up_ok = omni_reg_bank_upstreams_ready_();                                                               // | || [A.5.1] AV_UP   ||
  enum omnicode_reg_bank_status s1;                                                                                  // | || [A.5.1] AV_S1   ||
  enum omnicode_reg_bank_status s2;                                                                                  // | || [A.5.1] AV_S2   ||
  enum omnicode_reg_bank_status s3;                                                                                  // | || [A.5.1] AV_S3   ||
  enum omnicode_reg_bank_status s4;                                                                                  // | || [A.5.1] AV_S4   ||
  enum omnicode_reg_bank_cpi_signal macro_cpi;                                                                       // | || [A.5.1] AV_MC   ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_REG_BANK_HALT);                                                                     // | || [A.5.1] AV_UHL  ||
  s1 = omni_reg_bank_sec1_always_pass(true);                                                                         // | || [A.5.1] AV_R1   ||
  s2 = omni_reg_bank_sec2_never_fail();                                                                              // | || [A.5.1] AV_R2   ||
  s3 = omni_reg_bank_triad_gate_core_(                                                                               // | || [A.5.1] AV_R3A  ||
      cfg, OMNI_REG_BANK_SRC_DATA, s2 == OMNI_REG_BANK_PROCEED,                                                      // | || [A.5.1] AV_R3B  ||
      (omnicode_reg_bank_cfg_t *)OMNI_NULL, (omnicode_reg_bank_source_t *)OMNI_NULL);                                // | || [A.5.1] AV_R3C  ||
  s4 = omni_reg_bank_edge_probe();                                                                                   // | || [A.5.1] AV_R4   ||
  macro_cpi = omni_reg_bank_macro_from_ground(                                                                       // | || [A.5.1] AV_M1   ||
      omni_reg_bank_t4_meet(s1, omni_reg_bank_t4_meet(s2, s4)));                                                     // | || [A.5.1] AV_M2   ||
  return omni_reg_bank_t4_meet(omni_reg_bank_cpi_to_si(macro_cpi), s3);                                            // ==| || [A.5.1] AV_RET  ||
}                                                                                                                    // | || [A.5.1] END_AV  ||
// || | ---[ A.5.2: Valid + Sound Convergence Proof Sheet ]-----------------------------------------------------------  | || [A.5.2] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5.2] PS_SECS ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5.2] PS_ST   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies all 26 register pockets pack cleanly into 208B (and 256B aligned), slot 0     : || [A.6] HUMAN     ||
// ||   :   stays clean zero, guest CSR writes bounce safely, and dirty Option 4 / DualRail words never corrupt RAM.    : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Freestanding Leaf 1 DAR cell locking 11 static pins, 1 tripwire,        : || [A.6] ENGINE    ||
// ||   :   1x triad_gate_core_, Leaf 0 upstream readiness (0x01), Twin-Rail arbiter & DAR_MAP (0x0307..0x030E).        : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=registers | subsystems=3 | archetype=c_header_abi                     : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=12 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | signal_quad=true | t4_tripwires=true | t4_conditions=true                : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true                : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ bounds_checked=true | dar_cell=true | zero_heap=true | non_destructive=true                  : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ no_leak=true | omni_null=true                                                                : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 1 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 1 closing port (baton 0x03 -> table.h).      | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Register Bank Execution & 20B Flight Card | Z=0 EXECUTION ]--------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x03 passes only after 208B/256B bank, Z0, Option 4, pair128 & Leaf 0 (0x01) clear.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks Leaf 0 upstream live, runs sec1..sec4 strictly 1x & projects Macro CPI- ground clarity.| || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 1 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_reg_bank_flight_card_resolved_(                      // | || [C.1.1] FN_FCR1 ||
    const omnicode_reg_bank_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FCR2 ||
    omnicode_reg_bank_source_t caller_src,                                                                           // | || [C.1.1] FN_FCRS ||
    omnicode_reg_bank_flight_card_t *OMNI_RESTRICT out_card,                                                         // | || [C.1.1] FN_FCR3 ||
    omnicode_reg_bank_cfg_t *OMNI_RESTRICT out_res,                                                                  // | || [C.1.1] FN_FCR4 ||
    omnicode_reg_bank_source_t *OMNI_RESTRICT out_src                                                                // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_reg_bank_cfg_t res_cfg = OMNI_REG_BANK_DEFAULT_CFG;                                                       // | || [C.1.1] RES_CF  ||
  omnicode_reg_bank_source_t res_src = OMNI_REG_BANK_SRC_FALLBACK;                                                   // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_reg_bank_upstreams_ready_();                                                               // | || [C.1.1] UP_OK   ||
  enum omnicode_reg_bank_status s1;                                                                                  // | || [C.1.1] VAR_S1  ||
  enum omnicode_reg_bank_status s2;                                                                                  // | || [C.1.1] VAR_S2  ||
  enum omnicode_reg_bank_status s3;                                                                                  // | || [C.1.1] VAR_S3  ||
  enum omnicode_reg_bank_status s4;                                                                                  // | || [C.1.1] VAR_S4  ||
  enum omnicode_reg_bank_cpi_signal macro_cpi;                                                                       // | || [C.1.1] VAR_MC  ||
  enum omnicode_reg_bank_status macro_st;                                                                            // | || [C.1.1] VAR_MS  ||
  enum omnicode_reg_bank_status final_st;                                                                            // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_reg_bank_sec1_always_pass(true), OMNI_REG_BANK_HALT);                               // | || [C.1.1] RUN_S1  ||
  s2 = omni_reg_bank_sec2_never_fail();                                                                              // | || [C.1.1] RUN_S2  ||
  s3 = omni_reg_bank_triad_gate_core_(                                                                               // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_REG_BANK_PROCEED, &res_cfg, &res_src);                                             // | || [C.1.1] RUN_S3B ||
  s4 = omni_reg_bank_edge_probe();                                                                                   // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_reg_bank_macro_from_ground(                                                                               // | || [C.1.1] RUN_MC3 ||
          omni_reg_bank_t4_meet(s1, omni_reg_bank_t4_meet(s2, s4))),                                                 // | || [C.1.1] RUN_MC4 ||
      OMNI_REG_BANK_CPI_TRIP);                                                                                       // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_reg_bank_cpi_to_si(macro_cpi);                                                                     // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(                                                                                          // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_reg_bank_t4_meet(macro_st, s3), OMNI_REG_BANK_HALT);                                               // | || [C.1.1] TWIN_M2 ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_reg_bank_t4_meet(final_st, OMNI_REG_BANK_ROLLBACK);                                                  // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_REG_BANK_AWAIT)) {                                                                  // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_REG_BANK_CUMULATIVE_MASK;                                                             // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_R1   ||
      *out_res = res_cfg;                                                                                            // | || [C.1.1] WR_R2   ||
    }                                                                                                                // | || [C.1.1] WR_RE   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_S1   ||
      *out_src = res_src;                                                                                            // | || [C.1.1] WR_S2   ||
    }                                                                                                                // | || [C.1.1] WR_SE   ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_REG_BANK_INTERFACE_REV;                                                   // | || [C.1.1] ST_REV  ||
  out_card->regbank_bytes = (uint16_t)OMNI_REGBANK_SIZE_BYTES;                                                       // | || [C.1.1] ST_BNK  ||
  out_card->aligned_bytes = (uint16_t)OMNI_REG_BANK_STRIDE_IDEAL_BYTES;                                              // | || [C.1.1] ST_ALN  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_REG_TYPES_BATON_MASK;                                                      // | || [C.1.1] ST_UPM  ||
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
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_reg_bank_flight_card_from(                           // | || [C.1.1] FN_FCF1 ||
    const omnicode_reg_bank_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FCF2 ||
    omnicode_reg_bank_source_t caller_src,                                                                           // | || [C.1.1] FN_FCFS ||
    omnicode_reg_bank_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] FN_FCF3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF4 ||
  return omni_reg_bank_flight_card_resolved_(cfg, caller_src, out_card,                                              // | || [C.1.1] FCF_DL1 ||
      (omnicode_reg_bank_cfg_t *)OMNI_NULL, (omnicode_reg_bank_source_t *)OMNI_NULL);                              // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 1 20B Flight Card joining Macro CPI- clarity, Micro -SI & 0x01 upstream. */                 // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_reg_bank_flight_card(                                // | || [C.1.1] FN_FC1  ||
    const omnicode_reg_bank_cfg_t *cfg,                                                                              // | || [C.1.1] FN_FC2  ||
    omnicode_reg_bank_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_reg_bank_flight_card_from(cfg, OMNI_REG_BANK_SRC_DATA, out_card);                                    // ==| || [C.1.1] FC_DL   ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_reg_bank_execute_from(                               // | || [C.1.1] FN_EF1  ||
    const omnicode_reg_bank_cfg_t *cfg,                                                                              // | || [C.1.1] FN_EF2  ||
    omnicode_reg_bank_source_t caller_src,                                                                           // | || [C.1.1] FN_EFS  ||
    omnicode_reg_bank_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] FN_EF3  ||
    omnicode_reg_bank_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EF4  ||
    omnicode_reg_bank_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_reg_bank_flight_card_t card;                                                                              // | || [C.1.1] EX_CRD  ||
  omnicode_reg_bank_cfg_t res_cfg = OMNI_REG_BANK_DEFAULT_CFG;                                                       // | || [C.1.1] EX_RCF  ||
  omnicode_reg_bank_source_t res_src = OMNI_REG_BANK_SRC_FALLBACK;                                                   // | || [C.1.1] EX_RSR  ||
  const enum omnicode_reg_bank_status card_st =                                                                      // | || [C.1.1] EX_BL1  ||
      omni_reg_bank_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                               // | || [C.1.1] EX_BL2  ||
  enum omnicode_reg_bank_status final_st;                                                                            // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_REG_BANK_HALT);                                             // | || [C.1.1] EX_WHL  ||
    final_st = omni_reg_bank_t4_meet(card_st, OMNI_REG_BANK_ROLLBACK);                                               // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_REG_BANK_HALT, OMNI_REG_BANK_ROLLBACK);                                                       // | || [C.1.1] EX_NM2  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_NW1  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_NW2  ||
    }                                                                                                                // | || [C.1.1] EX_NWE  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_RW1  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_RW2  ||
    }                                                                                                                // | || [C.1.1] EX_RWE  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [C.1.1] EX_WS1  ||
    *out_src = res_src;                                                                                              // | || [C.1.1] EX_WS2  ||
  }                                                                                                                  // | || [C.1.1] EX_WSE  ||
  if (out_card != OMNI_NULL) {                                                                                       // | || [C.1.1] EX_WC1  ||
    *out_card = card;                                                                                                // | || [C.1.1] EX_WC2  ||
  }                                                                                                                  // | || [C.1.1] EX_WCE  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect closing gate: routes through Block 4 Flight Card before Body commit. */                   // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_reg_bank_status omni_reg_bank_execute(                                    // | || [C.1.1] FN_EX1  ||
    const omnicode_reg_bank_cfg_t *cfg,                                                                              // | || [C.1.1] FN_EX2  ||
    omnicode_reg_bank_cfg_t *OMNI_RESTRICT out_cfg,                                                                  // | || [C.1.1] FN_EX3  ||
    omnicode_reg_bank_source_t *OMNI_RESTRICT out_src,                                                               // | || [C.1.1] FN_EX4  ||
    omnicode_reg_bank_flight_card_t *OMNI_RESTRICT out_card                                                          // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_reg_bank_execute_from(cfg, OMNI_REG_BANK_SRC_DATA, out_cfg, out_src, out_card);                      // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 1 Flight Card commits baton 0x03 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_reg_bank_is_ready(void) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_RDY  ||
  const omnicode_reg_bank_cfg_t act_cfg = OMNI_REG_BANK_DEFAULT_CFG;                                                 // | || [C.1.1] RDY_CF  ||
  omnicode_reg_bank_flight_card_t card;                                                                              // | || [C.1.1] RDY_CD  ||
  const enum omnicode_reg_bank_status st = omni_reg_bank_flight_card(&act_cfg, &card);                               // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_REG_BANK_AWAIT)                                                                                 // | || [C.1.1] RDY_OK1 ||
      && (card.regbank_bytes == (uint16_t)OMNI_REGBANK_SIZE_BYTES)                                                   // | || [C.1.1] RDY_OK2 ||
      && (card.aligned_bytes == (uint16_t)OMNI_REG_BANK_STRIDE_IDEAL_BYTES)                                          // | || [C.1.1] RDY_OK3 ||
      && (card.upstream_mask == (uint8_t)OMNI_REG_TYPES_BATON_MASK)                                                  // | || [C.1.1] RDY_OK4 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK5 ||
      && (card.baton_mask == (uint8_t)OMNI_REG_BANK_CUMULATIVE_MASK);                                              // ==| || [C.1.1] RDY_OK6 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 208B/256B bank & 0x01 ok; baton 0x03 )      | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, narrowed or subword hold; b=0x03 )    | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, priv, Opt4 or pair128; b=0 )    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> Z0_LOCK off, 0xF3/void or Leaf 0 0x01 upstream breach )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 1 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives table.h, registers.h, readers/ & ASM TUs verifiable bank identity and clean C++ closure.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[table.h, registers.h, readers/, registers/bank.rs]  | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 3 Leaf 1 identity seal matching Block 1 @id. */                                   // | || [C.3.1] DOC_ID  ||
#define OMNI_REG_BANK_HEADER_ID "omnicode.track0.bedrock.registers.bank.h"                                           // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 3 Leaf 1 Block 5 completion latch (1 = sealed, ASM-safe). */                           // | || [C.3.1] DOC_SL  ||
#define OMNI_REGISTERS_BANK_SEALED OMNI_U_CONST(1)                                                                 // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all 26 register pockets (208B & 256B aligned), Z0  : || [C.5] HUMAN     ||
// ||   :   zero-lock, guest CSR locks, Option 4 guards & pair128/DualRail lanes hold before handing baton 0x03 onward. : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Leaf 0 (0x01) readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly ahead of table.h.        : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, 208B/256B bank & 0x01 ok, baton 0x03 out.         : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, narrowed or subword hold rests clean. : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, priv, Opt4, pair128 or null sink refused.  : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; Z0_LOCK off, 0xF3/void or Leaf 0 0x01 upstream breach locked.    : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key John 13:35 (open:WEB) [C109.186[+-++-]]                                                  : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_BANK_H */
