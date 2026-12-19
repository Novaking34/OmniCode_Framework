// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Track 0 Floor 2B Leaf 3 Scan Identity  | [Z:+1] METADATA || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [M.0] INDEX     ||
// || | - [M.1..M.3] Identity & Lifecycle  : Project, file, @id, @group, @layer, @archetype, @ontology, version & dates.| || [M.0] ITEM_1    ||
// || | - [M.4..M.6] Role, Chassis & Seams : System, role, maturity, @wx_safe, atomic identity parser, seams & rules.   | || [M.0] ITEM_2    ||
// || | - [M.7]      Triadic V2 Seal       : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96 cipher.        | || [M.0] ITEM_3    ||
// || | - [M.8]      Dual-Audience Purpose : Everyday Builder plain English + Systems Architect Leaf 3 identity brief.  | || [M.0] ITEM_4    ||
// || | - [M.9]      @metadata_contract    : Block 1 self-check & X-Hemisphere handoff lock (METADATA --> OPENING).     | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          <TRACK 0> : {Silicon, Boot & Hardware Probes}/include/bedrock/scan/identity.h                    | || [M.1] FILE      ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.2] IDENTITY  ||
// || | @id            omnicode.track0.bedrock.scan.identity.h                                                          | || [M.2] ID        ||
// || | @group         track0.bedrock.headers                                                                           | || [M.2] GROUP     ||
// || | @layer         Track 0 Layer 1 - Floor 2B Leaf 3 (Freestanding TOML & Tablet DataIdentity Schema Extractor)     | || [M.2] LAYER     ||
// || | @archetype     bedrock_header | operational | floor2b_leaf3                                                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> <freestanding_abi> [ c_header ] | Option A 143+1 LF = 144 B | Floor 2B Leaf 3           | || [M.2] ONTOLOGY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.3] LIFECYCLE ||
// || | @version       0.1.3-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    13% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-06                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-16                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | @system        OmniCode Track 0 Silicon & Hardware Foundation                                                   | || [M.4] SYSTEM    ||
// || | @role          Own Zero-Heap DataIdentity Extractors, Twin Comparator, 8B/20B Twin-Rail PODs & 0x0F Baton       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (+1:STANDARD = 143+1 LF = 144 B; ALLOC_ZERO_HEAP Floor 2B Leaf 3)                | || [M.4] MATURITY  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.5] CHASSIS   ||
// || | @chassis       zero-deps | ASM-safe C99..C23 + C++11..23 Freestanding (#ifndef __ASSEMBLER__ over scan/parse.h) | || [M.5] PROFILE   ||
// || | @scale         O(N) atomic stack-staged [schema] TOML & ROOM 2.1/1.1 .tablet extraction + 8B/20B Flight Card    | || [M.5] SCALE     ||
// || | @wx_safe       true                                                                                             | || [M.5] WX_SAFE   ||
// || | @format        c_header_leaf | freestanding_identity_parser | asm_safe                                          | || [EXT] FORMAT    ||
// || | @width_ladder  Strict 143-col Option A via vault.h policy (ROOM 2.1 primary, ROOM 1.1 fallback policy-gated)    | || [EXT] LADDER    ||
// || | @envelope      WX_HALT (shebang #!) | ASCII/CAP BOUNDS (0xF9) | SCHEMA PARITY (0xFB) | BATON=0x0F               | || [EXT] ENVELOPE  ||
// || | - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - | || [M.6] SEAMS     ||
// || | @seams         in: prelude.h, scan/{types,parse,vault}.h | out: bedrock/scan/scan.h, readers, scan/identity.rs  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A: 143+1 LF = 144 B Vault; <=100 code body).               | || [M.6] INVAR 1   ||
// || |                2. Guards C/C++ scan/parse.h include with !__ASSEMBLER__ so .S probes mount identity.h cleanly.  | || [M.6] INVAR 2   ||
// || |                3. Enforces atomic Validate-Before-Write staging, W^X #! priority, NUL caps & 5-field parity.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||   + - [ M.7: TRIADIC SCRIPTURE SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Chronicles 31:19                                                                             : || [KJV 0] ANCHOR  ||
// ||   :   "Also of the sons of Aaron the priests, which were in the fields of the suburbs of their cities, in every"  : || [Z:-1] ANCHOR+  ||
// ||   :   "several city, the men that were expressed by name, to give portions to all the males among the priests,"   : || [Z:-1] ANCHOR++ ||
// ||   :   "and to all that were reckoned by genealogies among the Levites."                                           : || [Z:-1] ANCHOR+3 ||
// ||   : @scripture_web Isaiah 8:2                                                                                     : || [WEB +1] LIGHT  ||
// ||   :   "and I will take for myself faithful witnesses to testify: Uriah the priest, and Zechariah the son of"      : || [Z:-1] LIGHT+   ||
// ||   :   "Jeberechiah."                                                                                              : || [Z:-1] LIGHT++  ||
// ||   :   Coordinates: [C48.209[+0+-+]] (2 Chronicles 31:19) | [C73.74[-++-+]] (Isaiah 8:2) dual-witness anchor       : || [Z:-1] COORDS   ||
// ||   : @principle     Faithful twin witnesses bind every named schema identity across TOML and tablet registers      : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:bad6c521ad9ee6e2e5cf20d0:54479dedd3b8e9057af3e7760f2ba0580e548d29342f8fe9      : || [SEAL] V2:OPEN  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (DUAL-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads the name card (`[schema]` or `ROOM 2.1`) from both .toml and .tablet sheets    : || [M.8] HUMAN     ||
// ||   :     and verifies both sides agree word-for-word without borrowing heap memory or scribbling on bad input.     : || [M.8] HUMAN+    ||
// ||   :   For Systems Programmers & Architects: Atomic Floor 2B Leaf 3 owning 6 freestanding DataIdentity helpers,    : || [M.8] ENGINE    ||
// ||   :     policy-clamped bedrock_config valves, 8B/20B Twin-Rail PODs & 0x0F baton ahead of Floor 2B scan/scan.h.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=c_header | modules=10 | tags=25 | seal=V2 | wx_safe=true | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : Identity, Leaf 3 schema extractor posture & ALGO-02 V2 witness locked cleanly; yielding Static Hemisphere X.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Identity Intake, Clamps & PODs    | [Z:+1] OPENING || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Guard | [O.2] Firewall | [O.3] Axioms | [O.4] Policy & PODs | [O.5..O.6] Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Leaf 3 Intake Map (class=c_header | O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--+ || [REQ] O.0 INDEX ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 3 (prelude + scan/{types,parse,vault}.h).    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [REQ] File Doc & Once-Guard  : Hoverable @file doc + OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H guard.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [REQ] Downward DAG Firewall  : Pulls prelude, scan/{types,vault}.h; guards scan/parse.h & extern C.  | || [O.0] ITEM_2    ||
// || | - [O.3]    [REQ] Unoverrideable Axioms  : Rev 5, 5 core fields, ROOM 2.1/1.1, mode bits, POD sizes & probes.    | || [O.0] ITEM_3    ||
// || | - [O.4]    Policy Seam, Clamps & PODs   : Config seam, 3 clamped valves & 8B/20B Twin-Rail Identity POD cards.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Dual Model & Intake Gate     : Dual-audience twin-witness model + verified class=c_header gate.      | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Hoverable File Docstring & Header Once-Guard | Z=0 THRESHOLD ]-----------------------------------------+ || [REQ] O.1 GUARD ||
// || | DOC: WHAT - Binds a real @file docstring and canonical Floor 2B Leaf 3 once-guard matched at EOF in Block 5.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents re-entry loops across scan.h & Floor 5 readers while giving clangd one top-level doc pin.  | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Locks OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H outside !__ASSEMBLER__ for GAS .S assembly parity.    | || [O.1] DOC_HOW   ||
/** @file @brief Track 0 Floor 2B Leaf 3 freestanding TOML & Option A .tablet identity parser. */                    // | || [O.1] FILE_DOC  ||
#ifndef OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H                                                                      // | || [O.1] GUARD_IF  ||
#define OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H                                                                    // ==| || [PIN] ONCE_GUARD||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Prelude, Scan Types/Vault, Guarded Scan Parse & Extern-C Baton | Z=0 FIREWALL ]------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Pulls prelude.h & scan/{types,vault}.h for ASM; mounts scan/parse.h & extern "C" under !ASM.        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (Leaf 3 -> Leaf 2 -> Leaf 1 -> Leaf 0) while keeping .S probes pure.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Preserves Leaf 3's ASM firewall around scan/parse.h so assembler probes inherit Rev 5 pins only.    | || [O.2] DOC_HOW   ||
#include "bedrock/prelude.h"                                                                                         // | || [O.2] PRELUDE   ||
#include "bedrock/scan/types.h"                                                                                      // | || [O.2] SCAN_TYPS ||
#include "bedrock/scan/vault.h"                                                                                      // | || [O.2] SCAN_VLT  ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
#include "bedrock/scan/parse.h"                                                                                      // | || [O.2] SCAN_PRS  ||
#ifdef __cplusplus                                                                                                   // | || [C++] BATON_OPN ||
extern "C" {                                                                                                       // ==| || [C++] EXTERN_C  ||
#endif                                                                                                               // | || [C++] CPP_END   ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.2] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Unoverrideable Rev 5, Schema Anchor, Room, Mode & Probe Axioms | Z=0 AXIOMS ]--------------------------+ || [REQ] O.3 AXIOMS||
// || | DOC: WHAT - Locks Rev 5, 5 core schema fields, ROOM 2.1/1.1 anchors, mode bits, POD sizes, probes & helpers.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates magic room/count literals in Block 3 and keeps Leaf 3 axioms immutable across dialects.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - O.3.1 pins ASM-safe room/mode/baton macros; O.3.2 mirrors axioms as enums & inline validators.      | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: ASM-Safe Immutable Revision, Core Fields, ROOM 2.1/1.1, Mode & Baton Pins ]------------------------ | || [O.3.1] AXIOMS  ||
/** @brief Immutable Floor 2B Leaf 3 Scan Identity ABI interface revision pin (Rev 5). */                            // | || [O.3.1] DOC_REV ||
#define OMNI_SCAN_IDENTITY_INTERFACE_REV OMNI_U_CONST(5)                                                           // ==| || [PIN] REV=5     ||
/** @brief Exact core schema identity POD field count (5: id, name, layer, version, rank). */                        // | || [O.3.1] DOC_CF  ||
#define OMNI_SCAN_IDENTITY_CORE_FIELDS OMNI_U_CONST(5)                                                             // ==| || [PIN] FIELDS=5  ||
/** @brief Canonical primary tablet identity block index (BLOCK 2: Opening Block). */                                // | || [O.3.1] DOC_PB  ||
#define OMNI_SCAN_IDENTITY_PRIMARY_BLOCK OMNI_U_CONST(2)                                                             // | || [PIN] PRI_BLK2  ||
/** @brief Canonical primary tablet identity room major index (ROOM 2.1). */                                         // | || [O.3.1] DOC_PMJ ||
#define OMNI_SCAN_IDENTITY_PRIMARY_RMAJ OMNI_U_CONST(2)                                                              // | || [PIN] PRI_RMJ2  ||
/** @brief Canonical primary tablet identity room minor index (ROOM 2.1). */                                         // | || [O.3.1] DOC_PMN ||
#define OMNI_SCAN_IDENTITY_PRIMARY_RMIN OMNI_U_CONST(1)                                                              // | || [PIN] PRI_RMN1  ||
/** @brief Fallback legacy tablet identity block index (BLOCK 1: Metadata Vault). */                                 // | || [O.3.1] DOC_FB  ||
#define OMNI_SCAN_IDENTITY_FALLBACK_BLOCK OMNI_U_CONST(1)                                                            // | || [PIN] FBK_BLK1  ||
/** @brief Fallback legacy tablet identity room major index (ROOM 1.1). */                                           // | || [O.3.1] DOC_FMJ ||
#define OMNI_SCAN_IDENTITY_FALLBACK_RMAJ OMNI_U_CONST(1)                                                             // | || [PIN] FBK_RMJ1  ||
/** @brief Fallback legacy tablet identity room minor index (ROOM 1.1). */                                           // | || [O.3.1] DOC_FMN ||
#define OMNI_SCAN_IDENTITY_FALLBACK_RMIN OMNI_U_CONST(1)                                                             // | || [PIN] FBK_RMN1  ||
/** @brief Structural ASCII delimiter pin for TOML key=value separator ('=' = 0x3D). */                              // | || [O.3.1] DOC_EQ  ||
#define OMNI_SCAN_IDENTITY_EQ_CH '='                                                                                 // | || [PIN] CH_EQ     ||
/** @brief Structural ASCII tag sigil pin for Block 1 @key metadata fields ('@' = 0x40). */                          // | || [O.3.1] DOC_AT  ||
#define OMNI_SCAN_IDENTITY_AT_CH '@'                                                                                 // | || [PIN] CH_AT     ||
/** @brief Structural ASCII comment prefix pin for ASM/INI semicolon lines (';' = 0x3B). */                          // | || [O.3.1] DOC_SM  ||
#define OMNI_SCAN_IDENTITY_SEMI_CH ';'                                                                               // | || [PIN] CH_SEMI   ||
/** @brief Byte length (2) of two-char comment & wall prefixes ("//", "--", "||"). */                                // | || [O.3.1] DOC_DP2 ||
#define OMNI_SCAN_IDENTITY_DBL_PFX_LEN OMNI_U_CONST(2)                                                               // | || [PIN] DBL_PFX2  ||
/** @brief Byte length (6) of sovereign "#!omni" comment prefix allowed past W^X shebang gate. */                    // | || [O.3.1] DOC_OS6 ||
#define OMNI_SCAN_IDENTITY_OMNI_SHB_LEN OMNI_U_CONST(6)                                                              // | || [PIN] SHB_OMNI6 ||
/** @brief Byte length (13) of canonical "OMNI-SEAL-V2:" ALGO-02 witness token prefix. */                            // | || [O.3.1] DOC_V2P ||
#define OMNI_SCAN_IDENTITY_V2_PFX_LEN OMNI_U_CONST(13)                                                               // | || [PIN] V2_PFX13  ||
/** @brief Leaf 3 mode bit 0 (0x01): [schema] TOML identity extractor lane enabled. */                               // | || [O.3.1] DOC_M0  ||
#define OMNI_SCAN_IDENTITY_MODE_TOML OMNI_U_CONST(0x01)                                                              // | || [PIN] MODE_TML  ||
/** @brief Leaf 3 mode bit 1 (0x02): Option A .tablet ROOM 2.1/1.1 extractor lane enabled. */                        // | || [O.3.1] DOC_M1  ||
#define OMNI_SCAN_IDENTITY_MODE_TABLET OMNI_U_CONST(0x02)                                                            // | || [PIN] MODE_TAB  ||
/** @brief Leaf 3 mode bit 2 (0x04): twin TOML <-> .tablet equality verification enabled. */                         // | || [O.3.1] DOC_M2  ||
#define OMNI_SCAN_IDENTITY_MODE_COMPARE OMNI_U_CONST(0x04)                                                           // | || [PIN] MODE_CMP  ||
/** @brief Leaf 3 mode bit 3 (0x08): mandatory W^X shebang #! & NUL-cap enforcement lock. */                         // | || [O.3.1] DOC_M3  ||
#define OMNI_SCAN_IDENTITY_MODE_WX_LOCK OMNI_U_CONST(0x08)                                                         // ==| || [PIN] MODE_WX   ||
/** @brief Full 4-bit Leaf 3 mode ceiling (0x0F = TOML | TABLET | COMPARE | WX_LOCK). */                             // | || [O.3.1] DOC_MAL ||
#define OMNI_SCAN_IDENTITY_MODE_ALL OMNI_U_CONST(0x0F)                                                             // ==| || [PIN] MODE_0X0F ||
/** @brief Count of Leaf 3 mode lane bits (4: TOML, TABLET, COMPARE, WX_LOCK). */                                    // | || [O.3.1] DOC_MC  ||
#define OMNI_SCAN_IDENTITY_MODE_COUNT OMNI_U_CONST(4)                                                                // | || [PIN] MCNT=4    ||
/** @brief Fail-closed void poison sentinel (0xFF) forcing immediate NULL:HALT (-2). */                              // | || [O.3.1] DOC_VD  ||
#define OMNI_SCAN_IDENTITY_VOID_U8 OMNI_U_CONST(0xFF)                                                                // | || [PIN] VOID_0XFF ||
/** @brief Byte size of stack-only 8B Leaf 3 policy card POD (omnicode_scan_identity_cfg_t). */                      // | || [O.3.1] DOC_C8  ||
#define OMNI_SCAN_IDENTITY_CFG_BYTES OMNI_U_CONST(8)                                                                 // | || [PIN] CFG_8B    ||
/** @brief Byte size of stack-only 20B Leaf 3 Flight Card POD (flight_card_t). */                                    // | || [O.3.1] DOC_F20 ||
#define OMNI_SCAN_IDENTITY_FLIGHT_CARD_BYTES OMNI_U_CONST(20)                                                        // | || [PIN] FC_20B    ||
/** @brief Floor 2B Leaf 3 baton bit (0x08) matching scan/scan.h OMNI_SCAN_BIT_IDENTITY. */                          // | || [O.3.1] DOC_LB  ||
#define OMNI_SCAN_IDENTITY_LEAF_BIT OMNI_U_CONST(0x08)                                                               // | || [PIN] BIT_0X08  ||
/** @brief Canonical Floor 2B Leaf 3 baton bit alias (0x08 = schema identity parser). */                             // | || [O.3.1] DOC_BB  ||
#define OMNI_SCAN_IDENTITY_BATON_BIT OMNI_SCAN_IDENTITY_LEAF_BIT                                                     // | || [PIN] BATON_08  ||
/** @brief Verified upstream Leaf 0..2 cumulative baton mask (0x07 = types | parse | vault). */                      // | || [O.3.1] DOC_UP  ||
#define OMNI_SCAN_IDENTITY_UPSTREAM_VAULT_MASK OMNI_U_CONST(0x07)                                                    // | || [PIN] UP_0X07   ||
/** @brief Cumulative Floor 2B Leaf 0..3 baton mask (0x0F = types | parse | vault | identity). */                    // | || [O.3.1] DOC_CM  ||
#define OMNI_SCAN_IDENTITY_CUMULATIVE_MASK OMNI_U_CONST(0x0F)                                                      // ==| || [PIN] CUM_0X0F  ||
/** @brief Alias of cumulative Floor 2B Leaf 0..3 baton mask (0x0F) for downstream scan.h hub. */                    // | || [O.3.1] DOC_BT  ||
#define OMNI_SCAN_IDENTITY_BATON_MASK OMNI_SCAN_IDENTITY_CUMULATIVE_MASK                                             // | || [PIN] BTN_0X0F  ||
/** @brief Count of preserved & upgraded public DataIdentity helper functions (6). */                                // | || [O.3.1] DOC_HC  ||
#define OMNI_SCAN_IDENTITY_HELPER_COUNT OMNI_U_CONST(6)                                                              // | || [PIN] HLPR_6    ||
// || | ---[ O.3.2: Hoverable Axiom Enum Mirror, Poison Probes & Inline Mode Predicate (!__ASSEMBLER__) ]-------------  | || [O.3.2] PROBES  ||
#ifndef __ASSEMBLER__                                                                                                // | || [O.3.2] NO_ASM  ||
/** @brief Hoverable enum mirror of immutable Floor 2B Leaf 3 Scan Identity O.3.1 axioms. */                         // | || [O.3.2] DOC_AX  ||
enum omnicode_scan_identity_axiom {                                                                                  // | || [O.3.2] AX_ENUM ||
  OMNI_SCAN_IDENTITY_AXIOM_REV = 5,         /**< ABI interface revision pin (Rev 5). */                              // | || [O.3.2] AX_REV  ||
  OMNI_SCAN_IDENTITY_AXIOM_CORE_FIELDS = 5, /**< Core POD schema fields (5). */                                      // | || [O.3.2] AX_CF5  ||
  OMNI_SCAN_IDENTITY_AXIOM_PRI_BLOCK = 2,   /**< Primary tablet identity block (BLOCK 2). */                         // | || [O.3.2] AX_PB2  ||
  OMNI_SCAN_IDENTITY_AXIOM_MODE_ALL = 15,   /**< Full 4-bit Leaf 3 mode ceiling (0x0F). */                           // | || [O.3.2] AX_MAL  ||
  OMNI_SCAN_IDENTITY_AXIOM_CFG_BYTES = 8,   /**< Stack-only policy card POD byte size (8 B). */                      // | || [O.3.2] AX_CF8  ||
  OMNI_SCAN_IDENTITY_AXIOM_FC_BYTES = 20,   /**< Stack-only Flight Card POD byte size (20 B). */                     // | || [O.3.2] AX_FC20 ||
  OMNI_SCAN_IDENTITY_AXIOM_BATON_BIT = 8,   /**< Floor 2B Leaf 3 baton bit (0x08). */                                // | || [O.3.2] AX_BT08 ||
  OMNI_SCAN_IDENTITY_AXIOM_CUM_MASK = 15    /**< Cumulative Floor 2B Leaf 0..3 mask (0x0F). */                       // | || [O.3.2] AX_CM0F ||
};                                                                                                                   // | || [O.3.2] AX_END  ||
/** @brief Stale ABI revision poison probe (99 != 5 -> -1:ROLLBACK). */                                              // | || [O.3.2] DOC_PRV ||
#define OMNI_SCAN_IDENTITY_POISON_REV ((uint32_t)OMNI_U_CONST(99))                                                   // | || [PIN] PSN_REV   ||
/** @brief Disarmed WX_LOCK probe mask (0x07: missing bit 3 -> -2:HALT). */                                          // | || [O.3.2] DOC_PWX ||
#define OMNI_SCAN_IDENTITY_POISON_NO_WX_MASK ((uint8_t)OMNI_U_CONST(0x07))                                           // | || [PIN] PSN_NOWX  ||
/** @brief Out-of-corridor high-bit probe mask (0x1F > 0x0F -> -1:ROLLBACK). */                                      // | || [O.3.2] DOC_PHM ||
#define OMNI_SCAN_IDENTITY_POISON_HIGH_MASK ((uint8_t)OMNI_U_CONST(0x1F))                                            // | || [PIN] PSN_HIGH  ||
/** @brief Out-of-range boolean probe value (2 > 1 -> -1:ROLLBACK). */                                               // | || [O.3.2] DOC_PB2 ||
#define OMNI_SCAN_IDENTITY_POISON_BOOL2 ((uint8_t)OMNI_U_CONST(2))                                                   // | || [PIN] PSN_BOOL2 ||
/** @brief Invalid schema_fields_pin probe value (4 != 5 -> -1:ROLLBACK). */                                         // | || [O.3.2] DOC_PF4 ||
#define OMNI_SCAN_IDENTITY_POISON_FIELDS4 ((uint8_t)OMNI_U_CONST(4))                                                 // | || [PIN] PSN_FLD4  ||
/** @brief Narrowed valid mode mask (0x0B: TOML|TABLET|WX_LOCK without COMPARE -> 0:AWAIT). */                       // | || [O.3.2] DOC_NMD ||
#define OMNI_SCAN_IDENTITY_NARROWED_MODE ((uint8_t)OMNI_U_CONST(0x0B))                                               // | || [PIN] NRW_MODE  ||
/** @brief Canary revision stamp (0x5A) verifying rejected resolve_cfg leaves outputs intact. */                     // | || [O.3.2] DOC_CNY ||
#define OMNI_SCAN_IDENTITY_PROBE_CANARY_REV ((uint32_t)OMNI_U_CONST(0x5A))                                           // | || [PIN] CANARY5A  ||
/** @brief Canary rank stamp (77) verifying failed parsers never mutate caller DataIdentity. */                      // | || [O.3.2] DOC_CRK ||
#define OMNI_SCAN_IDENTITY_PROBE_CANARY_RANK ((uint8_t)OMNI_U_CONST(77))                                             // | || [PIN] CANARY77  ||
/** @brief Probe line stamp (42) verifying failed apply_tablet_schema_pair never mutates origin. */                  // | || [O.3.2] DOC_L42 ||
#define OMNI_SCAN_IDENTITY_PROBE_LINE_BAD ((size_t)OMNI_U_CONST(42))                                                 // | || [PIN] LN_42     ||
/** @brief Number of Option A 143+1 rows in the stack-staged Block 4 tablet probe fixture (4). */                    // | || [O.3.2] DOC_TR4 ||
#define OMNI_SCAN_IDENTITY_PROBE_TABLET_ROWS OMNI_U_CONST(4)                                                         // | || [PIN] ROWS_4    ||
/** @brief Verify candidate mode mask sits within [0x08..0x0F] with bit 3 WX_LOCK armed. */                          // | || [O.3.2] DOC_MVL ||
OMNI_NODISCARD static inline bool                                                                                    // | || [O.3.2] RET_MVL ||
omni_scan_identity_mode_mask_valid(uint8_t mode_mask) OMNI_NOEXCEPT {                                                // | || [O.3.2] FN_MVL  ||
  const uint8_t low4 = (uint8_t)(mode_mask & OMNI_BITS_MASK_U8(4U));                                                 // | || [O.3.2] MVL_L4  ||
  return (low4 == mode_mask) && ((mode_mask & (uint8_t)OMNI_SCAN_IDENTITY_MODE_WX_LOCK) != 0U);                      // | || [O.3.2] MVL_RET ||
}                                                                                                                    // | || [O.3.2] END_MVL ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Config Seam, Identity Policy Clamps & 8B/20B Twin-Rail PODs | Z=0 FALLBACK ]---------------------------+ || [O.4] FALLBACK  ||
// || | DOC: WHAT - Probes bedrock_config.gen.h, clamps 3 valves, and defines 8B/20B Twin-Rail Scan Identity PODs.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps completeness & ROOM 1.1 fallback tunable inside O.3 rails with 100% preserved Leaf 3 C ABI.   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 probes config; O.4.2 clamps 3 valves; O.4.3 defines source/status/CPI & 8B/20B POD cards.     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: External Config Intake Seam (__has_include & Leaf 3 Override Latch) ]------------------------------ | || [O.4.1] CFGSEAM ||
#if defined(__has_include)                                                                                           // | || [O.4.1] HAS_INC ||
#if __has_include("bedrock/bedrock_config.gen.h")                                                                    // | || [O.4.1] PROBE_H ||
#include "bedrock/bedrock_config.gen.h"                                                                              // | || [O.4.1] LOAD_H  ||
/** @brief Latch set to 1 when generated bedrock_config.gen.h was mounted at compile time. */                        // | || [O.4.1] DOC_GN1 ||
#define OMNI_SCAN_IDENTITY_HAS_GEN_CONFIG 1                                                                          // | || [O.4.1] GEN_ON  ||
#endif                                                                                                               // | || [O.4.1] END_PRB ||
#endif                                                                                                               // | || [O.4.1] END_HAS ||
#ifndef OMNI_SCAN_IDENTITY_HAS_GEN_CONFIG                                                                            // | || [O.4.1] CHK_GEN ||
/** @brief Latch set to 0 when no generated bedrock_config.gen.h was mounted at compile time. */                     // | || [O.4.1] DOC_GN0 ||
#define OMNI_SCAN_IDENTITY_HAS_GEN_CONFIG 0                                                                          // | || [O.4.1] GEN_OFF ||
#endif                                                                                                               // | || [O.4.1] END_GEN ||
#ifndef OMNI_BEDROCK_HAS_GEN_CONFIG                                                                                  // | || [O.4.1] CHK_BDK ||
/** @brief Root bedrock config latch mirrored from Floor 2B Leaf 3 O.4.1 intake seam. */                             // | || [O.4.1] DOC_BDK ||
#define OMNI_BEDROCK_HAS_GEN_CONFIG OMNI_SCAN_IDENTITY_HAS_GEN_CONFIG                                                // | || [O.4.1] BDK_GEN ||
#endif                                                                                                               // | || [O.4.1] END_BDK ||
#if (OMNI_SCAN_IDENTITY_HAS_GEN_CONFIG > 0) || (OMNI_BEDROCK_HAS_GEN_CONFIG > 0)                                     // | || [O.4.1] CHK_IN1 ||
/** @brief Compile-time provenance: 1 when generated bedrock_config.gen.h was mounted. */                            // | || [O.4.1] DOC_IN1 ||
#define OMNI_SCAN_IDENTITY_CFG_INJECTED 1                                                                            // | || [O.4.1] INJ_ON1 ||
#elif defined(OMNI_SCAN_IDENTITY_DEF_MODE_MASK) || defined(OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE)                      // | || [O.4.1] CHK_IN2 ||
/** @brief Compile-time provenance: 1 when -D DEF_MODE_MASK or REQUIRE_COMPLETE override was set. */                 // | || [O.4.1] DOC_IN2 ||
#define OMNI_SCAN_IDENTITY_CFG_INJECTED 1                                                                            // | || [O.4.1] INJ_ON2 ||
#elif defined(OMNI_SCAN_IDENTITY_ALLOW_ROOM11)                                                                       // | || [O.4.1] CHK_IN3 ||
/** @brief Compile-time provenance: 1 when -D OMNI_SCAN_IDENTITY_ALLOW_ROOM11 override was set. */                   // | || [O.4.1] DOC_IN3 ||
#define OMNI_SCAN_IDENTITY_CFG_INJECTED 1                                                                            // | || [O.4.1] INJ_ON3 ||
#else                                                                                                                // | || [O.4.1] ELSE_IN ||
/** @brief Provenance: 0 when pure Block 2 O.4.2 scan identity fallback defaults apply. */                           // | || [O.4.1] DOC_IN0 ||
#define OMNI_SCAN_IDENTITY_CFG_INJECTED 0                                                                            // | || [O.4.1] INJ_OFF ||
#endif                                                                                                               // | || [O.4.1] END_INJ ||
// || | ---[ O.4.2: Quarantined Scan Identity Policy Valves & Immutable O.3 Axiom Clamps ]----------------------------- | || [O.4.2] CLAMPS  ||
#ifndef OMNI_SCAN_IDENTITY_DEF_MODE_MASK                                                                             // | || [O.4.2] IF_MOD  ||
/** @brief Quarantined default Leaf 3 mode mask (default 0x0F; bit 3 WX_LOCK mandatory). */                          // | || [O.4.2] DOC_MOD ||
#define OMNI_SCAN_IDENTITY_DEF_MODE_MASK OMNI_SCAN_IDENTITY_MODE_ALL                                                 // | || [DFLT] MOD=0X0F ||
#endif /* OMNI_SCAN_IDENTITY_DEF_MODE_MASK */                                                                        // | || [O.4.2] END_MOD ||
#ifndef OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE                                                                          // | || [O.4.2] IF_REQ  ||
/** @brief Default 1: enforce all 5 core schema POD fields (id, name, layer, version, rank). */                      // | || [O.4.2] DOC_REQ ||
#define OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE 1                                                                        // | || [DFLT] REQ=1    ||
#endif /* OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE */                                                                     // | || [O.4.2] END_REQ ||
#ifndef OMNI_SCAN_IDENTITY_ALLOW_ROOM11                                                                              // | || [O.4.2] IF_R11  ||
/** @brief Default 1: permit ROOM 1.1 fallback schema extraction before ROOM 2.1 locks. */                           // | || [O.4.2] DOC_R11 ||
#define OMNI_SCAN_IDENTITY_ALLOW_ROOM11 1                                                                            // | || [DFLT] RM11=1   ||
#endif /* OMNI_SCAN_IDENTITY_ALLOW_ROOM11 */                                                                         // | || [O.4.2] END_R11 ||
#if (((OMNI_SCAN_IDENTITY_DEF_MODE_MASK) & OMNI_SCAN_IDENTITY_MODE_WX_LOCK) == OMNI_U_CONST(0))                      // | || [O.4.2] CLM_WX  ||
#error "O.4 OMNI_SCAN_IDENTITY_DEF_MODE_MASK must keep bit 3 (0x08 WX_LOCK) armed"                                   // | || [O.4.2] ERR_WX  ||
#endif                                                                                                               // | || [O.4.2] END_CWX ||
#if ((OMNI_SCAN_IDENTITY_DEF_MODE_MASK) > OMNI_SCAN_IDENTITY_MODE_ALL)                                               // | || [O.4.2] CLM_MMX ||
#error "O.4 OMNI_SCAN_IDENTITY_DEF_MODE_MASK exceeded O.3 4-bit ceiling (0x0F)"                                      // | || [O.4.2] ERR_MMX ||
#endif                                                                                                               // | || [O.4.2] END_CMX ||
#if ((OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE) < 0) || ((OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE) > 1)                       // | || [O.4.2] CLM_REQ ||
#error "O.4 OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE must stay inside boolean corridor [0..1]"                            // | || [O.4.2] ERR_REQ ||
#endif                                                                                                               // | || [O.4.2] END_CRQ ||
#if ((OMNI_SCAN_IDENTITY_ALLOW_ROOM11) < 0) || ((OMNI_SCAN_IDENTITY_ALLOW_ROOM11) > 1)                               // | || [O.4.2] CLM_R11 ||
#error "O.4 OMNI_SCAN_IDENTITY_ALLOW_ROOM11 must stay inside boolean corridor [0..1]"                                // | || [O.4.2] ERR_R11 ||
#endif                                                                                                               // | || [O.4.2] END_CR1 ||
// || | ---[ O.4.3: 8B/20B Twin-Rail Scan Identity PODs & Provenance Enums (!__ASSEMBLER__) ]-------------------------- | || [O.4.3] ONTOLOGY||
#ifndef __ASSEMBLER__                                                                                                // | || [O.4.3] NO_ASM  ||
/** @brief 2-bit provenance mask distinguishing fallback (0), config (1), data (2) & both (3). */                    // | || [O.4.3] DOC_SRC ||
typedef enum omnicode_scan_identity_source {                                                                         // | || [O.4.3] SRC_ENM ||
  OMNI_SCAN_IDENTITY_SRC_FALLBACK = 0,    /**< Block 2 O.4.2 fallback defaults (0:AWAIT). */                         // | || [O.4.3] SRC_FLB ||
  OMNI_SCAN_IDENTITY_SRC_CONFIG = 1,      /**< Bit 0: compile-time/config override active. */                        // | || [O.4.3] SRC_CFG ||
  OMNI_SCAN_IDENTITY_SRC_DATA = 2,        /**< Bit 1: explicit caller/data policy verified. */                       // | || [O.4.3] SRC_DAT ||
  OMNI_SCAN_IDENTITY_SRC_CONFIG_DATA = 3  /**< Bits 0|1: combined config + data (0:AWAIT). */                        // | || [O.4.3] SRC_CDT ||
} omnicode_scan_identity_source_t;                                                                                   // | || [O.4.3] SRC_END ||
/** @brief Quad-state -SI control status for Leaf 3 Scan Identity gates (+1/0/-1/-2). */                             // | || [O.4.3] DOC_T4  ||
typedef enum omnicode_scan_identity_status {                                                                         // | || [O.4.3] ST_ENUM ||
  OMNI_SCAN_IDENTITY_PROCEED = 1,   /**< +1:PROCEED: 0x0F complete schema & twin match OK. */                        // | || [+1] PROCEED    ||
  OMNI_SCAN_IDENTITY_AWAIT = 0,     /**< Balanced 0:AWAIT: fallback, narrowed/partial or ROOM2.1. */                 // | || [0] AWAIT       ||
  OMNI_SCAN_IDENTITY_ROLLBACK = -1, /**< Reject -1:ROLLBACK: incomplete, overflow, parity or rev. */                 // | || [-1] ROLLBACK   ||
  OMNI_SCAN_IDENTITY_HALT = -2      /**< Fail-closed NULL:HALT (-2): WX_LOCK off, void or #!. */                     // | || [NULL] HALT     ||
} omnicode_scan_identity_status_t;                                                                                   // | || [O.4.3] ST_END  ||
/** @brief Quad-state CPI- perceptual rail (CLEAR +1 / CATCH 0 / THROW -1 / TRIP NULL). */                           // | || [O.4.3] DOC_CPI ||
typedef enum omnicode_scan_identity_cpi_signal {                                                                     // | || [O.4.3] CPI_ENM ||
  OMNI_SCAN_IDENTITY_CPI_CLEAR = 1,  /**< +1:CLEAR: Unobstructed 0x07 vault ground & twin parity. */                 // | || [+1] CPI_CLEAR  ||
  OMNI_SCAN_IDENTITY_CPI_CATCH = 0,  /**< 0:CATCH: Conscious hold on injected override or narrow. */                 // | || [0] CPI_CATCH   ||
  OMNI_SCAN_IDENTITY_CPI_THROW = -1, /**< -1:THROW: Kinetic boundary signal on twin/field drift. */                  // | || [-1] CPI_THROW  ||
  OMNI_SCAN_IDENTITY_CPI_TRIP = -2   /**< NULL:TRIP (-2): Breaker on void/W^X/vault fail. */                         // | || [NULL] CPI_TRIP ||
} omnicode_scan_identity_cpi_signal_t;                                                                               // | || [O.4.3] CPI_END ||
/** @brief Stack-only 8B POD Leaf 3 Scan Identity policy card (4B align, 0 pad, #[repr(C)] ABI). */                  // | || [O.4.3] DOC_CFG ||
typedef struct omnicode_scan_identity_cfg {                                                                          // | || [O.4.3] CFG_STR ||
  uint32_t version_tag;      /**< Interface rev matching OMNI_SCAN_IDENTITY_INTERFACE_REV (0..3). */                 // | || [POD] VERSION   ||
  uint8_t mode_mask;         /**< Active Leaf 3 mode mask in [0x08..0x0F] (byte 4). */                               // | || [POD] MODE_MSK  ||
  uint8_t require_complete;  /**< Require all 5 core POD fields [0..1] (byte 5). */                                  // | || [POD] REQ_COMP  ||
  uint8_t allow_room11;      /**< Permit ROOM 1.1 fallback extraction [0..1] (byte 6). */                            // | || [POD] ALLOW_R11 ||
  uint8_t schema_fields_pin; /**< Pinned core schema POD field count == 5 (byte 7). */                               // | || [POD] FLDS_PIN  ||
} omnicode_scan_identity_cfg_t;                                                                                    // ==| || [POD] END_CF    ||
/** @brief Stack-only 20B POD Flight Card carrying Leaf 3 schema pins, T4 & 0x0F baton. */                           // | || [O.4.3] DOC_FC  ||
typedef struct omnicode_scan_identity_flight_card {                                                                  // | || [O.4.3] FC_STR  ||
  uint32_t interface_rev;   /**< Interface rev matching OMNI_SCAN_IDENTITY_INTERFACE_REV (0..3). */                  // | || [FC] INTF_REV   ||
  uint8_t core_fields;      /**< Canonical core schema POD field count == 5 (byte 4). */                             // | || [FC] CORE_5     ||
  uint8_t primary_block;    /**< Canonical primary tablet block index == 2 (byte 5). */                              // | || [FC] PRI_BLK2   ||
  uint8_t mode_mask;        /**< Resolved Leaf 3 mode mask in [0x08..0x0F] (byte 6). */                              // | || [FC] MODE_MSK   ||
  uint8_t require_complete; /**< Resolved completeness switch [0..1] (byte 7). */                                    // | || [FC] REQ_COMP   ||
  uint8_t allow_room11;     /**< Resolved ROOM 1.1 fallback switch [0..1] (byte 8). */                               // | || [FC] ALLOW_R11  ||
  uint8_t upstream_mask;    /**< Active upstream Leaf 0..2 vault mask 0x07 (byte 9). */                              // | || [FC] UP_MASK    ||
  uint8_t source;           /**< Provenance omnicode_scan_identity_source_t (0..3, byte 10). */                      // | || [FC] SOURCE     ||
  uint8_t commit_ok;        /**< Closing commit latch (1=pass_on/rest, 0=locked, byte 11). */                        // | || [FC] COMMIT_OK  ||
  int8_t sec1_verify;       /**< Block 4 A.1 static & nominal twin-witness verdict (byte 12). */                     // | || [FC] SEC1_VFY   ||
  int8_t sec2_validate;     /**< Block 4 A.2 fault-inversion & atomic sink verdict (byte 13). */                     // | || [FC] SEC2_VAL   ||
  int8_t sec3_triad;        /**< Block 4 A.3 live 4-Signal Quad triad_gate verdict (byte 14). */                     // | || [FC] SEC3_TRD   ||
  int8_t sec4_emerge;       /**< Block 4 A.4 eval_pair & ROOM 1.1 edge emergence (byte 15). */                       // | || [FC] SEC4_EMR   ||
  int8_t macro_cpi;         /**< Macro CPI- perceptual ground clarity (+1/0/-1/-2, byte 16). */                      // | || [FC] MACRO_CPI  ||
  int8_t micro_si;          /**< Micro -SI execution control state (+1/0/-1/-2, byte 17). */                         // | || [FC] MICRO_SI   ||
  int8_t final_t4;          /**< Twin-rail composite gate meet(macro_cpi, micro_si) (byte 18). */                    // | || [FC] FINAL_T4   ||
  uint8_t baton_mask;       /**< Cumulative Floor 2B baton (0x0F on commit_ok=1, else 0, byte 19).*/                 // | || [FC] BATON_MSK  ||
} omnicode_scan_identity_flight_card_t;                                                                            // ==| || [FC] END_FC     ||
/** @brief Internal short alias for Rev 5 axiom inside single-line default POD initializer. */                       // | || [O.4.3] DOC_SR1 ||
#define OMNI_SI_R OMNI_SCAN_IDENTITY_AXIOM_REV                                                                       // | || [O.4.3] SH_REV  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_IDENTITY_DEF_MODE_MASK. */                                 // | || [O.4.3] DOC_SR2 ||
#define OMNI_SI_M ((uint8_t)OMNI_SCAN_IDENTITY_DEF_MODE_MASK)                                                        // | || [O.4.3] SH_MOD  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE. */                              // | || [O.4.3] DOC_SR3 ||
#define OMNI_SI_C ((uint8_t)OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE)                                                     // | || [O.4.3] SH_REQ  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_IDENTITY_ALLOW_ROOM11. */                                  // | || [O.4.3] DOC_SR4 ||
#define OMNI_SI_11 ((uint8_t)OMNI_SCAN_IDENTITY_ALLOW_ROOM11)                                                        // | || [O.4.3] SH_R11  ||
/** @brief Internal narrowing-safe u8 alias for OMNI_SCAN_IDENTITY_CORE_FIELDS. */                                   // | || [O.4.3] DOC_SR5 ||
#define OMNI_SI_F ((uint8_t)OMNI_SCAN_IDENTITY_CORE_FIELDS)                                                          // | || [O.4.3] SH_FLD  ||
/** @brief Compiled active POD initializer built from O.3 rev & O.4 scan identity policy valves. */                  // | || [O.4.3] DOC_INI ||
#define OMNI_SCAN_IDENTITY_DEFAULT_CFG {OMNI_SI_R, OMNI_SI_M, OMNI_SI_C, OMNI_SI_11, OMNI_SI_F}                      // | || [O.4.3] DFLT_CF ||
/** @brief Internal baseline u8 alias for un-overridden survival fallback mode mask (0x0F). */                       // | || [O.4.3] DOC_FB  ||
#define OMNI_SI_FM ((uint8_t)OMNI_SCAN_IDENTITY_MODE_ALL)                                                            // | || [O.4.3] FB_MOD  ||
/** @brief Pure baseline survival fallback Leaf 3 POD initializer (0x0F, req=1, room11=1, f=5). */                   // | || [O.4.3] DOC_FBC ||
#define OMNI_SCAN_IDENTITY_FALLBACK_CFG {OMNI_SI_R, OMNI_SI_FM, 1U, 1U, OMNI_SI_F}                                   // | || [O.4.3] FLBK_CF ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [O.4.3] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Dual-Audience Mental Model & Projection (Data == Code == Docs) | Z=-1 SANCTUARY ] - - - - - - - - - -+ || [O.5] Z=-1 BOX  ||
// ||   : For Everyday Builders: Separates reading name cards (`[schema]`/`ROOM 2.1`) from measuring outer box walls    : || [O.5] HUMAN     ||
// ||   :   and guarantees a broken or half-filled card never overwrites the caller's clean identity record.            : || [O.5] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Completes Static Hemisphere X for Floor 2B Leaf 3 (0x07 -> 0x0F) over   : || [O.5] ENGINE    ||
// ||   :   vault.h: ASM-safe Rev 5/ROOM pins, 3 clamped valves & 8B/20B Twin-Rail PODs ahead of scan/scan.h hub.       : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] Z=-1 BOX  ||
// ||   : @intake_posture class=c_header | wx_safe=true | zero_deps=true | zero_heap=true | freestanding=true           : || [O.6] POSTURE   ||
// ||   : @intake_posture+ polyglot=true | extern_c=true | asm_safe=true | width_ceiling=143 | record_bytes=144         : || [O.6] POSTURE+  ||
// ||   : @intake_posture+ no_leak=true                                                                                 : || [O.6] POSTURE++ ||
// ||   : Static Hemisphere X settled (Floor 2B Leaf 3); yielding across OPENING --> BODY to atomic identity extractors.: || [O.6] READY     ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Atomic Identity Extractors & Policy Cogs  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Map | [B.1] Identity Extractors | [B.2] Policy Resolver | [B.3] Evaluators | [B.4] Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Cognitive Cog Map (class=c_header | B.0 -> B.1..B.3 -> B.4) | Z=0 NAVIGATION ]--------+ || [B.0] ORG CHART ||
// || | - [class]  c_header : Freestanding Floor 2B Leaf 3 zero-heap atomic schema identity & twin-witness parser.      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Identity Engine (6) : Zero, completeness, equal, field copy (B.1.1) & TOML/tablet (B.1.2).   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Policy Cards & Res  : Default/fallback 8B builders, validate_cfg & atomic OMNI_RESTRICT res. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Twin Evaluators     : Monotone t4_meet, protocol_status & eval_{toml,tablet,pair} gates.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Dual WHY & Contract : Pure Y-Space boundary yielding cleanly to Block 4 DAR verification.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ B.1: [Square] Atomic DataIdentity Primitives & TOML/Tablet Extractors (6 Helpers) | Z=0 IDENTITY ]----------+ || [B.1] IDENTITY  ||
// || | DOC: WHAT - Zeroes/compares DataIdentity via Floor 0 bytes.h (B.1.1) & atomically extracts TOML/tablet (B.1.2). | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves caller sinks on every fault, enforces W^X #! priority over ASCII & locks NUL capacities.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Stages parses in stack PODs, validates every copy via omni_copy_span_fixed & commits only on OK.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Zero-Padding Clear, Completeness Predicate, Byte-Exact Comparator & NUL-Safe Copy ]---------------- | || [B.1.1] ID_CORE ||
/** @brief Zero full omnicode_data_identity_t storage (incl. pad) and set rank to UNSET (255). */                    // | || [B.1.1] DOC_ZRO ||
static inline void omni_data_identity_zero(omnicode_data_identity_t *id) OMNI_NOEXCEPT {                             // | || [B.1.1] FN_ZRO  ||
  if (id == OMNI_NULL) {                                                                                             // | || [B.1.1] ZRO_NUL ||
    return;                                                                                                          // | || [B.1.1] ZRO_RET ||
  }                                                                                                                  // | || [B.1.1] ZRO_EN  ||
  omni_zero_bytes(id, sizeof(*id));                                                                                  // | || [B.1.1] ZRO_MEM ||
  id->rank = (uint8_t)OMNI_SCHEMA_RANK_UNSET;                                                                        // | || [B.1.1] ZRO_RNK ||
  id->origin = omni_origin_empty((uint8_t)OMNI_FMT_COMPILED);                                                        // | || [B.1.1] ZRO_ORG ||
}                                                                                                                    // | || [B.1.1] END_ZRO ||
/** @brief Count populated core schema POD fields inside id (0..5: id, name, layer, ver, rank). */                   // | || [B.1.1] DOC_CNT ||
OMNI_NODISCARD static inline uint8_t                                                                                 // | || [B.1.1] RET_CNT ||
omni_data_identity_count_present_(const omnicode_data_identity_t *id) OMNI_NOEXCEPT {                                // | || [B.1.1] FN_CNT  ||
  uint8_t count = 0U;                                                                                                // | || [B.1.1] CNT_VAR ||
  if (id == OMNI_NULL) {                                                                                             // | || [B.1.1] CNT_NUL ||
    return 0U;                                                                                                       // | || [B.1.1] CNT_RT0 ||
  }                                                                                                                  // | || [B.1.1] CNT_EN  ||
  if (id->id[0] != '\0') { count = (uint8_t)(count + 1U); }                                                          // | || [B.1.1] CNT_ID  ||
  if (id->name[0] != '\0') { count = (uint8_t)(count + 1U); }                                                        // | || [B.1.1] CNT_NM  ||
  if (id->layer[0] != '\0') { count = (uint8_t)(count + 1U); }                                                       // | || [B.1.1] CNT_LYR ||
  if (id->version[0] != '\0') { count = (uint8_t)(count + 1U); }                                                     // | || [B.1.1] CNT_VER ||
  if (id->rank != (uint8_t)OMNI_SCHEMA_RANK_UNSET) { count = (uint8_t)(count + 1U); }                                // | || [B.1.1] CNT_RNK ||
  return count;                                                                                                    // ==| || [B.1.1] CNT_RET ||
}                                                                                                                    // | || [B.1.1] END_CNT ||
/** @brief Return true when all 5 core schema POD fields (id, name, layer, version, rank) exist. */                  // | || [B.1.1] DOC_CMP ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.1.1] RET_CMP ||
omni_data_identity_is_complete(const omnicode_data_identity_t *id) OMNI_NOEXCEPT {                                   // | || [B.1.1] FN_CMP  ||
  return omni_data_identity_count_present_(id) == (uint8_t)OMNI_SCAN_IDENTITY_CORE_FIELDS;                         // ==| || [B.1.1] CMP_RET ||
}                                                                                                                    // | || [B.1.1] END_CMP ||
/** @brief Return true when a and b match on rank, id, name, layer, and version cleanly. */                          // | || [B.1.1] DOC_IEQ ||
OMNI_NODISCARD static inline bool omni_data_identities_equal(                                                        // | || [B.1.1] FN_IEQ1 ||
    const omnicode_data_identity_t *a, const omnicode_data_identity_t *b) OMNI_NOEXCEPT {                            // | || [B.1.1] FN_IEQ2 ||
  if ((a == OMNI_NULL) || (b == OMNI_NULL)) {                                                                        // | || [B.1.1] IEQ_NUL ||
    return false;                                                                                                    // | || [B.1.1] IEQ_F1  ||
  }                                                                                                                  // | || [B.1.1] IEQ_E1  ||
  return (a->rank == b->rank)                                                                                        // | || [B.1.1] IEQ_RNK ||
      && omni_span_bytes_eq(a->id, b->id, sizeof(a->id))                                                             // | || [B.1.1] IEQ_ID  ||
      && omni_span_bytes_eq(a->name, b->name, sizeof(a->name))                                                       // | || [B.1.1] IEQ_NM  ||
      && omni_span_bytes_eq(a->layer, b->layer, sizeof(a->layer))                                                    // | || [B.1.1] IEQ_LYR ||
      && omni_span_bytes_eq(a->version, b->version, sizeof(a->version));                                           // ==| || [B.1.1] IEQ_RET ||
}                                                                                                                    // | || [B.1.1] END_IEQ ||
/** @brief Copy non-empty trimmed field into dst[cap] with guaranteed NUL; zero-touch on fault. */                   // | || [B.1.1] DOC_CPY ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_identity_copy_field_(                                    // | || [B.1.1] FN_CPY1 ||
    char *dst, size_t cap, omni_slice_t val) OMNI_NOEXCEPT {                                                         // | || [B.1.1] FN_CPY2 ||
  const omni_slice_t t = omni_slice_trim(val);                                                                       // | || [B.1.1] CPY_TRM ||
  if ((dst == OMNI_NULL) || (cap <= 1U)) {                                                                           // | || [B.1.1] CPY_NUL ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.1] CPY_EB1 ||
  }                                                                                                                  // | || [B.1.1] CPY_E1  ||
  if (omni_slice_is_empty(t)) {                                                                                      // | || [B.1.1] CPY_EMP ||
    return OMNI_SCAN_ERR_PARITY;                                                                                     // | || [B.1.1] CPY_EP1 ||
  }                                                                                                                  // | || [B.1.1] CPY_E2  ||
  if (t.len >= cap) {                                                                                                // | || [B.1.1] CPY_OVF ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.1] CPY_EB2 ||
  }                                                                                                                  // | || [B.1.1] CPY_E3  ||
  if (omni_copy_span_fixed(dst, cap - 1U, t.ptr, t.len) == 0U) {                                                     // | || [B.1.1] CPY_RUN ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.1] CPY_EB3 ||
  }                                                                                                                  // | || [B.1.1] CPY_E4  ||
  dst[cap - 1U] = '\0';                                                                                              // | || [B.1.1] CPY_ZLP ||
  return OMNI_SCAN_OK;                                                                                             // ==| || [B.1.1] CPY_OK  ||
}                                                                                                                    // | || [B.1.1] END_CPY ||
// || | ---[ B.1.2: Atomic Tablet Schema Cell Applier & Validate-Before-Write TOML/Tablet Extractors ]----------------  | || [B.1.2] EXTRACT ||
/** @brief Apply one key: value tablet cell to schema identity out; zero-touch on parse fault. */                    // | || [B.1.2] DOC_TPR ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_apply_tablet_schema_pair(                                // | || [B.1.2] FN_TPR1 ||
    omni_slice_t seg, size_t line_no, omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                 // | || [B.1.2] FN_TPR2 ||
  omni_slice_t k;                                                                                                    // | || [B.1.2] TP_KEY  ||
  omni_slice_t v;                                                                                                    // | || [B.1.2] TP_VAL  ||
  enum omnicode_scan_status st = OMNI_SCAN_OK;                                                                       // | || [B.1.2] TP_ST   ||
  if (out == OMNI_NULL) {                                                                                            // | || [B.1.2] TP_NUL  ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] TP_RNUL ||
  }                                                                                                                  // | || [B.1.2] TP_ENUL ||
  if (!omni_split_once_char(seg, OMNI_SCAN_VAULT_COLON_CH, &k, &v)) {                                                // | || [B.1.2] TP_SPL  ||
    return OMNI_SCAN_OK;                                                                                             // | || [B.1.2] TP_SKIP ||
  }                                                                                                                  // | || [B.1.2] TP_E1   ||
  k = omni_slice_trim(k);                                                                                            // | || [B.1.2] TP_KTRM ||
  v = omni_leading_token(v);                                                                                         // | || [B.1.2] TP_VTOK ||
  if (OMNI_SLICE_EQ_LIT(k, "id")) {                                                                                  // | || [B.1.2] TP_IFID ||
    st = omni_identity_copy_field_(out->id, sizeof(out->id), v);                                                     // | || [B.1.2] TP_CPID ||
  } else if (OMNI_SLICE_EQ_LIT(k, "name")) {                                                                         // | || [B.1.2] TP_IFNM ||
    st = omni_identity_copy_field_(out->name, sizeof(out->name), v);                                                 // | || [B.1.2] TP_CPNM ||
  } else if (OMNI_SLICE_EQ_LIT(k, "layer")) {                                                                        // | || [B.1.2] TP_IFLY ||
    st = omni_identity_copy_field_(out->layer, sizeof(out->layer), v);                                               // | || [B.1.2] TP_CPLY ||
  } else if (OMNI_SLICE_EQ_LIT(k, "version")) {                                                                      // | || [B.1.2] TP_IFVR ||
    st = omni_identity_copy_field_(out->version, sizeof(out->version), v);                                           // | || [B.1.2] TP_CPVR ||
  } else if (OMNI_SLICE_EQ_LIT(k, "rank")) {                                                                         // | || [B.1.2] TP_IFRK ||
    uint8_t r = 0U;                                                                                                  // | || [B.1.2] TP_RVAR ||
    if (!omni_parse_u8_slice(v, &r) || (r == (uint8_t)OMNI_SCHEMA_RANK_UNSET)) {                                     // | || [B.1.2] TP_PRSK ||
      return OMNI_SCAN_ERR_PARITY;                                                                                   // | || [B.1.2] TP_ERRK ||
    }                                                                                                                // | || [B.1.2] TP_E2   ||
    out->rank = r;                                                                                                   // | || [B.1.2] TP_STRK ||
  }                                                                                                                  // | || [B.1.2] TP_E3   ||
  if (st != OMNI_SCAN_OK) {                                                                                          // | || [B.1.2] TP_CHK  ||
    return st;                                                                                                       // | || [B.1.2] TP_ERR  ||
  }                                                                                                                  // | || [B.1.2] TP_E4   ||
  omni_origin_record_line(&out->origin, line_no);                                                                    // | || [B.1.2] TP_OREC ||
  return OMNI_SCAN_OK;                                                                                             // ==| || [B.1.2] TP_RET  ||
}                                                                                                                    // | || [B.1.2] END_TPR ||
/** @brief Scrub partial stack-staged DataIdentity via volatile zero before returning err. */                        // | || [B.1.2] DOC_ABT ||
static inline enum omnicode_scan_status omni_identity_abort_staged_(                                                 // | || [B.1.2] FN_ABT1 ||
    omnicode_data_identity_t *staged, enum omnicode_scan_status err) OMNI_NOEXCEPT {                                 // | || [B.1.2] FN_ABT2 ||
  omni_memzero_fixed(staged, sizeof(*staged));                                                                       // | || [B.1.2] ABT_ZRO ||
  return err;                                                                                                      // ==| || [B.1.2] ABT_RET ||
}                                                                                                                    // | || [B.1.2] END_ABT ||
/** @brief Atomic stack-staged [schema] TOML extractor with explicit completeness switch. */                         // | || [B.1.2] DOC_TMC ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_schema_identity_toml_with_cfg_(                    // | || [B.1.2] FN_TMC1 ||
    const char *buf, size_t len, bool require_complete,                                                              // | || [B.1.2] FN_TMC2 ||
    omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                                                   // | || [B.1.2] FN_TMC3 ||
  omnicode_data_identity_t staged;                                                                                   // | || [B.1.2] TM_STG  ||
  size_t cursor = 0U;                                                                                                // | || [B.1.2] TM_CUR  ||
  size_t line_no = 0U;                                                                                               // | || [B.1.2] TM_LN   ||
  omni_slice_t raw;                                                                                                  // | || [B.1.2] TM_RAW  ||
  bool in_schema = false;                                                                                            // | || [B.1.2] TM_INSC ||
  if ((buf != OMNI_NULL) && omni_span_has_shebang(buf, len)) {                                                       // | || [B.1.2] TM_WX0  ||
    return OMNI_SCAN_ERR_WX_HALT;                                                                                    // | || [B.1.2] TM_HLT0 ||
  }                                                                                                                  // | || [B.1.2] TM_EW0  ||
  if ((buf == OMNI_NULL) || (out == OMNI_NULL)) {                                                                    // | || [B.1.2] TM_NUL  ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] TM_EB1  ||
  }                                                                                                                  // | || [B.1.2] TM_E1   ||
  if (!omni_validate_ascii_span(buf, len)) {                                                                         // | || [B.1.2] TM_ASC  ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] TM_EB2  ||
  }                                                                                                                  // | || [B.1.2] TM_E2   ||
  omni_data_identity_zero(&staged);                                                                                  // | || [B.1.2] TM_ZERO ||
  staged.origin = omni_origin_empty((uint8_t)OMNI_FMT_TOML);                                                         // | || [B.1.2] TM_ORG1 ||
  staged.origin.zone = (uint8_t)OMNI_ZONE_TOML_SECTION;                                                              // | || [B.1.2] TM_ORG2 ||
  while (omni_next_line(buf, len, &cursor, &raw)) {                                                                  // | || [B.1.2] TM_LOOP ||
    omni_slice_t line = omni_strip_toml_comment(raw);                                                                // | || [B.1.2] TM_LINE ||
    omni_slice_t k;                                                                                                  // | || [B.1.2] TM_KEY  ||
    omni_slice_t v;                                                                                                  // | || [B.1.2] TM_VAL  ||
    omni_slice_t uq;                                                                                                 // | || [B.1.2] TM_UQ   ||
    enum omnicode_scan_status st = OMNI_SCAN_OK;                                                                     // | || [B.1.2] TM_ST   ||
    line_no += 1U;                                                                                                   // | || [B.1.2] TM_LINC ||
    if (omni_slice_is_empty(line)) {                                                                                 // | || [B.1.2] TM_EMP  ||
      continue;                                                                                                      // | || [B.1.2] TM_CT1  ||
    }                                                                                                                // | || [B.1.2] TM_E4   ||
    if (line.ptr[0] == OMNI_SCAN_VAULT_LBRACK_CH) {                                                                  // | || [B.1.2] TM_SEC  ||
      in_schema = OMNI_SLICE_EQ_LIT(line, "[schema]");                                                               // | || [B.1.2] TM_EQSC ||
      if (in_schema) { omni_origin_record_line(&staged.origin, line_no); }                                           // | || [B.1.2] TM_ORC1 ||
      continue;                                                                                                      // | || [B.1.2] TM_CT2  ||
    }                                                                                                                // | || [B.1.2] TM_E5   ||
    if (!in_schema || !omni_split_once_char(line, OMNI_SCAN_IDENTITY_EQ_CH, &k, &v)) {                               // | || [B.1.2] TM_KV   ||
      continue;                                                                                                      // | || [B.1.2] TM_CT3  ||
    }                                                                                                                // | || [B.1.2] TM_E6   ||
    k = omni_slice_trim(k);                                                                                          // | || [B.1.2] TM_KTRM ||
    v = omni_slice_trim(v);                                                                                          // | || [B.1.2] TM_VTRM ||
    if (OMNI_SLICE_EQ_LIT(k, "id")) {                                                                                // | || [B.1.2] TM_IFID ||
      if (!omni_unquote_toml(v, &uq)) {                                                                              // | || [B.1.2] TM_UQID ||
        return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_PARITY);                                           // | || [B.1.2] TM_QID2 ||
      }                                                                                                              // | || [B.1.2] TM_QID3 ||
      st = omni_identity_copy_field_(staged.id, sizeof(staged.id), uq);                                              // | || [B.1.2] TM_CPID ||
    } else if (OMNI_SLICE_EQ_LIT(k, "name")) {                                                                       // | || [B.1.2] TM_IFNM ||
      if (!omni_unquote_toml(v, &uq)) {                                                                              // | || [B.1.2] TM_UQNM ||
        return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_PARITY);                                           // | || [B.1.2] TM_QNM2 ||
      }                                                                                                              // | || [B.1.2] TM_QNM3 ||
      st = omni_identity_copy_field_(staged.name, sizeof(staged.name), uq);                                          // | || [B.1.2] TM_CPNM ||
    } else if (OMNI_SLICE_EQ_LIT(k, "layer")) {                                                                      // | || [B.1.2] TM_IFLY ||
      if (!omni_unquote_toml(v, &uq)) {                                                                              // | || [B.1.2] TM_UQLY ||
        return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_PARITY);                                           // | || [B.1.2] TM_QLY2 ||
      }                                                                                                              // | || [B.1.2] TM_QLY3 ||
      st = omni_identity_copy_field_(staged.layer, sizeof(staged.layer), uq);                                        // | || [B.1.2] TM_CPLY ||
    } else if (OMNI_SLICE_EQ_LIT(k, "version")) {                                                                    // | || [B.1.2] TM_IFVR ||
      if (!omni_unquote_toml(v, &uq)) {                                                                              // | || [B.1.2] TM_UQVR ||
        return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_PARITY);                                           // | || [B.1.2] TM_QVR2 ||
      }                                                                                                              // | || [B.1.2] TM_QVR3 ||
      st = omni_identity_copy_field_(staged.version, sizeof(staged.version), uq);                                    // | || [B.1.2] TM_CPVR ||
    } else if (OMNI_SLICE_EQ_LIT(k, "rank")) {                                                                       // | || [B.1.2] TM_IFRK ||
      uint8_t r = 0U;                                                                                                // | || [B.1.2] TM_RVAR ||
      if (!omni_parse_u8_slice(v, &r) || (r == (uint8_t)OMNI_SCHEMA_RANK_UNSET)) {                                   // | || [B.1.2] TM_PRSK ||
        return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_PARITY);                                           // | || [B.1.2] TM_ERRK ||
      }                                                                                                              // | || [B.1.2] TM_E7   ||
      staged.rank = r;                                                                                               // | || [B.1.2] TM_STRK ||
    }                                                                                                                // | || [B.1.2] TM_E8   ||
    if (st != OMNI_SCAN_OK) { return omni_identity_abort_staged_(&staged, st); }                                     // | || [B.1.2] TM_FERR ||
    omni_origin_record_line(&staged.origin, line_no);                                                                // | || [B.1.2] TM_ORC2 ||
  }                                                                                                                  // | || [B.1.2] TM_ELP  ||
  if (require_complete && !omni_data_identity_is_complete(&staged)) {                                                // | || [B.1.2] TM_REQ  ||
    return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_PARITY);                                               // | || [B.1.2] TM_EP1  ||
  }                                                                                                                  // | || [B.1.2] TM_E9   ||
  if (!require_complete && (omni_data_identity_count_present_(&staged) == 0U)) {                                     // | || [B.1.2] TM_ANY  ||
    return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_PARITY);                                               // | || [B.1.2] TM_EP2  ||
  }                                                                                                                  // | || [B.1.2] TM_E10  ||
  *out = staged;                                                                                                     // | || [B.1.2] TM_CMT  ||
  return OMNI_SCAN_OK;                                                                                             // ==| || [B.1.2] TM_RET  ||
}                                                                                                                    // | || [B.1.2] END_TMC ||
/** @brief Parse [schema] identity (id, name, layer, rank, version) from Track 0 .toml. */                           // | || [B.1.2] DOC_TML ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_schema_identity_toml(                              // | || [B.1.2] FN_TML1 ||
    const char *buf, size_t len, omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                      // | || [B.1.2] FN_TML2 ||
  return omni_parse_schema_identity_toml_with_cfg_(                                                                  // | || [B.1.2] TML_DL1 ||
      buf, len, (OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE != 0), out);                                                  // ==| || [B.1.2] TML_DL2 ||
}                                                                                                                    // | || [B.1.2] END_TML ||
/** @brief Atomic stack-staged Option A .tablet extractor with explicit completeness/ROOM 1.1. */                    // | || [B.1.2] DOC_TBC ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_schema_identity_tablet_with_cfg_(                  // | || [B.1.2] FN_TBC1 ||
    const char *buf, size_t len, bool require_complete, bool allow_room11,                                           // | || [B.1.2] FN_TBC2 ||
    omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                                                   // | || [B.1.2] FN_TBC3 ||
  const uint8_t pri_b = (uint8_t)OMNI_SCAN_IDENTITY_PRIMARY_BLOCK;                                                   // | || [B.1.2] TB_PB   ||
  const uint8_t pri_maj = (uint8_t)OMNI_SCAN_IDENTITY_PRIMARY_RMAJ;                                                  // | || [B.1.2] TB_PMJ  ||
  const uint8_t pri_min = (uint8_t)OMNI_SCAN_IDENTITY_PRIMARY_RMIN;                                                  // | || [B.1.2] TB_PMN  ||
  const uint8_t fbk_b = (uint8_t)OMNI_SCAN_IDENTITY_FALLBACK_BLOCK;                                                  // | || [B.1.2] TB_FB   ||
  const uint8_t fbk_maj = (uint8_t)OMNI_SCAN_IDENTITY_FALLBACK_RMAJ;                                                 // | || [B.1.2] TB_FMJ  ||
  const uint8_t fbk_min = (uint8_t)OMNI_SCAN_IDENTITY_FALLBACK_RMIN;                                                 // | || [B.1.2] TB_FMN  ||
  omnicode_data_identity_t staged;                                                                                   // | || [B.1.2] TB_STG  ||
  size_t cursor = 0U;                                                                                                // | || [B.1.2] TB_CUR  ||
  size_t line_no = 0U;                                                                                               // | || [B.1.2] TB_LN   ||
  omni_slice_t raw;                                                                                                  // | || [B.1.2] TB_RAW  ||
  uint8_t block = 0U;                                                                                                // | || [B.1.2] TB_BLK  ||
  uint8_t rmaj = 0U;                                                                                                 // | || [B.1.2] TB_MAJ  ||
  uint8_t rmin = 0U;                                                                                                 // | || [B.1.2] TB_MIN  ||
  bool seen_r21 = false;                                                                                             // | || [B.1.2] TB_R21  ||
  if ((buf == OMNI_NULL) || (out == OMNI_NULL)) {                                                                    // | || [B.1.2] TB_NUL  ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] TB_EB1  ||
  }                                                                                                                  // | || [B.1.2] TB_E1   ||
  if (omni_span_has_shebang(buf, len)) {                                                                             // | || [B.1.2] TB_WX0  ||
    return OMNI_SCAN_ERR_WX_HALT;                                                                                    // | || [B.1.2] TB_HLT0 ||
  }                                                                                                                  // | || [B.1.2] TB_EW0  ||
  if (!omni_validate_ascii_span(buf, len)) {                                                                         // | || [B.1.2] TB_ASC  ||
    return OMNI_SCAN_ERR_BOUNDS;                                                                                     // | || [B.1.2] TB_EB2  ||
  }                                                                                                                  // | || [B.1.2] TB_E2   ||
  omni_data_identity_zero(&staged);                                                                                  // | || [B.1.2] TB_ZERO ||
  staged.origin = omni_origin_tablet((uint8_t)OMNI_ZONE_TABLET_INNER,                                                // | || [B.1.2] TB_ORG1 ||
      allow_room11 ? fbk_b : pri_b, allow_room11 ? fbk_maj : pri_maj,                                                // | || [B.1.2] TB_ORG2 ||
      allow_room11 ? fbk_min : pri_min, 0U);                                                                         // | || [B.1.2] TB_ORG3 ||
  while (omni_next_line(buf, len, &cursor, &raw)) {                                                                  // | || [B.1.2] TB_LOOP ||
    omni_slice_t inner;                                                                                              // | || [B.1.2] TB_INN  ||
    omni_slice_t gutter;                                                                                             // | || [B.1.2] TB_GUT  ||
    bool is_body = false;                                                                                            // | || [B.1.2] TB_ISBD ||
    enum omnicode_scan_status st;                                                                                    // | || [B.1.2] TB_ST   ||
    uint8_t nb = 0U;                                                                                                 // | || [B.1.2] TB_NB   ||
    uint8_t nmaj = 0U;                                                                                               // | || [B.1.2] TB_NMAJ ||
    uint8_t nmin = 0U;                                                                                               // | || [B.1.2] TB_NMIN ||
    bool in_r21 = false;                                                                                             // | || [B.1.2] TB_IR21 ||
    bool in_r11 = false;                                                                                             // | || [B.1.2] TB_IR11 ||
    line_no += 1U;                                                                                                   // | || [B.1.2] TB_LINC ||
    if ((raw.len == 0U) && (cursor > len)) { break; }                                                                // | || [B.1.2] TB_EOF  ||
    st = omni_validate_tablet_row(raw, line_no, &inner, &gutter, &is_body);                                          // | || [B.1.2] TB_VROW ||
    if (st != OMNI_SCAN_OK) { return omni_identity_abort_staged_(&staged, st); }                                     // | || [B.1.2] TB_EST1 ||
    if (!is_body) { continue; }                                                                                      // | || [B.1.2] TB_CT1  ||
    if (!omni_validate_tablet_room_row(inner)) {                                                                     // | || [B.1.2] TB_EB3  ||
      return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_BOUNDS);                                             // | || [B.1.2] TB_EB3B ||
    }                                                                                                                // | || [B.1.2] TB_EB3C ||
    if (omni_parse_block_marker(inner, &nb)) {                                                                       // | || [B.1.2] TB_PBLK ||
      block = nb;                                                                                                    // | || [B.1.2] TB_SETB ||
      rmaj = 0U;                                                                                                     // | || [B.1.2] TB_RM0  ||
      rmin = 0U;                                                                                                     // | || [B.1.2] TB_RN0  ||
      continue;                                                                                                      // | || [B.1.2] TB_CT2  ||
    }                                                                                                                // | || [B.1.2] TB_E6   ||
    if (omni_parse_room_marker(inner, &nmaj, &nmin)) {                                                               // | || [B.1.2] TB_PRM  ||
      if (!omni_room_matches_block(block, nmaj)) {                                                                   // | || [B.1.2] TB_MRM  ||
        return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_BOUNDS);                                           // | || [B.1.2] TB_MRM2 ||
      }                                                                                                              // | || [B.1.2] TB_MRM3 ||
      rmaj = nmaj;                                                                                                   // | || [B.1.2] TB_SMJ  ||
      rmin = nmin;                                                                                                   // | || [B.1.2] TB_SMN  ||
      if ((block == pri_b) && (rmaj == pri_maj) && (rmin == pri_min) && !seen_r21) {                                 // | || [B.1.2] TB_R21C ||
        seen_r21 = true;                                                                                             // | || [B.1.2] TB_SR21 ||
        omni_data_identity_zero(&staged);                                                                            // | || [B.1.2] TB_RST  ||
        staged.origin = omni_origin_tablet(                                                                          // | || [B.1.2] TB_RO1  ||
            (uint8_t)OMNI_ZONE_TABLET_INNER, pri_b, pri_maj, pri_min, line_no);                                      // | || [B.1.2] TB_RO2  ||
      }                                                                                                              // | || [B.1.2] TB_E8   ||
      continue;                                                                                                      // | || [B.1.2] TB_CT3  ||
    }                                                                                                                // | || [B.1.2] TB_E9   ||
    in_r21 = (block == pri_b) && (rmaj == pri_maj) && (rmin == pri_min);                                             // | || [B.1.2] TB_D21  ||
    in_r11 = allow_room11 && !seen_r21 && (block == fbk_b)                                                           // | || [B.1.2] TB_D11A ||
        && (rmaj == fbk_maj) && (rmin == fbk_min);                                                                   // | || [B.1.2] TB_D11B ||
    if (in_r21 || in_r11) {                                                                                          // | || [B.1.2] TB_DAT  ||
      const omni_slice_t trimmed = omni_slice_trim(inner);                                                           // | || [B.1.2] TB_TRM  ||
      if ((trimmed.len >= (size_t)OMNI_SCAN_VAULT_MIN_ENCLOSED_LEN)                                                  // | || [B.1.2] TB_PIP1 ||
          && (trimmed.ptr[0] == OMNI_SCAN_VAULT_OUTER_WALL_CH)                                                       // | || [B.1.2] TB_PIP2 ||
          && (trimmed.ptr[trimmed.len - 1U] == OMNI_SCAN_VAULT_OUTER_WALL_CH)) {                                     // | || [B.1.2] TB_PIP3 ||
        omni_slice_t rest = omni_slice_sub(trimmed, 1U, trimmed.len - 1U);                                           // | || [B.1.2] TB_REST ||
        omni_slice_t seg;                                                                                            // | || [B.1.2] TB_SEG  ||
        omni_slice_t next;                                                                                           // | || [B.1.2] TB_NEXT ||
        while (omni_split_once_char(rest, OMNI_SCAN_VAULT_OUTER_WALL_CH, &seg, &next)) {                             // | || [B.1.2] TB_SLP  ||
          st = omni_apply_tablet_schema_pair(seg, line_no, &staged);                                                 // | || [B.1.2] TB_AP1  ||
          if (st != OMNI_SCAN_OK) { return omni_identity_abort_staged_(&staged, st); }                               // | || [B.1.2] TB_AE1  ||
          rest = next;                                                                                               // | || [B.1.2] TB_ADV  ||
        }                                                                                                            // | || [B.1.2] TB_ESLP ||
        st = omni_apply_tablet_schema_pair(rest, line_no, &staged);                                                  // | || [B.1.2] TB_AP2  ||
        if (st != OMNI_SCAN_OK) { return omni_identity_abort_staged_(&staged, st); }                                 // | || [B.1.2] TB_AE2  ||
      }                                                                                                              // | || [B.1.2] TB_E12  ||
      if (in_r11) {                                                                                                  // | || [B.1.2] TB_GUT1 ||
        st = omni_apply_tablet_schema_pair(omni_slice_trim(gutter), line_no, &staged);                               // | || [B.1.2] TB_GUT2 ||
        if (st != OMNI_SCAN_OK) { return omni_identity_abort_staged_(&staged, st); }                                 // | || [B.1.2] TB_GUT3 ||
      }                                                                                                              // | || [B.1.2] TB_E14  ||
    }                                                                                                                // | || [B.1.2] TB_E15  ||
  }                                                                                                                  // | || [B.1.2] TB_ELP  ||
  if (require_complete && !omni_data_identity_is_complete(&staged)) {                                                // | || [B.1.2] TB_REQ  ||
    return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_PARITY);                                               // | || [B.1.2] TB_EP1  ||
  }                                                                                                                  // | || [B.1.2] TB_E16  ||
  if (!require_complete && (omni_data_identity_count_present_(&staged) == 0U)) {                                     // | || [B.1.2] TB_ANY  ||
    return omni_identity_abort_staged_(&staged, OMNI_SCAN_ERR_PARITY);                                               // | || [B.1.2] TB_EP2  ||
  }                                                                                                                  // | || [B.1.2] TB_E17  ||
  *out = staged;                                                                                                     // | || [B.1.2] TB_CMT  ||
  return OMNI_SCAN_OK;                                                                                             // ==| || [B.1.2] TB_RET  ||
}                                                                                                                    // | || [B.1.2] END_TBC ||
/** @brief Validate Option A .tablet and extract [schema] identity (ROOM 2.1/1.1). */                                // | || [B.1.2] DOC_TAB ||
OMNI_NODISCARD static inline enum omnicode_scan_status omni_parse_schema_identity_tablet(                            // | || [B.1.2] FN_TAB1 ||
    const char *buf, size_t len, omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                      // | || [B.1.2] FN_TAB2 ||
  return omni_parse_schema_identity_tablet_with_cfg_(buf, len,                                                       // | || [B.1.2] TAB_DL1 ||
      (OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE != 0), (OMNI_SCAN_IDENTITY_ALLOW_ROOM11 != 0), out);                    // ==| || [B.1.2] TAB_DL2 ||
}                                                                                                                    // | || [B.1.2] END_TAB ||
/** @brief Extract @key value tag from comment-framed (// ||, # ||, #!omni, ;, --) 5-Block line. */                  // | || [B.1.2] DOC_CT  ||
OMNI_NODISCARD static inline bool omni_identity_scan_comment_tag(                                                    // | || [B.1.2] FN_CT1  ||
    omni_slice_t raw_line, omni_slice_t *out_key, omni_slice_t *out_val) OMNI_NOEXCEPT {                             // | || [B.1.2] FN_CT2  ||
  const size_t p2 = (size_t)OMNI_SCAN_IDENTITY_DBL_PFX_LEN;                                                          // | || [B.1.2] CT_P2   ||
  omni_slice_t s;                                                                                                    // | || [B.1.2] CT_S    ||
  omni_slice_t key;                                                                                                  // | || [B.1.2] CT_KEY  ||
  omni_slice_t val;                                                                                                  // | || [B.1.2] CT_VAL  ||
  size_t i = 0U;                                                                                                     // | || [B.1.2] CT_I    ||
  if ((raw_line.ptr == OMNI_NULL) || (out_key == OMNI_NULL) || (out_val == OMNI_NULL)) {                             // | || [B.1.2] CT_NUL  ||
    return false;                                                                                                    // | || [B.1.2] CT_F1   ||
  }                                                                                                                  // | || [B.1.2] CT_E1   ||
  s = raw_line;                                                                                                      // | || [B.1.2] CT_LD   ||
  if ((s.len == (size_t)OMNI_TABLET_VAULT_COLS)                                                                      // | || [B.1.2] CT_G1   ||
      && (s.ptr[OMNI_TABLET_PILLAR_IDX] == OMNI_SCAN_VAULT_OUTER_WALL_CH)) {                                         // | || [B.1.2] CT_G2   ||
    s = omni_slice_sub(s, 0U, (size_t)OMNI_TABLET_PILLAR_IDX);                                                       // | || [B.1.2] CT_GUT  ||
  }                                                                                                                  // | || [B.1.2] CT_EG   ||
  s = omni_slice_trim(s);                                                                                            // | || [B.1.2] CT_TR1  ||
  if (OMNI_SLICE_STARTS_WITH_LIT(s, "#!omni")) {                                                                     // | || [B.1.2] CT_OMN  ||
    s = omni_slice_sub(s, (size_t)OMNI_SCAN_IDENTITY_OMNI_SHB_LEN, s.len);                                           // | || [B.1.2] CT_SKO  ||
  } else if (OMNI_SLICE_STARTS_WITH_LIT(s, "#!")) {                                                                  // | || [B.1.2] CT_SHB  ||
    return false;                                                                                                    // | || [B.1.2] CT_FSH  ||
  } else if (OMNI_SLICE_STARTS_WITH_LIT(s, "//") || OMNI_SLICE_STARTS_WITH_LIT(s, "--")) {                           // | || [B.1.2] CT_C2   ||
    s = omni_slice_sub(s, p2, s.len);                                                                                // | || [B.1.2] CT_SK2  ||
  } else if (!omni_slice_is_empty(s)                                                                                 // | || [B.1.2] CT_C1A  ||
      && ((s.ptr[0] == OMNI_SCAN_VAULT_COMMENT_CH) || (s.ptr[0] == OMNI_SCAN_IDENTITY_SEMI_CH))) {                   // | || [B.1.2] CT_C1B  ||
    s = omni_slice_sub(s, 1U, s.len);                                                                                // | || [B.1.2] CT_SK1  ||
  }                                                                                                                  // | || [B.1.2] CT_EC   ||
  s = omni_slice_trim(s);                                                                                            // | || [B.1.2] CT_TR2  ||
  if (OMNI_SLICE_STARTS_WITH_LIT(s, "||")) { s = omni_slice_trim(omni_slice_sub(s, p2, s.len)); }                    // | || [B.1.2] CT_WL1  ||
  if (!omni_slice_is_empty(s)                                                                                        // | || [B.1.2] CT_WL2A ||
      && ((s.ptr[0] == OMNI_SCAN_VAULT_OUTER_WALL_CH) || (s.ptr[0] == OMNI_SCAN_VAULT_COLON_CH))) {                  // | || [B.1.2] CT_WL2B ||
    s = omni_slice_trim(omni_slice_sub(s, 1U, s.len));                                                               // | || [B.1.2] CT_WL2S ||
  }                                                                                                                  // | || [B.1.2] CT_EWL2 ||
  if (!omni_slice_is_empty(s)                                                                                        // | || [B.1.2] CT_WR1A ||
      && ((s.ptr[s.len - 1U] == OMNI_SCAN_VAULT_OUTER_WALL_CH)                                                       // | || [B.1.2] CT_WR1B ||
          || (s.ptr[s.len - 1U] == OMNI_SCAN_VAULT_COLON_CH))) {                                                     // | || [B.1.2] CT_WR1C ||
    s = omni_slice_trim(omni_slice_sub(s, 0U, s.len - 1U));                                                          // | || [B.1.2] CT_WR1S ||
  }                                                                                                                  // | || [B.1.2] CT_EWR1 ||
  if ((s.len <= 1U) || (s.ptr[0] != OMNI_SCAN_IDENTITY_AT_CH)) { return false; }                                     // | || [B.1.2] CT_AT   ||
  s = omni_slice_sub(s, 1U, s.len);                                                                                  // | || [B.1.2] CT_SKAT ||
  while ((i < s.len) && !omni_is_space(s.ptr[i])) { i += 1U; }                                                       // | || [B.1.2] CT_KLP  ||
  if ((i == 0U) || (i >= s.len)) { return false; }                                                                   // | || [B.1.2] CT_KCK  ||
  key = omni_slice_sub(s, 0U, i);                                                                                    // | || [B.1.2] CT_KSET ||
  val = omni_slice_trim(omni_slice_sub(s, i, s.len));                                                                // | || [B.1.2] CT_VSET ||
  if (omni_slice_is_empty(val)) { return false; }                                                                    // | || [B.1.2] CT_VEMP ||
  *out_key = key;                                                                                                    // | || [B.1.2] CT_WK   ||
  *out_val = val;                                                                                                    // | || [B.1.2] CT_WV   ||
  return true;                                                                                                     // ==| || [B.1.2] CT_OK   ||
}                                                                                                                    // | || [B.1.2] END_CT  ||
/** @brief Scan 7-bit ASCII 5-Block text for an ALGO-02 OMNI-SEAL-V2: token atomically. */                           // | || [B.1.2] DOC_V2  ||
OMNI_NODISCARD static inline bool omni_identity_scan_v2_seal(                                                        // | || [B.1.2] FN_V21  ||
    const char *buf, size_t len, omni_slice_t *out_seal) OMNI_NOEXCEPT {                                             // | || [B.1.2] FN_V22  ||
  size_t cursor = 0U;                                                                                                // | || [B.1.2] V2_CUR  ||
  omni_slice_t raw;                                                                                                  // | || [B.1.2] V2_RAW  ||
  if ((buf == OMNI_NULL) || (out_seal == OMNI_NULL) || !omni_validate_ascii_span(buf, len)) {                        // | || [B.1.2] V2_NUL  ||
    return false;                                                                                                    // | || [B.1.2] V2_F1   ||
  }                                                                                                                  // | || [B.1.2] V2_E1   ||
  if (omni_span_has_shebang(buf, len)                                                                                // | || [B.1.2] V2_WX1  ||
      && !OMNI_SLICE_STARTS_WITH_LIT(omni_slice_from_parts(buf, len), "#!omni")) {                                   // | || [B.1.2] V2_WX2  ||
    return false;                                                                                                    // | || [B.1.2] V2_F2   ||
  }                                                                                                                  // | || [B.1.2] V2_E2   ||
  while (omni_next_line(buf, len, &cursor, &raw)) {                                                                  // | || [B.1.2] V2_LP   ||
    omni_slice_t k;                                                                                                  // | || [B.1.2] V2_K    ||
    omni_slice_t v;                                                                                                  // | || [B.1.2] V2_V    ||
    omni_slice_t tok;                                                                                                // | || [B.1.2] V2_TOK  ||
    if (omni_identity_scan_comment_tag(raw, &k, &v) && OMNI_SLICE_EQ_LIT(k, "scripture_seal")) {                     // | || [B.1.2] V2_TAG  ||
      tok = omni_leading_token(v);                                                                                   // | || [B.1.2] V2_LTK  ||
      if (OMNI_SLICE_STARTS_WITH_LIT(tok, "OMNI-SEAL-V2:")                                                           // | || [B.1.2] V2_CK1  ||
          && (tok.len > (size_t)OMNI_SCAN_IDENTITY_V2_PFX_LEN)) {                                                    // | || [B.1.2] V2_CK2  ||
        *out_seal = tok;                                                                                             // | || [B.1.2] V2_WR1  ||
        return true;                                                                                                 // | || [B.1.2] V2_OK1  ||
      }                                                                                                              // | || [B.1.2] V2_ECK  ||
    }                                                                                                                // | || [B.1.2] V2_ETAG ||
    {                                                                                                                // | || [B.1.2] V2_FB1  ||
      const int pos = omni_slice_find_str(raw, "OMNI-SEAL-V2:");                                                     // | || [B.1.2] V2_POS  ||
      if (pos >= 0) {                                                                                                // | || [B.1.2] V2_FND  ||
        tok = omni_leading_token(omni_slice_sub(raw, (size_t)pos, raw.len));                                         // | || [B.1.2] V2_FTK  ||
        if (tok.len > (size_t)OMNI_SCAN_IDENTITY_V2_PFX_LEN) {                                                       // | || [B.1.2] V2_FLN  ||
          *out_seal = tok;                                                                                           // | || [B.1.2] V2_WR2  ||
          return true;                                                                                               // | || [B.1.2] V2_OK2  ||
        }                                                                                                            // | || [B.1.2] V2_EFL  ||
      }                                                                                                              // | || [B.1.2] V2_EFN  ||
    }                                                                                                                // | || [B.1.2] V2_EFB  ||
  }                                                                                                                  // | || [B.1.2] V2_ELP  ||
  return false;                                                                                                    // ==| || [B.1.2] V2_NO   ||
}                                                                                                                    // | || [B.1.2] END_V2  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Twin-Rail 8B Policy Builders, Validator & Atomic Resolver | Z=0 POLICY ]--------------------+ || [B.2] POLICY    ||
// || | DOC: WHAT - Builds 8B policy cards, validates WX_LOCK/void/corridors (B.2.1) & resolves OMNI_RESTRICT (B.2.2).  | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces 22/22 validate_cfg(NULL) -> -1:ROLLBACK parity & atomic non-mutation on every error path.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - B.2.1 traps void/0-rev/WX unlock (-2) & stale/bad booleans (-1); B.2.2 writes sinks strictly on OK. | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Policy Card Builders, Monotone T4 Meet & Stack-Only 8B Validator ]--------------------------------- | || [B.2.1] POL_BLD ||
/** @brief Return the compiled active Leaf 3 Scan Identity 8B policy card. */                                        // | || [B.2.1] DOC_DCF ||
OMNI_NODISCARD static inline omnicode_scan_identity_cfg_t                                                            // | || [B.2.1] RET_DCF ||
omni_scan_identity_default_cfg(void) OMNI_NOEXCEPT {                                                                 // | || [B.2.1] FN_DCF  ||
  const omnicode_scan_identity_cfg_t cfg = OMNI_SCAN_IDENTITY_DEFAULT_CFG;                                           // | || [B.2.1] DCF_VAR ||
  return cfg;                                                                                                      // ==| || [B.2.1] DCF_RET ||
}                                                                                                                    // | || [B.2.1] END_DCF ||
/** @brief Return the pure baseline survival fallback Leaf 3 Scan Identity 8B policy card. */                        // | || [B.2.1] DOC_FCF ||
OMNI_NODISCARD static inline omnicode_scan_identity_cfg_t                                                            // | || [B.2.1] RET_FCF ||
omni_scan_identity_fallback_cfg(void) OMNI_NOEXCEPT {                                                                // | || [B.2.1] FN_FCF  ||
  const omnicode_scan_identity_cfg_t cfg = OMNI_SCAN_IDENTITY_FALLBACK_CFG;                                          // | || [B.2.1] FCF_VAR ||
  return cfg;                                                                                                      // ==| || [B.2.1] FCF_RET ||
}                                                                                                                    // | || [B.2.1] END_FCF ||
/** @brief Quad-state T4 lattice meet returning the stricter of two -SI identity statuses. */                        // | || [B.2.1] DOC_MT  ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status omni_scan_identity_t4_meet(                          // | || [B.2.1] FN_MT1  ||
    enum omnicode_scan_identity_status a, enum omnicode_scan_identity_status b) OMNI_NOEXCEPT {                      // | || [B.2.1] FN_MT2  ||
  if (((int)a <= (int)OMNI_SCAN_IDENTITY_HALT) || ((int)b <= (int)OMNI_SCAN_IDENTITY_HALT)) {                        // | || [B.2.1] MT_HLT  ||
    return OMNI_SCAN_IDENTITY_HALT;                                                                                  // | || [B.2.1] MT_RH   ||
  }                                                                                                                  // | || [B.2.1] MT_EH   ||
  if (((int)a == (int)OMNI_SCAN_IDENTITY_ROLLBACK)                                                                   // | || [B.2.1] MT_RBK1 ||
      || ((int)b == (int)OMNI_SCAN_IDENTITY_ROLLBACK)) {                                                             // | || [B.2.1] MT_RBK2 ||
    return OMNI_SCAN_IDENTITY_ROLLBACK;                                                                              // | || [B.2.1] MT_RR   ||
  }                                                                                                                  // | || [B.2.1] MT_ER   ||
  if (((int)a == (int)OMNI_SCAN_IDENTITY_AWAIT) || ((int)b == (int)OMNI_SCAN_IDENTITY_AWAIT)) {                      // | || [B.2.1] MT_AWT  ||
    return OMNI_SCAN_IDENTITY_AWAIT;                                                                                 // | || [B.2.1] MT_RA   ||
  }                                                                                                                  // | || [B.2.1] MT_EA   ||
  return OMNI_SCAN_IDENTITY_PROCEED;                                                                               // ==| || [B.2.1] MT_RET  ||
}                                                                                                                    // | || [B.2.1] END_MT  ||
/** @brief Validate an 8B Leaf 3 policy card (+1 nominal, 0 narrow/partial, -1 RBK, -2 HALT). */                     // | || [B.2.1] DOC_VCF ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [B.2.1] RET_VCF ||
omni_scan_identity_validate_cfg(const omnicode_scan_identity_cfg_t *cfg) OMNI_NOEXCEPT {                             // | || [B.2.1] FN_VCF  ||
  const uint8_t void8 = (uint8_t)OMNI_SCAN_IDENTITY_VOID_U8;                                                         // | || [B.2.1] VOID8   ||
  bool healthy;                                                                                                      // | || [B.2.1] VAR_HL  ||
  bool corridor_ok;                                                                                                  // | || [B.2.1] VAR_CR  ||
  bool nominal;                                                                                                      // | || [B.2.1] VAR_NM  ||
  OMNI_THROW_IF(cfg == OMNI_NULL, OMNI_SCAN_IDENTITY_ROLLBACK);                                                      // | || [B.2.1] VCF_NUL ||
  healthy = (cfg->version_tag != 0U)                                                                                 // | || [B.2.1] VCF_VD0 ||
      && (cfg->version_tag != OMNI_SCAN_VOID_REV32)                                                                  // | || [B.2.1] VCF_VD1 ||
      && (cfg->mode_mask != void8)                                                                                   // | || [B.2.1] VCF_VD2 ||
      && ((cfg->mode_mask & (uint8_t)OMNI_SCAN_IDENTITY_MODE_WX_LOCK) != 0U)                                         // | || [B.2.1] VCF_WX0 ||
      && (cfg->require_complete != void8)                                                                            // | || [B.2.1] VCF_VD3 ||
      && (cfg->allow_room11 != void8)                                                                                // | || [B.2.1] VCF_VD4 ||
      && (cfg->schema_fields_pin != void8);                                                                          // | || [B.2.1] VCF_VD5 ||
  OMNI_TRIPWIRE_GATE(healthy, OMNI_SCAN_IDENTITY_HALT);                                                              // | || [B.2.1] VCF_HL2 ||
  corridor_ok = (cfg->version_tag == (uint32_t)OMNI_SCAN_IDENTITY_INTERFACE_REV)                                     // | || [B.2.1] VCF_RV  ||
      && omni_scan_identity_mode_mask_valid(cfg->mode_mask)                                                          // | || [B.2.1] VCF_MD  ||
      && (cfg->require_complete <= 1U)                                                                               // | || [B.2.1] VCF_RQ  ||
      && (cfg->allow_room11 <= 1U)                                                                                   // | || [B.2.1] VCF_R11 ||
      && (cfg->schema_fields_pin == (uint8_t)OMNI_SCAN_IDENTITY_CORE_FIELDS);                                        // | || [B.2.1] VCF_FL  ||
  OMNI_THROW_IF(!corridor_ok, OMNI_SCAN_IDENTITY_ROLLBACK);                                                          // | || [B.2.1] VCF_RB  ||
  nominal = (cfg->mode_mask == (uint8_t)OMNI_SCAN_IDENTITY_MODE_ALL)                                                 // | || [B.2.1] VCF_NM1 ||
      && (cfg->require_complete != 0U)                                                                               // | || [B.2.1] VCF_NM2 ||
      && (cfg->allow_room11 != 0U);                                                                                  // | || [B.2.1] VCF_NM3 ||
  OMNI_CLEAR_IF(nominal, OMNI_SCAN_IDENTITY_PROCEED);                                                                // | || [B.2.1] VCF_OK  ||
  return OMNI_SCAN_IDENTITY_AWAIT;                                                                                 // ==| || [B.2.1] VCF_AW  ||
}                                                                                                                    // | || [B.2.1] END_VCF ||
// || | ---[ B.2.2: Atomic Non-Mutating Policy Card Resolver (OMNI_RESTRICT Output Sinks) ]---------------------------  | || [B.2.2] RESOLVE ||
/** @brief Return true when src falls inside valid 2-bit provenance range (0..3). */                                 // | || [B.2.2] DOC_SV  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RET_SV  ||
omni_scan_identity_source_is_valid(omnicode_scan_identity_source_t src) OMNI_NOEXCEPT {                              // | || [B.2.2] FN_SV   ||
  return ((unsigned int)src <= (unsigned int)OMNI_SCAN_IDENTITY_SRC_CONFIG_DATA);                                  // ==| || [B.2.2] SV_RET  ||
}                                                                                                                    // | || [B.2.2] END_SV  ||
/** @brief Return true when src represents pure in-file survival fallback provenance (0). */                         // | || [B.2.2] DOC_SF  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RET_SF  ||
omni_scan_identity_source_is_fallback(omnicode_scan_identity_source_t src) OMNI_NOEXCEPT {                           // | || [B.2.2] FN_SF   ||
  return (src == OMNI_SCAN_IDENTITY_SRC_FALLBACK);                                                                 // ==| || [B.2.2] SF_RET  ||
}                                                                                                                    // | || [B.2.2] END_SF  ||
/** @brief Return true when src carries the config-layer provenance bit (bit 0: 1 or 3). */                          // | || [B.2.2] DOC_SC  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RET_SC  ||
omni_scan_identity_source_has_config(omnicode_scan_identity_source_t src) OMNI_NOEXCEPT {                            // | || [B.2.2] FN_SC   ||
  return omni_scan_identity_source_is_valid(src)                                                                     // | || [B.2.2] SC_VLD  ||
      && (((unsigned int)src & (unsigned int)OMNI_SCAN_IDENTITY_SRC_CONFIG) != 0U);                                // ==| || [B.2.2] SC_RET  ||
}                                                                                                                    // | || [B.2.2] END_SC  ||
/** @brief Return true when src carries the data-layer provenance bit (bit 1: 2 or 3). */                            // | || [B.2.2] DOC_SD  ||
OMNI_NODISCARD static inline bool                                                                                    // | || [B.2.2] RET_SD  ||
omni_scan_identity_source_has_data(omnicode_scan_identity_source_t src) OMNI_NOEXCEPT {                              // | || [B.2.2] FN_SD   ||
  return omni_scan_identity_source_is_valid(src)                                                                     // | || [B.2.2] SD_VLD  ||
      && (((unsigned int)src & (unsigned int)OMNI_SCAN_IDENTITY_SRC_DATA) != 0U);                                  // ==| || [B.2.2] SD_RET  ||
}                                                                                                                    // | || [B.2.2] END_SD  ||
/** @brief Resolve Leaf 3 policy card with explicit 2-bit provenance mask (0..3) atomically. */                      // | || [B.2.2] DOC_RF  ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [B.2.2] RET_RF  ||
omni_scan_identity_resolve_cfg_from(                                                                                 // | || [B.2.2] FN_RF1  ||
    const omnicode_scan_identity_cfg_t *OMNI_RESTRICT cfg,                                                           // | || [B.2.2] FN_RF2  ||
    omnicode_scan_identity_source_t caller_src,                                                                      // | || [B.2.2] FN_RFS  ||
    omnicode_scan_identity_cfg_t *OMNI_RESTRICT out_cfg,                                                             // | || [B.2.2] FN_RF3  ||
    omnicode_scan_identity_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                          // | || [B.2.2] FN_RF4  ||
  omnicode_scan_identity_cfg_t chosen = OMNI_SCAN_IDENTITY_DEFAULT_CFG;                                              // | || [B.2.2] RCF_CH  ||
  omnicode_scan_identity_source_t src = OMNI_SCAN_IDENTITY_SRC_FALLBACK;                                             // | || [B.2.2] RCF_SR  ||
  enum omnicode_scan_identity_status st;                                                                             // | || [B.2.2] RCF_ST  ||
  if (cfg == OMNI_NULL) {                                                                                            // | || [B.2.2] RCF_NL  ||
    src = (OMNI_SCAN_IDENTITY_CFG_INJECTED != 0)                                                                     // | || [B.2.2] RCF_INJ ||
        ? OMNI_SCAN_IDENTITY_SRC_CONFIG : OMNI_SCAN_IDENTITY_SRC_FALLBACK;                                           // | || [B.2.2] RCF_FLB ||
    st = omni_scan_identity_t4_meet(                                                                                 // | || [B.2.2] RCF_AW1 ||
        omni_scan_identity_validate_cfg(&chosen), OMNI_SCAN_IDENTITY_AWAIT);                                         // | || [B.2.2] RCF_AW2 ||
  } else {                                                                                                           // | || [B.2.2] RCF_EX  ||
    chosen = *cfg;                                                                                                   // | || [B.2.2] RCF_CP  ||
    st = omni_scan_identity_validate_cfg(&chosen);                                                                   // | || [B.2.2] RCF_VL  ||
  }                                                                                                                  // | || [B.2.2] RCF_E1  ||
  if ((out_cfg == OMNI_NULL) || !omni_scan_identity_source_is_valid(caller_src)) {                                   // | || [B.2.2] RCF_ONL ||
    return omni_scan_identity_t4_meet(st, OMNI_SCAN_IDENTITY_ROLLBACK);                                              // | || [B.2.2] RCF_ORB ||
  }                                                                                                                  // | || [B.2.2] RCF_E2  ||
  if (st < OMNI_SCAN_IDENTITY_AWAIT) {                                                                               // | || [B.2.2] RCF_BAD ||
    return st;                                                                                                       // | || [B.2.2] RCF_BRT ||
  }                                                                                                                  // | || [B.2.2] RCF_E3  ||
  if (cfg != OMNI_NULL) {                                                                                            // | || [B.2.2] RCF_DT0 ||
    if (caller_src == OMNI_SCAN_IDENTITY_SRC_FALLBACK) {                                                             // | || [B.2.2] RCF_DT1 ||
      src = OMNI_SCAN_IDENTITY_SRC_DATA;                                                                             // | || [B.2.2] RCF_DT2 ||
    } else {                                                                                                         // | || [B.2.2] RCF_DT3 ||
      src = caller_src;                                                                                              // | || [B.2.2] RCF_DT4 ||
    }                                                                                                                // | || [B.2.2] RCF_DT5 ||
  }                                                                                                                  // | || [B.2.2] RCF_DT6 ||
  if ((cfg != OMNI_NULL) && omni_scan_identity_source_has_config(src)) {                                             // | || [B.2.2] RCF_CF1 ||
    st = omni_scan_identity_t4_meet(st, OMNI_SCAN_IDENTITY_AWAIT);                                                   // | || [B.2.2] RCF_CF2 ||
  }                                                                                                                  // | || [B.2.2] RCF_CFE ||
  *out_cfg = chosen;                                                                                                 // | || [B.2.2] RCF_WC  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [B.2.2] RCF_WS  ||
  return st;                                                                                                       // ==| || [B.2.2] RCF_OK  ||
}                                                                                                                    // | || [B.2.2] END_RF  ||
/** @brief Atomically resolve caller or default Leaf 3 policy card without mutating sinks on err. */                 // | || [B.2.2] DOC_RCF ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status omni_scan_identity_resolve_cfg(                      // | || [B.2.2] FN_RCF1 ||
    const omnicode_scan_identity_cfg_t *OMNI_RESTRICT cfg,                                                           // | || [B.2.2] FN_RCF2 ||
    omnicode_scan_identity_cfg_t *OMNI_RESTRICT out_cfg,                                                             // | || [B.2.2] FN_RCF3 ||
    omnicode_scan_identity_source_t *OMNI_RESTRICT out_src) OMNI_NOEXCEPT {                                          // | || [B.2.2] FN_RCF4 ||
  return omni_scan_identity_resolve_cfg_from(                                                                        // | || [B.2.2] RCF_DL1 ||
      cfg, OMNI_SCAN_IDENTITY_SRC_DATA, out_cfg, out_src);                                                         // ==| || [B.2.2] RCF_DL2 ||
}                                                                                                                    // | || [B.2.2] END_RCF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Policy-Aware TOML, Tablet & Atomic Twin-Witness Evaluators | Z=0 EVALUATORS ]-----------------+ || [B.3] EVALS     ||
// || | DOC: WHAT - Exposes protocol_status (B.3.1) and policy-aware eval_{toml,tablet,pair} T4 evaluators (B.3.2).     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets Floor 5 readers verify TOML <-> .tablet schema identity parity atomically under policy valves. | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Validates policy card first, respects lane bits & commits caller outputs ONLY when twin checks pass.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Protocol Selector & Single-Register TOML / Tablet Policy Evaluators ]------------------------------ | || [B.3.1] EVAL_1  ||
/** @brief Evaluate quad-state T4 scan identity status (+1/0/-1/-2) over optional policy cfg. */                     // | || [B.3.1] DOC_PRO ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [B.3.1] RET_PRO ||
omni_scan_identity_protocol_status(const omnicode_scan_identity_cfg_t *probe_cfg) OMNI_NOEXCEPT {                    // | || [B.3.1] FN_PRO  ||
  omnicode_scan_identity_cfg_t resolved;                                                                             // | || [B.3.1] CFG_LOC ||
  omnicode_scan_identity_source_t src;                                                                               // | || [B.3.1] SRC_LOC ||
  return omni_scan_identity_resolve_cfg(probe_cfg, &resolved, &src);                                               // ==| || [B.3.1] COMPOSE ||
}                                                                                                                    // | || [B.3.1] END_PRO ||
/** @brief Policy-aware TOML [schema] extractor returning quad-state T4 (+1/0/-1/-2) atomically. */                  // | || [B.3.1] DOC_ETM ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status omni_scan_identity_eval_toml(                        // | || [B.3.1] FN_ETM1 ||
    const omnicode_scan_identity_cfg_t *cfg, const char *buf, size_t len,                                            // | || [B.3.1] FN_ETM2 ||
    omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] FN_ETM3 ||
  omnicode_scan_identity_cfg_t resolved;                                                                             // | || [B.3.1] ETM_RES ||
  enum omnicode_scan_identity_status cst;                                                                            // | || [B.3.1] ETM_CST ||
  enum omnicode_scan_status pst;                                                                                     // | || [B.3.1] ETM_PST ||
  if ((buf != OMNI_NULL) && omni_span_has_shebang(buf, len)) { return OMNI_SCAN_IDENTITY_HALT; }                     // | || [B.3.1] ETM_WX0 ||
  cst = omni_scan_identity_resolve_cfg(                                                                              // | || [B.3.1] ETM_RC1 ||
      cfg, &resolved, (omnicode_scan_identity_source_t *)OMNI_NULL);                                                 // | || [B.3.1] ETM_RCF ||
  if (cst < OMNI_SCAN_IDENTITY_AWAIT) { return cst; }                                                                // | || [B.3.1] ETM_CB  ||
  if ((resolved.mode_mask & (uint8_t)OMNI_SCAN_IDENTITY_MODE_TOML) == 0U) {                                          // | || [B.3.1] ETM_OFF ||
    return OMNI_SCAN_IDENTITY_AWAIT;                                                                                 // | || [B.3.1] ETM_AW  ||
  }                                                                                                                  // | || [B.3.1] ETM_EOF ||
  pst = omni_parse_schema_identity_toml_with_cfg_(buf, len, (resolved.require_complete != 0U), out);                 // | || [B.3.1] ETM_PRS ||
  if (pst == OMNI_SCAN_ERR_WX_HALT) { return OMNI_SCAN_IDENTITY_HALT; }                                              // | || [B.3.1] ETM_HLT ||
  if (pst != OMNI_SCAN_OK) { return OMNI_SCAN_IDENTITY_ROLLBACK; }                                                   // | || [B.3.1] ETM_RBK ||
  return omni_scan_identity_t4_meet(cst,                                                                             // | || [B.3.1] ETM_MT1 ||
      omni_data_identity_is_complete(out) ? OMNI_SCAN_IDENTITY_PROCEED : OMNI_SCAN_IDENTITY_AWAIT);                // ==| || [B.3.1] ETM_MT2 ||
}                                                                                                                    // | || [B.3.1] END_ETM ||
/** @brief Policy-aware Option A .tablet extractor returning quad-state T4 (+1/0/-1/-2) safely. */                   // | || [B.3.1] DOC_ETB ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status omni_scan_identity_eval_tablet(                      // | || [B.3.1] FN_ETB1 ||
    const omnicode_scan_identity_cfg_t *cfg, const char *buf, size_t len,                                            // | || [B.3.1] FN_ETB2 ||
    omnicode_data_identity_t *out) OMNI_NOEXCEPT {                                                                   // | || [B.3.1] FN_ETB3 ||
  omnicode_scan_identity_cfg_t resolved;                                                                             // | || [B.3.1] ETB_RES ||
  enum omnicode_scan_identity_status cst;                                                                            // | || [B.3.1] ETB_CST ||
  enum omnicode_scan_status pst;                                                                                     // | || [B.3.1] ETB_PST ||
  if ((buf != OMNI_NULL) && omni_span_has_shebang(buf, len)) { return OMNI_SCAN_IDENTITY_HALT; }                     // | || [B.3.1] ETB_WX0 ||
  cst = omni_scan_identity_resolve_cfg(                                                                              // | || [B.3.1] ETB_RC1 ||
      cfg, &resolved, (omnicode_scan_identity_source_t *)OMNI_NULL);                                                 // | || [B.3.1] ETB_RCF ||
  if (cst < OMNI_SCAN_IDENTITY_AWAIT) { return cst; }                                                                // | || [B.3.1] ETB_CB  ||
  if ((resolved.mode_mask & (uint8_t)OMNI_SCAN_IDENTITY_MODE_TABLET) == 0U) {                                        // | || [B.3.1] ETB_OFF ||
    return OMNI_SCAN_IDENTITY_AWAIT;                                                                                 // | || [B.3.1] ETB_AW  ||
  }                                                                                                                  // | || [B.3.1] ETB_EOF ||
  pst = omni_parse_schema_identity_tablet_with_cfg_(                                                                 // | || [B.3.1] ETB_PR1 ||
      buf, len, (resolved.require_complete != 0U), (resolved.allow_room11 != 0U), out);                              // | || [B.3.1] ETB_PR2 ||
  if (pst == OMNI_SCAN_ERR_WX_HALT) { return OMNI_SCAN_IDENTITY_HALT; }                                              // | || [B.3.1] ETB_HLT ||
  if (pst != OMNI_SCAN_OK) { return OMNI_SCAN_IDENTITY_ROLLBACK; }                                                   // | || [B.3.1] ETB_RBK ||
  return omni_scan_identity_t4_meet(cst,                                                                             // | || [B.3.1] ETB_MT1 ||
      omni_data_identity_is_complete(out) ? OMNI_SCAN_IDENTITY_PROCEED : OMNI_SCAN_IDENTITY_AWAIT);                // ==| || [B.3.1] ETB_MT2 ||
}                                                                                                                    // | || [B.3.1] END_ETB ||
// || | ---[ B.3.2: Atomic Twin-Witness TOML <-> Option A .tablet Parity Evaluator ]----------------------------------  | || [B.3.2] EVAL_2  ||
/** @brief Atomically parse and compare TOML & .tablet twins; writes sinks ONLY on exact match. */                   // | || [B.3.2] DOC_EPR ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status omni_scan_identity_eval_pair(                        // | || [B.3.2] FN_EPR1 ||
    const omnicode_scan_identity_cfg_t *cfg,                                                                         // | || [B.3.2] FN_EPR2 ||
    const char *toml_buf, size_t toml_len,                                                                           // | || [B.3.2] FN_EPR3 ||
    const char *tab_buf, size_t tab_len,                                                                             // | || [B.3.2] FN_EPR4 ||
    omnicode_data_identity_t *OMNI_RESTRICT out_toml,                                                                // | || [B.3.2] FN_EPR5 ||
    omnicode_data_identity_t *OMNI_RESTRICT out_tab) OMNI_NOEXCEPT {                                                 // | || [B.3.2] FN_EPR6 ||
  omnicode_scan_identity_cfg_t resolved;                                                                             // | || [B.3.2] EPR_RES ||
  enum omnicode_scan_identity_status cst;                                                                            // | || [B.3.2] EPR_CST ||
  omnicode_data_identity_t st_toml;                                                                                  // | || [B.3.2] EPR_STM ||
  omnicode_data_identity_t st_tab;                                                                                   // | || [B.3.2] EPR_STB ||
  enum omnicode_scan_identity_status st1;                                                                            // | || [B.3.2] EPR_ST1 ||
  enum omnicode_scan_identity_status st2;                                                                            // | || [B.3.2] EPR_ST2 ||
  enum omnicode_scan_identity_status st;                                                                             // | || [B.3.2] EPR_ST  ||
  if (((toml_buf != OMNI_NULL) && omni_span_has_shebang(toml_buf, toml_len))                                         // | || [B.3.2] EPR_W1  ||
      || ((tab_buf != OMNI_NULL) && omni_span_has_shebang(tab_buf, tab_len))) {                                      // | || [B.3.2] EPR_W2  ||
    return OMNI_SCAN_IDENTITY_HALT;                                                                                  // | || [B.3.2] EPR_WXH ||
  }                                                                                                                  // | || [B.3.2] EPR_EWX ||
  cst = omni_scan_identity_resolve_cfg(                                                                              // | || [B.3.2] EPR_RC1 ||
      cfg, &resolved, (omnicode_scan_identity_source_t *)OMNI_NULL);                                                 // | || [B.3.2] EPR_RCF ||
  if (cst < OMNI_SCAN_IDENTITY_AWAIT) { return cst; }                                                                // | || [B.3.2] EPR_CB  ||
  if ((resolved.mode_mask & (uint8_t)OMNI_SCAN_IDENTITY_MODE_COMPARE) == 0U) {                                       // | || [B.3.2] EPR_OFF ||
    return OMNI_SCAN_IDENTITY_AWAIT;                                                                                 // | || [B.3.2] EPR_AW  ||
  }                                                                                                                  // | || [B.3.2] EPR_EOF ||
  omni_data_identity_zero(&st_toml);                                                                                 // | || [B.3.2] EPR_Z1  ||
  omni_data_identity_zero(&st_tab);                                                                                  // | || [B.3.2] EPR_Z2  ||
  st1 = omni_scan_identity_eval_toml(&resolved, toml_buf, toml_len, &st_toml);                                       // | || [B.3.2] EPR_TML ||
  st2 = omni_scan_identity_eval_tablet(&resolved, tab_buf, tab_len, &st_tab);                                        // | || [B.3.2] EPR_TAB ||
  st = omni_scan_identity_t4_meet(cst, omni_scan_identity_t4_meet(st1, st2));                                        // | || [B.3.2] EPR_MT  ||
  if (st < OMNI_SCAN_IDENTITY_AWAIT) {                                                                               // | || [B.3.2] EPR_ER1 ||
    omni_memzero_fixed(&st_toml, sizeof(st_toml));                                                                   // | || [B.3.2] EPR_ER2 ||
    omni_memzero_fixed(&st_tab, sizeof(st_tab));                                                                     // | || [B.3.2] EPR_ER3 ||
    return st;                                                                                                       // | || [B.3.2] EPR_ERR ||
  }                                                                                                                  // | || [B.3.2] EPR_ERE ||
  if (!omni_data_identities_equal(&st_toml, &st_tab)) {                                                              // | || [B.3.2] EPR_EQ  ||
    omni_memzero_fixed(&st_toml, sizeof(st_toml));                                                                   // | || [B.3.2] EPR_DR1 ||
    omni_memzero_fixed(&st_tab, sizeof(st_tab));                                                                     // | || [B.3.2] EPR_DR2 ||
    return OMNI_SCAN_IDENTITY_ROLLBACK;                                                                              // | || [B.3.2] EPR_DRF ||
  }                                                                                                                  // | || [B.3.2] EPR_EEQ ||
  if (out_toml != OMNI_NULL) { *out_toml = st_toml; }                                                                // | || [B.3.2] EPR_W1  ||
  if (out_tab != OMNI_NULL) { *out_tab = st_tab; }                                                                   // | || [B.3.2] EPR_W2  ||
  omni_memzero_fixed(&st_toml, sizeof(st_toml));                                                                     // | || [B.3.2] EPR_SC1 ||
  omni_memzero_fixed(&st_tab, sizeof(st_tab));                                                                       // | || [B.3.2] EPR_SC2 ||
  return st;                                                                                                       // ==| || [B.3.2] EPR_OK  ||
}                                                                                                                    // | || [B.3.2] END_EPR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [!] ASM_END     ||
// ||   + - [ B.4: {Circle} Dual-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [B.4] WHY       ||
// ||   : For Everyday Builders: Reads the schema name card from both TOML and stone tablet sheets, checks that both    : || [B.4] HUMAN     ||
// ||   :   witnesses agree word-for-word, and never overwrites caller memory whenever a card is half-filled or hostile.: || [B.4] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Pure Y-space freestanding DataIdentity engine (6 upgraded helpers + 8B  : || [B.4] ENGINE    ||
// ||   :   policy resolver & atomic eval_{toml,tablet,pair}) over bytes.h & scan/vault.h, yielding to Block 4 DAR.     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=c_header | archetype=operational | subsystems=3 | zero_heap=true | omni_null=true        : || [B.4] CONTRACT  ||
// ||   : @body_contract+ no_leak=true                                                                                  : || [B.4] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Identity 4x4 Bench      | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Always | [A.2] Never | [A.3] Triad | [A.4] Emerge+DAR | [A.5] Proof | [A.6] WHY  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Identity 4x4 Bench (class=c_header | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----+ || [A.0] QA_INDEX  ||
// || | - [class]  c_header   : Freestanding Floor 2B Leaf 3 DAR cell (10 static pins + 1 wire + 4x4 runtime proofs).   | || [A.0] HOST_CLS  ||
// || | - [A.1]    [VERIFY]   : 10 OMNI_STATIC_ASSERT pins + sec1 nominal TOML <-> 143-col ROOM 2.1 twin match check.   | || [A.0] ITEM_1    ||
// || | - [A.2]    [VALIDATE] : sec2 fault-inversion (#!+0x80 W^X, void, drift) + 5 atomic Validate-Before-Write traps. | || [A.0] ITEM_2    ||
// || | - [A.3]    [TRIAD]    : OMNI_TRIPWIRE + single-pass policy gate + preserved omni_scan_identity_triad_gate().    | || [A.0] ITEM_3    ||
// || | - [A.4]    [EMERGE]   : Runtime eval_{toml,tablet,pair} & ROOM 1.1 + DAR_MAP 1..4 (scan.toml 0x0253..0x0258).   | || [A.0] ITEM_4    ||
// || | - [A.5]    [PROOF]    : Twin-Rail CPI-<->-SI transducers, Frontier-Tip 0x07 clarity & VALID/SOUND Proof Sheet.  | || [A.0] ITEM_5    ||
// || | - [A.6]    [WHY]      : Dual-Audience WHY & @audit_contract yielding across AUDIT --> CLOSING cleanly.          | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
#ifndef __ASSEMBLER__                                                                                                // | || [!] ASM_GUARD   ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (10 Static Calipers & Nominal Twin Bench) | Z=0 ALWAYS_PASS ]---------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks 10 compile-time ABI/policy pins & proves nominal TOML <-> 143-col ROOM 2.1 twins match 1:1.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops POD drift, baton mismatch, or cap skew before Block 5 emits cumulative Floor 2B baton 0x0F.   | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - A.1.1 emits 10 OMNI_STATIC_ASSERT pins; A.1.2 runs zero-heap sec1 nominal TOML/tablet twin bench.   | || [A.1] DOC_HOW   ||
// || | T4_COND A.1: +1=PROCEED (10 pins & nominal twin match clear) | 0=AWAIT (hold) | -1=ROLLBACK | NULL=HALT         | || [A.1] T4_COND   ||
// || | ---[ A.1.1: Ten Compile-Time Revision, Cap, Core-Field, POD, Baton & Policy-Corridor Calipers ]---------------- | || [A.1.1] PINS    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P1_A    ||
    OMNI_SCAN_IDENTITY_INTERFACE_REV == OMNI_U_CONST(5),                                                             // | || [A.1.1] P1_B    ||
    scan_identity_rev5_pin, "Floor 2B scan/identity.h ABI must stay pinned to Rev 5"                                 // | || [A.1.1] P1_C    ||
);                                                                                                                 // ==| || [A.1.1] P1_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P2_A    ||
    (OMNI_SCHEMA_STR_CAP >= OMNI_U_CONST(32)) && (OMNI_SCHEMA_STR_CAP <= OMNI_U_CONST(128))                          // | || [A.1.1] P2_B1   ||
        && (OMNI_SCHEMA_LAYER_CAP >= OMNI_U_CONST(16)) && (OMNI_SCHEMA_VER_CAP >= OMNI_U_CONST(16)),                 // | || [A.1.1] P2_B2   ||
    scan_identity_caps_pin, "Schema identity stack buffer capacities must stay within safe bounds"                   // | || [A.1.1] P2_C    ||
);                                                                                                                 // ==| || [A.1.1] P2_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P3_A    ||
    (OMNI_SCAN_IDENTITY_CORE_FIELDS == OMNI_U_CONST(5))                                                              // | || [A.1.1] P3_B1   ||
        && (OMNI_SCAN_IDENTITY_PRIMARY_BLOCK == OMNI_U_CONST(2))                                                     // | || [A.1.1] P3_B2   ||
        && (OMNI_SCAN_IDENTITY_PRIMARY_RMAJ == OMNI_U_CONST(2))                                                      // | || [A.1.1] P3_B3   ||
        && (OMNI_SCAN_IDENTITY_PRIMARY_RMIN == OMNI_U_CONST(1))                                                      // | || [A.1.1] P3_B4   ||
        && (OMNI_SCAN_IDENTITY_FALLBACK_BLOCK == OMNI_U_CONST(1))                                                    // | || [A.1.1] P3_B5   ||
        && (OMNI_SCAN_IDENTITY_FALLBACK_RMAJ == OMNI_U_CONST(1))                                                     // | || [A.1.1] P3_B6   ||
        && (OMNI_SCAN_IDENTITY_FALLBACK_RMIN == OMNI_U_CONST(1)),                                                    // | || [A.1.1] P3_B7   ||
    scan_identity_core_pin, "Core fields (5), primary B2/R2.1 & fallback B1/R1.1 must stay pinned"                   // | || [A.1.1] P3_C    ||
);                                                                                                                 // ==| || [A.1.1] P3_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P4_A    ||
    sizeof(omnicode_scan_identity_cfg_t) == (size_t)OMNI_SCAN_IDENTITY_CFG_BYTES,                                    // | || [A.1.1] P4_B    ||
    scan_identity_cfg_8b_pin, "omnicode_scan_identity_cfg_t must remain exact 8 bytes"                               // | || [A.1.1] P4_C    ||
);                                                                                                                 // ==| || [A.1.1] P4_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P5_A    ||
    sizeof(omnicode_scan_identity_flight_card_t) == (size_t)OMNI_SCAN_IDENTITY_FLIGHT_CARD_BYTES,                    // | || [A.1.1] P5_B    ||
    scan_identity_fc_20b_pin, "omnicode_scan_identity_flight_card_t must remain exact 20 bytes"                      // | || [A.1.1] P5_C    ||
);                                                                                                                 // ==| || [A.1.1] P5_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P6_A    ||
    (OMNI_SCAN_IDENTITY_CUMULATIVE_MASK == OMNI_U_CONST(0x0F))                                                       // | || [A.1.1] P6_B1   ||
        && (OMNI_SCAN_IDENTITY_BATON_BIT == OMNI_SCAN_IDENTITY_LEAF_BIT)                                             // | || [A.1.1] P6_BB   ||
        && (OMNI_SCAN_IDENTITY_BATON_MASK == OMNI_U_CONST(0x0F)),                                                    // | || [A.1.1] P6_B2   ||
    scan_identity_baton_0f_pin, "Floor 2B Leaf 3 cumulative baton mask must lock 0x0F"                               // | || [A.1.1] P6_C    ||
);                                                                                                                 // ==| || [A.1.1] P6_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P7_A    ||
    (OMNI_SCAN_IDENTITY_UPSTREAM_VAULT_MASK | OMNI_SCAN_IDENTITY_LEAF_BIT)                                           // | || [A.1.1] P7_B1   ||
        == OMNI_SCAN_IDENTITY_CUMULATIVE_MASK,                                                                       // | || [A.1.1] P7_B2   ||
    scan_identity_dag_pin, "Leaf 3 baton 0x08 must combine with Leaf 0..2 0x07 to form 0x0F"                         // | || [A.1.1] P7_C    ||
);                                                                                                                 // ==| || [A.1.1] P7_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P8_A    ||
    ((OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE == 0) || (OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE == 1))                       // | || [A.1.1] P8_B1   ||
        && ((OMNI_SCAN_IDENTITY_ALLOW_ROOM11 == 0) || (OMNI_SCAN_IDENTITY_ALLOW_ROOM11 == 1)),                       // | || [A.1.1] P8_B2   ||
    scan_identity_policy_pin, "REQUIRE_COMPLETE and ALLOW_ROOM11 valves must sit in [0..1]"                          // | || [A.1.1] P8_C    ||
);                                                                                                                 // ==| || [A.1.1] P8_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P9_A    ||
    ((OMNI_SCAN_IDENTITY_DEF_MODE_MASK & OMNI_SCAN_IDENTITY_MODE_WX_LOCK) != OMNI_U_CONST(0))                        // | || [A.1.1] P9_B1   ||
        && (OMNI_SCAN_IDENTITY_DEF_MODE_MASK <= OMNI_SCAN_IDENTITY_MODE_ALL),                                        // | || [A.1.1] P9_B2   ||
    scan_identity_wx_mode_pin, "Leaf 3 mode mask must stay in [0x08..0x0F] with WX_LOCK armed"                       // | || [A.1.1] P9_C    ||
);                                                                                                                 // ==| || [A.1.1] P9_E    ||
OMNI_STATIC_ASSERT(                                                                                                  // | || [A.1.1] P10_A   ||
    (OMNI_SCAN_IDENTITY_HELPER_COUNT == OMNI_U_CONST(6))                                                             // | || [A.1.1] P10_B   ||
        && (OMNI_SCAN_IDENTITY_SRC_FALLBACK == 0)                                                                    // | || [A.1.1] P10_S0  ||
        && ((OMNI_SCAN_IDENTITY_SRC_CONFIG | OMNI_SCAN_IDENTITY_SRC_DATA)                                            // | || [A.1.1] P10_S1  ||
            == OMNI_SCAN_IDENTITY_SRC_CONFIG_DATA),                                                                  // | || [A.1.1] P10_S2  ||
    scan_identity_hlpr_pin, "Leaf 3 must preserve 6 helpers & 2-bit provenance mask (0..3)"                          // | || [A.1.1] P10_C   ||
);                                                                                                                 // ==| || [A.1.1] P10_E   ||
// || | ---[ A.1.2: Zero-Heap 143-Col Fixture Builder & Section 1 Nominal Twin-Witness Bench ]------------------------- | || [A.1.2] SEC1    ||
/** @brief Emit one exact 143+1 LF = 144 B Option A tablet probe row into dst[144]. */                               // | || [A.1.2] DOC_PRW ||
static inline void omni_scan_identity_write_probe_row_(                                                              // | || [A.1.2] FN_PRW1 ||
    char *dst, const char *body, size_t body_len, bool is_border, bool frame_room) OMNI_NOEXCEPT {                   // | || [A.1.2] FN_PRW2 ||
  const size_t cols = (size_t)OMNI_TABLET_VAULT_COLS;                                                                // | || [A.1.2] PRW_CL  ||
  const size_t pil = (size_t)OMNI_TABLET_PILLAR_IDX;                                                                 // | || [A.1.2] PRW_PL  ||
  const size_t rwall = pil - (size_t)OMNI_SCAN_VAULT_WIDE_WALL_BYTES;                                                // | || [A.1.2] PRW_RW  ||
  const size_t dst_off = frame_room ? 5U : 3U;                                                                       // | || [A.1.2] PRW_OF  ||
  size_t i = 0U;                                                                                                     // | || [A.1.2] PRW_I   ||
  if (is_border) {                                                                                                   // | || [A.1.2] PRW_BD  ||
    for (i = 0U; i < cols; ++i) { dst[i] = OMNI_SCAN_VAULT_BORDER_FILL_CH; }                                         // | || [A.1.2] PRW_BLP ||
    dst[0] = OMNI_SCAN_VAULT_BORDER_CORNER_CH;                                                                       // | || [A.1.2] PRW_BL  ||
    dst[cols - 1U] = OMNI_SCAN_VAULT_BORDER_CORNER_CH;                                                               // | || [A.1.2] PRW_BR  ||
    dst[cols] = (char)OMNI_SCAN_ASCII_LF;                                                                            // | || [A.1.2] PRW_BNL ||
    return;                                                                                                          // | || [A.1.2] PRW_BRT ||
  }                                                                                                                  // | || [A.1.2] PRW_EBD ||
  for (i = 0U; i < cols; ++i) { dst[i] = (char)OMNI_SCAN_ASCII_SPACE; }                                              // | || [A.1.2] PRW_SP  ||
  dst[0] = OMNI_SCAN_VAULT_OUTER_WALL_CH;                                                                            // | || [A.1.2] PRW_W0  ||
  dst[1] = OMNI_SCAN_VAULT_OUTER_WALL_CH;                                                                            // | || [A.1.2] PRW_W1  ||
  dst[pil] = OMNI_SCAN_VAULT_OUTER_WALL_CH;                                                                          // | || [A.1.2] PRW_P0  ||
  dst[pil + 1U] = OMNI_SCAN_VAULT_OUTER_WALL_CH;                                                                     // | || [A.1.2] PRW_P1  ||
  dst[cols - 2U] = OMNI_SCAN_VAULT_OUTER_WALL_CH;                                                                    // | || [A.1.2] PRW_R0  ||
  dst[cols - 1U] = OMNI_SCAN_VAULT_OUTER_WALL_CH;                                                                    // | || [A.1.2] PRW_R1  ||
  if (frame_room) {                                                                                                  // | || [A.1.2] PRW_FR  ||
    dst[3] = OMNI_SCAN_VAULT_OUTER_WALL_CH;                                                                          // | || [A.1.2] PRW_FL  ||
    dst[rwall] = OMNI_SCAN_VAULT_OUTER_WALL_CH;                                                                      // | || [A.1.2] PRW_F2  ||
  }                                                                                                                  // | || [A.1.2] PRW_EFR ||
  for (i = 0U; (body != OMNI_NULL) && (i < body_len) && ((dst_off + i) < rwall); ++i) {                              // | || [A.1.2] PRW_CP  ||
    dst[dst_off + i] = body[i];                                                                                      // | || [A.1.2] PRW_CH  ||
  }                                                                                                                  // | || [A.1.2] PRW_ECP ||
  dst[cols] = (char)OMNI_SCAN_ASCII_LF;                                                                              // | || [A.1.2] PRW_NL  ||
}                                                                                                                    // | || [A.1.2] END_PRW ||
/** @brief Build a 4-row (576 B) Option A 143-col tablet fixture in ROOM 2.1 or ROOM 1.1. */                         // | || [A.1.2] DOC_BLD ||
static inline size_t omni_scan_identity_build_probe_tablet_(                                                         // | || [A.1.2] FN_BLD1 ||
    char *buf, bool use_room11, const char *data_body, size_t data_len) OMNI_NOEXCEPT {                              // | || [A.1.2] FN_BLD2 ||
  const size_t stride = (size_t)OMNI_TABLET_VAULT_RECORD_BYTES;                                                      // | || [A.1.2] BLD_STR ||
  const char *blk = use_room11 ? "BLOCK 1: METADATA" : "BLOCK 2: OPENING";                                           // | || [A.1.2] BLD_BLK ||
  const char *rm = use_room11 ? "ROOM 1.1: SCHEMA" : "ROOM 2.1: SCHEMA";                                             // | || [A.1.2] BLD_RM  ||
  omni_scan_identity_write_probe_row_(buf, (const char *)OMNI_NULL, 0U, true, false);                                // | || [A.1.2] BLD_R0  ||
  omni_scan_identity_write_probe_row_(buf + stride, blk, omni_cstr_len(blk), false, false);                          // | || [A.1.2] BLD_R1  ||
  omni_scan_identity_write_probe_row_(buf + (stride * 2U), rm, omni_cstr_len(rm), false, true);                      // | || [A.1.2] BLD_R2  ||
  omni_scan_identity_write_probe_row_(buf + (stride * 3U), data_body, data_len, false, true);                        // | || [A.1.2] BLD_R3  ||
  return stride * (size_t)OMNI_SCAN_IDENTITY_PROBE_TABLET_ROWS;                                                    // ==| || [A.1.2] BLD_RET ||
}                                                                                                                    // | || [A.1.2] END_BLD ||
/** @brief Section 1 Always Pass: verifies nominal TOML & Option A ROOM 2.1 twin parity 1:1. */                      // | || [A.1.2] DOC_S1  ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [A.1.2] RET_S1  ||
omni_scan_identity_sec1_always_pass(bool allow_proceed) OMNI_NOEXCEPT {                                              // | || [A.1.2] FN_S1   ||
  static const char id_toml[] =                                                                                      // | || [A.1.2] S1_TM1  ||
      "[schema]\nid = \"omnicode.t0\"\nname = \"n\"\nlayer = \"L0\"\n"                                               // | || [A.1.2] S1_TM2  ||
      "version = \"0.1.3-dev\"\nrank = 0\n";                                                                         // | || [A.1.2] S1_TM3  ||
  static const char id_cells[] =                                                                                     // | || [A.1.2] S1_TB1  ||
      "id : omnicode.t0 | name : n | layer : L0 | version : 0.1.3-dev | rank : 0";                                   // | || [A.1.2] S1_TB2  ||
  const omnicode_scan_identity_cfg_t dcfg = omni_scan_identity_default_cfg();                                        // | || [A.1.2] S1_DCF  ||
  const omnicode_scan_identity_cfg_t fcfg = omni_scan_identity_fallback_cfg();                                       // | || [A.1.2] S1_FCF  ||
  char tbuf[OMNI_TABLET_VAULT_RECORD_BYTES * OMNI_SCAN_IDENTITY_PROBE_TABLET_ROWS];                                  // | || [A.1.2] S1_BUF  ||
  const size_t tlen = omni_scan_identity_build_probe_tablet_(                                                        // | || [A.1.2] S1_BL1  ||
      tbuf, false, id_cells, sizeof(id_cells) - 1U);                                                                 // | || [A.1.2] S1_BL2  ||
  omnicode_data_identity_t tid;                                                                                      // | || [A.1.2] S1_TID  ||
  omnicode_data_identity_t bid;                                                                                      // | || [A.1.2] S1_BID  ||
  const enum omnicode_scan_identity_status d_st = omni_scan_identity_validate_cfg(&dcfg);                            // | || [A.1.2] S1_DST  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.1.2] S1_TP1  ||
      ((uint32_t)OMNI_SCAN_VAULT_SEALED != 0U) && (d_st != OMNI_SCAN_IDENTITY_HALT),                                 // | || [A.1.2] S1_TP2  ||
      OMNI_SCAN_IDENTITY_HALT);                                                                                      // | || [A.1.2] S1_TP3  ||
  if ((omni_popcount32((uint32_t)OMNI_SCAN_IDENTITY_CUMULATIVE_MASK) != 4U)                                          // | || [A.1.2] S1_PC   ||
      || (d_st < OMNI_SCAN_IDENTITY_AWAIT)                                                                           // | || [A.1.2] S1_DC   ||
      || (omni_scan_identity_validate_cfg(&fcfg) != OMNI_SCAN_IDENTITY_PROCEED)) {                                   // | || [A.1.2] S1_FC   ||
    return OMNI_SCAN_IDENTITY_ROLLBACK;                                                                              // | || [A.1.2] S1_R0   ||
  }                                                                                                                  // | || [A.1.2] S1_E0   ||
  if ((omni_parse_schema_identity_toml(id_toml, sizeof(id_toml) - 1U, &tid) != OMNI_SCAN_OK)                         // | || [A.1.2] S1_PT   ||
      || (omni_parse_schema_identity_tablet(tbuf, tlen, &bid) != OMNI_SCAN_OK)                                       // | || [A.1.2] S1_PB   ||
      || !omni_data_identity_is_complete(&tid) || !omni_data_identity_is_complete(&bid)                              // | || [A.1.2] S1_CP   ||
      || (tid.rank != 0U) || !omni_data_identities_equal(&tid, &bid)) {                                              // | || [A.1.2] S1_EQ   ||
    return OMNI_SCAN_IDENTITY_ROLLBACK;                                                                              // | || [A.1.2] S1_R1   ||
  }                                                                                                                  // | || [A.1.2] S1_E1   ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.1.2] S1_OK1  ||
      allow_proceed || (OMNI_SCAN_IDENTITY_CFG_INJECTED == 0),                                                       // | || [A.1.2] S1_OK2  ||
      OMNI_SCAN_IDENTITY_PROCEED, OMNI_SCAN_IDENTITY_AWAIT);                                                       // ==| || [A.1.2] S1_OK   ||
}                                                                                                                    // | || [A.1.2] END_S1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Fault Inversion & Atomic Sink Canaries) | Z=0 NEVER_FAIL ]----------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Injects void, WX_LOCK disarm, #!+0x80 W^X priority, drift & 5 atomic Validate-Before-Write traps.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves every error path fails closed without mutating caller DataIdentity or cfg stack memory.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - A.2.1 runs sec2_never_fail(), T4 self-audit meet & preserved bool omni_scan_identity_self_audit().  | || [A.2] DOC_HOW   ||
// || | T4_COND A.2: +1=PROCEED (all traps & canaries clear) | 0=AWAIT (N/A) | -1=ROLLBACK (trap leak) | NULL=HALT      | || [A.2] T4_COND   ||
// || | ---[ A.2.1: Fault-Inversion Matrix, 5 Atomic Sink Canaries & Preserved Bool Self-Audit Bridge ]---------------- | || [A.2.1] SEC2    ||
/** @brief Section 2 Never Fail: proves void/WX/#!+0x80 halts, parity traps & atomic sinks hold. */                  // | || [A.2.1] DOC_S2  ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [A.2.1] RET_S2  ||
omni_scan_identity_sec2_never_fail(void) OMNI_NOEXCEPT {                                                             // | || [A.2.1] FN_S2   ||
  static const char wx_hi[] = "#!/bin/sh\n\x80[schema]\nid = \"x\"\n";                                               // | || [A.2.1] S2_WXH  ||
  static const char inc_tm[] = "[schema]\nid = \"omnicode.t0\"\nname = \"n\"\n";                                     // | || [A.2.1] S2_INC  ||
  static const char uq_bad[] =                                                                                       // | || [A.2.1] S2_UQB1 ||
      "[schema]\nid = bare\nname = \"n\"\nlayer = \"L\"\nversion = \"1\"\nrank = 0\n";                               // | || [A.2.1] S2_UQB2 ||
  static const char good_tm[] =                                                                                      // | || [A.2.1] S2_GTM1 ||
      "[schema]\nid = \"omnicode.t0\"\nname = \"n\"\nlayer = \"L0\"\n"                                               // | || [A.2.1] S2_GTM2 ||
      "version = \"0.1.3-dev\"\nrank = 0\n";                                                                         // | || [A.2.1] S2_GTM3 ||
  static const char drift_tb[] =                                                                                     // | || [A.2.1] S2_DTB1 ||
      "id : omnicode.t0 | name : n | layer : L0 | version : 0.1.3-dev | rank : 1";                                   // | || [A.2.1] S2_DTB2 ||
  const omnicode_scan_identity_cfg_t fcfg = OMNI_SCAN_IDENTITY_FALLBACK_CFG;                                         // | || [A.2.1] S2_FCF  ||
  const omnicode_scan_identity_cfg_t bad_zrv = {0U, 0x0FU, 1U, 1U, 5U};                                              // | || [A.2.1] S2_ZRV  ||
  const omnicode_scan_identity_cfg_t bad_vd1 = {OMNI_SCAN_VOID_REV32, 0x0FU, 1U, 1U, 5U};                            // | || [A.2.1] S2_VD1  ||
  const omnicode_scan_identity_cfg_t bad_vd2 = {5U, OMNI_SCAN_IDENTITY_VOID_U8, 1U, 1U, 5U};                         // | || [A.2.1] S2_VD2  ||
  const omnicode_scan_identity_cfg_t bad_vrq = {5U, 0x0FU, OMNI_SCAN_IDENTITY_VOID_U8, 1U, 5U};                      // | || [A.2.1] S2_VRQ  ||
  const omnicode_scan_identity_cfg_t bad_vr1 = {5U, 0x0FU, 1U, OMNI_SCAN_IDENTITY_VOID_U8, 5U};                      // | || [A.2.1] S2_VR1  ||
  const omnicode_scan_identity_cfg_t bad_wx =                                                                        // | || [A.2.1] S2_WX1  ||
      {5U, OMNI_SCAN_IDENTITY_POISON_NO_WX_MASK, 1U, 1U, 5U};                                                        // | || [A.2.1] S2_WX2  ||
  const omnicode_scan_identity_cfg_t bad_rev = {OMNI_SCAN_IDENTITY_POISON_REV, 0x0FU, 1U, 1U, 5U};                   // | || [A.2.1] S2_REV  ||
  const omnicode_scan_identity_cfg_t bad_hi = {5U, OMNI_SCAN_IDENTITY_POISON_HIGH_MASK, 1U, 1U, 5U};                 // | || [A.2.1] S2_HI   ||
  const omnicode_scan_identity_cfg_t bad_b1 = {5U, 0x0FU, OMNI_SCAN_IDENTITY_POISON_BOOL2, 1U, 5U};                  // | || [A.2.1] S2_B1   ||
  const omnicode_scan_identity_cfg_t bad_b2 = {5U, 0x0FU, 1U, OMNI_SCAN_IDENTITY_POISON_BOOL2, 5U};                  // | || [A.2.1] S2_B2   ||
  const omnicode_scan_identity_cfg_t bad_fl =                                                                        // | || [A.2.1] S2_FL1  ||
      {5U, 0x0FU, 1U, 1U, OMNI_SCAN_IDENTITY_POISON_FIELDS4};                                                        // | || [A.2.1] S2_FL2  ||
  const omni_slice_t bad_rk = OMNI_SLICE_LIT("rank : bad");                                                          // | || [A.2.1] S2_BRK  ||
  omnicode_scan_identity_cfg_t cny_cfg = {OMNI_SCAN_IDENTITY_PROBE_CANARY_REV, 0x0FU, 1U, 1U, 5U};                   // | || [A.2.1] S2_CCF  ||
  omnicode_scan_identity_source_t cny_src = OMNI_SCAN_IDENTITY_SRC_DATA;                                             // | || [A.2.1] S2_CSR  ||
  omnicode_data_identity_t cny_id;                                                                                   // | || [A.2.1] S2_CID  ||
  omnicode_data_identity_t cny_id2;                                                                                  // | || [A.2.1] S2_CID2 ||
  char dbuf[OMNI_TABLET_VAULT_RECORD_BYTES * OMNI_SCAN_IDENTITY_PROBE_TABLET_ROWS];                                  // | || [A.2.1] S2_DBUF ||
  const size_t dlen = omni_scan_identity_build_probe_tablet_(                                                        // | || [A.2.1] S2_DL1  ||
      dbuf, false, drift_tb, sizeof(drift_tb) - 1U);                                                                 // | || [A.2.1] S2_DL2  ||
  char ovf_val[OMNI_SCHEMA_VER_CAP + 2U];                                                                            // | || [A.2.1] S2_OVF  ||
  omni_slice_t ovf_sl;                                                                                               // | || [A.2.1] S2_OSL  ||
  size_t i = 0U;                                                                                                     // | || [A.2.1] S2_I    ||
  enum omnicode_scan_identity_status h1;                                                                             // | || [A.2.1] S2_H1   ||
  enum omnicode_scan_identity_status h2;                                                                             // | || [A.2.1] S2_H2   ||
  enum omnicode_scan_identity_status h3;                                                                             // | || [A.2.1] S2_H3   ||
  enum omnicode_scan_identity_status h4;                                                                             // | || [A.2.1] S2_H4   ||
  bool rbk_ok = false;                                                                                               // | || [A.2.1] S2_RBK  ||
  bool snk_ok = false;                                                                                               // | || [A.2.1] S2_SNK  ||
  omni_data_identity_zero(&cny_id);                                                                                  // | || [A.2.1] S2_IZ1  ||
  cny_id.rank = OMNI_SCAN_IDENTITY_PROBE_CANARY_RANK;                                                                // | || [A.2.1] S2_IR1  ||
  cny_id.id[0] = 'C';                                                                                                // | || [A.2.1] S2_IC1  ||
  cny_id2 = cny_id;                                                                                                  // | || [A.2.1] S2_IZ2  ||
  for (i = 0U; i < (size_t)OMNI_SCHEMA_VER_CAP; ++i) { ovf_val[i] = '9'; }                                           // | || [A.2.1] S2_OLP  ||
  ovf_sl = omni_slice_from_parts(ovf_val, (size_t)OMNI_SCHEMA_VER_CAP);                                              // | || [A.2.1] S2_OST  ||
  h1 = omni_scan_identity_validate_cfg(&bad_zrv);                                                                    // | || [A.2.1] RUN_H1  ||
  h2 = omni_scan_identity_resolve_cfg(&bad_vd1, &cny_cfg, &cny_src);                                                 // | || [A.2.1] RUN_H2  ||
  h3 = omni_scan_identity_resolve_cfg(&bad_vd2, &cny_cfg, &cny_src);                                                 // | || [A.2.1] RUN_H3  ||
  h4 = omni_scan_identity_resolve_cfg(&bad_wx, &cny_cfg, &cny_src);                                                  // | || [A.2.1] RUN_H4  ||
  rbk_ok = (omni_scan_identity_validate_cfg((const omnicode_scan_identity_cfg_t *)OMNI_NULL)                         // | || [A.2.1] RB_0A   ||
            == OMNI_SCAN_IDENTITY_ROLLBACK)                                                                          // | || [A.2.1] RB_0B   ||
      && (omni_scan_identity_validate_cfg(&bad_vrq) == OMNI_SCAN_IDENTITY_HALT)                                      // | || [A.2.1] RB_VQ   ||
      && (omni_scan_identity_validate_cfg(&bad_vr1) == OMNI_SCAN_IDENTITY_HALT)                                      // | || [A.2.1] RB_VR   ||
      && (omni_scan_identity_resolve_cfg(                                                                            // | || [A.2.1] RB_HN1A ||
              &bad_wx, (omnicode_scan_identity_cfg_t *)OMNI_NULL, &cny_src)                                          // | || [A.2.1] RB_HN1B ||
          == OMNI_SCAN_IDENTITY_HALT)                                                                                // | || [A.2.1] RB_HN2  ||
      && (omni_scan_identity_resolve_cfg(&bad_rev, &cny_cfg, &cny_src)                                               // | || [A.2.1] RB_1A   ||
          == OMNI_SCAN_IDENTITY_ROLLBACK)                                                                            // | || [A.2.1] RB_1B   ||
      && (omni_scan_identity_resolve_cfg(&bad_hi, &cny_cfg, &cny_src)                                                // | || [A.2.1] RB_2A   ||
          == OMNI_SCAN_IDENTITY_ROLLBACK)                                                                            // | || [A.2.1] RB_2B   ||
      && (omni_scan_identity_resolve_cfg(&bad_b1, &cny_cfg, &cny_src)                                                // | || [A.2.1] RB_3A   ||
          == OMNI_SCAN_IDENTITY_ROLLBACK)                                                                            // | || [A.2.1] RB_3B   ||
      && (omni_scan_identity_resolve_cfg(&bad_b2, &cny_cfg, &cny_src)                                                // | || [A.2.1] RB_4A   ||
          == OMNI_SCAN_IDENTITY_ROLLBACK)                                                                            // | || [A.2.1] RB_4B   ||
      && (omni_scan_identity_resolve_cfg(&bad_fl, &cny_cfg, &cny_src)                                                // | || [A.2.1] RB_5A   ||
          == OMNI_SCAN_IDENTITY_ROLLBACK)                                                                            // | || [A.2.1] RB_5B   ||
      && !omni_data_identities_equal((const omnicode_data_identity_t *)OMNI_NULL, &cny_id)                           // | || [A.2.1] RB_6    ||
      && (omni_identity_copy_field_(cny_id.version, sizeof(cny_id.version), ovf_sl)                                  // | || [A.2.1] RB_7A   ||
          == OMNI_SCAN_ERR_BOUNDS);                                                                                  // | || [A.2.1] RB_7B   ||
  snk_ok = (cny_cfg.version_tag == OMNI_SCAN_IDENTITY_PROBE_CANARY_REV)                                              // | || [A.2.1] SNK_1   ||
      && (cny_src == OMNI_SCAN_IDENTITY_SRC_DATA)                                                                    // | || [A.2.1] SNK_2   ||
      && (omni_parse_schema_identity_toml(wx_hi, sizeof(wx_hi) - 1U, &cny_id)                                        // | || [A.2.1] SNK_3A  ||
          == OMNI_SCAN_ERR_WX_HALT)                                                                                  // | || [A.2.1] SNK_3B  ||
      && (omni_parse_schema_identity_tablet(wx_hi, sizeof(wx_hi) - 1U, &cny_id)                                      // | || [A.2.1] SNK_4A  ||
          == OMNI_SCAN_ERR_WX_HALT)                                                                                  // | || [A.2.1] SNK_4B  ||
      && (omni_parse_schema_identity_toml(inc_tm, sizeof(inc_tm) - 1U, &cny_id)                                      // | || [A.2.1] SNK_5A  ||
          == OMNI_SCAN_ERR_PARITY)                                                                                   // | || [A.2.1] SNK_5B  ||
      && (omni_parse_schema_identity_toml(uq_bad, sizeof(uq_bad) - 1U, &cny_id)                                      // | || [A.2.1] SNK_6A  ||
          == OMNI_SCAN_ERR_PARITY)                                                                                   // | || [A.2.1] SNK_6B  ||
      && (omni_parse_schema_identity_toml((const char *)OMNI_NULL, 4U, &cny_id)                                      // | || [A.2.1] SNK_7A  ||
          == OMNI_SCAN_ERR_BOUNDS)                                                                                   // | || [A.2.1] SNK_7B  ||
      && (omni_apply_tablet_schema_pair(bad_rk, OMNI_SCAN_IDENTITY_PROBE_LINE_BAD, &cny_id)                          // | || [A.2.1] SNK_8A  ||
          == OMNI_SCAN_ERR_PARITY)                                                                                   // | || [A.2.1] SNK_8B  ||
      && (omni_scan_identity_eval_pair(                                                                              // | || [A.2.1] SNK_9A  ||
              &fcfg, good_tm, sizeof(good_tm) - 1U, dbuf, dlen, &cny_id, &cny_id2)                                   // | || [A.2.1] SNK_9B  ||
          == OMNI_SCAN_IDENTITY_ROLLBACK)                                                                            // | || [A.2.1] SNK_9C  ||
      && (cny_id.rank == OMNI_SCAN_IDENTITY_PROBE_CANARY_RANK) && (cny_id.id[0] == 'C')                              // | || [A.2.1] SNK_10  ||
      && (cny_id.origin.line_end == 0U)                                                                              // | || [A.2.1] SNK_11  ||
      && (cny_id2.rank == OMNI_SCAN_IDENTITY_PROBE_CANARY_RANK) && (cny_id2.id[0] == 'C');                           // | || [A.2.1] SNK_12  ||
  OMNI_TRIPWIRE_GATE(                                                                                                // | || [A.2.1] HLT_OP  ||
      snk_ok && (h1 < OMNI_SCAN_IDENTITY_AWAIT) && (h2 < OMNI_SCAN_IDENTITY_AWAIT)                                   // | || [A.2.1] HLT_C1  ||
          && (h3 < OMNI_SCAN_IDENTITY_AWAIT) && (h4 < OMNI_SCAN_IDENTITY_AWAIT),                                     // | || [A.2.1] HLT_C2  ||
      OMNI_SCAN_IDENTITY_HALT);                                                                                      // | || [A.2.1] S2_HLT  ||
  OMNI_THROW_IF(                                                                                                     // | || [A.2.1] RBK_OP  ||
      (h1 != OMNI_SCAN_IDENTITY_HALT) || (h2 != OMNI_SCAN_IDENTITY_HALT)                                             // | || [A.2.1] RBK_C1  ||
          || (h3 != OMNI_SCAN_IDENTITY_HALT) || (h4 != OMNI_SCAN_IDENTITY_HALT) || !rbk_ok,                          // | || [A.2.1] RBK_C2  ||
      OMNI_SCAN_IDENTITY_ROLLBACK);                                                                                  // | || [A.2.1] S2_RB   ||
  return OMNI_SCAN_IDENTITY_PROCEED;                                                                               // ==| || [A.2.1] S2_OK   ||
}                                                                                                                    // | || [A.2.1] END_S2  ||
/** @brief Run quad-state T4 scan identity self-audit combining Section 1 & Section 2 via meet. */                   // | || [A.2.1] DOC_T4  ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [A.2.1] RET_T4  ||
omni_scan_identity_t4_self_audit(void) OMNI_NOEXCEPT {                                                               // | || [A.2.1] FN_T4   ||
  return omni_scan_identity_t4_meet(                                                                                 // | || [A.2.1] T4_M1   ||
      omni_scan_identity_sec1_always_pass(true), omni_scan_identity_sec2_never_fail());                            // ==| || [A.2.1] T4_M2   ||
}                                                                                                                    // | || [A.2.1] END_T4  ||
/**
 * @brief Preserved bool self-audit bridge for Floor 2B scan.h & c_scan_test.c consumers.
 * @note Everyday: Confirms valid twin name cards pass and broken or hostile cards fail cleanly.
 * @note Systems: Gates on Leaf 2 OMNI_SCAN_VAULT_SEALED (O(1)) & runs Leaf 3 T4 self-audit once.
 * @return True when Leaf 2 seal holds and Leaf 3 self-audit passes cleanly.
 */                                                                                                                  // | || [A.2.1] DOC_SA  ||
OMNI_NODISCARD static inline bool omni_scan_identity_self_audit(void) OMNI_NOEXCEPT {                                // | || [A.2.1] FN_SA   ||
  return ((uint32_t)OMNI_SCAN_VAULT_SEALED != 0U)                                                                    // | || [A.2.1] SA_UP   ||
      && (omni_scan_identity_t4_self_audit() >= OMNI_SCAN_IDENTITY_AWAIT);                                         // ==| || [A.2.1] SA_OK   ||
}                                                                                                                    // | || [A.2.1] END_SA  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Relational Assertions & 4-Signal Quad Gate | AUDIT --> CLOSING ]--------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Locks OMNI_TRIPWIRE and runs live policy provenance + preserved buffer identity triad gate.         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Active Clear/Catch/Throw/Tripwire gating stops WX_LOCK disarm, incomplete cards or #! injection.    | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - A.3.1 runs OMNI_TRIPWIRE, single-pass triad_gate_core_, cfg_triad_gate & preserved buf triad gate.  | || [A.3] DOC_HOW   ||
// || | T4_COND A.3: +1=PROCEED (0x0F complete schema & twin ok) | 0=AWAIT (fallback, narrow, partial or ROOM 2.1 only) | || [A.3] T4_COND1  ||
// || | T4_COND A.3+ -1=ROLLBACK (provenance drift, incomplete or parity) | NULL=HALT (self_audit fail or #! W^X)       | || [A.3] T4_COND2  ||
// || | ---[ A.3.1: Compile-Time Tripwire, Single-Pass Policy Gate & Preserved Buffer Identity Triad Gate ]------------ | || [A.3.1] GATE    ||
OMNI_TRIPWIRE(                                                                                                       // | || [A.3.1] WIRE_1  ||
    (OMNI_SCAN_IDENTITY_INTERFACE_REV == OMNI_U_CONST(5))                                                            // | || [A.3.1] WIRE_2A ||
        && (OMNI_SCAN_IDENTITY_CORE_FIELDS == OMNI_U_CONST(5))                                                       // | || [A.3.1] WIRE_2B ||
        && ((OMNI_SCAN_IDENTITY_DEF_MODE_MASK & OMNI_SCAN_IDENTITY_MODE_WX_LOCK) != OMNI_U_CONST(0))                 // | || [A.3.1] WIRE_2C ||
        && ((OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE == 0)                                                               // | || [A.3.1] WIRE_2D ||
            || (OMNI_SCAN_IDENTITY_REQUIRE_COMPLETE == 1))                                                           // | || [A.3.1] WIRE_2F ||
        && ((OMNI_SCAN_IDENTITY_ALLOW_ROOM11 == 0) || (OMNI_SCAN_IDENTITY_ALLOW_ROOM11 == 1)),                       // | || [A.3.1] WIRE_2E ||
    scan_identity_rev5_wire,                                                                                         // | || [A.3.1] WIRE_3  ||
    "Tripwire: Floor 2B scan/identity.h must pin Rev 5, 5 core fields & 0x08 WX_LOCK"                                // | || [A.3.1] WIRE_4  ||
);                                                                                                                 // ==| || [A.3.1] WIRE_5  ||
/** @brief Single-pass internal policy triad-gate core taking caller_src & self_ok status. */                        // | || [A.3.1] DOC_TGC ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status omni_scan_identity_triad_gate_core_(                 // | || [A.3.1] FN_TGC1 ||
    const omnicode_scan_identity_cfg_t *probe_cfg,                                                                   // | || [A.3.1] FN_TGC2 ||
    omnicode_scan_identity_source_t caller_src,                                                                      // | || [A.3.1] FN_TGCS ||
    bool self_ok,                                                                                                    // | || [A.3.1] FN_TGC3 ||
    omnicode_scan_identity_cfg_t *OMNI_RESTRICT out_res,                                                             // | || [A.3.1] FN_TGC4 ||
    omnicode_scan_identity_source_t *OMNI_RESTRICT out_src                                                           // | || [A.3.1] FN_TGC5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [A.3.1] FN_TGC6 ||
  const omnicode_scan_identity_cfg_t def_cfg = OMNI_SCAN_IDENTITY_DEFAULT_CFG;                                       // | || [A.3.1] DEF_CF  ||
  const bool injected = (OMNI_SCAN_IDENTITY_CFG_INJECTED > 0);                                                       // | || [A.3.1] INJ_FLG ||
  const omnicode_scan_identity_source_t exp_flb = OMNI_CATCH_OR(                                                     // | || [A.3.1] EXP_F1  ||
      injected, OMNI_SCAN_IDENTITY_SRC_CONFIG, OMNI_SCAN_IDENTITY_SRC_FALLBACK);                                     // | || [A.3.1] EXP_F2  ||
  const omnicode_scan_identity_source_t exp_src = OMNI_CATCH_OR(                                                     // | || [A.3.1] EXP_S1  ||
      caller_src == OMNI_SCAN_IDENTITY_SRC_FALLBACK,                                                                 // | || [A.3.1] EXP_S2  ||
      OMNI_SCAN_IDENTITY_SRC_DATA, caller_src);                                                                      // | || [A.3.1] EXP_S3  ||
  omnicode_scan_identity_cfg_t resolved;                                                                             // | || [A.3.1] RES_CF  ||
  omnicode_scan_identity_source_t src = OMNI_SCAN_IDENTITY_SRC_FALLBACK;                                             // | || [A.3.1] RES_SR  ||
  enum omnicode_scan_identity_status st;                                                                             // | || [A.3.1] ST_VAR  ||
  bool prov_ok;                                                                                                      // | || [A.3.1] PRV_OK  ||
  OMNI_TRIPWIRE_GATE(self_ok, OMNI_SCAN_IDENTITY_HALT);                                                              // | || [A.3.1] S3_HLT  ||
  st = omni_scan_identity_resolve_cfg_from(probe_cfg, caller_src, &resolved, &src);                                  // | || [A.3.1] RES_RUN ||
  OMNI_TRIPWIRE_GATE(st != OMNI_SCAN_IDENTITY_HALT, OMNI_SCAN_IDENTITY_HALT);                                        // | || [A.3.1] PSN_HLT ||
  OMNI_THROW_IF(st == OMNI_SCAN_IDENTITY_ROLLBACK, OMNI_SCAN_IDENTITY_ROLLBACK);                                     // | || [A.3.1] RBK_THW ||
  if (probe_cfg != OMNI_NULL) {                                                                                      // | || [A.3.1] EXP_IF  ||
    prov_ok = (src == exp_src)                                                                                       // | || [A.3.1] PRV_D1  ||
        && (resolved.version_tag == probe_cfg->version_tag)                                                          // | || [A.3.1] PRV_D2  ||
        && (resolved.mode_mask == probe_cfg->mode_mask)                                                              // | || [A.3.1] PRV_D3  ||
        && (resolved.require_complete == probe_cfg->require_complete)                                                // | || [A.3.1] PRV_D4  ||
        && (resolved.allow_room11 == probe_cfg->allow_room11)                                                        // | || [A.3.1] PRV_D5  ||
        && (resolved.schema_fields_pin == probe_cfg->schema_fields_pin);                                             // | || [A.3.1] PRV_D6  ||
  } else {                                                                                                           // | || [A.3.1] FLB_EL  ||
    prov_ok = (src == exp_flb) && (st == OMNI_SCAN_IDENTITY_AWAIT)                                                   // | || [A.3.1] PRV_F1  ||
        && (resolved.version_tag == def_cfg.version_tag)                                                             // | || [A.3.1] PRV_F2  ||
        && (resolved.mode_mask == def_cfg.mode_mask)                                                                 // | || [A.3.1] PRV_F3  ||
        && (resolved.require_complete == def_cfg.require_complete)                                                   // | || [A.3.1] PRV_F4  ||
        && (resolved.allow_room11 == def_cfg.allow_room11)                                                           // | || [A.3.1] PRV_F5  ||
        && (resolved.schema_fields_pin == def_cfg.schema_fields_pin);                                                // | || [A.3.1] PRV_F6  ||
  }                                                                                                                  // | || [A.3.1] EXP_EN  ||
  OMNI_THROW_IF(!prov_ok, OMNI_SCAN_IDENTITY_ROLLBACK);                                                              // | || [A.3.1] PRV_THW ||
  if (out_res != OMNI_NULL) { *out_res = resolved; }                                                                 // | || [A.3.1] WR_RES  ||
  if (out_src != OMNI_NULL) { *out_src = src; }                                                                      // | || [A.3.1] WR_SRC  ||
  OMNI_CLEAR_IF(st == OMNI_SCAN_IDENTITY_PROCEED, OMNI_SCAN_IDENTITY_PROCEED);                                       // | || [A.3.1] CLR_P1  ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.3.1] RET_AW1 ||
      st == OMNI_SCAN_IDENTITY_PROCEED, OMNI_SCAN_IDENTITY_PROCEED, OMNI_SCAN_IDENTITY_AWAIT);                     // ==| || [A.3.1] RET_AW2 ||
}                                                                                                                    // | || [A.3.1] END_TGC ||
/** @brief Evaluate a Leaf 3 policy card via 4-Signal Quad triad gate (+1/0/-1/-2). */                               // | || [A.3.1] DOC_CTG ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [A.3.1] RET_CTG ||
omni_scan_identity_cfg_triad_gate(const omnicode_scan_identity_cfg_t *probe_cfg) OMNI_NOEXCEPT {                     // | || [A.3.1] FN_CTG  ||
  const bool self_ok = (omni_scan_identity_t4_self_audit() >= OMNI_SCAN_IDENTITY_AWAIT);                             // | || [A.3.1] CTG_S2  ||
  return omni_scan_identity_triad_gate_core_(                                                                        // | || [A.3.1] CTG_1   ||
      probe_cfg, OMNI_SCAN_IDENTITY_SRC_DATA, self_ok,                                                               // | || [A.3.1] CTG_S   ||
      (omnicode_scan_identity_cfg_t *)OMNI_NULL, (omnicode_scan_identity_source_t *)OMNI_NULL);                    // ==| || [A.3.1] CTG_2   ||
}                                                                                                                    // | || [A.3.1] END_CTG ||
/** @brief Section 3 alias delegating live Leaf 3 policy assertions to cfg_triad_gate(). */                          // | || [A.3.1] DOC_S3  ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [A.3.1] RET_S3  ||
omni_scan_identity_sec3_assertions(const omnicode_scan_identity_cfg_t *probe_cfg) OMNI_NOEXCEPT {                    // | || [A.3.1] FN_S3   ||
  return omni_scan_identity_cfg_triad_gate(probe_cfg);                                                             // ==| || [A.3.1] S3_CALL ||
}                                                                                                                    // | || [A.3.1] END_S3  ||
/** @brief Single-pass internal buffer identity gate reusing caller-verified self_ok status. */                      // | || [A.3.1] DOC_BGC ||
OMNI_NODISCARD static inline int omni_scan_identity_buf_gate_core_(                                                  // | || [A.3.1] FN_BGC1 ||
    const char *buf, size_t len, bool self_ok) OMNI_NOEXCEPT {                                                       // | || [A.3.1] FN_BGC2 ||
  omnicode_data_identity_t id;                                                                                       // | || [A.3.1] BGC_ID  ||
  enum omnicode_scan_status st;                                                                                      // | || [A.3.1] BGC_ST  ||
  OMNI_TRIPWIRE_GATE(self_ok, (int)OMNI_SCAN_IDENTITY_HALT);                                                         // | || [A.3.1] BGC_WR  ||
  st = omni_parse_schema_identity_toml(buf, len, &id);                                                               // | || [A.3.1] BGC_TM  ||
  if (st == OMNI_SCAN_OK) { return (int)OMNI_SCAN_IDENTITY_PROCEED; }                                                // | || [A.3.1] BGC_OK1 ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, (int)OMNI_SCAN_IDENTITY_HALT);                                          // | || [A.3.1] BGC_HL1 ||
  st = omni_parse_schema_identity_tablet(buf, len, &id);                                                             // | || [A.3.1] BGC_TB  ||
  OMNI_THROW_IF(st == OMNI_SCAN_ERR_WX_HALT, (int)OMNI_SCAN_IDENTITY_HALT);                                          // | || [A.3.1] BGC_HL2 ||
  OMNI_THROW_IF(st != OMNI_SCAN_OK, (int)OMNI_SCAN_IDENTITY_ROLLBACK);                                               // | || [A.3.1] BGC_RB  ||
  return (int)OMNI_SCAN_IDENTITY_PROCEED;                                                                          // ==| || [A.3.1] BGC_OK2 ||
}                                                                                                                    // | || [A.3.1] END_BGC ||
/**
 * @brief Validate candidate TOML or Option A .tablet identity buffer via Triad (+1, -1, -2).
 * @param[in] buf Candidate 7-bit ASCII TOML or Option A .tablet buffer.
 * @param[in] len Byte length of buf.
 * @return +1 (valid identity), -1 (bounds or parity fault), or -2 (W^X #! halt / self-audit fail).
 */                                                                                                                  // | || [A.3.1] DOC_TG  ||
OMNI_NODISCARD static inline int                                                                                     // | || [A.3.1] RET_TG  ||
omni_scan_identity_triad_gate(const char *buf, size_t len) OMNI_NOEXCEPT {                                           // | || [A.3.1] FN_TG   ||
  return omni_scan_identity_buf_gate_core_(buf, len, omni_scan_identity_self_audit());                             // ==| || [A.3.1] TG_RUN  ||
}                                                                                                                    // | || [A.3.1] END_TG  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - 1-Layer-Up Emergence, Edge Probes & DAR_MAP | Z=0 EMERGENCE ]---------------------+ || [A.4] EMERGE    ||
// || | DOC: WHAT - Probes eval_{toml,tablet,pair} (+1/0/-1/-2), ROOM 1.1 & partial valves + publishes DAR_MAP 1..4.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Verifies downstream scan.h & Floor 5 readers see exact T4 boundaries without mutating sinks.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - A.4.1 exercises ROOM 2.1/1.1, partial, narrow & W^X edges; A.4.2 binds scan.toml 0x0253..0x0258.    | || [A.4] DOC_HOW   ||
// || | T4_COND A.4: +1=PROCEED (all eval & gate edges clear) | 0=AWAIT (N/A) | -1=ROLLBACK (edge fail) | NULL=HALT     | || [A.4] T4_COND   ||
// || | ---[ A.4.1: Runtime eval_pair, ROOM 1.1 Fallback, Partial-Schema & Gate Emergence Probe ]---------------------- | || [A.4.1] EDGE    ||
/** @brief Section 4 Emergence: probes runtime eval_pair, ROOM 1.1, partial & gate edges. */                         // | || [A.4.1] DOC_EDG ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [A.4.1] RET_EDG ||
omni_scan_identity_edge_probe(void) OMNI_NOEXCEPT {                                                                  // | || [A.4.1] FN_EDG  ||
  static const char id_tm[] =                                                                                        // | || [A.4.1] E_TM1   ||
      "[schema]\nid = \"omnicode.t0\"\nname = \"n\"\nlayer = \"L0\"\n"                                               // | || [A.4.1] E_TM2   ||
      "version = \"0.1.3-dev\"\nrank = 0\n";                                                                         // | || [A.4.1] E_TM3   ||
  static const char part_tm[] = "[schema]\nid = \"omnicode.t0\"\nname = \"n\"\n";                                    // | || [A.4.1] E_PTM   ||
  static const char id_tb[] =                                                                                        // | || [A.4.1] E_TB1   ||
      "id : omnicode.t0 | name : n | layer : L0 | version : 0.1.3-dev | rank : 0";                                   // | || [A.4.1] E_TB2   ||
  static const char wx_buf[] = "#!/bin/sh\n";                                                                        // | || [A.4.1] E_WX    ||
  static const char seal_doc[] =                                                                                     // | || [A.4.1] E_SLD1  ||
      "#!omni @layer Track0\n// || : @scripture_seal OMNI-SEAL-V2:O:1234:5678 :\n";                                  // | || [A.4.1] E_SLD2  ||
  const omnicode_scan_identity_cfg_t nom_cfg = OMNI_SCAN_IDENTITY_FALLBACK_CFG;                                      // | || [A.4.1] E_NOM   ||
  const omnicode_scan_identity_cfg_t no11_cfg = {                                                                    // | || [A.4.1] E_N11A  ||
      OMNI_SCAN_IDENTITY_INTERFACE_REV, OMNI_SCAN_IDENTITY_MODE_ALL, 1U, 0U,                                         // | || [A.4.1] E_N11B  ||
      OMNI_SCAN_IDENTITY_CORE_FIELDS};                                                                               // | || [A.4.1] E_N11C  ||
  const omnicode_scan_identity_cfg_t part_cfg = {                                                                    // | || [A.4.1] E_PRTA  ||
      OMNI_SCAN_IDENTITY_INTERFACE_REV, OMNI_SCAN_IDENTITY_MODE_ALL, 0U, 1U,                                         // | || [A.4.1] E_PRTB  ||
      OMNI_SCAN_IDENTITY_CORE_FIELDS};                                                                               // | || [A.4.1] E_PRTC  ||
  const omnicode_scan_identity_cfg_t nrw_cfg = {                                                                     // | || [A.4.1] E_NRWA  ||
      OMNI_SCAN_IDENTITY_INTERFACE_REV, OMNI_SCAN_IDENTITY_NARROWED_MODE, 1U, 1U,                                    // | || [A.4.1] E_NRWB  ||
      OMNI_SCAN_IDENTITY_CORE_FIELDS};                                                                               // | || [A.4.1] E_NRWC  ||
  omni_slice_t tg_k = omni_slice_empty();                                                                            // | || [A.4.1] E_TGK   ||
  omni_slice_t tg_v = omni_slice_empty();                                                                            // | || [A.4.1] E_TGV   ||
  omni_slice_t sl_v = omni_slice_empty();                                                                            // | || [A.4.1] E_SLV   ||
  bool tag_ok = false;                                                                                               // | || [A.4.1] E_TGOK  ||
  const omnicode_scan_identity_source_t d_src = OMNI_SCAN_IDENTITY_SRC_DATA;                                         // | || [A.4.1] E_DSRC  ||
  omnicode_scan_identity_cfg_t *n_cfg = (omnicode_scan_identity_cfg_t *)OMNI_NULL;                                   // | || [A.4.1] E_NCF   ||
  omnicode_scan_identity_source_t *n_src = (omnicode_scan_identity_source_t *)OMNI_NULL;                             // | || [A.4.1] E_NSR   ||
  char r21_buf[OMNI_TABLET_VAULT_RECORD_BYTES * OMNI_SCAN_IDENTITY_PROBE_TABLET_ROWS];                               // | || [A.4.1] E_R21   ||
  char r11_buf[OMNI_TABLET_VAULT_RECORD_BYTES * OMNI_SCAN_IDENTITY_PROBE_TABLET_ROWS];                               // | || [A.4.1] E_R11   ||
  const size_t r21_len =                                                                                             // | || [A.4.1] E_L21A  ||
      omni_scan_identity_build_probe_tablet_(r21_buf, false, id_tb, sizeof(id_tb) - 1U);                             // | || [A.4.1] E_L21B  ||
  const size_t r11_len =                                                                                             // | || [A.4.1] E_L11A  ||
      omni_scan_identity_build_probe_tablet_(r11_buf, true, id_tb, sizeof(id_tb) - 1U);                              // | || [A.4.1] E_L11B  ||
  omnicode_data_identity_t out_a;                                                                                    // | || [A.4.1] E_OA    ||
  omnicode_data_identity_t out_b;                                                                                    // | || [A.4.1] E_OB    ||
  bool ev_ok = false;                                                                                                // | || [A.4.1] E_EVOK  ||
  bool gt_ok = false;                                                                                                // | || [A.4.1] E_GTOK  ||
  ev_ok = (omni_scan_identity_eval_pair(                                                                             // | || [A.4.1] EV_1A   ||
               &nom_cfg, id_tm, sizeof(id_tm) - 1U, r21_buf, r21_len, &out_a, &out_b)                                // | || [A.4.1] EV_1B   ||
           == OMNI_SCAN_IDENTITY_PROCEED)                                                                            // | || [A.4.1] EV_1C   ||
      && omni_data_identities_equal(&out_a, &out_b)                                                                  // | || [A.4.1] EV_1D   ||
      && (omni_scan_identity_eval_tablet(&nom_cfg, r11_buf, r11_len, &out_b)                                         // | || [A.4.1] EV_2A   ||
          == OMNI_SCAN_IDENTITY_PROCEED)                                                                             // | || [A.4.1] EV_2B   ||
      && (omni_scan_identity_eval_tablet(&no11_cfg, r11_buf, r11_len, &out_b)                                        // | || [A.4.1] EV_3A   ||
          == OMNI_SCAN_IDENTITY_ROLLBACK)                                                                            // | || [A.4.1] EV_3B   ||
      && (omni_scan_identity_eval_tablet(&no11_cfg, r21_buf, r21_len, &out_b)                                        // | || [A.4.1] EV_4A   ||
          == OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [A.4.1] EV_4B   ||
      && (omni_scan_identity_eval_toml(&part_cfg, part_tm, sizeof(part_tm) - 1U, &out_a)                             // | || [A.4.1] EV_5A   ||
          == OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [A.4.1] EV_5B   ||
      && !omni_data_identity_is_complete(&out_a)                                                                     // | || [A.4.1] EV_5C   ||
      && (omni_scan_identity_eval_pair(                                                                              // | || [A.4.1] EV_6A   ||
              &nrw_cfg, id_tm, sizeof(id_tm) - 1U, r21_buf, r21_len, &out_a, &out_b)                                 // | || [A.4.1] EV_6B   ||
          == OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [A.4.1] EV_6C   ||
      && (omni_scan_identity_eval_pair(                                                                              // | || [A.4.1] EV_7A   ||
              &nom_cfg, id_tm, sizeof(id_tm) - 1U, wx_buf, sizeof(wx_buf) - 1U, &out_a, &out_b)                      // | || [A.4.1] EV_7B   ||
          == OMNI_SCAN_IDENTITY_HALT);                                                                               // | || [A.4.1] EV_7C   ||
  gt_ok = (omni_scan_identity_triad_gate_core_(&nom_cfg, d_src, true, n_cfg, n_src)                                  // | || [A.4.1] GT_1A   ||
           == OMNI_SCAN_IDENTITY_PROCEED)                                                                            // | || [A.4.1] GT_1B   ||
      && (omni_scan_identity_triad_gate_core_(&no11_cfg, d_src, true, n_cfg, n_src)                                  // | || [A.4.1] GT_2A   ||
          == OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [A.4.1] GT_2B   ||
      && (omni_scan_identity_triad_gate_core_(&nrw_cfg, d_src, true, n_cfg, n_src)                                   // | || [A.4.1] GT_3A   ||
          == OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [A.4.1] GT_3B   ||
      && (omni_scan_identity_triad_gate_core_(                                                                       // | || [A.4.1] GT_4A   ||
              (const omnicode_scan_identity_cfg_t *)OMNI_NULL, d_src, true, n_cfg, n_src)                            // | || [A.4.1] GT_4B   ||
          == OMNI_SCAN_IDENTITY_AWAIT)                                                                               // | || [A.4.1] GT_4C   ||
      && (omni_scan_identity_triad_gate_core_(&nom_cfg, d_src, false, n_cfg, n_src)                                  // | || [A.4.1] GT_5A   ||
          == OMNI_SCAN_IDENTITY_HALT)                                                                                // | || [A.4.1] GT_5B   ||
      && (omni_scan_identity_buf_gate_core_(id_tm, sizeof(id_tm) - 1U, true)                                         // | || [A.4.1] GT_6A   ||
          == (int)OMNI_SCAN_IDENTITY_PROCEED)                                                                        // | || [A.4.1] GT_6B   ||
      && (omni_scan_identity_buf_gate_core_(r21_buf, r21_len, true)                                                  // | || [A.4.1] GT_7A   ||
          == (int)OMNI_SCAN_IDENTITY_PROCEED)                                                                        // | || [A.4.1] GT_7B   ||
      && (omni_scan_identity_buf_gate_core_(part_tm, sizeof(part_tm) - 1U, true)                                     // | || [A.4.1] GT_8A   ||
          == (int)OMNI_SCAN_IDENTITY_ROLLBACK)                                                                       // | || [A.4.1] GT_8B   ||
      && (omni_scan_identity_buf_gate_core_(wx_buf, sizeof(wx_buf) - 1U, true)                                       // | || [A.4.1] GT_9A   ||
          == (int)OMNI_SCAN_IDENTITY_HALT)                                                                           // | || [A.4.1] GT_9B   ||
      && (omni_scan_identity_buf_gate_core_(id_tm, sizeof(id_tm) - 1U, false)                                        // | || [A.4.1] GT_10A  ||
          == (int)OMNI_SCAN_IDENTITY_HALT);                                                                          // | || [A.4.1] GT_10B  ||
  tag_ok = omni_identity_scan_comment_tag(OMNI_SLICE_LIT("// || | @id demo.v1 |"), &tg_k, &tg_v)                     // | || [A.4.1] TG_1    ||
      && OMNI_SLICE_EQ_LIT(tg_k, "id") && OMNI_SLICE_EQ_LIT(tg_v, "demo.v1")                                         // | || [A.4.1] TG_2    ||
      && omni_identity_scan_comment_tag(OMNI_SLICE_LIT("#!omni @layer Track0"), &tg_k, &tg_v)                        // | || [A.4.1] TG_3    ||
      && OMNI_SLICE_EQ_LIT(tg_k, "layer") && OMNI_SLICE_EQ_LIT(tg_v, "Track0")                                       // | || [A.4.1] TG_4    ||
      && !omni_identity_scan_comment_tag(OMNI_SLICE_LIT("#!/bin/sh @id x"), &tg_k, &tg_v)                            // | || [A.4.1] TG_5    ||
      && omni_identity_scan_v2_seal(seal_doc, sizeof(seal_doc) - 1U, &sl_v)                                          // | || [A.4.1] TG_6    ||
      && OMNI_SLICE_EQ_LIT(sl_v, "OMNI-SEAL-V2:O:1234:5678")                                                         // | || [A.4.1] TG_7    ||
      && !omni_identity_scan_v2_seal(wx_buf, sizeof(wx_buf) - 1U, &sl_v);                                            // | || [A.4.1] TG_8    ||
  return OMNI_CATCH_OR(                                                                                              // | || [A.4.1] EDG_R1  ||
      ev_ok && gt_ok && tag_ok, OMNI_SCAN_IDENTITY_PROCEED, OMNI_SCAN_IDENTITY_ROLLBACK);                          // ==| || [A.4.1] EDG_RET ||
}                                                                                                                    // | || [A.4.1] END_EDG ||
// || | ---[ A.4.2: Four-Signal Quad & DAR Fault-Localization Table (DAR_MAP | 1-Layer-Up Consumer Seam) ]------------- | || [A.4.2] DAR_MAP ||
// || | SIGNALS: +1:CLEAR (0xF6 PROCEED) | 0:CATCH (0xF5 AWAIT) | -1:THROW (0xFB ROLLBACK) | NULL:TRIPWIRE (0xF3 HALT)  | || [A.4.2] SIG_QUD ||
// || | DAR_MAP 1: sec=A.1 | target=identity.h:O.3..4 | res=R20 | code=T0.F2B.IDENTITY.ERR_WX_LOCK_OR_SHEBANG | 0xF3    | || [A.4.2] DAR_VFY ||
// || | DAR_MAP 2: sec=A.2 | target=identity.h:B.1+B2 | res=R10 | code=T0.F2B.IDENTITY.ERR_VOID_OR_POISON_CFG | 0xFF    | || [A.4.2] DAR_VAL ||
// || | DAR_MAP 3: sec=A.3 | target=id.h:B.1..3 | res=R15 | code=T0.F2B.IDENTITY.ERR_TWIN_PARITY_DRIFT | 0xFB           | || [A.4.2] DAR_ASR ||
// || | DAR_MAP 4: sec=A.4 | target=scan+readers | res=R5 | code=T0.F2B.IDENTITY.ERR_IDENTITY_CAP_OOB | 0xF9            | || [A.4.2] DAR_EMR ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Proof Sheet Synthesis, Twin-Rail Clarity & Composite Arbiter (AUDIT --> CLOSING) | Z=0 PROOF ]-+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes sec1..sec4 via t4_meet(), Frontier-Tip Macro clarity (0x07) & live VALID/SOUND sheet.   | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Macro CPI- ground clarity (CLEAR/CATCH/THROW/TRIP) distinct from Micro -SI request control.   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - A.5.1 exposes si<->cpi transducers, macro_from_ground, single-hop Leaf 2 clarity & audit_verdict(). | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Twin-Rail Transducers, Frontier-Tip Macro CPI- Clarity & Composite Four-Section T4 Arbiter ]------- | || [A.5.1] ARBITER ||
/** @brief Translate a -SI scan identity control state into its CPI- clarity signal. */                              // | || [A.5.1] DOC_S2C ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_cpi_signal                                                  // | || [A.5.1] RET_S2C ||
omni_scan_identity_si_to_cpi(enum omnicode_scan_identity_status st) OMNI_NOEXCEPT {                                  // | || [A.5.1] FN_S2C  ||
  OMNI_CLEAR_IF(st == OMNI_SCAN_IDENTITY_PROCEED, OMNI_SCAN_IDENTITY_CPI_CLEAR);                                     // | || [A.5.1] S2C_CLR ||
  if (st == OMNI_SCAN_IDENTITY_AWAIT) { return OMNI_SCAN_IDENTITY_CPI_CATCH; }                                       // | || [A.5.1] S2C_CAT ||
  OMNI_THROW_IF(st == OMNI_SCAN_IDENTITY_ROLLBACK, OMNI_SCAN_IDENTITY_CPI_THROW);                                    // | || [A.5.1] S2C_THW ||
  return OMNI_SCAN_IDENTITY_CPI_TRIP;                                                                              // ==| || [A.5.1] S2C_TRP ||
}                                                                                                                    // | || [A.5.1] END_S2C ||
/** @brief Translate a CPI- clarity signal into its monotone -SI scan identity control value. */                     // | || [A.5.1] DOC_C2S ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [A.5.1] RET_C2S ||
omni_scan_identity_cpi_to_si(enum omnicode_scan_identity_cpi_signal sig) OMNI_NOEXCEPT {                             // | || [A.5.1] FN_C2S  ||
  OMNI_CLEAR_IF(sig == OMNI_SCAN_IDENTITY_CPI_CLEAR, OMNI_SCAN_IDENTITY_PROCEED);                                    // | || [A.5.1] C2S_PRD ||
  if (sig == OMNI_SCAN_IDENTITY_CPI_CATCH) { return OMNI_SCAN_IDENTITY_AWAIT; }                                      // | || [A.5.1] C2S_AWT ||
  OMNI_THROW_IF(sig == OMNI_SCAN_IDENTITY_CPI_THROW, OMNI_SCAN_IDENTITY_ROLLBACK);                                   // | || [A.5.1] C2S_RBK ||
  return OMNI_SCAN_IDENTITY_HALT;                                                                                  // ==| || [A.5.1] C2S_HLT ||
}                                                                                                                    // | || [A.5.1] END_C2S ||
/** @brief Project precomputed ground meet (s1 & s2 & s4) onto Macro CPI- clarity rail cleanly. */                   // | || [A.5.1] DOC_MFG ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_cpi_signal                                                  // | || [A.5.1] RET_MFG ||
omni_scan_identity_macro_from_ground(enum omnicode_scan_identity_status s_ground) OMNI_NOEXCEPT {                    // | || [A.5.1] FN_MFG  ||
  const bool injected = (OMNI_SCAN_IDENTITY_CFG_INJECTED > 0);                                                       // | || [A.5.1] MFG_INJ ||
  if ((s_ground == OMNI_SCAN_IDENTITY_PROCEED) && injected) {                                                        // | || [A.5.1] MFG_IF  ||
    return OMNI_SCAN_IDENTITY_CPI_CATCH;                                                                             // | || [A.5.1] MFG_CAT ||
  }                                                                                                                  // | || [A.5.1] MFG_EIF ||
  return omni_scan_identity_si_to_cpi(s_ground);                                                                   // ==| || [A.5.1] MFG_RET ||
}                                                                                                                    // | || [A.5.1] END_MFG ||
/** @brief Evaluate Frontier-Tip Macro clarity over sec1/sec2/sec4 & single-hop Leaf 2 (0x07). */                    // | || [A.5.1] DOC_MAC ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_cpi_signal                                                  // | || [A.5.1] RET_MAC ||
omni_scan_identity_macro_clarity(void) OMNI_NOEXCEPT {                                                               // | || [A.5.1] FN_MAC  ||
  const bool up_ok = ((uint32_t)OMNI_SCAN_VAULT_SEALED != 0U) && omni_scan_vault_is_ready();                         // | || [A.5.1] MAC_UP  ||
  enum omnicode_scan_identity_status s24;                                                                            // | || [A.5.1] MAC_24  ||
  enum omnicode_scan_identity_status s_ground;                                                                       // | || [A.5.1] MAC_GND ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_SCAN_IDENTITY_CPI_TRIP);                                                            // | || [A.5.1] MAC_TRP ||
  s24 = omni_scan_identity_t4_meet(                                                                                  // | || [A.5.1] MAC_C1  ||
      omni_scan_identity_sec2_never_fail(), omni_scan_identity_edge_probe());                                        // | || [A.5.1] MAC_C2  ||
  s_ground = omni_scan_identity_t4_meet(omni_scan_identity_sec1_always_pass(true), s24);                             // | || [A.5.1] MAC_CGN ||
  return omni_scan_identity_macro_from_ground(s_ground);                                                           // ==| || [A.5.1] MAC_RET ||
}                                                                                                                    // | || [A.5.1] END_MAC ||
/** @brief Combine all 4 scan identity proof sections & Twin-Rail ground via T4 meet-lattice. */                     // | || [A.5.1] DOC_VRD ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [A.5.1] RET_VRD ||
omni_scan_identity_audit_verdict(const omnicode_scan_identity_cfg_t *cfg) OMNI_NOEXCEPT {                            // | || [A.5.1] FN_VRD  ||
  const bool up_ok = ((uint32_t)OMNI_SCAN_VAULT_SEALED != 0U) && omni_scan_vault_is_ready();                         // | || [A.5.1] VRD_UP  ||
  enum omnicode_scan_identity_status s1;                                                                             // | || [A.5.1] VAR_S1  ||
  enum omnicode_scan_identity_status s2;                                                                             // | || [A.5.1] VAR_S2  ||
  enum omnicode_scan_identity_status s3;                                                                             // | || [A.5.1] VAR_S3  ||
  enum omnicode_scan_identity_status s4;                                                                             // | || [A.5.1] VAR_S4  ||
  enum omnicode_scan_identity_cpi_signal macro_cpi;                                                                  // | || [A.5.1] VAR_MC  ||
  OMNI_TRIPWIRE_GATE(up_ok, OMNI_SCAN_IDENTITY_HALT);                                                                // | || [A.5.1] VRD_TRP ||
  s1 = omni_scan_identity_sec1_always_pass(true);                                                                    // | || [A.5.1] RUN_S1  ||
  s2 = omni_scan_identity_sec2_never_fail();                                                                         // | || [A.5.1] RUN_S2  ||
  s3 = omni_scan_identity_triad_gate_core_(                                                                          // | || [A.5.1] RUN_S3A ||
      cfg, OMNI_SCAN_IDENTITY_SRC_DATA, s2 == OMNI_SCAN_IDENTITY_PROCEED,                                            // | || [A.5.1] RUN_S3B ||
      (omnicode_scan_identity_cfg_t *)OMNI_NULL, (omnicode_scan_identity_source_t *)OMNI_NULL);                      // | || [A.5.1] RUN_S3C ||
  s4 = omni_scan_identity_edge_probe();                                                                              // | || [A.5.1] RUN_S4  ||
  macro_cpi = omni_scan_identity_macro_from_ground(                                                                  // | || [A.5.1] RUN_MC1 ||
      omni_scan_identity_t4_meet(s1, omni_scan_identity_t4_meet(s2, s4)));                                           // | || [A.5.1] RUN_MC2 ||
  return omni_scan_identity_t4_meet(omni_scan_identity_cpi_to_si(macro_cpi), s3);                                  // ==| || [A.5.1] MEET_2  ||
}                                                                                                                    // | || [A.5.1] END_VRD ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [A.5] ASM_END   ||
// || | PROOF_SHEET: SEC1_ALWAYS_PASS=+1:CLEAR | SEC2_NEVER_FAIL=+1:CLEAR | SEC3_ASSERTIONS=+1:CLEAR | SEC4=+1:CLEAR    | || [A.5] PS_SECS   ||
// || | PROOF_SHEET: VALIDITY=VALID | SOUNDNESS=SOUND | ESCALATIONS=NONE | T4_VERDICT=+1:PROCEED                        | || [A.5] PS_STATE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Dual WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Tests valid twin name cards, ROOM 1.1 fallback, missing fields & hostile #! scripts    : || [A.6] HUMAN     ||
// ||   :   before letting higher modules trust a single schema identity, leaving caller records clean on any fault.    : || [A.6] HUMAN+    ||
// ||   : For Systems Programmers & Architects: Live Leaf 3 [SCAN] 4x4 state-machine bench pinning 10 static asserts,   : || [A.6] ENGINE    ||
// ||   :   1 compile-time OMNI_TRIPWIRE, active 4-Signal Quad gating, single-hop Leaf 2 clarity & DAR_MAP pointers.    : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=c_header | domain=scan | subsystems=3 | archetype=c_header_abi                          : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=11 | self_audit=true            : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ signal_triad=true | t4_tripwires=true | t4_conditions=true | four_sections=true              : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ live_assertions=true | proof_sheet=true | dar_table=true | bounds_checked=true               : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ dar_cell=true | zero_heap=true | non_destructive=true | no_leak=true | omni_null=true        : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ signal_quad=true                                                                             : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] OUTPUT PORT & TWIN-RAIL GATE | AUDIT --> CLOSING | Leaf 3 Baton    | [Z:+1] CLOSING || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] Sandwich & Flight Card | [C.2] Safe-Stop | [C.3] Record | [C.4] Commit | [C.5]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX & Form-Aware Port Map (class=c_header | C.0 -> C.1..C.5 | AUDIT --> CLOSING) | Z=0 MAP ]-+ || [C.0] INDEX     ||
// || | - [class]  c_header : Freestanding C99..C23 + C++11..23 + ASM Leaf 3 closing port (0x08 baton -> 0x0F scan.h).  | || [C.0] HOST_CLS  ||
// || | - [C.1]    [PLAY] [EXEC] Sandwich & Flight Card : Emits 20B Flight Card, gates execute() via Block 4, is_ready. | || [C.0] ITEM_1    ||
// || | - [C.2]    [PROJECT]     Safe-Stop & Twin Rails : 4 T4 exits, Macro CPI- <-> Micro -SI & Closing<--Audit<--Body.| || [C.0] ITEM_2    ||
// || | - [C.3]    [RECORD]      Proof Card & Closures  : PROOF_CARD, HEADER_ID/SEALED latches & extern "C" closure.    | || [C.0] ITEM_3    ||
// || | - [C.4]    [COMMIT]      Commit Gate & Contract : Z=-1 Commit Law (pass_on/rest only) & @closing_contract.      | || [C.0] ITEM_4    ||
// || | - [C.5]    [WITNESS]     WHY, 4 Witnesses & Key : Dual WHY, 4 Twin-Rail witnesses, 3rd Key & EOF #endif guard.  | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Scan Identity Execution & 20B Flight Card | Z=0 EXECUTION ]--------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes the 20B Flight Card, gates execute() through Block 4, and proves readiness via is_ready.| || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures cumulative baton 0x0F passes only after verified twin parity & Leaf 2 (0x07) clear.         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - C.1.1 checks Leaf 2 once (covering 0x07->0x03->0x01->0x07->0xFF), runs sec1..sec4 & emits 0x0F.     | || [C.1] DOC_HOW   ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.1] NO_ASM    ||
// || | ---[ C.1.1: Live 20B Flight-Card Synthesis, Sandwich-Effect Execution Gate & Readiness Probe ]----------------- | || [C.1.1] EXEC    ||
/** @brief Single-pass Leaf 3 Flight Card synthesizer returning resolved cfg/src (1x resolve). */                    // | || [C.1.1] DOC_FCR ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [C.1.1] RET_FCR ||
omni_scan_identity_flight_card_resolved_(                                                                            // | || [C.1.1] FN_FCR1 ||
    const omnicode_scan_identity_cfg_t *cfg,                                                                         // | || [C.1.1] FN_FCR2 ||
    omnicode_scan_identity_source_t caller_src,                                                                      // | || [C.1.1] FN_FCRS ||
    omnicode_scan_identity_flight_card_t *OMNI_RESTRICT out_card,                                                    // | || [C.1.1] FN_FCR3 ||
    omnicode_scan_identity_cfg_t *OMNI_RESTRICT out_res,                                                             // | || [C.1.1] FN_FCR4 ||
    omnicode_scan_identity_source_t *OMNI_RESTRICT out_src                                                           // | || [C.1.1] FN_FCR5 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCR6 ||
  omnicode_scan_identity_cfg_t res_cfg = OMNI_SCAN_IDENTITY_DEFAULT_CFG;                                             // | || [C.1.1] RES_CF  ||
  omnicode_scan_identity_source_t res_src = OMNI_SCAN_IDENTITY_SRC_FALLBACK;                                         // | || [C.1.1] RES_SR  ||
  const bool up_ok = ((uint32_t)OMNI_SCAN_VAULT_SEALED != 0U) && omni_scan_vault_is_ready();                         // | || [C.1.1] UP_OK   ||
  enum omnicode_scan_identity_status s1;                                                                             // | || [C.1.1] VAR_S1  ||
  enum omnicode_scan_identity_status s2;                                                                             // | || [C.1.1] VAR_S2  ||
  enum omnicode_scan_identity_status s3;                                                                             // | || [C.1.1] VAR_S3  ||
  enum omnicode_scan_identity_status s4;                                                                             // | || [C.1.1] VAR_S4  ||
  enum omnicode_scan_identity_cpi_signal macro_cpi;                                                                  // | || [C.1.1] VAR_MC  ||
  enum omnicode_scan_identity_status macro_st;                                                                       // | || [C.1.1] VAR_MS  ||
  enum omnicode_scan_identity_status final_st;                                                                       // | || [C.1.1] VAR_FN  ||
  uint8_t commit_ok = 0U;                                                                                            // | || [C.1.1] VAR_CM  ||
  uint8_t baton_mask = 0U;                                                                                           // | || [C.1.1] VAR_BT  ||
  s1 = omni_scan_identity_sec1_always_pass(true);                                                                    // | || [C.1.1] RUN_S1  ||
  s2 = omni_scan_identity_sec2_never_fail();                                                                         // | || [C.1.1] RUN_S2  ||
  s3 = omni_scan_identity_triad_gate_core_(                                                                          // | || [C.1.1] RUN_S3A ||
      cfg, caller_src, s2 == OMNI_SCAN_IDENTITY_PROCEED, &res_cfg, &res_src);                                        // | || [C.1.1] RUN_S3B ||
  s4 = omni_scan_identity_edge_probe();                                                                              // | || [C.1.1] RUN_S4  ||
  macro_cpi = OMNI_CATCH_OR(                                                                                         // | || [C.1.1] RUN_MC1 ||
      up_ok,                                                                                                         // | || [C.1.1] RUN_MC2 ||
      omni_scan_identity_macro_from_ground(                                                                          // | || [C.1.1] RUN_MC3 ||
          omni_scan_identity_t4_meet(s1, omni_scan_identity_t4_meet(s2, s4))),                                       // | || [C.1.1] RUN_MC4 ||
      OMNI_SCAN_IDENTITY_CPI_TRIP);                                                                                  // | || [C.1.1] RUN_MC5 ||
  macro_st = omni_scan_identity_cpi_to_si(macro_cpi);                                                                // | || [C.1.1] C2S_MC  ||
  final_st = OMNI_CATCH_OR(                                                                                          // | || [C.1.1] TWIN_M1 ||
      up_ok, omni_scan_identity_t4_meet(macro_st, s3), OMNI_SCAN_IDENTITY_HALT);                                     // | || [C.1.1] TWIN_M2 ||
  if (out_card == OMNI_NULL) {                                                                                       // | || [C.1.1] NUL_IF  ||
    return omni_scan_identity_t4_meet(final_st, OMNI_SCAN_IDENTITY_ROLLBACK);                                        // | || [C.1.1] NUL_RB  ||
  }                                                                                                                  // | || [C.1.1] NUL_EN  ||
  if (up_ok && (final_st >= OMNI_SCAN_IDENTITY_AWAIT)) {                                                             // | || [C.1.1] OK_IF   ||
    commit_ok = 1U;                                                                                                  // | || [C.1.1] SET_CM  ||
    baton_mask = (uint8_t)OMNI_SCAN_IDENTITY_CUMULATIVE_MASK;                                                        // | || [C.1.1] SET_BT  ||
    if (out_res != OMNI_NULL) { *out_res = res_cfg; }                                                                // | || [C.1.1] WR_RES  ||
    if (out_src != OMNI_NULL) { *out_src = res_src; }                                                                // | || [C.1.1] WR_SRC  ||
  }                                                                                                                  // | || [C.1.1] OK_EN   ||
  out_card->interface_rev = (uint32_t)OMNI_SCAN_IDENTITY_INTERFACE_REV;                                              // | || [C.1.1] ST_REV  ||
  out_card->core_fields = (uint8_t)OMNI_SCAN_IDENTITY_CORE_FIELDS;                                                   // | || [C.1.1] ST_CFD  ||
  out_card->primary_block = (uint8_t)OMNI_SCAN_IDENTITY_PRIMARY_BLOCK;                                               // | || [C.1.1] ST_PBK  ||
  out_card->mode_mask = res_cfg.mode_mask;                                                                           // | || [C.1.1] ST_MOD  ||
  out_card->require_complete = res_cfg.require_complete;                                                             // | || [C.1.1] ST_REQ  ||
  out_card->allow_room11 = res_cfg.allow_room11;                                                                     // | || [C.1.1] ST_R11  ||
  out_card->upstream_mask = (uint8_t)OMNI_SCAN_IDENTITY_UPSTREAM_VAULT_MASK;                                         // | || [C.1.1] ST_UPM  ||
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
/** @brief Populate Leaf 3 20B Flight Card with explicit 2-bit provenance mask (0..3). */                            // | || [C.1.1] DOC_FCF ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [C.1.1] RET_FCF ||
omni_scan_identity_flight_card_from(                                                                                 // | || [C.1.1] FN_FCF1 ||
    const omnicode_scan_identity_cfg_t *cfg,                                                                         // | || [C.1.1] FN_FCF2 ||
    omnicode_scan_identity_source_t caller_src,                                                                      // | || [C.1.1] FN_FCF3 ||
    omnicode_scan_identity_flight_card_t *OMNI_RESTRICT out_card                                                     // | || [C.1.1] FN_FCF4 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FCF5 ||
  return omni_scan_identity_flight_card_resolved_(                                                                   // | || [C.1.1] FCF_DL1 ||
      cfg, caller_src, out_card,                                                                                     // | || [C.1.1] FCF_DL2 ||
      (omnicode_scan_identity_cfg_t *)OMNI_NULL, (omnicode_scan_identity_source_t *)OMNI_NULL);                    // ==| || [C.1.1] FCF_DL3 ||
}                                                                                                                    // | || [C.1.1] END_FCF ||
/** @brief Populate Leaf 3 20B Flight Card joining Macro CPI- clarity, Micro -SI & Leaf 2. */                        // | || [C.1.1] DOC_FC  ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status omni_scan_identity_flight_card(                      // | || [C.1.1] FN_FC1  ||
    const omnicode_scan_identity_cfg_t *cfg,                                                                         // | || [C.1.1] FN_FC2  ||
    omnicode_scan_identity_flight_card_t *OMNI_RESTRICT out_card                                                     // | || [C.1.1] FN_FC3  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_FC4  ||
  return omni_scan_identity_flight_card_from(cfg, OMNI_SCAN_IDENTITY_SRC_DATA, out_card);                          // ==| || [C.1.1] FC_DL1  ||
}                                                                                                                    // | || [C.1.1] END_FC  ||
/** @brief Sandwich-Effect closing gate with explicit 2-bit provenance mask (0..3). */                               // | || [C.1.1] DOC_EXF ||
OMNI_NODISCARD static inline enum omnicode_scan_identity_status                                                      // | || [C.1.1] RET_EXF ||
omni_scan_identity_execute_from(                                                                                     // | || [C.1.1] FN_EXF1 ||
    const omnicode_scan_identity_cfg_t *cfg,                                                                         // | || [C.1.1] FN_EXF2 ||
    omnicode_scan_identity_source_t caller_src,                                                                      // | || [C.1.1] FN_EXF3 ||
    omnicode_scan_identity_cfg_t *OMNI_RESTRICT out_cfg,                                                             // | || [C.1.1] FN_EXF4 ||
    omnicode_scan_identity_source_t *OMNI_RESTRICT out_src,                                                          // | || [C.1.1] FN_EXF5 ||
    omnicode_scan_identity_flight_card_t *OMNI_RESTRICT out_card                                                     // | || [C.1.1] FN_EXF6 ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EXF7 ||
  omnicode_scan_identity_flight_card_t card;                                                                         // | || [C.1.1] EX_CRD  ||
  omnicode_scan_identity_cfg_t res_cfg = OMNI_SCAN_IDENTITY_DEFAULT_CFG;                                             // | || [C.1.1] EX_RCF  ||
  omnicode_scan_identity_source_t res_src = OMNI_SCAN_IDENTITY_SRC_FALLBACK;                                         // | || [C.1.1] EX_RSR  ||
  const enum omnicode_scan_identity_status card_st =                                                                 // | || [C.1.1] EX_BL1  ||
      omni_scan_identity_flight_card_resolved_(cfg, caller_src, &card, &res_cfg, &res_src);                          // | || [C.1.1] EX_BL2  ||
  enum omnicode_scan_identity_status final_st;                                                                       // | || [C.1.1] EX_FST  ||
  if (out_cfg == OMNI_NULL) {                                                                                        // | || [C.1.1] EX_NUL  ||
    const bool was_halt = (card.micro_si == (int8_t)OMNI_SCAN_IDENTITY_HALT);                                        // | || [C.1.1] EX_WHL  ||
    final_st = omni_scan_identity_t4_meet(card_st, OMNI_SCAN_IDENTITY_ROLLBACK);                                     // | || [C.1.1] EX_NRB  ||
    card.micro_si = (int8_t)OMNI_CATCH_OR(                                                                           // | || [C.1.1] EX_NM1  ||
        was_halt, OMNI_SCAN_IDENTITY_HALT, OMNI_SCAN_IDENTITY_ROLLBACK);                                             // | || [C.1.1] EX_NM2  ||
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
OMNI_NODISCARD static inline enum omnicode_scan_identity_status omni_scan_identity_execute(                          // | || [C.1.1] FN_EX1  ||
    const omnicode_scan_identity_cfg_t *cfg,                                                                         // | || [C.1.1] FN_EX2  ||
    omnicode_scan_identity_cfg_t *OMNI_RESTRICT out_cfg,                                                             // | || [C.1.1] FN_EX3  ||
    omnicode_scan_identity_source_t *OMNI_RESTRICT out_src,                                                          // | || [C.1.1] FN_EX4  ||
    omnicode_scan_identity_flight_card_t *OMNI_RESTRICT out_card                                                     // | || [C.1.1] FN_EX5  ||
) OMNI_NOEXCEPT {                                                                                                    // | || [C.1.1] FN_EX6  ||
  return omni_scan_identity_execute_from(                                                                            // | || [C.1.1] EX_DL1  ||
      cfg, OMNI_SCAN_IDENTITY_SRC_DATA, out_cfg, out_src, out_card);                                               // ==| || [C.1.1] EX_DL2  ||
}                                                                                                                    // | || [C.1.1] END_EX  ||
/** @brief Live Block 5 readiness probe proving Leaf 3 Flight Card commits baton 0x0F cleanly. */                    // | || [C.1.1] DOC_RDY ||
OMNI_NODISCARD static inline bool omni_scan_identity_is_ready(void) OMNI_NOEXCEPT {                                  // | || [C.1.1] FN_RDY  ||
  const omnicode_scan_identity_cfg_t act_cfg = OMNI_SCAN_IDENTITY_DEFAULT_CFG;                                       // | || [C.1.1] RDY_CF  ||
  omnicode_scan_identity_flight_card_t card;                                                                         // | || [C.1.1] RDY_CD  ||
  const enum omnicode_scan_identity_status st = omni_scan_identity_flight_card(&act_cfg, &card);                     // | || [C.1.1] RDY_GO  ||
  return (st >= OMNI_SCAN_IDENTITY_AWAIT)                                                                            // | || [C.1.1] RDY_OK1 ||
      && (card.core_fields == (uint8_t)OMNI_SCAN_IDENTITY_CORE_FIELDS)                                               // | || [C.1.1] RDY_OK2 ||
      && (card.primary_block == (uint8_t)OMNI_SCAN_IDENTITY_PRIMARY_BLOCK)                                           // | || [C.1.1] RDY_OK3 ||
      && (card.commit_ok != 0U)                                                                                      // | || [C.1.1] RDY_OK4 ||
      && (card.baton_mask == (uint8_t)OMNI_SCAN_IDENTITY_CUMULATIVE_MASK);                                         // ==| || [C.1.1] RDY_OK5 ||
}                                                                                                                    // | || [C.1.1] END_RDY ||
// || | ---[ C.1.2: [OMITTED] External Translation-Unit Prototypes (Pure Header-Only Leaf 3 ABI) ]--------------------- | || [C.1.2] OMITTED ||
// || | [OMITTED] include/bedrock/ exports 100% freestanding header-only contracts (zero .c library translation units). | || [C.1.2] NOTE    ||
#endif /* !__ASSEMBLER__ */                                                                                          // | || [C.1] ASM_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4-Position T4 Switch & Twin/Triple-Rail Projection | Z=0 SAFE_STOP ]---------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects all 4 safe-stop T4 exits and couples Macro CPI- clarity with Micro -SI execution control.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Lets CPI- (CLEAR/CATCH/THROW/TRIP) read -SI (PROCEED/AWAIT/ROLLBACK/HALT) without 1:1 literalism.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - C.2.1 maps every T4 exit; C.2.2 locks double_rail CPI-<->-SI & triple_rail Closing<--Audit<--Body.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Four T4 Safe-Stop Exit Positions (Macro CPI- : Micro -SI) ]---------------------------------------- | || [C.2.1] T4_POS  ||
// || | - proceed_pos1  : +1:PROCEED  ( CLEAR:+1 : PROCEED:+1 -> 0x0F complete twin identity & Leaf 2 OK; baton 0x0F )  | || [C.2.1] POS_1   ||
// || | - await_0       : 0:AWAIT     ( CLEAR:+1 | CATCH:0 : AWAIT:0 -> fallback, partial or ROOM 2.1 strict; baton 0F )| || [C.2.1] POS_2   ||
// || | - rollback_neg1 : -1:ROLLBACK ( CLEAR:+1 | THROW:-1 : ROLLBACK:-1 -> incomplete, overflow or twin drift; b=0 )  | || [C.2.1] POS_3   ||
// || | - halt_null     : NULL:HALT   ( TRIP:-2 : HALT:-2 -> WX_LOCK off, void, #! shebang or Leaf 2 0x07 breach )      | || [C.2.1] POS_4   ||
// || | ---[ C.2.2: Double-Rail (CPI- <-> -SI) & Triple-Rail Reverse Walk (Closing <-- Audit <-- Body) ]--------------- | || [C.2.2] RAILS   ||
// || | - double_rail : Macro CPI- (+1:CLEAR/0:CATCH/-1:THROW/NULL:TRIP) <-> Micro -SI (+1:PROCEED..NULL:HALT) via meet.| || [C.2.2] DBL_RL  ||
// || | - triple_rail : Closing <-- Audit <-- Body reverse-walk halts at Block 1/2 Static Hemisphere X ruler on faults. | || [C.2.2] TRP_RL  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Proof Card, Identity & Seal Latches, and Polyglot Closure | Z=0 RECORD ]----------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Binds Block 4 A.5 Proof Sheet into PROOF_CARD, exports Leaf 3 seal macros, and closes extern "C".   | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives scan.h, Floor 5 readers & ASM TUs verifiable identity and clean C++ linkage closure.          | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - C.3.1 pins PROOF_CARD + ASM-safe HEADER_ID/SEALED macros; C.3.2 closes O.2 extern "C" under !ASM.   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Bound Proof Card, Header Identity Macro & Completion Latch ]--------------------------------------- | || [C.3.1] CARD    ||
// || | PROOF_CARD: SUBSYSTEMS=[B.1, B.2, B.3] | PROOF_SHEET_REF=Block 4 A.5 (VALID+SOUND)                              | || [C.3.1] PC_REF  ||
// || | PROOF_CARD: T4_STATE=+1:PROCEED | FLIGHT_CARD=20B | BATONS=[scan.h, readers/tablet.h, readers/, identity.rs]    | || [C.3.1] PC_BAT  ||
/** @brief Canonical Track 0 Floor 2B Leaf 3 identity seal matching Block 1 @id. */                                  // | || [C.3.1] DOC_ID  ||
#define OMNI_SCAN_IDENTITY_HEADER_ID "omnicode.track0.bedrock.scan.identity.h"                                       // | || [C.3.1] SEAL_ID ||
/** @brief Compile-time Floor 2B Leaf 3 Block 5 completion latch (1 = sealed, ASM-safe). */                          // | || [C.3.1] DOC_SL  ||
#define OMNI_SCAN_IDENTITY_SEALED OMNI_U_CONST(1)                                                                  // ==| || [C.3.1] SEALED  ||
// || | ---[ C.3.2: Polyglot Extern-C Closure (!__ASSEMBLER__ & __cplusplus) ]----------------------------------------- | || [C.3.2] CPP_ASM ||
#ifndef __ASSEMBLER__                                                                                                // | || [C.3.2] NO_ASM  ||
#ifdef __cplusplus                                                                                                   // | || [C.3.2] CPP_IF  ||
}                                                                                                                    // | || [C.3.2] CPP_CL  ||
#endif /* __cplusplus */                                                                                             // | || [C.3.2] CPP_EN  ||
#endif /* !__ASSEMBLER__ */                                                                                        // ==| || [C.3.2] ASM_END ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// ||   + - [ C.4: [COMMIT] Commit Gate Law & @closing_contract | Z=-1 SANCTUARY ] - - - - - - - - - - - - - - - - - - -+ || [C.4] COMMIT    ||
// ||   : Commit Law: Commits caller sinks and passes cumulative baton 0x0F strictly on pass_on (+1) or rest (0:AWAIT). : || [C.4] LAW_1     ||
// ||   :   Refuses -1:ROLLBACK and locks NULL:HALT (-2) with baton 0x00 and zero mutation of caller output memory.     : || [C.4] LAW_2     ||
// ||   : @closing_contract class=c_header | archetype=operational | role=header_abi | seal_macro=true                  : || [C.4] CONTRACT  ||
// ||   : @closing_contract+ readiness_probe=true | module_id=true | guard_close=true | extern_c_close=true             : || [C.4] CONTRACT+ ||
// ||   : @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                 : || [C.4] CONTR_3   ||
// ||   : @closing_contract+ proof_bound=true | lifecycle=inline_exec | commit_mode=pass_on | witness_states=4          : || [C.4] CONTR_4   ||
// ||   : @closing_contract+ third_key=true | zero_heap=true | omni_null=true | flight_card=true | no_leak=true         : || [C.4] CONTR_5   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.4] FLOOR     ||
// ||   + - [ C.5: [WITNESS] Dual WHY, 4 Twin-Rail Witnesses & Triadic 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : WHY Everyday Builders: Packs a 20-byte Flight Card proving twin TOML and stone tablet name cards agree word   : || [C.5] HUMAN     ||
// ||   :   for word without scribbling on caller memory on failure before handing Leaf 3's 0x0F baton to scan.h.       : || [C.5] HUMAN+    ||
// ||   : WHY Systems Programmers & Architects: Executes Sandwich-Effect C.1 gating (Closing -> Audit -> Body) across   : || [C.5] ENGINE    ||
// ||   :   single-hop Leaf 2 (0x07) readiness, exporting HEADER_ID/SEALED and closing extern "C" cleanly at EOF.       : || [C.5] ENGINE+   ||
// ||   : witness_proceed  : +1:PROCEED  -- CLEAR:PROCEED; 0x0F complete twin identity & Leaf 2 clear, baton 0x0F sent. : || [C.5] WIT_PRD   ||
// ||   : witness_await    : 0:AWAIT     -- CLEAR:AWAIT or CATCH:AWAIT; fallback, partial, or ROOM 2.1-only policy rest.: || [C.5] WIT_AWT   ||
// ||   : witness_rollback : -1:ROLLBACK -- CLEAR/THROW:ROLLBACK; incomplete, cap overflow, drift, or null sink refused.: || [C.5] WIT_RBK   ||
// ||   : witness_halt     : NULL:HALT   -- TRIP:HALT; WX_LOCK off, void, #! shebang, or Leaf 2 0x07 breach locked.     : || [C.5] WIT_HLT   ||
// ||   : @scripture_third_key Isaiah 38:10 (open:WEB) [C75.179[+-0++]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "I said, In the middle of my life I go into the gates of Sheol. I am deprived of the residue of my years."  : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
#endif /* OMNICODE_TRACK0_BEDROCK_SCAN_IDENTITY_H */
