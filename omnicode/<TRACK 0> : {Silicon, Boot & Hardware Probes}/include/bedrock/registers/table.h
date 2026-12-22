// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 3 Leaf 2 RegisterTable ABI | [Z:+1] META   || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 27-slot/54-token ABI, seams & invariants.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 3 Leaf 2 brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/registers/table.h                  | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.registers.table.h                                                        | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 3 Leaf 2 (27-Slot RegisterTable POD, ROM Seed, Verifier & Comparators)   | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_registers_leaf_2                                                         | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Silicon ABI (`omnicode_reg_table_t` 3264B 27-slot / 54-token contract)          | || [M.4] SYSTEM    ||
// || | @role          Own PlaneSpec/RegSpec/RegTable PODs, ROM Seed, 3^3 Tribble Prover, Lookups & 8B/20B Flight Cards | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 3 Leaf 2 RegisterTable Contract)        | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(27) ROM seed & token lookup, O(1) nospec index lookup, O(27^2) 54-token/13-pair parity prover  | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_pod | asm_safe                                                      | || [EXT] FORMAT    ||
// || | @width_ladder  4B PlaneSpec | 120B RegSpec | 3264B RegTable (27x54 Tokens) | 8B Cfg / 20B Card                  | || [EXT] LADDER    ||
// || | @envelope      27 slots (-13..+13) | 13 pairs | 54 tokens | MODE=0x08..0x0F | BATON=0x04/0x07                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:registers subsystem:table subsystems:3 class:c_header floor:3 leaf:2                      | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude/bytes.h, registers/{types,bank}.h (0x03) | out: registers.h, readers/, table.rs      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero scan/ dependency; bounds-checks 4/8/16B caps & proves 3^3=27 tribble decode bijection.   | || [M.6] INVAR 2   ||
// || |                3. Strict OMNI_REG_TABLE_* namespace (zero collision with sentinels/table.h) & baton 0x04/0x07.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Samuel 21:16                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "And Ishbibenob, which was of the sons of the giant, the weight of whose spear weighed three hundred..."    : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web John 4:6                                                                                       : || [Z:-1] WEB (+1) ||
// ||   :   "Jacob's well was there. Jesus therefore, being tired from his journey, sat down by the well. It was about" : || [Z:-1] LIGHT    ||
// ||   : @principle     Seed, verify, and compare all 27 register descriptors byte-for-byte with zero scan coupling    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d0bf59faa8a34319ff173af9:9b66cfd107a345480dd3671964a6c08e420140100d7ea903      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Builds and checks the full 27-slot register blueprint table (all 54 Pronoun + Alias  : || [M.8] HUMAN     ||
// ||   :     names, offsets & multi-CPU targets) so disk schemas and runtime pockets match without guesswork.          : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 3 Leaf 2 owning 4B/120B/3264B table PODs, ROM seed,      : || [M.8] ENGINE    ||
// ||   :     bounds-checked comparators, 3^3 tribble bijection prover & 8B/20B Twin-Rail Flight Cards over bank.h.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 4B/120B/3264B POD pins, 54-token/3^3 symmetry, W^X & V2 seal locked; yielding X -> Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Table PODs, Policy & 8B/20B Cards  | [Z:+1] THRESH || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & RegisterTable Map (class=c_header | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header : Freestanding Floor 3 Leaf 2 RegisterTable contract (ASM + C99..C23 + C++11..23).          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] Header Once-Guard     : Doxygen @file brief & OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H lock.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] Lower Leaf Firewall   : Mounts prelude/bytes.h + registers/{types,bank}.h (0x03) + extern "C". | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] ASM-Safe & POD Pins   : 4/8/16B caps, 4/120/3264B PODs, 4 modes, 0x04/0x07 baton & probes.     | || [O.0] ITEM_3    ||
// || | - [O.4]    Config Seam, Clamps & PODs  : 4 clamped valves, preserved Table/Seed PODs & 8B/20B Twin-Rail Cards.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Posture : Everyday/Systems model & @intake_posture yielding across OPENING->BODY.| || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Header Documentation & Idempotent Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Locks OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H once-guard ahead of lower Floor 3 leaves.           | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees idempotent inclusion under registers.h staged passes (0x00 -> 0x01 -> 0x03 -> 0x07).     | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Defines once-guard macro to 1 with single-line Doxygen @file brief cleanly before O.2.              | || [O.1] DOC_HOW   ||
/** @file table.h Track 0 Floor 3 Leaf 2 27-Slot RegisterTable POD, ROM Seed, Verifier & Parity. */                  // | || [O.1] DOC_FILE  ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H                                                                    // | || [O.1] ONCE_IF   ||
/** @brief Header once-guard latch preventing duplicate Track 0 Floor 3 Leaf 2 mounting. */                          // | || [O.1] DOC_ONCE  ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H 1                                                                  // | || [PIN] ONCE_GRD  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0 Bytes & Floor 3 Lower Leaves Firewall (Zero scan/) | Z=0 FIREWALL ]----------------------------+ || [REQ] O.2 FENCE ||
// || | DOC: WHAT - Mounts prelude/bytes.h + registers/{types,bank}.h (0x03) and opens !__ASSEMBLER__ extern "C".       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Leaf 2 strictly above Leaf 1 with zero scan/, readers/, or sentinels/table.h coupling.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes bytes.h, types.h, bank.h first, then opens C++ extern "C" fence closed cleanly in C.3.2.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude/bytes.h"                                                                                   // | || [O.2] BYTES_H   ||
#include "bedrock/registers/types.h"                                                                                 // | || [O.2] TYPES_H   ||
#include "bedrock/registers/bank.h"                                                                                  // | || [O.2] BANK_H    ||
#include "bedrock/integrity/integrity.h"                                                                             // | || [O.2] INTEGR_H  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] EXTERN_IF ||
extern "C" {                                                                                                         // | || [C++] LINKAGE   ||
#endif                                                                                                               // | || [C++] END_IF    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] END_GUARD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: ASM-Safe Table Caps, POD Geometry, 4-Lane Modes, Baton & Probe Sentinels | Z=0 AXIOMS ]----------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, 4/8/16B string caps, 4/120/3264B PODs, 4 modes, 0x04/0x07 baton & all named probes.     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero bare numeric literals reach Block 3 or Block 4; strict OMNI_REG_TABLE_* prevents collisions.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 exports ASM-safe macros; O.3.2 mirrors hoverable axioms & typed fault/canary probes.          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Caps, POD Footprints, 4-Lane Modes & Uniform 4-Macro Leaf 2 Baton ]----------------------- | || [O.3.1] ASM_PIN ||
/** @brief Canonical Track 0 Floor 3 Leaf 2 RegisterTable ABI revision (Rev 5). */                                   // | || [O.3.1] DOC_REV ||
#define OMNI_REG_TABLE_INTERFACE_REV OMNI_U_CONST(5)                                                               // ==| || [PIN] REV=5     ||
/** @brief Fixed capacity (4 B) for 3-trit NUL-terminated balanced tribble string. */                                // | || [O.3.1] DOC_TCP ||
#define OMNI_REG_TRIBBLE_CAP OMNI_U_CONST(4)                                                                         // | || [PIN] TCAP=4    ||
/** @brief Fixed capacity (8 B) for short register slot code ("Z0", "X+1", ...). */                                  // | || [O.3.1] DOC_CCP ||
#define OMNI_REG_CODE_CAP OMNI_U_CONST(8)                                                                            // | || [PIN] CCAP=8    ||
/** @brief Fixed capacity (16 B) for register name, alias, group & multi-ISA labels. */                              // | || [O.3.1] DOC_LCP ||
#define OMNI_REG_LABEL_CAP OMNI_U_CONST(16)                                                                          // | || [PIN] LCAP=16   ||
/** @brief Maximum active non-NUL byte length inside omnicode_reg_spec_t.code[8] (7). */                             // | || [O.3.1] DOC_CMX ||
#define OMNI_REG_CODE_MAX_LEN OMNI_U_CONST(7)                                                                        // | || [PIN] CMAX=7    ||
/** @brief Maximum active non-NUL byte length inside 16B register label buffers (15). */                             // | || [O.3.1] DOC_LMX ||
#define OMNI_REG_LABEL_MAX_LEN OMNI_U_CONST(15)                                                                      // | || [PIN] LMAX=15   ||
/** @brief Exact ABI byte size of omnicode_plane_spec_t POD (4 bytes). */                                            // | || [O.3.1] DOC_PSB ||
#define OMNI_REG_PLANE_SPEC_BYTES OMNI_U_CONST(4)                                                                    // | || [PIN] PSPEC=4   ||
/** @brief Exact ABI byte size of omnicode_reg_spec_t POD (120 bytes). */                                            // | || [O.3.1] DOC_RSB ||
#define OMNI_REG_SPEC_BYTES OMNI_U_CONST(120)                                                                        // | || [PIN] RSPEC=120 ||
/** @brief Exact ABI byte size of omnicode_reg_table_t POD (3264 bytes). */                                          // | || [O.3.1] DOC_RTB ||
#define OMNI_REG_TABLE_BYTES OMNI_U_CONST(3264)                                                                    // ==| || [PIN] RTBL=3264 ||
/** @brief Reciprocal positive/negative balanced-tribble pairs (+1..-1 through +13..-13). */                         // | || [O.3.1] DOC_SYM ||
#define OMNI_REG_SYMMETRY_PAIRS OMNI_REG_EXEC_COUNT                                                                  // | || [PIN] PAIRS=13  ||
/** @brief Exact byte length of canonical Z0 short code "Z0" (2). */                                                 // | || [O.3.1] DOC_ZCL ||
#define OMNI_REG_TABLE_Z0_CODE_LEN OMNI_U_CONST(2)                                                                   // | || [PIN] Z0_CLN=2  ||
/** @brief Mode lane bit 0: canonical 27-slot ROM seed & table header bounds active (0x01). */                       // | || [O.3.1] DOC_M0  ||
#define OMNI_REG_TABLE_MODE_SEED OMNI_U_CONST(0x01)                                                                  // | || [PIN] MODE_SEED ||
/** @brief Mode lane bit 1: 13/13 tribble negation & 3^3=27 algebraic decode bijection (0x02). */                    // | || [O.3.1] DOC_M1  ||
#define OMNI_REG_TABLE_MODE_SYMMETRY OMNI_U_CONST(0x02)                                                              // | || [PIN] MODE_SYMM ||
/** @brief Mode lane bit 2: 54-token pronoun+alias uniqueness & bounded lookups active (0x04). */                    // | || [O.3.1] DOC_M2  ||
#define OMNI_REG_TABLE_MODE_TOKENS OMNI_U_CONST(0x04)                                                                // | || [PIN] MODE_TOKS ||
/** @brief Mode lane bit 3: mandatory Z0 center equilibrium ("000", offset -1) lock (0x08). */                       // | || [O.3.1] DOC_M3  ||
#define OMNI_REG_TABLE_MODE_Z0_LOCK OMNI_U_CONST(0x08)                                                             // ==| || [PIN] Z0_LOCK   ||
/** @brief Full 4-lane Floor 3 Leaf 2 RegisterTable verification mode mask (0x0F). */                                // | || [O.3.1] DOC_MAL ||
#define OMNI_REG_TABLE_MODE_ALL OMNI_U_CONST(0x0F)                                                                   // | || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_REG_TABLE_MODE_ALL (4). */                                       // | || [O.3.1] DOC_MCT ||
#define OMNI_REG_TABLE_MODE_COUNT OMNI_U_CONST(4)                                                                    // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 3 Leaf 1 bank.h cumulative baton mask (0x03). */                                  // | || [O.3.1] DOC_UPB ||
#define OMNI_REG_TABLE_UPSTREAM_BANK_MASK OMNI_REG_BANK_BATON_MASK                                                   // | || [PIN] UP_BNK_03 ||
/** @brief Floor 3 Leaf 2 own DAG bit (0x04 = table.h). */                                                           // | || [O.3.1] DOC_LBT ||
#define OMNI_REG_TABLE_LEAF_BIT OMNI_U_CONST(0x04)                                                                   // | || [PIN] LEAF_04   ||
/** @brief Floor 3 Leaf 2 baton bit handed forward to registers.h sub-hub (0x04). */                                 // | || [O.3.1] DOC_BTB ||
#define OMNI_REG_TABLE_BATON_BIT OMNI_REG_TABLE_LEAF_BIT                                                           // ==| || [PIN] BATON_04  ||
/** @brief Cumulative Floor 3 mask through Leaf 2 (types | bank | table = 0x07). */                                  // | || [O.3.1] DOC_CMK ||
#define OMNI_REG_TABLE_CUMULATIVE_MASK (OMNI_REG_BANK_BATON_MASK | OMNI_REG_TABLE_LEAF_BIT)                          // | || [PIN] CUMUL_07  ||
/** @brief Uniform 4-macro baton alias matching cumulative Floor 3 leaf mask (0x07). */                              // | || [O.3.1] DOC_BMK ||
#define OMNI_REG_TABLE_BATON_MASK OMNI_REG_TABLE_CUMULATIVE_MASK                                                   // ==| || [PIN] BMASK_07  ||
/** @brief Exact ABI byte size of Leaf 2 omnicode_reg_table_cfg_t POD (8 bytes). */                                  // | || [O.3.1] DOC_CFB ||
#define OMNI_REG_TABLE_CFG_BYTES OMNI_U_CONST(8)                                                                     // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Leaf 2 omnicode_reg_table_flight_card_t POD (20 bytes). */                         // | || [O.3.1] DOC_FCB ||
#define OMNI_REG_TABLE_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                            // | || [PIN] FC_20B    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors & Named Audit / Canary Probe Vectors (!__ASSEMBLER__) ]-------------------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 3 Leaf 2 RegisterTable axioms for IDEs. */                       // | || [O.3.2] DOC_AX  ||
enum omnicode_reg_table_axioms {                                                                                     // | || [O.3.2] EN_AX   ||
  OMNI_REG_TABLE_AXIOM_REV = 5,          /**< Immutable Rev 5 Leaf 2 ABI version pin. */                             // | || [AX] REV=5      ||
  OMNI_REG_TABLE_AXIOM_PLANE_BYTES = 4,  /**< Exact byte size of omnicode_plane_spec_t (4B). */                      // | || [AX] PLANE=4    ||
  OMNI_REG_TABLE_AXIOM_SPEC_BYTES = 120, /**< Exact byte size of omnicode_reg_spec_t (120B). */                      // | || [AX] SPEC=120   ||
  OMNI_REG_TABLE_AXIOM_BYTES = 3264,     /**< Exact byte size of omnicode_reg_table_t (3264B). */                    // | || [AX] TBL=3264   ||
  OMNI_REG_TABLE_AXIOM_PAIRS = 13,       /**< Symmetric +k/-k balanced tribble pairs (13). */                        // | || [AX] PAIRS=13   ||
  OMNI_REG_TABLE_AXIOM_TOKENS = 54,      /**< Canonical 27 Pronoun + 27 Alias token roster. */                       // | || [AX] TOKENS=54  ||
  OMNI_REG_TABLE_AXIOM_CFG_BYTES = 8,    /**< Fixed 8-byte Leaf 2 policy POD size. */                                // | || [AX] CFG=8      ||
  OMNI_REG_TABLE_AXIOM_FC_BYTES = 20,    /**< Fixed 20-byte Leaf 2 Flight Card POD size. */                          // | || [AX] FC=20      ||
  OMNI_REG_TABLE_AXIOM_LEAF_BIT = 0x04,  /**< Floor 3 Leaf 2 DAG bit (table.h). */                                   // | || [AX] LEAF=0X04  ||
  OMNI_REG_TABLE_AXIOM_BATON = 0x07      /**< Cumulative Floor 3 baton (types|bank|table=0x07). */                   // | || [AX] BATON=0X07 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Void 32-bit revision poison sentinel (0xFFFFFFFF) tripping NULL:HALT. */                                  // | || [O.3.2] DOC_V32 ||
#define OMNI_REG_TABLE_VOID_REV32 ((uint32_t)0xFFFFFFFFUL)                                                           // | || [PIN] VOID_U32  ||
/** @brief Void 8-bit policy poison sentinel (0xFF) tripping NULL:HALT. */                                           // | || [O.3.2] DOC_V08 ||
#define OMNI_REG_TABLE_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                         // | || [PIN] VOID_U8   ||
/** @brief Bad revision probe (99) verifying -1:ROLLBACK on skewed version_tag. */                                   // | || [O.3.2] DOC_BRV ||
#define OMNI_REG_TABLE_PROBE_BAD_REV ((uint32_t)OMNI_U_CONST(99))                                                    // | || [PIN] BAD_REV99 ||
/** @brief Unknown high-bit mode mask probe (0x7F) proving -1:ROLLBACK on stray bits. */                             // | || [O.3.2] DOC_BMD ||
#define OMNI_REG_TABLE_PROBE_BAD_MODE ((uint8_t)OMNI_U_CONST(0x7F))                                                  // | || [PIN] BAD_MD7F  ||
/** @brief Disarmed Z0_LOCK mode mask probe (0x07) proving fail-closed -2:HALT (0x0310). */                          // | || [O.3.2] DOC_DSM ||
#define OMNI_REG_TABLE_PROBE_DISARM_MODE ((uint8_t)OMNI_U_CONST(0x07))                                               // | || [PIN] DISARM_07 ||
/** @brief Narrowed Z0-only mode mask probe (0x08) yielding clean 0:AWAIT hold. */                                   // | || [O.3.2] DOC_PRT ||
#define OMNI_REG_TABLE_PROBE_PARTIAL_MODE ((uint8_t)OMNI_U_CONST(0x08))                                              // | || [PIN] PART_08   ||
/** @brief Non-binary boolean flag probe (2) proving -1:ROLLBACK on malformed switch. */                             // | || [O.3.2] DOC_BFL ||
#define OMNI_REG_TABLE_PROBE_BAD_FLAG ((uint8_t)OMNI_U_CONST(2))                                                     // | || [PIN] BAD_FLG2  ||
/** @brief Adversarial out-of-bounds string length probe (99 > 15) proving zero over-read. */                        // | || [O.3.2] DOC_OOB ||
#define OMNI_REG_TABLE_PROBE_OOB_LEN ((uint8_t)OMNI_U_CONST(99))                                                     // | || [PIN] OOB_LEN99 ||
/** @brief Canary 32-bit sentinel tag proving zero mutation on faulted cfg/card sinks. */                            // | || [O.3.2] DOC_CT  ||
#define OMNI_REG_TABLE_CANARY_TAG ((uint32_t)0xC0DEC0DEUL)                                                           // | || [PIN] CANARY32  ||
/** @brief Canary status byte (0x5A) proving zero sink corruption on Null-Sink rollback. */                          // | || [O.3.2] DOC_CS  ||
#define OMNI_REG_TABLE_CANARY_STATUS ((uint8_t)OMNI_U_CONST(0x5A))                                                   // | || [PIN] CANARY_5A ||
/** @brief Canary mask byte (0xEE) proving zero sink corruption on Null-Sink rollback. */                            // | || [O.3.2] DOC_CM  ||
#define OMNI_REG_TABLE_CANARY_MASK ((uint8_t)OMNI_U_CONST(0xEE))                                                     // | || [PIN] CANARY_EE ||
/** @brief Canonical table slot index for S-1 (-1 that/ground = 14) in tamper audits. */                             // | || [O.3.2] DOC_S14 ||
#define OMNI_REG_TABLE_PROBE_SLOT_NEG1 OMNI_U_CONST(14)                                                              // | || [PIN] SLOT_14   ||
/** @brief Canonical table slot index for X+2 (+2 mine/home = 2) in alias-collision audits. */                       // | || [O.3.2] DOC_S02 ||
#define OMNI_REG_TABLE_PROBE_SLOT_POS2 OMNI_U_CONST(2)                                                               // | || [PIN] SLOT_2    ||
/** @brief Byte lengths for Option 4 & miss token probes ("whose", "rights", "them", "bus"). */                      // | || [O.3.2] DOC_TLN ||
#define OMNI_REG_TABLE_PROBE_WHOSE_LEN OMNI_U_CONST(5)                                                               // | || [PIN] LEN_WHS   ||
#define OMNI_REG_TABLE_PROBE_RIGHTS_LEN OMNI_U_CONST(6)                                                              // | || [PIN] LEN_RTS   ||
#define OMNI_REG_TABLE_PROBE_THEM_LEN OMNI_U_CONST(4)                                                                // | || [PIN] LEN_THM   ||
#define OMNI_REG_TABLE_PROBE_BUS_LEN OMNI_U_CONST(3)                                                                 // | || [PIN] LEN_BUS   ||
#define OMNI_REG_TABLE_PROBE_UNKNOWN_LEN OMNI_U_CONST(7)                                                             // | || [PIN] LEN_UNK   ||
/** @brief Expected storage byte offsets for Option 4 @-8 whose (160) & @-7 them (152). */                           // | || [O.3.2] DOC_O4O ||
#define OMNI_REG_TABLE_PROBE_OFF_WHOSE 160                                                                           // | || [PIN] OFF_160   ||
#define OMNI_REG_TABLE_PROBE_OFF_THEM 152                                                                            // | || [PIN] OFF_152   ||
/** @brief Canonical 27-slot register table LE FNV-1a-64 & CRC32C attestation pins. */                               // | || [O.3.2] DOC_AT  ||
#define OMNI_REG_TABLE_CANONICAL_FNV1A64 ((uint64_t)0xA62303E74101BD44ULL)                                           // | || [PIN] FNV_CAN   ||
#define OMNI_REG_TABLE_CANONICAL_CRC32C ((uint32_t)0x445BC228UL)                                                     // | || [PIN] CRC_CAN   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamped Table Policy Valves, Preserved Table PODs & 8B/20B Cards | Z=0 FALLBACK ]---------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes config, clamps 4 table valves & defines PlaneSpec/RegSpec/RegTable/Seed + 8B/20B PODs.       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact 4B/120B/3264B ABI layouts while adding strict policy clamping & Twin-Rail cards.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 4 valves; O.4.3 defines structs, enums & default/fallback PODs.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_REG_TABLE_HAS_GEN_CONFIG 1                                                                              // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_REG_TABLE_HAS_GEN_CONFIG                                                                                // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_REG_TABLE_HAS_GEN_CONFIG 0                                                                              // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if (OMNI_REG_TABLE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                         // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_REG_TABLE_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_REG_TABLE_DEF_MODE_MASK) || defined(OMNI_REG_REQUIRE_ALIAS_PARITY)                                // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or REQUIRE_ALIAS_PARITY set. */                          // | || [O.4.1] DOC_IN2 ||
#define OMNI_REG_TABLE_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_REG_TABLE_STRICT_SEED_PARITY) || defined(OMNI_REG_TABLE_SCRUB_ON_ZERO)                            // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D STRICT_SEED_PARITY or SCRUB_ON_ZERO set. */                            // | || [O.4.1] DOC_IN3 ||
#define OMNI_REG_TABLE_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON3 ||
#elif (OMNI_REG_BANK_CFG_INJECTED > 0)                                                                               // | || [O.4.1] CHK_IN4 ||
/** @brief Compile-time provenance: 1 when inherited Leaf 0/1 -D override was supplied. */                           // | || [O.4.1] DOC_IN4 ||
#define OMNI_REG_TABLE_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON4 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 register table fallback applies. */                    // | || [O.4.1] DOC_IN0 ||
#define OMNI_REG_TABLE_CFG_INJECTED 0                                                                                // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined RegisterTable Policy Valves & Immutable O.3 Axiom Clamps ]----------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_REG_TABLE_DEF_MODE_MASK                                                                                 // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 2 mode mask (default 0x0F; bit 3 Z0_LOCK mandatory). */                          // | || [O.4.2] DOC_MOD ||
#define OMNI_REG_TABLE_DEF_MODE_MASK OMNI_REG_TABLE_MODE_ALL                                                         // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_REG_TABLE_DEF_MODE_MASK */                                                                            // | || [O.4.2] END_MOD ||
#ifndef OMNI_REG_REQUIRE_ALIAS_PARITY                                                                                // | || [O.4.2] IF_ALS  ||
/** @brief Enforce 54-token pronoun+alias mutual disjointness across all 27 slots (default 1). */                    // | || [O.4.2] DOC_ALS ||
#define OMNI_REG_REQUIRE_ALIAS_PARITY OMNI_U_CONST(1)                                                                // | || [DFLT] ALS=1    ||
#endif /* OMNI_REG_REQUIRE_ALIAS_PARITY */                                                                           // | || [O.4.2] END_ALS ||
#ifndef OMNI_REG_TABLE_STRICT_SEED_PARITY                                                                            // | || [O.4.2] IF_SED  ||
/** @brief Enforce exact canonical plane index ranges & Z0 short code in eval (default 1). */                        // | || [O.4.2] DOC_SED ||
#define OMNI_REG_TABLE_STRICT_SEED_PARITY OMNI_U_CONST(1)                                                            // | || [DFLT] SED=1    ||
#endif /* OMNI_REG_TABLE_STRICT_SEED_PARITY */                                                                       // | || [O.4.2] END_SED ||
#ifndef OMNI_REG_TABLE_SCRUB_ON_ZERO                                                                                 // | || [O.4.2] IF_SCR  ||
/** @brief Use volatile omni_memzero_fixed inside omni_reg_table_zero (default 1, [0..1]). */                        // | || [O.4.2] DOC_SCR ||
#define OMNI_REG_TABLE_SCRUB_ON_ZERO OMNI_U_CONST(1)                                                                 // | || [DFLT] SCR=1    ||
#endif /* OMNI_REG_TABLE_SCRUB_ON_ZERO */                                                                            // | || [O.4.2] END_SCR ||
#if (((OMNI_REG_TABLE_DEF_MODE_MASK) & OMNI_REG_TABLE_MODE_Z0_LOCK) == OMNI_U_CONST(0))                              // | || [O.4.2] CLM_Z0  ||
#error "O.4 OMNI_REG_TABLE_DEF_MODE_MASK must keep bit 3 (0x08 Z0_LOCK) armed"                                       // | || [O.4.2] ERR_Z0  ||
#endif                                                                                                               // | || [O.4.2] END_CZ0 ||
#if ((OMNI_REG_TABLE_DEF_MODE_MASK) > OMNI_REG_TABLE_MODE_ALL)                                                       // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_REG_TABLE_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                          // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_REG_REQUIRE_ALIAS_PARITY) > OMNI_U_CONST(1))                                                              // | || [O.4.2] CLM_ALS ||
#error "O.4 OMNI_REG_REQUIRE_ALIAS_PARITY must lie in [0..1]"                                                        // | || [O.4.2] ERR_ALS ||
#endif                                                                                                               // | || [O.4.2] END_CAL ||
#if ((OMNI_REG_TABLE_STRICT_SEED_PARITY) > OMNI_U_CONST(1))                                                          // | || [O.4.2] CLM_SED ||
#error "O.4 OMNI_REG_TABLE_STRICT_SEED_PARITY must lie in [0..1]"                                                    // | || [O.4.2] ERR_SED ||
#endif                                                                                                               // | || [O.4.2] END_CSD ||
#if ((OMNI_REG_TABLE_SCRUB_ON_ZERO) > OMNI_U_CONST(1))                                                               // | || [O.4.2] CLM_SCR ||
#error "O.4 OMNI_REG_TABLE_SCRUB_ON_ZERO must lie in [0..1]"                                                         // | || [O.4.2] ERR_SCR ||
#endif                                                                                                               // | || [O.4.2] END_CSC ||
// || | ---[ O.4.3: Preserved PlaneSpec, RegSpec, RegisterTable, Seed & Twin-Rail 8B/20B PODs (!__ASSEMBLER__) ]------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Contiguous polarity plane descriptor parsed from .toml or .tablet schemas (4 B). */                       // | || [O.4.3] DOC_PSP ||
struct omnicode_plane_spec {                                                                                         // | || [O.4.3] ST_PSP  ||
  uint8_t plane;      /**< Plane ID enum value (0=center, 1=exec, 2=csr, 3=ext). */                                  // | || [O.4.3] PS_PLN  ||
  int8_t polarity;    /**< Signed polarity weight (0, +1, or -1). */                                                 // | || [O.4.3] PS_POL  ||
  int8_t index_min;   /**< Inclusive minimum signed register index on this plane. */                                 // | || [O.4.3] PS_IMIN ||
  int8_t index_max;   /**< Inclusive maximum signed register index on this plane. */                                 // | || [O.4.3] PS_IMAX ||
};                                                                                                                   // | || [O.4.3] PS_END  ||
typedef struct omnicode_plane_spec omnicode_plane_spec_t;                                                          // ==| || [O.4.3] TD_PSP  ||
/** @brief Fixed-size descriptor for one architectural register slot (-13..+13, 120 B). */                           // | || [O.4.3] DOC_RSP ||
struct omnicode_reg_spec {                                                                                           // | || [O.4.3] ST_RSP  ||
  int8_t index;                 /**< Signed architectural register index (-13..0..+13). */                           // | || [O.4.3] RS_IDX  ||
  char tribble[4];              /**< NUL-terminated 3-trit balanced tribble ("000".."+++"). */                       // | || [O.4.3] RS_TRI  ||
  uint8_t plane;                /**< Owning polarity plane enum (0..3). */                                           // | || [O.4.3] RS_PLN  ||
  int16_t storage_offset_bytes; /**< RegBank byte offset (-1 unbacked Z0, else 0..200). */                           // | || [O.4.3] RS_OFF  ||
  uint8_t code_len;             /**< Active length of code[] in [1..7]. */                                           // | || [O.4.3] RS_CLEN ||
  char code[8];                 /**< Short register slot code ("Z0", "X+1", "S-8", "E-13"). */                       // | || [O.4.3] RS_CODE ||
  uint8_t name_len;             /**< Active length of primary pronoun name[] in [1..15]. */                          // | || [O.4.3] RS_NLEN ||
  char name[16];                /**< Primary OmniCode pronoun token ("none", "this", "whose"). */                    // | || [O.4.3] RS_NAME ||
  uint8_t alias_len;            /**< Active length of functional alias[] in [1..15]. */                              // | || [O.4.3] RS_ALLN ||
  char alias[16];               /**< Functional alias token ("sink", "cursor", "rights"). */                         // | || [O.4.3] RS_ALIS ||
  uint8_t group_len;            /**< Active length of group[] in [1..15]. */                                         // | || [O.4.3] RS_GLEN ||
  char group[16];               /**< Functional role group ("zero_sink", "nav", "csr", "ext"). */                    // | || [O.4.3] RS_GRP  ||
  uint8_t x86_64_len;           /**< Active length of x86_64[] ABI mapping in [1..15]. */                            // | || [O.4.3] RS_XLEN ||
  char x86_64[16];              /**< Target x86_64 architectural binding string. */                                  // | || [O.4.3] RS_X86  ||
  uint8_t arm64_len;            /**< Active length of arm64[] ABI mapping in [1..15]. */                             // | || [O.4.3] RS_ALEN ||
  char arm64[16];               /**< Target ARM64 architectural binding string. */                                   // | || [O.4.3] RS_ARM  ||
  uint8_t riscv64_len;          /**< Active length of riscv64[] ABI mapping in [1..15]. */                           // | || [O.4.3] RS_RLEN ||
  char riscv64[16];             /**< Target RISC-V 64 architectural binding string. */                               // | || [O.4.3] RS_RV   ||
};                                                                                                                   // | || [O.4.3] RS_END  ||
typedef struct omnicode_reg_spec omnicode_reg_spec_t;                                                              // ==| || [O.4.3] TD_RSP  ||
/** @brief Full 27-slot register contract verified against .toml & .tablet ABI files (3264 B). */                    // | || [O.4.3] DOC_TBL ||
struct omnicode_reg_table {                                                                                          // | || [O.4.3] ST_TBL  ||
  int8_t address_min;                                 /**< Minimum signed address (-13). */                          // | || [O.4.3] TB_AMIN ||
  int8_t address_max;                                 /**< Maximum signed address (+13). */                          // | || [O.4.3] TB_AMAX ||
  uint8_t slots_total;                                /**< Total slot count (27). */                                 // | || [O.4.3] TB_TOT  ||
  uint8_t stored_slots;                               /**< RAM-backed slot count (26). */                            // | || [O.4.3] TB_STOR ||
  uint8_t word_bytes;                                 /**< Register word width in bytes (8). */                      // | || [O.4.3] TB_WBYT ||
  uint16_t regbank_size_bytes;                        /**< Packed RegBank size in bytes (208). */                    // | || [O.4.3] TB_RBSZ ||
  omnicode_plane_spec_t planes[OMNI_REG_PLANE_COUNT]; /**< Four symmetric polarity planes. */                        // | || [O.4.3] TB_PLNS ||
  omnicode_reg_spec_t entries[OMNI_REG_SLOTS_TOTAL];  /**< All 27 register slot specs. */                            // | || [O.4.3] TB_ENTS ||
};                                                                                                                   // | || [O.4.3] TB_END  ||
typedef struct omnicode_reg_table omnicode_reg_table_t;                                                            // ==| || [O.4.3] TD_TBL  ||
/** @brief Compact ROM seed row used by omni_reg_table_canonical without heap allocation. */                         // | || [O.4.3] DOC_SED ||
struct omnicode_reg_seed {                                                                                           // | || [O.4.3] ST_SEED ||
  int8_t index;                 /**< Signed architectural register index (-13..+13). */                              // | || [O.4.3] SD_IDX  ||
  uint8_t plane;                /**< Owning polarity plane enum (0..3). */                                           // | || [O.4.3] SD_PLN  ||
  int16_t storage_offset_bytes; /**< Reserved offset slot (computed cleanly via Leaf 0). */                          // | || [O.4.3] SD_OFF  ||
  const char *tribble;          /**< 3-trit balanced tribble ROM literal. */                                         // | || [O.4.3] SD_TRI  ||
  const char *code;             /**< Short register code ROM literal. */                                             // | || [O.4.3] SD_CODE ||
  const char *name;             /**< Primary pronoun ROM literal. */                                                 // | || [O.4.3] SD_NAME ||
  const char *alias;            /**< Functional alias ROM literal. */                                                // | || [O.4.3] SD_ALIS ||
  const char *group;            /**< Functional group ROM literal. */                                                // | || [O.4.3] SD_GRP  ||
  const char *x86_64;           /**< x86_64 binding ROM literal. */                                                  // | || [O.4.3] SD_X86  ||
  const char *arm64;            /**< ARM64 binding ROM literal. */                                                   // | || [O.4.3] SD_ARM  ||
  const char *riscv64;          /**< RISC-V 64 binding ROM literal. */                                               // | || [O.4.3] SD_RV   ||
};                                                                                                                   // | || [O.4.3] SD_END  ||
typedef struct omnicode_reg_seed omnicode_reg_seed_t;                                                                // | || [O.4.3] TD_SEED ||
/** @brief 2-bit orthogonal provenance tag (00=FALLBACK, 01=CONFIG, 10=CALLER/DATA, 11=BOTH). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_reg_table_source OMNI_ENUM_U32 {                                                               // | || [O.4.3] EN_SRC  ||
  OMNI_REG_TABLE_SRC_FALLBACK = 0,   /**< Pure compiled O.4.2 baseline defaults. */                                  // | || [SRC] FALLBACK  ||
  OMNI_REG_TABLE_SRC_CONFIG = 1,     /**< Config bit: O.4.1 generated header or -D override. */                      // | || [SRC] CONFIG    ||
  OMNI_REG_TABLE_SRC_CALLER = 2,     /**< Data bit: explicit runtime caller cfg_t. */                                // | || [SRC] CALLER    ||
  OMNI_REG_TABLE_SRC_CONFIG_DATA = 3 /**< Composite: config | data (both bits active, 0:AWAIT). */                   // | || [SRC] CFG_DATA  ||
} omnicode_reg_table_source_t;                                                                                       // | || [O.4.3] END_SRC ||
/** @brief Uniform Floor 3 alias matching SRC_DATA across Leaf 0/1/2 provenance tags. */                             // | || [O.4.3] DOC_SDT ||
#define OMNI_REG_TABLE_SRC_DATA OMNI_REG_TABLE_SRC_CALLER                                                            // | || [SRC] DATA_ALS  ||
/** @brief Monotone Micro -SI execution control status for Floor 3 Leaf 2 (-2 < -1 < 0 < +1). */                     // | || [O.4.3] DOC_ST  ||
typedef enum omnicode_reg_table_status {                                                                             // | || [O.4.3] EN_ST   ||
  OMNI_REG_TABLE_STATUS_HALT = -2,     /**< NULL:HALT -- Z0 lock off, void rev, or 0x03 breach. */                   // | || [T4] HALT=-2    ||
  OMNI_REG_TABLE_STATUS_ROLLBACK = -1, /**< -1:ROLLBACK -- bad flags, dup, or NULL sink. */                          // | || [T4] RBK=-1     ||
  OMNI_REG_TABLE_STATUS_AWAIT = 0,     /**< 0:AWAIT -- zeroed table, partial or fallback hold. */                    // | || [T4] AWAIT=0    ||
  OMNI_REG_TABLE_STATUS_PROCEED = 1    /**< +1:PROCEED -- full 0x0F table parity & 0x07 baton ok. */                 // | || [T4] PRD=+1     ||
} omnicode_reg_table_status_t;                                                                                       // | || [O.4.3] END_ST  ||
/** @brief Monotone Macro CPI- perceptual clarity rail for Floor 3 Leaf 2 (-2 < -1 < 0 < +1). */                     // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_reg_table_cpi_signal {                                                                         // | || [O.4.3] EN_CPI  ||
  OMNI_REG_TABLE_CPI_TRIPWIRE = -2, /**< NULL:TRIPWIRE -- structural table or 0x03 breach. */                        // | || [CPI] TRIP=-2   ||
  OMNI_REG_TABLE_CPI_THROW = -1,    /**< -1:THROW -- recoverable parity/symmetry/token mismatch. */                  // | || [CPI] THROW=-1  ||
  OMNI_REG_TABLE_CPI_CATCH = 0,     /**< 0:CATCH -- clear ground holding -D/config override. */                      // | || [CPI] CATCH=0   ||
  OMNI_REG_TABLE_CPI_CLEAR = 1      /**< +1:CLEAR -- unobstructed 27-slot / 54-token parity. */                      // | || [CPI] CLEAR=+1  ||
} omnicode_reg_table_cpi_signal_t;                                                                                   // | || [O.4.3] END_CPI ||
/** @brief Stack-only 8B Leaf 2 RegisterTable policy POD (zero padding, freestanding ABI). */                        // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_reg_table_cfg {                                                                              // | || [O.4.3] ST_CFG  ||
  uint32_t version_tag;         /**< ABI rev pin (must equal OMNI_REG_TABLE_INTERFACE_REV=5). */                     // | || [POD] VER_TAG   ||
  uint8_t mode_mask;            /**< Active 4-lane mode mask [0x08..0x0F] (Z0_LOCK=0x08, b4). */                     // | || [POD] MODE_MSK  ||
  uint8_t require_alias_parity; /**< 1 = enforce 54-token pronoun+alias disjointness (byte 5). */                    // | || [POD] ALIAS_PR  ||
  uint8_t strict_seed_parity;   /**< 1 = enforce canonical plane ranges & Z0 code (0..1, byte 6). */                 // | || [POD] SEED_PR   ||
  uint8_t scrub_on_zero;        /**< 1 = volatile omni_memzero_fixed on table_zero (byte 7). */                      // | || [POD] SCRUB_Z   ||
} omnicode_reg_table_cfg_t;                                                                                        // ==| || [POD] END_CFG   ||
/** @brief Stack-only 20B Twin-Rail Flight Card emitted by Block 5 carrying baton 0x07 over 0x03. */                 // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_reg_table_flight_card {                                                                      // | || [O.4.3] ST_FC   ||
  uint32_t interface_rev;   /**< Interface rev matching OMNI_REG_TABLE_INTERFACE_REV (b0..3). */                     // | || [FC] INTF_REV   ||
  int16_t final_t4;         /**< Twin-rail composite gate meet(macro_cpi, micro_si) (bytes 4..5). */                 // | || [FC] FINAL_T4   ||
  int16_t macro_cpi;        /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, bytes 6..7). */                   // | || [FC] MACRO_CPI  ||
  int16_t micro_si;         /**< Micro -SI execution control state (+1/0/-1/-2, bytes 8..9). */                      // | || [FC] MICRO_SI   ||
  uint8_t s1_t4;            /**< Block 4 A.1 static/geometry caliber verdict byte (byte 10). */                      // | || [FC] S1_T4      ||
  uint8_t s2_t4;            /**< Block 4 A.2 fault-inversion & tamper verdict byte (byte 11). */                     // | || [FC] S2_T4      ||
  uint8_t s3_t4;            /**< Block 4 A.3 live 4-Signal Quad triad_gate byte (byte 12). */                        // | || [FC] S3_T4      ||
  uint8_t s4_t4;            /**< Block 4 A.4 54-token/27-index emergence verdict byte (byte 13). */                  // | || [FC] S4_T4      ||
  uint8_t config_source;    /**< 2-bit provenance omnicode_reg_table_source_t (0..3, byte 14). */                    // | || [FC] CFG_SRC    ||
  uint8_t active_mode_mask; /**< Resolved Leaf 2 mode mask in [0x08..0x0F] (byte 15). */                             // | || [FC] MODE_MSK   ||
  uint8_t baton_mask;       /**< Cumulative Floor 3 baton (0x07 on commit, else 0, byte 16). */                      // | || [FC] BATON_MSK  ||
  uint8_t upstream_mask;    /**< Upstream Floor 3 Leaf 1 bank mask (0x03 when ready, byte 17). */                    // | || [FC] UP_MASK    ||
  uint8_t slots_verified;   /**< Verified canonical register slot count (27 on commit, byte 18). */                  // | || [FC] SLOTS_V    ||
  uint8_t tokens_verified;  /**< Verified Pronoun+Alias token count (54 on commit, byte 19). */                      // | || [FC] TOKENS_V   ||
} omnicode_reg_table_flight_card_t;                                                                                // ==| || [FC] END_FC     ||
/** @brief Internal short aliases for single-line Leaf 2 default & fallback POD initializers. */                     // | || [O.4.3] DOC_SH  ||
#define OMNI_RL_R OMNI_REG_TABLE_AXIOM_REV                                                                           // | || [O.4.3] SH_REV  ||
#define OMNI_RL_M ((uint8_t)OMNI_REG_TABLE_DEF_MODE_MASK)                                                            // | || [O.4.3] SH_MOD  ||
#define OMNI_RL_A ((uint8_t)OMNI_REG_REQUIRE_ALIAS_PARITY)                                                           // | || [O.4.3] SH_ALS  ||
#define OMNI_RL_S ((uint8_t)OMNI_REG_TABLE_STRICT_SEED_PARITY)                                                       // | || [O.4.3] SH_SED  ||
#define OMNI_RL_Z ((uint8_t)OMNI_REG_TABLE_SCRUB_ON_ZERO)                                                            // | || [O.4.3] SH_SCR  ||
/** @brief Compiled active Leaf 2 POD initializer built from O.3 rev & O.4.2 table valves. */                        // | || [O.4.3] DOC_INI ||
#define OMNI_REG_TABLE_DEFAULT_CFG {OMNI_RL_R, OMNI_RL_M, OMNI_RL_A, OMNI_RL_S, OMNI_RL_Z}                         // ==| || [O.4.3] DFLT_CF ||
/** @brief Internal baseline u8 aliases for un-overridden Leaf 2 survival fallback policy card. */                   // | || [O.4.3] DOC_FB  ||
#define OMNI_RL_FM ((uint8_t)OMNI_REG_TABLE_MODE_ALL)                                                                // | || [O.4.3] FB_MOD  ||
#define OMNI_RL_FA ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_ALS  ||
#define OMNI_RL_FS ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_SED  ||
#define OMNI_RL_FZ ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_SCR  ||
/** @brief Pure baseline survival fallback POD initializer pinned directly to O.3 ideal rails. */                    // | || [O.4.3] DOC_FBC ||
#define OMNI_REG_TABLE_FALLBACK_CFG {OMNI_RL_R, OMNI_RL_FM, OMNI_RL_FA, OMNI_RL_FS, OMNI_RL_FZ}                    // ==| || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Organizes all 27 named register blueprints (54 Pronoun + Alias tokens & 3 CPU ISA maps): || [O.5] HUMAN     ||
// ||   :   inside one fixed 3,264-byte table with zero dynamic heap and strict bounds checks on every text pocket.     : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 3 Leaf 2 over bank.h (0x03):    : || [O.5] ENGINE    ||
// ||   :   4B/120B/3264B PODs, 4 clamped valves, strict OMNI_REG_TABLE_* namespace & 8B/20B Twin-Rail Flight Cards.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : 4B/120B/3264B RegisterTable PODs, 4 valves & 8B/20B Flight Cards locked; yielding across OPENING --> BODY.    : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Seed, Policy, 3^3 Prover & Comparators     | [Z:+1] BODY   || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Seed/Scrub/Idx | [B.2] Policy & Bounds | [B.3] Verifier & Eq | [B.4] WHY & Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Operational Leaf 2 Cogs (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   Seed, Scrub & Lookup   : set_reg_entry, scrub, zero, canonical & O(1) nospec index lookup.   | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Policy & Bounds Guard  : t4_meet, default/fallback, validate/resolve_cfg & spec_lengths_ok_. | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Verifier & Comparators : policy eval (3^3 tribble + 54 tokens), is_valid, token lkp & equal. | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY & Contract    : Z=-1 stewardship summary & 6-key @body_contract (subsystems=3).     | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Fixed-Capacity Slot Builder, Volatile Scrub/Zero, ROM Seed & O(1) Lookup | Z=0 COGS ]---------+ || [B.1] SEED_INIT ||
// || | DOC: WHAT - Builds 27-slot RegisterTables via Floor 0 bytes.h + Leaf 0 offsets & runs O(1) nospec index lookup. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps ROM seeding zero-heap, prevents short-tribble over-reads & honors SCRUB_ON_ZERO cleanly.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 implements entry builder, scrub/zero & canonical seed; B.1.2 adds O(1) nospec index lookup.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Fixed-Width Entry Builder, Volatile Scrub, Zero-State Stamp & 27-Slot ROM Seed ]------------------- | || [B.1.1] SEED    ||
/** @brief Populate one fixed-width register specification entry safely with OMNI_NULL guards. */                    // | || [B.1.1] DOC_SET ||
static inline void omni_set_reg_entry(                                                                               // | || [B.1.1] FN_SET  ||
    omnicode_reg_spec_t *dst,                                                                                        // | || [B.1.1] ST_DST  ||
    int8_t index,                                                                                                    // | || [B.1.1] ST_IDX  ||
    const char *tribble,                                                                                             // | || [B.1.1] ST_TRI  ||
    const char *code,                                                                                                // | || [B.1.1] ST_CODE ||
    const char *name,                                                                                                // | || [B.1.1] ST_NAME ||
    const char *alias,                                                                                               // | || [B.1.1] ST_ALIS ||
    uint8_t plane,                                                                                                   // | || [B.1.1] ST_PLN  ||
    const char *group,                                                                                               // | || [B.1.1] ST_GRP  ||
    int16_t storage_offset_bytes,                                                                                    // | || [B.1.1] ST_OFF  ||
    const char *x86_64,                                                                                              // | || [B.1.1] ST_X86  ||
    const char *arm64,                                                                                               // | || [B.1.1] ST_ARM  ||
    const char *riscv64                                                                                              // | || [B.1.1] ST_RV   ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.1] ST_OPN  ||
  if ((dst == OMNI_NULL) || (tribble == OMNI_NULL) || (tribble[0] == '\0') || (tribble[1] == '\0')                   // | || [B.1.1] ST_NUL  ||
      || (tribble[(size_t)OMNI_REG_TRIBBLE_LEN - 1U] == '\0')                                                        // | || [B.1.1] ST_TRI1 ||
      || (tribble[(size_t)OMNI_REG_TRIBBLE_LEN] != '\0') || !omni_tribble_is_valid(tribble)) {                       // | || [B.1.1] ST_TRI2 ||
    return;                                                                                                          // | || [B.1.1] ST_RET  ||
  }                                                                                                                  // | || [B.1.1] ST_ENL  ||
  omni_zero_bytes(dst, sizeof(*dst));                                                                                // | || [B.1.1] SET_ZRO ||
  dst->index = index;                                                                                                // | || [B.1.1] SET_IDX ||
  (void)omni_copy_cstr_fixed(dst->tribble, (size_t)OMNI_REG_TRIBBLE_LEN, tribble);                                   // | || [B.1.1] SET_TRI ||
  dst->plane = plane;                                                                                                // | || [B.1.1] SET_PLN ||
  dst->storage_offset_bytes = storage_offset_bytes;                                                                  // | || [B.1.1] SET_OFF ||
  dst->code_len = omni_copy_cstr_fixed(dst->code, (size_t)OMNI_REG_CODE_MAX_LEN, code);                              // | || [B.1.1] SET_COD ||
  dst->name_len = omni_copy_cstr_fixed(dst->name, (size_t)OMNI_REG_LABEL_MAX_LEN, name);                             // | || [B.1.1] SET_NAM ||
  dst->alias_len = omni_copy_cstr_fixed(dst->alias, (size_t)OMNI_REG_LABEL_MAX_LEN, alias);                          // | || [B.1.1] SET_ALS ||
  dst->group_len = omni_copy_cstr_fixed(dst->group, (size_t)OMNI_REG_LABEL_MAX_LEN, group);                          // | || [B.1.1] SET_GRP ||
  dst->x86_64_len = omni_copy_cstr_fixed(dst->x86_64, (size_t)OMNI_REG_LABEL_MAX_LEN, x86_64);                       // | || [B.1.1] SET_X86 ||
  dst->arm64_len = omni_copy_cstr_fixed(dst->arm64, (size_t)OMNI_REG_LABEL_MAX_LEN, arm64);                          // | || [B.1.1] SET_ARM ||
  dst->riscv64_len = omni_copy_cstr_fixed(dst->riscv64, (size_t)OMNI_REG_LABEL_MAX_LEN, riscv64);                    // | || [B.1.1] SET_RV  ||
}                                                                                                                    // | || [B.1.1] END_SET ||
/** @brief Internal helper stamping neutral "000" tribble & -1 offset onto an erased table. */                       // | || [B.1.1] DOC_STM ||
static inline void omni_reg_table_stamp_zeroed_(omnicode_reg_table_t *out) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_STM  ||
  size_t i;                                                                                                          // | || [B.1.1] SM_I    ||
  size_t k;                                                                                                          // | || [B.1.1] SM_K    ||
  for (i = 0U; i < (size_t)OMNI_REG_SLOTS_TOTAL; ++i) {                                                              // | || [B.1.1] SM_LP   ||
    omnicode_reg_spec_t *e = &out->entries[i];                                                                       // | || [B.1.1] SM_PTR  ||
    for (k = 0U; k < (size_t)OMNI_REG_TRIBBLE_LEN; ++k) {                                                            // | || [B.1.1] SM_TLP  ||
      e->tribble[k] = '0';                                                                                           // | || [B.1.1] SM_T0   ||
    }                                                                                                                // | || [B.1.1] SM_TLE  ||
    e->tribble[(size_t)OMNI_REG_TRIBBLE_LEN] = '\0';                                                                 // | || [B.1.1] SM_TZ   ||
    e->storage_offset_bytes = (int16_t)OMNI_REG_OFFSET_UNBACKED;                                                     // | || [B.1.1] SM_OFF  ||
  }                                                                                                                  // | || [B.1.1] SM_ELP  ||
}                                                                                                                    // | || [B.1.1] END_STM ||
/** @brief Volatile-scrub all 3264B of an omnicode_reg_table_t and stamp neutral 0:AWAIT shape. */                   // | || [B.1.1] DOC_SCR ||
static inline void omni_reg_table_scrub(omnicode_reg_table_t *out) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_SCR  ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1.1] SC_NUL  ||
    return;                                                                                                          // | || [B.1.1] SC_RET  ||
  }                                                                                                                  // | || [B.1.1] SC_ENL  ||
  omni_memzero_fixed(out, sizeof(*out));                                                                             // | || [B.1.1] SC_WIP  ||
  omni_reg_table_stamp_zeroed_(out);                                                                                 // | || [B.1.1] SC_STM  ||
}                                                                                                                    // | || [B.1.1] END_SCR ||
/** @brief Zero-fill an omnicode_reg_table_t honoring OMNI_REG_TABLE_SCRUB_ON_ZERO cleanly. */                       // | || [B.1.1] DOC_ZRO ||
static inline void omni_reg_table_zero(omnicode_reg_table_t *out) OMNI_NOEXCEPT {                                    // | || [B.1.1] FN_ZRO  ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1.1] ZR_NUL  ||
    return;                                                                                                          // | || [B.1.1] ZR_RET  ||
  }                                                                                                                  // | || [B.1.1] ZR_ENL  ||
#if (OMNI_REG_TABLE_SCRUB_ON_ZERO > 0)                                                                               // | || [B.1.1] ZR_SIF  ||
  omni_reg_table_scrub(out);                                                                                         // | || [B.1.1] ZR_SCR  ||
#else                                                                                                                // | || [B.1.1] ZR_SEL  ||
  omni_zero_bytes(out, sizeof(*out));                                                                                // | || [B.1.1] ZR_ZBY  ||
  omni_reg_table_stamp_zeroed_(out);                                                                                 // | || [B.1.1] ZR_STM  ||
#endif                                                                                                               // | || [B.1.1] ZR_SEN  ||
}                                                                                                                    // | || [B.1.1] END_ZRO ||
/** @brief Populate canonical 27-slot ABI table matching registers.toml & registers.tablet 1:1. */                   // | || [B.1.1] DOC_CAN ||
static inline void omni_reg_table_canonical(omnicode_reg_table_t *out) OMNI_NOEXCEPT {                               // | || [B.1.1] FN_CAN  ||
  static const omnicode_reg_seed_t seeds[OMNI_REG_SLOTS_TOTAL] = {                                                   // | || [B.1.1] SD_ARR  ||
      {(int8_t)OMNI_REG_NONE, (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM, (int16_t)0,                                    // | || [B.1.1] SD_0A   ||
       "000", "Z0", "none", "sink", "zero_sink", "xor/drop", "XZR", "x0"},                                           // | || [B.1.1] SD_0B   ||
      {(int8_t)OMNI_REG_THIS, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                         // | || [B.1.1] SD_P1A  ||
       "00+", "X+1", "this", "cursor", "nav", "RBX/RIP", "X19", "s1"},                                               // | || [B.1.1] SD_P1B  ||
      {(int8_t)OMNI_REG_MINE, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                         // | || [B.1.1] SD_P2A  ||
       "0+-", "X+2", "mine", "home", "nav", "RBP", "X29/FP", "s0/fp"},                                               // | || [B.1.1] SD_P2B  ||
      {(int8_t)OMNI_REG_OURS, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                         // | || [B.1.1] SD_P3A  ||
       "0+0", "X+3", "ours", "spool", "nav", "R12", "X20", "s2"},                                                    // | || [B.1.1] SD_P3B  ||
      {(int8_t)OMNI_REG_IT, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                           // | || [B.1.1] SD_P4A  ||
       "0++", "X+4", "it", "value", "value", "RAX", "X0/X21", "a0/s3"},                                              // | || [B.1.1] SD_P4B  ||
      {(int8_t)OMNI_REG_I, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                            // | || [B.1.1] SD_P5A  ||
       "+--", "X+5", "i", "self", "pronoun", "RDI", "X22", "s4"},                                                    // | || [B.1.1] SD_P5B  ||
      {(int8_t)OMNI_REG_YOU, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                          // | || [B.1.1] SD_P6A  ||
       "+-0", "X+6", "you", "caller", "pronoun", "RSI", "X23", "s5"},                                                // | || [B.1.1] SD_P6B  ||
      {(int8_t)OMNI_REG_THEY, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                         // | || [B.1.1] SD_P7A  ||
       "+-+", "X+7", "they", "other", "pronoun", "RDX", "X24", "s6"},                                                // | || [B.1.1] SD_P7B  ||
      {(int8_t)OMNI_REG_MYSELF, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                       // | || [B.1.1] SD_P8A  ||
       "+0-", "X+8", "myself", "state", "state", "RCX", "X25", "s7"},                                                // | || [B.1.1] SD_P8B  ||
      {(int8_t)OMNI_REG_EACH, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                         // | || [B.1.1] SD_P9A  ||
       "+00", "X+9", "each", "turn", "state", "R8", "X26", "s8"},                                                    // | || [B.1.1] SD_P9B  ||
      {(int8_t)OMNI_REG_ALL, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                          // | || [B.1.1] SD_P10A ||
       "+0+", "X+10", "all", "limit", "state", "R9", "X27", "s9"},                                                   // | || [B.1.1] SD_P10B ||
      {(int8_t)OMNI_REG_WHOM, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                         // | || [B.1.1] SD_P11A ||
       "++-", "X+11", "whom", "source", "flow", "R10", "X28", "s10"},                                                // | || [B.1.1] SD_P11B ||
      {(int8_t)OMNI_REG_WHICH, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                        // | || [B.1.1] SD_P12A ||
       "++0", "X+12", "which", "target", "flow", "R11", "X9", "s11"},                                                // | || [B.1.1] SD_P12B ||
      {(int8_t)OMNI_REG_WE, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, (int16_t)0,                                           // | || [B.1.1] SD_P13A ||
       "+++", "X+13", "we", "link", "link", "R13", "X30/LR", "ra/x1"},                                               // | || [B.1.1] SD_P13B ||
      {(int8_t)OMNI_REG_THAT, (uint8_t)OMNI_PLANE_CSR_NEGATIVE, (int16_t)0,                                          // | || [B.1.1] SD_N1A  ||
       "00-", "S-1", "that", "ground", "csr", "CR3/ptr", "TTBR0_EL1", "satp"},                                       // | || [B.1.1] SD_N1B  ||
      {(int8_t)OMNI_REG_THEIRS, (uint8_t)OMNI_PLANE_CSR_NEGATIVE, (int16_t)0,                                        // | || [B.1.1] SD_N2A  ||
       "0-+", "S-2", "theirs", "domain", "csr", "CR2/GDT", "FAR/VBAR", "stval/pmp"},                                 // | || [B.1.1] SD_N2B  ||
      {(int8_t)OMNI_REG_ITS, (uint8_t)OMNI_PLANE_CSR_NEGATIVE, (int16_t)0,                                           // | || [B.1.1] SD_N3A  ||
       "0-0", "S-3", "its", "local", "csr", "FS_BASE", "TPIDR_EL1", "tp/x4"},                                        // | || [B.1.1] SD_N3B  ||
      {(int8_t)OMNI_REG_ITSELF, (uint8_t)OMNI_PLANE_CSR_NEGATIVE, (int16_t)0,                                        // | || [B.1.1] SD_N4A  ||
       "0--", "S-4", "itself", "truth", "csr", "RFLAGS/err", "NZCV/ESR", "scause"},                                  // | || [B.1.1] SD_N4B  ||
      {(int8_t)OMNI_REG_ME, (uint8_t)OMNI_PLANE_CSR_NEGATIVE, (int16_t)0,                                            // | || [B.1.1] SD_N5A  ||
       "-++", "S-5", "me", "shield", "csr", "CR0/CR4", "SCTLR_EL1", "mstatus"},                                      // | || [B.1.1] SD_N5B  ||
      {(int8_t)OMNI_REG_YOURSELF, (uint8_t)OMNI_PLANE_CSR_NEGATIVE, (int16_t)0,                                      // | || [B.1.1] SD_N6A  ||
       "-+0", "S-6", "yourself", "clock", "csr", "RDTSC", "CNTVCT_EL0", "rdcycle"},                                  // | || [B.1.1] SD_N6B  ||
      {(int8_t)OMNI_REG_THEM, (uint8_t)OMNI_PLANE_CSR_NEGATIVE, (int16_t)0,                                          // | || [B.1.1] SD_N7A  ||
       "-+-", "S-7", "them", "bus", "csr", "hal_ptr", "hal_ptr", "hal_ptr"},                                         // | || [B.1.1] SD_N7B  ||
      {(int8_t)OMNI_REG_WHOSE, (uint8_t)OMNI_PLANE_CSR_NEGATIVE, (int16_t)0,                                         // | || [B.1.1] SD_N8A  ||
       "-0+", "S-8", "whose", "rights", "csr", "cap48_u64", "cap48_u64", "cap48_u64"},                               // | || [B.1.1] SD_N8B  ||
      {(int8_t)OMNI_REG_ANY, (uint8_t)OMNI_PLANE_EXT_RESERVED, (int16_t)0,                                           // | || [B.1.1] SD_N9A  ||
       "-00", "E-9", "any", "irq", "ext", "IDT/tf_ptr", "ELR/tf_ptr", "sepc/tf_ptr"},                                // | || [B.1.1] SD_N9B  ||
      {(int8_t)OMNI_REG_SOME, (uint8_t)OMNI_PLANE_EXT_RESERVED, (int16_t)0,                                          // | || [B.1.1] SD_N10A ||
       "-0-", "E-10", "some", "dma", "ext", "dma_ring", "dma_ring", "dma_ring"},                                     // | || [B.1.1] SD_N10B ||
      {(int8_t)OMNI_REG_THOSE, (uint8_t)OMNI_PLANE_EXT_RESERVED, (int16_t)0,                                         // | || [B.1.1] SD_N11A ||
       "--+", "E-11", "those", "vector", "ext", "XMM/MXCSR", "NEON/FPCR", "RVV/fcsr"},                               // | || [B.1.1] SD_N11B ||
      {(int8_t)OMNI_REG_THESE, (uint8_t)OMNI_PLANE_EXT_RESERVED, (int16_t)0,                                         // | || [B.1.1] SD_N12A ||
       "--0", "E-12", "these", "surface", "ext", "gpu_vram", "gpu_vram", "gpu_vram"},                                // | || [B.1.1] SD_N12B ||
      {(int8_t)OMNI_REG_US, (uint8_t)OMNI_PLANE_EXT_RESERVED, (int16_t)0,                                            // | || [B.1.1] SD_N13A ||
       "---", "E-13", "us", "power", "ext", "pwr_therm", "pwr_therm", "pwr_therm"}                                   // | || [B.1.1] SD_N13B ||
  };                                                                                                                 // | || [B.1.1] SD_END  ||
  size_t i;                                                                                                          // | || [B.1.1] CN_I    ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1.1] CN_NUL  ||
    return;                                                                                                          // | || [B.1.1] CN_RET  ||
  }                                                                                                                  // | || [B.1.1] CN_ENL  ||
  omni_zero_bytes(out, sizeof(*out));                                                                                // | || [B.1.1] CN_ZRO  ||
  out->address_min = (int8_t)OMNI_REG_ADDR_MIN;                                                                      // | || [B.1.1] CN_AMIN ||
  out->address_max = (int8_t)OMNI_REG_ADDR_MAX;                                                                      // | || [B.1.1] CN_AMAX ||
  out->slots_total = (uint8_t)OMNI_REG_SLOTS_TOTAL;                                                                  // | || [B.1.1] CN_TOT  ||
  out->stored_slots = (uint8_t)OMNI_REG_STORED_SLOTS;                                                                // | || [B.1.1] CN_STOR ||
  out->word_bytes = (uint8_t)OMNI_REG_WORD_BYTES;                                                                    // | || [B.1.1] CN_WB   ||
  out->regbank_size_bytes = (uint16_t)OMNI_REGBANK_SIZE_BYTES;                                                       // | || [B.1.1] CN_RBSZ ||
  out->planes[OMNI_PLANE_CENTER_EQUILIBRIUM].plane = (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM;                         // | || [B.1.1] CN_P0I  ||
  out->planes[OMNI_PLANE_CENTER_EQUILIBRIUM].polarity =                                                              // | || [B.1.1] CN_P0P1 ||
      omni_reg_plane_polarity((uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM);                                               // | || [B.1.1] CN_P0P2 ||
  out->planes[OMNI_PLANE_CENTER_EQUILIBRIUM].index_min = (int8_t)OMNI_REG_ZERO_SINK_INDEX;                           // | || [B.1.1] CN_P0MN ||
  out->planes[OMNI_PLANE_CENTER_EQUILIBRIUM].index_max = (int8_t)OMNI_REG_ZERO_SINK_INDEX;                           // | || [B.1.1] CN_P0MX ||
  out->planes[OMNI_PLANE_EXEC_POSITIVE].plane = (uint8_t)OMNI_PLANE_EXEC_POSITIVE;                                   // | || [B.1.1] CN_P1I  ||
  out->planes[OMNI_PLANE_EXEC_POSITIVE].polarity =                                                                   // | || [B.1.1] CN_P1P1 ||
      omni_reg_plane_polarity((uint8_t)OMNI_PLANE_EXEC_POSITIVE);                                                    // | || [B.1.1] CN_P1P2 ||
  out->planes[OMNI_PLANE_EXEC_POSITIVE].index_min = (int8_t)OMNI_REG_BANK_EXEC_BASE;                                 // | || [B.1.1] CN_P1MN ||
  out->planes[OMNI_PLANE_EXEC_POSITIVE].index_max = (int8_t)OMNI_REG_ADDR_MAX;                                       // | || [B.1.1] CN_P1MX ||
  out->planes[OMNI_PLANE_CSR_NEGATIVE].plane = (uint8_t)OMNI_PLANE_CSR_NEGATIVE;                                     // | || [B.1.1] CN_P2I  ||
  out->planes[OMNI_PLANE_CSR_NEGATIVE].polarity =                                                                    // | || [B.1.1] CN_P2P1 ||
      omni_reg_plane_polarity((uint8_t)OMNI_PLANE_CSR_NEGATIVE);                                                     // | || [B.1.1] CN_P2P2 ||
  out->planes[OMNI_PLANE_CSR_NEGATIVE].index_min = (int8_t)OMNI_REG_CSR_INDEX_MIN;                                   // | || [B.1.1] CN_P2MN ||
  out->planes[OMNI_PLANE_CSR_NEGATIVE].index_max = (int8_t)OMNI_REG_CSR_INDEX_MAX;                                   // | || [B.1.1] CN_P2MX ||
  out->planes[OMNI_PLANE_EXT_RESERVED].plane = (uint8_t)OMNI_PLANE_EXT_RESERVED;                                     // | || [B.1.1] CN_P3I  ||
  out->planes[OMNI_PLANE_EXT_RESERVED].polarity =                                                                    // | || [B.1.1] CN_P3P1 ||
      omni_reg_plane_polarity((uint8_t)OMNI_PLANE_EXT_RESERVED);                                                     // | || [B.1.1] CN_P3P2 ||
  out->planes[OMNI_PLANE_EXT_RESERVED].index_min = (int8_t)OMNI_REG_EXT_INDEX_MIN;                                   // | || [B.1.1] CN_P3MN ||
  out->planes[OMNI_PLANE_EXT_RESERVED].index_max = (int8_t)OMNI_REG_EXT_INDEX_MAX;                                   // | || [B.1.1] CN_P3MX ||
  for (i = 0U; i < (size_t)OMNI_REG_SLOTS_TOTAL; ++i) {                                                              // | || [B.1.1] CN_LP   ||
    const omnicode_reg_seed_t *s = &seeds[i];                                                                        // | || [B.1.1] CN_PTR  ||
    omni_set_reg_entry(                                                                                              // | || [B.1.1] CN_CL1  ||
        &out->entries[i], s->index, s->tribble, s->code, s->name, s->alias, s->plane,                                // | || [B.1.1] CN_CL2  ||
        s->group, omni_reg_storage_offset(s->index), s->x86_64, s->arm64, s->riscv64);                               // | || [B.1.1] CN_CL3  ||
  }                                                                                                                  // | || [B.1.1] CN_ELP  ||
}                                                                                                                    // | || [B.1.1] END_CAN ||
// || | ---[ B.1.2: O(1) Nospec Architectural Index Lookup (-13..0..+13 -> RegSpec*) ]--------------------------------- | || [B.1.2] IDX_LKP ||
/** @brief O(1) nospec lookup of a register descriptor by signed index [-13..+13], or OMNI_NULL. */                  // | || [B.1.2] DOC_ILK ||
OMNI_NODISCARD static inline const omnicode_reg_spec_t *omni_reg_lookup_by_index(                                    // | || [B.1.2] FN_ILK1 ||
    const omnicode_reg_table_t *t, int8_t index                                                                      // | || [B.1.2] FN_ILK2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_ILK3 ||
  const int raw_slot = omni_reg_canonical_slot(index);                                                               // | || [B.1.2] ILK_RAW ||
  size_t safe_slot;                                                                                                  // | || [B.1.2] ILK_SAF ||
  if ((t == OMNI_NULL) || (raw_slot < 0)) {                                                                          // | || [B.1.2] ILK_NUL ||
    return (const omnicode_reg_spec_t *)OMNI_NULL;                                                                   // | || [B.1.2] ILK_RNL ||
  }                                                                                                                  // | || [B.1.2] ILK_ENL ||
  safe_slot = omni_index_nospec((size_t)raw_slot, (size_t)OMNI_REG_SLOTS_TOTAL);                                     // | || [B.1.2] ILK_NSP ||
  if (t->entries[safe_slot].index != index) {                                                                        // | || [B.1.2] ILK_CHK ||
    return (const omnicode_reg_spec_t *)OMNI_NULL;                                                                   // | || [B.1.2] ILK_MIS ||
  }                                                                                                                  // | || [B.1.2] ILK_ECH ||
  return &t->entries[safe_slot];                                                                                   // ==| || [B.1.2] ILK_HIT ||
}                                                                                                                    // | || [B.1.2] END_ILK ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Policy Validator, Null-Sink Resolver & Fixed-Buffer Bounds Guard | Z=0 POLICY ]-------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Validates/resolves 8B Leaf 2 policy PODs (Null-Sink-Dominant) & enforces RegSpec length/NUL bounds. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Blocks disarmed Z0_LOCK (-2), missing output sinks (-1) & corrupted length over-reads cleanly.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 runs t4_meet/validate/resolve; B.2.2 locks omni_reg_spec_lengths_ok_ across all 7 buffers.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Monotone T4 Meet, Policy Defaults, 8B Validator & Null-Sink-Dominant Resolver ]-------------------- | || [B.2.1] POLICY  ||
/** @brief Combine two Leaf 2 T4 statuses via monotone meet-semilattice (-2 < -1 < 0 < +1). */                       // | || [B.2.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_t4_meet(                                  // | || [B.2.1] FN_MT1  ||
    enum omnicode_reg_table_status a, enum omnicode_reg_table_status b) OMNI_NOEXCEPT {                              // | || [B.2.1] FN_MT2  ||
  return OMNI_CATCH_OR((int)a < (int)b, a, b);                                                                     // ==| || [B.2.1] MT_RET  ||
}                                                                                                                    // | || [B.2.1] END_MT  ||
/** @brief Return active compiled Leaf 2 policy POD from O.4.2 valves cleanly. */                                    // | || [B.2.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_reg_table_cfg_t                                                                // | || [B.2.1] RET_DCF ||
omni_reg_table_default_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [B.2.1] FN_DCF  ||
  const omnicode_reg_table_cfg_t cfg = OMNI_REG_TABLE_DEFAULT_CFG;                                                   // | || [B.2.1] DCF_MK  ||
  return cfg;                                                                                                      // ==| || [B.2.1] DCF_RET ||
}                                                                                                                    // | || [B.2.1] END_DCF ||
/** @brief Return pure baseline survival fallback Leaf 2 policy POD pinned to O.3 ideals. */                         // | || [B.2.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_reg_table_cfg_t                                                                // | || [B.2.1] RET_FCF ||
omni_reg_table_fallback_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.2.1] FN_FCF  ||
  const omnicode_reg_table_cfg_t cfg = OMNI_REG_TABLE_FALLBACK_CFG;                                                  // | || [B.2.1] FCF_MK  ||
  return cfg;                                                                                                      // ==| || [B.2.1] FCF_RET ||
}                                                                                                                    // | || [B.2.1] END_FCF ||
/** @brief Validate 8B Leaf 2 policy POD: +1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT (Z0/void). */                    // | || [B.2.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_validate_cfg(                             // | || [B.2.1] FN_VAL1 ||
    const omnicode_reg_table_cfg_t *cfg                                                                              // | || [B.2.1] FN_VAL2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_VAL3 ||
  unsigned int mmask;                                                                                                // | || [B.2.1] VL_MM   ||
  bool void_hit;                                                                                                     // | || [B.2.1] VL_VH   ||
  bool z0_disarmed;                                                                                                  // | || [B.2.1] VL_Z0B  ||
  bool full_strict;                                                                                                  // | || [B.2.1] VL_FS   ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.1] VL_NUL  ||
    return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                           // | || [B.2.1] VL_RNL  ||
  }                                                                                                                  // | || [B.2.1] VL_ENL  ||
  mmask = (unsigned int)cfg->mode_mask;                                                                              // | || [B.2.1] VL_GM   ||
  void_hit = (cfg->version_tag == 0U) || (cfg->version_tag == OMNI_REG_TABLE_VOID_REV32)                             // | || [B.2.1] VL_VH1  ||
      || (cfg->mode_mask == OMNI_REG_TABLE_VOID_U8)                                                                  // | || [B.2.1] VL_VH2  ||
      || (cfg->require_alias_parity == OMNI_REG_TABLE_VOID_U8)                                                       // | || [B.2.1] VL_VH3  ||
      || (cfg->strict_seed_parity == OMNI_REG_TABLE_VOID_U8)                                                         // | || [B.2.1] VL_VH4  ||
      || (cfg->scrub_on_zero == OMNI_REG_TABLE_VOID_U8);                                                             // | || [B.2.1] VL_VH5  ||
  z0_disarmed = ((mmask & (unsigned int)OMNI_REG_TABLE_MODE_Z0_LOCK) == 0U);                                         // | || [B.2.1] VL_Z0L  ||
  OMNI_TRIPWIRE_GATE(!void_hit && !z0_disarmed, OMNI_REG_TABLE_STATUS_HALT);                                         // | || [B.2.1] VL_RHL  ||
  if ((cfg->version_tag != (uint32_t)OMNI_REG_TABLE_INTERFACE_REV)                                                   // | || [B.2.1] VL_REV  ||
      || ((mmask & (~(unsigned int)OMNI_REG_TABLE_MODE_ALL)) != 0U)                                                  // | || [B.2.1] VL_HIM  ||
      || (cfg->require_alias_parity > (uint8_t)1U) || (cfg->strict_seed_parity > (uint8_t)1U)                        // | || [B.2.1] VL_FL1  ||
      || (cfg->scrub_on_zero > (uint8_t)1U)) {                                                                       // | || [B.2.1] VL_FL2  ||
    return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                           // | || [B.2.1] VL_RFL  ||
  }                                                                                                                  // | || [B.2.1] VL_EFL  ||
  full_strict = (mmask == (unsigned int)OMNI_REG_TABLE_MODE_ALL)                                                     // | || [B.2.1] VL_FS1  ||
      && (cfg->require_alias_parity == (uint8_t)1U) && (cfg->strict_seed_parity == (uint8_t)1U)                      // | || [B.2.1] VL_FS2  ||
      && (cfg->scrub_on_zero == (uint8_t)1U);                                                                        // | || [B.2.1] VL_FS3  ||
  return OMNI_CATCH_OR(                                                                                              // | || [B.2.1] VL_OK1  ||
      full_strict, OMNI_REG_TABLE_STATUS_PROCEED, OMNI_REG_TABLE_STATUS_AWAIT);                                    // ==| || [B.2.1] VL_OK3  ||
}                                                                                                                    // | || [B.2.1] END_VAL ||
/** @brief Return true iff 2-bit provenance tag lies inside [0..3]. */                                               // | || [B.2.1] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_reg_table_source_is_valid(                                                    // | || [B.2.1] FN_SV1  ||
    omnicode_reg_table_source_t src) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_SV2  ||
  const int raw = (int)src;                                                                                          // | || [B.2.1] SV_RAW  ||
  return (raw >= (int)OMNI_REG_TABLE_SRC_FALLBACK) && (raw <= (int)OMNI_REG_TABLE_SRC_CONFIG_DATA);                // ==| || [B.2.1] SV_RET  ||
}                                                                                                                    // | || [B.2.1] END_SV  ||
/** @brief Return true iff 2-bit provenance represents pure O.4.2 fallback (0). */                                   // | || [B.2.1] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_reg_table_source_is_fallback(                                                 // | || [B.2.1] FN_SF1  ||
    omnicode_reg_table_source_t src) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_SF2  ||
  return src == OMNI_REG_TABLE_SRC_FALLBACK;                                                                       // ==| || [B.2.1] SF_RET  ||
}                                                                                                                    // | || [B.2.1] END_SF  ||
/** @brief Return true iff 2-bit provenance has the CONFIG bit (bit 0) active. */                                    // | || [B.2.1] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_reg_table_source_has_config(                                                  // | || [B.2.1] FN_SC1  ||
    omnicode_reg_table_source_t src) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_SC2  ||
  return omni_reg_table_source_is_valid(src)                                                                         // | || [B.2.1] SC_C1   ||
      && (((unsigned int)src & (unsigned int)OMNI_REG_TABLE_SRC_CONFIG) != 0U);                                    // ==| || [B.2.1] SC_RET  ||
}                                                                                                                    // | || [B.2.1] END_SC  ||
/** @brief Return true iff 2-bit provenance has the DATA/CALLER bit (bit 1) active. */                               // | || [B.2.1] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_reg_table_source_has_data(                                                    // | || [B.2.1] FN_SD1  ||
    omnicode_reg_table_source_t src) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_SD2  ||
  return omni_reg_table_source_is_valid(src)                                                                         // | || [B.2.1] SD_C1   ||
      && (((unsigned int)src & (unsigned int)OMNI_REG_TABLE_SRC_CALLER) != 0U);                                    // ==| || [B.2.1] SD_RET  ||
}                                                                                                                    // | || [B.2.1] END_SD  ||
/** @brief Null-Sink-Dominant atomic Leaf 2 policy resolver accepting 2-bit caller provenance. */                    // | || [B.2.1] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_resolve_cfg_from(                         // | || [B.2.1] FN_RF1  ||
    const omnicode_reg_table_cfg_t *caller_cfg,                                                                      // | || [B.2.1] FN_RF2  ||
    omnicode_reg_table_source_t caller_src,                                                                          // | || [B.2.1] FN_RFS  ||
    omnicode_reg_table_cfg_t *OMNI_RESTRICT out_effective,                                                           // | || [B.2.1] FN_RF3  ||
    omnicode_reg_table_source_t *OMNI_RESTRICT out_source                                                            // | || [B.2.1] FN_RF4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_RF5  ||
  omnicode_reg_table_cfg_t cand;                                                                                     // | || [B.2.1] RS_CND  ||
  omnicode_reg_table_source_t src;                                                                                   // | || [B.2.1] RS_SRC  ||
  enum omnicode_reg_table_status st;                                                                                 // | || [B.2.1] RS_ST   ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.2.1] RS_DOM1 ||
      (caller_cfg == OMNI_NULL)                                                                                      // | || [B.2.1] RS_DOM2 ||
          || (omni_reg_table_validate_cfg(caller_cfg) != OMNI_REG_TABLE_STATUS_HALT),                                // | || [B.2.1] RS_DOM3 ||
      OMNI_REG_TABLE_STATUS_HALT);                                                                                   // | || [B.2.1] RS_DOM4 ||
  if ((out_effective == OMNI_NULL) || !omni_reg_table_source_is_valid(caller_src)) {                                 // | || [B.2.1] RS_NUL  ||
    return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                           // | || [B.2.1] RS_RNL  ||
  }                                                                                                                  // | || [B.2.1] RS_ENL  ||
  if (caller_cfg == OMNI_NULL) {                                                                                     // | || [B.2.1] RS_DEF  ||
    cand = omni_reg_table_default_cfg();                                                                             // | || [B.2.1] RS_DCF  ||
    src = (OMNI_REG_TABLE_CFG_INJECTED > 0)                                                                          // | || [B.2.1] RS_DS1  ||
        ? OMNI_REG_TABLE_SRC_CONFIG : OMNI_REG_TABLE_SRC_FALLBACK;                                                   // | || [B.2.1] RS_DS2  ||
    st = omni_reg_table_validate_cfg(&cand);                                                                         // | || [B.2.1] RS_DVL  ||
    if (st < OMNI_REG_TABLE_STATUS_AWAIT) {                                                                          // | || [B.2.1] RS_DER  ||
      return st;                                                                                                     // | || [B.2.1] RS_DRT  ||
    }                                                                                                                // | || [B.2.1] RS_EER  ||
    *out_effective = cand;                                                                                           // | || [B.2.1] RS_DW   ||
    if (out_source != OMNI_NULL) {                                                                                   // | || [B.2.1] RS_DSW  ||
      *out_source = src;                                                                                             // | || [B.2.1] RS_DSX  ||
    }                                                                                                                // | || [B.2.1] RS_EDS  ||
    return OMNI_REG_TABLE_STATUS_AWAIT;                                                                              // | || [B.2.1] RS_DAW  ||
  }                                                                                                                  // | || [B.2.1] RS_EDF  ||
  st = omni_reg_table_validate_cfg(caller_cfg);                                                                      // | || [B.2.1] RS_CVL  ||
  if (st < OMNI_REG_TABLE_STATUS_AWAIT) {                                                                            // | || [B.2.1] RS_CER  ||
    return st;                                                                                                       // | || [B.2.1] RS_CRT  ||
  }                                                                                                                  // | || [B.2.1] RS_ECE  ||
  src = OMNI_CATCH_OR(caller_src == OMNI_REG_TABLE_SRC_FALLBACK,                                                     // | || [B.2.1] RS_ES1  ||
      OMNI_REG_TABLE_SRC_CALLER, caller_src);                                                                        // | || [B.2.1] RS_ES2  ||
  *out_effective = *caller_cfg;                                                                                      // | || [B.2.1] RS_CW   ||
  if (out_source != OMNI_NULL) {                                                                                     // | || [B.2.1] RS_CSW  ||
    *out_source = src;                                                                                               // | || [B.2.1] RS_CSX  ||
  }                                                                                                                  // | || [B.2.1] RS_ECS  ||
  if (omni_reg_table_source_has_config(src)) {                                                                       // | || [B.2.1] RS_CIF  ||
    return omni_reg_table_t4_meet(st, OMNI_REG_TABLE_STATUS_AWAIT);                                                  // | || [B.2.1] RS_CAW  ||
  }                                                                                                                  // | || [B.2.1] RS_CEN  ||
  return st;                                                                                                       // ==| || [B.2.1] RS_RET  ||
}                                                                                                                    // | || [B.2.1] END_RF  ||
/** @brief Null-Sink-Dominant atomic Leaf 2 policy resolver (HALT dominates NULL sink). */                           // | || [B.2.1] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_resolve_cfg(                              // | || [B.2.1] FN_RES1 ||
    const omnicode_reg_table_cfg_t *caller_cfg,                                                                      // | || [B.2.1] FN_RES2 ||
    omnicode_reg_table_cfg_t *OMNI_RESTRICT out_effective,                                                           // | || [B.2.1] FN_RES3 ||
    omnicode_reg_table_source_t *OMNI_RESTRICT out_source                                                            // | || [B.2.1] FN_RES4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_RES5 ||
  return omni_reg_table_resolve_cfg_from(                                                                            // | || [B.2.1] RS_DL1  ||
      caller_cfg, OMNI_REG_TABLE_SRC_CALLER, out_effective, out_source);                                           // ==| || [B.2.1] RS_DL2  ||
}                                                                                                                    // | || [B.2.1] END_RES ||
// || | ---[ B.2.2: Fixed-Capacity RegSpec Length & NUL-Termination Bounds Guard ]------------------------------------- | || [B.2.2] BOUNDS  ||
/** @brief Verify all 7 RegSpec string lengths fit strictly < cap & end in NUL. */                                   // | || [B.2.2] DOC_LOK ||
OMNI_NODISCARD static inline bool omni_reg_spec_lengths_ok_(                                                         // | || [B.2.2] FN_LOK1 ||
    const omnicode_reg_spec_t *e                                                                                     // | || [B.2.2] FN_LOK2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_LOK3 ||
  const size_t c_cap = (size_t)OMNI_REG_CODE_CAP;                                                                    // | || [B.2.2] LK_CC   ||
  const size_t l_cap = (size_t)OMNI_REG_LABEL_CAP;                                                                   // | || [B.2.2] LK_LC   ||
  if (e == OMNI_NULL) {                                                                                              // | || [B.2.2] LK_NUL  ||
    return false;                                                                                                    // | || [B.2.2] LK_RNL  ||
  }                                                                                                                  // | || [B.2.2] LK_ENL  ||
  if ((e->tribble[(size_t)OMNI_REG_TRIBBLE_LEN] != '\0') || !omni_tribble_is_valid(e->tribble)) {                    // | || [B.2.2] LK_TRI  ||
    return false;                                                                                                    // | || [B.2.2] LK_RTR  ||
  }                                                                                                                  // | || [B.2.2] LK_ETR  ||
  if ((e->code_len == 0U) || (e->code_len > (uint8_t)OMNI_REG_CODE_MAX_LEN)                                          // | || [B.2.2] LK_CD1  ||
      || (e->code[omni_index_nospec((size_t)e->code_len, c_cap)] != '\0')) {                                         // | || [B.2.2] LK_CD2  ||
    return false;                                                                                                    // | || [B.2.2] LK_RCD  ||
  }                                                                                                                  // | || [B.2.2] LK_ECD  ||
  if ((e->name_len == 0U) || (e->name_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                         // | || [B.2.2] LK_NM1  ||
      || (e->name[omni_index_nospec((size_t)e->name_len, l_cap)] != '\0')                                            // | || [B.2.2] LK_NM2A ||
      || (e->alias_len == 0U) || (e->alias_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                    // | || [B.2.2] LK_NM2B ||
      || (e->alias[omni_index_nospec((size_t)e->alias_len, l_cap)] != '\0')) {                                       // | || [B.2.2] LK_NM3  ||
    return false;                                                                                                    // | || [B.2.2] LK_RNM  ||
  }                                                                                                                  // | || [B.2.2] LK_ENM  ||
  if ((e->group_len == 0U) || (e->group_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                       // | || [B.2.2] LK_GR1  ||
      || (e->group[omni_index_nospec((size_t)e->group_len, l_cap)] != '\0')                                          // | || [B.2.2] LK_GR2A ||
      || (e->x86_64_len == 0U) || (e->x86_64_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                  // | || [B.2.2] LK_GR2B ||
      || (e->x86_64[omni_index_nospec((size_t)e->x86_64_len, l_cap)] != '\0')) {                                     // | || [B.2.2] LK_GR3  ||
    return false;                                                                                                    // | || [B.2.2] LK_RGR  ||
  }                                                                                                                  // | || [B.2.2] LK_EGR  ||
  if ((e->arm64_len == 0U) || (e->arm64_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                       // | || [B.2.2] LK_AR1  ||
      || (e->arm64[omni_index_nospec((size_t)e->arm64_len, l_cap)] != '\0')                                          // | || [B.2.2] LK_AR2A ||
      || (e->riscv64_len == 0U) || (e->riscv64_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                // | || [B.2.2] LK_AR2B ||
      || (e->riscv64[omni_index_nospec((size_t)e->riscv64_len, l_cap)] != '\0')) {                                   // | || [B.2.2] LK_AR3  ||
    return false;                                                                                                    // | || [B.2.2] LK_RAR  ||
  }                                                                                                                  // | || [B.2.2] LK_EAR  ||
  return true;                                                                                                     // ==| || [B.2.2] LK_OK   ||
}                                                                                                                    // | || [B.2.2] END_LOK ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy-Steered Table Verifier, Token Lookup & Hardened Byte Comparators | Z=0 VERIFIER ]------+ || [B.3] VERIFY_EQ ||
// || | DOC: WHAT - Verifies 3^3 tribble bijection, 13/13 symmetry, 54 tokens, bounded lookups & byte-exact equality.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Closes duplicate-"000" symmetry gaps & corrupted length over-reads while preserving legacy APIs.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 runs omni_reg_table_eval & is_valid; B.3.2 exposes hardened lookup, equal & protocol_status.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Policy-Steered 27-Slot RegisterTable Evaluator & Preserved Boolean Verifier ]---------------------- | || [B.3.1] EVAL    ||
/** @brief Evaluate a 27-slot RegisterTable under optional Leaf 2 policy (+1/0/-1/-2). */                            // | || [B.3.1] DOC_EVL ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_eval(                                     // | || [B.3.1] FN_EVL1 ||
    const omnicode_reg_table_t *t, const omnicode_reg_table_cfg_t *cfg                                               // | || [B.3.1] FN_EVL2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_EVL3 ||
  omnicode_reg_table_cfg_t eff = omni_reg_table_default_cfg();                                                       // | || [B.3.1] EV_EFF  ||
  enum omnicode_reg_table_status cfg_st;                                                                             // | || [B.3.1] EV_CST  ||
  size_t i;                                                                                                          // | || [B.3.1] EV_I    ||
  size_t j;                                                                                                          // | || [B.3.1] EV_J    ||
  int8_t k;                                                                                                          // | || [B.3.1] EV_K    ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.1] EV_CIF  ||
    eff = *cfg;                                                                                                      // | || [B.3.1] EV_CCP  ||
  }                                                                                                                  // | || [B.3.1] EV_CEN  ||
  cfg_st = omni_reg_table_validate_cfg(&eff);                                                                        // | || [B.3.1] EV_CVL  ||
  if (cfg_st < OMNI_REG_TABLE_STATUS_AWAIT) {                                                                        // | || [B.3.1] EV_CER  ||
    return cfg_st;                                                                                                   // | || [B.3.1] EV_CRT  ||
  }                                                                                                                  // | || [B.3.1] EV_ECE  ||
  if (t == OMNI_NULL) {                                                                                              // | || [B.3.1] EV_NUL  ||
    return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                           // | || [B.3.1] EV_RNL  ||
  }                                                                                                                  // | || [B.3.1] EV_ENL  ||
  if ((t->slots_total == 0U) && (t->stored_slots == 0U) && (t->regbank_size_bytes == 0U)) {                          // | || [B.3.1] EV_ZRO  ||
    return OMNI_REG_TABLE_STATUS_AWAIT;                                                                              // | || [B.3.1] EV_AWT  ||
  }                                                                                                                  // | || [B.3.1] EV_EZR  ||
  if ((t->address_min != (int8_t)OMNI_REG_ADDR_MIN) || (t->address_max != (int8_t)OMNI_REG_ADDR_MAX)                 // | || [B.3.1] EV_HD1  ||
      || (t->slots_total != (uint8_t)OMNI_REG_SLOTS_TOTAL)                                                           // | || [B.3.1] EV_HD2  ||
      || (t->stored_slots != (uint8_t)OMNI_REG_STORED_SLOTS)                                                         // | || [B.3.1] EV_HD3  ||
      || (t->word_bytes != (uint8_t)OMNI_REG_WORD_BYTES)                                                             // | || [B.3.1] EV_HD4  ||
      || (t->regbank_size_bytes != (uint16_t)OMNI_REGBANK_SIZE_BYTES)) {                                             // | || [B.3.1] EV_HD5  ||
    return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                           // | || [B.3.1] EV_RHD  ||
  }                                                                                                                  // | || [B.3.1] EV_EHD  ||
  for (i = 0U; i < (size_t)OMNI_REG_PLANE_COUNT; ++i) {                                                              // | || [B.3.1] EV_PLP  ||
    const omnicode_plane_spec_t *p = &t->planes[i];                                                                  // | || [B.3.1] EV_PP   ||
    if ((p->plane != (uint8_t)i) || (p->polarity != omni_reg_plane_polarity((uint8_t)i))                             // | || [B.3.1] EV_PC1  ||
        || (p->index_min > p->index_max)) {                                                                          // | || [B.3.1] EV_PC2  ||
      return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                         // | || [B.3.1] EV_RPL  ||
    }                                                                                                                // | || [B.3.1] EV_EPC  ||
  }                                                                                                                  // | || [B.3.1] EV_EPLP ||
  if (eff.strict_seed_parity != 0U) {                                                                                // | || [B.3.1] EV_SSP  ||
    if ((t->planes[OMNI_PLANE_CENTER_EQUILIBRIUM].index_min != (int8_t)OMNI_REG_ZERO_SINK_INDEX)                     // | || [B.3.1] EV_S0A  ||
        || (t->planes[OMNI_PLANE_CENTER_EQUILIBRIUM].index_max != (int8_t)OMNI_REG_ZERO_SINK_INDEX)                  // | || [B.3.1] EV_S0B  ||
        || (t->planes[OMNI_PLANE_EXEC_POSITIVE].index_min != (int8_t)OMNI_REG_BANK_EXEC_BASE)                        // | || [B.3.1] EV_S1A  ||
        || (t->planes[OMNI_PLANE_EXEC_POSITIVE].index_max != (int8_t)OMNI_REG_ADDR_MAX)                              // | || [B.3.1] EV_S1B  ||
        || (t->planes[OMNI_PLANE_CSR_NEGATIVE].index_min != (int8_t)OMNI_REG_CSR_INDEX_MIN)                          // | || [B.3.1] EV_S2A  ||
        || (t->planes[OMNI_PLANE_CSR_NEGATIVE].index_max != (int8_t)OMNI_REG_CSR_INDEX_MAX)                          // | || [B.3.1] EV_S2B  ||
        || (t->planes[OMNI_PLANE_EXT_RESERVED].index_min != (int8_t)OMNI_REG_EXT_INDEX_MIN)                          // | || [B.3.1] EV_S3A  ||
        || (t->planes[OMNI_PLANE_EXT_RESERVED].index_max != (int8_t)OMNI_REG_EXT_INDEX_MAX)) {                       // | || [B.3.1] EV_S3B  ||
      return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                         // | || [B.3.1] EV_RSS  ||
    }                                                                                                                // | || [B.3.1] EV_ESS  ||
  }                                                                                                                  // | || [B.3.1] EV_ESSP ||
  if ((t->entries[0].index != (int8_t)OMNI_REG_ZERO_SINK_INDEX)                                                      // | || [B.3.1] EV_Z0A  ||
      || (t->entries[0].plane != (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM)                                             // | || [B.3.1] EV_Z0B  ||
      || (t->entries[0].storage_offset_bytes != (int16_t)OMNI_REG_OFFSET_UNBACKED)                                   // | || [B.3.1] EV_Z0C  ||
      || !omni_span_bytes_eq(t->entries[0].tribble, "000", (size_t)OMNI_REG_TRIBBLE_LEN)) {                          // | || [B.3.1] EV_Z0D  ||
    return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                           // | || [B.3.1] EV_RZ0  ||
  }                                                                                                                  // | || [B.3.1] EV_EZ0  ||
  if ((eff.strict_seed_parity != 0U)                                                                                 // | || [B.3.1] EV_ZC1  ||
      && ((t->entries[0].code_len != (uint8_t)OMNI_REG_TABLE_Z0_CODE_LEN)                                            // | || [B.3.1] EV_ZC2  ||
          || !omni_span_bytes_eq(t->entries[0].code, "Z0", (size_t)OMNI_REG_TABLE_Z0_CODE_LEN))) {                   // | || [B.3.1] EV_ZC3  ||
    return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                           // | || [B.3.1] EV_RZC  ||
  }                                                                                                                  // | || [B.3.1] EV_EZC  ||
  for (k = (int8_t)1; k <= (int8_t)OMNI_REG_SYMMETRY_PAIRS; ++k) {                                                   // | || [B.3.1] EV_KLP  ||
    const omnicode_reg_spec_t *pos = &t->entries[(size_t)k];                                                         // | || [B.3.1] EV_POS  ||
    const omnicode_reg_spec_t *neg = &t->entries[(size_t)OMNI_REG_EXEC_COUNT + (size_t)k];                           // | || [B.3.1] EV_NEG  ||
    char flip[OMNI_REG_TRIBBLE_BUF_BYTES];                                                                           // | || [B.3.1] EV_FLP  ||
    char back[OMNI_REG_TRIBBLE_BUF_BYTES];                                                                           // | || [B.3.1] EV_BCK  ||
    int8_t dec_p = (int8_t)0;                                                                                        // | || [B.3.1] EV_DCP  ||
    int8_t dec_n = (int8_t)0;                                                                                        // | || [B.3.1] EV_DCN  ||
    if ((pos->index != k) || (neg->index != (int8_t)(-k))                                                            // | || [B.3.1] EV_KC1  ||
        || (pos->storage_offset_bytes != omni_reg_storage_offset(k))                                                 // | || [B.3.1] EV_KC2  ||
        || (neg->storage_offset_bytes != omni_reg_storage_offset((int8_t)(-k)))) {                                   // | || [B.3.1] EV_KC3  ||
      return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                         // | || [B.3.1] EV_RK1  ||
    }                                                                                                                // | || [B.3.1] EV_EK1  ||
    if (((unsigned int)eff.mode_mask & (unsigned int)OMNI_REG_TABLE_MODE_SYMMETRY) != 0U) {                          // | || [B.3.1] EV_SYM  ||
      omni_tribble_negate(pos->tribble, flip);                                                                       // | || [B.3.1] EV_NG1  ||
      omni_tribble_negate(neg->tribble, back);                                                                       // | || [B.3.1] EV_NG2  ||
      if (!omni_span_bytes_eq(flip, neg->tribble, (size_t)OMNI_REG_TRIBBLE_LEN)                                      // | || [B.3.1] EV_TC1  ||
          || !omni_span_bytes_eq(back, pos->tribble, (size_t)OMNI_REG_TRIBBLE_LEN)                                   // | || [B.3.1] EV_TC2  ||
          || !omni_tribble_decode_index(pos->tribble, &dec_p) || (dec_p != k)                                        // | || [B.3.1] EV_TC3  ||
          || !omni_tribble_decode_index(neg->tribble, &dec_n) || (dec_n != (int8_t)(-k))) {                          // | || [B.3.1] EV_TC4  ||
        return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                       // | || [B.3.1] EV_RK2  ||
      }                                                                                                              // | || [B.3.1] EV_ETC  ||
    }                                                                                                                // | || [B.3.1] EV_ESYM ||
  }                                                                                                                  // | || [B.3.1] EV_EKLP ||
  for (i = 0U; i < (size_t)OMNI_REG_SLOTS_TOTAL; ++i) {                                                              // | || [B.3.1] EV_LP0  ||
    const omnicode_reg_spec_t *e = &t->entries[i];                                                                   // | || [B.3.1] EV_EP0  ||
    if ((e->plane != omni_reg_plane_for_index(e->index)) || !omni_reg_spec_lengths_ok_(e)) {                         // | || [B.3.1] EV_EC1  ||
      return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                         // | || [B.3.1] EV_RE1  ||
    }                                                                                                                // | || [B.3.1] EV_EEC  ||
    if ((eff.require_alias_parity != 0U)                                                                             // | || [B.3.1] EV_SA1  ||
        && (e->name_len == e->alias_len)                                                                             // | || [B.3.1] EV_SA2  ||
        && omni_span_bytes_eq(e->name, e->alias, (size_t)e->name_len)) {                                             // | || [B.3.1] EV_SA3  ||
      return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                         // | || [B.3.1] EV_RSA  ||
    }                                                                                                                // | || [B.3.1] EV_ESA  ||
  }                                                                                                                  // | || [B.3.1] EV_EL0  ||
  for (i = 0U; i < (size_t)OMNI_REG_SLOTS_TOTAL; ++i) {                                                              // | || [B.3.1] EV_ULP1 ||
    const omnicode_reg_spec_t *e = &t->entries[i];                                                                   // | || [B.3.1] EV_EP   ||
    for (j = i + 1U; j < (size_t)OMNI_REG_SLOTS_TOTAL; ++j) {                                                        // | || [B.3.1] EV_ULP2 ||
      const omnicode_reg_spec_t *o = &t->entries[j];                                                                 // | || [B.3.1] EV_OP   ||
      if (((e->code_len == o->code_len)                                                                              // | || [B.3.1] EV_UQ1A ||
           && omni_span_bytes_eq(e->code, o->code, (size_t)e->code_len))                                             // | || [B.3.1] EV_UQ1B ||
          || ((e->name_len == o->name_len)                                                                           // | || [B.3.1] EV_UQ2A ||
              && omni_span_bytes_eq(e->name, o->name, (size_t)e->name_len))) {                                       // | || [B.3.1] EV_UQ2B ||
        return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                       // | || [B.3.1] EV_RUQ1 ||
      }                                                                                                              // | || [B.3.1] EV_EUQ1 ||
      if ((eff.require_alias_parity != 0U)                                                                           // | || [B.3.1] EV_AL1  ||
          && (((unsigned int)eff.mode_mask & (unsigned int)OMNI_REG_TABLE_MODE_TOKENS) != 0U)) {                     // | || [B.3.1] EV_AL2  ||
        if (((e->alias_len == o->alias_len)                                                                          // | || [B.3.1] EV_UQ3A ||
             && omni_span_bytes_eq(e->alias, o->alias, (size_t)e->alias_len))                                        // | || [B.3.1] EV_UQ3B ||
            || ((e->name_len == o->alias_len)                                                                        // | || [B.3.1] EV_UQ4A ||
                && omni_span_bytes_eq(e->name, o->alias, (size_t)e->name_len))                                       // | || [B.3.1] EV_UQ4B ||
            || ((e->alias_len == o->name_len)                                                                        // | || [B.3.1] EV_UQ5A ||
                && omni_span_bytes_eq(e->alias, o->name, (size_t)e->alias_len))) {                                   // | || [B.3.1] EV_UQ5B ||
          return OMNI_REG_TABLE_STATUS_ROLLBACK;                                                                     // | || [B.3.1] EV_RUQ2 ||
        }                                                                                                            // | || [B.3.1] EV_EUQ2 ||
      }                                                                                                              // | || [B.3.1] EV_EAL  ||
    }                                                                                                                // | || [B.3.1] EV_EU2  ||
  }                                                                                                                  // | || [B.3.1] EV_EU1  ||
  return cfg_st;                                                                                                   // ==| || [B.3.1] EV_OK   ||
}                                                                                                                    // | || [B.3.1] END_EVL ||
/** @brief Preserved boolean verifier requiring full +1:PROCEED 27-slot / 54-token parity. */                        // | || [B.3.1] DOC_VLD ||
OMNI_NODISCARD static inline bool omni_reg_table_is_valid(                                                           // | || [B.3.1] FN_VLD1 ||
    const omnicode_reg_table_t *t                                                                                    // | || [B.3.1] FN_VLD2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_VLD3 ||
  return omni_reg_table_eval(t, (const omnicode_reg_table_cfg_t *)OMNI_NULL)                                         // | || [B.3.1] VL_C1   ||
      == OMNI_REG_TABLE_STATUS_PROCEED;                                                                            // ==| || [B.3.1] VL_C2   ||
}                                                                                                                    // | || [B.3.1] END_VLD ||
/** @brief Hydrate canonical 27-slot fallback RegisterTable & stamp SRC_FALLBACK (0:AWAIT). */                       // | || [B.3.1] DOC_TFB ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_fallback(                                 // | || [B.3.1] FN_TFB1 ||
    omnicode_reg_table_t *OMNI_RESTRICT out_tbl,                                                                     // | || [B.3.1] FN_TFB2 ||
    omnicode_reg_table_source_t *OMNI_RESTRICT out_src                                                               // | || [B.3.1] FN_TFB3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_TFB4 ||
  OMNI_THROW_IF(out_tbl == OMNI_NULL, OMNI_REG_TABLE_STATUS_ROLLBACK);                                               // | || [B.3.1] TFB_NUL ||
  omni_reg_table_canonical(out_tbl);                                                                                 // | || [B.3.1] TFB_CAN ||
  if (out_src != OMNI_NULL) { *out_src = OMNI_REG_TABLE_SRC_FALLBACK; }                                              // | || [B.3.1] TFB_SRC ||
  return OMNI_REG_TABLE_STATUS_AWAIT;                                                                              // ==| || [B.3.1] TFB_RET ||
}                                                                                                                    // | || [B.3.1] END_TFB ||
/** @brief Evaluate reader-hydrated RegisterTable & compose 2-bit table|cfg provenance. */                           // | || [B.3.1] DOC_EVF ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_eval_from(                                // | || [B.3.1] FN_EVF1 ||
    const omnicode_reg_table_t *tbl,                                                                                 // | || [B.3.1] FN_EVF2 ||
    omnicode_reg_table_source_t tbl_src,                                                                             // | || [B.3.1] FN_EVF3 ||
    const omnicode_reg_table_cfg_t *cfg,                                                                             // | || [B.3.1] FN_EVF4 ||
    omnicode_reg_table_source_t cfg_src,                                                                             // | || [B.3.1] FN_EVF5 ||
    omnicode_reg_table_source_t *OMNI_RESTRICT out_combined_src                                                      // | || [B.3.1] FN_EVF6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_EVF7 ||
  omnicode_reg_table_cfg_t res_cfg;                                                                                  // | || [B.3.1] EVF_RCF ||
  omnicode_reg_table_source_t res_csrc = OMNI_REG_TABLE_SRC_FALLBACK;                                                // | || [B.3.1] EVF_RCS ||
  omnicode_reg_table_source_t comb_src;                                                                              // | || [B.3.1] EVF_CS  ||
  enum omnicode_reg_table_status cfg_st;                                                                             // | || [B.3.1] EVF_CST ||
  enum omnicode_reg_table_status tbl_st;                                                                             // | || [B.3.1] EVF_TST ||
  enum omnicode_reg_table_status comb_st;                                                                            // | || [B.3.1] EVF_MST ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.3.1] EVF_H1  ||
      (cfg == OMNI_NULL) || (omni_reg_table_validate_cfg(cfg) != OMNI_REG_TABLE_STATUS_HALT),                        // | || [B.3.1] EVF_H2  ||
      OMNI_REG_TABLE_STATUS_HALT);                                                                                   // | || [B.3.1] EVF_H3  ||
  OMNI_THROW_IF(                                                                                                     // | || [B.3.1] EVF_R1  ||
      !omni_reg_table_source_is_valid(tbl_src) || !omni_reg_table_source_is_valid(cfg_src),                          // | || [B.3.1] EVF_R2  ||
      OMNI_REG_TABLE_STATUS_ROLLBACK);                                                                               // | || [B.3.1] EVF_R3  ||
  cfg_st = omni_reg_table_resolve_cfg_from(cfg, cfg_src, &res_cfg, &res_csrc);                                       // | || [B.3.1] EVF_RES ||
  OMNI_TRIPWIRE_GATE(cfg_st != OMNI_REG_TABLE_STATUS_HALT, OMNI_REG_TABLE_STATUS_HALT);                              // | || [B.3.1] EVF_CH  ||
  OMNI_THROW_IF(cfg_st < OMNI_REG_TABLE_STATUS_AWAIT, cfg_st);                                                       // | || [B.3.1] EVF_CR  ||
  tbl_st = omni_reg_table_eval(tbl, &res_cfg);                                                                       // | || [B.3.1] EVF_EV  ||
  OMNI_TRIPWIRE_GATE(tbl_st != OMNI_REG_TABLE_STATUS_HALT, OMNI_REG_TABLE_STATUS_HALT);                              // | || [B.3.1] EVF_TH  ||
  OMNI_THROW_IF(tbl_st < OMNI_REG_TABLE_STATUS_AWAIT, tbl_st);                                                       // | || [B.3.1] EVF_TR  ||
  comb_src = (omnicode_reg_table_source_t)((unsigned int)tbl_src | (unsigned int)res_csrc);                          // | || [B.3.1] EVF_OR  ||
  comb_st = omni_reg_table_t4_meet(cfg_st, tbl_st);                                                                  // | || [B.3.1] EVF_MT  ||
  if (omni_reg_table_source_is_fallback(tbl_src) || omni_reg_table_source_has_config(comb_src)) {                    // | || [B.3.1] EVF_AW1 ||
    comb_st = omni_reg_table_t4_meet(comb_st, OMNI_REG_TABLE_STATUS_AWAIT);                                          // | || [B.3.1] EVF_AW2 ||
  }                                                                                                                  // | || [B.3.1] EVF_AW3 ||
  if (out_combined_src != OMNI_NULL) { *out_combined_src = comb_src; }                                               // | || [B.3.1] EVF_WSR ||
  return comb_st;                                                                                                  // ==| || [B.3.1] EVF_RET ||
}                                                                                                                    // | || [B.3.1] END_EVF ||
// || | ---[ B.3.2: Hardened Token Lookup, Bounds-Checked Equality Comparators & Protocol Status ]--------------------- | || [B.3.2] COMPARE ||
/** @brief Look up a register descriptor by pronoun name or functional alias token (bounds-safe). */                 // | || [B.3.2] DOC_LKP ||
OMNI_NODISCARD static inline const omnicode_reg_spec_t *omni_reg_lookup_by_token(                                    // | || [B.3.2] FN_LKP1 ||
    const omnicode_reg_table_t *t, const char *tok, size_t len                                                       // | || [B.3.2] FN_LKP2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_LKP3 ||
  size_t i;                                                                                                          // | || [B.3.2] LKP_I   ||
  if ((t == OMNI_NULL) || (tok == OMNI_NULL) || (len == 0U)                                                          // | || [B.3.2] LKP_N1  ||
      || (len > (size_t)OMNI_REG_LABEL_MAX_LEN)) {                                                                   // | || [B.3.2] LKP_N2  ||
    return (const omnicode_reg_spec_t *)OMNI_NULL;                                                                   // | || [B.3.2] LKP_RNL ||
  }                                                                                                                  // | || [B.3.2] LKP_ENL ||
  for (i = 0U; i < (size_t)OMNI_REG_SLOTS_TOTAL; ++i) {                                                              // | || [B.3.2] LKP_LP  ||
    const omnicode_reg_spec_t *e = &t->entries[i];                                                                   // | || [B.3.2] LKP_E   ||
    if (((e->name_len <= (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                                            // | || [B.3.2] LKP_N1B ||
         && ((size_t)e->name_len == len) && omni_span_bytes_eq(e->name, tok, len))                                   // | || [B.3.2] LKP_NM  ||
        || ((e->alias_len <= (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                                        // | || [B.3.2] LKP_A1B ||
            && ((size_t)e->alias_len == len) && omni_span_bytes_eq(e->alias, tok, len))) {                           // | || [B.3.2] LKP_AL  ||
      return e;                                                                                                      // | || [B.3.2] LKP_HIT ||
    }                                                                                                                // | || [B.3.2] LKP_EIF ||
  }                                                                                                                  // | || [B.3.2] LKP_ELP ||
  return (const omnicode_reg_spec_t *)OMNI_NULL;                                                                   // ==| || [B.3.2] LKP_MIS ||
}                                                                                                                    // | || [B.3.2] END_LKP ||
/** @brief Compare two omnicode_reg_spec_t slots over bounded active lengths with zero over-read. */                 // | || [B.3.2] DOC_SEQ ||
OMNI_NODISCARD static inline bool omni_reg_spec_equal(                                                               // | || [B.3.2] FN_SEQ1 ||
    const omnicode_reg_spec_t *x, const omnicode_reg_spec_t *y                                                       // | || [B.3.2] FN_SEQ2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_SEQ3 ||
  if ((x == OMNI_NULL) || (y == OMNI_NULL)) {                                                                        // | || [B.3.2] SEQ_NUL ||
    return false;                                                                                                    // | || [B.3.2] SEQ_RNL ||
  }                                                                                                                  // | || [B.3.2] SEQ_ENL ||
  if ((x->index != y->index) || (x->plane != y->plane)                                                               // | || [B.3.2] SEQ_HD1 ||
      || (x->storage_offset_bytes != y->storage_offset_bytes)                                                        // | || [B.3.2] SEQ_HD2 ||
      || !omni_span_bytes_eq(x->tribble, y->tribble, (size_t)OMNI_REG_TRIBBLE_LEN)) {                                // | || [B.3.2] SEQ_HD3 ||
    return false;                                                                                                    // | || [B.3.2] SEQ_RHD ||
  }                                                                                                                  // | || [B.3.2] SEQ_EHD ||
  if ((x->code_len != y->code_len) || (x->name_len != y->name_len) || (x->alias_len != y->alias_len)                 // | || [B.3.2] SEQ_LN1 ||
      || (x->group_len != y->group_len) || (x->x86_64_len != y->x86_64_len)                                          // | || [B.3.2] SEQ_LN2 ||
      || (x->arm64_len != y->arm64_len) || (x->riscv64_len != y->riscv64_len)) {                                     // | || [B.3.2] SEQ_LN3 ||
    return false;                                                                                                    // | || [B.3.2] SEQ_RLN ||
  }                                                                                                                  // | || [B.3.2] SEQ_ELN ||
  if ((x->code_len > (uint8_t)OMNI_REG_CODE_MAX_LEN)                                                                 // | || [B.3.2] SEQ_BN1 ||
      || (x->name_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                                             // | || [B.3.2] SEQ_BN2 ||
      || (x->alias_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                                            // | || [B.3.2] SEQ_BN3 ||
      || (x->group_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                                            // | || [B.3.2] SEQ_BN4 ||
      || (x->x86_64_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                                           // | || [B.3.2] SEQ_BN5 ||
      || (x->arm64_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)                                                            // | || [B.3.2] SEQ_BN6 ||
      || (x->riscv64_len > (uint8_t)OMNI_REG_LABEL_MAX_LEN)) {                                                       // | || [B.3.2] SEQ_BN7 ||
    return false;                                                                                                    // | || [B.3.2] SEQ_RBN ||
  }                                                                                                                  // | || [B.3.2] SEQ_EBN ||
  return omni_span_bytes_eq(x->code, y->code, (size_t)x->code_len)                                                   // | || [B.3.2] SEQ_CM1 ||
      && omni_span_bytes_eq(x->name, y->name, (size_t)x->name_len)                                                   // | || [B.3.2] SEQ_CM2 ||
      && omni_span_bytes_eq(x->alias, y->alias, (size_t)x->alias_len)                                                // | || [B.3.2] SEQ_CM3 ||
      && omni_span_bytes_eq(x->group, y->group, (size_t)x->group_len)                                                // | || [B.3.2] SEQ_CM4 ||
      && omni_span_bytes_eq(x->x86_64, y->x86_64, (size_t)x->x86_64_len)                                             // | || [B.3.2] SEQ_CM5 ||
      && omni_span_bytes_eq(x->arm64, y->arm64, (size_t)x->arm64_len)                                                // | || [B.3.2] SEQ_CM6 ||
      && omni_span_bytes_eq(x->riscv64, y->riscv64, (size_t)x->riscv64_len);                                       // ==| || [B.3.2] SEQ_CM7 ||
}                                                                                                                    // | || [B.3.2] END_SEQ ||
/** @brief Compare two full 27-slot RegisterTables byte-for-byte with OMNI_NULL protection. */                       // | || [B.3.2] DOC_TEQ ||
OMNI_NODISCARD static inline bool omni_reg_tables_equal(                                                             // | || [B.3.2] FN_TEQ1 ||
    const omnicode_reg_table_t *a, const omnicode_reg_table_t *b                                                     // | || [B.3.2] FN_TEQ2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_TEQ3 ||
  size_t i;                                                                                                          // | || [B.3.2] TEQ_I   ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.3.2] TEQ_NUL ||
    return false;                                                                                                    // | || [B.3.2] TEQ_RNL ||
  }                                                                                                                  // | || [B.3.2] TEQ_ENL ||
  if ((a->address_min != b->address_min) || (a->address_max != b->address_max)                                       // | || [B.3.2] TEQ_HD1 ||
      || (a->slots_total != b->slots_total) || (a->stored_slots != b->stored_slots)                                  // | || [B.3.2] TEQ_HD2 ||
      || (a->word_bytes != b->word_bytes) || (a->regbank_size_bytes != b->regbank_size_bytes)) {                     // | || [B.3.2] TEQ_HD3 ||
    return false;                                                                                                    // | || [B.3.2] TEQ_RHD ||
  }                                                                                                                  // | || [B.3.2] TEQ_EHD ||
  for (i = 0U; i < (size_t)OMNI_REG_PLANE_COUNT; ++i) {                                                              // | || [B.3.2] TEQ_PLP ||
    if ((a->planes[i].plane != b->planes[i].plane)                                                                   // | || [B.3.2] TEQ_P1  ||
        || (a->planes[i].polarity != b->planes[i].polarity)                                                          // | || [B.3.2] TEQ_P2  ||
        || (a->planes[i].index_min != b->planes[i].index_min)                                                        // | || [B.3.2] TEQ_P3  ||
        || (a->planes[i].index_max != b->planes[i].index_max)) {                                                     // | || [B.3.2] TEQ_P4  ||
      return false;                                                                                                  // | || [B.3.2] TEQ_RPL ||
    }                                                                                                                // | || [B.3.2] TEQ_EP  ||
  }                                                                                                                  // | || [B.3.2] TEQ_EPL ||
  for (i = 0U; i < (size_t)OMNI_REG_SLOTS_TOTAL; ++i) {                                                              // | || [B.3.2] TEQ_RLP ||
    if (!omni_reg_spec_equal(&a->entries[i], &b->entries[i])) {                                                      // | || [B.3.2] TEQ_CMP ||
      return false;                                                                                                  // | || [B.3.2] TEQ_RR  ||
    }                                                                                                                // | || [B.3.2] TEQ_EC  ||
  }                                                                                                                  // | || [B.3.2] TEQ_ERL ||
  return true;                                                                                                     // ==| || [B.3.2] TEQ_OK  ||
}                                                                                                                    // | || [B.3.2] END_TEQ ||
/** @brief Internal bounded string feeder into FNV-1a64 (1B clamped len + active bytes). */                          // | || [B.3.2] DOC_FSF ||
OMNI_NODISCARD static inline uint64_t omni_reg_table_feed_str_fnv_(                                                  // | || [B.3.2] FN_FSF1 ||
    uint64_t h, const char *s, uint8_t len, uint8_t max_len                                                          // | || [B.3.2] FN_FSF2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_FSF3 ||
  const uint8_t eff = (len <= max_len) ? len : max_len;                                                              // | || [B.3.2] FSF_EFF ||
  h = omni_fnv1a64_u8(h, eff);                                                                                       // | || [B.3.2] FSF_LN  ||
  return (eff > 0U) ? omni_fnv1a64_update(h, s, (size_t)eff) : h;                                                  // ==| || [B.3.2] FSF_BY  ||
}                                                                                                                    // | || [B.3.2] END_FSF ||
/** @brief Internal bounded string feeder into CRC32C (1B clamped len + active bytes). */                            // | || [B.3.2] DOC_FSC ||
OMNI_NODISCARD static inline uint32_t omni_reg_table_feed_str_crc_(                                                  // | || [B.3.2] FN_FSC1 ||
    uint32_t crc, const char *s, uint8_t len, uint8_t max_len                                                        // | || [B.3.2] FN_FSC2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_FSC3 ||
  const uint8_t eff = (len <= max_len) ? len : max_len;                                                              // | || [B.3.2] FSC_EFF ||
  crc = omni_crc32c_update(crc, &eff, (size_t)1U);                                                                   // | || [B.3.2] FSC_LN  ||
  return (eff > 0U) ? omni_crc32c_update(crc, s, (size_t)eff) : crc;                                               // ==| || [B.3.2] FSC_BY  ||
}                                                                                                                    // | || [B.3.2] END_FSC ||
/** @brief Compute canonical LE FNV-1a64 digest over full 27-slot RegisterTable contract. */                         // | || [B.3.2] DOC_TFV ||
OMNI_NODISCARD static inline uint64_t                                                                                // | || [B.3.2] RET_TFV ||
omni_reg_table_fnv1a64(const omnicode_reg_table_t *t) OMNI_NOEXCEPT {                                                // | || [B.3.2] FN_TFV  ||
  uint64_t h = omni_fnv1a64_init();                                                                                  // | || [B.3.2] TFV_ST  ||
  size_t i;                                                                                                          // | || [B.3.2] TFV_I   ||
  const uint8_t cmx = (uint8_t)OMNI_REG_CODE_MAX_LEN;                                                                // | || [B.3.2] TFV_CMX ||
  const uint8_t lmx = (uint8_t)OMNI_REG_LABEL_MAX_LEN;                                                               // | || [B.3.2] TFV_LMX ||
  if (t == OMNI_NULL) { return (uint64_t)0U; }                                                                       // | || [B.3.2] TFV_NUL ||
  h = omni_fnv1a64_u8(h, (uint8_t)t->address_min);                                                                   // | || [B.3.2] TFV_H1  ||
  h = omni_fnv1a64_u8(h, (uint8_t)t->address_max);                                                                   // | || [B.3.2] TFV_H2  ||
  h = omni_fnv1a64_u8(h, t->slots_total);                                                                            // | || [B.3.2] TFV_H3  ||
  h = omni_fnv1a64_u8(h, t->stored_slots);                                                                           // | || [B.3.2] TFV_H4  ||
  h = omni_fnv1a64_u8(h, t->word_bytes);                                                                             // | || [B.3.2] TFV_H5  ||
  h = omni_fnv1a64_u16_le(h, t->regbank_size_bytes);                                                                 // | || [B.3.2] TFV_H6  ||
  for (i = 0U; i < (size_t)OMNI_REG_PLANE_COUNT; ++i) {                                                              // | || [B.3.2] TFV_PLP ||
    h = omni_fnv1a64_u8(h, t->planes[i].plane);                                                                      // | || [B.3.2] TFV_P1  ||
    h = omni_fnv1a64_u8(h, (uint8_t)t->planes[i].polarity);                                                          // | || [B.3.2] TFV_P2  ||
    h = omni_fnv1a64_u8(h, (uint8_t)t->planes[i].index_min);                                                         // | || [B.3.2] TFV_P3  ||
    h = omni_fnv1a64_u8(h, (uint8_t)t->planes[i].index_max);                                                         // | || [B.3.2] TFV_P4  ||
  }                                                                                                                  // | || [B.3.2] TFV_EPL ||
  for (i = 0U; i < (size_t)OMNI_REG_SLOTS_TOTAL; ++i) {                                                              // | || [B.3.2] TFV_ELP ||
    const omnicode_reg_spec_t *e = &t->entries[i];                                                                   // | || [B.3.2] TFV_E   ||
    h = omni_fnv1a64_u8(h, (uint8_t)e->index);                                                                       // | || [B.3.2] TFV_E1  ||
    h = omni_fnv1a64_update(h, e->tribble, (size_t)OMNI_REG_TRIBBLE_LEN);                                            // | || [B.3.2] TFV_E2  ||
    h = omni_fnv1a64_u8(h, e->plane);                                                                                // | || [B.3.2] TFV_E3  ||
    h = omni_fnv1a64_u16_le(h, (uint16_t)e->storage_offset_bytes);                                                   // | || [B.3.2] TFV_E4  ||
    h = omni_reg_table_feed_str_fnv_(h, e->code, e->code_len, cmx);                                                  // | || [B.3.2] TFV_S1  ||
    h = omni_reg_table_feed_str_fnv_(h, e->name, e->name_len, lmx);                                                  // | || [B.3.2] TFV_S2  ||
    h = omni_reg_table_feed_str_fnv_(h, e->alias, e->alias_len, lmx);                                                // | || [B.3.2] TFV_S3  ||
    h = omni_reg_table_feed_str_fnv_(h, e->group, e->group_len, lmx);                                                // | || [B.3.2] TFV_S4  ||
    h = omni_reg_table_feed_str_fnv_(h, e->x86_64, e->x86_64_len, lmx);                                              // | || [B.3.2] TFV_S5  ||
    h = omni_reg_table_feed_str_fnv_(h, e->arm64, e->arm64_len, lmx);                                                // | || [B.3.2] TFV_S6  ||
    h = omni_reg_table_feed_str_fnv_(h, e->riscv64, e->riscv64_len, lmx);                                            // | || [B.3.2] TFV_S7  ||
  }                                                                                                                  // | || [B.3.2] TFV_EEL ||
  return h;                                                                                                        // ==| || [B.3.2] TFV_RET ||
}                                                                                                                    // | || [B.3.2] END_TFV ||
/** @brief Compute canonical LE CRC32C checksum over full 27-slot RegisterTable contract. */                         // | || [B.3.2] DOC_TCR ||
OMNI_NODISCARD static inline uint32_t                                                                                // | || [B.3.2] RET_TCR ||
omni_reg_table_crc32c(const omnicode_reg_table_t *t) OMNI_NOEXCEPT {                                                 // | || [B.3.2] FN_TCR  ||
  uint32_t crc = (uint32_t)0U;                                                                                       // | || [B.3.2] TCR_ST  ||
  uint8_t hdr[sizeof(omnicode_plane_spec_t) + sizeof(uint16_t) + sizeof(uint8_t)];                                   // | || [B.3.2] TCR_HD  ||
  uint8_t p4[sizeof(omnicode_plane_spec_t)];                                                                         // | || [B.3.2] TCR_P4  ||
  uint8_t le2[sizeof(uint16_t)];                                                                                     // | || [B.3.2] TCR_L2  ||
  size_t pos;                                                                                                        // | || [B.3.2] TCR_POS ||
  size_t i;                                                                                                          // | || [B.3.2] TCR_I   ||
  const uint8_t cmx = (uint8_t)OMNI_REG_CODE_MAX_LEN;                                                                // | || [B.3.2] TCR_CMX ||
  const uint8_t lmx = (uint8_t)OMNI_REG_LABEL_MAX_LEN;                                                               // | || [B.3.2] TCR_LMX ||
  if (t == OMNI_NULL) { return (uint32_t)0U; }                                                                       // | || [B.3.2] TCR_NUL ||
  pos = 0U;                                                                                                          // | || [B.3.2] TCR_PZ  ||
  hdr[pos++] = (uint8_t)t->address_min;                                                                              // | || [B.3.2] TCR_H0  ||
  hdr[pos++] = (uint8_t)t->address_max;                                                                              // | || [B.3.2] TCR_H1  ||
  hdr[pos++] = t->slots_total;                                                                                       // | || [B.3.2] TCR_H2  ||
  hdr[pos++] = t->stored_slots;                                                                                      // | || [B.3.2] TCR_H3  ||
  hdr[pos++] = t->word_bytes;                                                                                        // | || [B.3.2] TCR_H4  ||
  omni_store_le16_unaligned(&hdr[pos], t->regbank_size_bytes);                                                       // | || [B.3.2] TCR_H5  ||
  crc = omni_crc32c_update(crc, hdr, sizeof(hdr));                                                                   // | || [B.3.2] TCR_HU  ||
  for (i = 0U; i < (size_t)OMNI_REG_PLANE_COUNT; ++i) {                                                              // | || [B.3.2] TCR_PLP ||
    pos = 0U;                                                                                                        // | || [B.3.2] TCR_PPZ ||
    p4[pos++] = t->planes[i].plane;                                                                                  // | || [B.3.2] TCR_P0  ||
    p4[pos++] = (uint8_t)t->planes[i].polarity;                                                                      // | || [B.3.2] TCR_P1  ||
    p4[pos++] = (uint8_t)t->planes[i].index_min;                                                                     // | || [B.3.2] TCR_P2  ||
    p4[pos++] = (uint8_t)t->planes[i].index_max;                                                                     // | || [B.3.2] TCR_P3  ||
    crc = omni_crc32c_update(crc, p4, sizeof(p4));                                                                   // | || [B.3.2] TCR_PU  ||
  }                                                                                                                  // | || [B.3.2] TCR_EPL ||
  for (i = 0U; i < (size_t)OMNI_REG_SLOTS_TOTAL; ++i) {                                                              // | || [B.3.2] TCR_ELP ||
    const omnicode_reg_spec_t *e = &t->entries[i];                                                                   // | || [B.3.2] TCR_E   ||
    const uint8_t idx_b = (uint8_t)e->index;                                                                         // | || [B.3.2] TCR_IX  ||
    crc = omni_crc32c_update(crc, &idx_b, (size_t)1U);                                                               // | || [B.3.2] TCR_E1  ||
    crc = omni_crc32c_update(crc, e->tribble, (size_t)OMNI_REG_TRIBBLE_LEN);                                         // | || [B.3.2] TCR_E2  ||
    crc = omni_crc32c_update(crc, &e->plane, (size_t)1U);                                                            // | || [B.3.2] TCR_E3  ||
    omni_store_le16_unaligned(le2, (uint16_t)e->storage_offset_bytes);                                               // | || [B.3.2] TCR_E4A ||
    crc = omni_crc32c_update(crc, le2, sizeof(le2));                                                                 // | || [B.3.2] TCR_E4B ||
    crc = omni_reg_table_feed_str_crc_(crc, e->code, e->code_len, cmx);                                              // | || [B.3.2] TCR_S1  ||
    crc = omni_reg_table_feed_str_crc_(crc, e->name, e->name_len, lmx);                                              // | || [B.3.2] TCR_S2  ||
    crc = omni_reg_table_feed_str_crc_(crc, e->alias, e->alias_len, lmx);                                            // | || [B.3.2] TCR_S3  ||
    crc = omni_reg_table_feed_str_crc_(crc, e->group, e->group_len, lmx);                                            // | || [B.3.2] TCR_S4  ||
    crc = omni_reg_table_feed_str_crc_(crc, e->x86_64, e->x86_64_len, lmx);                                          // | || [B.3.2] TCR_S5  ||
    crc = omni_reg_table_feed_str_crc_(crc, e->arm64, e->arm64_len, lmx);                                            // | || [B.3.2] TCR_S6  ||
    crc = omni_reg_table_feed_str_crc_(crc, e->riscv64, e->riscv64_len, lmx);                                        // | || [B.3.2] TCR_S7  ||
  }                                                                                                                  // | || [B.3.2] TCR_EEL ||
  return crc;                                                                                                      // ==| || [B.3.2] TCR_RET ||
}                                                                                                                    // | || [B.3.2] END_TCR ||
/** @brief Evaluate non-mutating Leaf 2 RegisterTable protocol status for caller or default cfg. */                  // | || [B.3.2] DOC_PST ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_protocol_status(                          // | || [B.3.2] FN_PST1 ||
    const omnicode_reg_table_cfg_t *probe_cfg                                                                        // | || [B.3.2] FN_PST2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.2] FN_PST3 ||
  omnicode_reg_table_cfg_t resolved = OMNI_REG_TABLE_DEFAULT_CFG;                                                    // | || [B.3.2] PST_CFG ||
  omnicode_reg_table_source_t src = OMNI_REG_TABLE_SRC_FALLBACK;                                                     // | || [B.3.2] PST_SRC ||
  return omni_reg_table_resolve_cfg(probe_cfg, &resolved, &src);                                                   // ==| || [B.3.2] PST_RET ||
}                                                                                                                    // | || [B.3.2] END_PST ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Generates the 27-row register table, looks up every Pronoun or Alias safely, and       : || [B.4] HUMAN     ||
// ||   :   proves disk copies match compiled rules byte-for-byte without ever reading past a fixed text buffer.        : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Operational Floor 3 Leaf 2 uniting volatile scrub-on-zero, ROM seeding, : || [B.4] ENGINE    ||
// ||   :   O(1) nospec index lookup, 3^3 tribble decode bijection, 54-token uniqueness & Null-Sink-Dominant policy.    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 2 4x4 Bench        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: RegisterTable 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]-----------------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Floor 3 Leaf 2 freestanding 4x4 state-machine bench (4B/120B/3264B PODs & 54 tokens).     | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass  : 11 OMNI_STATIC_ASSERT pins + O(1) sec1_always_pass() over Leaf 1 (0x03).   | || [A.0] STEP_1    ||
// || | - [A.2]    [VALIDATE] Never Fail   : Adversarial cfg, Null-Sink, dup-"000", OOB len, alias dup & self_audit().  | || [A.0] STEP_2    ||
// || | - [A.3]    [ASSERT]   Live Gate    : 1 OMNI_TRIPWIRE + 1x triad_gate_core_ + cfg & preserved table triad_gate.  | || [A.0] STEP_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up   : edge_probe() sweeping 54 tokens & 27 indices + DAR_MAP (0x030F..0x0315).   | || [A.0] STEP_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet  : Twin-Rail transducers, Frontier-Tip 0x03 upstream check & VALID/SOUND.     | || [A.0] STEP_5    ||
// || | - [A.6]    [WHY]      WHY/Contract : Z=-1 dual WHY & 22-key @audit_contract (domain=registers, asserts=12).     | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (11 Static Calipers & O(1) Upstream Gate) | Z=0 ALWAYS_PASS ]---------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Pins Rev 5, baton 0x04/0x07, 4/120/3264B table PODs, 4/8/16B caps, 8B/20B cards & clamped valves.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops RegisterTable layout drift, baton skew, or valve overflow cleanly at compile time.            | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 fires 11 OMNI_STATIC_ASSERT calipers + O(1) sec1_always_pass(allow_injected_proceed).         | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (11 pins & Leaf 1 0x03 ok) | 0=AWAIT (-D inject) | -1=RBK (N/A) | NULL=HALT (-2)        | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Eleven Compile-Time Table ABI Calipers & O(1) Section 1 Always-Pass Evaluator ]-------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA1_OP  ||
    (OMNI_REG_TABLE_INTERFACE_REV == OMNI_U_CONST(5))                                                                // | || [A.1.1] SA1_C1  ||
        && (OMNI_REG_TABLE_LEAF_BIT == OMNI_U_CONST(0x04))                                                           // | || [A.1.1] SA1_C2  ||
        && (OMNI_REG_TABLE_BATON_BIT == OMNI_U_CONST(0x04))                                                          // | || [A.1.1] SA1_C3  ||
        && (OMNI_REG_TABLE_CUMULATIVE_MASK == OMNI_U_CONST(0x07))                                                    // | || [A.1.1] SA1_C4  ||
        && (OMNI_REG_TABLE_BATON_MASK == OMNI_U_CONST(0x07))                                                         // | || [A.1.1] SA1_C5  ||
        && (OMNI_REG_TABLE_UPSTREAM_BANK_MASK == OMNI_U_CONST(0x03))                                                 // | || [A.1.1] SA1_C6  ||
        && (OMNI_REGISTERS_TYPES_SEALED == OMNI_U_CONST(1))                                                          // | || [A.1.1] SA1_C7  ||
        && (OMNI_REGISTERS_BANK_SEALED == OMNI_U_CONST(1)),                                                          // | || [A.1.1] SA1_C8  ||
    reg_table_rev5_baton_upstream_pin,                                                                               // | || [A.1.1] SA1_NM  ||
    "Floor 3 Leaf 2 must lock Rev 5, baton 0x04/0x07 over sealed Leaf 0/1 0x03");                                    // | || [A.1.1] SA1_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA2_OP  ||
    (OMNI_REG_TABLE_MODE_ALL == OMNI_U_CONST(0x0F))                                                                  // | || [A.1.1] SA2_C1  ||
        && (OMNI_REG_TABLE_MODE_Z0_LOCK == OMNI_U_CONST(0x08))                                                       // | || [A.1.1] SA2_C2  ||
        && ((OMNI_REG_TABLE_DEF_MODE_MASK & OMNI_REG_TABLE_MODE_Z0_LOCK) != OMNI_U_CONST(0))                         // | || [A.1.1] SA2_C3  ||
        && (OMNI_REG_TABLE_MODE_COUNT == OMNI_U_CONST(4)),                                                           // | || [A.1.1] SA2_C4  ||
    reg_table_mode_z0_lock_pin,                                                                                      // | || [A.1.1] SA2_NM  ||
    "Leaf 2 mode mask must keep 4 lanes with mandatory 0x08 Z0_LOCK armed");                                         // | || [A.1.1] SA2_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA3_OP  ||
    (OMNI_REG_PLANE_COUNT == OMNI_U_CONST(4))                                                                        // | || [A.1.1] SA3_C1  ||
        && (OMNI_REG_SLOTS_TOTAL == OMNI_U_CONST(27))                                                                // | || [A.1.1] SA3_C2  ||
        && (OMNI_REG_TOKEN_ROSTER_COUNT == OMNI_U_CONST(54))                                                         // | || [A.1.1] SA3_C3  ||
        && (OMNI_REG_SYMMETRY_PAIRS == OMNI_U_CONST(13))                                                             // | || [A.1.1] SA3_C4  ||
        && ((OMNI_U_CONST(1) + (OMNI_U_CONST(2) * OMNI_REG_SYMMETRY_PAIRS))                                          // | || [A.1.1] SA3_C5A ||
            == OMNI_REG_SLOTS_TOTAL),                                                                                // | || [A.1.1] SA3_C5B ||
    reg_table_planes_slots_pairs_pin,                                                                                // | || [A.1.1] SA3_NM  ||
    "RegisterTable must lock 4 planes, 27 slots (1+2*13 pairs) & 54 Pronoun+Alias tokens");                          // | || [A.1.1] SA3_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA4_OP  ||
    (OMNI_REG_TRIBBLE_CAP == OMNI_U_CONST(4))                                                                        // | || [A.1.1] SA4_C1  ||
        && (OMNI_REG_CODE_CAP == OMNI_U_CONST(8))                                                                    // | || [A.1.1] SA4_C2  ||
        && (OMNI_REG_LABEL_CAP == OMNI_U_CONST(16))                                                                  // | || [A.1.1] SA4_C3  ||
        && ((OMNI_REG_CODE_MAX_LEN + OMNI_U_CONST(1)) == OMNI_REG_CODE_CAP)                                          // | || [A.1.1] SA4_C4  ||
        && ((OMNI_REG_LABEL_MAX_LEN + OMNI_U_CONST(1)) == OMNI_REG_LABEL_CAP),                                       // | || [A.1.1] SA4_C5  ||
    reg_table_fixed_string_caps_pin,                                                                                 // | || [A.1.1] SA4_NM  ||
    "RegSpec string buffers must lock at 4B, 8B (max 7) and 16B (max 15)");                                          // | || [A.1.1] SA4_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA5_OP  ||
    sizeof(omnicode_plane_spec_t) == (size_t)OMNI_REG_PLANE_SPEC_BYTES,                                              // | || [A.1.1] SA5_C1  ||
    reg_table_plane_spec_4b_pin,                                                                                     // | || [A.1.1] SA5_NM  ||
    "omnicode_plane_spec_t must occupy exactly 4 bytes");                                                            // | || [A.1.1] SA5_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA6_OP  ||
    sizeof(omnicode_reg_spec_t) == (size_t)OMNI_REG_SPEC_BYTES,                                                      // | || [A.1.1] SA6_C1  ||
    reg_table_reg_spec_120b_pin,                                                                                     // | || [A.1.1] SA6_NM  ||
    "omnicode_reg_spec_t must occupy exactly 120 bytes");                                                            // | || [A.1.1] SA6_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA7_OP  ||
    sizeof(omnicode_reg_table_t) == (size_t)OMNI_REG_TABLE_BYTES,                                                    // | || [A.1.1] SA7_C1  ||
    reg_table_struct_3264b_pin,                                                                                      // | || [A.1.1] SA7_NM  ||
    "omnicode_reg_table_t must occupy exactly 3264 bytes");                                                          // | || [A.1.1] SA7_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA8_OP  ||
    sizeof(omnicode_reg_table_cfg_t) == (size_t)OMNI_REG_TABLE_CFG_BYTES,                                            // | || [A.1.1] SA8_C1  ||
    reg_table_cfg_8b_pin,                                                                                            // | || [A.1.1] SA8_NM  ||
    "omnicode_reg_table_cfg_t must occupy exactly 8 bytes with zero padding");                                       // | || [A.1.1] SA8_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA9_OP  ||
    sizeof(omnicode_reg_table_flight_card_t) == (size_t)OMNI_REG_TABLE_FLIGHT_CARD_BYTES,                            // | || [A.1.1] SA9_C1  ||
    reg_table_flight_card_20b_pin,                                                                                   // | || [A.1.1] SA9_NM  ||
    "omnicode_reg_table_flight_card_t must occupy exactly 20 bytes with zero padding");                              // | || [A.1.1] SA9_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA10_OP ||
    (OMNI_REG_REQUIRE_ALIAS_PARITY <= OMNI_U_CONST(1))                                                               // | || [A.1.1] SA10_C1 ||
        && (OMNI_REG_TABLE_STRICT_SEED_PARITY <= OMNI_U_CONST(1))                                                    // | || [A.1.1] SA10_C2 ||
        && (OMNI_REG_TABLE_SCRUB_ON_ZERO <= OMNI_U_CONST(1)),                                                        // | || [A.1.1] SA10_C3 ||
    reg_table_clamped_valves_pin,                                                                                    // | || [A.1.1] SA10_NM ||
    "Leaf 2 alias parity, strict seed & scrub-on-zero valves must stay inside [0..1]");                              // | || [A.1.1] SA10_MS ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA11_OP ||
    ((int)OMNI_REG_TABLE_STATUS_HALT < (int)OMNI_REG_TABLE_STATUS_ROLLBACK)                                          // | || [A.1.1] SA11_C1 ||
        && ((int)OMNI_REG_TABLE_STATUS_ROLLBACK < (int)OMNI_REG_TABLE_STATUS_AWAIT)                                  // | || [A.1.1] SA11_C2 ||
        && ((int)OMNI_REG_TABLE_STATUS_AWAIT < (int)OMNI_REG_TABLE_STATUS_PROCEED)                                   // | || [A.1.1] SA11_C3 ||
        && ((int)OMNI_REG_TABLE_CPI_TRIPWIRE < (int)OMNI_REG_TABLE_CPI_THROW)                                        // | || [A.1.1] SA11_C4 ||
        && ((int)OMNI_REG_TABLE_CPI_THROW < (int)OMNI_REG_TABLE_CPI_CATCH)                                           // | || [A.1.1] SA11_C5 ||
        && ((int)OMNI_REG_TABLE_CPI_CATCH < (int)OMNI_REG_TABLE_CPI_CLEAR)                                           // | || [A.1.1] SA11_C6 ||
        && ((int)OMNI_REG_TABLE_SRC_FALLBACK == 0)                                                                   // | || [A.1.1] SA11_C7 ||
        && ((int)OMNI_REG_TABLE_SRC_CONFIG == 1)                                                                     // | || [A.1.1] SA11_C8 ||
        && ((int)OMNI_REG_TABLE_SRC_CALLER == 2)                                                                     // | || [A.1.1] SA11_C9 ||
        && ((int)OMNI_REG_TABLE_SRC_CONFIG_DATA == 3)                                                                // | || [A.1.1] SA11_CD ||
        && (((int)OMNI_REG_TABLE_SRC_CONFIG | (int)OMNI_REG_TABLE_SRC_CALLER)                                        // | || [A.1.1] SA11_O1 ||
            == (int)OMNI_REG_TABLE_SRC_CONFIG_DATA),                                                                 // | || [A.1.1] SA11_O2 ||
    reg_table_twin_rail_lattice_pin,                                                                                 // | || [A.1.1] SA11_NM ||
    "Leaf 2 Twin-Rail -SI/CPI- lattices & source tags must stay strictly monotone");                                 // | || [A.1.1] SA11_MS ||
/** @brief O(1) Section 1 Always-Pass geometry, upstream seal & injected-config posture check. */                    // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_sec1_always_pass(                         // | || [A.1.1] FN_S1A  ||
    bool allow_injected_proceed                                                                                      // | || [A.1.1] FN_S1B  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.1.1] FN_S1C  ||
  const omnicode_reg_table_cfg_t def_c = OMNI_REG_TABLE_DEFAULT_CFG;                                                 // | || [A.1.1] S1_DEF  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                           // | || [A.1.1] S1_UP1  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.1] S1_UP2  ||
      && ((uint32_t)OMNI_TRIT_SEALED != 0U)                                                                          // | || [A.1.1] S1_UP3  ||
      && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U)                                                                     // | || [A.1.1] S1_UP3B ||
      && ((uint32_t)OMNI_REGISTERS_TYPES_SEALED == OMNI_U_CONST(1))                                                  // | || [A.1.1] S1_UP4  ||
      && ((uint32_t)OMNI_REGISTERS_BANK_SEALED == OMNI_U_CONST(1))                                                   // | || [A.1.1] S1_UP5  ||
      && ((uint32_t)OMNI_REG_BANK_BATON_MASK == (uint32_t)OMNI_REG_TABLE_UPSTREAM_BANK_MASK);                        // | || [A.1.1] S1_UP6  ||
  const bool pod_ok = (sizeof(omnicode_plane_spec_t) == (size_t)OMNI_REG_PLANE_SPEC_BYTES)                           // | || [A.1.1] S1_PD1  ||
      && (sizeof(omnicode_reg_spec_t) == (size_t)OMNI_REG_SPEC_BYTES)                                                // | || [A.1.1] S1_PD2  ||
      && (sizeof(omnicode_reg_table_t) == (size_t)OMNI_REG_TABLE_BYTES)                                              // | || [A.1.1] S1_PD3  ||
      && (sizeof(omnicode_reg_table_cfg_t) == (size_t)OMNI_REG_TABLE_CFG_BYTES)                                      // | || [A.1.1] S1_PD4  ||
      && (sizeof(omnicode_reg_table_flight_card_t) == (size_t)OMNI_REG_TABLE_FLIGHT_CARD_BYTES);                     // | || [A.1.1] S1_PD5  ||
  const enum omnicode_reg_table_status v_st = omni_reg_table_validate_cfg(&def_c);                                   // | || [A.1.1] S1_DOK  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.1.1] S1_TR1  ||
      up_ok && pod_ok && (v_st >= OMNI_REG_TABLE_STATUS_AWAIT), OMNI_REG_TABLE_STATUS_HALT);                         // | || [A.1.1] S1_TRP  ||
  if (!allow_injected_proceed && (OMNI_REG_TABLE_CFG_INJECTED > 0)) {                                                // | || [A.1.1] S1_INJ  ||
    return OMNI_REG_TABLE_STATUS_AWAIT;                                                                              // | || [A.1.1] S1_AWT  ||
  }                                                                                                                  // | || [A.1.1] S1_EIN  ||
  return v_st;                                                                                                     // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, 3^3 Bijection & OOB Guard) | Z=0 NEVER_FAIL ]------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Inverts poisoned cfg, Null-Sink, dup-"000" tribble, OOB len=99 & alias collision on <=2 stack tbls. | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps bare-metal stack < 7KB while proving zero buffer over-read & exact 3^3 tribble bijection.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs sec2_never_fail() strictly 1x & exposes preserved bool omni_reg_table_self_audit().      | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (all inversion & tamper checks pass) | 0=AWAIT (N/A) | -1=RBK (N/A) | NULL=HALT (-2)    | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Non-Destructive Adversarial Inversion, Bounds Guard & Preserved Self-Audit ]----------------------- | || [A.2.1] FAULTS  ||
/** @brief Sec 2 Never-Fail probe proving cfg inversion, Null-Sink, dup-"000" & OOB guard. */                        // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status                                                          // | || [A.2.1] RET_S2  ||
omni_reg_table_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                 // | || [A.2.1] FN_S2   ||
  const omnicode_reg_table_cfg_t nom = OMNI_REG_TABLE_FALLBACK_CFG;                                                  // | || [A.2.1] S2_NOM  ||
  omnicode_reg_table_cfg_t v_psn = nom;                                                                              // | || [A.2.1] S2_VPS  ||
  omnicode_reg_table_cfg_t v_ff = nom;                                                                               // | || [A.2.1] S2_VFF  ||
  omnicode_reg_table_cfg_t z_psn = nom;                                                                              // | || [A.2.1] S2_ZPS  ||
  omnicode_reg_table_cfg_t b_rev = nom;                                                                              // | || [A.2.1] S2_BRV  ||
  omnicode_reg_table_cfg_t b_mod = nom;                                                                              // | || [A.2.1] S2_BMD  ||
  omnicode_reg_table_cfg_t b_flg = nom;                                                                              // | || [A.2.1] S2_BFL  ||
  omnicode_reg_table_cfg_t p_mod = nom;                                                                              // | || [A.2.1] S2_PMD  ||
  omnicode_reg_table_cfg_t cny_c = nom;                                                                              // | || [A.2.1] S2_CNY  ||
  omnicode_reg_table_source_t src = OMNI_REG_TABLE_SRC_CONFIG_DATA;                                                  // | || [A.2.1] S2_SRC  ||
  omnicode_reg_table_t a;                                                                                            // | || [A.2.1] S2_A    ||
  omnicode_reg_table_t b;                                                                                            // | || [A.2.1] S2_B    ||
  bool cfg_ok;                                                                                                       // | || [A.2.1] S2_COK  ||
  bool tbl_ok;                                                                                                       // | || [A.2.1] S2_TOK  ||
  bool adv_ok;                                                                                                       // | || [A.2.1] S2_AOK  ||
  v_psn.version_tag = 0U;                                                                                            // | || [A.2.1] MK_VPS  ||
  v_ff.version_tag = OMNI_REG_TABLE_VOID_REV32;                                                                      // | || [A.2.1] MK_VFF  ||
  z_psn.mode_mask = OMNI_REG_TABLE_PROBE_DISARM_MODE;                                                                // | || [A.2.1] MK_ZPS  ||
  b_rev.version_tag = OMNI_REG_TABLE_PROBE_BAD_REV;                                                                  // | || [A.2.1] MK_BRV  ||
  b_mod.mode_mask = OMNI_REG_TABLE_PROBE_BAD_MODE;                                                                   // | || [A.2.1] MK_BMD  ||
  b_flg.require_alias_parity = OMNI_REG_TABLE_PROBE_BAD_FLAG;                                                        // | || [A.2.1] MK_BFL  ||
  p_mod.mode_mask = OMNI_REG_TABLE_PROBE_PARTIAL_MODE;                                                               // | || [A.2.1] MK_PMD  ||
  cny_c.version_tag = OMNI_REG_TABLE_CANARY_TAG;                                                                     // | || [A.2.1] MK_CNY  ||
  cfg_ok = (omni_reg_table_validate_cfg((const omnicode_reg_table_cfg_t *)OMNI_NULL)                                 // | || [A.2.1] C_NL1   ||
                == OMNI_REG_TABLE_STATUS_ROLLBACK)                                                                   // | || [A.2.1] C_NL2   ||
      && (omni_reg_table_validate_cfg(&nom) == OMNI_REG_TABLE_STATUS_PROCEED)                                        // | || [A.2.1] C_NOM   ||
      && (omni_reg_table_validate_cfg(&v_psn) == OMNI_REG_TABLE_STATUS_HALT)                                         // | || [A.2.1] C_VPS   ||
      && (omni_reg_table_validate_cfg(&v_ff) == OMNI_REG_TABLE_STATUS_HALT)                                          // | || [A.2.1] C_VFF   ||
      && (omni_reg_table_validate_cfg(&b_rev) == OMNI_REG_TABLE_STATUS_ROLLBACK)                                     // | || [A.2.1] C_BRV   ||
      && (omni_reg_table_validate_cfg(&z_psn) == OMNI_REG_TABLE_STATUS_HALT)                                         // | || [A.2.1] C_ZPS   ||
      && (omni_reg_table_validate_cfg(&b_mod) == OMNI_REG_TABLE_STATUS_ROLLBACK)                                     // | || [A.2.1] C_BMD   ||
      && (omni_reg_table_validate_cfg(&b_flg) == OMNI_REG_TABLE_STATUS_ROLLBACK)                                     // | || [A.2.1] C_BFL   ||
      && (omni_reg_table_validate_cfg(&p_mod) == OMNI_REG_TABLE_STATUS_AWAIT)                                        // | || [A.2.1] C_PMD   ||
      && (omni_reg_table_resolve_cfg(&z_psn, (omnicode_reg_table_cfg_t *)OMNI_NULL, &src)                            // | || [A.2.1] C_NSD1  ||
          == OMNI_REG_TABLE_STATUS_HALT)                                                                             // | || [A.2.1] C_NSD2  ||
      && (omni_reg_table_resolve_cfg(&nom, (omnicode_reg_table_cfg_t *)OMNI_NULL, &src)                              // | || [A.2.1] C_NSD3  ||
          == OMNI_REG_TABLE_STATUS_ROLLBACK)                                                                         // | || [A.2.1] C_NSD4  ||
      && (src == OMNI_REG_TABLE_SRC_CONFIG_DATA)                                                                     // | || [A.2.1] C_NSD5  ||
      && (omni_reg_table_resolve_cfg(&b_mod, &cny_c, &src) == OMNI_REG_TABLE_STATUS_ROLLBACK)                        // | || [A.2.1] C_CN1   ||
      && (cny_c.version_tag == OMNI_REG_TABLE_CANARY_TAG)                                                            // | || [A.2.1] C_CN2   ||
      && (omni_reg_table_resolve_cfg((const omnicode_reg_table_cfg_t *)OMNI_NULL, &cny_c, &src)                      // | || [A.2.1] C_DEF1  ||
          == OMNI_REG_TABLE_STATUS_AWAIT);                                                                           // | || [A.2.1] C_DEF2  ||
  omni_reg_table_canonical(&a);                                                                                      // | || [A.2.1] T_CAN1  ||
  omni_reg_table_zero(&b);                                                                                           // | || [A.2.1] T_ZRO1  ||
  tbl_ok = omni_reg_table_is_valid(&a)                                                                               // | || [A.2.1] T_VA    ||
      && !omni_reg_table_is_valid((const omnicode_reg_table_t *)OMNI_NULL)                                           // | || [A.2.1] T_VNL   ||
      && !omni_reg_table_is_valid(&b)                                                                                // | || [A.2.1] T_VZR   ||
      && (omni_reg_table_eval(&b, (const omnicode_reg_table_cfg_t *)OMNI_NULL)                                       // | || [A.2.1] T_EZ1   ||
          == OMNI_REG_TABLE_STATUS_AWAIT)                                                                            // | || [A.2.1] T_EZ2   ||
      && !omni_reg_tables_equal(&a, &b)                                                                              // | || [A.2.1] T_NEQ   ||
      && !omni_reg_tables_equal(&a, (const omnicode_reg_table_t *)OMNI_NULL);                                        // | || [A.2.1] T_ENL   ||
  omni_reg_table_canonical(&b);                                                                                      // | || [A.2.1] T_CAN2  ||
  tbl_ok = tbl_ok && omni_reg_tables_equal(&a, &b)                                                                   // | || [A.2.1] T_EQAB  ||
      && (omni_reg_table_fnv1a64(&a) == OMNI_REG_TABLE_CANONICAL_FNV1A64)                                            // | || [A.2.1] T_FNV   ||
      && (omni_reg_table_crc32c(&a) == OMNI_REG_TABLE_CANONICAL_CRC32C)                                              // | || [A.2.1] T_CRC   ||
      && (omni_reg_table_fnv1a64((const omnicode_reg_table_t *)OMNI_NULL) == (uint64_t)0U)                           // | || [A.2.1] T_FNVL  ||
      && (omni_reg_table_crc32c((const omnicode_reg_table_t *)OMNI_NULL) == (uint32_t)0U);                           // | || [A.2.1] T_CRCL  ||
  b.entries[OMNI_REG_TABLE_PROBE_SLOT_NEG1].tribble[0] = '+';                                                        // | || [A.2.1] A_BRK0  ||
  b.entries[OMNI_REG_TABLE_PROBE_SLOT_NEG1].tribble[1] = '+';                                                        // | || [A.2.1] A_BRK1  ||
  b.entries[OMNI_REG_TABLE_PROBE_SLOT_NEG1].tribble[2] = '+';                                                        // | || [A.2.1] A_BRK2  ||
  adv_ok = !omni_reg_table_is_valid(&b) && !omni_reg_tables_equal(&a, &b)                                            // | || [A.2.1] A_BRKC  ||
      && (omni_reg_table_fnv1a64(&b) != OMNI_REG_TABLE_CANONICAL_FNV1A64)                                            // | || [A.2.1] A_FNVD  ||
      && (omni_reg_table_crc32c(&b) != OMNI_REG_TABLE_CANONICAL_CRC32C);                                             // | || [A.2.1] A_CRCD  ||
  omni_reg_table_canonical(&b);                                                                                      // | || [A.2.1] A_RST1  ||
  b.entries[1].tribble[0] = '0';                                                                                     // | || [A.2.1] A_D0P0  ||
  b.entries[1].tribble[1] = '0';                                                                                     // | || [A.2.1] A_D0P1  ||
  b.entries[1].tribble[2] = '0';                                                                                     // | || [A.2.1] A_D0P2  ||
  b.entries[OMNI_REG_TABLE_PROBE_SLOT_NEG1].tribble[0] = '0';                                                        // | || [A.2.1] A_D0N0  ||
  b.entries[OMNI_REG_TABLE_PROBE_SLOT_NEG1].tribble[1] = '0';                                                        // | || [A.2.1] A_D0N1  ||
  b.entries[OMNI_REG_TABLE_PROBE_SLOT_NEG1].tribble[2] = '0';                                                        // | || [A.2.1] A_D0N2  ||
  adv_ok = adv_ok && !omni_reg_table_is_valid(&b);                                                                   // | || [A.2.1] A_D0CK  ||
  omni_reg_table_canonical(&b);                                                                                      // | || [A.2.1] A_RST2  ||
  b.entries[1].name_len = OMNI_REG_TABLE_PROBE_OOB_LEN;                                                              // | || [A.2.1] A_OOB   ||
  adv_ok = adv_ok && !omni_reg_spec_lengths_ok_(&b.entries[1])                                                       // | || [A.2.1] A_OB1   ||
      && !omni_reg_table_is_valid(&b)                                                                                // | || [A.2.1] A_OB2   ||
      && !omni_reg_spec_equal(&a.entries[1], &b.entries[1])                                                          // | || [A.2.1] A_OB3   ||
      && (omni_reg_lookup_by_token(&b, "this", (size_t)OMNI_REG_TABLE_PROBE_THEM_LEN) == OMNI_NULL);                 // | || [A.2.1] A_OB4   ||
  omni_reg_table_canonical(&b);                                                                                      // | || [A.2.1] A_RST3  ||
  b.entries[OMNI_REG_TABLE_PROBE_SLOT_POS2].alias_len =                                                              // | || [A.2.1] A_DUP1  ||
      omni_copy_cstr_fixed(b.entries[OMNI_REG_TABLE_PROBE_SLOT_POS2].alias,                                          // | || [A.2.1] A_DUP2  ||
          (size_t)OMNI_REG_LABEL_CAP, b.entries[1].name);                                                            // | || [A.2.1] A_DUP3  ||
  adv_ok = adv_ok && !omni_reg_table_is_valid(&b);                                                                   // | || [A.2.1] A_DUPC  ||
  omni_reg_table_scrub(&b);                                                                                          // | || [A.2.1] A_SCR   ||
  adv_ok = adv_ok && (omni_reg_table_eval(&b, &nom) == OMNI_REG_TABLE_STATUS_AWAIT)                                  // | || [A.2.1] A_SC1   ||
      && (b.entries[0].storage_offset_bytes == (int16_t)OMNI_REG_OFFSET_UNBACKED);                                   // | || [A.2.1] A_SC2   ||
  OMNI_TRIPWIRE_GATE(cfg_ok && tbl_ok && adv_ok, OMNI_REG_TABLE_STATUS_HALT);                                        // | || [A.2.1] S2_TRP  ||
  return OMNI_REG_TABLE_STATUS_PROCEED;                                                                            // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Preserved Leaf 2 RegisterTable self-audit uniting Sec 1 pins & Sec 2 tamper checks. */                    // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_reg_table_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2.1] FN_SA   ||
  return (omni_reg_table_sec1_always_pass(true) >= OMNI_REG_TABLE_STATUS_AWAIT)                                      // | || [A.2.1] SA_1    ||
      && (omni_reg_table_sec2_never_fail() == OMNI_REG_TABLE_STATUS_PROCEED);                                      // ==| || [A.2.1] SA_2    ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Triad Gates & Compile Tripwire | AUDIT --> CLOSING ]-----------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Locks 12th compile pin (OMNI_TRIPWIRE), 1x triad_gate_core_, cfg gate & preserved table triad_gate. | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact registers.h / reader / test call signatures while adding 4-Signal Quad gating.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Emits OMNI_TRIPWIRE + internal core gate + public cfg_triad_gate & preserved table triad_gate.      | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (valid/0x0F) | 0=AWAIT (zeroed/partial) | -1=RBK (corrupt/NULL) | NULL=HALT (-2)        | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire, 1x Core Policy Gate & Preserved Table Triad Gate ]-------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_REG_PLANE_COUNT == OMNI_U_CONST(4))                                                                        // | || [A.3.1] WIRE_2  ||
        && (OMNI_REG_SLOTS_TOTAL == OMNI_U_CONST(27))                                                                // | || [A.3.1] WIRE_3  ||
        && (sizeof(omnicode_reg_table_t) == (size_t)OMNI_REG_TABLE_BYTES)                                            // | || [A.3.1] WIRE_4  ||
        && (OMNI_REG_TABLE_INTERFACE_REV == OMNI_U_CONST(5)),                                                        // | || [A.3.1] WIRE_5  ||
    reg_table_contract_wire,                                                                                         // | || [A.3.1] WIRE_U  ||
    "Tripwire: Floor 3 registers/table.h must preserve 4 planes, 27 slots, 3264B & Rev 5"                            // | || [A.3.1] WIRE_C  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_E  ||
/** @brief Internal 1x-eval Leaf 2 triad gate resolving optional policy POD under pre-checked s2. */                 // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_triad_gate_core_(                         // | || [A.3.1] FN_TGC1 ||
    const omnicode_reg_table_cfg_t *cfg,                                                                             // | || [A.3.1] FN_TGC2 ||
    omnicode_reg_table_source_t caller_src,                                                                          // | || [A.3.1] FN_TGCS ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_reg_table_cfg_t *OMNI_RESTRICT out_eff,                                                                 // | || [A.3.1] FN_TGC4 ||
    omnicode_reg_table_source_t *OMNI_RESTRICT out_src                                                               // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  omnicode_reg_table_cfg_t local_cfg = OMNI_REG_TABLE_DEFAULT_CFG;                                                   // | || [A.3.1] TGC_LCF ||
  omnicode_reg_table_source_t local_src = OMNI_REG_TABLE_SRC_FALLBACK;                                               // | || [A.3.1] TGC_LSR ||
  enum omnicode_reg_table_status res_st;                                                                             // | || [A.3.1] TGC_ST  ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_REG_TABLE_STATUS_HALT);                                                           // | || [A.3.1] TGC_S2  ||
  res_st = omni_reg_table_resolve_cfg_from(cfg, caller_src, &local_cfg, &local_src);                                 // | || [A.3.1] TGC_RES ||
  OMNI_TRIPWIRE_GATE(res_st != OMNI_REG_TABLE_STATUS_HALT, OMNI_REG_TABLE_STATUS_HALT);                              // | || [A.3.1] TGC_HLT ||
  OMNI_THROW_IF(res_st == OMNI_REG_TABLE_STATUS_ROLLBACK, OMNI_REG_TABLE_STATUS_ROLLBACK);                           // | || [A.3.1] TGC_RBK ||
  if (out_eff != OMNI_NULL) { *out_eff = local_cfg; }                                                                // | || [A.3.1] TGC_WCF ||
  if (out_src != OMNI_NULL) { *out_src = local_src; }                                                                // | || [A.3.1] TGC_WSR ||
  OMNI_CLEAR_IF(res_st == OMNI_REG_TABLE_STATUS_PROCEED, OMNI_REG_TABLE_STATUS_PROCEED);                             // | || [A.3.1] TGC_CLR ||
  return OMNI_REG_TABLE_STATUS_AWAIT;                                                                              // ==| || [A.3.1] TGC_RT3 ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Evaluate optional Leaf 2 table policy POD through 4-Signal Quad (+1/0/-1/-2). */                          // | || [A.3.1] DOC_CTG ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_cfg_triad_gate(                           // | || [A.3.1] FN_CTG1 ||
    const omnicode_reg_table_cfg_t *cfg                                                                              // | || [A.3.1] FN_CTG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_CTG3 ||
  return omni_reg_table_triad_gate_core_(                                                                            // | || [A.3.1] CTG_1   ||
      cfg, OMNI_REG_TABLE_SRC_CALLER,                                                                                // | || [A.3.1] CTG_1S  ||
      omni_reg_table_sec2_never_fail() == OMNI_REG_TABLE_STATUS_PROCEED,                                             // | || [A.3.1] CTG_2   ||
      (omnicode_reg_table_cfg_t *)OMNI_NULL, (omnicode_reg_table_source_t *)OMNI_NULL);                            // ==| || [A.3.1] CTG_3   ||
}                                                                                                                    // | || [A.3.1] END_CTG ||
/** @brief Preserved table probe: +1 valid, 0 zeroed AWAIT, -1 corrupt/NULL, -2 audit fault. */                      // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_triad_gate(                               // | || [A.3.1] FN_TG1  ||
    const omnicode_reg_table_t *t                                                                                    // | || [A.3.1] FN_TG2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TG3  ||
  enum omnicode_reg_table_status ev_st;                                                                              // | || [A.3.1] TG_ST   ||
  OMNI_TRIPWIRE_GATE(omni_reg_table_self_audit(), OMNI_REG_TABLE_STATUS_HALT);                                       // | || [A.3.1] TG_WIRE ||
  OMNI_THROW_IF(t == OMNI_NULL, OMNI_REG_TABLE_STATUS_ROLLBACK);                                                     // | || [A.3.1] TG_NULL ||
  if (t->slots_total == 0U) {                                                                                        // | || [A.3.1] TG_Z0   ||
    return OMNI_REG_TABLE_STATUS_AWAIT;                                                                              // | || [A.3.1] TG_RZ0  ||
  }                                                                                                                  // | || [A.3.1] TG_EZ0  ||
  ev_st = omni_reg_table_eval(t, (const omnicode_reg_table_cfg_t *)OMNI_NULL);                                       // | || [A.3.1] TG_EV   ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.3.1] TG_RT1  ||
      ev_st == OMNI_REG_TABLE_STATUS_PROCEED, OMNI_REG_TABLE_STATUS_PROCEED,                                         // | || [A.3.1] TG_RT2  ||
      OMNI_REG_TABLE_STATUS_ROLLBACK);                                                                             // ==| || [A.3.1] TG_RT3  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, 54-Token Sweep & DAR_MAP | Z=0 EMERGENCE ]------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Sweeps all 54 Pronoun+Alias tokens, 27 signed indices, Option 4 offsets, 4-state gate & DAR_MAP.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 2 feeds registers.h, readers/ & Rust table.rs cleanly on 1 stack table (~3.2 KB).     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Runs stack-only omni_reg_table_edge_probe() & links registers.toml 0x030F..0x0315 across A.1..A.4.  | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (54 tokens & 27 indices ok) | 0=AWAIT (partial) | -1=RBK (0xF9) | NULL=HALT (0xF3)      | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up 54-Token / 27-Index Sweep, Option 4 Offsets & 4-State Gate Probe ]-------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 emergence probe sweeping all 54 tokens, 27 indices, Option 4 & 4-state gate. */                 // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status                                                          // | || [A.4.1] RET_EP  ||
omni_reg_table_edge_probe(void) OMNI_NOEXCEPT {                                                                      // | || [A.4.1] FN_EP   ||
  const omnicode_reg_table_cfg_t flb_c = OMNI_REG_TABLE_FALLBACK_CFG;                                                // | || [A.4.1] EP_FLB  ||
  const omnicode_reg_table_cfg_t def_c = OMNI_REG_TABLE_DEFAULT_CFG;                                                 // | || [A.4.1] EP_DEF  ||
  omnicode_reg_table_cfg_t prt_c = flb_c;                                                                            // | || [A.4.1] EP_PRT  ||
  omnicode_reg_table_cfg_t bad_c = flb_c;                                                                            // | || [A.4.1] EP_BAD  ||
  omnicode_reg_table_cfg_t psn_c = flb_c;                                                                            // | || [A.4.1] EP_PSN  ||
  omnicode_reg_table_t a;                                                                                            // | || [A.4.1] EP_A    ||
  size_t i;                                                                                                          // | || [A.4.1] EP_I    ||
  bool sweep_ok = true;                                                                                              // | || [A.4.1] EP_SOK  ||
  bool opt4_ok;                                                                                                      // | || [A.4.1] EP_OOK  ||
  bool gate_ok;                                                                                                      // | || [A.4.1] EP_GOK  ||
  const omnicode_reg_spec_t *w_spec;                                                                                 // | || [A.4.1] EP_WSP  ||
  const omnicode_reg_spec_t *t_spec;                                                                                 // | || [A.4.1] EP_TSP  ||
  prt_c.mode_mask = OMNI_REG_TABLE_PROBE_PARTIAL_MODE;                                                               // | || [A.4.1] MK_PRT  ||
  bad_c.mode_mask = OMNI_REG_TABLE_PROBE_BAD_MODE;                                                                   // | || [A.4.1] MK_BAD  ||
  psn_c.mode_mask = OMNI_REG_TABLE_PROBE_DISARM_MODE;                                                                // | || [A.4.1] MK_PSN  ||
  omni_reg_table_canonical(&a);                                                                                      // | || [A.4.1] EP_CAN  ||
  for (i = 0U; i < (size_t)OMNI_REG_SLOTS_TOTAL; ++i) {                                                              // | || [A.4.1] EP_LP   ||
    const omnicode_reg_spec_t *e = &a.entries[i];                                                                    // | || [A.4.1] EP_E    ||
    if ((omni_reg_lookup_by_index(&a, e->index) != e)                                                                // | || [A.4.1] EP_C1   ||
        || (omni_reg_lookup_by_token(&a, e->name, (size_t)e->name_len) != e)                                         // | || [A.4.1] EP_C2   ||
        || (omni_reg_lookup_by_token(&a, e->alias, (size_t)e->alias_len) != e)) {                                    // | || [A.4.1] EP_C3   ||
      sweep_ok = false;                                                                                              // | || [A.4.1] EP_FAIL ||
    }                                                                                                                // | || [A.4.1] EP_EC   ||
  }                                                                                                                  // | || [A.4.1] EP_ELP  ||
  w_spec = omni_reg_lookup_by_token(&a, "whose", (size_t)OMNI_REG_TABLE_PROBE_WHOSE_LEN);                            // | || [A.4.1] EP_WHS  ||
  t_spec = omni_reg_lookup_by_token(&a, "them", (size_t)OMNI_REG_TABLE_PROBE_THEM_LEN);                              // | || [A.4.1] EP_THM  ||
  opt4_ok = (w_spec != OMNI_NULL) && (t_spec != OMNI_NULL)                                                           // | || [A.4.1] EP_O1   ||
      && (w_spec == omni_reg_lookup_by_token(&a, "rights", (size_t)OMNI_REG_TABLE_PROBE_RIGHTS_LEN))                 // | || [A.4.1] EP_O2   ||
      && (t_spec == omni_reg_lookup_by_token(&a, "bus", (size_t)OMNI_REG_TABLE_PROBE_BUS_LEN))                       // | || [A.4.1] EP_O3   ||
      && (w_spec->storage_offset_bytes == (int16_t)OMNI_REG_TABLE_PROBE_OFF_WHOSE)                                   // | || [A.4.1] EP_O4   ||
      && (t_spec->storage_offset_bytes == (int16_t)OMNI_REG_TABLE_PROBE_OFF_THEM)                                    // | || [A.4.1] EP_O5   ||
      && (omni_reg_lookup_by_token(&a, "unknown", (size_t)OMNI_REG_TABLE_PROBE_UNKNOWN_LEN)                          // | || [A.4.1] EP_O6A  ||
          == OMNI_NULL)                                                                                              // | || [A.4.1] EP_O6B  ||
      && (omni_reg_lookup_by_index(&a, OMNI_REG_TYPES_OOB_POS14) == OMNI_NULL)                                       // | || [A.4.1] EP_O7   ||
      && (omni_reg_lookup_by_index(&a, OMNI_REG_TYPES_OOB_NEG14) == OMNI_NULL)                                       // | || [A.4.1] EP_O8   ||
      && (omni_reg_table_protocol_status(&def_c) >= OMNI_REG_TABLE_STATUS_AWAIT)                                     // | || [A.4.1] EP_O9   ||
      && (omni_reg_table_protocol_status((const omnicode_reg_table_cfg_t *)OMNI_NULL)                                // | || [A.4.1] EP_O10A ||
          == OMNI_REG_TABLE_STATUS_AWAIT);                                                                           // | || [A.4.1] EP_O10B ||
  {                                                                                                                  // | || [A.4.1] GT_BLK  ||
    omnicode_reg_table_cfg_t *const n_cfg = (omnicode_reg_table_cfg_t *)OMNI_NULL;                                   // | || [A.4.1] N_CFG   ||
    omnicode_reg_table_source_t *const n_src = (omnicode_reg_table_source_t *)OMNI_NULL;                             // | || [A.4.1] N_SRC   ||
    const omnicode_reg_table_source_t d_src = OMNI_REG_TABLE_SRC_CALLER;                                             // | || [A.4.1] D_SRC   ||
    const enum omnicode_reg_table_status s_nom =                                                                     // | || [A.4.1] GT_NM0  ||
        omni_reg_table_triad_gate_core_(&flb_c, d_src, true, n_cfg, n_src);                                          // | || [A.4.1] GT_NM   ||
    const enum omnicode_reg_table_status s_prt =                                                                     // | || [A.4.1] GT_PR0  ||
        omni_reg_table_triad_gate_core_(&prt_c, d_src, true, n_cfg, n_src);                                          // | || [A.4.1] GT_PR   ||
    const enum omnicode_reg_table_status s_bad =                                                                     // | || [A.4.1] GT_BD0  ||
        omni_reg_table_triad_gate_core_(&bad_c, d_src, true, n_cfg, n_src);                                          // | || [A.4.1] GT_BD   ||
    const enum omnicode_reg_table_status s_psn =                                                                     // | || [A.4.1] GT_PS0  ||
        omni_reg_table_triad_gate_core_(&psn_c, d_src, true, n_cfg, n_src);                                          // | || [A.4.1] GT_PS   ||
    gate_ok = (s_nom == OMNI_REG_TABLE_STATUS_PROCEED)                                                               // | || [A.4.1] GT_OK1  ||
        && (s_prt == OMNI_REG_TABLE_STATUS_AWAIT)                                                                    // | || [A.4.1] GT_OK2  ||
        && (s_bad == OMNI_REG_TABLE_STATUS_ROLLBACK)                                                                 // | || [A.4.1] GT_OK3  ||
        && (s_psn == OMNI_REG_TABLE_STATUS_HALT);                                                                    // | || [A.4.1] GT_OK4  ||
  }                                                                                                                  // | || [A.4.1] GT_END  ||
  OMNI_TRIPWIRE_GATE(sweep_ok && opt4_ok && gate_ok, OMNI_REG_TABLE_STATUS_HALT);                                    // | || [A.4.1] EP_TRP  ||
  return OMNI_REG_TABLE_STATUS_PROCEED;                                                                            // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: 4-Signal Quad & DAR Fault-Localization Map (data/abi/error_codes/registers.toml 0x030F..0x0315) ]-- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 RBK) | NULL:TRIPWIRE (0xF3 HALT)       | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=table.h:O.3..O.4 | res=R20 | code=T0.F3.TABLE.ERR_DISARMED_Z0_LOCK | 0xF3           | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=table.h:B.1..B.2 | res=R10 | code=T0.F3.TABLE.ERR_SLOT_OR_LABEL_OOB | 0xF9          | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=table.h:B.2..B.3 | res=R15 | code=T0.F3.TABLE.ERR_SYMMETRY_OR_SEED | 0xFB           | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=regs+readers+rs  | res=R5  | code=T0.F3.TABLE.ERR_DUP_PRONOUN_ALIAS | 0xFB          | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), Frontier-Tip Leaf 1 (0x03) check & live VALID/SOUND sheet.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity decoupled from Micro -SI request control while pruning re-climbs.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_from_ground, upstreams_ready_ & audit_verdict cleanly.    | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Frontier-Tip 0x03 Gate & Composite Four-Section T4 Arbiter ]---------------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI RegisterTable control state into its CPI- clarity signal. */                              // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_reg_table_cpi_signal omni_reg_table_si_to_cpi(                            // | || [A.5.1] FN_S2C1 ||
    enum omnicode_reg_table_status st) OMNI_NOEXCEPT {                                                               // | || [A.5.1] FN_S2C2 ||
  OMNI_CLEAR_IF(st == OMNI_REG_TABLE_STATUS_PROCEED, OMNI_REG_TABLE_CPI_CLEAR);                                      // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_REG_TABLE_STATUS_AWAIT) {                                                                           // | || [A.5.1] S2C_A   ||
    return OMNI_REG_TABLE_CPI_CATCH;                                                                                 // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_REG_TABLE_STATUS_ROLLBACK, OMNI_REG_TABLE_CPI_THROW);                                     // | || [A.5.1] S2C_THW ||
  return OMNI_REG_TABLE_CPI_TRIPWIRE;                                                                              // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI RegisterTable control value. */                     // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_cpi_to_si(                                // | || [A.5.1] FN_C2S1 ||
    enum omnicode_reg_table_cpi_signal sig) OMNI_NOEXCEPT {                                                          // | || [A.5.1] FN_C2S2 ||
  OMNI_CLEAR_IF(sig == OMNI_REG_TABLE_CPI_CLEAR, OMNI_REG_TABLE_STATUS_PROCEED);                                     // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_REG_TABLE_CPI_CATCH) {                                                                             // | || [A.5.1] C2S_K   ||
    return OMNI_REG_TABLE_STATUS_AWAIT;                                                                              // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_REG_TABLE_CPI_THROW, OMNI_REG_TABLE_STATUS_ROLLBACK);                                    // | || [A.5.1] C2S_RBK ||
  return OMNI_REG_TABLE_STATUS_HALT;                                                                               // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_reg_table_cpi_signal omni_reg_table_macro_from_ground(                    // | || [A.5.1] FN_MFG1 ||
    enum omnicode_reg_table_status s_ground) OMNI_NOEXCEPT {                                                         // | || [A.5.1] FN_MFG2 ||
  const bool injected = (OMNI_REG_TABLE_CFG_INJECTED > 0);                                                           // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_REG_TABLE_STATUS_PROCEED) && injected) {                                                     // | || [A.5.1] MFG_IF  ||
    return OMNI_REG_TABLE_CPI_CATCH;                                                                                 // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_reg_table_si_to_cpi(s_ground);                                                                       // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Frontier-Tip upstream gate checking seals + ONLY omni_reg_bank_is_ready() (0x03). */                      // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_reg_table_upstreams_ready_(void) OMNI_NOEXCEPT {                              // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_TRIT_SEALED != 0U)                                                                          // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_INTEGRITY_SEALED != 0U)                                                                     // | || [A.5.1] UPR_3B  ||
      && ((uint32_t)OMNI_REGISTERS_TYPES_SEALED == OMNI_U_CONST(1))                                                  // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_REGISTERS_BANK_SEALED == OMNI_U_CONST(1))                                                   // | || [A.5.1] UPR_5   ||
      && ((uint32_t)OMNI_REG_BANK_BATON_MASK == (uint32_t)OMNI_REG_TABLE_UPSTREAM_BANK_MASK)                         // | || [A.5.1] UPR_6   ||
      && omni_reg_bank_is_ready();                                                                                 // ==| || [A.5.1] UPR_7   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro CPI- perceptual clarity across Leaf 1 frontier & sections 1, 2 & 4. */                     // | || [A.5.1] DOC_MC  ||
OMNI_NODISCARD static inline enum omnicode_reg_table_cpi_signal                                                      // | || [A.5.1] RET_MC  ||
omni_reg_table_macro_clarity(void) OMNI_NOEXCEPT {                                                                   // | || [A.5.1] FN_MC   ||
  const bool up_ok = omni_reg_table_upstreams_ready_();                                                              // | || [A.5.1] MC_UP   ||
  enum omnicode_reg_table_status s1;                                                                                 // | || [A.5.1] MC_S1   ||
  enum omnicode_reg_table_status s2;                                                                                 // | || [A.5.1] MC_S2   ||
  enum omnicode_reg_table_status s4;                                                                                 // | || [A.5.1] MC_S4   ||
  if (!up_ok) {                                                                                                      // | || [A.5.1] MC_UIF  ||
    return OMNI_REG_TABLE_CPI_TRIPWIRE;                                                                              // | || [A.5.1] MC_UTRP ||
  }                                                                                                                  // | || [A.5.1] MC_UEN  ||
  s1 = omni_reg_table_sec1_always_pass(true);                                                                        // | || [A.5.1] MC_R1   ||
  s2 = omni_reg_table_sec2_never_fail();                                                                             // | || [A.5.1] MC_R2   ||
  s4 = omni_reg_table_edge_probe();                                                                                  // | || [A.5.1] MC_R4   ||
  return omni_reg_table_macro_from_ground(                                                                           // | || [A.5.1] MC_RT1  ||
      omni_reg_table_t4_meet(s1, omni_reg_table_t4_meet(s2, s4)));                                                 // ==| || [A.5.1] MC_RT2  ||
}                                                                                                                    // | || [A.5.1] END_MC  ||
/** @brief Synthesize Macro CPI- ground clarity with Micro -SI triad gate into final T4 verdict. */                  // | || [A.5.1] DOC_AV  ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_audit_verdict(                            // | || [A.5.1] FN_AV1  ||
    const omnicode_reg_table_cfg_t *cfg                                                                              // | || [A.5.1] FN_AV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.5.1] FN_AV3  ||
  const bool up_ok = omni_reg_table_upstreams_ready_();                                                              // | || [A.5.1] AV_UP   ||
  enum omnicode_reg_table_status s1;                                                                                 // | || [A.5.1] AV_S1   ||
  enum omnicode_reg_table_status s2;                                                                                 // | || [A.5.1] AV_S2   ||
  enum omnicode_reg_table_status s3;                                                                                 // | || [A.5.1] AV_S3   ||
  enum omnicode_reg_table_status s4;                                                                                 // | || [A.5.1] AV_S4   ||
  enum omnicode_reg_table_cpi_signal macro_cpi;                                                                      // | || [A.5.1] AV_MC   ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_REG_TABLE_STATUS_HALT);                                                             // | || [A.5.1] AV_UHL  ||
  s1 = omni_reg_table_sec1_always_pass(true);                                                                        // | || [A.5.1] AV_R1   ||
  s2 = omni_reg_table_sec2_never_fail();                                                                             // | || [A.5.1] AV_R2   ||
  s3 = omni_reg_table_triad_gate_core_(                                                                              // | || [A.5.1] AV_R3A  ||
      cfg, OMNI_REG_TABLE_SRC_CALLER, s2 == OMNI_REG_TABLE_STATUS_PROCEED,                                           // | || [A.5.1] AV_R3B  ||
      (omnicode_reg_table_cfg_t *)OMNI_NULL, (omnicode_reg_table_source_t *)OMNI_NULL);                              // | || [A.5.1] AV_R3C  ||
  s4 = omni_reg_table_edge_probe();                                                                                  // | || [A.5.1] AV_R4   ||
  macro_cpi = omni_reg_table_macro_from_ground(                                                                      // | || [A.5.1] AV_M1   ||
      omni_reg_table_t4_meet(s1, omni_reg_table_t4_meet(s2, s4)));                                                   // | || [A.5.1] AV_M2   ||
  return omni_reg_table_t4_meet(omni_reg_table_cpi_to_si(macro_cpi), s3);                                          // ==| || [A.5.1] AV_RET  ||
}                                                                                                                    // | || [A.5.1] END_AV  ||
// || | ---[ A.5.2: Valid + Sound Convergence Proof Sheet ]-----------------------------------------------------------  | || [A.5.2] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5.2] PS_SECS ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5.2] PS_ST   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves every one of the 27 register rows and 54 Pronoun + Alias tokens resolves        : || [A.6] HUMAN     ||
// ||   :   cleanly, catches fake tribbles or corrupted lengths safely, and checks Leaf 1 before signing off.           : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Freestanding Leaf 2 DAR cell locking 11 static pins, 1 tripwire,        : || [A.6] ENGINE    ||
// ||   :   1x triad_gate_core_, Frontier-Tip bank readiness (0x03), Twin-Rail arbiter & DAR_MAP (0x030F..0x0315).      : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=registers | subsystems=3 | archetype=c_header_abi                     : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=12 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | signal_quad=true | t4_tripwires=true | t4_conditions=true                : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true                : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ bounds_checked=true | dar_cell=true | zero_heap=true | non_destructive=true                  : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ no_leak=true | omni_null=true                                                                : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 2 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (baton 0x07 -> registers.h).  | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect RegisterTable Execution & 20B Flight Card | Z=0 EXECUTION ]--------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x07 passes only after 27-slot / 54-token parity & Frontier-Tip Leaf 1 (0x03) clear.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 enforces Null-Sink Dominance first, runs sec1..sec4 once & commits canonical table atomically.| || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 2 Flight Card synthesizer enforcing HALT-over-Null-Sink Dominance. */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_flight_card_resolved_(                    // | || [C.1.1] FN_FCR1 ||
    const omnicode_reg_table_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCR2 ||
    omnicode_reg_table_source_t caller_src,                                                                          // | || [C.1.1] FN_FCRS ||
    omnicode_reg_table_flight_card_t *OMNI_RESTRICT out_card,                                                        // | || [C.1.1] FN_FCR3 ||
    omnicode_reg_table_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [C.1.1] FN_FCR4 ||
    omnicode_reg_table_source_t *OMNI_RESTRICT out_src                                                               // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_reg_table_cfg_t res_cfg = OMNI_REG_TABLE_DEFAULT_CFG;                                                     // | || [C.1.1] RES_CF  ||
  omnicode_reg_table_source_t res_src = OMNI_REG_TABLE_SRC_FALLBACK;                                                 // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_reg_table_upstreams_ready_();                                                              // | || [C.1.1] UP_OK   ||
  enum omnicode_reg_table_status s1;                                                                                 // | || [C.1.1] VAR_S1  ||
  enum omnicode_reg_table_status s2;                                                                                 // | || [C.1.1] VAR_S2  ||
  enum omnicode_reg_table_status s3;                                                                                 // | || [C.1.1] VAR_S3  ||
  enum omnicode_reg_table_status s4;                                                                                 // | || [C.1.1] VAR_S4  ||
  enum omnicode_reg_table_cpi_signal macro_cpi;                                                                      // | || [C.1.1] VAR_MC  ||
  enum omnicode_reg_table_status macro_st;                                                                           // | || [C.1.1] VAR_MS  ||
  enum omnicode_reg_table_status final_st;                                                                           // | || [C.1.1] VAR_FN  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  uint8_t slots_v = 0U;                                                                                              // | || [C.1.1] VAR_SV  ||
  uint8_t tokens_v = 0U;                                                                                             // | || [C.1.1] VAR_TV  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_reg_table_sec1_always_pass(true), OMNI_REG_TABLE_STATUS_HALT);                      // | || [C.1.1] RUN_S1  ||
  s2 = omni_reg_table_sec2_never_fail();                                                                             // | || [C.1.1] RUN_S2  ||
  s3 = omni_reg_table_triad_gate_core_(                                                                              // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_REG_TABLE_STATUS_PROCEED, &res_cfg, &res_src);                                     // | || [C.1.1] RUN_S3B ||
  s4 = omni_reg_table_edge_probe();                                                                                  // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_reg_table_macro_from_ground(                                                                              // | || [C.1.1] RUN_MC3 ||
          omni_reg_table_t4_meet(s1, omni_reg_table_t4_meet(s2, s4))),                                               // | || [C.1.1] RUN_MC4 ||
      OMNI_REG_TABLE_CPI_TRIPWIRE);                                                                                  // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_reg_table_cpi_to_si(macro_cpi);                                                                    // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(                                                                                          // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_reg_table_t4_meet(macro_st, s3), OMNI_REG_TABLE_STATUS_HALT);                                      // | || [C.1.1] TWIN_M2 ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_reg_table_t4_meet(final_st, OMNI_REG_TABLE_STATUS_ROLLBACK);                                         // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_REG_TABLE_STATUS_AWAIT)) {                                                          // | || [C.1.1] OK_IF   ||
    baton_mask = (uint8_t)OMNI_REG_TABLE_CUMULATIVE_MASK;                                                            // | || [C.1.1] SET_BT  ||
    slots_v = (uint8_t)OMNI_REG_SLOTS_TOTAL;                                                                         // | || [C.1.1] SET_SV  ||
    tokens_v = (uint8_t)OMNI_REG_TOKEN_ROSTER_COUNT;                                                                 // | || [C.1.1] SET_TV  ||
    if (out_res != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_R1   ||
      *out_res = res_cfg;                                                                                            // | || [C.1.1] WR_R2   ||
    }                                                                                                                // | || [C.1.1] WR_RE   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_S1   ||
      *out_src = res_src;                                                                                            // | || [C.1.1] WR_S2   ||
    }                                                                                                                // | || [C.1.1] WR_SE   ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_REG_TABLE_INTERFACE_REV;                                                  // | || [C.1.1] ST_REV  ||
  out_card->final_t4 = (int16_t)final_st;                                                                            // | || [C.1.1] ST_FIN  ||
  out_card->macro_cpi = (int16_t)macro_cpi;                                                                          // | || [C.1.1] ST_MAC  ||
  out_card->micro_si = (int16_t)s3;                                                                                  // | || [C.1.1] ST_MIC  ||
  out_card->s1_t4 = (uint8_t)s1;                                                                                     // | || [C.1.1] ST_S1   ||
  out_card->s2_t4 = (uint8_t)s2;                                                                                     // | || [C.1.1] ST_S2   ||
  out_card->s3_t4 = (uint8_t)s3;                                                                                     // | || [C.1.1] ST_S3   ||
  out_card->s4_t4 = (uint8_t)s4;                                                                                     // | || [C.1.1] ST_S4   ||
  out_card->config_source = (uint8_t)res_src;                                                                        // | || [C.1.1] ST_SRC  ||
  out_card->active_mode_mask = res_cfg.mode_mask;                                                                    // | || [C.1.1] ST_MOD  ||
  out_card->baton_mask = baton_mask;                                                                                 // | || [C.1.1] ST_BTN  ||
  out_card->upstream_mask = (uint8_t)OMNI_CATCH_OR(up_ok, OMNI_REG_BANK_BATON_MASK, 0U);                             // | || [C.1.1] ST_UPM  ||
  out_card->slots_verified = slots_v;                                                                                // | || [C.1.1] ST_SLT  ||
  out_card->tokens_verified = tokens_v;                                                                              // | || [C.1.1] ST_TOK  ||
  return final_st;                                                                                                 // ==| || [C.1.1] FC_RET  ||
}                                                                                                                    // | || [C.1.1] END_FCR ||
/** @brief Populate Leaf 2 20B Flight Card with explicit 2-bit caller provenance. */                                 // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_flight_card_from(                         // | || [C.1.1] FN_FCF1 ||
    const omnicode_reg_table_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCF2 ||
    omnicode_reg_table_source_t caller_src,                                                                          // | || [C.1.1] FN_FCFS ||
    omnicode_reg_table_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_FCF3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF4 ||
  return omni_reg_table_flight_card_resolved_(                                                                       // | || [C.1.1] FCF_DL1 ||
      cfg, caller_src, out_card, (omnicode_reg_table_cfg_t *)OMNI_NULL,                                              // | || [C.1.1] FCF_DL2 ||
      (omnicode_reg_table_source_t *)OMNI_NULL);                                                                   // ==| || [C.1.1] FCF_DL3 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 2 20B Flight Card (HALT dominates NULL out_card via t4_meet). */                            // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_flight_card(                              // | || [C.1.1] FN_FC1  ||
    const omnicode_reg_table_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FC2  ||
    omnicode_reg_table_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_reg_table_flight_card_from(cfg, OMNI_REG_TABLE_SRC_CALLER, out_card);                                // ==| || [C.1.1] FC_DL   ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect gate with explicit 2-bit caller provenance & HALT-over-NULL. */                           // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_execute_from(                             // | || [C.1.1] FN_EF1  ||
    const omnicode_reg_table_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EF2  ||
    omnicode_reg_table_source_t caller_src,                                                                          // | || [C.1.1] FN_EFS  ||
    omnicode_reg_table_t *OMNI_RESTRICT out_table,                                                                   // | || [C.1.1] FN_EF3  ||
    omnicode_reg_table_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_EF4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF5  ||
  omnicode_reg_table_flight_card_t card;                                                                             // | || [C.1.1] EX_CRD  ||
  omnicode_reg_table_cfg_t res_cfg = OMNI_REG_TABLE_DEFAULT_CFG;                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_reg_table_source_t res_src = OMNI_REG_TABLE_SRC_FALLBACK;                                                 // | || [C.1.1] EX_RSR  ||
  const enum omnicode_reg_table_status card_st =                                                                     // | || [C.1.1] EX_BLD1 ||
      omni_reg_table_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                              // | || [C.1.1] EX_BLD2 ||
  enum omnicode_reg_table_status final_st;                                                                           // | || [C.1.1] EX_FST  ||
  enum omnicode_reg_table_status eval_st;                                                                            // | || [C.1.1] EX_EST  ||
  if (out_table == OMNI_NULL) {                                                                                      // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int16_t)OMNI_REG_TABLE_STATUS_HALT);                                    // | || [C.1.1] EX_WHL  ||
    final_st = omni_reg_table_t4_meet(card_st, OMNI_REG_TABLE_STATUS_ROLLBACK);                                      // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int16_t)OMNI_CATCH_OR(                                                                          // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_REG_TABLE_STATUS_HALT, OMNI_REG_TABLE_STATUS_ROLLBACK);                                       // | || [C.1.1] EX_NM2  ||
    card.final_t4 = (int16_t)final_st;                                                                               // | || [C.1.1] EX_NFN  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    card.slots_verified = 0U;                                                                                        // | || [C.1.1] EX_NSV  ||
    card.tokens_verified = 0U;                                                                                       // | || [C.1.1] EX_NTV  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_NW1  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_NW2  ||
    }                                                                                                                // | || [C.1.1] EX_NWE  ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card_st < OMNI_REG_TABLE_STATUS_AWAIT) {                                                                       // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_RW1  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_RW2  ||
    }                                                                                                                // | || [C.1.1] EX_RWE  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  omni_reg_table_canonical(out_table);                                                                               // | || [C.1.1] EX_HYD  ||
  eval_st = omni_reg_table_eval(out_table, &res_cfg);                                                                // | || [C.1.1] EX_EVL  ||
  if (eval_st < OMNI_REG_TABLE_STATUS_AWAIT) {                                                                       // | || [C.1.1] EX_EVF  ||
    omni_reg_table_scrub(out_table);                                                                                 // | || [C.1.1] EX_SCR  ||
    card.final_t4 = (int16_t)eval_st;                                                                                // | || [C.1.1] EX_EFN  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_EBT  ||
    card.slots_verified = 0U;                                                                                        // | || [C.1.1] EX_ESV  ||
    card.tokens_verified = 0U;                                                                                       // | || [C.1.1] EX_ETV  ||
    if (out_card != OMNI_NULL) {                                                                                     // | || [C.1.1] EX_EW1  ||
      *out_card = card;                                                                                              // | || [C.1.1] EX_EWC  ||
    }                                                                                                                // | || [C.1.1] EX_EWE  ||
    return eval_st;                                                                                                  // | || [C.1.1] EX_ERT  ||
  }                                                                                                                  // | || [C.1.1] EX_EVE  ||
  if (out_card != OMNI_NULL) {                                                                                       // | || [C.1.1] EX_WC1  ||
    *out_card = card;                                                                                                // | || [C.1.1] EX_WCD  ||
  }                                                                                                                  // | || [C.1.1] EX_WCE  ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect gate: audits via Block 4, honors HALT-over-NULL & commits table. */                       // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_reg_table_status omni_reg_table_execute(                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_reg_table_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EX2  ||
    omnicode_reg_table_t *OMNI_RESTRICT out_table,                                                                   // | || [C.1.1] FN_EX3  ||
    omnicode_reg_table_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_EX4  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX5  ||
  return omni_reg_table_execute_from(                                                                                // | || [C.1.1] EX_DL1  ||
      cfg, OMNI_REG_TABLE_SRC_CALLER, out_table, out_card);                                                        // ==| || [C.1.1] EX_DL2  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x07 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_reg_table_is_ready(void) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_RDY  ||
  const omnicode_reg_table_cfg_t act_cfg = OMNI_REG_TABLE_DEFAULT_CFG;                                               // | || [C.1.1] RDY_CF  ||
  omnicode_reg_table_flight_card_t card;                                                                             // | || [C.1.1] RDY_CD  ||
  const enum omnicode_reg_table_status st = omni_reg_table_flight_card(&act_cfg, &card);                             // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_REG_TABLE_STATUS_AWAIT)                                                                         // | || [C.1.1] RDY_OK1 ||
      && (card.final_t4 >= (int16_t)OMNI_REG_TABLE_STATUS_AWAIT)                                                     // | || [C.1.1] RDY_OK2 ||
      && (card.macro_cpi >= (int16_t)OMNI_REG_TABLE_CPI_CATCH)                                                       // | || [C.1.1] RDY_OK3 ||
      && (card.baton_mask == (uint8_t)OMNI_REG_TABLE_CUMULATIVE_MASK)                                                // | || [C.1.1] RDY_OK4 ||
      && (card.upstream_mask == (uint8_t)OMNI_REG_BANK_BATON_MASK)                                                   // | || [C.1.1] RDY_OK5 ||
      && (card.slots_verified == (uint8_t)OMNI_REG_SLOTS_TOTAL)                                                      // | || [C.1.1] RDY_OK6 ||
      && (card.tokens_verified == (uint8_t)OMNI_REG_TOKEN_ROSTER_COUNT);                                           // ==| || [C.1.1] RDY_OK7 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 2 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 27 slots / 54 tokens & 0x03 ok; b=0x07 )    | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> zeroed table or partial mode hold; b=0x07 )     | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad flags, dup/OOB, or NULL sink; b=0 )    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> Z0_LOCK off, bad rev, or Leaf 1 0x03 upstream breach )     | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives registers.h, readers/, tests & ASM TUs verifiable Leaf 2 identity and clean C++ closure.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[registers.h, readers/, table.rs, dual_parity.c]     | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 3 Leaf 2 identity seal matching Block 1 @id. */                                   // | || [C.3.1] DOC_ID  ||
#define OMNI_REG_TABLE_HEADER_ID "omnicode.track0.bedrock.registers.table.h"                                         // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 3 Leaf 2 Block 5 completion latch (1 = sealed, ASM-safe). */                           // | || [C.3.1] DOC_SL  ||
#define OMNI_REGISTERS_TABLE_SEALED OMNI_U_CONST(1)                                                                // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller table/card sinks and passes baton 0x07 strictly on pass_on (+1) or rest (0:AWAIT). : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all 27 register descriptors, 54 Pronoun + Alias    : || [C.5] HUMAN     ||
// ||   :   tokens, 3^3 balanced tribbles & strict string bounds hold before handing baton 0x07 to registers.h.         : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   Frontier-Tip Leaf 1 (0x03) readiness, exporting HEADER_ID/SEALED and closing extern "C" ahead of sub-hub.   : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, 27 slots / 54 tokens & 0x03 ok, baton 0x07 out.   : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; zeroed table or partial mode hold rests clean.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad flags, dup/OOB, or null sink refused cleanly.     : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; Z0_LOCK off, bad rev, or Leaf 1 0x03 upstream breach locked.     : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Acts 20:18 (open:WEB) [C113.193[+0-00]]                                                  : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_TABLE_H */
