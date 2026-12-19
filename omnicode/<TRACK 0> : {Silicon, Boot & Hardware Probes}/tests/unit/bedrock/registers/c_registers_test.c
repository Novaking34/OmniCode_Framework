// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 3 Registers Probe (C/C++) | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 0x00..0x07 DAG, 54 tokens & L0..2+Hub.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 3 probe brief.    | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/tests/unit/bedrock/registers/c_registers_test.c    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.tests.unit.bedrock.c_registers                                                   | || [M.2] ID        ||
// || | @group         track0.tests.unit                                                                                | || [M.2] GROUP     ||
// || | @layer         Track 0 Floor 3 Verification - Standalone C/C++ Staged 3-Leaf Signed Tribble Registers Gate      | || [M.2] LAYER     ||
// || | @archetype     standalone_c_driver | c_probe | floor3_registers_verification                                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <hosted_probe> [ c_probe ] | Option A 143+1 LF = 144 B | Floor 3 Standalone Driver      | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-12                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon ABI (-13..0..+13 Signed Tribble Registers Probe)                        | || [M.4] SYSTEM    ||
// || | @role          Verify Floor 0 prelude + Staged Floor 3 registers.h (0x00..0x07), 54 tokens, L0..2 & Hub Cards   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; 6-Standard C/C++ CTest Matrix Verified)         | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | C99, C11, C17, C23, C++20, C++23 Standalone Binaries (-Werror -Wpedantic)            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack-only checks across 6 passes, 27 slots, 54 tokens, Option 4 -8/-7 & 4..128b sub-words  | || [M.5] SCALE     ||
// || | @wx_safe       false                                                                                            | || [M.5] WX_SAFE   ||
// || | @format        c_probe | reentrant_dag_stage_probe | 4x4_dar_audit                                              | || [EXT] FORMAT    ||
// || | @width_ladder  4/8/16/32b Zero-Upper sub-word | 64b Word64 | 128b pair128 | 208B RegBank <= 256B SRAM           | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT=0xF3 | TRAP_BOUNDS=0xF9 | 0x00..0x07 leaves | 27 slots | 54 tokens | Opt4 -8/-7        | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: bedrock/prelude.h, bedrock/registers/registers.h | out: CMake CTest + tests/common/mod.rs    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Standalone Floor 3 Boundary: NEVER includes bedrock.h, scan.h, or readers/ headers.           | || [M.6] INVAR 2   ||
// || |                3. Stages 6 passes 0x00..0x07 + TIP_MASK & verifies L0..2 + Hub 8B/20B Cards, 256B & 3264B tbl.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: DUAL-WITNESS SCRIPTURE SEAL (KJV=0 ENCRYPT <-> WEB=+1 DECRYPT) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 28:10                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "Six of their names on one stone, and the other six names of the rest on the other stone, according to"     : || [Z:-1] ANCHOR+  ||
// ||   :   "their birth."                                                                                              : || [Z:-1] ANCHOR++ ||
// ||   : @scripture_web Acts 18:23                                                                                     : || [WEB +1] LIGHT  ||
// ||   :   "Having spent some time there, he departed, and went through the region of Galatia, and Phrygia, in order," : || [Z:-1] LIGHT+   ||
// ||   :   "establishing all the disciples."                                                                           : || [Z:-1] LIGHT++  ||
// ||   : @principle     Verify balanced 27-slot pronoun-and-alias register stages and Twin-Rail Flight Cards in order  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:f42a8384f74c68f4ca5422ea:ed980f46a4c110461644cd2cd39b039fff56a96aa5006e19      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves all 27 register pockets, 54 Pronoun + Alias names, Option 4 rights vs bus,    : || [M.8] HUMAN     ||
// ||   :     and Zero-Upper sub-word writes agree across six C and C++ compilers without pulling higher modules.       : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: External SOUND witness staging registers.h across 6 passes            : || [M.8] ENGINE    ||
// ||   :     (0x00..0x07) & verifying Leaves 0..2 Flight Cards, execute(), Option 4 -8/-7, 256B Bank & 3264B Table.    : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_probe | modules=10 | tags=25 | seal=V2 | wx_safe=false | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, standalone Floor 3 probe posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Staged Floor 3 Intakes 0x00..0x07 | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Staged DAG | [O.2] Firewall | [O.3] Pins | [O.4] Verdict | [O.5..O.6] Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 3 Probe Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_probe : Standalone C99..C++23 Floor 3 probe (prelude.h + registers/registers.h + <stdio.h>).       | || [O.0] HOST_CLS  ||
// || | - [O.1]    6-Pass Monotonic DAG    : Steps registers.h 0x00->0x07 + bare + ALL, capturing MASK, TIP & SEALED.   | || [O.0] ITEM_1    ||
// || | - [O.2]    Hosted Test Firewall    : Mounts <stdio.h> strictly inside test driver; never mounts bedrock/scan.   | || [O.0] ITEM_2    ||
// || | - [O.3]    Rev 5 & Vector Pins     : Hoists all numeric test constants, Option 4 masks & canaries into O.3.     | || [O.0] ITEM_3    ||
// || | - [O.4]    T4 Verdict Ontology     : Defines omnicode_c_reg_verdict (+1/0/-1/-2) matching Track 0 T4 rails.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate: Everyday/Systems lens & @intake_posture contract yielding to Block 3.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Staged 6-Pass Monotonic Registers Inclusion Sequence (0x00 -> 0x01 -> 0x03 -> 0x07 x3) | Z=0 STAGING ]-+ || [O.1] STAGES    ||
// || | DOC: WHAT - Steps registers.h across 6 passes & captures ACTIVE_MASK, TIP_MASK & OMNI_REG_SEALED at each step.  | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves Floor 3 steps 0x00 -> 0x01 -> 0x03 -> 0x07, TIP 0x00..0x04 & latches SEALED 0 -> 1 cleanly.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Mounts prelude.h first, then NEED_NONE..NEED_TABLE, bare #include, and NEED_ALL idempotently.       | || [O.1] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.1] PRELUDE   ||
#define OMNI_REG_NEED_NONE 1                                                                                         // | || [O.1] NEED_NONE ||
#include "bedrock/registers/registers.h"                                                                             // | || [O.1] PASS_00   ||
enum { OMNI_CREG_S0_MASK = (unsigned)OMNI_REG_ACTIVE_MASK };                                                         // | || [O.1] CAPT_00   ||
enum { OMNI_CREG_S0_TIP = (unsigned)OMNI_REG_TIP_MASK };                                                             // | || [O.1] TIP_00    ||
enum { OMNI_CREG_S0_SEALED = (unsigned)OMNI_REG_SEALED };                                                            // | || [O.1] SEAL_00   ||
#define OMNI_REG_NEED_TYPES 1                                                                                        // | || [O.1] NEED_TYP  ||
#include "bedrock/registers/registers.h"                                                                             // | || [O.1] PASS_01   ||
enum { OMNI_CREG_S1_MASK = (unsigned)OMNI_REG_ACTIVE_MASK };                                                         // | || [O.1] CAPT_01   ||
enum { OMNI_CREG_S1_TIP = (unsigned)OMNI_REG_TIP_MASK };                                                             // | || [O.1] TIP_01    ||
enum { OMNI_CREG_S1_SEALED = (unsigned)OMNI_REG_SEALED };                                                            // | || [O.1] SEAL_01   ||
#define OMNI_REG_NEED_BANK 1                                                                                         // | || [O.1] NEED_BNK  ||
#include "bedrock/registers/registers.h"                                                                             // | || [O.1] PASS_03   ||
enum { OMNI_CREG_S2_MASK = (unsigned)OMNI_REG_ACTIVE_MASK };                                                         // | || [O.1] CAPT_03   ||
enum { OMNI_CREG_S2_TIP = (unsigned)OMNI_REG_TIP_MASK };                                                             // | || [O.1] TIP_02    ||
enum { OMNI_CREG_S2_SEALED = (unsigned)OMNI_REG_SEALED };                                                            // | || [O.1] SEAL_03   ||
#define OMNI_REG_NEED_TABLE 1                                                                                        // | || [O.1] NEED_TBL  ||
#include "bedrock/registers/registers.h"                                                                             // | || [O.1] PASS_07   ||
enum { OMNI_CREG_S3_MASK = (unsigned)OMNI_REG_ACTIVE_MASK };                                                         // | || [O.1] CAPT_07   ||
enum { OMNI_CREG_S3_TIP = (unsigned)OMNI_REG_TIP_MASK };                                                             // | || [O.1] TIP_04A   ||
enum { OMNI_CREG_S3_SEALED = (unsigned)OMNI_REG_SEALED };                                                            // | || [O.1] SEAL_07   ||
#include "bedrock/registers/registers.h"                                                                             // | || [O.1] PASS_BAR  ||
enum { OMNI_CREG_S4_MASK = (unsigned)OMNI_REG_ACTIVE_MASK };                                                         // | || [O.1] CAPT_BAR  ||
enum { OMNI_CREG_S4_TIP = (unsigned)OMNI_REG_TIP_MASK };                                                             // | || [O.1] TIP_04B   ||
enum { OMNI_CREG_S4_SEALED = (unsigned)OMNI_REG_SEALED };                                                            // | || [O.1] SEAL_BAR  ||
#define OMNI_REG_NEED_ALL 1                                                                                          // | || [O.1] NEED_ALL  ||
#include "bedrock/registers/registers.h"                                                                             // | || [O.1] PASS_ALL  ||
enum { OMNI_CREG_S5_MASK = (unsigned)OMNI_REG_ACTIVE_MASK };                                                         // | || [O.1] CAPT_ALL  ||
enum { OMNI_CREG_S5_TIP = (unsigned)OMNI_REG_TIP_MASK };                                                             // | || [O.1] TIP_04C   ||
enum { OMNI_CREG_S5_SEALED = (unsigned)OMNI_REG_SEALED };                                                            // | || [O.1] SEAL_ALL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Hosted Verification Firewall & Console Output Header | Z=0 FIREWALL ]----------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Includes hosted <stdio.h> strictly after all 6 staged registers.h passes finish mounting cleanly.   | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Floor 3 headers 100% freestanding while letting CTest read TRACK0_C_REGISTERS_OK cleanly.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports <stdio.h> inside test driver only; never includes bedrock.h, scan.h, or readers/ headers.   | || [O.2] DOC_HOW   ||
#include <stdio.h>                                                                                                   // | || [O.2] STDIO_H   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Rev 5 Bounds, 54-Token, Tribble & Fault Test Vectors | Z=0 PINS ]--------------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Hoists all expected ABI revisions, mask spaces, tribble pair counts, lengths & test words into O.3. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Zero bare numeric literals reach Block 3; every verification caliper stays named and auditable.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Defines compile-time macros & static vectors used across B.1..B.4 and Block 4 A.1 static asserts.   | || [O.3] DOC_HOW   ||
/** @brief Expected Floor 3 registers ABI revision pinned to Rev 5. */                                               // | || [O.3] DOC_REV   ||
#define OMNI_C_REG_TEST_REV OMNI_U_CONST(5)                                                                          // | || [O.3] REV_5     ||
/** @brief Expected total architectural register slots (27). */                                                      // | || [O.3] DOC_SLT   ||
#define OMNI_C_REG_EXP_SLOTS OMNI_U_CONST(27)                                                                        // | || [O.3] SLOTS_27  ||
/** @brief Expected canonical Pronoun + Alias token roster count (54). */                                            // | || [O.3] DOC_TOK   ||
#define OMNI_C_REG_EXP_TOKENS OMNI_U_CONST(54)                                                                       // | || [O.3] TOKENS_54 ||
/** @brief Expected packed RegBank size in bytes (208). */                                                           // | || [O.3] DOC_BNK   ||
#define OMNI_C_REG_EXP_BANK_BYTES OMNI_U_CONST(208)                                                                  // | || [O.3] BANK_208  ||
/** @brief Expected cache-isolated AlignedRegBank span in bytes (256). */                                            // | || [O.3] DOC_ABK   ||
#define OMNI_C_REG_EXP_ALIGNED_BYTES OMNI_U_CONST(256)                                                               // | || [O.3] ALN_256   ||
/** @brief Expected cache-line alignment boundary for AlignedRegBank (64 B). */                                      // | || [O.3] DOC_A64   ||
#define OMNI_C_REG_EXP_ALIGN64 OMNI_U_CONST(64)                                                                      // | || [O.3] ALN_64    ||
/** @brief Expected 6T SRAM transistor budget across 208B RegBank (9984). */                                         // | || [O.3] DOC_6T    ||
#define OMNI_C_REG_EXP_SRAM_6T OMNI_U_CONST(9984)                                                                    // | || [O.3] SRAM_6T   ||
/** @brief Expected PlaneSpec ABI descriptor size in bytes (4). */                                                   // | || [O.3] DOC_PSB   ||
#define OMNI_C_REG_EXP_PLANE_BYTES OMNI_U_CONST(4)                                                                   // | || [O.3] PLANE_4B  ||
/** @brief Expected RegSpec ABI descriptor size in bytes (120). */                                                   // | || [O.3] DOC_RSB   ||
#define OMNI_C_REG_EXP_SPEC_BYTES OMNI_U_CONST(120)                                                                  // | || [O.3] SPEC_120B ||
/** @brief Expected full 27-slot RegisterTable ABI size in bytes (3264). */                                          // | || [O.3] DOC_RTB   ||
#define OMNI_C_REG_EXP_TABLE_BYTES OMNI_U_CONST(3264)                                                                // | || [O.3] TBL_3264B ||
/** @brief Full 3-bit Floor 3 mask state space (8 combinations 0..7). */                                             // | || [O.3] DOC_MSP   ||
#define OMNI_CREG_MASK_SPACE OMNI_U_CONST(8)                                                                         // | || [O.3] MSPACE_8  ||
/** @brief Expected coherent 3-bit Floor 3 DAG states ({0x00, 0x01, 0x03, 0x07} = 4). */                             // | || [O.3] DOC_COH   ||
#define OMNI_CREG_COHERENT_STATES OMNI_U_CONST(4)                                                                    // | || [O.3] COH_4     ||
/** @brief Expected active leaf count for types+bank mask 0x03 (2). */                                               // | || [O.3] DOC_BLF   ||
#define OMNI_CREG_EXP_BANK_LEAVES OMNI_U_CONST(2)                                                                    // | || [O.3] BLF_2     ||
/** @brief Incoherent skip-order mask: bank without types (0x02). */                                                 // | || [O.3] DOC_B02   ||
#define OMNI_CREG_BAD_MASK_BANK_ONLY OMNI_U_CONST(0x02)                                                              // | || [O.3] BAD_02    ||
/** @brief Incoherent skip-order mask: table without types/bank (0x04). */                                           // | || [O.3] DOC_B04   ||
#define OMNI_CREG_BAD_MASK_TABLE_ONLY OMNI_U_CONST(0x04)                                                             // | || [O.3] BAD_04    ||
/** @brief Incoherent skip-order mask: types + table without bank (0x05). */                                         // | || [O.3] DOC_B05   ||
#define OMNI_CREG_BAD_MASK_NO_BANK OMNI_U_CONST(0x05)                                                                // | || [O.3] BAD_05    ||
/** @brief Incoherent skip-order mask: bank + table without types (0x06). */                                         // | || [O.3] DOC_B06   ||
#define OMNI_CREG_BAD_MASK_NO_TYPES OMNI_U_CONST(0x06)                                                               // | || [O.3] BAD_06    ||
/** @brief Out-of-range 4-bit mask exceeding Floor 3 0x07 ceiling (0x08). */                                         // | || [O.3] DOC_B08   ||
#define OMNI_CREG_BAD_MASK_OOB OMNI_U_CONST(0x08)                                                                    // | || [O.3] BAD_08    ||
/** @brief Byte length of padded test span "  exec_positive " (16). */                                               // | || [O.3] DOC_P16   ||
#define OMNI_CREG_PADDED_EXEC_LEN OMNI_U_CONST(16)                                                                   // | || [O.3] PAD_16    ||
/** @brief Byte length of invalid plane label "bad_plane" (9). */                                                    // | || [O.3] DOC_B9    ||
#define OMNI_CREG_BAD_PLANE_LEN OMNI_U_CONST(9)                                                                      // | || [O.3] BAD_9     ||
/** @brief Number of symmetric positive/negative balanced tribble pairs (13). */                                     // | || [O.3] DOC_TP13  ||
#define OMNI_CREG_TRIBBLE_PAIRS OMNI_U_CONST(13)                                                                     // | || [O.3] PAIRS_13  ||
/** @brief Sample 64-bit RegBank payload for Z0 discard smoke probe. */                                              // | || [O.3] DOC_PZ0   ||
#define OMNI_CREG_PROBE_Z0_DROP ((uint64_t)0xDEADBEEFCAFEBABEULL)                                                    // | || [O.3] PRB_Z0    ||
/** @brief Sample 64-bit RegBank payload for @it/@value (+4) round-trip probe. */                                    // | || [O.3] DOC_PIT   ||
#define OMNI_CREG_PROBE_IT_VAL ((uint64_t)0x0123456789ABCDEFULL)                                                     // | || [O.3] PRB_IT    ||
/** @brief Sample clean 48-bit capability word for @whose/@rights (-8) RegBank probe. */                             // | || [O.3] DOC_PC4   ||
#define OMNI_CREG_PROBE_CAP_VAL ((uint64_t)0x0000123456789ABCULL)                                                    // | || [O.3] PRB_CAP   ||
/** @brief Invalid privilege mode probe (2) proving can_write_slot rejects out-of-range priv. */                     // | || [O.3] DOC_BPR   ||
#define OMNI_CREG_BAD_PRIV_MODE ((uint8_t)OMNI_U_CONST(2))                                                           // | || [O.3] BAD_PRV   ||
/** @brief Out-of-range 2-bit provenance probe (99) proving source_is_valid rejects junk tags. */                    // | || [O.3] DOC_BPV   ||
#define OMNI_CREG_BAD_PROV_RAW 99                                                                                    // | || [O.3] BAD_PRV99 ||
/** @brief Overlong C-string probe (> OMNI_REG_LABEL_MAX_LEN) proving NUL-safe truncation. */                        // | || [O.3] DOC_LNG   ||
#define OMNI_CREG_LONG_STR "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789"                                                    // | || [O.3] LNG_STR   ||
/** @brief Canonical positive tribbles +1..+13 matched against negated mirrors -1..-13. */                           // | || [O.3] DOC_PTB   ||
static const char OMNI_CREG_POS_TRIBBLES[OMNI_CREG_TRIBBLE_PAIRS][OMNI_REG_TRIBBLE_BUF_BYTES] = {                    // | || [O.3] PTB_A     ||
    "00+", "0+-", "0+0", "0++", "+--", "+-0", "+-+",                                                                 // | || [O.3] PTB_B     ||
    "+0-", "+00", "+0+", "++-", "++0", "+++"};                                                                       // | || [O.3] PTB_C     ||
/** @brief Canonical negative tribbles -1..-13 mirroring OMNI_CREG_POS_TRIBBLES cleanly. */                          // | || [O.3] DOC_NTB   ||
static const char OMNI_CREG_NEG_TRIBBLES[OMNI_CREG_TRIBBLE_PAIRS][OMNI_REG_TRIBBLE_BUF_BYTES] = {                    // | || [O.3] NTB_A     ||
    "00-", "0-+", "0-0", "0--", "-++", "-+0", "-+-",                                                                 // | || [O.3] NTB_B     ||
    "-0+", "-00", "-0-", "--+", "--0", "---"};                                                                       // | || [O.3] NTB_C     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Standalone Driver Quad-State T4 Verdict Ontology | Z=0 VERDICT ]---------------------------------------+ || [O.4] VERDICT   ||
// || | DOC: WHAT - Defines omnicode_c_reg_verdict (+1 PROCEED, 0 AWAIT, -1 ROLLBACK, -2 HALT) for DAR suites.          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Aligns driver return codes 1:1 with Track 0 Twin-Rail -SI control states without magic integers.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Returned by B.1..B.4 suites and gated through Block 4 A.3 c_reg_triad_gate() ahead of main() exit.  | || [O.4] DOC_HOW   ||
/** @brief Quad-state -SI verdict enum for standalone Floor 3 C/C++ registers driver. */                             // | || [O.4] DOC_VRD   ||
enum omnicode_c_reg_verdict {                                                                                        // | || [O.4] EN_VRD    ||
  OMNI_CREG_PROCEED = 1,   /**< +1:PROCEED: All staged passes, Leaf 0 Cards & DAR checks clear. */                   // | || [+1] PROCEED    ||
  OMNI_CREG_AWAIT = 0,     /**< 0:AWAIT: Partial stage or fallback equilibrium hold. */                              // | || [0] AWAIT       ||
  OMNI_CREG_ROLLBACK = -1, /**< -1:ROLLBACK: Slot, Option 4, sub-word, or canary check failed. */                    // | || [-1] ROLLBACK   ||
  OMNI_CREG_HALT = -2      /**< NULL:HALT (-2): Static ABI pin or self-audit tripwire failed. */                     // | || [NULL] HALT     ||
};                                                                                                                   // | || [O.4] END_VRD   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Loads Floor 3's register sheets one by one, checks all 27 pockets and 54 names,        : || [O.5] HUMAN     ||
// ||   :   and confirms safe guest/sub-word rules before reporting a single clean PASS banner.                         : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Standalone hosted Floor 3 witness testing 6-pass monotonic staging,     : || [O.5] ENGINE    ||
// ||   :   Leaves 0..2 Flight Cards, Option 4 -8/-7, Zero-Upper/Merge, pair128, 256B AlignedBank & 3264B Table.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_probe | wx_safe=false | hosted_stdio=true | zero_heap=true | standalone_floor3=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ width_ceiling=143 | record_bytes=144 | no_leak=true                                          : || [O.6] POSTURE+  ||
// ||   : Six staged Floor 3 passes (0x00..0x07), O.3 pins & T4 verdict enum locked; yielding across OPENING --> BODY.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 4 Standalone Floor 3 DAR Test Suites      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Always Pass | [B.2] Never Fail | [B.3] Invariants | [B.4] Emergence | [B.5] WHY     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Standalone Floor 3 DAR Suites (B.0 -> B.1..B.5 | BODY --> AUDIT) | Z=0 MAP ]------+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   Section 1 Always Pass : 54-token parity, 27 slots/offsets, Opt4 & Leaves 0..2 Flight Cards.  | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Section 2 Never Fail  : Adversarial inversion, Null-Sink Dom, Option 4/CSR/pair128 & masks.  | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Section 3 Invariants  : 13 tribble pairs, planes, sub-word, pair128, DualRail32 & strides.   | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Section 4 Emergence   : 208B/256B AlignedRegBank, scrub, triad gates & registers.h hub.      | || [B.0] COG_4     ||
// || | - [B.5] {Circle}   Dual WHY & Contract   : Z=-1 stewardship summary & 6-key @body_contract (subsystems=4).      | || [B.0] COG_5     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Section 1 Always Pass - 27-Slot Geometry, 54 Tokens & Leaf 0 Flight Card | Z=0 ALWAYS_PASS ]--+ || [B.1] ALWAYS    ||
// || | DOC: WHAT - Verifies all 27 slots/offsets/planes, 54 Pronoun==Alias tokens, Option 4 & Leaf 0 8B/20B Cards.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms nominal Floor 3 Leaf 0 geometry & Twin-Rail execution clear before adversarial tests run.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Sweeps -13..+13, checks Leaf 0 execute/flight_card/audit_verdict/macro_clarity & registers_audit.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Section 1 Always-Pass Nominal Floor 3 Geometry & Twin-Rail Flight Card Suite ]--------------------- | || [B.1.1] NOMINAL ||
/** @brief Section 1: Verify 27 slots, 54 tokens, Option 4 -8/-7 & Leaves 0..2 Flight Cards. */                      // | || [B.1] DOC_S1    ||
OMNI_NODISCARD static inline enum omnicode_c_reg_verdict                                                             // | || [B.1] FN_S1_T   ||
c_reg_sec1_always_pass(void) OMNI_NOEXCEPT {                                                                         // | || [B.1] FN_S1     ||
  const omnicode_reg_types_cfg_t nom = omni_reg_types_fallback_cfg();                                                // | || [B.1] S1_NOM    ||
  omnicode_reg_types_cfg_t out_cfg = omni_reg_types_default_cfg();                                                   // | || [B.1] S1_OCF    ||
  omnicode_reg_types_source_t out_src = OMNI_REG_TYPES_SRC_FALLBACK;                                                 // | || [B.1] S1_OSR    ||
  omnicode_reg_types_flight_card_t card;                                                                             // | || [B.1] S1_CRD    ||
  const omnicode_reg_bank_cfg_t b_nom = omni_reg_bank_fallback_cfg();                                                // | || [B.1] S1_BNM    ||
  omnicode_reg_bank_cfg_t b_out = omni_reg_bank_default_cfg();                                                       // | || [B.1] S1_BOC    ||
  omnicode_reg_bank_source_t b_src = OMNI_REG_BANK_SRC_FALLBACK;                                                     // | || [B.1] S1_BSR    ||
  omnicode_reg_bank_flight_card_t b_card;                                                                            // | || [B.1] S1_BCD    ||
  int idx = 0;                                                                                                       // | || [B.1] S1_IDX    ||
  if (!omni_reg_types_self_audit() || !omni_reg_types_is_ready()                                                     // | || [B.1] S1_AUD1   ||
      || !omni_reg_bank_self_audit() || !omni_reg_bank_is_ready()                                                    // | || [B.1] S1_AUD2   ||
      || !omni_reg_table_self_audit() || !omni_reg_table_is_ready()                                                  // | || [B.1] S1_AUD2B  ||
      || !omni_registers_self_audit() || !omni_registers_is_ready()                                                  // | || [B.1] S1_AUD3   ||
      || !omni_registers_all_stages_ready()) {                                                                       // | || [B.1] S1_AUD4   ||
    return OMNI_CREG_HALT;                                                                                           // | || [B.1] S1_RAU    ||
  }                                                                                                                  // | || [B.1] S1_EAU    ||
  for (idx = OMNI_REG_ADDR_MIN; idx <= OMNI_REG_ADDR_MAX; ++idx) {                                                   // | || [B.1] S1_LP     ||
    const int8_t s_idx = (int8_t)idx;                                                                                // | || [B.1] S1_SIX    ||
    const int slot = omni_reg_canonical_slot(s_idx);                                                                 // | || [B.1] S1_SLT    ||
    const int16_t off = omni_reg_storage_offset(s_idx);                                                              // | || [B.1] S1_OFF    ||
    const uint8_t pl = omni_reg_plane_for_index(s_idx);                                                              // | || [B.1] S1_PLN    ||
    char tri_buf[OMNI_REG_TRIBBLE_BUF_BYTES];                                                                        // | || [B.1] S1_TBF    ||
    int8_t tri_dec = (int8_t)0;                                                                                      // | || [B.1] S1_TDC    ||
    if (!omni_reg_index_is_valid(s_idx) || (pl >= (uint8_t)OMNI_REG_PLANE_COUNT)                                     // | || [B.1] S1_VLD    ||
        || !omni_tribble_encode_index(s_idx, tri_buf) || !omni_tribble_is_valid(tri_buf)                             // | || [B.1] S1_VLD2   ||
        || !omni_tribble_decode_index(tri_buf, &tri_dec) || (tri_dec != s_idx)) {                                    // | || [B.1] S1_VLD3   ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.1] S1_RVL    ||
    }                                                                                                                // | || [B.1] S1_EVL    ||
    if (idx == OMNI_REG_ZERO_SINK_INDEX) {                                                                           // | || [B.1] S1_Z0     ||
      if ((slot != 0) || (off != (int16_t)OMNI_REG_OFFSET_UNBACKED)                                                  // | || [B.1] S1_Z0A    ||
          || (pl != (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM) || (omni_reg_plane_polarity(pl) != 0)) {                 // | || [B.1] S1_Z0B    ||
        return OMNI_CREG_ROLLBACK;                                                                                   // | || [B.1] S1_RZ0    ||
      }                                                                                                              // | || [B.1] S1_EZ0I   ||
    } else if (idx > 0) {                                                                                            // | || [B.1] S1_POS    ||
      const int16_t exp_off = (int16_t)((idx - 1) * (int)OMNI_REG_WORD_BYTES);                                       // | || [B.1] S1_POF    ||
      if ((slot != idx) || (off != exp_off) || (pl != (uint8_t)OMNI_PLANE_EXEC_POSITIVE)                             // | || [B.1] S1_P1     ||
          || (omni_reg_plane_polarity(pl) != (int8_t)1)) {                                                           // | || [B.1] S1_P2     ||
        return OMNI_CREG_ROLLBACK;                                                                                   // | || [B.1] S1_RPO    ||
      }                                                                                                              // | || [B.1] S1_EPOI   ||
    } else {                                                                                                         // | || [B.1] S1_NEG    ||
      const int exp_slot = (int)OMNI_REG_EXEC_COUNT + (-idx);                                                        // | || [B.1] S1_NSL    ||
      const int16_t exp_off = (int16_t)((int)OMNI_REGBANK_CSR_OFFSET                                                 // | || [B.1] S1_NO1    ||
                                        + (((-idx) - 1) * (int)OMNI_REG_WORD_BYTES));                                // | || [B.1] S1_NO2    ||
      const uint8_t exp_pl = (idx >= OMNI_REG_CSR_INDEX_MIN)                                                         // | || [B.1] S1_NP1    ||
          ? (uint8_t)OMNI_PLANE_CSR_NEGATIVE : (uint8_t)OMNI_PLANE_EXT_RESERVED;                                     // | || [B.1] S1_NP2    ||
      if ((slot != exp_slot) || (off != exp_off) || (pl != exp_pl)                                                   // | || [B.1] S1_N1     ||
          || (omni_reg_plane_polarity(pl) != (int8_t)(-1))) {                                                        // | || [B.1] S1_N2     ||
        return OMNI_CREG_ROLLBACK;                                                                                   // | || [B.1] S1_RNG    ||
      }                                                                                                              // | || [B.1] S1_ENGI   ||
    }                                                                                                                // | || [B.1] S1_EIF    ||
  }                                                                                                                  // | || [B.1] S1_ELP    ||
  if (!omni_reg_is_option4_rights_slot((int8_t)OMNI_REG_WHOSE)                                                       // | || [B.1] S1_OP1    ||
      || !omni_reg_is_option4_rights_slot((int8_t)OMNI_REG_RIGHTS)                                                   // | || [B.1] S1_OP2    ||
      || !omni_reg_is_option4_bus_slot((int8_t)OMNI_REG_THEM)                                                        // | || [B.1] S1_OP3    ||
      || !omni_reg_is_option4_bus_slot((int8_t)OMNI_REG_BUS)                                                         // | || [B.1] S1_OP4    ||
      || !omni_reg_cap48_is_clean(OMNI_REG_TYPES_PROBE_CAP48_CLEAN)                                                  // | || [B.1] S1_OP5    ||
      || !omni_reg_bus_ptr_is_clean(OMNI_REG_TYPES_PROBE_BUS_CLEAN)                                                  // | || [B.1] S1_OP5B   ||
      || !omni_reg_bus_ptr_is_clean((uint64_t)0U)                                                                    // | || [B.1] S1_OP5C   ||
      || !omni_reg_pair128_is_valid((int8_t)OMNI_REG_IT, (int8_t)OMNI_REG_I)                                         // | || [B.1] S1_OP6    ||
      || !omni_reg_pair128_is_valid((int8_t)OMNI_REG_THAT, (int8_t)OMNI_REG_THEIRS)                                  // | || [B.1] S1_OP7    ||
      || !omni_reg_pair128_is_valid((int8_t)OMNI_REG_ANY, (int8_t)OMNI_REG_SOME)) {                                  // | || [B.1] S1_OP8    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.1] S1_ROP    ||
  }                                                                                                                  // | || [B.1] S1_EOP    ||
  if ((omni_reg_types_macro_clarity() != OMNI_REG_TYPES_CPI_CLEAR)                                                   // | || [B.1] S1_FC1    ||
      || (omni_reg_types_audit_verdict(&nom) != OMNI_REG_TYPES_PROCEED)                                              // | || [B.1] S1_FC2    ||
      || (omni_reg_types_execute(&nom, &out_cfg, &out_src, &card) != OMNI_REG_TYPES_PROCEED)                         // | || [B.1] S1_FC3    ||
      || (out_src != OMNI_REG_TYPES_SRC_DATA) || (card.commit_ok != 1U)                                              // | || [B.1] S1_FC4    ||
      || (card.baton_mask != (uint8_t)OMNI_REG_TYPES_BATON_BIT)                                                      // | || [B.1] S1_FC5    ||
      || (card.regbank_bytes != (uint16_t)OMNI_C_REG_EXP_BANK_BYTES)                                                 // | || [B.1] S1_FC6    ||
      || (card.slot_count != (uint8_t)OMNI_C_REG_EXP_SLOTS)                                                          // | || [B.1] S1_FC7    ||
      || (card.token_count != (uint8_t)OMNI_C_REG_EXP_TOKENS)                                                        // | || [B.1] S1_FC8    ||
      || (card.upstream_mask != (uint8_t)OMNI_TRIT_MASK_ALL)                                                         // | || [B.1] S1_FC9    ||
      || (card.macro_cpi != (int8_t)OMNI_REG_TYPES_CPI_CLEAR)                                                        // | || [B.1] S1_FCA    ||
      || (card.micro_si != (int8_t)OMNI_REG_TYPES_PROCEED)                                                           // | || [B.1] S1_FCB    ||
      || (card.final_t4 != (int8_t)OMNI_REG_TYPES_PROCEED)) {                                                        // | || [B.1] S1_FCC    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.1] S1_RFC    ||
  }                                                                                                                  // | || [B.1] S1_EFC    ||
  if ((omni_reg_bank_macro_clarity() != OMNI_REG_BANK_CPI_CLEAR)                                                     // | || [B.1] S1_BK1    ||
      || (omni_reg_bank_audit_verdict(&b_nom) != OMNI_REG_BANK_PROCEED)                                              // | || [B.1] S1_BK2    ||
      || (omni_reg_bank_execute(&b_nom, &b_out, &b_src, &b_card) != OMNI_REG_BANK_PROCEED)                           // | || [B.1] S1_BK3    ||
      || (b_src != OMNI_REG_BANK_SRC_DATA) || (b_card.commit_ok != 1U)                                               // | || [B.1] S1_BK4    ||
      || (b_card.regbank_bytes != (uint16_t)OMNI_C_REG_EXP_BANK_BYTES)                                               // | || [B.1] S1_BK5    ||
      || (b_card.aligned_bytes != (uint16_t)OMNI_C_REG_EXP_ALIGNED_BYTES)                                            // | || [B.1] S1_BK6    ||
      || (b_card.upstream_mask != (uint8_t)OMNI_REG_TYPES_BATON_MASK)                                                // | || [B.1] S1_BK7    ||
      || (b_card.baton_mask != (uint8_t)OMNI_REG_BANK_CUMULATIVE_MASK)                                               // | || [B.1] S1_BK8    ||
      || (b_card.macro_cpi != (int8_t)OMNI_REG_BANK_CPI_CLEAR)                                                       // | || [B.1] S1_BK9    ||
      || (b_card.micro_si != (int8_t)OMNI_REG_BANK_PROCEED)                                                          // | || [B.1] S1_BKA    ||
      || (b_card.final_t4 != (int8_t)OMNI_REG_BANK_PROCEED)) {                                                       // | || [B.1] S1_BKB    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.1] S1_RBK    ||
  }                                                                                                                  // | || [B.1] S1_EBK    ||
  {                                                                                                                  // | || [B.1] S1_TB_O   ||
    const omnicode_reg_table_cfg_t t_nom = omni_reg_table_fallback_cfg();                                            // | || [B.1] S1_TNM    ||
    omnicode_reg_table_t tbl;                                                                                        // | || [B.1] S1_TBL    ||
    omnicode_reg_table_flight_card_t t_card;                                                                         // | || [B.1] S1_TCD    ||
    size_t si = 0U;                                                                                                  // | || [B.1] S1_SI     ||
    if ((omni_reg_table_macro_clarity() != (int)OMNI_REG_TABLE_CPI_CLEAR)                                            // | || [B.1] S1_TB1    ||
        || (omni_reg_table_audit_verdict(&t_nom) != (int)OMNI_REG_TABLE_STATUS_PROCEED)                              // | || [B.1] S1_TB2    ||
        || (omni_reg_table_execute(&t_nom, &tbl, &t_card) != (int)OMNI_REG_TABLE_STATUS_PROCEED)                     // | || [B.1] S1_TB3    ||
        || (t_card.config_source != (uint8_t)OMNI_REG_TABLE_SRC_DATA)                                                // | || [B.1] S1_TB4    ||
        || (t_card.baton_mask != (uint8_t)OMNI_REG_TABLE_CUMULATIVE_MASK)                                            // | || [B.1] S1_TB5    ||
        || (t_card.upstream_mask != (uint8_t)OMNI_REG_BANK_BATON_MASK)                                               // | || [B.1] S1_TB6    ||
        || (t_card.slots_verified != (uint8_t)OMNI_C_REG_EXP_SLOTS)                                                  // | || [B.1] S1_TB7    ||
        || (t_card.tokens_verified != (uint8_t)OMNI_C_REG_EXP_TOKENS)                                                // | || [B.1] S1_TB8    ||
        || (t_card.macro_cpi != (int16_t)OMNI_REG_TABLE_CPI_CLEAR)                                                   // | || [B.1] S1_TB9    ||
        || (t_card.micro_si != (int16_t)OMNI_REG_TABLE_STATUS_PROCEED)                                               // | || [B.1] S1_TBA    ||
        || (t_card.final_t4 != (int16_t)OMNI_REG_TABLE_STATUS_PROCEED)                                               // | || [B.1] S1_TBB    ||
        || (omni_reg_table_execute(                                                                                  // | || [B.1] S1_TBC1   ||
                (const omnicode_reg_table_cfg_t *)OMNI_NULL, &tbl, &t_card)                                          // | || [B.1] S1_TBC2   ||
            != (int)OMNI_REG_TABLE_STATUS_AWAIT)                                                                     // | || [B.1] S1_TBC3   ||
        || (t_card.baton_mask != (uint8_t)OMNI_REG_TABLE_CUMULATIVE_MASK)                                            // | || [B.1] S1_TBD    ||
        || (t_card.slots_verified != (uint8_t)OMNI_C_REG_EXP_SLOTS)                                                  // | || [B.1] S1_TBE    ||
        || (t_card.tokens_verified != (uint8_t)OMNI_C_REG_EXP_TOKENS)) {                                             // | || [B.1] S1_TBF    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.1] S1_RTB    ||
    }                                                                                                                // | || [B.1] S1_ETB    ||
    for (si = 0U; si < (size_t)OMNI_REG_SLOTS_TOTAL; ++si) {                                                         // | || [B.1] S1_SLP    ||
      const omnicode_reg_spec_t *e = &tbl.entries[si];                                                               // | || [B.1] S1_SE     ||
      if ((omni_reg_lookup_by_index(&tbl, e->index) != e)                                                            // | || [B.1] S1_SL1    ||
          || (omni_reg_lookup_by_token(&tbl, e->name, (size_t)e->name_len) != e)                                     // | || [B.1] S1_SL2    ||
          || (omni_reg_lookup_by_token(&tbl, e->alias, (size_t)e->alias_len) != e)) {                                // | || [B.1] S1_SL3    ||
        return OMNI_CREG_ROLLBACK;                                                                                   // | || [B.1] S1_RSL    ||
      }                                                                                                              // | || [B.1] S1_ESL    ||
    }                                                                                                                // | || [B.1] S1_ELPS   ||
  }                                                                                                                  // | || [B.1] S1_TB_C   ||
  {                                                                                                                  // | || [B.1] S1_HB_O   ||
    const omnicode_registers_cfg_t h_nom = OMNI_REGISTERS_DEFAULT_CFG;                                               // | || [B.1] S1_HNM    ||
    omnicode_registers_cfg_t h_out = OMNI_REGISTERS_DEFAULT_CFG;                                                     // | || [B.1] S1_HOC    ||
    omnicode_registers_hub_source_t h_src = OMNI_REG_SRC_FALLBACK;                                                   // | || [B.1] S1_HSR    ||
    omnicode_registers_flight_card_t h_crd;                                                                          // | || [B.1] S1_HCD    ||
    const uint8_t c_bnk = omni_registers_mask_leaf_count((uint32_t)OMNI_REG_MASK_BANK);                              // | || [B.1] S1_CBK    ||
    const uint8_t c_all = omni_registers_mask_leaf_count((uint32_t)OMNI_REG_MASK_ALL);                               // | || [B.1] S1_CAL    ||
    if ((omni_registers_macro_clarity() != OMNI_REG_CPI_CLEAR)                                                       // | || [B.1] S1_HB1    ||
        || (omni_registers_hub_audit_verdict(&h_nom) != OMNI_REG_HUB_PROCEED)                                        // | || [B.1] S1_HB2    ||
        || (omni_registers_execute(&h_nom, &h_out, &h_src, &h_crd) != OMNI_REG_HUB_PROCEED)                          // | || [B.1] S1_HB3    ||
        || (h_src != OMNI_REG_SRC_DATA) || (h_crd.commit_ok != 1U)                                                   // | || [B.1] S1_HB4    ||
        || (h_crd.active_mask != (uint8_t)OMNI_REG_MASK_ALL)                                                         // | || [B.1] S1_HB5    ||
        || (h_crd.tip_mask != (uint8_t)OMNI_REG_BIT_TABLE)                                                           // | || [B.1] S1_HB6    ||
        || (h_crd.leaf_count != (uint8_t)OMNI_REG_LEAF_COUNT)                                                        // | || [B.1] S1_HB7    ||
        || (h_crd.coherent_states != (uint16_t)OMNI_REG_COHERENT_STATES)                                             // | || [B.1] S1_HB8    ||
        || (h_crd.baton_mask != (uint8_t)OMNI_REG_MASK_ALL)                                                          // | || [B.1] S1_HB9    ||
        || (h_crd.macro_cpi != (int8_t)OMNI_REG_CPI_CLEAR)                                                           // | || [B.1] S1_HBA    ||
        || (h_crd.micro_si != (int8_t)OMNI_REG_HUB_PROCEED)                                                          // | || [B.1] S1_HBB    ||
        || (h_crd.final_t4 != (int8_t)OMNI_REG_HUB_PROCEED)                                                          // | || [B.1] S1_HBC    ||
        || (omni_registers_active_leaf_count() != (uint8_t)OMNI_REG_LEAF_COUNT)                                      // | || [B.1] S1_HBD    ||
        || (omni_registers_mask_leaf_count((uint32_t)OMNI_REG_MASK_NONE) != 0U)                                      // | || [B.1] S1_HBE    ||
        || (omni_registers_mask_leaf_count((uint32_t)OMNI_REG_MASK_TYPES) != 1U)                                     // | || [B.1] S1_HBF    ||
        || (c_bnk != (uint8_t)OMNI_CREG_EXP_BANK_LEAVES)                                                             // | || [B.1] S1_HBG    ||
        || (c_all != (uint8_t)OMNI_REG_LEAF_COUNT)) {                                                                // | || [B.1] S1_HBH    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.1] S1_RHB    ||
    }                                                                                                                // | || [B.1] S1_EHB    ||
  }                                                                                                                  // | || [B.1] S1_HB_C   ||
  return OMNI_CREG_PROCEED;                                                                                        // ==| || [B.1] S1_OK     ||
}                                                                                                                    // | || [B.1] END_S1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Section 2 Never Fail - Adversarial Fault Inversion & Canaries | Z=0 NEVER_FAIL ]------------+ || [B.2] NEVER     ||
// || | DOC: WHAT - Inverts disarmed Z0_LOCK, void rev, stale rev, Null-Sink Dominance, dirty cap48, guest CSR & masks. | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero caller output mutation on fault and fail-closed HALT precedence over null sinks.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Feeds poisoned PODs, bad slots, dirty cap48 & incoherent 3-bit masks, checking canary preservation. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Section 2 Adversarial Fault-Inversion, Canary & Mask-Coherence Suite ]----------------------------- | || [B.2.1] FAULTS  ||
/** @brief Section 2: Prove adversarial inversion, Null-Sink Dominance, canaries & bad masks. */                     // | || [B.2] DOC_S2    ||
OMNI_NODISCARD static inline enum omnicode_c_reg_verdict                                                             // | || [B.2] FN_S2_T   ||
c_reg_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                          // | || [B.2] FN_S2     ||
  const omnicode_reg_types_cfg_t nom = omni_reg_types_fallback_cfg();                                                // | || [B.2] S2_NOM    ||
  omnicode_reg_types_cfg_t v_psn = nom;                                                                              // | || [B.2] S2_VPS    ||
  omnicode_reg_types_cfg_t z0_psn = nom;                                                                             // | || [B.2] S2_Z0P    ||
  omnicode_reg_types_cfg_t z_psn = nom;                                                                              // | || [B.2] S2_ZPS    ||
  omnicode_reg_types_cfg_t stl_c = nom;                                                                              // | || [B.2] S2_STL    ||
  omnicode_reg_types_cfg_t hi_c = nom;                                                                               // | || [B.2] S2_HIC    ||
  omnicode_reg_types_cfg_t bbl_c = nom;                                                                              // | || [B.2] S2_BBL    ||
  omnicode_reg_types_cfg_t nrw_c = nom;                                                                              // | || [B.2] S2_NRW    ||
  omnicode_reg_types_cfg_t cny_c = nom;                                                                              // | || [B.2] S2_CNY    ||
  omnicode_reg_types_source_t src = OMNI_REG_TYPES_SRC_DATA;                                                         // | || [B.2] S2_SRC    ||
  omnicode_reg_types_flight_card_t crd;                                                                              // | || [B.2] S2_CRD    ||
  uint8_t pl_out = (uint8_t)OMNI_REG_PLANE_COUNT;                                                                    // | || [B.2] S2_PLO    ||
  unsigned int mask = 0U;                                                                                            // | || [B.2] S2_MSK    ||
  unsigned int coh = 0U;                                                                                             // | || [B.2] S2_COH    ||
  v_psn.version_tag = OMNI_REG_TYPES_VOID_REV32;                                                                     // | || [B.2] S2_MK1    ||
  z0_psn.version_tag = 0UL;                                                                                          // | || [B.2] S2_MK1B   ||
  z_psn.mode_mask = OMNI_REG_TYPES_POISON_NO_Z0_LOCK;                                                                // | || [B.2] S2_MK2    ||
  stl_c.version_tag = OMNI_REG_TYPES_STALE_REV4;                                                                     // | || [B.2] S2_MK3    ||
  hi_c.mode_mask = OMNI_REG_TYPES_POISON_HIGH_MODE;                                                                  // | || [B.2] S2_MK4    ||
  bbl_c.subword_zero_upper = OMNI_REG_TYPES_BAD_BOOL_FLAG;                                                           // | || [B.2] S2_MK5    ||
  nrw_c.mode_mask = OMNI_REG_TYPES_NARROWED_MODE;                                                                    // | || [B.2] S2_MK6    ||
  cny_c.version_tag = OMNI_REG_TYPES_CANARY_TAG;                                                                     // | || [B.2] S2_MK7    ||
  for (mask = 0U; mask < (unsigned int)OMNI_CREG_MASK_SPACE; ++mask) {                                               // | || [B.2] S2_SW1    ||
    if (omni_registers_mask_is_coherent(mask)) {                                                                     // | || [B.2] S2_SW2    ||
      ++coh;                                                                                                         // | || [B.2] S2_SW3    ||
    }                                                                                                                // | || [B.2] S2_SW4    ||
  }                                                                                                                  // | || [B.2] S2_SW5    ||
  if ((coh != (unsigned int)OMNI_CREG_COHERENT_STATES)                                                               // | || [B.2] S2_MKC1   ||
      || omni_registers_mask_is_coherent((unsigned int)OMNI_CREG_BAD_MASK_BANK_ONLY)                                 // | || [B.2] S2_MKC2   ||
      || omni_registers_mask_is_coherent((unsigned int)OMNI_CREG_BAD_MASK_TABLE_ONLY)                                // | || [B.2] S2_MKC3   ||
      || omni_registers_mask_is_coherent((unsigned int)OMNI_CREG_BAD_MASK_NO_BANK)                                   // | || [B.2] S2_MKC4   ||
      || omni_registers_mask_is_coherent((unsigned int)OMNI_CREG_BAD_MASK_NO_TYPES)                                  // | || [B.2] S2_MKC5   ||
      || omni_registers_mask_is_coherent((unsigned int)OMNI_CREG_BAD_MASK_OOB)                                       // | || [B.2] S2_MKC6   ||
      || (omni_reg_orch_triad_gate((unsigned int)OMNI_CREG_BAD_MASK_NO_BANK) != -1)) {                               // | || [B.2] S2_MKC7   ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.2] S2_RMK    ||
  }                                                                                                                  // | || [B.2] S2_EMK    ||
  if ((omni_reg_types_execute(&stl_c, &cny_c, &src, &crd) != OMNI_REG_TYPES_ROLLBACK)                                // | || [B.2] S2_EX1    ||
      || (cny_c.version_tag != OMNI_REG_TYPES_CANARY_TAG) || (crd.commit_ok != 0U)                                   // | || [B.2] S2_EX2    ||
      || (omni_reg_types_execute(&hi_c, &cny_c, &src, &crd) != OMNI_REG_TYPES_ROLLBACK)                              // | || [B.2] S2_EX3    ||
      || (omni_reg_types_execute(&bbl_c, &cny_c, &src, &crd) != OMNI_REG_TYPES_ROLLBACK)                             // | || [B.2] S2_EX4    ||
      || (omni_reg_types_execute(&v_psn, &cny_c, &src, &crd) != OMNI_REG_TYPES_HALT)                                 // | || [B.2] S2_EX5    ||
      || (omni_reg_types_execute(&z_psn, &cny_c, &src, &crd) != OMNI_REG_TYPES_HALT)                                 // | || [B.2] S2_EX6    ||
      || (cny_c.version_tag != OMNI_REG_TYPES_CANARY_TAG) || (crd.baton_mask != 0U)                                  // | || [B.2] S2_EX7    ||
      || (omni_reg_types_execute(&z_psn, (omnicode_reg_types_cfg_t *)OMNI_NULL, &src, &crd)                          // | || [B.2] S2_DM1    ||
          != OMNI_REG_TYPES_HALT)                                                                                    // | || [B.2] S2_DM2    ||
      || (crd.commit_ok != 0U) || (crd.baton_mask != 0U)                                                             // | || [B.2] S2_DM2B   ||
      || (omni_reg_types_validate_cfg(&z0_psn) != OMNI_REG_TYPES_HALT)                                               // | || [B.2] S2_Z0V    ||
      || (omni_reg_types_audit_verdict(&z0_psn) != OMNI_REG_TYPES_HALT)                                              // | || [B.2] S2_Z0A    ||
      || (omni_reg_types_audit_verdict(&v_psn) != OMNI_REG_TYPES_HALT)                                               // | || [B.2] S2_VPA    ||
      || (omni_reg_types_audit_verdict((const omnicode_reg_types_cfg_t *)OMNI_NULL)                                  // | || [B.2] S2_NLA1   ||
          != OMNI_REG_TYPES_AWAIT)                                                                                   // | || [B.2] S2_NLA2   ||
      || (omni_reg_types_execute(&nom, (omnicode_reg_types_cfg_t *)OMNI_NULL, &src, &crd)                            // | || [B.2] S2_DM3    ||
          != OMNI_REG_TYPES_ROLLBACK)                                                                                // | || [B.2] S2_DM4    ||
      || (src != OMNI_REG_TYPES_SRC_DATA)                                                                            // | || [B.2] S2_DM5    ||
      || (omni_reg_types_execute(                                                                                    // | || [B.2] S2_AW1    ||
              (const omnicode_reg_types_cfg_t *)OMNI_NULL, &cny_c, &src, &crd)                                       // | || [B.2] S2_AW2    ||
          != OMNI_REG_TYPES_AWAIT)                                                                                   // | || [B.2] S2_AW3    ||
      || (omni_reg_types_execute(&nrw_c, &cny_c, &src, &crd) != OMNI_REG_TYPES_AWAIT)) {                             // | || [B.2] S2_AW4    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.2] S2_REX    ||
  }                                                                                                                  // | || [B.2] S2_EEX    ||
  if (omni_reg_index_is_valid(OMNI_REG_TYPES_OOB_POS14)                                                              // | || [B.2] S2_BD1    ||
      || omni_reg_index_is_valid(OMNI_REG_TYPES_OOB_NEG14)                                                           // | || [B.2] S2_BD2    ||
      || (omni_reg_canonical_slot(OMNI_REG_TYPES_OOB_NEG14) != OMNI_REG_SLOT_INVALID)                                // | || [B.2] S2_BD3    ||
      || (omni_reg_storage_offset(OMNI_REG_TYPES_OOB_NEG14) != (int16_t)OMNI_REG_OFFSET_INVALID)                     // | || [B.2] S2_BD4    ||
      || omni_reg_cap48_is_clean(OMNI_REG_TYPES_PROBE_CAP48_DIRTY)                                                   // | || [B.2] S2_BD5    ||
      || omni_reg_bus_ptr_is_clean(OMNI_REG_TYPES_PROBE_BUS_DIRTY)                                                   // | || [B.2] S2_BD5B   ||
      || omni_reg_bus_ptr_is_clean(OMNI_REG_SUBWORD_MASK64)                                                          // | || [B.2] S2_BD5C   ||
      || omni_reg_can_write_slot((int8_t)OMNI_REG_NONE, (uint8_t)OMNI_REG_PRIV_SUPERVISOR, true)                     // | || [B.2] S2_BD6    ||
      || omni_reg_can_write_slot((int8_t)OMNI_REG_THEM, (uint8_t)OMNI_REG_PRIV_GUEST, true)                          // | || [B.2] S2_BD7    ||
      || omni_reg_can_write_slot((int8_t)OMNI_REG_IT, OMNI_CREG_BAD_PRIV_MODE, false)                                // | || [B.2] S2_BD8    ||
      || omni_reg_pair128_is_valid((int8_t)OMNI_REG_NONE, (int8_t)OMNI_REG_THIS)                                     // | || [B.2] S2_BD9    ||
      || omni_reg_pair128_is_valid((int8_t)OMNI_REG_WHOSE, (int8_t)OMNI_REG_ANY)                                     // | || [B.2] S2_BDA    ||
      || omni_reg_pair128_is_valid((int8_t)OMNI_REG_IT, (int8_t)OMNI_REG_YOU)                                        // | || [B.2] S2_BDB    ||
      || (omni_reg_plane_as_id((uint8_t)OMNI_REG_PLANE_COUNT) != OMNI_NULL)                                          // | || [B.2] S2_BDC    ||
      || omni_parse_plane_id_bytes("bad_plane", (size_t)OMNI_CREG_BAD_PLANE_LEN, &pl_out)                            // | || [B.2] S2_BDD    ||
      || omni_parse_plane_id_bytes((const char *)OMNI_NULL, 0U, &pl_out)) {                                          // | || [B.2] S2_BDE    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.2] S2_RBD    ||
  }                                                                                                                  // | || [B.2] S2_EBD    ||
  {                                                                                                                  // | || [B.2] S2_BK_O   ||
    const omnicode_reg_bank_cfg_t b_nom = omni_reg_bank_fallback_cfg();                                              // | || [B.2] S2_BNM    ||
    omnicode_reg_bank_cfg_t bv_psn = b_nom;                                                                          // | || [B.2] S2_BVP    ||
    omnicode_reg_bank_cfg_t bz_psn = b_nom;                                                                          // | || [B.2] S2_BZP    ||
    omnicode_reg_bank_cfg_t b_stl = b_nom;                                                                           // | || [B.2] S2_BST    ||
    omnicode_reg_bank_cfg_t b_nrw = b_nom;                                                                           // | || [B.2] S2_BNW    ||
    omnicode_reg_bank_cfg_t b_cny = b_nom;                                                                           // | || [B.2] S2_BCN    ||
    omnicode_reg_bank_source_t b_src = OMNI_REG_BANK_SRC_DATA;                                                       // | || [B.2] S2_BSR    ||
    omnicode_reg_bank_flight_card_t b_crd;                                                                           // | || [B.2] S2_BCD    ||
    omnicode_regbank_t bank;                                                                                         // | || [B.2] S2_BNK    ||
    omnicode_dual_rail32_t bad_dr;                                                                                   // | || [B.2] S2_BDR    ||
    uint64_t val = (uint64_t)0U;                                                                                     // | || [B.2] S2_VAL    ||
    bv_psn.version_tag = OMNI_REG_BANK_VOID_REV32;                                                                   // | || [B.2] S2_BM1    ||
    bz_psn.mode_mask = OMNI_REG_BANK_POISON_NO_Z0_LOCK;                                                              // | || [B.2] S2_BM2    ||
    b_stl.version_tag = OMNI_REG_BANK_STALE_REV4;                                                                    // | || [B.2] S2_BM3    ||
    b_nrw.mode_mask = OMNI_REG_BANK_NARROWED_MODE;                                                                   // | || [B.2] S2_BM4    ||
    b_cny.version_tag = OMNI_REG_BANK_CANARY_TAG;                                                                    // | || [B.2] S2_BM5    ||
    bad_dr.pos = OMNI_REG_BANK_PROBE_DR32_POS;                                                                       // | || [B.2] S2_DRP    ||
    bad_dr.neg = OMNI_REG_BANK_PROBE_DR32_DIRTY;                                                                     // | || [B.2] S2_DRN    ||
    omni_regbank_init(&bank);                                                                                        // | || [B.2] S2_INI    ||
    if ((omni_reg_bank_execute(&b_stl, &b_cny, &b_src, &b_crd) != OMNI_REG_BANK_ROLLBACK)                            // | || [B.2] S2_BX1    ||
        || (b_cny.version_tag != OMNI_REG_BANK_CANARY_TAG) || (b_crd.commit_ok != 0U)                                // | || [B.2] S2_BX2    ||
        || (b_crd.baton_mask != 0U)                                                                                  // | || [B.2] S2_BX3    ||
        || (omni_reg_bank_execute(&bv_psn, &b_cny, &b_src, &b_crd) != OMNI_REG_BANK_HALT)                            // | || [B.2] S2_BX4    ||
        || (omni_reg_bank_execute(&bz_psn, &b_cny, &b_src, &b_crd) != OMNI_REG_BANK_HALT)                            // | || [B.2] S2_BX5    ||
        || (b_cny.version_tag != OMNI_REG_BANK_CANARY_TAG)                                                           // | || [B.2] S2_BX6    ||
        || (omni_reg_bank_execute(&bz_psn, (omnicode_reg_bank_cfg_t *)OMNI_NULL, &b_src, &b_crd)                     // | || [B.2] S2_BD1    ||
            != OMNI_REG_BANK_HALT)                                                                                   // | || [B.2] S2_BD2    ||
        || (b_crd.commit_ok != 0U) || (b_crd.baton_mask != 0U)                                                       // | || [B.2] S2_BD2B   ||
        || (omni_reg_bank_audit_verdict((const omnicode_reg_bank_cfg_t *)OMNI_NULL)                                  // | || [B.2] S2_BAV1   ||
            != OMNI_REG_BANK_AWAIT)                                                                                  // | || [B.2] S2_BAV2   ||
        || (omni_reg_bank_audit_verdict(&bv_psn) != OMNI_REG_BANK_HALT)                                              // | || [B.2] S2_BAV3   ||
        || (omni_reg_bank_execute(&b_nom, (omnicode_reg_bank_cfg_t *)OMNI_NULL, &b_src, &b_crd)                      // | || [B.2] S2_BD3    ||
            != OMNI_REG_BANK_ROLLBACK)                                                                               // | || [B.2] S2_BD4    ||
        || (omni_reg_bank_execute(                                                                                   // | || [B.2] S2_BA1    ||
                (const omnicode_reg_bank_cfg_t *)OMNI_NULL, &b_cny, &b_src, &b_crd)                                  // | || [B.2] S2_BA2    ||
            != OMNI_REG_BANK_AWAIT)                                                                                  // | || [B.2] S2_BA3    ||
        || (omni_reg_bank_execute(&b_nrw, &b_cny, &b_src, &b_crd) != OMNI_REG_BANK_AWAIT)) {                         // | || [B.2] S2_BA4    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.2] S2_RBX    ||
    }                                                                                                                // | || [B.2] S2_EBX    ||
    if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_US, OMNI_REG_BANK_PROBE_EXT_VAL)                                 // | || [B.2] S2_BP1    ||
        || (omni_regbank_write_checked(                                                                              // | || [B.2] S2_BP2A   ||
                &bank, (int8_t)OMNI_REG_US, OMNI_REG_BANK_PROBE_IT_VAL,                                              // | || [B.2] S2_BP2B   ||
                (uint8_t)OMNI_REG_PRIV_GUEST, &b_nom) != OMNI_REG_BANK_ROLLBACK)                                     // | || [B.2] S2_BP2C   ||
        || !omni_regbank_read(&bank, (int8_t)OMNI_REG_US, &val)                                                      // | || [B.2] S2_BP3A   ||
        || (val != OMNI_REG_BANK_PROBE_EXT_VAL)                                                                      // | || [B.2] S2_BP3B   ||
        || (omni_regbank_write_checked(                                                                              // | || [B.2] S2_BP4A   ||
                &bank, (int8_t)OMNI_REG_WHOSE, OMNI_REG_TYPES_PROBE_CAP48_DIRTY,                                     // | || [B.2] S2_BP4B   ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &b_nom) != OMNI_REG_BANK_ROLLBACK)                                // | || [B.2] S2_BP4C   ||
        || (omni_regbank_write_checked(                                                                              // | || [B.2] S2_BP5A   ||
                &bank, (int8_t)OMNI_REG_THEM, OMNI_REG_TYPES_PROBE_BUS_DIRTY,                                        // | || [B.2] S2_BP5B   ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &b_nom) != OMNI_REG_BANK_ROLLBACK)                                // | || [B.2] S2_BP5C   ||
        || (omni_regbank_write_checked(                                                                              // | || [B.2] S2_BP6A   ||
                &bank, (int8_t)OMNI_REG_THEM, OMNI_REG_SUBWORD_MASK64,                                               // | || [B.2] S2_BP6B   ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &b_nom) != OMNI_REG_BANK_ROLLBACK)                                // | || [B.2] S2_BP6C   ||
        || (omni_regbank_write_checked(                                                                              // | || [B.2] S2_BP7A   ||
                &bank, (int8_t)OMNI_REG_THEM, OMNI_REG_TYPES_PROBE_BUS_CLEAN,                                        // | || [B.2] S2_BP7B   ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &b_nom) != OMNI_REG_BANK_PROCEED)                                 // | || [B.2] S2_BP7C   ||
        || (omni_regbank_write_pair128(                                                                              // | || [B.2] S2_BP8A   ||
                &bank, (int8_t)OMNI_REG_THEM, (int8_t)OMNI_REG_WHOSE,                                                // | || [B.2] S2_BP8B   ||
                (uint64_t)0U, OMNI_REG_TYPES_PROBE_CAP48_DIRTY,                                                      // | || [B.2] S2_BP8C   ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &b_nom) != OMNI_REG_BANK_ROLLBACK)                                // | || [B.2] S2_BP8D   ||
        || !omni_regbank_read(&bank, (int8_t)OMNI_REG_THEM, &val)                                                    // | || [B.2] S2_BP9A   ||
        || (val != OMNI_REG_TYPES_PROBE_BUS_CLEAN)                                                                   // | || [B.2] S2_BP9B   ||
        || (omni_regbank_write_dual_rail32(                                                                          // | || [B.2] S2_BPA1   ||
                &bank, (int8_t)OMNI_REG_IT, bad_dr, true, (uint8_t)OMNI_REG_PRIV_GUEST, &b_nom)                      // | || [B.2] S2_BPA2   ||
            != OMNI_REG_BANK_ROLLBACK)) {                                                                            // | || [B.2] S2_BPA3   ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.2] S2_RBP    ||
    }                                                                                                                // | || [B.2] S2_EBP    ||
  }                                                                                                                  // | || [B.2] S2_BK_C   ||
  {                                                                                                                  // | || [B.2] S2_TB_O   ||
    const omnicode_reg_table_cfg_t t_nom = omni_reg_table_fallback_cfg();                                            // | || [B.2] S2_TNM    ||
    omnicode_reg_table_cfg_t tv_psn = t_nom;                                                                         // | || [B.2] S2_TVP    ||
    omnicode_reg_table_cfg_t tz_psn = t_nom;                                                                         // | || [B.2] S2_TZP    ||
    omnicode_reg_table_cfg_t t_bad = t_nom;                                                                          // | || [B.2] S2_TBD    ||
    omnicode_reg_table_cfg_t t_nrw = t_nom;                                                                          // | || [B.2] S2_TNW    ||
    omnicode_reg_table_flight_card_t t_crd;                                                                          // | || [B.2] S2_TCD    ||
    omnicode_reg_table_t t_tbl;                                                                                      // | || [B.2] S2_TBL    ||
    size_t ti = 0U;                                                                                                  // | || [B.2] S2_TI     ||
    tv_psn.version_tag = OMNI_REG_TABLE_VOID_REV32;                                                                  // | || [B.2] S2_TM1    ||
    tz_psn.mode_mask = OMNI_REG_TABLE_PROBE_DISARM_MODE;                                                             // | || [B.2] S2_TM2    ||
    t_bad.version_tag = OMNI_REG_TABLE_PROBE_BAD_REV;                                                                // | || [B.2] S2_TM3    ||
    t_nrw.mode_mask = OMNI_REG_TABLE_PROBE_PARTIAL_MODE;                                                             // | || [B.2] S2_TM4    ||
    omni_reg_table_zero(&t_tbl);                                                                                     // | || [B.2] S2_TZR    ||
    t_tbl.slots_total = OMNI_REG_TABLE_CANARY_STATUS;                                                                // | || [B.2] S2_TCN    ||
    if ((omni_reg_table_execute(&t_bad, &t_tbl, &t_crd) != (int)OMNI_REG_TABLE_STATUS_ROLLBACK)                      // | || [B.2] S2_TX1    ||
        || (t_tbl.slots_total != OMNI_REG_TABLE_CANARY_STATUS) || (t_crd.baton_mask != 0U)                           // | || [B.2] S2_TX2    ||
        || (omni_reg_table_execute(&tv_psn, &t_tbl, &t_crd) != (int)OMNI_REG_TABLE_STATUS_HALT)                      // | || [B.2] S2_TX3    ||
        || (t_tbl.slots_total != OMNI_REG_TABLE_CANARY_STATUS) || (t_crd.baton_mask != 0U)                           // | || [B.2] S2_TX4    ||
        || (omni_reg_table_execute(&tz_psn, &t_tbl, &t_crd) != (int)OMNI_REG_TABLE_STATUS_HALT)                      // | || [B.2] S2_TX5    ||
        || (t_tbl.slots_total != OMNI_REG_TABLE_CANARY_STATUS)                                                       // | || [B.2] S2_TX6    ||
        || (omni_reg_table_execute(&tz_psn, (omnicode_reg_table_t *)OMNI_NULL, &t_crd)                               // | || [B.2] S2_TD1    ||
            != (int)OMNI_REG_TABLE_STATUS_HALT)                                                                      // | || [B.2] S2_TD2    ||
        || (t_crd.baton_mask != 0U)                                                                                  // | || [B.2] S2_TD3    ||
        || (omni_reg_table_execute(&t_nom, (omnicode_reg_table_t *)OMNI_NULL, &t_crd)                                // | || [B.2] S2_TD4    ||
            != (int)OMNI_REG_TABLE_STATUS_ROLLBACK)                                                                  // | || [B.2] S2_TD5    ||
        || (omni_reg_table_flight_card(&tz_psn, (omnicode_reg_table_flight_card_t *)OMNI_NULL)                       // | || [B.2] S2_TF1    ||
            != (int)OMNI_REG_TABLE_STATUS_HALT)                                                                      // | || [B.2] S2_TF2    ||
        || (omni_reg_table_flight_card(&t_nom, (omnicode_reg_table_flight_card_t *)OMNI_NULL)                        // | || [B.2] S2_TF3    ||
            != (int)OMNI_REG_TABLE_STATUS_ROLLBACK)                                                                  // | || [B.2] S2_TF4    ||
        || (omni_reg_table_execute(&t_nrw, &t_tbl, &t_crd) != (int)OMNI_REG_TABLE_STATUS_AWAIT)                      // | || [B.2] S2_TA1    ||
        || (t_crd.baton_mask != (uint8_t)OMNI_REG_TABLE_CUMULATIVE_MASK)) {                                          // | || [B.2] S2_TA2    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.2] S2_RTX    ||
    }                                                                                                                // | || [B.2] S2_ETX    ||
    omni_reg_table_canonical(&t_tbl);                                                                                // | || [B.2] S2_TC1    ||
    t_tbl.entries[1].name_len = OMNI_REG_TABLE_PROBE_OOB_LEN;                                                        // | || [B.2] S2_TOB    ||
    if (omni_reg_table_is_valid(&t_tbl)                                                                              // | || [B.2] S2_TO1    ||
        || (omni_reg_lookup_by_token(&t_tbl, "this", (size_t)OMNI_REG_TABLE_PROBE_THEM_LEN)                          // | || [B.2] S2_TO2    ||
            != OMNI_NULL)) {                                                                                         // | || [B.2] S2_TO3    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.2] S2_RTO    ||
    }                                                                                                                // | || [B.2] S2_ETO    ||
    omni_reg_table_canonical(&t_tbl);                                                                                // | || [B.2] S2_TC2    ||
    for (ti = 0U; ti < (size_t)OMNI_REG_TRIBBLE_LEN; ++ti) {                                                         // | || [B.2] S2_TLP    ||
      t_tbl.entries[1].tribble[ti] = '0';                                                                            // | || [B.2] S2_T0P    ||
      t_tbl.entries[OMNI_REG_TABLE_PROBE_SLOT_NEG1].tribble[ti] = '0';                                               // | || [B.2] S2_T0N    ||
    }                                                                                                                // | || [B.2] S2_ETL    ||
    if (omni_reg_table_is_valid(&t_tbl)) {                                                                           // | || [B.2] S2_TD0    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.2] S2_RTD    ||
    }                                                                                                                // | || [B.2] S2_ETD    ||
    {                                                                                                                // | || [B.2] S2_TRN_O  ||
      omnicode_reg_spec_t ov_spec;                                                                                   // | || [B.2] S2_OVS    ||
      omni_set_reg_entry(                                                                                            // | || [B.2] S2_OV1    ||
          &ov_spec, (int8_t)OMNI_REG_IT, "0++", OMNI_CREG_LONG_STR, OMNI_CREG_LONG_STR,                              // | || [B.2] S2_OV2    ||
          OMNI_CREG_LONG_STR, (uint8_t)OMNI_PLANE_EXEC_POSITIVE, OMNI_CREG_LONG_STR,                                 // | || [B.2] S2_OV3    ||
          omni_reg_storage_offset((int8_t)OMNI_REG_IT), OMNI_CREG_LONG_STR,                                          // | || [B.2] S2_OV4    ||
          OMNI_CREG_LONG_STR, OMNI_CREG_LONG_STR);                                                                   // | || [B.2] S2_OV5    ||
      if (!omni_reg_spec_lengths_ok_(&ov_spec)                                                                       // | || [B.2] S2_OVC1   ||
          || (omni_reg_table_audit_verdict((const omnicode_reg_table_cfg_t *)OMNI_NULL)                              // | || [B.2] S2_TAV1   ||
              != (int)OMNI_REG_TABLE_STATUS_AWAIT)                                                                   // | || [B.2] S2_TAV2   ||
          || (omni_reg_table_audit_verdict(&tv_psn) != (int)OMNI_REG_TABLE_STATUS_HALT)) {                           // | || [B.2] S2_TAV3   ||
        return OMNI_CREG_ROLLBACK;                                                                                   // | || [B.2] S2_ROVS   ||
      }                                                                                                              // | || [B.2] S2_EOVS   ||
    }                                                                                                                // | || [B.2] S2_TRN_C  ||
  }                                                                                                                  // | || [B.2] S2_TB_C   ||
  {                                                                                                                  // | || [B.2] S2_HB_O   ||
    const omnicode_registers_cfg_t h_nom = OMNI_REGISTERS_DEFAULT_CFG;                                               // | || [B.2] S2_HNM    ||
    omnicode_registers_cfg_t h_void = h_nom;                                                                         // | || [B.2] S2_HVD    ||
    omnicode_registers_cfg_t h_pois = h_nom;                                                                         // | || [B.2] S2_HPS    ||
    omnicode_registers_cfg_t h_stl = h_nom;                                                                          // | || [B.2] S2_HST    ||
    omnicode_registers_cfg_t h_badm = h_nom;                                                                         // | || [B.2] S2_HBM    ||
    omnicode_registers_cfg_t h_badf = h_nom;                                                                         // | || [B.2] S2_HBF    ||
    omnicode_registers_cfg_t h_part = h_nom;                                                                         // | || [B.2] S2_HPT    ||
    omnicode_registers_cfg_t h_cny = h_nom;                                                                          // | || [B.2] S2_HCN    ||
    omnicode_registers_hub_source_t h_src = OMNI_REG_SRC_DATA;                                                       // | || [B.2] S2_HSR    ||
    omnicode_registers_flight_card_t h_crd;                                                                          // | || [B.2] S2_HCD    ||
    h_void.interface_rev = (uint16_t)OMNI_REG_VOID_REV;                                                              // | || [B.2] S2_HM1    ||
    h_pois.interface_rev = OMNI_REG_POISON_REV;                                                                      // | || [B.2] S2_HM2    ||
    h_stl.interface_rev = (uint16_t)OMNI_REG_STALE_REV_LO;                                                           // | || [B.2] S2_HM3    ||
    h_badm.def_mask = (uint8_t)OMNI_REG_BAD_MASK_NO_BNK;                                                             // | || [B.2] S2_HM4    ||
    h_badf.stage_explicit = (uint8_t)OMNI_REG_BAD_FLAG;                                                              // | || [B.2] S2_HM5    ||
    h_part.def_mask = (uint8_t)OMNI_REG_UPSTREAM_LEAVES_MASK;                                                        // | || [B.2] S2_HM6    ||
    h_part.require_all = (uint8_t)OMNI_REG_FLAG_OFF;                                                                 // | || [B.2] S2_HM7    ||
    h_cny.interface_rev = (uint16_t)OMNI_REG_STALE_REV_HI;                                                           // | || [B.2] S2_HM8    ||
    if ((omni_registers_execute(&h_stl, &h_cny, &h_src, &h_crd) != OMNI_REG_HUB_ROLLBACK)                            // | || [B.2] S2_HX1    ||
        || (h_cny.interface_rev != (uint16_t)OMNI_REG_STALE_REV_HI) || (h_crd.commit_ok != 0U)                       // | || [B.2] S2_HX2    ||
        || (h_crd.baton_mask != 0U)                                                                                  // | || [B.2] S2_HX3    ||
        || (omni_registers_execute(&h_badm, &h_cny, &h_src, &h_crd) != OMNI_REG_HUB_ROLLBACK)                        // | || [B.2] S2_HX4    ||
        || (omni_registers_execute(&h_badf, &h_cny, &h_src, &h_crd) != OMNI_REG_HUB_ROLLBACK)                        // | || [B.2] S2_HX5    ||
        || (omni_registers_execute(&h_void, &h_cny, &h_src, &h_crd) != OMNI_REG_HUB_HALT)                            // | || [B.2] S2_HX6    ||
        || (omni_registers_execute(&h_pois, &h_cny, &h_src, &h_crd) != OMNI_REG_HUB_HALT)                            // | || [B.2] S2_HX7    ||
        || (h_cny.interface_rev != (uint16_t)OMNI_REG_STALE_REV_HI) || (h_crd.baton_mask != 0U)                      // | || [B.2] S2_HX8    ||
        || (omni_registers_flight_card(&h_void, (omnicode_registers_flight_card_t *)OMNI_NULL)                       // | || [B.2] S2_HF1    ||
            != OMNI_REG_HUB_HALT)                                                                                    // | || [B.2] S2_HF2    ||
        || (omni_registers_flight_card(&h_nom, (omnicode_registers_flight_card_t *)OMNI_NULL)                        // | || [B.2] S2_HF3    ||
            != OMNI_REG_HUB_ROLLBACK)                                                                                // | || [B.2] S2_HF4    ||
        || (omni_registers_execute(&h_void, (omnicode_registers_cfg_t *)OMNI_NULL, &h_src, &h_crd)                   // | || [B.2] S2_HD1    ||
            != OMNI_REG_HUB_HALT)                                                                                    // | || [B.2] S2_HD2    ||
        || (h_crd.commit_ok != 0U) || (h_crd.baton_mask != 0U)                                                       // | || [B.2] S2_HD3    ||
        || (h_crd.final_t4 != (int8_t)OMNI_REG_HUB_HALT)                                                             // | || [B.2] S2_HD4    ||
        || (omni_registers_resolve_cfg(&h_void, (omnicode_registers_cfg_t *)OMNI_NULL, &h_src)                       // | || [B.2] S2_HRS1   ||
            != OMNI_REG_HUB_HALT)                                                                                    // | || [B.2] S2_HRS2   ||
        || (omni_registers_hub_audit_verdict((const omnicode_registers_cfg_t *)OMNI_NULL)                            // | || [B.2] S2_HAV1   ||
            != OMNI_REG_HUB_AWAIT)                                                                                   // | || [B.2] S2_HAV2   ||
        || (omni_registers_hub_audit_verdict(&h_void) != OMNI_REG_HUB_HALT)                                          // | || [B.2] S2_HAV3   ||
        || (omni_registers_execute(&h_nom, (omnicode_registers_cfg_t *)OMNI_NULL, &h_src, &h_crd)                    // | || [B.2] S2_HD5    ||
            != OMNI_REG_HUB_ROLLBACK)                                                                                // | || [B.2] S2_HD6    ||
        || (h_src != OMNI_REG_SRC_DATA)                                                                              // | || [B.2] S2_HD7    ||
        || (omni_registers_execute(                                                                                  // | || [B.2] S2_HA1    ||
                (const omnicode_registers_cfg_t *)OMNI_NULL, &h_cny, &h_src, &h_crd)                                 // | || [B.2] S2_HA2    ||
            != OMNI_REG_HUB_AWAIT)                                                                                   // | || [B.2] S2_HA3    ||
        || (h_crd.commit_ok != 1U) || (h_crd.baton_mask != (uint8_t)OMNI_REG_MASK_ALL)                               // | || [B.2] S2_HA4    ||
        || (omni_registers_execute(&h_part, &h_cny, &h_src, &h_crd) != OMNI_REG_HUB_AWAIT)) {                        // | || [B.2] S2_HA5    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.2] S2_RHX    ||
    }                                                                                                                // | || [B.2] S2_EHX    ||
  }                                                                                                                  // | || [B.2] S2_HB_C   ||
  return OMNI_CREG_PROCEED;                                                                                        // ==| || [B.2] S2_OK     ||
}                                                                                                                    // | || [B.2] END_S2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Section 3 Invariants - Tribble Pairs, Plane Round-Trip & Sub-Words | Z=0 INVAR ]--------------+ || [B.3] INVAR     ||
// || | DOC: WHAT - Verifies 13 tribble negation pairs, 4 plane ID round-trips, 4..128b lanes & Zero-Upper/Merge writes.| || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures balanced symmetry, nospec plane strings & sub-word write masks hold bit-for-bit cleanly.    | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Sweeps OMNI_CREG_POS/NEG_TRIBBLES, all 4 planes, 6 width rungs & Zero-Upper/Merge canary guards.    | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Section 3 Algebraic Tribble, Plane Codec & Sub-Word Lane Invariants Suite ]------------------------ | || [B.3.1] ALGEBRA ||
/** @brief Section 3: Prove 13 tribble pairs, 4 plane round-trips, 4..128b lanes & sub-words. */                     // | || [B.3] DOC_S3    ||
OMNI_NODISCARD static inline enum omnicode_c_reg_verdict                                                             // | || [B.3] FN_S3_T   ||
c_reg_sec3_invariants(void) OMNI_NOEXCEPT {                                                                          // | || [B.3] FN_S3     ||
  size_t i = 0U;                                                                                                     // | || [B.3] S3_I      ||
  uint8_t pl = 0U;                                                                                                   // | || [B.3] S3_PL     ||
  uint8_t parsed = (uint8_t)OMNI_REG_PLANE_COUNT;                                                                    // | || [B.3] S3_PRS    ||
  char flip[OMNI_REG_TRIBBLE_BUF_BYTES];                                                                             // | || [B.3] S3_FLP    ||
  char back[OMNI_REG_TRIBBLE_BUF_BYTES];                                                                             // | || [B.3] S3_BCK    ||
  uint64_t zup4 = 0ULL;                                                                                              // | || [B.3] S3_Z4     ||
  uint64_t mrg4 = 0ULL;                                                                                              // | || [B.3] S3_M4     ||
  uint64_t zup16 = 0ULL;                                                                                             // | || [B.3] S3_Z16    ||
  uint64_t mrg32 = 0ULL;                                                                                             // | || [B.3] S3_M32    ||
  uint64_t full64 = 0ULL;                                                                                            // | || [B.3] S3_F64    ||
  uint64_t cny64 = OMNI_REG_TYPES_CANARY_U64;                                                                        // | || [B.3] S3_CNY    ||
  for (i = 0U; i < (size_t)OMNI_CREG_TRIBBLE_PAIRS; ++i) {                                                           // | || [B.3] S3_TLP    ||
    omni_tribble_negate(OMNI_CREG_POS_TRIBBLES[i], flip);                                                            // | || [B.3] S3_TN1    ||
    omni_tribble_negate(flip, back);                                                                                 // | || [B.3] S3_TN2    ||
    if (!omni_span_bytes_eq(flip, OMNI_CREG_NEG_TRIBBLES[i], (size_t)OMNI_REG_TRIBBLE_LEN)                           // | || [B.3] S3_TC1    ||
        || !omni_span_bytes_eq(back, OMNI_CREG_POS_TRIBBLES[i], (size_t)OMNI_REG_TRIBBLE_LEN)) {                     // | || [B.3] S3_TC2    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.3] S3_RTB    ||
    }                                                                                                                // | || [B.3] S3_ETC    ||
  }                                                                                                                  // | || [B.3] S3_ETLP   ||
  {                                                                                                                  // | || [B.3] S3_CC_OP  ||
    uint16_t seen_callee = (uint16_t)0U;                                                                             // | || [B.3] S3_CC_CL  ||
    uint16_t seen_caller = (uint16_t)0U;                                                                             // | || [B.3] S3_CC_CR  ||
    int8_t idx_c = (int8_t)1;                                                                                        // | || [B.3] S3_CC_IX  ||
    for (idx_c = (int8_t)1; idx_c <= (int8_t)OMNI_REG_ADDR_MAX; ++idx_c) {                                           // | || [B.3] S3_CC_LP  ||
      const uint16_t bit = omni_reg_exec_bit(idx_c);                                                                 // | || [B.3] S3_CC_BT  ||
      const bool is_cl = omni_reg_is_callee_saved(idx_c);                                                            // | || [B.3] S3_CC_IL  ||
      const bool is_cr = omni_reg_is_caller_saved(idx_c);                                                            // | || [B.3] S3_CC_IR  ||
      if ((bit == (uint16_t)0U) || (is_cl == is_cr)) { return OMNI_CREG_ROLLBACK; }                                  // | || [B.3] S3_CC_CK  ||
      if (is_cl) { seen_callee = (uint16_t)(seen_callee | bit); }                                                    // | || [B.3] S3_CC_AL  ||
      if (is_cr) { seen_caller = (uint16_t)(seen_caller | bit); }                                                    // | || [B.3] S3_CC_AR  ||
    }                                                                                                                // | || [B.3] S3_CC_EL  ||
    if ((seen_callee != (uint16_t)OMNI_REG_CALLEE_SAVED_MASK)                                                        // | || [B.3] S3_CC_V1  ||
        || (seen_caller != (uint16_t)OMNI_REG_CALLER_SAVED_MASK)                                                     // | || [B.3] S3_CC_V2  ||
        || ((seen_callee | seen_caller) != (uint16_t)OMNI_REG_EXEC_MASK_ALL)                                         // | || [B.3] S3_CC_V3  ||
        || omni_reg_is_callee_saved((int8_t)OMNI_REG_NONE)                                                           // | || [B.3] S3_CC_V4  ||
        || omni_reg_is_caller_saved((int8_t)OMNI_REG_NONE)                                                           // | || [B.3] S3_CC_V5  ||
        || omni_reg_is_callee_saved((int8_t)OMNI_REG_THAT)                                                           // | || [B.3] S3_CC_V6  ||
        || omni_reg_is_caller_saved((int8_t)OMNI_REG_TYPES_OOB_POS14)) {                                             // | || [B.3] S3_CC_V7  ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.3] S3_CC_RF  ||
    }                                                                                                                // | || [B.3] S3_CC_EF  ||
  }                                                                                                                  // | || [B.3] S3_CC_EN  ||
  for (pl = 0U; pl < (uint8_t)OMNI_REG_PLANE_COUNT; ++pl) {                                                          // | || [B.3] S3_PLP    ||
    const char *id = omni_reg_plane_as_id(pl);                                                                       // | || [B.3] S3_PID    ||
    size_t len = 0U;                                                                                                 // | || [B.3] S3_PLN    ||
    if (id == OMNI_NULL) {                                                                                           // | || [B.3] S3_PNL    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.3] S3_RPN    ||
    }                                                                                                                // | || [B.3] S3_EPN    ||
    len = omni_cstr_len(id);                                                                                         // | || [B.3] S3_W1     ||
    if (!omni_parse_plane_id_bytes(id, len, &parsed) || (parsed != pl)) {                                            // | || [B.3] S3_PRC    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.3] S3_RPR    ||
    }                                                                                                                // | || [B.3] S3_EPR    ||
  }                                                                                                                  // | || [B.3] S3_EPLP   ||
  if (!omni_parse_plane_id_bytes("  exec_positive ", (size_t)OMNI_CREG_PADDED_EXEC_LEN, &parsed)                     // | || [B.3] S3_PAD1   ||
      || (parsed != (uint8_t)OMNI_PLANE_EXEC_POSITIVE)) {                                                            // | || [B.3] S3_PAD2   ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.3] S3_RPAD   ||
  }                                                                                                                  // | || [B.3] S3_EPAD   ||
  {                                                                                                                  // | || [B.3] S3_LNB_O  ||
    const uint16_t b4 = (uint16_t)OMNI_DUAL_RAIL2_BITS;                                                              // | || [B.3] S3_B4     ||
    const uint16_t b8 = (uint16_t)OMNI_DUAL_RAIL4_BITS;                                                              // | || [B.3] S3_B8     ||
    const uint16_t b16 = (uint16_t)OMNI_DUAL_RAIL8_BITS;                                                             // | || [B.3] S3_B16    ||
    const uint16_t b32 = (uint16_t)OMNI_DUAL_RAIL16_BITS;                                                            // | || [B.3] S3_B32    ||
    const uint16_t b64 = (uint16_t)OMNI_REG_WORD_BITS;                                                               // | || [B.3] S3_B64    ||
    const uint16_t b128 = (uint16_t)OMNI_REG_PAIR128_BITS;                                                           // | || [B.3] S3_B128   ||
    const uint16_t b6 = OMNI_REG_TYPES_BAD_LANE_BITS6;                                                               // | || [B.3] S3_B6     ||
    if ((omni_reg_classify_lane_bits(b4, true) != OMNI_REG_TYPES_PROCEED)                                            // | || [B.3] S3_LN1    ||
        || (omni_reg_classify_lane_bits(b4, false) != OMNI_REG_TYPES_AWAIT)                                          // | || [B.3] S3_LN2    ||
        || (omni_reg_classify_lane_bits(b8, false) != OMNI_REG_TYPES_AWAIT)                                          // | || [B.3] S3_LN3    ||
        || (omni_reg_classify_lane_bits(b16, true) != OMNI_REG_TYPES_PROCEED)                                        // | || [B.3] S3_LN4    ||
        || (omni_reg_classify_lane_bits(b32, false) != OMNI_REG_TYPES_AWAIT)                                         // | || [B.3] S3_LN5    ||
        || (omni_reg_classify_lane_bits(b64, false) != OMNI_REG_TYPES_PROCEED)                                       // | || [B.3] S3_LN6    ||
        || (omni_reg_classify_lane_bits(b128, false) != OMNI_REG_TYPES_PROCEED)                                      // | || [B.3] S3_LN7    ||
        || (omni_reg_classify_lane_bits(b6, true) != OMNI_REG_TYPES_ROLLBACK)                                        // | || [B.3] S3_LN8    ||
        || (omni_reg_classify_lane_bits((uint16_t)0U, true) != OMNI_REG_TYPES_HALT)                                  // | || [B.3] S3_LN9    ||
        || (omni_reg_classify_lane_bits(OMNI_REG_TYPES_VOID_U16, true) != OMNI_REG_TYPES_HALT)) {                    // | || [B.3] S3_LNA    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.3] S3_RLN    ||
    }                                                                                                                // | || [B.3] S3_ELN    ||
  }                                                                                                                  // | || [B.3] S3_LNB_C  ||
  if ((omni_reg_apply_subword_write(                                                                                 // | || [B.3] S3_SW1A   ||
           OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                              // | || [B.3] S3_SW1B   ||
           (uint16_t)OMNI_DUAL_RAIL2_BITS, true, &zup4) != OMNI_REG_TYPES_PROCEED)                                   // | || [B.3] S3_SW1C   ||
      || (zup4 != (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK4))                                           // | || [B.3] S3_SW1D   ||
      || (omni_reg_apply_subword_write(                                                                              // | || [B.3] S3_SW2A   ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [B.3] S3_SW2B   ||
              (uint16_t)OMNI_DUAL_RAIL2_BITS, false, &mrg4) != OMNI_REG_TYPES_PROCEED)                               // | || [B.3] S3_SW2C   ||
      || (mrg4 != ((OMNI_REG_TYPES_PROBE_OLD_WORD & (~OMNI_REG_SUBWORD_MASK4))                                       // | || [B.3] S3_SW2D   ||
                   | (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK4)))                                       // | || [B.3] S3_SW2E   ||
      || (omni_reg_apply_subword_write(                                                                              // | || [B.3] S3_SW3A   ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [B.3] S3_SW3B   ||
              (uint16_t)OMNI_DUAL_RAIL8_BITS, true, &zup16) != OMNI_REG_TYPES_PROCEED)                               // | || [B.3] S3_SW3C   ||
      || (zup16 != (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK16))                                         // | || [B.3] S3_SW3D   ||
      || (omni_reg_apply_subword_write(                                                                              // | || [B.3] S3_SW4A   ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [B.3] S3_SW4B   ||
              (uint16_t)OMNI_DUAL_RAIL16_BITS, false, &mrg32) != OMNI_REG_TYPES_PROCEED)                             // | || [B.3] S3_SW4C   ||
      || (mrg32 != ((OMNI_REG_TYPES_PROBE_OLD_WORD & (~OMNI_REG_SUBWORD_MASK32))                                     // | || [B.3] S3_SW4D   ||
                    | (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK32)))                                     // | || [B.3] S3_SW4E   ||
      || (omni_reg_apply_subword_write(                                                                              // | || [B.3] S3_SW5A   ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [B.3] S3_SW5B   ||
              (uint16_t)OMNI_REG_WORD_BITS, true, &full64) != OMNI_REG_TYPES_PROCEED)                                // | || [B.3] S3_SW5C   ||
      || (full64 != OMNI_REG_TYPES_PROBE_SUB_VAL)                                                                    // | || [B.3] S3_SW5D   ||
      || (omni_reg_apply_subword_write(                                                                              // | || [B.3] S3_SW6A   ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [B.3] S3_SW6B   ||
              (uint16_t)OMNI_REG_PAIR128_BITS, true, &cny64) != OMNI_REG_TYPES_ROLLBACK)                             // | || [B.3] S3_SW6C   ||
      || (cny64 != OMNI_REG_TYPES_CANARY_U64)                                                                        // | || [B.3] S3_SW6D   ||
      || (omni_reg_apply_subword_write(                                                                              // | || [B.3] S3_SW7A   ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [B.3] S3_SW7B   ||
              (uint16_t)0U, true, (uint64_t *)OMNI_NULL) != OMNI_REG_TYPES_HALT)) {                                  // | || [B.3] S3_SW7C   ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.3] S3_RSW    ||
  }                                                                                                                  // | || [B.3] S3_ESW    ||
  {                                                                                                                  // | || [B.3] S3_BK_O   ||
    const omnicode_reg_bank_cfg_t b_nom = omni_reg_bank_fallback_cfg();                                              // | || [B.3] S3_BNM    ||
    omnicode_reg_bank_cfg_t b_mrg = b_nom;                                                                           // | || [B.3] S3_BMR    ||
    omnicode_regbank_t bank;                                                                                         // | || [B.3] S3_BNK    ||
    omnicode_dual_rail32_t dr_in;                                                                                    // | || [B.3] S3_DRI    ||
    omnicode_dual_rail32_t dr_out;                                                                                   // | || [B.3] S3_DRO    ||
    uint64_t sw_v = (uint64_t)0U;                                                                                    // | || [B.3] S3_SWV    ||
    uint64_t p_lo = (uint64_t)0U;                                                                                    // | || [B.3] S3_PLO    ||
    uint64_t p_hi = (uint64_t)0U;                                                                                    // | || [B.3] S3_PHI    ||
    b_mrg.subword_zero_upper = (uint8_t)0U;                                                                          // | || [B.3] S3_Z0F    ||
    dr_in.pos = OMNI_REG_BANK_PROBE_DR32_POS;                                                                        // | || [B.3] S3_DRP    ||
    dr_in.neg = OMNI_REG_BANK_PROBE_DR32_NEG;                                                                        // | || [B.3] S3_DRN    ||
    omni_regbank_init(&bank);                                                                                        // | || [B.3] S3_INI    ||
    if ((omni_regbank_aligned_stride((uint16_t)OMNI_REG_CACHELINE_MIN_BYTES)                                         // | || [B.3] S3_ST1    ||
         != (uint16_t)OMNI_REG_BANK_STRIDE_MIN_BYTES)                                                                // | || [B.3] S3_ST2    ||
        || (omni_regbank_aligned_stride((uint16_t)OMNI_REG_CACHELINE_IDEAL_BYTES)                                    // | || [B.3] S3_ST3    ||
            != (uint16_t)OMNI_C_REG_EXP_ALIGNED_BYTES)                                                               // | || [B.3] S3_ST4    ||
        || (omni_regbank_aligned_stride((uint16_t)OMNI_REG_CACHELINE_MAX_BYTES)                                      // | || [B.3] S3_ST5    ||
            != (uint16_t)OMNI_C_REG_EXP_ALIGNED_BYTES)                                                               // | || [B.3] S3_ST6    ||
        || (omni_regbank_aligned_stride(OMNI_REG_BANK_BAD_CL48) != (uint16_t)0U)                                     // | || [B.3] S3_ST7    ||
        || (omni_regbank_cacheline_count((uint16_t)OMNI_REG_CACHELINE_MIN_BYTES)                                     // | || [B.3] S3_CL1    ||
            != (uint16_t)OMNI_REG_BANK_CACHELINES_MIN)                                                               // | || [B.3] S3_CL2    ||
        || (omni_regbank_cacheline_count((uint16_t)OMNI_REG_CACHELINE_IDEAL_BYTES)                                   // | || [B.3] S3_CL3    ||
            != (uint16_t)OMNI_REG_BANK_CACHELINES_IDEAL)                                                             // | || [B.3] S3_CL4    ||
        || (omni_regbank_cacheline_count((uint16_t)OMNI_REG_CACHELINE_MAX_BYTES)                                     // | || [B.3] S3_CL5    ||
            != (uint16_t)OMNI_REG_BANK_CACHELINES_MAX)                                                               // | || [B.3] S3_CL6    ||
        || (omni_regbank_cacheline_count(OMNI_REG_BANK_BAD_CL48) != (uint16_t)0U)) {                                 // | || [B.3] S3_CL7    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.3] S3_RST    ||
    }                                                                                                                // | || [B.3] S3_EST    ||
    if ((omni_regbank_write_checked(                                                                                 // | || [B.3] S3_BW1A   ||
             &bank, (int8_t)OMNI_REG_IT, OMNI_REG_TYPES_PROBE_OLD_WORD,                                              // | || [B.3] S3_BW1B   ||
             (uint8_t)OMNI_REG_PRIV_GUEST, &b_nom) != OMNI_REG_BANK_PROCEED)                                         // | || [B.3] S3_BW1C   ||
        || (omni_regbank_write_subword(                                                                              // | || [B.3] S3_BW2A   ||
                &bank, (int8_t)OMNI_REG_IT, OMNI_REG_TYPES_PROBE_SUB_VAL,                                            // | || [B.3] S3_BW2B   ||
                (uint16_t)OMNI_DUAL_RAIL4_BITS, (uint8_t)OMNI_REG_PRIV_GUEST, &b_mrg)                                // | || [B.3] S3_BW2C   ||
            != OMNI_REG_BANK_PROCEED)                                                                                // | || [B.3] S3_BW2D   ||
        || !omni_regbank_read(&bank, (int8_t)OMNI_REG_IT, &sw_v)                                                     // | || [B.3] S3_BW2E   ||
        || (sw_v != ((OMNI_REG_TYPES_PROBE_OLD_WORD & (~OMNI_REG_SUBWORD_MASK8))                                     // | || [B.3] S3_BW2F   ||
                     | (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK8)))                                     // | || [B.3] S3_BW2G   ||
        || (omni_regbank_write_subword(                                                                              // | || [B.3] S3_BW3A   ||
                &bank, (int8_t)OMNI_REG_IT, OMNI_REG_TYPES_PROBE_SUB_VAL,                                            // | || [B.3] S3_BW3B   ||
                (uint16_t)OMNI_DUAL_RAIL8_BITS, (uint8_t)OMNI_REG_PRIV_GUEST, &b_nom)                                // | || [B.3] S3_BW3C   ||
            != OMNI_REG_BANK_PROCEED)                                                                                // | || [B.3] S3_BW3D   ||
        || (omni_regbank_read_subword(                                                                               // | || [B.3] S3_BW4A   ||
                &bank, (int8_t)OMNI_REG_IT, (uint16_t)OMNI_DUAL_RAIL8_BITS, &sw_v)                                   // | || [B.3] S3_BW4B   ||
            != OMNI_REG_BANK_PROCEED)                                                                                // | || [B.3] S3_BW4C   ||
        || (sw_v != (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK16))                                        // | || [B.3] S3_BW4D   ||
        || (omni_regbank_write_pair128(                                                                              // | || [B.3] S3_BP1A   ||
                &bank, (int8_t)OMNI_REG_IT, (int8_t)OMNI_REG_I,                                                      // | || [B.3] S3_BP1B   ||
                OMNI_REG_BANK_PROBE_PAIR_LO, OMNI_REG_BANK_PROBE_PAIR_HI,                                            // | || [B.3] S3_BP1C   ||
                (uint8_t)OMNI_REG_PRIV_GUEST, &b_nom) != OMNI_REG_BANK_PROCEED)                                      // | || [B.3] S3_BP1D   ||
        || (omni_regbank_read_pair128(                                                                               // | || [B.3] S3_BP2A   ||
                &bank, (int8_t)OMNI_REG_IT, (int8_t)OMNI_REG_I, &p_lo, &p_hi)                                        // | || [B.3] S3_BP2B   ||
            != OMNI_REG_BANK_PROCEED)                                                                                // | || [B.3] S3_BP2C   ||
        || (p_lo != OMNI_REG_BANK_PROBE_PAIR_LO) || (p_hi != OMNI_REG_BANK_PROBE_PAIR_HI)                            // | || [B.3] S3_BP2D   ||
        || (omni_regbank_write_pair128(                                                                              // | || [B.3] S3_BO1A   ||
                &bank, (int8_t)OMNI_REG_THEM, (int8_t)OMNI_REG_WHOSE,                                                // | || [B.3] S3_BO1B   ||
                OMNI_REG_TYPES_PROBE_BUS_CLEAN, OMNI_REG_TYPES_PROBE_CAP48_CLEAN,                                    // | || [B.3] S3_BO1C   ||
                (uint8_t)OMNI_REG_PRIV_SUPERVISOR, &b_nom) != OMNI_REG_BANK_PROCEED)                                 // | || [B.3] S3_BO1D   ||
        || (omni_regbank_read_pair128(                                                                               // | || [B.3] S3_BO2A   ||
                &bank, (int8_t)OMNI_REG_THEM, (int8_t)OMNI_REG_WHOSE, &p_lo, &p_hi)                                  // | || [B.3] S3_BO2B   ||
            != OMNI_REG_BANK_PROCEED)                                                                                // | || [B.3] S3_BO2C   ||
        || (p_lo != OMNI_REG_TYPES_PROBE_BUS_CLEAN) || (p_hi != OMNI_REG_TYPES_PROBE_CAP48_CLEAN)                    // | || [B.3] S3_BO2D   ||
        || (omni_regbank_write_dual_rail32(                                                                          // | || [B.3] S3_DR1A   ||
                &bank, (int8_t)OMNI_REG_YOU, dr_in, true, (uint8_t)OMNI_REG_PRIV_GUEST, &b_nom)                      // | || [B.3] S3_DR1B   ||
            != OMNI_REG_BANK_PROCEED)                                                                                // | || [B.3] S3_DR1C   ||
        || (omni_regbank_read_dual_rail32(&bank, (int8_t)OMNI_REG_YOU, &dr_out)                                      // | || [B.3] S3_DR2A   ||
            != OMNI_REG_BANK_PROCEED)                                                                                // | || [B.3] S3_DR2B   ||
        || (dr_out.pos != dr_in.pos) || (dr_out.neg != dr_in.neg)) {                                                 // | || [B.3] S3_DR2C   ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.3] S3_RBW    ||
    }                                                                                                                // | || [B.3] S3_EBW    ||
  }                                                                                                                  // | || [B.3] S3_BK_C   ||
  return OMNI_CREG_PROCEED;                                                                                        // ==| || [B.3] S3_OK     ||
}                                                                                                                    // | || [B.3] END_S3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// || +---[ B.4: {Circle} Section 4 Emergence - 1-Layer-Up RegBank, Table & Hub Smoke Gates | Z=0 EMERGENCE ]-----------+ || [B.4] EMERGE    ||
// || | DOC: WHAT - Verifies 1-layer-up bank.h (Z0/+4/-8), table.h & registers.h hub triad gates over Leaf 0 enums.     | || [B.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 types.h feeds bank.h, table.h & registers.h cleanly across all 54 canonical tokens. | || [B.4] DOC_WHY   ||
// || | DOC: HOW  - Runs stack omnicode_regbank_t Z0/@it/@whose R/W + preserved Leaf 0 and Hub triad gate checks.       | || [B.4] DOC_HOW   ||
// || | ---[ B.4.1: Section 4 One-Layer-Up Floor 3 RegBank, Table & Hub Triad Emergence Suite ]------------------------ | || [B.4.1] LAYERUP ||
/** @brief Verify 2-bit provenance predicates, *_from gates & table hydration across Floor 3. */                     // | || [B.4] DOC_PRV   ||
OMNI_NODISCARD static inline enum omnicode_c_reg_verdict                                                             // | || [B.4] FN_PRV_T  ||
c_reg_verify_provenance_and_hydration_(void) OMNI_NOEXCEPT {                                                         // | || [B.4] FN_PRV    ||
  const volatile int bad_raw = OMNI_CREG_BAD_PROV_RAW;                                                               // | || [B.4] PV_BAD    ||
  const omnicode_reg_types_cfg_t t_fb = omni_reg_types_fallback_cfg();                                               // | || [B.4] PV_TFB    ||
  const omnicode_reg_bank_cfg_t b_fb = omni_reg_bank_fallback_cfg();                                                 // | || [B.4] PV_BFB    ||
  const omnicode_reg_table_cfg_t l_fb = omni_reg_table_fallback_cfg();                                               // | || [B.4] PV_LFB    ||
  const omnicode_registers_cfg_t h_fb = omni_registers_fallback_cfg();                                               // | || [B.4] PV_HFB    ||
  const omnicode_registers_cfg_t h_df = omni_registers_default_cfg();                                                // | || [B.4] PV_HDF    ||
  omnicode_reg_types_cfg_t t_out = t_fb;                                                                             // | || [B.4] PV_TO     ||
  omnicode_reg_bank_cfg_t b_out = b_fb;                                                                              // | || [B.4] PV_BO     ||
  omnicode_reg_table_cfg_t l_out = l_fb;                                                                             // | || [B.4] PV_LO     ||
  omnicode_registers_cfg_t h_out = h_fb;                                                                             // | || [B.4] PV_HO     ||
  omnicode_reg_types_source_t t_src = OMNI_REG_TYPES_SRC_FALLBACK;                                                   // | || [B.4] PV_TS     ||
  omnicode_reg_bank_source_t b_src = OMNI_REG_BANK_SRC_FALLBACK;                                                     // | || [B.4] PV_BS     ||
  omnicode_reg_table_source_t l_src = OMNI_REG_TABLE_SRC_FALLBACK;                                                   // | || [B.4] PV_LS     ||
  omnicode_registers_hub_source_t h_src = OMNI_REG_SRC_FALLBACK;                                                     // | || [B.4] PV_HS     ||
  omnicode_reg_types_flight_card_t t_fc;                                                                             // | || [B.4] PV_TFC    ||
  omnicode_reg_bank_flight_card_t b_fc;                                                                              // | || [B.4] PV_BFC    ||
  omnicode_reg_table_flight_card_t l_fc;                                                                             // | || [B.4] PV_LFC    ||
  omnicode_registers_flight_card_t h_fc;                                                                             // | || [B.4] PV_HFC    ||
  omnicode_reg_table_t tbl;                                                                                          // | || [B.4] PV_TBL    ||
  omnicode_reg_table_cfg_t l_psn = l_fb;                                                                             // | || [B.4] PV_LPS    ||
  omnicode_reg_table_source_t comb_src = OMNI_REG_TABLE_SRC_FALLBACK;                                                // | || [B.4] PV_CMB    ||
  l_psn.mode_mask = OMNI_REG_TABLE_PROBE_DISARM_MODE;                                                                // | || [B.4] PV_LP2    ||
  if (!omni_reg_types_source_is_fallback(OMNI_REG_TYPES_SRC_FALLBACK)                                                // | || [B.4] PV_P1     ||
      || !omni_reg_types_source_has_config(OMNI_REG_TYPES_SRC_CONFIG_DATA)                                           // | || [B.4] PV_P2     ||
      || !omni_reg_types_source_has_data(OMNI_REG_TYPES_SRC_CONFIG_DATA)                                             // | || [B.4] PV_P3     ||
      || omni_reg_types_source_is_valid((omnicode_reg_types_source_t)bad_raw)                                        // | || [B.4] PV_P4     ||
      || !omni_reg_bank_source_is_fallback(OMNI_REG_BANK_SRC_FALLBACK)                                               // | || [B.4] PV_P5     ||
      || !omni_reg_bank_source_has_config(OMNI_REG_BANK_SRC_CONFIG_DATA)                                             // | || [B.4] PV_P6     ||
      || !omni_reg_bank_source_has_data(OMNI_REG_BANK_SRC_CONFIG_DATA)                                               // | || [B.4] PV_P7     ||
      || omni_reg_bank_source_is_valid((omnicode_reg_bank_source_t)bad_raw)                                          // | || [B.4] PV_P8     ||
      || !omni_reg_table_source_is_fallback(OMNI_REG_TABLE_SRC_FALLBACK)                                             // | || [B.4] PV_P9     ||
      || !omni_reg_table_source_has_config(OMNI_REG_TABLE_SRC_CONFIG_DATA)                                           // | || [B.4] PV_PA     ||
      || !omni_reg_table_source_has_data(OMNI_REG_TABLE_SRC_CONFIG_DATA)                                             // | || [B.4] PV_PB     ||
      || omni_reg_table_source_is_valid((omnicode_reg_table_source_t)bad_raw)                                        // | || [B.4] PV_PC     ||
      || !omni_registers_source_is_fallback(OMNI_REG_SRC_FALLBACK)                                                   // | || [B.4] PV_PD     ||
      || !omni_registers_source_has_config(OMNI_REG_SRC_CONFIG_DATA)                                                 // | || [B.4] PV_PE     ||
      || !omni_registers_source_has_data(OMNI_REG_SRC_CONFIG_DATA)                                                   // | || [B.4] PV_PF     ||
      || omni_registers_source_is_valid((omnicode_registers_hub_source_t)bad_raw)) {                                 // | || [B.4] PV_PG     ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] PV_RP     ||
  }                                                                                                                  // | || [B.4] PV_EP     ||
  if ((h_fb.interface_rev != (uint16_t)OMNI_REG_AXIOM_REV)                                                           // | || [B.4] PV_H1A    ||
      || (h_df.interface_rev != h_fb.interface_rev)                                                                  // | || [B.4] PV_H1B    ||
      || (omni_reg_types_execute_from(                                                                               // | || [B.4] PV_T1A    ||
              &t_fb, OMNI_REG_TYPES_SRC_CONFIG_DATA, &t_out, &t_src, &t_fc) != OMNI_REG_TYPES_AWAIT)                 // | || [B.4] PV_T1B    ||
      || (t_src != OMNI_REG_TYPES_SRC_CONFIG_DATA)                                                                   // | || [B.4] PV_T1C    ||
      || (t_fc.source != (uint8_t)OMNI_REG_TYPES_SRC_CONFIG_DATA)                                                    // | || [B.4] PV_T1D    ||
      || (omni_reg_types_resolve_cfg_from(                                                                           // | || [B.4] PV_T2A    ||
              &t_fb, (omnicode_reg_types_source_t)bad_raw, &t_out, &t_src)                                           // | || [B.4] PV_T2B    ||
          != OMNI_REG_TYPES_ROLLBACK)                                                                                // | || [B.4] PV_T2C    ||
      || (omni_reg_bank_execute_from(                                                                                // | || [B.4] PV_B1A    ||
              &b_fb, OMNI_REG_BANK_SRC_CONFIG_DATA, &b_out, &b_src, &b_fc) != OMNI_REG_BANK_AWAIT)                   // | || [B.4] PV_B1B    ||
      || (b_src != OMNI_REG_BANK_SRC_CONFIG_DATA)                                                                    // | || [B.4] PV_B1C    ||
      || (b_fc.source != (uint8_t)OMNI_REG_BANK_SRC_CONFIG_DATA)                                                     // | || [B.4] PV_B1D    ||
      || (omni_reg_bank_resolve_cfg_from(                                                                            // | || [B.4] PV_B2A    ||
              &b_fb, (omnicode_reg_bank_source_t)bad_raw, &b_out, &b_src)                                            // | || [B.4] PV_B2B    ||
          != OMNI_REG_BANK_ROLLBACK)                                                                                 // | || [B.4] PV_B2C    ||
      || (omni_reg_table_resolve_cfg_from(                                                                           // | || [B.4] PV_L1A    ||
              &l_fb, OMNI_REG_TABLE_SRC_CONFIG_DATA, &l_out, &l_src)                                                 // | || [B.4] PV_L1B    ||
          != OMNI_REG_TABLE_STATUS_AWAIT)                                                                            // | || [B.4] PV_L1C    ||
      || (l_src != OMNI_REG_TABLE_SRC_CONFIG_DATA)                                                                   // | || [B.4] PV_L1D    ||
      || (omni_reg_table_execute_from(                                                                               // | || [B.4] PV_L2A    ||
              &l_fb, OMNI_REG_TABLE_SRC_CONFIG, &tbl, &l_fc)                                                         // | || [B.4] PV_L2B    ||
          != OMNI_REG_TABLE_STATUS_AWAIT)                                                                            // | || [B.4] PV_L2C    ||
      || (l_fc.config_source != (uint8_t)OMNI_REG_TABLE_SRC_CONFIG)                                                  // | || [B.4] PV_L2D    ||
      || (omni_reg_table_resolve_cfg_from(                                                                           // | || [B.4] PV_L3A    ||
              &l_fb, (omnicode_reg_table_source_t)bad_raw, &l_out, &l_src)                                           // | || [B.4] PV_L3A2   ||
          != OMNI_REG_TABLE_STATUS_ROLLBACK)                                                                         // | || [B.4] PV_L3B    ||
      || (omni_registers_execute_from(                                                                               // | || [B.4] PV_H2A    ||
              &h_fb, OMNI_REG_SRC_CONFIG_DATA, &h_out, &h_src, &h_fc) != OMNI_REG_HUB_AWAIT)                         // | || [B.4] PV_H2B    ||
      || (h_src != OMNI_REG_SRC_CONFIG_DATA) || (h_fc.source != (uint8_t)OMNI_REG_SRC_CONFIG_DATA)                   // | || [B.4] PV_H2C    ||
      || (omni_registers_execute_from(                                                                               // | || [B.4] PV_H2D    ||
              &h_fb, OMNI_REG_SRC_CONFIG, &h_out, &h_src, &h_fc) != OMNI_REG_HUB_AWAIT)                              // | || [B.4] PV_H2E    ||
      || (h_src != OMNI_REG_SRC_CONFIG) || (h_fc.source != (uint8_t)OMNI_REG_SRC_CONFIG)                             // | || [B.4] PV_H2F    ||
      || (omni_registers_resolve_cfg_from(                                                                           // | || [B.4] PV_H3A    ||
              &h_fb, (omnicode_registers_hub_source_t)bad_raw, &h_out, &h_src)                                       // | || [B.4] PV_H3B    ||
          != OMNI_REG_HUB_ROLLBACK)) {                                                                               // | || [B.4] PV_H3C    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] PV_RF     ||
  }                                                                                                                  // | || [B.4] PV_EF     ||
  if ((omni_reg_table_fallback((omnicode_reg_table_t *)OMNI_NULL, &l_src)                                            // | || [B.4] HY_N1     ||
       != OMNI_REG_TABLE_STATUS_ROLLBACK)                                                                            // | || [B.4] HY_N2     ||
      || (omni_reg_table_fallback(&tbl, &l_src) != OMNI_REG_TABLE_STATUS_AWAIT)                                      // | || [B.4] HY_FB1    ||
      || (l_src != OMNI_REG_TABLE_SRC_FALLBACK)                                                                      // | || [B.4] HY_FB2    ||
      || (omni_reg_table_eval_from(&tbl, OMNI_REG_TABLE_SRC_DATA, &l_fb,                                             // | || [B.4] HY_E1A    ||
              OMNI_REG_TABLE_SRC_DATA, &comb_src) != OMNI_REG_TABLE_STATUS_PROCEED)                                  // | || [B.4] HY_E1B    ||
      || (comb_src != OMNI_REG_TABLE_SRC_DATA)                                                                       // | || [B.4] HY_E1C    ||
      || (omni_reg_table_eval_from(&tbl, OMNI_REG_TABLE_SRC_FALLBACK, &l_fb,                                         // | || [B.4] HY_E2A    ||
              OMNI_REG_TABLE_SRC_DATA, &comb_src) != OMNI_REG_TABLE_STATUS_AWAIT)                                    // | || [B.4] HY_E2B    ||
      || (comb_src != OMNI_REG_TABLE_SRC_DATA)                                                                       // | || [B.4] HY_E2C    ||
      || (omni_reg_table_eval_from(&tbl, OMNI_REG_TABLE_SRC_DATA, &l_fb,                                             // | || [B.4] HY_E3A    ||
              OMNI_REG_TABLE_SRC_CONFIG, &comb_src) != OMNI_REG_TABLE_STATUS_AWAIT)                                  // | || [B.4] HY_E3B    ||
      || (comb_src != OMNI_REG_TABLE_SRC_CONFIG_DATA)                                                                // | || [B.4] HY_E3C    ||
      || (omni_reg_table_eval_from(&tbl, (omnicode_reg_table_source_t)bad_raw, &l_fb,                                // | || [B.4] HY_E4A    ||
              OMNI_REG_TABLE_SRC_DATA, &comb_src) != OMNI_REG_TABLE_STATUS_ROLLBACK)                                 // | || [B.4] HY_E4B    ||
      || (comb_src != OMNI_REG_TABLE_SRC_CONFIG_DATA)                                                                // | || [B.4] HY_E4C    ||
      || (omni_reg_table_eval_from(&tbl, (omnicode_reg_table_source_t)bad_raw, &l_psn,                               // | || [B.4] HY_E5A    ||
              OMNI_REG_TABLE_SRC_DATA, &comb_src) != OMNI_REG_TABLE_STATUS_HALT)) {                                  // | || [B.4] HY_E5B    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] HY_RF     ||
  }                                                                                                                  // | || [B.4] HY_EF     ||
  {                                                                                                                  // | || [B.4] PS_BLK    ||
    const enum omnicode_registers_hub_status exp_s1 =                                                                // | || [B.4] PS_ES1    ||
        (OMNI_REG_CFG_INJECTED > 0) ? OMNI_REG_HUB_AWAIT : OMNI_REG_HUB_PROCEED;                                     // | || [B.4] PS_ES2    ||
    omnicode_reg_spec_t cny_sp;                                                                                      // | || [B.4] PS_CSP    ||
    omni_zero_bytes(&cny_sp, sizeof(cny_sp));                                                                        // | || [B.4] PS_CZR    ||
    cny_sp.index = (int8_t)OMNI_REG_IT;                                                                              // | || [B.4] PS_CID    ||
    omni_set_reg_entry(                                                                                              // | || [B.4] PS_T1A    ||
        &cny_sp, (int8_t)1, "BAD", "X+1", "bad", "bad",                                                              // | || [B.4] PS_T1B1   ||
        (uint8_t)0U, "g", (int16_t)0, "a", "b", "c");                                                                // | || [B.4] PS_T1B    ||
    omni_set_reg_entry(                                                                                              // | || [B.4] PS_T2A    ||
        &cny_sp, (int8_t)1, "", "X+1", "bad", "bad",                                                                 // | || [B.4] PS_T2B1   ||
        (uint8_t)0U, "g", (int16_t)0, "a", "b", "c");                                                                // | || [B.4] PS_T2B    ||
    omni_set_reg_entry(                                                                                              // | || [B.4] PS_T3A    ||
        &cny_sp, (int8_t)1, "++++", "X+1", "bad", "bad",                                                             // | || [B.4] PS_T3B1   ||
        (uint8_t)0U, "g", (int16_t)0, "a", "b", "c");                                                                // | || [B.4] PS_T3B    ||
    omni_set_reg_entry(                                                                                              // | || [B.4] PS_T4A    ||
        &cny_sp, (int8_t)1, (const char *)OMNI_NULL, "X+1", "bad", "bad",                                            // | || [B.4] PS_T4B    ||
        (uint8_t)0U, "g", (int16_t)0, "a", "b", "c");                                                                // | || [B.4] PS_T4C    ||
    if ((cny_sp.index != (int8_t)OMNI_REG_IT)                                                                        // | || [B.4] PS_CK0    ||
        || (omni_reg_types_protocol_status(&t_fb) != OMNI_REG_TYPES_PROCEED)                                         // | || [B.4] PS_CK1    ||
        || (omni_reg_bank_protocol_status(&b_fb) != OMNI_REG_BANK_PROCEED)                                           // | || [B.4] PS_CK2    ||
        || (omni_reg_table_protocol_status(&l_fb) != OMNI_REG_TABLE_STATUS_PROCEED)                                  // | || [B.4] PS_CK3    ||
        || (omni_registers_protocol_status(&h_fb) != OMNI_REG_HUB_PROCEED)                                           // | || [B.4] PS_CK4    ||
        || (omni_registers_hub_sec1_always_pass(true) != OMNI_REG_HUB_PROCEED)                                       // | || [B.4] PS_CK5    ||
        || (omni_registers_hub_sec1_always_pass(false) != exp_s1)                                                    // | || [B.4] PS_CK6    ||
        || (omni_reg_table_flight_card_from(&l_fb, OMNI_REG_TABLE_SRC_CONFIG, &l_fc)                                 // | || [B.4] PS_CK7A   ||
            != OMNI_REG_TABLE_STATUS_AWAIT)                                                                          // | || [B.4] PS_CK7B   ||
        || (l_fc.config_source != (uint8_t)OMNI_REG_TABLE_SRC_CONFIG)) {                                             // | || [B.4] PS_CK7C   ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.4] PS_RF     ||
    }                                                                                                                // | || [B.4] PS_EF     ||
  }                                                                                                                  // | || [B.4] END_PS    ||
  return OMNI_CREG_PROCEED;                                                                                        // ==| || [B.4] PV_OK     ||
}                                                                                                                    // | || [B.4] END_PRV   ||
/** @brief Section 4: Verify 208B/256B AlignedRegBank, scrub, table.h & hub triad gates. */                          // | || [B.4] DOC_S4    ||
OMNI_NODISCARD static inline enum omnicode_c_reg_verdict                                                             // | || [B.4] FN_S4_T   ||
c_reg_sec4_emergence(void) OMNI_NOEXCEPT {                                                                           // | || [B.4] FN_S4     ||
  omnicode_regbank_t bank;                                                                                           // | || [B.4] S4_BNK    ||
  omnicode_regbank_t bank2;                                                                                          // | || [B.4] S4_BNK2   ||
  omnicode_aligned_regbank_t abank;                                                                                  // | || [B.4] S4_ABK    ||
  omnicode_reg_table_t t_em;                                                                                         // | || [B.4] S4_TEM    ||
  uint64_t val = OMNI_REG_TYPES_CANARY_U64;                                                                          // | || [B.4] S4_VAL    ||
  omni_regbank_init(&bank);                                                                                          // | || [B.4] S4_INI    ||
  omni_regbank_init(&bank2);                                                                                         // | || [B.4] S4_INI2   ||
  omni_aligned_regbank_init(&abank);                                                                                 // | || [B.4] S4_AINI   ||
  if ((((uintptr_t)(const void *)&abank) % (uintptr_t)OMNI_C_REG_EXP_ALIGN64) != (uintptr_t)0U) {                    // | || [B.4] S4_A64    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] S4_RA64   ||
  }                                                                                                                  // | || [B.4] S4_EA64   ||
  if (!omni_regbank_ct_equal(&bank, &bank2)) {                                                                       // | || [B.4] S4_CT1    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] S4_RCT1   ||
  }                                                                                                                  // | || [B.4] S4_ECT1   ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_NONE, OMNI_CREG_PROBE_Z0_DROP)                                     // | || [B.4] S4_Z0W    ||
      || !omni_regbank_read(&bank, (int8_t)OMNI_REG_SINK, &val) || (val != (uint64_t)0U)) {                          // | || [B.4] S4_Z0R    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] S4_RZ0    ||
  }                                                                                                                  // | || [B.4] S4_EZ0    ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_IT, OMNI_CREG_PROBE_IT_VAL)                                        // | || [B.4] S4_ITW    ||
      || omni_regbank_ct_equal(&bank, &bank2)                                                                        // | || [B.4] S4_CT2    ||
      || !omni_regbank_read(&bank, (int8_t)OMNI_REG_VALUE, &val)                                                     // | || [B.4] S4_ITR    ||
      || (val != OMNI_CREG_PROBE_IT_VAL)                                                                             // | || [B.4] S4_ITV    ||
      || !omni_aligned_regbank_write(&abank, (int8_t)OMNI_REG_THIS, OMNI_REG_BANK_PROBE_ALN_VAL)                     // | || [B.4] S4_ALW    ||
      || !omni_aligned_regbank_read(&abank, (int8_t)OMNI_REG_THIS, &val)                                             // | || [B.4] S4_ALR    ||
      || (val != OMNI_REG_BANK_PROBE_ALN_VAL)) {                                                                     // | || [B.4] S4_ALV    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] S4_RIT    ||
  }                                                                                                                  // | || [B.4] S4_EIT    ||
  if (!omni_regbank_write(&bank, (int8_t)OMNI_REG_WHOSE, OMNI_CREG_PROBE_CAP_VAL)                                    // | || [B.4] S4_CPW    ||
      || !omni_regbank_read(&bank, (int8_t)OMNI_REG_RIGHTS, &val)                                                    // | || [B.4] S4_CPR    ||
      || (val != OMNI_CREG_PROBE_CAP_VAL) || !omni_reg_cap48_is_clean(val)) {                                        // | || [B.4] S4_CPC    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] S4_RCP    ||
  }                                                                                                                  // | || [B.4] S4_ECP    ||
  omni_reg_table_canonical(&t_em);                                                                                   // | || [B.4] S4_TCN    ||
  {                                                                                                                  // | || [B.4] S4_INT_O  ||
    uint8_t fp0[OMNI_SHA256_DIGEST_BYTES];                                                                           // | || [B.4] S4_FP0    ||
    uint8_t fp1[OMNI_SHA256_DIGEST_BYTES];                                                                           // | || [B.4] S4_FP1    ||
    const uint64_t f_b1 = omni_regbank_fnv1a64(&bank);                                                               // | || [B.4] S4_FB1    ||
    const uint64_t f_b2 = omni_regbank_fnv1a64(&bank2);                                                              // | || [B.4] S4_FB2    ||
    const uint32_t c_b1 = omni_regbank_crc32c(&bank);                                                                // | || [B.4] S4_CB1    ||
    const uint32_t c_b2 = omni_regbank_crc32c(&bank2);                                                               // | || [B.4] S4_CB2    ||
    if ((f_b1 == (uint64_t)0U) || (f_b1 == f_b2) || (c_b1 == c_b2)                                                   // | || [B.4] S4_ID1    ||
        || !omni_regbank_fingerprint(&bank2, fp0) || !omni_regbank_fingerprint(&bank, fp1)                           // | || [B.4] S4_ID2    ||
        || omni_ct_is_zero(fp0, sizeof(fp0)) || omni_ct_memeq(fp0, fp1, sizeof(fp0))                                 // | || [B.4] S4_ID3    ||
        || !omni_aligned_regbank_pad_is_zero(&abank)                                                                 // | || [B.4] S4_ID4    ||
        || (omni_reg_table_fnv1a64(&t_em) != OMNI_REG_TABLE_CANONICAL_FNV1A64)                                       // | || [B.4] S4_ID5    ||
        || (omni_reg_table_crc32c(&t_em) != OMNI_REG_TABLE_CANONICAL_CRC32C)) {                                      // | || [B.4] S4_ID6    ||
      return OMNI_CREG_ROLLBACK;                                                                                     // | || [B.4] S4_RID    ||
    }                                                                                                                // | || [B.4] S4_EID    ||
    abank.pad[0] = (uint8_t)1U;                                                                                      // | || [B.4] S4_PDRT   ||
    if (omni_aligned_regbank_pad_is_zero(&abank)) { return OMNI_CREG_ROLLBACK; }                                     // | || [B.4] S4_PCHK   ||
  }                                                                                                                  // | || [B.4] S4_INT_C  ||
  if ((omni_reg_types_triad_gate((int8_t)OMNI_REG_NONE) != 0)                                                        // | || [B.4] S4_TG0    ||
      || (omni_reg_types_triad_gate((int8_t)OMNI_REG_IT) != 1)                                                       // | || [B.4] S4_TG1    ||
      || (omni_reg_types_triad_gate(OMNI_REG_TYPES_OOB_POS14) != -1)                                                 // | || [B.4] S4_TGO    ||
      || (omni_reg_bank_triad_gate(&bank, (int8_t)OMNI_REG_IT) != 1)                                                 // | || [B.4] S4_BT1    ||
      || (omni_reg_bank_triad_gate(&bank, (int8_t)OMNI_REG_NONE) != 0)                                               // | || [B.4] S4_BT0    ||
      || (omni_reg_bank_triad_gate(&bank, OMNI_REG_TYPES_OOB_POS14) != -1)                                           // | || [B.4] S4_BTO    ||
      || (omni_reg_bank_triad_gate((const omnicode_regbank_t *)OMNI_NULL, (int8_t)OMNI_REG_IT)                       // | || [B.4] S4_BTN1   ||
          != -1)                                                                                                     // | || [B.4] S4_BTN2   ||
      || (omni_reg_table_triad_gate(&t_em) != (int)OMNI_REG_TABLE_STATUS_PROCEED)                                    // | || [B.4] S4_TT1    ||
      || (omni_reg_table_triad_gate((const omnicode_reg_table_t *)OMNI_NULL)                                         // | || [B.4] S4_TTN1   ||
          != (int)OMNI_REG_TABLE_STATUS_ROLLBACK)                                                                    // | || [B.4] S4_TTN2   ||
      || (omni_reg_orch_triad_gate((unsigned int)OMNI_REG_MASK_TYPES) != 0)                                          // | || [B.4] S4_HT0    ||
      || (omni_reg_orch_triad_gate((unsigned int)OMNI_REG_MASK_ALL) != 1)                                            // | || [B.4] S4_HT1    ||
      || !omni_reg_bank_self_audit() || !omni_reg_table_self_audit()) {                                              // | || [B.4] S4_LSA    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] S4_RTG    ||
  }                                                                                                                  // | || [B.4] S4_ETG    ||
  omni_reg_table_zero(&t_em);                                                                                        // | || [B.4] S4_TZR    ||
  if (omni_reg_table_triad_gate(&t_em) != (int)OMNI_REG_TABLE_STATUS_AWAIT) {                                        // | || [B.4] S4_TT0    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] S4_RTT0   ||
  }                                                                                                                  // | || [B.4] S4_ETT0   ||
  t_em.slots_total = (uint8_t)1U;                                                                                    // | || [B.4] S4_TBRK   ||
  if (omni_reg_table_triad_gate(&t_em) != (int)OMNI_REG_TABLE_STATUS_ROLLBACK) {                                     // | || [B.4] S4_TTB    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] S4_RTTB   ||
  }                                                                                                                  // | || [B.4] S4_ETTB   ||
  omni_regbank_scrub(&bank);                                                                                         // | || [B.4] S4_SCR1   ||
  omni_aligned_regbank_reset(&abank);                                                                                // | || [B.4] S4_SCR2   ||
  if (!omni_regbank_ct_equal(&bank, &bank2)                                                                          // | || [B.4] S4_CT3    ||
      || !omni_aligned_regbank_pad_is_zero(&abank)                                                                   // | || [B.4] S4_PZ2    ||
      || (omni_regbank_fnv1a64(&bank) != omni_regbank_fnv1a64(&bank2))                                               // | || [B.4] S4_FNEQ   ||
      || !omni_regbank_read(&bank, (int8_t)OMNI_REG_IT, &val) || (val != (uint64_t)0U)                               // | || [B.4] S4_SCV1   ||
      || !omni_aligned_regbank_read(&abank, (int8_t)OMNI_REG_THIS, &val)                                             // | || [B.4] S4_SCV2   ||
      || (val != (uint64_t)0U)                                                                                       // | || [B.4] S4_SCV3   ||
      || (c_reg_verify_provenance_and_hydration_() != OMNI_CREG_PROCEED)) {                                          // | || [B.4] S4_PRV    ||
    return OMNI_CREG_ROLLBACK;                                                                                       // | || [B.4] S4_RSC    ||
  }                                                                                                                  // | || [B.4] S4_ESC    ||
  return OMNI_CREG_PROCEED;                                                                                        // ==| || [B.4] S4_OK     ||
}                                                                                                                    // | || [B.4] END_S4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.4] END       ||
// ||   + - [ B.5: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Runs four plain test benches checking all 27 register pockets, 54 Pronoun + Alias      : || [B.5] HUMAN     ||
// ||   :   names, Option 4 rights vs bus, Zero-Upper sub-word rules, and live RegBank read/write parity.               : || [B.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 3 witness uniting nominal geometry, adversarial    : || [B.5] ENGINE    ||
// ||   :   inversion + Null-Sink Dominance, 13-pair tribble/plane/lane algebra & 1-layer-up RegBank/Hub smoke probes.  : || [B.5] ENGINE+   ||
// ||   : @body_contract class=c_probe | archetype=operational | subsystems=4 | zero_heap=true | omni_null=true         : || [B.5] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.5] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.5] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Floor 3 Probe 4x4 Bench | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Assert | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 3 Probe 4x4 Bench (class=c_probe | A.0 -> A.1..A.6 | AUDIT --> CLOSING) ]-------------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_probe    : Standalone Floor 3 DAR cell (14 static pins + 1 wire + 4-Signal Quad + Proof Sheet).    | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   : 14 OMNI_STATIC_ASSERT pins locking 0x00..0x07, TIP, SEAL, 27/54/208B/256B & Hub PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] : Pure non-destructive c_reg_driver_self_audit() covering B.1..B.4 & OMNI_REGISTERS_HDR.  | || [A.0] ITEM_2    ||
// || | - [A.3]    [ASSERT]   : OMNI_TRIPWIRE + 4-Signal Quad c_reg_triad_gate() (+1/0/-1/-2 T4).                       | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   : 1-Layer-Up Floor 3 -> Hub boundary signals & DAR_MAP 1..4 error ledger links.           | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    : Proof Sheet summary (VALID + SOUND -> +1:PROCEED) prior to Block 5 main() execution.    | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      : Dual-Audience WHY & honest @audit_contract yielding across AUDIT --> CLOSING cleanly.   | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (14 Static Stage, TIP, Seal, Opt4 & POD Pins) | Z=0 PINS ]------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6-pass 0x00..0x07 staging, TIP 0x00..0x04, SEALED 0->1, 27/54/208B/256B/3264B & L0..2+Hub.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any Floor 3 ABI, POD size, Option 4 split, or baton drift breaks compilation across all 6 dialects. | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 14 OMNI_STATIC_ASSERT calipers checked against O.1 captures & registers/{types..registers}.h. | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (all 14 compile-time pins hold) | 0=AWAIT (N/A) | -1=ROLLBACK/NULL=HALT (compile error) | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Fourteen Compile-Time Stage, TIP, SEALED Latch, Opt4, L0..2 Batons & Hub 8B/20B POD Calipers ]----- | || [A.1.1] CALIPER ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_1A    ||
    (OMNI_REG_INTERFACE_REV == OMNI_C_REG_TEST_REV)                                                                  // | || [A.1] PIN_1B1   ||
        && (OMNI_REG_ACTIVE_MASK == OMNI_REG_MASK_ALL),                                                              // | || [A.1] PIN_1B2   ||
    c_reg_driver_pin,                                                                                                // | || [A.1] PIN_1U    ||
    "Standalone C registers driver requires Rev 5 and full 0x07 Floor 3 leaf mount"                                  // | || [A.1] PIN_1C    ||
);                                                                                                                 // ==| || [A.1] PIN_1E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_2A    ||
    (OMNI_REG_SLOTS_TOTAL == OMNI_C_REG_EXP_SLOTS)                                                                   // | || [A.1] PIN_2B1   ||
        && (OMNI_REG_TOKEN_ROSTER_COUNT == OMNI_C_REG_EXP_TOKENS)                                                    // | || [A.1] PIN_2B2   ||
        && (OMNI_REGBANK_SIZE_BYTES == OMNI_C_REG_EXP_BANK_BYTES),                                                   // | || [A.1] PIN_2B3   ||
    c_reg_geometry_pin,                                                                                              // | || [A.1] PIN_2U    ||
    "Floor 3 must lock 27 slots, 54 Pronoun + Alias tokens, and 208B packed RegBank"                                 // | || [A.1] PIN_2C    ||
);                                                                                                                 // ==| || [A.1] PIN_2E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_3A    ||
    (OMNI_CREG_S0_MASK == 0x00U) && (OMNI_CREG_S1_MASK == 0x01U) && (OMNI_CREG_S2_MASK == 0x03U),                    // | || [A.1] PIN_3B    ||
    c_reg_stg02_pin,                                                                                                 // | || [A.1] PIN_3U    ||
    "Staged registers.h masks S0..S2 must progress 0x00 -> 0x01 -> 0x03"                                             // | || [A.1] PIN_3C    ||
);                                                                                                                 // ==| || [A.1] PIN_3E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_4A    ||
    (OMNI_CREG_S3_MASK == 0x07U) && (OMNI_CREG_S4_MASK == 0x07U) && (OMNI_CREG_S5_MASK == 0x07U),                    // | || [A.1] PIN_4B    ||
    c_reg_stg35_pin,                                                                                                 // | || [A.1] PIN_4U    ||
    "Staged registers.h masks S3..S5 must hold 0x07 across table, bare, and NEED_ALL"                                // | || [A.1] PIN_4C    ||
);                                                                                                                 // ==| || [A.1] PIN_4E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_5A    ||
    (OMNI_CREG_S0_SEALED == 0U) && (OMNI_CREG_S1_SEALED == 0U) && (OMNI_CREG_S2_SEALED == 0U)                        // | || [A.1] PIN_5B1   ||
        && (OMNI_CREG_S3_SEALED == 1U) && (OMNI_CREG_S4_SEALED == 1U)                                                // | || [A.1] PIN_5B2   ||
        && (OMNI_CREG_S5_SEALED == 1U),                                                                              // | || [A.1] PIN_5B3   ||
    c_reg_seal_latch_pin,                                                                                            // | || [A.1] PIN_5U    ||
    "OMNI_REG_SEALED must hold 0 across partial stages and latch 1 at 0x07"                                          // | || [A.1] PIN_5C    ||
);                                                                                                                 // ==| || [A.1] PIN_5E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_6A    ||
    (sizeof(omnicode_reg_types_cfg_t) == 8U)                                                                         // | || [A.1] PIN_6B1   ||
        && (sizeof(omnicode_reg_types_flight_card_t) == 20U),                                                        // | || [A.1] PIN_6B2   ||
    c_reg_leaf0_pods_pin,                                                                                            // | || [A.1] PIN_6U    ||
    "Floor 3 Leaf 0 types PODs must remain exact 8B cfg and 20B Flight Card"                                         // | || [A.1] PIN_6C    ||
);                                                                                                                 // ==| || [A.1] PIN_6E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_7A    ||
    (OMNI_REG_TYPES_LEAF_BIT == 0x01U) && (OMNI_REG_TYPES_BATON_BIT == 0x01U)                                        // | || [A.1] PIN_7B1   ||
        && (OMNI_REG_TYPES_CUMULATIVE_MASK == 0x01U) && (OMNI_REG_TYPES_BATON_MASK == 0x01U)                         // | || [A.1] PIN_7B2   ||
        && (OMNI_REGISTERS_TYPES_SEALED == 1U),                                                                      // | || [A.1] PIN_7B3   ||
    c_reg_leaf0_baton_pin,                                                                                           // | || [A.1] PIN_7U    ||
    "Floor 3 Leaf 0 uniform 4-macro baton must lock 0x01 and SEALED=1"                                               // | || [A.1] PIN_7C    ||
);                                                                                                                 // ==| || [A.1] PIN_7E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_8A    ||
    (OMNI_REG_WHOSE == -8) && (OMNI_REG_RIGHTS == -8)                                                                // | || [A.1] PIN_8B1   ||
        && (OMNI_REG_THEM == -7) && (OMNI_REG_BUS == -7),                                                            // | || [A.1] PIN_8B2   ||
    c_reg_option4_split_pin,                                                                                         // | || [A.1] PIN_8U    ||
    "Option 4 split must pin @whose/@rights=-8 and @them/@bus=-7"                                                    // | || [A.1] PIN_8C    ||
);                                                                                                                 // ==| || [A.1] PIN_8E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_9A    ||
    (sizeof(omnicode_aligned_regbank_t) == OMNI_C_REG_EXP_ALIGNED_BYTES)                                             // | || [A.1] PIN_9B1   ||
        && (OMNI_ALIGNOF(omnicode_aligned_regbank_t) >= OMNI_C_REG_EXP_ALIGN64)                                      // | || [A.1] PIN_9B2   ||
        && (OMNI_REG_BANK_SRAM_6T_TRANSISTORS == OMNI_C_REG_EXP_SRAM_6T)                                             // | || [A.1] PIN_9B3   ||
        && (sizeof(omnicode_reg_bank_cfg_t) == 8U)                                                                   // | || [A.1] PIN_9B4   ||
        && (sizeof(omnicode_reg_bank_flight_card_t) == 20U),                                                         // | || [A.1] PIN_9B5   ||
    c_reg_leaf1_aligned_and_pods_pin,                                                                                // | || [A.1] PIN_9U    ||
    "Floor 3 Leaf 1 must lock 256B 64B-aligned bank, 9984 6T SRAM, 8B cfg & 20B Flight Card"                         // | || [A.1] PIN_9C    ||
);                                                                                                                 // ==| || [A.1] PIN_9E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_AA    ||
    (OMNI_REG_BANK_LEAF_BIT == 0x02U) && (OMNI_REG_BANK_BATON_BIT == 0x02U)                                          // | || [A.1] PIN_AB1   ||
        && (OMNI_REG_BANK_CUMULATIVE_MASK == 0x03U) && (OMNI_REG_BANK_BATON_MASK == 0x03U)                           // | || [A.1] PIN_AB2   ||
        && (OMNI_REGISTERS_BANK_SEALED == 1U),                                                                       // | || [A.1] PIN_AB3   ||
    c_reg_leaf1_baton_pin,                                                                                           // | || [A.1] PIN_AU    ||
    "Floor 3 Leaf 1 uniform 4-macro baton must lock 0x02/0x03 and SEALED=1"                                          // | || [A.1] PIN_AC    ||
);                                                                                                                 // ==| || [A.1] PIN_AE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_BA    ||
    (sizeof(omnicode_plane_spec_t) == OMNI_C_REG_EXP_PLANE_BYTES)                                                    // | || [A.1] PIN_BB1   ||
        && (sizeof(omnicode_reg_spec_t) == OMNI_C_REG_EXP_SPEC_BYTES)                                                // | || [A.1] PIN_BB2   ||
        && (sizeof(omnicode_reg_table_t) == OMNI_C_REG_EXP_TABLE_BYTES)                                              // | || [A.1] PIN_BB3   ||
        && (sizeof(omnicode_reg_table_cfg_t) == 8U)                                                                  // | || [A.1] PIN_BB4   ||
        && (sizeof(omnicode_reg_table_flight_card_t) == 20U),                                                        // | || [A.1] PIN_BB5   ||
    c_reg_leaf2_pods_pin,                                                                                            // | || [A.1] PIN_BU    ||
    "Floor 3 Leaf 2 must lock 4B plane, 120B spec, 3264B table, 8B cfg & 20B Flight Card"                            // | || [A.1] PIN_BC    ||
);                                                                                                                 // ==| || [A.1] PIN_BE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_CA    ||
    (OMNI_REG_TABLE_LEAF_BIT == 0x04U) && (OMNI_REG_TABLE_BATON_BIT == 0x04U)                                        // | || [A.1] PIN_CB1   ||
        && (OMNI_REG_TABLE_CUMULATIVE_MASK == 0x07U) && (OMNI_REG_TABLE_BATON_MASK == 0x07U)                         // | || [A.1] PIN_CB2   ||
        && (OMNI_REGISTERS_TABLE_SEALED == 1U),                                                                      // | || [A.1] PIN_CB3   ||
    c_reg_leaf2_baton_pin,                                                                                           // | || [A.1] PIN_CU    ||
    "Floor 3 Leaf 2 uniform 4-macro baton must lock 0x04/0x07 and SEALED=1"                                          // | || [A.1] PIN_CC    ||
);                                                                                                                 // ==| || [A.1] PIN_CE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_DA    ||
    (OMNI_CREG_S0_TIP == 0x00U) && (OMNI_CREG_S1_TIP == 0x01U) && (OMNI_CREG_S2_TIP == 0x02U)                        // | || [A.1] PIN_DB1   ||
        && (OMNI_CREG_S3_TIP == 0x04U) && (OMNI_CREG_S4_TIP == 0x04U)                                                // | || [A.1] PIN_DB2   ||
        && (OMNI_CREG_S5_TIP == 0x04U),                                                                              // | || [A.1] PIN_DB3   ||
    c_reg_tip_progression_pin,                                                                                       // | || [A.1] PIN_DU    ||
    "Floor 3 Hub OMNI_REG_TIP_MASK must progress 0x00 -> 0x01 -> 0x02 -> 0x04 across S0..S5"                         // | || [A.1] PIN_DC    ||
);                                                                                                                 // ==| || [A.1] PIN_DE    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1] PIN_EA    ||
    (sizeof(omnicode_registers_cfg_t) == OMNI_REG_POD_CFG_BYTES)                                                     // | || [A.1] PIN_EB1   ||
        && (OMNI_ALIGNOF(omnicode_registers_cfg_t) == OMNI_U_CONST(2))                                               // | || [A.1] PIN_EB2   ||
        && (sizeof(omnicode_registers_flight_card_t) == OMNI_REG_POD_FC_BYTES)                                       // | || [A.1] PIN_EB3   ||
        && (OMNI_ALIGNOF(omnicode_registers_flight_card_t) == OMNI_U_CONST(4)),                                      // | || [A.1] PIN_EB4   ||
    c_reg_hub_pods_pin,                                                                                              // | || [A.1] PIN_EU    ||
    "Floor 3 Hub PODs must lock 8B/2B omnicode_registers_cfg_t and 20B/4B Flight Card"                               // | || [A.1] PIN_EC    ||
);                                                                                                                 // ==| || [A.1] PIN_EE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive 4-Suite Self-Audit) | Z=0 NEVER_FAIL ]--------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Verifies non-null identity ID, staged sealed macro, and all 4 DAR suites cleanly.                   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures negative fault tests, atomic sink canaries & Flight Cards pass before main() exits 0.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Checks OMNI_REGISTERS_HEADER_ID, OMNICODE_TRACK0_BEDROCK_REGISTERS_H & B.1..B.4 with zero heap.     | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (4 suites & header ID clear) | 0=AWAIT (N/A) | -1=ROLLBACK/NULL=HALT (audit false)      | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Non-Destructive Driver Self-Audit Predicate ]------------------------------------------------------ | || [A.2.1] SELF_AU ||
/** @brief Verify non-null identity ID, staged sealed macro, and all 4 DAR suites cleanly. */                        // | || [A.2] DOC_SA    ||
OMNI_NODISCARD static inline bool c_reg_driver_self_audit(void) OMNI_NOEXCEPT {                                      // | || [A.2] FN_SA     ||
  return (OMNI_REGISTERS_HEADER_ID[0] != '\0') && (OMNICODE_TRACK0_BEDROCK_REGISTERS_H == 1)                         // | || [A.2] SA_HDR    ||
      && (c_reg_sec1_always_pass() == OMNI_CREG_PROCEED)                                                             // | || [A.2] SA_S1     ||
      && (c_reg_sec2_never_fail() == OMNI_CREG_PROCEED)                                                              // | || [A.2] SA_S2     ||
      && (c_reg_sec3_invariants() == OMNI_CREG_PROCEED)                                                              // | || [A.2] SA_S3     ||
      && (c_reg_sec4_emergence() == OMNI_CREG_PROCEED);                                                            // ==| || [A.2] SA_S4     ||
}                                                                                                                    // | || [A.2] END_SA    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live 4-Signal Quad Catch/Throw/Tripwire Gate | AUDIT --> CLOSING ]----------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks compile-time OMNI_TRIPWIRE and live 4-Signal Quad gate for Block 5 main() verdict.            | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Maps Floor 3 driver audit verdicts cleanly onto +1/0/-1/-2 so CTest sees exact failure causes.      | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Chains OMNI_TRIPWIRE_GATE, OMNI_THROW_IF, OMNI_CLEAR_IF & OMNI_CATCH_OR over driver self-audit.     | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (4 suites clear) | 0=AWAIT (hold) | -1=ROLLBACK (v==RBK) | NULL=HALT (sa false/HALT)    | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Sealed-Mask Tripwire & Live 4-Signal Quad Driver Gate ]------------------------------- | || [A.3.1] QUAD_GT ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3] WIRE_1    ||
    (OMNI_REG_SEALED == OMNI_U_CONST(1)) && (OMNI_REG_MASK_ALL == OMNI_U_CONST(0x07)),                               // | || [A.3] WIRE_2    ||
    c_reg_driver_sealed_wire,                                                                                        // | || [A.3] WIRE_3    ||
    "Tripwire: Standalone C registers driver must verify Floor 3 0x07 leaf mask & SEALED=1"                          // | || [A.3] WIRE_4    ||
);                                                                                                                 // ==| || [A.3] WIRE_5    ||
/** @brief Evaluate C registers verdict through 4-Signal Quad (+1, 0, -1, -2). */                                    // | || [A.3] DOC_TG    ||
OMNI_NODISCARD static inline int c_reg_triad_gate(enum omnicode_c_reg_verdict v) OMNI_NOEXCEPT {                     // | || [A.3] FN_TG     ||
  OMNI_TRIPWIRE_GATE(c_reg_driver_self_audit(), (int)OMNI_CREG_HALT);                                                // | || [A.3] TG_WIRE   ||
  OMNI_THROW_IF(v == OMNI_CREG_HALT, (int)OMNI_CREG_HALT);                                                           // | || [A.3] TG_HALT   ||
  OMNI_THROW_IF(v == OMNI_CREG_ROLLBACK, (int)OMNI_CREG_ROLLBACK);                                                   // | || [A.3] TG_THROW  ||
  OMNI_CLEAR_IF(v == OMNI_CREG_PROCEED, (int)OMNI_CREG_PROCEED);                                                     // | || [A.3] TG_CLEAR  ||
  return OMNI_CATCH_OR(v == OMNI_CREG_AWAIT, (int)OMNI_CREG_AWAIT, (int)OMNI_CREG_ROLLBACK);                       // ==| || [A.3] TG_CATCH  ||
}                                                                                                                    // | || [A.3] END_TG    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR_MAP | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Maps Floor 3 probe verdicts 1-layer-up to Hub/bedrock boundary & publishes DAR_MAP 1..4 pointers.   | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Localizes Leaf 0 Flight Card, Option 4, sub-word, or RegBank regressions straight to error_codes.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Binds 4-Signal Quad (0xF6/0xF5/0xF4/0xF3) and 4 DAR_MAP entries covering A.1..A.4 cleanly.          | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (Floor 3 clean) | 0=AWAIT (hold) | -1=ROLLBACK (0xF9) | NULL=HALT (0xF3 Z0 lock)        | || [A.4] T4_COND   ||
// || | ---[ A.4.1: 4-Signal Quad Mapping (0xF6 CLEAR / 0xF5 CATCH / 0xF4 THROW / 0xF3 TRIPWIRE) ]--------------------- | || [A.4.1] SIGNALS ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 RBK) | NULL:TRIPWIRE (0xF3 HALT)       | || [A.4] SIG_QUD   ||
// || | ---[ A.4.2: DAR_MAP 1..4 Fault Localization Ledger (data/abi/error_codes/registers.toml T0.F3.*) ]------------- | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=types+bank.h:O.4 | res=R20 | code=T0.F3.TYPES.ERR_DISARMED_Z0_LOCK | 0xF3           | || [A.4] DAR_VFY   ||
// || | DAR_MAP 2: sec=A.2 | target=table.h:B.2      | res=R10 | code=T0.F3.TABLE.ERR_DISARMED_Z0_LOCK | 0xF3           | || [A.4] DAR_VAL   ||
// || | DAR_MAP 3: sec=A.3 | target=regs.h:O.3..A.2  | res=R15 | code=T0.F3.REGISTERS.ERR_FLOOR3_SEAL | 0xF3            | || [A.4] DAR_ASR   ||
// || | DAR_MAP 4: sec=A.4 | target=regs.h:dag_gate  | res=R5  | code=T0.F3.REGISTERS.ERR_INCOHERENT_MASK | 0xF9        | || [A.4] DAR_EMR   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Summary (Valid vs Sound Verdict) | Z=0 PROOF ]-------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes A.1..A.4 driver verification into a single VALID + SOUND Proof Sheet for Block 5.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Confirms static pins, Leaf 0 Flight Cards, Option 4, lanes & RegBank smoke converge before exit 0.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Publishes live PROOF_SHEET verdict bound to C.3 PROOF_CARD and C.1 omni_c_reg_test_is_ready().      | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid + Sound Convergence Proof Sheet ]------------------------------------------------------------ | || [A.5.1] SHEET   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & @audit_contract Handshake (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms standalone registers, 54 Pronoun + Alias names & Flight Cards pass in C/C++.  : || [A.6] HUMAN     ||
// ||   : For Systems Programmers & Architects: External SOUND Floor 3 DAR cell locking 14 static pins, 1 tripwire,     : || [A.6] ENGINE    ||
// ||   :   4-Signal Quad gating & DAR_MAP across all 6 strict C99..C23 & C++20..23 compiler tiers.                     : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_probe | domain=tests | subsystems=4 | archetype=c_test_driver                         : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=15 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | signal_quad=true | t4_tripwires=true | t4_conditions=true                : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true                : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ bounds_checked=true | dar_cell=true | zero_heap=true | non_destructive=true                  : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ no_leak=true | omni_null=true                                                                : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY+EXEC | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=c_probe | role=test_driver | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------------------+ || [C.0] INDEX     ||
// || | - [class]   c_probe      : Standalone Floor 3 polyglot probe closing (PLAY->PROJECT->RECORD->COMMIT->WITNESS).  | || [C.0] CLASS     ||
// || | - [C.1]     [PLAY] [EXEC]: omni_c_reg_test_is_ready() & main() emitting TRACK0_C_REGISTERS_OK rev=5 mask=0x07.  | || [C.0] ITEM_1    ||
// || | - [C.2]     [PROJECT]    : 4 Safe-Stop T4 exits (Macro CPI- : Micro -SI) & Double/Triple-Rail reverse walk.     | || [C.0] ITEM_2    ||
// || | - [C.3]     [RECORD]     : PROOF_CARD, OMNI_C_REG_DRIVER_ID & OMNI_C_REG_TEST_SEALED completion latch.          | || [C.0] ITEM_3    ||
// || | - [C.4]     [COMMIT]     : Commit Gate Law (pass_on/rest; non-zero exit on fault) & @closing_contract.          | || [C.0] ITEM_4    ||
// || | - [C.5]     [WITNESS]    : Dual-Audience WHY, 4 twin-rail witnesses & ALGO-02 V2 Triadic 3rd Key.               | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Readiness Probe & Standalone Polyglot Entrypoint | Z=+1 EXECUTION ]----------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Exports omni_c_reg_test_is_ready() and main() gating all 4 suites + Leaf 0 & Hub readiness.         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives CTest and tests/system/bedrock/registers.rs one deterministic PASS/FAIL stdout witness token. | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Calls c_reg_triad_gate(PROCEED) & readiness probe, returning 0 on +1:PROCEED else 1.                | || [C.1] DOC_HOW   ||
/** @brief Live Block 5 probe proving Floor 3 0x07 mask, SEALED=1, Leaves 0..2 & Hub ready. */                       // | || [C.1] DOC_RDY   ||
OMNI_NODISCARD static inline bool omni_c_reg_test_is_ready(void) OMNI_NOEXCEPT {                                     // | || [C.1] FN_RDY    ||
  return (OMNI_REG_ACTIVE_MASK == OMNI_REG_MASK_ALL)                                                                 // | || [C.1] RDY_1     ||
      && (OMNI_REG_SEALED == OMNI_U_CONST(1))                                                                        // | || [C.1] RDY_2     ||
      && omni_reg_types_is_ready() && omni_reg_bank_is_ready()                                                       // | || [C.1] RDY_3A    ||
      && omni_reg_table_is_ready() && omni_registers_self_audit()                                                    // | || [C.1] RDY_3B    ||
      && omni_registers_is_ready();                                                                                // ==| || [C.1] RDY_3C    ||
}                                                                                                                    // | || [C.1] END_RDY   ||
/** @brief Execute standalone Floor 3 C/C++ probe across 6 staged passes & 4 DAR suites. */                          // | || [C.1] DOC_MAIN  ||
int main(void) {                                                                                                     // | || [C.1] MAIN_FN   ||
  if ((c_reg_triad_gate(OMNI_CREG_PROCEED) != (int)OMNI_CREG_PROCEED)                                                // | || [C.1] GATE_CK1  ||
      || !omni_c_reg_test_is_ready()) {                                                                              // | || [C.1] GATE_CK2  ||
    (void)printf("TRACK0_C_REGISTERS_FAIL gate=-2\n");                                                               // | || [C.1] ERR_PRN   ||
    return 1;                                                                                                        // | || [C.1] ERR_RET   ||
  }                                                                                                                  // | || [C.1] END_CHK   ||
  (void)printf(                                                                                                      // | || [C.1] OK_PRN1   ||
      "TRACK0_C_REGISTERS_OK rev=%u mask=0x%02X slots=%u tokens=%u\n",                                               // | || [C.1] OK_PRN2   ||
      (unsigned)OMNI_REG_INTERFACE_REV,                                                                              // | || [C.1] OK_PRN3   ||
      (unsigned)OMNI_REG_ACTIVE_MASK,                                                                                // | || [C.1] OK_PRN4   ||
      (unsigned)OMNI_REG_SLOTS_TOTAL,                                                                                // | || [C.1] OK_PRN5   ||
      (unsigned)OMNI_REG_TOKEN_ROSTER_COUNT);                                                                        // | || [C.1] OK_PRN6   ||
  return 0;                                                                                                          // | || [C.1] OK_RET    ||
}                                                                                                                    // | || [C.1] END_MAIN  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 outcomes and couples Macro CPI- clarity with Micro -SI driver control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CTest distinguishes partial 0:AWAIT holds from -1:ROLLBACK failures or NULL:HALT aborts.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 documents Double-Rail CPI-<->-SI & Triple-Rail reverse walk.        | || [C.2] DOC_HOW   ||
// || | - proceed_pos1  : +1:PROCEED  ( 6 staged passes 0x00..0x07, Leaf 0 Flight Cards & 6 C/C++ probes exit 0 )       | || [C.2] POS_1     ||
// || | - await_0       : 0:AWAIT     ( Partial stage {0x00, 0x01, 0x03} or fallback/narrowed policy holds calmly )     | || [C.2] POS_2     ||
// || | - rollback_neg1 : -1:ROLLBACK ( Any slot/token, Option 4, sub-word, canary, or mask fault exits 1 cleanly )     | || [C.2] POS_3     ||
// || | - halt_null     : NULL:HALT   ( Static ABI pin, tripwire, or Z0 lock/void self-audit breach exits non-0 )       | || [C.2] POS_4     ||
// || | - double_rail   : Macro CPI- (+1:CLEAR..NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) across Leaf 0 & Hub.   | || [C.2] DBL_RL    ||
// || | - triple_rail   : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler.         | || [C.2] TRP_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Driver Identity & Completion Latch | Z=0 RECORD ]---------------------------------+ || [C.3] RECORD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3, B.4] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                         | || [C.3] PC_REF    ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | BATONS=[ctest:floor3_registers, tests/common/mod.rs, system/bedrock/registers]| || [C.3] PC_BAT    ||
/** @brief Canonical Track 0 Floor 3 standalone registers probe identity matching Block 1 @id. */                    // | || [C.3] DOC_ID    ||
#define OMNI_C_REG_DRIVER_ID "omnicode.track0.tests.unit.bedrock.c_registers"                                        // | || [C.3] SEAL_ID   ||
/** @brief Preserved legacy identity alias matching OMNI_C_REG_DRIVER_ID. */                                         // | || [C.3] DOC_LID   ||
#define OMNI_C_REG_TEST_ID OMNI_C_REG_DRIVER_ID                                                                      // | || [C.3] SEAL_LID  ||
/** @brief Compile-time standalone Floor 3 driver Block 5 completion latch (1 = sealed). */                          // | || [C.3] DOC_SL    ||
#define OMNI_C_REG_TEST_SEALED OMNI_U_CONST(1)                                                                       // | || [C.3] SEAL_FLAG ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Exits 0 strictly on +1:PROCEED (0x07 sealed & 4 suites clear); exits 1 on -1:ROLLBACK/NULL:HALT.  : || [C.4] LAW_1     ||
// ||   : @closing_contract class=c_probe | archetype=c_test_driver | role=test_driver | seal_macro=true                : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=false | extern_c_close=false           : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=main_exec | commit_mode=pass_on | witness_states=4            : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | no_leak=true                            : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Prints clear one-line confirmation once staged registers, 54 names & Cards pass.       : || [C.5] HUMAN     ||
// ||   : WHY Systems Programmers & Consumers: Returns exit 0 and TRACK0_C_REGISTERS_OK to CTest and Rust harnesses.    : || [C.5] ENGINE    ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 6 standards, 6 passes & Leaf 0 + RegBank checks clear.       : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR/CATCH:AWAIT; partial stage or fallback policy held calmly.            : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- THROW:ROLLBACK; slot, Option 4, lane, canary, or mask fault exits 1 cleanly.: || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; static pin, tripwire, or Z0 lock self-audit breach aborted run.  : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Nehemiah 7:39 (open:WEB) [C51.68[-+00+]]                                                 : || [C.5] THIRD_REF ||
// ||   :   "The priests: The children of Jedaiah, of the house of Jeshua, nine hundred seventy-three."                 : || [C.5] THIRD_L1  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
