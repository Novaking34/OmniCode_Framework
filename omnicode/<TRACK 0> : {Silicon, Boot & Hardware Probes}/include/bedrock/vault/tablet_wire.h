// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2G Leaf 5 Tablet Wire ABI | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, 143-col stone framing, ROOM & V2 lines.  | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 5 wire brief.      | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/vault/tablet_wire.h                | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.vault.tablet_wire.h                                                      | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2G Leaf 5 (Passive 143-Col .tablet Wire, ROOM, Pipe & V2 Seal Framing)   | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | atomic_vault_leaf_5                                                             | || [M.2] KIND      ||
// || | @ontology      <PASSIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B                            | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-19                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-20                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Floor 2G Vault Architecture Substrate (Limb 0x0040, Leaf 5 Tablet Wire ABI)     | || [M.4] SYSTEM    ||
// || | @role          Passive 143-Col .tablet Line Framing, Col-121 Divider, ROOM M.N Parser, Pipe Row & V2 Seal Check | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; Floor 2G Leaf 5, 0x20 -> cumulative 0x3F Frontier Tip)        | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | freestanding | alloc_zero_heap | zero_float | zero_libc | c99..c23 + c++11..23 | asm | || [M.5] PROFILE   ||
// || | @scale         O(n<=143) single-pass zero-copy wire framing checks, ROOM parser, pipe check & 8B/20B POD cards  | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @stratum       BASE_BEDROCK                                                                                     | || [EXT] STRATUM   ||
// || | @format        c_header_leaf | freestanding_vault_wire | asm_safe                                               | || [EXT] FORMAT    ||
// || | @width_ladder  143-col .tablet line | || @ 0..1, 122..123, 141..142 | ROOM M.N | pipe cells | OMNI-SEAL-V2:     | || [EXT] LADDER    ||
// || | @envelope      WIRE_LOCK | 143 cols | col-121 rail | zero-copy | MODE=0x08..0x0F | BATON=0x3F | 0x065F..0x0664  | || [EXT] ENVELOPE  ||
// || | @tags          domain:bedrock subsystem:vault_wire subsystems:3 class:c_header floor:2 leaf:5                   | || [EXT] CUSTOM    ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: vault/scripture.h (0x1F), scan/vault.h | out: vault/vault.h (0x3F), readers/tablet.h, fs/    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body; zero `\` cont).| || [M.6] INVAR 1   ||
// || |                2. O(1) sealed joint for scan/vault.h; single-hop relay to scripture.h (0x1F -> 0x3F frontier).  | || [M.6] INVAR 2   ||
// || |                3. Uses OMNI_VAULT_WIRE_* naming (0 collision with readers/tablet.h) & exact 0x065F..0x0664.     | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Deuteronomy 9:10                                                                               : || [Z:-1] KJV (0)  ||
// ||   :   "And the LORD delivered unto me two tables of stone written with the finger of God; and on them was written : || [Z:-1] ANCHOR   ||
// ||   :    according to all the words, which the LORD spake with you in the mount out of the midst of the fire..."    : || [Z:-1] ANCHOR+  ||
// ||   : @scripture_web 2 Corinthians 3:3                                                                              : || [Z:-1] WEB (+1) ||
// ||   :   "being revealed that you are a letter of Christ, served by us, written not with ink, but with the Spirit    : || [Z:-1] LIGHT    ||
// ||   :    of the living God; not in tablets of stone, but in tablets that are hearts of flesh."                      : || [Z:-1] LIGHT+   ||
// ||   : @principle     Verify every 143-column stone tablet line, col-121 rail, ROOM marker, pipe row & V2 seal       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:194a640cf172892d2222bfe2:e7ac52288e2d0c15566f5ba83b74c51b740cde52614c84a9      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks raw stone .tablet lines like a carpenter's square -- confirming 143 columns,  : || [M.8] HUMAN     ||
// ||   :     the audit pillar at column 121, clean ROOM numbers, pipe-delimited rows, and ALGO-02 V2 seal tags.        : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2G Leaf 5 frontier (0x20->0x3F) providing zero-copy      : || [M.8] ENGINE    ||
// ||   :     .tablet wire validators using OMNI_VAULT_WIRE_* prefix, O(1) scan/vault.h joint & 0x065F..0x0664 codes.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=24 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, 143-col stone wire framing, ROOM/pipe/V2 checks & V2 witness locked; yielding -> Block 2.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tablet Wire Intake & PODs         | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Guard | O.2 Firewall | O.3 Axioms | O.4 Corridor & POD | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Floor 2G Leaf 5 Intake Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header                     : Freestanding C99..C23 + C++11..23 + ASM Floor 2G Leaf 5 frontier.     | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Guard       : Hoverable @file docstring + once-guard closed at EOF in Block 5.      | || [O.0] ITEM_1    ||
// || | - [O.2]    Leaf 4 + Scan Vault Intake   : Includes vault/scripture.h (0x1F), scan/vault.h & opens extern "C".   | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 143 cols, col-121 pillar indices, 0x065F..0x0664 & 0x3F baton. | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 2 clamps & 8B cfg / 20B card PODs (OMNI_VAULT_WIRE_*).   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience stone wire model + verified class=c_header intake seal. | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2G Leaf 5 once-guard closed at EOF in Block 5.     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops re-entry cycles across vault.h & readers/ while anchoring clangd to vault/tablet_wire.h.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_VAULT_TABLET_WIRE_H outside !__ASSEMBLER__ for full GAS .S parity.    | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2G Leaf 5 passive 143-col .tablet wire, ROOM, pipe & V2 seal ABI. */                  // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_VAULT_TABLET_WIRE_H                                                                  // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_VAULT_TABLET_WIRE_H                                                                // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Leaf 4 & Scan Vault Intake Firewall (O(1) Sealed Joint) | Z=0 FIREWALL ]-------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls vault/scripture.h (0x1F), Floor 2B scan/vault.h & opens extern "C".                           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Cross-checks Floor 2B strict-143 vault seal at compile time with zero runtime cross-ladder climbs.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Includes ASM-safe headers before !__ASSEMBLER__ so GAS builds inherit 0x3F baton & wire constants.  | || [O.2] DOC_HOW   ||
#include "bedrock/vault/scripture.h"                                                                                 // | || [O.2] SCRIPTURE ||
#include "bedrock/scan/vault.h"                                                                                      // | || [O.2] SCAN_VLT  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, 143-Col Wire Indices, ROOM/Seal Constants, 0x065F..64 & 0x3F | Z=0 AXIOMS ]------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 143 cols, exact 0-based ||/+= pillar indices, ROOM/seal lengths & 0x065F..0x0664.      | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic literals across zero-copy .tablet framing, ROOM parsing & V2 seal scanning.        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe OMNI_VAULT_WIRE_* constants; O.3.2 pins wire indices & fault-probe tokens.      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Wire Width, Mode, Error & 0x3F Frontier Baton Pins ]------------------ | || [O.3.1] AXIOMS  ||
#define OMNI_VAULT_WIRE_INTERFACE_REV OMNI_U_CONST(5)                                                              // ==| || [PIN] REV=5     ||
#define OMNI_VAULT_WIRE_COLS_ABS OMNI_U_CONST(143)                                                                 // ==| || [PIN] COL=143   ||
#define OMNI_VAULT_WIRE_RECORD_BYTES OMNI_U_CONST(144)                                                               // | || [PIN] REC=144   ||
#define OMNI_VAULT_WIRE_AUDIT_PILLAR_COL OMNI_U_CONST(121)                                                           // | || [PIN] DIV=121   ||
/** @brief Leaf 5 mode bits (0x01 LINE | 0x02 ROOM | 0x04 SEAL | 0x08 WIRE_LOCK). */                                 // | || [O.3.1] DOC_MOD ||
#define OMNI_VAULT_WIRE_MODE_LINE OMNI_U_CONST(0x01)                                                                 // | || [PIN] M_LINE    ||
#define OMNI_VAULT_WIRE_MODE_ROOM OMNI_U_CONST(0x02)                                                                 // | || [PIN] M_ROOM    ||
#define OMNI_VAULT_WIRE_MODE_SEAL OMNI_U_CONST(0x04)                                                                 // | || [PIN] M_SEAL    ||
#define OMNI_VAULT_WIRE_MODE_LOCK OMNI_U_CONST(0x08)                                                               // ==| || [PIN] W_LOCK    ||
#define OMNI_VAULT_WIRE_MODE_ALL OMNI_U_CONST(0x0F)                                                                // ==| || [PIN] MODE_0F   ||
/** @brief Required upstream Leaf 4 cumulative baton mask (0x1F). */                                                 // | || [O.3.1] DOC_UP  ||
#define OMNI_VAULT_WIRE_UPSTREAM_SCRIPTURE_MASK OMNI_U_CONST(0x1F)                                                   // | || [PIN] UP_1F     ||
/** @brief Floor 2G Leaf 5 DAG bit (0x20) & full 6-leaf cumulative frontier mask (0x3F). */                          // | || [O.3.1] DOC_BT  ||
#define OMNI_VAULT_WIRE_LEAF_BIT OMNI_U_CONST(0x20)                                                                  // | || [PIN] LEAF_20   ||
#define OMNI_VAULT_WIRE_BATON_BIT OMNI_VAULT_WIRE_LEAF_BIT                                                         // ==| || [PIN] BATON_20  ||
#define OMNI_VAULT_WIRE_CUMULATIVE_MASK OMNI_U_CONST(0x3F)                                                         // ==| || [PIN] CUMUL_3F  ||
#define OMNI_VAULT_WIRE_BATON_MASK OMNI_VAULT_WIRE_CUMULATIVE_MASK                                                   // | || [PIN] BMASK_3F  ||
/** @brief Exact ABI POD byte sizes for Leaf 5 (8B cfg, 20B card). */                                                // | || [O.3.1] DOC_SZ  ||
#define OMNI_VAULT_WIRE_CFG_BYTES OMNI_U_CONST(8)                                                                    // | || [PIN] CFG_8B    ||
#define OMNI_VAULT_WIRE_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                           // | || [PIN] FC_20B    ||
/** @brief Exact Rank-0 error codes for bedrock/vault/tablet_wire.h (0x065F..0x0664). */                             // | || [O.3.1] DOC_EC  ||
#define OMNI_VAULT_WIRE_ERR_VOID_REV OMNI_U_CONST(0x065F)                                                            // | || [ERR] 0x065F    ||
#define OMNI_VAULT_WIRE_ERR_WIRE_LOCK OMNI_U_CONST(0x0660)                                                           // | || [ERR] 0x0660    ||
#define OMNI_VAULT_WIRE_ERR_LINE_COL121 OMNI_U_CONST(0x0661)                                                         // | || [ERR] 0x0661    ||
#define OMNI_VAULT_WIRE_ERR_ROOM_SEAL OMNI_U_CONST(0x0662)                                                           // | || [ERR] 0x0662    ||
#define OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR OMNI_U_CONST(0x0663)                                                        // | || [ERR] 0x0663    ||
#define OMNI_VAULT_WIRE_ERR_AWAIT_HOLD OMNI_U_CONST(0x0664)                                                          // | || [ERR] 0x0664    ||
// || | ---[ O.3.2: Zero-Based Stone Wire Column Offsets & Fault Probes (!__ASSEMBLER__) ]----------------------------- | || [O.3.2] MIRRORS ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
enum omnicode_vault_wire_offsets {                                                                                   // | || [O.3.2] EN_OFF  ||
  OMNI_WIRE_OFF_L0 = 0,          /**< Left outer wall byte 0 ('|' or '+'). */                                        // | || [OFF] L0=0      ||
  OMNI_WIRE_OFF_L1 = 1,          /**< Left outer wall byte 1 ('|' or '='). */                                        // | || [OFF] L1=1      ||
  OMNI_WIRE_OFF_DIV0 = 122,      /**< Col-121 audit divider byte 0 ('|' or '+'/'='). */                              // | || [OFF] D0=122    ||
  OMNI_WIRE_OFF_DIV1 = 123,      /**< Col-121 audit divider byte 1 ('|' or '='). */                                  // | || [OFF] D1=123    ||
  OMNI_WIRE_OFF_R0 = 141,        /**< Right outer wall byte 0 ('|' or '='). */                                       // | || [OFF] R0=141    ||
  OMNI_WIRE_OFF_R1 = 142,        /**< Right outer wall byte 1 ('|' or '+'). */                                       // | || [OFF] R1=142    ||
  OMNI_WIRE_ROOM_PREF_LEN = 5,   /**< Length of "ROOM " marker prefix (5 bytes). */                                  // | || [OFF] RM_5      ||
  OMNI_WIRE_SEAL_PREF_LEN = 13,  /**< Length of "OMNI-SEAL-V2:" prefix (13 bytes). */                                // | || [OFF] SL_13     ||
  OMNI_WIRE_DEC_BASE = 10,       /**< Decimal radix for ROOM major.minor parsing. */                                 // | || [OFF] DEC_10    ||
  OMNI_WIRE_MAX_ROOM_NUM = 999,  /**< Bounded room number ceiling [0..999]. */                                       // | || [OFF] RM_MAX    ||
  OMNI_WIRE_MAX_ROOM_DIGITS = 5, /**< Explicit digit-step bound halting oversized numbers. */                        // | || [OFF] RM_DIG5   ||
  OMNI_WIRE_MIN_PIPE_COUNT = 4,  /**< Minimum '|' markers in a valid framed pipe row. */                             // | || [OFF] PP_MIN    ||
  OMNI_WIRE_MIN_FRAMED_LEN = 4,  /**< Minimum byte length for outer "||...||" framing. */                            // | || [OFF] FRM_MIN   ||
  OMNI_WIRE_WALL_PIPES_FULL = 6, /**< Outer + col-121 divider pipes on 143-col body row. */                          // | || [OFF] WP_FULL   ||
  OMNI_WIRE_WALL_PIPES_SHORT = 4,/**< Outer wall pipes on short "||...||" framed slice. */                           // | || [OFF] WP_SHRT   ||
  OMNI_WIRE_INNER_START = 2,     /**< First workspace byte index inside left "||" wall. */                           // | || [OFF] IN_BEG    ||
  OMNI_WIRE_INNER_LEN = 120,     /**< Workspace byte width [2..122) inside 143-col line. */                          // | || [OFF] IN_LEN    ||
  OMNI_WIRE_GUTTER_START = 124,  /**< First gutter byte index past col-121 "||" divider. */                          // | || [OFF] GT_BEG    ||
  OMNI_WIRE_GUTTER_LEN = 17      /**< Gutter byte width [124..141) inside 143-col line. */                           // | || [OFF] GT_LEN    ||
};                                                                                                                   // | || [O.3.2] END_OFF ||
#define OMNI_VAULT_WIRE_VOID_REV16 ((uint16_t)OMNI_U_CONST(0xFFFF))                                                  // | || [PIN] VOID_16   ||
#define OMNI_VAULT_WIRE_VOID_REV0 ((uint16_t)OMNI_U_CONST(0))                                                        // | || [PIN] VOID_0    ||
#define OMNI_VAULT_WIRE_POISON_NO_LOCK ((uint8_t)OMNI_U_CONST(0x07))                                                 // | || [PIN] NO_LK     ||
#define OMNI_VAULT_WIRE_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                  // | || [PIN] NRW_0B    ||
#define OMNI_VAULT_WIRE_SEC2_RM_OK "|| | ROOM 3.1: TEST | ||"                                                        // | || [PIN] S2_RMOK   ||
#define OMNI_VAULT_WIRE_SEC2_RM_OK_LEN ((size_t)24U)                                                                 // | || [PIN] S2_RMOL   ||
#define OMNI_VAULT_WIRE_SEC2_RM_MAJ ((uint16_t)3U)                                                                   // | || [PIN] S2_RMMJ   ||
#define OMNI_VAULT_WIRE_SEC2_RM_NO "|| | NO ROOM | ||"                                                               // | || [PIN] S2_RMNO   ||
#define OMNI_VAULT_WIRE_SEC2_RM_NO_LEN ((size_t)17U)                                                                 // | || [PIN] S2_RMNL   ||
#define OMNI_VAULT_WIRE_SEC2_RM_BD "|| | ROOM 3.1abc | ||"                                                           // | || [PIN] S2_RMBD   ||
#define OMNI_VAULT_WIRE_SEC2_RM_BD_LEN ((size_t)21U)                                                                 // | || [PIN] S2_RMBL   ||
#define OMNI_VAULT_WIRE_SEC2_PP_OK "|| | A | B | ||"                                                                 // | || [PIN] S2_PPOK   ||
#define OMNI_VAULT_WIRE_SEC2_PP_OK_LEN ((size_t)15U)                                                                 // | || [PIN] S2_PPOL   ||
#define OMNI_VAULT_WIRE_SEC2_PP_MIN ((uint8_t)6U)                                                                    // | || [PIN] S2_PPMN   ||
#define OMNI_VAULT_WIRE_SEC2_PP_OOB ((uint8_t)2U)                                                                    // | || [PIN] S2_PPOB   ||
#define OMNI_VAULT_WIRE_SEC2_SL_OK "OMNI-SEAL-V2:O:abc"                                                              // | || [PIN] S2_SLOK   ||
#define OMNI_VAULT_WIRE_SEC2_SL_OK_LEN ((size_t)18U)                                                                 // | || [PIN] S2_SLOL   ||
#define OMNI_VAULT_WIRE_SEC2_PL_OK "PLAIN-LINE"                                                                      // | || [PIN] S2_PLOK   ||
#define OMNI_VAULT_WIRE_SEC2_PL_OK_LEN ((size_t)10U)                                                                 // | || [PIN] S2_PLOL   ||
#define OMNI_VAULT_WIRE_SEC2_GT_TAG "[TAG]"                                                                          // | || [PIN] S2_GTTG   ||
#define OMNI_VAULT_WIRE_SEC2_GT_LEN ((size_t)5U)                                                                     // | || [PIN] S2_GTLN   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Clamps & Fixed 8B/20B Tablet Wire PODs | Z=0 FALLBACK ]-----------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps Leaf 5 valves & defines 8B cfg & 20B Flight Card PODs.          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps 143-col stone wire width & WIRE_LOCK (0x08) pinned via optional generated config overlays.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 2 valves; O.4.3 defines provenance, status & fixed-width PODs.    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 5 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
#define OMNI_VAULT_WIRE_HAS_GEN_CONFIG 1                                                                             // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_VAULT_WIRE_HAS_GEN_CONFIG                                                                               // | || [O.4.1] CHK_GEN ||
#define OMNI_VAULT_WIRE_HAS_GEN_CONFIG 0                                                                             // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#if !defined(OMNI_VAULT_WIRE_DEF_MODE_MASK) && defined(OMNI_VAULT_WIRE_DEF_MODE_HEX)                                 // | || [O.4.1] BR_HEX  ||
#define OMNI_VAULT_WIRE_DEF_MODE_MASK OMNI_VAULT_WIRE_DEF_MODE_HEX                                                   // | || [O.4.1] SET_BHX ||
#endif                                                                                                               // | || [O.4.1] END_BHX ||
#if (OMNI_VAULT_WIRE_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                        // | || [O.4.1] CHK_IN1 ||
#define OMNI_VAULT_WIRE_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_VAULT_WIRE_DEF_MODE_MASK) || defined(OMNI_VAULT_WIRE_COLS)                                        // | || [O.4.1] CHK_IN2 ||
#define OMNI_VAULT_WIRE_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON2 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
#define OMNI_VAULT_WIRE_CFG_INJECTED 0                                                                               // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Vault Wire Policy Valves & Immutable O.3 Axiom Clamps ]-------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_VAULT_WIRE_DEF_MODE_MASK                                                                                // | || [O.4.2] IF_MOD  ||
#define OMNI_VAULT_WIRE_DEF_MODE_MASK OMNI_VAULT_WIRE_MODE_ALL                                                       // | || [DFLT] MOD=0X0F ||
#endif                                                                                                               // | || [O.4.2] END_MOD ||
#ifndef OMNI_VAULT_WIRE_COLS                                                                                         // | || [O.4.2] IF_COL  ||
#define OMNI_VAULT_WIRE_COLS OMNI_VAULT_WIRE_COLS_ABS                                                                // | || [DFLT] COL=143  ||
#endif                                                                                                               // | || [O.4.2] END_COL ||
#if (OMNI_VAULT_WIRE_DEF_MODE_MASK > OMNI_VAULT_WIRE_MODE_ALL)                                                       // | || [O.4.2] CLM_MHI ||
#error "O.4 OMNI_VAULT_WIRE_DEF_MODE_MASK breached O.3 4-bit ceiling (0x0F)"                                         // | || [O.4.2] ERR_MHI ||
#endif                                                                                                               // | || [O.4.2] END_CMH ||
#if ((OMNI_VAULT_WIRE_DEF_MODE_MASK & OMNI_VAULT_WIRE_MODE_LOCK) == 0U)                                              // | || [O.4.2] CLM_MLK ||
#error "O.4 OMNI_VAULT_WIRE_DEF_MODE_MASK disarmed mandatory bit 3 lock (0x08)"                                      // | || [O.4.2] ERR_MLK ||
#endif                                                                                                               // | || [O.4.2] END_CML ||
#if (OMNI_VAULT_WIRE_COLS != OMNI_VAULT_WIRE_COLS_ABS)                                                               // | || [O.4.2] CLM_COL ||
#error "O.4 OMNI_VAULT_WIRE_COLS must equal immutable Option A 143 columns"                                          // | || [O.4.2] ERR_COL ||
#endif                                                                                                               // | || [O.4.2] END_CCL ||
// || | ---[ O.4.3: Twin-Rail Enums, 8B Policy POD & 20B Flight Card ]------------------------------------------------- | || [O.4.3] PODS    ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
typedef enum omnicode_vault_wire_source OMNI_ENUM_U32 {                                                              // | || [O.4.3] EN_SRC  ||
  OMNI_VAULT_WIRE_SRC_FALLBACK = 0,   /**< Pure O.4.2 survival fallback (0:AWAIT). */                                // | || [O.4.3] SRC_FLB ||
  OMNI_VAULT_WIRE_SRC_CONFIG = 1,     /**< Config bit: header/-D or config/ (0:AWAIT). */                            // | || [O.4.3] SRC_CFG ||
  OMNI_VAULT_WIRE_SRC_DATA = 2,       /**< Data bit: caller or data/abi/ payload. */                                 // | || [O.4.3] SRC_DAT ||
  OMNI_VAULT_WIRE_SRC_CONFIG_DATA = 3 /**< Combined CONFIG|DATA overlay (0:AWAIT). */                                // | || [O.4.3] SRC_CFD ||
} omnicode_vault_wire_source_t;                                                                                      // | || [O.4.3] END_SRC ||
typedef enum omnicode_vault_wire_status {                                                                            // | || [O.4.3] EN_ST   ||
  OMNI_VAULT_WIRE_PROCEED = 1,   /**< +1:PROCEED: 143-col line, col-121, ROOM & V2 ok. */                            // | || [+1] PROCEED    ||
  OMNI_VAULT_WIRE_AWAIT = 0,     /**< 0:AWAIT: Fallback/config hold or narrow (0664). */                             // | || [0] AWAIT       ||
  OMNI_VAULT_WIRE_ROLLBACK = -1, /**< -1:ROLLBACK: Bad width, col-121 or ROOM (61..63). */                           // | || [-1] ROLLBACK   ||
  OMNI_VAULT_WIRE_HALT = -2      /**< NULL:HALT (-2): Void rev or lock breach (5F..60). */                           // | || [NULL] HALT     ||
} omnicode_vault_wire_status_t;                                                                                      // | || [O.4.3] END_ST  ||
typedef enum omnicode_vault_wire_cpi_signal {                                                                        // | || [O.4.3] EN_CPI  ||
  OMNI_VAULT_WIRE_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed stone wire framing ground. */                          // | || [+1] CPI_CLEAR  ||
  OMNI_VAULT_WIRE_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on config/narrow mode. */                             // | || [0] CPI_CATCH   ||
  OMNI_VAULT_WIRE_CPI_THROW = -1, /**< -1:THROW: Bad line width, col-121 or ROOM/seal. */                            // | || [-1] CPI_THROW  ||
  OMNI_VAULT_WIRE_CPI_TRIP = -2   /**< NULL:TRIP (-2): Fail-closed WIRE_LOCK/seal trip. */                           // | || [NULL] CPI_TRIP ||
} omnicode_vault_wire_cpi_signal_t;                                                                                  // | || [O.4.3] END_CPI ||
/** @brief Stack-only 8B POD Leaf 5 vault/tablet_wire policy card (2B align, 0 pad). */                              // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_vault_wire_cfg {                                                                             // | || [O.4.3] STR_CFG ||
  uint16_t interface_rev; /**< Interface rev pinned at 5 (bytes 0..1). */                                            // | || [POD] REV       ||
  uint8_t mode_mask;      /**< Mode lane mask (0x08..0x0F; bit 3 lock, byte 2). */                                   // | || [POD] MODE_MSK  ||
  uint8_t wire_cols;      /**< Immutable stone line width pinned at 143 (byte 3). */                                 // | || [POD] COL_143   ||
  uint8_t audit_div_col;  /**< Immutable col-121 divider pinned at 121 (byte 4). */                                  // | || [POD] DIV_121   ||
  uint8_t pad0;           /**< Zero-initialized ABI pad byte (must stay 0, byte 5). */                               // | || [POD] PAD_0     ||
  uint16_t pad16;         /**< Zero-initialized ABI pad word (must stay 0, bytes 6..7). */                           // | || [POD] PAD_16    ||
} omnicode_vault_wire_cfg_t;                                                                                       // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 5 posture & 0x3F frontier baton. */                          // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_vault_wire_flight_card {                                                                     // | || [O.4.3] STR_FC  ||
  uint32_t interface_rev; /**< Interface rev pinned to 5 (bytes 0..3). */                                            // | || [FC] REV        ||
  uint16_t last_err;      /**< Diagnostic error code (0 or 0x065F..0x0664, b 4..5). */                               // | || [FC] LAST_ERR   ||
  uint8_t wire_cols;      /**< Active stone line width (143, byte 6). */                                             // | || [FC] COLS_143   ||
  uint8_t mode_mask;      /**< Resolved 4-lane mode mask (0x08..0x0F, byte 7). */                                    // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;  /**< Verified Leaf 4 baton mask (0x1F, byte 8). */                                         // | || [FC] UP_MASK    ||
  uint8_t source;         /**< Provenance omnicode_vault_wire_source_t (0..3, byte 9). */                            // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Commit gate latch (1 = committed, 0 = refused, b10). */                               // | || [FC] COMMIT     ||
  uint8_t reserved_pad;   /**< Zero-initialized pad byte (byte 11). */                                               // | || [FC] PAD        ||
  int8_t sec1_verify;     /**< Section 1 Always-Pass T4 signal (byte 12). */                                         // | || [FC] SEC1       ||
  int8_t sec2_validate;   /**< Section 2 Never-Fail T4 signal (byte 13). */                                          // | || [FC] SEC2       ||
  int8_t sec3_triad;      /**< Section 3 Triad Gate T4 signal (byte 14). */                                          // | || [FC] SEC3       ||
  int8_t sec4_emerge;     /**< Section 4 Emergence T4 signal (byte 15). */                                           // | || [FC] SEC4       ||
  int8_t macro_cpi;       /**< Macro CPI- clarity rail (+1/0/-1/-2, byte 16). */                                     // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI control rail (+1/0/-1/-2, byte 17). */                                      // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Final combined T4 verdict (+1/0/-1/-2, byte 18). */                                   // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 2G frontier baton (0x3F/0x00, byte 19). */                           // | || [FC] BATON      ||
} omnicode_vault_wire_flight_card_t;                                                                               // ==| || [FC] END_FC     ||
OMNI_NODISCARD static inline omnicode_vault_wire_cfg_t                                                               // | || [O.4.3] FN_DCF  ||
omni_vault_wire_default_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [O.4.3] FN_DCF2 ||
  omnicode_vault_wire_cfg_t c;                                                                                       // | || [O.4.3] DCF_VAR ||
  c.interface_rev = (uint16_t)OMNI_VAULT_WIRE_INTERFACE_REV;                                                         // | || [O.4.3] DCF_RV  ||
  c.mode_mask = (uint8_t)OMNI_VAULT_WIRE_DEF_MODE_MASK;                                                              // | || [O.4.3] DCF_MD  ||
  c.wire_cols = (uint8_t)OMNI_VAULT_WIRE_COLS;                                                                       // | || [O.4.3] DCF_CL  ||
  c.audit_div_col = (uint8_t)OMNI_VAULT_WIRE_AUDIT_PILLAR_COL;                                                       // | || [O.4.3] DCF_DV  ||
  c.pad0 = 0U;                                                                                                       // | || [O.4.3] DCF_P0  ||
  c.pad16 = 0U;                                                                                                      // | || [O.4.3] DCF_P1  ||
  return c;                                                                                                        // ==| || [O.4.3] DCF_RET ||
}                                                                                                                    // | || [O.4.3] END_DCF ||
OMNI_NODISCARD static inline omnicode_vault_wire_cfg_t                                                               // | || [O.4.3] FN_FCF  ||
omni_vault_wire_fallback_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [O.4.3] FN_FCF2 ||
  omnicode_vault_wire_cfg_t c;                                                                                       // | || [O.4.3] FCF_VAR ||
  c.interface_rev = (uint16_t)OMNI_VAULT_WIRE_INTERFACE_REV;                                                         // | || [O.4.3] FCF_RV  ||
  c.mode_mask = (uint8_t)OMNI_VAULT_WIRE_MODE_ALL;                                                                   // | || [O.4.3] FCF_MD  ||
  c.wire_cols = (uint8_t)OMNI_VAULT_WIRE_COLS_ABS;                                                                   // | || [O.4.3] FCF_CL  ||
  c.audit_div_col = (uint8_t)OMNI_VAULT_WIRE_AUDIT_PILLAR_COL;                                                       // | || [O.4.3] FCF_DV  ||
  c.pad0 = 0U;                                                                                                       // | || [O.4.3] FCF_P0  ||
  c.pad16 = 0U;                                                                                                      // | || [O.4.3] FCF_P1  ||
  return c;                                                                                                        // ==| || [O.4.3] FCF_RET ||
}                                                                                                                    // | || [O.4.3] END_FCF ||
/** @brief Default Floor 2G Leaf 5 policy card reflecting active O.4.2 valves. */                                    // | || [O.4.3] DOC_DCM ||
#define OMNI_VAULT_WIRE_DEFAULT_CFG omni_vault_wire_default_cfg()                                                    // | || [O.4.3] DEF_CF  ||
/** @brief Immutable fallback Floor 2G Leaf 5 policy card pinned to O.3 axioms. */                                   // | || [O.4.3] DOC_FCM ||
#define OMNI_VAULT_WIRE_FALLBACK_CFG omni_vault_wire_fallback_cfg()                                                  // | || [O.4.3] FLB_CF  ||
OMNI_NODISCARD static inline bool omni_vault_wire_source_is_valid(                                                   // | || [O.4.3] FN_SV   ||
    omnicode_vault_wire_source_t src) OMNI_NOEXCEPT {                                                                // | || [O.4.3] ARG_SV  ||
  return (unsigned int)src <= (unsigned int)OMNI_VAULT_WIRE_SRC_CONFIG_DATA;                                       // ==| || [O.4.3] SV_RET  ||
}                                                                                                                    // | || [O.4.3] END_SV  ||
/** @brief True iff provenance tag is pure Block 2 O.4.2 survival fallback (0). */                                   // | || [O.4.3] DOC_SF  ||
OMNI_NODISCARD static inline bool omni_vault_wire_source_is_fallback(                                                // | || [O.4.3] FN_SF   ||
    omnicode_vault_wire_source_t src) OMNI_NOEXCEPT {                                                                // | || [O.4.3] ARG_SF  ||
  return src == OMNI_VAULT_WIRE_SRC_FALLBACK;                                                                      // ==| || [O.4.3] SF_RET  ||
}                                                                                                                    // | || [O.4.3] END_SF  ||
OMNI_NODISCARD static inline bool omni_vault_wire_source_has_config(                                                 // | || [O.4.3] FN_SC   ||
    omnicode_vault_wire_source_t src) OMNI_NOEXCEPT {                                                                // | || [O.4.3] ARG_SC  ||
  return omni_vault_wire_source_is_valid(src)                                                                        // | || [O.4.3] SC_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_VAULT_WIRE_SRC_CONFIG) != 0U);                                   // ==| || [O.4.3] SC_2    ||
}                                                                                                                    // | || [O.4.3] END_SC  ||
/** @brief True iff valid provenance carries the data bit (DATA=2 or CONFIG_DATA=3). */                              // | || [O.4.3] DOC_SD  ||
OMNI_NODISCARD static inline bool omni_vault_wire_source_has_data(                                                   // | || [O.4.3] FN_SD   ||
    omnicode_vault_wire_source_t src) OMNI_NOEXCEPT {                                                                // | || [O.4.3] ARG_SD  ||
  return omni_vault_wire_source_is_valid(src)                                                                        // | || [O.4.3] SD_1    ||
      && (((unsigned int)src & (unsigned int)OMNI_VAULT_WIRE_SRC_DATA) != 0U);                                     // ==| || [O.4.3] SD_2    ||
}                                                                                                                    // | || [O.4.3] END_SD  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 RECESSED SANCTUARY ] - - - - - + || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Inspects stone .tablet lines with zero heap allocation, checking 143-column width,     : || [O.5] HUMAN     ||
// ||   :   col-121 audit rails, ROOM numbers, pipe-delimited cells, and ALGO-02 V2 seal tags before readers trust them.: || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Zero-heap Leaf 5 frontier (0x20->0x3F) chaining single-hop onto         : || [O.5] ENGINE    ||
// ||   :   scripture.h with O(1) scan/vault.h sealed joint and exact 0x065F..0x0664 wire error diagnostics.            : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Leaf 4 intake, scan/vault O(1) joint & WIRE_LOCK locked; yielding cleanly to Block 3 Body.                    : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stone Wire Line, ROOM, Pipe & V2 Seal     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org | [B.1] 143-Col Wire Framing | [B.2] ROOM, Pipe & V2 | [B.3] T4 Policy | [B.4] WHY          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4 | BODY --> AUDIT) | Z=0 MAP ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header            : Pure header-only passive .tablet wire line, ROOM, pipe & V2 seal validator.    | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Line Frame  : Validates 143-col width, || walls or +===+ roofs & col-121 audit divider.      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> ROOM & Seal : Parses ROOM <M>.<N>, counts pipe cells & detects OMNI-SEAL-V2: marker lines.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   T4 Policy   : Meet-lattice, CPI<->SI map, 0x065F..0x0664 cfg validator & 1x resolver core.   | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY    : Everyday + Systems summary & @body_contract (subsystems=3, no_leak=true).      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [B.0] NO_ASM    ||
// || +---[ B.1: [Square] Passive 143-Column Stone Wire Line & Col-121 Divider Validator | Z=0 LINE ]-------------------+ || [B.1] LINE      ||
// || | DOC: WHAT - Validates a single printable .tablet line for exact 143 cols, || / +===+ walls & col-121 divider.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Rejects ragged widths, broken outer borders, or drifted col-121 rails cleanly with 0x0661.          | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-copy O(1) byte inspection against O.3.2 hoisted offsets (0..1, 122..123, 141..142).            | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: 143-Column .tablet Line & Col-121 Audit Pillar Validator ]----------------------------------------- | || [B.1.1] LN_FN   ||
/** @brief Validate a 143-col .tablet line (|| walls + col-121 divider, or +===+ roof beam). */                      // | || [B.1.1] DOC_VL  ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_validate_line(                          // | || [B.1.1] FN_VL1  ||
    const char *line, size_t len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_VL2  ||
  bool is_roof = false;                                                                                              // | || [B.1.1] VL_RF   ||
  bool is_body = false;                                                                                              // | || [B.1.1] VL_BD   ||
  if (line == OMNI_NULL) {                                                                                           // | || [B.1.1] VL_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR; }                             // | || [B.1.1] VL_NE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.1.1] VL_NR   ||
  }                                                                                                                  // | || [B.1.1] VL_NE2  ||
  if (len != (size_t)OMNI_VAULT_WIRE_COLS_ABS) {                                                                     // | || [B.1.1] VL_LEN  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_LINE_COL121; }                              // | || [B.1.1] VL_LE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.1.1] VL_LR   ||
  }                                                                                                                  // | || [B.1.1] VL_LE2  ||
  is_roof = (line[OMNI_WIRE_OFF_L0] == '+') && (line[OMNI_WIRE_OFF_L1] == '=')                                       // | || [B.1.1] VL_R1   ||
      && (line[OMNI_WIRE_OFF_R0] == '=') && (line[OMNI_WIRE_OFF_R1] == '+')                                          // | || [B.1.1] VL_R2   ||
      && ((line[OMNI_WIRE_OFF_DIV0] == '+') || (line[OMNI_WIRE_OFF_DIV0] == '='));                                   // | || [B.1.1] VL_R3   ||
  is_body = (line[OMNI_WIRE_OFF_L0] == '|') && (line[OMNI_WIRE_OFF_L1] == '|')                                       // | || [B.1.1] VL_B1   ||
      && (line[OMNI_WIRE_OFF_DIV0] == '|') && (line[OMNI_WIRE_OFF_DIV1] == '|')                                      // | || [B.1.1] VL_B2   ||
      && (line[OMNI_WIRE_OFF_R0] == '|') && (line[OMNI_WIRE_OFF_R1] == '|');                                         // | || [B.1.1] VL_B3   ||
  if (!is_roof && !is_body) {                                                                                        // | || [B.1.1] VL_BAD  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_LINE_COL121; }                              // | || [B.1.1] VL_BE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.1.1] VL_BR   ||
  }                                                                                                                  // | || [B.1.1] VL_BE2  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] VL_OK0  ||
  return OMNI_VAULT_WIRE_PROCEED;                                                                                  // ==| || [B.1.1] VL_RET  ||
}                                                                                                                    // | || [B.1.1] END_VL  ||
/** @brief Zero-copy slice of [2..122) workspace bytes inside a validated 143-col body line. */                      // | || [B.1.1] DOC_IN  ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_inner_span(                             // | || [B.1.1] FN_IN1  ||
    const char *line, size_t len, const char **OMNI_RESTRICT out_ptr,                                                // | || [B.1.1] FN_IN2  ||
    size_t *OMNI_RESTRICT out_len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_IN3  ||
  enum omnicode_vault_wire_status st;                                                                                // | || [B.1.1] IN_ST   ||
  if ((line == OMNI_NULL) || (out_ptr == OMNI_NULL) || (out_len == OMNI_NULL)) {                                     // | || [B.1.1] IN_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR; }                             // | || [B.1.1] IN_NE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.1.1] IN_NR   ||
  }                                                                                                                  // | || [B.1.1] IN_NE2  ||
  st = omni_vault_wire_validate_line(line, len, out_err);                                                            // | || [B.1.1] IN_VL   ||
  if (st != OMNI_VAULT_WIRE_PROCEED) { return st; }                                                                  // | || [B.1.1] IN_VLR  ||
  if (line[OMNI_WIRE_OFF_L0] != '|') {                                                                               // | || [B.1.1] IN_BDY  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_LINE_COL121; }                              // | || [B.1.1] IN_BE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.1.1] IN_BR   ||
  }                                                                                                                  // | || [B.1.1] IN_EBD  ||
  *out_ptr = line + (size_t)OMNI_WIRE_INNER_START;                                                                   // | || [B.1.1] IN_WP   ||
  *out_len = (size_t)OMNI_WIRE_INNER_LEN;                                                                            // | || [B.1.1] IN_WL   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] IN_OK0  ||
  return OMNI_VAULT_WIRE_PROCEED;                                                                                  // ==| || [B.1.1] IN_RET  ||
}                                                                                                                    // | || [B.1.1] END_IN  ||
/** @brief Zero-copy ASCII-trimmed slice of [124..141) audit gutter inside a 143-col body line. */                   // | || [B.1.1] DOC_GT  ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_gutter_span(                            // | || [B.1.1] FN_GT1  ||
    const char *line, size_t len, const char **OMNI_RESTRICT out_ptr,                                                // | || [B.1.1] FN_GT2  ||
    size_t *OMNI_RESTRICT out_len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                  // | || [B.1.1] FN_GT3  ||
  const char *gbase = OMNI_NULL;                                                                                     // | || [B.1.1] GT_BS   ||
  size_t lo = 0U;                                                                                                    // | || [B.1.1] GT_LO   ||
  size_t hi = 0U;                                                                                                    // | || [B.1.1] GT_HI   ||
  enum omnicode_vault_wire_status st;                                                                                // | || [B.1.1] GT_ST   ||
  if ((line == OMNI_NULL) || (out_ptr == OMNI_NULL) || (out_len == OMNI_NULL)) {                                     // | || [B.1.1] GT_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR; }                             // | || [B.1.1] GT_NE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.1.1] GT_NR   ||
  }                                                                                                                  // | || [B.1.1] GT_NE2  ||
  st = omni_vault_wire_validate_line(line, len, out_err);                                                            // | || [B.1.1] GT_VL   ||
  if (st != OMNI_VAULT_WIRE_PROCEED) { return st; }                                                                  // | || [B.1.1] GT_VLR  ||
  if (line[OMNI_WIRE_OFF_L0] != '|') {                                                                               // | || [B.1.1] GT_BDY  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_LINE_COL121; }                              // | || [B.1.1] GT_BE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.1.1] GT_BR   ||
  }                                                                                                                  // | || [B.1.1] GT_EBD  ||
  gbase = line + (size_t)OMNI_WIRE_GUTTER_START;                                                                     // | || [B.1.1] GT_GB   ||
  if (!omni_trim_ascii_span(gbase, (size_t)OMNI_WIRE_GUTTER_LEN, &lo, &hi)) {                                        // | || [B.1.1] GT_TR1  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_LINE_COL121; }                              // | || [B.1.1] GT_TE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.1.1] GT_TRR  ||
  }                                                                                                                  // | || [B.1.1] GT_ETR  ||
  *out_ptr = gbase + lo;                                                                                             // | || [B.1.1] GT_WP   ||
  *out_len = hi - lo;                                                                                                // | || [B.1.1] GT_WL   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.1.1] GT_OK0  ||
  return OMNI_VAULT_WIRE_PROCEED;                                                                                  // ==| || [B.1.1] GT_RET  ||
}                                                                                                                    // | || [B.1.1] END_GT  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Passive ROOM M.N Parser, Pipe Row & V2 Seal Line Scanners | Z=0 PARSERS ]-------------------+ || [B.2] PARSERS   ||
// || | DOC: WHAT - Scans bounded buffers for ROOM <major>.<minor>, pipe-delimited rows & OMNI-SEAL-V2: seal markers.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets freestanding readers verify stone room framing & V2 seal anchors without libc strstr/sscanf.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Bounded O(len) loops using hoisted O.3.2 constants; zero heap, zero unbounded C-string walks.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Bounded Substring Finder, ROOM M.N Parser, Pipe-Row & V2 Seal Scanners ]--------------------------- | || [B.2.1] PR_FN   ||
/** @brief Internal bounded substring finder dogfooding Floor 0 omni_span_find_span(). */                            // | || [B.2.1] DOC_FD  ||
OMNI_NODISCARD static inline size_t omni_vault_wire_find_(const char *hay, size_t hay_len,                           // | || [B.2.1] FN_FD1  ||
                                                          const char *ndl,                                           // | || [B.2.1] FN_FD2  ||
                                                          size_t ndl_len) OMNI_NOEXCEPT {                            // | || [B.2.1] FN_FD3  ||
  size_t off = hay_len;                                                                                              // | || [B.2.1] FD_OFF  ||
  if (omni_span_find_span(hay, hay_len, ndl, ndl_len, &off)) { return off; }                                         // | || [B.2.1] FD_HIT  ||
  return hay_len;                                                                                                  // ==| || [B.2.1] FD_MS   ||
}                                                                                                                    // | || [B.2.1] END_FD  ||
/** @brief Parse bounded ROOM <major>.<minor> marker from a .tablet line (0x0662 on bad fmt). */                     // | || [B.2.1] DOC_RM  ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_parse_room(                             // | || [B.2.1] FN_RM1  ||
    const char *line, size_t len, uint16_t *OMNI_RESTRICT out_major,                                                 // | || [B.2.1] FN_RM2  ||
    uint16_t *OMNI_RESTRICT out_minor, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                              // | || [B.2.1] FN_RM3  ||
  size_t scan_len = len;                                                                                             // | || [B.2.1] RM_SLN  ||
  size_t pos = 0U;                                                                                                   // | || [B.2.1] RM_POS  ||
  uint32_t maj = 0U;                                                                                                 // | || [B.2.1] RM_MAJ  ||
  uint32_t minv = 0U;                                                                                                // | || [B.2.1] RM_MIN  ||
  size_t maj_dig = 0U;                                                                                               // | || [B.2.1] RM_MDG  ||
  size_t min_dig = 0U;                                                                                               // | || [B.2.1] RM_NDG  ||
  bool has_maj = false;                                                                                              // | || [B.2.1] RM_HM   ||
  bool has_min = false;                                                                                              // | || [B.2.1] RM_HN   ||
  if ((line == OMNI_NULL) || (out_major == OMNI_NULL) || (out_minor == OMNI_NULL)) {                                 // | || [B.2.1] RM_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR; }                             // | || [B.2.1] RM_NE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.2.1] RM_NR   ||
  }                                                                                                                  // | || [B.2.1] RM_NE2  ||
  if ((len == (size_t)OMNI_VAULT_WIRE_COLS_ABS) && (line[OMNI_WIRE_OFF_L0] == '|')                                   // | || [B.2.1] RM_W1   ||
      && (line[OMNI_WIRE_OFF_DIV0] == '|')) {                                                                        // | || [B.2.1] RM_W2   ||
    scan_len = (size_t)OMNI_WIRE_OFF_DIV0;                                                                           // | || [B.2.1] RM_W3   ||
  }                                                                                                                  // | || [B.2.1] RM_W4   ||
  pos = omni_vault_wire_find_(line, scan_len, "ROOM ", (size_t)OMNI_WIRE_ROOM_PREF_LEN);                             // | || [B.2.1] RM_FND  ||
  if (pos >= scan_len) {                                                                                             // | || [B.2.1] RM_MS   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL; }                                // | || [B.2.1] RM_ME   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.2.1] RM_MR   ||
  }                                                                                                                  // | || [B.2.1] RM_ME2  ||
  pos += (size_t)OMNI_WIRE_ROOM_PREF_LEN;                                                                            // | || [B.2.1] RM_ADV  ||
  while ((pos < scan_len) && (maj_dig < (size_t)OMNI_WIRE_MAX_ROOM_DIGITS)                                           // | || [B.2.1] RM_LM1  ||
         && omni_is_ascii_digit(line[pos])) {                                                                        // | || [B.2.1] RM_LM1B ||
    maj = (maj * (uint32_t)OMNI_WIRE_DEC_BASE) + (uint32_t)(line[pos] - '0');                                        // | || [B.2.1] RM_AC1  ||
    has_maj = true;                                                                                                  // | || [B.2.1] RM_FM1  ||
    ++maj_dig;                                                                                                       // | || [B.2.1] RM_DG1  ||
    ++pos;                                                                                                           // | || [B.2.1] RM_IN1  ||
    if (maj > (uint32_t)OMNI_WIRE_MAX_ROOM_NUM) { break; }                                                           // | || [B.2.1] RM_OV1  ||
  }                                                                                                                  // | || [B.2.1] RM_EM1  ||
  if (!has_maj || (maj > (uint32_t)OMNI_WIRE_MAX_ROOM_NUM) || (pos >= scan_len)                                      // | || [B.2.1] RM_DT1  ||
      || (line[pos] != '.')) {                                                                                       // | || [B.2.1] RM_DT2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL; }                                // | || [B.2.1] RM_DE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.2.1] RM_DR   ||
  }                                                                                                                  // | || [B.2.1] RM_DE2  ||
  ++pos;                                                                                                             // | || [B.2.1] RM_SKD  ||
  while ((pos < scan_len) && (min_dig < (size_t)OMNI_WIRE_MAX_ROOM_DIGITS)                                           // | || [B.2.1] RM_LM2  ||
         && omni_is_ascii_digit(line[pos])) {                                                                        // | || [B.2.1] RM_LM2B ||
    minv = (minv * (uint32_t)OMNI_WIRE_DEC_BASE) + (uint32_t)(line[pos] - '0');                                      // | || [B.2.1] RM_AC2  ||
    has_min = true;                                                                                                  // | || [B.2.1] RM_FM2  ||
    ++min_dig;                                                                                                       // | || [B.2.1] RM_DG2  ||
    ++pos;                                                                                                           // | || [B.2.1] RM_IN2  ||
    if (minv > (uint32_t)OMNI_WIRE_MAX_ROOM_NUM) { break; }                                                          // | || [B.2.1] RM_OV2  ||
  }                                                                                                                  // | || [B.2.1] RM_EM2  ||
  if (!has_min || (minv > (uint32_t)OMNI_WIRE_MAX_ROOM_NUM)) {                                                       // | || [B.2.1] RM_BD2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL; }                                // | || [B.2.1] RM_BE2  ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.2.1] RM_BR2  ||
  }                                                                                                                  // | || [B.2.1] RM_EB2  ||
  if (pos < scan_len) {                                                                                              // | || [B.2.1] RM_TR0  ||
    const char tc = line[pos];                                                                                       // | || [B.2.1] RM_TC   ||
    if (omni_is_ascii_digit(tc) || ((tc >= 'A') && (tc <= 'Z'))                                                      // | || [B.2.1] RM_TR1  ||
        || ((tc >= 'a') && (tc <= 'z')) || (tc == '.') || (tc == '_')) {                                             // | || [B.2.1] RM_TR2  ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL; }                              // | || [B.2.1] RM_TE   ||
      return OMNI_VAULT_WIRE_ROLLBACK;                                                                               // | || [B.2.1] RM_TRR  ||
    }                                                                                                                // | || [B.2.1] RM_ETR  ||
  }                                                                                                                  // | || [B.2.1] RM_ET0  ||
  *out_major = (uint16_t)maj;                                                                                        // | || [B.2.1] RM_WMJ  ||
  *out_minor = (uint16_t)minv;                                                                                       // | || [B.2.1] RM_WMN  ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] RM_OK0  ||
  return OMNI_VAULT_WIRE_PROCEED;                                                                                  // ==| || [B.2.1] RM_RET  ||
}                                                                                                                    // | || [B.2.1] END_RM  ||
/** @brief Validate framed pipe row carries outer "||" walls & >= 1 inner cell pipe divider. */                      // | || [B.2.1] DOC_PP  ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_validate_pipe_row(                      // | || [B.2.1] FN_PP1  ||
    const char *line, size_t len, uint8_t min_pipes,                                                                 // | || [B.2.1] FN_PP2  ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_PP3  ||
  size_t inner_start = (size_t)OMNI_WIRE_INNER_START;                                                                // | || [B.2.1] PP_IS   ||
  size_t inner_end = 0U;                                                                                             // | || [B.2.1] PP_IE   ||
  size_t i = 0U;                                                                                                     // | || [B.2.1] PP_I    ||
  uint32_t wall_pipes = (uint32_t)OMNI_WIRE_WALL_PIPES_SHORT;                                                        // | || [B.2.1] PP_WP   ||
  uint32_t inner_pipes = 0U;                                                                                         // | || [B.2.1] PP_CNT  ||
  const uint8_t floor_p = (min_pipes > 0U) ? min_pipes : (uint8_t)OMNI_WIRE_MIN_PIPE_COUNT;                          // | || [B.2.1] PP_FLR  ||
  if (line == OMNI_NULL) {                                                                                           // | || [B.2.1] PP_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR; }                             // | || [B.2.1] PP_NE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.2.1] PP_NR   ||
  }                                                                                                                  // | || [B.2.1] PP_NE2  ||
  if ((len < (size_t)OMNI_WIRE_MIN_FRAMED_LEN) || (line[OMNI_WIRE_OFF_L0] != '|')                                    // | || [B.2.1] PP_W1   ||
      || (line[OMNI_WIRE_OFF_L1] != '|') || (line[len - (size_t)OMNI_WIRE_INNER_START] != '|')                       // | || [B.2.1] PP_W2   ||
      || (line[len - 1U] != '|')) {                                                                                  // | || [B.2.1] PP_W3   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL; }                                // | || [B.2.1] PP_WE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.2.1] PP_WR   ||
  }                                                                                                                  // | || [B.2.1] PP_EW   ||
  if (len == (size_t)OMNI_VAULT_WIRE_COLS_ABS) {                                                                     // | || [B.2.1] PP_F1   ||
    if ((line[OMNI_WIRE_OFF_DIV0] != '|') || (line[OMNI_WIRE_OFF_DIV1] != '|')) {                                    // | || [B.2.1] PP_F2   ||
      if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL; }                              // | || [B.2.1] PP_FE   ||
      return OMNI_VAULT_WIRE_ROLLBACK;                                                                               // | || [B.2.1] PP_FR   ||
    }                                                                                                                // | || [B.2.1] PP_EF2  ||
    inner_end = (size_t)OMNI_WIRE_OFF_DIV0;                                                                          // | || [B.2.1] PP_F3   ||
    wall_pipes = (uint32_t)OMNI_WIRE_WALL_PIPES_FULL;                                                                // | || [B.2.1] PP_F4   ||
  } else {                                                                                                           // | || [B.2.1] PP_EL   ||
    inner_end = len - (size_t)OMNI_WIRE_INNER_START;                                                                 // | || [B.2.1] PP_S1   ||
  }                                                                                                                  // | || [B.2.1] PP_EF1  ||
  for (i = inner_start; i < inner_end; ++i) {                                                                        // | || [B.2.1] PP_LP   ||
    if (line[i] == '|') { ++inner_pipes; }                                                                           // | || [B.2.1] PP_INC  ||
  }                                                                                                                  // | || [B.2.1] PP_ELP  ||
  if ((inner_pipes == 0U) || ((inner_pipes + wall_pipes) < (uint32_t)floor_p)) {                                     // | || [B.2.1] PP_BD   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL; }                                // | || [B.2.1] PP_BE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.2.1] PP_BR   ||
  }                                                                                                                  // | || [B.2.1] PP_EB   ||
  if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                       // | || [B.2.1] PP_OK0  ||
  return OMNI_VAULT_WIRE_PROCEED;                                                                                  // ==| || [B.2.1] PP_RET  ||
}                                                                                                                    // | || [B.2.1] END_PP  ||
/** @brief Zero-copy extract & ASCII-trim cell_idx (0-based) from a pipe-delimited row. */                           // | || [B.2.1] DOC_EC  ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_extract_cell(                           // | || [B.2.1] FN_EC1  ||
    const char *line, size_t len, uint8_t cell_idx, const char **OMNI_RESTRICT out_ptr,                              // | || [B.2.1] FN_EC2  ||
    size_t *OMNI_RESTRICT out_len, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                  // | || [B.2.1] FN_EC3  ||
  enum omnicode_vault_wire_status st;                                                                                // | || [B.2.1] EC_ST   ||
  const char *ibase = OMNI_NULL;                                                                                     // | || [B.2.1] EC_IB   ||
  size_t inner_end = 0U;                                                                                             // | || [B.2.1] EC_IE   ||
  size_t lo = 0U;                                                                                                    // | || [B.2.1] EC_LO   ||
  size_t hi = 0U;                                                                                                    // | || [B.2.1] EC_HI   ||
  const char *ws_ptr = OMNI_NULL;                                                                                    // | || [B.2.1] EC_WP   ||
  size_t ws_len = 0U;                                                                                                // | || [B.2.1] EC_WL   ||
  size_t pos = 0U;                                                                                                   // | || [B.2.1] EC_POS  ||
  uint32_t cur_idx = 0U;                                                                                             // | || [B.2.1] EC_IDX  ||
  if ((line == OMNI_NULL) || (out_ptr == OMNI_NULL) || (out_len == OMNI_NULL)) {                                     // | || [B.2.1] EC_NUL  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR; }                             // | || [B.2.1] EC_NE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.2.1] EC_NR   ||
  }                                                                                                                  // | || [B.2.1] EC_NE2  ||
  st = omni_vault_wire_validate_pipe_row(line, len, 1U, out_err);                                                    // | || [B.2.1] EC_VP   ||
  if (st != OMNI_VAULT_WIRE_PROCEED) { return st; }                                                                  // | || [B.2.1] EC_VPR  ||
  inner_end = (len == (size_t)OMNI_VAULT_WIRE_COLS_ABS)                                                              // | || [B.2.1] EC_I1   ||
      ? (size_t)OMNI_WIRE_OFF_DIV0 : (len - (size_t)OMNI_WIRE_INNER_START);                                          // | || [B.2.1] EC_I2   ||
  ibase = line + (size_t)OMNI_WIRE_INNER_START;                                                                      // | || [B.2.1] EC_IB2  ||
  if (!omni_trim_ascii_span(ibase, inner_end - (size_t)OMNI_WIRE_INNER_START, &lo, &hi)) {                           // | || [B.2.1] EC_T1   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL; }                                // | || [B.2.1] EC_TE   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.2.1] EC_TRR  ||
  }                                                                                                                  // | || [B.2.1] EC_ET   ||
  ws_ptr = ibase + lo;                                                                                               // | || [B.2.1] EC_WP2  ||
  ws_len = hi - lo;                                                                                                  // | || [B.2.1] EC_WL2  ||
  if ((ws_len > 0U) && (ws_ptr[0] == '|')) {                                                                         // | || [B.2.1] EC_LB   ||
    ++ws_ptr;                                                                                                        // | || [B.2.1] EC_LBA  ||
    --ws_len;                                                                                                        // | || [B.2.1] EC_LBD  ||
  }                                                                                                                  // | || [B.2.1] EC_ELB  ||
  if ((ws_len > 0U) && (ws_ptr[ws_len - 1U] == '|')) { --ws_len; }                                                   // | || [B.2.1] EC_RB   ||
  while (pos <= ws_len) {                                                                                            // | || [B.2.1] EC_LP   ||
    size_t rel = 0U;                                                                                                 // | || [B.2.1] EC_REL  ||
    const bool found = omni_span_find_byte(ws_ptr + pos, ws_len - pos, (uint8_t)'|', &rel);                          // | || [B.2.1] EC_FN1  ||
    const size_t seg_len = found ? rel : (ws_len - pos);                                                             // | || [B.2.1] EC_SL   ||
    if (cur_idx == (uint32_t)cell_idx) {                                                                             // | || [B.2.1] EC_HT   ||
      size_t clo = 0U;                                                                                               // | || [B.2.1] EC_CL   ||
      size_t chi = 0U;                                                                                               // | || [B.2.1] EC_CH   ||
      if (!omni_trim_ascii_span(ws_ptr + pos, seg_len, &clo, &chi)) {                                                // | || [B.2.1] EC_CT   ||
        if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL; }                            // | || [B.2.1] EC_CTE  ||
        return OMNI_VAULT_WIRE_ROLLBACK;                                                                             // | || [B.2.1] EC_CTR  ||
      }                                                                                                              // | || [B.2.1] EC_ECT  ||
      *out_ptr = ws_ptr + pos + clo;                                                                                 // | || [B.2.1] EC_OP   ||
      *out_len = chi - clo;                                                                                          // | || [B.2.1] EC_OL   ||
      if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                   // | || [B.2.1] EC_OK0  ||
      return OMNI_VAULT_WIRE_PROCEED;                                                                                // | || [B.2.1] EC_OKR  ||
    }                                                                                                                // | || [B.2.1] EC_EHT  ||
    if (!found) { break; }                                                                                           // | || [B.2.1] EC_BRK  ||
    pos += rel + 1U;                                                                                                 // | || [B.2.1] EC_ADV  ||
    ++cur_idx;                                                                                                       // | || [B.2.1] EC_INC  ||
  }                                                                                                                  // | || [B.2.1] EC_ELP  ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL; }                                  // | || [B.2.1] EC_OE   ||
  return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // ==| || [B.2.1] EC_OR   ||
}                                                                                                                    // | || [B.2.1] END_EC  ||
/** @brief True iff bounded line slice contains canonical "OMNI-SEAL-V2:" seal token. */                             // | || [B.2.1] DOC_SL  ||
OMNI_NODISCARD static inline bool omni_vault_wire_has_v2_seal(const char *line,                                      // | || [B.2.1] FN_SL1  ||
                                                              size_t len) OMNI_NOEXCEPT {                            // | || [B.2.1] FN_SL2  ||
  return omni_vault_wire_find_(line, len, "OMNI-SEAL-V2:", (size_t)OMNI_WIRE_SEAL_PREF_LEN) < len;                 // ==| || [B.2.1] SL_RET  ||
}                                                                                                                    // | || [B.2.1] END_SL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Twin-Rail Meet Lattice, Policy Validator & 1x Resolver Core | Z=0 POLICY ]--------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Maps CPI-<->-SI rails, enforces HALT > ROLLBACK dominance & validates 8B vault_wire policy card.    | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures disarmed WIRE_LOCK (0x08) or void rev trips NULL:HALT even on NULL output sinks.            | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - B.3.1 provides meet & rail transducers; B.3.2 validates cfg before writing OMNI_RESTRICT sinks.     | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: T4 Meet-Lattice & CPI- <-> -SI Twin-Rail Transducers ]--------------------------------------------- | || [B.3.1] LATTICE ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_t4_meet(                                // | || [B.3.1] FN_MT1  ||
    enum omnicode_vault_wire_status a, enum omnicode_vault_wire_status b) OMNI_NOEXCEPT {                            // | || [B.3.1] FN_MT2  ||
  if ((a == OMNI_VAULT_WIRE_HALT) || (b == OMNI_VAULT_WIRE_HALT)                                                     // | || [B.3.1] MT_H1   ||
      || ((int)a < (int)OMNI_VAULT_WIRE_ROLLBACK) || ((int)b < (int)OMNI_VAULT_WIRE_ROLLBACK)) {                     // | || [B.3.1] MT_H2   ||
    return OMNI_VAULT_WIRE_HALT;                                                                                     // | || [B.3.1] MT_HR   ||
  }                                                                                                                  // | || [B.3.1] MT_HE   ||
  if ((a == OMNI_VAULT_WIRE_ROLLBACK) || (b == OMNI_VAULT_WIRE_ROLLBACK)) {                                          // | || [B.3.1] MT_RB   ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.3.1] MT_RBR  ||
  }                                                                                                                  // | || [B.3.1] MT_RBE  ||
  if ((a == OMNI_VAULT_WIRE_AWAIT) || (b == OMNI_VAULT_WIRE_AWAIT)) {                                                // | || [B.3.1] MT_AW   ||
    return OMNI_VAULT_WIRE_AWAIT;                                                                                    // | || [B.3.1] MT_AWR  ||
  }                                                                                                                  // | || [B.3.1] MT_AWE  ||
  return OMNI_VAULT_WIRE_PROCEED;                                                                                  // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_cpi_signal omni_vault_wire_si_to_cpi(                          // | || [B.3.1] FN_S2C  ||
    enum omnicode_vault_wire_status st) OMNI_NOEXCEPT {                                                              // | || [B.3.1] ARG_S2C ||
  OMNI_CLEAR_IF(st == OMNI_VAULT_WIRE_PROCEED, OMNI_VAULT_WIRE_CPI_CLEAR);                                           // | || [B.3.1] S2C_CL  ||
  if (st == OMNI_VAULT_WIRE_AWAIT) { return OMNI_VAULT_WIRE_CPI_CATCH; }                                             // | || [B.3.1] S2C_CT  ||
  OMNI_THROW_IF(st == OMNI_VAULT_WIRE_ROLLBACK, OMNI_VAULT_WIRE_CPI_THROW);                                          // | || [B.3.1] S2C_TH  ||
  return OMNI_VAULT_WIRE_CPI_TRIP;                                                                                 // ==| || [B.3.1] S2C_TR  ||
}                                                                                                                    // | || [B.3.1] END_S2C ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_cpi_to_si(                              // | || [B.3.1] FN_C2S  ||
    enum omnicode_vault_wire_cpi_signal sig) OMNI_NOEXCEPT {                                                         // | || [B.3.1] ARG_C2S ||
  OMNI_CLEAR_IF(sig == OMNI_VAULT_WIRE_CPI_CLEAR, OMNI_VAULT_WIRE_PROCEED);                                          // | || [B.3.1] C2S_PR  ||
  if (sig == OMNI_VAULT_WIRE_CPI_CATCH) { return OMNI_VAULT_WIRE_AWAIT; }                                            // | || [B.3.1] C2S_AW  ||
  OMNI_THROW_IF(sig == OMNI_VAULT_WIRE_CPI_THROW, OMNI_VAULT_WIRE_ROLLBACK);                                         // | || [B.3.1] C2S_RB  ||
  return OMNI_VAULT_WIRE_HALT;                                                                                     // ==| || [B.3.1] C2S_HL  ||
}                                                                                                                    // | || [B.3.1] END_C2S ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_cpi_signal                                                     // | || [B.3.1] FN_MFG  ||
omni_vault_wire_macro_from_ground(enum omnicode_vault_wire_status s_ground) OMNI_NOEXCEPT {                          // | || [B.3.1] ARG_MFG ||
  if ((s_ground == OMNI_VAULT_WIRE_PROCEED) && (OMNI_VAULT_WIRE_CFG_INJECTED > 0)) {                                 // | || [B.3.1] MFG_INJ ||
    return OMNI_VAULT_WIRE_CPI_CATCH;                                                                                // | || [B.3.1] MFG_CAT ||
  }                                                                                                                  // | || [B.3.1] MFG_END ||
  return omni_vault_wire_si_to_cpi(s_ground);                                                                      // ==| || [B.3.1] MFG_RET ||
}                                                                                                                    // | || [B.3.1] END_MFG ||
// || | ---[ B.3.2: Atomic Leaf 5 Policy Card Validator & Single-Pass Resolver (0x065F..0x0664) ]---------------------- | || [B.3.2] RESOLVE ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_validate_cfg(                           // | || [B.3.2] FN_VAL  ||
    const omnicode_vault_wire_cfg_t *cfg, uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                           // | || [B.3.2] ARG_VAL ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] V_NUL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR; }                             // | || [B.3.2] V_NE    ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.3.2] V_NR    ||
  }                                                                                                                  // | || [B.3.2] V_NLE   ||
  if ((cfg->interface_rev == OMNI_VAULT_WIRE_VOID_REV0)                                                              // | || [B.3.2] V_VRV   ||
      || (cfg->interface_rev == OMNI_VAULT_WIRE_VOID_REV16)) {                                                       // | || [B.3.2] V_VRV2  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_VOID_REV; }                                 // | || [B.3.2] V_VE    ||
    return OMNI_VAULT_WIRE_HALT;                                                                                     // | || [B.3.2] V_VH    ||
  }                                                                                                                  // | || [B.3.2] V_VRE   ||
  if ((cfg->mode_mask & (uint8_t)OMNI_VAULT_WIRE_MODE_LOCK) == 0U) {                                                 // | || [B.3.2] V_WLK   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_WIRE_LOCK; }                                // | || [B.3.2] V_WE    ||
    return OMNI_VAULT_WIRE_HALT;                                                                                     // | || [B.3.2] V_WH    ||
  }                                                                                                                  // | || [B.3.2] V_WLE   ||
  if ((cfg->interface_rev != (uint16_t)OMNI_VAULT_WIRE_INTERFACE_REV)                                                // | || [B.3.2] V_C1    ||
      || (cfg->mode_mask > (uint8_t)OMNI_VAULT_WIRE_MODE_ALL)                                                        // | || [B.3.2] V_C2    ||
      || (cfg->wire_cols != (uint8_t)OMNI_VAULT_WIRE_COLS_ABS)                                                       // | || [B.3.2] V_C3    ||
      || (cfg->audit_div_col != (uint8_t)OMNI_VAULT_WIRE_AUDIT_PILLAR_COL)                                           // | || [B.3.2] V_C4    ||
      || (cfg->pad0 != 0U) || (cfg->pad16 != 0U)) {                                                                  // | || [B.3.2] V_C5    ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR; }                             // | || [B.3.2] V_CE    ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.3.2] V_CR    ||
  }                                                                                                                  // | || [B.3.2] V_CLE   ||
  if (cfg->mode_mask == (uint8_t)OMNI_VAULT_WIRE_MODE_ALL) {                                                         // | || [B.3.2] V_PRD   ||
    if (out_err != OMNI_NULL) { *out_err = 0U; }                                                                     // | || [B.3.2] V_PE    ||
    return OMNI_VAULT_WIRE_PROCEED;                                                                                  // | || [B.3.2] V_PR    ||
  }                                                                                                                  // | || [B.3.2] V_PRE   ||
  if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_AWAIT_HOLD; }                                 // | || [B.3.2] V_AE    ||
  return OMNI_VAULT_WIRE_AWAIT;                                                                                    // ==| || [B.3.2] V_AWT   ||
}                                                                                                                    // | || [B.3.2] END_VAL ||
/** @brief Internal Leaf 5 resolver returning exact 0x065F..0x0664 error diagnostics. */                             // | || [B.3.2] DOC_RSE ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_resolve_cfg_err_(                       // | || [B.3.2] FN_RSE1 ||
    const omnicode_vault_wire_cfg_t *cfg, omnicode_vault_wire_source_t caller_src,                                   // | || [B.3.2] FN_RSE2 ||
    omnicode_vault_wire_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [B.3.2] FN_RSE3 ||
    omnicode_vault_wire_source_t *OMNI_RESTRICT out_src,                                                             // | || [B.3.2] FN_RSE4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [B.3.2] FN_RSE5 ||
  const omnicode_vault_wire_cfg_t def_cfg = omni_vault_wire_default_cfg();                                           // | || [B.3.2] R_DEF   ||
  const omnicode_vault_wire_cfg_t *const chosen = (cfg != OMNI_NULL) ? cfg : &def_cfg;                               // | || [B.3.2] R_CHS   ||
  const omnicode_vault_wire_source_t flb_src = OMNI_CATCH_OR(                                                        // | || [B.3.2] R_FS1   ||
      OMNI_VAULT_WIRE_CFG_INJECTED > 0,                                                                              // | || [B.3.2] R_FS2   ||
      OMNI_VAULT_WIRE_SRC_CONFIG, OMNI_VAULT_WIRE_SRC_FALLBACK);                                                     // | || [B.3.2] R_FS3   ||
  omnicode_vault_wire_source_t eff_src = flb_src;                                                                    // | || [B.3.2] R_ES1   ||
  uint16_t verr = 0U;                                                                                                // | || [B.3.2] R_VERR  ||
  enum omnicode_vault_wire_status st = omni_vault_wire_validate_cfg(chosen, &verr);                                  // | || [B.3.2] R_VAL   ||
  if (st == OMNI_VAULT_WIRE_HALT) {                                                                                  // | || [B.3.2] R_HLT   ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] R_HE    ||
    return OMNI_VAULT_WIRE_HALT;                                                                                     // | || [B.3.2] R_HR    ||
  }                                                                                                                  // | || [B.3.2] R_EHL   ||
  if (st == OMNI_VAULT_WIRE_ROLLBACK) {                                                                              // | || [B.3.2] R_RBK   ||
    if (out_err != OMNI_NULL) { *out_err = verr; }                                                                   // | || [B.3.2] R_RE    ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.3.2] R_RR    ||
  }                                                                                                                  // | || [B.3.2] R_ERB   ||
  if ((out_cfg == OMNI_NULL) || !omni_vault_wire_source_is_valid(caller_src)) {                                      // | || [B.3.2] R_NUL   ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR; }                             // | || [B.3.2] R_NE    ||
    return OMNI_VAULT_WIRE_ROLLBACK;                                                                                 // | || [B.3.2] R_NLB   ||
  }                                                                                                                  // | || [B.3.2] R_ENL   ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.2] R_ES2   ||
    eff_src = (caller_src == OMNI_VAULT_WIRE_SRC_FALLBACK)                                                           // | || [B.3.2] R_ES3   ||
        ? OMNI_VAULT_WIRE_SRC_DATA : caller_src;                                                                     // | || [B.3.2] R_ES3B  ||
  }                                                                                                                  // | || [B.3.2] R_ES4   ||
  if ((cfg == OMNI_NULL) || omni_vault_wire_source_has_config(eff_src)) {                                            // | || [B.3.2] R_CFG   ||
    st = omni_vault_wire_t4_meet(st, OMNI_VAULT_WIRE_AWAIT);                                                         // | || [B.3.2] R_AWT   ||
    verr = (uint16_t)OMNI_VAULT_WIRE_ERR_AWAIT_HOLD;                                                                 // | || [B.3.2] R_AE    ||
  }                                                                                                                  // | || [B.3.2] R_ECF   ||
  *out_cfg = *chosen;                                                                                                // | || [B.3.2] R_WCF   ||
  if (out_src != OMNI_NULL) { *out_src = eff_src; }                                                                  // | || [B.3.2] R_WSR   ||
  if (out_err != OMNI_NULL) { *out_err = (st == OMNI_VAULT_WIRE_PROCEED) ? 0U : verr; }                              // | || [B.3.2] R_WER   ||
  return st;                                                                                                       // ==| || [B.3.2] R_RET   ||
}                                                                                                                    // | || [B.3.2] END_RSE ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_resolve_cfg_from(                       // | || [B.3.2] FN_RSF1 ||
    const omnicode_vault_wire_cfg_t *cfg, omnicode_vault_wire_source_t caller_src,                                   // | || [B.3.2] FN_RSF2 ||
    omnicode_vault_wire_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [B.3.2] FN_RSF3 ||
    omnicode_vault_wire_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                             // | || [B.3.2] FN_RSF4 ||
  return omni_vault_wire_resolve_cfg_err_(cfg, caller_src, out_cfg, out_src, (uint16_t *)OMNI_NULL);               // ==| || [B.3.2] RSF_DL  ||
}                                                                                                                    // | || [B.3.2] END_RSF ||
/** @brief Resolve Leaf 5 policy card using default SRC_DATA caller provenance. */                                   // | || [B.3.2] DOC_RS  ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_resolve_cfg(                            // | || [B.3.2] FN_RS1  ||
    const omnicode_vault_wire_cfg_t *cfg, omnicode_vault_wire_cfg_t *OMNI_RESTRICT out_cfg,                          // | || [B.3.2] FN_RS2  ||
    omnicode_vault_wire_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                             // | || [B.3.2] FN_RS3  ||
  return omni_vault_wire_resolve_cfg_from(cfg, OMNI_VAULT_WIRE_SRC_DATA, out_cfg, out_src);                        // ==| || [B.3.2] RS_DL   ||
}                                                                                                                    // | || [B.3.2] END_RS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Inspects raw stone .tablet lines for 143-col width, col-121 rails, ROOM numbers,       : || [B.4] HUMAN     ||
// ||   :   pipe-delimited tables & ALGO-02 V2 seals without allocating memory or calling libc string helpers.          : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure inline zero-copy wire validators (OMNI_VAULT_WIRE_*) & 1x T4       : || [B.4] ENGINE    ||
// ||   :   resolver aligned 1:1 to 0x065F..0x0664 with O(1) scan/vault.h joint & single-hop Leaf 4 (scripture) relay.  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | domain=bedrock | archetype=operational | subsystems=3 | no_leak=true          : || [B.4] CONTRACT  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 5 Wire Bench       | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Floor 2G Leaf 5 4x4 Bench (class=c_header | A.0 -> A.1..A.6) | Z=0 BENCH ]------------------+ || [A.0] QA_INDEX  ||
// || | - [A.1] [VERIFY]   Always Pass  : 10 static POD/width/joint calipers + live sec1_always_pass(bool) check.       | || [A.0] STEP_1    ||
// || | - [A.2] [VALIDATE] Never Fail   : 143-col roof/body line, ROOM 3.1, pipe row, V2 seal & 0x065F..0x0664 traps.   | || [A.0] STEP_2    ||
// || | - [A.3] [ASSERT]   Triad Gate   : Live 4-Signal Quad resolver gate validating caller policy cards.              | || [A.0] STEP_3    ||
// || | - [A.4] [EMERGE]   1-Layer Up   : Forward 0x3F frontier baton for vault.h hub, 4-Signal Quad & DAR_MAP.         | || [A.0] STEP_4    ||
// || | - [A.5] [PROOF]    Proof Sheet  : Single-hop Leaf 4 relay + O(1) scan/vault joint, Macro CPI- & VALID+SOUND.    | || [A.0] STEP_5    ||
// || | - [A.6] [WHY]      WHY/Contract : Z=-1 dual WHY & @audit_contract (static_asserts=10, zero_heap=true).          | || [A.0] STEP_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [A.0] NO_ASM    ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Static ABI Calipers & Sealed Joints) | Z=0 VERIFY ]------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 8B cfg, 20B card, 143 cols, col-121, 0x3F frontier & Leaf 4 + scan/vault.h sealed joints.     | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Catches any struct padding, column drift, or upstream seal drift at compile time on 32/64-bit.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Emits 9 OMNI_STATIC_ASSERT pins + 1 OMNI_TRIPWIRE + sec1_always_pass(bool) live gate.               | || [A.1] DOC_HOW   ||
// || | T4_COND: +1:PROCEED 10 calipers & joints ok | 0:AWAIT hold | -1:ROLLBACK bad cfg | NULL:HALT upstream breach.   | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Static ABI Calipers & Compile-Time Tripwire ]------------------------------------------------------ | || [A.1.1] STATIC  ||
OMNI_STATIC_ASSERT(OMNI_VAULT_WIRE_INTERFACE_REV == 5U, vwir_rev5, "vault wire Rev 5");                              // | || [A.1.1] SA_01   ||
OMNI_STATIC_ASSERT(sizeof(omnicode_vault_wire_cfg_t) == OMNI_VAULT_WIRE_CFG_BYTES,                                   // | || [A.1.1] SA_02   ||
                   vwir_cfg8, "vault wire cfg 8 B");                                                                 // | || [A.1.1] SA_02B  ||
OMNI_STATIC_ASSERT(sizeof(omnicode_vault_wire_flight_card_t) == OMNI_VAULT_WIRE_FLIGHT_CARD_BYTES,                   // | || [A.1.1] SA_03   ||
                   vwir_fc20, "vault wire card 20 B");                                                               // | || [A.1.1] SA_03B  ||
OMNI_STATIC_ASSERT(OMNI_VAULT_WIRE_COLS == 143U, vwir_c143, "wire cols 143");                                        // | || [A.1.1] SA_04   ||
OMNI_STATIC_ASSERT(OMNI_VAULT_WIRE_RECORD_BYTES == 144U, vwir_r144, "record 144 B");                                 // | || [A.1.1] SA_05   ||
OMNI_STATIC_ASSERT(OMNI_VAULT_WIRE_AUDIT_PILLAR_COL == 121U, vwir_d121, "div col 121");                              // | || [A.1.1] SA_06   ||
OMNI_STATIC_ASSERT(OMNI_VAULT_WIRE_MODE_ALL == 0x0FU, vwir_m0f, "mode mask 0x0F");                                   // | || [A.1.1] SA_07   ||
OMNI_STATIC_ASSERT(OMNI_VAULT_WIRE_CUMULATIVE_MASK == 0x3FU, vwir_b3f, "baton 0x3F");                                // | || [A.1.1] SA_08   ||
OMNI_STATIC_ASSERT(OMNI_VAULT_WIRE_SRC_CONFIG_DATA == 3, vwir_src3, "CONFIG_DATA==3");                               // | || [A.1.1] SA_09   ||
OMNI_TRIPWIRE((OMNI_VAULT_SCRIPTURE_SEALED == 1U) && (OMNI_SCAN_VAULT_SEALED == 1U),                                 // | || [A.1.1] TRP_10  ||
              vwir_up, "L4+scan_vault");                                                                             // | || [A.1.1] TRP_10B ||
// || | ---[ A.1.2: Live Section 1 Always-Pass Verification Probe ]---------------------------------------------------- | || [A.1.2] LIVE_S1 ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status                                                         // | || [A.1.2] FN_S1   ||
omni_vault_wire_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                        // | || [A.1.2] ARG_S1  ||
  const omnicode_vault_wire_cfg_t d = omni_vault_wire_default_cfg();                                                 // | || [A.1.2] S1_CFG  ||
  uint16_t err = 0U;                                                                                                 // | || [A.1.2] S1_ERR  ||
  const enum omnicode_vault_wire_status vst = omni_vault_wire_validate_cfg(&d, &err);                                // | || [A.1.2] S1_VAL  ||
  const bool injected = (OMNI_VAULT_WIRE_CFG_INJECTED > 0);                                                          // | || [A.1.2] S1_INJ  ||
  const bool up_ok = ((uint32_t)OMNI_VAULT_SCRIPTURE_SEALED != 0U)                                                   // | || [A.1.2] S1_UP1  ||
      && ((uint32_t)OMNI_VAULT_SCRIPTURE_CUMULATIVE_MASK                                                             // | || [A.1.2] S1_UP2  ||
          == (uint32_t)OMNI_VAULT_WIRE_UPSTREAM_SCRIPTURE_MASK)                                                      // | || [A.1.2] S1_UP2B ||
      && ((uint32_t)OMNI_SCAN_VAULT_SEALED != 0U);                                                                   // | || [A.1.2] S1_UP3  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_VAULT_WIRE_HALT);                                                                   // | || [A.1.2] S1_TRP  ||
  if (vst < OMNI_VAULT_WIRE_AWAIT) { return vst; }                                                                   // | || [A.1.2] S1_FLT  ||
  if ((injected && !allow_injected_proceed) || (vst == OMNI_VAULT_WIRE_AWAIT)) {                                     // | || [A.1.2] S1_REQ  ||
    return OMNI_VAULT_WIRE_AWAIT;                                                                                    // | || [A.1.2] S1_AWT  ||
  }                                                                                                                  // | || [A.1.2] S1_EREQ ||
  return OMNI_VAULT_WIRE_PROCEED;                                                                                  // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (143-Col Line, ROOM, Pipe & V2 Seal Bench) | Z=0 VALIDATE ]----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Synthesizes 143-col stone lines on stack & tests width, col-121, ROOM 3.1, pipe & V2 seal traps.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero-copy wire scanners accept canonical Option A stone lines & reject malformed framing.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Stack-only 143B scratch buffer testing valid roof/body lines, ROOM 3.1, pipe rows & 0x065F..0664.   | || [A.2] DOC_HOW   ||
// || | T4_COND: +1:PROCEED wire & traps pass | 0:AWAIT held | -1:ROLLBACK fault | NULL:HALT invariant breach.          | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Live Stack-Only 143-Col Wire, ROOM, Pipe & Config Fault Probe ]------------------------------------ | || [A.2.1] LIVE_S2 ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status                                                         // | || [A.2.1] FN_S2   ||
omni_vault_wire_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                // | || [A.2.1] FN_S2B  ||
  char buf[OMNI_VAULT_WIRE_COLS_ABS];                                                                                // | || [A.2.1] BUF_143 ||
  omnicode_vault_wire_cfg_t bad = omni_vault_wire_fallback_cfg();                                                    // | || [A.2.1] BAD_CF  ||
  const char *sp_ptr = OMNI_NULL;                                                                                    // | || [A.2.1] SP_PTR  ||
  size_t sp_len = 0U;                                                                                                // | || [A.2.1] SP_LEN  ||
  uint16_t err = 0U;                                                                                                 // | || [A.2.1] ERR_V   ||
  uint16_t maj = 0U;                                                                                                 // | || [A.2.1] MAJ_V   ||
  uint16_t minv = 0U;                                                                                                // | || [A.2.1] MIN_V   ||
  bool ok = (omni_memset_bytes(buf, (uint8_t)' ', sizeof(buf)) == OMNI_BYTES_PROCEED);                               // | || [A.2.1] B_FILL  ||
  buf[OMNI_WIRE_OFF_L0] = '|';                                                                                       // | || [A.2.1] B_L0    ||
  buf[OMNI_WIRE_OFF_L1] = '|';                                                                                       // | || [A.2.1] B_L1    ||
  buf[OMNI_WIRE_OFF_DIV0] = '|';                                                                                     // | || [A.2.1] B_D0    ||
  buf[OMNI_WIRE_OFF_DIV1] = '|';                                                                                     // | || [A.2.1] B_D1    ||
  buf[OMNI_WIRE_OFF_R0] = '|';                                                                                       // | || [A.2.1] B_R0    ||
  buf[OMNI_WIRE_OFF_R1] = '|';                                                                                       // | || [A.2.1] B_R1    ||
  ok = ok && (omni_memcpy_bytes(buf + (size_t)OMNI_WIRE_GUTTER_START + 1U,                                           // | || [A.2.1] B_GT1   ||
                                OMNI_VAULT_WIRE_SEC2_GT_TAG, OMNI_VAULT_WIRE_SEC2_GT_LEN)                            // | || [A.2.1] B_GT2   ||
              == OMNI_BYTES_PROCEED);                                                                                // | || [A.2.1] B_GT3   ||
  ok = ok && (omni_vault_wire_validate_line(buf, (size_t)OMNI_VAULT_WIRE_COLS_ABS, &err)                             // | || [A.2.1] LN_OK1  ||
              == OMNI_VAULT_WIRE_PROCEED) && (err == 0U);                                                            // | || [A.2.1] LN_OK2  ||
  ok = ok && (omni_vault_wire_inner_span(buf, (size_t)OMNI_VAULT_WIRE_COLS_ABS, &sp_ptr, &sp_len,                    // | || [A.2.1] IN_OK1  ||
                                         &err) == OMNI_VAULT_WIRE_PROCEED)                                           // | || [A.2.1] IN_OK2  ||
       && (sp_len == (size_t)OMNI_WIRE_INNER_LEN);                                                                   // | || [A.2.1] IN_OK3  ||
  ok = ok && (omni_vault_wire_gutter_span(buf, (size_t)OMNI_VAULT_WIRE_COLS_ABS, &sp_ptr, &sp_len,                   // | || [A.2.1] GT_OK1  ||
                                          &err) == OMNI_VAULT_WIRE_PROCEED)                                          // | || [A.2.1] GT_OK2  ||
       && (sp_len == OMNI_VAULT_WIRE_SEC2_GT_LEN)                                                                    // | || [A.2.1] GT_OK3  ||
       && omni_span_bytes_eq(sp_ptr, OMNI_VAULT_WIRE_SEC2_GT_TAG, OMNI_VAULT_WIRE_SEC2_GT_LEN);                      // | || [A.2.1] GT_OK4  ||
  ok = ok && (omni_vault_wire_validate_pipe_row(buf, (size_t)OMNI_VAULT_WIRE_COLS_ABS,                               // | || [A.2.1] PP_PR1  ||
                                                (uint8_t)OMNI_WIRE_MIN_PIPE_COUNT, &err)                             // | || [A.2.1] PP_PR2  ||
              == OMNI_VAULT_WIRE_ROLLBACK)                                                                           // | || [A.2.1] PP_PR3  ||
       && (err == (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL);                                                          // | || [A.2.1] PP_PR4  ||
  buf[OMNI_WIRE_OFF_DIV0] = 'X';                                                                                     // | || [A.2.1] LN_BD0  ||
  ok = ok && (omni_vault_wire_validate_line(buf, (size_t)OMNI_VAULT_WIRE_COLS_ABS, &err)                             // | || [A.2.1] LN_BD1  ||
              == OMNI_VAULT_WIRE_ROLLBACK)                                                                           // | || [A.2.1] LN_BD2  ||
       && (err == (uint16_t)OMNI_VAULT_WIRE_ERR_LINE_COL121);                                                        // | || [A.2.1] LN_BD3  ||
  ok = ok && (omni_vault_wire_parse_room(OMNI_VAULT_WIRE_SEC2_RM_OK, OMNI_VAULT_WIRE_SEC2_RM_OK_LEN,                 // | || [A.2.1] RM_OK1  ||
                                         &maj, &minv, &err) == OMNI_VAULT_WIRE_PROCEED)                              // | || [A.2.1] RM_OK2  ||
       && (maj == OMNI_VAULT_WIRE_SEC2_RM_MAJ) && (minv == 1U);                                                      // | || [A.2.1] RM_OK3  ||
  ok = ok && (omni_vault_wire_parse_room(OMNI_VAULT_WIRE_SEC2_RM_NO, OMNI_VAULT_WIRE_SEC2_RM_NO_LEN,                 // | || [A.2.1] RM_BD1  ||
                                         &maj, &minv, &err) == OMNI_VAULT_WIRE_ROLLBACK)                             // | || [A.2.1] RM_BD2  ||
       && (err == (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL)                                                           // | || [A.2.1] RM_BD3  ||
       && (omni_vault_wire_parse_room(OMNI_VAULT_WIRE_SEC2_RM_BD, OMNI_VAULT_WIRE_SEC2_RM_BD_LEN,                    // | || [A.2.1] RM_TR1  ||
                                      &maj, &minv, &err) == OMNI_VAULT_WIRE_ROLLBACK)                                // | || [A.2.1] RM_TR2  ||
       && (err == (uint16_t)OMNI_VAULT_WIRE_ERR_ROOM_SEAL);                                                          // | || [A.2.1] RM_TR3  ||
  ok = ok && (omni_vault_wire_validate_pipe_row(OMNI_VAULT_WIRE_SEC2_PP_OK,                                          // | || [A.2.1] PP_OK1  ||
                                                OMNI_VAULT_WIRE_SEC2_PP_OK_LEN,                                      // | || [A.2.1] PP_OK2  ||
                                                OMNI_VAULT_WIRE_SEC2_PP_MIN, &err)                                   // | || [A.2.1] PP_OK3  ||
              == OMNI_VAULT_WIRE_PROCEED)                                                                            // | || [A.2.1] PP_OK4  ||
       && (omni_vault_wire_extract_cell(OMNI_VAULT_WIRE_SEC2_PP_OK, OMNI_VAULT_WIRE_SEC2_PP_OK_LEN,                  // | || [A.2.1] EC_OK1  ||
                                        1U, &sp_ptr, &sp_len, &err) == OMNI_VAULT_WIRE_PROCEED)                      // | || [A.2.1] EC_OK2  ||
       && (sp_len == 1U) && (sp_ptr[0] == 'B')                                                                       // | || [A.2.1] EC_OK3  ||
       && (omni_vault_wire_extract_cell(OMNI_VAULT_WIRE_SEC2_PP_OK, OMNI_VAULT_WIRE_SEC2_PP_OK_LEN,                  // | || [A.2.1] EC_BD1  ||
                                        OMNI_VAULT_WIRE_SEC2_PP_OOB, &sp_ptr, &sp_len, &err)                         // | || [A.2.1] EC_BD2  ||
           == OMNI_VAULT_WIRE_ROLLBACK);                                                                             // | || [A.2.1] EC_BD3  ||
  ok = ok && omni_vault_wire_has_v2_seal(OMNI_VAULT_WIRE_SEC2_SL_OK, OMNI_VAULT_WIRE_SEC2_SL_OK_LEN)                 // | || [A.2.1] SL_OK1  ||
       && !omni_vault_wire_has_v2_seal(OMNI_VAULT_WIRE_SEC2_PL_OK, OMNI_VAULT_WIRE_SEC2_PL_OK_LEN);                  // | || [A.2.1] SL_OK2  ||
  bad.interface_rev = OMNI_VAULT_WIRE_VOID_REV0;                                                                     // | || [A.2.1] CF_V0   ||
  ok = ok && (omni_vault_wire_validate_cfg(&bad, &err) == OMNI_VAULT_WIRE_HALT)                                      // | || [A.2.1] CF_V0A  ||
       && (err == (uint16_t)OMNI_VAULT_WIRE_ERR_VOID_REV);                                                           // | || [A.2.1] CF_V0B  ||
  return ok ? OMNI_VAULT_WIRE_PROCEED : OMNI_VAULT_WIRE_HALT;                                                      // ==| || [A.2.1] S2_RET  ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Section 3 - Live Triad Gate & Zero-Mutation Resolver | Z=0 TRIAD ]----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs live 4-Signal Quad resolver gate over caller policy card without mutating faulted sinks.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Enforces HALT > ROLLBACK dominance cleanly before Block 5 builds the 20B Flight Card.               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Evaluates Section 2 soundness + 1x resolve_cfg_from() before committing caller out_res/out_src.     | || [A.3] DOC_HOW   ||
// || | T4_COND: +1:PROCEED valid cfg | 0:AWAIT fallback/narrow | -1:ROLLBACK OOB | NULL:HALT void or lock breach.      | || [A.3] T4_COND   ||
// || | ---[ A.3.1: Internal Single-Pass Triad Gate Core ]------------------------------------------------------------- | || [A.3.1] TRIAD   ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_triad_gate_core_(                       // | || [A.3.1] FN_TGC1 ||
    const omnicode_vault_wire_cfg_t *cfg, omnicode_vault_wire_source_t caller_src, bool sec2_ok,                     // | || [A.3.1] FN_TGC2 ||
    omnicode_vault_wire_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [A.3.1] FN_TGC3 ||
    omnicode_vault_wire_source_t *OMNI_RESTRICT out_src,                                                             // | || [A.3.1] FN_TGC4 ||
    uint16_t *OMNI_RESTRICT out_err) OMNI_NOEXCEPT {                                                                 // | || [A.3.1] FN_TGC5 ||
  omnicode_vault_wire_cfg_t tmp_cfg = omni_vault_wire_default_cfg();                                                 // | || [A.3.1] TG_CF   ||
  omnicode_vault_wire_source_t tmp_src = OMNI_VAULT_WIRE_SRC_FALLBACK;                                               // | || [A.3.1] TG_SR   ||
  uint16_t rerr = 0U;                                                                                                // | || [A.3.1] TG_ER   ||
  enum omnicode_vault_wire_status rst;                                                                               // | || [A.3.1] TG_ST   ||
  if (!sec2_ok) {                                                                                                    // | || [A.3.1] TG_TRP  ||
    if (out_err != OMNI_NULL) { *out_err = (uint16_t)OMNI_VAULT_WIRE_ERR_WIRE_LOCK; }                                // | || [A.3.1] TG_TRE  ||
    return OMNI_VAULT_WIRE_HALT;                                                                                     // | || [A.3.1] TG_TRH  ||
  }                                                                                                                  // | || [A.3.1] TG_ETR  ||
  rst = omni_vault_wire_resolve_cfg_err_(cfg, caller_src, &tmp_cfg, &tmp_src, &rerr);                                // | || [A.3.1] TG_RES  ||
  if (out_err != OMNI_NULL) { *out_err = rerr; }                                                                     // | || [A.3.1] TG_WER  ||
  OMNI_TRIPWIRE_GATE(rst != OMNI_VAULT_WIRE_HALT, OMNI_VAULT_WIRE_HALT);                                             // | || [A.3.1] TG_HLT  ||
  OMNI_THROW_IF(rst == OMNI_VAULT_WIRE_ROLLBACK, OMNI_VAULT_WIRE_ROLLBACK);                                          // | || [A.3.1] TG_RBK  ||
  if (out_res != OMNI_NULL) { *out_res = tmp_cfg; }                                                                  // | || [A.3.1] TG_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = tmp_src; }                                                                  // | || [A.3.1] TG_WSR  ||
  OMNI_CLEAR_IF(rst == OMNI_VAULT_WIRE_PROCEED, OMNI_VAULT_WIRE_PROCEED);                                            // | || [A.3.1] TG_CLR  ||
  return OMNI_CATCH_OR(rst == OMNI_VAULT_WIRE_AWAIT,                                                                 // | || [A.3.1] TG_RET  ||
                       OMNI_VAULT_WIRE_AWAIT, OMNI_VAULT_WIRE_HALT);                                               // ==| || [A.3.1] TG_RET2 ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Public Section 3 live triad gate validating caller vault/tablet_wire policy card. */                      // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_triad_gate(                             // | || [A.3.1] FN_TG   ||
    const omnicode_vault_wire_cfg_t *cfg) OMNI_NOEXCEPT {                                                            // | || [A.3.1] ARG_TG  ||
  return omni_vault_wire_triad_gate_core_(                                                                           // | || [A.3.1] TG_DL1  ||
      cfg, OMNI_VAULT_WIRE_SRC_DATA, omni_vault_wire_sec2_never_fail() == OMNI_VAULT_WIRE_PROCEED,                   // | || [A.3.1] TG_DL2  ||
      (omnicode_vault_wire_cfg_t *)OMNI_NULL, (omnicode_vault_wire_source_t *)OMNI_NULL,                             // | || [A.3.1] TG_DL3  ||
      (uint16_t *)OMNI_NULL);                                                                                      // ==| || [A.3.1] TG_DL4  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
/** @brief Alias Section 3 assertions entrypoint delegating cleanly to triad_gate(). */                              // | || [A.3.1] DOC_S3A ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_sec3_assertions(                        // | || [A.3.1] FN_S3A  ||
    const omnicode_vault_wire_cfg_t *cfg) OMNI_NOEXCEPT {                                                            // | || [A.3.1] ARG_S3A ||
  return omni_vault_wire_triad_gate(cfg);                                                                          // ==| || [A.3.1] S3A_RET ||
}                                                                                                                    // | || [A.3.1] END_S3A ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Signals & DAR Map | Z=0 EMERGENCE ]-------------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Verifies full 0x3F frontier baton for vault.h hub & readers/tablet.h, 4-Signal Quad & DAR_MAP.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Leaf 5 completes the 6-leaf Floor 2G linear chain (0x1F | 0x20 == 0x3F) cleanly.           | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 probes 0x1F|0x20==0x3F baton math; A.4.2 maps all 4 signals & DAR_MAP to vault.toml.          | || [A.4] DOC_HOW   ||
// || | T4_COND: +1:PROCEED baton 0x3F ok | 0:AWAIT held | -1:ROLLBACK drift | NULL:HALT emergence err.                 | || [A.4] T4_COND   ||
// || | ---[ A.4.1: One-Layer-Up Forward Baton Emergence Probe ]------------------------------------------------------- | || [A.4.1] EDGE    ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status                                                         // | || [A.4.1] FN_EDG  ||
omni_vault_wire_edge_probe(void) OMNI_NOEXCEPT {                                                                     // | || [A.4.1] FN_EDG2 ||
  const bool ok = ((uint32_t)OMNI_VAULT_WIRE_BATON_BIT == 0x20U)                                                     // | || [A.4.1] E_OK1   ||
      && (((uint32_t)OMNI_VAULT_SCRIPTURE_CUMULATIVE_MASK | (uint32_t)OMNI_VAULT_WIRE_BATON_BIT)                     // | || [A.4.1] E_OK2   ||
          == (uint32_t)OMNI_VAULT_WIRE_CUMULATIVE_MASK);                                                             // | || [A.4.1] E_OK3   ||
  return ok ? OMNI_VAULT_WIRE_PROCEED : OMNI_VAULT_WIRE_HALT;                                                      // ==| || [A.4.1] E_RET   ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad Semantics & DAR Fault-Localization Coordinates (0x065F..0x0664) ]----------------- | || [A.4.2] DAR     ||
// || | SIGNAL_QUAD: +1:CLEAR -> 143-col stone wire, ROOM, pipe & V2 seal ok | 0:CATCH -> fallback/narrow (0x0664)      | || [A.4.2] QUAD_1  ||
// || | SIGNAL_QUAD: -1:THROW -> bad width/col-121/ROOM/pipe (0x0661..63) | NULL:TRIP -> void/WIRE_LOCK (0x065F..60)    | || [A.4.2] QUAD_2  ||
// || | DAR_MAP 1: sec=A.1 | target=vault/tablet_wire.h:O.3..4 | res=R20 | code=T0.F2G.WIR.WIRE_LOCK_BREACH | 0xF3      | || [A.4.2] DAR_A1  ||
// || | DAR_MAP 2: sec=A.2 | target=vault/tablet_wire.h:B.1..2 | res=R10 | code=T0.F2G.WIR.VOID_REV | 0xFF              | || [A.4.2] DAR_A2  ||
// || | DAR_MAP 3: sec=A.3 | target=vault/tablet_wire.h:B.3    | res=R15 | code=T0.F2G.WIR.ROOM_PIPE_OR_SEAL_FMT | 0xFB | || [A.4.2] DAR_A3  ||
// || | DAR_MAP 4: sec=A.4 | target=vault/vault.h+readers      | res=R5  | code=T0.F2G.WIR.LINE_WIDTH_OR_COL121 | 0xF9  | || [A.4.2] DAR_A4  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Section 5 - Single-Hop Leaf 4 Relay, O(1) Joint & Proof Sheet | Z=0 PROOF_SHEET ]--------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Relays single-hop to scripture.h (0x1F), checks O(1) scan/vault joint & builds VALID+SOUND proof.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Zero cross-ladder runtime re-climbs: checks scan/vault.h SEALED macro in O(1).                      | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Verifies Leaf 4 SEALED + baton 0x1F + omni_vault_scripture_is_ready() once ahead of Block 5.        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Single-Hop Intra-Ladder Relay, Macro Clarity & Self-Audit ]---------------------------------------- | || [A.5.1] PROOF   ||
OMNI_NODISCARD static inline bool omni_vault_wire_upstreams_ready_(void) OMNI_NOEXCEPT {                             // | || [A.5.1] FN_UPR  ||
  return ((uint32_t)OMNI_VAULT_SCRIPTURE_SEALED != 0U)                                                               // | || [A.5.1] UPR_1   ||
      && ((uint32_t)OMNI_VAULT_SCRIPTURE_CUMULATIVE_MASK                                                             // | || [A.5.1] UPR_2   ||
          == (uint32_t)OMNI_VAULT_WIRE_UPSTREAM_SCRIPTURE_MASK)                                                      // | || [A.5.1] UPR_2B  ||
      && ((uint32_t)OMNI_SCAN_VAULT_SEALED != 0U)                                                                    // | || [A.5.1] UPR_3   ||
      && omni_vault_scripture_is_ready();                                                                          // ==| || [A.5.1] UPR_4   ||
}                                                                                                                    // | || [A.5.1] END_UPR ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_cpi_signal                                                     // | || [A.5.1] RET_MAC ||
omni_vault_wire_macro_clarity(void) OMNI_NOEXCEPT {                                                                  // | || [A.5.1] FN_MAC  ||
  const bool up_ok = omni_vault_wire_upstreams_ready_();                                                             // | || [A.5.1] MAC_UP  ||
  enum omnicode_vault_wire_status s24;                                                                               // | || [A.5.1] MAC_24  ||
  enum omnicode_vault_wire_status s_ground;                                                                          // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_VAULT_WIRE_CPI_TRIP);                                                               // | || [A.5.1] MAC_TRP ||
  s24 = omni_vault_wire_t4_meet(omni_vault_wire_sec2_never_fail(), omni_vault_wire_edge_probe());                    // | || [A.5.1] MAC_C1  ||
  s_ground = omni_vault_wire_t4_meet(omni_vault_wire_sec1_always_pass(true), s24);                                   // | || [A.5.1] MAC_CGN ||
  return omni_vault_wire_macro_from_ground(s_ground);                                                              // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 vault/tablet_wire proof sections & Twin-Rail ground via T4 meet-lattice. */                 // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_audit_verdict(                          // | || [A.5.1] FN_VRD  ||
    const omnicode_vault_wire_cfg_t *cfg) OMNI_NOEXCEPT {                                                            // | || [A.5.1] ARG_VRD ||
  const bool up_ok = omni_vault_wire_upstreams_ready_();                                                             // | || [A.5.1] VRD_UP  ||
  const enum omnicode_vault_wire_status s1 = OMNI_CATCH_OR(                                                          // | || [A.5.1] RUN_S1A ||
      up_ok, omni_vault_wire_sec1_always_pass(true), OMNI_VAULT_WIRE_HALT);                                          // | || [A.5.1] RUN_S1B ||
  const enum omnicode_vault_wire_status s2 = omni_vault_wire_sec2_never_fail();                                      // | || [A.5.1] RUN_S2  ||
  const enum omnicode_vault_wire_status s3 = omni_vault_wire_triad_gate_core_(                                       // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_VAULT_WIRE_SRC_DATA, s2 == OMNI_VAULT_WIRE_PROCEED,                                                  // | || [A.5.1] RUN_S3B ||
      (omnicode_vault_wire_cfg_t *)OMNI_NULL, (omnicode_vault_wire_source_t *)OMNI_NULL,                             // | || [A.5.1] RUN_S3C ||
      (uint16_t *)OMNI_NULL);                                                                                        // | || [A.5.1] RUN_S3D ||
  const enum omnicode_vault_wire_status s4 = omni_vault_wire_edge_probe();                                           // | || [A.5.1] RUN_S4  ||
  const enum omnicode_vault_wire_status gnd =                                                                        // | || [A.5.1] VRD_GN1 ||
      omni_vault_wire_t4_meet(s1, omni_vault_wire_t4_meet(s2, s4));                                                  // | || [A.5.1] VRD_GN2 ||
  const enum omnicode_vault_wire_cpi_signal macro_cpi = OMNI_CATCH_OR(                                               // | || [A.5.1] VRD_M1  ||
      up_ok, omni_vault_wire_macro_from_ground(gnd), OMNI_VAULT_WIRE_CPI_TRIP);                                      // | || [A.5.1] VRD_M2  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.5.1] VRD_R1  ||
      up_ok, omni_vault_wire_t4_meet(omni_vault_wire_cpi_to_si(macro_cpi), s3),                                      // | || [A.5.1] VRD_R2  ||
      OMNI_VAULT_WIRE_HALT);                                                                                       // ==| || [A.5.1] VRD_RET ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
OMNI_NODISCARD static inline bool omni_vault_wire_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.5.1] FN_SA   ||
  return ((uint32_t)OMNI_VAULT_SCRIPTURE_SEALED != 0U)                                                               // | || [A.5.1] SA_1    ||
      && ((uint32_t)OMNI_SCAN_VAULT_SEALED != 0U)                                                                    // | || [A.5.1] SA_1B   ||
      && (omni_vault_wire_sec1_always_pass(true) >= OMNI_VAULT_WIRE_AWAIT)                                           // | || [A.5.1] SA_2    ||
      && (omni_vault_wire_sec2_never_fail() == OMNI_VAULT_WIRE_PROCEED)                                              // | || [A.5.1] SA_3    ||
      && (omni_vault_wire_edge_probe() == OMNI_VAULT_WIRE_PROCEED);                                                // ==| || [A.5.1] SA_4    ||
}                                                                                                                    // | || [A.5.1] END_SA  ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Proves every 143-column stone tablet line, col-121 audit pillar, ROOM number, pipe row : || [A.6] HUMAN     ||
// ||   :   and V2 seal tag checks out cleanly before the Floor 2G vault.h hub seals the full 0x3F stack.               : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 5 4x4 bench pinning 9 static calipers, 1 OMNI_TRIPWIRE,       : || [A.6] ENGINE    ||
// ||   :   143-col zero-copy validators, 0x065F..0x0664 traps, O(1) scan/vault joint & single-hop Leaf 4 relay.        : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=bedrock | subsystems=3 | archetype=operational                        : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=10 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 5 Frontier | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 5 closing port (0x3F frontier -> vault.h).   | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, checks Leaf 4 relay & is_ready().      | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Execution & 20B Flight Card | Z=0 EXECUTION ]----------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 20B Flight Card, runs Block 4 proofs once & exports omni_vault_wire_is_ready().         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures frontier baton 0x3F passes to vault.h only after wire framing, Leaf 4 & scan/vault clear.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 runs sec1..sec4 once, checks null/HALT dominance & emits 20B Flight Card.                     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis & Readiness Probe ]------------------------------------------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 5 Flight Card builder returning cfg, src & exact last_err. */                            // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_flight_card_resolved_(                  // | || [C.1.1] FN_FCR1 ||
    const omnicode_vault_wire_cfg_t *cfg, omnicode_vault_wire_source_t caller_src,                                   // | || [C.1.1] FN_FCR2 ||
    omnicode_vault_wire_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [C.1.1] FN_FCR3 ||
    omnicode_vault_wire_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_FCR4 ||
    omnicode_vault_wire_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_FCR5 ||
  omnicode_vault_wire_cfg_t res_cfg = omni_vault_wire_default_cfg();                                                 // | || [C.1.1] RES_CF  ||
  omnicode_vault_wire_source_t res_src = OMNI_VAULT_WIRE_SRC_FALLBACK;                                               // | || [C.1.1] RES_SR  ||
  uint16_t triad_err = 0U;                                                                                           // | || [C.1.1] TRD_ER  ||
  const bool up_ok = omni_vault_wire_upstreams_ready_();                                                             // | || [C.1.1] UP_OK   ||
  const enum omnicode_vault_wire_status s1 = OMNI_CATCH_OR(                                                          // | || [C.1.1] RUN_S1A ||
      up_ok, omni_vault_wire_sec1_always_pass(true), OMNI_VAULT_WIRE_HALT);                                          // | || [C.1.1] RUN_S1B ||
  const enum omnicode_vault_wire_status s2 = omni_vault_wire_sec2_never_fail();                                      // | || [C.1.1] RUN_S2  ||
  const enum omnicode_vault_wire_status s3 = omni_vault_wire_triad_gate_core_(                                       // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_VAULT_WIRE_PROCEED, &res_cfg, &res_src, &triad_err);                               // | || [C.1.1] RUN_S3B ||
  const enum omnicode_vault_wire_status s4 = omni_vault_wire_edge_probe();                                           // | || [C.1.1] RUN_S4  ||
  const enum omnicode_vault_wire_status s_g =                                                                        // | || [C.1.1] RUN_MG  ||
      omni_vault_wire_t4_meet(s1, omni_vault_wire_t4_meet(s2, s4));                                                  // | || [C.1.1] RUN_MG2 ||
  const enum omnicode_vault_wire_cpi_signal macro_cpi = OMNI_CATCH_OR(                                               // | || [C.1.1] RUN_MC1 ||
      up_ok, omni_vault_wire_macro_from_ground(s_g), OMNI_VAULT_WIRE_CPI_TRIP);                                      // | || [C.1.1] RUN_MC2 ||
  const enum omnicode_vault_wire_status final_st = OMNI_CATCH_OR(                                                    // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_vault_wire_t4_meet(omni_vault_wire_cpi_to_si(macro_cpi), s3),                                      // | || [C.1.1] TWIN_M2 ||
      OMNI_VAULT_WIRE_HALT);                                                                                         // | || [C.1.1] TWIN_M3 ||
  uint16_t card_err = 0U;                                                                                            // | || [C.1.1] VAR_ER  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_vault_wire_t4_meet(final_st, OMNI_VAULT_WIRE_ROLLBACK);                                              // | || [C.1.1] NUL_RT  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_VAULT_WIRE_AWAIT)) {                                                                // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_VAULT_WIRE_CUMULATIVE_MASK;                                                           // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  if (!up_ok) {                                                                                                      // | || [C.1.1] ER_UP   ||
    card_err = (uint16_t)OMNI_VAULT_WIRE_ERR_WIRE_LOCK;                                                              // | || [C.1.1] ER_UPL  ||
  } else if (final_st == OMNI_VAULT_WIRE_PROCEED) {                                                                  // | || [C.1.1] ER_OK   ||
    card_err = 0U;                                                                                                   // | || [C.1.1] ER_OK0  ||
  } else if (triad_err != 0U) {                                                                                      // | || [C.1.1] ER_TD   ||
    card_err = triad_err;                                                                                            // | || [C.1.1] ER_TDV  ||
  } else if (final_st == OMNI_VAULT_WIRE_AWAIT) {                                                                    // | || [C.1.1] ER_AW   ||
    card_err = (uint16_t)OMNI_VAULT_WIRE_ERR_AWAIT_HOLD;                                                             // | || [C.1.1] ER_AWV  ||
  } else {                                                                                                           // | || [C.1.1] ER_EL   ||
    card_err = (uint16_t)OMNI_VAULT_WIRE_ERR_WIRE_LOCK;                                                              // | || [C.1.1] ER_ELV  ||
  }                                                                                                                  // | || [C.1.1] ER_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_VAULT_WIRE_INTERFACE_REV;                                                 // | || [C.1.1] ST_REV  ||
  out_card->last_err = card_err;                                                                                     // | || [C.1.1] ST_ERR  ||
  out_card->wire_cols = res_cfg.wire_cols;                                                                           // | || [C.1.1] ST_COL  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_VAULT_WIRE_UPSTREAM_SCRIPTURE_MASK;                                        // | || [C.1.1] ST_UPM  ||
  out_card->source = (uint8_t)res_src;                                                                               // | || [C.1.1] ST_SRC  ||
  out_card->commit_ok = commit_ok;                                                                                   // | || [C.1.1] ST_CMT  ||
  out_card->reserved_pad = 0U;                                                                                       // | || [C.1.1] ST_PAD  ||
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
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_flight_card_from(                       // | || [C.1.1] FN_FC1  ||
    const omnicode_vault_wire_cfg_t *cfg, omnicode_vault_wire_source_t caller_src,                                   // | || [C.1.1] FN_FC2  ||
    omnicode_vault_wire_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_FC3  ||
  return omni_vault_wire_flight_card_resolved_(                                                                      // | || [C.1.1] FCF_D0  ||
      cfg, caller_src, (omnicode_vault_wire_cfg_t *)OMNI_NULL,                                                       // | || [C.1.1] FCF_D1  ||
      (omnicode_vault_wire_source_t *)OMNI_NULL, out_card);                                                        // ==| || [C.1.1] FCF_D2  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Populate Leaf 5 20B Flight Card using default SRC_DATA provenance. */                                     // | || [C.1.1] DOC_FC2 ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_flight_card(                            // | || [C.1.1] FN_FCW1 ||
    const omnicode_vault_wire_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FCW2 ||
    omnicode_vault_wire_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_FCW3 ||
  return omni_vault_wire_flight_card_from(cfg, OMNI_VAULT_WIRE_SRC_DATA, out_card);                                // ==| || [C.1.1] FCW_RET ||
}                                                                                                                    // | || [C.1.1] END_FCW ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance & Null-Sink Dominance. */                     // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_execute_from(                           // | || [C.1.1] FN_EXF1 ||
    const omnicode_vault_wire_cfg_t *cfg, omnicode_vault_wire_source_t caller_src,                                   // | || [C.1.1] FN_EXF2 ||
    omnicode_vault_wire_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [C.1.1] FN_EXF3 ||
    omnicode_vault_wire_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_EXF4 ||
    omnicode_vault_wire_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_EXF5 ||
  omnicode_vault_wire_flight_card_t card;                                                                            // | || [C.1.1] EX_CRD  ||
  omnicode_vault_wire_cfg_t res_cfg = omni_vault_wire_default_cfg();                                                 // | || [C.1.1] EX_RCF  ||
  omnicode_vault_wire_source_t res_src = OMNI_VAULT_WIRE_SRC_FALLBACK;                                               // | || [C.1.1] EX_RSR  ||
  const enum omnicode_vault_wire_status card_st =                                                                    // | || [C.1.1] EX_BL1  ||
      omni_vault_wire_flight_card_resolved_(cfg, caller_src, &res_cfg, &res_src, &card);                             // | || [C.1.1] EX_BL2  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.final_t4 == (int8_t)OMNI_VAULT_WIRE_HALT);                                           // | || [C.1.1] EX_WHL  ||
    const enum omnicode_vault_wire_status final_st =                                                                 // | || [C.1.1] EX_NR1  ||
        omni_vault_wire_t4_meet(card_st, OMNI_VAULT_WIRE_ROLLBACK);                                                  // | || [C.1.1] EX_NR2  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_VAULT_WIRE_HALT, OMNI_VAULT_WIRE_ROLLBACK);                 // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    if (!was_halt) { card.last_err = (uint16_t)OMNI_VAULT_WIRE_ERR_CFG_CORRIDOR; }                                   // | || [C.1.1] EX_NER  ||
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
OMNI_NODISCARD static inline enum omnicode_vault_wire_status omni_vault_wire_execute(                                // | || [C.1.1] FN_EX1  ||
    const omnicode_vault_wire_cfg_t *cfg, omnicode_vault_wire_cfg_t *OMNI_RESTRICT out_cfg,                          // | || [C.1.1] FN_EX2  ||
    omnicode_vault_wire_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_EX3  ||
    omnicode_vault_wire_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                       // | || [C.1.1] FN_EX4  ||
  return omni_vault_wire_execute_from(cfg, OMNI_VAULT_WIRE_SRC_DATA, out_cfg, out_src, out_card);                  // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
OMNI_NODISCARD static inline bool omni_vault_wire_is_ready(void) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_RDY  ||
  const omnicode_vault_wire_cfg_t act_cfg = omni_vault_wire_default_cfg();                                           // | || [C.1.1] RDY_CF  ||
  omnicode_vault_wire_flight_card_t card;                                                                            // | || [C.1.1] RDY_CD  ||
  const enum omnicode_vault_wire_status st = omni_vault_wire_flight_card(&act_cfg, &card);                           // | || [C.1.1] RDY_G1  ||
  return (st >= OMNI_VAULT_WIRE_AWAIT) && (card.commit_ok != 0U)                                                     // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_VAULT_WIRE_CUMULATIVE_MASK);                                            // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 5 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 143-col stone wire, ROOM & V2 ok; frontier baton 0x3F )| || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback/config hold or narrow mode 0x0664 )    | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> bad width/col-121/ROOM/pipe 0x0661..63 )   | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> WIRE_LOCK off, void rev or scan/vault breach 0x065F..60 )  | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 5 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives vault.h hub & ASM TUs verifiable Floor 2G Leaf 5 identity & clean C++ extern closure.         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[vault.h, readers/tablet.h, fs/]                     | || [C.3.1] PC_BAT  ||
#define OMNI_VAULT_WIRE_HEADER_ID "omnicode.track0.bedrock.vault.tablet_wire.h"                                      // | || [C.3.1] SEAL_ID ||
#define OMNI_VAULT_WIRE_SEALED OMNI_U_CONST(1)                                                                     // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x3F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving every 143-col stone line, col-121 audit pillar,    : || [C.5] HUMAN     ||
// ||   :   ROOM number, pipe row & V2 seal checks out cleanly before passing frontier baton 0x3F upward to vault.h.    : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over O(1) scan/vault joint & Leaf 4 : || [C.5] ENGINE    ||
// ||   :   relay, exporting OMNI_VAULT_WIRE_HEADER_ID/SEALED and closing extern "C" cleanly ahead of vault/vault.h.    : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 143-col stone wire, ROOM & V2 ok, frontier baton 0x3F out.   : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback/config holds calmly (0x0664).          : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; bad width, col-121, ROOM or pipe row (0x0661..63).    : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; WIRE_LOCK off, void rev or scan/vault breach (0x065F..60).       : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Mark 3:17 (open:WEB) [C100.13[--000]]                                                    : || [C.5] 3RD_KEY   ||
// ||   :   "James the son of Zebedee; John, the brother of James, and he surnamed them Boanerges, Sons of Thunder;"    : || [C.5] THIRD_TXT ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_VAULT_TABLET_WIRE_H */
