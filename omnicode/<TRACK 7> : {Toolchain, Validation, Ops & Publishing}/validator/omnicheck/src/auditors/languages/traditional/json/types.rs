// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B JSON Auditor Types Leaf         | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/json/types.rs                             | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.json.types                    | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.json                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0200`) - Strict RFC-8259 JSON Auditor Types, Spine & DAR Constants (`0x01`)  | || [M.2] LAYER     ||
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
// || | @role          Define Strict JSON Auditor Identity, Block Spine Keys, Parse PODs & `DIAG_LANG_JSON_*` Codes     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B JSON Types Leaf)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across strict zero-comment RFC-8259 `.json` files   | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=RFC-8259 Pure JSON | MAX=All Workspace JSON Schemas    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: json/mod.rs | below: Rungs 1..6 (`0x007F`) | out: json/scan.rs, json/verify.rs, jsonc    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Pure Rust RFC-8259 model with zero external `serde_json` dependency.                          | || [M.6] INVAR 2   ||
// || |                3. Pins `JSON_AUDITOR_ID`, `JSON_5BLOCK_KEYS`, `JsonScanOutcome`, and `DIAG_LANG_JSON_*`.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Corinthians 14:22                                                                            : || [Z:-1] KJV (0)  ||
// ||   :   "Wherefore tongues are for a sign, not to them that believe, but to them that believe not: but prophesying  : || [Z:-1] KJV_TXT  ||
// ||   :    serveth not for them that believe not, but for them which believe."                                        : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Corinthians 14:23                                                                            : || [Z:-1] WEB (+1) ||
// ||   :   "If therefore the whole assembly is assembled together and all speak with other languages, and unlearned    : || [Z:-1] WEB_TXT  ||
// ||   :    or unbelieving people come in, won't they say that you are crazy?"                                         : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C118.26[--+++]] (1 Corinthians 14:22) | [C118.27[-0---]] (1 Corinthians 14:23) dual-witness   : || [Z:-1] ANCHOR   ||
// ||   : @principle     Data-first JSON contracts organize comment-free records into readable 5-Block structures       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:ceb41e448123124cf3980343:6a5d9d42fb4b1759ffed4e424b05e77d9e7a8f349099f0d2      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names the clean structure for strict `.json` config files -- zero comments, zero     : || [M.8] HUMAN     ||
// ||   :     trailing commas, readable key-based 5-Block organization, and zero leaked API tokens or passwords.        : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `JSON_AUDITOR_ID`, `JsonParseError`, `JsonScanOutcome`, and        : || [M.8] INTERMED  ||
// ||   :     `JSON_SECRET_KEY_PATTERNS` shared cleanly across `json::scan`, `json::verify`, and `jsonc::verify`.       : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B JSON types leaf (`0x01`) binding `DIAG_LANG_JSON_*`           : || [M.8] ENGINE    ||
// ||   :     (`1001..1004`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, strict RFC-8259 JSON taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | JSON Types & PODs                 | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `json::types`.             | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : Rung 6 `FRAMEWORK_SEALED` + `DIAG_LANG_JSON_1001..1004` DAR codes.         | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : Rev 5, baton `0x01`, depth `64`, ceiling `100` & 5-Block spine keys.       | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     Ontology & PODs  : `JsonLeafStatus`, `JsonParseError`, `JsonScanOutcome`, 12B/16B PODs.       | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining strict commentless RFC-8259 JSON checks.   | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::json::types`.                    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming scope, DAR codes (`1001..1004`), and strict RFC-8259 bounds.        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `json::types` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Strict RFC-8259 JSON auditor types, 5-Block root spine constants, secret classifiers, and
 * C-ABI PODs (`traditional::json::types`, leaf baton `0x01`).
 *
 * # Purpose
 * Defines [`JsonLeafStatus`], [`JsonParseError`], [`JsonParsedRoot`], [`JsonScanOutcome`],
 * [`JSON_FIVE_BLOCK_ROOT_KEYS`], and fixed 12-byte/16-byte Flight Card and Proof Sheet PODs
 * consumed downward by `json::scan`, `json::verify`, and `jsonc::scan`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`: Malformed RFC-8259 syntax or illegal comment.
 * - `[E-LANG-1002 | Tryte5 244/0xF4 Rollback]`: Missing or out-of-order 5-Block root object keys.
 * - `[E-LANG-1003 | Tryte5 244/0xF4 Rollback]`: Secret key/value leak or line width > 100 cols.
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit or Commit Law failure.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports Rung-6 `FRAMEWORK_SEALED` and re-exports `DIAG_LANG_JSON_*` (`1001..1004`).                 | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG over Rungs `1..6` (`0x007F`) with zero external dependencies.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports only; zero glob imports and zero lateral auditor imports.                             | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Rung 1..6 Interlock & `DIAG_LANG_JSON_*` Imports ] - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use crate::auditors::framework::FRAMEWORK_SEALED;                                                                    // | || [O.2] USE_FW    ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_LANG_JSON_BLOCK_SPINE, DIAG_LANG_JSON_SECRET_OR_WIDTH,                                                      // | || [O.2] USE_ER1   ||
    DIAG_LANG_JSON_SELF_AUDIT_HALT, DIAG_LANG_JSON_SYNTAX_OR_COMMENT,                                                // | || [O.2] USE_ER2   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton, Ceiling & Spine Pins | Z=0 CONSTANTS ]---------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, baton `0x01`, depth `64`, ceiling `100`, auditor ID, and 5-Block root keys.            | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds every strict RFC-8259 parser bound and root spine check on immutable constants.             | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton, Depth, Width & 5-Block Root Spine Constants ([MIN/REQ]) ]------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, `0x01`, Nesting Depth `64` & 5-Block Root Keys ] - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::json::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_json_types_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const JSON_TYPES_INTERFACE_REV: u32 = 5;                                                                       // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule earned baton bit owned by `json::types` (`0x01`, Bit 0).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` OR'd with `scan` (`0x02`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Refused when self-audit fails.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const JSON_TYPES_BATON_BIT: u32 = 0x01;                                                                        // ==| || [PIN] BATON=01  ||
/**
 * Canonical dot-separated module identity for `traditional::json::types`.
 *
 * # Value & Invariants
 * Non-empty static string matching Block 1 `@id`.
 *
 * # Diagnostic & DAR Codes
 * Checked non-empty at compile time in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const JSON_TYPES_MODULE_ID: &str =                                                                               // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.json.types";                               // ==| || [PIN] MOD_ID    ||
/**
 * Canonical Track 7 auditor identity string for the strict JSON auditor capsule.
 *
 * # Value & Invariants
 * Published to `traditional::TRADITIONAL_AUDITORS` and Track 7 CLI registry consumers.
 *
 * # Diagnostic & DAR Codes
 * Checked non-empty at compile time in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const JSON_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.json";                             // ==| || [PIN] AUD_ID    ||
/**
 * Maximum recursive container nesting depth accepted by the strict RFC-8259 JSON parser (`64`).
 *
 * # Value & Invariants
 * Prevents stack exhaustion on pathological inputs (`[[[[...]]]]`); depth > 64 fails closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`: Exceeding `64` levels returns a parse error.
 */                                                                                                                  // | || [O.3] DOC_DEP   ||
pub const JSON_MAX_NESTING_DEPTH: usize = 64;                                                                      // ==| || [PIN] DEPTH=64  ||
/**
 * Canonical line-width ceiling for pure RFC-8259 5-Block JSON files (`100` columns).
 *
 * # Value & Invariants
 * Matches `validator/templates/json/{contract,registry}_wireframe.json` (`<= 100` cols).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1003 | Tryte5 244/0xF4 Rollback]`: Lines exceeding `100` cols fail validation.
 */                                                                                                                  // | || [O.3] DOC_COL   ||
pub const JSON_MAX_LINE_COLS: usize = 100;                                                                         // ==| || [PIN] COLS=100  ||
/**
 * Canonical ordered root object keys forming the data-only 5-Block JSON spine.
 *
 * # Value & Invariants
 * Exactly 5 ordered keys (`block_1_metadata`..`block_5_closing`) required in 5-Block JSON files.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1002 | Tryte5 244/0xF4 Rollback]`: Missing or out-of-order spine keys fail audit.
 */                                                                                                                  // | || [O.3] DOC_SPN   ||
pub const JSON_FIVE_BLOCK_ROOT_KEYS: [&str; 5] = [                                                                   // | || [O.3] SPN_0     ||
    "block_1_metadata", "block_2_opening", "block_3_body", "block_4_audit", "block_5_closing",                       // | || [O.3] SPN_1     ||
];                                                                                                                 // ==| || [PIN] SPINE_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Ontology Enums, Parse Records & Fixed 12B/16B C-ABI PODs | Z=0 DATA ]----------------------------------+ || [O.4] DATA      ||
// || | DOC: WHAT - Declares `JsonLeafStatus`, `JsonParseError`, `JsonParsedRoot`, `JsonScanOutcome` & PODs.            | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `json::scan` and `jsonc::scan` pure data producers separated from `CheckReport` emission.     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` status enum, owned scan records, and exact 12B/16B `#[repr(C)]` POD structs.          | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Status Enum, Parse/Scan Structs & 12B/16B C-ABI PODs ([STD]) ]------------------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: `JsonLeafStatus`, `JsonParseError`, `JsonParsedRoot`, `JsonScanOutcome` & PODs ] - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 verdict enum for Wing-7B `traditional::json` leaves (`#[repr(i8)]`).
 *
 * # Variants
 * - `Proceed = 1`: `+1:PROCEED` -- leaf checks and downward interlocks cleared.
 * - `Await = 0`: `0:AWAIT` -- advisory condition resting calmly.
 * - `Rollback = -1`: `-1:ROLLBACK` -- recoverable invariant mismatch isolated.
 * - `Halt = -2`: `NULL:HALT` -- hard revision or self-audit tripwire tripped.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]`, exact size `1` byte.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto `Tryte5Trunk` (`243..=246`) and `[E-LANG-1004 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum JsonLeafStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /**
     * Clean `+1:PROCEED` verdict (`+1`): leaf invariants and downward seals verified.
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                     // | || [+1] PROCEED    ||
    /**
     * Calm `0:AWAIT` verdict (`0`): advisory observation resting safely.
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Recoverable `-1:ROLLBACK` verdict (`-1`): isolated readiness mismatch.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` verdict (`-2`): hard invariant or ABI tripwire tripped.
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Exact 1-based source location and diagnostic description of a strict RFC-8259 parse failure.
 *
 * # Fields
 * - `line`: 1-based source line number where parsing failed.
 * - `col`: 1-based byte/character column on `line`.
 * - `message`: Human-readable description of the RFC-8259 grammar violation.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]` in `json::verify`.
 * - `[E-LANG-1102 | Tryte5 244/0xF4 Rollback]` when propagated from `jsonc::scan`.
 */                                                                                                                  // | || [O.4] DOC_PE    ||
#[derive(Clone, Debug, PartialEq, Eq)]                                                                               // | || [O.4] PE_DRV    ||
pub struct JsonParseError {                                                                                          // | || [O.4] PE_DEF    ||
    /**
     * 1-based line number where strict RFC-8259 parsing stopped.
     */                                                                                                              // | || [O.4] PE_F1     ||
    pub line: usize,                                                                                                 // | || [O.4] PE_LN     ||
    /**
     * 1-based column offset on `line` where the unexpected byte appeared.
     */                                                                                                              // | || [O.4] PE_F2     ||
    pub col: usize,                                                                                                  // | || [O.4] PE_CL     ||
    /**
     * Concise ASCII explanation of the syntax violation.
     */                                                                                                              // | || [O.4] PE_F3     ||
    pub message: String,                                                                                             // | || [O.4] PE_MG     ||
}                                                                                                                    // | || [O.4] PE_END    ||
/**
 * Pure parsed summary returned by `json::scan::parse_rfc8259_strict` on valid RFC-8259 input.
 *
 * # Fields
 * - `root_is_object`: `true` when the root JSON value is an object `{ ... }`.
 * - `root_keys`: Ordered `(line_no, key_name)` pairs of top-level object members.
 * - `secret_findings`: `(line_no, reason)` pairs where secret keys or token values were seen.
 *
 * # Diagnostic & DAR Codes
 * Shared cleanly between `json::scan` (`1002`/`1003`) and `jsonc::scan` (`1102`/`1103`).
 */                                                                                                                  // | || [O.4] DOC_PR    ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] PR_DRV    ||
pub struct JsonParsedRoot {                                                                                          // | || [O.4] PR_DEF    ||
    /**
     * `true` when the root RFC-8259 value is a JSON object `{ ... }`.
     */                                                                                                              // | || [O.4] PR_F1     ||
    pub root_is_object: bool,                                                                                        // | || [O.4] PR_OBJ    ||
    /**
     * Ordered `(1-based line_no, key_name)` list of top-level object keys.
     */                                                                                                              // | || [O.4] PR_F2     ||
    pub root_keys: Vec<(usize, String)>,                                                                             // | || [O.4] PR_KYS    ||
    /**
     * `(1-based line_no, detail)` list of suspected secret keys or token literals found.
     */                                                                                                              // | || [O.4] PR_F3     ||
    pub secret_findings: Vec<(usize, String)>,                                                                       // | || [O.4] PR_SEC    ||
}                                                                                                                    // | || [O.4] PR_END    ||
/**
 * Complete read-only observation record produced by `json::scan::scan_json_source`.
 *
 * # Fields
 * - `parse_error`: First strict RFC-8259 syntax error if parsing failed.
 * - `root_is_object`: `true` when the parsed root value is `{ ... }`.
 * - `root_keys`: Ordered `(line_no, key)` list of top-level object members.
 * - `comment_lines`: 1-based lines containing unquoted `//`, block comment, or `#` prefixes.
 * - `width_over_lines`: `(line_no, col_len)` pairs exceeding `max_cols`.
 * - `secret_findings`: `(line_no, detail)` pairs flagging suspected secret leaks.
 * - `missing_spine_keys`: Any keys from [`JSON_FIVE_BLOCK_ROOT_KEYS`] absent at root.
 * - `out_of_order_spine`: `true` when present 5-Block root keys appear out of canonical order.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1001]`: Populated via `parse_error` / `comment_lines`.
 * - `[E-LANG-1002]`: Populated via `!root_is_object`, `missing_spine_keys`, `out_of_order_spine`.
 * - `[E-LANG-1003]`: Populated via `width_over_lines` / `secret_findings`.
 */                                                                                                                  // | || [O.4] DOC_SCO   ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] SCO_DRV   ||
pub struct JsonScanOutcome {                                                                                         // | || [O.4] SCO_DEF   ||
    /**
     * Strict RFC-8259 parse error when the JSON document is syntactically invalid.
     */                                                                                                              // | || [O.4] SCO_F1    ||
    pub parse_error: Option<JsonParseError>,                                                                         // | || [O.4] SCO_PE    ||
    /**
     * `true` when the parsed JSON root value is an object `{ ... }`.
     */                                                                                                              // | || [O.4] SCO_F2    ||
    pub root_is_object: bool,                                                                                        // | || [O.4] SCO_RO    ||
    /**
     * Ordered `(1-based line_no, key_name)` list of root object keys.
     */                                                                                                              // | || [O.4] SCO_F3    ||
    pub root_keys: Vec<(usize, String)>,                                                                             // | || [O.4] SCO_RK    ||
    /**
     * 1-based line numbers where illegal comment syntax appeared outside JSON strings.
     */                                                                                                              // | || [O.4] SCO_F4    ||
    pub comment_lines: Vec<usize>,                                                                                   // | || [O.4] SCO_CM    ||
    /**
     * `(1-based line_no, char_len)` pairs exceeding the configured JSON width ceiling.
     */                                                                                                              // | || [O.4] SCO_F5    ||
    pub width_over_lines: Vec<(usize, usize)>,                                                                       // | || [O.4] SCO_WO    ||
    /**
     * `(1-based line_no, detail)` pairs flagging suspected secret keys or token values.
     */                                                                                                              // | || [O.4] SCO_F6    ||
    pub secret_findings: Vec<(usize, String)>,                                                                       // | || [O.4] SCO_SC    ||
    /**
     * Required 5-Block root keys missing from the top-level JSON object.
     */                                                                                                              // | || [O.4] SCO_F7    ||
    pub missing_spine_keys: Vec<&'static str>,                                                                       // | || [O.4] SCO_MS    ||
    /**
     * `true` when present 5-Block root keys appear out of `block_1..block_5` order.
     */                                                                                                              // | || [O.4] SCO_F8    ||
    pub out_of_order_spine: bool,                                                                                    // | || [O.4] SCO_OO    ||
}                                                                                                                    // | || [O.4] SCO_END   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `json::types` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x01` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `1004` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`1`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct JsonTypesFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x01` when ready, else `0x00`).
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
     * Leaf ordinal inside the JSON capsule (`1` for `types`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `json::types` Block 4.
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
pub struct JsonTypesProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Names the five pure JSON block keys and safety bounds before any check runs.           : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `JsonParseError`, `JsonParsedRoot`, `JsonScanOutcome`, and           : || [O.5] INTERMED  ||
// ||   :   `DIAG_LANG_JSON_1001..1004` cleanly for `json::scan`, `json::verify`, and `jsonc::scan`.                    : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSON types leaf (`0x01`) downward over Rungs `1..6` (`0x007F`), : || [O.5] ENGINE    ||
// ||   :   locking 12B/16B `#[repr(C)]` PODs and depth `64` bounds inside Static Hemisphere X ahead of Block 3.        : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | JSON Secret Classifiers & Status Gate     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Secret Guards | [B.2] Outcome Pred | [B.3] Status Gate | [B.4] Contract       || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Secret Classifiers : `is_secret_json_key_name` & `has_secret_value_pattern`.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [STD]     Outcome Predicate  : `JsonScanOutcome::is_clean` structural summary check.         | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [MIN/REQ] Leaf Status Gate   : `eval_json_types_status` pure T4 selector (`+1/0/-1/-2`).     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational JSON types boundary + `@body_contract`.           | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Pure Secret Key-Name & Token-Value Classifiers | Z=0 SECURITY ]-------------------------------+ || [B.1] SECURITY  ||
// || | DOC: WHAT - Classifies secret-bearing JSON member keys and high-confidence hardcoded token string prefixes.     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Blocks accidental credential commits while exempting policy-flag keys (`secrets_permitted`, etc.).  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure ASCII case-folding key allowlist/denylist paired with token-prefix checks.                     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `is_secret_json_key_name` & `has_secret_value_pattern` ([MIN/REQ]) ]------------------------------- | || [B.1.1] SECRET  ||
// || | - - [ Group B.1.1.a: Pure Secret Key-Name & Token-Prefix Classifiers ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `key` denotes a credential-bearing JSON field name rather than a policy
 * flag.
 *
 * # Arguments
 * - `key`: Decoded JSON object member key name.
 *
 * # Returns
 * `true` when the lowercased key matches a secret credential name (`password`, `passwd`,
 * `api_key`, `apikey`, `access_token`, `auth_token`, `private_key`, `client_secret`, or
 * standalone `secret`), excluding policy flags (`secrets_permitted`, `zero_secrets`,
 * `requires_zero_secrets`, `secret_or_width`, `secret_or_comment`).
 *
 * # Panics & Invariants
 * Pure read-only ASCII lowercase check; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1003 | Tryte5 244/0xF4 Rollback]`: Drives secret-leak detection in `json::scan`.
 */                                                                                                                  // | || [B.1] DOC_SK    ||
#[must_use]                                                                                                          // | || [B.1] MU_SK     ||
pub fn is_secret_json_key_name(key: &str) -> bool {                                                                  // | || [B.1] FN_SK     ||
    let k = key.trim().to_ascii_lowercase();                                                                         // | || [B.1] SK_LOW    ||
    if matches!(                                                                                                     // | || [B.1] SK_AL0    ||
        k.as_str(),                                                                                                  // | || [B.1] SK_AL1    ||
        "secrets_permitted" | "zero_secrets" | "requires_zero_secrets"                                               // | || [B.1] SK_AL2    ||
            | "secret_or_width" | "secret_or_comment" | "secret_findings"                                            // | || [B.1] SK_AL3    ||
    ) {                                                                                                              // | || [B.1] SK_AL4    ||
        return false;                                                                                                // | || [B.1] SK_AL5    ||
    }                                                                                                                // | || [B.1] SK_ALE    ||
    k == "secret"                                                                                                    // | || [B.1] SK_M1     ||
        || k == "password"                                                                                           // | || [B.1] SK_M2     ||
        || k == "passwd"                                                                                             // | || [B.1] SK_M3     ||
        || k.ends_with("_secret")                                                                                    // | || [B.1] SK_M4     ||
        || k.ends_with("_password")                                                                                  // | || [B.1] SK_M5     ||
        || k.contains("api_key")                                                                                     // | || [B.1] SK_M6     ||
        || k.contains("apikey")                                                                                      // | || [B.1] SK_M7     ||
        || k.contains("access_token")                                                                                // | || [B.1] SK_M8     ||
        || k.contains("auth_token")                                                                                  // | || [B.1] SK_M9     ||
        || k.contains("private_key")                                                                               // ==| || [B.1] SK_RET    ||
}                                                                                                                    // | || [B.1] FN_SKE    ||
/**
 * Returns `true` when decoded JSON string `val` matches a high-confidence hardcoded secret or
 * bearer-token prefix.
 *
 * # Arguments
 * - `val`: Decoded JSON string literal value.
 *
 * # Returns
 * `true` when `val` starts with or contains a known live token prefix (`ghp_`, `gho_`,
 * `github_pat_`, `AIza`, `AKIA`, `sk-`, `-----BEGIN PRIVATE KEY`, `-----BEGIN RSA PRIVATE KEY`,
 * or long `Bearer ` credentials), else `false`.
 *
 * # Panics & Invariants
 * Pure read-only substring check; never panics or allocates.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1003 | Tryte5 244/0xF4 Rollback]`: Flags live credential values inside JSON.
 */                                                                                                                  // | || [B.1] DOC_SV    ||
#[must_use]                                                                                                          // | || [B.1] MU_SV     ||
pub fn has_secret_value_pattern(val: &str) -> bool {                                                                 // | || [B.1] FN_SV     ||
    let t = val.trim();                                                                                              // | || [B.1] SV_TR     ||
    if t.is_empty() || (t.starts_with('<') && t.ends_with('>')) { return false; }                                    // | || [B.1] SV_PH     ||
    let has_prefix = t.starts_with("ghp_")                                                                           // | || [B.1] SV_P1     ||
        || t.starts_with("gho_")                                                                                     // | || [B.1] SV_P2     ||
        || t.starts_with("github_pat_")                                                                              // | || [B.1] SV_P3     ||
        || t.starts_with("AIza")                                                                                     // | || [B.1] SV_P4     ||
        || t.starts_with("AKIA")                                                                                     // | || [B.1] SV_P5     ||
        || (t.starts_with("sk-") && t.len() >= 16)                                                                   // | || [B.1] SV_P6     ||
        || (t.starts_with("Bearer ") && t.len() >= 24);                                                              // | || [B.1] SV_P7     ||
    has_prefix                                                                                                       // | || [B.1] SV_R0     ||
        || t.contains("-----BEGIN PRIVATE KEY")                                                                      // | || [B.1] SV_R1     ||
        || t.contains("-----BEGIN RSA PRIVATE KEY")                                                                // ==| || [B.1] SV_RET    ||
}                                                                                                                    // | || [B.1] FN_SVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Scan Outcome Structural Cleanliness Predicate | Z=0 PREDICATE ]-----------------------------+ || [B.2] PREDICATE ||
// || | DOC: WHAT - Exposes `JsonScanOutcome::is_clean` checking whether all structural findings are empty.             | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives `json::scan` and unit tests a concise O(1) cleanliness summary over all scan fields.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only method inspecting `parse_error`, root flags, comments, width, secrets & spine.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `JsonScanOutcome` Cleanliness Method ([STD]) ]----------------------------------------------------- | || [B.2.1] CLEAN   ||
// || | - - [ Group B.2.1.a: `JsonScanOutcome::is_clean` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl JsonScanOutcome {                                                                                               // | || [B.2] IMPL_O    ||
    /**
     * Returns `true` when strict RFC-8259 parsing, 5-Block spine, width, and secret checks pass.
     *
     * # Arguments
     * - `&self`: Reference to [`JsonScanOutcome`] produced by `json::scan`.
     *
     * # Returns
     * `true` when zero syntax, comment, spine, width, or secret findings exist.
     *
     * # Panics & Invariants
     * Pure read-only predicate with zero allocation; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-1001..1003]`: `false` signals at least one blocking JSON finding.
     */                                                                                                              // | || [B.2] DOC_CLN   ||
    #[must_use]                                                                                                      // | || [B.2] MU_CLN    ||
    pub fn is_clean(&self) -> bool {                                                                                 // | || [B.2] FN_CLN    ||
        self.parse_error.is_none()                                                                                   // | || [B.2] CLN_1     ||
            && self.root_is_object                                                                                   // | || [B.2] CLN_2     ||
            && self.comment_lines.is_empty()                                                                         // | || [B.2] CLN_3     ||
            && self.width_over_lines.is_empty()                                                                      // | || [B.2] CLN_4     ||
            && self.secret_findings.is_empty()                                                                       // | || [B.2] CLN_5     ||
            && self.missing_spine_keys.is_empty()                                                                    // | || [B.2] CLN_6     ||
            && !self.out_of_order_spine                                                                            // ==| || [B.2] CLN_RET   ||
    }                                                                                                                // | || [B.2] FN_CLNE   ||
}                                                                                                                    // | || [B.2] IMPL_OE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Exposes `eval_json_types_status` evaluating Rev 5 and readiness into `JsonLeafStatus`.              | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `FRAMEWORK_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_json_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`JsonLeafStatus`] for `json::types` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when secret classifiers and outcome helpers passed self-check.
 *
 * # Returns
 * - [`JsonLeafStatus::Halt`] (`-2`) if `FRAMEWORK_SEALED != 1` or `rev != 5`.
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
pub const fn eval_json_types_status(rev: u32, ready: bool) -> JsonLeafStatus {                                       // | || [B.3] FN_EV     ||
    if FRAMEWORK_SEALED != 1 || rev != JSON_TYPES_INTERFACE_REV { JsonLeafStatus::Halt }                             // | || [B.3] EV_H      ||
    else if !ready { JsonLeafStatus::Rollback }                                                                      // | || [B.3] EV_R      ||
    else { JsonLeafStatus::Proceed }                                                                               // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Distinguishes real leaked tokens from policy settings like `zero_secrets: true`.       : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Supplies `is_secret_json_key_name`, `has_secret_value_pattern`, and `is_clean`   : || [B.4] INTERMED  ||
// ||   :   cleanly for `json::scan`, `json::verify`, and `jsonc::scan`.                                                : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x01`) handing pure JSON security predicates  : || [B.4] ENGINE    ||
// ||   :   downward with zero report mutation (`no_leak=true`).                                                        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | JSON Types 4x4 Bench               | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 9 compile-time calipers locking Rung 6, Rev 5, DAR codes & 12B/16B PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `json_types_self_audit()` verifying secret classifiers & outcome cleanliness.| || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `json_types_triad_gate(rev)` + `DAR_MAP` escalation ledger (`1001..1004`).   | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving classifiers, DAR tags & `0x01` commit.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `json_types_proof_sheet()` (1x eval -> `0x01` baton).         | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `FRAMEWORK_SEALED == 1`, Rev 5, baton `0x01`, depth `64`, DAR `1001..1004` & PODs.            | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any ABI pin, spine length, or DAR subcode drifts.                  | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Nine zero-cost `const _: () = assert!(...)` assertions verified before runtime.                     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, DAR Code & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Nine Zero-Cost Compile-Time JSON Types Calipers ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(FRAMEWORK_SEALED == 1);                                                                      // ==| || [A.1] FW_PIN    ||
const _: () = assert!(JSON_TYPES_INTERFACE_REV == 5 && JSON_TYPES_BATON_BIT == 0x01);                              // ==| || [A.1] REV_PIN   ||
const _: () = assert!(JSON_MAX_NESTING_DEPTH == 64 && JSON_MAX_LINE_COLS == 100);                                  // ==| || [A.1] BND_PIN   ||
const _: () = assert!(JSON_FIVE_BLOCK_ROOT_KEYS.len() == 5 && !JSON_AUDITOR_ID.is_empty());                        // ==| || [A.1] SPN_PIN   ||
const _: () = assert!(DIAG_LANG_JSON_SYNTAX_OR_COMMENT.subcode == 1001);                                           // ==| || [A.1] D1001_PIN ||
const _: () = assert!(                                                                                               // | || [A.1] D1002_0   ||
    DIAG_LANG_JSON_BLOCK_SPINE.subcode == 1002                                                                       // | || [A.1] D1002_1   ||
        && DIAG_LANG_JSON_SECRET_OR_WIDTH.subcode == 1003                                                            // | || [A.1] D1003_1   ||
        && DIAG_LANG_JSON_SELF_AUDIT_HALT.subcode == 1004,                                                           // | || [A.1] D1004_1   ||
);                                                                                                                 // ==| || [A.1] D1004_E   ||
const _: () = assert!(core::mem::size_of::<JsonLeafStatus>() == 1);                                                // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<JsonTypesFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<JsonTypesProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies secret key/value classifiers and `JsonScanOutcome::is_clean` strictly in memory.           | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies JSON security helpers stay sound before `json::scan` inspects real manifests.             | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `json_types_self_audit()` returning static `E-LANG-1004` messages on drift.         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `json_types_self_audit` Probe ([MIN/REQ]) ]---------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `json_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `json::types` classifiers and predicates.
 *
 * # Arguments
 * None (validates compiled helper behavior strictly in memory).
 *
 * # Returns
 * `Ok(())` when secret key/value classifiers and `JsonScanOutcome::is_clean` hold.
 *
 * # Errors
 * Returns a static `[E-LANG-1004]` reason if any classifier or predicate drifts.
 *
 * # Panics & Invariants
 * Never panics and never touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt]`: Emitted on any leaf invariant drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn json_types_self_audit() -> Result<(), &'static str> {                                                         // | || [A.2] FN_SA     ||
    if !is_secret_json_key_name("api_key") || is_secret_json_key_name("zero_secrets") {                              // | || [A.2] SA_C1     ||
        return Err("[E-LANG-1004] json::types self-audit failed: key classifier drifted");                           // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    if !has_secret_value_pattern("ghp_1234567890abcdef") || has_secret_value_pattern("<token>") {                    // | || [A.2] SA_C2     ||
        return Err("[E-LANG-1004] json::types self-audit failed: value classifier drifted");                         // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    let ok = JsonScanOutcome { root_is_object: true, ..Default::default() };                                         // | || [A.2] SA_OK0    ||
    let bad = JsonScanOutcome {                                                                                      // | || [A.2] SA_BAD0   ||
        root_is_object: true, out_of_order_spine: true, ..Default::default()                                         // | || [A.2] SA_BAD1   ||
    };                                                                                                               // | || [A.2] SA_BADE   ||
    if !ok.is_clean() || bad.is_clean() {                                                                            // | || [A.2] SA_C3     ||
        return Err("[E-LANG-1004] json::types self-audit failed: is_clean predicate drifted");                       // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `json_types_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_LANG_JSON_*`.                        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x01`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `json_types_self_audit()` then `eval_json_types_status(rev, true)`.                           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `json_types_triad_gate` & O(1) DAR Fault Map ([STD]) ]--------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `json_types_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `json::types` Signal Triad gate for revision `rev`.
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
pub fn json_types_triad_gate(rev: u32) -> JsonLeafStatus {                                                           // | || [A.3] FN_TG     ||
    if json_types_self_audit().is_err() { return JsonLeafStatus::Halt; }                                             // | || [A.3] TG_SA     ||
    eval_json_types_status(rev, true)                                                                              // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies secret classifiers, fault states, DAR tags & 16B Proof Sheet `0x01` commit.                | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `json::types` foundation stays green under `cargo test --lib`.                     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `json::types` Unit Suite ([STD]) ]---------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying policy allowlist and clean outcome.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when policy keys and placeholders stay unflagged and clean outcomes return `true`.
     *
     * # Panics & Invariants
     * Panics via `assert!` if allowlist or cleanliness predicates regress.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` helper behavior without false `[E-LANG-1003]`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_json_types_sec1_always_pass_allowlist_and_clean_outcome() {                                              // | || [A.4] T1_FN     ||
        assert!(!is_secret_json_key_name("secrets_permitted"));                                                      // | || [A.4] T1_A1     ||
        assert!(!is_secret_json_key_name("requires_zero_secrets"));                                                  // | || [A.4] T1_A2     ||
        assert!(!has_secret_value_pattern("plain-public-config"));                                                   // | || [A.4] T1_A3     ||
        let clean = JsonScanOutcome { root_is_object: true, ..Default::default() };                                  // | || [A.4] T1_CL     ||
        assert!(clean.is_clean());                                                                                   // | || [A.4] T1_A4     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying secret flagging and fail-closed status.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when live secrets flag `true`, bad rev halts, and unready rolls back.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if security or fail-closed guards leak.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-LANG-1003]` secret screening and `[E-LANG-1004]` revision halt.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_json_types_sec2_never_fail_secrets_and_status() {                                                        // | || [A.4] T2_FN     ||
        assert!(is_secret_json_key_name("client_secret"));                                                           // | || [A.4] T2_A1     ||
        assert!(has_secret_value_pattern("sk-1234567890abcdef"));                                                    // | || [A.4] T2_A2     ||
        assert_eq!(eval_json_types_status(4, true), JsonLeafStatus::Halt);                                           // | || [A.4] T2_A3     ||
        assert_eq!(eval_json_types_status(5, false), JsonLeafStatus::Rollback);                                      // | || [A.4] T2_A4     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying DAR tags `E-LANG-1001..1004` & triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 4 `DIAG_LANG_JSON_*` tags and `json_types_self_audit()` hold cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on tag or self-audit drift.
     *
     * # Diagnostic & DAR Codes
     * Locks `E-LANG-1001..E-LANG-1004` formatting cleanly.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_json_types_sec3_invariants_dar_codes_and_self_audit() {                                                  // | || [A.4] T3_FN     ||
        assert_eq!(DIAG_LANG_JSON_SYNTAX_OR_COMMENT.format_tag(), "E-LANG-1001");                                    // | || [A.4] T3_A1     ||
        assert_eq!(DIAG_LANG_JSON_BLOCK_SPINE.format_tag(), "E-LANG-1002");                                          // | || [A.4] T3_A2     ||
        assert_eq!(DIAG_LANG_JSON_SECRET_OR_WIDTH.format_tag(), "E-LANG-1003");                                      // | || [A.4] T3_A3     ||
        assert_eq!(DIAG_LANG_JSON_SELF_AUDIT_HALT.format_tag(), "E-LANG-1004");                                      // | || [A.4] T3_A4     ||
        assert!(json_types_self_audit().is_ok());                                                                    // | || [A.4] T3_A5     ||
        assert_eq!(json_types_triad_gate(5), JsonLeafStatus::Proceed);                                               // | || [A.4] T3_A6     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `json_types_proof_sheet` packs `0x01` and `commit_json_types_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-LANG-1004 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_json_types_sec4_emergence_proof_sheet_and_commit() {                                                     // | || [A.4] T4_FN     ||
        let ps = json_types_proof_sheet();                                                                           // | || [A.4] T4_PS     ||
        let card = json_types_flight_card();                                                                         // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_json_types_ready());                                                                              // | || [A.4] T4_RD     ||
        assert_eq!(commit_json_types_baton(&card), Ok(JSON_TYPES_BATON_BIT));                                        // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `JsonTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `json/mod.rs` verify `json::types` in O(1) without cascading re-evaluations.                   | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `json_types_flight_card` and `is_json_types_ready`.                          | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `json_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `json::types` criteria once (`1x`) and synthesizes a 16-byte [`JsonTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`json_types_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`JsonTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 1004` (`[E-LANG-1004 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn json_types_proof_sheet() -> JsonTypesProofSheet {                                                             // | || [A.5] FN_PS     ||
    let s1: i8 = if FRAMEWORK_SEALED == 1 && JSON_TYPES_INTERFACE_REV == 5 { 1 } else { -2 };                        // | || [A.5] PS_S1     ||
    let s2: i8 = if json_types_self_audit().is_ok() { 1 } else { -2 };                                               // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_json_types_status(JSON_TYPES_INTERFACE_REV, true) as i8                                                 // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && JSON_TYPES_SEALED == 1 { s3 } else { -2 };                                 // | || [A.5] PS_S4     ||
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
        (JSON_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                             // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    JsonTypesProofSheet {                                                                                            // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves secret checks catch live keys while trusting clean `zero_secrets: true` flags.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 9 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSON types leaf (`0x01`) `rust_audit.lib` bench releasing       : || [A.6] ENGINE    ||
// ||   :   `0x01` strictly when classifiers and `DIAG_LANG_JSON_*` subcodes hold (`no_leak=true`).                     : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `json_types_flight_card` & `is_json_types_ready`.                          | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_json_types_rail` & `project_json_types_tryte5`.                   | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `JSON_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).              | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_json_types` & `commit_json_types_baton`.                       | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `JsonTypesFlightCard` via 1x `json_types_proof_sheet` & exposes leaf readiness.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `json_types_flight_card` & `is_json_types_ready` ([MIN/REQ]) ]------------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`JsonTypesFlightCard`] by evaluating [`json_types_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `json_types_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`JsonTypesFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 1`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x01`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 1004` (`[E-LANG-1004 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn json_types_flight_card() -> JsonTypesFlightCard {                                                             // | || [C.1] FN_FC     ||
    let ps = json_types_proof_sheet();                                                                               // | || [C.1] FC_PS     ||
    JsonTypesFlightCard {                                                                                            // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { JSON_TYPES_BATON_BIT } else { 0 },                                     // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 1,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `json::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `json_types_proof_sheet()` once).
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
pub fn is_json_types_ready() -> bool { json_types_proof_sheet().earned_baton != 0 }                                // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `JsonTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B JSON telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail labels.         | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_json_types_rail` & `project_json_types_tryte5` ] - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`JsonTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonTypesFlightCard`].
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
pub const fn project_json_types_rail(card: &JsonTypesFlightCard) -> &'static str {                                   // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`JsonTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonTypesFlightCard`].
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
pub const fn project_json_types_tryte5(card: &JsonTypesFlightCard) -> u8 {                                           // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `JSON_TYPES_SEALED = 1` consumed by `scan`, `verify` & `jsonc`. | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `json/` and `jsonc/`.                         | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `json::scan` `A.1`.                  | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `JSON_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `json::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify secret classifiers, spine keys, and
 * 12B/16B PODs; read by `json::scan`, `json::verify`, `json/mod.rs`, and `jsonc::types` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-1004 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const JSON_TYPES_SEALED: u32 = 1;                                                                              // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `JSON_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.         | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_json_types` pure predicate gating `commit_json_types_baton`.                            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_json_types` & `commit_json_types_baton` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x01`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 1`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_json_types_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-1004 | Tryte5 243/0xF3 Halt]` in [`commit_json_types_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_json_types(card: &JsonTypesFlightCard) -> bool {                                             // | || [C.4] FN_CAN    ||
    JSON_TYPES_SEALED == 1 && card.baton_mask == JSON_TYPES_BATON_BIT && card.dar_code == 0                          // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 1 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_json_types`] before releasing `JSON_TYPES_BATON_BIT`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonTypesFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(JSON_TYPES_BATON_BIT)` (`0x01`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-1004")` whenever [`can_commit_json_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-1004 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_JSON_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_json_types_baton(card: &JsonTypesFlightCard) -> Result<u32, &'static str> {                      // | || [C.4] FN_CMT    ||
    if can_commit_json_types(card) { Ok(JSON_TYPES_BATON_BIT) } else { Err("E-LANG-1004") }                        // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes JSON spine labels & secret guards cleanly before any file parsing begins.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `JsonParsedRoot`, `JsonScanOutcome`, DAR codes & `0x01` baton seal.      : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSON types (`0x01`) leaf closing with 12B/16B PODs & seal.      : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Spine keys, secret classifiers & DAR codes clear `0x01` baton cleanly.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory JSON posture resting calmly at `0:AWAIT`.                         : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Classifier or outcome mismatch isolated before parsing runs.               : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Rung-6 interlock or self-audit trip stops fail-closed (`E-LANG-1004`).     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Numbers 32:32 (open:WEB) [C19.134[00+++]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "We will pass over armed before Yahweh into the land of Canaan, and the possession of our inheritance       : || [C.5] 3RD_TXT   ||
// ||   :    [shall remain] with us beyond the Jordan."                                                                 : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
