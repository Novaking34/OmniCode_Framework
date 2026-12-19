// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2B Leaf 4 Scan Path      | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, URI/path/coord lexer, seams & rules.     | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 4 path brief.      | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/scan/path.h                        | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.scan.path.h                                                              | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2B Leaf 4 (Semantic Path, URI, Track, Agents & Hypercube Coord Lexer)    | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | operational | floor2b_leaf4                                                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B | Floor 2B Leaf 4           | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-16                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Own Zero-Heap URI/Path/Track/Agents/At/Cube Lexers, Traversal Firewall, 8B/20B PODs & 0x1F Baton | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2B Leaf 4)                | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | ASM-safe C99..C23 + C++11..23 Freestanding (#ifndef __ASSEMBLER__ over scan/parse.h) | || [M.5] PROFILE   ||
// || | @scale         O(N) zero-heap URI scheme, <TRACK N>, ![.agents], '/' cursor, @slot & [C<c>.<o>[5t]] lexing      | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @format        c_header_leaf | freestanding_path_lexer | asm_safe                                               | || [EXT] FORMAT    ||
// || | @width_ladder  4 URI schemes (NONE/ROM/FAITHNET/VAULTFS) | max_bytes [32..255] | max_depth [2..64] | 7-bit ASCII| || [EXT] LADDER    ||
// || | @envelope      WX_HALT (NUL/0xFF/ctrl/#!) | ROLLBACK (../backslash/depth/len) | AWAIT (scheme://) | BATON=0x1F  | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, scan/{types,parse,vault,identity}.h | out: scan/scan.h, readers, fs/ & vault/     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Guards C/C++ scan/parse.h include with !__ASSEMBLER__ so .S probes mount path.h cleanly.      | || [M.6] INVAR 2   ||
// || |                3. Enforces Validate-Before-Write sinks, HALT over NULL sink, traversal firewall & 0x1F baton.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 40:3                                                                                    : || [KJV 0] ANCHOR  ||
// ||   :   "The voice of him that crieth in the wilderness, Prepare ye the way of the LORD, make straight in the"      : || [Z:-1] ANCHOR+  ||
// ||   :   "desert a highway for our God."                                                                             : || [Z:-1] ANCHOR++ ||
// ||   : @scripture_web Proverbs 4:15                                                                                  : || [WEB +1] LIGHT  ||
// ||   :   "Avoid it, and don't pass by it. Turn from it, and pass on."                                                : || [Z:-1] LIGHT+   ||
// ||   :   Coordinates: [C75.198[+00--]] (Isaiah 40:3) | [C67.228[++00-]] (Proverbs 4:15) dual-witness anchor          : || [Z:-1] COORDS   ||
// ||   : @principle     Make every path, URI scheme, and coordinate highway straight and guarded against traversal     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:b66e28aa00e50b2b4ba99abf:0ceec077bae10d55a41031bedd5378f500a92df135e8349e      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Checks file paths, rom:// or vaultfs:// links, Track folder names, and Bible verse   : || [M.8] HUMAN     ||
// ||   :     coordinates cleanly before anything opens them, blocking sneaky `..` tricks or broken bytes at the door.  : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2B Leaf 4 capstone (0x0F -> 0x1F) owning 7 zero-heap     : || [M.8] ENGINE    ||
// ||   :     semantic path/URI/coord lexers, policy-clamped valves, 8B/20B Twin-Rail PODs & 0x1F baton for scan.h.     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=25 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, Leaf 4 semantic path/URI lexer posture & ALGO-02 V2 witness locked cleanly; yielding Hemisphere X.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Path Intake, Clamps & PODs        | [Z:+1] OPENING || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Guard | [O.2] Firewall | [O.3] Axioms | [O.4] Policy & PODs | [O.5..O.6] Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Leaf 4 Intake Map (class=c_header | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 4 (prelude + scan/{types,parse,vault,id}.h). | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Once-Guard  : Hoverable @file doc + OMNICODE_TRACK0_BEDROCK_SCAN_PATH_H guard.      | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] Downward DAG Firewall  : Pulls prelude, types/vault/identity; guards parse.h & extern "C".     | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 4 URI schemes, [32..255]B, [2..64] depth, mode bits & probes.  | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 8B/20B Twin-Rail Path POD cards.      | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience path-highway model + verified class=c_header gate.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2B Leaf 4 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across scan.h, readers & VaultFS while giving clangd one top-level doc pin. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_SCAN_PATH_H outside !__ASSEMBLER__ for GAS .S assembly parity.        | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2B Leaf 4 zero-heap URI, path, Track, agents & coord lexer. */                        // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_PATH_H                                                                          // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_PATH_H                                                                        // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Prelude, Scan Types/Vault/Identity, Guarded Parse & Extern-C Baton | Z=0 FIREWALL ]--------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude & scan/{types,vault,identity}.h for ASM; mounts parse.h & extern "C" under !ASM.      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 4 -> Leaf 3 -> Leaf 2 -> Leaf 1 -> Leaf 0) keeping .S pure.      | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Preserves Leaf 4's ASM firewall around scan/parse.h so assembler probes inherit Rev 5 pins only.    | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/scan/types.h"                                                                                      // | || [O.2] SCAN_TYPS ||
#include "bedrock/scan/vault.h"                                                                                      // | || [O.2] SCAN_VLT  ||
#include "bedrock/scan/identity.h"                                                                                   // | || [O.2] SCAN_IDN  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#include "bedrock/scan/parse.h"                                                                                      // | || [O.2] SCAN_PRS  ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, URI Scheme, Path/Coord Corridor, Mode & Probe Axioms | Z=0 AXIOMS ]--------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 4 URI schemes, byte/depth corridors, <TRACK 0..7>, VX02 bounds, modes, PODs & probes.  | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates bare numeric literals in Block 3 and keeps Leaf 4 axioms immutable across all dialects.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe path/coord/mode/baton macros; O.3.2 mirrors axioms as enums & validators.       | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, URI/Path Bounds, Track/Coord Limits, Modes & Baton Pins ]------------- | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2B Leaf 4 Scan Path ABI interface revision pin (Rev 5). */                                // | || [O.3.1] DOC_REV ||
#define OMNI_SCAN_PATH_INTERFACE_REV OMNI_U_CONST(5)                                                               // ==| || [PIN] REV=5     ||
/** @brief Exact URI scheme discriminant count (4: NONE, ROM, FAITHNET, VAULTFS). */                                 // | || [O.3.1] DOC_SC  ||
#define OMNI_SCAN_PATH_SCHEME_COUNT OMNI_U_CONST(4)                                                                // ==| || [PIN] SCHEMES=4 ||
/** @brief Immutable lower bound (32 B) for clamped OMNI_SCAN_PATH_MAX_BYTES corridor. */                            // | || [O.3.1] DOC_BMN ||
#define OMNI_SCAN_PATH_MIN_BYTES_ABS OMNI_U_CONST(32)                                                                // | || [PIN] BYT_MIN   ||
/** @brief Immutable upper ceiling (4096 B) for clamped OMNI_SCAN_PATH_MAX_BYTES corridor. */                        // | || [O.3.1] DOC_BMX ||
#define OMNI_SCAN_PATH_MAX_BYTES_ABS OMNI_U_CONST(4096)                                                            // ==| || [PIN] BYT_MAX   ||
/** @brief Immutable lower bound (2) for clamped OMNI_SCAN_PATH_MAX_DEPTH corridor. */                               // | || [O.3.1] DOC_DMN ||
#define OMNI_SCAN_PATH_MIN_DEPTH_ABS OMNI_U_CONST(2)                                                                 // | || [PIN] DPT_MIN   ||
/** @brief Immutable upper ceiling (64) for clamped OMNI_SCAN_PATH_MAX_DEPTH corridor. */                            // | || [O.3.1] DOC_DMX ||
#define OMNI_SCAN_PATH_MAX_DEPTH_ABS OMNI_U_CONST(64)                                                              // ==| || [PIN] DPT_MAX   ||
/** @brief Survival fallback byte ceiling (512 B = 1 VaultFS sector) matching bedrock_config. */                     // | || [O.3.1] DOC_BDF ||
#define OMNI_SCAN_PATH_DEF_BYTES_FALLBACK OMNI_U_CONST(512)                                                          // | || [PIN] DEF_BYT   ||
/** @brief Pure survival fallback path segment depth ceiling (32) matching bedrock_config.toml. */                   // | || [O.3.1] DOC_DDF ||
#define OMNI_SCAN_PATH_DEF_DEPTH_FALLBACK OMNI_U_CONST(32)                                                           // | || [PIN] DEF_DPT   ||
/** @brief Inclusive maximum Track directory index in `<TRACK N> : {Role}` (7 -> Tracks 0..7). */                    // | || [O.3.1] DOC_TRK ||
#define OMNI_SCAN_PATH_TRACK_MAX OMNI_U_CONST(7)                                                                     // | || [PIN] TRK_MAX7  ||
/** @brief Inclusive maximum Track 3 VX02 hypercube index (`C0..C127`). */                                           // | || [O.3.1] DOC_CUB ||
#define OMNI_SCAN_PATH_CUBE_MAX OMNI_U_CONST(127)                                                                    // | || [PIN] CUB_127   ||
/** @brief Inclusive maximum intra-cube Tryte5 offset (`0..242` = 3^5 - 1). */                                       // | || [O.3.1] DOC_OFF ||
#define OMNI_SCAN_PATH_INTRA_MAX OMNI_U_CONST(242)                                                                   // | || [PIN] OFF_242   ||
/** @brief Exact trit glyph length inside `[C<cube>.<off>[<5trits>]]` (5 balanced trits). */                         // | || [O.3.1] DOC_T5  ||
#define OMNI_SCAN_PATH_TRITS_LEN OMNI_U_CONST(5)                                                                     // | || [PIN] TRITS_5   ||
/** @brief Byte length of "rom://" URI scheme prefix (6 B). */                                                       // | || [O.3.1] DOC_RM6 ||
#define OMNI_SCAN_PATH_ROM_PFX_LEN OMNI_U_CONST(6)                                                                   // | || [PIN] ROM_6B    ||
/** @brief Byte length of "faithnet://" URI scheme prefix (11 B). */                                                 // | || [O.3.1] DOC_FN1 ||
#define OMNI_SCAN_PATH_FNET_PFX_LEN OMNI_U_CONST(11)                                                                 // | || [PIN] FNET_11B  ||
/** @brief Byte length of "vaultfs://" URI scheme prefix (10 B). */                                                  // | || [O.3.1] DOC_VF1 ||
#define OMNI_SCAN_PATH_VFS_PFX_LEN OMNI_U_CONST(10)                                                                  // | || [PIN] VFS_10B   ||
/** @brief Byte length of "![.agents]" sovereign BIOS root marker (10 B). */                                         // | || [O.3.1] DOC_AG1 ||
#define OMNI_SCAN_PATH_AGENTS_PFX_LEN OMNI_U_CONST(10)                                                               // | || [PIN] AGT_10B   ||
/** @brief Byte length of "<TRACK " prefix inside `<TRACK N> : {Role}` (7 B). */                                     // | || [O.3.1] DOC_TP7 ||
#define OMNI_SCAN_PATH_TRACK_PFX_LEN OMNI_U_CONST(7)                                                                 // | || [PIN] TRK_PFX7  ||
/** @brief Minimum byte length of "<TRACK N> : {R}" (15 B). */                                                       // | || [O.3.1] DOC_TMN ||
#define OMNI_SCAN_PATH_TRACK_MIN_LEN OMNI_U_CONST(15)                                                                // | || [PIN] TRK_MIN15 ||
/** @brief Minimum byte length of "[C0.0[-----]]" coordinate token (13 B). */                                        // | || [O.3.1] DOC_CMN ||
#define OMNI_SCAN_PATH_COORD_MIN_LEN OMNI_U_CONST(13)                                                                // | || [PIN] CRD_MIN13 ||
/** @brief Byte length of "[C" prefix inside hypercube coordinate token (2 B). */                                    // | || [O.3.1] DOC_CP2 ||
#define OMNI_SCAN_PATH_COORD_PFX_LEN OMNI_U_CONST(2)                                                                 // | || [PIN] CRD_PFX2  ||
/** @brief Byte length of "]]" suffix closing hypercube coordinate token (2 B). */                                   // | || [O.3.1] DOC_CS2 ||
#define OMNI_SCAN_PATH_COORD_SFX_LEN OMNI_U_CONST(2)                                                                 // | || [PIN] CRD_SFX2  ||
/** @brief Inclusive lower signed register slot bound (-13) for `@-13..@+13` tokens. */                              // | || [O.3.1] DOC_SMN ||
#define OMNI_SCAN_PATH_SLOT_MIN (-13)                                                                                // | || [PIN] SLOT_N13  ||
/** @brief Inclusive upper signed register slot bound (+13) for `@-13..@+13` tokens. */                              // | || [O.3.1] DOC_SMX ||
#define OMNI_SCAN_PATH_SLOT_MAX 13                                                                                   // | || [PIN] SLOT_P13  ||
/** @brief Structural ASCII pin for POSIX '/' segment separator (0x2F). */                                           // | || [O.3.1] DOC_SEP ||
#define OMNI_SCAN_PATH_SEP_CH '/'                                                                                    // | || [PIN] CH_SLASH  ||
/** @brief Structural ASCII pin for forbidden '\\' backslash separator (0x5C). */                                    // | || [O.3.1] DOC_BSL ||
#define OMNI_SCAN_PATH_BSLASH_CH '\\'                                                                                // | || [PIN] CH_BSLASH ||
/** @brief Structural ASCII pin for '@' register/site sigil (0x40). */                                               // | || [O.3.1] DOC_AT  ||
#define OMNI_SCAN_PATH_AT_CH '@'                                                                                     // | || [PIN] CH_AT     ||
/** @brief Structural ASCII pin for '>' Track tag closer (0x3E). */                                                  // | || [O.3.1] DOC_GT  ||
#define OMNI_SCAN_PATH_GT_CH '>'                                                                                     // | || [PIN] CH_GT     ||
/** @brief Structural ASCII pin for '{' Track role opener (0x7B). */                                                 // | || [O.3.1] DOC_LBR ||
#define OMNI_SCAN_PATH_LBRACE_CH '{'                                                                                 // | || [PIN] CH_LBRACE ||
/** @brief Structural ASCII pin for '}' Track role closer (0x7D). */                                                 // | || [O.3.1] DOC_RBR ||
#define OMNI_SCAN_PATH_RBRACE_CH '}'                                                                                 // | || [PIN] CH_RBRACE ||
/** @brief Structural ASCII pin for '.' separator in paths & coords (0x2E). */                                       // | || [O.3.1] DOC_DOT ||
#define OMNI_SCAN_PATH_DOT_CH '.'                                                                                    // | || [PIN] CH_DOT    ||
/** @brief Structural ASCII pin for ':' separator in Track tags & URIs (0x3A). */                                    // | || [O.3.1] DOC_COL ||
#define OMNI_SCAN_PATH_COLON_CH ':'                                                                                  // | || [PIN] CH_COLON  ||
/** @brief Structural ASCII pin for '[' bracket in hypercube coords (0x5B). */                                       // | || [O.3.1] DOC_LBK ||
#define OMNI_SCAN_PATH_LBRK_CH '['                                                                                   // | || [PIN] CH_LBRK   ||
/** @brief Structural ASCII pin for ']' bracket in hypercube coords (0x5D). */                                       // | || [O.3.1] DOC_RBK ||
#define OMNI_SCAN_PATH_RBRK_CH ']'                                                                                   // | || [PIN] CH_RBRK   ||
/** @brief Structural ASCII pin for '-' balanced negative trit glyph (0x2D). */                                      // | || [O.3.1] DOC_MIN ||
#define OMNI_SCAN_PATH_MINUS_CH '-'                                                                                  // | || [PIN] CH_MINUS  ||
/** @brief Structural ASCII pin for '0' balanced neutral trit glyph (0x30). */                                       // | || [O.3.1] DOC_ZRO ||
#define OMNI_SCAN_PATH_ZERO_CH '0'                                                                                   // | || [PIN] CH_ZERO   ||
/** @brief Structural ASCII pin for '+' balanced positive trit glyph (0x2B). */                                      // | || [O.3.1] DOC_PLS ||
#define OMNI_SCAN_PATH_PLUS_CH '+'                                                                                   // | || [PIN] CH_PLUS   ||
/** @brief Structural ASCII pin for '_' identifier underscore (0x5F). */                                             // | || [O.3.1] DOC_UND ||
#define OMNI_SCAN_PATH_UNDER_CH '_'                                                                                  // | || [PIN] CH_UNDER  ||
/** @brief Third zero-padding index inside 12B omnicode_scan_path_cfg_t.reserved_pad[3] (2). */                      // | || [O.3.1] DOC_PD2 ||
#define OMNI_SCAN_PATH_PAD_IDX2 OMNI_U_CONST(2)                                                                      // | || [PIN] PAD_IDX2  ||
/** @brief Leaf 4 mode bit 0 (0x01): URI scheme classifier lane enabled. */                                          // | || [O.3.1] DOC_M0  ||
#define OMNI_SCAN_PATH_MODE_URI OMNI_U_CONST(0x01)                                                                   // | || [PIN] MODE_URI  ||
/** @brief Leaf 4 mode bit 1 (0x02): '/' segment cursor & traversal firewall enabled. */                             // | || [O.3.1] DOC_M1  ||
#define OMNI_SCAN_PATH_MODE_SEG OMNI_U_CONST(0x02)                                                                   // | || [PIN] MODE_SEG  ||
/** @brief Leaf 4 mode bit 2 (0x04): <TRACK N>, ![.agents], @slot & [C.o[5t]] lexers enabled. */                     // | || [O.3.1] DOC_M2  ||
#define OMNI_SCAN_PATH_MODE_SEMANTIC OMNI_U_CONST(0x04)                                                              // | || [PIN] MODE_SEM  ||
/** @brief Leaf 4 mode bit 3 (0x08): mandatory W^X control/poison/shebang lock armed. */                             // | || [O.3.1] DOC_M3  ||
#define OMNI_SCAN_PATH_MODE_WX_LOCK OMNI_U_CONST(0x08)                                                             // ==| || [PIN] MODE_WX   ||
/** @brief Full 4-bit Leaf 4 mode ceiling (0x0F = URI | SEG | SEMANTIC | WX_LOCK). */                                // | || [O.3.1] DOC_MAL ||
#define OMNI_SCAN_PATH_MODE_ALL OMNI_U_CONST(0x0F)                                                                 // ==| || [PIN] MODE_0X0F ||
/** @brief Count of Leaf 4 mode lane bits (4: URI, SEG, SEMANTIC, WX_LOCK). */                                       // | || [O.3.1] DOC_MC  ||
#define OMNI_SCAN_PATH_MODE_COUNT OMNI_U_CONST(4)                                                                    // | || [PIN] MCNT=4    ||
/** @brief Fail-closed void poison sentinel (0xFF) forcing immediate NULL:HALT (-2). */                              // | || [O.3.1] DOC_VD  ||
#define OMNI_SCAN_PATH_VOID_U8 OMNI_U_CONST(0xFF)                                                                    // | || [PIN] VOID_0XFF ||
/** @brief Byte size of stack-only 12B Leaf 4 policy card POD (omnicode_scan_path_cfg_t). */                         // | || [O.3.1] DOC_C8  ||
#define OMNI_SCAN_PATH_CFG_BYTES OMNI_U_CONST(12)                                                                    // | || [PIN] CFG_12B   ||
/** @brief Byte size of stack-only 20B Leaf 4 Flight Card POD (flight_card_t). */                                    // | || [O.3.1] DOC_F20 ||
#define OMNI_SCAN_PATH_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                            // | || [PIN] FC_20B    ||
/** @brief Floor 2B Leaf 4 baton bit (0x10) matching scan/scan.h OMNI_SCAN_BIT_PATH. */                              // | || [O.3.1] DOC_LB  ||
#define OMNI_SCAN_PATH_LEAF_BIT OMNI_U_CONST(0x10)                                                                   // | || [PIN] BIT_0X10  ||
/** @brief Canonical Floor 2B Leaf 4 baton bit alias (0x10 = semantic path lexer). */                                // | || [O.3.1] DOC_BB  ||
#define OMNI_SCAN_PATH_BATON_BIT OMNI_SCAN_PATH_LEAF_BIT                                                             // | || [PIN] BATON_10  ||
/** @brief Verified upstream Leaf 0..3 cumulative baton mask (0x0F = types..identity). */                            // | || [O.3.1] DOC_UP  ||
#define OMNI_SCAN_PATH_UPSTREAM_IDENTITY_MASK OMNI_U_CONST(0x0F)                                                     // | || [PIN] UP_0X0F   ||
/** @brief Cumulative Floor 2B Leaf 0..4 baton mask (0x1F = types..identity|path). */                                // | || [O.3.1] DOC_CM  ||
#define OMNI_SCAN_PATH_CUMULATIVE_MASK OMNI_U_CONST(0x1F)                                                          // ==| || [PIN] CUM_0X1F  ||
/** @brief Alias of cumulative Floor 2B Leaf 0..4 baton mask (0x1F) for downstream scan.h hub. */                    // | || [O.3.1] DOC_BT  ||
#define OMNI_SCAN_PATH_BATON_MASK OMNI_SCAN_PATH_CUMULATIVE_MASK                                                     // | || [PIN] BTN_0X1F  ||
/** @brief Count of public semantic path/URI/coord lexer helper functions (7). */                                    // | || [O.3.1] DOC_HC  ||
#define OMNI_SCAN_PATH_HELPER_COUNT OMNI_U_CONST(7)                                                                  // | || [PIN] HLPR_7    ||
// || | ---[ O.3.2: Hoverable Axiom Enum Mirror, Poison Probes & Inline Mode Predicate (!__ASSEMBLER__) ]-------------  | || [O.3.2] PROBES  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirror of immutable Floor 2B Leaf 4 Scan Path O.3.1 axioms. */                             // | || [O.3.2] DOC_AX  ||
enum omnicode_scan_path_axiom {                                                                                      // | || [O.3.2] AX_ENUM ||
  OMNI_SCAN_PATH_AXIOM_REV = 5,         /**< ABI interface revision pin (Rev 5). */                                  // | || [O.3.2] AX_REV  ||
  OMNI_SCAN_PATH_AXIOM_SCHEMES = 4,     /**< Canonical URI scheme count (4). */                                      // | || [O.3.2] AX_SCH  ||
  OMNI_SCAN_PATH_AXIOM_MAX_BYTES = 4096,/**< Immutable path byte ceiling (4096 B = 4KiB page). */                    // | || [O.3.2] AX_BYT  ||
  OMNI_SCAN_PATH_AXIOM_MAX_DEPTH = 64,  /**< Immutable path depth ceiling (64). */                                   // | || [O.3.2] AX_DPT  ||
  OMNI_SCAN_PATH_AXIOM_MODE_ALL = 15,   /**< Full 4-bit Leaf 4 mode ceiling (0x0F). */                               // | || [O.3.2] AX_MAL  ||
  OMNI_SCAN_PATH_AXIOM_CFG_BYTES = 12,  /**< Stack-only policy card POD byte size (12 B). */                         // | || [O.3.2] AX_CF12 ||
  OMNI_SCAN_PATH_AXIOM_FC_BYTES = 20,   /**< Stack-only Flight Card POD byte size (20 B). */                         // | || [O.3.2] AX_FC20 ||
  OMNI_SCAN_PATH_AXIOM_BATON_BIT = 16,  /**< Floor 2B Leaf 4 baton bit (0x10). */                                    // | || [O.3.2] AX_BT10 ||
  OMNI_SCAN_PATH_AXIOM_CUM_MASK = 31    /**< Cumulative Floor 2B Leaf 0..4 mask (0x1F). */                           // | || [O.3.2] AX_CM1F ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief Stale ABI revision poison probe (99 != 5 -> -1:ROLLBACK). */                                              // | || [O.3.2] DOC_PRV ||
#define OMNI_SCAN_PATH_POISON_REV ((uint32_t)OMNI_U_CONST(99))                                                       // | || [PIN] PSN_REV   ||
/** @brief Disarmed WX_LOCK probe mask (0x07: missing bit 3 -> -2:HALT). */                                          // | || [O.3.2] DOC_PWX ||
#define OMNI_SCAN_PATH_POISON_NO_WX_MASK ((uint8_t)OMNI_U_CONST(0x07))                                               // | || [PIN] PSN_NOWX  ||
/** @brief Out-of-corridor high-bit probe mask (0x1F > 0x0F -> -1:ROLLBACK). */                                      // | || [O.3.2] DOC_PHM ||
#define OMNI_SCAN_PATH_POISON_HIGH_MASK ((uint8_t)OMNI_U_CONST(0x1F))                                                // | || [PIN] PSN_HIGH  ||
/** @brief Out-of-corridor max_bytes probe (16 < 32 -> -1:ROLLBACK). */                                              // | || [O.3.2] DOC_PBY ||
#define OMNI_SCAN_PATH_POISON_BYTES16 ((uint8_t)OMNI_U_CONST(16))                                                    // | || [PIN] PSN_BYT16 ||
/** @brief Out-of-corridor max_depth probe (1 < 2 -> -1:ROLLBACK). */                                                // | || [O.3.2] DOC_PDP ||
#define OMNI_SCAN_PATH_POISON_DEPTH1 ((uint8_t)OMNI_U_CONST(1))                                                      // | || [PIN] PSN_DPT1  ||
/** @brief Invalid scheme_count_pin probe value (3 != 4 -> -1:ROLLBACK). */                                          // | || [O.3.2] DOC_PSC ||
#define OMNI_SCAN_PATH_POISON_SCHEMES3 ((uint8_t)OMNI_U_CONST(3))                                                    // | || [PIN] PSN_SCH3  ||
/** @brief Narrowed valid mode mask (0x0B: URI|SEG|WX_LOCK without SEMANTIC -> 0:AWAIT). */                          // | || [O.3.2] DOC_NMD ||
#define OMNI_SCAN_PATH_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                                   // | || [PIN] NRW_MODE  ||
/** @brief Tightened valid max_bytes probe (64 B -> 0:AWAIT policy step-down). */                                    // | || [O.3.2] DOC_T64 ||
#define OMNI_SCAN_PATH_TIGHT_BYTES ((uint8_t)OMNI_U_CONST(64))                                                       // | || [PIN] TIGHT_64  ||
/** @brief Tightened valid max_depth probe (2 segments -> 0:AWAIT policy step-down). */                              // | || [O.3.2] DOC_TD2 ||
#define OMNI_SCAN_PATH_TIGHT_DEPTH ((uint8_t)OMNI_U_CONST(2))                                                        // | || [PIN] TIGHT_D2  ||
/** @brief Canary revision stamp (0x5A) verifying rejected resolve_cfg leaves outputs intact. */                     // | || [O.3.2] DOC_CNY ||
#define OMNI_SCAN_PATH_PROBE_CANARY_REV ((uint32_t)OMNI_U_CONST(0x5A))                                               // | || [PIN] CANARY5A  ||
/** @brief Canary uint8 stamp (0x55) verifying failed path/coord parsers leave sinks intact. */                      // | || [O.3.2] DOC_C55 ||
#define OMNI_SCAN_PATH_PROBE_CANARY_U8 ((uint8_t)OMNI_U_CONST(0x55))                                                 // | || [PIN] CANARY55  ||
/** @brief Probe Track 3 cube index (30 = 1 Samuel 6:12 C30.53[-0+++]). */                                           // | || [O.3.2] DOC_PC3 ||
#define OMNI_SCAN_PATH_PROBE_CUBE30 ((uint8_t)OMNI_U_CONST(30))                                                      // | || [PIN] CUBE_30   ||
/** @brief Probe Track 3 intra-cube offset (53 = 1 Samuel 6:12 C30.53[-0+++]). */                                    // | || [O.3.2] DOC_PO5 ||
#define OMNI_SCAN_PATH_PROBE_OFF53 ((uint8_t)OMNI_U_CONST(53))                                                       // | || [PIN] OFF_53    ||
/** @brief Probe Track 0 register slot (-7 = @-7 hal_bus) verifying signed @slot decode. */                          // | || [O.3.2] DOC_PS7 ||
#define OMNI_SCAN_PATH_PROBE_SLOT_N7 ((int8_t)(-7))                                                                  // | || [PIN] SLOT_N7   ||
/** @brief Probe 3-segment path depth (3) verifying segment counter & cursor parity. */                              // | || [O.3.2] DOC_PD3 ||
#define OMNI_SCAN_PATH_PROBE_DEPTH3 ((uint8_t)OMNI_U_CONST(3))                                                       // | || [PIN] DEPTH_3   ||
/** @brief Verify candidate mode mask sits within [0x08..0x0F] with bit 3 WX_LOCK armed. */                          // | || [O.3.2] DOC_MVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.3.2] RET_MVL ||
omni_scan_path_mode_mask_valid(uint8_t mode_mask) OMNI_NOEXCEPT {                                                    // | || [O.3.2] FN_MVL  ||
  const uint8_t low4 = (uint8_t)(mode_mask & OMNI_BITS_MASK_U8(4U));                                                 // | || [O.3.2] MVL_L4  ||
  return (low4 == mode_mask) && ((mode_mask & (uint8_t)OMNI_SCAN_PATH_MODE_WX_LOCK) != 0U);                          // | || [O.3.2] MVL_RET ||
}                                                                                                                    // | || [O.3.2] END_MVL ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Path Policy Clamps & 8B/20B Twin-Rail PODs | Z=0 FALLBACK ]-------------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 valves, and defines 8B/20B Twin-Rail Scan Path PODs.          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps max_bytes & max_depth tunable inside O.3 rails while keeping W^X & traversal firewall locked. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 3 valves; O.4.3 defines schemes, source/status/CPI & 8B/20B PODs. | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 4 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_SCAN_PATH_HAS_GEN_CONFIG 1                                                                              // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_SCAN_PATH_HAS_GEN_CONFIG                                                                                // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_SCAN_PATH_HAS_GEN_CONFIG 0                                                                              // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2B Leaf 4 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_SCAN_PATH_HAS_GEN_CONFIG                                                    // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if !defined(OMNI_SCAN_PATH_DEF_MODE_MASK) && defined(OMNI_SCAN_PATH_DEF_MODE)                                       // | || [O.4.1] BR_MOD  ||
/** @brief Bridge CLI short-form OMNI_SCAN_PATH_DEF_MODE into DEF_MODE_MASK valve. */                                // | || [O.4.1] DOC_BRM ||
#define OMNI_SCAN_PATH_DEF_MODE_MASK OMNI_SCAN_PATH_DEF_MODE                                                         // | || [O.4.1] SET_BRM ||
#endif                                                                                                               // | || [O.4.1] END_BRM ||
#if (OMNI_SCAN_PATH_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                         // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_SCAN_PATH_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_SCAN_PATH_DEF_MODE_MASK) || defined(OMNI_SCAN_PATH_MAX_BYTES)                                     // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or MAX_BYTES override was set. */                        // | || [O.4.1] DOC_IN2 ||
#define OMNI_SCAN_PATH_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_SCAN_PATH_MAX_DEPTH)                                                                              // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D OMNI_SCAN_PATH_MAX_DEPTH override was set. */                          // | || [O.4.1] DOC_IN3 ||
#define OMNI_SCAN_PATH_CFG_INJECTED 1                                                                                // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Provenance: 0 when pure Block 2 O.4.2 scan path fallback defaults apply. */                               // | || [O.4.1] DOC_IN0 ||
#define OMNI_SCAN_PATH_CFG_INJECTED 0                                                                                // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Scan Path Policy Valves & Immutable O.3 Axiom Clamps ]--------------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_SCAN_PATH_DEF_MODE_MASK                                                                                 // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 4 mode mask (default 0x0F; bit 3 WX_LOCK mandatory). */                          // | || [O.4.2] DOC_MOD ||
#define OMNI_SCAN_PATH_DEF_MODE_MASK OMNI_SCAN_PATH_MODE_ALL                                                         // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_SCAN_PATH_DEF_MODE_MASK */                                                                            // | || [O.4.2] END_MOD ||
#ifndef OMNI_SCAN_PATH_MAX_BYTES                                                                                     // | || [O.4.2] IF_BYT  ||
/** @brief Quarantined default path byte length ceiling (default 512, corridor [32..4096]). */                       // | || [O.4.2] DOC_BYT ||
#define OMNI_SCAN_PATH_MAX_BYTES OMNI_SCAN_PATH_DEF_BYTES_FALLBACK                                                   // | || [DFLT] BYT=512  ||
#endif /* OMNI_SCAN_PATH_MAX_BYTES */                                                                                // | || [O.4.2] END_BYT ||
#ifndef OMNI_SCAN_PATH_MAX_DEPTH                                                                                     // | || [O.4.2] IF_DPT  ||
/** @brief Quarantined default path segment depth ceiling (default 32, corridor [2..64]). */                         // | || [O.4.2] DOC_DPT ||
#define OMNI_SCAN_PATH_MAX_DEPTH OMNI_SCAN_PATH_DEF_DEPTH_FALLBACK                                                   // | || [DFLT] DPT=32   ||
#endif /* OMNI_SCAN_PATH_MAX_DEPTH */                                                                                // | || [O.4.2] END_DPT ||
#if (((OMNI_SCAN_PATH_DEF_MODE_MASK) & OMNI_SCAN_PATH_MODE_WX_LOCK) == OMNI_U_CONST(0))                              // | || [O.4.2] CLM_WX  ||
#error "O.4 OMNI_SCAN_PATH_DEF_MODE_MASK must keep bit 3 (0x08 WX_LOCK) armed"                                       // | || [O.4.2] ERR_WX  ||
#endif                                                                                                               // | || [O.4.2] END_CWX ||
#if ((OMNI_SCAN_PATH_DEF_MODE_MASK) > OMNI_SCAN_PATH_MODE_ALL)                                                       // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_SCAN_PATH_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                          // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_SCAN_PATH_MAX_BYTES) < OMNI_SCAN_PATH_MIN_BYTES_ABS)                                                      // | || [O.4.2] CLM_BL  ||
#error "O.4 OMNI_SCAN_PATH_MAX_BYTES fell below O.3 floor (32 B)"                                                    // | || [O.4.2] ERR_BL  ||
#endif                                                                                                               // | || [O.4.2] END_CBL ||
#if ((OMNI_SCAN_PATH_MAX_BYTES) > OMNI_SCAN_PATH_MAX_BYTES_ABS)                                                      // | || [O.4.2] CLM_BH  ||
#error "O.4 OMNI_SCAN_PATH_MAX_BYTES exceeded O.3 ceiling (4096 B)"                                                  // | || [O.4.2] ERR_BH  ||
#endif                                                                                                               // | || [O.4.2] END_CBH ||
#if ((OMNI_SCAN_PATH_MAX_DEPTH) < OMNI_SCAN_PATH_MIN_DEPTH_ABS)                                                      // | || [O.4.2] CLM_DL  ||
#error "O.4 OMNI_SCAN_PATH_MAX_DEPTH fell below O.3 floor (2)"                                                       // | || [O.4.2] ERR_DL  ||
#endif                                                                                                               // | || [O.4.2] END_CDL ||
#if ((OMNI_SCAN_PATH_MAX_DEPTH) > OMNI_SCAN_PATH_MAX_DEPTH_ABS)                                                      // | || [O.4.2] CLM_DH  ||
#error "O.4 OMNI_SCAN_PATH_MAX_DEPTH exceeded O.3 ceiling (64)"                                                      // | || [O.4.2] ERR_DH  ||
#endif                                                                                                               // | || [O.4.2] END_CDH ||
// || | ---[ O.4.3: URI Scheme Enum & 8B/20B Twin-Rail Scan Path PODs (!__ASSEMBLER__) ]------------------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief Canonical URI scheme discriminant (0=NONE, 1=ROM, 2=FAITHNET, 3=VAULTFS). */                              // | || [O.4.3] DOC_URI ||
typedef enum omnicode_uri_scheme {                                                                                   // | || [O.4.3] URI_ENM ||
  OMNI_URI_NONE = 0,     /**< Plain relative, Track, or sovereign BIOS path without scheme://. */                    // | || [O.4.3] URI_NON ||
  OMNI_URI_ROM = 1,      /**< Read-only ROM capsule URI (`rom://...`, e.g. VX02 Scripture ROM). */                   // | || [O.4.3] URI_ROM ||
  OMNI_URI_FAITHNET = 2, /**< Offline-first FaithNet FNP/1 URI (`faithnet://...`). */                                // | || [O.4.3] URI_FNT ||
  OMNI_URI_VAULTFS = 3   /**< Sovereign VaultFS room/zone URI (`vaultfs://...`). */                                  // | || [O.4.3] URI_VFS ||
} omnicode_uri_scheme_t;                                                                                             // | || [O.4.3] URI_END ||
/** @brief 2-bit provenance mask distinguishing fallback (0), config (1), data (2) & both (3). */                    // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_scan_path_source {                                                                             // | || [O.4.3] SRC_ENM ||
  OMNI_SCAN_PATH_SRC_FALLBACK = 0,    /**< Block 2 O.4.2 fallback defaults (0:AWAIT). */                             // | || [O.4.3] SRC_FLB ||
  OMNI_SCAN_PATH_SRC_CONFIG = 1,      /**< Bit 0: compile-time/config override active. */                            // | || [O.4.3] SRC_CFG ||
  OMNI_SCAN_PATH_SRC_DATA = 2,        /**< Bit 1: explicit caller/data policy verified. */                           // | || [O.4.3] SRC_DAT ||
  OMNI_SCAN_PATH_SRC_CONFIG_DATA = 3  /**< Bits 0|1: combined config + data (0:AWAIT). */                            // | || [O.4.3] SRC_CDT ||
} omnicode_scan_path_source_t;                                                                                       // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 4 Scan Path gates (+1/0/-1/-2). */                                 // | || [O.4.3] DOC_T4  ||
typedef enum omnicode_scan_path_status {                                                                             // | || [O.4.3] ST_ENUM ||
  OMNI_SCAN_PATH_PROCEED = 1,   /**< +1:PROCEED: 0x0F path/URI/coord valid & straight. */                            // | || [+1] PROCEED    ||
  OMNI_SCAN_PATH_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, tightened, partial URI or EOF. */                   // | || [0] AWAIT       ||
  OMNI_SCAN_PATH_ROLLBACK = -1, /**< Reject -1:ROLLBACK: traversal '..', '\\', OOB or bad syntax. */                 // | || [-1] ROLLBACK   ||
  OMNI_SCAN_PATH_HALT = -2      /**< NULL:HALT (-2): WX_LOCK off, NUL/0xFF/ctrl or #!. */                            // | || [NULL] HALT     ||
} omnicode_scan_path_status_t;                                                                                       // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_scan_path_cpi_signal {                                                                         // | || [O.4.3] CPI_ENM ||
  OMNI_SCAN_PATH_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed 0x0F identity ground & path lexer. */                   // | || [+1] CPI_CLEAR  ||
  OMNI_SCAN_PATH_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or tightened. */                  // | || [0] CPI_CATCH   ||
  OMNI_SCAN_PATH_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on traversal/OOB drift. */                   // | || [-1] CPI_THROW  ||
  OMNI_SCAN_PATH_CPI_TRIP = -2   /**< NULL:TRIP (-2): Breaker on void/W^X/ctrl/identity fail. */                     // | || [NULL] CPI_TRIP ||
} omnicode_scan_path_cpi_signal_t;                                                                                   // | || [O.4.3] CPI_END ||
/** @brief Stack-only 12B POD Leaf 4 Scan Path policy card (4B align, 0 pad, #[repr(C)] ABI). */                     // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_scan_path_cfg {                                                                              // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;     /**< Interface rev matching OMNI_SCAN_PATH_INTERFACE_REV (0..3). */                      // | || [POD] VERSION   ||
  uint16_t max_bytes;       /**< Active path byte length ceiling [32..4096] (bytes 4..5). */                         // | || [POD] MAX_BYTES ||
  uint8_t mode_mask;        /**< Active Leaf 4 mode mask in [0x08..0x0F] (byte 6). */                                // | || [POD] MODE_MSK  ||
  uint8_t max_depth;        /**< Active path segment depth ceiling [2..64] (byte 7). */                              // | || [POD] MAX_DEPTH ||
  uint8_t scheme_count_pin; /**< Pinned URI scheme count == 4 (byte 8). */                                           // | || [POD] SCHM_PIN  ||
  uint8_t reserved_pad[3];  /**< Explicit zero ABI padding bytes (bytes 9..11). */                                   // | || [POD] PAD_ZERO  ||
} omnicode_scan_path_cfg_t;                                                                                        // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 4 path pins, T4 & 0x1F baton. */                             // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_scan_path_flight_card {                                                                      // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev; /**< Interface rev matching OMNI_SCAN_PATH_INTERFACE_REV (0..3). */                        // | || [FC] INTF_REV   ||
  uint16_t max_bytes;     /**< Resolved path byte ceiling [32..4096] (bytes 4..5). */                                // | || [FC] MAX_BYTES  ||
  uint8_t scheme_count;   /**< Canonical URI scheme count == 4 (byte 6). */                                          // | || [FC] SCHM_4     ||
  uint8_t max_depth;      /**< Resolved path segment depth ceiling [2..64] (byte 7). */                              // | || [FC] MAX_DEPTH  ||
  uint8_t mode_mask;      /**< Resolved Leaf 4 mode mask in [0x08..0x0F] (byte 8). */                                // | || [FC] MODE_MSK   ||
  uint8_t upstream_mask;  /**< Active upstream Leaf 0..3 identity mask 0x0F (byte 9). */                             // | || [FC] UP_MASK    ||
  uint8_t source;         /**< Provenance omnicode_scan_path_source_t (0..3, byte 10). */                            // | || [FC] SOURCE     ||
  uint8_t commit_ok;      /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                          // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;     /**< Block 4 A.1 static & nominal path/URI verdict (byte 12). */                           // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;   /**< Block 4 A.2 fault-inversion & firewall verdict (byte 13). */                          // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;      /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                       // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;     /**< Block 4 A.4 semantic lexers & policy emergence (byte 15). */                          // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;       /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                        // | || [FC] MACRO_CPI  ||
  int8_t micro_si;        /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                           // | || [FC] MICRO_SI   ||
  int8_t final_t4;        /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                      // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;     /**< Cumulative Floor 2B baton (0x1F on commit_ok=1, else 0, byte 19). */                  // | || [FC] BATON_MSK  ||
} omnicode_scan_path_flight_card_t;                                                                                // ==| || [FC] END_FC     ||
/** @brief Internal short alias for Rev 5 axiom inside single-line default POD initializer. */                       // | || [O.4.3] DOC_SR1 ||
#define OMNI_SPT_R OMNI_SCAN_PATH_AXIOM_REV                                                                          // | || [O.4.3] SH_REV  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_PATH_DEF_MODE_MASK. */                                     // | || [O.4.3] DOC_SR2 ||
#define OMNI_SPT_M ((uint8_t)OMNI_SCAN_PATH_DEF_MODE_MASK)                                                           // | || [O.4.3] SH_MOD  ||
/** @brief Internal narrowing-safe u16 alias for OMNI_SCAN_PATH_MAX_BYTES. */                                        // | || [O.4.3] DOC_SR3 ||
#define OMNI_SPT_B ((uint16_t)OMNI_SCAN_PATH_MAX_BYTES)                                                              // | || [O.4.3] SH_BYT  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_PATH_MAX_DEPTH. */                                         // | || [O.4.3] DOC_SR4 ||
#define OMNI_SPT_D ((uint8_t)OMNI_SCAN_PATH_MAX_DEPTH)                                                               // | || [O.4.3] SH_DPT  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_PATH_SCHEME_COUNT. */                                      // | || [O.4.3] DOC_SR5 ||
#define OMNI_SPT_S ((uint8_t)OMNI_SCAN_PATH_SCHEME_COUNT)                                                            // | || [O.4.3] SH_SCH  ||
/** @brief Internal explicit zero-padding array initializer for 12B omnicode_scan_path_cfg_t. */                     // | || [O.4.3] DOC_PZ  ||
#define OMNI_SPT_Z {0U, 0U, 0U}                                                                                      // | || [O.4.3] SH_PAD  ||
/** @brief Internal combined tail initializer (scheme_count_pin + 3B zero pad) for 12B POD. */                       // | || [O.4.3] DOC_TL  ||
#define OMNI_SPT_T OMNI_SPT_S, OMNI_SPT_Z                                                                            // | || [O.4.3] SH_TAIL ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 scan path policy valves. */                      // | || [O.4.3] DOC_INI ||
#define OMNI_SCAN_PATH_DEFAULT_CFG {OMNI_SPT_R, OMNI_SPT_B, OMNI_SPT_M, OMNI_SPT_D, OMNI_SPT_T}                      // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline u8 alias for un-overridden survival fallback mode mask (0x0F). */                       // | || [O.4.3] DOC_FM  ||
#define OMNI_SPT_FM ((uint8_t)OMNI_SCAN_PATH_MODE_ALL)                                                               // | || [O.4.3] FB_MOD  ||
/** @brief Internal baseline u16 alias for un-overridden max_bytes fallback (512). */                                // | || [O.4.3] DOC_FB  ||
#define OMNI_SPT_FB ((uint16_t)OMNI_SCAN_PATH_DEF_BYTES_FALLBACK)                                                    // | || [O.4.3] FB_BYT  ||
/** @brief Internal baseline u8 alias for un-overridden max_depth fallback (32). */                                  // | || [O.4.3] DOC_FD  ||
#define OMNI_SPT_FD ((uint8_t)OMNI_SCAN_PATH_DEF_DEPTH_FALLBACK)                                                     // | || [O.4.3] FB_DPT  ||
/** @brief Pure baseline survival fallback Leaf 4 POD initializer (0x0F, 512B, depth=32, 4). */                      // | || [O.4.3] DOC_FBC ||
#define OMNI_SCAN_PATH_FALLBACK_CFG {OMNI_SPT_R, OMNI_SPT_FB, OMNI_SPT_FM, OMNI_SPT_FD, OMNI_SPT_T}                  // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Acts like a straight-highway tollgate checking links, Track names, and verse labels    : || [O.5] HUMAN     ||
// ||   :   before any file opens, refusing traversal tricks (`..`), backslashes, or broken bytes without side effects. : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 2B Leaf 4 (0x0F -> 0x1F) over   : || [O.5] ENGINE    ||
// ||   :   identity.h: ASM-safe Rev 5/scheme/corridor pins, 3 clamped valves & 12B/20B Twin-Rail PODs ahead of scan.h. : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 2B Leaf 4); yielding across OPENING --> BODY to semantic path/URI lexers.  : || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Semantic Path, URI & Coord Lexers + Policy | [Z:+1] BODY   || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Path/URI/Coord Lexers | [B.2] Policy Resolver | [B.3] Eval | [B.4] Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 2B Leaf 4 zero-heap URI, path, Track, agents & hypercube coord lexer.  | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Path & Coord Engine : Poison firewall, URI classify, '/' cursor, <TRACK N>, ![.agents], @/C. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Policy Cards & Res  : Default/fallback 8B builders, validate_cfg & atomic OMNI_RESTRICT res. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Policy Evaluators   : Monotone t4_meet, protocol_status & policy-aware eval_path gate.       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract : Pure Y-Space boundary yielding cleanly to Block 4 DAR verification.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Zero-Heap Firewall, URI Classifier, Segment Cursor & Semantic Lexers (7) | Z=0 PATH ]---------+ || [B.1] PATH_ENG  ||
// || | DOC: WHAT - Guards printable ASCII/W^X, classifies URI schemes, steps '/' segments & lexes Track/agents/@/Cube. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops NUL/0xFF/ctrl (-2) and '..'/backslash/OOB (-1) before readers, VaultFS, or ROM loaders run.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - B.1.1 implements URI/firewall/segment core; B.1.2 implements <TRACK N>, ![.agents], @slot & Cube.   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: W^X Poison Guard, URI Scheme Classifier, Segment Cursor & Full Path Validator ]-------------------- | || [B.1.1] URI_SEG ||
/** @brief Return true when raw bytes carry NUL, 0xFF, non-printable ASCII (<0x20/>0x7E) or #!. */                   // | || [B.1.1] DOC_PSN ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.1] RET_PSN ||
omni_scan_path_has_poison_bytes_(const char *ptr, size_t len) OMNI_NOEXCEPT {                                        // | || [B.1.1] FN_PSN  ||
  size_t i = 0U;                                                                                                     // | || [B.1.1] PSN_I   ||
  if (ptr == OMNI_NULL) { return false; }                                                                            // | || [B.1.1] PSN_NUL ||
  if (omni_span_has_shebang(ptr, len)) { return true; }                                                              // | || [B.1.1] PSN_SHB ||
  for (i = 0U; i < len; ++i) {                                                                                       // | || [B.1.1] PSN_LP  ||
    const unsigned char b = (unsigned char)ptr[i];                                                                   // | || [B.1.1] PSN_B   ||
    if ((b < (unsigned char)OMNI_SCAN_ASCII_MIN) || (b > (unsigned char)OMNI_SCAN_ASCII_MAX)) {                      // | || [B.1.1] PSN_RNG ||
      return true;                                                                                                   // | || [B.1.1] PSN_HIT ||
    }                                                                                                                // | || [B.1.1] PSN_E1  ||
  }                                                                                                                  // | || [B.1.1] PSN_ELP ||
  return false;                                                                                                    // ==| || [B.1.1] PSN_OK  ||
}                                                                                                                    // | || [B.1.1] END_PSN ||
/** @brief Classify URI scheme (NONE/ROM/FAITHNET/VAULTFS) & split remainder atomically. */                          // | || [B.1.1] DOC_URI ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status omni_scan_path_classify_uri(                             // | || [B.1.1] FN_URI1 ||
    omni_slice_t raw, omnicode_uri_scheme_t *out_scheme, omni_slice_t *out_rest) OMNI_NOEXCEPT {                     // | || [B.1.1] FN_URI2 ||
  omni_slice_t s;                                                                                                    // | || [B.1.1] URI_S   ||
  omnicode_uri_scheme_t sch = OMNI_URI_NONE;                                                                         // | || [B.1.1] URI_SC  ||
  omni_slice_t rest;                                                                                                 // | || [B.1.1] URI_RS  ||
  if (omni_scan_path_has_poison_bytes_(raw.ptr, raw.len)) { return OMNI_SCAN_PATH_HALT; }                            // | || [B.1.1] URI_HLT ||
  OMNI_THROW_IF(                                                                                                     // | || [B.1.1] URI_NL1 ||
      (raw.ptr == OMNI_NULL) || (out_scheme == OMNI_NULL) || (out_rest == OMNI_NULL),                                // | || [B.1.1] URI_NL2 ||
      OMNI_SCAN_PATH_ROLLBACK);                                                                                      // | || [B.1.1] URI_NL3 ||
  s = omni_slice_trim(raw);                                                                                          // | || [B.1.1] URI_TRM ||
  OMNI_THROW_IF(omni_slice_is_empty(s), OMNI_SCAN_PATH_ROLLBACK);                                                    // | || [B.1.1] URI_EMP ||
  if (OMNI_SLICE_STARTS_WITH_LIT(s, "rom://")) {                                                                     // | || [B.1.1] URI_RM  ||
    sch = OMNI_URI_ROM;                                                                                              // | || [B.1.1] URI_SRM ||
    rest = omni_slice_sub(s, (size_t)OMNI_SCAN_PATH_ROM_PFX_LEN, s.len);                                             // | || [B.1.1] URI_RRM ||
  } else if (OMNI_SLICE_STARTS_WITH_LIT(s, "faithnet://")) {                                                         // | || [B.1.1] URI_FN  ||
    sch = OMNI_URI_FAITHNET;                                                                                         // | || [B.1.1] URI_SFN ||
    rest = omni_slice_sub(s, (size_t)OMNI_SCAN_PATH_FNET_PFX_LEN, s.len);                                            // | || [B.1.1] URI_RFN ||
  } else if (OMNI_SLICE_STARTS_WITH_LIT(s, "vaultfs://")) {                                                          // | || [B.1.1] URI_VF  ||
    sch = OMNI_URI_VAULTFS;                                                                                          // | || [B.1.1] URI_SVF ||
    rest = omni_slice_sub(s, (size_t)OMNI_SCAN_PATH_VFS_PFX_LEN, s.len);                                             // | || [B.1.1] URI_RVF ||
  } else {                                                                                                           // | || [B.1.1] URI_ELS ||
    OMNI_THROW_IF(omni_slice_find_str(s, "://") >= 0, OMNI_SCAN_PATH_ROLLBACK);                                      // | || [B.1.1] URI_UNK ||
    *out_scheme = OMNI_URI_NONE;                                                                                     // | || [B.1.1] URI_WN  ||
    *out_rest = s;                                                                                                   // | || [B.1.1] URI_WRN ||
    return OMNI_SCAN_PATH_PROCEED;                                                                                   // | || [B.1.1] URI_OKN ||
  }                                                                                                                  // | || [B.1.1] URI_E1  ||
  *out_scheme = sch;                                                                                                 // | || [B.1.1] URI_WS  ||
  *out_rest = rest;                                                                                                  // | || [B.1.1] URI_WR  ||
  OMNI_CLEAR_IF(!omni_slice_is_empty(rest), OMNI_SCAN_PATH_PROCEED);                                                 // | || [B.1.1] URI_CLR ||
  return OMNI_SCAN_PATH_AWAIT;                                                                                     // ==| || [B.1.1] URI_AWT ||
}                                                                                                                    // | || [B.1.1] END_URI ||
/** @brief Advance *cursor by one '/' segment: poison (-2), '\\'/'..'/'//' (-1), EOF (0). */                         // | || [B.1.1] DOC_SEG ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status omni_scan_path_next_segment(                             // | || [B.1.1] FN_SEG1 ||
    omni_slice_t path, size_t *cursor, omni_slice_t *out_seg) OMNI_NOEXCEPT {                                        // | || [B.1.1] FN_SEG2 ||
  size_t pos;                                                                                                        // | || [B.1.1] SEG_POS ||
  size_t i;                                                                                                          // | || [B.1.1] SEG_I   ||
  omni_slice_t seg;                                                                                                  // | || [B.1.1] SEG_VAL ||
  if (omni_scan_path_has_poison_bytes_(path.ptr, path.len)) { return OMNI_SCAN_PATH_HALT; }                          // | || [B.1.1] SEG_HLT ||
  OMNI_THROW_IF(                                                                                                     // | || [B.1.1] SEG_NL1 ||
      (path.ptr == OMNI_NULL) || (cursor == OMNI_NULL) || (out_seg == OMNI_NULL),                                    // | || [B.1.1] SEG_NL2 ||
      OMNI_SCAN_PATH_ROLLBACK);                                                                                      // | || [B.1.1] SEG_NL3 ||
  pos = *cursor;                                                                                                     // | || [B.1.1] SEG_LD  ||
  if (pos >= path.len) { return OMNI_SCAN_PATH_AWAIT; }                                                              // | || [B.1.1] SEG_EOF ||
  if ((pos == 0U) && (path.ptr[0] == OMNI_SCAN_PATH_SEP_CH)) { pos = 1U; }                                           // | || [B.1.1] SEG_SL0 ||
  if (pos >= path.len) {                                                                                             // | || [B.1.1] SEG_TRL ||
    *cursor = path.len;                                                                                              // | || [B.1.1] SEG_ADV ||
    return OMNI_SCAN_PATH_AWAIT;                                                                                     // | || [B.1.1] SEG_EAW ||
  }                                                                                                                  // | || [B.1.1] SEG_E1  ||
  for (i = pos; i < path.len; ++i) {                                                                                 // | || [B.1.1] SEG_LP  ||
    if (path.ptr[i] == OMNI_SCAN_PATH_BSLASH_CH) { return OMNI_SCAN_PATH_ROLLBACK; }                                 // | || [B.1.1] SEG_BSL ||
    if (path.ptr[i] == OMNI_SCAN_PATH_SEP_CH) { break; }                                                             // | || [B.1.1] SEG_BRK ||
  }                                                                                                                  // | || [B.1.1] SEG_ELP ||
  seg = omni_slice_sub(path, pos, i);                                                                                // | || [B.1.1] SEG_SUB ||
  OMNI_THROW_IF(omni_slice_is_empty(seg) || OMNI_SLICE_EQ_LIT(seg, ".."), OMNI_SCAN_PATH_ROLLBACK);                  // | || [B.1.1] SEG_TRV ||
  *out_seg = seg;                                                                                                    // | || [B.1.1] SEG_WR  ||
  *cursor = (i < path.len) ? (i + 1U) : path.len;                                                                    // | || [B.1.1] SEG_CUR ||
  return OMNI_SCAN_PATH_PROCEED;                                                                                   // ==| || [B.1.1] SEG_OK  ||
}                                                                                                                    // | || [B.1.1] END_SEG ||
// || | ---[ B.1.2: <TRACK N> : {Role}, ![.agents], @Register/Site Token & [C<cube>.<off>[<5trits>]] Lexers ]---------  | || [B.1.2] SEMLEX  ||
/** @brief Recognize `<TRACK N> : {Role}` directory segment (`N in 0..7`) atomically. */                             // | || [B.1.2] DOC_TRK ||
OMNI_NODISCARD static inline bool omni_scan_path_parse_track_dir(                                                    // | || [B.1.2] FN_TRK1 ||
    omni_slice_t seg, uint8_t *out_track, omni_slice_t *out_role) OMNI_NOEXCEPT {                                    // | || [B.1.2] FN_TRK2 ||
  const size_t pfx = (size_t)OMNI_SCAN_PATH_TRACK_PFX_LEN;                                                           // | || [B.1.2] TRK_PFX ||
  omni_slice_t s;                                                                                                    // | || [B.1.2] TRK_S   ||
  omni_slice_t rest;                                                                                                 // | || [B.1.2] TRK_RST ||
  omni_slice_t role;                                                                                                 // | || [B.1.2] TRK_ROL ||
  char d = '\0';                                                                                                     // | || [B.1.2] TRK_DIG ||
  if ((seg.ptr == OMNI_NULL) || (out_track == OMNI_NULL) || (out_role == OMNI_NULL)) {                               // | || [B.1.2] TRK_NUL ||
    return false;                                                                                                    // | || [B.1.2] TRK_FN  ||
  }                                                                                                                  // | || [B.1.2] TRK_EN  ||
  if (omni_scan_path_has_poison_bytes_(seg.ptr, seg.len)) { return false; }                                          // | || [B.1.2] TRK_PSN ||
  s = omni_slice_trim(seg);                                                                                          // | || [B.1.2] TRK_TRM ||
  if ((s.len < (size_t)OMNI_SCAN_PATH_TRACK_MIN_LEN) || !OMNI_SLICE_STARTS_WITH_LIT(s, "<TRACK ")) {                 // | || [B.1.2] TRK_HDR ||
    return false;                                                                                                    // | || [B.1.2] TRK_F1  ||
  }                                                                                                                  // | || [B.1.2] TRK_E1  ||
  d = s.ptr[pfx];                                                                                                    // | || [B.1.2] TRK_CH  ||
  if ((d < '0') || (d > ('0' + (char)OMNI_SCAN_PATH_TRACK_MAX))                                                      // | || [B.1.2] TRK_DG1 ||
      || (s.ptr[pfx + 1U] != OMNI_SCAN_PATH_GT_CH)) {                                                                // | || [B.1.2] TRK_GT  ||
    return false;                                                                                                    // | || [B.1.2] TRK_F2  ||
  }                                                                                                                  // | || [B.1.2] TRK_E2  ||
  rest = omni_slice_trim(omni_slice_sub(s, pfx + (size_t)OMNI_SCAN_PATH_COORD_PFX_LEN, s.len));                      // | || [B.1.2] TRK_RS1 ||
  if ((rest.len <= 1U) || (rest.ptr[0] != OMNI_SCAN_PATH_COLON_CH)) { return false; }                                // | || [B.1.2] TRK_COL ||
  rest = omni_slice_trim(omni_slice_sub(rest, 1U, rest.len));                                                        // | || [B.1.2] TRK_RS2 ||
  if ((rest.len <= (size_t)OMNI_SCAN_PATH_COORD_PFX_LEN)                                                             // | || [B.1.2] TRK_LB1 ||
      || (rest.ptr[0] != OMNI_SCAN_PATH_LBRACE_CH)                                                                   // | || [B.1.2] TRK_LB2 ||
      || (rest.ptr[rest.len - 1U] != OMNI_SCAN_PATH_RBRACE_CH)) {                                                    // | || [B.1.2] TRK_RB  ||
    return false;                                                                                                    // | || [B.1.2] TRK_F3  ||
  }                                                                                                                  // | || [B.1.2] TRK_E3  ||
  role = omni_slice_trim(omni_slice_sub(rest, 1U, rest.len - 1U));                                                   // | || [B.1.2] TRK_SUB ||
  if (omni_slice_is_empty(role)) { return false; }                                                                   // | || [B.1.2] TRK_EMP ||
  *out_track = (uint8_t)(d - '0');                                                                                   // | || [B.1.2] TRK_WT  ||
  *out_role = role;                                                                                                  // | || [B.1.2] TRK_WR  ||
  return true;                                                                                                     // ==| || [B.1.2] TRK_OK  ||
}                                                                                                                    // | || [B.1.2] END_TRK ||
/** @brief Recognize sovereign `![.agents]` root prefix & extract optional remainder path. */                        // | || [B.1.2] DOC_AGT ||
OMNI_NODISCARD static inline bool omni_scan_path_is_agents_root(                                                     // | || [B.1.2] FN_AGT1 ||
    omni_slice_t raw, omni_slice_t *out_rest) OMNI_NOEXCEPT {                                                        // | || [B.1.2] FN_AGT2 ||
  const size_t pfx = (size_t)OMNI_SCAN_PATH_AGENTS_PFX_LEN;                                                          // | || [B.1.2] AGT_PFX ||
  omni_slice_t s;                                                                                                    // | || [B.1.2] AGT_S   ||
  if ((raw.ptr == OMNI_NULL) || (out_rest == OMNI_NULL)) { return false; }                                           // | || [B.1.2] AGT_NUL ||
  if (omni_scan_path_has_poison_bytes_(raw.ptr, raw.len)) { return false; }                                          // | || [B.1.2] AGT_PSN ||
  s = omni_slice_trim(raw);                                                                                          // | || [B.1.2] AGT_TRM ||
  if (!OMNI_SLICE_STARTS_WITH_LIT(s, "![.agents]")) { return false; }                                                // | || [B.1.2] AGT_HDR ||
  if (s.len == pfx) {                                                                                                // | || [B.1.2] AGT_EX  ||
    *out_rest = omni_slice_empty();                                                                                  // | || [B.1.2] AGT_W0  ||
    return true;                                                                                                     // | || [B.1.2] AGT_OK0 ||
  }                                                                                                                  // | || [B.1.2] AGT_E1  ||
  if (s.ptr[pfx] != OMNI_SCAN_PATH_SEP_CH) { return false; }                                                         // | || [B.1.2] AGT_SL  ||
  *out_rest = omni_slice_sub(s, pfx + 1U, s.len);                                                                    // | || [B.1.2] AGT_WR  ||
  return true;                                                                                                     // ==| || [B.1.2] AGT_OK  ||
}                                                                                                                    // | || [B.1.2] END_AGT ||
/** @brief Return true when ch is an ASCII letter, digit, '_', '.', or '-' for @alias tokens. */                     // | || [B.1.2] DOC_IDC ||
OMNI_NODISCARD static inline bool omni_scan_path_is_alias_ch_(char ch, bool first) OMNI_NOEXCEPT {                   // | || [B.1.2] FN_IDC  ||
  const bool alpha = ((ch >= 'a') && (ch <= 'z')) || ((ch >= 'A') && (ch <= 'Z'))                                    // | || [B.1.2] IDC_AL  ||
      || (ch == OMNI_SCAN_PATH_UNDER_CH);                                                                            // | || [B.1.2] IDC_UN  ||
  const bool tail = ((ch >= '0') && (ch <= '9')) || (ch == OMNI_SCAN_PATH_DOT_CH)                                    // | || [B.1.2] IDC_TL  ||
      || (ch == OMNI_SCAN_PATH_MINUS_CH);                                                                            // | || [B.1.2] IDC_MN  ||
  return first ? alpha : (alpha || tail);                                                                          // ==| || [B.1.2] IDC_RET ||
}                                                                                                                    // | || [B.1.2] END_IDC ||
/** @brief Lex `@-13..@+13` signed register slot OR named `@alias` site token atomically. */                         // | || [B.1.2] DOC_AT  ||
OMNI_NODISCARD static inline bool omni_scan_path_parse_at_token(                                                     // | || [B.1.2] FN_AT1  ||
    omni_slice_t tok, bool *out_is_numeric, int8_t *out_slot,                                                        // | || [B.1.2] FN_AT2  ||
    omni_slice_t *out_name) OMNI_NOEXCEPT {                                                                          // | || [B.1.2] FN_AT3  ||
  omni_slice_t s;                                                                                                    // | || [B.1.2] AT_S    ||
  omni_slice_t body;                                                                                                 // | || [B.1.2] AT_BDY  ||
  int8_t slot = 0;                                                                                                   // | || [B.1.2] AT_SLT  ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] AT_I    ||
  if ((tok.ptr == OMNI_NULL) || (out_is_numeric == OMNI_NULL) || (out_slot == OMNI_NULL)                             // | || [B.1.2] AT_N1   ||
      || (out_name == OMNI_NULL)) {                                                                                  // | || [B.1.2] AT_N2   ||
    return false;                                                                                                    // | || [B.1.2] AT_FN   ||
  }                                                                                                                  // | || [B.1.2] AT_EN   ||
  if (omni_scan_path_has_poison_bytes_(tok.ptr, tok.len)) { return false; }                                          // | || [B.1.2] AT_PSN  ||
  s = omni_slice_trim(tok);                                                                                          // | || [B.1.2] AT_TRM  ||
  if ((s.len <= 1U) || (s.ptr[0] != OMNI_SCAN_PATH_AT_CH)) { return false; }                                         // | || [B.1.2] AT_HDR  ||
  body = omni_slice_sub(s, 1U, s.len);                                                                               // | || [B.1.2] AT_SUB  ||
  if ((body.ptr[0] == OMNI_SCAN_PATH_MINUS_CH) || (body.ptr[0] == OMNI_SCAN_PATH_PLUS_CH)                            // | || [B.1.2] AT_NM1  ||
      || ((body.ptr[0] >= '0') && (body.ptr[0] <= '9'))) {                                                           // | || [B.1.2] AT_NM2  ||
    if (!omni_parse_i8_slice(body, &slot) || (slot < (int8_t)OMNI_SCAN_PATH_SLOT_MIN)                                // | || [B.1.2] AT_PR1  ||
        || (slot > (int8_t)OMNI_SCAN_PATH_SLOT_MAX)) {                                                               // | || [B.1.2] AT_PR2  ||
      return false;                                                                                                  // | || [B.1.2] AT_F1   ||
    }                                                                                                                // | || [B.1.2] AT_E1   ||
    *out_is_numeric = true;                                                                                          // | || [B.1.2] AT_W1   ||
    *out_slot = slot;                                                                                                // | || [B.1.2] AT_W2   ||
    *out_name = body;                                                                                                // | || [B.1.2] AT_W3   ||
    return true;                                                                                                     // | || [B.1.2] AT_OK1  ||
  }                                                                                                                  // | || [B.1.2] AT_ENM  ||
  if (!omni_scan_path_is_alias_ch_(body.ptr[0], true)) { return false; }                                             // | || [B.1.2] AT_AL0  ||
  for (i = 1U; i < body.len; ++i) {                                                                                  // | || [B.1.2] AT_LP   ||
    if (!omni_scan_path_is_alias_ch_(body.ptr[i], false)) { return false; }                                          // | || [B.1.2] AT_ALN  ||
  }                                                                                                                  // | || [B.1.2] AT_ELP  ||
  *out_is_numeric = false;                                                                                           // | || [B.1.2] AT_W4   ||
  *out_slot = 0;                                                                                                     // | || [B.1.2] AT_W5   ||
  *out_name = body;                                                                                                  // | || [B.1.2] AT_W6   ||
  return true;                                                                                                     // ==| || [B.1.2] AT_OK2  ||
}                                                                                                                    // | || [B.1.2] END_AT  ||
/** @brief Lex `[C<0..127>.<0..242>[<5trits>]]` Track 3 VX02 coordinate slice atomically. */                         // | || [B.1.2] DOC_CRD ||
OMNI_NODISCARD static inline bool omni_scan_path_parse_cube_slice(                                                   // | || [B.1.2] FN_CRD1 ||
    omni_slice_t tok, uint8_t *out_cube, uint8_t *out_off, omni_slice_t *out_trits) OMNI_NOEXCEPT {                  // | || [B.1.2] FN_CRD2 ||
  const size_t p2 = (size_t)OMNI_SCAN_PATH_COORD_PFX_LEN;                                                            // | || [B.1.2] CRD_P2  ||
  const size_t s2 = (size_t)OMNI_SCAN_PATH_COORD_SFX_LEN;                                                            // | || [B.1.2] CRD_S2  ||
  const size_t t5 = (size_t)OMNI_SCAN_PATH_TRITS_LEN;                                                                // | || [B.1.2] CRD_T5  ||
  omni_slice_t s;                                                                                                    // | || [B.1.2] CRD_S   ||
  omni_slice_t inner;                                                                                                // | || [B.1.2] CRD_IN  ||
  omni_slice_t left;                                                                                                 // | || [B.1.2] CRD_LF  ||
  omni_slice_t right;                                                                                                // | || [B.1.2] CRD_RT  ||
  omni_slice_t off_sl;                                                                                               // | || [B.1.2] CRD_OS  ||
  omni_slice_t tri_sl;                                                                                               // | || [B.1.2] CRD_TS  ||
  uint8_t cube = 0U;                                                                                                 // | || [B.1.2] CRD_CB  ||
  uint8_t off = 0U;                                                                                                  // | || [B.1.2] CRD_OF  ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] CRD_I   ||
  if ((tok.ptr == OMNI_NULL) || (out_cube == OMNI_NULL) || (out_off == OMNI_NULL)                                    // | || [B.1.2] CRD_N1  ||
      || (out_trits == OMNI_NULL)) {                                                                                 // | || [B.1.2] CRD_N2  ||
    return false;                                                                                                    // | || [B.1.2] CRD_FN  ||
  }                                                                                                                  // | || [B.1.2] CRD_EN  ||
  if (omni_scan_path_has_poison_bytes_(tok.ptr, tok.len)) { return false; }                                          // | || [B.1.2] CRD_PSN ||
  s = omni_slice_trim(tok);                                                                                          // | || [B.1.2] CRD_TRM ||
  if ((s.len < (size_t)OMNI_SCAN_PATH_COORD_MIN_LEN) || !OMNI_SLICE_STARTS_WITH_LIT(s, "[C")                         // | || [B.1.2] CRD_HD1 ||
      || (s.ptr[s.len - s2] != OMNI_SCAN_PATH_RBRK_CH)                                                               // | || [B.1.2] CRD_HD2 ||
      || (s.ptr[s.len - 1U] != OMNI_SCAN_PATH_RBRK_CH)) {                                                            // | || [B.1.2] CRD_HD3 ||
    return false;                                                                                                    // | || [B.1.2] CRD_F1  ||
  }                                                                                                                  // | || [B.1.2] CRD_E1  ||
  inner = omni_slice_sub(s, p2, s.len - s2);                                                                         // | || [B.1.2] CRD_SUB ||
  if (!omni_split_once_char(inner, OMNI_SCAN_PATH_DOT_CH, &left, &right)                                             // | || [B.1.2] CRD_SP1 ||
      || !omni_split_once_char(right, OMNI_SCAN_PATH_LBRK_CH, &off_sl, &tri_sl)) {                                   // | || [B.1.2] CRD_SP2 ||
    return false;                                                                                                    // | || [B.1.2] CRD_F2  ||
  }                                                                                                                  // | || [B.1.2] CRD_E2  ||
  if ((tri_sl.len != t5) || !omni_parse_u8_slice(left, &cube)                                                        // | || [B.1.2] CRD_C1  ||
      || (cube > (uint8_t)OMNI_SCAN_PATH_CUBE_MAX) || !omni_parse_u8_slice(off_sl, &off)                             // | || [B.1.2] CRD_C2  ||
      || (off > (uint8_t)OMNI_SCAN_PATH_INTRA_MAX)) {                                                                // | || [B.1.2] CRD_C3  ||
    return false;                                                                                                    // | || [B.1.2] CRD_F3  ||
  }                                                                                                                  // | || [B.1.2] CRD_E3  ||
  for (i = 0U; i < t5; ++i) {                                                                                        // | || [B.1.2] CRD_LP  ||
    const char ch = tri_sl.ptr[i];                                                                                   // | || [B.1.2] CRD_CH  ||
    if ((ch != OMNI_SCAN_PATH_MINUS_CH) && (ch != OMNI_SCAN_PATH_ZERO_CH)                                            // | || [B.1.2] CRD_G1  ||
        && (ch != OMNI_SCAN_PATH_PLUS_CH)) {                                                                         // | || [B.1.2] CRD_G2  ||
      return false;                                                                                                  // | || [B.1.2] CRD_F4  ||
    }                                                                                                                // | || [B.1.2] CRD_E4  ||
  }                                                                                                                  // | || [B.1.2] CRD_ELP ||
  *out_cube = cube;                                                                                                  // | || [B.1.2] CRD_WC  ||
  *out_off = off;                                                                                                    // | || [B.1.2] CRD_WO  ||
  *out_trits = tri_sl;                                                                                               // | || [B.1.2] CRD_WT  ||
  return true;                                                                                                     // ==| || [B.1.2] CRD_OK  ||
}                                                                                                                    // | || [B.1.2] END_CRD ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Twin-Rail 8B Policy Builders, Validator & Atomic Resolver | Z=0 POLICY ]--------------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Builds 8B policy cards, validates WX_LOCK/void/corridors (B.2.1) & resolves OMNI_RESTRICT (B.2.2).  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces validate_cfg(NULL) -> -1:ROLLBACK parity & atomic non-mutation on every error path.        | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 traps void/0-rev/WX unlock (-2) & stale/OOB corridors (-1); B.2.2 writes sinks only on OK.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Policy Card Builders, Monotone T4 Meet & Stack-Only 8B Validator ]--------------------------------- | || [B.2.1] POL_BLD ||
/** @brief Return the compiled active Leaf 4 Scan Path 8B policy card. */                                            // | || [B.2.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_scan_path_cfg_t                                                                // | || [B.2.1] RET_DCF ||
omni_scan_path_default_cfg(void) OMNI_NOEXCEPT {                                                                     // | || [B.2.1] FN_DCF  ||
  const omnicode_scan_path_cfg_t cfg = OMNI_SCAN_PATH_DEFAULT_CFG;                                                   // | || [B.2.1] DCF_VAR ||
  return cfg;                                                                                                      // ==| || [B.2.1] DCF_RET ||
}                                                                                                                    // | || [B.2.1] END_DCF ||
/** @brief Return the pure baseline survival fallback Leaf 4 Scan Path 8B policy card. */                            // | || [B.2.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_scan_path_cfg_t                                                                // | || [B.2.1] RET_FCF ||
omni_scan_path_fallback_cfg(void) OMNI_NOEXCEPT {                                                                    // | || [B.2.1] FN_FCF  ||
  const omnicode_scan_path_cfg_t cfg = OMNI_SCAN_PATH_FALLBACK_CFG;                                                  // | || [B.2.1] FCF_VAR ||
  return cfg;                                                                                                      // ==| || [B.2.1] FCF_RET ||
}                                                                                                                    // | || [B.2.1] END_FCF ||
/** @brief Quad-state T4 lattice meet returning the stricter of two -SI path statuses. */                            // | || [B.2.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status omni_scan_path_t4_meet(                                  // | || [B.2.1] FN_MT1  ||
    enum omnicode_scan_path_status a, enum omnicode_scan_path_status b) OMNI_NOEXCEPT {                              // | || [B.2.1] FN_MT2  ||
  if (((int)a <= (int)OMNI_SCAN_PATH_HALT) || ((int)b <= (int)OMNI_SCAN_PATH_HALT)) {                                // | || [B.2.1] MT_HLT  ||
    return OMNI_SCAN_PATH_HALT;                                                                                      // | || [B.2.1] MT_RH   ||
  }                                                                                                                  // | || [B.2.1] MT_EH   ||
  if (((int)a == (int)OMNI_SCAN_PATH_ROLLBACK) || ((int)b == (int)OMNI_SCAN_PATH_ROLLBACK)) {                        // | || [B.2.1] MT_RBK  ||
    return OMNI_SCAN_PATH_ROLLBACK;                                                                                  // | || [B.2.1] MT_RR   ||
  }                                                                                                                  // | || [B.2.1] MT_ER   ||
  if (((int)a == (int)OMNI_SCAN_PATH_AWAIT) || ((int)b == (int)OMNI_SCAN_PATH_AWAIT)) {                              // | || [B.2.1] MT_AWT  ||
    return OMNI_SCAN_PATH_AWAIT;                                                                                     // | || [B.2.1] MT_RA   ||
  }                                                                                                                  // | || [B.2.1] MT_EA   ||
  return OMNI_SCAN_PATH_PROCEED;                                                                                   // ==| || [B.2.1] MT_RET  ||
}                                                                                                                    // | || [B.2.1] END_MT  ||
/** @brief Validate a 12B Leaf 4 policy card (+1 nominal, 0 narrow/tight, -1 RBK, -2 HALT). */                       // | || [B.2.1] DOC_VCF ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [B.2.1] RET_VCF ||
omni_scan_path_validate_cfg(const omnicode_scan_path_cfg_t *cfg) OMNI_NOEXCEPT {                                     // | || [B.2.1] FN_VCF  ||
  const uint8_t void8 = (uint8_t)OMNI_SCAN_PATH_VOID_U8;                                                             // | || [B.2.1] VOID8   ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  bool corridor_ok;                                                                                                  // | || [B.2.1] VAR_CR  ||
  bool nominal;                                                                                                      // | || [B.2.1] VAR_NM  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_SCAN_PATH_ROLLBACK);                                                          // | || [B.2.1] VCF_NUL ||
  healthy = (cfg->version_tag != 0U) && (cfg->version_tag != OMNI_SCAN_VOID_REV32)                                   // | || [B.2.1] VCF_VD0 ||
      && (cfg->max_bytes != (uint16_t)OMNI_SCAN_TYPES_VOID_U16)                                                      // | || [B.2.1] VCF_VB  ||
      && (cfg->mode_mask != void8)                                                                                   // | || [B.2.1] VCF_VD1 ||
      && ((cfg->mode_mask & (uint8_t)OMNI_SCAN_PATH_MODE_WX_LOCK) != 0U)                                             // | || [B.2.1] VCF_WX0 ||
      && (cfg->max_depth != void8) && (cfg->scheme_count_pin != void8);                                              // | || [B.2.1] VCF_VD2 ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_SCAN_PATH_HALT);                                                                  // | || [B.2.1] VCF_HL2 ||
  corridor_ok = (cfg->version_tag == (uint32_t)OMNI_SCAN_PATH_INTERFACE_REV)                                         // | || [B.2.1] VCF_RV  ||
      && omni_scan_path_mode_mask_valid(cfg->mode_mask)                                                              // | || [B.2.1] VCF_MD  ||
      && (cfg->max_bytes >= (uint16_t)OMNI_SCAN_PATH_MIN_BYTES_ABS)                                                  // | || [B.2.1] VCF_BL  ||
      && (cfg->max_bytes <= (uint16_t)OMNI_SCAN_PATH_MAX_BYTES_ABS)                                                  // | || [B.2.1] VCF_BH  ||
      && (cfg->max_depth >= (uint8_t)OMNI_SCAN_PATH_MIN_DEPTH_ABS)                                                   // | || [B.2.1] VCF_DL  ||
      && (cfg->max_depth <= (uint8_t)OMNI_SCAN_PATH_MAX_DEPTH_ABS)                                                   // | || [B.2.1] VCF_DH  ||
      && (cfg->scheme_count_pin == (uint8_t)OMNI_SCAN_PATH_SCHEME_COUNT)                                             // | || [B.2.1] VCF_SC  ||
      && (cfg->reserved_pad[0] == 0U) && (cfg->reserved_pad[1] == 0U)                                                // | || [B.2.1] VCF_PD1 ||
      && (cfg->reserved_pad[OMNI_SCAN_PATH_PAD_IDX2] == 0U);                                                         // | || [B.2.1] VCF_PD2 ||
  OMNI_THROW_IF(!corridor_ok, OMNI_SCAN_PATH_ROLLBACK);                                                              // | || [B.2.1] VCF_RB  ||
  nominal = (cfg->mode_mask == (uint8_t)OMNI_SCAN_PATH_MODE_ALL)                                                     // | || [B.2.1] VCF_NM1 ||
      && (cfg->max_bytes == (uint16_t)OMNI_SCAN_PATH_DEF_BYTES_FALLBACK)                                             // | || [B.2.1] VCF_NM2 ||
      && (cfg->max_depth == (uint8_t)OMNI_SCAN_PATH_DEF_DEPTH_FALLBACK);                                             // | || [B.2.1] VCF_NM3 ||
  OMNI_CLEAR_IF(nominal, OMNI_SCAN_PATH_PROCEED);                                                                    // | || [B.2.1] VCF_OK  ||
  return OMNI_SCAN_PATH_AWAIT;                                                                                     // ==| || [B.2.1] VCF_AW  ||
}                                                                                                                    // | || [B.2.1] END_VCF ||
// || | ---[ B.2.2: Atomic Non-Mutating Policy Card Resolver (OMNI_RESTRICT Output Sinks) ]---------------------------  | || [B.2.2] RESOLVE ||
/** @brief Return true when src falls inside valid 2-bit provenance range (0..3). */                                 // | || [B.2.2] DOC_SV  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RET_SV  ||
omni_scan_path_source_is_valid(omnicode_scan_path_source_t src) OMNI_NOEXCEPT {                                      // | || [B.2.2] FN_SV   ||
  return ((unsigned int)src <= (unsigned int)OMNI_SCAN_PATH_SRC_CONFIG_DATA);                                      // ==| || [B.2.2] SV_RET  ||
}                                                                                                                    // | || [B.2.2] END_SV  ||
/** @brief Return true when src represents pure in-file survival fallback provenance (0). */                         // | || [B.2.2] DOC_SF  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RET_SF  ||
omni_scan_path_source_is_fallback(omnicode_scan_path_source_t src) OMNI_NOEXCEPT {                                   // | || [B.2.2] FN_SF   ||
  return (src == OMNI_SCAN_PATH_SRC_FALLBACK);                                                                     // ==| || [B.2.2] SF_RET  ||
}                                                                                                                    // | || [B.2.2] END_SF  ||
/** @brief Return true when src carries the config-layer provenance bit (bit 0: 1 or 3). */                          // | || [B.2.2] DOC_SC  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RET_SC  ||
omni_scan_path_source_has_config(omnicode_scan_path_source_t src) OMNI_NOEXCEPT {                                    // | || [B.2.2] FN_SC   ||
  return omni_scan_path_source_is_valid(src)                                                                         // | || [B.2.2] SC_VLD  ||
      && (((unsigned int)src & (unsigned int)OMNI_SCAN_PATH_SRC_CONFIG) != 0U);                                    // ==| || [B.2.2] SC_RET  ||
}                                                                                                                    // | || [B.2.2] END_SC  ||
/** @brief Return true when src carries the data-layer provenance bit (bit 1: 2 or 3). */                            // | || [B.2.2] DOC_SD  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RET_SD  ||
omni_scan_path_source_has_data(omnicode_scan_path_source_t src) OMNI_NOEXCEPT {                                      // | || [B.2.2] FN_SD   ||
  return omni_scan_path_source_is_valid(src)                                                                         // | || [B.2.2] SD_VLD  ||
      && (((unsigned int)src & (unsigned int)OMNI_SCAN_PATH_SRC_DATA) != 0U);                                      // ==| || [B.2.2] SD_RET  ||
}                                                                                                                    // | || [B.2.2] END_SD  ||
/** @brief Resolve Leaf 4 policy card with explicit 2-bit provenance mask (0..3) atomically. */                      // | || [B.2.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [B.2.2] RET_RF  ||
omni_scan_path_resolve_cfg_from(                                                                                     // | || [B.2.2] FN_RF1  ||
    const omnicode_scan_path_cfg_t *OMNI_RESTRICT cfg,                                                               // | || [B.2.2] FN_RF2  ||
    omnicode_scan_path_source_t caller_src,                                                                          // | || [B.2.2] FN_RFS  ||
    omnicode_scan_path_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.2.2] FN_RF3  ||
    omnicode_scan_path_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                              // | || [B.2.2] FN_RF4  ||
  omnicode_scan_path_cfg_t chosen = OMNI_SCAN_PATH_DEFAULT_CFG;                                                      // | || [B.2.2] RCF_CH  ||
  omnicode_scan_path_source_t src = OMNI_SCAN_PATH_SRC_FALLBACK;                                                     // | || [B.2.2] RCF_SR  ||
  enum omnicode_scan_path_status st;                                                                                 // | || [B.2.2] RCF_ST  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.2] RCF_NL  ||
    src = (OMNI_SCAN_PATH_CFG_INJECTED != 0)                                                                         // | || [B.2.2] RCF_INJ ||
        ? OMNI_SCAN_PATH_SRC_CONFIG : OMNI_SCAN_PATH_SRC_FALLBACK;                                                   // | || [B.2.2] RCF_FLB ||
    st = omni_scan_path_t4_meet(                                                                                     // | || [B.2.2] RCF_AW1 ||
        omni_scan_path_validate_cfg(&chosen), OMNI_SCAN_PATH_AWAIT);                                                 // | || [B.2.2] RCF_AW2 ||
  } else {                                                                                                           // | || [B.2.2] RCF_EX  ||
    chosen = *cfg;                                                                                                   // | || [B.2.2] RCF_CP  ||
    st = omni_scan_path_validate_cfg(&chosen);                                                                       // | || [B.2.2] RCF_VL  ||
  }                                                                                                                  // | || [B.2.2] RCF_E1  ||
  if ((out_cfg == OMNI_NULL) || !omni_scan_path_source_is_valid(caller_src)) {                                       // | || [B.2.2] RCF_ONL ||
    return omni_scan_path_t4_meet(st, OMNI_SCAN_PATH_ROLLBACK);                                                      // | || [B.2.2] RCF_ORB ||
  }                                                                                                                  // | || [B.2.2] RCF_E2  ||
  if (st < OMNI_SCAN_PATH_AWAIT) { return st; }                                                                      // | || [B.2.2] RCF_BAD ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.2.2] RCF_DT0 ||
    if (caller_src == OMNI_SCAN_PATH_SRC_FALLBACK) {                                                                 // | || [B.2.2] RCF_DT1 ||
      src = OMNI_SCAN_PATH_SRC_DATA;                                                                                 // | || [B.2.2] RCF_DT2 ||
    } else {                                                                                                         // | || [B.2.2] RCF_DT3 ||
      src = caller_src;                                                                                              // | || [B.2.2] RCF_DT4 ||
    }                                                                                                                // | || [B.2.2] RCF_DT5 ||
  }                                                                                                                  // | || [B.2.2] RCF_DT6 ||
  if ((cfg != OMNI_NULL) && omni_scan_path_source_has_config(src)) {                                                 // | || [B.2.2] RCF_CF1 ||
    st = omni_scan_path_t4_meet(st, OMNI_SCAN_PATH_AWAIT);                                                           // | || [B.2.2] RCF_CF2 ||
  }                                                                                                                  // | || [B.2.2] RCF_CFE ||
  *out_cfg = chosen;                                                                                                 // | || [B.2.2] RCF_WC  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.2.2] RCF_WS  ||
  return st;                                                                                                       // ==| || [B.2.2] RCF_OK  ||
}                                                                                                                    // | || [B.2.2] END_RF  ||
/** @brief Atomically resolve caller or default Leaf 4 policy card without mutating sinks on err. */                 // | || [B.2.2] DOC_RCF ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status omni_scan_path_resolve_cfg(                              // | || [B.2.2] FN_RCF1 ||
    const omnicode_scan_path_cfg_t *OMNI_RESTRICT cfg,                                                               // | || [B.2.2] FN_RCF2 ||
    omnicode_scan_path_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [B.2.2] FN_RCF3 ||
    omnicode_scan_path_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                              // | || [B.2.2] FN_RCF4 ||
  return omni_scan_path_resolve_cfg_from(                                                                            // | || [B.2.2] RCF_DL1 ||
      cfg, OMNI_SCAN_PATH_SRC_DATA, out_cfg, out_src);                                                             // ==| || [B.2.2] RCF_DL2 ||
}                                                                                                                    // | || [B.2.2] END_RCF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy-Aware Semantic Path Validator & Protocol Selector | Z=0 EVALUATORS ]-------------------+ || [B.3] EVALS     ||
// || | DOC: WHAT - Exposes protocol_status and full policy-aware omni_scan_path_validate() (+1/0/-1/-2).               | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Combines W^X poison guard, URI classify, length/depth bounds & traversal check in one atomic pass.  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Enforces HALT priority over NULL sinks and writes *out_depth strictly when validation clears.       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Protocol Selector & Policy-Aware Full Path/URI Validator ]----------------------------------------- | || [B.3.1] EVAL_1  ||
/** @brief Evaluate quad-state T4 scan path status (+1/0/-1/-2) over optional policy cfg. */                         // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [B.3.1] RET_PRO ||
omni_scan_path_protocol_status(const omnicode_scan_path_cfg_t *probe_cfg) OMNI_NOEXCEPT {                            // | || [B.3.1] FN_PRO  ||
  omnicode_scan_path_cfg_t resolved;                                                                                 // | || [B.3.1] CFG_LOC ||
  omnicode_scan_path_source_t src;                                                                                   // | || [B.3.1] SRC_LOC ||
  return omni_scan_path_resolve_cfg(probe_cfg, &resolved, &src);                                                   // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
/** @brief Validate path/URI under policy cfg, counting segments & blocking traversal/poison. */                     // | || [B.3.1] DOC_VAL ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status omni_scan_path_validate(                                 // | || [B.3.1] FN_VAL1 ||
    const omnicode_scan_path_cfg_t *cfg, omni_slice_t raw, uint8_t *out_depth) OMNI_NOEXCEPT {                       // | || [B.3.1] FN_VAL2 ||
  omnicode_scan_path_cfg_t resolved;                                                                                 // | || [B.3.1] VAL_RES ||
  enum omnicode_scan_path_status cst;                                                                                // | || [B.3.1] VAL_CST ||
  enum omnicode_scan_path_status ust;                                                                                // | || [B.3.1] VAL_UST ||
  enum omnicode_scan_path_status sst;                                                                                // | || [B.3.1] VAL_SST ||
  omnicode_uri_scheme_t scheme = OMNI_URI_NONE;                                                                      // | || [B.3.1] VAL_SCH ||
  omni_slice_t body = omni_slice_empty();                                                                            // | || [B.3.1] VAL_BDY ||
  omni_slice_t seg = omni_slice_empty();                                                                             // | || [B.3.1] VAL_SEG ||
  size_t cur = 0U;                                                                                                   // | || [B.3.1] VAL_CUR ||
  uint8_t depth = 0U;                                                                                                // | || [B.3.1] VAL_DPT ||
  unsigned int guard = 0U;                                                                                           // | || [B.3.1] VAL_GRD ||
  if (omni_scan_path_has_poison_bytes_(raw.ptr, raw.len)) { return OMNI_SCAN_PATH_HALT; }                            // | || [B.3.1] VAL_WX0 ||
  cst = omni_scan_path_resolve_cfg(cfg, &resolved, (omnicode_scan_path_source_t *)OMNI_NULL);                        // | || [B.3.1] VAL_RCF ||
  if (cst < OMNI_SCAN_PATH_AWAIT) { return cst; }                                                                    // | || [B.3.1] VAL_CB  ||
  OMNI_THROW_IF((raw.ptr == OMNI_NULL) || (raw.len == 0U) || (raw.len > (size_t)resolved.max_bytes),                 // | || [B.3.1] VAL_LEN ||
      OMNI_SCAN_PATH_ROLLBACK);                                                                                      // | || [B.3.1] VAL_LRB ||
  ust = omni_scan_path_classify_uri(raw, &scheme, &body);                                                            // | || [B.3.1] VAL_URI ||
  if (ust < OMNI_SCAN_PATH_AWAIT) { return ust; }                                                                    // | || [B.3.1] VAL_URB ||
  if (ust == OMNI_SCAN_PATH_AWAIT) {                                                                                 // | || [B.3.1] VAL_UAW ||
    if (out_depth != OMNI_NULL) { *out_depth = 0U; }                                                                 // | || [B.3.1] VAL_WD0 ||
    return OMNI_SCAN_PATH_AWAIT;                                                                                     // | || [B.3.1] VAL_AWT ||
  }                                                                                                                  // | || [B.3.1] VAL_EUA ||
  if ((resolved.mode_mask & (uint8_t)OMNI_SCAN_PATH_MODE_SEG) == 0U) {                                               // | || [B.3.1] VAL_SOF ||
    return OMNI_SCAN_PATH_AWAIT;                                                                                     // | || [B.3.1] VAL_SAW ||
  }                                                                                                                  // | || [B.3.1] VAL_ESO ||
  for (guard = 0U; guard <= (unsigned int)OMNI_SCAN_PATH_MAX_DEPTH_ABS; ++guard) {                                   // | || [B.3.1] VAL_LP  ||
    sst = omni_scan_path_next_segment(body, &cur, &seg);                                                             // | || [B.3.1] VAL_NXT ||
    if (sst == OMNI_SCAN_PATH_AWAIT) { break; }                                                                      // | || [B.3.1] VAL_BRK ||
    if (sst < OMNI_SCAN_PATH_AWAIT) { return sst; }                                                                  // | || [B.3.1] VAL_ERR ||
    OMNI_THROW_IF(depth >= resolved.max_depth, OMNI_SCAN_PATH_ROLLBACK);                                             // | || [B.3.1] VAL_DLM ||
    depth = (uint8_t)(depth + 1U);                                                                                   // | || [B.3.1] VAL_INC ||
  }                                                                                                                  // | || [B.3.1] VAL_ELP ||
  OMNI_THROW_IF(guard > (unsigned int)OMNI_SCAN_PATH_MAX_DEPTH_ABS, OMNI_SCAN_PATH_ROLLBACK);                        // | || [B.3.1] VAL_OVG ||
  OMNI_THROW_IF(depth == 0U, OMNI_SCAN_PATH_ROLLBACK);                                                               // | || [B.3.1] VAL_D0  ||
  if (out_depth != OMNI_NULL) { *out_depth = depth; }                                                                // | || [B.3.1] VAL_WR  ||
  return omni_scan_path_t4_meet(cst, ust);                                                                         // ==| || [B.3.1] VAL_RET ||
}                                                                                                                    // | || [B.3.1] END_VAL ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [B.3] ASM_END   ||
// ||   + - [ B.4: {Circle} Dual-Audience Operational Rationale & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Turns links, Track folders, register tags, and verse coordinates into checked pieces   : || [B.4] HUMAN     ||
// ||   :   without allocating heap memory or changing your variables whenever a sneaky traversal or bad byte appears.  : || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-Space Floor 2B Leaf 4 (7 path/URI/coord lexers + 8B policy res + : || [B.4] ENGINE    ||
// ||   :   policy-aware validator) yielding cleanly to Block 4 DAR verification and Floor 2B scan.h capstone 0x1F.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Leaf 4 Path 4x4 Bench     | [Z:+1] AUDIT || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Leaf 4 Path 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header   : Freestanding Floor 2B Leaf 4 DAR cell (10 static pins + 1 tripwire + 4x4 + DAR_MAP).    | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   : 10 OMNI_STATIC_ASSERT pins + sec1_always_pass() verifying URI, Track, agents & coords.  | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] : Adversarial sec2_never_fail() proving poison (-2), traversal (-1) & atomic sink guard.  | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    : OMNI_TRIPWIRE + 4-Signal Quad policy & path buffer triad_gate (+1/0/-1/-2).             | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   : 1-Layer-Up edge_probe() across narrowed/tightened policies + DAR_MAP 1..4 pointers.     | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    : Twin-Rail transducers, single-hop Leaf 3 macro_clarity() & audit_verdict() Proof Sheet. | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      : Dual-Audience WHY & honest @audit_contract (`static_asserts=11`, `AUDIT --> CLOSING`).  | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Calipers & Nominal Path Probe) | Z=0 ALWAYS_PASS ]---------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 OMNI_STATIC_ASSERT pins & verifies nominal URI, Track, agents, @slot & VX02 coord parses.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Any ABI, POD, baton (0x0F->0x1F), or corridor regression fails compilation immediately.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 emits 10 static asserts; A.1.2 runs omni_scan_path_sec1_always_pass() cleanly on stack.       | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (10 pins + nominal URI/Track/agents/@slot/coord ok) | 0=AWAIT (injected config hold)    | || [A.1] T4_COND1  ||
// || | T4_COND A.1+ -1=ROLLBACK (lexer mismatch) | NULL=HALT (Leaf 3 seal=0 or W^X lock broken)                        | || [A.1] T4_COND2  ||
// || | ---[ A.1.1: Ten Compile-Time Rev 5, Scheme, Corridor, POD Size, Lattice & Baton Calipers ]--------------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P1_OPN  ||
    (OMNI_SCAN_PATH_INTERFACE_REV == OMNI_U_CONST(5))                                                                // | || [A.1.1] P1_A    ||
        && (OMNI_SCAN_PATH_AXIOM_REV == OMNI_SCAN_PATH_INTERFACE_REV),                                               // | || [A.1.1] P1_B    ||
    scan_path_rev_pin, "Floor 2B Leaf 4 scan/path.h must preserve Rev 5 ABI parity"                                  // | || [A.1.1] P1_MSG  ||
);                                                                                                                 // ==| || [A.1.1] P1_END  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P2_OPN  ||
    (OMNI_SCAN_PATH_SCHEME_COUNT == OMNI_U_CONST(4)) && (OMNI_URI_NONE == 0)                                         // | || [A.1.1] P2_A    ||
        && (OMNI_URI_VAULTFS == 3),                                                                                  // | || [A.1.1] P2_B    ||
    scan_path_scheme_pin, "URI scheme enum must span 4 values (0:NONE..3:VAULTFS)"                                   // | || [A.1.1] P2_MSG  ||
);                                                                                                                 // ==| || [A.1.1] P2_END  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P3_OPN  ||
    (OMNI_SCAN_PATH_MIN_BYTES_ABS == OMNI_U_CONST(32))                                                               // | || [A.1.1] P3_A    ||
        && (OMNI_SCAN_PATH_MAX_BYTES_ABS == OMNI_U_CONST(4096))                                                      // | || [A.1.1] P3_B    ||
        && (OMNI_SCAN_PATH_MIN_DEPTH_ABS == OMNI_U_CONST(2))                                                         // | || [A.1.1] P3_C    ||
        && (OMNI_SCAN_PATH_MAX_DEPTH_ABS == OMNI_U_CONST(64)),                                                       // | || [A.1.1] P3_D    ||
    scan_path_corridor_pin, "Path corridors must pin bytes [32..4096] and depth [2..64]"                             // | || [A.1.1] P3_MSG  ||
);                                                                                                                 // ==| || [A.1.1] P3_END  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P4_OPN  ||
    (OMNI_SCAN_PATH_MAX_BYTES >= OMNI_SCAN_PATH_MIN_BYTES_ABS)                                                       // | || [A.1.1] P4_A    ||
        && (OMNI_SCAN_PATH_MAX_BYTES <= OMNI_SCAN_PATH_MAX_BYTES_ABS)                                                // | || [A.1.1] P4_B    ||
        && (OMNI_SCAN_PATH_MAX_DEPTH >= OMNI_SCAN_PATH_MIN_DEPTH_ABS)                                                // | || [A.1.1] P4_C    ||
        && (OMNI_SCAN_PATH_MAX_DEPTH <= OMNI_SCAN_PATH_MAX_DEPTH_ABS),                                               // | || [A.1.1] P4_D    ||
    scan_path_valve_pin, "Clamped scan/path.h valves must sit inside O.3 byte & depth corridors"                     // | || [A.1.1] P4_MSG  ||
);                                                                                                                 // ==| || [A.1.1] P4_END  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P5_OPN  ||
    (sizeof(omnicode_scan_path_cfg_t) == OMNI_SCAN_PATH_CFG_BYTES)                                                   // | || [A.1.1] P5_A    ||
        && (OMNI_ALIGNOF(omnicode_scan_path_cfg_t) == OMNI_U_CONST(4)),                                              // | || [A.1.1] P5_B    ||
    scan_path_cfg_pod_pin, "omnicode_scan_path_cfg_t must remain 12B size with 4B align"                             // | || [A.1.1] P5_MSG  ||
);                                                                                                                 // ==| || [A.1.1] P5_END  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P6_OPN  ||
    (sizeof(omnicode_scan_path_flight_card_t) == OMNI_SCAN_PATH_FLIGHT_CARD_BYTES)                                   // | || [A.1.1] P6_A    ||
        && (OMNI_ALIGNOF(omnicode_scan_path_flight_card_t) == OMNI_U_CONST(4)),                                      // | || [A.1.1] P6_B    ||
    scan_path_fc_pod_pin, "omnicode_scan_path_flight_card_t must remain 20B with 4B align"                           // | || [A.1.1] P6_MSG  ||
);                                                                                                                 // ==| || [A.1.1] P6_END  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P7_OPN  ||
    (OMNI_SCAN_PATH_LEAF_BIT == OMNI_U_CONST(0x10))                                                                  // | || [A.1.1] P7_A    ||
        && ((OMNI_SCAN_PATH_UPSTREAM_IDENTITY_MASK | OMNI_SCAN_PATH_LEAF_BIT)                                        // | || [A.1.1] P7_B    ||
            == OMNI_SCAN_PATH_CUMULATIVE_MASK)                                                                       // | || [A.1.1] P7_C    ||
        && (OMNI_SCAN_PATH_CUMULATIVE_MASK == OMNI_U_CONST(0x1F)),                                                   // | || [A.1.1] P7_D    ||
    scan_path_baton_pin, "Leaf 4 baton 0x10 | upstream 0x0F must yield cumulative 0x1F"                              // | || [A.1.1] P7_MSG  ||
);                                                                                                                 // ==| || [A.1.1] P7_END  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P8_OPN  ||
    (OMNI_SCAN_PATH_HALT == -2) && (OMNI_SCAN_PATH_ROLLBACK == -1)                                                   // | || [A.1.1] P8_NEG  ||
        && (OMNI_SCAN_PATH_AWAIT == 0) && (OMNI_SCAN_PATH_PROCEED == 1),                                             // | || [A.1.1] P8_POS  ||
    scan_path_si_lattice_pin, "-SI T4 lattice order (-2 < -1 < 0 < +1) must stay pinned"                             // | || [A.1.1] P8_MSG  ||
);                                                                                                                 // ==| || [A.1.1] P8_END  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P9_OPN  ||
    (OMNI_SCAN_PATH_CPI_TRIP == -2) && (OMNI_SCAN_PATH_CPI_THROW == -1)                                              // | || [A.1.1] P9_NEG  ||
        && (OMNI_SCAN_PATH_CPI_CATCH == 0) && (OMNI_SCAN_PATH_CPI_CLEAR == 1)                                        // | || [A.1.1] P9_POS  ||
        && ((OMNI_SCAN_PATH_SRC_CONFIG | OMNI_SCAN_PATH_SRC_DATA)                                                    // | || [A.1.1] P9_SR1  ||
            == OMNI_SCAN_PATH_SRC_CONFIG_DATA),                                                                      // | || [A.1.1] P9_SR2  ||
    scan_path_cpi_src_pin, "CPI- lattice and 2-bit provenance mask (0..3) must stay pinned"                          // | || [A.1.1] P9_MSG  ||
);                                                                                                                 // ==| || [A.1.1] P9_END  ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P10_OPN ||
    (OMNI_SCAN_IDENTITY_SEALED == OMNI_U_CONST(1)) && (OMNI_SCAN_PATH_TRACK_MAX == OMNI_U_CONST(7))                  // | || [A.1.1] P10_A   ||
        && (OMNI_SCAN_PATH_CUBE_MAX == OMNI_U_CONST(127))                                                            // | || [A.1.1] P10_B   ||
        && (OMNI_SCAN_PATH_INTRA_MAX == OMNI_U_CONST(242)),                                                          // | || [A.1.1] P10_C   ||
    scan_path_upstream_vx02_pin,                                                                                     // | || [A.1.1] P10_U   ||
    "Upstream identity seal and Track 0..7 / VX02 C0..127.0..242 must hold"                                          // | || [A.1.1] P10_MSG ||
);                                                                                                                 // ==| || [A.1.1] P10_END ||
// || | ---[ A.1.2: Section 1 Always-Pass Nominal URI, Track, Agents, @Slot & Hypercube Coord Probe ]------------------ | || [A.1.2] SEC1    ||
/** @brief Verify Leaf 3 seal, nominal URI/Track/agents/@slot/coord lexers & active policy. */                       // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [A.1.2] RET_S1  ||
omni_scan_path_sec1_always_pass(bool allow_injected_proceed) OMNI_NOEXCEPT {                                         // | || [A.1.2] FN_S1   ||
  const omnicode_scan_path_cfg_t act = OMNI_SCAN_PATH_DEFAULT_CFG;                                                   // | || [A.1.2] S1_ACT  ||
  const omnicode_scan_path_cfg_t flb = OMNI_SCAN_PATH_FALLBACK_CFG;                                                  // | || [A.1.2] S1_FLB  ||
  const enum omnicode_scan_path_status vst = omni_scan_path_validate_cfg(&act);                                      // | || [A.1.2] S1_VST  ||
  omnicode_uri_scheme_t sch = OMNI_URI_NONE;                                                                         // | || [A.1.2] S1_SCH  ||
  omni_slice_t rest = omni_slice_empty();                                                                            // | || [A.1.2] S1_RST  ||
  omni_slice_t role = omni_slice_empty();                                                                            // | || [A.1.2] S1_ROL  ||
  omni_slice_t nm = omni_slice_empty();                                                                              // | || [A.1.2] S1_NM   ||
  omni_slice_t tri = omni_slice_empty();                                                                             // | || [A.1.2] S1_TRI  ||
  uint8_t trk = 0U;                                                                                                  // | || [A.1.2] S1_TRK  ||
  uint8_t dpt = 0U;                                                                                                  // | || [A.1.2] S1_DPT  ||
  uint8_t cub = 0U;                                                                                                  // | || [A.1.2] S1_CUB  ||
  uint8_t off = 0U;                                                                                                  // | || [A.1.2] S1_OFF  ||
  int8_t slt = 0;                                                                                                    // | || [A.1.2] S1_SLT  ||
  bool is_num = false;                                                                                               // | || [A.1.2] S1_NUM  ||
  bool lex_ok;                                                                                                       // | || [A.1.2] S1_OK   ||
  OMNI_TRIPWIRE_GATE((uint32_t)OMNI_SCAN_IDENTITY_SEALED != 0U, OMNI_SCAN_PATH_HALT);                                // | || [A.1.2] S1_UP   ||
  OMNI_TRIPWIRE_GATE(vst >= OMNI_SCAN_PATH_AWAIT, OMNI_SCAN_PATH_HALT);                                              // | || [A.1.2] S1_CF2  ||
  lex_ok = (omni_scan_path_classify_uri(OMNI_SLICE_LIT("vaultfs://tov/root.ofd"), &sch, &rest)                       // | || [A.1.2] LX_U1A  ||
            == OMNI_SCAN_PATH_PROCEED)                                                                               // | || [A.1.2] LX_U1B  ||
      && (sch == OMNI_URI_VAULTFS) && OMNI_SLICE_EQ_LIT(rest, "tov/root.ofd")                                        // | || [A.1.2] LX_U1C  ||
      && (omni_scan_path_validate(&flb, OMNI_SLICE_LIT("rom://vx02/C30/53"), &dpt)                                   // | || [A.1.2] LX_V1A  ||
          == OMNI_SCAN_PATH_PROCEED)                                                                                 // | || [A.1.2] LX_V1B  ||
      && (dpt == OMNI_SCAN_PATH_PROBE_DEPTH3)                                                                        // | || [A.1.2] LX_V2   ||
      && omni_scan_path_parse_track_dir(OMNI_SLICE_LIT("<TRACK 7> : {Ops}"), &trk, &role)                            // | || [A.1.2] LX_T1   ||
      && (trk == (uint8_t)OMNI_SCAN_PATH_TRACK_MAX) && OMNI_SLICE_EQ_LIT(role, "Ops")                                // | || [A.1.2] LX_T2   ||
      && omni_scan_path_is_agents_root(OMNI_SLICE_LIT("![.agents]/laws/t4"), &rest)                                  // | || [A.1.2] LX_A1   ||
      && OMNI_SLICE_EQ_LIT(rest, "laws/t4")                                                                          // | || [A.1.2] LX_A2   ||
      && omni_scan_path_parse_at_token(OMNI_SLICE_LIT("@-7"), &is_num, &slt, &nm)                                    // | || [A.1.2] LX_S1   ||
      && is_num && (slt == OMNI_SCAN_PATH_PROBE_SLOT_N7)                                                             // | || [A.1.2] LX_S2   ||
      && omni_scan_path_parse_cube_slice(OMNI_SLICE_LIT("[C30.53[-0+++]]"), &cub, &off, &tri)                        // | || [A.1.2] LX_C1   ||
      && (cub == OMNI_SCAN_PATH_PROBE_CUBE30) && (off == OMNI_SCAN_PATH_PROBE_OFF53)                                 // | || [A.1.2] LX_C2   ||
      && OMNI_SLICE_EQ_LIT(tri, "-0+++");                                                                            // | || [A.1.2] LX_C3   ||
  OMNI_THROW_IF(!lex_ok, OMNI_SCAN_PATH_ROLLBACK);                                                                   // | || [A.1.2] S1_RB   ||
  if ((OMNI_SCAN_PATH_CFG_INJECTED > 0) && !allow_injected_proceed) { return OMNI_SCAN_PATH_AWAIT; }                 // | || [A.1.2] S1_INJ  ||
  return vst;                                                                                                      // ==| || [A.1.2] S1_RET  ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Poison, Traversal & Canary Non-Mutation Bench) | Z=0 BENCH ]--------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Forces HALT (-2) on void/WX unlock/NUL/0xFF/#! & ROLLBACK (-1) on '..'/backslash/OOB + canaries.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves zero partial sink mutation and HALT dominance over NULL output pointers.                     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 seeds canary sinks, probes fault inversions & exports t4_self_audit() + bool self_audit().    | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (all HALT/ROLLBACK traps & canaries hold) | 0=AWAIT (N/A) | -1/NULL (trap escaped)      | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Adversarial Fault-Inversion Bench, T4 Self-Audit & Preserved Bool Self-Audit Bridge ]-------------- | || [A.2.1] BENCH   ||
/** @brief Section 2 Never Fail: proves void/W^X/NUL HALT, traversal ROLLBACK & zero sink drift. */                  // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [A.2.1] RET_S2  ||
omni_scan_path_sec2_never_fail(void) OMNI_NOEXCEPT {                                                                 // | || [A.2.1] FN_S2   ||
  static const char nul_path[] = { 'a', '/', '\0', 'b' };                                                            // | || [A.2.1] S2_NUL  ||
  static const char ff_path[] = { 'a', '/', (char)0xFF };                                                            // | || [A.2.1] S2_FF   ||
  const omnicode_scan_path_cfg_t flb = OMNI_SCAN_PATH_FALLBACK_CFG;                                                  // | || [A.2.1] S2_FLB  ||
  omnicode_scan_path_cfg_t c_zrev = flb;                                                                             // | || [A.2.1] S2_ZRV  ||
  omnicode_scan_path_cfg_t c_vrev = flb;                                                                             // | || [A.2.1] S2_VRV  ||
  omnicode_scan_path_cfg_t c_nowx = flb;                                                                             // | || [A.2.1] S2_NWX  ||
  omnicode_scan_path_cfg_t c_srev = flb;                                                                             // | || [A.2.1] S2_SRV  ||
  omnicode_scan_path_cfg_t c_bbyt = flb;                                                                             // | || [A.2.1] S2_BBY  ||
  omnicode_scan_path_cfg_t c_bdpt = flb;                                                                             // | || [A.2.1] S2_BDP  ||
  omnicode_scan_path_cfg_t c_bsch = flb;                                                                             // | || [A.2.1] S2_BSC  ||
  omnicode_scan_path_cfg_t c_snk = flb;                                                                              // | || [A.2.1] S2_SNK  ||
  omnicode_scan_path_source_t s_snk = OMNI_SCAN_PATH_SRC_DATA;                                                       // | || [A.2.1] S2_SSK  ||
  const omni_slice_t cny_sl = OMNI_SLICE_LIT("CANARY");                                                              // | || [A.2.1] S2_CSL  ||
  omni_slice_t o_sl = cny_sl;                                                                                        // | || [A.2.1] S2_OSL  ||
  omnicode_uri_scheme_t o_sch = OMNI_URI_ROM;                                                                        // | || [A.2.1] S2_OSC  ||
  uint8_t o_dpt = OMNI_SCAN_PATH_PROBE_CANARY_U8;                                                                    // | || [A.2.1] S2_ODP  ||
  uint8_t o_cub = OMNI_SCAN_PATH_PROBE_CANARY_U8;                                                                    // | || [A.2.1] S2_OCB  ||
  uint8_t o_off = OMNI_SCAN_PATH_PROBE_CANARY_U8;                                                                    // | || [A.2.1] S2_OOF  ||
  bool halt_ok;                                                                                                      // | || [A.2.1] S2_HOK  ||
  bool rbk_ok;                                                                                                       // | || [A.2.1] S2_ROK  ||
  c_zrev.version_tag = 0U;                                                                                           // | || [A.2.1] SET_ZR  ||
  c_vrev.version_tag = OMNI_SCAN_VOID_REV32;                                                                         // | || [A.2.1] SET_VR  ||
  c_nowx.mode_mask = OMNI_SCAN_PATH_POISON_NO_WX_MASK;                                                               // | || [A.2.1] SET_WX  ||
  c_srev.version_tag = OMNI_SCAN_PATH_POISON_REV;                                                                    // | || [A.2.1] SET_SR  ||
  c_bbyt.max_bytes = OMNI_SCAN_PATH_POISON_BYTES16;                                                                  // | || [A.2.1] SET_BB  ||
  c_bdpt.max_depth = OMNI_SCAN_PATH_POISON_DEPTH1;                                                                   // | || [A.2.1] SET_BD  ||
  c_bsch.scheme_count_pin = OMNI_SCAN_PATH_POISON_SCHEMES3;                                                          // | || [A.2.1] SET_BS  ||
  c_snk.version_tag = OMNI_SCAN_PATH_PROBE_CANARY_REV;                                                               // | || [A.2.1] SET_CN  ||
  halt_ok = (omni_scan_path_validate_cfg(&c_zrev) == OMNI_SCAN_PATH_HALT)                                            // | || [A.2.1] HLT_1   ||
      && (omni_scan_path_validate_cfg(&c_vrev) == OMNI_SCAN_PATH_HALT)                                               // | || [A.2.1] HLT_2   ||
      && (omni_scan_path_validate_cfg(&c_nowx) == OMNI_SCAN_PATH_HALT)                                               // | || [A.2.1] HLT_3   ||
      && (omni_scan_path_resolve_cfg(&c_nowx, (omnicode_scan_path_cfg_t *)OMNI_NULL, &s_snk)                         // | || [A.2.1] HLT_4A  ||
          == OMNI_SCAN_PATH_HALT)                                                                                    // | || [A.2.1] HLT_4B  ||
      && (omni_scan_path_validate(&flb, omni_slice_from_parts(nul_path, sizeof(nul_path)), &o_dpt)                   // | || [A.2.1] HLT_5A  ||
          == OMNI_SCAN_PATH_HALT)                                                                                    // | || [A.2.1] HLT_5B  ||
      && (omni_scan_path_validate(&flb, omni_slice_from_parts(ff_path, sizeof(ff_path)), &o_dpt)                     // | || [A.2.1] HLT_6A  ||
          == OMNI_SCAN_PATH_HALT)                                                                                    // | || [A.2.1] HLT_6B  ||
      && (omni_scan_path_validate(&flb, OMNI_SLICE_LIT("#!/bin/sh"), (uint8_t *)OMNI_NULL)                           // | || [A.2.1] HLT_7A  ||
          == OMNI_SCAN_PATH_HALT)                                                                                    // | || [A.2.1] HLT_7B  ||
      && (o_dpt == OMNI_SCAN_PATH_PROBE_CANARY_U8);                                                                  // | || [A.2.1] HLT_CN  ||
  rbk_ok = (omni_scan_path_validate_cfg((const omnicode_scan_path_cfg_t *)OMNI_NULL)                                 // | || [A.2.1] RBK_0A  ||
            == OMNI_SCAN_PATH_ROLLBACK)                                                                              // | || [A.2.1] RBK_0B  ||
      && (omni_scan_path_resolve_cfg(&c_srev, &c_snk, &s_snk) == OMNI_SCAN_PATH_ROLLBACK)                            // | || [A.2.1] RBK_1   ||
      && (omni_scan_path_resolve_cfg(&c_bbyt, &c_snk, &s_snk) == OMNI_SCAN_PATH_ROLLBACK)                            // | || [A.2.1] RBK_2   ||
      && (omni_scan_path_resolve_cfg(&c_bdpt, &c_snk, &s_snk) == OMNI_SCAN_PATH_ROLLBACK)                            // | || [A.2.1] RBK_3   ||
      && (omni_scan_path_resolve_cfg(&c_bsch, &c_snk, &s_snk) == OMNI_SCAN_PATH_ROLLBACK)                            // | || [A.2.1] RBK_4   ||
      && (c_snk.version_tag == OMNI_SCAN_PATH_PROBE_CANARY_REV)                                                      // | || [A.2.1] RBK_C1  ||
      && (omni_scan_path_validate(&flb, OMNI_SLICE_LIT("a/../b"), &o_dpt)                                            // | || [A.2.1] RBK_5A  ||
          == OMNI_SCAN_PATH_ROLLBACK)                                                                                // | || [A.2.1] RBK_5B  ||
      && (omni_scan_path_validate(&flb, OMNI_SLICE_LIT("a\\b"), &o_dpt) == OMNI_SCAN_PATH_ROLLBACK)                  // | || [A.2.1] RBK_6   ||
      && (omni_scan_path_classify_uri(OMNI_SLICE_LIT("http://x"), &o_sch, &o_sl)                                     // | || [A.2.1] RBK_7A  ||
          == OMNI_SCAN_PATH_ROLLBACK)                                                                                // | || [A.2.1] RBK_7B  ||
      && !omni_scan_path_parse_cube_slice(OMNI_SLICE_LIT("[C128.0[-----]]"), &o_cub, &o_off, &o_sl)                  // | || [A.2.1] RBK_8   ||
      && (o_dpt == OMNI_SCAN_PATH_PROBE_CANARY_U8) && (o_sch == OMNI_URI_ROM)                                        // | || [A.2.1] RBK_C2  ||
      && (o_cub == OMNI_SCAN_PATH_PROBE_CANARY_U8) && (o_off == OMNI_SCAN_PATH_PROBE_CANARY_U8)                      // | || [A.2.1] RBK_C3  ||
      && (o_sl.ptr == cny_sl.ptr);                                                                                   // | || [A.2.1] RBK_C4  ||
  OMNI_TRIPWIRE_GATE(halt_ok, OMNI_SCAN_PATH_HALT);                                                                  // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(!rbk_ok, OMNI_SCAN_PATH_ROLLBACK);                                                                   // | || [A.2.1] S2_RBK  ||
  return OMNI_SCAN_PATH_PROCEED;                                                                                   // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 scan path self-audit combining Section 1 & Section 2 via meet. */                       // | || [A.2.1] DOC_T4  ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [A.2.1] RET_T4  ||
omni_scan_path_t4_self_audit(void) OMNI_NOEXCEPT {                                                                   // | || [A.2.1] FN_T4   ||
  return omni_scan_path_t4_meet(                                                                                     // | || [A.2.1] T4_M1   ||
      omni_scan_path_sec1_always_pass(true), omni_scan_path_sec2_never_fail());                                    // ==| || [A.2.1] T4_M2   ||
}                                                                                                                    // | || [A.2.1] END_T4  ||
/** @brief Preserved bool self-audit bridge for Floor 2B scan.h & c_scan_test.c consumers. */                        // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_scan_path_self_audit(void) OMNI_NOEXCEPT {                                    // | || [A.2.1] FN_SA   ||
  return ((uint32_t)OMNI_SCAN_IDENTITY_SEALED != 0U)                                                                 // | || [A.2.1] SA_UP   ||
      && (omni_scan_path_t4_self_audit() >= OMNI_SCAN_PATH_AWAIT);                                                 // ==| || [A.2.1] SA_OK   ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & 4-Signal Quad Gate | AUDIT --> CLOSING ]--------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live policy provenance + path-slice triad gate (+1/0/-1/-2).           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating stops WX_LOCK disarm, traversal or poison injection.       | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE, single-pass triad_gate_core_, cfg_triad_gate & path triad gate.           | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0x0F straight path ok) | 0=AWAIT (fallback, tightened or incomplete 'scheme://')       | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, traversal or OOB) | NULL=HALT (self_audit fail or poison/NUL/#!)    | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Policy Gate & Path Slice Triad Gate ]--------------------------- | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_SCAN_PATH_INTERFACE_REV == OMNI_U_CONST(5))                                                                // | || [A.3.1] WIRE_2A ||
        && (OMNI_SCAN_PATH_SCHEME_COUNT == OMNI_U_CONST(4))                                                          // | || [A.3.1] WIRE_2B ||
        && ((OMNI_SCAN_PATH_DEF_MODE_MASK & OMNI_SCAN_PATH_MODE_WX_LOCK) != OMNI_U_CONST(0)),                        // | || [A.3.1] WIRE_2C ||
    scan_path_rev5_wire,                                                                                             // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 2B scan/path.h must pin Rev 5, 4 URI schemes & 0x08 WX_LOCK"                                    // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Single-pass internal policy triad-gate core taking caller_src & self_ok status. */                        // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status omni_scan_path_triad_gate_core_(                         // | || [A.3.1] FN_TGC1 ||
    const omnicode_scan_path_cfg_t *probe_cfg,                                                                       // | || [A.3.1] FN_TGC2 ||
    omnicode_scan_path_source_t caller_src,                                                                          // | || [A.3.1] FN_TGCS ||
    bool self_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_scan_path_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [A.3.1] FN_TGC4 ||
    omnicode_scan_path_source_t *OMNI_RESTRICT out_src                                                               // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  const omnicode_scan_path_cfg_t def_cfg = OMNI_SCAN_PATH_DEFAULT_CFG;                                               // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_SCAN_PATH_CFG_INJECTED > 0);                                                           // | || [A.3.1] INJ_FLG ||
  const omnicode_scan_path_source_t exp_flb = OMNI_CATCH_OR(                                                         // | || [A.3.1] EXP_F1  ||
      injected, OMNI_SCAN_PATH_SRC_CONFIG, OMNI_SCAN_PATH_SRC_FALLBACK);                                             // | || [A.3.1] EXP_F2  ||
  const omnicode_scan_path_source_t exp_src = OMNI_CATCH_OR(                                                         // | || [A.3.1] EXP_S1  ||
      caller_src == OMNI_SCAN_PATH_SRC_FALLBACK, OMNI_SCAN_PATH_SRC_DATA, caller_src);                               // | || [A.3.1] EXP_S2  ||
  omnicode_scan_path_cfg_t resolved;                                                                                 // | || [A.3.1] RES_CF  ||
  omnicode_scan_path_source_t src = OMNI_SCAN_PATH_SRC_FALLBACK;                                                     // | || [A.3.1] RES_SR  ||
  enum omnicode_scan_path_status st;                                                                                 // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(self_ok, OMNI_SCAN_PATH_HALT);                                                                  // | || [A.3.1] S3_HLT  ||
  st = omni_scan_path_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                      // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_SCAN_PATH_HALT, OMNI_SCAN_PATH_HALT);                                                // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_SCAN_PATH_ROLLBACK, OMNI_SCAN_PATH_ROLLBACK);                                             // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    prov_ok = (src == exp_src) && (resolved.version_tag == probe_cfg->version_tag)                                   // | || [A.3.1] PRV_D1  ||
        && (resolved.mode_mask == probe_cfg->mode_mask)                                                              // | || [A.3.1] PRV_D2A ||
        && (resolved.max_bytes == probe_cfg->max_bytes)                                                              // | || [A.3.1] PRV_D2B ||
        && (resolved.max_depth == probe_cfg->max_depth)                                                              // | || [A.3.1] PRV_D3  ||
        && (resolved.scheme_count_pin == probe_cfg->scheme_count_pin);                                               // | || [A.3.1] PRV_D4  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (st == OMNI_SCAN_PATH_AWAIT)                                                       // | || [A.3.1] PRV_F1  ||
        && (resolved.version_tag == def_cfg.version_tag)                                                             // | || [A.3.1] PRV_F2A ||
        && (resolved.mode_mask == def_cfg.mode_mask)                                                                 // | || [A.3.1] PRV_F2B ||
        && (resolved.max_bytes == def_cfg.max_bytes) && (resolved.max_depth == def_cfg.max_depth)                    // | || [A.3.1] PRV_F3  ||
        && (resolved.scheme_count_pin == def_cfg.scheme_count_pin);                                                  // | || [A.3.1] PRV_F4  ||
  }                                                                                                                  // | || [A.3.1] EXP_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_SCAN_PATH_ROLLBACK);                                                                  // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_SCAN_PATH_PROCEED, OMNI_SCAN_PATH_PROCEED);                                               // | || [A.3.1] CLR_P1  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.3.1] RET_AW1 ||
      st == OMNI_SCAN_PATH_PROCEED, OMNI_SCAN_PATH_PROCEED, OMNI_SCAN_PATH_AWAIT);                                 // ==| || [A.3.1] RET_AW2 ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Evaluate a Leaf 4 policy card via 4-Signal Quad triad gate (+1/0/-1/-2). */                               // | || [A.3.1] DOC_CTG ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [A.3.1] RET_CTG ||
omni_scan_path_cfg_triad_gate(const omnicode_scan_path_cfg_t *probe_cfg) OMNI_NOEXCEPT {                             // | || [A.3.1] FN_CTG  ||
  const bool self_ok = (omni_scan_path_t4_self_audit() >= OMNI_SCAN_PATH_AWAIT);                                     // | || [A.3.1] CTG_S2  ||
  return omni_scan_path_triad_gate_core_(                                                                            // | || [A.3.1] CTG_1   ||
      probe_cfg, OMNI_SCAN_PATH_SRC_DATA, self_ok,                                                                   // | || [A.3.1] CTG_S   ||
      (omnicode_scan_path_cfg_t *)OMNI_NULL, (omnicode_scan_path_source_t *)OMNI_NULL);                            // ==| || [A.3.1] CTG_2   ||
}                                                                                                                    // | || [A.3.1] END_CTG ||
/** @brief Section 3 alias delegating live Leaf 4 policy assertions to cfg_triad_gate(). */                          // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [A.3.1] RET_S3  ||
omni_scan_path_sec3_assertions(const omnicode_scan_path_cfg_t *probe_cfg) OMNI_NOEXCEPT {                            // | || [A.3.1] FN_S3   ||
  return omni_scan_path_cfg_triad_gate(probe_cfg);                                                                 // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/** @brief Evaluate a candidate semantic path slice via 4-Signal Quad (+1/0/-1/-2). */                               // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline int omni_scan_path_triad_gate(omni_slice_t path) OMNI_NOEXCEPT {                        // | || [A.3.1] FN_TG   ||
  const omnicode_scan_path_cfg_t def = OMNI_SCAN_PATH_FALLBACK_CFG;                                                  // | || [A.3.1] TG_CFG  ||
  OMNI_TRIPWIRE_GATE(omni_scan_path_self_audit(), (int)OMNI_SCAN_PATH_HALT);                                         // | || [A.3.1] TG_WIR  ||
  return (int)omni_scan_path_validate(&def, path, (uint8_t *)OMNI_NULL);                                           // ==| || [A.3.1] TG_RUN  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Edge Probes & DAR_MAP | Z=0 EMERGENCE ]---------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes partial URIs, tightened depth/bytes, named @alias & publishes DAR_MAP 1..4 pointers.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies downstream scan.h, readers & VaultFS see exact T4 boundaries without mutating sinks.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 sweeps 4 URI schemes, tight policy & @alias; A.4.2 binds scan.toml 0x025F..0x0264.            | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (all edge probes clear) | 0=AWAIT (N/A) | -1=ROLLBACK (edge fail) | NULL=HALT           | || [A.4] T4_COND   ||
// || | ---[ A.4.1: Runtime URI Schemes, Tightened Depth/Bytes, Named @Alias & Gate Emergence Probe ]------------------ | || [A.4.1] EDGE    ||
/** @brief Section 4 Emergence: probes partial URI (0:AWAIT), tight depth & named @alias tokens. */                  // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [A.4.1] RET_EDG ||
omni_scan_path_edge_probe(void) OMNI_NOEXCEPT {                                                                      // | || [A.4.1] FN_EDG  ||
  const omnicode_scan_path_cfg_t nom = OMNI_SCAN_PATH_FALLBACK_CFG;                                                  // | || [A.4.1] E_NOM   ||
  const omnicode_scan_path_cfg_t tight = {                                                                           // | || [A.4.1] E_TGT1  ||
      OMNI_SCAN_PATH_INTERFACE_REV, OMNI_SCAN_PATH_TIGHT_BYTES,                                                      // | || [A.4.1] E_TGT2  ||
      OMNI_SCAN_PATH_MODE_ALL, OMNI_SCAN_PATH_TIGHT_DEPTH,                                                           // | || [A.4.1] E_TGT3A ||
      OMNI_SCAN_PATH_SCHEME_COUNT, {0U, 0U, 0U}};                                                                    // | || [A.4.1] E_TGT3B ||
  const omnicode_scan_path_cfg_t nrw = {                                                                             // | || [A.4.1] E_NRW1  ||
      OMNI_SCAN_PATH_INTERFACE_REV, OMNI_SCAN_PATH_DEF_BYTES_FALLBACK,                                               // | || [A.4.1] E_NRW2  ||
      OMNI_SCAN_PATH_NARROWED_MODE, OMNI_SCAN_PATH_DEF_DEPTH_FALLBACK,                                               // | || [A.4.1] E_NRW3  ||
      OMNI_SCAN_PATH_SCHEME_COUNT, {0U, 0U, 0U}};                                                                    // | || [A.4.1] E_NRW4  ||
  const omnicode_scan_path_source_t d_src = OMNI_SCAN_PATH_SRC_DATA;                                                 // | || [A.4.1] E_DSRC  ||
  omnicode_scan_path_cfg_t *n_cfg = (omnicode_scan_path_cfg_t *)OMNI_NULL;                                           // | || [A.4.1] E_NCF   ||
  omnicode_scan_path_source_t *n_src = (omnicode_scan_path_source_t *)OMNI_NULL;                                     // | || [A.4.1] E_NSR   ||
  omnicode_uri_scheme_t sch = OMNI_URI_NONE;                                                                         // | || [A.4.1] E_SCH   ||
  omni_slice_t rest = omni_slice_empty();                                                                            // | || [A.4.1] E_RST   ||
  omni_slice_t nm = omni_slice_empty();                                                                              // | || [A.4.1] E_NM    ||
  uint8_t dpt = 0U;                                                                                                  // | || [A.4.1] E_DPT   ||
  int8_t slt = 0;                                                                                                    // | || [A.4.1] E_SLT   ||
  bool is_num = true;                                                                                                // | || [A.4.1] E_NUM   ||
  bool ev_ok;                                                                                                        // | || [A.4.1] E_EVOK  ||
  bool gt_ok;                                                                                                        // | || [A.4.1] E_GTOK  ||
  ev_ok = (omni_scan_path_classify_uri(OMNI_SLICE_LIT("rom://"), &sch, &rest)                                        // | || [A.4.1] EV_1A   ||
           == OMNI_SCAN_PATH_AWAIT)                                                                                  // | || [A.4.1] EV_1B   ||
      && (sch == OMNI_URI_ROM) && omni_slice_is_empty(rest)                                                          // | || [A.4.1] EV_2    ||
      && (omni_scan_path_classify_uri(OMNI_SLICE_LIT("faithnet://peer0/bus"), &sch, &rest)                           // | || [A.4.1] EV_3A   ||
          == OMNI_SCAN_PATH_PROCEED)                                                                                 // | || [A.4.1] EV_3B   ||
      && (sch == OMNI_URI_FAITHNET)                                                                                  // | || [A.4.1] EV_4    ||
      && (omni_scan_path_validate(&nom, OMNI_SLICE_LIT("rom://"), &dpt) == OMNI_SCAN_PATH_AWAIT)                     // | || [A.4.1] EV_5    ||
      && (dpt == 0U)                                                                                                 // | || [A.4.1] EV_6    ||
      && (omni_scan_path_validate(&tight, OMNI_SLICE_LIT("a/b/c"), &dpt) == OMNI_SCAN_PATH_ROLLBACK)                 // | || [A.4.1] EV_7    ||
      && (omni_scan_path_validate(&tight, OMNI_SLICE_LIT("a/b"), &dpt) == OMNI_SCAN_PATH_AWAIT)                      // | || [A.4.1] EV_8    ||
      && (dpt == OMNI_SCAN_PATH_TIGHT_DEPTH)                                                                         // | || [A.4.1] EV_9    ||
      && omni_scan_path_parse_at_token(OMNI_SLICE_LIT("@hal_bus"), &is_num, &slt, &nm)                               // | || [A.4.1] EV_10   ||
      && !is_num && (slt == 0) && OMNI_SLICE_EQ_LIT(nm, "hal_bus");                                                  // | || [A.4.1] EV_11   ||
  gt_ok = (omni_scan_path_triad_gate_core_(&nom, d_src, true, n_cfg, n_src)                                          // | || [A.4.1] GT_1A   ||
           == OMNI_SCAN_PATH_PROCEED)                                                                                // | || [A.4.1] GT_1B   ||
      && (omni_scan_path_triad_gate_core_(&tight, d_src, true, n_cfg, n_src)                                         // | || [A.4.1] GT_2A   ||
          == OMNI_SCAN_PATH_AWAIT)                                                                                   // | || [A.4.1] GT_2B   ||
      && (omni_scan_path_triad_gate_core_(&nrw, d_src, true, n_cfg, n_src) == OMNI_SCAN_PATH_AWAIT)                  // | || [A.4.1] GT_3    ||
      && (omni_scan_path_triad_gate_core_(                                                                           // | || [A.4.1] GT_4A   ||
              (const omnicode_scan_path_cfg_t *)OMNI_NULL, d_src, true, n_cfg, n_src)                                // | || [A.4.1] GT_4B   ||
          == OMNI_SCAN_PATH_AWAIT)                                                                                   // | || [A.4.1] GT_4C   ||
      && (omni_scan_path_triad_gate_core_(&nom, d_src, false, n_cfg, n_src) == OMNI_SCAN_PATH_HALT);                 // | || [A.4.1] GT_5    ||
  return OMNI_CATCH_OR(ev_ok && gt_ok, OMNI_SCAN_PATH_PROCEED, OMNI_SCAN_PATH_ROLLBACK);                           // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xFB/0xF9 RBK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=path.h:O.3..4     | res=R20 | code=T0.F2B.PATH.ERR_WX_CTRL_OR_POISON_BYTE | 0xF3    | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=path.h:B.1+B.2    | res=R10 | code=T0.F2B.PATH.ERR_VOID_OR_POISON_CFG | 0xFF        | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=path.h:B.1..3     | res=R15 | code=T0.F2B.PATH.ERR_TRAVERSAL_OR_BAD_SYNTAX | 0xFB   | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=scan+fs+readers   | res=R5  | code=T0.F2B.PATH.ERR_PATH_LEN_OR_DEPTH_OOB | 0xF9     | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), Frontier-Tip Macro clarity (0x0F) & live VALID/SOUND sheet.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_from_ground, single-hop Leaf 3 clarity & audit_verdict(). | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Frontier-Tip Macro CPI- Clarity & Composite Four-Section T4 Arbiter ]------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI scan path control state into its CPI- clarity signal. */                                  // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_scan_path_cpi_signal                                                      // | || [A.5.1] RET_S2C ||
omni_scan_path_si_to_cpi(enum omnicode_scan_path_status st) OMNI_NOEXCEPT {                                          // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_SCAN_PATH_PROCEED, OMNI_SCAN_PATH_CPI_CLEAR);                                             // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_SCAN_PATH_AWAIT) { return OMNI_SCAN_PATH_CPI_CATCH; }                                               // | || [A.5.1] S2C_CAT ||
  OMNI_THROW_IF(st == OMNI_SCAN_PATH_ROLLBACK, OMNI_SCAN_PATH_CPI_THROW);                                            // | || [A.5.1] S2C_THW ||
  return OMNI_SCAN_PATH_CPI_TRIP;                                                                                  // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI scan path control value. */                         // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [A.5.1] RET_C2S ||
omni_scan_path_cpi_to_si(enum omnicode_scan_path_cpi_signal sig) OMNI_NOEXCEPT {                                     // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_SCAN_PATH_CPI_CLEAR, OMNI_SCAN_PATH_PROCEED);                                            // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_SCAN_PATH_CPI_CATCH) { return OMNI_SCAN_PATH_AWAIT; }                                              // | || [A.5.1] C2S_AWT ||
  OMNI_THROW_IF(sig == OMNI_SCAN_PATH_CPI_THROW, OMNI_SCAN_PATH_ROLLBACK);                                           // | || [A.5.1] C2S_RBK ||
  return OMNI_SCAN_PATH_HALT;                                                                                      // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_scan_path_cpi_signal                                                      // | || [A.5.1] RET_MFG ||
omni_scan_path_macro_from_ground(enum omnicode_scan_path_status s_ground) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_SCAN_PATH_CFG_INJECTED > 0);                                                           // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_SCAN_PATH_PROCEED) && injected) { return OMNI_SCAN_PATH_CPI_CATCH; }                         // | || [A.5.1] MFG_CAT ||
  return omni_scan_path_si_to_cpi(s_ground);                                                                       // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Frontier-Tip Macro clarity over sec1/sec2/sec4 & single-hop Leaf 3 (0x0F). */                    // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_scan_path_cpi_signal                                                      // | || [A.5.1] RET_MAC ||
omni_scan_path_macro_clarity(void) OMNI_NOEXCEPT {                                                                   // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_SCAN_IDENTITY_SEALED != 0U) && omni_scan_identity_is_ready();                   // | || [A.5.1] MAC_UP  ||
  enum omnicode_scan_path_status s24;                                                                                // | || [A.5.1] MAC_24  ||
  enum omnicode_scan_path_status s_ground;                                                                           // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_SCAN_PATH_CPI_TRIP);                                                                // | || [A.5.1] MAC_TRP ||
  s24 = omni_scan_path_t4_meet(omni_scan_path_sec2_never_fail(), omni_scan_path_edge_probe());                       // | || [A.5.1] MAC_C1  ||
  s_ground = omni_scan_path_t4_meet(omni_scan_path_sec1_always_pass(true), s24);                                     // | || [A.5.1] MAC_CGN ||
  return omni_scan_path_macro_from_ground(s_ground);                                                               // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 scan path proof sections & Twin-Rail ground via T4 meet-lattice. */                         // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [A.5.1] RET_VRD ||
omni_scan_path_audit_verdict(const omnicode_scan_path_cfg_t *cfg) OMNI_NOEXCEPT {                                    // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_SCAN_IDENTITY_SEALED != 0U) && omni_scan_identity_is_ready();                   // | || [A.5.1] VRD_UP  ||
  enum omnicode_scan_path_status s1;                                                                                 // | || [A.5.1] VAR_S1  ||
  enum omnicode_scan_path_status s2;                                                                                 // | || [A.5.1] VAR_S2  ||
  enum omnicode_scan_path_status s3;                                                                                 // | || [A.5.1] VAR_S3  ||
  enum omnicode_scan_path_status s4;                                                                                 // | || [A.5.1] VAR_S4  ||
  enum omnicode_scan_path_cpi_signal macro_cpi;                                                                      // | || [A.5.1] VAR_MC  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_SCAN_PATH_HALT);                                                                    // | || [A.5.1] VRD_TRP ||
  s1 = omni_scan_path_sec1_always_pass(true);                                                                        // | || [A.5.1] RUN_S1  ||
  s2 = omni_scan_path_sec2_never_fail();                                                                             // | || [A.5.1] RUN_S2  ||
  s3 = omni_scan_path_triad_gate_core_(                                                                              // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_SCAN_PATH_SRC_DATA, s2 == OMNI_SCAN_PATH_PROCEED,                                                    // | || [A.5.1] RUN_S3B ||
      (omnicode_scan_path_cfg_t *)OMNI_NULL, (omnicode_scan_path_source_t *)OMNI_NULL);                              // | || [A.5.1] RUN_S3C ||
  s4 = omni_scan_path_edge_probe();                                                                                  // | || [A.5.1] RUN_S4  ||
  macro_cpi = omni_scan_path_macro_from_ground(                                                                      // | || [A.5.1] RUN_MC1 ||
      omni_scan_path_t4_meet(s1, omni_scan_path_t4_meet(s2, s4)));                                                   // | || [A.5.1] RUN_MC2 ||
  return omni_scan_path_t4_meet(omni_scan_path_cpi_to_si(macro_cpi), s3);                                          // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Tests valid links, Track names, verse labels, traversal blocks & bad bytes before      : || [A.6] HUMAN     ||
// ||   :   letting any file reader trust a path, leaving caller variables clean whenever a bad path is rejected.       : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 4 [SCAN] 4x4 state-machine bench pinning 10 static asserts,   : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, active 4-Signal Quad gating, single-hop Leaf 3 clarity & DAR_MAP pointers.    : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=scan | subsystems=3 | archetype=c_header_abi                          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 4 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 4 closing port (0x10 baton -> 0x1F scan.h).  | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Scan Path Execution & 20B Flight Card | Z=0 EXECUTION ]------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures cumulative baton 0x1F passes only after verified path/URI firewall & Leaf 3 (0x0F) clear.   | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks Leaf 3 once (covering 0x0F->0x07->0x03->0x01->0xFF), runs sec1..sec4 & emits 0x1F.     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 4 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status                                                          // | || [C.1.1] RET_FCR ||
omni_scan_path_flight_card_resolved_(                                                                                // | || [C.1.1] FN_FCR1 ||
    const omnicode_scan_path_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCR2 ||
    omnicode_scan_path_source_t caller_src,                                                                          // | || [C.1.1] FN_FCRS ||
    omnicode_scan_path_flight_card_t *OMNI_RESTRICT out_card,                                                        // | || [C.1.1] FN_FCR3 ||
    omnicode_scan_path_cfg_t *OMNI_RESTRICT out_res,                                                                 // | || [C.1.1] FN_FCR4 ||
    omnicode_scan_path_source_t *OMNI_RESTRICT out_src                                                               // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_scan_path_cfg_t res_cfg = OMNI_SCAN_PATH_DEFAULT_CFG;                                                     // | || [C.1.1] RES_CF  ||
  omnicode_scan_path_source_t res_src = OMNI_SCAN_PATH_SRC_FALLBACK;                                                 // | || [C.1.1] RES_SR  ||
  const bool up_ok = ((uint32_t)OMNI_SCAN_IDENTITY_SEALED != 0U) && omni_scan_identity_is_ready();                   // | || [C.1.1] UP_OK   ||
  enum omnicode_scan_path_status s1;                                                                                 // | || [C.1.1] VAR_S1  ||
  enum omnicode_scan_path_status s2;                                                                                 // | || [C.1.1] VAR_S2  ||
  enum omnicode_scan_path_status s3;                                                                                 // | || [C.1.1] VAR_S3  ||
  enum omnicode_scan_path_status s4;                                                                                 // | || [C.1.1] VAR_S4  ||
  enum omnicode_scan_path_cpi_signal macro_cpi;                                                                      // | || [C.1.1] VAR_MC  ||
  enum omnicode_scan_path_status macro_st;                                                                           // | || [C.1.1] VAR_MS  ||
  enum omnicode_scan_path_status final_st;                                                                           // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_scan_path_sec1_always_pass(true);                                                                        // | || [C.1.1] RUN_S1  ||
  s2 = omni_scan_path_sec2_never_fail();                                                                             // | || [C.1.1] RUN_S2  ||
  s3 = omni_scan_path_triad_gate_core_(                                                                              // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_SCAN_PATH_PROCEED, &res_cfg, &res_src);                                            // | || [C.1.1] RUN_S3B ||
  s4 = omni_scan_path_edge_probe();                                                                                  // | || [C.1.1] RUN_S4  ||
  if (up_ok) {                                                                                                       // | || [C.1.1] RUN_MC1 ||
    macro_cpi = omni_scan_path_macro_from_ground(                                                                    // | || [C.1.1] RUN_MC2 ||
        omni_scan_path_t4_meet(s1, omni_scan_path_t4_meet(s2, s4)));                                                 // | || [C.1.1] RUN_MC3 ||
  } else {                                                                                                           // | || [C.1.1] RUN_MCE ||
    macro_cpi = OMNI_SCAN_PATH_CPI_TRIP;                                                                             // | || [C.1.1] RUN_MC4 ||
  }                                                                                                                  // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_scan_path_cpi_to_si(macro_cpi);                                                                    // | || [C.1.1] C2S_MC  ||
  if (up_ok) {                                                                                                       // | || [C.1.1] TWIN_M1 ||
    final_st = omni_scan_path_t4_meet(macro_st, s3);                                                                 // | || [C.1.1] TWIN_M2 ||
  } else {                                                                                                           // | || [C.1.1] TWIN_EL ||
    final_st = OMNI_SCAN_PATH_HALT;                                                                                  // | || [C.1.1] TWIN_HL ||
  }                                                                                                                  // | || [C.1.1] TWIN_EN ||
  if (out_card == OMNI_NULL) { return omni_scan_path_t4_meet(final_st, OMNI_SCAN_PATH_ROLLBACK); }                   // | || [C.1.1] NUL_RB  ||
  if (up_ok && (final_st >= OMNI_SCAN_PATH_AWAIT)) {                                                                 // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_SCAN_PATH_CUMULATIVE_MASK;                                                            // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_SCAN_PATH_INTERFACE_REV;                                                  // | || [C.1.1] ST_REV  ||
  out_card->max_bytes = res_cfg.max_bytes;                                                                           // | || [C.1.1] ST_BYT  ||
  out_card->scheme_count = (uint8_t)OMNI_SCAN_PATH_SCHEME_COUNT;                                                     // | || [C.1.1] ST_SCH  ||
  out_card->max_depth = res_cfg.max_depth;                                                                           // | || [C.1.1] ST_DPT  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->upstream_mask = (uint8_t)OMNI_SCAN_PATH_UPSTREAM_IDENTITY_MASK;                                          // | || [C.1.1] ST_UP   ||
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
/** @brief Build 20B Leaf 4 Scan Path Flight Card with explicit 2-bit provenance mask (0..3). */                     // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status omni_scan_path_flight_card_from(                         // | || [C.1.1] FN_FCF1 ||
    const omnicode_scan_path_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FCF2 ||
    omnicode_scan_path_source_t caller_src,                                                                          // | || [C.1.1] FN_FCF3 ||
    omnicode_scan_path_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_FCF4 ||
  return omni_scan_path_flight_card_resolved_(                                                                       // | || [C.1.1] FCF_GO1 ||
      cfg, caller_src, out_card,                                                                                     // | || [C.1.1] FCF_GO2 ||
      (omnicode_scan_path_cfg_t *)OMNI_NULL, (omnicode_scan_path_source_t *)OMNI_NULL);                            // ==| || [C.1.1] FCF_GO3 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Build 20B Leaf 4 Scan Path Flight Card over Leaf 3 (0x0F) & Block 4 A.1..A.5. */                          // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status omni_scan_path_flight_card(                              // | || [C.1.1] FN_FC1  ||
    const omnicode_scan_path_cfg_t *cfg,                                                                             // | || [C.1.1] FN_FC2  ||
    omnicode_scan_path_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_FC3  ||
  return omni_scan_path_flight_card_from(cfg, OMNI_SCAN_PATH_SRC_DATA, out_card);                                  // ==| || [C.1.1] FC_GO   ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect Leaf 4 closing gate with explicit 2-bit provenance mask (0..3). */                        // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status omni_scan_path_execute_from(                             // | || [C.1.1] FN_EXF1 ||
    const omnicode_scan_path_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EXF2 ||
    omnicode_scan_path_source_t caller_src,                                                                          // | || [C.1.1] FN_EXF3 ||
    omnicode_scan_path_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EXF4 ||
    omnicode_scan_path_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EXF5 ||
    omnicode_scan_path_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_EXF6 ||
  omnicode_scan_path_cfg_t res_cfg = OMNI_SCAN_PATH_DEFAULT_CFG;                                                     // | || [C.1.1] EX_RCF  ||
  omnicode_scan_path_source_t res_src = OMNI_SCAN_PATH_SRC_FALLBACK;                                                 // | || [C.1.1] EX_RSR  ||
  omnicode_scan_path_flight_card_t card;                                                                             // | || [C.1.1] EX_CRD  ||
  const enum omnicode_scan_path_status card_st =                                                                     // | || [C.1.1] EX_BLD1 ||
      omni_scan_path_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                              // | || [C.1.1] EX_BLD2 ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_SCAN_PATH_HALT);                                            // | || [C.1.1] EX_WHL  ||
    const enum omnicode_scan_path_status final_st =                                                                  // | || [C.1.1] EX_NRB1 ||
        omni_scan_path_t4_meet(card_st, OMNI_SCAN_PATH_ROLLBACK);                                                    // | || [C.1.1] EX_NRB2 ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(was_halt, OMNI_SCAN_PATH_HALT, OMNI_SCAN_PATH_ROLLBACK);                   // | || [C.1.1] EX_NM1  ||
    card.final_t4 = (int8_t)final_st;                                                                                // | || [C.1.1] EX_NFN  ||
    card.commit_ok = 0U;                                                                                             // | || [C.1.1] EX_NCM  ||
    card.baton_mask = 0U;                                                                                            // | || [C.1.1] EX_NBT  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_NC   ||
    return final_st;                                                                                                 // | || [C.1.1] EX_NRT  ||
  }                                                                                                                  // | || [C.1.1] EX_NEN  ||
  if (card.commit_ok == 0U) {                                                                                        // | || [C.1.1] EX_RF1  ||
    if (out_card != OMNI_NULL) { *out_card = card; }                                                                 // | || [C.1.1] EX_RF2  ||
    return card_st;                                                                                                  // | || [C.1.1] EX_RFR  ||
  }                                                                                                                  // | || [C.1.1] EX_RFE  ||
  *out_cfg = res_cfg;                                                                                                // | || [C.1.1] EX_WCF  ||
  if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                  // | || [C.1.1] EX_WS   ||
  if (out_card != OMNI_NULL) { *out_card = card; }                                                                   // | || [C.1.1] EX_OC   ||
  return card_st;                                                                                                  // ==| || [C.1.1] EX_RET  ||
}                                                                                                                    // | || [C.1.1] END_EXF ||
/** @brief Sandwich-Effect Leaf 4 closing gate: routes through Block 4 Flight Card before commit. */                 // | || [C.1.1] DOC_EX  ||
OMNI_NODISCARD static inline enum omnicode_scan_path_status omni_scan_path_execute(                                  // | || [C.1.1] FN_EX1  ||
    const omnicode_scan_path_cfg_t *cfg,                                                                             // | || [C.1.1] FN_EX2  ||
    omnicode_scan_path_cfg_t *OMNI_RESTRICT out_cfg,                                                                 // | || [C.1.1] FN_EX3  ||
    omnicode_scan_path_source_t *OMNI_RESTRICT out_src,                                                              // | || [C.1.1] FN_EX4  ||
    omnicode_scan_path_flight_card_t *OMNI_RESTRICT out_card) OMNI_NOEXCEPT {                                        // | || [C.1.1] FN_EX5  ||
  return omni_scan_path_execute_from(cfg, OMNI_SCAN_PATH_SRC_DATA, out_cfg, out_src, out_card);                    // ==| || [C.1.1] EX_DL   ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 probe proving Leaf 4 Scan Path Flight Card commits baton 0x1F cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_scan_path_is_ready(void) OMNI_NOEXCEPT {                                      // | || [C.1.1] FN_RDY  ||
  const omnicode_scan_path_cfg_t act = OMNI_SCAN_PATH_DEFAULT_CFG;                                                   // | || [C.1.1] RDY_CF  ||
  omnicode_scan_path_flight_card_t card;                                                                             // | || [C.1.1] RDY_CD  ||
  const enum omnicode_scan_path_status st = omni_scan_path_flight_card(&act, &card);                                 // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_SCAN_PATH_AWAIT) && (card.commit_ok != 0U)                                                      // | || [C.1.1] RDY_OK1 ||
      && (card.baton_mask == (uint8_t)OMNI_SCAN_PATH_CUMULATIVE_MASK);                                             // ==| || [C.1.1] RDY_OK2 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes & Downstream Baton Consumers ]-----------------------| || [C.1.2] OMITTED ||
// || | [OMITTED] Pure header-only Floor 2B Leaf 4 exports zero .c TUs; batons -> scan.h, readers, fs/ & vault/.        | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI path control.       | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CPI- (CLEAR/CATCH/THROW/TRIP) paired cleanly with -SI (PROCEED/AWAIT/ROLLBACK/HALT).          | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F straight path/URI/coord clear; baton 0x1F )       | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, tightened or partial 'scheme://' )    | || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> '..'/backslash/OOB/bad syntax refused )    | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> void rev, WX_LOCK off, NUL/0xFF/ctrl or #! locks gate )    | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Completion Latch, and Extern-C Closure | Z=0 RECORD ]------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports HEADER_ID/SEALED & closes extern "C".        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets scan.h and Floor 5 readers assert Leaf 4 completion in O(1) across C, C++ & GAS .S probes.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes extern "C" cleanly.          | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & ASM-Safe Completion Latch ]------------------------------ | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[scan/scan.h, readers/*.h, fs/*.h, vault/*.h]        | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2B Leaf 4 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_SCAN_PATH_HEADER_ID "omnicode.track0.bedrock.scan.path.h"                                               // | || [C.3.1] SEAL_ID ||
/** @brief ASM-safe Floor 2B Leaf 4 completion latch (1 = sealed, cumulative baton 0x1F). */                         // | || [C.3.1] DOC_SL  ||
#define OMNI_SCAN_PATH_SEALED OMNI_U_CONST(1)                                                                      // ==| || [C.3.1] SEALED1 ||
// || | ---[ C.3.2: Extern-C Baton Closure (!__ASSEMBLER__) ]---------------------------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_CLS ||
}                                                                                                                    // | || [C++] END_EXT   ||
#endif                                                                                                               // | || [C++] END_CPP   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes baton 0x1F strictly on pass_on (+1:PROCEED) or rest (0:AWAIT).    : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_leaf | seal_macro=true                 : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses, Triadic 3rd Key & EOF Guard | Z=-1 SANCTUARY ] - - - - - -+ || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving every URI, path, Track, and verse coordinate check : || [C.5] HUMAN     ||
// ||   :   runs cleanly before handing Floor 2B's full 0x1F baton upward to scan.h and file readers.                   : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating over single-hop Leaf 3 identity.h,  : || [C.5] ENGINE    ||
// ||   :   exporting HEADER_ID, SEALED=1, closing extern "C" and sealing OMNICODE_TRACK0_BEDROCK_SCAN_PATH_H at EOF.   : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F path/URI/coord clear & Leaf 3 ready, baton 0x1F passed. : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, tightened corridor or partial URI.    : || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; traversal '..', '\\', OOB or null sink refused.       : || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; void rev, WX_LOCK off, NUL/0xFF/ctrl/#! or Leaf 3 breach locked. : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Genesis 50:11 (open:WEB) [C6.59[-+-0+]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "When the inhabitants of the land, the Canaanites, saw the mourning in the floor of Atad, they said, \"This": || [C.5] 3RD_TXT1  ||
// ||   :   "is a grievous mourning by the Egyptians.\" Therefore, the name of it was called Abel Mizraim, which is"    : || [C.5] 3RD_TXT2  ||
// ||   :   "beyond the Jordan."                                                                                        : || [C.5] 3RD_TXT3  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_PATH_H */                                                                   // ==| || [PIN] EOF_GUARD ||
// +======================================================================================================================+===================+
