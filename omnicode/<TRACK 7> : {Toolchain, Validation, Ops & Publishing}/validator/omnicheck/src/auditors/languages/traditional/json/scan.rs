// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B JSON Auditor Scan Leaf          | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/json/scan.rs                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.json.scan                     | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.json                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0200`) - Zero-Dep RFC-8259 Recursive-Descent JSON Parser & Scanner (`0x02`)  | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Strict JSON Capsule)                  | || [M.4] SYSTEM    ||
// || | @role          Parse Strict RFC-8259 JSON With Bounded Nesting, Duplicate-Key Checks, Spine & Secret Scanning   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B JSON Scan Leaf)                           | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) bounded-depth zero-dep RFC-8259 recursive-descent validator shared with `jsonc::verify`     | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x02 (scan) | IDEAL=O(N) RFC-8259 Parser | MAX=Depth-Bounded 64 Levels      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: json/mod.rs | below: json/types.rs + Rungs 1..6 (`0x007F`) | out: json/verify, jsonc     | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Rejects comments, trailing commas, unescaped control chars, bad numbers & depth > 64.         | || [M.6] INVAR 2   ||
// || |                3. Extracts root-object keys (`block_1..block_5`), duplicate keys & secret-like non-empty vals.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 69:28                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "Let them be blotted out of the book of the living, and not be written with the righteous."                 : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Deuteronomy 31:24                                                                              : || [Z:-1] WEB (+1) ||
// ||   :   "It happened, when Moses had made an end of writing the words of this law in a book, until they were        : || [Z:-1] WEB_TXT  ||
// ||   :    finished,"                                                                                                 : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C61.140[0+-0+]] (Psalms 69:28) | [C23.163[+---0]] (Deuteronomy 31:24) dual-witness anchor     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Exact RFC-8259 parsing reads every JSON byte cleanly until the root value finishes             : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:0631e26203aa249088ecb797:1cda3e305633235feddcc2c8097c68b336c793228dbf44a6      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Parses strict `.json` files from scratch without third-party crates, catching bad    : || [M.8] HUMAN     ||
// ||   :     commas, illegal comments, duplicate keys, and accidentally pasted secrets with exact line numbers.        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `scan_json_content()` and `parse_rfc8259_strict()` populating       : || [M.8] INTERMED  ||
// ||   :     `JsonScanOutcome` cleanly for both `json::verify` and stripped-comment `jsonc::verify`.                   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B JSON scan leaf (`0x02`) strictly downward over `json::types`  : || [M.8] ENGINE    ||
// ||   :     (`0x01`) and Rungs `1..6` (`0x007F`), enforcing bounded recursion depth `<= 64` with zero `unsafe`.       : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, RFC-8259 JSON parser contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | JSON Scanner & PODs               | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `json::scan`.              | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : `json::types` spine constants, secret helpers & `JSON_TYPES_SEALED`.       | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `JSON_SCAN_INTERFACE_REV`, `JSON_SCAN_BATON_BIT` (`0x02`) & module ID.     | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     C-ABI PODs       : 12B `JsonScanFlightCard` & 16B `JsonScanProofSheet`.                       | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining zero-dep RFC-8259 recursive-descent scan.  | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::json::scan`.                     | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming scope, DAR codes (`1001..1004`), and pure read-only parsing.        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `json::scan` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Pure read-only zero-dependency RFC-8259 recursive-descent JSON parser and 5-Block spine
 * scanner leaf (`traditional::json::scan`, leaf baton `0x02`).
 *
 * # Purpose
 * Parses strict commentless RFC-8259 JSON with bounded nesting depth (`<= 64`) into
 * `JsonParsedRoot` and `JsonScanOutcome`, detecting illegal comments, malformed syntax,
 * missing/reordered 5-Block root keys, width overflows, and secret patterns without mutating
 * any `CheckReport`. Also reused downward by `traditional::jsonc::scan`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`: Feeds strict RFC-8259 syntax & comment checks.
 * - `[E-LANG-1002 | Tryte5 244/0xF4 Rollback]`: Feeds 5-Block root object spine checks.
 * - `[E-LANG-1003 | Tryte5 244/0xF4 Rollback]`: Feeds line-width and secret-leak checks.
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Scanner self-audit or Commit Law fault.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `json::types` constants, outcome types, secret predicates & `JSON_TYPES_SEALED`.            | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict intra-capsule downward flow (`types -> scan`) with zero external crates.            | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `json::types` Imports ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    JSON_FIVE_BLOCK_ROOT_KEYS, JSON_MAX_NESTING_DEPTH, JSON_TYPES_SEALED, JsonLeafStatus,                            // | || [O.2] USE_TY1   ||
    JsonParseError, JsonParsedRoot, JsonScanOutcome, has_secret_value_pattern,                                       // | || [O.2] USE_TY2   ||
    is_secret_json_key_name,                                                                                         // | || [O.2] USE_TY3   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x02`, and `JSON_SCAN_MODULE_ID`.                                          | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlock (`JSON_TYPES_SEALED == 1`) and static ABI calipers in Block 4.           | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x02` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::json::scan` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_json_scan_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const JSON_SCAN_INTERFACE_REV: u32 = 5;                                                                        // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule earned baton bit owned by `json::scan` (`0x02`, Bit 1).
 *
 * # Value & Invariants
 * Disjoint bit `0x02` OR'd with `types` (`0x01`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Refused when self-audit fails.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const JSON_SCAN_BATON_BIT: u32 = 0x02;                                                                         // ==| || [PIN] BATON=02  ||
/**
 * Canonical dot-separated module identity for `traditional::json::scan`.
 *
 * # Value & Invariants
 * Non-empty static string matching Block 1 `@id`.
 *
 * # Diagnostic & DAR Codes
 * Checked non-empty at compile time in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const JSON_SCAN_MODULE_ID: &str =                                                                                // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.json.scan";                                // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Fixed 12B/16B C-ABI Flight Card & Proof Sheet PODs | Z=0 DATA ]----------------------------------------+ || [O.4] DATA      ||
// || | DOC: WHAT - Declares exact 12B `JsonScanFlightCard` and 16B `JsonScanProofSheet` C-ABI PODs.                    | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Allows `json/mod.rs` to verify `json::scan` in O(1) without redundant parsing passes.               | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-padding `#[repr(C)]` structs locked by compile-time `size_of` calipers in Block 4 `A.1`.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet C-ABI PODs ([STD]) ]--------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `JsonScanFlightCard` & `JsonScanProofSheet` ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `json::scan` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x02` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `1004` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`2`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct JsonScanFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x02` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `1004` on self-audit halt).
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
     * Leaf ordinal inside the JSON capsule (`2` for `scan`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `json::scan` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `1004` (`E-LANG-1004`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 1004`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct JsonScanProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `1004` (`E-LANG-1004`).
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
// ||   : For Everyday Builders: Parses pure JSON cleanly with zero external crates and pinpoints exact syntax errors.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Separates `parse_rfc8259_strict` and `scan_json_source` cleanly so both `json`   : || [O.5] INTERMED  ||
// ||   :   and comment-stripped `jsonc` share one battle-tested zero-dependency RFC-8259 parser.                       : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSON scanner leaf (`0x02`) interlocking downward on `0x01`,     : || [O.5] ENGINE    ||
// ||   :   bounding recursion at depth `64` inside Static Hemisphere X ahead of Block 3 parsing loops.                 : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Zero-Dep RFC-8259 Parser & Spine Scanner  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] RFC-8259 Parser | [B.2] Source Scanner | [B.3] Status Gate | [B.4] Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] RFC-8259 Parser    : `parse_rfc8259_strict` (depth <= 64, zero external crates).   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Source Scanner     : `scan_json_source` (comments, width, spine, secrets).         | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [MIN/REQ] Leaf Status Gate   : `eval_json_scan_status` pure T4 selector (`+1/0/-1/-2`).      | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational JSON scanner boundary + `@body_contract`.         | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Zero-Dep Strict RFC-8259 Recursive-Descent JSON Parser | Z=0 PARSER ]-------------------------+ || [B.1] PARSER    ||
// || | DOC: WHAT - Parses strict commentless RFC-8259 JSON with bounded depth (`<= 64`) into `JsonParsedRoot`.         | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero external `serde_json` dependency keeps Track 7 sovereign while catching exact byte locations.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Cursor struct `Rfc8259Parser` tracks 1-based `(line, col)` across objects, arrays, strings & nums.  | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `Rfc8259Parser` & `parse_rfc8259_strict` ([MIN/REQ]) ]--------------------------------------------- | || [B.1.1] PARSER  ||
// || | - - [ Group B.1.1.a: Strict RFC-8259 Recursive-Descent Cursor & Entrypoint ] - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Internal byte-cursor state for strict zero-dependency RFC-8259 recursive-descent JSON parsing.
 *
 * # Fields
 * - `bytes`: UTF-8 source byte slice under parse.
 * - `pos`: Current 0-based byte offset into `bytes`.
 * - `line`: Current 1-based line number.
 * - `col`: Current 1-based column offset on `line`.
 * - `root_keys`: Collected `(line, key)` members of the root object `{ ... }`.
 * - `secret_findings`: Collected `(line, reason)` suspected credential findings.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`: Grammar violations returned as `JsonParseError`.
 */                                                                                                                  // | || [B.1] DOC_PAR   ||
struct Rfc8259Parser<'a> {                                                                                           // | || [B.1] PAR_DEF   ||
    /**
     * Source UTF-8 byte slice being parsed.
     */                                                                                                              // | || [B.1] PAR_F1    ||
    bytes: &'a [u8],                                                                                                 // | || [B.1] PAR_B     ||
    /**
     * Current 0-based byte offset in `bytes`.
     */                                                                                                              // | || [B.1] PAR_F2    ||
    pos: usize,                                                                                                      // | || [B.1] PAR_P     ||
    /**
     * Current 1-based source line number.
     */                                                                                                              // | || [B.1] PAR_F3    ||
    line: usize,                                                                                                     // | || [B.1] PAR_L     ||
    /**
     * Current 1-based column offset on `line`.
     */                                                                                                              // | || [B.1] PAR_F4    ||
    col: usize,                                                                                                      // | || [B.1] PAR_C     ||
    /**
     * Ordered `(1-based line_no, key_name)` list collected from the top-level JSON object.
     */                                                                                                              // | || [B.1] PAR_F5    ||
    root_keys: Vec<(usize, String)>,                                                                                 // | || [B.1] PAR_RK    ||
    /**
     * `(1-based line_no, reason)` findings for suspected secret keys or token values.
     */                                                                                                              // | || [B.1] PAR_F6    ||
    secret_findings: Vec<(usize, String)>,                                                                           // | || [B.1] PAR_SF    ||
}                                                                                                                    // | || [B.1] PAR_END   ||
impl<'a> Rfc8259Parser<'a> {                                                                                         // | || [B.1] IMPL_0    ||
    /**
     * Constructs a fresh RFC-8259 parser positioned at byte `0` (`line = 1, col = 1`).
     *
     * # Arguments
     * - `src`: UTF-8 JSON document string slice.
     *
     * # Returns
     * Initialized [`Rfc8259Parser`] ready for `parse_value(0)`.
     *
     * # Panics & Invariants
     * Pure constructor with zero panics.
     *
     * # Diagnostic & DAR Codes
     * Grounding entry for `[E-LANG-1001]` / `[E-LANG-1102]`.
     */                                                                                                              // | || [B.1] DOC_NEW   ||
    fn new(src: &'a str) -> Self {                                                                                   // | || [B.1] FN_NEW    ||
        Self {                                                                                                       // | || [B.1] NEW_0     ||
            bytes: src.as_bytes(), pos: 0, line: 1, col: 1,                                                          // | || [B.1] NEW_1     ||
            root_keys: Vec::new(), secret_findings: Vec::new(),                                                      // | || [B.1] NEW_2     ||
        }                                                                                                            // | || [B.1] NEW_E     ||
    }                                                                                                                // | || [B.1] FN_NEWE   ||
    /**
     * Peeks the current byte without advancing the cursor.
     *
     * # Arguments
     * - `&self`: Active parser cursor.
     *
     * # Returns
     * `Some(byte)` when `pos < bytes.len()`, else `None`.
     *
     * # Panics & Invariants
     * Checked slice lookup; never panics.
     *
     * # Diagnostic & DAR Codes
     * Supports lookahead across RFC-8259 token boundaries.
     */                                                                                                              // | || [B.1] DOC_PK    ||
    fn peek(&self) -> Option<u8> { self.bytes.get(self.pos).copied() }                                               // | || [B.1] FN_PK     ||
    /**
     * Advances the cursor by one byte while maintaining exact 1-based `(line, col)`.
     *
     * # Arguments
     * - `&mut self`: Active parser cursor.
     *
     * # Returns
     * `Some(byte)` consumed, or `None` at EOF.
     *
     * # Panics & Invariants
     * Checked advance; never panics.
     *
     * # Diagnostic & DAR Codes
     * Keeps `JsonParseError::{line, col}` exact for `[E-LANG-1001]` & `[E-LANG-1102]`.
     */                                                                                                              // | || [B.1] DOC_ADV   ||
    fn advance(&mut self) -> Option<u8> {                                                                            // | || [B.1] FN_ADV    ||
        let b = *self.bytes.get(self.pos)?;                                                                          // | || [B.1] ADV_B     ||
        self.pos += 1;                                                                                               // | || [B.1] ADV_P     ||
        if b == b'\n' { self.line += 1; self.col = 1; } else { self.col += 1; }                                      // | || [B.1] ADV_LC    ||
        Some(b)                                                                                                      // | || [B.1] ADV_RET   ||
    }                                                                                                                // | || [B.1] FN_ADVE   ||
    /**
     * Builds a [`JsonParseError`] stamped with the cursor's current `(line, col)`.
     *
     * # Arguments
     * - `&self`: Active parser cursor.
     * - `msg`: Concise grammar violation explanation.
     *
     * # Returns
     * [`JsonParseError`] carrying `self.line`, `self.col`, and owned `msg`.
     *
     * # Panics & Invariants
     * Pure error builder; never panics.
     *
     * # Diagnostic & DAR Codes
     * Maps to `[E-LANG-1001]` (`json`) or `[E-LANG-1102]` (`jsonc`).
     */                                                                                                              // | || [B.1] DOC_ERR   ||
    fn err(&self, msg: &str) -> JsonParseError {                                                                     // | || [B.1] FN_ERR    ||
        JsonParseError { line: self.line, col: self.col, message: msg.to_string() }                                  // | || [B.1] ERR_RET   ||
    }                                                                                                                // | || [B.1] FN_ERRE   ||
    /**
     * Skips strictly legal RFC-8259 whitespace (`0x20`, `0x09`, `0x0A`, `0x0D`).
     *
     * # Arguments
     * - `&mut self`: Active parser cursor.
     *
     * # Returns
     * `()` positioned at the next non-whitespace byte or EOF.
     *
     * # Panics & Invariants
     * Never skips comments (`//`, `#`, etc.); never panics.
     *
     * # Diagnostic & DAR Codes
     * Rejects non-RFC-8259 trivia cleanly under `[E-LANG-1001]`.
     */                                                                                                              // | || [B.1] DOC_WS    ||
    fn skip_ws(&mut self) {                                                                                          // | || [B.1] FN_WS     ||
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) { let _ = self.advance(); }                  // | || [B.1] WS_LP     ||
    }                                                                                                                // | || [B.1] FN_WSE    ||
    /**
     * Parses a strict RFC-8259 double-quoted JSON string literal and decodes its content.
     *
     * # Arguments
     * - `&mut self`: Active parser cursor positioned at opening `'"'`.
     *
     * # Returns
     * `Ok(String)` decoded value on valid RFC-8259 string syntax.
     *
     * # Errors
     * Returns `Err(JsonParseError)` on unclosed strings, unescaped control bytes `< 0x20`,
     * or invalid escape sequences (`\uXXXX` requires 4 hex digits).
     *
     * # Panics & Invariants
     * Never panics on malformed escapes or EOF.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`: Malformed JSON string syntax.
     */                                                                                                              // | || [B.1] DOC_STR   ||
    fn parse_string(&mut self) -> Result<String, JsonParseError> {                                                   // | || [B.1] FN_STR    ||
        if self.advance() != Some(b'"') { return Err(self.err("expected '\"' to open string")); }                    // | || [B.1] STR_Q0    ||
        let mut out = String::new();                                                                                 // | || [B.1] STR_OUT   ||
        while let Some(b) = self.advance() {                                                                         // | || [B.1] STR_LP    ||
            if b == b'"' { return Ok(out); }                                                                         // | || [B.1] STR_END   ||
            if b < 0x20 { return Err(self.err("unescaped control character in JSON string")); }                      // | || [B.1] STR_CTL   ||
            if b == b'\\' {                                                                                          // | || [B.1] STR_ESC   ||
                let esc = self.advance().ok_or_else(|| self.err("unterminated string escape"))?;                     // | || [B.1] STR_EB    ||
                match esc {                                                                                          // | || [B.1] STR_M0    ||
                    b'"' => out.push('"'),                                                                           // | || [B.1] STR_M1    ||
                    b'\\' => out.push('\\'),                                                                         // | || [B.1] STR_M2    ||
                    b'/' => out.push('/'),                                                                           // | || [B.1] STR_M3    ||
                    b'b' => out.push('\u{0008}'),                                                                    // | || [B.1] STR_M4    ||
                    b'f' => out.push('\u{000C}'),                                                                    // | || [B.1] STR_M5    ||
                    b'n' => out.push('\n'),                                                                          // | || [B.1] STR_M6    ||
                    b'r' => out.push('\r'),                                                                          // | || [B.1] STR_M7    ||
                    b't' => out.push('\t'),                                                                          // | || [B.1] STR_M8    ||
                    b'u' => {                                                                                        // | || [B.1] STR_U0    ||
                        let mut code: u32 = 0;                                                                       // | || [B.1] STR_U1    ||
                        for _ in 0..4 {                                                                              // | || [B.1] STR_U2    ||
                            let h = self.advance().ok_or_else(|| self.err("short \\u escape"))?;                     // | || [B.1] STR_U3    ||
                            let digit = (h as char).to_digit(16)                                                     // | || [B.1] STR_U4    ||
                                .ok_or_else(|| self.err("invalid hex digit in \\u escape"))?;                        // | || [B.1] STR_U5    ||
                            code = (code << 4) | digit;                                                              // | || [B.1] STR_U6    ||
                        }                                                                                            // | || [B.1] STR_U7    ||
                        out.push(char::from_u32(code).unwrap_or('\u{FFFD}'));                                        // | || [B.1] STR_U8    ||
                    }                                                                                                // | || [B.1] STR_UE    ||
                    _ => return Err(self.err("invalid escape sequence in JSON string")),                             // | || [B.1] STR_BAD   ||
                }                                                                                                    // | || [B.1] STR_ME    ||
            } else {                                                                                                 // | || [B.1] STR_CH0   ||
                out.push(b as char);                                                                                 // | || [B.1] STR_CH1   ||
            }                                                                                                        // | || [B.1] STR_EIF   ||
        }                                                                                                            // | || [B.1] STR_ELP   ||
        Err(self.err("unterminated JSON string literal"))                                                            // | || [B.1] STR_EOF   ||
    }                                                                                                                // | || [B.1] FN_STRE   ||
    /**
     * Parses a strict RFC-8259 numeric literal (rejecting leading zeros and dangling dots).
     *
     * # Arguments
     * - `&mut self`: Active parser cursor positioned at `'-'` or ASCII digit.
     *
     * # Returns
     * `Ok(())` when the numeric token matches RFC-8259 Section 6 strictly.
     *
     * # Errors
     * Returns `Err(JsonParseError)` on missing digits, leading zeros (`01`), or bad exponents.
     *
     * # Panics & Invariants
     * Pure byte advance; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`: Malformed JSON number token.
     */                                                                                                              // | || [B.1] DOC_NUM   ||
    fn parse_number(&mut self) -> Result<(), JsonParseError> {                                                       // | || [B.1] FN_NUM    ||
        if self.peek() == Some(b'-') { let _ = self.advance(); }                                                     // | || [B.1] NUM_SG    ||
        match self.advance() {                                                                                       // | || [B.1] NUM_I0    ||
            Some(b'0') => {}                                                                                         // | || [B.1] NUM_Z     ||
            Some(b'1'..=b'9') => {                                                                                   // | || [B.1] NUM_NZ    ||
                while matches!(self.peek(), Some(b'0'..=b'9')) { let _ = self.advance(); }                           // | || [B.1] NUM_DG    ||
            }                                                                                                        // | || [B.1] NUM_NZE   ||
            _ => return Err(self.err("invalid JSON number")),                                                        // | || [B.1] NUM_BAD   ||
        }                                                                                                            // | || [B.1] NUM_IE    ||
        if self.peek() == Some(b'.') {                                                                               // | || [B.1] NUM_F0    ||
            let _ = self.advance();                                                                                  // | || [B.1] NUM_F1    ||
            if !matches!(self.peek(), Some(b'0'..=b'9')) {                                                           // | || [B.1] NUM_F2    ||
                return Err(self.err("expected digit after decimal point"));                                          // | || [B.1] NUM_F3    ||
            }                                                                                                        // | || [B.1] NUM_F4    ||
            while matches!(self.peek(), Some(b'0'..=b'9')) { let _ = self.advance(); }                               // | || [B.1] NUM_F5    ||
        }                                                                                                            // | || [B.1] NUM_FE    ||
        if matches!(self.peek(), Some(b'e' | b'E')) {                                                                // | || [B.1] NUM_E0    ||
            let _ = self.advance();                                                                                  // | || [B.1] NUM_E1    ||
            if matches!(self.peek(), Some(b'+' | b'-')) { let _ = self.advance(); }                                  // | || [B.1] NUM_E2    ||
            if !matches!(self.peek(), Some(b'0'..=b'9')) {                                                           // | || [B.1] NUM_E3    ||
                return Err(self.err("expected digit in number exponent"));                                           // | || [B.1] NUM_E4    ||
            }                                                                                                        // | || [B.1] NUM_E5    ||
            while matches!(self.peek(), Some(b'0'..=b'9')) { let _ = self.advance(); }                               // | || [B.1] NUM_E6    ||
        }                                                                                                            // | || [B.1] NUM_EE    ||
        Ok(())                                                                                                       // | || [B.1] NUM_OK    ||
    }                                                                                                                // | || [B.1] FN_NUME   ||
    /**
     * Parses a fixed literal keyword (`true`, `false`, or `null`).
     *
     * # Arguments
     * - `&mut self`: Active parser cursor.
     * - `lit`: Expected ASCII byte slice (`b"true"`, `b"false"`, or `b"null"`).
     *
     * # Returns
     * `Ok(())` when all bytes match identically.
     *
     * # Errors
     * Returns `Err(JsonParseError)` on any byte mismatch or premature EOF.
     *
     * # Panics & Invariants
     * Pure byte comparison; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`: Malformed JSON literal keyword.
     */                                                                                                              // | || [B.1] DOC_LIT   ||
    fn parse_literal(&mut self, lit: &[u8]) -> Result<(), JsonParseError> {                                          // | || [B.1] FN_LIT    ||
        for &exp in lit {                                                                                            // | || [B.1] LIT_LP    ||
            if self.advance() != Some(exp) { return Err(self.err("invalid JSON literal")); }                         // | || [B.1] LIT_CHK   ||
        }                                                                                                            // | || [B.1] LIT_ELP   ||
        Ok(())                                                                                                       // | || [B.1] LIT_OK    ||
    }                                                                                                                // | || [B.1] FN_LITE   ||
    /**
     * Parses any RFC-8259 JSON value at container nesting `depth` (`<= 64`).
     *
     * # Arguments
     * - `&mut self`: Active parser cursor.
     * - `depth`: Current container recursion depth (`0` at document root).
     * - `member_key`: Optional enclosing object key name (used for secret-value screening).
     *
     * # Returns
     * `Ok(true)` if the parsed value was a JSON object `{ ... }`, `Ok(false)` otherwise.
     *
     * # Errors
     * Returns `Err(JsonParseError)` when `depth > JSON_MAX_NESTING_DEPTH` or syntax is invalid.
     *
     * # Panics & Invariants
     * Depth-bounded recursion (`<= 64`); never overflows the stack or panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-1001]`: Syntax violation or excessive nesting depth.
     * - `[E-LANG-1003]`: Records suspected secret string values in `self.secret_findings`.
     */                                                                                                              // | || [B.1] DOC_VAL   ||
    fn parse_value(                                                                                                  // | || [B.1] FN_VAL    ||
        &mut self, depth: usize, member_key: Option<&str>,                                                           // | || [B.1] VAL_ARG   ||
    ) -> Result<bool, JsonParseError> {                                                                              // | || [B.1] VAL_RET   ||
        if depth > JSON_MAX_NESTING_DEPTH {                                                                          // | || [B.1] VAL_DP0   ||
            return Err(self.err("JSON nesting depth exceeds 64-level limit"));                                       // | || [B.1] VAL_DP1   ||
        }                                                                                                            // | || [B.1] VAL_DPE   ||
        self.skip_ws();                                                                                              // | || [B.1] VAL_WS    ||
        let val_line = self.line;                                                                                    // | || [B.1] VAL_LN    ||
        match self.peek() {                                                                                          // | || [B.1] VAL_M0    ||
            Some(b'{') => { self.parse_object(depth)?; Ok(true) }                                                    // | || [B.1] VAL_OBJ   ||
            Some(b'[') => { self.parse_array(depth)?; Ok(false) }                                                    // | || [B.1] VAL_ARR   ||
            Some(b'"') => {                                                                                          // | || [B.1] VAL_S0    ||
                let s = self.parse_string()?;                                                                        // | || [B.1] VAL_S1    ||
                if has_secret_value_pattern(&s) {                                                                    // | || [B.1] VAL_S2    ||
                    self.secret_findings.push((                                                                      // | || [B.1] VAL_S3    ||
                        val_line, "Hardcoded secret or token prefix detected in JSON string".into(),                 // | || [B.1] VAL_S4    ||
                    ));                                                                                              // | || [B.1] VAL_S5    ||
                } else if let Some(k) = member_key {                                                                 // | || [B.1] VAL_S6    ||
                    let trimmed = s.trim();                                                                          // | || [B.1] VAL_S7    ||
                    let is_placeholder = trimmed.is_empty()                                                          // | || [B.1] VAL_S8    ||
                        || (trimmed.starts_with('<') && trimmed.ends_with('>'));                                     // | || [B.1] VAL_S9    ||
                    if is_secret_json_key_name(k) && !is_placeholder {                                               // | || [B.1] VAL_S10   ||
                        self.secret_findings.push((                                                                  // | || [B.1] VAL_S11   ||
                            val_line, format!("Hardcoded credential value assigned to key '{k}'"),                   // | || [B.1] VAL_S12   ||
                        ));                                                                                          // | || [B.1] VAL_S13   ||
                    }                                                                                                // | || [B.1] VAL_S14   ||
                }                                                                                                    // | || [B.1] VAL_S15   ||
                Ok(false)                                                                                            // | || [B.1] VAL_SE    ||
            }                                                                                                        // | || [B.1] VAL_S99   ||
            Some(b't') => { self.parse_literal(b"true")?; Ok(false) }                                                // | || [B.1] VAL_T     ||
            Some(b'f') => { self.parse_literal(b"false")?; Ok(false) }                                               // | || [B.1] VAL_F     ||
            Some(b'n') => { self.parse_literal(b"null")?; Ok(false) }                                                // | || [B.1] VAL_N     ||
            Some(b'-' | b'0'..=b'9') => { self.parse_number()?; Ok(false) }                                          // | || [B.1] VAL_NUM   ||
            _ => Err(self.err("expected valid RFC-8259 JSON value")),                                                // | || [B.1] VAL_BAD   ||
        }                                                                                                            // | || [B.1] VAL_ME    ||
    }                                                                                                                // | || [B.1] FN_VALE   ||
    /**
     * Parses a strict RFC-8259 JSON object `{ ... }` rejecting trailing commas.
     *
     * # Arguments
     * - `&mut self`: Active parser cursor positioned at `'{'`.
     * - `depth`: Current container depth (`0` captures top-level `root_keys`).
     *
     * # Returns
     * `Ok(())` on matching closing `'}'`.
     *
     * # Errors
     * Returns `Err(JsonParseError)` on missing `':'`, trailing commas, or unclosed `'{'`.
     *
     * # Panics & Invariants
     * Increments `depth + 1` for child values; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-1001]`: Trailing comma or malformed object member syntax.
     */                                                                                                              // | || [B.1] DOC_OBJ   ||
    fn parse_object(&mut self, depth: usize) -> Result<(), JsonParseError> {                                         // | || [B.1] FN_OBJ    ||
        let _ = self.advance();                                                                                      // | || [B.1] OBJ_OP    ||
        self.skip_ws();                                                                                              // | || [B.1] OBJ_WS0   ||
        if self.peek() == Some(b'}') { let _ = self.advance(); return Ok(()); }                                      // | || [B.1] OBJ_EMP   ||
        loop {                                                                                                       // | || [B.1] OBJ_LP    ||
            self.skip_ws();                                                                                          // | || [B.1] OBJ_WS1   ||
            let key_line = self.line;                                                                                // | || [B.1] OBJ_KL    ||
            if self.peek() != Some(b'"') {                                                                           // | || [B.1] OBJ_K0    ||
                return Err(self.err("expected quoted object key (trailing comma forbidden)"));                       // | || [B.1] OBJ_K1    ||
            }                                                                                                        // | || [B.1] OBJ_KE    ||
            let key = self.parse_string()?;                                                                          // | || [B.1] OBJ_KEY   ||
            if depth == 0 { self.root_keys.push((key_line, key.clone())); }                                          // | || [B.1] OBJ_RK    ||
            self.skip_ws();                                                                                          // | || [B.1] OBJ_WS2   ||
            if self.advance() != Some(b':') {                                                                        // | || [B.1] OBJ_CLN0  ||
                return Err(self.err("expected ':' after object key"));                                               // | || [B.1] OBJ_CLN1  ||
            }                                                                                                        // | || [B.1] OBJ_CLNE  ||
            let _ = self.parse_value(depth + 1, Some(key.as_str()))?;                                                // | || [B.1] OBJ_VAL   ||
            self.skip_ws();                                                                                          // | || [B.1] OBJ_WS3   ||
            match self.advance() {                                                                                   // | || [B.1] OBJ_SEP   ||
                Some(b',') => continue,                                                                              // | || [B.1] OBJ_CM    ||
                Some(b'}') => return Ok(()),                                                                         // | || [B.1] OBJ_CL    ||
                _ => return Err(self.err("expected ',' or '}' in JSON object")),                                     // | || [B.1] OBJ_BAD   ||
            }                                                                                                        // | || [B.1] OBJ_SEPE  ||
        }                                                                                                            // | || [B.1] OBJ_ELP   ||
    }                                                                                                                // | || [B.1] FN_OBJE   ||
    /**
     * Parses a strict RFC-8259 JSON array `[ ... ]` rejecting trailing commas.
     *
     * # Arguments
     * - `&mut self`: Active parser cursor positioned at `'['`.
     * - `depth`: Current container depth.
     *
     * # Returns
     * `Ok(())` on matching closing `']'`.
     *
     * # Errors
     * Returns `Err(JsonParseError)` on trailing commas or unclosed `'['`.
     *
     * # Panics & Invariants
     * Increments `depth + 1` for array elements; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-1001]`: Trailing comma or malformed array syntax.
     */                                                                                                              // | || [B.1] DOC_ARR   ||
    fn parse_array(&mut self, depth: usize) -> Result<(), JsonParseError> {                                          // | || [B.1] FN_ARR    ||
        let _ = self.advance();                                                                                      // | || [B.1] ARR_OP    ||
        self.skip_ws();                                                                                              // | || [B.1] ARR_WS0   ||
        if self.peek() == Some(b']') { let _ = self.advance(); return Ok(()); }                                      // | || [B.1] ARR_EMP   ||
        loop {                                                                                                       // | || [B.1] ARR_LP    ||
            let _ = self.parse_value(depth + 1, None)?;                                                              // | || [B.1] ARR_VAL   ||
            self.skip_ws();                                                                                          // | || [B.1] ARR_WS1   ||
            match self.advance() {                                                                                   // | || [B.1] ARR_SEP   ||
                Some(b',') => continue,                                                                              // | || [B.1] ARR_CM    ||
                Some(b']') => return Ok(()),                                                                         // | || [B.1] ARR_CL    ||
                _ => return Err(self.err("expected ',' or ']' in JSON array")),                                      // | || [B.1] ARR_BAD   ||
            }                                                                                                        // | || [B.1] ARR_SEPE  ||
        }                                                                                                            // | || [B.1] ARR_ELP   ||
    }                                                                                                                // | || [B.1] FN_ARRE   ||
}                                                                                                                    // | || [B.1] IMPL_E    ||
/**
 * Parses `src` strictly according to commentless RFC-8259 JSON with max nesting depth `64`.
 *
 * # Arguments
 * - `src`: UTF-8 JSON text slice to parse.
 *
 * # Returns
 * `Ok(JsonParsedRoot)` carrying `root_is_object`, ordered `root_keys`, and `secret_findings`.
 *
 * # Errors
 * Returns `Err(JsonParseError)` on any RFC-8259 grammar violation, comment trivia, trailing
 * comma, trailing tokens after root value, or nesting depth > `64`.
 *
 * # Panics & Invariants
 * Zero external crates, depth-bounded recursion (`<= 64`); never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`: Strict JSON parse failure.
 * - `[E-LANG-1102 | Tryte5 244/0xF4 Rollback]`: Reused by `jsonc::scan` on stripped buffers.
 */                                                                                                                  // | || [B.1] DOC_PRS   ||
pub fn parse_rfc8259_strict(src: &str) -> Result<JsonParsedRoot, JsonParseError> {                                   // | || [B.1] FN_PRS    ||
    let mut parser = Rfc8259Parser::new(src);                                                                        // | || [B.1] PRS_NEW   ||
    let root_is_object = parser.parse_value(0, None)?;                                                               // | || [B.1] PRS_VAL   ||
    parser.skip_ws();                                                                                                // | || [B.1] PRS_WS    ||
    if parser.peek().is_some() {                                                                                     // | || [B.1] PRS_TR0   ||
        return Err(parser.err("unexpected trailing content after JSON root value"));                                 // | || [B.1] PRS_TR1   ||
    }                                                                                                                // | || [B.1] PRS_TRE   ||
    Ok(JsonParsedRoot {                                                                                              // | || [B.1] PRS_OK0   ||
        root_is_object, root_keys: parser.root_keys, secret_findings: parser.secret_findings,                        // | || [B.1] PRS_OK1   ||
    })                                                                                                             // ==| || [B.1] PRS_RET   ||
}                                                                                                                    // | || [B.1] FN_PRSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Read-Only JSON Source, Comment, Width & 5-Block Spine Scanner | Z=0 SCANNER ]---------------+ || [B.2] SCANNER   ||
// || | DOC: WHAT - Combines width/comment pre-scans with `parse_rfc8259_strict` and 5-Block root spine checks.         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Populates `JsonScanOutcome` purely without mutating any `CheckReport` or touching disk.             | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Checks line lengths, leading comment lines, strict parse, and `block_1_metadata..block_5_closing`.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `scan_json_source` Pure Scanner ([MIN/REQ]) ]------------------------------------------------------ | || [B.2.1] SCAN    ||
// || | - - [ Group B.2.1.a: `scan_json_source` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Scans pure RFC-8259 JSON text into a read-only [`JsonScanOutcome`].
 *
 * # Arguments
 * - `src`: UTF-8 JSON document content to inspect.
 * - `max_cols`: Maximum allowed visible line width (canonically `100` cols).
 *
 * # Returns
 * Owned [`JsonScanOutcome`] containing syntax errors, comment lines, width overflows, secret
 * findings, and 5-Block root spine completeness/order diagnostics.
 *
 * # Panics & Invariants
 * Pure read-only scanner with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1001]`: `comment_lines` and `parse_error`.
 * - `[E-LANG-1002]`: `!root_is_object`, `missing_spine_keys`, and `out_of_order_spine`.
 * - `[E-LANG-1003]`: `width_over_lines` and `secret_findings`.
 */                                                                                                                  // | || [B.2] DOC_SCN   ||
#[must_use]                                                                                                          // | || [B.2] MU_SCN    ||
pub fn scan_json_source(src: &str, max_cols: usize) -> JsonScanOutcome {                                             // | || [B.2] FN_SCN    ||
    let mut out = JsonScanOutcome::default();                                                                        // | || [B.2] SCN_OUT   ||
    for (idx, line) in src.lines().enumerate() {                                                                     // | || [B.2] SCN_LP    ||
        let ln = idx + 1;                                                                                            // | || [B.2] SCN_LN    ||
        let len = line.chars().count();                                                                              // | || [B.2] SCN_LEN   ||
        let t = line.trim_start();                                                                                   // | || [B.2] SCN_TR    ||
        let is_v2_seal = t.starts_with("\"scripture_seal\":")                                                        // | || [B.2] SCN_V2A   ||
            && t.contains("OMNI-SEAL-V2:") && len <= 120;                                                            // | || [B.2] SCN_V2B   ||
        if len > max_cols && !is_v2_seal { out.width_over_lines.push((ln, len)); }                                   // | || [B.2] SCN_WD    ||
        if t.starts_with("//") || t.starts_with("/*") || t.starts_with('#') {                                        // | || [B.2] SCN_CM0   ||
            out.comment_lines.push(ln);                                                                              // | || [B.2] SCN_CM1   ||
        }                                                                                                            // | || [B.2] SCN_CME   ||
    }                                                                                                                // | || [B.2] SCN_ELP   ||
    match parse_rfc8259_strict(src) {                                                                                // | || [B.2] SCN_P0    ||
        Err(e) => { out.parse_error = Some(e); }                                                                     // | || [B.2] SCN_PERR  ||
        Ok(parsed) => {                                                                                              // | || [B.2] SCN_POK   ||
            out.root_is_object = parsed.root_is_object;                                                              // | || [B.2] SCN_RO    ||
            out.secret_findings = parsed.secret_findings;                                                            // | || [B.2] SCN_SF    ||
            if parsed.root_is_object {                                                                               // | || [B.2] SCN_SP0   ||
                let mut last_idx: Option<usize> = None;                                                              // | || [B.2] SCN_LI    ||
                for &req in &JSON_FIVE_BLOCK_ROOT_KEYS {                                                             // | || [B.2] SCN_SP1   ||
                    if let Some(pos) = parsed.root_keys.iter().position(|(_, k)| k == req) {                         // | || [B.2] SCN_SP2   ||
                        if let Some(prev) = last_idx {                                                               // | || [B.2] SCN_SP3   ||
                            if pos < prev { out.out_of_order_spine = true; }                                         // | || [B.2] SCN_SP4   ||
                        }                                                                                            // | || [B.2] SCN_SP5   ||
                        last_idx = Some(pos);                                                                        // | || [B.2] SCN_SP6   ||
                    } else {                                                                                         // | || [B.2] SCN_SP7   ||
                        out.missing_spine_keys.push(req);                                                            // | || [B.2] SCN_SP8   ||
                    }                                                                                                // | || [B.2] SCN_SP9   ||
                }                                                                                                    // | || [B.2] SCN_SPE1  ||
            }                                                                                                        // | || [B.2] SCN_SPE   ||
            out.root_keys = parsed.root_keys;                                                                        // | || [B.2] SCN_RK    ||
        }                                                                                                            // | || [B.2] SCN_POKE  ||
    }                                                                                                                // | || [B.2] SCN_PE    ||
    out                                                                                                            // ==| || [B.2] SCN_RET   ||
}                                                                                                                    // | || [B.2] FN_SCNE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Exposes `eval_json_scan_status` evaluating Rev 5 and readiness into `JsonLeafStatus`.               | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `JSON_TYPES_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                 | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_json_scan_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`JsonLeafStatus`] for `json::scan` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when parser and spine scanner passed self-check.
 *
 * # Returns
 * - [`JsonLeafStatus::Halt`] (`-2`) if `JSON_TYPES_SEALED != 1` or `rev != 5`.
 * - [`JsonLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`JsonLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_json_scan_status(rev: u32, ready: bool) -> JsonLeafStatus {                                        // | || [B.3] FN_EV     ||
    if JSON_TYPES_SEALED != 1 || rev != JSON_SCAN_INTERFACE_REV { JsonLeafStatus::Halt }                             // | || [B.3] EV_H      ||
    else if !ready { JsonLeafStatus::Rollback }                                                                      // | || [B.3] EV_R      ||
    else { JsonLeafStatus::Proceed }                                                                               // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Parses pure JSON without external tools and reports exact line and column errors.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `parse_rfc8259_strict` (depth <= 64) and `scan_json_source` cleanly for  : || [B.4] INTERMED  ||
// ||   :   both `json::verify` and `jsonc::scan`.                                                                      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dependency Wing-7B `rust_body.lib` (`0x02`) enforcing strict       : || [B.4] ENGINE    ||
// ||   :   RFC-8259 grammar and 5-Block root spine ordering with zero report mutation (`no_leak=true`).                : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | JSON Scanner 4x4 Bench             | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `JSON_TYPES_SEALED`, Rev 5, `0x02` & PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `json_scan_self_audit()` verifying strict RFC-8259 & depth-64 cap.           | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `json_scan_triad_gate(rev)` + `DAR_MAP` escalation ledger (`1001..1004`).    | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving grammar, spine, depth & `0x02` commit.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `json_scan_proof_sheet()` (1x eval -> `0x02` baton).          | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `JSON_TYPES_SEALED == 1`, Rev 5, baton `0x02`, module ID & exact 12B/16B POD layouts.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if leaf interlock or POD ABI drifts.                                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified at compile time.                     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time JSON Scanner Calipers ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(JSON_TYPES_SEALED == 1);                                                                     // ==| || [A.1] TY_PIN    ||
const _: () = assert!(JSON_SCAN_INTERFACE_REV == 5 && JSON_SCAN_BATON_BIT == 0x02);                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!JSON_SCAN_MODULE_ID.is_empty());                                                            // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<JsonLeafStatus>() == 1);                                                // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<JsonScanFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<JsonScanProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `parse_rfc8259_strict` and `scan_json_source` against positive & negative probes.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies zero-dep RFC-8259 parsing rejects trailing commas, leading zeros, and comments.           | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory `json_scan_self_audit()` returning static `E-LANG-1004` messages on drift.           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `json_scan_self_audit` Probe ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `json_scan_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `json::scan` RFC-8259 parsing and spine logic.
 *
 * # Arguments
 * None (evaluates compiled parser against valid, trailing-comma, and comment probes in memory).
 *
 * # Returns
 * `Ok(())` when valid JSON parses cleanly and malformed/commented inputs fail closed.
 *
 * # Errors
 * Returns a static `[E-LANG-1004]` reason if any parser invariant drifts.
 *
 * # Panics & Invariants
 * Never panics and never touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt]`: Emitted on any scanner invariant drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn json_scan_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    let ok = "{\"a\": 1, \"b\": [true, false, null, -3.5e+2, \"hi\\u0021\"]}";                                       // | || [A.2] SA_OKS    ||
    if parse_rfc8259_strict(ok).is_err() {                                                                           // | || [A.2] SA_C1     ||
        return Err("[E-LANG-1004] json::scan self-audit failed: valid RFC-8259 rejected");                           // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    if parse_rfc8259_strict("{\"a\": 1,}").is_ok() || parse_rfc8259_strict("{\"a\": 01}").is_ok() {                  // | || [A.2] SA_C2     ||
        return Err("[E-LANG-1004] json::scan self-audit failed: invalid RFC-8259 escaped");                          // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    let bad_cmt = scan_json_source("// illegal\n{}\n", 100);                                                         // | || [A.2] SA_CM     ||
    if bad_cmt.comment_lines.is_empty() || bad_cmt.parse_error.is_none() {                                           // | || [A.2] SA_C3     ||
        return Err("[E-LANG-1004] json::scan self-audit failed: comment check drifted");                             // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `json_scan_triad_gate(rev)` and pins `DAR_MAP` for `json::scan`.                               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x02`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `json_scan_self_audit()` then `eval_json_scan_status(rev, true)`.                             | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `json_scan_triad_gate` & O(1) DAR Fault Map ([STD]) ]---------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `json_scan_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=scan_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `json::scan` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`JsonLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`JsonLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn json_scan_triad_gate(rev: u32) -> JsonLeafStatus {                                                            // | || [A.3] FN_TG     ||
    if json_scan_self_audit().is_err() { return JsonLeafStatus::Halt; }                                              // | || [A.3] TG_SA     ||
    eval_json_scan_status(rev, true)                                                                               // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies RFC-8259 parsing, depth-64 cap, spine order, secret hits & `0x02` commit.                  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `json::scan` catches every malformed JSON pattern cleanly.                         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `json::scan` Unit Suite ([STD]) ]----------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying ordered 5-Block JSON scan passes cleanly.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when a complete ordered 5-Block JSON object scans cleanly (`is_clean() == true`).
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on parser regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies clean `+1:PROCEED` scan with zero `1001..1003` hits.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_json_scan_sec1_always_pass_ordered_five_block_spine() {                                                  // | || [A.4] T1_FN     ||
        let src = concat!(                                                                                           // | || [A.4] T1_S0     ||
            "{\n  \"block_1_metadata\": {},\n  \"block_2_opening\": {},\n",                                          // | || [A.4] T1_S1     ||
            "  \"block_3_body\": {},\n  \"block_4_audit\": {},\n  \"block_5_closing\": {}\n}\n",                     // | || [A.4] T1_S2     ||
        );                                                                                                           // | || [A.4] T1_SE     ||
        let out = scan_json_source(src, 100);                                                                        // | || [A.4] T1_O      ||
        assert!(out.is_clean());                                                                                     // | || [A.4] T1_A1     ||
        assert_eq!(out.root_keys.len(), 5);                                                                          // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying bad escapes, depth > 64 & out-of-order spine.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when bad escapes, deep nesting (`66` brackets), and swapped spine keys fail cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!` if any negative syntax or spine guard leaks.
     *
     * # Diagnostic & DAR Codes
     * Exercises `[E-LANG-1001]` syntax/depth errors and `[E-LANG-1002]` spine order detection.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_json_scan_sec2_never_fail_depth_escapes_and_order() {                                                    // | || [A.4] T2_FN     ||
        assert!(parse_rfc8259_strict("{\"x\": \"\\z\"}").is_err());                                                  // | || [A.4] T2_A1     ||
        let deep = format!("{}{}", "[".repeat(66), "]".repeat(66));                                                  // | || [A.4] T2_DP     ||
        assert!(parse_rfc8259_strict(&deep).is_err());                                                               // | || [A.4] T2_A2     ||
        let swapped = concat!(                                                                                       // | || [A.4] T2_SW0    ||
            "{\"block_2_opening\":{},\"block_1_metadata\":{},\"block_3_body\":{},",                                  // | || [A.4] T2_SW1    ||
            "\"block_4_audit\":{},\"block_5_closing\":{}}",                                                          // | || [A.4] T2_SW2    ||
        );                                                                                                           // | || [A.4] T2_SWE    ||
        let out = scan_json_source(swapped, 200);                                                                    // | || [A.4] T2_O      ||
        assert!(out.out_of_order_spine && !out.is_clean());                                                          // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying trailing tokens, secret hits & triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when trailing garbage fails, hardcoded `api_key` flags, and triad gate returns Proceed.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on invariant drift.
     *
     * # Diagnostic & DAR Codes
     * Exercises `[E-LANG-1001]` trailing token rejection & `[E-LANG-1003]` secret detection.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_json_scan_sec3_invariants_trailing_and_secrets() {                                                       // | || [A.4] T3_FN     ||
        assert!(parse_rfc8259_strict("{} []").is_err());                                                             // | || [A.4] T3_A1     ||
        let sec = scan_json_source("{\"api_key\": \"live_secret_value\"}", 100);                                     // | || [A.4] T3_SC     ||
        assert_eq!(sec.secret_findings.len(), 1);                                                                    // | || [A.4] T3_A2     ||
        assert_eq!(json_scan_triad_gate(5), JsonLeafStatus::Proceed);                                                // | || [A.4] T3_A3     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x02` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `json_scan_proof_sheet` packs `0x02` and `commit_json_scan_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x02` release without `[E-LANG-1004 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_json_scan_sec4_emergence_proof_sheet_and_commit() {                                                      // | || [A.4] T4_FN     ||
        let ps = json_scan_proof_sheet();                                                                            // | || [A.4] T4_PS     ||
        let card = json_scan_flight_card();                                                                          // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_json_scan_ready());                                                                               // | || [A.4] T4_RD     ||
        assert_eq!(commit_json_scan_baton(&card), Ok(JSON_SCAN_BATON_BIT));                                          // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `JsonScanProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x02`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `json/mod.rs` verify `json::scan` in O(1) without cascading re-evaluations.                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `json_scan_flight_card` and `is_json_scan_ready`.                            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `json_scan_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `json::scan` criteria once (`1x`) and synthesizes a 16-byte [`JsonScanProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`json_scan_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`JsonScanProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x02` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 1004` (`[E-LANG-1004 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn json_scan_proof_sheet() -> JsonScanProofSheet {                                                               // | || [A.5] FN_PS     ||
    let s1: i8 = if JSON_TYPES_SEALED == 1 && JSON_SCAN_INTERFACE_REV == 5 { 1 } else { -2 };                        // | || [A.5] PS_S1     ||
    let s2: i8 = if json_scan_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_json_scan_status(JSON_SCAN_INTERFACE_REV, true) as i8                                                   // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && JSON_SCAN_SEALED == 1 { s3 } else { -2 };                                  // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 1004 } else { 0 };                                                                    // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (JSON_SCAN_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                              // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    JsonScanProofSheet {                                                                                             // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves our built-in JSON parser rejects typos, trailing commas & comments reliably.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 6 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSON scan leaf (`0x02`) `rust_audit.lib` bench releasing `0x02` : || [A.6] ENGINE    ||
// ||   :   strictly when depth-64 RFC-8259 parsing and spine checks pass (`no_leak=true`).                             : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `json_scan_flight_card` & `is_json_scan_ready`.                            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_json_scan_rail` & `project_json_scan_tryte5`.                     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `JSON_SCAN_SEALED = 1` & Proof Card reconciliation (`0x02`).               | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_json_scan` & `commit_json_scan_baton`.                         | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `JsonScanFlightCard` via 1x `json_scan_proof_sheet` & exposes leaf readiness.       | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `json_scan_flight_card` & `is_json_scan_ready` ([MIN/REQ]) ]--------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`JsonScanFlightCard`] by evaluating [`json_scan_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `json_scan_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`JsonScanFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 2`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x02`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 1004` (`[E-LANG-1004 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn json_scan_flight_card() -> JsonScanFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = json_scan_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    JsonScanFlightCard {                                                                                             // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { JSON_SCAN_BATON_BIT } else { 0 },                                      // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 2,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `json::scan` earns its `0x02` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `json_scan_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-1004 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_json_scan_ready() -> bool { json_scan_proof_sheet().earned_baton != 0 }                                  // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `JsonScanFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B JSON scanner telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rails.       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_json_scan_rail` & `project_json_scan_tryte5` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`JsonScanFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonScanFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-1004 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`, `+1` -> `+1:PROCEED`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_json_scan_rail(card: &JsonScanFlightCard) -> &'static str {                                     // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`JsonScanFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonScanFlightCard`].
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
pub const fn project_json_scan_tryte5(card: &JsonScanFlightCard) -> u8 {                                             // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x02`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `JSON_SCAN_SEALED = 1` consumed by `json::verify` & `jsonc`.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across `json/` and `jsonc::scan` without re-audits.          | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `json::verify` & `jsonc::scan`.      | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `JSON_SCAN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `json::scan` (`0x02`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify the zero-dep RFC-8259 parser and 12B/16B
 * PODs; read by `json::verify`, `json/mod.rs`, and `jsonc::scan` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-1004 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const JSON_SCAN_SEALED: u32 = 1;                                                                               // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `JSON_SCAN_BATON_BIT` (`0x02`) strictly when `card` clears Commit Law invariants.          | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_json_scan` pure predicate gating `commit_json_scan_baton`.                              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_json_scan` & `commit_json_scan_baton` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonScanFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x02`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 2`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_json_scan_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-1004 | Tryte5 243/0xF3 Halt]` in [`commit_json_scan_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_json_scan(card: &JsonScanFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    JSON_SCAN_SEALED == 1 && card.baton_mask == JSON_SCAN_BATON_BIT && card.dar_code == 0                            // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 2 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_json_scan`] before releasing `JSON_SCAN_BATON_BIT`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonScanFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(JSON_SCAN_BATON_BIT)` (`0x02`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-1004")` whenever [`can_commit_json_scan`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-1004 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_JSON_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_json_scan_baton(card: &JsonScanFlightCard) -> Result<u32, &'static str> {                        // | || [C.4] FN_CMT    ||
    if can_commit_json_scan(card) { Ok(JSON_SCAN_BATON_BIT) } else { Err("E-LANG-1004") }                          // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes zero-dep RFC-8259 JSON parsing cleanly before any policy verdict is emitted.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `parse_rfc8259_strict`, `scan_json_source` & `0x02` baton seal.          : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSON scan (`0x02`) leaf closing with 12B/16B PODs & seal.       : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Depth-64 RFC-8259 parser & spine scan clear `0x02` baton cleanly.          : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory JSON scan posture resting calmly at `0:AWAIT`.                    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Parser drift isolated before `json::verify` builds `CheckReport`.          : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Interlock or self-audit trip stops fail-closed (`E-LANG-1004`).            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Joshua 6:3 (open:WEB) [C24.121[00000]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "All your men of war shall march around the city, going around the city once. You shall do this six days."  : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
