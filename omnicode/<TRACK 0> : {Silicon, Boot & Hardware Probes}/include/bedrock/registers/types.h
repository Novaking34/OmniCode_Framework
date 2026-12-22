// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 3 Leaf 0 Reg Types        | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 54 tokens, Option 4, seams & invariants. | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Floor 3 Leaf 0 brief.   | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/registers/types.h                  | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.registers.types.h                                                        | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 3 Leaf 0 (27-Slot Tribble Bounds, 54-Token Enums & Option 4 Geometry)    | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_registers_leaf_0                                                         | || [M.2] KIND      ||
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
// || | @system        OmniCode Track 0 Silicon ABI (-13..0..+13 Signed Tribble Registers)                              | || [M.4] SYSTEM    ||
// || | @role          ASM-Safe 27-Slot Pins, 54-Token Pronoun+Alias Enum, Option 4 -8/-7 & 8B/20B Twin-Rail Cards      | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 3 Leaf 0 Register Types Foundation)     | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | c99..c23 + c++11..23 | asm_safe                     | || [M.5] PROFILE   ||
// || | @scale         O(1) slot/offset/plane/privilege/sub-word mapping across 27 signed slots & 54 canonical tokens   | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_pod | asm_safe                                                      | || [EXT] FORMAT    ||
// || | @width_ladder  4b/8b/16b/32b sub-word (Zero-Upper default) | 64b Word64 | 128b pair128 | 208B RegBank <= 256B   | || [EXT] LADDER    ||
// || | @envelope      -13..0..+13 (27=3^3) | 54 tokens | Opt4 -8 cap48 / -7 bus | MODE=0x08..0x0F | BATON=0x01         | || [EXT] ENVELOPE  ||
// || | @tags          domain:registers subsystem:types subsystems:3 class:c_header floor:3 leaf:0                      | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h (0xFF), cells.h (0x04), codes.h (0x01), trit.h (0x0F) | out: bank/table/registers  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. Zero libc & zero scan/ dep; dogfoods prelude.h (width/order/bytes/bits) & trit.h cleanly.     | || [M.6] INVAR 2   ||
// || |                3. 27 signed tribble slots == 3^3; 54 Pronoun+Alias tokens; Z0 unbacked; Opt4 -8 cap48/-7 bus.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 16:15                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "In the light of the king's countenance is life; and his favour is as a cloud of the latter rain."          : || [Z:-1] ANCHOR   ||
// ||   : @scripture_web John 3:21                                                                                      : || [Z:-1] WEB (+1) ||
// ||   :   "But he who does the truth comes to the light, that his works may be revealed, that they have been done"    : || [Z:-1] LIGHT    ||
// ||   :   "in God."                                                                                                   : || [Z:-1] LIGHT+   ||
// ||   : @principle     Lock balanced 27-slot register bounds and plane enums ahead of RegBank storage                 : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:d9a78cc6f7b288c0de59b82d:89f24b9af78c95dd0580f5ce85c02e03d37ad31f7fd13ac5      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names all 27 CPU pockets (-13..0..+13) using 27 primary pronouns paired 1:1 with     : || [M.8] HUMAN     ||
// ||   :     27 functional aliases, plus clear safety rules for guest vs supervisor writes and sub-word register edits.: || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 3 Leaf 0 exporting ASM-safe 208B/256B RegBank bounds,    : || [M.8] ENGINE    ||
// ||   :     54-token enums, Option 4 -8 cap48/-7 bus pins, Zero-Upper sub-word helpers & 8B/20B Twin-Rail Cards.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 27-slot/54-token bounds, Option 4 -8/-7 split, W^X & V2 seal locked; yielding X -> Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 27-Slot Bounds & 54-Token Enums   | [Z:+1] THRESH  || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 3 Leaf 0 Register Types Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]--+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 3 Leaf 0 types leaf.    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Floor 0/1/2A/2C Intake       : Includes prelude (0xFF), cells (0x04), codes (0x01), trit (0x0F) C++. | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 27-slot 208B/256B geometry, Opt4 -8/-7, modes, PODs & probes.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 7 clamped valves, 54-token enums & 8B/20B Twin-Rail PODs.| || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience pocket/ABI model + verified class=c_header posture.     | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 3 Leaf 0 once-guard matched at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across bank.h/table.h/registers.h while giving clangd one clean doc root.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_REGISTERS_TYPES_H outside !__ASSEMBLER__ for GAS .S assembly parity.  | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 3 Leaf 0 signed tribble bounds, 54-token enums & Option 4 ABI. */                     // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_REGISTERS_TYPES_H                                                                    // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_REGISTERS_TYPES_H                                                                  // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Floor 0/1/2A/2C Intake (Prelude, Cells, Codes, Trit) & Extern-C Baton | Z=0 FIREWALL ]-----------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude (0xFF), cells (0x04), codes (0x01), trit (0x0F) & opens extern "C" under !__ASSEMBLER.| || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Floor 3 -> Floors 0/1/2A/2C, zero scan/) keeping GAS .S pure.         | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes all four upstream headers before !__ASSEMBLER__ so ASM inherits 512B sector & Tribble3.    | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/chassis/cells.h"                                                                                   // | || [O.2] CELLS     ||
#include "bedrock/sentinels/codes.h"                                                                                 // | || [O.2] CODES     ||
#include "bedrock/trit/trit.h"                                                                                       // | || [O.2] TRIT      ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 27-Slot RegBank, Option 4, Mode & Probe Axioms | Z=0 AXIOMS ]--------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 27 slots (-13..0..+13), 208B/256B bank, Opt4 -8/-7, modes, batons, POD sizes & probes. | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps register geometry immutable across ASM, C99..C23 & C++11..23 with zero magic literals in B.x. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe bank/slot/Option-4/mode axioms; O.3.2 mirrors hoverable enums, masks & probes.  | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, 27-Slot Geometry, Option 4, Mode & Baton Pins ]----------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 3 Leaf 0 Register Types ABI interface revision pin (Rev 5). */                            // | || [O.3.1] DOC_REV ||
#define OMNI_REG_TYPES_INTERFACE_REV OMNI_U_CONST(5)                                                               // ==| || [PIN] REV=5     ||
#ifndef OMNI_REGISTERS_INTERFACE_REV                                                                                 // | || [O.3.1] CHK_RRV ||
/** @brief Track 0 Floor 3 registers module ABI revision pinned to Rev 5. */                                         // | || [O.3.1] DOC_RRV ||
#define OMNI_REGISTERS_INTERFACE_REV OMNI_REG_TYPES_INTERFACE_REV                                                  // ==| || [PIN] RG_REV5   ||
#endif /* OMNI_REGISTERS_INTERFACE_REV */                                                                            // | || [O.3.1] END_RRV ||
#if (OMNI_REGISTERS_INTERFACE_REV != OMNI_REG_TYPES_INTERFACE_REV)                                                   // | || [O.3.1] CLM_RRV ||
#error "O.3 OMNI_REGISTERS_INTERFACE_REV diverged from OMNI_REG_TYPES_INTERFACE_REV (5)"                             // | || [O.3.1] ERR_RRV ||
#endif                                                                                                               // | || [O.3.1] END_CRV ||
/** @brief Minimum signed tribble register address (-13 / E-13 / --- / us / power). */                               // | || [O.3.1] DOC_AMN ||
#define OMNI_REG_ADDR_MIN (-13)                                                                                      // | || [PIN] MIN=-13   ||
/** @brief Maximum signed tribble register address (+13 / X+13 / +++ / we / link). */                                // | || [O.3.1] DOC_AMX ||
#define OMNI_REG_ADDR_MAX 13                                                                                         // | || [PIN] MAX=+13   ||
/** @brief Total architectural register slots across -13..0..+13 (27 == 3^3). */                                     // | || [O.3.1] DOC_TOT ||
#define OMNI_REG_SLOTS_TOTAL OMNI_U_CONST(27)                                                                      // ==| || [PIN] SLOTS=27  ||
/** @brief Stored RAM-backed 64-bit register slots inside RegBank (26, excluding Z0). */                             // | || [O.3.1] DOC_STR ||
#define OMNI_REG_STORED_SLOTS OMNI_U_CONST(26)                                                                       // | || [PIN] STOR=26   ||
/** @brief Architectural index of the unbacked center equilibrium zero sink (0). */                                  // | || [O.3.1] DOC_Z0  ||
#define OMNI_REG_ZERO_SINK_INDEX 0                                                                                   // | || [PIN] Z0=0      ||
/** @brief Number of positive execution & pronoun register slots (+1..+13 = 13). */                                  // | || [O.3.1] DOC_EXC ||
#define OMNI_REG_EXEC_COUNT OMNI_U_CONST(13)                                                                         // | || [PIN] EXEC=13   ||
/** @brief Number of negative silicon CSR register slots (-1..-8 = 8). */                                            // | || [O.3.1] DOC_CRC ||
#define OMNI_REG_CSR_COUNT OMNI_U_CONST(8)                                                                           // | || [PIN] CSR=8     ||
/** @brief Number of negative reserved extension register slots (-9..-13 = 5). */                                    // | || [O.3.1] DOC_EXT ||
#define OMNI_REG_EXT_COUNT OMNI_U_CONST(5)                                                                           // | || [PIN] EXT=5     ||
/** @brief Highest signed CSR plane register index (-1 / that / ground). */                                          // | || [O.3.1] DOC_CMX ||
#define OMNI_REG_CSR_INDEX_MAX (-1)                                                                                  // | || [PIN] CSR_MX=-1 ||
/** @brief Lowest signed CSR plane register index (-8 / whose / rights). */                                          // | || [O.3.1] DOC_CMN ||
#define OMNI_REG_CSR_INDEX_MIN (-8)                                                                                  // | || [PIN] CSR_MN=-8 ||
/** @brief Highest signed extension plane register index (-9 / any / irq). */                                        // | || [O.3.1] DOC_EMX ||
#define OMNI_REG_EXT_INDEX_MAX (-9)                                                                                  // | || [PIN] EXT_MX=-9 ||
/** @brief Lowest signed extension plane register index (-13 / us / power). */                                       // | || [O.3.1] DOC_EMN ||
#define OMNI_REG_EXT_INDEX_MIN (-13)                                                                                 // | || [PIN] EXT_M=-13 ||
/** @brief Bit width of every stored Track 0 register word (64 bits). */                                             // | || [O.3.1] DOC_WBT ||
#define OMNI_REG_WORD_BITS OMNI_U_CONST(64)                                                                          // | || [PIN] BITS=64   ||
/** @brief Byte width of every stored Track 0 register word (8 bytes). */                                            // | || [O.3.1] DOC_WBY ||
#define OMNI_REG_WORD_BYTES OMNI_U_CONST(8)                                                                          // | || [PIN] BYTES=8   ||
/** @brief Exact packed RegBank footprint in bytes (26 * 8 = 208B). */                                               // | || [O.3.1] DOC_RBS ||
#define OMNI_REGBANK_SIZE_BYTES OMNI_U_CONST(208)                                                                  // ==| || [PIN] RB_208B   ||
/** @brief Aligned SRAM RegBank cache-line envelope in bytes (256B; 208B < 256B <= 512B). */                         // | || [O.3.1] DOC_ABK ||
#define OMNI_REG_ALIGNED_BANK_BYTES OMNI_U_CONST(256)                                                                // | || [PIN] ALN_256B  ||
/** @brief Byte offset of positive execution plane (+1..+13) inside RegBank (0). */                                  // | || [O.3.1] DOC_EXO ||
#define OMNI_REGBANK_EXEC_OFFSET OMNI_U_CONST(0)                                                                     // | || [PIN] EXEC_OFF  ||
/** @brief Byte size of positive execution plane inside RegBank (13 * 8 = 104B). */                                  // | || [O.3.1] DOC_EXS ||
#define OMNI_REGBANK_EXEC_SIZE_BYTES OMNI_U_CONST(104)                                                               // | || [PIN] EXEC_104B ||
/** @brief Byte offset of negative silicon CSR plane (-1..-8) inside RegBank (104). */                               // | || [O.3.1] DOC_CRO ||
#define OMNI_REGBANK_CSR_OFFSET OMNI_U_CONST(104)                                                                    // | || [PIN] CSR_OFF   ||
/** @brief Byte size of negative silicon CSR plane inside RegBank (8 * 8 = 64B). */                                  // | || [O.3.1] DOC_CRS ||
#define OMNI_REGBANK_CSR_SIZE_BYTES OMNI_U_CONST(64)                                                                 // | || [PIN] CSR_64B   ||
/** @brief Byte offset of negative extension plane (-9..-13) inside RegBank (168). */                                // | || [O.3.1] DOC_ETO ||
#define OMNI_REGBANK_EXT_OFFSET OMNI_U_CONST(168)                                                                    // | || [PIN] EXT_OFF   ||
/** @brief Byte size of negative extension plane inside RegBank (5 * 8 = 40B). */                                    // | || [O.3.1] DOC_ETS ||
#define OMNI_REGBANK_EXT_SIZE_BYTES OMNI_U_CONST(40)                                                                 // | || [PIN] EXT_40B   ||
/** @brief Combined byte size of negative CSR + extension planes (104B). */                                          // | || [O.3.1] DOC_NGS ||
#define OMNI_REGBANK_NEG_SIZE_BYTES OMNI_U_CONST(104)                                                                // | || [PIN] NEG_104B  ||
/* OMNI_SECTOR_SIZE_BYTES (512B) is canonically owned by Floor 1 chassis/cells.h. */                                 // | || [O.3.1] SEC_FL1 ||
/** @brief Full 13-bit positive execution slot mask covering +1..+13 (bit k = idx - 1, 0x1FFF). */                   // | || [O.3.1] DOC_EMK ||
#define OMNI_REG_EXEC_MASK_ALL OMNI_U_CONST(0x1FFF)                                                                // ==| || [PIN] EXEC_1FFF ||
/** @brief Callee-saved ABI frame/link slots (+1,+2,+3,+13: this/mine/ours/we = 0x1007). */                          // | || [O.3.1] DOC_CLM ||
#define OMNI_REG_CALLEE_SAVED_MASK OMNI_U_CONST(0x1007)                                                            // ==| || [PIN] CL_1007   ||
/** @brief Caller-saved ABI scratch/arg/state/flow slots (+4..+12: it..which = 0x0FF8). */                           // | || [O.3.1] DOC_CRM ||
#define OMNI_REG_CALLER_SAVED_MASK OMNI_U_CONST(0x0FF8)                                                            // ==| || [PIN] CR_0FF8   ||
/** @brief Count of callee-saved positive execution slots (+1,+2,+3,+13 = 4). */                                     // | || [O.3.1] DOC_CLC ||
#define OMNI_REG_CALLEE_SAVED_COUNT OMNI_U_CONST(4)                                                                  // | || [PIN] CL_CNT=4  ||
/** @brief Count of caller-saved positive execution slots (+4..+12 = 9). */                                          // | || [O.3.1] DOC_CRC2||
#define OMNI_REG_CALLER_SAVED_COUNT OMNI_U_CONST(9)                                                                  // | || [PIN] CR_CNT=9  ||
/** @brief Zero-page sector slice reserved for Floor 4B OMNI05LM boot handoff POD (64B). */                          // | || [O.3.1] DOC_ZPH ||
#define OMNI_REG_ZERO_PAGE_HANDOFF_BYTES OMNI_U_CONST(64)                                                            // | || [PIN] ZP_HND64  ||
/** @brief Zero-page sector slice reserved for Floor 4A HalBusDescriptor POD (64B). */                               // | || [O.3.1] DOC_ZPB ||
#define OMNI_REG_ZERO_PAGE_HAL_BUS_BYTES OMNI_U_CONST(64)                                                            // | || [PIN] ZP_BUS64  ||
/** @brief Zero-page sector slice reserved for Floor 4A BodyCapabilities POD (128B). */                              // | || [O.3.1] DOC_ZPC ||
#define OMNI_REG_ZERO_PAGE_BODY_CAPS_BYTES OMNI_U_CONST(128)                                                         // | || [PIN] ZP_CAP128 ||
/** @brief Number of symmetric register polarity planes (center, +exec, -csr, -ext). */                              // | || [O.3.1] DOC_PLC ||
#define OMNI_REG_PLANE_COUNT OMNI_U_CONST(4)                                                                         // | || [PIN] PLANES=4  ||
/** @brief Option 4 fixed signed slot index for HalBusDescriptor SRAM pointer (@-7 them/bus). */                     // | || [O.3.1] DOC_OB7 ||
#define OMNI_REG_OPTION4_BUS_SLOT (-7)                                                                             // ==| || [PIN] OPT4_BUS  ||
/** @brief Option 4 fixed signed slot index for 48-bit CPU capability mask (@-8 whose/rights). */                    // | || [O.3.1] DOC_OC8 ||
#define OMNI_REG_OPTION4_RIGHTS_SLOT (-8)                                                                          // ==| || [PIN] OPT4_CAP  ||
/** @brief Architectural signed CSR slot index for @-3 its/local topology word (-3). */                              // | || [O.3.1] DOC_CS3 ||
#define OMNI_REG_CSR_ITS_LOCAL (-3)                                                                                // ==| || [PIN] CSR_M3    ||
/** @brief Architectural signed CSR slot index for @-6 yourself/clock monotonic word (-6). */                        // | || [O.3.1] DOC_CS6 ||
#define OMNI_REG_CSR_YOURSELF_CLOCK (-6)                                                                           // ==| || [PIN] CSR_M6    ||
/** @brief Bit shift for cpu_slot_u16 inside @-3 its/local packed 64b CSR word (16). */                              // | || [O.3.1] DOC_LCP ||
#define OMNI_REG_ITS_LOCAL_CPU_SHIFT OMNI_U_CONST(16)                                                                // | || [PIN] LCP_SH16  ||
/** @brief Bit shift for apic_u16 inside @-3 its/local packed 64b CSR word (32). */                                  // | || [O.3.1] DOC_LAP ||
#define OMNI_REG_ITS_LOCAL_APIC_SHIFT OMNI_U_CONST(32)                                                               // | || [PIN] LAP_SH32  ||
/** @brief Bit shift for smt_u8 inside @-3 its/local packed 64b CSR word (48). */                                    // | || [O.3.1] DOC_LSM ||
#define OMNI_REG_ITS_LOCAL_SMT_SHIFT OMNI_U_CONST(48)                                                                // | || [PIN] LSM_SH48  ||
/** @brief Bit shift for numa_u8 inside @-3 its/local packed 64b CSR word (56). */                                   // | || [O.3.1] DOC_LNM ||
#define OMNI_REG_ITS_LOCAL_NUMA_SHIFT OMNI_U_CONST(56)                                                               // | || [PIN] LNM_SH56  ||
/** @brief 8-bit field mask for @-3 its/local numa_u8 & smt_u8 lanes (0xFF). */                                      // | || [O.3.1] DOC_LM8 ||
#define OMNI_REG_ITS_LOCAL_U8_MASK OMNI_U_CONST(0xFF)                                                                // | || [PIN] LCL_M8    ||
/** @brief 16-bit field mask for @-3 its/local apic/cpu/flags lanes (0xFFFF). */                                     // | || [O.3.1] DOC_LM6 ||
#define OMNI_REG_ITS_LOCAL_U16_MASK OMNI_U_CONST(0xFFFF)                                                             // | || [PIN] LCL_M16   ||
/** @brief @-3 its/local flag bit 0: logical CPU online (0x0001). */                                                 // | || [O.3.1] DOC_LF0 ||
#define OMNI_REG_ITS_LOCAL_FLAG_ONLINE OMNI_U_CONST(0x0001)                                                          // | || [PIN] LFL_ON    ||
/** @brief @-3 its/local flag bit 1: bootstrap processor BSP (0x0002). */                                            // | || [O.3.1] DOC_LF1 ||
#define OMNI_REG_ITS_LOCAL_FLAG_BSP OMNI_U_CONST(0x0002)                                                             // | || [PIN] LFL_BSP   ||
/** @brief @-3 its/local flag bit 2: performance P-core class (0x0004). */                                           // | || [O.3.1] DOC_LF2 ||
#define OMNI_REG_ITS_LOCAL_FLAG_PCORE OMNI_U_CONST(0x0004)                                                           // | || [PIN] LFL_PCR   ||
/** @brief Valid low-byte flags mask for @-3 its/local (bits 8..15 must stay zero: 0x00FF). */                       // | || [O.3.1] DOC_LFM ||
#define OMNI_REG_ITS_LOCAL_FLAG_MASK OMNI_U_CONST(0x00FF)                                                            // | || [PIN] LFL_MSK   ||
/** @brief Low 48-bit monotonic tick field width inside @-6 yourself/clock CSR word (48). */                         // | || [O.3.1] DOC_YCB ||
#define OMNI_REG_YCLK_TICKS_BITS OMNI_U_CONST(48)                                                                    // | || [PIN] YCK_B48   ||
/** @brief Bit shift for 16-bit clock flags inside @-6 yourself/clock CSR word (48). */                              // | || [O.3.1] DOC_YCS ||
#define OMNI_REG_YCLK_FLAGS_SHIFT OMNI_U_CONST(48)                                                                   // | || [PIN] YCK_SH48  ||
/** @brief 48-bit mask isolating monotonic tick lane inside @-6 yourself/clock. */                                   // | || [O.3.1] DOC_YCM ||
#define OMNI_REG_YCLK_TICKS_MASK ((((uint64_t)1U) << OMNI_REG_YCLK_TICKS_BITS) - (uint64_t)1U)                       // | || [PIN] YCK_M48   ||
/** @brief @-6 yourself/clock flag bit 0: monotonic clock active (0x0001). */                                        // | || [O.3.1] DOC_YF0 ||
#define OMNI_REG_YCLK_FLAG_MONOTONIC OMNI_U_CONST(0x0001)                                                            // | || [PIN] YFL_MON   ||
/** @brief @-6 yourself/clock flag bit 1: tick frequency calibrated (0x0002). */                                     // | || [O.3.1] DOC_YF1 ||
#define OMNI_REG_YCLK_FLAG_CALIBRATED OMNI_U_CONST(0x0002)                                                           // | || [PIN] YFL_CAL   ||
/** @brief @-6 yourself/clock flag bit 2: Sabbath epoch marker active (0x0004). */                                   // | || [O.3.1] DOC_YF2 ||
#define OMNI_REG_YCLK_FLAG_SABBATH_EPOCH OMNI_U_CONST(0x0004)                                                        // | || [PIN] YFL_SAB   ||
/** @brief Valid low-byte flags mask for @-6 yourself/clock (bits 8..15 must stay zero: 0x00FF). */                  // | || [O.3.1] DOC_YFM ||
#define OMNI_REG_YCLK_FLAG_MASK OMNI_U_CONST(0x00FF)                                                                 // | || [PIN] YFL_MSK   ||
/** @brief Active low capability-rights bit width inside @-8 whose/rights (48 bits). */                              // | || [O.3.1] DOC_C48 ||
#define OMNI_REG_CAP48_BITS OMNI_U_CONST(48)                                                                         // | || [PIN] CAP48=48  ||
/** @brief Reserved high bits [48..63] inside @-8 whose/rights that must stay zero (16 bits). */                     // | || [O.3.1] DOC_C16 ||
#define OMNI_REG_CAP48_RESERVED_BITS OMNI_U_CONST(16)                                                                // | || [PIN] CAP_RSV16 ||
/** @brief Minimum L1/L2 cacheline width rung for RegBank stride geometry (32 B). */                                 // | || [O.3.1] DOC_C32 ||
#define OMNI_REG_CACHELINE_MIN_BYTES OMNI_U_CONST(32)                                                                // | || [PIN] CL_MIN=32 ||
/** @brief Ideal workstation L1/L2 cacheline width rung for AlignedRegBank isolation (64 B). */                      // | || [O.3.1] DOC_C64 ||
#define OMNI_REG_CACHELINE_IDEAL_BYTES OMNI_U_CONST(64)                                                              // | || [PIN] CL_IDL=64 ||
/** @brief Maximum wide L1/L2 cacheline width rung for RegBank stride geometry (128 B). */                           // | || [O.3.1] DOC_C12 ||
#define OMNI_REG_CACHELINE_MAX_BYTES OMNI_U_CONST(128)                                                               // | || [PIN] CL_MAX=12 ||
/** @brief Tail padding bytes elevating 208B RegBank to 256B (4 * 64B) SMP stride (48 B). */                         // | || [O.3.1] DOC_P48 ||
#define OMNI_REG_BANK_PAD_IDEAL_BYTES OMNI_U_CONST(48)                                                               // | || [PIN] PAD=48B   ||
/** @brief Minimum 32B-aligned RegBank cache stride in bytes (7 * 32 = 224 B). */                                    // | || [O.3.1] DOC_S22 ||
#define OMNI_REG_BANK_STRIDE_MIN_BYTES OMNI_U_CONST(224)                                                             // | || [PIN] STR=224B  ||
/** @brief Ideal 64B/128B-aligned RegBank SMP cache stride in bytes (256 B). */                                      // | || [O.3.1] DOC_S25 ||
#define OMNI_REG_BANK_STRIDE_IDEAL_BYTES OMNI_U_CONST(256)                                                           // | || [PIN] STR=256B  ||
/** @brief Minimum 32B cachelines spanning one 208B RegBank (7 lines = 224 B). */                                    // | || [O.3.1] DOC_CL7 ||
#define OMNI_REG_BANK_CACHELINES_MIN OMNI_U_CONST(7)                                                                 // | || [PIN] CLINES=7  ||
/** @brief Ideal 64B cachelines spanning one 208B RegBank (4 lines = 256 B). */                                      // | || [O.3.1] DOC_CL4 ||
#define OMNI_REG_BANK_CACHELINES_IDEAL OMNI_U_CONST(4)                                                               // | || [PIN] CLINES=4  ||
/** @brief Wide 128B cachelines spanning one 208B RegBank (2 lines = 256 B). */                                      // | || [O.3.1] DOC_CL2 ||
#define OMNI_REG_BANK_CACHELINES_MAX OMNI_U_CONST(2)                                                                 // | || [PIN] CLINES=2  ||
/** @brief Physical 6-transistor CMOS SRAM cell factor per register storage bit (6). */                              // | || [O.3.1] DOC_6TB ||
#define OMNI_REG_BANK_SRAM_6T_PER_BIT OMNI_U_CONST(6)                                                                // | || [PIN] SRAM_6T=6 ||
/** @brief Total 6T SRAM transistors backing one 208B RegBank (208 * 8 * 6 = 9984). */                               // | || [O.3.1] DOC_998 ||
#define OMNI_REG_BANK_SRAM_6T_TRANSISTORS OMNI_U_CONST(9984)                                                         // | || [PIN] SRAM=9984 ||
/** @brief Required byte alignment for Option 4 @-7 them/bus SRAM HalBusDescriptor ptr (8 B). */                     // | || [O.3.1] DOC_BA8 ||
#define OMNI_REG_BUS_PTR_ALIGN_BYTES OMNI_U_CONST(8)                                                                 // | || [PIN] BUS_ALN=8 ||
/** @brief Distinct register write privilege modes (guest=0, supervisor=1). */                                       // | || [O.3.1] DOC_PRV ||
#define OMNI_REG_PRIV_MODE_COUNT OMNI_U_CONST(2)                                                                     // | || [PIN] PRIV=2    ||
/** @brief Distinct sub-word write policies (merge=0, zero_upper=1). */                                              // | || [O.3.1] DOC_SWM ||
#define OMNI_REG_SUBWORD_MODE_COUNT OMNI_U_CONST(2)                                                                  // | || [PIN] SUBW=2    ||
/** @brief Paired adjacent-register wide lane width in bits (2 * 64 = 128 bits). */                                  // | || [O.3.1] DOC_P12 ||
#define OMNI_REG_PAIR128_BITS OMNI_U_CONST(128)                                                                      // | || [PIN] PAIR=128  ||
/** @brief Total canonical register tokens (27 primary pronouns + 27 functional aliases = 54). */                    // | || [O.3.1] DOC_TOK ||
#define OMNI_REG_TOKEN_ROSTER_COUNT OMNI_U_CONST(54)                                                               // ==| || [PIN] TOKENS=54 ||
/** @brief Signed sentinel returned by omni_reg_canonical_slot on out-of-range index (-1). */                        // | || [O.3.1] DOC_SIV ||
#define OMNI_REG_SLOT_INVALID (-1)                                                                                   // | || [PIN] SLOT_IV   ||
/** @brief Signed offset returned by omni_reg_storage_offset for unbacked Z0 center sink (-1). */                    // | || [O.3.1] DOC_OUV ||
#define OMNI_REG_OFFSET_UNBACKED (-1)                                                                                // | || [PIN] OFF_Z0=-1 ||
/** @brief Signed offset returned by omni_reg_storage_offset on out-of-range index (-2). */                          // | || [O.3.1] DOC_OIV ||
#define OMNI_REG_OFFSET_INVALID (-2)                                                                                 // | || [PIN] OFF_IV=-2 ||
/** @brief Character count of a balanced 3-trit tribble label (3). */                                                // | || [O.3.1] DOC_TLN ||
#define OMNI_REG_TRIBBLE_LEN OMNI_U_CONST(3)                                                                         // | || [PIN] TRIB_LN=3 ||
/** @brief Byte capacity of a NUL-terminated 3-trit tribble string buffer (4). */                                    // | || [O.3.1] DOC_TBF ||
#define OMNI_REG_TRIBBLE_BUF_BYTES OMNI_U_CONST(4)                                                                   // | || [PIN] TRIB_BF=4 ||
/** @brief Most-significant balanced-ternary tribble place weight (3^2 = 9). */                                      // | || [O.3.1] DOC_TR9 ||
#define OMNI_REG_TRIBBLE_RADIX_HI 9                                                                                  // | || [PIN] RAD_HI=9  ||
/** @brief Middle balanced-ternary tribble place weight & digit radix (3^1 = 3). */                                  // | || [O.3.1] DOC_TR3 ||
#define OMNI_REG_TRIBBLE_RADIX_MID 3                                                                                 // | || [PIN] RAD_MD=3  ||
/** @brief Exact byte length of "center_equilibrium" plane identifier (18). */                                       // | || [O.3.1] DOC_PLC1||
#define OMNI_REG_PLANE_ID_CENTER_LEN OMNI_U_CONST(18)                                                                // | || [PIN] PID_C=18  ||
/** @brief Exact byte length of "exec_positive" plane identifier (13). */                                            // | || [O.3.1] DOC_PLE1||
#define OMNI_REG_PLANE_ID_EXEC_LEN OMNI_U_CONST(13)                                                                  // | || [PIN] PID_E=13  ||
/** @brief Exact byte length of "csr_negative" plane identifier (12). */                                             // | || [O.3.1] DOC_PLS1||
#define OMNI_REG_PLANE_ID_CSR_LEN OMNI_U_CONST(12)                                                                   // | || [PIN] PID_S=12  ||
/** @brief Exact byte length of "ext_reserved" plane identifier (12). */                                             // | || [O.3.1] DOC_PLX1||
#define OMNI_REG_PLANE_ID_EXT_LEN OMNI_U_CONST(12)                                                                   // | || [PIN] PID_X=12  ||
/** @brief Mode lane bit 0: 27-slot bounds, offsets & plane mapping active (0x01). */                                // | || [O.3.1] DOC_M0  ||
#define OMNI_REG_TYPES_MODE_SLOTS OMNI_U_CONST(0x01)                                                                 // | || [PIN] MODE_SLT  ||
/** @brief Mode lane bit 1: Option 4 @-8 cap48 / @-7 bus & guest CSR lock active (0x02). */                          // | || [O.3.1] DOC_M1  ||
#define OMNI_REG_TYPES_MODE_OPTION4 OMNI_U_CONST(0x02)                                                               // | || [PIN] MODE_OPT4 ||
/** @brief Mode lane bit 2: 4..128b lane classifier & Zero-Upper sub-word writes active (0x04). */                   // | || [O.3.1] DOC_M2  ||
#define OMNI_REG_TYPES_MODE_SUBWORD OMNI_U_CONST(0x04)                                                               // | || [PIN] MODE_SUBW ||
/** @brief Mode lane bit 3: mandatory Z0 zero-sink unbacked protection lock (0x08). */                               // | || [O.3.1] DOC_M3  ||
#define OMNI_REG_TYPES_MODE_Z0_LOCK OMNI_U_CONST(0x08)                                                             // ==| || [PIN] Z0_LOCK   ||
/** @brief Full 4-lane Floor 3 Leaf 0 Register Types mode mask (0x0F). */                                            // | || [O.3.1] DOC_MAL ||
#define OMNI_REG_TYPES_MODE_ALL OMNI_U_CONST(0x0F)                                                                   // | || [PIN] MODE_0F   ||
/** @brief Total operational lanes governed by OMNI_REG_TYPES_MODE_ALL (4). */                                       // | || [O.3.1] DOC_MCT ||
#define OMNI_REG_TYPES_MODE_COUNT OMNI_U_CONST(4)                                                                    // | || [PIN] MODES=4   ||
/** @brief Required upstream Floor 0 prelude.h full Twin-Wing active mask (0xFF). */                                 // | || [O.3.1] DOC_UP0 ||
#define OMNI_REG_TYPES_UPSTREAM_PRELUDE_MASK OMNI_U_CONST(0xFF)                                                      // | || [PIN] UP_PRE_FF ||
/** @brief Required upstream Floor 2A Leaf 0 sentinels/codes.h baton bit (0x01). */                                  // | || [O.3.1] DOC_UP2 ||
#define OMNI_REG_TYPES_UPSTREAM_CODES_BIT OMNI_U_CONST(0x01)                                                         // | || [PIN] UP_CDS_01 ||
/** @brief Required upstream Floor 2C trit.h full 4-leaf active mask (0x0F). */                                      // | || [O.3.1] DOC_UP3 ||
#define OMNI_REG_TYPES_UPSTREAM_TRIT_MASK OMNI_U_CONST(0x0F)                                                         // | || [PIN] UP_TRT_0F ||
/** @brief Floor 3 Leaf 0 own DAG bit (0x01 = types.h). */                                                           // | || [O.3.1] DOC_LBT ||
#define OMNI_REG_TYPES_LEAF_BIT OMNI_U_CONST(0x01)                                                                   // | || [PIN] LEAF_01   ||
/** @brief Floor 3 Leaf 0 baton bit handed forward to bank.h, table.h & registers.h (0x01). */                       // | || [O.3.1] DOC_BTB ||
#define OMNI_REG_TYPES_BATON_BIT OMNI_REG_TYPES_LEAF_BIT                                                           // ==| || [PIN] BATON_01  ||
/** @brief Cumulative Floor 3 mask through Leaf 0 (types = 0x01). */                                                 // | || [O.3.1] DOC_CMK ||
#define OMNI_REG_TYPES_CUMULATIVE_MASK OMNI_REG_TYPES_LEAF_BIT                                                       // | || [PIN] CUMUL_01  ||
/** @brief Uniform 4-macro baton alias matching cumulative mask (0x01). */                                           // | || [O.3.1] DOC_BMK ||
#define OMNI_REG_TYPES_BATON_MASK OMNI_REG_TYPES_CUMULATIVE_MASK                                                     // | || [PIN] BMASK_01  ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_reg_types_cfg_t POD (8 B). */                                      // | || [O.3.1] DOC_CFB ||
#define OMNI_REG_TYPES_CFG_BYTES OMNI_U_CONST(8)                                                                     // | || [PIN] CFG_8B    ||
/** @brief Exact ABI byte size of Leaf 0 omnicode_reg_types_flight_card_t POD (20 B). */                             // | || [O.3.1] DOC_FCB ||
#define OMNI_REG_TYPES_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                            // | || [PIN] FC_20B    ||
// || | ---[ O.3.2: Hoverable Axiom Mirrors, 64-Bit Masks & Named Fault-Probe Sentinels (!__ASSEMBLER__) ]------------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirroring immutable Floor 3 Leaf 0 axioms for IDE tooling. */                              // | || [O.3.2] DOC_AX  ||
enum omnicode_reg_types_axioms {                                                                                     // | || [O.3.2] EN_AX   ||
  OMNI_REG_TYPES_AXIOM_REV = 5,         /**< Immutable Rev 5 Leaf 0 ABI version pin. */                              // | || [AX] REV=5      ||
  OMNI_REG_TYPES_AXIOM_SLOTS = 27,      /**< Balanced 27-slot Tribble3 register count. */                            // | || [AX] SLOTS=27   ||
  OMNI_REG_TYPES_AXIOM_TOKENS = 54,     /**< Canonical 27 Pronoun + 27 Alias token roster. */                        // | || [AX] TOKENS=54  ||
  OMNI_REG_TYPES_AXIOM_REGBANK = 208,   /**< Packed 26x8B RegBank footprint in bytes. */                             // | || [AX] BANK=208   ||
  OMNI_REG_TYPES_AXIOM_CFG_BYTES = 8,   /**< Fixed 8-byte Leaf 0 policy POD size. */                                 // | || [AX] CFG=8      ||
  OMNI_REG_TYPES_AXIOM_FC_BYTES = 20,   /**< Fixed 20-byte Leaf 0 Flight Card POD size. */                           // | || [AX] FC=20      ||
  OMNI_REG_TYPES_AXIOM_BATON = 0x01     /**< Floor 3 Leaf 0 baton bit handed to bank.h. */                           // | || [AX] BATON=0X01 ||
};                                                                                                                   // | || [O.3.2] END_AX  ||
/** @brief Active low 48-bit capability mask inside @-8 whose/rights (bits 0..47). */                                // | || [O.3.2] DOC_C4M ||
#define OMNI_REG_TYPES_CAP48_VALID_MASK ((uint64_t)0x0000FFFFFFFFFFFFULL)                                            // | || [PIN] CAP48_LO  ||
/** @brief Reserved high 16-bit zero-enforced mask inside @-8 whose/rights (bits 48..63). */                         // | || [O.3.2] DOC_C4R ||
#define OMNI_REG_TYPES_CAP48_RESERVED_MASK ((uint64_t)0xFFFF000000000000ULL)                                       // ==| || [PIN] CAP48_HI  ||
/** @brief Low 3-bit alignment mask enforcing 8-byte alignment on Option 4 @-7 them/bus ptrs. */                     // | || [O.3.2] DOC_BAM ||
#define OMNI_REG_TYPES_BUS_PTR_ALIGN_MASK ((uint64_t)0x7ULL)                                                         // | || [PIN] BUS_MSK7  ||
/** @brief Sub-word 4-bit low nibble mask (0x0F) for 4-bit register writes. */                                       // | || [O.3.2] DOC_M4  ||
#define OMNI_REG_SUBWORD_MASK4 ((uint64_t)0x0FULL)                                                                   // | || [PIN] MASK_4B   ||
/** @brief Sub-word 8-bit low byte mask (0xFF) for 8-bit register writes. */                                         // | || [O.3.2] DOC_M8  ||
#define OMNI_REG_SUBWORD_MASK8 ((uint64_t)0xFFULL)                                                                   // | || [PIN] MASK_8B   ||
/** @brief Sub-word 16-bit half-word mask (0xFFFF) for 16-bit register writes. */                                    // | || [O.3.2] DOC_M16 ||
#define OMNI_REG_SUBWORD_MASK16 ((uint64_t)0xFFFFULL)                                                                // | || [PIN] MASK_16B  ||
/** @brief Sub-word 32-bit word mask (0xFFFFFFFF) for 32-bit register writes. */                                     // | || [O.3.2] DOC_M32 ||
#define OMNI_REG_SUBWORD_MASK32 ((uint64_t)0xFFFFFFFFULL)                                                            // | || [PIN] MASK_32B  ||
/** @brief Full 64-bit register word mask (~0ULL) for full-width writes. */                                          // | || [O.3.2] DOC_M64 ||
#define OMNI_REG_SUBWORD_MASK64 (~((uint64_t)0U))                                                                    // | || [PIN] MASK_64B  ||
/** @brief Void 8-bit poison sentinel (0xFF) tripping NULL:HALT in validation probes. */                             // | || [O.3.2] DOC_V8  ||
#define OMNI_REG_TYPES_VOID_U8 ((uint8_t)OMNI_U_CONST(0xFF))                                                         // | || [PIN] VOID_U8   ||
/** @brief Void 16-bit poison sentinel (0xFFFF) tripping NULL:HALT in lane probes. */                                // | || [O.3.2] DOC_V16 ||
#define OMNI_REG_TYPES_VOID_U16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                     // | || [PIN] VOID_U16  ||
/** @brief Void 32-bit revision poison sentinel (0xFFFFFFFF) tripping NULL:HALT. */                                  // | || [O.3.2] DOC_V32 ||
#define OMNI_REG_TYPES_VOID_REV32 ((uint32_t)0xFFFFFFFFUL)                                                           // | || [PIN] VOID_U32  ||
/** @brief Stale Rev 4 version probe verifying -1:ROLLBACK on revision skew. */                                      // | || [O.3.2] DOC_ST4 ||
#define OMNI_REG_TYPES_STALE_REV4 ((uint32_t)OMNI_U_CONST(4))                                                        // | || [PIN] STALE_R4  ||
/** @brief Disarmed Z0_LOCK mode mask (0x07) proving fail-closed -2:HALT. */                                         // | || [O.3.2] DOC_BNL ||
#define OMNI_REG_TYPES_POISON_NO_Z0_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                               // | || [PIN] NO_Z0_07  ||
/** @brief Out-of-ceiling mode mask (0x1F) proving -1:ROLLBACK on high bits. */                                      // | || [O.3.2] DOC_BMH ||
#define OMNI_REG_TYPES_POISON_HIGH_MODE ((uint8_t)OMNI_U_CONST(0x1F))                                                // | || [PIN] HI_MD_1F  ||
/** @brief Narrowed valid mode mask (0x0B = SLOTS|OPTION4|Z0_LOCK) yielding 0:AWAIT. */                              // | || [O.3.2] DOC_NRW ||
#define OMNI_REG_TYPES_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                   // | || [PIN] NRW_0B    ||
/** @brief Invalid boolean flag probe (2) proving -1:ROLLBACK on non-binary flags. */                                // | || [O.3.2] DOC_BFL ||
#define OMNI_REG_TYPES_BAD_BOOL_FLAG ((uint8_t)OMNI_U_CONST(2))                                                      // | || [PIN] BAD_BL2   ||
/** @brief Invalid odd lane width probe (6 bits) proving -1:ROLLBACK on skipped rung 6. */                           // | || [O.3.2] DOC_BL6 ||
#define OMNI_REG_TYPES_BAD_LANE_BITS6 ((uint16_t)OMNI_U_CONST(6))                                                    // | || [PIN] BAD_LN6   ||
/** @brief Positive out-of-range register index (+14) for bounds-rejection checks. */                                // | || [O.3.2] DOC_P14 ||
#define OMNI_REG_TYPES_OOB_POS14 ((int8_t)14)                                                                        // | || [PIN] OOB_P14   ||
/** @brief Negative out-of-range register index (-14) for bounds-rejection checks. */                                // | || [O.3.2] DOC_N14 ||
#define OMNI_REG_TYPES_OOB_NEG14 ((int8_t)(-14))                                                                     // | || [PIN] OOB_N14   ||
/** @brief Probe dirty cap48 word setting bit 48 to prove cap48_is_clean rejects hi bits. */                         // | || [O.3.2] DOC_C4D ||
#define OMNI_REG_TYPES_PROBE_CAP48_DIRTY ((uint64_t)0x0001000000000001ULL)                                           // | || [PIN] CAP_DIRTY ||
/** @brief Probe clean cap48 word with bits 48..63 clear for Option 4 rights checks. */                              // | || [O.3.2] DOC_C4C ||
#define OMNI_REG_TYPES_PROBE_CAP48_CLEAN ((uint64_t)0x0000A5A55A5A1234ULL)                                           // | || [PIN] CAP_CLEAN ||
/** @brief Probe clean 8B-aligned Option 4 @-7 SRAM bus pointer for hygiene checks. */                               // | || [O.3.2] DOC_BSC ||
#define OMNI_REG_TYPES_PROBE_BUS_CLEAN ((uint64_t)0x0000000080001000ULL)                                             // | || [PIN] BUS_CLEAN ||
/** @brief Probe misaligned Option 4 @-7 bus pointer proving bus_ptr_is_clean rejects skew. */                       // | || [O.3.2] DOC_BSD ||
#define OMNI_REG_TYPES_PROBE_BUS_DIRTY ((uint64_t)0x0000000080001003ULL)                                             // | || [PIN] BUS_DIRTY ||
/** @brief Exact byte length of padded plane probe "  exec_positive " (16) for A.2.1 checks. */                      // | || [O.3.2] DOC_PL6 ||
#define OMNI_REG_TYPES_PADDED_EXEC_LEN OMNI_U_CONST(16)                                                              // | || [PIN] PAD_EX=16 ||
/** @brief Exact byte length of invalid plane probe "bad_plane" (9) for A.2.1 checks. */                             // | || [O.3.2] DOC_PL9 ||
#define OMNI_REG_TYPES_BAD_PLANE_LEN OMNI_U_CONST(9)                                                                 // | || [PIN] BAD_PL=9  ||
/** @brief Probe baseline 64-bit register word for Zero-Upper vs Merge sub-word checks. */                           // | || [O.3.2] DOC_PWO ||
#define OMNI_REG_TYPES_PROBE_OLD_WORD ((uint64_t)0x1122334455667788ULL)                                              // | || [PIN] OLD_WORD  ||
/** @brief Probe incoming 64-bit sub-word write operand for Zero-Upper vs Merge checks. */                           // | || [O.3.2] DOC_PWS ||
#define OMNI_REG_TYPES_PROBE_SUB_VAL ((uint64_t)0xAABBCCDDEEFF00ABULL)                                               // | || [PIN] SUB_VAL   ||
/** @brief Canary sentinel tag (0xC0DEC0DEUL) proving zero mutation on faulted sinks. */                             // | || [O.3.2] DOC_CNY ||
#define OMNI_REG_TYPES_CANARY_TAG ((uint32_t)0xC0DEC0DEUL)                                                           // | || [PIN] CANARY    ||
/** @brief Canary 64-bit word proving zero mutation on faulted sub-word write outputs. */                            // | || [O.3.2] DOC_C64 ||
#define OMNI_REG_TYPES_CANARY_U64 ((uint64_t)0xC0DEC0DE5A5AA5A5ULL)                                                  // | || [PIN] CANARY64  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Register Policy Clamps, 54-Token Enums & 8B/20B Twin-Rail PODs | Z=0 FALLBACK ]-----------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 7 valves & defines 54-token enums + 8B/20B Twin-Rail PODs.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Leaf 0 policy tunable inside O.3 rails while locking 54-token Pronoun+Alias & Option 4 ABI.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 7 Floor 3 valves; O.4.3 defines enums, 8B cfg & 20B Flight Card.  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 0 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_REG_TYPES_HAS_GEN_CONFIG 1                                                                              // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_REG_TYPES_HAS_GEN_CONFIG                                                                                // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_REG_TYPES_HAS_GEN_CONFIG 0                                                                              // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 3 Leaf 0 O.4.1 intake seam. */                              // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_REG_TYPES_HAS_GEN_CONFIG                                                    // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_REG_TYPES_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                         // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_REG_TYPES_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_REG_TYPES_DEF_MODE_MASK) || defined(OMNI_REG_TYPES_ENABLE_SUBWORD_LANES)                          // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or ENABLE_SUBWORD_LANES set. */                          // | || [O.4.1] DOC_IN2 ||
#define OMNI_REG_TYPES_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_REG_SUBWORD_ZERO_UPPER) || defined(OMNI_REG_GUEST_CSR_READONLY)                                   // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D SUBWORD_ZERO_UPPER or GUEST_CSR_READONLY set. */                       // | || [O.4.1] DOC_IN3 ||
#define OMNI_REG_TYPES_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON3 ||
#elif defined(OMNI_REG_ENFORCE_CAP48_ZERO) || defined(OMNI_REG_HAL_BUS_PTR_SLOT)                                     // | || [O.4.1] CHK_IN4 ||
/** @brief Compile-time provenance: 1 when -D ENFORCE_CAP48_ZERO or HAL_BUS_PTR_SLOT set. */                         // | || [O.4.1] DOC_IN4 ||
#define OMNI_REG_TYPES_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON4 ||
#elif defined(OMNI_REG_CAP_RIGHTS_SLOT)                                                                              // | || [O.4.1] CHK_IN5 ||
/** @brief Compile-time provenance: 1 when -D CAP_RIGHTS_SLOT override was supplied. */                              // | || [O.4.1] DOC_IN5 ||
#define OMNI_REG_TYPES_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON5 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 register types fallback applies. */                    // | || [O.4.1] DOC_IN0 ||
#define OMNI_REG_TYPES_CFG_INJECTED 0                                                                                // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Register Types Policy Valves & Immutable O.3 Axiom Clamps ]---------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_REG_TYPES_DEF_MODE_MASK                                                                                 // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 0 mode mask (default 0x0F; bit 3 Z0_LOCK mandatory). */                          // | || [O.4.2] DOC_MOD ||
#define OMNI_REG_TYPES_DEF_MODE_MASK OMNI_REG_TYPES_MODE_ALL                                                         // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_REG_TYPES_DEF_MODE_MASK */                                                                            // | || [O.4.2] END_MOD ||
#ifndef OMNI_REG_TYPES_ENABLE_SUBWORD_LANES                                                                          // | || [O.4.2] IF_SUB  ||
/** @brief Sub-word 4/8/16/32b register lane enable valve (default 1, clamped [0..1]). */                            // | || [O.4.2] DOC_SUB ||
#define OMNI_REG_TYPES_ENABLE_SUBWORD_LANES OMNI_U_CONST(1)                                                          // | || [DFLT] SUB=1    ||
#endif /* OMNI_REG_TYPES_ENABLE_SUBWORD_LANES */                                                                     // | || [O.4.2] END_SUB ||
#ifndef OMNI_REG_SUBWORD_ZERO_UPPER                                                                                  // | || [O.4.2] IF_ZUP  ||
/** @brief Sub-word 4..32b write default: 1 = Zero-Upper, 0 = Merge (clamped [0..1]). */                             // | || [O.4.2] DOC_ZUP ||
#define OMNI_REG_SUBWORD_ZERO_UPPER OMNI_U_CONST(1)                                                                  // | || [DFLT] ZUP=1    ||
#endif /* OMNI_REG_SUBWORD_ZERO_UPPER */                                                                             // | || [O.4.2] END_ZUP ||
#ifndef OMNI_REG_GUEST_CSR_READONLY                                                                                  // | || [O.4.2] IF_CSR  ||
/** @brief Guest-mode read-only lock on negative CSR/Ext slots -1..-13 (default 1, [0..1]). */                       // | || [O.4.2] DOC_CSR ||
#define OMNI_REG_GUEST_CSR_READONLY OMNI_U_CONST(1)                                                                  // | || [DFLT] CSR=1    ||
#endif /* OMNI_REG_GUEST_CSR_READONLY */                                                                             // | || [O.4.2] END_CSR ||
#ifndef OMNI_REG_ENFORCE_CAP48_ZERO                                                                                  // | || [O.4.2] IF_C48  ||
/** @brief Enforce bits 48..63 == 0 on @-8 whose/rights cap48 word (default 1, [0..1]). */                           // | || [O.4.2] DOC_C48 ||
#define OMNI_REG_ENFORCE_CAP48_ZERO OMNI_U_CONST(1)                                                                  // | || [DFLT] C48=1    ||
#endif /* OMNI_REG_ENFORCE_CAP48_ZERO */                                                                             // | || [O.4.2] END_C48 ||
#ifndef OMNI_REG_HAL_BUS_PTR_SLOT                                                                                    // | || [O.4.2] IF_BS7  ||
/** @brief Option 4 HAL bus descriptor slot valve pinned to @-7 them/bus. */                                         // | || [O.4.2] DOC_BS7 ||
#define OMNI_REG_HAL_BUS_PTR_SLOT OMNI_REG_OPTION4_BUS_SLOT                                                          // | || [DFLT] BUS=-7   ||
#endif /* OMNI_REG_HAL_BUS_PTR_SLOT */                                                                               // | || [O.4.2] END_BS7 ||
#ifndef OMNI_REG_CAP_RIGHTS_SLOT                                                                                     // | || [O.4.2] IF_CP8  ||
/** @brief Option 4 CPU 48-bit capability mask slot valve pinned to @-8 whose/rights. */                             // | || [O.4.2] DOC_CP8 ||
#define OMNI_REG_CAP_RIGHTS_SLOT OMNI_REG_OPTION4_RIGHTS_SLOT                                                        // | || [DFLT] CAP=-8   ||
#endif /* OMNI_REG_CAP_RIGHTS_SLOT */                                                                                // | || [O.4.2] END_CP8 ||
#if (((OMNI_REG_TYPES_DEF_MODE_MASK) & OMNI_REG_TYPES_MODE_Z0_LOCK) == OMNI_U_CONST(0))                              // | || [O.4.2] CLM_Z0  ||
#error "O.4 OMNI_REG_TYPES_DEF_MODE_MASK must keep bit 3 (0x08 Z0_LOCK) armed"                                       // | || [O.4.2] ERR_Z0  ||
#endif                                                                                                               // | || [O.4.2] END_CZ0 ||
#if ((OMNI_REG_TYPES_DEF_MODE_MASK) > OMNI_REG_TYPES_MODE_ALL)                                                       // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_REG_TYPES_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                          // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_REG_TYPES_ENABLE_SUBWORD_LANES) > OMNI_U_CONST(1))                                                        // | || [O.4.2] CLM_SUB ||
#error "O.4 OMNI_REG_TYPES_ENABLE_SUBWORD_LANES must lie in [0..1]"                                                  // | || [O.4.2] ERR_SUB ||
#endif                                                                                                               // | || [O.4.2] END_CSB ||
#if ((OMNI_REG_SUBWORD_ZERO_UPPER) > OMNI_U_CONST(1))                                                                // | || [O.4.2] CLM_ZUP ||
#error "O.4 OMNI_REG_SUBWORD_ZERO_UPPER must lie in [0..1]"                                                          // | || [O.4.2] ERR_ZUP ||
#endif                                                                                                               // | || [O.4.2] END_CZU ||
#if ((OMNI_REG_GUEST_CSR_READONLY) > OMNI_U_CONST(1))                                                                // | || [O.4.2] CLM_CSR ||
#error "O.4 OMNI_REG_GUEST_CSR_READONLY must lie in [0..1]"                                                          // | || [O.4.2] ERR_CSR ||
#endif                                                                                                               // | || [O.4.2] END_CCR ||
#if ((OMNI_REG_ENFORCE_CAP48_ZERO) > OMNI_U_CONST(1))                                                                // | || [O.4.2] CLM_C48 ||
#error "O.4 OMNI_REG_ENFORCE_CAP48_ZERO must lie in [0..1]"                                                          // | || [O.4.2] ERR_C48 ||
#endif                                                                                                               // | || [O.4.2] END_CC4 ||
#if ((OMNI_REG_HAL_BUS_PTR_SLOT) != OMNI_REG_OPTION4_BUS_SLOT)                                                       // | || [O.4.2] CLM_BS7 ||
#error "O.4 OMNI_REG_HAL_BUS_PTR_SLOT must stay locked to Option 4 slot -7"                                          // | || [O.4.2] ERR_BS7 ||
#endif                                                                                                               // | || [O.4.2] END_CB7 ||
#if ((OMNI_REG_CAP_RIGHTS_SLOT) != OMNI_REG_OPTION4_RIGHTS_SLOT)                                                     // | || [O.4.2] CLM_CP8 ||
#error "O.4 OMNI_REG_CAP_RIGHTS_SLOT must stay locked to Option 4 slot -8"                                           // | || [O.4.2] ERR_CP8 ||
#endif                                                                                                               // | || [O.4.2] END_CC8 ||
// || | ---[ O.4.3: Prefix Sigils, 54-Token Register Enum, Privilege/Subword & 8B/20B PODs (!__ASSEMBLER__) ]---------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Canonical OmniCode register addressing prefix sigil ('@'). */                                             // | || [O.4.3] DOC_APF ||
#define OMNI_REG_ADDR_PREFIX '@'                                                                                     // | || [O.4.3] PFX_AT  ||
/** @brief Retired ratio sigil ('%') kept disjoint from register addressing. */                                      // | || [O.4.3] DOC_RPF ||
#define OMNI_REG_RETIRED_PREFIX '%'                                                                                  // | || [O.4.3] PFX_PCT ||
/** @brief Symmetric polarity partition of the 27-slot signed tribble register bank. */                              // | || [O.4.3] DOC_PLN ||
enum omnicode_reg_plane {                                                                                            // | || [O.4.3] EN_PLN  ||
  OMNI_PLANE_CENTER_EQUILIBRIUM = 0, /**< Unbacked neutral Z0 equilibrium anchor (slot 0). */                        // | || [O.4.3] PL_CNT  ||
  OMNI_PLANE_EXEC_POSITIVE = 1,      /**< Positive mutable runtime & pronoun plane (+1..+13). */                     // | || [O.4.3] PL_EXC  ||
  OMNI_PLANE_CSR_NEGATIVE = 2,       /**< Negative silicon CSR plane (-1..-8, Option 4 -8/-7). */                    // | || [O.4.3] PL_CSR  ||
  OMNI_PLANE_EXT_RESERVED = 3        /**< Negative reserved extension plane (-9..-13). */                            // | || [O.4.3] PL_EXT  ||
};                                                                                                                   // | || [O.4.3] END_PLN ||
/** @brief Canonical 54-token signed tribble index enum (27 primary pronouns + 27 aliases). */                       // | || [O.4.3] DOC_IDX ||
enum omnicode_reg_index {                                                                                            // | || [O.4.3] EN_IDX  ||
  OMNI_REG_NONE = 0,          /**< Z0  (000) Primary pronoun: unbacked zero sink. */                                 // | || [Z0] NONE       ||
  OMNI_REG_SINK = 0,          /**< Z0  (000) Functional alias: hardware zero sink (XZR/x0). */                       // | || [Z0] SINK       ||
  OMNI_REG_THIS = 1,          /**< X+1 (00+) Primary pronoun: active tape/instruction cursor. */                     // | || [X+1] THIS      ||
  OMNI_REG_CURSOR = 1,        /**< X+1 (00+) Functional alias: tape/instruction cursor. */                           // | || [X+1] CURSOR    ||
  OMNI_REG_MINE = 2,          /**< X+2 (0+-) Primary pronoun: current scope frame base. */                           // | || [X+2] MINE      ||
  OMNI_REG_HOME = 2,          /**< X+2 (0+-) Functional alias: current scope home pointer. */                        // | || [X+2] HOME      ||
  OMNI_REG_OURS = 3,          /**< X+3 (0+0) Primary pronoun: active ribbon/exec stack ptr. */                       // | || [X+3] OURS      ||
  OMNI_REG_SPOOL = 3,         /**< X+3 (0+0) Functional alias: ribbon spool pointer. */                              // | || [X+3] SPOOL     ||
  OMNI_REG_IT = 4,            /**< X+4 (0++) Primary pronoun: primary accumulator value. */                          // | || [X+4] IT        ||
  OMNI_REG_VALUE = 4,         /**< X+4 (0++) Functional alias: active working value. */                              // | || [X+4] VALUE     ||
  OMNI_REG_I = 5,             /**< X+5 (+--) Primary pronoun: active actor Word64 ID. */                             // | || [X+5] I         ||
  OMNI_REG_SELF = 5,          /**< X+5 (+--) Functional alias: active self actor handle. */                          // | || [X+5] SELF      ||
  OMNI_REG_YOU = 6,           /**< X+6 (+-0) Primary pronoun: invoker/parent handle ID. */                           // | || [X+6] YOU       ||
  OMNI_REG_CALLER = 6,        /**< X+6 (+-0) Functional alias: caller actor handle ID. */                            // | || [X+6] CALLER    ||
  OMNI_REG_THEY = 7,          /**< X+7 (+-+) Primary pronoun: peer/target actor handle ID. */                        // | || [X+7] THEY      ||
  OMNI_REG_OTHER = 7,         /**< X+7 (+-+) Functional alias: peer/other handle ID. */                              // | || [X+7] OTHER     ||
  OMNI_REG_MYSELF = 8,        /**< X+8 (+0-) Primary pronoun: live T4 state latch. */                                // | || [X+8] MYSELF    ||
  OMNI_REG_STATE = 8,         /**< X+8 (+0-) Functional alias: live T4 state latch. */                               // | || [X+8] STATE     ||
  OMNI_REG_EACH = 9,          /**< X+9 (+00) Primary pronoun: step/beat iteration counter. */                        // | || [X+9] EACH      ||
  OMNI_REG_TURN = 9,          /**< X+9 (+00) Functional alias: iteration turn counter. */                            // | || [X+9] TURN      ||
  OMNI_REG_ALL = 10,          /**< X+10(+0+) Primary pronoun: loop ceiling/capacity guard. */                        // | || [X+10] ALL      ||
  OMNI_REG_LIMIT = 10,        /**< X+10(+0+) Functional alias: bounded capacity limit. */                            // | || [X+10] LIMIT    ||
  OMNI_REG_WHOM = 11,         /**< X+11(++-) Primary pronoun: source stream/origin handle. */                        // | || [X+11] WHOM     ||
  OMNI_REG_SOURCE = 11,       /**< X+11(++-) Functional alias: source stream descriptor. */                          // | || [X+11] SOURCE   ||
  OMNI_REG_WHICH = 12,        /**< X+12(++0) Primary pronoun: destination/sink descriptor. */                        // | || [X+12] WHICH    ||
  OMNI_REG_TARGET = 12,       /**< X+12(++0) Functional alias: destination target handle. */                         // | || [X+12] TARGET   ||
  OMNI_REG_WE = 13,           /**< X+13(+++) Primary pronoun: call return link cursor. */                            // | || [X+13] WE       ||
  OMNI_REG_LINK = 13,         /**< X+13(+++) Functional alias: return link register. */                              // | || [X+13] LINK     ||
  OMNI_REG_THAT = -1,         /**< S-1 (00-) Primary pronoun: root page-table/arena anchor. */                       // | || [S-1] THAT      ||
  OMNI_REG_GROUND = -1,       /**< S-1 (00-) Functional alias: root ground memory anchor. */                         // | || [S-1] GROUND    ||
  OMNI_REG_THEIRS = -2,       /**< S-2 (0-+) Primary pronoun: domain fault addr/table base. */                       // | || [S-2] THEIRS    ||
  OMNI_REG_DOMAIN = -2,       /**< S-2 (0-+) Functional alias: domain descriptor base. */                            // | || [S-2] DOMAIN    ||
  OMNI_REG_ITS = -3,          /**< S-3 (0-0) Primary pronoun: per-core TLS/local mode base. */                       // | || [S-3] ITS       ||
  OMNI_REG_LOCAL = -3,        /**< S-3 (0-0) Functional alias: per-core local base. */                               // | || [S-3] LOCAL     ||
  OMNI_REG_ITSELF = -4,       /**< S-4 (0--) Primary pronoun: CPU flags & fault syndrome. */                         // | || [S-4] ITSELF    ||
  OMNI_REG_TRUTH = -4,        /**< S-4 (0--) Functional alias: hardware truth/syndrome CSR. */                       // | || [S-4] TRUTH     ||
  OMNI_REG_ME = -5,           /**< S-5 (-++) Primary pronoun: watchdog, W^X & safety shield. */                      // | || [S-5] ME        ||
  OMNI_REG_SHIELD = -5,       /**< S-5 (-++) Functional alias: W^X safety shield CSR. */                             // | || [S-5] SHIELD    ||
  OMNI_REG_YOURSELF = -6,     /**< S-6 (-+0) Primary pronoun: monotonic cycle/tick counter. */                       // | || [S-6] YOURSELF  ||
  OMNI_REG_CLOCK = -6,        /**< S-6 (-+0) Functional alias: monotonic hardware clock. */                          // | || [S-6] CLOCK     ||
  OMNI_REG_THEM = -7,         /**< S-7 (-+-) Primary pronoun: Option 4 HalBusDescriptor ptr. */                      // | || [S-7] THEM      ||
  OMNI_REG_BUS = -7,          /**< S-7 (-+-) Functional alias: Option 4 SRAM HAL bus ptr. */                         // | || [S-7] BUS       ||
  OMNI_REG_WHOSE = -8,        /**< S-8 (-0+) Primary pronoun: Option 4 48-bit CPU rights. */                         // | || [S-8] WHOSE     ||
  OMNI_REG_RIGHTS = -8,       /**< S-8 (-0+) Functional alias: Option 4 cap48 rights mask. */                        // | || [S-8] RIGHTS    ||
  OMNI_REG_ANY = -9,          /**< E-9 (-00) Primary pronoun: interrupt trap-frame vector. */                        // | || [E-9] ANY       ||
  OMNI_REG_IRQ = -9,          /**< E-9 (-00) Functional alias: IRQ trap-frame lane. */                               // | || [E-9] IRQ       ||
  OMNI_REG_SOME = -10,        /**< E-10(-0-) Primary pronoun: bounded DMA ring descriptor. */                        // | || [E-10] SOME     ||
  OMNI_REG_DMA = -10,         /**< E-10(-0-) Functional alias: DMA ring descriptor lane. */                          // | || [E-10] DMA      ||
  OMNI_REG_THOSE = -11,       /**< E-11(--+) Primary pronoun: SIMD/vector & FP status lane. */                       // | || [E-11] THOSE    ||
  OMNI_REG_VECTOR = -11,      /**< E-11(--+) Functional alias: SIMD/FP vector status. */                             // | || [E-11] VECTOR   ||
  OMNI_REG_THESE = -12,       /**< E-12(--0) Primary pronoun: GPU display vs compute VRAM. */                        // | || [E-12] THESE    ||
  OMNI_REG_SURFACE = -12,     /**< E-12(--0) Functional alias: GPU VRAM surface lane. */                             // | || [E-12] SURFACE  ||
  OMNI_REG_US = -13,          /**< E-13(---) Primary pronoun: AC/battery & thermal headroom. */                      // | || [E-13] US       ||
  OMNI_REG_POWER = -13        /**< E-13(---) Functional alias: power/thermal headroom lane. */                       // | || [E-13] POWER    ||
};                                                                                                                   // | || [O.4.3] END_IDX ||
/** @brief Execution privilege level governing write access to negative CSR/Ext slots. */                            // | || [O.4.3] DOC_PRV ||
enum omnicode_reg_priv_mode {                                                                                        // | || [O.4.3] EN_PRV  ||
  OMNI_REG_PRIV_GUEST = 0,      /**< Unprivileged guest: positive exec writable; CSRs RO. */                         // | || [O.4.3] PRV_GST ||
  OMNI_REG_PRIV_SUPERVISOR = 1  /**< Supervisor / kernel: backed positive & negative writable. */                    // | || [O.4.3] PRV_SUP ||
};                                                                                                                   // | || [O.4.3] END_PRV ||
/** @brief Sub-word write upper-bit behavior for 4/8/16/32-bit writes into 64-bit slots. */                          // | || [O.4.3] DOC_SWP ||
enum omnicode_reg_subword_policy {                                                                                   // | || [O.4.3] EN_SWP  ||
  OMNI_REG_SUBWORD_MODE_MERGE = 0,      /**< Preserve high bits of prior 64-bit word on write. */                    // | || [O.4.3] SW_MRG  ||
  OMNI_REG_SUBWORD_MODE_ZERO_UPPER = 1  /**< Zero upper bits on 4..32b write (ABI default). */                       // | || [O.4.3] SW_ZUP  ||
};                                                                                                                   // | || [O.4.3] END_SWP ||
/** @brief 2-bit orthogonal provenance tag (00=FALLBACK, 01=CONFIG, 10=DATA, 11=CONFIG_DATA). */                     // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_reg_types_source OMNI_ENUM_U32 {                                                               // | || [O.4.3] SRC_ENM ||
  OMNI_REG_TYPES_SRC_FALLBACK = 0,   /**< Block 2 O.4.2 fallback defaults (0:AWAIT baseline). */                     // | || [O.4.3] SRC_FLB ||
  OMNI_REG_TYPES_SRC_CONFIG = 1,     /**< Config bit: O.4.1 generated header or -D override. */                      // | || [O.4.3] SRC_CFG ||
  OMNI_REG_TYPES_SRC_DATA = 2,       /**< Data bit: explicit caller Leaf 0 policy card. */                           // | || [O.4.3] SRC_DAT ||
  OMNI_REG_TYPES_SRC_CONFIG_DATA = 3 /**< Composite: config | data (both bits active, 0:AWAIT). */                   // | || [O.4.3] SRC_CDT ||
} omnicode_reg_types_source_t;                                                                                       // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 0 Register Types resolution & gates (+1..-2). */                   // | || [O.4.3] DOC_T4S ||
typedef enum omnicode_reg_types_status {                                                                             // | || [O.4.3] ST_ENUM ||
  OMNI_REG_TYPES_PROCEED = 1,   /**< Nominal +1:PROCEED: 0x0F mode, Z0 lock & Option 4 ok. */                        // | || [+1] PROCEED    ||
  OMNI_REG_TYPES_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, narrowed mode or subword off. */                    // | || [0] AWAIT       ||
  OMNI_REG_TYPES_ROLLBACK = -1, /**< Reject -1:ROLLBACK: stale rev, corridor or bad lane/slot. */                    // | || [-1] ROLLBACK   ||
  OMNI_REG_TYPES_HALT = -2      /**< Fail-closed NULL:HALT (-2): Z0_LOCK off, void or 0xF3. */                       // | || [NULL] HALT     ||
} omnicode_reg_types_status_t;                                                                                       // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_reg_types_cpi_signal {                                                                         // | || [O.4.3] CPI_ENM ||
  OMNI_REG_TYPES_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed 0xFF/0x01/0x07 ground & 27 slots. */                    // | || [+1] CPI_CLEAR  ||
  OMNI_REG_TYPES_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or narrow. */                     // | || [0] CPI_CATCH   ||
  OMNI_REG_TYPES_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on corridor drift. */                        // | || [-1] CPI_THROW  ||
  OMNI_REG_TYPES_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory breaker on void or lock off. */                      // | || [NULL] CPI_TRIP ||
} omnicode_reg_types_cpi_signal_t;                                                                                   // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Leaf 0 Register Types policy card (4B align, 0 pad, #[repr(C)]). */                     // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_reg_types_cfg {                                                                              // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;       /**< Interface rev matching OMNI_REG_TYPES_INTERFACE_REV (0..3). */                    // | || [POD] VERSION   ||
  uint8_t mode_mask;          /**< Active Leaf 0 mode mask in [0x08..0x0F] (byte 4). */                              // | || [POD] MODE_MSK  ||
  uint8_t guest_csr_readonly; /**< Guest-mode RO lock on -1..-13 CSRs [0..1] (byte 5). */                            // | || [POD] CSR_RO    ||
  uint8_t subword_zero_upper; /**< Sub-word write Zero-Upper default [0..1] (byte 6). */                             // | || [POD] ZERO_UP   ||
  uint8_t subword_lanes;      /**< Sub-word 4/8/16/32b lane enable switch [0..1] (byte 7). */                        // | || [POD] SUB_LANE  ||
} omnicode_reg_types_cfg_t;                                                                                        // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying 27-slot/54-token pins, T4 & 0x01 baton. */                        // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_reg_types_flight_card {                                                                      // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev matching OMNI_REG_TYPES_INTERFACE_REV (0..3). */                        // | || [FC] INTF_REV   ||
  uint16_t regbank_bytes; /**< Packed RegBank ABI footprint == 208 bytes (bytes 4..5). */                            // | || [FC] BANK_208   ||
  uint8_t slot_count;     /**< Balanced register slot count == 27 (byte 6). */                                       // | || [FC] SLOTS_27   ||
  uint8_t token_count;    /**< Canonical Pronoun + Alias token roster == 54 (byte 7). */                             // | || [FC] TOKENS_54  ||
  uint8_t mode_mask;      /**< Resolved Leaf 0 mode mask in [0x08..0x0F] (byte 8). */                                // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;  /**< Active upstream Floor 2C trit mask 0x07 (byte 9). */                                  // | || [FC] UP_MASK    ||
  uint8_t source;         /**< 2-bit provenance omnicode_reg_types_source_t (0..3, byte 10). */                      // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                          // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 static/geometry caliber verdict (byte 12). */                             // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                        // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                       // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 lane/subword/Option-4 emergence verdict (byte 15). */                     // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                        // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                           // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Floor 3 Leaf 0 baton (0x01 on commit_ok=1, else 0, byte 19). */                       // | || [FC] BATON_MSK  ||
} omnicode_reg_types_flight_card_t;                                                                                // ==| || [FC] END_FC     ||
/** @brief Internal short alias for Rev 5 axiom inside single-line default POD initializer. */                       // | || [O.4.3] DOC_SR1 ||
#define OMNI_RT_R OMNI_REG_TYPES_AXIOM_REV                                                                           // | || [O.4.3] SH_REV  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_REG_TYPES_DEF_MODE_MASK. */                                     // | || [O.4.3] DOC_SR2 ||
#define OMNI_RT_M ((uint8_t)OMNI_REG_TYPES_DEF_MODE_MASK)                                                            // | || [O.4.3] SH_MOD  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_REG_GUEST_CSR_READONLY. */                                      // | || [O.4.3] DOC_SR3 ||
#define OMNI_RT_G ((uint8_t)OMNI_REG_GUEST_CSR_READONLY)                                                             // | || [O.4.3] SH_CSR  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_REG_SUBWORD_ZERO_UPPER. */                                      // | || [O.4.3] DOC_SR4 ||
#define OMNI_RT_Z ((uint8_t)OMNI_REG_SUBWORD_ZERO_UPPER)                                                             // | || [O.4.3] SH_ZUP  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_REG_TYPES_ENABLE_SUBWORD_LANES. */                              // | || [O.4.3] DOC_SR5 ||
#define OMNI_RT_L ((uint8_t)OMNI_REG_TYPES_ENABLE_SUBWORD_LANES)                                                     // | || [O.4.3] SH_SUB  ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 register types valves. */                        // | || [O.4.3] DOC_INI ||
#define OMNI_REG_TYPES_DEFAULT_CFG {OMNI_RT_R, OMNI_RT_M, OMNI_RT_G, OMNI_RT_Z, OMNI_RT_L}                           // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline u8 aliases for un-overridden survival fallback policy card. */                          // | || [O.4.3] DOC_FB  ||
#define OMNI_RT_FM ((uint8_t)OMNI_REG_TYPES_MODE_ALL)                                                                // | || [O.4.3] FB_MOD  ||
#define OMNI_RT_FG ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_CSR  ||
#define OMNI_RT_FZ ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_ZUP  ||
#define OMNI_RT_FL ((uint8_t)OMNI_U_CONST(1))                                                                        // | || [O.4.3] FB_SUB  ||
/** @brief Pure baseline survival fallback POD initializer pinned directly to O.3 ideal rails. */                    // | || [O.4.3] DOC_FBC ||
#define OMNI_REG_TYPES_FALLBACK_CFG {OMNI_RT_R, OMNI_RT_FM, OMNI_RT_FG, OMNI_RT_FZ, OMNI_RT_FL}                      // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience System Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Fixes all 27 register pockets (-13..0..+13) under 54 Pronoun + Alias names, locks      : || [O.5] HUMAN     ||
// ||   :   Option 4 rights (@-8) vs bus (@-7), and sets safe Zero-Upper sub-word rules before any RAM storage runs.    : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 3 Leaf 0 over prelude (0xFF),   : || [O.5] ENGINE    ||
// ||   :   codes (0x01) & trit (0x07): ASM-safe 208B/256B geometry, 7 clamped valves, 54-token enum & 8B/20B PODs.     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : 27-slot bounds, 54-token enums, Option 4 -8/-7 split & 7 valves verified; yielding across OPENING --> BODY.   : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Slot, Option 4, Plane & Sub-Word Ops      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] Slots/Opt4/Priv | [B.2] Tribble/Plane/Policy | [B.3] Lanes & SubWord | [B.4] WHY    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart & Operational Leaf 0 Cogs (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-+ || [B.0] ORG_CHART ||
// || | - [B.1] [Square]   Slots, Option 4 & Priv : canonical_slot, offset, plane, cap48, priv write & pair128 checks.  | || [B.0] COG_1     ||
// || | - [B.2] <Triangle> Tribble, Span & Policy : tribble_negate, plane_as_id, parse_plane_id, t4_meet & resolve_cfg. | || [B.0] COG_2     ||
// || | - [B.3] {Circle}   Lanes & Sub-Word Write : default/fallback_cfg, 4..128b lane classifier & Zero-Upper/Merge.   | || [B.0] COG_3     ||
// || | - [B.4] {Circle}   Dual WHY & Contract    : Z=-1 stewardship summary & 6-key @body_contract (subsystems=3).     | || [B.0] COG_4     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] O(1) Slot, Offset, Polarity, Privilege, Option 4 & Pair128 Helpers | Z=0 COGS ]---------------+ || [B.1] SLOT_MAPS ||
// || | DOC: WHAT - Maps -13..0..+13 slots to 0..26 indices, 0..200B offsets, 4 planes, Option 4 -8/-7 & pair128 rules. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps register indexing, guest CSR protection & cap48 hygiene branch-clean with zero heap or scan/. | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 exposes preserved slot/offset/plane maps; B.1.2 adds Option 4, privilege & pair128 guards.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Preserved Signed Slot, Storage Offset & Symmetric Polarity Plane Mappers ]------------------------- | || [B.1.1] CORE    ||
/** @brief Return true iff signed register index lies inside balanced bounds [-13..+13]. */                          // | || [B.1.1] DOC_VLD ||
OMNI_NODISCARD static inline bool omni_reg_index_is_valid(int8_t index) OMNI_NOEXCEPT {                              // | || [B.1.1] FN_VLD  ||
  return (index >= (int8_t)OMNI_REG_ADDR_MIN) && (index <= (int8_t)OMNI_REG_ADDR_MAX);                             // ==| || [B.1.1] VLD_RET ||
}                                                                                                                    // | || [B.1.1] END_VLD ||
/** @brief Return true iff signed register index sits on the negative CSR/Ext plane [-13..-1]. */                    // | || [B.1.1] DOC_NEG ||
OMNI_NODISCARD static inline bool omni_reg_index_is_negative(int8_t index) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_NEG  ||
  return (index >= (int8_t)OMNI_REG_ADDR_MIN) && (index <= (int8_t)OMNI_REG_CSR_INDEX_MAX);                        // ==| || [B.1.1] NEG_RET ||
}                                                                                                                    // | || [B.1.1] END_NEG ||
/** @brief Map signed register index (-13..+13) to canonical table slot (0..26) or -1. */                            // | || [B.1.1] DOC_CSL ||
OMNI_NODISCARD static inline int omni_reg_canonical_slot(int8_t index) OMNI_NOEXCEPT {                               // | || [B.1.1] FN_CSL  ||
  if (index == (int8_t)OMNI_REG_ZERO_SINK_INDEX) {                                                                   // | || [B.1.1] CS_Z0   ||
    return 0;                                                                                                        // | || [B.1.1] CS_RZ0  ||
  }                                                                                                                  // | || [B.1.1] CS_EZ0  ||
  if ((index >= (int8_t)1) && (index <= (int8_t)OMNI_REG_ADDR_MAX)) {                                                // | || [B.1.1] CS_POS  ||
    return (int)index;                                                                                               // | || [B.1.1] CS_RPOS ||
  }                                                                                                                  // | || [B.1.1] CS_EPOS ||
  if (omni_reg_index_is_negative(index)) {                                                                           // | || [B.1.1] CS_NEG  ||
    return (int)OMNI_REG_EXEC_COUNT + (int)(-index);                                                                 // | || [B.1.1] CS_RNEG ||
  }                                                                                                                  // | || [B.1.1] CS_ENEG ||
  return OMNI_REG_SLOT_INVALID;                                                                                    // ==| || [B.1.1] CS_BAD  ||
}                                                                                                                    // | || [B.1.1] END_CSL ||
/** @brief Return RegBank byte offset (-1 for Z0, 0..200 for backed slots, -2 invalid). */                           // | || [B.1.1] DOC_OFF ||
OMNI_NODISCARD static inline int16_t omni_reg_storage_offset(int8_t index) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_OFF  ||
  if (index == (int8_t)OMNI_REG_ZERO_SINK_INDEX) {                                                                   // | || [B.1.1] OF_Z0   ||
    return (int16_t)OMNI_REG_OFFSET_UNBACKED;                                                                        // | || [B.1.1] OF_RZ0  ||
  }                                                                                                                  // | || [B.1.1] OF_EZ0  ||
  if ((index >= (int8_t)1) && (index <= (int8_t)OMNI_REG_ADDR_MAX)) {                                                // | || [B.1.1] OF_POS  ||
    return (int16_t)(((int)index - 1) * (int)OMNI_REG_WORD_BYTES);                                                   // | || [B.1.1] OF_RPOS ||
  }                                                                                                                  // | || [B.1.1] OF_EPOS ||
  if (omni_reg_index_is_negative(index)) {                                                                           // | || [B.1.1] OF_NEG  ||
    const int neg_step = ((int)(-index) - 1) * (int)OMNI_REG_WORD_BYTES;                                             // | || [B.1.1] OF_NST  ||
    return (int16_t)((int)OMNI_REGBANK_CSR_OFFSET + neg_step);                                                       // | || [B.1.1] OF_RNEG ||
  }                                                                                                                  // | || [B.1.1] OF_ENEG ||
  return (int16_t)OMNI_REG_OFFSET_INVALID;                                                                         // ==| || [B.1.1] OF_BAD  ||
}                                                                                                                    // | || [B.1.1] END_OFF ||
/** @brief Return ternary plane polarity (0, +1, or -1) matching Rust RegisterPlane::polarity(). */                  // | || [B.1.1] DOC_POL ||
OMNI_NODISCARD static inline int8_t omni_reg_plane_polarity(uint8_t plane) OMNI_NOEXCEPT {                           // | || [B.1.1] FN_POL  ||
  if (plane == (uint8_t)OMNI_PLANE_EXEC_POSITIVE) {                                                                  // | || [B.1.1] PL_POS  ||
    return (int8_t)1;                                                                                                // | || [B.1.1] PL_RP1  ||
  }                                                                                                                  // | || [B.1.1] PL_EPOS ||
  if ((plane == (uint8_t)OMNI_PLANE_CSR_NEGATIVE) || (plane == (uint8_t)OMNI_PLANE_EXT_RESERVED)) {                  // | || [B.1.1] PL_NEG  ||
    return (int8_t)(-1);                                                                                             // | || [B.1.1] PL_RN1  ||
  }                                                                                                                  // | || [B.1.1] PL_ENEG ||
  return (int8_t)0;                                                                                                // ==| || [B.1.1] PL_R0   ||
}                                                                                                                    // | || [B.1.1] END_POL ||
/** @brief Map signed slot index (-13..+13) to its owning plane enum or OMNI_REG_PLANE_COUNT. */                     // | || [B.1.1] DOC_PFI ||
OMNI_NODISCARD static inline uint8_t omni_reg_plane_for_index(int8_t index) OMNI_NOEXCEPT {                          // | || [B.1.1] FN_PFI  ||
  if (index == (int8_t)OMNI_REG_ZERO_SINK_INDEX) {                                                                   // | || [B.1.1] PI_Z0   ||
    return (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM;                                                                   // | || [B.1.1] PI_RZ0  ||
  }                                                                                                                  // | || [B.1.1] PI_EZ0  ||
  if ((index >= (int8_t)1) && (index <= (int8_t)OMNI_REG_ADDR_MAX)) {                                                // | || [B.1.1] PI_POS  ||
    return (uint8_t)OMNI_PLANE_EXEC_POSITIVE;                                                                        // | || [B.1.1] PI_RPOS ||
  }                                                                                                                  // | || [B.1.1] PI_EPOS ||
  if ((index <= (int8_t)OMNI_REG_CSR_INDEX_MAX) && (index >= (int8_t)OMNI_REG_CSR_INDEX_MIN)) {                      // | || [B.1.1] PI_CSR  ||
    return (uint8_t)OMNI_PLANE_CSR_NEGATIVE;                                                                         // | || [B.1.1] PI_RCSR ||
  }                                                                                                                  // | || [B.1.1] PI_ECSR ||
  if ((index <= (int8_t)OMNI_REG_EXT_INDEX_MAX) && (index >= (int8_t)OMNI_REG_EXT_INDEX_MIN)) {                      // | || [B.1.1] PI_EXT  ||
    return (uint8_t)OMNI_PLANE_EXT_RESERVED;                                                                         // | || [B.1.1] PI_REXT ||
  }                                                                                                                  // | || [B.1.1] PI_EEXT ||
  return (uint8_t)OMNI_REG_PLANE_COUNT;                                                                            // ==| || [B.1.1] PI_BAD  ||
}                                                                                                                    // | || [B.1.1] END_PFI ||
// || | ---[ B.1.2: Option 4 @-8/@-7 Predicates, Cap48 Hygiene, Privilege Guard & Pair128 Check ]---------------------  | || [B.1.2] OPT4    ||
/** @brief Return true iff index targets Option 4 @-8 whose/rights 48-bit CPU capability slot. */                    // | || [B.1.2] DOC_R8  ||
OMNI_NODISCARD static inline bool omni_reg_is_option4_rights_slot(int8_t index) OMNI_NOEXCEPT {                      // | || [B.1.2] FN_R8   ||
  return index == (int8_t)OMNI_REG_OPTION4_RIGHTS_SLOT;                                                            // ==| || [B.1.2] R8_RET  ||
}                                                                                                                    // | || [B.1.2] END_R8  ||
/** @brief Return true iff index targets Option 4 @-7 them/bus SRAM HalBusDescriptor ptr slot. */                    // | || [B.1.2] DOC_B7  ||
OMNI_NODISCARD static inline bool omni_reg_is_option4_bus_slot(int8_t index) OMNI_NOEXCEPT {                         // | || [B.1.2] FN_B7   ||
  return index == (int8_t)OMNI_REG_OPTION4_BUS_SLOT;                                                               // ==| || [B.1.2] B7_RET  ||
}                                                                                                                    // | || [B.1.2] END_B7  ||
/** @brief Return true iff a 64-bit @-8 cap48 capability word leaves reserved bits [48..63] zero. */                 // | || [B.1.2] DOC_C48 ||
OMNI_NODISCARD static inline bool omni_reg_cap48_is_clean(uint64_t word) OMNI_NOEXCEPT {                             // | || [B.1.2] FN_C48  ||
  return (word & OMNI_REG_TYPES_CAP48_RESERVED_MASK) == (uint64_t)0U;                                              // ==| || [B.1.2] C48_RET ||
}                                                                                                                    // | || [B.1.2] END_C48 ||
/** @brief Return true iff a 64-bit @-7 them/bus SRAM pointer is 8B-aligned and non-void (~0). */                    // | || [B.1.2] DOC_BSP ||
OMNI_NODISCARD static inline bool omni_reg_bus_ptr_is_clean(uint64_t word) OMNI_NOEXCEPT {                           // | || [B.1.2] FN_BSP  ||
  return (word != OMNI_REG_SUBWORD_MASK64)                                                                           // | || [B.1.2] BSP_NV  ||
      && ((word & OMNI_REG_TYPES_BUS_PTR_ALIGN_MASK) == (uint64_t)0U);                                             // ==| || [B.1.2] BSP_RET ||
}                                                                                                                    // | || [B.1.2] END_BSP ||
/** @brief Return true iff slot is RAM-backed and writable under priv_mode and guest_csr_ro. */                      // | || [B.1.2] DOC_CWR ||
OMNI_NODISCARD static inline bool omni_reg_can_write_slot(                                                           // | || [B.1.2] FN_CWR1 ||
    int8_t index, uint8_t priv_mode, bool guest_csr_ro                                                               // | || [B.1.2] FN_CWR2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_CWR3 ||
  if (!omni_reg_index_is_valid(index) || (priv_mode >= (uint8_t)OMNI_REG_PRIV_MODE_COUNT)) {                         // | || [B.1.2] CW_BAD  ||
    return false;                                                                                                    // | || [B.1.2] CW_RF1  ||
  }                                                                                                                  // | || [B.1.2] CW_EBD  ||
  if (index == (int8_t)OMNI_REG_ZERO_SINK_INDEX) {                                                                   // | || [B.1.2] CW_Z0   ||
    return false;                                                                                                    // | || [B.1.2] CW_RF2  ||
  }                                                                                                                  // | || [B.1.2] CW_EZ0  ||
  if (index >= (int8_t)1) {                                                                                          // | || [B.1.2] CW_POS  ||
    return true;                                                                                                     // | || [B.1.2] CW_RT1  ||
  }                                                                                                                  // | || [B.1.2] CW_EPOS ||
  if (priv_mode == (uint8_t)OMNI_REG_PRIV_SUPERVISOR) {                                                              // | || [B.1.2] CW_SUP  ||
    return true;                                                                                                     // | || [B.1.2] CW_RT2  ||
  }                                                                                                                  // | || [B.1.2] CW_ESUP ||
  return !guest_csr_ro;                                                                                            // ==| || [B.1.2] CW_GST  ||
}                                                                                                                    // | || [B.1.2] END_CWR ||
/** @brief Return true iff (lo_index, hi_index) form an adjacent same-plane 128-bit pair. */                         // | || [B.1.2] DOC_P12 ||
OMNI_NODISCARD static inline bool omni_reg_pair128_is_valid(                                                         // | || [B.1.2] FN_P12A ||
    int8_t lo_index, int8_t hi_index                                                                                 // | || [B.1.2] FN_P12B ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.1.2] FN_P12C ||
  const uint8_t p_lo = omni_reg_plane_for_index(lo_index);                                                           // | || [B.1.2] P12_LO  ||
  const uint8_t p_hi = omni_reg_plane_for_index(hi_index);                                                           // | || [B.1.2] P12_HI  ||
  if ((p_lo != p_hi) || (p_lo == (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM)                                             // | || [B.1.2] P12_C1  ||
      || (p_lo >= (uint8_t)OMNI_REG_PLANE_COUNT)) {                                                                  // | || [B.1.2] P12_C2  ||
    return false;                                                                                                    // | || [B.1.2] P12_RF  ||
  }                                                                                                                  // | || [B.1.2] P12_EC  ||
  if (p_lo == (uint8_t)OMNI_PLANE_EXEC_POSITIVE) {                                                                   // | || [B.1.2] P12_EX  ||
    return ((int)hi_index == ((int)lo_index + 1));                                                                   // | || [B.1.2] P12_REX ||
  }                                                                                                                  // | || [B.1.2] P12_EEX ||
  return ((int)hi_index == ((int)lo_index - 1));                                                                   // ==| || [B.1.2] P12_RNG ||
}                                                                                                                    // | || [B.1.2] END_P12 ||
/** @brief Return single-bit mask (1 << (index - 1)) for positive exec slot +1..+13, or 0. */                        // | || [B.1.2] DOC_EXB ||
OMNI_NODISCARD static inline uint16_t omni_reg_exec_bit(int8_t index) OMNI_NOEXCEPT {                                // | || [B.1.2] FN_EXB  ||
  if ((index < (int8_t)1) || (index > (int8_t)OMNI_REG_ADDR_MAX)) {                                                  // | || [B.1.2] EXB_BAD ||
    return (uint16_t)0U;                                                                                             // | || [B.1.2] EXB_R0  ||
  }                                                                                                                  // | || [B.1.2] EXB_EBD ||
  return (uint16_t)((uint16_t)1U << (unsigned int)((int)index - 1));                                               // ==| || [B.1.2] EXB_RET ||
}                                                                                                                    // | || [B.1.2] END_EXB ||
/** @brief Return true iff slot is callee-saved ABI frame/link (+1,+2,+3,+13 = 0x1007). */                           // | || [B.1.2] DOC_CLV ||
OMNI_NODISCARD static inline bool omni_reg_is_callee_saved(int8_t index) OMNI_NOEXCEPT {                             // | || [B.1.2] FN_CLV  ||
  return (omni_reg_exec_bit(index) & (uint16_t)OMNI_REG_CALLEE_SAVED_MASK) != (uint16_t)0U;                        // ==| || [B.1.2] CLV_RET ||
}                                                                                                                    // | || [B.1.2] END_CLV ||
/** @brief Return true iff slot is caller-saved ABI scratch/arg/state/flow (+4..+12 = 0x0FF8). */                    // | || [B.1.2] DOC_CRV ||
OMNI_NODISCARD static inline bool omni_reg_is_caller_saved(int8_t index) OMNI_NOEXCEPT {                             // | || [B.1.2] FN_CRV  ||
  return (omni_reg_exec_bit(index) & (uint16_t)OMNI_REG_CALLER_SAVED_MASK) != (uint16_t)0U;                        // ==| || [B.1.2] CRV_RET ||
}                                                                                                                    // | || [B.1.2] END_CRV ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Tribble Negation, Byte Span, Plane Decoder & Policy Gate | Z=0 POLICY ]---------------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Implements tribble flip, Floor 0 byte compare, nospec plane IDs, t4_meet & Validate-Before-Write.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods Floor 0 bytes.h/order.h and locks Null-Sink Dominance before any output sink mutates.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 runs tribble & plane codecs; B.2.2 enforces t4_meet, validate_cfg & Null-Sink resolve_cfg.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Balanced Tribble Negation, Fixed Span Compare & Nospec Plane-ID Codecs ]--------------------------- | || [B.2.1] CODEC   ||
/** @brief Flip a 3-trit balanced tribble ('+' <-> '-', '0' -> '0') into NUL-terminated out[4]. */                   // | || [B.2.1] DOC_TNG ||
static inline void omni_tribble_negate(                                                                              // | || [B.2.1] FN_TNG1 ||
    const char tri[OMNI_REG_TRIBBLE_LEN], char out[OMNI_REG_TRIBBLE_BUF_BYTES]                                       // | || [B.2.1] FN_TNG2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_TNG3 ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] TN_I    ||
  if ((tri == OMNI_NULL) || (out == OMNI_NULL)) {                                                                    // | || [B.2.1] TN_NUL  ||
    return;                                                                                                          // | || [B.2.1] TN_RET  ||
  }                                                                                                                  // | || [B.2.1] TN_ENL  ||
  for (i = 0U; i < (size_t)OMNI_REG_TRIBBLE_LEN; ++i) {                                                              // | || [B.2.1] TN_LP   ||
    if (tri[i] == '+') {                                                                                             // | || [B.2.1] TN_PL   ||
      out[i] = '-';                                                                                                  // | || [B.2.1] TN_SPL  ||
    } else if (tri[i] == '-') {                                                                                      // | || [B.2.1] TN_MN   ||
      out[i] = '+';                                                                                                  // | || [B.2.1] TN_SMN  ||
    } else {                                                                                                         // | || [B.2.1] TN_ZR   ||
      out[i] = '0';                                                                                                  // | || [B.2.1] TN_SZR  ||
    }                                                                                                                // | || [B.2.1] TN_EIF  ||
  }                                                                                                                  // | || [B.2.1] TN_ELP  ||
  out[(size_t)OMNI_REG_TRIBBLE_LEN] = '\0';                                                                        // ==| || [B.2.1] TN_END  ||
}                                                                                                                    // | || [B.2.1] END_TNG ||
/** @brief Return true iff char ch is a valid balanced-ternary tribble glyph via trit/codec.h. */                    // | || [B.2.1] DOC_TCV ||
OMNI_NODISCARD static inline bool omni_tribble_char_is_valid(char ch) OMNI_NOEXCEPT {                                // | || [B.2.1] FN_TCV  ||
  return omni_trit_glyph_is_valid(ch);                                                                             // ==| || [B.2.1] TCV_RET ||
}                                                                                                                    // | || [B.2.1] END_TCV ||
/** @brief Return true iff tri points to three valid balanced-ternary glyphs ('-', '0', '+'). */                     // | || [B.2.1] DOC_TIV ||
OMNI_NODISCARD static inline bool omni_tribble_is_valid(                                                             // | || [B.2.1] FN_TIV1 ||
    const char tri[OMNI_REG_TRIBBLE_LEN]                                                                             // | || [B.2.1] FN_TIV2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_TIV3 ||
  size_t i;                                                                                                          // | || [B.2.1] TIV_I   ||
  if (tri == OMNI_NULL) {                                                                                            // | || [B.2.1] TIV_NUL ||
    return false;                                                                                                    // | || [B.2.1] TIV_RF  ||
  }                                                                                                                  // | || [B.2.1] TIV_ENL ||
  for (i = 0U; i < (size_t)OMNI_REG_TRIBBLE_LEN; ++i) {                                                              // | || [B.2.1] TIV_LP  ||
    if (!omni_tribble_char_is_valid(tri[i])) {                                                                       // | || [B.2.1] TIV_CK  ||
      return false;                                                                                                  // | || [B.2.1] TIV_BAD ||
    }                                                                                                                // | || [B.2.1] TIV_EC  ||
  }                                                                                                                  // | || [B.2.1] TIV_ELP ||
  return true;                                                                                                     // ==| || [B.2.1] TIV_OK  ||
}                                                                                                                    // | || [B.2.1] END_TIV ||
/** @brief Decode 3-trit balanced tribble into signed index [-13..+13] via trit/codec.h. */                          // | || [B.2.1] DOC_TDC ||
OMNI_NODISCARD static inline bool omni_tribble_decode_index(                                                         // | || [B.2.1] FN_TDC1 ||
    const char tri[OMNI_REG_TRIBBLE_LEN], int8_t *OMNI_RESTRICT out_index                                            // | || [B.2.1] FN_TDC2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_TDC3 ||
  int8_t dec = (int8_t)0;                                                                                            // | || [B.2.1] TDC_DEC ||
  if ((tri == OMNI_NULL) || (out_index == OMNI_NULL)) {                                                              // | || [B.2.1] TDC_NUL ||
    return false;                                                                                                    // | || [B.2.1] TDC_RF  ||
  }                                                                                                                  // | || [B.2.1] TDC_ENL ||
  if (omni_tribble3_from_glyphs(tri, &dec) != OMNI_TRIT_OK) {                                                        // | || [B.2.1] TDC_DLG ||
    return false;                                                                                                    // | || [B.2.1] TDC_BAD ||
  }                                                                                                                  // | || [B.2.1] TDC_EDG ||
  *out_index = dec;                                                                                                  // | || [B.2.1] TDC_WR  ||
  return true;                                                                                                     // ==| || [B.2.1] TDC_OK  ||
}                                                                                                                    // | || [B.2.1] END_TDC ||
/** @brief Encode signed index [-13..+13] into NUL-terminated out[4] via trit/codec.h. */                            // | || [B.2.1] DOC_TEN ||
OMNI_NODISCARD static inline bool omni_tribble_encode_index(                                                         // | || [B.2.1] FN_TEN1 ||
    int8_t index, char out[OMNI_REG_TRIBBLE_BUF_BYTES]                                                               // | || [B.2.1] FN_TEN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_TEN3 ||
  if ((out == OMNI_NULL) || !omni_reg_index_is_valid(index)) {                                                       // | || [B.2.1] TEN_NUL ||
    return false;                                                                                                    // | || [B.2.1] TEN_RF  ||
  }                                                                                                                  // | || [B.2.1] TEN_ENL ||
  if (omni_tribble3_to_glyphs(index, out) != OMNI_TRIT_OK) {                                                         // | || [B.2.1] TEN_DLG ||
    return false;                                                                                                    // | || [B.2.1] TEN_BAD ||
  }                                                                                                                  // | || [B.2.1] TEN_EDG ||
  out[(size_t)OMNI_REG_TRIBBLE_LEN] = '\0';                                                                          // | || [B.2.1] TEN_Z   ||
  return true;                                                                                                     // ==| || [B.2.1] TEN_OK  ||
}                                                                                                                    // | || [B.2.1] END_TEN ||
/** @brief Return canonical ASCII plane identifier string via Floor 0 omni_index_nospec, or NULL. */                 // | || [B.2.1] DOC_PAI ||
OMNI_NODISCARD static inline const char *omni_reg_plane_as_id(uint8_t plane) OMNI_NOEXCEPT {                         // | || [B.2.1] FN_PAI  ||
  static const char *const k_plane_ids[OMNI_REG_PLANE_COUNT] = {                                                     // | || [B.2.1] PAI_TB  ||
      "center_equilibrium", "exec_positive", "csr_negative", "ext_reserved"};                                        // | || [B.2.1] PAI_IT  ||
  size_t safe_idx;                                                                                                   // | || [B.2.1] PAI_SI  ||
  if (plane >= (uint8_t)OMNI_REG_PLANE_COUNT) {                                                                      // | || [B.2.1] PAI_OOB ||
    return (const char *)OMNI_NULL;                                                                                  // | || [B.2.1] PAI_RNL ||
  }                                                                                                                  // | || [B.2.1] PAI_EOB ||
  safe_idx = omni_index_nospec((size_t)plane, (size_t)OMNI_REG_PLANE_COUNT);                                         // | || [B.2.1] PAI_NSP ||
  return k_plane_ids[safe_idx];                                                                                    // ==| || [B.2.1] PAI_RET ||
}                                                                                                                    // | || [B.2.1] END_PAI ||
/** @brief Parse trimmed ASCII byte span into omnicode_reg_plane via Floor 0 prelude/bytes.h. */                     // | || [B.2.1] DOC_PID ||
OMNI_NODISCARD static inline bool omni_parse_plane_id_bytes(                                                         // | || [B.2.1] FN_PID1 ||
    const char *ptr, size_t len, uint8_t *out                                                                        // | || [B.2.1] FN_PID2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.1] FN_PID3 ||
  size_t start = 0U;                                                                                                 // | || [B.2.1] PID_ST  ||
  size_t end = 0U;                                                                                                   // | || [B.2.1] PID_ED  ||
  size_t trimmed = 0U;                                                                                               // | || [B.2.1] PID_TRM ||
  const char *s = (const char *)OMNI_NULL;                                                                           // | || [B.2.1] PID_S   ||
  if ((ptr == OMNI_NULL) || (out == OMNI_NULL)                                                                       // | || [B.2.1] PID_NL1 ||
      || !omni_trim_ascii_ws_span(ptr, len, &start, &end)) {                                                         // | || [B.2.1] PID_NL2 ||
    return false;                                                                                                    // | || [B.2.1] PID_RF1 ||
  }                                                                                                                  // | || [B.2.1] PID_ENL ||
  trimmed = end - start;                                                                                             // | || [B.2.1] PID_SL  ||
  s = ptr + start;                                                                                                   // | || [B.2.1] PID_SP  ||
  if ((trimmed == (size_t)OMNI_REG_PLANE_ID_CENTER_LEN)                                                              // | || [B.2.1] PID_C1  ||
      && omni_span_bytes_eq(s, "center_equilibrium", (size_t)OMNI_REG_PLANE_ID_CENTER_LEN)) {                        // | || [B.2.1] PID_C2  ||
    *out = (uint8_t)OMNI_PLANE_CENTER_EQUILIBRIUM;                                                                   // | || [B.2.1] PID_SC  ||
    return true;                                                                                                     // | || [B.2.1] PID_RC  ||
  }                                                                                                                  // | || [B.2.1] PID_EC  ||
  if ((trimmed == (size_t)OMNI_REG_PLANE_ID_EXEC_LEN)                                                                // | || [B.2.1] PID_E1  ||
      && omni_span_bytes_eq(s, "exec_positive", (size_t)OMNI_REG_PLANE_ID_EXEC_LEN)) {                               // | || [B.2.1] PID_E2  ||
    *out = (uint8_t)OMNI_PLANE_EXEC_POSITIVE;                                                                        // | || [B.2.1] PID_SE  ||
    return true;                                                                                                     // | || [B.2.1] PID_RE  ||
  }                                                                                                                  // | || [B.2.1] PID_EE  ||
  if ((trimmed == (size_t)OMNI_REG_PLANE_ID_CSR_LEN)                                                                 // | || [B.2.1] PID_S1  ||
      && omni_span_bytes_eq(s, "csr_negative", (size_t)OMNI_REG_PLANE_ID_CSR_LEN)) {                                 // | || [B.2.1] PID_S2  ||
    *out = (uint8_t)OMNI_PLANE_CSR_NEGATIVE;                                                                         // | || [B.2.1] PID_SS  ||
    return true;                                                                                                     // | || [B.2.1] PID_RS  ||
  }                                                                                                                  // | || [B.2.1] PID_ES  ||
  if ((trimmed == (size_t)OMNI_REG_PLANE_ID_EXT_LEN)                                                                 // | || [B.2.1] PID_X1  ||
      && omni_span_bytes_eq(s, "ext_reserved", (size_t)OMNI_REG_PLANE_ID_EXT_LEN)) {                                 // | || [B.2.1] PID_X2  ||
    *out = (uint8_t)OMNI_PLANE_EXT_RESERVED;                                                                         // | || [B.2.1] PID_SX  ||
    return true;                                                                                                     // | || [B.2.1] PID_RX  ||
  }                                                                                                                  // | || [B.2.1] PID_EX  ||
  return false;                                                                                                    // ==| || [B.2.1] PID_BAD ||
}                                                                                                                    // | || [B.2.1] END_PID ||
// || | ---[ B.2.2: Monotone T4 Meet-Lattice, Policy Validator & Null-Sink-Dominant Resolver ]------------------------- | || [B.2.2] GATE    ||
/** @brief Monotone T4 meet-lattice combinator returning the stricter of two Leaf 0 statuses. */                     // | || [B.2.2] DOC_MET ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_types_t4_meet(                                  // | || [B.2.2] FN_MET1 ||
    enum omnicode_reg_types_status a, enum omnicode_reg_types_status b                                               // | || [B.2.2] FN_MET2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_MET3 ||
  return OMNI_CATCH_OR(((int)a < (int)b), a, b);                                                                   // ==| || [B.2.2] MET_RET ||
}                                                                                                                    // | || [B.2.2] END_MET ||
/** @brief Validate caller Leaf 0 policy card against rev, mandatory Z0_LOCK & binary switches. */                   // | || [B.2.2] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status                                                          // | || [B.2.2] RET_VAL ||
omni_reg_types_validate_cfg(const omnicode_reg_types_cfg_t *cfg) OMNI_NOEXCEPT {                                     // | || [B.2.2] FN_VAL  ||
  bool void_hit;                                                                                                     // | || [B.2.2] VAL_VH  ||
  bool z0_disarmed;                                                                                                  // | || [B.2.2] VAL_Z0  ||
  bool corridor_bad;                                                                                                 // | || [B.2.2] VAL_CB  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.2] VAL_NL  ||
    return OMNI_REG_TYPES_ROLLBACK;                                                                                  // | || [B.2.2] VAL_RNL ||
  }                                                                                                                  // | || [B.2.2] VAL_ENL ||
  void_hit = (cfg->version_tag == 0UL)                                                                               // | || [B.2.2] VH_0    ||
      || (cfg->version_tag == OMNI_REG_TYPES_VOID_REV32)                                                             // | || [B.2.2] VH_1    ||
      || (cfg->mode_mask == OMNI_REG_TYPES_VOID_U8)                                                                  // | || [B.2.2] VH_2    ||
      || (cfg->guest_csr_readonly == OMNI_REG_TYPES_VOID_U8)                                                         // | || [B.2.2] VH_3    ||
      || (cfg->subword_zero_upper == OMNI_REG_TYPES_VOID_U8)                                                         // | || [B.2.2] VH_4    ||
      || (cfg->subword_lanes == OMNI_REG_TYPES_VOID_U8);                                                             // | || [B.2.2] VH_5    ||
  z0_disarmed = ((cfg->mode_mask & (uint8_t)OMNI_REG_TYPES_MODE_Z0_LOCK) == (uint8_t)0U);                            // | || [B.2.2] Z0_CHK  ||
  OMNI_TRIPWIRE_GATE(!void_hit && !z0_disarmed, OMNI_REG_TYPES_HALT);                                                // | || [B.2.2] VAL_TRP ||
  corridor_bad = (cfg->version_tag != (uint32_t)OMNI_REG_TYPES_INTERFACE_REV)                                        // | || [B.2.2] CB_1    ||
      || (cfg->mode_mask > (uint8_t)OMNI_REG_TYPES_MODE_ALL)                                                         // | || [B.2.2] CB_2    ||
      || (cfg->guest_csr_readonly > (uint8_t)1U)                                                                     // | || [B.2.2] CB_3    ||
      || (cfg->subword_zero_upper > (uint8_t)1U)                                                                     // | || [B.2.2] CB_4    ||
      || (cfg->subword_lanes > (uint8_t)1U);                                                                         // | || [B.2.2] CB_5    ||
  OMNI_THROW_IF(corridor_bad, OMNI_REG_TYPES_ROLLBACK);                                                              // | || [B.2.2] VAL_THW ||
  if ((cfg->mode_mask != (uint8_t)OMNI_REG_TYPES_MODE_ALL)                                                           // | || [B.2.2] AW_1    ||
      || (cfg->guest_csr_readonly == (uint8_t)0U)                                                                    // | || [B.2.2] AW_2    ||
      || (cfg->subword_zero_upper == (uint8_t)0U)                                                                    // | || [B.2.2] AW_3    ||
      || (cfg->subword_lanes == (uint8_t)0U)) {                                                                      // | || [B.2.2] AW_4    ||
    return OMNI_REG_TYPES_AWAIT;                                                                                     // | || [B.2.2] VAL_AWT ||
  }                                                                                                                  // | || [B.2.2] AW_END  ||
  return OMNI_REG_TYPES_PROCEED;                                                                                   // ==| || [B.2.2] VAL_RET ||
}                                                                                                                    // | || [B.2.2] END_VAL ||
/** @brief Return true iff 2-bit provenance tag lies inside [0..3]. */                                               // | || [B.2.2] DOC_SV  ||
OMNI_NODISCARD static inline bool omni_reg_types_source_is_valid(                                                    // | || [B.2.2] FN_SV1  ||
    omnicode_reg_types_source_t src                                                                                  // | || [B.2.2] FN_SV2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_SV3  ||
  const unsigned int raw = (unsigned int)src;                                                                        // | || [B.2.2] SV_RAW  ||
  return raw <= (unsigned int)OMNI_REG_TYPES_SRC_CONFIG_DATA;                                                      // ==| || [B.2.2] SV_RET  ||
}                                                                                                                    // | || [B.2.2] END_SV  ||
/** @brief Return true iff 2-bit provenance represents pure O.4.2 fallback (0). */                                   // | || [B.2.2] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_reg_types_source_is_fallback(                                                 // | || [B.2.2] FN_SF1  ||
    omnicode_reg_types_source_t src                                                                                  // | || [B.2.2] FN_SF2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_SF3  ||
  return src == OMNI_REG_TYPES_SRC_FALLBACK;                                                                       // ==| || [B.2.2] SF_RET  ||
}                                                                                                                    // | || [B.2.2] END_SF  ||
/** @brief Return true iff 2-bit provenance has the CONFIG bit (bit 0) active. */                                    // | || [B.2.2] DOC_SC  ||
OMNI_NODISCARD static inline bool omni_reg_types_source_has_config(                                                  // | || [B.2.2] FN_SC1  ||
    omnicode_reg_types_source_t src                                                                                  // | || [B.2.2] FN_SC2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_SC3  ||
  return omni_reg_types_source_is_valid(src)                                                                         // | || [B.2.2] SC_C1   ||
      && ((((unsigned int)src) & (unsigned int)OMNI_REG_TYPES_SRC_CONFIG) != 0U);                                  // ==| || [B.2.2] SC_RET  ||
}                                                                                                                    // | || [B.2.2] END_SC  ||
/** @brief Return true iff 2-bit provenance has the DATA bit (bit 1) active. */                                      // | || [B.2.2] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_reg_types_source_has_data(                                                    // | || [B.2.2] FN_SD1  ||
    omnicode_reg_types_source_t src                                                                                  // | || [B.2.2] FN_SD2  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_SD3  ||
  return omni_reg_types_source_is_valid(src)                                                                         // | || [B.2.2] SD_C1   ||
      && ((((unsigned int)src) & (unsigned int)OMNI_REG_TYPES_SRC_DATA) != 0U);                                    // ==| || [B.2.2] SD_RET  ||
}                                                                                                                    // | || [B.2.2] END_SD  ||
/** @brief Null-Sink-Dominant resolver accepting explicit 2-bit caller provenance. */                                // | || [B.2.2] DOC_RSF ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_types_resolve_cfg_from(                         // | || [B.2.2] FN_RF1  ||
    const omnicode_reg_types_cfg_t *raw_cfg,                                                                         // | || [B.2.2] FN_RF2  ||
    omnicode_reg_types_source_t caller_src,                                                                          // | || [B.2.2] FN_RF3  ||
    omnicode_reg_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.2.2] FN_RF4  ||
    omnicode_reg_types_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.2] FN_RF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_RF6  ||
  const omnicode_reg_types_cfg_t def_c = OMNI_REG_TYPES_DEFAULT_CFG;                                                 // | || [B.2.2] RES_DEF ||
  enum omnicode_reg_types_status v_st;                                                                               // | || [B.2.2] RES_VST ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [B.2.2] DOM_1   ||
      (raw_cfg == OMNI_NULL) || (omni_reg_types_validate_cfg(raw_cfg) != OMNI_REG_TYPES_HALT),                       // | || [B.2.2] DOM_2   ||
      OMNI_REG_TYPES_HALT);                                                                                          // | || [B.2.2] DOM_3   ||
  if ((out_cfg == OMNI_NULL) || !omni_reg_types_source_is_valid(caller_src)) {                                       // | || [B.2.2] RES_NSK ||
    return OMNI_REG_TYPES_ROLLBACK;                                                                                  // | || [B.2.2] RES_RNK ||
  }                                                                                                                  // | || [B.2.2] RES_ENK ||
  if (raw_cfg == OMNI_NULL) {                                                                                        // | || [B.2.2] RES_FLB ||
    v_st = omni_reg_types_validate_cfg(&def_c);                                                                      // | || [B.2.2] FLB_VAL ||
    OMNI_TRIPWIRE_GATE(v_st >= OMNI_REG_TYPES_AWAIT, OMNI_REG_TYPES_HALT);                                           // | || [B.2.2] FLB_TRP ||
    *out_cfg = def_c;                                                                                                // | || [B.2.2] FLB_WCF ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [B.2.2] FLB_SRF ||
      *out_src = (OMNI_REG_TYPES_CFG_INJECTED > 0)                                                                   // | || [B.2.2] FLB_SR1 ||
          ? OMNI_REG_TYPES_SRC_CONFIG : OMNI_REG_TYPES_SRC_FALLBACK;                                                 // | || [B.2.2] FLB_SR2 ||
    }                                                                                                                // | || [B.2.2] FLB_ESR ||
    return OMNI_REG_TYPES_AWAIT;                                                                                     // | || [B.2.2] FLB_RET ||
  }                                                                                                                  // | || [B.2.2] RES_EFL ||
  v_st = omni_reg_types_validate_cfg(raw_cfg);                                                                       // | || [B.2.2] RAW_VAL ||
  if (v_st < OMNI_REG_TYPES_AWAIT) {                                                                                 // | || [B.2.2] RAW_BAD ||
    return v_st;                                                                                                     // | || [B.2.2] RAW_RBD ||
  }                                                                                                                  // | || [B.2.2] RAW_EBD ||
  {                                                                                                                  // | || [B.2.2] EFF_OPN ||
    const omnicode_reg_types_source_t eff_src = OMNI_CATCH_OR(                                                       // | || [B.2.2] EFF_S1  ||
        caller_src == OMNI_REG_TYPES_SRC_FALLBACK, OMNI_REG_TYPES_SRC_DATA, caller_src);                             // | || [B.2.2] EFF_S2  ||
    *out_cfg = *raw_cfg;                                                                                             // | || [B.2.2] RAW_WCF ||
    if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                // | || [B.2.2] RAW_WSR ||
    if (omni_reg_types_source_has_config(eff_src)) {                                                                 // | || [B.2.2] CFG_IF  ||
      return omni_reg_types_t4_meet(v_st, OMNI_REG_TYPES_AWAIT);                                                     // | || [B.2.2] CFG_AWT ||
    }                                                                                                                // | || [B.2.2] CFG_EN  ||
  }                                                                                                                  // | || [B.2.2] EFF_END ||
  return v_st;                                                                                                     // ==| || [B.2.2] RES_RET ||
}                                                                                                                    // | || [B.2.2] END_RSF ||
/** @brief Null-Sink-Dominant Validate-Before-Write resolver for Floor 3 Leaf 0 policy cards. */                     // | || [B.2.2] DOC_RES ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_types_resolve_cfg(                              // | || [B.2.2] FN_RES1 ||
    const omnicode_reg_types_cfg_t *raw_cfg,                                                                         // | || [B.2.2] FN_RES2 ||
    omnicode_reg_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.2.2] FN_RES3 ||
    omnicode_reg_types_source_t *OMNI_RESTRICT out_src                                                               // | || [B.2.2] FN_RES4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.2.2] FN_RES5 ||
  return omni_reg_types_resolve_cfg_from(raw_cfg, OMNI_REG_TYPES_SRC_DATA, out_cfg, out_src);                      // ==| || [B.2.2] RES_DL  ||
}                                                                                                                    // | || [B.2.2] END_RES ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Defaults, 4..128b Lane Classifier, Sub-Word Write & Protocol Status | Z=0 SURFACE ]-----------+ || [B.3] SURFACE   ||
// || | DOC: WHAT - Exports default/fallback cards, 4..128b lane classifier, Zero-Upper/Merge write & protocol_status.  | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Dogfoods Floor 0 width.h lanes and pins Zero-Upper default cleanly before bank.h writes RAM words.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 runs non-mutating lane classification, canary-safe sub-word writes & protocol status probes.  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Policy Constructors, 4..128b Lane Classifier, Zero-Upper/Merge Sub-Word Write & Status ]----------- | || [B.3.1] OPS     ||
/** @brief Pack @-3 its/local CSR word [numa8|smt8|apic16|cpu_slot16|flags16]. */                                    // | || [B.3.1] DOC_PIL ||
OMNI_NODISCARD static inline uint64_t omni_reg_pack_its_local(                                                       // | || [B.3.1] FN_PIL1 ||
    uint8_t numa_node, uint8_t smt_sibling, uint16_t apic_id, uint16_t cpu_slot, uint16_t flags                      // | || [B.3.1] FN_PIL2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_PIL3 ||
  return (((uint64_t)numa_node) << OMNI_REG_ITS_LOCAL_NUMA_SHIFT)                                                    // | || [B.3.1] PIL_NM  ||
      | (((uint64_t)smt_sibling) << OMNI_REG_ITS_LOCAL_SMT_SHIFT)                                                    // | || [B.3.1] PIL_SM  ||
      | (((uint64_t)apic_id) << OMNI_REG_ITS_LOCAL_APIC_SHIFT)                                                       // | || [B.3.1] PIL_AP  ||
      | (((uint64_t)cpu_slot) << OMNI_REG_ITS_LOCAL_CPU_SHIFT)                                                       // | || [B.3.1] PIL_CP  ||
      | ((uint64_t)(flags & (uint16_t)OMNI_REG_ITS_LOCAL_FLAG_MASK));                                              // ==| || [B.3.1] PIL_FL  ||
}                                                                                                                    // | || [B.3.1] END_PIL ||
/** @brief Unpack @-3 its/local CSR word, rejecting dirty upper flag bits (bits 8..15 != 0). */                      // | || [B.3.1] DOC_UIL ||
OMNI_NODISCARD static inline bool omni_reg_unpack_its_local(                                                         // | || [B.3.1] FN_UIL1 ||
    uint64_t word,                                                                                                   // | || [B.3.1] FN_UIL2 ||
    uint8_t *OMNI_RESTRICT out_numa,                                                                                 // | || [B.3.1] FN_UIL3 ||
    uint8_t *OMNI_RESTRICT out_smt,                                                                                  // | || [B.3.1] FN_UIL4 ||
    uint16_t *OMNI_RESTRICT out_apic,                                                                                // | || [B.3.1] FN_UIL5 ||
    uint16_t *OMNI_RESTRICT out_cpu_slot,                                                                            // | || [B.3.1] FN_UIL6 ||
    uint16_t *OMNI_RESTRICT out_flags                                                                                // | || [B.3.1] FN_UIL7 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_UIL8 ||
  const uint16_t raw_fl = (uint16_t)(word & (uint64_t)OMNI_REG_ITS_LOCAL_U16_MASK);                                  // | || [B.3.1] UIL_FL  ||
  if ((raw_fl & (uint16_t)(~OMNI_REG_ITS_LOCAL_FLAG_MASK)) != 0U) { return false; }                                  // | || [B.3.1] UIL_CK  ||
  if (out_numa != OMNI_NULL) {                                                                                       // | || [B.3.1] UIL_NM1 ||
    const uint64_t nm = (word >> OMNI_REG_ITS_LOCAL_NUMA_SHIFT);                                                     // | || [B.3.1] UIL_NM2 ||
    *out_numa = (uint8_t)(nm & (uint64_t)OMNI_REG_ITS_LOCAL_U8_MASK);                                                // | || [B.3.1] UIL_NM3 ||
  }                                                                                                                  // | || [B.3.1] UIL_NME ||
  if (out_smt != OMNI_NULL) {                                                                                        // | || [B.3.1] UIL_SM1 ||
    const uint64_t sm = (word >> OMNI_REG_ITS_LOCAL_SMT_SHIFT);                                                      // | || [B.3.1] UIL_SM2 ||
    *out_smt = (uint8_t)(sm & (uint64_t)OMNI_REG_ITS_LOCAL_U8_MASK);                                                 // | || [B.3.1] UIL_SM3 ||
  }                                                                                                                  // | || [B.3.1] UIL_SME ||
  if (out_apic != OMNI_NULL) {                                                                                       // | || [B.3.1] UIL_AP1 ||
    const uint64_t ap = (word >> OMNI_REG_ITS_LOCAL_APIC_SHIFT);                                                     // | || [B.3.1] UIL_AP2 ||
    *out_apic = (uint16_t)(ap & (uint64_t)OMNI_REG_ITS_LOCAL_U16_MASK);                                              // | || [B.3.1] UIL_AP3 ||
  }                                                                                                                  // | || [B.3.1] UIL_APE ||
  if (out_cpu_slot != OMNI_NULL) {                                                                                   // | || [B.3.1] UIL_CP1 ||
    const uint64_t cp = (word >> OMNI_REG_ITS_LOCAL_CPU_SHIFT);                                                      // | || [B.3.1] UIL_CP2 ||
    *out_cpu_slot = (uint16_t)(cp & (uint64_t)OMNI_REG_ITS_LOCAL_U16_MASK);                                          // | || [B.3.1] UIL_CP3 ||
  }                                                                                                                  // | || [B.3.1] UIL_CPE ||
  if (out_flags != OMNI_NULL) { *out_flags = raw_fl; }                                                               // | || [B.3.1] UIL_WF  ||
  return true;                                                                                                     // ==| || [B.3.1] UIL_OK  ||
}                                                                                                                    // | || [B.3.1] END_UIL ||
/** @brief Pack @-6 yourself/clock CSR word [flags16 (bits 48..63) | ticks48 (bits 0..47)]. */                       // | || [B.3.1] DOC_PYC ||
OMNI_NODISCARD static inline uint64_t omni_reg_pack_yourself_clock(                                                  // | || [B.3.1] FN_PYC1 ||
    uint64_t ticks48, uint16_t flags                                                                                 // | || [B.3.1] FN_PYC2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_PYC3 ||
  return (ticks48 & OMNI_REG_YCLK_TICKS_MASK)                                                                        // | || [B.3.1] PYC_TK  ||
      | (((uint64_t)(flags & (uint16_t)OMNI_REG_YCLK_FLAG_MASK)) << OMNI_REG_YCLK_FLAGS_SHIFT);                    // ==| || [B.3.1] PYC_FL  ||
}                                                                                                                    // | || [B.3.1] END_PYC ||
/** @brief Unpack @-6 yourself/clock CSR word, rejecting dirty upper clock flag bits. */                             // | || [B.3.1] DOC_UYC ||
OMNI_NODISCARD static inline bool omni_reg_unpack_yourself_clock(                                                    // | || [B.3.1] FN_UYC1 ||
    uint64_t word,                                                                                                   // | || [B.3.1] FN_UYC2 ||
    uint64_t *OMNI_RESTRICT out_ticks48,                                                                             // | || [B.3.1] FN_UYC3 ||
    uint16_t *OMNI_RESTRICT out_flags                                                                                // | || [B.3.1] FN_UYC4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_UYC5 ||
  const uint16_t raw_fl = (uint16_t)(word >> OMNI_REG_YCLK_FLAGS_SHIFT);                                             // | || [B.3.1] UYC_FL  ||
  if ((raw_fl & (uint16_t)(~OMNI_REG_YCLK_FLAG_MASK)) != 0U) { return false; }                                       // | || [B.3.1] UYC_CK  ||
  if (out_ticks48 != OMNI_NULL) { *out_ticks48 = word & OMNI_REG_YCLK_TICKS_MASK; }                                  // | || [B.3.1] UYC_TK  ||
  if (out_flags != OMNI_NULL) { *out_flags = raw_fl; }                                                               // | || [B.3.1] UYC_WF  ||
  return true;                                                                                                     // ==| || [B.3.1] UYC_OK  ||
}                                                                                                                    // | || [B.3.1] END_UYC ||
/** @brief Return compiled active Leaf 0 Register Types policy card (reflecting O.4.1/O.4.2). */                     // | || [B.3.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_reg_types_cfg_t                                                                // | || [B.3.1] RET_DCF ||
omni_reg_types_default_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [B.3.1] FN_DCF  ||
  const omnicode_reg_types_cfg_t cfg = OMNI_REG_TYPES_DEFAULT_CFG;                                                   // | || [B.3.1] DCF_MK  ||
  return cfg;                                                                                                      // ==| || [B.3.1] DCF_RET ||
}                                                                                                                    // | || [B.3.1] END_DCF ||
/** @brief Return pure baseline survival fallback Leaf 0 policy card pinned to O.3 ideals. */                        // | || [B.3.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_reg_types_cfg_t                                                                // | || [B.3.1] RET_FCF ||
omni_reg_types_fallback_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.3.1] FN_FCF  ||
  const omnicode_reg_types_cfg_t cfg = OMNI_REG_TYPES_FALLBACK_CFG;                                                  // | || [B.3.1] FCF_MK  ||
  return cfg;                                                                                                      // ==| || [B.3.1] FCF_RET ||
}                                                                                                                    // | || [B.3.1] END_FCF ||
/** @brief Classify register lane width across {4,8,16,32,64,128}b via Floor 0 width.h cleanly. */                   // | || [B.3.1] DOC_CLN ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_classify_lane_bits(                             // | || [B.3.1] FN_CLN1 ||
    uint16_t bits, bool allow_subword                                                                                // | || [B.3.1] FN_CLN2 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_CLN3 ||
  if ((bits == (uint16_t)0U) || (bits == OMNI_REG_TYPES_VOID_U16)) {                                                 // | || [B.3.1] CLN_HLT ||
    return OMNI_REG_TYPES_HALT;                                                                                      // | || [B.3.1] CLN_RHL ||
  }                                                                                                                  // | || [B.3.1] CLN_EHL ||
  if (!omni_width_is_lane_bits(bits)) {                                                                              // | || [B.3.1] CLN_RBK ||
    return OMNI_REG_TYPES_ROLLBACK;                                                                                  // | || [B.3.1] CLN_RRB ||
  }                                                                                                                  // | || [B.3.1] CLN_ERB ||
  if (bits < (uint16_t)OMNI_REG_WORD_BITS) {                                                                         // | || [B.3.1] CLN_SUB ||
    return allow_subword ? OMNI_REG_TYPES_PROCEED : OMNI_REG_TYPES_AWAIT;                                            // | || [B.3.1] CLN_RSB ||
  }                                                                                                                  // | || [B.3.1] CLN_ESB ||
  return OMNI_REG_TYPES_PROCEED;                                                                                   // ==| || [B.3.1] CLN_RET ||
}                                                                                                                    // | || [B.3.1] END_CLN ||
/** @brief Apply Zero-Upper or Merge sub-word write across {4,8,16,32,64}b with Null-Sink guard. */                  // | || [B.3.1] DOC_SWW ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_apply_subword_write(                            // | || [B.3.1] FN_SWW1 ||
    uint64_t old_word,                                                                                               // | || [B.3.1] FN_SWW2 ||
    uint64_t val,                                                                                                    // | || [B.3.1] FN_SWW3 ||
    uint16_t lane_bits,                                                                                              // | || [B.3.1] FN_SWW4 ||
    bool zero_upper,                                                                                                 // | || [B.3.1] FN_SWW5 ||
    uint64_t *OMNI_RESTRICT out_word                                                                                 // | || [B.3.1] FN_SWW6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [B.3.1] FN_SWW7 ||
  uint64_t mask = (uint64_t)0U;                                                                                      // | || [B.3.1] SW_MSK  ||
  if ((lane_bits == (uint16_t)0U) || (lane_bits == OMNI_REG_TYPES_VOID_U16)) {                                       // | || [B.3.1] SW_HLT  ||
    return OMNI_REG_TYPES_HALT;                                                                                      // | || [B.3.1] SW_RHL  ||
  }                                                                                                                  // | || [B.3.1] SW_EHL  ||
  if (out_word == OMNI_NULL) {                                                                                       // | || [B.3.1] SW_NUL  ||
    return OMNI_REG_TYPES_ROLLBACK;                                                                                  // | || [B.3.1] SW_RNL  ||
  }                                                                                                                  // | || [B.3.1] SW_ENL  ||
  if (lane_bits == (uint16_t)OMNI_DUAL_RAIL2_BITS) {                                                                 // | || [B.3.1] SW_4    ||
    mask = OMNI_REG_SUBWORD_MASK4;                                                                                   // | || [B.3.1] SW_M4   ||
  } else if (lane_bits == (uint16_t)OMNI_DUAL_RAIL4_BITS) {                                                          // | || [B.3.1] SW_8    ||
    mask = OMNI_REG_SUBWORD_MASK8;                                                                                   // | || [B.3.1] SW_M8   ||
  } else if (lane_bits == (uint16_t)OMNI_DUAL_RAIL8_BITS) {                                                          // | || [B.3.1] SW_16   ||
    mask = OMNI_REG_SUBWORD_MASK16;                                                                                  // | || [B.3.1] SW_M16  ||
  } else if (lane_bits == (uint16_t)OMNI_DUAL_RAIL16_BITS) {                                                         // | || [B.3.1] SW_32   ||
    mask = OMNI_REG_SUBWORD_MASK32;                                                                                  // | || [B.3.1] SW_M32  ||
  } else if (lane_bits == (uint16_t)OMNI_REG_WORD_BITS) {                                                            // | || [B.3.1] SW_64   ||
    *out_word = val;                                                                                                 // | || [B.3.1] SW_W64  ||
    return OMNI_REG_TYPES_PROCEED;                                                                                   // | || [B.3.1] SW_R64  ||
  } else {                                                                                                           // | || [B.3.1] SW_BAD  ||
    return OMNI_REG_TYPES_ROLLBACK;                                                                                  // | || [B.3.1] SW_RBD  ||
  }                                                                                                                  // | || [B.3.1] SW_EIF  ||
  *out_word = zero_upper ? (val & mask) : ((old_word & (~mask)) | (val & mask));                                     // | || [B.3.1] SW_WR   ||
  return OMNI_REG_TYPES_PROCEED;                                                                                   // ==| || [B.3.1] SW_RET  ||
}                                                                                                                    // | || [B.3.1] END_SWW ||
/** @brief Evaluate non-mutating Leaf 0 protocol status for caller or default policy card. */                        // | || [B.3.1] DOC_PST ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status                                                          // | || [B.3.1] RET_PST ||
omni_reg_types_protocol_status(const omnicode_reg_types_cfg_t *probe_cfg) OMNI_NOEXCEPT {                            // | || [B.3.1] FN_PST  ||
  omnicode_reg_types_cfg_t resolved = OMNI_REG_TYPES_DEFAULT_CFG;                                                    // | || [B.3.1] PST_CFG ||
  omnicode_reg_types_source_t src = OMNI_REG_TYPES_SRC_FALLBACK;                                                     // | || [B.3.1] PST_SRC ||
  return omni_reg_types_resolve_cfg(probe_cfg, &resolved, &src);                                                   // ==| || [B.3.1] PST_RET ||
}                                                                                                                    // | || [B.3.1] END_PST ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] Z=-1 BOX  ||
// ||   : For Everyday Builders: Translates all 27 register pockets cleanly between signed indices, byte offsets,       : || [B.4] HUMAN     ||
// ||   :   human plane labels, guest vs supervisor write rules, and Zero-Upper sub-word writes without heap memory.    : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Operational Floor 3 Leaf 0 unifying 27-slot geometry, Option 4 -8/-7    : || [B.4] ENGINE    ||
// ||   :   cap48/bus & pair128 guards, Floor 0 nospec/span/width dogfooding & Null-Sink-Dominant policy resolution.    : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 0 4x4 Bench        | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: Register Types 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ]----------------+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header : Floor 3 Leaf 0 freestanding 4x4 state-machine bench (27 slots, 54 tokens, Option 4).      | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   Always Pass  : 10 OMNI_STATIC_ASSERT pins + O(1) sec1_always_pass() over 0xFF/0x01/0x0F.  | || [A.0] STEP_1    ||
// || | - [A.2]    [VALIDATE] Never Fail   : Non-destructive fault inversion, Option 4, priv/subword & Null-Sink guard. | || [A.0] STEP_2    ||
// || | - [A.3]    [TRIAD]    Live Gate    : 1 OMNI_TRIPWIRE + 1x triad_gate_core_ + legacy slot triad_gate().          | || [A.0] STEP_3    ||
// || | - [A.4]    [EMERGE]   1-Layer Up   : edge_probe() over 4..128b lanes, t4_meet & DAR_MAP (0x0301..0x0306).       | || [A.0] STEP_4    ||
// || | - [A.5]    [PROOF]    Proof Sheet  : Pure macro_from_ground(), live macro_clarity(), audit_verdict & VALID/SND. | || [A.0] STEP_5    ||
// || | - [A.6]    [WHY]      WHY/Contract : Z=-1 dual WHY & 22-key @audit_contract (domain=registers, asserts=11).     | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Calipers & O(1) Upstream Gate) | Z=0 ALWAYS_PASS ]---------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Pins Rev 5, 0x01 baton, 27==3^3, 54 Pronoun==Alias pairs, 208B/256B, Option 4 -8/-7 & 8B/20B PODs.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops register ABI drift, alias desync, Option 4 collision, or upstream skew before compile passes. | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 fires 10 OMNI_STATIC_ASSERT pins + O(1) sec1_always_pass(allow_injected_proceed).             | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all 10 pins & 0xFF/0x01/0x0F ok | 0:AWAIT -D inject | -1:ROLLBACK skew | NULL:HALT breach.  | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Ten Compile-Time ABI Calipers & O(1) Section 1 Always-Pass Evaluator ]----------------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA1_OP  ||
    (OMNI_REG_TYPES_INTERFACE_REV == OMNI_U_CONST(5))                                                                // | || [A.1.1] SA1_C1  ||
        && (OMNI_REGISTERS_INTERFACE_REV == OMNI_U_CONST(5))                                                         // | || [A.1.1] SA1_C2  ||
        && (OMNI_REG_TYPES_BATON_BIT == OMNI_U_CONST(0x01))                                                          // | || [A.1.1] SA1_C3  ||
        && (OMNI_REG_TYPES_BATON_MASK == OMNI_U_CONST(0x01))                                                         // | || [A.1.1] SA1_C4  ||
        && (OMNI_PRELUDE_ACTIVE_MASK == OMNI_REG_TYPES_UPSTREAM_PRELUDE_MASK)                                        // | || [A.1.1] SA1_C5  ||
        && (OMNI_CODES_BATON_BIT == OMNI_REG_TYPES_UPSTREAM_CODES_BIT)                                               // | || [A.1.1] SA1_C6  ||
        && (OMNI_TRIT_ACTIVE_MASK == OMNI_REG_TYPES_UPSTREAM_TRIT_MASK),                                             // | || [A.1.1] SA1_C7  ||
    reg_types_rev5_baton_upstream_pin,                                                                               // | || [A.1.1] SA1_NM  ||
    "Floor 3 Leaf 0 must lock Rev 5, baton 0x01, prelude 0xFF, codes 0x01 and trit 0x0F");                           // | || [A.1.1] SA1_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA2_OP  ||
    (OMNI_REG_TYPES_MODE_ALL == OMNI_U_CONST(0x0F))                                                                  // | || [A.1.1] SA2_C1  ||
        && (OMNI_REG_TYPES_MODE_Z0_LOCK == OMNI_U_CONST(0x08))                                                       // | || [A.1.1] SA2_C2  ||
        && ((OMNI_REG_TYPES_DEF_MODE_MASK & OMNI_REG_TYPES_MODE_Z0_LOCK) != OMNI_U_CONST(0))                         // | || [A.1.1] SA2_C3  ||
        && (OMNI_REG_TYPES_MODE_COUNT == OMNI_U_CONST(4)),                                                           // | || [A.1.1] SA2_C4  ||
    reg_types_mode_z0_lock_pin,                                                                                      // | || [A.1.1] SA2_NM  ||
    "Leaf 0 mode mask must keep 4 lanes with mandatory 0x08 Z0_LOCK armed");                                         // | || [A.1.1] SA2_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA3_OP  ||
    (OMNI_REG_SLOTS_TOTAL == OMNI_TRIBBLE3_STATES)                                                                   // | || [A.1.1] SA3_C1  ||
        && (OMNI_REG_ADDR_MIN == OMNI_TRIBBLE3_SIGNED_MIN)                                                           // | || [A.1.1] SA3_C2  ||
        && (OMNI_REG_ADDR_MAX == OMNI_TRIBBLE3_SIGNED_MAX)                                                           // | || [A.1.1] SA3_C3  ||
        && ((OMNI_REG_EXEC_COUNT + OMNI_REG_CSR_COUNT + OMNI_REG_EXT_COUNT)                                          // | || [A.1.1] SA3_C4A ||
            == OMNI_REG_STORED_SLOTS)                                                                                // | || [A.1.1] SA3_C4B ||
        && ((OMNI_REG_STORED_SLOTS + OMNI_U_CONST(1)) == OMNI_REG_SLOTS_TOTAL),                                      // | || [A.1.1] SA3_C5  ||
    reg_types_tribble3_partition_pin,                                                                                // | || [A.1.1] SA3_NM  ||
    "27 register slots must match Tribble3 3^3 (-13..+13) and partition 13+8+5+1");                                  // | || [A.1.1] SA3_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA4_OP  ||
    (OMNI_REGBANK_SIZE_BYTES == (OMNI_REG_STORED_SLOTS * OMNI_REG_WORD_BYTES))                                       // | || [A.1.1] SA4_C1  ||
        && ((OMNI_REGBANK_EXEC_SIZE_BYTES + OMNI_REGBANK_CSR_SIZE_BYTES                                              // | || [A.1.1] SA4_C2A ||
             + OMNI_REGBANK_EXT_SIZE_BYTES)                                                                          // | || [A.1.1] SA4_C2B ||
            == OMNI_REGBANK_SIZE_BYTES)                                                                              // | || [A.1.1] SA4_C3  ||
        && (OMNI_REGBANK_SIZE_BYTES < OMNI_REG_ALIGNED_BANK_BYTES)                                                   // | || [A.1.1] SA4_C4  ||
        && (OMNI_REG_ALIGNED_BANK_BYTES <= (OMNI_SECTOR_SIZE_BYTES / OMNI_U_CONST(2)))                               // | || [A.1.1] SA4_C5  ||
        && ((OMNI_REG_ALIGNED_BANK_BYTES + OMNI_REG_ZERO_PAGE_HANDOFF_BYTES                                          // | || [A.1.1] SA4_C6A ||
             + OMNI_REG_ZERO_PAGE_HAL_BUS_BYTES + OMNI_REG_ZERO_PAGE_BODY_CAPS_BYTES)                                // | || [A.1.1] SA4_C6B ||
            == OMNI_SECTOR_SIZE_BYTES)                                                                               // | || [A.1.1] SA4_C6C ||
        && ((OMNI_REG_CALLEE_SAVED_MASK | OMNI_REG_CALLER_SAVED_MASK) == OMNI_REG_EXEC_MASK_ALL)                     // | || [A.1.1] SA4_C7  ||
        && ((OMNI_REG_CALLEE_SAVED_MASK & OMNI_REG_CALLER_SAVED_MASK) == OMNI_U_CONST(0))                            // | || [A.1.1] SA4_C8  ||
        && ((OMNI_REG_CALLEE_SAVED_COUNT + OMNI_REG_CALLER_SAVED_COUNT) == OMNI_REG_EXEC_COUNT),                     // | || [A.1.1] SA4_C9  ||
    reg_types_regbank_half_sector_pin,                                                                               // | || [A.1.1] SA4_NM  ||
    "208B RegBank, 512B zero-page budget & 0x1007/0x0FF8 calling masks must align cleanly");                         // | || [A.1.1] SA4_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA5_OP  ||
    (OMNI_REG_OPTION4_BUS_SLOT == (-7)) && (OMNI_REG_OPTION4_RIGHTS_SLOT == (-8))                                    // | || [A.1.1] SA5_C1  ||
        && ((int)OMNI_REG_THEM == OMNI_REG_OPTION4_BUS_SLOT)                                                         // | || [A.1.1] SA5_C2  ||
        && ((int)OMNI_REG_BUS == OMNI_REG_OPTION4_BUS_SLOT)                                                          // | || [A.1.1] SA5_C3  ||
        && ((int)OMNI_REG_WHOSE == OMNI_REG_OPTION4_RIGHTS_SLOT)                                                     // | || [A.1.1] SA5_C4  ||
        && ((int)OMNI_REG_RIGHTS == OMNI_REG_OPTION4_RIGHTS_SLOT)                                                    // | || [A.1.1] SA5_C5  ||
        && ((OMNI_REG_CAP48_BITS + OMNI_REG_CAP48_RESERVED_BITS) == OMNI_REG_WORD_BITS)                              // | || [A.1.1] SA5_C6  ||
        && ((OMNI_REG_TYPES_CAP48_VALID_MASK ^ OMNI_REG_TYPES_CAP48_RESERVED_MASK)                                   // | || [A.1.1] SA5_C7  ||
            == OMNI_REG_SUBWORD_MASK64),                                                                             // | || [A.1.1] SA5_C8  ||
    reg_types_option4_cap48_bus_pin,                                                                                 // | || [A.1.1] SA5_NM  ||
    "Option 4 must pin @-8 whose/rights (48b+16b) and @-7 them/bus cleanly");                                        // | || [A.1.1] SA5_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA6_OP  ||
    ((int)OMNI_REG_NONE == 0) && ((int)OMNI_REG_SINK == 0)                                                           // | || [A.1.1] SA6_00  ||
        && ((int)OMNI_REG_THIS == 1) && ((int)OMNI_REG_CURSOR == 1)                                                  // | || [A.1.1] SA6_01  ||
        && ((int)OMNI_REG_MINE == 2) && ((int)OMNI_REG_HOME == 2)                                                    // | || [A.1.1] SA6_02  ||
        && ((int)OMNI_REG_OURS == 3) && ((int)OMNI_REG_SPOOL == 3)                                                   // | || [A.1.1] SA6_03  ||
        && ((int)OMNI_REG_IT == 4) && ((int)OMNI_REG_VALUE == 4)                                                     // | || [A.1.1] SA6_04  ||
        && ((int)OMNI_REG_I == 5) && ((int)OMNI_REG_SELF == 5)                                                       // | || [A.1.1] SA6_05  ||
        && ((int)OMNI_REG_YOU == 6) && ((int)OMNI_REG_CALLER == 6)                                                   // | || [A.1.1] SA6_06  ||
        && ((int)OMNI_REG_THEY == 7) && ((int)OMNI_REG_OTHER == 7)                                                   // | || [A.1.1] SA6_07  ||
        && ((int)OMNI_REG_MYSELF == 8) && ((int)OMNI_REG_STATE == 8)                                                 // | || [A.1.1] SA6_08  ||
        && ((int)OMNI_REG_EACH == 9) && ((int)OMNI_REG_TURN == 9)                                                    // | || [A.1.1] SA6_09  ||
        && ((int)OMNI_REG_ALL == 10) && ((int)OMNI_REG_LIMIT == 10)                                                  // | || [A.1.1] SA6_10  ||
        && ((int)OMNI_REG_WHOM == 11) && ((int)OMNI_REG_SOURCE == 11)                                                // | || [A.1.1] SA6_11  ||
        && ((int)OMNI_REG_WHICH == 12) && ((int)OMNI_REG_TARGET == 12)                                               // | || [A.1.1] SA6_12  ||
        && ((int)OMNI_REG_WE == 13) && ((int)OMNI_REG_LINK == 13),                                                   // | || [A.1.1] SA6_13  ||
    reg_types_54_token_pos_parity_pin,                                                                               // | || [A.1.1] SA6_NM  ||
    "All 14 center/positive Pronoun==Alias enum pairs (0..+13) must stay locked 1:1");                               // | || [A.1.1] SA6_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA7_OP  ||
    ((int)OMNI_REG_THAT == (-1)) && ((int)OMNI_REG_GROUND == (-1))                                                   // | || [A.1.1] SA7_01  ||
        && ((int)OMNI_REG_THEIRS == (-2)) && ((int)OMNI_REG_DOMAIN == (-2))                                          // | || [A.1.1] SA7_02  ||
        && ((int)OMNI_REG_ITS == (-3)) && ((int)OMNI_REG_LOCAL == (-3))                                              // | || [A.1.1] SA7_03  ||
        && ((int)OMNI_REG_ITSELF == (-4)) && ((int)OMNI_REG_TRUTH == (-4))                                           // | || [A.1.1] SA7_04  ||
        && ((int)OMNI_REG_ME == (-5)) && ((int)OMNI_REG_SHIELD == (-5))                                              // | || [A.1.1] SA7_05  ||
        && ((int)OMNI_REG_YOURSELF == (-6)) && ((int)OMNI_REG_CLOCK == (-6))                                         // | || [A.1.1] SA7_06  ||
        && ((int)OMNI_REG_THEM == (-7)) && ((int)OMNI_REG_BUS == (-7))                                               // | || [A.1.1] SA7_07  ||
        && ((int)OMNI_REG_WHOSE == (-8)) && ((int)OMNI_REG_RIGHTS == (-8))                                           // | || [A.1.1] SA7_08  ||
        && ((int)OMNI_REG_ANY == (-9)) && ((int)OMNI_REG_IRQ == (-9))                                                // | || [A.1.1] SA7_09  ||
        && ((int)OMNI_REG_SOME == (-10)) && ((int)OMNI_REG_DMA == (-10))                                             // | || [A.1.1] SA7_10  ||
        && ((int)OMNI_REG_THOSE == (-11)) && ((int)OMNI_REG_VECTOR == (-11))                                         // | || [A.1.1] SA7_11  ||
        && ((int)OMNI_REG_THESE == (-12)) && ((int)OMNI_REG_SURFACE == (-12))                                        // | || [A.1.1] SA7_12  ||
        && ((int)OMNI_REG_US == (-13)) && ((int)OMNI_REG_POWER == (-13))                                             // | || [A.1.1] SA7_13  ||
        && (OMNI_REG_TOKEN_ROSTER_COUNT == (OMNI_REG_SLOTS_TOTAL * OMNI_U_CONST(2))),                                // | || [A.1.1] SA7_54  ||
    reg_types_54_token_neg_parity_pin,                                                                               // | || [A.1.1] SA7_NM  ||
    "All 13 negative Pronoun==Alias enum pairs (-1..-13) and 54-token sum must lock 1:1");                           // | || [A.1.1] SA7_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA8_OP  ||
    sizeof(omnicode_reg_types_cfg_t) == (size_t)OMNI_REG_TYPES_CFG_BYTES,                                            // | || [A.1.1] SA8_C1  ||
    reg_types_cfg_size_8b_pin,                                                                                       // | || [A.1.1] SA8_NM  ||
    "omnicode_reg_types_cfg_t must occupy exactly 8 bytes with zero padding");                                       // | || [A.1.1] SA8_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA9_OP  ||
    sizeof(omnicode_reg_types_flight_card_t) == (size_t)OMNI_REG_TYPES_FLIGHT_CARD_BYTES,                            // | || [A.1.1] SA9_C1  ||
    reg_types_flight_card_size_20b_pin,                                                                              // | || [A.1.1] SA9_NM  ||
    "omnicode_reg_types_flight_card_t must occupy exactly 20 bytes with zero padding");                              // | || [A.1.1] SA9_MS  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] SA10_OP ||
    ((int)OMNI_REG_TYPES_HALT < (int)OMNI_REG_TYPES_ROLLBACK)                                                        // | || [A.1.1] SA10_C1 ||
        && ((int)OMNI_REG_TYPES_ROLLBACK < (int)OMNI_REG_TYPES_AWAIT)                                                // | || [A.1.1] SA10_C2 ||
        && ((int)OMNI_REG_TYPES_AWAIT < (int)OMNI_REG_TYPES_PROCEED)                                                 // | || [A.1.1] SA10_C3 ||
        && ((int)OMNI_REG_TYPES_CPI_TRIP < (int)OMNI_REG_TYPES_CPI_THROW)                                            // | || [A.1.1] SA10_C4 ||
        && ((int)OMNI_REG_TYPES_CPI_THROW < (int)OMNI_REG_TYPES_CPI_CATCH)                                           // | || [A.1.1] SA10_C5 ||
        && ((int)OMNI_REG_TYPES_CPI_CATCH < (int)OMNI_REG_TYPES_CPI_CLEAR)                                           // | || [A.1.1] SA10_C6 ||
        && ((int)OMNI_REG_TYPES_SRC_FALLBACK == 0)                                                                   // | || [A.1.1] SA10_C7 ||
        && ((int)OMNI_REG_TYPES_SRC_CONFIG == 1)                                                                     // | || [A.1.1] SA10_C8 ||
        && ((int)OMNI_REG_TYPES_SRC_DATA == 2)                                                                       // | || [A.1.1] SA10_C9 ||
        && ((int)OMNI_REG_TYPES_SRC_CONFIG_DATA == 3)                                                                // | || [A.1.1] SA10_CD ||
        && (((int)OMNI_REG_TYPES_SRC_CONFIG | (int)OMNI_REG_TYPES_SRC_DATA)                                          // | || [A.1.1] SA10_O1 ||
            == (int)OMNI_REG_TYPES_SRC_CONFIG_DATA)                                                                  // | || [A.1.1] SA10_O2 ||
        && (OMNI_REG_PRIV_MODE_COUNT == OMNI_U_CONST(2))                                                             // | || [A.1.1] SA10_CA ||
        && (OMNI_REG_SUBWORD_MODE_COUNT == OMNI_U_CONST(2)),                                                         // | || [A.1.1] SA10_CB ||
    reg_types_twin_rail_lattice_pin,                                                                                 // | || [A.1.1] SA10_NM ||
    "Twin-Rail -SI/CPI- lattices, provenance tags and priv/subword counts must stay monotone");                      // | || [A.1.1] SA10_MS ||
/** @brief O(1) Section 1 Always-Pass geometry, upstream seal & injected-config posture check. */                    // | || [A.1.1] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status                                                          // | || [A.1.1] RET_S1  ||
omni_reg_types_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                         // | || [A.1.1] FN_S1   ||
  const omnicode_reg_types_cfg_t def_c = OMNI_REG_TYPES_DEFAULT_CFG;                                                 // | || [A.1.1] S1_DEF  ||
  const bool up_ok = ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                           // | || [A.1.1] S1_UP1  ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_REG_TYPES_UPSTREAM_PRELUDE_MASK)                      // | || [A.1.1] S1_UP2  ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.1.1] S1_UP3  ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_REG_TYPES_UPSTREAM_CODES_BIT)                             // | || [A.1.1] S1_UP4  ||
      && ((uint32_t)OMNI_TRIT_SEALED != 0U)                                                                          // | || [A.1.1] S1_UP5  ||
      && ((uint32_t)OMNI_TRIT_ACTIVE_MASK == (uint32_t)OMNI_REG_TYPES_UPSTREAM_TRIT_MASK);                           // | || [A.1.1] S1_UP6  ||
  const bool pod_ok = (sizeof(omnicode_reg_types_cfg_t) == (size_t)OMNI_REG_TYPES_CFG_BYTES)                         // | || [A.1.1] S1_PD1  ||
      && (sizeof(omnicode_reg_types_flight_card_t) == (size_t)OMNI_REG_TYPES_FLIGHT_CARD_BYTES);                     // | || [A.1.1] S1_PD2  ||
  const bool def_ok = (omni_reg_types_validate_cfg(&def_c) >= OMNI_REG_TYPES_AWAIT);                                 // | || [A.1.1] S1_DOK  ||
  OMNI_TRIPWIRE_GATE(up_ok && pod_ok && def_ok, OMNI_REG_TYPES_HALT);                                                // | || [A.1.1] S1_TRP  ||
  if (!allow_injected_proceed && (OMNI_REG_TYPES_CFG_INJECTED > 0)) {                                                // | || [A.1.1] S1_INJ  ||
    return OMNI_REG_TYPES_AWAIT;                                                                                     // | || [A.1.1] S1_AWT  ||
  }                                                                                                                  // | || [A.1.1] S1_EIN  ||
  return OMNI_REG_TYPES_PROCEED;                                                                                   // ==| || [A.1.1] S1_RET  ||
}                                                                                                                    // | || [A.1.1] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion, Option 4 & Sub-Word Audit) | Z=0 NEVER_FAIL ]------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Inverts void/disarmed Z0_LOCK (-2), stale/bad-flag (-1), narrowed (0) & checks slots/Option 4/SW.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves Null-Sink Dominance, guest CSR lock, cap48 hygiene & Zero-Upper/Merge purity on stack.       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs sec2_never_fail() strictly 1x & exposes preserved bool omni_reg_types_self_audit().      | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED all faults invert | 0:AWAIT narrow/fallback | -1:ROLLBACK bad rev/slot | NULL:HALT breach.  | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Non-Destructive Fault-Inversion Bench & Legacy Self-Audit Entrypoint ]----------------------------- | || [A.2.1] FAULTS  ||
/** @brief Section 2 Never-Fail adversarial fault inversion, Option 4 & sub-word integrity sweep. */                 // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status                                                          // | || [A.2.1] RET_S2  ||
omni_reg_types_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                 // | || [A.2.1] FN_S2   ||
  const omnicode_reg_types_cfg_t nom = OMNI_REG_TYPES_FALLBACK_CFG;                                                  // | || [A.2.1] S2_NOM  ||
  omnicode_reg_types_cfg_t void_c = nom;                                                                             // | || [A.2.1] S2_VDC  ||
  omnicode_reg_types_cfg_t noz0_c = nom;                                                                             // | || [A.2.1] S2_NZ0  ||
  omnicode_reg_types_cfg_t stl_c = nom;                                                                              // | || [A.2.1] S2_STL  ||
  omnicode_reg_types_cfg_t him_c = nom;                                                                              // | || [A.2.1] S2_HIM  ||
  omnicode_reg_types_cfg_t bbl_c = nom;                                                                              // | || [A.2.1] S2_BBL  ||
  omnicode_reg_types_cfg_t nrw_c = nom;                                                                              // | || [A.2.1] S2_NRW  ||
  omnicode_reg_types_cfg_t sink = nom;                                                                               // | || [A.2.1] S2_SNK  ||
  omnicode_reg_types_source_t src = OMNI_REG_TYPES_SRC_DATA;                                                         // | || [A.2.1] S2_SRC  ||
  const omnicode_reg_types_source_t exp_src = (OMNI_REG_TYPES_CFG_INJECTED > 0)                                      // | || [A.2.1] S2_ES1  ||
      ? OMNI_REG_TYPES_SRC_CONFIG : OMNI_REG_TYPES_SRC_FALLBACK;                                                     // | || [A.2.1] S2_ES2  ||
  char flip[OMNI_REG_TRIBBLE_BUF_BYTES];                                                                             // | || [A.2.1] S2_FLP  ||
  char back[OMNI_REG_TRIBBLE_BUF_BYTES];                                                                             // | || [A.2.1] S2_BCK  ||
  uint8_t plane = (uint8_t)OMNI_REG_PLANE_COUNT;                                                                     // | || [A.2.1] S2_PLN  ||
  uint64_t sw_zup = OMNI_REG_TYPES_CANARY_U64;                                                                       // | || [A.2.1] S2_ZUP  ||
  uint64_t sw_mrg = OMNI_REG_TYPES_CANARY_U64;                                                                       // | || [A.2.1] S2_MRG  ||
  uint64_t sw_cny = OMNI_REG_TYPES_CANARY_U64;                                                                       // | || [A.2.1] S2_CNY  ||
  const char *pid_e = omni_reg_plane_as_id((uint8_t)OMNI_PLANE_EXEC_POSITIVE);                                       // | || [A.2.1] S2_PID  ||
  bool cfg_ok;                                                                                                       // | || [A.2.1] S2_CFOK ||
  bool snk_ok;                                                                                                       // | || [A.2.1] S2_SKOK ||
  bool geo_ok;                                                                                                       // | || [A.2.1] S2_GEOK ||
  bool sw_ok;                                                                                                        // | || [A.2.1] S2_SWOK ||
  void_c.version_tag = OMNI_REG_TYPES_VOID_REV32;                                                                    // | || [A.2.1] MK_VDC  ||
  noz0_c.mode_mask = OMNI_REG_TYPES_POISON_NO_Z0_LOCK;                                                               // | || [A.2.1] MK_NZ0  ||
  stl_c.version_tag = OMNI_REG_TYPES_STALE_REV4;                                                                     // | || [A.2.1] MK_STL  ||
  him_c.mode_mask = OMNI_REG_TYPES_POISON_HIGH_MODE;                                                                 // | || [A.2.1] MK_HIM  ||
  bbl_c.guest_csr_readonly = OMNI_REG_TYPES_BAD_BOOL_FLAG;                                                           // | || [A.2.1] MK_BBL  ||
  nrw_c.mode_mask = OMNI_REG_TYPES_NARROWED_MODE;                                                                    // | || [A.2.1] MK_NRW  ||
  cfg_ok = (omni_reg_types_validate_cfg((const omnicode_reg_types_cfg_t *)OMNI_NULL)                                 // | || [A.2.1] C_NP1   ||
            == OMNI_REG_TYPES_ROLLBACK)                                                                              // | || [A.2.1] C_NP2   ||
      && (omni_reg_types_validate_cfg(&nom) == OMNI_REG_TYPES_PROCEED)                                               // | || [A.2.1] C_NOM   ||
      && (omni_reg_types_validate_cfg(&void_c) == OMNI_REG_TYPES_HALT)                                               // | || [A.2.1] C_VDC   ||
      && (omni_reg_types_validate_cfg(&noz0_c) == OMNI_REG_TYPES_HALT)                                               // | || [A.2.1] C_NZ0   ||
      && (omni_reg_types_validate_cfg(&stl_c) == OMNI_REG_TYPES_ROLLBACK)                                            // | || [A.2.1] C_STL   ||
      && (omni_reg_types_validate_cfg(&him_c) == OMNI_REG_TYPES_ROLLBACK)                                            // | || [A.2.1] C_HIM   ||
      && (omni_reg_types_validate_cfg(&bbl_c) == OMNI_REG_TYPES_ROLLBACK)                                            // | || [A.2.1] C_BBL   ||
      && (omni_reg_types_validate_cfg(&nrw_c) == OMNI_REG_TYPES_AWAIT);                                              // | || [A.2.1] C_NRW   ||
  sink.version_tag = OMNI_REG_TYPES_CANARY_TAG;                                                                      // | || [A.2.1] MK_CNY  ||
  snk_ok = (omni_reg_types_resolve_cfg(                                                                              // | || [A.2.1] S_DM1   ||
                &noz0_c, (omnicode_reg_types_cfg_t *)OMNI_NULL, &src) == OMNI_REG_TYPES_HALT)                        // | || [A.2.1] S_DM2   ||
      && (src == OMNI_REG_TYPES_SRC_DATA)                                                                            // | || [A.2.1] S_DM3   ||
      && (omni_reg_types_resolve_cfg(                                                                                // | || [A.2.1] S_NR1   ||
              &nom, (omnicode_reg_types_cfg_t *)OMNI_NULL, &src) == OMNI_REG_TYPES_ROLLBACK)                         // | || [A.2.1] S_NR2   ||
      && (omni_reg_types_resolve_cfg(&stl_c, &sink, &src) == OMNI_REG_TYPES_ROLLBACK)                                // | || [A.2.1] S_RBK   ||
      && (sink.version_tag == OMNI_REG_TYPES_CANARY_TAG)                                                             // | || [A.2.1] S_CNY   ||
      && (omni_reg_types_resolve_cfg(                                                                                // | || [A.2.1] S_FB1   ||
              (const omnicode_reg_types_cfg_t *)OMNI_NULL, &sink, &src) == OMNI_REG_TYPES_AWAIT)                     // | || [A.2.1] S_FB2   ||
      && (src == exp_src);                                                                                           // | || [A.2.1] S_FB3   ||
  omni_tribble_negate("0+-", flip);                                                                                  // | || [A.2.1] T_NG1   ||
  omni_tribble_negate(flip, back);                                                                                   // | || [A.2.1] T_NG2   ||
  geo_ok = (omni_reg_canonical_slot((int8_t)OMNI_REG_NONE) == 0)                                                     // | || [A.2.1] G_SL0   ||
      && (omni_reg_canonical_slot((int8_t)OMNI_REG_WE) == (int)OMNI_REG_EXEC_COUNT)                                  // | || [A.2.1] G_SL13  ||
      && (omni_reg_canonical_slot((int8_t)OMNI_REG_US) == (int)OMNI_REG_STORED_SLOTS)                                // | || [A.2.1] G_SL26  ||
      && (omni_reg_canonical_slot(OMNI_REG_TYPES_OOB_POS14) == OMNI_REG_SLOT_INVALID)                                // | || [A.2.1] G_SLO   ||
      && (omni_reg_storage_offset((int8_t)OMNI_REG_NONE) == (int16_t)OMNI_REG_OFFSET_UNBACKED)                       // | || [A.2.1] G_OF0   ||
      && (omni_reg_storage_offset((int8_t)OMNI_REG_THIS) == (int16_t)OMNI_REGBANK_EXEC_OFFSET)                       // | || [A.2.1] G_OF1   ||
      && (omni_reg_storage_offset((int8_t)OMNI_REG_THAT) == (int16_t)OMNI_REGBANK_CSR_OFFSET)                        // | || [A.2.1] G_OFN1  ||
      && (omni_reg_storage_offset((int8_t)OMNI_REG_US)                                                               // | || [A.2.1] G_OFN13 ||
          == (int16_t)(OMNI_REGBANK_SIZE_BYTES - OMNI_REG_WORD_BYTES))                                               // | || [A.2.1] G_OFN2  ||
      && (omni_reg_storage_offset(OMNI_REG_TYPES_OOB_POS14) == (int16_t)OMNI_REG_OFFSET_INVALID)                     // | || [A.2.1] G_OFO   ||
      && (omni_reg_plane_for_index((int8_t)OMNI_REG_THAT) == (uint8_t)OMNI_PLANE_CSR_NEGATIVE)                       // | || [A.2.1] G_PL1   ||
      && (omni_reg_plane_polarity((uint8_t)OMNI_PLANE_CSR_NEGATIVE) == (int8_t)(-1))                                 // | || [A.2.1] G_PL2   ||
      && (omni_reg_plane_for_index(OMNI_REG_TYPES_OOB_POS14) == (uint8_t)OMNI_REG_PLANE_COUNT)                       // | || [A.2.1] G_PLO   ||
      && (pid_e != OMNI_NULL)                                                                                        // | || [A.2.1] G_PID1  ||
      && omni_span_bytes_eq(pid_e, "exec_positive", (size_t)OMNI_REG_PLANE_ID_EXEC_LEN)                              // | || [A.2.1] G_PID2  ||
      && (omni_reg_plane_as_id((uint8_t)OMNI_REG_PLANE_COUNT) == OMNI_NULL)                                          // | || [A.2.1] G_PID3  ||
      && omni_span_bytes_eq(flip, "0-+", (size_t)OMNI_REG_TRIBBLE_LEN)                                               // | || [A.2.1] G_TR1   ||
      && omni_span_bytes_eq(back, "0+-", (size_t)OMNI_REG_TRIBBLE_LEN)                                               // | || [A.2.1] G_TR2   ||
      && omni_tribble_is_valid("0+-") && !omni_tribble_is_valid("00?")                                               // | || [A.2.1] G_TR3   ||
      && !omni_tribble_is_valid((const char *)OMNI_NULL)                                                             // | || [A.2.1] G_TR4   ||
      && !omni_tribble_encode_index(OMNI_REG_TYPES_OOB_POS14, flip)                                                  // | || [A.2.1] G_TR5   ||
      && !omni_tribble_decode_index("00?", (int8_t *)OMNI_NULL)                                                      // | || [A.2.1] G_TR6   ||
      && omni_parse_plane_id_bytes(                                                                                  // | || [A.2.1] G_PP1A  ||
          "  exec_positive ", (size_t)OMNI_REG_TYPES_PADDED_EXEC_LEN, &plane)                                        // | || [A.2.1] G_PP1B  ||
      && (plane == (uint8_t)OMNI_PLANE_EXEC_POSITIVE)                                                                // | || [A.2.1] G_PP2   ||
      && !omni_parse_plane_id_bytes("bad_plane", (size_t)OMNI_REG_TYPES_BAD_PLANE_LEN, &plane)                       // | || [A.2.1] G_PP3   ||
      && !omni_parse_plane_id_bytes((const char *)OMNI_NULL, (size_t)0U, &plane)                                     // | || [A.2.1] G_PP4   ||
      && omni_reg_is_option4_rights_slot((int8_t)OMNI_REG_WHOSE)                                                     // | || [A.2.1] G_OPR   ||
      && omni_reg_is_option4_bus_slot((int8_t)OMNI_REG_THEM)                                                         // | || [A.2.1] G_OPB   ||
      && !omni_reg_is_option4_rights_slot((int8_t)OMNI_REG_THEM)                                                     // | || [A.2.1] G_OPX   ||
      && omni_reg_cap48_is_clean(OMNI_REG_TYPES_PROBE_CAP48_CLEAN)                                                   // | || [A.2.1] G_C48C  ||
      && !omni_reg_cap48_is_clean(OMNI_REG_TYPES_PROBE_CAP48_DIRTY)                                                  // | || [A.2.1] G_C48D  ||
      && omni_reg_bus_ptr_is_clean((uint64_t)0U)                                                                     // | || [A.2.1] G_BS0   ||
      && omni_reg_bus_ptr_is_clean(OMNI_REG_TYPES_PROBE_BUS_CLEAN)                                                   // | || [A.2.1] G_BSC   ||
      && !omni_reg_bus_ptr_is_clean(OMNI_REG_TYPES_PROBE_BUS_DIRTY)                                                  // | || [A.2.1] G_BSD   ||
      && !omni_reg_bus_ptr_is_clean(OMNI_REG_SUBWORD_MASK64)                                                         // | || [A.2.1] G_BSV   ||
      && !omni_reg_can_write_slot((int8_t)OMNI_REG_NONE, (uint8_t)OMNI_REG_PRIV_SUPERVISOR, true)                    // | || [A.2.1] G_WZ0   ||
      && omni_reg_can_write_slot((int8_t)OMNI_REG_IT, (uint8_t)OMNI_REG_PRIV_GUEST, true)                            // | || [A.2.1] G_WEX   ||
      && !omni_reg_can_write_slot((int8_t)OMNI_REG_WHOSE, (uint8_t)OMNI_REG_PRIV_GUEST, true)                        // | || [A.2.1] G_WGRO  ||
      && omni_reg_can_write_slot((int8_t)OMNI_REG_WHOSE, (uint8_t)OMNI_REG_PRIV_GUEST, false)                        // | || [A.2.1] G_WGRW  ||
      && omni_reg_can_write_slot((int8_t)OMNI_REG_WHOSE, (uint8_t)OMNI_REG_PRIV_SUPERVISOR, true)                    // | || [A.2.1] G_WSUP  ||
      && !omni_reg_can_write_slot(OMNI_REG_TYPES_OOB_POS14, (uint8_t)OMNI_REG_PRIV_SUPERVISOR, true)                 // | || [A.2.1] G_WOOB  ||
      && omni_reg_pair128_is_valid((int8_t)OMNI_REG_IT, (int8_t)OMNI_REG_I)                                          // | || [A.2.1] G_P12A  ||
      && omni_reg_pair128_is_valid((int8_t)OMNI_REG_THAT, (int8_t)OMNI_REG_THEIRS)                                   // | || [A.2.1] G_P12B  ||
      && !omni_reg_pair128_is_valid((int8_t)OMNI_REG_WHOSE, (int8_t)OMNI_REG_ANY)                                    // | || [A.2.1] G_P12C  ||
      && !omni_reg_pair128_is_valid((int8_t)OMNI_REG_NONE, (int8_t)OMNI_REG_THIS)                                    // | || [A.2.1] G_P12D  ||
      && omni_reg_is_callee_saved((int8_t)OMNI_REG_THIS)                                                             // | || [A.2.1] G_CL1   ||
      && omni_reg_is_callee_saved((int8_t)OMNI_REG_WE)                                                               // | || [A.2.1] G_CL13  ||
      && omni_reg_is_caller_saved((int8_t)OMNI_REG_IT)                                                               // | || [A.2.1] G_CR4   ||
      && !omni_reg_is_callee_saved((int8_t)OMNI_REG_IT)                                                              // | || [A.2.1] G_NCL4  ||
      && !omni_reg_is_caller_saved((int8_t)OMNI_REG_NONE)                                                            // | || [A.2.1] G_NCR0  ||
      && !omni_reg_is_callee_saved((int8_t)OMNI_REG_THAT);                                                           // | || [A.2.1] G_NCLN1 ||
  sw_ok = (omni_reg_apply_subword_write(                                                                             // | || [A.2.1] SW_1A   ||
               OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                          // | || [A.2.1] SW_1B   ||
               (uint16_t)OMNI_DUAL_RAIL4_BITS, true, &sw_zup) == OMNI_REG_TYPES_PROCEED)                             // | || [A.2.1] SW_1C   ||
      && (sw_zup == (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK8))                                         // | || [A.2.1] SW_1D   ||
      && (omni_reg_apply_subword_write(                                                                              // | || [A.2.1] SW_2A   ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [A.2.1] SW_2B   ||
              (uint16_t)OMNI_DUAL_RAIL4_BITS, false, &sw_mrg) == OMNI_REG_TYPES_PROCEED)                             // | || [A.2.1] SW_2C   ||
      && (sw_mrg == ((OMNI_REG_TYPES_PROBE_OLD_WORD & (~OMNI_REG_SUBWORD_MASK8))                                     // | || [A.2.1] SW_2D   ||
                     | (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK8)))                                     // | || [A.2.1] SW_2E   ||
      && (omni_reg_apply_subword_write(                                                                              // | || [A.2.1] SW_3A   ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [A.2.1] SW_3B   ||
              (uint16_t)0U, true, (uint64_t *)OMNI_NULL) == OMNI_REG_TYPES_HALT)                                     // | || [A.2.1] SW_3C   ||
      && (omni_reg_apply_subword_write(                                                                              // | || [A.2.1] SW_4A   ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [A.2.1] SW_4B   ||
              OMNI_REG_TYPES_BAD_LANE_BITS6, true, &sw_cny) == OMNI_REG_TYPES_ROLLBACK)                              // | || [A.2.1] SW_4C   ||
      && (sw_cny == OMNI_REG_TYPES_CANARY_U64);                                                                      // | || [A.2.1] SW_4D   ||
  OMNI_TRIPWIRE_GATE(cfg_ok && snk_ok && geo_ok && sw_ok, OMNI_REG_TYPES_HALT);                                      // | || [A.2.1] S2_TRP  ||
  return OMNI_REG_TYPES_PROCEED;                                                                                   // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Legacy Leaf 0 self-audit wrapper delegating cleanly to Section 2 Never-Fail bench. */                     // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_reg_types_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2.1] FN_SA   ||
  return omni_reg_types_sec2_never_fail() == OMNI_REG_TYPES_PROCEED;                                               // ==| || [A.2.1] SA_RET  ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live 4-Signal Quad & Tripwire Interlock | Z=0 TRIAD ]------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Binds compile-time OMNI_TRIPWIRE, 1x triad_gate_core_, cfg_triad_gate & legacy slot triad_gate.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Release-safe 4-Signal Quad checks active while avoiding redundant 2x Section 2 self-audits.   | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 pins OMNI_TRIPWIRE + internal 1x core + public policy and signed-index triad gates.           | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED nominal | 0:AWAIT fallback/narrow | -1:ROLLBACK skew | NULL:HALT poison/audit drift.        | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Policy Gate Core & Legacy Signed-Index Triad Gate ]------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_REGISTERS_INTERFACE_REV == OMNI_U_CONST(5))                                                                // | || [A.3.1] WIRE_2  ||
        && (OMNI_REG_SLOTS_TOTAL == OMNI_U_CONST(27))                                                                // | || [A.3.1] WIRE_3  ||
        && (OMNI_REG_TOKEN_ROSTER_COUNT == OMNI_U_CONST(54)),                                                        // | || [A.3.1] WIRE_4  ||
    reg_types_rev5_wire,                                                                                             // | || [A.3.1] WIRE_5  ||
    "Tripwire: Floor 3 registers/types.h must lock Rev 5, 27 tribble slots and 54 tokens");                        // ==| || [A.3.1] WIRE_6  ||
/** @brief Single-pass internal Section 3 Triad Gate reusing pre-computed sec2_ok cleanly. */                        // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_types_triad_gate_core_(                         // | || [A.3.1] FN_TGC1 ||
    const omnicode_reg_types_cfg_t *cfg,                                                                             // | || [A.3.1] FN_TGC2 ||
    omnicode_reg_types_source_t caller_src,                                                                          // | || [A.3.1] FN_TGCS ||
    bool sec2_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_reg_types_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [A.3.1] FN_TGC4 ||
    omnicode_reg_types_source_t *OMNI_RESTRICT out_src                                                               // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  omnicode_reg_types_cfg_t local_cfg = OMNI_REG_TYPES_DEFAULT_CFG;                                                   // | || [A.3.1] TGC_CF  ||
  omnicode_reg_types_source_t local_src = OMNI_REG_TYPES_SRC_FALLBACK;                                               // | || [A.3.1] TGC_SR  ||
  enum omnicode_reg_types_status st;                                                                                 // | || [A.3.1] TGC_ST  ||
  OMNI_TRIPWIRE_GATE(sec2_ok, OMNI_REG_TYPES_HALT);                                                                  // | || [A.3.1] TGC_WIR ||
  st = omni_reg_types_resolve_cfg_from(cfg, caller_src, &local_cfg, &local_src);                                     // | || [A.3.1] TGC_RES ||
  OMNI_TRIPWIRE_GATE(st != OMNI_REG_TYPES_HALT, OMNI_REG_TYPES_HALT);                                                // | || [A.3.1] TGC_HLT ||
  OMNI_THROW_IF(st == OMNI_REG_TYPES_ROLLBACK, OMNI_REG_TYPES_ROLLBACK);                                             // | || [A.3.1] TGC_RBK ||
  if (out_res != OMNI_NULL) {                                                                                        // | || [A.3.1] TGC_W1  ||
    *out_res = local_cfg;                                                                                            // | || [A.3.1] TGC_W2  ||
  }                                                                                                                  // | || [A.3.1] TGC_WE  ||
  if (out_src != OMNI_NULL) {                                                                                        // | || [A.3.1] TGC_S1  ||
    *out_src = local_src;                                                                                            // | || [A.3.1] TGC_S2  ||
  }                                                                                                                  // | || [A.3.1] TGC_SE  ||
  OMNI_CLEAR_IF(st == OMNI_REG_TYPES_PROCEED, OMNI_REG_TYPES_PROCEED);                                               // | || [A.3.1] TGC_CLR ||
  return OMNI_CATCH_OR(st == OMNI_REG_TYPES_AWAIT, OMNI_REG_TYPES_AWAIT, OMNI_REG_TYPES_HALT);                     // ==| || [A.3.1] TGC_RET ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 policy Triad Gate routing caller card through live 4-Signal Quad. */                     // | || [A.3.1] DOC_CTG ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status                                                          // | || [A.3.1] RET_CTG ||
omni_reg_types_cfg_triad_gate(const omnicode_reg_types_cfg_t *cfg) OMNI_NOEXCEPT {                                   // | || [A.3.1] FN_CTG  ||
  return omni_reg_types_triad_gate_core_(                                                                            // | || [A.3.1] CTG_1   ||
      cfg, OMNI_REG_TYPES_SRC_DATA,                                                                                  // | || [A.3.1] CTG_1S  ||
      omni_reg_types_sec2_never_fail() == OMNI_REG_TYPES_PROCEED,                                                    // | || [A.3.1] CTG_2   ||
      (omnicode_reg_types_cfg_t *)OMNI_NULL, (omnicode_reg_types_source_t *)OMNI_NULL);                            // ==| || [A.3.1] CTG_3   ||
}                                                                                                                    // | || [A.3.1] END_CTG ||
/** @brief Preserved signed slot Triad Gate (+1 stored, 0 Z0, -1 OOB, -2 audit drift). */                            // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline int omni_reg_types_triad_gate(int8_t index) OMNI_NOEXCEPT {                             // | || [A.3.1] FN_TG   ||
  OMNI_TRIPWIRE_GATE(omni_reg_types_self_audit(), -2);                                                               // | || [A.3.1] TG_WIRE ||
  OMNI_THROW_IF(!omni_reg_index_is_valid(index), -1);                                                                // | || [A.3.1] TG_THRW ||
  return OMNI_CATCH_OR(index != (int8_t)OMNI_REG_ZERO_SINK_INDEX, 1, 0);                                           // ==| || [A.3.1] TG_RET  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence Sweep & DAR Map | Z=0 EMERGENCE ]----------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Sweeps 4..128b lane classification, sub-word 4/8/16/32/64b writes, popcount & DAR error cards.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 0 feeds bank.h, table.h, registers.h & readers/ cleanly without 2x self-audit cost.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 runs edge_probe() on stack; A.4.2 maps sections to error_codes/registers.toml 0x0301..0x0306. | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 6 lanes & gates ok | 0:AWAIT subword off | -1:ROLLBACK bad lane | NULL:HALT emergence drift.| || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up 4..128b Lane Manifold, Sub-Word & Policy Gate Emergence Probe ]----------------------- | || [A.4.1] PROBE   ||
/** @brief Section 4 1-layer-up emergence sweep across 4..128b lanes, Zero-Upper & core gates. */                    // | || [A.4.1] DOC_EP  ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status                                                          // | || [A.4.1] RET_EP  ||
omni_reg_types_edge_probe(void) OMNI_NOEXCEPT {                                                                      // | || [A.4.1] FN_EP   ||
  const omnicode_reg_types_cfg_t def_c = omni_reg_types_default_cfg();                                               // | || [A.4.1] EP_DEF  ||
  const omnicode_reg_types_cfg_t flb_c = omni_reg_types_fallback_cfg();                                              // | || [A.4.1] EP_FLB  ||
  omnicode_reg_types_cfg_t nrw_c = flb_c;                                                                            // | || [A.4.1] EP_NRW  ||
  omnicode_reg_types_cfg_t bad_c = flb_c;                                                                            // | || [A.4.1] EP_BAD  ||
  omnicode_reg_types_cfg_t psn_c = flb_c;                                                                            // | || [A.4.1] EP_PSN  ||
  const uint16_t b4 = (uint16_t)OMNI_DUAL_RAIL2_BITS;                                                                // | || [A.4.1] EP_B4   ||
  const uint16_t b8 = (uint16_t)OMNI_DUAL_RAIL4_BITS;                                                                // | || [A.4.1] EP_B8   ||
  const uint16_t b16 = (uint16_t)OMNI_DUAL_RAIL8_BITS;                                                               // | || [A.4.1] EP_B16  ||
  const uint16_t b32 = (uint16_t)OMNI_DUAL_RAIL16_BITS;                                                              // | || [A.4.1] EP_B32  ||
  const uint16_t b64 = (uint16_t)OMNI_REG_WORD_BITS;                                                                 // | || [A.4.1] EP_B64  ||
  const uint16_t b128 = (uint16_t)OMNI_REG_PAIR128_BITS;                                                             // | || [A.4.1] EP_B128 ||
  uint64_t out4 = (uint64_t)0U;                                                                                      // | || [A.4.1] EP_O4   ||
  uint64_t out16 = (uint64_t)0U;                                                                                     // | || [A.4.1] EP_O16  ||
  uint64_t out32 = (uint64_t)0U;                                                                                     // | || [A.4.1] EP_O32  ||
  uint64_t out64 = (uint64_t)0U;                                                                                     // | || [A.4.1] EP_O64  ||
  bool lane_ok;                                                                                                      // | || [A.4.1] EP_LNOK ||
  bool alg_ok;                                                                                                       // | || [A.4.1] EP_ALOK ||
  bool gate_ok;                                                                                                      // | || [A.4.1] EP_GTOK ||
  nrw_c.mode_mask = OMNI_REG_TYPES_NARROWED_MODE;                                                                    // | || [A.4.1] MK_NRW  ||
  bad_c.guest_csr_readonly = OMNI_REG_TYPES_BAD_BOOL_FLAG;                                                           // | || [A.4.1] MK_BAD  ||
  psn_c.mode_mask = OMNI_REG_TYPES_POISON_NO_Z0_LOCK;                                                                // | || [A.4.1] MK_PSN  ||
  lane_ok = (omni_reg_classify_lane_bits(b4, true) == OMNI_REG_TYPES_PROCEED)                                        // | || [A.4.1] LN_1    ||
      && (omni_reg_classify_lane_bits(b4, false) == OMNI_REG_TYPES_AWAIT)                                            // | || [A.4.1] LN_2    ||
      && (omni_reg_classify_lane_bits(b8, true) == OMNI_REG_TYPES_PROCEED)                                           // | || [A.4.1] LN_3    ||
      && (omni_reg_classify_lane_bits(b16, false) == OMNI_REG_TYPES_AWAIT)                                           // | || [A.4.1] LN_4    ||
      && (omni_reg_classify_lane_bits(b32, true) == OMNI_REG_TYPES_PROCEED)                                          // | || [A.4.1] LN_5    ||
      && (omni_reg_classify_lane_bits(b64, false) == OMNI_REG_TYPES_PROCEED)                                         // | || [A.4.1] LN_6    ||
      && (omni_reg_classify_lane_bits(b128, false) == OMNI_REG_TYPES_PROCEED)                                        // | || [A.4.1] LN_7    ||
      && (omni_reg_classify_lane_bits(OMNI_REG_TYPES_BAD_LANE_BITS6, true)                                           // | || [A.4.1] LN_8A   ||
          == OMNI_REG_TYPES_ROLLBACK)                                                                                // | || [A.4.1] LN_8B   ||
      && (omni_reg_classify_lane_bits((uint16_t)0U, true) == OMNI_REG_TYPES_HALT)                                    // | || [A.4.1] LN_9    ||
      && (omni_reg_classify_lane_bits(OMNI_REG_TYPES_VOID_U16, true) == OMNI_REG_TYPES_HALT)                         // | || [A.4.1] LN_10   ||
      && (omni_reg_apply_subword_write(                                                                              // | || [A.4.1] LN_W4A  ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [A.4.1] LN_W4B  ||
              b4, true, &out4) == OMNI_REG_TYPES_PROCEED)                                                            // | || [A.4.1] LN_W4C  ||
      && (out4 == (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK4))                                           // | || [A.4.1] LN_W4D  ||
      && (omni_reg_apply_subword_write(                                                                              // | || [A.4.1] LN_W16A ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [A.4.1] LN_W16B ||
              b16, true, &out16) == OMNI_REG_TYPES_PROCEED)                                                          // | || [A.4.1] LN_W16C ||
      && (out16 == (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK16))                                         // | || [A.4.1] LN_W16D ||
      && (omni_reg_apply_subword_write(                                                                              // | || [A.4.1] LN_W32A ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [A.4.1] LN_W32B ||
              b32, true, &out32) == OMNI_REG_TYPES_PROCEED)                                                          // | || [A.4.1] LN_W32C ||
      && (out32 == (OMNI_REG_TYPES_PROBE_SUB_VAL & OMNI_REG_SUBWORD_MASK32))                                         // | || [A.4.1] LN_W32D ||
      && (omni_reg_apply_subword_write(                                                                              // | || [A.4.1] LN_W64A ||
              OMNI_REG_TYPES_PROBE_OLD_WORD, OMNI_REG_TYPES_PROBE_SUB_VAL,                                           // | || [A.4.1] LN_W64B ||
              b64, false, &out64) == OMNI_REG_TYPES_PROCEED)                                                         // | || [A.4.1] LN_W64C ||
      && (out64 == OMNI_REG_TYPES_PROBE_SUB_VAL);                                                                    // | || [A.4.1] LN_W64D ||
  alg_ok = (omni_popcount32((uint32_t)OMNI_REG_TYPES_MODE_ALL)                                                       // | || [A.4.1] AL_1A   ||
            == (uint8_t)OMNI_REG_TYPES_MODE_COUNT)                                                                   // | || [A.4.1] AL_1B   ||
      && (omni_reg_types_t4_meet(OMNI_REG_TYPES_PROCEED, OMNI_REG_TYPES_HALT)                                        // | || [A.4.1] AL_2A   ||
          == OMNI_REG_TYPES_HALT)                                                                                    // | || [A.4.1] AL_2B   ||
      && (omni_reg_types_t4_meet(OMNI_REG_TYPES_AWAIT, OMNI_REG_TYPES_ROLLBACK)                                      // | || [A.4.1] AL_3A   ||
          == OMNI_REG_TYPES_ROLLBACK)                                                                                // | || [A.4.1] AL_3B   ||
      && (omni_reg_types_protocol_status(&def_c) >= OMNI_REG_TYPES_AWAIT)                                            // | || [A.4.1] AL_4    ||
      && (omni_reg_types_protocol_status((const omnicode_reg_types_cfg_t *)OMNI_NULL)                                // | || [A.4.1] AL_5A   ||
          == OMNI_REG_TYPES_AWAIT);                                                                                  // | || [A.4.1] AL_5B   ||
  {                                                                                                                  // | || [A.4.1] TR_BLK  ||
    int8_t tidx;                                                                                                     // | || [A.4.1] TR_IDX  ||
    char tbuf[OMNI_REG_TRIBBLE_BUF_BYTES];                                                                           // | || [A.4.1] TR_BUF  ||
    for (tidx = (int8_t)OMNI_REG_ADDR_MIN; tidx <= (int8_t)OMNI_REG_ADDR_MAX; ++tidx) {                              // | || [A.4.1] TR_LP   ||
      int8_t dec_idx = (int8_t)OMNI_REG_TYPES_OOB_POS14;                                                             // | || [A.4.1] TR_DEC  ||
      if (!omni_tribble_encode_index(tidx, tbuf)                                                                     // | || [A.4.1] TR_C1   ||
          || !omni_tribble_decode_index(tbuf, &dec_idx) || (dec_idx != tidx)) {                                      // | || [A.4.1] TR_C2   ||
        alg_ok = false;                                                                                              // | || [A.4.1] TR_BAD  ||
      }                                                                                                              // | || [A.4.1] TR_EC   ||
    }                                                                                                                // | || [A.4.1] TR_ELP  ||
  }                                                                                                                  // | || [A.4.1] TR_END  ||
  {                                                                                                                  // | || [A.4.1] GT_BLK  ||
    omnicode_reg_types_cfg_t *const n_cfg = (omnicode_reg_types_cfg_t *)OMNI_NULL;                                   // | || [A.4.1] N_CFG   ||
    omnicode_reg_types_source_t *const n_src = (omnicode_reg_types_source_t *)OMNI_NULL;                             // | || [A.4.1] N_SRC   ||
    const enum omnicode_reg_types_status s_nom =                                                                     // | || [A.4.1] RUN_NM1 ||
        omni_reg_types_triad_gate_core_(&flb_c, OMNI_REG_TYPES_SRC_DATA, true, n_cfg, n_src);                        // | || [A.4.1] RUN_NM2 ||
    const enum omnicode_reg_types_status s_nrw =                                                                     // | || [A.4.1] RUN_NW1 ||
        omni_reg_types_triad_gate_core_(&nrw_c, OMNI_REG_TYPES_SRC_DATA, true, n_cfg, n_src);                        // | || [A.4.1] RUN_NW2 ||
    const enum omnicode_reg_types_status s_bad =                                                                     // | || [A.4.1] RUN_BD1 ||
        omni_reg_types_triad_gate_core_(&bad_c, OMNI_REG_TYPES_SRC_DATA, true, n_cfg, n_src);                        // | || [A.4.1] RUN_BD2 ||
    const enum omnicode_reg_types_status s_psn =                                                                     // | || [A.4.1] RUN_PS1 ||
        omni_reg_types_triad_gate_core_(&psn_c, OMNI_REG_TYPES_SRC_DATA, true, n_cfg, n_src);                        // | || [A.4.1] RUN_PS2 ||
    gate_ok = (s_nom == OMNI_REG_TYPES_PROCEED) && (s_nrw == OMNI_REG_TYPES_AWAIT)                                   // | || [A.4.1] GT_OK1  ||
        && (s_bad == OMNI_REG_TYPES_ROLLBACK) && (s_psn == OMNI_REG_TYPES_HALT);                                     // | || [A.4.1] GT_OK2  ||
  }                                                                                                                  // | || [A.4.1] GT_END  ||
  OMNI_TRIPWIRE_GATE(lane_ok && alg_ok && gate_ok, OMNI_REG_TYPES_HALT);                                             // | || [A.4.1] EP_TRP  ||
  return OMNI_REG_TYPES_PROCEED;                                                                                   // ==| || [A.4.1] EP_RET  ||
}                                                                                                                    // | || [A.4.1] END_EP  ||
// || | ---[ A.4.2: DAR Fault-Localization Map (data/abi/error_codes/registers.toml 0x0301..0x0306) ]-----------------  | || [A.4.2] DAR_MAP ||
// || | DAR_MAP 1: sec=A.1 | target=types.h:O.3..O.4  | res=R20 | code=T0.F3.TYPES.ERR_DISARMED_Z0_LOCK | 0xF3          | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=types.h:B.1..B.2  | res=R10 | code=T0.F3.TYPES.ERR_VOID_INTERFACE_REV | 0xFF        | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=types.h:resolve   | res=R15 | code=T0.F3.TYPES.ERR_SLOT_PLANE_LANE_OOB | 0xF9       | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=bank+table+regs   | res=R5  | code=T0.F3.TYPES.ERR_NULL_CFG_OR_SINK | 0xF4          | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), CPI- Macro clarity (0xFF/0x01/0x07) & live VALID/SOUND sheet. | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) decoupled from Micro -SI request control.  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, pure macro_from_ground, live macro_clarity & audit_verdict().   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Macro CPI- Clarity Evaluator & Composite Four-Section T4 Arbiter ]---------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI register types status into its corresponding CPI- clarity signal. */                      // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_reg_types_cpi_signal                                                      // | || [A.5.1] RET_S2C ||
omni_reg_types_si_to_cpi(enum omnicode_reg_types_status st) OMNI_NOEXCEPT {                                          // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_REG_TYPES_PROCEED, OMNI_REG_TYPES_CPI_CLEAR);                                             // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_REG_TYPES_AWAIT) {                                                                                  // | || [A.5.1] S2C_A   ||
    return OMNI_REG_TYPES_CPI_CATCH;                                                                                 // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_REG_TYPES_ROLLBACK, OMNI_REG_TYPES_CPI_THROW);                                            // | || [A.5.1] S2C_THW ||
  return OMNI_REG_TYPES_CPI_TRIP;                                                                                  // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI register types control value. */                    // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status                                                          // | || [A.5.1] RET_C2S ||
omni_reg_types_cpi_to_si(enum omnicode_reg_types_cpi_signal sig) OMNI_NOEXCEPT {                                     // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_REG_TYPES_CPI_CLEAR, OMNI_REG_TYPES_PROCEED);                                            // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_REG_TYPES_CPI_CATCH) {                                                                             // | || [A.5.1] C2S_K   ||
    return OMNI_REG_TYPES_AWAIT;                                                                                     // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_REG_TYPES_CPI_THROW, OMNI_REG_TYPES_ROLLBACK);                                           // | || [A.5.1] C2S_RBK ||
  return OMNI_REG_TYPES_HALT;                                                                                      // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_reg_types_cpi_signal                                                      // | || [A.5.1] RET_MFG ||
omni_reg_types_macro_from_ground(enum omnicode_reg_types_status s_ground) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_REG_TYPES_CFG_INJECTED > 0);                                                           // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_REG_TYPES_PROCEED) && injected) {                                                            // | || [A.5.1] MFG_IF  ||
    return OMNI_REG_TYPES_CPI_CATCH;                                                                                 // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_reg_types_si_to_cpi(s_ground);                                                                       // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Internal O(1) cross-ladder baton gate covering Floor 0 (0xFF), codes & trit (0x0F). */                    // | || [A.5.1] DOC_UPR ||
OMNI_NODISCARD static inline bool omni_reg_types_upstreams_ready_(void) OMNI_NOEXCEPT {                              // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_PRELUDE_SEALED != 0U)                                                                       // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_PRELUDE_ACTIVE_MASK == (uint32_t)OMNI_REG_TYPES_UPSTREAM_PRELUDE_MASK)                      // | || [A.5.1] UPR_2   ||
      && ((uint32_t)OMNI_SENTINELS_CODES_SEALED != 0U)                                                               // | || [A.5.1] UPR_3   ||
      && ((uint32_t)OMNI_CODES_BATON_BIT == (uint32_t)OMNI_REG_TYPES_UPSTREAM_CODES_BIT)                             // | || [A.5.1] UPR_4   ||
      && ((uint32_t)OMNI_TRIT_SEALED != 0U)                                                                          // | || [A.5.1] UPR_6   ||
      && ((uint32_t)OMNI_TRIT_ACTIVE_MASK == (uint32_t)OMNI_REG_TYPES_UPSTREAM_TRIT_MASK);                         // ==| || [A.5.1] UPR_7   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
/** @brief Evaluate Macro ground clarity over sec1/sec2/sec4 & prelude/codes/trit upstreams. */                      // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_reg_types_cpi_signal                                                      // | || [A.5.1] RET_MAC ||
omni_reg_types_macro_clarity(void) OMNI_NOEXCEPT {                                                                   // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_reg_types_upstreams_ready_();                                                              // | || [A.5.1] MAC_UP  ||
  enum omnicode_reg_types_status s24;                                                                                // | || [A.5.1] MAC_24  ||
  enum omnicode_reg_types_status s_ground;                                                                           // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_REG_TYPES_CPI_TRIP);                                                                // | || [A.5.1] MAC_TRP ||
  s24 = omni_reg_types_t4_meet(                                                                                      // | || [A.5.1] MAC_C1  ||
      omni_reg_types_sec2_never_fail(), omni_reg_types_edge_probe());                                                // | || [A.5.1] MAC_C2  ||
  s_ground = omni_reg_types_t4_meet(omni_reg_types_sec1_always_pass(true), s24);                                     // | || [A.5.1] MAC_CGN ||
  return omni_reg_types_macro_from_ground(s_ground);                                                               // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 register types proof sections & Twin-Rail ground via T4 meet-lattice. */                    // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status                                                          // | || [A.5.1] RET_VRD ||
omni_reg_types_audit_verdict(const omnicode_reg_types_cfg_t *cfg) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_VRD  ||
  const bool up_ok = omni_reg_types_upstreams_ready_();                                                              // | || [A.5.1] VRD_UP  ||
  const enum omnicode_reg_types_status s1 = OMNI_CATCH_OR(                                                           // | || [A.5.1] RUN_S1A ||
      up_ok, omni_reg_types_sec1_always_pass(true), OMNI_REG_TYPES_HALT);                                            // | || [A.5.1] RUN_S1B ||
  const enum omnicode_reg_types_status s2 = omni_reg_types_sec2_never_fail();                                        // | || [A.5.1] RUN_S2  ||
  const enum omnicode_reg_types_status s3 = omni_reg_types_triad_gate_core_(                                         // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_REG_TYPES_SRC_DATA, s2 == OMNI_REG_TYPES_PROCEED,                                                    // | || [A.5.1] RUN_S3B ||
      (omnicode_reg_types_cfg_t *)OMNI_NULL, (omnicode_reg_types_source_t *)OMNI_NULL);                              // | || [A.5.1] RUN_S3C ||
  const enum omnicode_reg_types_status s4 = omni_reg_types_edge_probe();                                             // | || [A.5.1] RUN_S4  ||
  const enum omnicode_reg_types_cpi_signal macro_cpi = OMNI_CATCH_OR(                                                // | || [A.5.1] VRD_M1  ||
      up_ok,                                                                                                         // | || [A.5.1] VRD_M2  ||
      omni_reg_types_macro_from_ground(                                                                              // | || [A.5.1] VRD_M3  ||
          omni_reg_types_t4_meet(s1, omni_reg_types_t4_meet(s2, s4))),                                               // | || [A.5.1] VRD_M4  ||
      OMNI_REG_TYPES_CPI_TRIP);                                                                                      // | || [A.5.1] VRD_M5  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] MEET_1  ||
      up_ok, omni_reg_types_t4_meet(omni_reg_types_cpi_to_si(macro_cpi), s3),                                        // | || [A.5.1] MEET_2  ||
      OMNI_REG_TYPES_HALT);                                                                                        // ==| || [A.5.1] MEET_3  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Sweeps all 27 register pockets, 54 Pronoun + Alias names, Option 4 rights vs bus,      : || [A.6] HUMAN     ||
// ||   :   and Zero-Upper sub-word writes so no mislabeled slot or dirty cap leaks into RAM bank storage.              : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 0 [REGISTERS] 4x4 state-machine bench pinning 10 static       : || [A.6] ENGINE    ||
// ||   :   asserts, 1 OMNI_TRIPWIRE, 1x sec2 core, Macro CPI- clarity & DAR_MAP pointers (0x0301..0x0306).             : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=registers | subsystems=3 | archetype=c_header_abi                     : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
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
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 0 closing port (baton 0x01 -> bank.h).       | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Register Types Execution & 20B Flight Card | Z=0 EXECUTION ]-------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures baton 0x01 passes only after 27 slots, 54 tokens, Option 4 & 0xFF/0x01/0x0F upstreams clear.| || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks prelude+codes+trit live, runs sec1..sec4 strictly 1x & projects Macro CPI- clarity.    | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 0 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_types_flight_card_resolved_(                    // | || [C.1.1] FN_FCR1 ||
    const omnicode_reg_types_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCR2 ||
    omnicode_reg_types_source_t caller_src,                                                                          // | || [C.1.1] FN_FCRS ||
    omnicode_reg_types_flight_card_t *OMNI_RESTRICT out_card,                                                        // | || [C.1.1] FN_FCR3 ||
    omnicode_reg_types_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [C.1.1] FN_FCR4 ||
    omnicode_reg_types_source_t *OMNI_RESTRICT out_src                                                               // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_reg_types_cfg_t res_cfg = OMNI_REG_TYPES_DEFAULT_CFG;                                                     // | || [C.1.1] RES_CF  ||
  omnicode_reg_types_source_t res_src = OMNI_REG_TYPES_SRC_FALLBACK;                                                 // | || [C.1.1] RES_SR  ||
  const bool up_ok = omni_reg_types_upstreams_ready_();                                                              // | || [C.1.1] UP_OK   ||
  enum omnicode_reg_types_status s1;                                                                                 // | || [C.1.1] VAR_S1  ||
  enum omnicode_reg_types_status s2;                                                                                 // | || [C.1.1] VAR_S2  ||
  enum omnicode_reg_types_status s3;                                                                                 // | || [C.1.1] VAR_S3  ||
  enum omnicode_reg_types_status s4;                                                                                 // | || [C.1.1] VAR_S4  ||
  enum omnicode_reg_types_cpi_signal macro_cpi;                                                                      // | || [C.1.1] VAR_MC  ||
  enum omnicode_reg_types_status macro_st;                                                                           // | || [C.1.1] VAR_MS  ||
  enum omnicode_reg_types_status final_st;                                                                           // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = OMNI_CATCH_OR(up_ok, omni_reg_types_sec1_always_pass(true), OMNI_REG_TYPES_HALT);                             // | || [C.1.1] RUN_S1  ||
  s2 = omni_reg_types_sec2_never_fail();                                                                             // | || [C.1.1] RUN_S2  ||
  s3 = omni_reg_types_triad_gate_core_(                                                                              // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_REG_TYPES_PROCEED, &res_cfg, &res_src);                                            // | || [C.1.1] RUN_S3B ||
  s4 = omni_reg_types_edge_probe();                                                                                  // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_reg_types_macro_from_ground(                                                                              // | || [C.1.1] RUN_MC3 ||
          omni_reg_types_t4_meet(s1, omni_reg_types_t4_meet(s2, s4))),                                               // | || [C.1.1] RUN_MC4 ||
      OMNI_REG_TYPES_CPI_TRIP);                                                                                      // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_reg_types_cpi_to_si(macro_cpi);                                                                    // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(                                                                                          // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_reg_types_t4_meet(macro_st, s3), OMNI_REG_TYPES_HALT);                                             // | || [C.1.1] TWIN_M2 ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_reg_types_t4_meet(final_st, OMNI_REG_TYPES_ROLLBACK);                                                // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_REG_TYPES_AWAIT)) {                                                                 // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_REG_TYPES_BATON_BIT;                                                                  // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_R1   ||
      *out_res = res_cfg;                                                                                            // | || [C.1.1] WR_R2   ||
    }                                                                                                                // | || [C.1.1] WR_RE   ||
    if (out_src != OMNI_NULL) {                                                                                      // | || [C.1.1] WR_S1   ||
      *out_src = res_src;                                                                                            // | || [C.1.1] WR_S2   ||
    }                                                                                                                // | || [C.1.1] WR_SE   ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_REG_TYPES_INTERFACE_REV;                                                  // | || [C.1.1] ST_REV  ||
  out_card->regbank_bytes = (uint16_t)OMNI_REGBANK_SIZE_BYTES;                                                       // | || [C.1.1] ST_BNK  ||
  out_card->slot_count = (uint8_t)OMNI_REG_SLOTS_TOTAL;                                                              // | || [C.1.1] ST_SLT  ||
  out_card->token_count = (uint8_t)OMNI_REG_TOKEN_ROSTER_COUNT;                                                      // | || [C.1.1] ST_TOK  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_TRIT_ACTIVE_MASK;                                                          // | || [C.1.1] ST_UPM  ||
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
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_types_flight_card_from(                         // | || [C.1.1] FN_FCF1 ||
    const omnicode_reg_types_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCF2 ||
    omnicode_reg_types_source_t caller_src,                                                                          // | || [C.1.1] FN_FCFS ||
    omnicode_reg_types_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_FCF3 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF4 ||
  return omni_reg_types_flight_card_resolved_(cfg, caller_src, out_card,                                             // | || [C.1.1] FCF_DL1 ||
      (omnicode_reg_types_cfg_t *)OMNI_NULL, (omnicode_reg_types_source_t *)OMNI_NULL);                            // ==| || [C.1.1] FCF_DL2 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 0 20B Flight Card joining Macro CPI- clarity, Micro -SI & upstreams. */                     // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_types_flight_card(                              // | || [C.1.1] FN_FC1  ||
    const omnicode_reg_types_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FC2  ||
    omnicode_reg_types_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_reg_types_flight_card_from(cfg, OMNI_REG_TYPES_SRC_DATA, out_card);                                  // ==| || [C.1.1] FC_DL   ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit caller provenance. */                                    // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_types_execute_from(                             // | || [C.1.1] FN_EF1  ||
    const omnicode_reg_types_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EF2  ||
    omnicode_reg_types_source_t caller_src,                                                                          // | || [C.1.1] FN_EFS  ||
    omnicode_reg_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EF3  ||
    omnicode_reg_types_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EF4  ||
    omnicode_reg_types_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_EF5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EF6  ||
  omnicode_reg_types_flight_card_t card;                                                                             // | || [C.1.1] EX_CRD  ||
  omnicode_reg_types_cfg_t res_cfg = OMNI_REG_TYPES_DEFAULT_CFG;                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_reg_types_source_t res_src = OMNI_REG_TYPES_SRC_FALLBACK;                                                 // | || [C.1.1] EX_RSR  ||
  const enum omnicode_reg_types_status card_st =                                                                     // | || [C.1.1] EX_BL1  ||
      omni_reg_types_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                              // | || [C.1.1] EX_BL2  ||
  enum omnicode_reg_types_status final_st;                                                                           // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_REG_TYPES_HALT);                                            // | || [C.1.1] EX_WHL  ||
    final_st = omni_reg_types_t4_meet(card_st, OMNI_REG_TYPES_ROLLBACK);                                             // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_REG_TYPES_HALT, OMNI_REG_TYPES_ROLLBACK);                                                     // | || [C.1.1] EX_NM2  ||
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
OMNI_NODISCARD static inline enum omnicode_reg_types_status omni_reg_types_execute(                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_reg_types_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EX2  ||
    omnicode_reg_types_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EX3  ||
    omnicode_reg_types_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EX4  ||
    omnicode_reg_types_flight_card_t *OMNI_RESTRICT out_card                                                         // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_reg_types_execute_from(cfg, OMNI_REG_TYPES_SRC_DATA, out_cfg, out_src, out_card);                    // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 0 Flight Card commits baton 0x01 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_reg_types_is_ready(void) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_RDY  ||
  const omnicode_reg_types_cfg_t act_cfg = OMNI_REG_TYPES_DEFAULT_CFG;                                               // | || [C.1.1] RDY_CF  ||
  omnicode_reg_types_flight_card_t card;                                                                             // | || [C.1.1] RDY_CD  ||
  const enum omnicode_reg_types_status st = omni_reg_types_flight_card(&act_cfg, &card);                             // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_REG_TYPES_AWAIT)                                                                                // | || [C.1.1] RDY_OK1 ||
      && (card.regbank_bytes == (uint16_t)OMNI_REGBANK_SIZE_BYTES)                                                   // | || [C.1.1] RDY_OK2 ||
      && (card.slot_count == (uint8_t)OMNI_REG_SLOTS_TOTAL)                                                          // | || [C.1.1] RDY_OK3 ||
      && (card.token_count == (uint8_t)OMNI_REG_TOKEN_ROSTER_COUNT)                                                  // | || [C.1.1] RDY_OK4 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK5 ||
      && (card.baton_mask == (uint8_t)OMNI_REG_TYPES_BATON_BIT);                                                   // ==| || [C.1.1] RDY_OK6 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F mode, 27 slots, 54 tokens & upstreams; b=0x01 )   | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, narrow or subword hold; baton 0x01 )  | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> stale rev, bad slot/lane; baton 0 )        | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> Z0_LOCK off, 0xF3/void or 0xFF/0x01/0x07 upstream breach ) | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 0 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives bank.h, table.h, registers.h, readers/ & ASM TUs verifiable identity and clean C++ closure.   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[bank.h, table.h, registers.h, readers/]             | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 3 Leaf 0 identity seal matching Block 1 @id. */                                   // | || [C.3.1] DOC_ID  ||
#define OMNI_REG_TYPES_HEADER_ID "omnicode.track0.bedrock.registers.types.h"                                         // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 3 Leaf 0 Block 5 completion latch (1 = sealed, ASM-safe). */                           // | || [C.3.1] DOC_SL  ||
#define OMNI_REGISTERS_TYPES_SEALED OMNI_U_CONST(1)                                                                // ==| || [C.3.1] SEALED  ||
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
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving all 27 register pockets, 54 Pronoun + Alias names, : || [C.5] HUMAN     ||
// ||   :   Option 4 rights/bus & Zero-Upper writes hold true before handing baton 0x01 forward to bank.h & table.h.    : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   0xFF Floor 0, 0x01 codes & 0x07 trit readiness, exporting HEADER_ID/SEALED and closing extern "C" at exit.  : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F mode, 27 slots/54 tokens & upstreams ok, baton 0x01 out.: || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, narrow or subword hold rests safely.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; stale rev, OOB slot/lane or null sink refused cleanly.: || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; Z0_LOCK off, 0xF3/void or 0xFF/0x01/0x07 upstream breach locked. : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Numbers 33:21 (open:WEB) [C19.165[+--0-]]                                                : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_REGISTERS_TYPES_H */
