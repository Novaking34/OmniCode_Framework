// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B JSONC Auditor Scan Leaf         | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, std-only zero_deps chassis, seams & laws. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/auditors/languages/traditional/jsonc/scan.rs                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.jsonc.scan                    | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.jsonc                                  | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0400`) - JSONC String-Safe Comment Stripper & Open-Border Scanner (`0x02`)   | || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-27                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-27                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B JSONC Capsule)                        | || [M.4] SYSTEM    ||
// || | @role          Strip `//` & `/*...*/` Outside JSON Strings Preserving Line Numbers & Detect Side-Wall Drift     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B JSONC Scan Leaf)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) string-preserving comment stripper feeding strict RFC-8259 parser in `json::scan`           | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) Line-Preserving Strip | MAX=All JSONC Configs      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: jsonc/mod.rs | below: jsonc/types.rs + Rungs 1..6 (`0x007F`) | out: jsonc/verify.rs      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Preserves `"https://..."` in strings and keeps LF offsets identical for diagnostics.          | || [M.6] INVAR 2   ||
// || |                3. Detects unclosed `/*` comments, stray closed side walls (`// ||`), and `<= 100`-col width.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Chronicles 16:11                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "And, behold, the acts of Asa, first and last, lo, they are written in the book of the kings of Judah and   : || [Z:-1] KJV_TXT  ||
// ||   :    Israel."                                                                                                   : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Jeremiah 51:60                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "Jeremiah wrote in a book all the evil that should come on Babylon, even all these words that are written   : || [Z:-1] WEB_TXT  ||
// ||   :    concerning Babylon."                                                                                       : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C47.99[0-+--]] (2 Chronicles 16:11) | [C83.103[0-+00]] (Jeremiah 51:60) dual-witness anchor   : || [Z:-1] ANCHOR   ||
// ||   : @principle     String-safe JSONC stripping preserves every exact line coordinate before RFC-8259 checking     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:551bbd8f68a0c5b1a83e9059:50b3a27a9d17f208f9f3227ed3dd1453263baaf0b6008634      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Safely strips `//` and `/*...*/` comments from `.jsonc` configs without damaging     : || [M.8] HUMAN     ||
// ||   :     URLs inside quotes or shifting line numbers when reporting syntax errors.                                 : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_jsonc_content()` & `strip_jsonc_comments_preserving_lines()`  : || [M.8] INTERMED  ||
// ||   :     producing `JsoncScanOutcome` cleanly for `jsonc::verify`.                                                 : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B JSONC scan leaf (`0x02`) strictly downward over               : || [M.8] ENGINE    ||
// ||   :     `jsonc::types` (`0x01`) and Rungs `1..6` (`0x007F`), enforcing line-exact comment erasure.                : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, JSONC scanner contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.     : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | JSONC Scanner & PODs              | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `jsonc::scan`.             | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : `jsonc::types` + `json::scan::parse_rfc8259_strict` (strict DAG).          | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `JSONC_SCAN_INTERFACE_REV`, `JSONC_SCAN_BATON_BIT` (`0x02`) & module ID.   | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     C-ABI PODs       : 12B `JsoncScanFlightCard` & 16B `JsoncScanProofSheet`.                     | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining string-safe `//` stripping & JSON parse.   | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::jsonc::scan`.                    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming scope, DAR codes (`1101..1104`), and string-safe stripping.         | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `jsonc::scan` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Pure read-only string-aware JSONC comment stripper and inside-root open-border scanner leaf
 * (`traditional::jsonc::scan`, leaf baton `0x02`).
 *
 * # Purpose
 * Strips unquoted single-line `//` comments while preserving exact line numbers and quoted URLs
 * (`"https://..."`), flags root-brace framing faults, forbidden block comments, right walls,
 * width overflows, and synthetic `"block_*"` keys, and delegates the stripped buffer to
 * `json::scan::parse_rfc8259_strict` to produce `JsoncScanOutcome`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1101 | Tryte5 244/0xF4 Rollback]`: Pre-root/post-root trivia or block comments.
 * - `[E-LANG-1102 | Tryte5 244/0xF4 Rollback]`: Stripped RFC-8259 JSON syntax failure.
 * - `[E-LANG-1103 | Tryte5 244/0xF4 Rollback]`: Right wall, synthetic block key, width, secret.
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Scanner self-audit or Commit Law fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `json::scan::parse_rfc8259_strict` and `jsonc::types` helpers & seals.                      | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (`json` `0x0200` -> `jsonc::scan`) with zero duplicate parsers.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `json::scan` & `jsonc::types` Imports ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use super::super::json::scan::{JSON_SCAN_SEALED, parse_rfc8259_strict};                                              // | || [O.2] USE_JS    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    JSONC_TYPES_SEALED, JsoncLeafStatus, JsoncScanOutcome, is_jsonc_v2_seal_exempt_line,                             // | || [O.2] USE_TY1   ||
    is_synthetic_block_key,                                                                                          // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and `JSONC_SCAN_MODULE_ID`.                                         | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlock (`JSONC_TYPES_SEALED == 1` & `JSON_SCAN_SEALED == 1`) in Block 4.        | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x02` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::jsonc::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_jsonc_scan_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const JSONC_SCAN_INTERFACE_REV: u32 = 5;                                                                       // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule earned baton bit owned by `jsonc::scan` (`0x02`, Bit 1).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` OR'd with `types` (`0x01`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Refused when self-audit fails.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const JSONC_SCAN_BATON_BIT: u32 = 0x02;                                                                        // ==| || [PIN] BATON=02  ||
/**
 * Canonical dot-separated module identity for `traditional::jsonc::scan`.
 *
 * # Value & Invariants
 * Non-empty static string matching Block 1 `@id`.
 *
 * # Diagnostic & DAR Codes
 * Checked non-empty at compile time in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const JSONC_SCAN_MODULE_ID: &str =                                                                               // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.jsonc.scan";                               // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Fixed 12B/16B C-ABI Flight Card & Proof Sheet PODs | Z=0 DATA ]----------------------------------------+ || [O.4] DATA      ||
// || | DOC: WHAT - Declares exact 12B `JsoncScanFlightCard` and 16B `JsoncScanProofSheet` C-ABI PODs.                  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Allows `jsonc/mod.rs` to verify `jsonc::scan` in O(1) without redundant scan passes.                | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-padding `#[repr(C)]` structs locked by compile-time `size_of` calipers in Block 4 `A.1`.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet C-ABI PODs ([STD]) ]--------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `JsoncScanFlightCard` & `JsoncScanProofSheet` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `jsonc::scan` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x02` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `1104` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`2`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct JsoncScanFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x02` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `1104` on self-audit halt).
     */                                                                                                              // | || [O.4] FC_F2     ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR       ||
    /**
     * Macro CPI- rail ground clarity (`+1` clear, `-2` trip).
     */                                                                                                              // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /**
     * Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`).
     */                                                                                                              // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /**
     * Leaf ordinal inside the JSONC capsule (`2` for `scan`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `jsonc::scan` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `1104` (`E-LANG-1104`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 1104`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct JsoncScanProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `1104` (`E-LANG-1104`).
     */                                                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /**
     * Section 1 static ABI caliper verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /**
     * Section 2 runtime self-audit verdict (`+1` or `-2`).
     */                                                                                                              // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /**
     * Section 3 triad gate verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /**
     * Section 4 emergent leaf readiness verdict (`+1`, `0`, `-1`, or `-2`).
     */                                                                                                              // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /**
     * Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED).
     */                                                                                                              // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /**
     * Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND).
     */                                                                                                              // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /**
     * Monotone meet (`min`) across `sec1_verify..sec4_emerge`.
     */                                                                                                              // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /**
     * Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Strips `//` comments safely without damaging URLs or globs inside JSONC strings.       : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Preserves exact 1-based line numbers across comment stripping and delegates      : || [O.5] INTERMED  ||
// ||   :   strict validation directly to `json::scan::parse_rfc8259_strict`.                                           : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSONC scanner leaf (`0x02`) interlocking downward on `0x01`     : || [O.5] ENGINE    ||
// ||   :   and `json::scan` inside Static Hemisphere X ahead of Block 3 lexical loops.                                 : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | JSONC Comment Stripper & Scanner          | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Stripper | [B.2] Source Scanner | [B.3] Status Gate | [B.4] Contract          || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Comment Stripper   : `strip_jsonc_line_comments` preserving lines & string URLs.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Source Scanner     : `scan_jsonc_source` delegating to `parse_rfc8259_strict`.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [MIN/REQ] Leaf Status Gate   : `eval_jsonc_scan_status` pure T4 selector (`+1/0/-1/-2`).     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational JSONC scanner boundary + `@body_contract`.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] String-Safe Line-Preserving `//` Comment Stripper | Z=0 STRIPPER ]----------------------------+ || [B.1] STRIPPER  ||
// || | DOC: WHAT - Strips unquoted `//` comments while keeping `\n` line counts, quoted URLs, and glob strings intact. | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves exact line numbers for `parse_rfc8259_strict` while catching block comments & right walls.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Single-pass string-aware byte scan emitting stripped JSON + block-comment & wall line vectors.      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `strip_jsonc_line_comments` Pure Stripper ([MIN/REQ]) ]-------------------------------------------- | || [B.1.1] STRIP   ||
// || | - - [ Group B.1.1.a: `strip_jsonc_line_comments` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Strips unquoted single-line `//` comments from JSONC source while preserving line numbers and
 * quoted string contents (including URLs and glob patterns).
 *
 * # Arguments
 * - `src`: UTF-8 JSONC document content.
 *
 * # Returns
 * `(stripped_json, block_comment_lines, wall_lines)` where `stripped_json` has identical line
 * count to `src`, `block_comment_lines` records 1-based lines containing unquoted block-comment
 * openers/closers, and `wall_lines` records 1-based lines containing double-pipe walls inside
 * `//` comments.
 *
 * # Panics & Invariants
 * Pure single-pass UTF-8 safe byte scanner; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1101 | Tryte5 244/0xF4 Rollback]`: Populates `block_comment_lines`.
 * - `[E-LANG-1103 | Tryte5 244/0xF4 Rollback]`: Populates `wall_lines`.
 */                                                                                                                  // | || [B.1] DOC_ST    ||
#[must_use]                                                                                                          // | || [B.1] MU_ST     ||
pub fn strip_jsonc_line_comments(src: &str) -> (String, Vec<usize>, Vec<usize>) {                                    // | || [B.1] FN_ST     ||
    let bytes = src.as_bytes();                                                                                      // | || [B.1] ST_B      ||
    let mut out = String::with_capacity(src.len());                                                                  // | || [B.1] ST_OUT    ||
    let mut block_cmt: Vec<usize> = Vec::new();                                                                      // | || [B.1] ST_BC     ||
    let mut wall_lines: Vec<usize> = Vec::new();                                                                     // | || [B.1] ST_WL     ||
    let mut in_str = false;                                                                                          // | || [B.1] ST_IS     ||
    let mut esc = false;                                                                                             // | || [B.1] ST_ES     ||
    let mut line: usize = 1;                                                                                         // | || [B.1] ST_LN     ||
    let mut i: usize = 0;                                                                                            // | || [B.1] ST_I      ||
    while i < bytes.len() {                                                                                          // | || [B.1] ST_LP     ||
        let b = bytes[i];                                                                                            // | || [B.1] ST_CH     ||
        if in_str {                                                                                                  // | || [B.1] ST_S0     ||
            out.push(b as char);                                                                                     // | || [B.1] ST_S1     ||
            if b == b'\n' { line += 1; esc = false; }                                                                // | || [B.1] ST_S2     ||
            else if esc { esc = false; }                                                                             // | || [B.1] ST_S3     ||
            else if b == b'\\' { esc = true; }                                                                       // | || [B.1] ST_S4     ||
            else if b == b'"' { in_str = false; }                                                                    // | || [B.1] ST_S5     ||
            i += 1;                                                                                                  // | || [B.1] ST_S6     ||
            continue;                                                                                                // | || [B.1] ST_S7     ||
        }                                                                                                            // | || [B.1] ST_SE     ||
        if b == b'"' {                                                                                               // | || [B.1] ST_Q0     ||
            in_str = true;                                                                                           // | || [B.1] ST_Q1     ||
            out.push('"');                                                                                           // | || [B.1] ST_Q2     ||
            i += 1;                                                                                                  // | || [B.1] ST_Q3     ||
            continue;                                                                                                // | || [B.1] ST_Q4     ||
        }                                                                                                            // | || [B.1] ST_QE     ||
        let next = bytes.get(i + 1).copied();                                                                        // | || [B.1] ST_NX     ||
        if b == b'/' && next == Some(b'/') {                                                                         // | || [B.1] ST_LC0    ||
            let start = i;                                                                                           // | || [B.1] ST_LC1    ||
            while i < bytes.len() && bytes[i] != b'\n' { i += 1; }                                                   // | || [B.1] ST_LC2    ||
            let comment = &bytes[start..i];                                                                          // | || [B.1] ST_LC3    ||
            let mut in_tick = false;                                                                                 // | || [B.1] ST_LC4A   ||
            let mut has_wall = false;                                                                                // | || [B.1] ST_LC4B   ||
            let mut k = 0usize;                                                                                      // | || [B.1] ST_LC4C   ||
            while k < comment.len() {                                                                                // | || [B.1] ST_LC4D   ||
                if comment[k] == b'`' {                                                                              // | || [B.1] ST_LC4E   ||
                    in_tick = !in_tick;                                                                              // | || [B.1] ST_LC4F   ||
                } else if !in_tick && comment[k] == b'|' && comment.get(k + 1) == Some(&b'|') {                      // | || [B.1] ST_LC4G   ||
                    has_wall = true;                                                                                 // | || [B.1] ST_LC4H   ||
                    break;                                                                                           // | || [B.1] ST_LC4I   ||
                }                                                                                                    // | || [B.1] ST_LC4J   ||
                k += 1;                                                                                              // | || [B.1] ST_LC4K   ||
            }                                                                                                        // | || [B.1] ST_LC4L   ||
            if has_wall { wall_lines.push(line); }                                                                   // | || [B.1] ST_LC5    ||
            continue;                                                                                                // | || [B.1] ST_LC6    ||
        }                                                                                                            // | || [B.1] ST_LCE    ||
        if (b == b'/' && next == Some(b'*')) || (b == b'*' && next == Some(b'/')) {                                  // | || [B.1] ST_BC0    ||
            if block_cmt.last().copied() != Some(line) { block_cmt.push(line); }                                     // | || [B.1] ST_BC1    ||
            out.push(b as char);                                                                                     // | || [B.1] ST_BC2    ||
            i += 1;                                                                                                  // | || [B.1] ST_BC3    ||
            continue;                                                                                                // | || [B.1] ST_BC4    ||
        }                                                                                                            // | || [B.1] ST_BCE    ||
        out.push(b as char);                                                                                         // | || [B.1] ST_PS     ||
        if b == b'\n' { line += 1; }                                                                                 // | || [B.1] ST_NL     ||
        i += 1;                                                                                                      // | || [B.1] ST_INC    ||
    }                                                                                                                // | || [B.1] ST_ELP    ||
    (out, block_cmt, wall_lines)                                                                                   // ==| || [B.1] ST_RET    ||
}                                                                                                                    // | || [B.1] FN_STE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Inside-Root Open-Border JSONC Scanner | Z=0 SCANNER ]---------------------------------------+ || [B.2] SCANNER   ||
// || | DOC: WHAT - Checks Line-1 `{`, final `}`, width ceiling, strips `//` & runs `parse_rfc8259_strict`.             | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps JSONC configs strictly schema-valid while verifying inside-root open-border invariants.       | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Combines line checks, `strip_jsonc_line_comments`, `parse_rfc8259_strict`, and key screening.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `scan_jsonc_source` Pure Scanner ([MIN/REQ]) ]----------------------------------------------------- | || [B.2.1] SCAN    ||
// || | - - [ Group B.2.1.a: `scan_jsonc_source` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Scans inside-root open-border JSONC text into a read-only [`JsoncScanOutcome`].
 *
 * # Arguments
 * - `src`: UTF-8 JSONC document content.
 * - `max_cols`: Maximum allowed non-exempt line width (canonically `100` cols).
 *
 * # Returns
 * Owned [`JsoncScanOutcome`] capturing root-brace framing, block-comment lines, right-wall
 * lines, synthetic `"block_*"` keys, width overflows, secrets, and stripped RFC-8259 parse state.
 *
 * # Panics & Invariants
 * Pure read-only scanner delegating strict JSON validation to `json::scan::parse_rfc8259_strict`;
 * never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1101]`: `!line1_is_root_open`, `!last_line_is_root_close`, `block_comment_lines`.
 * - `[E-LANG-1102]`: `parse_error` on stripped JSON text.
 * - `[E-LANG-1103]`: `wall_lines`, `synthetic_block_keys`, `width_over_lines`, `secret_findings`.
 */                                                                                                                  // | || [B.2] DOC_SCN   ||
#[must_use]                                                                                                          // | || [B.2] MU_SCN    ||
pub fn scan_jsonc_source(src: &str, max_cols: usize) -> JsoncScanOutcome {                                           // | || [B.2] FN_SCN    ||
    let mut out = JsoncScanOutcome::default();                                                                       // | || [B.2] SCN_OUT   ||
    let lines: Vec<&str> = src.lines().collect();                                                                    // | || [B.2] SCN_LNS   ||
    out.line1_is_root_open = lines.first().is_some_and(|l| l.trim() == "{");                                         // | || [B.2] SCN_L1    ||
    out.last_line_is_root_close = lines                                                                              // | || [B.2] SCN_LL0   ||
        .iter()                                                                                                      // | || [B.2] SCN_LL1   ||
        .rev()                                                                                                       // | || [B.2] SCN_LL2   ||
        .find(|l| !l.trim().is_empty())                                                                              // | || [B.2] SCN_LL3   ||
        .is_some_and(|l| l.trim() == "}");                                                                           // | || [B.2] SCN_LL4   ||
    for (idx, line) in lines.iter().enumerate() {                                                                    // | || [B.2] SCN_WL0   ||
        let len = line.chars().count();                                                                              // | || [B.2] SCN_WL1   ||
        if len > max_cols && !is_jsonc_v2_seal_exempt_line(line) {                                                   // | || [B.2] SCN_WL2   ||
            out.width_over_lines.push((idx + 1, len));                                                               // | || [B.2] SCN_WL3   ||
        }                                                                                                            // | || [B.2] SCN_WL4   ||
    }                                                                                                                // | || [B.2] SCN_WLE   ||
    let (stripped, block_cmt, wall_lines) = strip_jsonc_line_comments(src);                                          // | || [B.2] SCN_ST    ||
    out.block_comment_lines = block_cmt;                                                                             // | || [B.2] SCN_BC    ||
    out.wall_lines = wall_lines;                                                                                     // | || [B.2] SCN_WL    ||
    match parse_rfc8259_strict(&stripped) {                                                                          // | || [B.2] SCN_P0    ||
        Err(e) => { out.parse_error = Some(e); }                                                                     // | || [B.2] SCN_PE    ||
        Ok(parsed) => {                                                                                              // | || [B.2] SCN_PO0   ||
            for (ln, key) in parsed.root_keys {                                                                      // | || [B.2] SCN_RK0   ||
                if is_synthetic_block_key(&key) { out.synthetic_block_keys.push((ln, key)); }                        // | || [B.2] SCN_RK1   ||
            }                                                                                                        // | || [B.2] SCN_RKE   ||
            out.secret_findings = parsed.secret_findings;                                                            // | || [B.2] SCN_SF    ||
        }                                                                                                            // | || [B.2] SCN_POE   ||
    }                                                                                                                // | || [B.2] SCN_P99   ||
    out                                                                                                            // ==| || [B.2] SCN_RET   ||
}                                                                                                                    // | || [B.2] FN_SCNE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Exposes `eval_jsonc_scan_status` evaluating Rev 5 and readiness into `JsoncLeafStatus`.             | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `JSONC_TYPES_SEALED == 1`, `JSON_SCAN_SEALED == 1`, `rev == 5`, and `ready`.                 | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_jsonc_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`JsoncLeafStatus`] for `jsonc::scan` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when comment stripper and scanner passed self-check.
 *
 * # Returns
 * - [`JsoncLeafStatus::Halt`] (`-2`) if lower seals drift or `rev != 5`.
 * - [`JsoncLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`JsoncLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_jsonc_scan_status(rev: u32, ready: bool) -> JsoncLeafStatus {                                      // | || [B.3] FN_EV     ||
    if JSONC_TYPES_SEALED != 1 || JSON_SCAN_SEALED != 1 || rev != JSONC_SCAN_INTERFACE_REV {                         // | || [B.3] EV_H0     ||
        JsoncLeafStatus::Halt                                                                                        // | || [B.3] EV_H1     ||
    } else if !ready { JsoncLeafStatus::Rollback }                                                                   // | || [B.3] EV_R      ||
    else { JsoncLeafStatus::Proceed }                                                                              // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Strips `//` comments safely while leaving URLs and file globs inside strings intact.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Reuses `json::scan::parse_rfc8259_strict` after line-preserving comment strip    : || [B.4] INTERMED  ||
// ||   :   and screens synthetic `"block_*"` keys, block comments, and closed right walls cleanly.                     : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dependency Wing-7B `rust_body.lib` (`0x02`) honoring strict DAG    : || [B.4] ENGINE    ||
// ||   :   (`json::scan` -> `jsonc::scan`) with zero report mutation (`no_leak=true`).                                 : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | JSONC Scanner 4x4 Bench            | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `jsonc::types`, `json::scan` & PODs.         | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `jsonc_scan_self_audit()` verifying URL/glob preservation & wall detection.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `jsonc_scan_triad_gate(rev)` + `DAR_MAP` escalation ledger (`1101..1104`).   | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving stripping, walls, keys & `0x02` commit.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `jsonc_scan_proof_sheet()` (1x eval -> `0x02` baton).         | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `JSONC_TYPES_SEALED`, `JSON_SCAN_SEALED`, Rev 5, baton `0x02` & exact 12B/16B POD layouts.    | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if leaf interlock or POD ABI drifts.                                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified at compile time.                     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time JSONC Scanner Calipers ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(JSONC_TYPES_SEALED == 1 && JSON_SCAN_SEALED == 1);                                           // ==| || [A.1] TY_PIN    ||
const _: () = assert!(JSONC_SCAN_INTERFACE_REV == 5 && JSONC_SCAN_BATON_BIT == 0x02);                              // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!JSONC_SCAN_MODULE_ID.is_empty());                                                           // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<JsoncLeafStatus>() == 1);                                               // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<JsoncScanFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<JsoncScanProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `strip_jsonc_line_comments` preserves URLs/globs & catches block comments & walls.         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies comment stripping never corrupts `"https://..."` or `"**/target/**"` strings.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `jsonc_scan_self_audit()` returning static `E-LANG-1104` messages on drift.          | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `jsonc_scan_self_audit` Probe ([MIN/REQ]) ]---------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `jsonc_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `jsonc::scan` comment stripping and framing.
 *
 * # Arguments
 * None (validates string URL preservation, glob safety, block comment & wall detection).
 *
 * # Returns
 * `Ok(())` when clean inside-root JSONC passes and unquoted block comments fail closed.
 *
 * # Errors
 * Returns a static `[E-LANG-1104]` reason if any stripper or scanner invariant drifts.
 *
 * # Panics & Invariants
 * Never panics and never touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt]`: Emitted on any scanner invariant drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn jsonc_scan_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    let ok = "{\n  // note\n  \"url\": \"https://x.test\",\n  \"glob\": \"**/target/**\"\n}\n";                      // | || [A.2] SA_OKS    ||
    let out = scan_jsonc_source(ok, 100);                                                                            // | || [A.2] SA_O1     ||
    if !out.is_clean() {                                                                                             // | || [A.2] SA_C1     ||
        return Err("[E-LANG-1104] jsonc::scan self-audit failed: valid JSONC URL/glob rejected");                    // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let bad = concat!("{\n  /", "* bad *", "/\n  \"a\": 1\n}\n");                                                    // | || [A.2] SA_BD     ||
    let o_bad = scan_jsonc_source(bad, 100);                                                                         // | || [A.2] SA_O2     ||
    if o_bad.block_comment_lines.is_empty() {                                                                        // | || [A.2] SA_C2     ||
        return Err("[E-LANG-1104] jsonc::scan self-audit failed: block comment escaped");                            // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `jsonc_scan_triad_gate(rev)` and pins `DAR_MAP` for `jsonc::scan`.                             | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x02`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `jsonc_scan_self_audit()` then `eval_jsonc_scan_status(rev, true)`.                           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `jsonc_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]--------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `jsonc_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `jsonc::scan` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`JsoncLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`JsoncLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn jsonc_scan_triad_gate(rev: u32) -> JsoncLeafStatus {                                                          // | || [A.3] FN_TG     ||
    if jsonc_scan_self_audit().is_err() { return JsoncLeafStatus::Halt; }                                            // | || [A.3] TG_SA     ||
    eval_jsonc_scan_status(rev, true)                                                                              // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies URL/glob safety, pre-root/wall/key rejection, line preservation & `0x02` commit.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `jsonc::scan` stays green across editor & devcontainer patterns.                   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `jsonc::scan` Unit Suite ([STD]) ]---------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying quoted URLs and globs survive stripping.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `strip_jsonc_line_comments` preserves line count and quoted URL/glob values.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on stripper regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` stripping without false `1101`/`1102`/`1103` hits.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_jsonc_scan_sec1_always_pass_url_and_glob_preservation() {                                                // | || [A.4] T1_FN     ||
        let src = "{\n  // hdr\n  \"$schema\": \"https://a.test/s\",\n  \"ex\": \"**/*.rs\"\n}\n";                   // | || [A.4] T1_S      ||
        let (stripped, bcs, walls) = strip_jsonc_line_comments(src);                                                 // | || [A.4] T1_ST     ||
        assert_eq!(stripped.lines().count(), src.lines().count());                                                   // | || [A.4] T1_A1     ||
        assert!(bcs.is_empty() && walls.is_empty());                                                                 // | || [A.4] T1_A2     ||
        assert!(scan_jsonc_source(src, 100).is_clean());                                                             // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying pre-root comment, right wall & synthetic key.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when pre-root trivia, comment double-pipe wall, and `"block_1_metadata"` key flag.
     *
     * # Panics & Invariants
     * Panics via `assert!` if any negative JSONC guard leaks.
     *
     * # Diagnostic & DAR Codes
     * Exercises `[E-LANG-1101]` root framing and `[E-LANG-1103]` wall/synthetic-key guards.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_jsonc_scan_sec2_never_fail_preroot_wall_and_block_key() {                                                // | || [A.4] T2_FN     ||
        let pre = "// before root\n{\n  \"a\": 1\n}\n";                                                              // | || [A.4] T2_S1     ||
        assert!(!scan_jsonc_source(pre, 100).line1_is_root_open);                                                    // | || [A.4] T2_A1     ||
        let wall = concat!("{\n  // wall |", "| end\n  \"block_1_metadata\": {}\n}\n");                              // | || [A.4] T2_S2     ||
        let o2 = scan_jsonc_source(wall, 100);                                                                       // | || [A.4] T2_O2     ||
        assert_eq!(o2.wall_lines, vec![2]);                                                                          // | || [A.4] T2_A2     ||
        assert_eq!(o2.synthetic_block_keys.len(), 1);                                                                // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying exact error line number after stripping.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when syntax error on line 4 reports `err.line == 4` and triad gate returns `Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on line-number drift.
     *
     * # Diagnostic & DAR Codes
     * Locks exact line preservation for `[E-LANG-1102 | Tryte5 244/0xF4 Rollback]`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_jsonc_scan_sec3_invariants_line_preservation_and_triad() {                                               // | || [A.4] T3_FN     ||
        let bad = "{\n  // line 2\n  \"a\": 1,\n}\n";                                                                // | || [A.4] T3_S      ||
        let out = scan_jsonc_source(bad, 100);                                                                       // | || [A.4] T3_O      ||
        assert_eq!(out.parse_error.as_ref().map(|e| e.line), Some(4));                                               // | || [A.4] T3_A1     ||
        assert_eq!(jsonc_scan_triad_gate(5), JsoncLeafStatus::Proceed);                                              // | || [A.4] T3_A2     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `jsonc_scan_proof_sheet` packs `0x02` and `commit_jsonc_scan_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-LANG-1104 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_jsonc_scan_sec4_emergence_proof_sheet_and_commit() {                                                     // | || [A.4] T4_FN     ||
        let ps = jsonc_scan_proof_sheet();                                                                           // | || [A.4] T4_PS     ||
        let card = jsonc_scan_flight_card();                                                                         // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_jsonc_scan_ready());                                                                              // | || [A.4] T4_RD     ||
        assert_eq!(commit_jsonc_scan_baton(&card), Ok(JSONC_SCAN_BATON_BIT));                                        // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `JsoncScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `jsonc/mod.rs` verify `jsonc::scan` in O(1) without cascading re-evaluations.                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `jsonc_scan_flight_card` and `is_jsonc_scan_ready`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `jsonc_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `jsonc::scan` criteria once (`1x`) and synthesizes a 16-byte [`JsoncScanProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`jsonc_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`JsoncScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 1104` (`[E-LANG-1104 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn jsonc_scan_proof_sheet() -> JsoncScanProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1: i8 = if JSONC_TYPES_SEALED == 1 && JSON_SCAN_SEALED == 1                                                 // | || [A.5] PS_S1A    ||
        && JSONC_SCAN_INTERFACE_REV == 5                                                                             // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if jsonc_scan_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_jsonc_scan_status(JSONC_SCAN_INTERFACE_REV, true) as i8                                                 // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && JSONC_SCAN_SEALED == 1 { s3 } else { -2 };                                 // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 1104 } else { 0 };                                                                    // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (JSONC_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                             // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    JsoncScanProofSheet {                                                                                            // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves comment stripping preserves URLs and globs while rejecting unsafe comments.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 6 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSONC scan leaf (`0x02`) `rust_audit.lib` bench releasing       : || [A.6] ENGINE    ||
// ||   :   `0x02` strictly when stripper and delegated RFC-8259 parsing pass (`no_leak=true`).                         : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | domain=toolchain | verify=true | validate=true                         : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]--------+ || [REQ] C.0 INDEX ||
// || | - [C.1] [PLAY]    Readiness & Card : `jsonc_scan_flight_card` & `is_jsonc_scan_ready`.                          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_jsonc_scan_rail` & `project_jsonc_scan_tryte5`.                   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `JSONC_SCAN_SEALED = 1` & Proof Card reconciliation (`0x02`).              | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_jsonc_scan` & `commit_jsonc_scan_baton`.                       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `JsoncScanFlightCard` via 1x `jsonc_scan_proof_sheet` & exposes leaf readiness.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `jsonc_scan_flight_card` & `is_jsonc_scan_ready` ([MIN/REQ]) ]------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`JsoncScanFlightCard`] by evaluating [`jsonc_scan_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `jsonc_scan_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`JsoncScanFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 2`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x02`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 1104` (`[E-LANG-1104 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn jsonc_scan_flight_card() -> JsoncScanFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = jsonc_scan_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    JsoncScanFlightCard {                                                                                            // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { JSONC_SCAN_BATON_BIT } else { 0 },                                     // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 2,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `jsonc::scan` earns its `0x02` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `jsonc_scan_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-1104 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_jsonc_scan_ready() -> bool { jsonc_scan_proof_sheet().earned_baton != 0 }                                // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `JsoncScanFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B JSONC scanner telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rails.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_jsonc_scan_rail` & `project_jsonc_scan_tryte5` ] - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`JsoncScanFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsoncScanFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-1104 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-1101 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`, `+1` -> `+1:PROCEED`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_jsonc_scan_rail(card: &JsoncScanFlightCard) -> &'static str {                                   // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`JsoncScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsoncScanFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` grounded on `crate::error::Tryte5Trunk::as_u8`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to Track 0 Tryte5 sentinels (`243/0xF3 Halt` through `246/0xF6 Proceed`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_jsonc_scan_tryte5(card: &JsoncScanFlightCard) -> u8 {                                           // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x02`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `JSONC_SCAN_SEALED = 1` consumed by `jsonc::verify` & hub.      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `jsonc/` without recursive runtime audits.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `jsonc::verify` `A.1`.               | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `JSONC_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `jsonc::scan` (`0x02`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify the string-safe JSONC stripper and 12B/16B
 * PODs; read by `jsonc::verify` and `jsonc/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-1104 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const JSONC_SCAN_SEALED: u32 = 1;                                                                              // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `JSONC_SCAN_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_jsonc_scan` pure predicate gating `commit_jsonc_scan_baton`.                            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_jsonc_scan` & `commit_jsonc_scan_baton` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsoncScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x02`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 2`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_jsonc_scan_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-1104 | Tryte5 243/0xF3 Halt]` in [`commit_jsonc_scan_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_jsonc_scan(card: &JsoncScanFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    JSONC_SCAN_SEALED == 1 && card.baton_mask == JSONC_SCAN_BATON_BIT && card.dar_code == 0                          // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 2 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_jsonc_scan`] before releasing `JSONC_SCAN_BATON_BIT`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsoncScanFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(JSONC_SCAN_BATON_BIT)` (`0x02`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-1104")` whenever [`can_commit_jsonc_scan`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-1104 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_JSONC_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_jsonc_scan_baton(card: &JsoncScanFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CMT    ||
    if can_commit_jsonc_scan(card) { Ok(JSONC_SCAN_BATON_BIT) } else { Err("E-LANG-1104") }                        // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes string-safe JSONC stripping cleanly before emitting any config verdict.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `strip_jsonc_line_comments`, `scan_jsonc_source` & `0x02` seal.          : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSONC scan (`0x02`) leaf closing with 12B/16B PODs & seal.      : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : String-safe stripping & delegated RFC-8259 parse clear `0x02` cleanly.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory JSONC scan posture resting calmly at `0:AWAIT`.                   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Stripper drift isolated before `jsonc::verify` builds `CheckReport`.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Interlock or self-audit trip stops fail-closed (`E-LANG-1104`).            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Kings 14:29 (open:WEB) [C38.14[--00+]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Now the rest of the acts of Rehoboam, and all that he did, aren't they written in the book of the          : || [C.5] 3RD_TXT   ||
// ||   :    chronicles of the kings of Judah?"                                                                         : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
