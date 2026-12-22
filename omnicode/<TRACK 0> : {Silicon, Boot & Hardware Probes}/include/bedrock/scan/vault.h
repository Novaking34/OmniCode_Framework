// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2B Leaf 2 Scan Vault     | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, strict 143 collider, cursor & invariants.| || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 2 collider brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/scan/vault.h                       | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.scan.vault.h                                                             | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2B Leaf 2 (Strict 143-Col Vault Collider, TOML/Room & Tablet Cursor)     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | operational | floor2b_leaf2                                                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B | Floor 2B Leaf 2           | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Own Strict 143-Col Vault Collider, Quote-Aware TOML, ROOM Match, 5-Block Cursor & 20B Flight Card| || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2B Leaf 2)                | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | ASM-safe C99..C23 + C++11..23 Freestanding (#ifndef __ASSEMBLER__ over scan/parse.h) | || [M.5] PROFILE   ||
// || | @scale         O(N) zero-heap strict 143-col collider, 2-pass pipe split, 5-block cursor & 8B/20B Twin-Rail PODs| || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @format        c_header_leaf | freestanding_vault_collider | asm_safe                                           | || [EXT] FORMAT    ||
// || | @width_ladder  Strict 143-col Option A default (OMNI_SCAN_ALLOW_LEGACY_VAULT=0 gates 140/100-col fallback off)  | || [EXT] LADDER    ||
// || | @envelope      WX_HALT (shebang #!) | WALL/PILLAR BOUNDS (0xF9) | CONFIG VALVES (STRICT_143=1) | BATON=0x07     | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, scan/{types,parse}.h | out: scan/identity.h, scan/scan.h, readers, scan/vault.rs  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Guards C/C++ scan/parse.h include with !__ASSEMBLER__ so .S probes mount vault.h cleanly.     | || [M.6] INVAR 2   ||
// || |                3. Enforces strict 143-col default, atomic Validate-Before-Write sinks, ROOM X.Y & 5-block order.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 37:12                                                                                   : || [KJV 0] ANCHOR  ||
// ||   :   "Also he made thereunto a border of an handbreadth round about; and made a crown of gold for the border"    : || [Z:-1] ANCHOR+  ||
// ||   :   "thereof round about."                                                                                      : || [Z:-1] ANCHOR++ ||
// ||   : @scripture_web Proverbs 20:27                                                                                 : || [WEB +1] LIGHT  ||
// ||   :   "The spirit of man is Yahweh's lamp, searching all his innermost parts."                                    : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C10.186[+-++-]] (Exodus 37:12) | [C69.214[+0++0]] (Proverbs 20:27) dual-witness anchor        : || [Z:-1] COORDS   ||
// ||   : @principle     Vault borders and room coordinates must lock cleanly before reading a single inner data field  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:18c8cb9476eb7528638a4e89:d00ce18ca290c4fd225468f5083e07c2220972945189afcb      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks outer walls, middle pillars, room corners, and 5-block sheet order so every   : || [M.8] HUMAN     ||
// ||   :     Option A 143-col tablet stays honest and never overwrites caller memory when a malformed row appears.     : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2B Leaf 2 owning 14 collider/TOML/room/cursor helpers,   : || [M.8] ENGINE    ||
// ||   :     policy-clamped bedrock_config valves, 8B/20B Twin-Rail PODs & 0x07 baton ahead of Leaf 3 scan/identity.h. : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=25 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, Leaf 2 collider/cursor posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Vault Intake, Clamps & PODs       | [Z:+1] OPENING || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Guard | [O.2] Firewall | [O.3] Axioms | [O.4] Policy & PODs | [O.5..O.6] Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Leaf 2 Intake Map (class=c_header | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 (prelude.h + scan/{types,parse}.h only).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Once-Guard  : Hoverable @file doc + OMNICODE_TRACK0_BEDROCK_SCAN_VAULT_H guard.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] Downward DAG Firewall  : Pulls prelude.h & scan/types.h; guards scan/parse.h & extern "C".     | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, BLOCK 1..5, delimiters, mode bits, POD sizes & probe pins.     | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves, cursor & 8B/20B Twin-Rail POD cards.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience collider/cursor model + verified class=c_header gate.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2B Leaf 2 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across identity.h/scan.h/readers while giving clangd one doc anchor.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_SCAN_VAULT_H outside !__ASSEMBLER__ for GAS .S assembly parity.       | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2B Leaf 2 strict 143-col vault collider, TOML/room & cursor. */                       // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_VAULT_H                                                                         // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_VAULT_H                                                                       // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Prelude, Scan Types, Guarded Scan Parse & Extern-C Baton | Z=0 FIREWALL ]------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h & scan/types.h for ASM; mounts scan/parse.h & extern "C" under !__ASSEMBLER__.      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 2 -> Leaf 1 -> Leaf 0 -> Floor 0/2A) while keeping .S pure.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Preserves Leaf 2's ASM firewall around scan/parse.h so assembler probes inherit wall axioms only.   | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/scan/types.h"                                                                                      // | || [O.2] SCAN_TYPS ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#include "bedrock/scan/parse.h"                                                                                      // | || [O.2] SCAN_PRS  ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Vault Delimiter, Block/Room, Mode & Probe Axioms | Z=0 AXIOMS ]------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, BLOCK 1..5 ceiling, TOML/tablet delimiters, mode bits, POD sizes, probes & helpers.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic byte/offset literals in Block 3 and keeps Leaf 2 axioms immutable across dialects. | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe wall/block/mode/baton macros; O.3.2 mirrors axioms as enums & inline probes.    | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Delimiter, Block/Room Offset, Mode & Baton Pins ]--------------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2B Leaf 2 Scan Vault ABI interface revision pin (Rev 5). */                               // | || [O.3.1] DOC_REV ||
#define OMNI_SCAN_VAULT_INTERFACE_REV OMNI_U_CONST(5)                                                              // ==| || [PIN] REV=5     ||
/** @brief Minimum Universal 5-Block cursor index (1 = BLOCK 1). */                                                  // | || [O.3.1] DOC_BMN ||
#define OMNI_SCAN_VAULT_MIN_BLOCK OMNI_U_CONST(1)                                                                    // | || [PIN] BLK_MIN   ||
/** @brief Maximum Universal 5-Block cursor index (5 = BLOCK 5). */                                                  // | || [O.3.1] DOC_BMX ||
#define OMNI_SCAN_VAULT_MAX_BLOCK OMNI_U_CONST(5)                                                                  // ==| || [PIN] BLK_MAX   ||
/** @brief Byte thickness (2) of Option A & 140-col double || outer walls and central pillar. */                     // | || [O.3.1] DOC_WW2 ||
#define OMNI_SCAN_VAULT_WIDE_WALL_BYTES OMNI_U_CONST(2)                                                              // | || [PIN] WALL_2    ||
/** @brief Byte thickness (1) of legacy 100-col single | outer walls and central pillar. */                          // | || [O.3.1] DOC_LW1 ||
#define OMNI_SCAN_VAULT_LEGACY_WALL_BYTES OMNI_U_CONST(1)                                                            // | || [PIN] WALL_1    ||
/** @brief Minimum column count (3) for a valid +===+ border row (left + fill + right). */                           // | || [O.3.1] DOC_BDR ||
#define OMNI_SCAN_VAULT_MIN_BORDER_COLS OMNI_U_CONST(3)                                                              // | || [PIN] BDR_MIN3  ||
/** @brief Minimum byte length (2) for a quoted "..." or pipe-framed "|...|" slice. */                               // | || [O.3.1] DOC_Q2  ||
#define OMNI_SCAN_VAULT_MIN_ENCLOSED_LEN OMNI_U_CONST(2)                                                             // | || [PIN] ENC_MIN2  ||
/** @brief Prefix byte length (5) of "+---[" and "+ - [" room roof headers inside court slices. */                   // | || [O.3.1] DOC_RF5 ||
#define OMNI_SCAN_VAULT_ROOF_PFX_LEN OMNI_U_CONST(5)                                                                 // | || [PIN] ROOF_5    ||
/** @brief Minimum byte length (8) of a "BLOCK X:" marker ("BLOCK " + digit + ':'). */                               // | || [O.3.1] DOC_BL8 ||
#define OMNI_SCAN_VAULT_BLK_MIN_LEN OMNI_U_CONST(8)                                                                  // | || [PIN] BLK_LEN8  ||
/** @brief Byte offset (6) of the 1..5 digit inside trimmed "BLOCK X:". */                                           // | || [O.3.1] DOC_BD6 ||
#define OMNI_SCAN_VAULT_BLK_DIG_IDX OMNI_U_CONST(6)                                                                  // | || [PIN] BLK_DIG6  ||
/** @brief Byte offset (7) of the ':' delimiter inside trimmed "BLOCK X:". */                                        // | || [O.3.1] DOC_BC7 ||
#define OMNI_SCAN_VAULT_BLK_COL_IDX OMNI_U_CONST(7)                                                                  // | || [PIN] BLK_COL7  ||
/** @brief Minimum byte length (9) of a "ROOM M.N:" marker ("ROOM " + M + '.' + N + ':'). */                         // | || [O.3.1] DOC_RL9 ||
#define OMNI_SCAN_VAULT_RM_MIN_LEN OMNI_U_CONST(9)                                                                   // | || [PIN] RM_LEN9   ||
/** @brief Byte offset (5) of major room digit M inside trimmed "ROOM M.N:". */                                      // | || [O.3.1] DOC_RM5 ||
#define OMNI_SCAN_VAULT_RM_MAJ_IDX OMNI_U_CONST(5)                                                                   // | || [PIN] RM_MAJ5   ||
/** @brief Byte offset (6) of '.' separator inside trimmed "ROOM M.N:". */                                           // | || [O.3.1] DOC_RD6 ||
#define OMNI_SCAN_VAULT_RM_DOT_IDX OMNI_U_CONST(6)                                                                   // | || [PIN] RM_DOT6   ||
/** @brief Byte offset (7) of minor room digit N inside trimmed "ROOM M.N:". */                                      // | || [O.3.1] DOC_RN7 ||
#define OMNI_SCAN_VAULT_RM_MIN_IDX OMNI_U_CONST(7)                                                                   // | || [PIN] RM_MIN7   ||
/** @brief Byte offset (8) of ':' delimiter inside trimmed "ROOM M.N:". */                                           // | || [O.3.1] DOC_RC8 ||
#define OMNI_SCAN_VAULT_RM_COL_IDX OMNI_U_CONST(8)                                                                   // | || [PIN] RM_COL8   ||
/** @brief Structural ASCII delimiter pin for vertical wall / pipe separator ('|' = 0x7C). */                        // | || [O.3.1] DOC_BAR ||
#define OMNI_SCAN_VAULT_OUTER_WALL_CH '|'                                                                            // | || [PIN] CH_PIPE   ||
/** @brief Structural ASCII delimiter pin for vault border corner ('+' = 0x2B). */                                   // | || [O.3.1] DOC_PLS ||
#define OMNI_SCAN_VAULT_BORDER_CORNER_CH '+'                                                                         // | || [PIN] CH_PLUS   ||
/** @brief Structural ASCII delimiter pin for solid vault border bar ('=' = 0x3D). */                                // | || [O.3.1] DOC_EQ  ||
#define OMNI_SCAN_VAULT_BORDER_FILL_CH '='                                                                           // | || [PIN] CH_EQ     ||
/** @brief Structural ASCII delimiter pin for TOML double-quote literal ('"' = 0x22). */                             // | || [O.3.1] DOC_QT  ||
#define OMNI_SCAN_VAULT_QUOTE_CH '"'                                                                                 // | || [PIN] CH_QUOTE  ||
/** @brief Structural ASCII delimiter pin for TOML escape backslash ('\\' = 0x5C). */                                // | || [O.3.1] DOC_ESC ||
#define OMNI_SCAN_VAULT_ESCAPE_CH '\\'                                                                               // | || [PIN] CH_BSLASH ||
/** @brief Structural ASCII delimiter pin for unquoted TOML comment ('#' = 0x23). */                                 // | || [O.3.1] DOC_HSH ||
#define OMNI_SCAN_VAULT_COMMENT_CH '#'                                                                               // | || [PIN] CH_HASH   ||
/** @brief Structural ASCII delimiter pin for gutter tag left bracket ('[' = 0x5B). */                               // | || [O.3.1] DOC_LBK ||
#define OMNI_SCAN_VAULT_LBRACK_CH '['                                                                                // | || [PIN] CH_LBRK   ||
/** @brief Structural ASCII delimiter pin for gutter tag right bracket (']' = 0x5D). */                              // | || [O.3.1] DOC_RBK ||
#define OMNI_SCAN_VAULT_RBRACK_CH ']'                                                                                // | || [PIN] CH_RBRK   ||
/** @brief Structural ASCII delimiter pin for ROOM major.minor dot ('.' = 0x2E). */                                  // | || [O.3.1] DOC_DOT ||
#define OMNI_SCAN_VAULT_DOT_CH '.'                                                                                   // | || [PIN] CH_DOT    ||
/** @brief Structural ASCII delimiter pin for BLOCK/ROOM trailing colon (':' = 0x3A). */                             // | || [O.3.1] DOC_COL ||
#define OMNI_SCAN_VAULT_COLON_CH ':'                                                                                 // | || [PIN] CH_COLON  ||
/** @brief Structural ASCII delimiter pin for TOML inline array comma (',' = 0x2C). */                               // | || [O.3.1] DOC_CMA ||
#define OMNI_SCAN_VAULT_COMMA_CH ','                                                                                 // | || [PIN] CH_COMMA  ||
/** @brief Minimum byte length (5) for a TOML [[array_of_tables]] header ("[[x]]"). */                               // | || [O.3.1] DOC_AT5 ||
#define OMNI_SCAN_VAULT_ARR_TBL_MIN_LEN OMNI_U_CONST(5)                                                              // | || [PIN] ARR_MIN5  ||
/** @brief Byte thickness (2) of double-bracket "[[" / "]]" TOML array-of-tables framing. */                         // | || [O.3.1] DOC_DB2 ||
#define OMNI_SCAN_VAULT_DBL_BRK_LEN OMNI_U_CONST(2)                                                                  // | || [PIN] DBL_BRK2  ||
/** @brief Byte length (3) of TOML multiline basic-string delimiter ("\"\"\""). */                                   // | || [O.3.1] DOC_TQ3 ||
#define OMNI_SCAN_VAULT_TRIPLE_Q_LEN OMNI_U_CONST(3)                                                                 // | || [PIN] TRPQ_3    ||
/** @brief Leaf 2 mode bit 0 (0x01): quote-aware TOML stripping & unquoting enabled. */                              // | || [O.3.1] DOC_M0  ||
#define OMNI_SCAN_VAULT_MODE_TOML_UNQUOTE OMNI_U_CONST(0x01)                                                         // | || [PIN] MODE_TOML ||
/** @brief Leaf 2 mode bit 1 (0x02): strict 143/140/100 wall & pillar collision enabled. */                          // | || [O.3.1] DOC_M1  ||
#define OMNI_SCAN_VAULT_MODE_BORDER_COLLIDE OMNI_U_CONST(0x02)                                                       // | || [PIN] MODE_BDR  ||
/** @brief Leaf 2 mode bit 2 (0x04): room matching, pipe split & 5-block cursor enabled. */                          // | || [O.3.1] DOC_M2  ||
#define OMNI_SCAN_VAULT_MODE_ROOM_CURSOR OMNI_U_CONST(0x04)                                                          // | || [PIN] MODE_CUR  ||
/** @brief Leaf 2 mode bit 3 (0x08): mandatory W^X shebang #! & BLOCK 1 passivity lock. */                           // | || [O.3.1] DOC_M3  ||
#define OMNI_SCAN_VAULT_MODE_WX_LOCK OMNI_U_CONST(0x08)                                                            // ==| || [PIN] MODE_WX   ||
/** @brief Full 4-bit Leaf 2 mode ceiling (0x0F = TOML | BORDER | CURSOR | WX_LOCK). */                              // | || [O.3.1] DOC_MAL ||
#define OMNI_SCAN_VAULT_MODE_ALL OMNI_U_CONST(0x0F)                                                                // ==| || [PIN] MODE_0X0F ||
/** @brief Fail-closed void poison sentinel (0xFF) forcing immediate NULL:HALT (-2). */                              // | || [O.3.1] DOC_VD  ||
#define OMNI_SCAN_VAULT_VOID_U8 OMNI_U_CONST(0xFF)                                                                   // | || [PIN] VOID_0XFF ||
/** @brief Byte size of stack-only 8B Leaf 2 policy card POD (omnicode_scan_vault_cfg_t). */                         // | || [O.3.1] DOC_C8  ||
#define OMNI_SCAN_VAULT_CFG_BYTES OMNI_U_CONST(8)                                                                    // | || [PIN] CFG_8B    ||
/** @brief Byte size of stack-only 20B Leaf 2 Flight Card POD (flight_card_t). */                                    // | || [O.3.1] DOC_F20 ||
#define OMNI_SCAN_VAULT_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                           // | || [PIN] FC_20B    ||
/** @brief Floor 2B Leaf 2 baton bit (0x04) matching scan/scan.h OMNI_SCAN_BIT_VAULT. */                             // | || [O.3.1] DOC_LB  ||
#define OMNI_SCAN_VAULT_LEAF_BIT OMNI_U_CONST(0x04)                                                                  // | || [PIN] BIT_0X04  ||
/** @brief Canonical Floor 2B Leaf 2 baton bit alias (0x04 = vault collider & cursor). */                            // | || [O.3.1] DOC_BB  ||
#define OMNI_SCAN_VAULT_BATON_BIT OMNI_SCAN_VAULT_LEAF_BIT                                                           // | || [PIN] BATON_04  ||
/** @brief Verified upstream Leaf 0..1 cumulative baton mask (0x03 = types | parse). */                              // | || [O.3.1] DOC_UP  ||
#define OMNI_SCAN_VAULT_UPSTREAM_PARSE_MASK OMNI_U_CONST(0x03)                                                       // | || [PIN] UP_0X03   ||
/** @brief Cumulative Floor 2B Leaf 0..2 baton mask (0x07 = types | parse | vault). */                               // | || [O.3.1] DOC_CM  ||
#define OMNI_SCAN_VAULT_CUMULATIVE_MASK OMNI_U_CONST(0x07)                                                         // ==| || [PIN] CUM_0X07  ||
/** @brief Alias of cumulative Floor 2B Leaf 0..2 baton mask (0x07) for downstream identity.h. */                    // | || [O.3.1] DOC_BT  ||
#define OMNI_SCAN_VAULT_BATON_MASK OMNI_SCAN_VAULT_CUMULATIVE_MASK                                                   // | || [PIN] BTN_0X07  ||
/** @brief Count of preserved legacy public inline collider/TOML/room/cursor helpers (14). */                        // | || [O.3.1] DOC_HC  ||
#define OMNI_SCAN_VAULT_HELPER_COUNT OMNI_U_CONST(14)                                                                // | || [PIN] HLPR_14   ||
// || | ---[ O.3.2: Hoverable Axiom Enum Mirror, Poison Probes & Inline Axiom Predicates (!__ASSEMBLER__) ]-----------  | || [O.3.2] PROBES  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirror of immutable Floor 2B Leaf 2 Scan Vault O.3.1 axioms. */                            // | || [O.3.2] DOC_AX  ||
enum omnicode_scan_vault_axiom {                                                                                     // | || [O.3.2] AX_ENUM ||
  OMNI_SCAN_VAULT_AXIOM_REV = 5,         /**< ABI interface revision pin (Rev 5). */                                 // | || [O.3.2] AX_REV  ||
  OMNI_SCAN_VAULT_AXIOM_MIN_BLOCK = 1,   /**< Minimum Universal 5-Block cursor index (1). */                         // | || [O.3.2] AX_BMN  ||
  OMNI_SCAN_VAULT_AXIOM_MAX_BLOCK = 5,   /**< Maximum Universal 5-Block cursor index (5). */                         // | || [O.3.2] AX_BMX  ||
  OMNI_SCAN_VAULT_AXIOM_MODE_ALL = 15,   /**< Full 4-bit Leaf 2 mode ceiling (0x0F). */                              // | || [O.3.2] AX_MAL  ||
  OMNI_SCAN_VAULT_AXIOM_CFG_BYTES = 8,   /**< Stack-only policy card POD byte size (8 B). */                         // | || [O.3.2] AX_CF8  ||
  OMNI_SCAN_VAULT_AXIOM_FC_BYTES = 20,   /**< Stack-only Flight Card POD byte size (20 B). */                        // | || [O.3.2] AX_FC20 ||
  OMNI_SCAN_VAULT_AXIOM_BATON_BIT = 4,   /**< Floor 2B Leaf 2 baton bit (0x04). */                                   // | || [O.3.2] AX_BT04 ||
  OMNI_SCAN_VAULT_AXIOM_CUM_MASK = 7     /**< Cumulative Floor 2B Leaf 0..2 mask (0x07). */                          // | || [O.3.2] AX_CM07 ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief Stale ABI revision poison probe (99 != 5 -> -1:ROLLBACK). */                                              // | || [O.3.2] DOC_PRV ||
#define OMNI_SCAN_VAULT_POISON_REV ((uint32_t)OMNI_U_CONST(99))                                                      // | || [PIN] PSN_REV   ||
/** @brief Disarmed WX_LOCK probe mask (0x07: missing bit 3 -> -2:HALT). */                                          // | || [O.3.2] DOC_PWX ||
#define OMNI_SCAN_VAULT_POISON_NO_WX_MASK ((uint8_t)OMNI_U_CONST(0x07))                                              // | || [PIN] PSN_NOWX  ||
/** @brief Out-of-corridor high-bit probe mask (0x1F > 0x0F -> -1:ROLLBACK). */                                      // | || [O.3.2] DOC_PHM ||
#define OMNI_SCAN_VAULT_POISON_HIGH_MASK ((uint8_t)OMNI_U_CONST(0x1F))                                               // | || [PIN] PSN_HIGH  ||
/** @brief Out-of-range boolean probe value (2 > 1 -> -1:ROLLBACK). */                                               // | || [O.3.2] DOC_PB2 ||
#define OMNI_SCAN_VAULT_POISON_BOOL2 ((uint8_t)OMNI_U_CONST(2))                                                      // | || [PIN] PSN_BOOL2 ||
/** @brief Invalid max_block_pin probe value (4 != 5 -> -1:ROLLBACK). */                                             // | || [O.3.2] DOC_PB4 ||
#define OMNI_SCAN_VAULT_POISON_BLOCK4 ((uint8_t)OMNI_U_CONST(4))                                                     // | || [PIN] PSN_BLK4  ||
/** @brief Narrowed valid mode mask (0x0B: TOML|BORDER|WX_LOCK without CURSOR -> 0:AWAIT). */                        // | || [O.3.2] DOC_NMD ||
#define OMNI_SCAN_VAULT_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                  // | || [PIN] NRW_MODE  ||
/** @brief Canary revision stamp (0x5A) verifying rejected resolve_cfg leaves outputs intact. */                     // | || [O.3.2] DOC_CNY ||
#define OMNI_SCAN_VAULT_PROBE_CANARY_REV ((uint32_t)OMNI_U_CONST(0x5A))                                              // | || [PIN] CANARY5A  ||
/** @brief Canary digit stamp (0x55) verifying failed room/block parsers leave sinks intact. */                      // | || [O.3.2] DOC_C55 ||
#define OMNI_SCAN_VAULT_PROBE_CANARY_U8 ((uint8_t)OMNI_U_CONST(0x55))                                                // | || [PIN] CANARY55  ||
/** @brief Verify candidate mode mask sits within [0x08..0x0F] with bit 3 WX_LOCK armed. */                          // | || [O.3.2] DOC_MVL ||
OMNI_NODISCARD static inline bool omni_scan_vault_mode_mask_valid(uint8_t mode_mask) OMNI_NOEXCEPT {                 // | || [O.3.2] FN_MVL  ||
  const uint8_t low4 = (uint8_t)(mode_mask & OMNI_BITS_MASK_U8(4U));                                                 // | || [O.3.2] MVL_L4  ||
  return (low4 == mode_mask) && ((mode_mask & (uint8_t)OMNI_SCAN_VAULT_MODE_WX_LOCK) != 0U);                         // | || [O.3.2] MVL_RET ||
}                                                                                                                    // | || [O.3.2] END_MVL ||
/** @brief Verify strict_143 and allow_legacy_vault are boolean [0..1] and not both 1. */                            // | || [O.3.2] DOC_PCO ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.3.2] RET_PCO ||
omni_scan_vault_policy_coherent(uint8_t strict_143, uint8_t allow_legacy) OMNI_NOEXCEPT {                            // | || [O.3.2] FN_PCO  ||
  return (strict_143 <= 1U) && (allow_legacy <= 1U)                                                                  // | || [O.3.2] PCO_R1  ||
      && !((strict_143 == 1U) && (allow_legacy == 1U));                                                              // | || [O.3.2] PCO_R2  ||
}                                                                                                                    // | || [O.3.2] END_PCO ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Vault Policy Clamps, Cursor & 8B/20B Twin-Rail PODs | Z=0 FALLBACK ]----------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 valves, and defines cursor + 8B/20B Twin-Rail Vault PODs.     | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps strict-143 & legacy vault policy tunable inside O.3 rails with 100% preserved cursor ABI.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 3 valves & mutex; O.4.3 defines cursor & Twin-Rail POD cards.     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 2 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_SCAN_VAULT_HAS_GEN_CONFIG 1                                                                             // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_SCAN_VAULT_HAS_GEN_CONFIG                                                                               // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_SCAN_VAULT_HAS_GEN_CONFIG 0                                                                             // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2B Leaf 2 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_SCAN_VAULT_HAS_GEN_CONFIG                                                   // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_SCAN_VAULT_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                        // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_SCAN_VAULT_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_SCAN_VAULT_DEF_MODE_MASK) || defined(OMNI_SCAN_VAULT_STRICT_143)                                  // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or STRICT_143 override was set. */                       // | || [O.4.1] DOC_IN2 ||
#define OMNI_SCAN_VAULT_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_SCAN_ALLOW_LEGACY_VAULT)                                                                          // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D OMNI_SCAN_ALLOW_LEGACY_VAULT override was set. */                      // | || [O.4.1] DOC_IN3 ||
#define OMNI_SCAN_VAULT_CFG_INJECTED 1                                                                               // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Compile-time provenance: 0 when pure Block 2 O.4.2 scan vault fallback defaults apply. */                 // | || [O.4.1] DOC_IN0 ||
#define OMNI_SCAN_VAULT_CFG_INJECTED 0                                                                               // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Scan Vault Policy Valves & Immutable O.3 Axiom Clamps ]-------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_SCAN_VAULT_DEF_MODE_MASK                                                                                // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 2 mode mask (default 0x0F; bit 3 WX_LOCK mandatory). */                          // | || [O.4.2] DOC_MOD ||
#define OMNI_SCAN_VAULT_DEF_MODE_MASK OMNI_SCAN_VAULT_MODE_ALL                                                       // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_SCAN_VAULT_DEF_MODE_MASK */                                                                           // | || [O.4.2] END_MOD ||
#ifndef OMNI_SCAN_VAULT_STRICT_143                                                                                   // | || [O.4.2] IF_S143 ||
/** @brief Default 1: enforce strict Option A 143-col vault geometry across all Track 0 tablets. */                  // | || [O.4.2] DOC_S43 ||
#define OMNI_SCAN_VAULT_STRICT_143 1                                                                                 // | || [DFLT] STR143=1 ||
#endif /* OMNI_SCAN_VAULT_STRICT_143 */                                                                              // | || [O.4.2] END_S43 ||
#ifndef OMNI_SCAN_ALLOW_LEGACY_VAULT                                                                                 // | || [O.4.2] IF_LEG  ||
/** @brief Default 0: gate transitional 140-col and legacy 100-col vault widths off cleanly. */                      // | || [O.4.2] DOC_LEG ||
#define OMNI_SCAN_ALLOW_LEGACY_VAULT 0                                                                               // | || [DFLT] LEGACY=0 ||
#endif /* OMNI_SCAN_ALLOW_LEGACY_VAULT */                                                                            // | || [O.4.2] END_LEG ||
#if (((OMNI_SCAN_VAULT_DEF_MODE_MASK) & OMNI_SCAN_VAULT_MODE_WX_LOCK) == OMNI_U_CONST(0))                            // | || [O.4.2] CLM_WX  ||
#error "O.4 OMNI_SCAN_VAULT_DEF_MODE_MASK must keep bit 3 (0x08 WX_LOCK) armed"                                      // | || [O.4.2] ERR_WX  ||
#endif                                                                                                               // | || [O.4.2] END_CWX ||
#if ((OMNI_SCAN_VAULT_DEF_MODE_MASK) > OMNI_SCAN_VAULT_MODE_ALL)                                                     // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_SCAN_VAULT_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                         // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_SCAN_VAULT_STRICT_143) < 0) || ((OMNI_SCAN_VAULT_STRICT_143) > 1)                                         // | || [O.4.2] CLM_S43 ||
#error "O.4 OMNI_SCAN_VAULT_STRICT_143 must stay inside boolean corridor [0..1]"                                     // | || [O.4.2] ERR_S43 ||
#endif                                                                                                               // | || [O.4.2] END_CS4 ||
#if ((OMNI_SCAN_ALLOW_LEGACY_VAULT) < 0) || ((OMNI_SCAN_ALLOW_LEGACY_VAULT) > 1)                                     // | || [O.4.2] CLM_LEG ||
#error "O.4 OMNI_SCAN_ALLOW_LEGACY_VAULT must stay inside boolean corridor [0..1]"                                   // | || [O.4.2] ERR_LEG ||
#endif                                                                                                               // | || [O.4.2] END_CLG ||
#if ((OMNI_SCAN_VAULT_STRICT_143) == 1) && ((OMNI_SCAN_ALLOW_LEGACY_VAULT) == 1)                                     // | || [O.4.2] CLM_MTX ||
#error "O.4 STRICT_143=1 and ALLOW_LEGACY_VAULT=1 are mutually exclusive"                                            // | || [O.4.2] ERR_MTX ||
#endif                                                                                                               // | || [O.4.2] END_MTX ||
// || | ---[ O.4.3: Streaming Cursor & 8B/20B Twin-Rail Scan Vault PODs (!__ASSEMBLER__) ]----------------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Streaming zero-heap cursor tracking BLOCK 1..5 order, BLOCK 1 W^X seal, & ROOM X.Y. */                    // | || [O.4.3] DOC_CUR ||
struct omnicode_tablet_vault_cursor {                                                                                // | || [O.4.3] ST_CUR  ||
  uint8_t next_block; /**< Next expected monotonic BLOCK index (1..5; >5 once sealed). */                            // | || [POD] CUR_NB    ||
  uint8_t cur_block;  /**< Active BLOCK index (0..5). */                                                             // | || [POD] CUR_CB    ||
  uint8_t rmaj;       /**< Active ROOM major index. */                                                               // | || [POD] CUR_RMJ   ||
  uint8_t rmin;       /**< Active ROOM minor index. */                                                               // | || [POD] CUR_RMN   ||
  bool wx_safe;       /**< True once BLOCK 1 confirms passive wx_safe / pure_data. */                                // | || [POD] CUR_WX    ||
};                                                                                                                   // | || [O.4.3] ST_CURE ||
typedef struct omnicode_tablet_vault_cursor omnicode_tablet_vault_cursor_t;                                          // | || [O.4.3] TD_CUR  ||
/** @brief 2-bit provenance mask distinguishing fallback (0), config (1), data (2) & both (3). */                    // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_scan_vault_source OMNI_ENUM_U32 {                                                              // | || [O.4.3] SRC_ENM ||
  OMNI_SCAN_VAULT_SRC_FALLBACK = 0,    /**< Block 2 O.4.2 fallback defaults (0:AWAIT baseline). */                   // | || [O.4.3] SRC_FLB ||
  OMNI_SCAN_VAULT_SRC_CONFIG = 1,      /**< Bit 0: compile-time or config-layer override active. */                  // | || [O.4.3] SRC_CFG ||
  OMNI_SCAN_VAULT_SRC_DATA = 2,        /**< Bit 1: explicit caller/data policy card verified. */                     // | || [O.4.3] SRC_DAT ||
  OMNI_SCAN_VAULT_SRC_CONFIG_DATA = 3  /**< Bits 0|1: combined config + data (0:AWAIT). */                           // | || [O.4.3] SRC_CDT ||
} omnicode_scan_vault_source_t;                                                                                      // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 2 Scan Vault resolution & gates (+1/0/-1/-2). */                   // | || [O.4.3] DOC_T4  ||
typedef enum omnicode_scan_vault_status {                                                                            // | || [O.4.3] ST_ENUM ||
  OMNI_SCAN_VAULT_PROCEED = 1,   /**< Nominal +1:PROCEED: 0x0F strict-143 vault policy & row OK. */                  // | || [+1] PROCEED    ||
  OMNI_SCAN_VAULT_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, narrow/legacy or border. */                        // | || [0] AWAIT       ||
  OMNI_SCAN_VAULT_ROLLBACK = -1, /**< Reject -1:ROLLBACK: policy conflict, bad bounds, or NULL. */                   // | || [-1] ROLLBACK   ||
  OMNI_SCAN_VAULT_HALT = -2      /**< Fail-closed NULL:HALT (-2): WX_LOCK off, void, or #! W^X. */                   // | || [NULL] HALT     ||
} omnicode_scan_vault_status_t;                                                                                      // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_scan_vault_cpi_signal {                                                                        // | || [O.4.3] CPI_ENM ||
  OMNI_SCAN_VAULT_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed Leaf 1 ground & vault collider OK. */                  // | || [+1] CPI_CLEAR  ||
  OMNI_SCAN_VAULT_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected or legacy mode. */                        // | || [0] CPI_CATCH   ||
  OMNI_SCAN_VAULT_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on wall or policy drift. */                 // | || [-1] CPI_THROW  ||
  OMNI_SCAN_VAULT_CPI_TRIP = -2   /**< NULL:TRIP (-2): Mandatory breaker on void, WX off, or #!. */                  // | || [NULL] CPI_TRIP ||
} omnicode_scan_vault_cpi_signal_t;                                                                                  // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Leaf 2 Scan Vault policy card (4B align, 0 pad, #[repr(C)] ABI). */                     // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_scan_vault_cfg {                                                                             // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;       /**< Interface rev matching OMNI_SCAN_VAULT_INTERFACE_REV (0..3). */                   // | || [POD] VERSION   ||
  uint8_t mode_mask;          /**< Active Leaf 2 mode mask in [0x08..0x0F] (byte 4). */                              // | || [POD] MODE_MSK  ||
  uint8_t strict_143;         /**< Enforce strict Option A 143-col width [0..1] (byte 5). */                         // | || [POD] STRICT143 ||
  uint8_t allow_legacy_vault; /**< Permit quarantined 140/100-col fallback [0..1] (byte 6). */                       // | || [POD] LEGACY    ||
  uint8_t max_block_pin;      /**< Pinned Universal 5-Block ceiling == 5 (byte 7). */                                // | || [POD] MAX_BLK5  ||
} omnicode_scan_vault_cfg_t;                                                                                       // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 2 vault pins, T4 & 0x07 cumulative mask. */                  // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_scan_vault_flight_card {                                                                     // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;     /**< Interface rev matching OMNI_SCAN_VAULT_INTERFACE_REV (0..3). */                   // | || [FC] INTF_REV   ||
  uint8_t vault_cols;         /**< Pinned Option A vault column width == 143 (byte 4). */                            // | || [FC] VCOLS_143  ||
  uint8_t pillar_idx;         /**< Pinned Option A central pillar index == 122 (byte 5). */                          // | || [FC] PIL_122    ||
  uint8_t mode_mask;          /**< Resolved Leaf 2 mode mask in [0x08..0x0F] (byte 6). */                            // | || [FC] MODE_MSK   ||
  uint8_t strict_143;         /**< Resolved strict-143 policy switch [0..1] (byte 7). */                             // | || [FC] STRICT143  ||
  uint8_t allow_legacy_vault; /**< Resolved legacy 140/100 switch [0..1] (byte 8). */                                // | || [FC] LEGACY     ||
  uint8_t upstream_mask;      /**< Verified upstream Leaf 0..1 parse baton == 0x03 (byte 9). */                      // | || [FC] UP_MASK    ||
  uint8_t source;             /**< Provenance omnicode_scan_vault_source_t (0..3, byte 10). */                       // | || [FC] SOURCE     ||
  uint8_t commit_ok;          /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                      // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;         /**< Block 4 A.1 static/wall/policy caliber verdict (byte 12). */                      // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;       /**< Block 4 A.2 fault-inversion & sink-guard verdict (byte 13). */                    // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;          /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                   // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;         /**< Block 4 A.4 collider/room/cursor/W^X edge emergence (byte 15). */                 // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;           /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                    // | || [FC] MACRO_CPI  ||
  int8_t micro_si;            /**< Micro -SI local control posture (+1/0/-1/-2, byte 17). */                         // | || [FC] MICRO_SI   ||
  int8_t final_t4;            /**< Twin-Rail meet verdict (+1/0/-1/-2, byte 18). */                                  // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;         /**< Cumulative Leaf 0..2 baton (0x07 on ok, else 0, byte 19). */                      // | || [FC] BATON_07   ||
} omnicode_scan_vault_flight_card_t;                                                                               // ==| || [FC] END_FC     ||
/** @brief Internal short alias for Rev 5 axiom inside single-line default POD initializer. */                       // | || [O.4.3] DOC_SR1 ||
#define OMNI_SV_R OMNI_SCAN_VAULT_AXIOM_REV                                                                          // | || [O.4.3] SH_REV  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_VAULT_DEF_MODE_MASK. */                                    // | || [O.4.3] DOC_SR2 ||
#define OMNI_SV_M ((uint8_t)OMNI_SCAN_VAULT_DEF_MODE_MASK)                                                           // | || [O.4.3] SH_MOD  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_VAULT_STRICT_143. */                                       // | || [O.4.3] DOC_SR3 ||
#define OMNI_SV_S ((uint8_t)OMNI_SCAN_VAULT_STRICT_143)                                                              // | || [O.4.3] SH_STR  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_ALLOW_LEGACY_VAULT. */                                     // | || [O.4.3] DOC_SR4 ||
#define OMNI_SV_L ((uint8_t)OMNI_SCAN_ALLOW_LEGACY_VAULT)                                                            // | || [O.4.3] SH_LEG  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_VAULT_MAX_BLOCK (5). */                                    // | || [O.4.3] DOC_SR5 ||
#define OMNI_SV_B ((uint8_t)OMNI_SCAN_VAULT_MAX_BLOCK)                                                               // | || [O.4.3] SH_BLK  ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 scan vault policy valves. */                     // | || [O.4.3] DOC_DCF ||
#define OMNI_SCAN_VAULT_DEFAULT_CFG {OMNI_SV_R, OMNI_SV_M, OMNI_SV_S, OMNI_SV_L, OMNI_SV_B}                          // | || [O.4.3] DFLT_CF ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_VAULT_MODE_ALL (0x0F). */                                  // | || [O.4.3] DOC_SR6 ||
#define OMNI_SV_MA ((uint8_t)OMNI_SCAN_VAULT_MODE_ALL)                                                               // | || [O.4.3] SH_MALL ||
/** @brief Pure baseline survival fallback card (strict 143-col, legacy off, 0x0F mode). */                          // | || [O.4.3] DOC_FCF ||
#define OMNI_SCAN_VAULT_FALLBACK_CFG {OMNI_SV_R, OMNI_SV_MA, 1U, 0U, OMNI_SV_B}                                      // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -+ || [Z:-1] O.5 MODEL||
// ||   : For Everyday Builders: Locks strict 143-col box rules, quote-aware TOML cleaners, and 5-block cursor rails    : || [O.5] HUMAN     ||
// ||   :   before reading a single inner data field, refusing legacy/strict conflicts or shebang traps immediately.    : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Discovers optional bedrock_config.gen.h, enforces compile-time mutual   : || [O.5] ENGINE    ||
// ||   :   exclusion between STRICT_143 and ALLOW_LEGACY_VAULT, and pins 8B/20B Twin-Rail PODs atop scan/parse.h.      : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [Z:-1] O.6 GATE ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE1  ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE2  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE3  ||
// ||   : Rev 5 axioms, clamped strict-143 valves, cursor & 8B/20B PODs settled cleanly; yielding across OPENING->BODY. : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 14 Collider, Cursor & Vault Policy Cogs   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] TOML & Colliders (7) | [B.2] Room & Cursor (7) | [B.3] Policy | [B.4] Contract  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 2B Leaf 2 TOML, strict 143 collider, 5-block cursor & policy engine.   | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   TOML & Colliders (7) : Quote-aware strip/unquote, border/wide/row colliders & 2-pass pipes.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Room & Cursor (7)    : Gutter tag, BLOCK/ROOM parsers, match law & monotonic 5-block cursor. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Twin-Rail Policy     : T4 meet, validate_cfg, atomic resolve_cfg & policy-aware eval_row.    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract  : Everyday/Systems rationale & @body_contract yielding across BODY->QA. | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Quote-Aware TOML, Vault Wall Colliders & Atomic 2-Pass Pipe Splitter (7) | Z=0 COLLIDERS ]----+ || [B.1] COLLIDERS ||
// || | DOC: WHAT - Implements 7 preserved TOML & vault-wall collider helpers with Validate-Before-Write sink safety.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures malformed borders, #! shebangs, or wrong pipe counts never partially overwrite caller memory| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Dogfoods Leaf 0 omni_slice_sub & Leaf 1 slice trimming across strict 143 & optional 140/100 rows.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Quote-Aware TOML Comment Stripper & Atomic Unquote Helper (2) ]------------------------------------ | || [B.1.1] TOML    ||
/** @brief Strip trailing unquoted '#' TOML comment while respecting escaped string literals. */                     // | || [B.1.1] DOC_STC ||
OMNI_NODISCARD static inline omni_slice_t omni_strip_toml_comment(omni_slice_t s) OMNI_NOEXCEPT {                    // | || [B.1.1] FN_STC  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] STC_I   ||
  bool in_q = false;                                                                                                 // | || [B.1.1] STC_INQ ||
  bool esc = false;                                                                                                  // | || [B.1.1] STC_ESC ||
  if (s.ptr == OMNI_NULL) {                                                                                          // | || [B.1.1] STC_NUL ||
    s.len = 0U;                                                                                                      // | || [B.1.1] STC_ZRO ||
    return s;                                                                                                        // | || [B.1.1] STC_RN  ||
  }                                                                                                                  // | || [B.1.1] STC_E1  ||
  for (i = 0U; i < s.len; ++i) {                                                                                     // | || [B.1.1] STC_LP  ||
    const char ch = s.ptr[i];                                                                                        // | || [B.1.1] STC_CH  ||
    if (esc) {                                                                                                       // | || [B.1.1] STC_EIF ||
      esc = false;                                                                                                   // | || [B.1.1] STC_EC0 ||
      continue;                                                                                                      // | || [B.1.1] STC_ECN ||
    }                                                                                                                // | || [B.1.1] STC_E2  ||
    if ((ch == OMNI_SCAN_VAULT_ESCAPE_CH) && in_q) {                                                                 // | || [B.1.1] STC_BSL ||
      esc = true;                                                                                                    // | || [B.1.1] STC_SE  ||
      continue;                                                                                                      // | || [B.1.1] STC_BCN ||
    }                                                                                                                // | || [B.1.1] STC_E3  ||
    if (ch == OMNI_SCAN_VAULT_QUOTE_CH) {                                                                            // | || [B.1.1] STC_Q   ||
      in_q = !in_q;                                                                                                  // | || [B.1.1] STC_TOG ||
      continue;                                                                                                      // | || [B.1.1] STC_QCN ||
    }                                                                                                                // | || [B.1.1] STC_E4  ||
    if ((ch == OMNI_SCAN_VAULT_COMMENT_CH) && !in_q) {                                                               // | || [B.1.1] STC_HSH ||
      return omni_slice_trim(omni_slice_sub(s, 0U, i));                                                              // | || [B.1.1] STC_CUT ||
    }                                                                                                                // | || [B.1.1] STC_E5  ||
  }                                                                                                                  // | || [B.1.1] STC_ELP ||
  return omni_slice_trim(s);                                                                                         // | || [B.1.1] STC_RET ||
}                                                                                                                    // | || [B.1.1] END_STC ||
/** @brief Atomically unquote surrounding "..." TOML delimiters without mutating *out on failure. */                 // | || [B.1.1] DOC_UNQ ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.1] RET_UNQ ||
omni_unquote_toml(omni_slice_t v, omni_slice_t *out) OMNI_NOEXCEPT {                                                 // | || [B.1.1] FN_UNQ  ||
  omni_slice_t t;                                                                                                    // | || [B.1.1] UNQ_T   ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1.1] UNQ_NUL ||
    return false;                                                                                                    // | || [B.1.1] UNQ_F1  ||
  }                                                                                                                  // | || [B.1.1] UNQ_E1  ||
  t = omni_slice_trim(v);                                                                                            // | || [B.1.1] UNQ_TRM ||
  if ((t.len < (size_t)OMNI_SCAN_VAULT_MIN_ENCLOSED_LEN) || (t.ptr == OMNI_NULL)                                     // | || [B.1.1] UNQ_CK1 ||
      || (t.ptr[0] != OMNI_SCAN_VAULT_QUOTE_CH)                                                                      // | || [B.1.1] UNQ_CK2 ||
      || (t.ptr[t.len - 1U] != OMNI_SCAN_VAULT_QUOTE_CH)) {                                                          // | || [B.1.1] UNQ_CK3 ||
    return false;                                                                                                    // | || [B.1.1] UNQ_F2  ||
  }                                                                                                                  // | || [B.1.1] UNQ_E2  ||
  *out = omni_slice_sub(t, 1U, t.len - 1U);                                                                          // | || [B.1.1] UNQ_OUT ||
  return true;                                                                                                       // | || [B.1.1] UNQ_OK  ||
}                                                                                                                    // | || [B.1.1] END_UNQ ||
/** @brief Classify & extract trimmed table name from a TOML [[array_of_tables]] header line. */                     // | || [B.1.1] DOC_ATH ||
OMNI_NODISCARD static inline bool omni_vault_parse_array_table_header(                                               // | || [B.1.1] FN_ATH1 ||
    omni_slice_t line, omni_slice_t *out_name) OMNI_NOEXCEPT {                                                       // | || [B.1.1] FN_ATH2 ||
  const size_t db = (size_t)OMNI_SCAN_VAULT_DBL_BRK_LEN;                                                             // | || [B.1.1] ATH_DB  ||
  omni_slice_t t;                                                                                                    // | || [B.1.1] ATH_T   ||
  omni_slice_t inner;                                                                                                // | || [B.1.1] ATH_IN  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] ATH_I   ||
  if (out_name == OMNI_NULL) { return false; }                                                                       // | || [B.1.1] ATH_NUL ||
  t = omni_strip_toml_comment(line);                                                                                 // | || [B.1.1] ATH_STR ||
  if ((t.ptr == OMNI_NULL) || (t.len < (size_t)OMNI_SCAN_VAULT_ARR_TBL_MIN_LEN)                                      // | || [B.1.1] ATH_CK1 ||
      || (t.ptr[0] != OMNI_SCAN_VAULT_LBRACK_CH) || (t.ptr[1] != OMNI_SCAN_VAULT_LBRACK_CH)                          // | || [B.1.1] ATH_CK2 ||
      || (t.ptr[t.len - db] != OMNI_SCAN_VAULT_RBRACK_CH)                                                            // | || [B.1.1] ATH_CK3 ||
      || (t.ptr[t.len - 1U] != OMNI_SCAN_VAULT_RBRACK_CH)) {                                                         // | || [B.1.1] ATH_CK4 ||
    return false;                                                                                                    // | || [B.1.1] ATH_F1  ||
  }                                                                                                                  // | || [B.1.1] ATH_E1  ||
  inner = omni_slice_trim(omni_slice_sub(t, db, t.len - db));                                                        // | || [B.1.1] ATH_SUB ||
  if (omni_slice_is_empty(inner)) { return false; }                                                                  // | || [B.1.1] ATH_EMP ||
  for (i = 0U; i < inner.len; ++i) {                                                                                 // | || [B.1.1] ATH_LP  ||
    if ((inner.ptr[i] == OMNI_SCAN_VAULT_LBRACK_CH)                                                                  // | || [B.1.1] ATH_B1  ||
        || (inner.ptr[i] == OMNI_SCAN_VAULT_RBRACK_CH)) {                                                            // | || [B.1.1] ATH_B2  ||
      return false;                                                                                                  // | || [B.1.1] ATH_F2  ||
    }                                                                                                                // | || [B.1.1] ATH_E2  ||
  }                                                                                                                  // | || [B.1.1] ATH_ELP ||
  *out_name = inner;                                                                                                 // | || [B.1.1] ATH_WR  ||
  return true;                                                                                                     // ==| || [B.1.1] ATH_OK  ||
}                                                                                                                    // | || [B.1.1] END_ATH ||
/** @brief Quote- & escape-aware cursor stepping elements inside inline TOML [a, "b,c", d]. */                       // | || [B.1.1] DOC_IAE ||
OMNI_NODISCARD static inline bool omni_vault_next_inline_array_elem(                                                 // | || [B.1.1] FN_IAE1 ||
    omni_slice_t arr_body, size_t *cursor, omni_slice_t *out_elem) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_IAE2 ||
  size_t lo = 0U;                                                                                                    // | || [B.1.1] IAE_LO  ||
  size_t hi = arr_body.len;                                                                                          // | || [B.1.1] IAE_HI  ||
  size_t pos;                                                                                                        // | || [B.1.1] IAE_POS ||
  size_t i;                                                                                                          // | || [B.1.1] IAE_I   ||
  bool in_q = false;                                                                                                 // | || [B.1.1] IAE_INQ ||
  bool esc = false;                                                                                                  // | || [B.1.1] IAE_ESC ||
  omni_slice_t cand;                                                                                                 // | || [B.1.1] IAE_CND ||
  if ((arr_body.ptr == OMNI_NULL) || (cursor == OMNI_NULL) || (out_elem == OMNI_NULL)) {                             // | || [B.1.1] IAE_NUL ||
    return false;                                                                                                    // | || [B.1.1] IAE_F1  ||
  }                                                                                                                  // | || [B.1.1] IAE_E1  ||
  while ((lo < hi) && omni_is_space(arr_body.ptr[lo])) { lo += 1U; }                                                 // | || [B.1.1] IAE_TL  ||
  while ((hi > lo) && omni_is_space(arr_body.ptr[hi - 1U])) { hi -= 1U; }                                            // | || [B.1.1] IAE_TR  ||
  if ((lo < hi) && (arr_body.ptr[lo] == OMNI_SCAN_VAULT_LBRACK_CH)) {                                                // | || [B.1.1] IAE_LB  ||
    if (((hi - lo) < (size_t)OMNI_SCAN_VAULT_MIN_ENCLOSED_LEN)                                                       // | || [B.1.1] IAE_RB1 ||
        || (arr_body.ptr[hi - 1U] != OMNI_SCAN_VAULT_RBRACK_CH)) {                                                   // | || [B.1.1] IAE_RB2 ||
      return false;                                                                                                  // | || [B.1.1] IAE_F2  ||
    }                                                                                                                // | || [B.1.1] IAE_E2  ||
    lo += 1U;                                                                                                        // | || [B.1.1] IAE_SKL ||
    hi -= 1U;                                                                                                        // | || [B.1.1] IAE_SKR ||
  }                                                                                                                  // | || [B.1.1] IAE_ELB ||
  pos = (*cursor < lo) ? lo : *cursor;                                                                               // | || [B.1.1] IAE_ST  ||
  while ((pos < hi) && omni_is_space(arr_body.ptr[pos])) { pos += 1U; }                                              // | || [B.1.1] IAE_SKW ||
  if (pos >= hi) { return false; }                                                                                   // | || [B.1.1] IAE_END ||
  for (i = pos; i < hi; ++i) {                                                                                       // | || [B.1.1] IAE_LP  ||
    const char ch = arr_body.ptr[i];                                                                                 // | || [B.1.1] IAE_CH  ||
    if (esc) { esc = false; continue; }                                                                              // | || [B.1.1] IAE_ES1 ||
    if (in_q && (ch == OMNI_SCAN_VAULT_ESCAPE_CH)) { esc = true; continue; }                                         // | || [B.1.1] IAE_ES2 ||
    if (ch == OMNI_SCAN_VAULT_QUOTE_CH) { in_q = !in_q; continue; }                                                  // | || [B.1.1] IAE_QT  ||
    if (!in_q && (ch == OMNI_SCAN_VAULT_COMMA_CH)) { break; }                                                        // | || [B.1.1] IAE_BRK ||
  }                                                                                                                  // | || [B.1.1] IAE_ELP ||
  if (in_q) { return false; }                                                                                        // | || [B.1.1] IAE_UNQ ||
  cand = omni_slice_trim(omni_slice_sub(arr_body, pos, i));                                                          // | || [B.1.1] IAE_SUB ||
  if (omni_slice_is_empty(cand)) { return false; }                                                                   // | || [B.1.1] IAE_EMP ||
  *cursor = (i < hi) ? (i + 1U) : hi;                                                                                // | || [B.1.1] IAE_ADV ||
  *out_elem = cand;                                                                                                  // | || [B.1.1] IAE_WR  ||
  return true;                                                                                                     // ==| || [B.1.1] IAE_OK  ||
}                                                                                                                    // | || [B.1.1] END_IAE ||
/** @brief Zero-heap TOML multiline basic-string (triple-quote) scanner advancing *cursor. */                        // | || [B.1.1] DOC_MLB ||
OMNI_NODISCARD static inline bool omni_vault_scan_multiline_basic(                                                   // | || [B.1.1] FN_MLB1 ||
    const char *buf, size_t len, size_t *cursor, omni_slice_t *out_body) OMNI_NOEXCEPT {                             // | || [B.1.1] FN_MLB2 ||
  const size_t tq = (size_t)OMNI_SCAN_VAULT_TRIPLE_Q_LEN;                                                            // | || [B.1.1] MLB_TQ  ||
  const size_t w2 = (size_t)OMNI_SCAN_VAULT_WIDE_WALL_BYTES;                                                         // | || [B.1.1] MLB_W2  ||
  size_t pos;                                                                                                        // | || [B.1.1] MLB_POS ||
  size_t start;                                                                                                      // | || [B.1.1] MLB_ST  ||
  size_t i;                                                                                                          // | || [B.1.1] MLB_I   ||
  if ((buf == OMNI_NULL) || (cursor == OMNI_NULL) || (out_body == OMNI_NULL)) { return false; }                      // | || [B.1.1] MLB_NUL ||
  pos = *cursor;                                                                                                     // | || [B.1.1] MLB_LD  ||
  if ((pos > len) || ((len - pos) < (tq + tq))                                                                       // | || [B.1.1] MLB_LEN ||
      || (buf[pos] != OMNI_SCAN_VAULT_QUOTE_CH) || (buf[pos + 1U] != OMNI_SCAN_VAULT_QUOTE_CH)                       // | || [B.1.1] MLB_OP1 ||
      || (buf[pos + w2] != OMNI_SCAN_VAULT_QUOTE_CH)) {                                                              // | || [B.1.1] MLB_OP2 ||
    return false;                                                                                                    // | || [B.1.1] MLB_F1  ||
  }                                                                                                                  // | || [B.1.1] MLB_E1  ||
  start = pos + tq;                                                                                                  // | || [B.1.1] MLB_SK0 ||
  if ((start < len) && (buf[start] == (char)OMNI_SCAN_ASCII_CR)                                                      // | || [B.1.1] MLB_CR1 ||
      && ((start + 1U) < len) && (buf[start + 1U] == (char)OMNI_SCAN_ASCII_LF)) {                                    // | || [B.1.1] MLB_CR2 ||
    start += w2;                                                                                                     // | || [B.1.1] MLB_SCR ||
  } else if ((start < len) && (buf[start] == (char)OMNI_SCAN_ASCII_LF)) {                                            // | || [B.1.1] MLB_LF1 ||
    start += 1U;                                                                                                     // | || [B.1.1] MLB_SLF ||
  }                                                                                                                  // | || [B.1.1] MLB_ELN ||
  for (i = start; i < len; ) {                                                                                       // | || [B.1.1] MLB_LP  ||
    if (buf[i] == OMNI_SCAN_VAULT_ESCAPE_CH) {                                                                       // | || [B.1.1] MLB_ESC ||
      if ((i + 1U) >= len) { return false; }                                                                         // | || [B.1.1] MLB_EF  ||
      i += w2;                                                                                                       // | || [B.1.1] MLB_ADV ||
      continue;                                                                                                      // | || [B.1.1] MLB_CT  ||
    }                                                                                                                // | || [B.1.1] MLB_EES ||
    if (((len - i) >= tq) && (buf[i] == OMNI_SCAN_VAULT_QUOTE_CH)                                                    // | || [B.1.1] MLB_CL1 ||
        && (buf[i + 1U] == OMNI_SCAN_VAULT_QUOTE_CH)                                                                 // | || [B.1.1] MLB_CL2 ||
        && (buf[i + w2] == OMNI_SCAN_VAULT_QUOTE_CH)) {                                                              // | || [B.1.1] MLB_CL3 ||
      if (!omni_validate_ascii_span(buf + start, i - start)) { return false; }                                       // | || [B.1.1] MLB_ASC ||
      *out_body = omni_slice_from_parts(buf + start, i - start);                                                     // | || [B.1.1] MLB_WR  ||
      *cursor = i + tq;                                                                                              // | || [B.1.1] MLB_CUR ||
      return true;                                                                                                   // | || [B.1.1] MLB_OK  ||
    }                                                                                                                // | || [B.1.1] MLB_ECL ||
    i += 1U;                                                                                                         // | || [B.1.1] MLB_INC ||
  }                                                                                                                  // | || [B.1.1] MLB_ELP ||
  return false;                                                                                                    // ==| || [B.1.1] MLB_NO  ||
}                                                                                                                    // | || [B.1.1] END_MLB ||
// || | ---[ B.1.2: Strict 143/140/100 Vault Wall Colliders, Room Check & 2-Pass Pipe Split (5) ]---------------------  | || [B.1.2] COLLIDE ||
/** @brief Verify solid +===...===+ or pillar-split +===+===+ tablet border row invariants. */                       // | || [B.1.2] DOC_BDR ||
OMNI_NODISCARD static inline enum omnicode_scan_status                                                               // | || [B.1.2] RET_BDR ||
omni_validate_tablet_border(omni_slice_t line, size_t cols, size_t pillar) OMNI_NOEXCEPT {                           // | || [B.1.2] FN_BDR  ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] BDR_I   ||
  bool cap = true;                                                                                                   // | || [B.1.2] BDR_CAP ||
  bool div = false;                                                                                                  // | || [B.1.2] BDR_DIV ||
  if ((line.ptr == OMNI_NULL) || (cols < (size_t)OMNI_SCAN_VAULT_MIN_BORDER_COLS)                                    // | || [B.1.2] BDR_CK1 ||
      || (pillar >= (cols - 1U)) || (line.len < cols)) {                                                             // | || [B.1.2] BDR_CK2 ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] BDR_EB  ||
  }                                                                                                                  // | || [B.1.2] BDR_EN  ||
  if ((line.ptr[0] != OMNI_SCAN_VAULT_BORDER_CORNER_CH)                                                              // | || [B.1.2] BDR_CN1 ||
      || (line.ptr[cols - 1U] != OMNI_SCAN_VAULT_BORDER_CORNER_CH)) {                                                // | || [B.1.2] BDR_CN2 ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] BDR_EB2 ||
  }                                                                                                                  // | || [B.1.2] BDR_ECN ||
  div = (line.ptr[pillar] == OMNI_SCAN_VAULT_BORDER_CORNER_CH);                                                      // | || [B.1.2] BDR_DS  ||
  for (i = 1U; i < (cols - 1U); ++i) {                                                                               // | || [B.1.2] BDR_LP  ||
    if (line.ptr[i] != OMNI_SCAN_VAULT_BORDER_FILL_CH) {                                                             // | || [B.1.2] BDR_NOT ||
      cap = false;                                                                                                   // | || [B.1.2] BDR_CF  ||
      if (i != pillar) {                                                                                             // | || [B.1.2] BDR_NP  ||
        div = false;                                                                                                 // | || [B.1.2] BDR_DF  ||
      }                                                                                                              // | || [B.1.2] BDR_E1  ||
    }                                                                                                                // | || [B.1.2] BDR_E2  ||
  }                                                                                                                  // | || [B.1.2] BDR_ELP ||
  return (cap || div) ? OMNI_SCAN_OK : OMNI_SCAN_ERR_BOUNDS;                                                         // | || [B.1.2] BDR_RET ||
}                                                                                                                    // | || [B.1.2] END_BDR ||
/** @brief Atomic wide || double-walled collider (Option A 143 & 140) leaving sinks clean on err. */                 // | || [B.1.2] DOC_WCL ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_collide_wide_tablet_row(                                 // | || [B.1.2] FN_WCL1 ||
    omni_slice_t line, size_t cols, size_t pillar, omni_slice_t *inner,                                              // | || [B.1.2] FN_WCL2 ||
    omni_slice_t *gutter, bool *is_body) OMNI_NOEXCEPT {                                                             // | || [B.1.2] FN_WCL3 ||
  const size_t w = (size_t)OMNI_SCAN_VAULT_WIDE_WALL_BYTES;                                                          // | || [B.1.2] WCL_W   ||
  if ((line.ptr == OMNI_NULL) || (inner == OMNI_NULL) || (gutter == OMNI_NULL)                                       // | || [B.1.2] WCL_N1  ||
      || (is_body == OMNI_NULL) || (cols < (w + w + w)) || (pillar < w)                                              // | || [B.1.2] WCL_N2A ||
      || (pillar > (cols - w - w)) || (line.len < cols)) {                                                           // | || [B.1.2] WCL_N2B ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] WCL_RN  ||
  }                                                                                                                  // | || [B.1.2] WCL_EN  ||
  if ((line.ptr[0] == OMNI_SCAN_VAULT_BORDER_CORNER_CH)                                                              // | || [B.1.2] WCL_BD1 ||
      && (line.ptr[cols - 1U] == OMNI_SCAN_VAULT_BORDER_CORNER_CH)) {                                                // | || [B.1.2] WCL_BD2 ||
    const enum omnicode_scan_status bst = omni_validate_tablet_border(line, cols, pillar);                           // | || [B.1.2] WCL_BST ||
    if (bst == OMNI_SCAN_OK) {                                                                                       // | || [B.1.2] WCL_BOK ||
      *is_body = false;                                                                                              // | || [B.1.2] WCL_BF  ||
    }                                                                                                                // | || [B.1.2] WCL_EBK ||
    return bst;                                                                                                      // | || [B.1.2] WCL_BRT ||
  }                                                                                                                  // | || [B.1.2] WCL_EBD ||
  if ((line.ptr[0] != OMNI_SCAN_VAULT_OUTER_WALL_CH)                                                                 // | || [B.1.2] WCL_W1  ||
      || (line.ptr[1] != OMNI_SCAN_VAULT_OUTER_WALL_CH)                                                              // | || [B.1.2] WCL_W2  ||
      || (line.ptr[cols - w] != OMNI_SCAN_VAULT_OUTER_WALL_CH)                                                       // | || [B.1.2] WCL_W3  ||
      || (line.ptr[cols - 1U] != OMNI_SCAN_VAULT_OUTER_WALL_CH)                                                      // | || [B.1.2] WCL_W4  ||
      || (line.ptr[pillar] != OMNI_SCAN_VAULT_OUTER_WALL_CH)                                                         // | || [B.1.2] WCL_W5  ||
      || (line.ptr[pillar + 1U] != OMNI_SCAN_VAULT_OUTER_WALL_CH)) {                                                 // | || [B.1.2] WCL_W6  ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] WCL_ERR ||
  }                                                                                                                  // | || [B.1.2] WCL_EW  ||
  *inner = omni_slice_sub(line, w, pillar);                                                                          // | || [B.1.2] WCL_INN ||
  *gutter = omni_slice_sub(line, pillar + w, cols - w);                                                              // | || [B.1.2] WCL_GUT ||
  *is_body = true;                                                                                                   // | || [B.1.2] WCL_BDY ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1.2] WCL_OK  ||
}                                                                                                                    // | || [B.1.2] END_WCL ||
/** @brief Internal atomic collider for legacy 100-col single-wall vault rows (zero sink drift). */                  // | || [B.1.2] DOC_LCL ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_collide_legacy100_tablet_row_(                           // | || [B.1.2] FN_LCL1 ||
    omni_slice_t line, omni_slice_t *inner, omni_slice_t *gutter, bool *is_body) OMNI_NOEXCEPT {                     // | || [B.1.2] FN_LCL2 ||
  const size_t cols = (size_t)OMNI_TABLET_LEGACY_COLS;                                                               // | || [B.1.2] LCL_CL  ||
  const size_t pillar = (size_t)OMNI_TABLET_LEGACY_PILLAR_IDX;                                                       // | || [B.1.2] LCL_PL  ||
  const size_t w = (size_t)OMNI_SCAN_VAULT_LEGACY_WALL_BYTES;                                                        // | || [B.1.2] LCL_W   ||
  if ((line.ptr == OMNI_NULL) || (inner == OMNI_NULL) || (gutter == OMNI_NULL)                                       // | || [B.1.2] LCL_N1  ||
      || (is_body == OMNI_NULL) || (line.len != cols)) {                                                             // | || [B.1.2] LCL_N2  ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] LCL_RN  ||
  }                                                                                                                  // | || [B.1.2] LCL_EN  ||
  if ((line.ptr[0] == OMNI_SCAN_VAULT_BORDER_CORNER_CH)                                                              // | || [B.1.2] LCL_BD1 ||
      && (line.ptr[cols - 1U] == OMNI_SCAN_VAULT_BORDER_CORNER_CH)) {                                                // | || [B.1.2] LCL_BD2 ||
    const enum omnicode_scan_status bst = omni_validate_tablet_border(line, cols, pillar);                           // | || [B.1.2] LCL_BST ||
    if (bst == OMNI_SCAN_OK) {                                                                                       // | || [B.1.2] LCL_BOK ||
      *is_body = false;                                                                                              // | || [B.1.2] LCL_BF  ||
    }                                                                                                                // | || [B.1.2] LCL_EBK ||
    return bst;                                                                                                      // | || [B.1.2] LCL_BRT ||
  }                                                                                                                  // | || [B.1.2] LCL_EBD ||
  if ((line.ptr[0] != OMNI_SCAN_VAULT_OUTER_WALL_CH)                                                                 // | || [B.1.2] LCL_W1  ||
      || (line.ptr[cols - 1U] != OMNI_SCAN_VAULT_OUTER_WALL_CH)                                                      // | || [B.1.2] LCL_W2  ||
      || (line.ptr[pillar] != OMNI_SCAN_VAULT_OUTER_WALL_CH)) {                                                      // | || [B.1.2] LCL_W3  ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] LCL_ERR ||
  }                                                                                                                  // | || [B.1.2] LCL_EW  ||
  *inner = omni_slice_sub(line, w, pillar);                                                                          // | || [B.1.2] LCL_INN ||
  *gutter = omni_slice_sub(line, pillar + w, cols - w);                                                              // | || [B.1.2] LCL_GUT ||
  *is_body = true;                                                                                                   // | || [B.1.2] LCL_BDY ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.1.2] LCL_OK  ||
}                                                                                                                    // | || [B.1.2] END_LCL ||
/** @brief Validate Option A 143 (or optional 140/100) vault row with #! W^X halt & atomic sinks. */                 // | || [B.1.2] DOC_ROW ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_validate_tablet_row(                                     // | || [B.1.2] FN_ROW1 ||
    omni_slice_t line, size_t line_no, omni_slice_t *inner,                                                          // | || [B.1.2] FN_ROW2 ||
    omni_slice_t *gutter, bool *is_body) OMNI_NOEXCEPT {                                                             // | || [B.1.2] FN_ROW3 ||
  if ((line.ptr == OMNI_NULL) || (inner == OMNI_NULL)                                                                // | || [B.1.2] ROW_N1  ||
      || (gutter == OMNI_NULL) || (is_body == OMNI_NULL)) {                                                          // | || [B.1.2] ROW_N2  ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] ROW_EB1 ||
  }                                                                                                                  // | || [B.1.2] ROW_EN  ||
  if ((line_no == 1U) && omni_slice_has_shebang(line)) {                                                             // | || [B.1.2] ROW_WX1 ||
    return OMNI_SCAN_ERR_WX_HALT;                                                                                    // | || [B.1.2] ROW_HLT ||
  }                                                                                                                  // | || [B.1.2] ROW_EWX ||
  if (omni_scan_types_eval_vault_cols(line.len, (OMNI_SCAN_ALLOW_LEGACY_VAULT != 0))                                 // | || [B.1.2] ROW_WD1 ||
      < OMNI_SCAN_TYPES_AWAIT) {                                                                                     // | || [B.1.2] ROW_WD2 ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] ROW_WDB ||
  }                                                                                                                  // | || [B.1.2] ROW_EWD ||
  if (line.len == (size_t)OMNI_TABLET_VAULT_COLS) {                                                                  // | || [B.1.2] ROW_143 ||
    return omni_collide_wide_tablet_row(line, (size_t)OMNI_TABLET_VAULT_COLS,                                        // | || [B.1.2] ROW_C1  ||
        (size_t)OMNI_TABLET_PILLAR_IDX, inner, gutter, is_body);                                                     // | || [B.1.2] ROW_C2  ||
  }                                                                                                                  // | || [B.1.2] ROW_E43 ||
#if (OMNI_SCAN_ALLOW_LEGACY_VAULT != 0)                                                                              // | || [B.1.2] LEG_IF1 ||
  if (line.len == (size_t)OMNI_TABLET_TRANSITIONAL_COLS) {                                                           // | || [B.1.2] ROW_140 ||
    return omni_collide_wide_tablet_row(line, (size_t)OMNI_TABLET_TRANSITIONAL_COLS,                                 // | || [B.1.2] ROW_T1  ||
        (size_t)OMNI_TABLET_TRANSITIONAL_PILLAR_IDX, inner, gutter, is_body);                                        // | || [B.1.2] ROW_T2  ||
  }                                                                                                                  // | || [B.1.2] ROW_E40 ||
  if (line.len == (size_t)OMNI_TABLET_LEGACY_COLS) {                                                                 // | || [B.1.2] ROW_100 ||
    return omni_collide_legacy100_tablet_row_(line, inner, gutter, is_body);                                         // | || [B.1.2] ROW_L1  ||
  }                                                                                                                  // | || [B.1.2] ROW_E00 ||
#endif /* OMNI_SCAN_ALLOW_LEGACY_VAULT != 0 */                                                                       // | || [B.1.2] LEG_EN1 ||
  return OMNI_SCAN_ERR_BOUNDS;                                                                                       // | || [B.1.2] ROW_RET ||
}                                                                                                                    // | || [B.1.2] END_ROW ||
/** @brief Verify inner-court 1-char breathing gutter and room walls (strict 143 default). */                        // | || [B.1.2] DOC_RR  ||
OMNI_NODISCARD static inline bool omni_validate_tablet_room_row(omni_slice_t inner) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_RR   ||
  const size_t w2 = (size_t)OMNI_SCAN_VAULT_WIDE_WALL_BYTES;                                                         // | || [B.1.2] RR_W2   ||
  size_t right_wall = 0U;                                                                                            // | || [B.1.2] RR_WALL ||
#if (OMNI_SCAN_ALLOW_LEGACY_VAULT != 0)                                                                              // | || [B.1.2] LEG_IF2 ||
  if ((inner.ptr == OMNI_NULL)                                                                                       // | || [B.1.2] RR_CK1  ||
      || ((inner.len != ((size_t)OMNI_TABLET_PILLAR_IDX - w2))                                                       // | || [B.1.2] RR_CK2  ||
          && (inner.len != ((size_t)OMNI_TABLET_TRANSITIONAL_PILLAR_IDX - w2))                                       // | || [B.1.2] RR_CK3  ||
          && (inner.len != ((size_t)OMNI_TABLET_LEGACY_PILLAR_IDX - 1U)))) {                                         // | || [B.1.2] RR_CK4  ||
    return false;                                                                                                    // | || [B.1.2] RR_F1   ||
  }                                                                                                                  // | || [B.1.2] RR_E1   ||
#else                                                                                                                // | || [B.1.2] LEG_EL2 ||
  if ((inner.ptr == OMNI_NULL) || (inner.len != ((size_t)OMNI_TABLET_PILLAR_IDX - w2))) {                            // | || [B.1.2] RR_CKS  ||
    return false;                                                                                                    // | || [B.1.2] RR_F1S  ||
  }                                                                                                                  // | || [B.1.2] RR_E1S  ||
#endif /* OMNI_SCAN_ALLOW_LEGACY_VAULT != 0 */                                                                       // | || [B.1.2] LEG_EN2 ||
  if ((inner.ptr[0] != (char)OMNI_SCAN_ASCII_SPACE)                                                                  // | || [B.1.2] RR_SP1  ||
      || (inner.ptr[inner.len - 1U] != (char)OMNI_SCAN_ASCII_SPACE)) {                                               // | || [B.1.2] RR_SP2  ||
    return false;                                                                                                    // | || [B.1.2] RR_F2   ||
  }                                                                                                                  // | || [B.1.2] RR_E2   ||
  right_wall = inner.len - w2;                                                                                       // | || [B.1.2] RR_POS  ||
  if (inner.ptr[1] == OMNI_SCAN_VAULT_BORDER_CORNER_CH) {                                                            // | || [B.1.2] RR_PLS  ||
    return inner.ptr[right_wall] == OMNI_SCAN_VAULT_BORDER_CORNER_CH;                                                // | || [B.1.2] RR_MP   ||
  }                                                                                                                  // | || [B.1.2] RR_E3   ||
  if (inner.ptr[1] == OMNI_SCAN_VAULT_OUTER_WALL_CH) {                                                               // | || [B.1.2] RR_BAR  ||
    return inner.ptr[right_wall] == OMNI_SCAN_VAULT_OUTER_WALL_CH;                                                   // | || [B.1.2] RR_MB   ||
  }                                                                                                                  // | || [B.1.2] RR_E4   ||
  return true;                                                                                                       // | || [B.1.2] RR_OK   ||
}                                                                                                                    // | || [B.1.2] END_RR  ||
/** @brief Atomic 2-pass splitter dividing "| c0 | ... |" into expected_k cells (zero drift). */                     // | || [B.1.2] DOC_PIP ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.2] RET_PIP ||
omni_split_pipes(omni_slice_t inner, omni_slice_t *cells, size_t expected_k) OMNI_NOEXCEPT {                         // | || [B.1.2] FN_PIP  ||
  omni_slice_t t;                                                                                                    // | || [B.1.2] PIP_T   ||
  omni_slice_t body;                                                                                                 // | || [B.1.2] PIP_BDY ||
  size_t sep_count = 0U;                                                                                             // | || [B.1.2] PIP_SEP ||
  size_t count = 0U;                                                                                                 // | || [B.1.2] PIP_CNT ||
  size_t start = 0U;                                                                                                 // | || [B.1.2] PIP_ST  ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] PIP_I   ||
  if ((cells == OMNI_NULL) || (expected_k == 0U)) {                                                                  // | || [B.1.2] PIP_NUL ||
    return false;                                                                                                    // | || [B.1.2] PIP_F1  ||
  }                                                                                                                  // | || [B.1.2] PIP_E1  ||
  t = omni_slice_trim(inner);                                                                                        // | || [B.1.2] PIP_TRM ||
  if ((t.len < (size_t)OMNI_SCAN_VAULT_MIN_ENCLOSED_LEN) || (t.ptr == OMNI_NULL)                                     // | || [B.1.2] PIP_CK1 ||
      || (t.ptr[0] != OMNI_SCAN_VAULT_OUTER_WALL_CH)                                                                 // | || [B.1.2] PIP_CK2 ||
      || (t.ptr[t.len - 1U] != OMNI_SCAN_VAULT_OUTER_WALL_CH)) {                                                     // | || [B.1.2] PIP_CK3 ||
    return false;                                                                                                    // | || [B.1.2] PIP_F2  ||
  }                                                                                                                  // | || [B.1.2] PIP_E2  ||
  body = omni_slice_sub(t, 1U, t.len - 1U);                                                                          // | || [B.1.2] PIP_SUB ||
  for (i = 0U; i < body.len; ++i) {                                                                                  // | || [B.1.2] PIP_P1L ||
    if (body.ptr[i] == OMNI_SCAN_VAULT_OUTER_WALL_CH) {                                                              // | || [B.1.2] PIP_P1C ||
      sep_count += 1U;                                                                                               // | || [B.1.2] PIP_P1A ||
    }                                                                                                                // | || [B.1.2] PIP_P1E ||
  }                                                                                                                  // | || [B.1.2] PIP_EP1 ||
  if ((sep_count + 1U) != expected_k) {                                                                              // | || [B.1.2] PIP_CHK ||
    return false;                                                                                                    // | || [B.1.2] PIP_F3  ||
  }                                                                                                                  // | || [B.1.2] PIP_E3  ||
  for (i = 0U; i <= body.len; ++i) {                                                                                 // | || [B.1.2] PIP_P2L ||
    if ((i == body.len) || (body.ptr[i] == OMNI_SCAN_VAULT_OUTER_WALL_CH)) {                                         // | || [B.1.2] PIP_P2S ||
      cells[count] = omni_slice_trim(omni_slice_sub(body, start, i));                                                // | || [B.1.2] PIP_SET ||
      count += 1U;                                                                                                   // | || [B.1.2] PIP_INC ||
      start = i + 1U;                                                                                                // | || [B.1.2] PIP_ADV ||
    }                                                                                                                // | || [B.1.2] PIP_E4  ||
  }                                                                                                                  // | || [B.1.2] PIP_EP2 ||
  return count == expected_k;                                                                                        // | || [B.1.2] PIP_OK  ||
}                                                                                                                    // | || [B.1.2] END_PIP ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Gutter Tags, BLOCK/ROOM Parsers & Monotonic 5-Block Cursor (7) | Z=0 CURSOR ]---------------+ || [B.2] CURSOR    ||
// || | DOC: WHAT - Implements 7 preserved gutter, BLOCK 1..5, ROOM M.N & streaming zero-heap tablet cursor helpers.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees ROOM X.y matches BLOCK X, BLOCK 1..5 advances monotonically, and BLOCK 1 locks W^X.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Dogfoods omni_slice_sub & Floor 0 omni_memzero_fixed while preserving atomic Validate-Before-Write. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Gutter Bracket Extraction, BLOCK/ROOM Markers & Ownership Law (4) ]-------------------------------- | || [B.2.1] MARKERS ||
/** @brief Atomically extract trimmed bracketed tag [TAG] from right-hand vault gutter slice. */                     // | || [B.2.1] DOC_GUT ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RET_GUT ||
omni_extract_gutter_bracket(omni_slice_t gutter, omni_slice_t *out) OMNI_NOEXCEPT {                                  // | || [B.2.1] FN_GUT  ||
  int l = -1;                                                                                                        // | || [B.2.1] GUT_L   ||
  int r = -1;                                                                                                        // | || [B.2.1] GUT_R   ||
  omni_slice_t rest;                                                                                                 // | || [B.2.1] GUT_RST ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.2.1] GUT_NUL ||
    return false;                                                                                                    // | || [B.2.1] GUT_F1  ||
  }                                                                                                                  // | || [B.2.1] GUT_E1  ||
  l = omni_slice_find_char(gutter, OMNI_SCAN_VAULT_LBRACK_CH);                                                       // | || [B.2.1] GUT_FL  ||
  if (l < 0) {                                                                                                       // | || [B.2.1] GUT_NL  ||
    return false;                                                                                                    // | || [B.2.1] GUT_F2  ||
  }                                                                                                                  // | || [B.2.1] GUT_E2  ||
  rest = omni_slice_sub(gutter, (size_t)l + 1U, gutter.len);                                                         // | || [B.2.1] GUT_SUB ||
  r = omni_slice_find_char(rest, OMNI_SCAN_VAULT_RBRACK_CH);                                                         // | || [B.2.1] GUT_FR  ||
  if (r < 0) {                                                                                                       // | || [B.2.1] GUT_NR  ||
    return false;                                                                                                    // | || [B.2.1] GUT_F3  ||
  }                                                                                                                  // | || [B.2.1] GUT_E3  ||
  *out = omni_slice_trim(omni_slice_sub(rest, 0U, (size_t)r));                                                       // | || [B.2.1] GUT_OUT ||
  return true;                                                                                                       // | || [B.2.1] GUT_OK  ||
}                                                                                                                    // | || [B.2.1] END_GUT ||
/** @brief Atomically decode "BLOCK <1..5>:" marker inside court slice into *out_block. */                           // | || [B.2.1] DOC_BLK ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RET_BLK ||
omni_parse_block_marker(omni_slice_t inner, uint8_t *out_block) OMNI_NOEXCEPT {                                      // | || [B.2.1] FN_BLK  ||
  omni_slice_t t;                                                                                                    // | || [B.2.1] BLK_T   ||
  char dig = '\0';                                                                                                   // | || [B.2.1] BLK_DG  ||
  if (out_block == OMNI_NULL) {                                                                                      // | || [B.2.1] BLK_NUL ||
    return false;                                                                                                    // | || [B.2.1] BLK_F1  ||
  }                                                                                                                  // | || [B.2.1] BLK_E1  ||
  t = omni_slice_trim(inner);                                                                                        // | || [B.2.1] BLK_TRM ||
  if (!OMNI_SLICE_STARTS_WITH_LIT(t, "BLOCK ") || (t.len < (size_t)OMNI_SCAN_VAULT_BLK_MIN_LEN)) {                   // | || [B.2.1] BLK_HDR ||
    return false;                                                                                                    // | || [B.2.1] BLK_F2  ||
  }                                                                                                                  // | || [B.2.1] BLK_E2  ||
  dig = t.ptr[OMNI_SCAN_VAULT_BLK_DIG_IDX];                                                                          // | || [B.2.1] BLK_CH  ||
  if ((dig >= '1') && (dig <= '5')                                                                                   // | || [B.2.1] BLK_CK1 ||
      && (t.ptr[OMNI_SCAN_VAULT_BLK_COL_IDX] == OMNI_SCAN_VAULT_COLON_CH)) {                                         // | || [B.2.1] BLK_CK2 ||
    *out_block = (uint8_t)(dig - '0');                                                                               // | || [B.2.1] BLK_SET ||
    return true;                                                                                                     // | || [B.2.1] BLK_OK  ||
  }                                                                                                                  // | || [B.2.1] BLK_E3  ||
  return false;                                                                                                      // | || [B.2.1] BLK_NO  ||
}                                                                                                                    // | || [B.2.1] END_BLK ||
/** @brief Atomically decode "ROOM <M>.<N>:" header without mutating outputs on parse failure. */                    // | || [B.2.1] DOC_RM  ||
OMNI_NODISCARD static inline bool omni_parse_room_marker(                                                            // | || [B.2.1] FN_RM1  ||
    omni_slice_t inner, uint8_t *out_maj, uint8_t *out_min) OMNI_NOEXCEPT {                                          // | || [B.2.1] FN_RM2  ||
  omni_slice_t t;                                                                                                    // | || [B.2.1] RM_T    ||
  char cmaj = '\0';                                                                                                  // | || [B.2.1] RM_MJ   ||
  char cmin = '\0';                                                                                                  // | || [B.2.1] RM_MN   ||
  if ((out_maj == OMNI_NULL) || (out_min == OMNI_NULL)) {                                                            // | || [B.2.1] RM_NUL  ||
    return false;                                                                                                    // | || [B.2.1] RM_F1   ||
  }                                                                                                                  // | || [B.2.1] RM_E1   ||
  t = omni_slice_trim(inner);                                                                                        // | || [B.2.1] RM_TRM1 ||
  if ((t.len < 1U) || (t.ptr == OMNI_NULL)) {                                                                        // | || [B.2.1] RM_EMP  ||
    return false;                                                                                                    // | || [B.2.1] RM_F2   ||
  }                                                                                                                  // | || [B.2.1] RM_E2   ||
  if (t.ptr[0] == OMNI_SCAN_VAULT_OUTER_WALL_CH) {                                                                   // | || [B.2.1] RM_BAR  ||
    t = omni_slice_sub(t, 1U, t.len);                                                                                // | || [B.2.1] RM_SKP1 ||
  } else if (OMNI_SLICE_STARTS_WITH_LIT(t, "+---[") || OMNI_SLICE_STARTS_WITH_LIT(t, "+ - [")) {                     // | || [B.2.1] RM_ROOF ||
    t = omni_slice_sub(t, (size_t)OMNI_SCAN_VAULT_ROOF_PFX_LEN, t.len);                                              // | || [B.2.1] RM_SKP5 ||
  } else {                                                                                                           // | || [B.2.1] RM_BAD  ||
    return false;                                                                                                    // | || [B.2.1] RM_F3   ||
  }                                                                                                                  // | || [B.2.1] RM_E3   ||
  t = omni_slice_trim(t);                                                                                            // | || [B.2.1] RM_TRM2 ||
  if (!OMNI_SLICE_STARTS_WITH_LIT(t, "ROOM ") || (t.len < (size_t)OMNI_SCAN_VAULT_RM_MIN_LEN)) {                     // | || [B.2.1] RM_HDR  ||
    return false;                                                                                                    // | || [B.2.1] RM_F4   ||
  }                                                                                                                  // | || [B.2.1] RM_E4   ||
  cmaj = t.ptr[OMNI_SCAN_VAULT_RM_MAJ_IDX];                                                                          // | || [B.2.1] RM_CMJ  ||
  cmin = t.ptr[OMNI_SCAN_VAULT_RM_MIN_IDX];                                                                          // | || [B.2.1] RM_CMN  ||
  if ((cmaj >= '0') && (cmaj <= '9')                                                                                 // | || [B.2.1] RM_CK1  ||
      && (t.ptr[OMNI_SCAN_VAULT_RM_DOT_IDX] == OMNI_SCAN_VAULT_DOT_CH)                                               // | || [B.2.1] RM_CK2  ||
      && (cmin >= '0') && (cmin <= '9')                                                                              // | || [B.2.1] RM_CK3  ||
      && (t.ptr[OMNI_SCAN_VAULT_RM_COL_IDX] == OMNI_SCAN_VAULT_COLON_CH)) {                                          // | || [B.2.1] RM_CK4  ||
    *out_maj = (uint8_t)(cmaj - '0');                                                                                // | || [B.2.1] RM_SMJ  ||
    *out_min = (uint8_t)(cmin - '0');                                                                                // | || [B.2.1] RM_SMN  ||
    return true;                                                                                                     // | || [B.2.1] RM_OK   ||
  }                                                                                                                  // | || [B.2.1] RM_E5   ||
  return false;                                                                                                      // | || [B.2.1] RM_NO   ||
}                                                                                                                    // | || [B.2.1] END_RM  ||
/** @brief Enforce architectural invariant that ROOM X.y sits inside BLOCK X (1..5). */                              // | || [B.2.1] DOC_RMM ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.1] RET_RMM ||
omni_room_matches_block(uint8_t block, uint8_t room_major) OMNI_NOEXCEPT {                                           // | || [B.2.1] FN_RMM  ||
  return (block >= (uint8_t)OMNI_SCAN_VAULT_MIN_BLOCK)                                                               // | || [B.2.1] RMM_C1  ||
      && (block <= (uint8_t)OMNI_SCAN_VAULT_MAX_BLOCK) && (room_major == block);                                     // | || [B.2.1] RMM_C2  ||
}                                                                                                                    // | || [B.2.1] END_RMM ||
// || | ---[ B.2.2: Streaming Zero-Heap Monotonic 5-Block Tablet Cursor (3) ]-----------------------------------------  | || [B.2.2] CUR_API ||
/** @brief Zero-initializes a streaming .tablet cursor to BLOCK 1 awaiting W^X passivity lock. */                    // | || [B.2.2] DOC_INI ||
static inline void omni_tablet_vault_cursor_init(                                                                    // | || [B.2.2] FN_INI1 ||
    omnicode_tablet_vault_cursor_t *cur) OMNI_NOEXCEPT {                                                             // | || [B.2.2] FN_INI2 ||
  if (cur == OMNI_NULL) {                                                                                            // | || [B.2.2] INI_NUL ||
    return;                                                                                                          // | || [B.2.2] INI_RET ||
  }                                                                                                                  // | || [B.2.2] INI_EN  ||
  omni_zero_bytes(cur, sizeof(*cur));                                                                                // | || [B.2.2] INI_ZRO ||
  cur->next_block = (uint8_t)OMNI_SCAN_VAULT_MIN_BLOCK;                                                              // | || [B.2.2] INI_NB  ||
}                                                                                                                    // | || [B.2.2] END_INI ||
/** @brief Advances cursor by one .tablet line; emits only validated data rows cleanly. */                           // | || [B.2.2] DOC_STP ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_tablet_vault_cursor_step(                                // | || [B.2.2] FN_STP1 ||
    omnicode_tablet_vault_cursor_t *cur, omni_slice_t line, size_t line_no,                                          // | || [B.2.2] FN_STP2 ||
    omni_slice_t *inner_out, omni_slice_t *gutter_out, bool *is_data_row_out) OMNI_NOEXCEPT {                        // | || [B.2.2] FN_STP3 ||
  omni_slice_t inner = omni_slice_empty();                                                                           // | || [B.2.2] STP_INN ||
  omni_slice_t gutter = omni_slice_empty();                                                                          // | || [B.2.2] STP_GUT ||
  bool is_body = false;                                                                                              // | || [B.2.2] STP_BDY ||
  enum omnicode_scan_status st;                                                                                      // | || [B.2.2] STP_ST  ||
  uint8_t bno = 0U;                                                                                                  // | || [B.2.2] STP_BNO ||
  uint8_t tmaj = 0U;                                                                                                 // | || [B.2.2] STP_TMJ ||
  uint8_t tmin = 0U;                                                                                                 // | || [B.2.2] STP_TMN ||
  if ((cur == OMNI_NULL) || (inner_out == OMNI_NULL) || (gutter_out == OMNI_NULL)                                    // | || [B.2.2] STP_N1  ||
      || (is_data_row_out == OMNI_NULL)) {                                                                           // | || [B.2.2] STP_N2  ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.2.2] STP_RN  ||
  }                                                                                                                  // | || [B.2.2] STP_EN  ||
  st = omni_validate_tablet_row(line, line_no, &inner, &gutter, &is_body);                                           // | || [B.2.2] STP_VRW ||
  if (st != OMNI_SCAN_OK) {                                                                                          // | || [B.2.2] STP_ERW ||
    return st;                                                                                                       // | || [B.2.2] STP_ERT ||
  }                                                                                                                  // | || [B.2.2] STP_EER ||
  if (!is_body) {                                                                                                    // | || [B.2.2] STP_SCK ||
    *is_data_row_out = false;                                                                                        // | || [B.2.2] STP_INI ||
    *inner_out = omni_slice_empty();                                                                                 // | || [B.2.2] STP_IN0 ||
    *gutter_out = omni_slice_empty();                                                                                // | || [B.2.2] STP_GT0 ||
    return OMNI_SCAN_OK;                                                                                             // | || [B.2.2] STP_SRT ||
  }                                                                                                                  // | || [B.2.2] STP_ESK ||
  if (omni_parse_block_marker(inner, &bno)) {                                                                        // | || [B.2.2] STP_BLK ||
    if (bno != cur->next_block) {                                                                                    // | || [B.2.2] STP_BCK ||
      return OMNI_SCAN_ERR_WX_HALT;                                                                                  // | || [B.2.2] STP_BHL ||
    }                                                                                                                // | || [B.2.2] STP_EBC ||
    cur->cur_block = bno;                                                                                            // | || [B.2.2] STP_CB  ||
    cur->next_block = (uint8_t)(cur->next_block + 1U);                                                               // | || [B.2.2] STP_NB  ||
    cur->rmaj = 0U;                                                                                                  // | || [B.2.2] STP_RM0 ||
    cur->rmin = 0U;                                                                                                  // | || [B.2.2] STP_RN0 ||
    *is_data_row_out = false;                                                                                        // | || [B.2.2] STP_BI0 ||
    *inner_out = omni_slice_empty();                                                                                 // | || [B.2.2] STP_BN0 ||
    *gutter_out = omni_slice_empty();                                                                                // | || [B.2.2] STP_BG0 ||
    return OMNI_SCAN_OK;                                                                                             // | || [B.2.2] STP_BOK ||
  }                                                                                                                  // | || [B.2.2] STP_EBK ||
  if ((cur->cur_block == (uint8_t)OMNI_SCAN_VAULT_MIN_BLOCK)                                                         // | || [B.2.2] STP_WX1 ||
      && (OMNI_SLICE_CONTAINS_LIT(gutter, "wx_safe") || OMNI_SLICE_CONTAINS_LIT(gutter, "pure_data")                 // | || [B.2.2] STP_WX2 ||
          || OMNI_SLICE_CONTAINS_LIT(inner, "wx_safe"))) {                                                           // | || [B.2.2] STP_WX3 ||
    cur->wx_safe = true;                                                                                             // | || [B.2.2] STP_WXS ||
  }                                                                                                                  // | || [B.2.2] STP_EWX ||
  if (omni_parse_room_marker(inner, &tmaj, &tmin)) {                                                                 // | || [B.2.2] STP_RM  ||
    if (!omni_validate_tablet_room_row(inner)) {                                                                     // | || [B.2.2] STP_RRW ||
      return OMNI_SCAN_ERR_BOUNDS;                                                                                   // | || [B.2.2] STP_RBR ||
    }                                                                                                                // | || [B.2.2] STP_ERR ||
    if (!omni_room_matches_block(cur->cur_block, tmaj)) {                                                            // | || [B.2.2] STP_RMB ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.2.2] STP_RPR ||
    }                                                                                                                // | || [B.2.2] STP_EBM ||
    cur->rmaj = tmaj;                                                                                                // | || [B.2.2] STP_RMS ||
    cur->rmin = tmin;                                                                                                // | || [B.2.2] STP_RNS ||
    *is_data_row_out = false;                                                                                        // | || [B.2.2] STP_RI0 ||
    *inner_out = omni_slice_empty();                                                                                 // | || [B.2.2] STP_RN1 ||
    *gutter_out = omni_slice_empty();                                                                                // | || [B.2.2] STP_RG0 ||
    return OMNI_SCAN_OK;                                                                                             // | || [B.2.2] STP_ROK ||
  }                                                                                                                  // | || [B.2.2] STP_ERM ||
  *inner_out = inner;                                                                                                // | || [B.2.2] STP_OI  ||
  *gutter_out = gutter;                                                                                              // | || [B.2.2] STP_OG  ||
  *is_data_row_out = true;                                                                                           // | || [B.2.2] STP_OB  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.2.2] STP_OK  ||
}                                                                                                                    // | || [B.2.2] END_STP ||
/** @brief Verifies all 5 blocks closed cleanly and BLOCK 1 W^X passivity holds. */                                  // | || [B.2.2] DOC_FIN ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_tablet_vault_cursor_finish(                              // | || [B.2.2] FN_FIN1 ||
    const omnicode_tablet_vault_cursor_t *cur) OMNI_NOEXCEPT {                                                       // | || [B.2.2] FN_FIN2 ||
  if ((cur == OMNI_NULL) || (cur->next_block <= (uint8_t)OMNI_SCAN_VAULT_MAX_BLOCK)                                  // | || [B.2.2] FIN_CK1 ||
      || !cur->wx_safe) {                                                                                            // | || [B.2.2] FIN_CK2 ||
    return OMNI_SCAN_ERR_WX_HALT;                                                                                    // | || [B.2.2] FIN_HLT ||
  }                                                                                                                  // | || [B.2.2] FIN_EN  ||
  return OMNI_SCAN_OK;                                                                                               // | || [B.2.2] FIN_OK  ||
}                                                                                                                    // | || [B.2.2] END_FIN ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Twin-Rail Vault Policy Resolution & Policy-Aware Row Gate | Z=0 POLICY ]----------------------+ || [B.3] POLICY    ||
// || | DOC: WHAT - Builds 8B policy cards, joins Twin-Rail verdicts, resolves configs & evaluates rows under policy.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates runtime strict-143 vs quarantined legacy fallback without mutating caller sinks on error. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Validates WX_LOCK, STRICT_143/LEGACY mutex, and #! W^X before committing any resolved POD or slice. | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Policy Card Builders, Twin-Rail Meet Combinators & Config Validator ]------------------------------ | || [B.3.1] POL_BLD ||
/** @brief Return the compiled active Leaf 2 Scan Vault 8B policy card. */                                           // | || [B.3.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_scan_vault_cfg_t                                                               // | || [B.3.1] RET_DCF ||
omni_scan_vault_default_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.3.1] FN_DCF  ||
  const omnicode_scan_vault_cfg_t cfg = OMNI_SCAN_VAULT_DEFAULT_CFG;                                                 // | || [B.3.1] DCF_VAR ||
  return cfg;                                                                                                        // | || [B.3.1] DCF_RET ||
}                                                                                                                    // | || [B.3.1] END_DCF ||
/** @brief Return the pure strict-143 baseline survival fallback 8B policy card. */                                  // | || [B.3.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_scan_vault_cfg_t                                                               // | || [B.3.1] RET_FCF ||
omni_scan_vault_fallback_cfg(void) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] FN_FCF  ||
  const omnicode_scan_vault_cfg_t cfg = OMNI_SCAN_VAULT_FALLBACK_CFG;                                                // | || [B.3.1] FCF_VAR ||
  return cfg;                                                                                                        // | || [B.3.1] FCF_RET ||
}                                                                                                                    // | || [B.3.1] END_FCF ||
/** @brief Quad-state T4 lattice meet returning the stricter of two -SI vault statuses. */                           // | || [B.3.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status omni_scan_vault_t4_meet(                                // | || [B.3.1] FN_MT1  ||
    enum omnicode_scan_vault_status a, enum omnicode_scan_vault_status b) OMNI_NOEXCEPT {                            // | || [B.3.1] FN_MT2  ||
  if (((int)a <= (int)OMNI_SCAN_VAULT_HALT) || ((int)b <= (int)OMNI_SCAN_VAULT_HALT)) {                              // | || [B.3.1] MT_HLT  ||
    return OMNI_SCAN_VAULT_HALT;                                                                                     // | || [B.3.1] MT_RH   ||
  }                                                                                                                  // | || [B.3.1] MT_EH   ||
  if (((int)a == (int)OMNI_SCAN_VAULT_ROLLBACK) || ((int)b == (int)OMNI_SCAN_VAULT_ROLLBACK)) {                      // | || [B.3.1] MT_RBK  ||
    return OMNI_SCAN_VAULT_ROLLBACK;                                                                                 // | || [B.3.1] MT_RR   ||
  }                                                                                                                  // | || [B.3.1] MT_ER   ||
  if (((int)a == (int)OMNI_SCAN_VAULT_AWAIT) || ((int)b == (int)OMNI_SCAN_VAULT_AWAIT)) {                            // | || [B.3.1] MT_AWT  ||
    return OMNI_SCAN_VAULT_AWAIT;                                                                                    // | || [B.3.1] MT_RA   ||
  }                                                                                                                  // | || [B.3.1] MT_EA   ||
  return OMNI_SCAN_VAULT_PROCEED;                                                                                  // ==| || [B.3.1] MT_RET  ||
}                                                                                                                    // | || [B.3.1] END_MT  ||
/** @brief Validate an 8B Leaf 2 policy card (+1 strict-143, 0 narrow/legacy, -1/-2 reject). */                      // | || [B.3.1] DOC_VCF ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [B.3.1] RET_VCF ||
omni_scan_vault_validate_cfg(const omnicode_scan_vault_cfg_t *cfg) OMNI_NOEXCEPT {                                   // | || [B.3.1] FN_VCF  ||
  const uint8_t void8 = (uint8_t)OMNI_SCAN_VAULT_VOID_U8;                                                            // | || [B.3.1] VOID8   ||
  bool healthy;                                                                                                      // | || [B.3.1] VAR_HL  ||
  bool corridor_ok;                                                                                                  // | || [B.3.1] VAR_CR  ||
  bool nominal;                                                                                                      // | || [B.3.1] VAR_NM  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_SCAN_VAULT_ROLLBACK);                                                         // | || [B.3.1] VCF_NUL ||
  healthy = (cfg->version_tag != 0U)                                                                                 // | || [B.3.1] VCF_VD0 ||
      && (cfg->version_tag != OMNI_SCAN_VOID_REV32)                                                                  // | || [B.3.1] VCF_VD1 ||
      && (cfg->mode_mask != void8)                                                                                   // | || [B.3.1] VCF_VD2 ||
      && ((cfg->mode_mask & (uint8_t)OMNI_SCAN_VAULT_MODE_WX_LOCK) != 0U)                                            // | || [B.3.1] VCF_WX0 ||
      && (cfg->strict_143 != void8) && (cfg->allow_legacy_vault != void8)                                            // | || [B.3.1] VCF_VD3 ||
      && (cfg->max_block_pin != void8);                                                                              // | || [B.3.1] VCF_VD4 ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_SCAN_VAULT_HALT);                                                                 // | || [B.3.1] VCF_HL2 ||
  corridor_ok = (cfg->version_tag == (uint32_t)OMNI_SCAN_VAULT_INTERFACE_REV)                                        // | || [B.3.1] VCF_RV  ||
      && omni_scan_vault_mode_mask_valid(cfg->mode_mask)                                                             // | || [B.3.1] VCF_MD  ||
      && omni_scan_vault_policy_coherent(cfg->strict_143, cfg->allow_legacy_vault)                                   // | || [B.3.1] VCF_COH ||
      && (cfg->max_block_pin == (uint8_t)OMNI_SCAN_VAULT_MAX_BLOCK);                                                 // | || [B.3.1] VCF_BLK ||
  OMNI_THROW_IF(!corridor_ok, OMNI_SCAN_VAULT_ROLLBACK);                                                             // | || [B.3.1] VCF_RB  ||
  nominal = (cfg->mode_mask == (uint8_t)OMNI_SCAN_VAULT_MODE_ALL)                                                    // | || [B.3.1] VCF_NRW ||
      && (cfg->strict_143 != 0U) && (cfg->allow_legacy_vault == 0U);                                                 // | || [B.3.1] VCF_LEG ||
  OMNI_CLEAR_IF(nominal, OMNI_SCAN_VAULT_PROCEED);                                                                   // | || [B.3.1] VCF_OK  ||
  return OMNI_SCAN_VAULT_AWAIT;                                                                                    // ==| || [B.3.1] VCF_AW  ||
}                                                                                                                    // | || [B.3.1] END_VCF ||
// || | ---[ B.3.2: Atomic Config Resolver, Runtime Vault Row Gate & Protocol Selector ]------------------------------  | || [B.3.2] EVAL    ||
/** @brief Return true when src falls inside valid 2-bit provenance range (0..3). */                                 // | || [B.3.2] DOC_SV  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.3.2] RET_SV  ||
omni_scan_vault_source_is_valid(omnicode_scan_vault_source_t src) OMNI_NOEXCEPT {                                    // | || [B.3.2] FN_SV   ||
  return ((unsigned int)src <= (unsigned int)OMNI_SCAN_VAULT_SRC_CONFIG_DATA);                                     // ==| || [B.3.2] SV_RET  ||
}                                                                                                                    // | || [B.3.2] END_SV  ||
/** @brief Return true when src represents pure in-file survival fallback provenance (0). */                         // | || [B.3.2] DOC_SF  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.3.2] RET_SF  ||
omni_scan_vault_source_is_fallback(omnicode_scan_vault_source_t src) OMNI_NOEXCEPT {                                 // | || [B.3.2] FN_SF   ||
  return (src == OMNI_SCAN_VAULT_SRC_FALLBACK);                                                                    // ==| || [B.3.2] SF_RET  ||
}                                                                                                                    // | || [B.3.2] END_SF  ||
/** @brief Return true when src carries the config-layer provenance bit (bit 0: 1 or 3). */                          // | || [B.3.2] DOC_SC  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.3.2] RET_SC  ||
omni_scan_vault_source_has_config(omnicode_scan_vault_source_t src) OMNI_NOEXCEPT {                                  // | || [B.3.2] FN_SC   ||
  return omni_scan_vault_source_is_valid(src)                                                                        // | || [B.3.2] SC_VLD  ||
      && (((unsigned int)src & (unsigned int)OMNI_SCAN_VAULT_SRC_CONFIG) != 0U);                                   // ==| || [B.3.2] SC_RET  ||
}                                                                                                                    // | || [B.3.2] END_SC  ||
/** @brief Return true when src carries the data-layer provenance bit (bit 1: 2 or 3). */                            // | || [B.3.2] DOC_SD  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.3.2] RET_SD  ||
omni_scan_vault_source_has_data(omnicode_scan_vault_source_t src) OMNI_NOEXCEPT {                                    // | || [B.3.2] FN_SD   ||
  return omni_scan_vault_source_is_valid(src)                                                                        // | || [B.3.2] SD_VLD  ||
      && (((unsigned int)src & (unsigned int)OMNI_SCAN_VAULT_SRC_DATA) != 0U);                                     // ==| || [B.3.2] SD_RET  ||
}                                                                                                                    // | || [B.3.2] END_SD  ||
/** @brief Resolve Leaf 2 policy card with explicit 2-bit provenance mask (0..3) atomically. */                      // | || [B.3.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status omni_scan_vault_resolve_cfg_from(                       // | || [B.3.2] FN_RF1  ||
    const omnicode_scan_vault_cfg_t *OMNI_RESTRICT cfg,                                                              // | || [B.3.2] FN_RF2  ||
    omnicode_scan_vault_source_t caller_src,                                                                         // | || [B.3.2] FN_RFS  ||
    omnicode_scan_vault_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [B.3.2] FN_RF3  ||
    omnicode_scan_vault_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                             // | || [B.3.2] FN_RF4  ||
  omnicode_scan_vault_cfg_t chosen = OMNI_SCAN_VAULT_DEFAULT_CFG;                                                    // | || [B.3.2] RCF_CH  ||
  omnicode_scan_vault_source_t src = OMNI_SCAN_VAULT_SRC_FALLBACK;                                                   // | || [B.3.2] RCF_SR  ||
  enum omnicode_scan_vault_status st;                                                                                // | || [B.3.2] RCF_ST  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.3.2] RCF_NL  ||
    src = (OMNI_SCAN_VAULT_CFG_INJECTED != 0)                                                                        // | || [B.3.2] RCF_INJ ||
        ? OMNI_SCAN_VAULT_SRC_CONFIG : OMNI_SCAN_VAULT_SRC_FALLBACK;                                                 // | || [B.3.2] RCF_FLB ||
    st = omni_scan_vault_t4_meet(omni_scan_vault_validate_cfg(&chosen), OMNI_SCAN_VAULT_AWAIT);                      // | || [B.3.2] RCF_AW  ||
  } else {                                                                                                           // | || [B.3.2] RCF_EX  ||
    chosen = *cfg;                                                                                                   // | || [B.3.2] RCF_CP  ||
    st = omni_scan_vault_validate_cfg(&chosen);                                                                      // | || [B.3.2] RCF_VL  ||
  }                                                                                                                  // | || [B.3.2] RCF_E1  ||
  if ((out_cfg == OMNI_NULL) || !omni_scan_vault_source_is_valid(caller_src)) {                                      // | || [B.3.2] RCF_ONL ||
    return omni_scan_vault_t4_meet(st, OMNI_SCAN_VAULT_ROLLBACK);                                                    // | || [B.3.2] RCF_ORB ||
  }                                                                                                                  // | || [B.3.2] RCF_E2  ||
  if (st < OMNI_SCAN_VAULT_AWAIT) {                                                                                  // | || [B.3.2] RCF_BAD ||
    return st;                                                                                                       // | || [B.3.2] RCF_BRT ||
  }                                                                                                                  // | || [B.3.2] RCF_E3  ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.3.2] RCF_DT0 ||
    if (caller_src == OMNI_SCAN_VAULT_SRC_FALLBACK) {                                                                // | || [B.3.2] RCF_DT1 ||
      src = OMNI_SCAN_VAULT_SRC_DATA;                                                                                // | || [B.3.2] RCF_DT2 ||
    } else {                                                                                                         // | || [B.3.2] RCF_DT3 ||
      src = caller_src;                                                                                              // | || [B.3.2] RCF_DT4 ||
    }                                                                                                                // | || [B.3.2] RCF_DT5 ||
  }                                                                                                                  // | || [B.3.2] RCF_DT6 ||
  if ((cfg != OMNI_NULL) && omni_scan_vault_source_has_config(src)) {                                                // | || [B.3.2] RCF_CF1 ||
    st = omni_scan_vault_t4_meet(st, OMNI_SCAN_VAULT_AWAIT);                                                         // | || [B.3.2] RCF_CF2 ||
  }                                                                                                                  // | || [B.3.2] RCF_CFE ||
  *out_cfg = chosen;                                                                                                 // | || [B.3.2] RCF_WC  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.3.2] RCF_WS  ||
  return st;                                                                                                       // ==| || [B.3.2] RCF_OK  ||
}                                                                                                                    // | || [B.3.2] END_RF  ||
/** @brief Atomically resolve caller or default Leaf 2 policy card without mutating sinks on err. */                 // | || [B.3.2] DOC_RCF ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status omni_scan_vault_resolve_cfg(                            // | || [B.3.2] FN_RCF1 ||
    const omnicode_scan_vault_cfg_t *OMNI_RESTRICT cfg,                                                              // | || [B.3.2] FN_RCF2 ||
    omnicode_scan_vault_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [B.3.2] FN_RCF3 ||
    omnicode_scan_vault_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                             // | || [B.3.2] FN_RCF4 ||
  return omni_scan_vault_resolve_cfg_from(cfg, OMNI_SCAN_VAULT_SRC_DATA, out_cfg, out_src);                        // ==| || [B.3.2] RCF_DL  ||
}                                                                                                                    // | || [B.3.2] END_RCF ||
/** @brief Policy-aware runtime row collider (+1 143 body, 0 border/legacy, -1/-2 reject). */                        // | || [B.3.2] DOC_EVR ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status omni_scan_vault_eval_row(                               // | || [B.3.2] FN_EVR1 ||
    const omnicode_scan_vault_cfg_t *cfg, omni_slice_t line, size_t line_no,                                         // | || [B.3.2] FN_EVR2 ||
    omni_slice_t *inner_out, omni_slice_t *gutter_out, bool *is_body_out) OMNI_NOEXCEPT {                            // | || [B.3.2] FN_EVR3 ||
  omnicode_scan_vault_cfg_t resolved;                                                                                // | || [B.3.2] EVR_RES ||
  enum omnicode_scan_vault_status cst;                                                                               // | || [B.3.2] EVR_CST ||
  enum omnicode_scan_status rst;                                                                                     // | || [B.3.2] EVR_RST ||
  if ((line_no == 1U) && (line.ptr != OMNI_NULL) && omni_slice_has_shebang(line)) {                                  // | || [B.3.2] EVR_WX1 ||
    return OMNI_SCAN_VAULT_HALT;                                                                                     // | || [B.3.2] EVR_HLT ||
  }                                                                                                                  // | || [B.3.2] EVR_EWX ||
  cst = omni_scan_vault_resolve_cfg(cfg, &resolved, (omnicode_scan_vault_source_t *)OMNI_NULL);                      // | || [B.3.2] EVR_RCF ||
  if (cst < OMNI_SCAN_VAULT_AWAIT) {                                                                                 // | || [B.3.2] EVR_CB  ||
    return cst;                                                                                                      // | || [B.3.2] EVR_CRT ||
  }                                                                                                                  // | || [B.3.2] EVR_EC  ||
  if ((line.ptr == OMNI_NULL) || (inner_out == OMNI_NULL) || (gutter_out == OMNI_NULL)                               // | || [B.3.2] EVR_N1  ||
      || (is_body_out == OMNI_NULL)) {                                                                               // | || [B.3.2] EVR_N2  ||
    return OMNI_SCAN_VAULT_ROLLBACK;                                                                                 // | || [B.3.2] EVR_NRB ||
  }                                                                                                                  // | || [B.3.2] EVR_EN  ||
  if (omni_scan_types_eval_vault_cols(                                                                               // | || [B.3.2] EVR_WD1 ||
          line.len, (resolved.allow_legacy_vault != 0U) && (resolved.strict_143 == 0U))                              // | || [B.3.2] EVR_WD2 ||
      < OMNI_SCAN_TYPES_AWAIT) {                                                                                     // | || [B.3.2] EVR_WD3 ||
    return OMNI_SCAN_VAULT_ROLLBACK;                                                                                 // | || [B.3.2] EVR_WDB ||
  }                                                                                                                  // | || [B.3.2] EVR_EWD ||
  if (line.len == (size_t)OMNI_TABLET_VAULT_COLS) {                                                                  // | || [B.3.2] EVR_143 ||
    rst = omni_collide_wide_tablet_row(line, (size_t)OMNI_TABLET_VAULT_COLS,                                         // | || [B.3.2] EVR_C1  ||
        (size_t)OMNI_TABLET_PILLAR_IDX, inner_out, gutter_out, is_body_out);                                         // | || [B.3.2] EVR_C2  ||
    if (rst != OMNI_SCAN_OK) { return OMNI_SCAN_VAULT_ROLLBACK; }                                                    // | || [B.3.2] EVR_CRB ||
    return omni_scan_vault_t4_meet(                                                                                  // | || [B.3.2] EVR_CK1 ||
        cst, (*is_body_out) ? OMNI_SCAN_VAULT_PROCEED : OMNI_SCAN_VAULT_AWAIT);                                      // | || [B.3.2] EVR_CK2 ||
  }                                                                                                                  // | || [B.3.2] EVR_E43 ||
  if ((resolved.allow_legacy_vault != 0U) && (resolved.strict_143 == 0U)) {                                          // | || [B.3.2] EVR_LEG ||
    if (line.len == (size_t)OMNI_TABLET_TRANSITIONAL_COLS) {                                                         // | || [B.3.2] EVR_140 ||
      rst = omni_collide_wide_tablet_row(line, (size_t)OMNI_TABLET_TRANSITIONAL_COLS,                                // | || [B.3.2] EVR_T1  ||
          (size_t)OMNI_TABLET_TRANSITIONAL_PILLAR_IDX, inner_out, gutter_out, is_body_out);                          // | || [B.3.2] EVR_T2  ||
      return (rst == OMNI_SCAN_OK) ? OMNI_SCAN_VAULT_AWAIT : OMNI_SCAN_VAULT_ROLLBACK;                               // | || [B.3.2] EVR_TR  ||
    }                                                                                                                // | || [B.3.2] EVR_E40 ||
    if (line.len == (size_t)OMNI_TABLET_LEGACY_COLS) {                                                               // | || [B.3.2] EVR_100 ||
      rst = omni_collide_legacy100_tablet_row_(line, inner_out, gutter_out, is_body_out);                            // | || [B.3.2] EVR_L1  ||
      return (rst == OMNI_SCAN_OK) ? OMNI_SCAN_VAULT_AWAIT : OMNI_SCAN_VAULT_ROLLBACK;                               // | || [B.3.2] EVR_LR  ||
    }                                                                                                                // | || [B.3.2] EVR_E00 ||
  }                                                                                                                  // | || [B.3.2] EVR_ELG ||
  return OMNI_SCAN_VAULT_ROLLBACK;                                                                                   // | || [B.3.2] EVR_END ||
}                                                                                                                    // | || [B.3.2] END_EVR ||
/** @brief Evaluate pure quad-state T4 scan vault status (+1/0/-1/-2) over optional policy cfg. */                   // | || [B.3.2] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [B.3.2] RET_PRO ||
omni_scan_vault_protocol_status(const omnicode_scan_vault_cfg_t *probe_cfg) OMNI_NOEXCEPT {                          // | || [B.3.2] FN_PRO  ||
  omnicode_scan_vault_cfg_t resolved;                                                                                // | || [B.3.2] CFG_LOC ||
  omnicode_scan_vault_source_t src;                                                                                  // | || [B.3.2] SRC_LOC ||
  return omni_scan_vault_resolve_cfg(probe_cfg, &resolved, &src);                                                  // ==| || [B.3.2] COMPOSE ||
}                                                                                                                    // | || [B.3.2] END_PRO ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Cleans TOML comments, inspects double-walled 143-col tablet frames, splits piped cells : || [B.4] HUMAN     ||
// ||   :   only when the column count is exact, and marches BLOCK 1..5 in order without touching memory on failure.    : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-space freestanding collider & cursor engine (14 preserved legacy : || [B.4] ENGINE    ||
// ||   :   helpers + Twin-Rail policy resolver & eval_row) over scan/parse.h, yielding cleanly to Block 4 DAR checks.  : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Scan Vault 4x4 Bench   | [Z:+1] AUDIT    || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Scan Vault 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]---+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header   : Freestanding Floor 2B Leaf 2 DAR cell (10 static pins + 1 wire + 4x4 runtime proofs).   | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   : 10 OMNI_STATIC_ASSERT pins + sec1 nominal collider, TOML, room & 5-block cursor check.  | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] : sec2 fault-inversion (#! W^X, conflict, void) + 5 atomic Validate-Before-Write canaries.| || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    : OMNI_TRIPWIRE + single-pass policy gate + preserved omni_scan_vault_triad_gate(line).   | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   : Runtime eval_row (+1/0/-1/-2) & gate edges + DAR_MAP 1..4 (scan.toml 0x024D..0x0252).   | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    : Twin-Rail CPI-<->-SI transducers, Frontier-Tip 0x03 clarity & VALID/SOUND Proof Sheet.  | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      : Dual-Audience WHY & @audit_contract yielding across AUDIT --> CLOSING cleanly.          | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Calipers & Nominal Vault Bench) | Z=0 ALWAYS_PASS ]--------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time ABI/policy pins & proves nominal TOML, 143-col collider, room & cursor pass.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops POD drift, baton mismatch, or STRICT_143/LEGACY conflict before Block 5 emits baton 0x07.     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 emits 10 OMNI_STATIC_ASSERT pins; A.1.2 runs zero-heap sec1 nominal collider & cursor suite.  | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (10 pins & nominal collider/cursor clear) | 0=AWAIT (hold) | -1=ROLLBACK | NULL=HALT    | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Ten Compile-Time Revision, Geometry, POD, Baton & Policy-Mutex Calipers ]-------------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P1_A    ||
    OMNI_SCAN_VAULT_INTERFACE_REV == OMNI_U_CONST(5),                                                                // | || [A.1.1] P1_B    ||
    scan_vault_rev5_pin, "Floor 2B scan/vault.h ABI must stay pinned to Rev 5"                                       // | || [A.1.1] P1_C    ||
);                                                                                                                 // ==| || [A.1.1] P1_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P2_A    ||
    (OMNI_SCAN_VAULT_MIN_BLOCK == OMNI_U_CONST(1))                                                                   // | || [A.1.1] P2_B1   ||
        && (OMNI_SCAN_VAULT_MAX_BLOCK == OMNI_U_CONST(5)),                                                           // | || [A.1.1] P2_B2   ||
    scan_vault_blk_range_pin, "Vault cursor block corridor must span BLOCK 1..5"                                     // | || [A.1.1] P2_C    ||
);                                                                                                                 // ==| || [A.1.1] P2_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P3_A    ||
    (OMNI_TABLET_VAULT_COLS == OMNI_U_CONST(143)) && (OMNI_TABLET_PILLAR_IDX == OMNI_U_CONST(122))                   // | || [A.1.1] P3_B1   ||
        && (OMNI_TABLET_LEGACY_COLS == OMNI_U_CONST(100)),                                                           // | || [A.1.1] P3_B2   ||
    scan_vault_geom_pin, "Option A 143-col, pillar 122 & legacy 100-col pins must hold"                              // | || [A.1.1] P3_C    ||
);                                                                                                                 // ==| || [A.1.1] P3_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P4_A    ||
    sizeof(omnicode_scan_vault_cfg_t) == (size_t)OMNI_SCAN_VAULT_CFG_BYTES,                                          // | || [A.1.1] P4_B    ||
    scan_vault_cfg_8b_pin, "omnicode_scan_vault_cfg_t must remain exact 8 bytes"                                     // | || [A.1.1] P4_C    ||
);                                                                                                                 // ==| || [A.1.1] P4_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P5_A    ||
    sizeof(omnicode_scan_vault_flight_card_t) == (size_t)OMNI_SCAN_VAULT_FLIGHT_CARD_BYTES,                          // | || [A.1.1] P5_B    ||
    scan_vault_fc_20b_pin, "omnicode_scan_vault_flight_card_t must remain exact 20 bytes"                            // | || [A.1.1] P5_C    ||
);                                                                                                                 // ==| || [A.1.1] P5_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P6_A    ||
    (OMNI_SCAN_VAULT_CUMULATIVE_MASK == OMNI_U_CONST(0x07))                                                          // | || [A.1.1] P6_B1   ||
        && (OMNI_SCAN_VAULT_BATON_BIT == OMNI_SCAN_VAULT_LEAF_BIT)                                                   // | || [A.1.1] P6_BB   ||
        && (OMNI_SCAN_VAULT_BATON_MASK == OMNI_U_CONST(0x07)),                                                       // | || [A.1.1] P6_B2   ||
    scan_vault_baton_07_pin, "Floor 2B Leaf 2 cumulative baton mask must lock 0x07"                                  // | || [A.1.1] P6_C    ||
);                                                                                                                 // ==| || [A.1.1] P6_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P7_A    ||
    (OMNI_SCAN_VAULT_UPSTREAM_PARSE_MASK | OMNI_SCAN_VAULT_LEAF_BIT)                                                 // | || [A.1.1] P7_B1   ||
        == OMNI_SCAN_VAULT_CUMULATIVE_MASK,                                                                          // | || [A.1.1] P7_B2   ||
    scan_vault_dag_pin, "Leaf 2 baton 0x04 must combine with Leaf 0..1 0x03 to form 0x07"                            // | || [A.1.1] P7_C    ||
);                                                                                                                 // ==| || [A.1.1] P7_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P8_A    ||
    ((OMNI_SCAN_VAULT_STRICT_143 == 0) || (OMNI_SCAN_VAULT_STRICT_143 == 1))                                         // | || [A.1.1] P8_B1   ||
        && ((OMNI_SCAN_ALLOW_LEGACY_VAULT == 0) || (OMNI_SCAN_ALLOW_LEGACY_VAULT == 1))                              // | || [A.1.1] P8_B2   ||
        && !((OMNI_SCAN_VAULT_STRICT_143 == 1) && (OMNI_SCAN_ALLOW_LEGACY_VAULT == 1)),                              // | || [A.1.1] P8_B3   ||
    scan_vault_policy_pin, "Strict 143-col mode & legacy vault fallback are mutually exclusive"                      // | || [A.1.1] P8_C    ||
);                                                                                                                 // ==| || [A.1.1] P8_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P9_A    ||
    ((OMNI_SCAN_VAULT_DEF_MODE_MASK & OMNI_SCAN_VAULT_MODE_WX_LOCK) != OMNI_U_CONST(0))                              // | || [A.1.1] P9_B1   ||
        && (OMNI_SCAN_VAULT_DEF_MODE_MASK <= OMNI_SCAN_VAULT_MODE_ALL),                                              // | || [A.1.1] P9_B2   ||
    scan_vault_wx_mode_pin, "Leaf 2 mode mask must stay in [0x08..0x0F] with WX_LOCK armed"                          // | || [A.1.1] P9_C    ||
);                                                                                                                 // ==| || [A.1.1] P9_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P10_A   ||
    (OMNI_SCAN_VAULT_HELPER_COUNT == OMNI_U_CONST(14))                                                               // | || [A.1.1] P10_B   ||
        && (OMNI_SCAN_VAULT_SRC_FALLBACK == 0)                                                                       // | || [A.1.1] P10_S0  ||
        && ((OMNI_SCAN_VAULT_SRC_CONFIG | OMNI_SCAN_VAULT_SRC_DATA)                                                  // | || [A.1.1] P10_S1  ||
            == OMNI_SCAN_VAULT_SRC_CONFIG_DATA),                                                                     // | || [A.1.1] P10_S2  ||
    scan_vault_hlpr_pin, "Leaf 2 must preserve 14 helpers & 2-bit provenance mask (0..3)"                            // | || [A.1.1] P10_C   ||
);                                                                                                                 // ==| || [A.1.1] P10_E   ||
// || | ---[ A.1.2: Section 1 Live Nominal Vault Collider, Pipe Split, Room & 5-Block Cursor Check ]------------------  | || [A.1.2] SEC1    ||
/** @brief Section 1 Always Pass: verifies nominal TOML, 143-col collider, pipes, room & cursor. */                  // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [A.1.2] RET_S1  ||
omni_scan_vault_sec1_always_pass(bool allow_proceed) OMNI_NOEXCEPT {                                                 // | || [A.1.2] FN_S1   ||
  const omnicode_scan_vault_cfg_t dcfg = omni_scan_vault_default_cfg();                                              // | || [A.1.2] S1_DCF  ||
  const omnicode_scan_vault_cfg_t fcfg = omni_scan_vault_fallback_cfg();                                             // | || [A.1.2] S1_FCF  ||
  const omni_slice_t skv = OMNI_SLICE_LIT("key = \"a#b\" # drop");                                                   // | || [A.1.2] S1_KV   ||
  const omni_slice_t squ = OMNI_SLICE_LIT(" \"vault\" ");                                                            // | || [A.1.2] S1_QU   ||
  const omni_slice_t spip = OMNI_SLICE_LIT(" | alpha | beta | gamma | ");                                            // | || [A.1.2] S1_PIP  ||
  const omni_slice_t sgut = OMNI_SLICE_LIT(" [B.1] TAG ");                                                           // | || [A.1.2] S1_GUT  ||
  const omni_slice_t srm = OMNI_SLICE_LIT(" +---[ ROOM 3.2: DATA ] ");                                               // | || [A.1.2] S1_SRM  ||
  const char *bmk = "BLOCK 1:";                                                                                      // | || [A.1.2] S1_BMK  ||
  const char *wxs = "wx_safe";                                                                                       // | || [A.1.2] S1_WXS  ||
  char buf[OMNI_TABLET_VAULT_COLS];                                                                                  // | || [A.1.2] S1_BUF  ||
  omni_slice_t cells[3];                                                                                             // | || [A.1.2] S1_CLS  ||
  omni_slice_t srow;                                                                                                 // | || [A.1.2] S1_SRW  ||
  omni_slice_t inn = omni_slice_empty();                                                                             // | || [A.1.2] S1_INN  ||
  omni_slice_t gut = omni_slice_empty();                                                                             // | || [A.1.2] S1_GOU  ||
  omni_slice_t unq = omni_slice_empty();                                                                             // | || [A.1.2] S1_UNQ  ||
  omni_slice_t tag = omni_slice_empty();                                                                             // | || [A.1.2] S1_TAG  ||
  omnicode_tablet_vault_cursor_t cur;                                                                                // | || [A.1.2] S1_CUR  ||
  bool is_body = true;                                                                                               // | || [A.1.2] S1_BDY  ||
  uint8_t maj = 0U;                                                                                                  // | || [A.1.2] S1_MAJ  ||
  uint8_t minv = 0U;                                                                                                 // | || [A.1.2] S1_MIN  ||
  size_t i = 0U;                                                                                                     // | || [A.1.2] S1_I    ||
  size_t bi = 0U;                                                                                                    // | || [A.1.2] S1_BI   ||
  bool cur_ok = true;                                                                                                // | || [A.1.2] S1_COK  ||
  const enum omnicode_scan_vault_status d_st = omni_scan_vault_validate_cfg(&dcfg);                                  // | || [A.1.2] S1_DST  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.1.2] S1_TP1  ||
      ((uint32_t)OMNI_SCAN_PARSE_SEALED != 0U) && (d_st != OMNI_SCAN_VAULT_HALT),                                    // | || [A.1.2] S1_TP2  ||
      OMNI_SCAN_VAULT_HALT);                                                                                         // | || [A.1.2] S1_TP3  ||
  if ((omni_popcount32((uint32_t)OMNI_SCAN_VAULT_CUMULATIVE_MASK) != 3U)                                             // | || [A.1.2] S1_PC   ||
      || (d_st < OMNI_SCAN_VAULT_AWAIT)                                                                              // | || [A.1.2] S1_DC   ||
      || (omni_scan_vault_validate_cfg(&fcfg) != OMNI_SCAN_VAULT_PROCEED)) {                                         // | || [A.1.2] S1_FC   ||
    return OMNI_SCAN_VAULT_ROLLBACK;                                                                                 // | || [A.1.2] S1_R0   ||
  }                                                                                                                  // | || [A.1.2] S1_E0   ||
  if (!omni_slice_eq(omni_strip_toml_comment(skv), "key = \"a#b\"")                                                  // | || [A.1.2] S1_T1   ||
      || !omni_unquote_toml(squ, &unq) || !omni_slice_eq(unq, "vault")                                               // | || [A.1.2] S1_T2   ||
      || !omni_split_pipes(spip, cells, 3U) || !omni_slice_eq(cells[0], "alpha")                                     // | || [A.1.2] S1_T3   ||
      || !omni_slice_eq(cells[2], "gamma")                                                                           // | || [A.1.2] S1_T4   ||
      || !omni_extract_gutter_bracket(sgut, &tag) || !omni_slice_eq(tag, "B.1")                                      // | || [A.1.2] S1_T5   ||
      || !omni_parse_room_marker(srm, &maj, &minv) || (maj != 3U) || (minv != 2U)                                    // | || [A.1.2] S1_T6   ||
      || !omni_room_matches_block(3U, 3U)) {                                                                         // | || [A.1.2] S1_T7   ||
    return OMNI_SCAN_VAULT_ROLLBACK;                                                                                 // | || [A.1.2] S1_R1   ||
  }                                                                                                                  // | || [A.1.2] S1_E1   ||
  for (i = 0U; i < (size_t)OMNI_TABLET_VAULT_COLS; ++i) { buf[i] = OMNI_SCAN_VAULT_BORDER_FILL_CH; }                 // | || [A.1.2] S1_CL   ||
  buf[0] = OMNI_SCAN_VAULT_BORDER_CORNER_CH;                                                                         // | || [A.1.2] S1_C0   ||
  buf[OMNI_TABLET_VAULT_COLS - 1U] = OMNI_SCAN_VAULT_BORDER_CORNER_CH;                                               // | || [A.1.2] S1_CR   ||
  srow.ptr = buf;                                                                                                    // | || [A.1.2] S1_SP   ||
  srow.len = sizeof(buf);                                                                                            // | || [A.1.2] S1_SL   ||
  if ((omni_validate_tablet_row(srow, 1U, &inn, &gut, &is_body) != OMNI_SCAN_OK) || is_body) {                       // | || [A.1.2] S1_BDR  ||
    return OMNI_SCAN_VAULT_ROLLBACK;                                                                                 // | || [A.1.2] S1_R2   ||
  }                                                                                                                  // | || [A.1.2] S1_E2   ||
  for (i = 0U; i < (size_t)OMNI_TABLET_VAULT_COLS; ++i) { buf[i] = ' '; }                                            // | || [A.1.2] S1_SPB  ||
  buf[0] = '|'; buf[1] = '|';                                                                                        // | || [A.1.2] S1_WL   ||
  buf[OMNI_TABLET_PILLAR_IDX] = '|'; buf[OMNI_TABLET_PILLAR_IDX + 1U] = '|';                                         // | || [A.1.2] S1_PL   ||
  buf[OMNI_TABLET_VAULT_COLS - 2U] = '|'; buf[OMNI_TABLET_VAULT_COLS - 1U] = '|';                                    // | || [A.1.2] S1_WR   ||
  if ((omni_validate_tablet_row(srow, 2U, &inn, &gut, &is_body) != OMNI_SCAN_OK)                                     // | || [A.1.2] S1_BD1  ||
      || !is_body || !omni_validate_tablet_room_row(inn)) {                                                          // | || [A.1.2] S1_BD2  ||
    return OMNI_SCAN_VAULT_ROLLBACK;                                                                                 // | || [A.1.2] S1_R3   ||
  }                                                                                                                  // | || [A.1.2] S1_E3   ||
  for (i = 0U; i < 8U; ++i) { buf[3U + i] = bmk[i]; }                                                                // | || [A.1.2] S1_CPB  ||
  for (i = 0U; i < 7U; ++i) { buf[OMNI_TABLET_PILLAR_IDX + 3U + i] = wxs[i]; }                                       // | || [A.1.2] S1_CPW  ||
  omni_tablet_vault_cursor_init(&cur);                                                                               // | || [A.1.2] S1_CIN  ||
  if ((cur.next_block != 1U) || cur.wx_safe) {                                                                       // | || [A.1.2] S1_CI2  ||
    return OMNI_SCAN_VAULT_ROLLBACK;                                                                                 // | || [A.1.2] S1_R4   ||
  }                                                                                                                  // | || [A.1.2] S1_E4   ||
  for (bi = 1U; bi <= (size_t)OMNI_SCAN_VAULT_MAX_BLOCK; ++bi) {                                                     // | || [A.1.2] S1_LP   ||
    bool is_data = false;                                                                                            // | || [A.1.2] S1_DAT  ||
    buf[9] = (char)('0' + bi);                                                                                       // | || [A.1.2] S1_DIG  ||
    if ((omni_tablet_vault_cursor_step(&cur, srow, bi, &inn, &gut, &is_data) != OMNI_SCAN_OK)                        // | || [A.1.2] S1_ST1A ||
        || is_data) {                                                                                                // | || [A.1.2] S1_ST1B ||
      cur_ok = false;                                                                                                // | || [A.1.2] S1_CF1  ||
    }                                                                                                                // | || [A.1.2] S1_SE1  ||
    if (bi == 1U) {                                                                                                  // | || [A.1.2] S1_B1   ||
      buf[3] = 'd';                                                                                                  // | || [A.1.2] S1_DT1  ||
      if ((omni_tablet_vault_cursor_step(&cur, srow, 99U, &inn, &gut, &is_data) != OMNI_SCAN_OK)                     // | || [A.1.2] S1_DT2  ||
          || !is_data || !cur.wx_safe) {                                                                             // | || [A.1.2] S1_DT3  ||
        cur_ok = false;                                                                                              // | || [A.1.2] S1_CF2  ||
      }                                                                                                              // | || [A.1.2] S1_DTE  ||
      buf[3] = 'B';                                                                                                  // | || [A.1.2] S1_DT4  ||
    }                                                                                                                // | || [A.1.2] S1_EB1  ||
  }                                                                                                                  // | || [A.1.2] S1_ELP  ||
  if (!cur_ok || (omni_tablet_vault_cursor_finish(&cur) != OMNI_SCAN_OK)) {                                          // | || [A.1.2] S1_FIN  ||
    return OMNI_SCAN_VAULT_ROLLBACK;                                                                                 // | || [A.1.2] S1_R5   ||
  }                                                                                                                  // | || [A.1.2] S1_E5   ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.1.2] S1_OK1  ||
      allow_proceed || (OMNI_SCAN_VAULT_CFG_INJECTED == 0),                                                          // | || [A.1.2] S1_OK2  ||
      OMNI_SCAN_VAULT_PROCEED, OMNI_SCAN_VAULT_AWAIT);                                                             // ==| || [A.1.2] S1_OK   ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion & Atomic Sink Canaries) | Z=0 NEVER_FAIL ]----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void, WX_LOCK disarm, #! shebang, policy conflict & 5 atomic non-mutation sink canaries.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves every failure path halts/rolls back deterministically without mutating caller stack memory.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs sec2_never_fail(), T4 self-audit meet & preserved Leaf 2 bool omni_scan_vault_self_audit.| || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (all traps & canaries clear) | 0=AWAIT (N/A) | -1=ROLLBACK (trap leak) | NULL=HALT      | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Fault-Inversion Matrix, 5 Sink-Guard Canaries & Preserved Bool Self-Audit Bridge ]----------------- | || [A.2.1] SEC2    ||
/** @brief Section 2 Never Fail: proves void/WX/#! halts, conflict rollbacks & atomic sinks hold. */                 // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [A.2.1] RET_S2  ||
omni_scan_vault_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                // | || [A.2.1] FN_S2   ||
  const omnicode_scan_vault_cfg_t bad_zrv = {0U, 0x0FU, 1U, 0U, 5U};                                                 // | || [A.2.1] S2_ZRV  ||
  const omnicode_scan_vault_cfg_t bad_vs = {5U, 0x0FU, OMNI_SCAN_VAULT_VOID_U8, 0U, 5U};                             // | || [A.2.1] S2_VS   ||
  const omnicode_scan_vault_cfg_t bad_vd1 = {OMNI_SCAN_VOID_REV32, 0x0FU, 1U, 0U, 5U};                               // | || [A.2.1] S2_VD1  ||
  const omnicode_scan_vault_cfg_t bad_vd2 = {5U, OMNI_SCAN_VAULT_VOID_U8, 1U, 0U, 5U};                               // | || [A.2.1] S2_VD2  ||
  const omnicode_scan_vault_cfg_t bad_wx = {5U, OMNI_SCAN_VAULT_POISON_NO_WX_MASK, 1U, 0U, 5U};                      // | || [A.2.1] S2_WX   ||
  const omnicode_scan_vault_cfg_t bad_rev = {OMNI_SCAN_VAULT_POISON_REV, 0x0FU, 1U, 0U, 5U};                         // | || [A.2.1] S2_REV  ||
  const omnicode_scan_vault_cfg_t bad_hi = {5U, OMNI_SCAN_VAULT_POISON_HIGH_MASK, 1U, 0U, 5U};                       // | || [A.2.1] S2_HI   ||
  const omnicode_scan_vault_cfg_t bad_mtx = {5U, 0x0FU, 1U, 1U, 5U};                                                 // | || [A.2.1] S2_MTX  ||
  const omnicode_scan_vault_cfg_t bad_b2 = {5U, 0x0FU, OMNI_SCAN_VAULT_POISON_BOOL2, 0U, 5U};                        // | || [A.2.1] S2_B2   ||
  const omnicode_scan_vault_cfg_t bad_blk = {5U, 0x0FU, 1U, 0U, OMNI_SCAN_VAULT_POISON_BLOCK4};                      // | || [A.2.1] S2_BLK  ||
  const omni_slice_t shb = OMNI_SLICE_LIT("#!/bin/sh");                                                              // | || [A.2.1] S2_SHB  ||
  const omni_slice_t bad_unq = OMNI_SLICE_LIT("unquoted");                                                           // | || [A.2.1] S2_UNQ  ||
  const omni_slice_t two_pip = OMNI_SLICE_LIT("| one | two |");                                                      // | || [A.2.1] S2_PIP  ||
  const omni_slice_t bad_rm = OMNI_SLICE_LIT("| ROOM 3.x:");                                                         // | || [A.2.1] S2_BRM  ||
  const omni_slice_t cny_sl = OMNI_SLICE_LIT("CANARY");                                                              // | || [A.2.1] S2_CSL  ||
  omnicode_scan_vault_cfg_t cny_cfg = {OMNI_SCAN_VAULT_PROBE_CANARY_REV, 0x0FU, 1U, 0U, 5U};                         // | || [A.2.1] S2_CCF  ||
  omnicode_scan_vault_source_t cny_src = OMNI_SCAN_VAULT_SRC_DATA;                                                   // | || [A.2.1] S2_CSR  ||
  omni_slice_t pcells[3];                                                                                            // | || [A.2.1] S2_PCL  ||
  omni_slice_t out_u = cny_sl;                                                                                       // | || [A.2.1] S2_OU   ||
  omni_slice_t out_i = cny_sl;                                                                                       // | || [A.2.1] S2_OI   ||
  omni_slice_t out_g = cny_sl;                                                                                       // | || [A.2.1] S2_OG   ||
  bool out_b = true;                                                                                                 // | || [A.2.1] S2_OB   ||
  uint8_t cny_maj = OMNI_SCAN_VAULT_PROBE_CANARY_U8;                                                                 // | || [A.2.1] S2_CMJ  ||
  uint8_t cny_min = OMNI_SCAN_VAULT_PROBE_CANARY_U8;                                                                 // | || [A.2.1] S2_CMN  ||
  omnicode_tablet_vault_cursor_t cur;                                                                                // | || [A.2.1] S2_CUR  ||
  enum omnicode_scan_vault_status h1;                                                                                // | || [A.2.1] S2_H1   ||
  enum omnicode_scan_vault_status h2;                                                                                // | || [A.2.1] S2_H2   ||
  enum omnicode_scan_vault_status h3;                                                                                // | || [A.2.1] S2_H3   ||
  enum omnicode_scan_vault_status h4;                                                                                // | || [A.2.1] S2_H4   ||
  bool rbk_ok = false;                                                                                               // | || [A.2.1] S2_RBK  ||
  bool snk_ok = false;                                                                                               // | || [A.2.1] S2_SNK  ||
  bool cur_ok = false;                                                                                               // | || [A.2.1] S2_COK  ||
  pcells[0] = cny_sl;                                                                                                // | || [A.2.1] S2_PC0  ||
  pcells[1] = cny_sl;                                                                                                // | || [A.2.1] S2_PC1  ||
  pcells[2] = cny_sl;                                                                                                // | || [A.2.1] S2_PC2  ||
  h1 = omni_scan_vault_validate_cfg(&bad_zrv);                                                                       // | || [A.2.1] RUN_H1  ||
  h2 = omni_scan_vault_resolve_cfg(&bad_vd1, &cny_cfg, &cny_src);                                                    // | || [A.2.1] RUN_H2  ||
  h3 = omni_scan_vault_resolve_cfg(&bad_vd2, &cny_cfg, &cny_src);                                                    // | || [A.2.1] RUN_H3  ||
  h4 = omni_scan_vault_resolve_cfg(&bad_wx, &cny_cfg, &cny_src);                                                     // | || [A.2.1] RUN_H4  ||
  rbk_ok = (omni_scan_vault_validate_cfg((const omnicode_scan_vault_cfg_t *)OMNI_NULL)                               // | || [A.2.1] RB_0A   ||
            == OMNI_SCAN_VAULT_ROLLBACK)                                                                             // | || [A.2.1] RB_0B   ||
      && (omni_scan_vault_validate_cfg(&bad_vs) == OMNI_SCAN_VAULT_HALT)                                             // | || [A.2.1] RB_VS   ||
      && (omni_scan_vault_resolve_cfg(&bad_wx, (omnicode_scan_vault_cfg_t *)OMNI_NULL, &cny_src)                     // | || [A.2.1] RB_HN1  ||
          == OMNI_SCAN_VAULT_HALT)                                                                                   // | || [A.2.1] RB_HN2  ||
      && (omni_scan_vault_resolve_cfg(&bad_rev, &cny_cfg, &cny_src) == OMNI_SCAN_VAULT_ROLLBACK)                     // | || [A.2.1] RB_1    ||
      && (omni_scan_vault_resolve_cfg(&bad_hi, &cny_cfg, &cny_src) == OMNI_SCAN_VAULT_ROLLBACK)                      // | || [A.2.1] RB_2    ||
      && (omni_scan_vault_resolve_cfg(&bad_mtx, &cny_cfg, &cny_src) == OMNI_SCAN_VAULT_ROLLBACK)                     // | || [A.2.1] RB_3    ||
      && (omni_scan_vault_resolve_cfg(&bad_b2, &cny_cfg, &cny_src) == OMNI_SCAN_VAULT_ROLLBACK)                      // | || [A.2.1] RB_4    ||
      && (omni_scan_vault_resolve_cfg(&bad_blk, &cny_cfg, &cny_src) == OMNI_SCAN_VAULT_ROLLBACK)                     // | || [A.2.1] RB_5    ||
      && !omni_room_matches_block(2U, 3U) && !omni_room_matches_block(0U, 0U);                                       // | || [A.2.1] RB_6    ||
  snk_ok = (cny_cfg.version_tag == OMNI_SCAN_VAULT_PROBE_CANARY_REV)                                                 // | || [A.2.1] SNK_1   ||
      && (cny_src == OMNI_SCAN_VAULT_SRC_DATA)                                                                       // | || [A.2.1] SNK_2   ||
      && !omni_split_pipes(two_pip, pcells, 3U)                                                                      // | || [A.2.1] SNK_3   ||
      && (pcells[0].ptr == cny_sl.ptr) && (pcells[1].ptr == cny_sl.ptr)                                              // | || [A.2.1] SNK_4   ||
      && !omni_unquote_toml(bad_unq, &out_u) && (out_u.ptr == cny_sl.ptr)                                            // | || [A.2.1] SNK_5   ||
      && !omni_extract_gutter_bracket(bad_unq, &out_u) && (out_u.ptr == cny_sl.ptr)                                  // | || [A.2.1] SNK_5B  ||
      && !omni_parse_room_marker(bad_rm, &cny_maj, &cny_min)                                                         // | || [A.2.1] SNK_6   ||
      && (cny_maj == OMNI_SCAN_VAULT_PROBE_CANARY_U8)                                                                // | || [A.2.1] SNK_7   ||
      && (cny_min == OMNI_SCAN_VAULT_PROBE_CANARY_U8)                                                                // | || [A.2.1] SNK_8   ||
      && (omni_validate_tablet_row(shb, 1U, &out_i, &out_g, &out_b) == OMNI_SCAN_ERR_WX_HALT)                        // | || [A.2.1] SNK_9   ||
      && (out_i.ptr == cny_sl.ptr) && (out_g.ptr == cny_sl.ptr) && out_b;                                            // | || [A.2.1] SNK_10  ||
  omni_tablet_vault_cursor_init(&cur);                                                                               // | || [A.2.1] CUR_IN  ||
  cur_ok = (omni_tablet_vault_cursor_finish(&cur) == OMNI_SCAN_ERR_WX_HALT)                                          // | || [A.2.1] CUR_F1  ||
      && (omni_tablet_vault_cursor_finish((const omnicode_tablet_vault_cursor_t *)OMNI_NULL)                         // | || [A.2.1] CUR_F2  ||
          == OMNI_SCAN_ERR_WX_HALT);                                                                                 // | || [A.2.1] CUR_F3  ||
#if (OMNI_SCAN_ALLOW_LEGACY_VAULT == 0)                                                                              // | || [A.2.1] LEG_IF  ||
  {                                                                                                                  // | || [A.2.1] LEG_SC1 ||
    char leg[OMNI_TABLET_LEGACY_COLS];                                                                               // | || [A.2.1] LEG_BF  ||
    omni_slice_t sleg;                                                                                               // | || [A.2.1] LEG_SL  ||
    size_t li = 0U;                                                                                                  // | || [A.2.1] LEG_LI  ||
    for (li = 0U; li < (size_t)OMNI_TABLET_LEGACY_COLS; ++li) { leg[li] = '='; }                                     // | || [A.2.1] LEG_LP  ||
    leg[0] = '+';                                                                                                    // | || [A.2.1] LEG_L   ||
    leg[OMNI_TABLET_LEGACY_COLS - 1U] = '+';                                                                         // | || [A.2.1] LEG_R   ||
    sleg.ptr = leg;                                                                                                  // | || [A.2.1] LEG_PT  ||
    sleg.len = sizeof(leg);                                                                                          // | || [A.2.1] LEG_LN  ||
    rbk_ok = rbk_ok                                                                                                  // | || [A.2.1] LEG_CK1 ||
        && (omni_validate_tablet_row(sleg, 1U, &out_i, &out_g, &out_b) == OMNI_SCAN_ERR_BOUNDS)                      // | || [A.2.1] LEG_CK2 ||
        && (out_i.ptr == cny_sl.ptr) && out_b;                                                                       // | || [A.2.1] LEG_CN  ||
  }                                                                                                                  // | || [A.2.1] LEG_SC2 ||
#endif /* OMNI_SCAN_ALLOW_LEGACY_VAULT == 0 */                                                                       // | || [A.2.1] LEG_EN  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.1] HLT_OP  ||
      snk_ok && cur_ok && (h1 < OMNI_SCAN_VAULT_AWAIT) && (h2 < OMNI_SCAN_VAULT_AWAIT)                               // | || [A.2.1] HLT_C1  ||
          && (h3 < OMNI_SCAN_VAULT_AWAIT) && (h4 < OMNI_SCAN_VAULT_AWAIT),                                           // | || [A.2.1] HLT_C2  ||
      OMNI_SCAN_VAULT_HALT);                                                                                         // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.1] RBK_OP  ||
      (h1 != OMNI_SCAN_VAULT_HALT) || (h2 != OMNI_SCAN_VAULT_HALT)                                                   // | || [A.2.1] RBK_C1  ||
          || (h3 != OMNI_SCAN_VAULT_HALT) || (h4 != OMNI_SCAN_VAULT_HALT) || !rbk_ok,                                // | || [A.2.1] RBK_C2  ||
      OMNI_SCAN_VAULT_ROLLBACK);                                                                                     // | || [A.2.1] S2_RB   ||
  return OMNI_SCAN_VAULT_PROCEED;                                                                                  // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 scan vault self-audit combining Section 1 & Section 2 via meet. */                      // | || [A.2.1] DOC_T4  ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [A.2.1] RET_T4  ||
omni_scan_vault_t4_self_audit(void) OMNI_NOEXCEPT {                                                                  // | || [A.2.1] FN_T4   ||
  return omni_scan_vault_t4_meet(                                                                                    // | || [A.2.1] T4_M1   ||
      omni_scan_vault_sec1_always_pass(true), omni_scan_vault_sec2_never_fail());                                  // ==| || [A.2.1] T4_M2   ||
}                                                                                                                    // | || [A.2.1] END_T4  ||
/**
 * @brief Preserved bool self-audit bridge for Floor 2B scan.h & c_scan_test.c consumers.
 * @note Everyday: Confirms good 143-col borders pass and legacy 100-col or bad walls fail.
 * @note Systems: Gates on Leaf 1 OMNI_SCAN_PARSE_SEALED (O(1)) & runs Leaf 2 T4 self-audit once.
 * @return True when Leaf 1 seal holds and Leaf 2 self-audit passes cleanly.
 */                                                                                                                  // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_scan_vault_self_audit(void) OMNI_NOEXCEPT {                                   // | || [A.2.1] FN_SA   ||
  return ((uint32_t)OMNI_SCAN_PARSE_SEALED != 0U)                                                                    // | || [A.2.1] SA_UP   ||
      && (omni_scan_vault_t4_self_audit() >= OMNI_SCAN_VAULT_AWAIT);                                               // ==| || [A.2.1] SA_OK   ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & 4-Signal Quad Gate | AUDIT --> CLOSING ]--------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live policy provenance + preserved line-1 vault row triad gate.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating stops WX_LOCK disarm, policy conflict or wall fracture.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE, single-pass triad_gate_core_, cfg_quad_gate & preserved row triad gate.   | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0x0F strict-143 & body row) | 0=AWAIT (fallback, narrow/legacy or border row)          | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, conflict or wall fracture) | NULL=HALT (self_audit fail or #! W^X)  | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Policy Gate & Preserved Line-1 Row Triad Gate ]----------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_SCAN_VAULT_INTERFACE_REV == OMNI_U_CONST(5))                                                               // | || [A.3.1] WIRE_2A ||
        && (OMNI_SCAN_VAULT_MAX_BLOCK == OMNI_U_CONST(5))                                                            // | || [A.3.1] WIRE_2B ||
        && ((OMNI_SCAN_VAULT_DEF_MODE_MASK & OMNI_SCAN_VAULT_MODE_WX_LOCK) != OMNI_U_CONST(0)),                      // | || [A.3.1] WIRE_2C ||
    scan_vault_block_wire,                                                                                           // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 2B scan/vault.h must pin Rev 5, BLOCK 1..5 ceiling & 0x08 WX_LOCK"                              // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Single-pass internal policy triad-gate core taking caller_src & self_ok status. */                        // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status omni_scan_vault_triad_gate_core_(                       // | || [A.3.1] FN_TGC1 ||
    const omnicode_scan_vault_cfg_t *probe_cfg,                                                                      // | || [A.3.1] FN_TGC2 ||
    omnicode_scan_vault_source_t caller_src,                                                                         // | || [A.3.1] FN_TGCS ||
    bool self_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_scan_vault_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [A.3.1] FN_TGC4 ||
    omnicode_scan_vault_source_t *OMNI_RESTRICT out_src                                                              // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  const omnicode_scan_vault_cfg_t def_cfg = OMNI_SCAN_VAULT_DEFAULT_CFG;                                             // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_SCAN_VAULT_CFG_INJECTED > 0);                                                          // | || [A.3.1] INJ_FLG ||
  const omnicode_scan_vault_source_t exp_flb = OMNI_CATCH_OR(                                                        // | || [A.3.1] EXP_F1  ||
      injected, OMNI_SCAN_VAULT_SRC_CONFIG, OMNI_SCAN_VAULT_SRC_FALLBACK);                                           // | || [A.3.1] EXP_F2  ||
  const omnicode_scan_vault_source_t exp_src = OMNI_CATCH_OR(                                                        // | || [A.3.1] EXP_S1  ||
      caller_src == OMNI_SCAN_VAULT_SRC_FALLBACK, OMNI_SCAN_VAULT_SRC_DATA, caller_src);                             // | || [A.3.1] EXP_S2  ||
  omnicode_scan_vault_cfg_t resolved;                                                                                // | || [A.3.1] RES_CF  ||
  omnicode_scan_vault_source_t src = OMNI_SCAN_VAULT_SRC_FALLBACK;                                                   // | || [A.3.1] RES_SR  ||
  enum omnicode_scan_vault_status st;                                                                                // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(self_ok, OMNI_SCAN_VAULT_HALT);                                                                 // | || [A.3.1] S3_HLT  ||
  st = omni_scan_vault_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                     // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_SCAN_VAULT_HALT, OMNI_SCAN_VAULT_HALT);                                              // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_SCAN_VAULT_ROLLBACK, OMNI_SCAN_VAULT_ROLLBACK);                                           // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    prov_ok = (src == exp_src)                                                                                       // | || [A.3.1] PRV_D1  ||
        && (resolved.version_tag == probe_cfg->version_tag)                                                          // | || [A.3.1] PRV_D2  ||
        && (resolved.mode_mask == probe_cfg->mode_mask)                                                              // | || [A.3.1] PRV_D3  ||
        && (resolved.strict_143 == probe_cfg->strict_143)                                                            // | || [A.3.1] PRV_D4  ||
        && (resolved.allow_legacy_vault == probe_cfg->allow_legacy_vault)                                            // | || [A.3.1] PRV_D5  ||
        && (resolved.max_block_pin == probe_cfg->max_block_pin);                                                     // | || [A.3.1] PRV_D6  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (st == OMNI_SCAN_VAULT_AWAIT)                                                      // | || [A.3.1] PRV_F1  ||
        && (resolved.version_tag == def_cfg.version_tag)                                                             // | || [A.3.1] PRV_F2  ||
        && (resolved.mode_mask == def_cfg.mode_mask)                                                                 // | || [A.3.1] PRV_F3  ||
        && (resolved.strict_143 == def_cfg.strict_143)                                                               // | || [A.3.1] PRV_F4  ||
        && (resolved.allow_legacy_vault == def_cfg.allow_legacy_vault)                                               // | || [A.3.1] PRV_F5  ||
        && (resolved.max_block_pin == def_cfg.max_block_pin);                                                        // | || [A.3.1] PRV_F6  ||
  }                                                                                                                  // | || [A.3.1] EXP_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_SCAN_VAULT_ROLLBACK);                                                                 // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_SCAN_VAULT_PROCEED, OMNI_SCAN_VAULT_PROCEED);                                             // | || [A.3.1] CLR_P1  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.3.1] RET_AW1 ||
      st == OMNI_SCAN_VAULT_PROCEED, OMNI_SCAN_VAULT_PROCEED, OMNI_SCAN_VAULT_AWAIT);                              // ==| || [A.3.1] RET_AW2 ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Evaluate a Leaf 2 policy card via 4-Signal Quad triad gate (+1/0/-1/-2). */                               // | || [A.3.1] DOC_CTG ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [A.3.1] RET_CTG ||
omni_scan_vault_cfg_triad_gate(const omnicode_scan_vault_cfg_t *probe_cfg) OMNI_NOEXCEPT {                           // | || [A.3.1] FN_CTG  ||
  const bool self_ok = (omni_scan_vault_t4_self_audit() >= OMNI_SCAN_VAULT_AWAIT);                                   // | || [A.3.1] CTG_S2  ||
  return omni_scan_vault_triad_gate_core_(                                                                           // | || [A.3.1] CTG_1   ||
      probe_cfg, OMNI_SCAN_VAULT_SRC_DATA, self_ok,                                                                  // | || [A.3.1] CTG_S   ||
      (omnicode_scan_vault_cfg_t *)OMNI_NULL, (omnicode_scan_vault_source_t *)OMNI_NULL);                          // ==| || [A.3.1] CTG_2   ||
}                                                                                                                    // | || [A.3.1] END_CTG ||
/** @brief Section 3 alias delegating live Leaf 2 policy assertions to cfg_triad_gate(). */                          // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [A.3.1] RET_S3  ||
omni_scan_vault_sec3_assertions(const omnicode_scan_vault_cfg_t *probe_cfg) OMNI_NOEXCEPT {                          // | || [A.3.1] FN_S3   ||
  return omni_scan_vault_cfg_triad_gate(probe_cfg);                                                                // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/** @brief Preserved quad-gate alias delegating directly to omni_scan_vault_cfg_triad_gate(). */                     // | || [A.3.1] DOC_CQG ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [A.3.1] RET_CQG ||
omni_scan_vault_cfg_quad_gate(const omnicode_scan_vault_cfg_t *probe_cfg) OMNI_NOEXCEPT {                            // | || [A.3.1] FN_CQG  ||
  return omni_scan_vault_cfg_triad_gate(probe_cfg);                                                                // ==| || [A.3.1] CQG_DL  ||
}                                                                                                                    // | || [A.3.1] END_CQG ||
/** @brief Single-pass internal line-1 row triad gate reusing caller-verified self_ok status. */                     // | || [A.3.1] DOC_RGC ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3.1] RET_RGC ||
omni_scan_vault_row_gate_core_(omni_slice_t line, bool self_ok) OMNI_NOEXCEPT {                                      // | || [A.3.1] FN_RGC  ||
  omni_slice_t inn = omni_slice_empty();                                                                             // | || [A.3.1] RGC_INN ||
  omni_slice_t gut = omni_slice_empty();                                                                             // | || [A.3.1] RGC_GUT ||
  bool is_body = false;                                                                                              // | || [A.3.1] RGC_BDY ||
  enum omnicode_scan_status st;                                                                                      // | || [A.3.1] RGC_ST  ||
  OMNI_TRIPWIRE_GATE(self_ok, (int)OMNI_SCAN_VAULT_HALT);                                                            // | || [A.3.1] RGC_WR  ||
  st = omni_validate_tablet_row(line, 1U, &inn, &gut, &is_body);                                                     // | || [A.3.1] RGC_VR  ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, (int)OMNI_SCAN_VAULT_HALT);                                             // | || [A.3.1] RGC_HL  ||
  OMNI_THROW_IF(st != OMNI_SCAN_OK, (int)OMNI_SCAN_VAULT_ROLLBACK);                                                  // | || [A.3.1] RGC_RB  ||
  return OMNI_CATCH_OR(is_body, (int)OMNI_SCAN_VAULT_PROCEED, (int)OMNI_SCAN_VAULT_AWAIT);                         // ==| || [A.3.1] RGC_OK  ||
}                                                                                                                    // | || [A.3.1] END_RGC ||
/**
 * @brief Validate line-1 row via Catch/Throw/Tripwire (+1 body, 0 border, -1 bounds, -2 halt).
 * @param[in] line Candidate Option A / 140 / 100 vault row slice at line 1.
 * @return +1 (valid body row), 0 (border), -1 (wall fracture), or -2 (shebang / halt).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3.1] RET_TG  ||
omni_scan_vault_triad_gate(omni_slice_t line) OMNI_NOEXCEPT {                                                        // | || [A.3.1] FN_TG   ||
  return omni_scan_vault_row_gate_core_(line, omni_scan_vault_self_audit());                                       // ==| || [A.3.1] TG_RUN  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Edge Probes & DAR_MAP | Z=0 EMERGENCE ]---------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes runtime eval_row (+1/0/-1/-2), narrowed/legacy policy steps & publishes DAR_MAP 1..4.        | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies downstream identity.h & readers/ seams see exact T4 boundaries without mutating sinks.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 exercises eval_row, triad_gate_core_ & row_gate_core_; A.4.2 binds scan.toml 0x024D..0x0252.  | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (all eval_row & gate edges clear) | 0=AWAIT (N/A) | -1=ROLLBACK (edge fail) | NULL=HALT | || [A.4] T4_COND   ||
// || | ---[ A.4.1: Runtime eval_row, Policy-Step & Row-Gate Emergence Probe ]----------------------------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 Emergence: probes runtime eval_row (+1/0/-1/-2) & gate edges cleanly. */                        // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [A.4.1] RET_EDG ||
omni_scan_vault_edge_probe(void) OMNI_NOEXCEPT {                                                                     // | || [A.4.1] FN_EDG  ||
  const omnicode_scan_vault_cfg_t str_cfg = OMNI_SCAN_VAULT_FALLBACK_CFG;                                            // | || [A.4.1] E_STR   ||
  const omnicode_scan_vault_cfg_t leg_cfg = {                                                                        // | || [A.4.1] E_LEG1  ||
      OMNI_SCAN_VAULT_INTERFACE_REV, OMNI_SCAN_VAULT_MODE_ALL, 0U, 1U, OMNI_SCAN_VAULT_MAX_BLOCK};                   // | || [A.4.1] E_LEG2  ||
  const omnicode_scan_vault_cfg_t nrw_cfg = {                                                                        // | || [A.4.1] E_NRW1  ||
      OMNI_SCAN_VAULT_INTERFACE_REV, OMNI_SCAN_VAULT_NARROWED_MODE, 1U, 0U,                                          // | || [A.4.1] E_NRW2  ||
      OMNI_SCAN_VAULT_MAX_BLOCK};                                                                                    // | || [A.4.1] E_NRW3  ||
  const omni_slice_t shb = OMNI_SLICE_LIT("#!/bin/sh");                                                              // | || [A.4.1] E_SHB   ||
  const omni_slice_t bad_row = OMNI_SLICE_LIT("broken");                                                             // | || [A.4.1] E_BAD   ||
  static const char ml_buf[] = "\"\"\"\nlineA\nlineB\"\"\"";                                                         // | || [A.4.1] E_MLB   ||
  omni_slice_t t_nm = omni_slice_empty();                                                                            // | || [A.4.1] E_TNM   ||
  omni_slice_t a_el = omni_slice_empty();                                                                            // | || [A.4.1] E_AEL   ||
  omni_slice_t ml_out = omni_slice_empty();                                                                          // | || [A.4.1] E_MLO   ||
  size_t a_cur = 0U;                                                                                                 // | || [A.4.1] E_ACR   ||
  size_t m_cur = 0U;                                                                                                 // | || [A.4.1] E_MCR   ||
  bool toml_ok = false;                                                                                              // | || [A.4.1] E_TOK   ||
  const omnicode_scan_vault_source_t d_src = OMNI_SCAN_VAULT_SRC_DATA;                                               // | || [A.4.1] E_DSRC  ||
  omnicode_scan_vault_cfg_t *n_cfg = (omnicode_scan_vault_cfg_t *)OMNI_NULL;                                         // | || [A.4.1] E_NCF   ||
  omnicode_scan_vault_source_t *n_src = (omnicode_scan_vault_source_t *)OMNI_NULL;                                   // | || [A.4.1] E_NSR   ||
  char r143[OMNI_TABLET_VAULT_COLS];                                                                                 // | || [A.4.1] E_R143  ||
  char r100[OMNI_TABLET_LEGACY_COLS];                                                                                // | || [A.4.1] E_R100  ||
  omni_slice_t s143;                                                                                                 // | || [A.4.1] E_S143  ||
  omni_slice_t s100;                                                                                                 // | || [A.4.1] E_S100  ||
  omni_slice_t inn = omni_slice_empty();                                                                             // | || [A.4.1] E_INN   ||
  omni_slice_t gut = omni_slice_empty();                                                                             // | || [A.4.1] E_GUT   ||
  bool is_body = false;                                                                                              // | || [A.4.1] E_BDY   ||
  size_t i = 0U;                                                                                                     // | || [A.4.1] E_I     ||
  bool ev_ok = false;                                                                                                // | || [A.4.1] E_EVOK  ||
  bool gt_ok = false;                                                                                                // | || [A.4.1] E_GTOK  ||
  for (i = 0U; i < (size_t)OMNI_TABLET_VAULT_COLS; ++i) { r143[i] = ' '; }                                           // | || [A.4.1] E_F43   ||
  r143[0] = '|'; r143[1] = '|';                                                                                      // | || [A.4.1] E_WL43  ||
  r143[OMNI_TABLET_PILLAR_IDX] = '|'; r143[OMNI_TABLET_PILLAR_IDX + 1U] = '|';                                       // | || [A.4.1] E_PL43  ||
  r143[OMNI_TABLET_VAULT_COLS - 2U] = '|'; r143[OMNI_TABLET_VAULT_COLS - 1U] = '|';                                  // | || [A.4.1] E_WR43  ||
  s143.ptr = r143;                                                                                                   // | || [A.4.1] E_P43   ||
  s143.len = sizeof(r143);                                                                                           // | || [A.4.1] E_L43   ||
  for (i = 0U; i < (size_t)OMNI_TABLET_LEGACY_COLS; ++i) { r100[i] = ' '; }                                          // | || [A.4.1] E_F00   ||
  r100[0] = '|';                                                                                                     // | || [A.4.1] E_WL00  ||
  r100[OMNI_TABLET_LEGACY_PILLAR_IDX] = '|';                                                                         // | || [A.4.1] E_PL00  ||
  r100[OMNI_TABLET_LEGACY_COLS - 1U] = '|';                                                                          // | || [A.4.1] E_WR00  ||
  s100.ptr = r100;                                                                                                   // | || [A.4.1] E_P00   ||
  s100.len = sizeof(r100);                                                                                           // | || [A.4.1] E_L00   ||
  ev_ok = (omni_scan_vault_eval_row(&str_cfg, s143, 2U, &inn, &gut, &is_body)                                        // | || [A.4.1] EV_1A   ||
           == OMNI_SCAN_VAULT_PROCEED)                                                                               // | || [A.4.1] EV_1B   ||
      && is_body                                                                                                     // | || [A.4.1] EV_2    ||
      && (omni_scan_vault_eval_row(&nrw_cfg, s143, 2U, &inn, &gut, &is_body)                                         // | || [A.4.1] EV_2NA  ||
          == OMNI_SCAN_VAULT_AWAIT)                                                                                  // | || [A.4.1] EV_2NB  ||
      && (omni_scan_vault_eval_row(&str_cfg, s100, 2U, &inn, &gut, &is_body)                                         // | || [A.4.1] EV_3A   ||
          == OMNI_SCAN_VAULT_ROLLBACK)                                                                               // | || [A.4.1] EV_3B   ||
      && (omni_scan_vault_eval_row(&leg_cfg, s100, 2U, &inn, &gut, &is_body)                                         // | || [A.4.1] EV_4A   ||
          == OMNI_SCAN_VAULT_AWAIT)                                                                                  // | || [A.4.1] EV_4B   ||
      && (omni_scan_vault_eval_row(&str_cfg, shb, 1U, &inn, &gut, &is_body)                                          // | || [A.4.1] EV_5A   ||
          == OMNI_SCAN_VAULT_HALT);                                                                                  // | || [A.4.1] EV_5B   ||
  gt_ok = (omni_scan_vault_triad_gate_core_(&str_cfg, d_src, true, n_cfg, n_src)                                     // | || [A.4.1] GT_1A   ||
           == OMNI_SCAN_VAULT_PROCEED)                                                                               // | || [A.4.1] GT_1B   ||
      && (omni_scan_vault_triad_gate_core_(&leg_cfg, d_src, true, n_cfg, n_src)                                      // | || [A.4.1] GT_2A   ||
          == OMNI_SCAN_VAULT_AWAIT)                                                                                  // | || [A.4.1] GT_2B   ||
      && (omni_scan_vault_triad_gate_core_(&nrw_cfg, d_src, true, n_cfg, n_src)                                      // | || [A.4.1] GT_3A   ||
          == OMNI_SCAN_VAULT_AWAIT)                                                                                  // | || [A.4.1] GT_3B   ||
      && (omni_scan_vault_triad_gate_core_(                                                                          // | || [A.4.1] GT_4A   ||
              (const omnicode_scan_vault_cfg_t *)OMNI_NULL, d_src, true, n_cfg, n_src)                               // | || [A.4.1] GT_4B   ||
          == OMNI_SCAN_VAULT_AWAIT)                                                                                  // | || [A.4.1] GT_4C   ||
      && (omni_scan_vault_triad_gate_core_(&str_cfg, d_src, false, n_cfg, n_src)                                     // | || [A.4.1] GT_5A   ||
          == OMNI_SCAN_VAULT_HALT)                                                                                   // | || [A.4.1] GT_5B   ||
      && (omni_scan_vault_row_gate_core_(s143, true) == (int)OMNI_SCAN_VAULT_PROCEED)                                // | || [A.4.1] GT_6    ||
      && (omni_scan_vault_row_gate_core_(bad_row, true) == (int)OMNI_SCAN_VAULT_ROLLBACK)                            // | || [A.4.1] GT_7    ||
      && (omni_scan_vault_row_gate_core_(shb, true) == (int)OMNI_SCAN_VAULT_HALT)                                    // | || [A.4.1] GT_8    ||
      && (omni_scan_vault_row_gate_core_(s143, false) == (int)OMNI_SCAN_VAULT_HALT);                                 // | || [A.4.1] GT_9    ||
  toml_ok = omni_vault_parse_array_table_header(OMNI_SLICE_LIT(" [[scan_leaves]] # ok"), &t_nm)                      // | || [A.4.1] TM_1    ||
      && OMNI_SLICE_EQ_LIT(t_nm, "scan_leaves")                                                                      // | || [A.4.1] TM_2    ||
      && !omni_vault_parse_array_table_header(OMNI_SLICE_LIT("[schema]"), &t_nm)                                     // | || [A.4.1] TM_3    ||
      && omni_vault_next_inline_array_elem(OMNI_SLICE_LIT("[\"a,b\", 42]"), &a_cur, &a_el)                           // | || [A.4.1] TM_4    ||
      && OMNI_SLICE_EQ_LIT(a_el, "\"a,b\"")                                                                          // | || [A.4.1] TM_5    ||
      && omni_vault_next_inline_array_elem(OMNI_SLICE_LIT("[\"a,b\", 42]"), &a_cur, &a_el)                           // | || [A.4.1] TM_6    ||
      && OMNI_SLICE_EQ_LIT(a_el, "42")                                                                               // | || [A.4.1] TM_7    ||
      && !omni_vault_next_inline_array_elem(OMNI_SLICE_LIT("[\"a,b\", 42]"), &a_cur, &a_el)                          // | || [A.4.1] TM_8    ||
      && omni_vault_scan_multiline_basic(ml_buf, sizeof(ml_buf) - 1U, &m_cur, &ml_out)                               // | || [A.4.1] TM_9    ||
      && OMNI_SLICE_EQ_LIT(ml_out, "lineA\nlineB") && (m_cur == (sizeof(ml_buf) - 1U));                              // | || [A.4.1] TM_10   ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.4.1] EDG_R1  ||
      ev_ok && gt_ok && toml_ok, OMNI_SCAN_VAULT_PROCEED, OMNI_SCAN_VAULT_ROLLBACK);                               // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xF9 ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=vault.h:O.3..O.4  | res=R20 | code=T0.F2B.VAULT.ERR_WX_SHEBANG_OR_LOCK | 0xF3       | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=vault.h:B.2+B.3   | res=R10 | code=T0.F2B.VAULT.ERR_STRICT_143_BOUNDS | 0xF9        | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=vault.h:B.1+eval  | res=R15 | code=T0.F2B.VAULT.ERR_PILLAR_OR_ROOM_PARITY | 0xFB    | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=identity+readers  | res=R5  | code=T0.F2B.VAULT.ERR_POLICY_OR_NULL_SINK | 0xF4      | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), Frontier-Tip Macro clarity (0x03) & live VALID/SOUND sheet.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_from_ground, single-hop Leaf 1 clarity & audit_verdict(). | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Frontier-Tip Macro CPI- Clarity & Composite Four-Section T4 Arbiter ]------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI scan vault control state into its corresponding CPI- clarity signal. */                   // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_cpi_signal                                                     // | || [A.5.1] RET_S2C ||
omni_scan_vault_si_to_cpi(enum omnicode_scan_vault_status st) OMNI_NOEXCEPT {                                        // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_SCAN_VAULT_PROCEED, OMNI_SCAN_VAULT_CPI_CLEAR);                                           // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_SCAN_VAULT_AWAIT) {                                                                                 // | || [A.5.1] S2C_A   ||
    return OMNI_SCAN_VAULT_CPI_CATCH;                                                                                // | || [A.5.1] S2C_CAT ||
  }                                                                                                                  // | || [A.5.1] S2C_EA  ||
  OMNI_THROW_IF(st == OMNI_SCAN_VAULT_ROLLBACK, OMNI_SCAN_VAULT_CPI_THROW);                                          // | || [A.5.1] S2C_THW ||
  return OMNI_SCAN_VAULT_CPI_TRIP;                                                                                 // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI scan vault control value. */                        // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [A.5.1] RET_C2S ||
omni_scan_vault_cpi_to_si(enum omnicode_scan_vault_cpi_signal sig) OMNI_NOEXCEPT {                                   // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_SCAN_VAULT_CPI_CLEAR, OMNI_SCAN_VAULT_PROCEED);                                          // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_SCAN_VAULT_CPI_CATCH) {                                                                            // | || [A.5.1] C2S_K   ||
    return OMNI_SCAN_VAULT_AWAIT;                                                                                    // | || [A.5.1] C2S_AWT ||
  }                                                                                                                  // | || [A.5.1] C2S_EK  ||
  OMNI_THROW_IF(sig == OMNI_SCAN_VAULT_CPI_THROW, OMNI_SCAN_VAULT_ROLLBACK);                                         // | || [A.5.1] C2S_RBK ||
  return OMNI_SCAN_VAULT_HALT;                                                                                     // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_cpi_signal                                                     // | || [A.5.1] RET_MFG ||
omni_scan_vault_macro_from_ground(enum omnicode_scan_vault_status s_ground) OMNI_NOEXCEPT {                          // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_SCAN_VAULT_CFG_INJECTED > 0);                                                          // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_SCAN_VAULT_PROCEED) && injected) {                                                           // | || [A.5.1] MFG_IF  ||
    return OMNI_SCAN_VAULT_CPI_CATCH;                                                                                // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_scan_vault_si_to_cpi(s_ground);                                                                      // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Frontier-Tip Macro clarity over sec1/sec2/sec4 & single-hop Leaf 1 (0x03). */                    // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_cpi_signal                                                     // | || [A.5.1] RET_MAC ||
omni_scan_vault_macro_clarity(void) OMNI_NOEXCEPT {                                                                  // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_SCAN_PARSE_SEALED != 0U) && omni_scan_parse_is_ready();                         // | || [A.5.1] MAC_UP  ||
  enum omnicode_scan_vault_status s24;                                                                               // | || [A.5.1] MAC_24  ||
  enum omnicode_scan_vault_status s_ground;                                                                          // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_SCAN_VAULT_CPI_TRIP);                                                               // | || [A.5.1] MAC_TRP ||
  s24 = omni_scan_vault_t4_meet(                                                                                     // | || [A.5.1] MAC_C1  ||
      omni_scan_vault_sec2_never_fail(), omni_scan_vault_edge_probe());                                              // | || [A.5.1] MAC_C2  ||
  s_ground = omni_scan_vault_t4_meet(omni_scan_vault_sec1_always_pass(true), s24);                                   // | || [A.5.1] MAC_CGN ||
  return omni_scan_vault_macro_from_ground(s_ground);                                                              // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 scan vault proof sections & Twin-Rail ground via T4 meet-lattice. */                        // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status                                                         // | || [A.5.1] RET_VRD ||
omni_scan_vault_audit_verdict(const omnicode_scan_vault_cfg_t *cfg) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_SCAN_PARSE_SEALED != 0U) && omni_scan_parse_is_ready();                         // | || [A.5.1] VRD_UP  ||
  enum omnicode_scan_vault_status s1;                                                                                // | || [A.5.1] VAR_S1  ||
  enum omnicode_scan_vault_status s2;                                                                                // | || [A.5.1] VAR_S2  ||
  enum omnicode_scan_vault_status s3;                                                                                // | || [A.5.1] VAR_S3  ||
  enum omnicode_scan_vault_status s4;                                                                                // | || [A.5.1] VAR_S4  ||
  enum omnicode_scan_vault_cpi_signal macro_cpi;                                                                     // | || [A.5.1] VAR_MC  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_SCAN_VAULT_HALT);                                                                   // | || [A.5.1] VRD_TRP ||
  s1 = omni_scan_vault_sec1_always_pass(true);                                                                       // | || [A.5.1] RUN_S1  ||
  s2 = omni_scan_vault_sec2_never_fail();                                                                            // | || [A.5.1] RUN_S2  ||
  s3 = omni_scan_vault_triad_gate_core_(                                                                             // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_SCAN_VAULT_SRC_DATA, s2 == OMNI_SCAN_VAULT_PROCEED,                                                  // | || [A.5.1] RUN_S3B ||
      (omnicode_scan_vault_cfg_t *)OMNI_NULL, (omnicode_scan_vault_source_t *)OMNI_NULL);                            // | || [A.5.1] RUN_S3C ||
  s4 = omni_scan_vault_edge_probe();                                                                                 // | || [A.5.1] RUN_S4  ||
  macro_cpi = omni_scan_vault_macro_from_ground(                                                                     // | || [A.5.1] RUN_MC1 ||
      omni_scan_vault_t4_meet(s1, omni_scan_vault_t4_meet(s2, s4)));                                                 // | || [A.5.1] RUN_MC2 ||
  return omni_scan_vault_t4_meet(omni_scan_vault_cpi_to_si(macro_cpi), s3);                                        // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Tests every border, wall, pipe splitter, room rule, and 5-block cursor before letting  : || [A.6] HUMAN     ||
// ||   :   any higher module trust a single tablet row, keeping caller variables clean whenever a row breaks the frame.: || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 2 [SCAN] 4x4 state-machine bench pinning 10 static asserts,   : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, active 4-Signal Quad gating, single-hop Leaf 1 clarity & DAR_MAP pointers.    : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=scan | subsystems=3 | archetype=c_header_abi                          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 2 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 2 closing port (0x04 baton -> 0x07 identity).| || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Scan Vault Execution & 20B Flight Card | Z=0 EXECUTION ]-----------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures cumulative baton 0x07 passes only after verified 143-col collider & Leaf 1 (0x03) clear.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks Leaf 1 once (covering 0x03->0x01->0x07->0xFF), runs sec1..sec4 & commits baton 0x07.   | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 2 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status omni_scan_vault_flight_card_resolved_(                  // | || [C.1.1] FN_FCR1 ||
    const omnicode_scan_vault_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FCR2 ||
    omnicode_scan_vault_source_t caller_src,                                                                         // | || [C.1.1] FN_FCRS ||
    omnicode_scan_vault_flight_card_t *OMNI_RESTRICT out_card,                                                       // | || [C.1.1] FN_FCR3 ||
    omnicode_scan_vault_cfg_t *OMNI_RESTRICT out_res,                                                                // | || [C.1.1] FN_FCR4 ||
    omnicode_scan_vault_source_t *OMNI_RESTRICT out_src                                                              // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_scan_vault_cfg_t res_cfg = OMNI_SCAN_VAULT_DEFAULT_CFG;                                                   // | || [C.1.1] RES_CF  ||
  omnicode_scan_vault_source_t res_src = OMNI_SCAN_VAULT_SRC_FALLBACK;                                               // | || [C.1.1] RES_SR  ||
  const bool up_ok = ((uint32_t)OMNI_SCAN_PARSE_SEALED != 0U) && omni_scan_parse_is_ready();                         // | || [C.1.1] UP_OK   ||
  enum omnicode_scan_vault_status s1;                                                                                // | || [C.1.1] VAR_S1  ||
  enum omnicode_scan_vault_status s2;                                                                                // | || [C.1.1] VAR_S2  ||
  enum omnicode_scan_vault_status s3;                                                                                // | || [C.1.1] VAR_S3  ||
  enum omnicode_scan_vault_status s4;                                                                                // | || [C.1.1] VAR_S4  ||
  enum omnicode_scan_vault_cpi_signal macro_cpi;                                                                     // | || [C.1.1] VAR_MC  ||
  enum omnicode_scan_vault_status macro_st;                                                                          // | || [C.1.1] VAR_MS  ||
  enum omnicode_scan_vault_status final_st;                                                                          // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_scan_vault_sec1_always_pass(true);                                                                       // | || [C.1.1] RUN_S1  ||
  s2 = omni_scan_vault_sec2_never_fail();                                                                            // | || [C.1.1] RUN_S2  ||
  s3 = omni_scan_vault_triad_gate_core_(                                                                             // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_SCAN_VAULT_PROCEED, &res_cfg, &res_src);                                           // | || [C.1.1] RUN_S3B ||
  s4 = omni_scan_vault_edge_probe();                                                                                 // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_scan_vault_macro_from_ground(                                                                             // | || [C.1.1] RUN_MC3 ||
          omni_scan_vault_t4_meet(s1, omni_scan_vault_t4_meet(s2, s4))),                                             // | || [C.1.1] RUN_MC4 ||
      OMNI_SCAN_VAULT_CPI_TRIP);                                                                                     // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_scan_vault_cpi_to_si(macro_cpi);                                                                   // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(                                                                                          // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_scan_vault_t4_meet(macro_st, s3), OMNI_SCAN_VAULT_HALT);                                           // | || [C.1.1] TWIN_M2 ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_scan_vault_t4_meet(final_st, OMNI_SCAN_VAULT_ROLLBACK);                                              // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_SCAN_VAULT_AWAIT)) {                                                                // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_SCAN_VAULT_CUMULATIVE_MASK;                                                           // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_SCAN_VAULT_INTERFACE_REV;                                                 // | || [C.1.1] ST_REV  ||
  out_card->vault_cols = (uint8_t)OMNI_TABLET_VAULT_COLS;                                                            // | || [C.1.1] ST_VCL  ||
  out_card->pillar_idx = (uint8_t)OMNI_TABLET_PILLAR_IDX;                                                            // | || [C.1.1] ST_PIL  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->strict_143 = res_cfg.strict_143;                                                                         // | || [C.1.1] ST_STR  ||
  out_card->allow_legacy_vault = res_cfg.allow_legacy_vault;                                                         // | || [C.1.1] ST_LEG  ||
  out_card->upstream_mask = (uint8_t)OMNI_SCAN_VAULT_UPSTREAM_PARSE_MASK;                                            // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate Leaf 2 20B Flight Card with explicit 2-bit provenance mask (0..3). */                            // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status omni_scan_vault_flight_card_from(                       // | || [C.1.1] FN_FCF1 ||
    const omnicode_scan_vault_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FCF2 ||
    omnicode_scan_vault_source_t caller_src,                                                                         // | || [C.1.1] FN_FCF3 ||
    omnicode_scan_vault_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_scan_vault_flight_card_resolved_(                                                                      // | || [C.1.1] FCF_DL1 ||
      cfg, caller_src, out_card,                                                                                     // | || [C.1.1] FCF_DL2 ||
      (omnicode_scan_vault_cfg_t *)OMNI_NULL, (omnicode_scan_vault_source_t *)OMNI_NULL);                          // ==| || [C.1.1] FCF_DL3 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 2 20B Flight Card joining Macro CPI- clarity, Micro -SI & Leaf 1. */                        // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status omni_scan_vault_flight_card(                            // | || [C.1.1] FN_FC1  ||
    const omnicode_scan_vault_cfg_t *cfg,                                                                            // | || [C.1.1] FN_FC2  ||
    omnicode_scan_vault_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_scan_vault_flight_card_from(cfg, OMNI_SCAN_VAULT_SRC_DATA, out_card);                                // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance mask (0..3). */                               // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status omni_scan_vault_execute_from(                           // | || [C.1.1] FN_EXF1 ||
    const omnicode_scan_vault_cfg_t *cfg,                                                                            // | || [C.1.1] FN_EXF2 ||
    omnicode_scan_vault_source_t caller_src,                                                                         // | || [C.1.1] FN_EXF3 ||
    omnicode_scan_vault_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [C.1.1] FN_EXF4 ||
    omnicode_scan_vault_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_EXF5 ||
    omnicode_scan_vault_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_EXF6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EXF7 ||
  omnicode_scan_vault_flight_card_t card;                                                                            // | || [C.1.1] EX_CRD  ||
  omnicode_scan_vault_cfg_t res_cfg = OMNI_SCAN_VAULT_DEFAULT_CFG;                                                   // | || [C.1.1] EX_RCF  ||
  omnicode_scan_vault_source_t res_src = OMNI_SCAN_VAULT_SRC_FALLBACK;                                               // | || [C.1.1] EX_RSR  ||
  const enum omnicode_scan_vault_status card_st =                                                                    // | || [C.1.1] EX_BL1  ||
      omni_scan_vault_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                             // | || [C.1.1] EX_BL2  ||
  enum omnicode_scan_vault_status final_st;                                                                          // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_SCAN_VAULT_HALT);                                           // | || [C.1.1] EX_WHL  ||
    final_st = omni_scan_vault_t4_meet(card_st, OMNI_SCAN_VAULT_ROLLBACK);                                           // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_SCAN_VAULT_HALT, OMNI_SCAN_VAULT_ROLLBACK);                                                   // | || [C.1.1] EX_NM2  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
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
/** @brief Sandwich-Effect closing gate: routes through Block 4 Flight Card before Body commit. */                   // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_scan_vault_status omni_scan_vault_execute(                                // | || [C.1.1] FN_EX1  ||
    const omnicode_scan_vault_cfg_t *cfg,                                                                            // | || [C.1.1] FN_EX2  ||
    omnicode_scan_vault_cfg_t *OMNI_RESTRICT out_cfg,                                                                // | || [C.1.1] FN_EX3  ||
    omnicode_scan_vault_source_t *OMNI_RESTRICT out_src,                                                             // | || [C.1.1] FN_EX4  ||
    omnicode_scan_vault_flight_card_t *OMNI_RESTRICT out_card                                                        // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_scan_vault_execute_from(                                                                               // | || [C.1.1] EX_DL1  ||
      cfg, OMNI_SCAN_VAULT_SRC_DATA, out_cfg, out_src, out_card);                                                  // ==| || [C.1.1] EX_DL2  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 2 Flight Card commits baton 0x07 cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_scan_vault_is_ready(void) OMNI_NOEXCEPT {                                     // | || [C.1.1] FN_RDY  ||
  const omnicode_scan_vault_cfg_t act_cfg = OMNI_SCAN_VAULT_DEFAULT_CFG;                                             // | || [C.1.1] RDY_CF  ||
  omnicode_scan_vault_flight_card_t card;                                                                            // | || [C.1.1] RDY_CD  ||
  const enum omnicode_scan_vault_status st = omni_scan_vault_flight_card(&act_cfg, &card);                           // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_SCAN_VAULT_AWAIT)                                                                               // | || [C.1.1] RDY_OK1 ||
      && (card.vault_cols == (uint8_t)OMNI_TABLET_VAULT_COLS)                                                        // | || [C.1.1] RDY_OK2 ||
      && (card.pillar_idx == (uint8_t)OMNI_TABLET_PILLAR_IDX)                                                        // | || [C.1.1] RDY_OK3 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK4 ||
      && (card.baton_mask == (uint8_t)OMNI_SCAN_VAULT_CUMULATIVE_MASK);                                            // ==| || [C.1.1] RDY_OK5 ||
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
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F strict-143 collider & Leaf 1 OK; baton 0x07 )     | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, border, or legacy 140/100; baton 07 ) | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> policy conflict, bad wall/pipes; baton 0 ) | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> WX_LOCK off, void, #! shebang or Leaf 1 0x03 breach )      | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 2 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives identity.h, scan.h, readers & ASM TUs verifiable identity and clean C++ linkage closure.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[identity.h, scan.h, readers/, scan/vault.rs]        | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2B Leaf 2 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_SCAN_VAULT_HEADER_ID "omnicode.track0.bedrock.scan.vault.h"                                             // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2B Leaf 2 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_SCAN_VAULT_SEALED OMNI_U_CONST(1)                                                                     // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes cumulative baton 0x07 strictly on pass_on (+1) or rest (0:AWAIT). : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving tablet borders, pillars, pipe counts, and 5-block  : || [C.5] HUMAN     ||
// ||   :   order hold cleanly without mutating memory on failure before handing Leaf 2's 0x07 baton to identity.h.     : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   single-hop Leaf 1 (0x03) readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly at EOF.       : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F strict-143 collider & Leaf 1 clear, baton 0x07 passed.  : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, border, or legacy 140/100 row rests.  : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; policy conflict, bad wall/pipes, or null sink refused.: || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; WX_LOCK off, void, #! shebang, or Leaf 1 0x03 breach locked.     : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Nehemiah 13:13 (open:WEB) [C52.51[-0++-]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "I made treasurers over the treasuries, Shelemiah the priest, and Zadok the scribe, and of"                 : || [C.5] 3RD_TXT   ||
// ||   :   "the Levites, Pedaiah: and next to them was Hanan the son of Zaccur, the son of Mattaniah; for"             : || [C.5] 3RD_TX2   ||
// ||   :   "they were counted faithful, and their business was to distribute to their brothers."                       : || [C.5] 3RD_TX3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_VAULT_H */
