// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B JSONC Auditor Types Leaf        | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/jsonc/types.rs                            | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.jsonc.types                   | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.jsonc                                  | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0400`) - JSONC Open-Border Auditor Types, Comment Models & DAR Codes (`0x01`)| || [M.2] LAYER     ||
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
// || | @role          Define JSONC Auditor Identity, Open-Border Comment Rules, Scan PODs & `DIAG_LANG_JSONC_*` Codes  | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B JSONC Types Leaf)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across `devcontainer.json`, VS Code & `.jsonc`      | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=100-Col Open-Border | MAX=All JSONC Tooling Configs    | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: jsonc/mod.rs | below: Rungs 1..6 (`0x007F`) | out: jsonc/scan.rs, jsonc/verify.rs        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Models Open-Border `// ===` JSONC rules mitigating strict parser comment-wall conflicts.      | || [M.6] INVAR 2   ||
// || |                3. Pins `JSONC_AUDITOR_ID`, `JsoncScanOutcome`, and `DIAG_LANG_JSONC_1101..1104` cleanly.        | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Revelation 22:18                                                                               : || [Z:-1] KJV (0)  ||
// ||   :   "For I testify unto every man that heareth the words of the prophecy of this book, If any man shall add     : || [Z:-1] KJV_TXT  ||
// ||   :    unto these things, God shall add unto him the plagues that are written in this book:"                      : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 2 Kings 14:18                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "Now the rest of the acts of Amaziah, aren't they written in the book of the chronicles of the kings of     : || [Z:-1] WEB_TXT  ||
// ||   :    Judah?"                                                                                                    : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C127.237[+++0-]] (Revelation 22:18) | [C40.194[+0-0+]] (2 Kings 14:18) dual-witness anchor    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Open-border JSONC models keep editorial comments safe without breaking strict JSON parsers     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:aea4a426be822b183763de91:3a1405b05fab7a1a83a1a93a45d961cb3fc1c34b26c83956      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names the safe open-border layout for `.jsonc` tool configs (like devcontainers) so  : || [M.8] HUMAN     ||
// ||   :     helpful `//` comments explain settings without tripping strict JSONC parsers on side walls.               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `JSONC_AUDITOR_ID`, `JsoncCommentStats`, and `JsoncScanOutcome`    : || [M.8] INTERMED  ||
// ||   :     shared cleanly between `jsonc::scan` and `jsonc::verify`.                                                 : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B JSONC types leaf (`0x01`) binding `DIAG_LANG_JSONC_*`         : || [M.8] ENGINE    ||
// ||   :     (`1101..1104`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, JSONC open-border taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2. : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | JSONC Types & PODs                | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `jsonc::types`.            | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : Rung 6 `FRAMEWORK_SEALED`, `json::types` & `DIAG_LANG_JSONC_1101..1104`.   | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : Rev 5, baton `0x01`, ceiling `100` & `JSONC_AUDITOR_ID`.                   | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     Ontology & PODs  : `JsoncLeafStatus`, `JsoncScanOutcome` & 12B/16B C-ABI PODs.                | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining inside-root `//` JSONC open-border law.    | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::jsonc::types`.                   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming scope, DAR codes (`1101..1104`), and inside-root `//` bounds.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `jsonc::types` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Inside-root open-border JSONC auditor types, comment-safety predicates, and C-ABI PODs
 * (`traditional::jsonc::types`, leaf baton `0x01`).
 *
 * # Purpose
 * Defines [`JsoncLeafStatus`], [`JsoncScanOutcome`], and fixed 12-byte/16-byte Flight Card and
 * Proof Sheet PODs governing 100-col inside-root single-line comment JSONC files (`devcontainer`,
 * VS Code settings, `tsconfig`) without synthetic `"block_*"` key injection.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1101 | Tryte5 244/0xF4 Rollback]`: Pre-root/post-root trivia or block comments.
 * - `[E-LANG-1102 | Tryte5 244/0xF4 Rollback]`: Comment-stripped RFC-8259 JSON parse failure.
 * - `[E-LANG-1103 | Tryte5 244/0xF4 Rollback]`: Right wall, synthetic block key, width, secret.
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit or Commit Law failure.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports Rung-6 `FRAMEWORK_SEALED`, `json::types::JsonParseError` & `DIAG_LANG_JSONC_*`.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG (`json` `0x0200` -> `jsonc` `0x0400`) with zero external crates.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only; zero glob imports and zero circular dependencies.                      | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Rung 1..6, `json::types` & `DIAG_LANG_JSONC_*` Imports ] - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
pub use super::super::json::types::{JSON_TYPES_SEALED, JsonParseError};                                              // | || [O.2] USE_JS    ||
use crate::auditors::framework::FRAMEWORK_SEALED;                                                                    // | || [O.2] USE_FW    ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_LANG_JSONC_ROOT_OR_BLOCK_CMT, DIAG_LANG_JSONC_SELF_AUDIT_HALT,                                              // | || [O.2] USE_ER1   ||
    DIAG_LANG_JSONC_STRIPPED_SYNTAX, DIAG_LANG_JSONC_WALL_OR_KEY_LEAK,                                               // | || [O.2] USE_ER2   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Width Ceiling Pins | Z=0 CONSTANTS ]----------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, baton `0x01`, `100`-col ceiling, and canonical `JSONC_AUDITOR_ID`.                     | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds inside-root JSONC width and identity invariants on immutable constants.                     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton, Width Ceiling & Identity Constants ([MIN/REQ]) ]---------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, `0x01`, Ceiling `100` & Module/Auditor IDs ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::jsonc::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_jsonc_types_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const JSONC_TYPES_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule earned baton bit owned by `jsonc::types` (`0x01`, Bit 0).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` OR'd with `scan` (`0x02`) and `verify` (`0x04`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Refused when self-audit fails.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const JSONC_TYPES_BATON_BIT: u32 = 0x01;                                                                       // ==| || [PIN] BATON=01  ||
/**
 * Canonical dot-separated module identity for `traditional::jsonc::types`.
 *
 * # Value & Invariants
 * Non-empty static string matching Block 1 `@id`.
 *
 * # Diagnostic & DAR Codes
 * Checked non-empty at compile time in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const JSONC_TYPES_MODULE_ID: &str =                                                                              // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.jsonc.types";                              // ==| || [PIN] MOD_ID    ||
/**
 * Canonical Track 7 auditor identity string for the open-border JSONC auditor capsule.
 *
 * # Value & Invariants
 * Published to `traditional::TRADITIONAL_AUDITORS` and Track 7 CLI registry consumers.
 *
 * # Diagnostic & DAR Codes
 * Checked non-empty at compile time in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const JSONC_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.jsonc";                           // ==| || [PIN] AUD_ID    ||
/**
 * Canonical line-width ceiling for 100-col inside-root JSONC open-border files (`100` cols).
 *
 * # Value & Invariants
 * Matches `validator/templates/jsonc/{config,tooling}_wireframe.jsonc` (`<= 100` cols, exempting
 * single-line `@scripture_seal OMNI-SEAL-V2:` witness lines up to 120 cols).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1103 | Tryte5 244/0xF4 Rollback]`: Non-exempt lines > 100 cols fail validation.
 */                                                                                                                  // | || [O.3] DOC_COL   ||
pub const JSONC_MAX_LINE_COLS: usize = 100;                                                                        // ==| || [PIN] COLS=100  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Ontology Enum, Scan Outcome & Fixed 12B/16B C-ABI PODs | Z=0 DATA ]------------------------------------+ || [O.4] DATA      ||
// || | DOC: WHAT - Declares `JsoncLeafStatus`, `JsoncScanOutcome`, 12B Flight Card & 16B Proof Sheet PODs.             | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `jsonc::scan` pure data observation completely decoupled from `CheckReport` emission.         | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` status enum, owned scan struct, and exact 12B/16B `#[repr(C)]` PODs.                  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Status Enum, Scan Outcome & 12B/16B C-ABI PODs ([STD]) ]------------------------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: `JsoncLeafStatus`, `JsoncScanOutcome`, Flight Card & Proof Sheet ] - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 verdict enum for Wing-7B `traditional::jsonc` leaves (`#[repr(i8)]`).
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
 * Maps directly onto `Tryte5Trunk` (`243..=246`) and `[E-LANG-1104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum JsoncLeafStatus {                                                                                           // | || [O.4] ST_DEF    ||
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
 * Complete read-only observation record produced by `jsonc::scan::scan_jsonc_source`.
 *
 * # Fields
 * - `line1_is_root_open`: `true` when Line 1 trimmed equals `"{"`.
 * - `last_line_is_root_close`: `true` when the final non-empty trimmed line equals `"}"`.
 * - `block_comment_lines`: 1-based line numbers containing unquoted block-comment delimiters.
 * - `wall_lines`: 1-based line numbers carrying forbidden double-pipe right walls in comments.
 * - `synthetic_block_keys`: `(line_no, key)` root keys colliding with `"block_*"` injection.
 * - `width_over_lines`: `(line_no, col_len)` non-exempt lines exceeding `max_cols`.
 * - `secret_findings`: `(line_no, detail)` pairs flagging suspected secret leaks.
 * - `parse_error`: Strict RFC-8259 error returned on the comment-stripped JSON text.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1101]`: `!line1_is_root_open`, `!last_line_is_root_close`, `block_comment_lines`.
 * - `[E-LANG-1102]`: `parse_error` after string-safe line-comment stripping.
 * - `[E-LANG-1103]`: `wall_lines`, `synthetic_block_keys`, `width_over_lines`, `secret_findings`.
 */                                                                                                                  // | || [O.4] DOC_SCO   ||
#[derive(Clone, Debug, Default, PartialEq, Eq)]                                                                      // | || [O.4] SCO_DRV   ||
pub struct JsoncScanOutcome {                                                                                        // | || [O.4] SCO_DEF   ||
    /**
     * `true` when Line 1 opens the root `{` brace with zero pre-root comment trivia.
     */                                                                                                              // | || [O.4] SCO_F1    ||
    pub line1_is_root_open: bool,                                                                                    // | || [O.4] SCO_L1    ||
    /**
     * `true` when the final non-empty line closes `}` with zero post-root comment trivia.
     */                                                                                                              // | || [O.4] SCO_F2    ||
    pub last_line_is_root_close: bool,                                                                               // | || [O.4] SCO_LL    ||
    /**
     * 1-based line numbers where unquoted block-comment delimiters appeared.
     */                                                                                                              // | || [O.4] SCO_F3    ||
    pub block_comment_lines: Vec<usize>,                                                                             // | || [O.4] SCO_BC    ||
    /**
     * 1-based line numbers where forbidden closed right-wall markers appeared in comments.
     */                                                                                                              // | || [O.4] SCO_F4    ||
    pub wall_lines: Vec<usize>,                                                                                      // | || [O.4] SCO_WL    ||
    /**
     * `(1-based line_no, key_name)` list of forbidden synthetic `"block_*"` keys injected.
     */                                                                                                              // | || [O.4] SCO_F5    ||
    pub synthetic_block_keys: Vec<(usize, String)>,                                                                  // | || [O.4] SCO_SB    ||
    /**
     * `(1-based line_no, char_len)` pairs exceeding `max_cols` outside V2 seal exemption.
     */                                                                                                              // | || [O.4] SCO_F6    ||
    pub width_over_lines: Vec<(usize, usize)>,                                                                       // | || [O.4] SCO_WO    ||
    /**
     * `(1-based line_no, detail)` pairs flagging suspected secret keys or token literals.
     */                                                                                                              // | || [O.4] SCO_F7    ||
    pub secret_findings: Vec<(usize, String)>,                                                                       // | || [O.4] SCO_SC    ||
    /**
     * Strict RFC-8259 syntax error emitted after stripping single-line comments cleanly.
     */                                                                                                              // | || [O.4] SCO_F8    ||
    pub parse_error: Option<JsonParseError>,                                                                         // | || [O.4] SCO_PE    ||
}                                                                                                                    // | || [O.4] SCO_END   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `jsonc::types` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x01` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `1104` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`1`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct JsoncTypesFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x01` when ready, else `0x00`).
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
     * Leaf ordinal inside the JSONC capsule (`1` for `types`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `jsonc::types` Block 4.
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
pub struct JsoncTypesProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Keeps editor and container JSONC settings cleanly framed without breaking tools.       : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `JsoncScanOutcome` and `DIAG_LANG_JSONC_1101..1104` cleanly for      : || [O.5] INTERMED  ||
// ||   :   `jsonc::scan` and `jsonc::verify` while reusing `json::types::JsonParseError`.                              : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSONC types leaf (`0x01`) downward over Rung 6 and `json`       : || [O.5] ENGINE    ||
// ||   :   (`0x0200`), locking 12B/16B `#[repr(C)]` PODs inside Static Hemisphere X ahead of Block 3.                  : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | JSONC Key/Seal Helpers & Status Gate      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Key/Seal Helpers | [B.2] Outcome Pred | [B.3] Status Gate | [B.4] Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Key & Seal Helpers : `is_synthetic_block_key` & `is_jsonc_v2_seal_exempt_line`.    | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [STD]     Outcome Predicate  : `JsoncScanOutcome::is_clean` structural summary check.        | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [MIN/REQ] Leaf Status Gate   : `eval_jsonc_types_status` pure T4 selector (`+1/0/-1/-2`).    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational JSONC types boundary + `@body_contract`.          | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Synthetic Key Guard & V2 Seal Line Exemption | Z=0 HELPERS ]----------------------------------+ || [B.1] HELPERS   ||
// || | DOC: WHAT - Detects synthetic `"block_*"` key injection and grants V2 seal width exemption (`<= 120` cols).     | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps JSONC active keys 100% `$schema`-compliant while honoring 111-col `OMNI-SEAL-V2` lines.       | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-allocation prefix/substring checks consumed directly by `jsonc::scan`.                         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `is_synthetic_block_key` & `is_jsonc_v2_seal_exempt_line` ([MIN/REQ]) ]---------------------------- | || [B.1.1] HELPERS ||
// || | - - [ Group B.1.1.a: Synthetic Block Key & V2 Seal Exemption Predicates ] - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `key` is a forbidden synthetic `"block_*"` key injected into JSONC.
 *
 * # Arguments
 * - `key`: Decoded top-level JSONC object key name.
 *
 * # Returns
 * `true` if `key` starts with `"block_"` (e.g., `"block_1_metadata"`), violating the JSONC
 * `$schema` `additionalProperties: false` mitigation law.
 *
 * # Panics & Invariants
 * Pure zero-allocation prefix check; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1103 | Tryte5 244/0xF4 Rollback]`: Rejects synthetic `"block_*"` key injection.
 */                                                                                                                  // | || [B.1] DOC_SBK   ||
#[must_use]                                                                                                          // | || [B.1] MU_SBK    ||
pub fn is_synthetic_block_key(key: &str) -> bool {                                                                   // | || [B.1] FN_SBK    ||
    key.starts_with("block_")                                                                                      // ==| || [B.1] SBK_RET   ||
}                                                                                                                    // | || [B.1] FN_SBKE   ||
/**
 * Returns `true` when `line` is an exempt single-line `@scripture_seal OMNI-SEAL-V2:` comment
 * (`<= 120` columns).
 *
 * # Arguments
 * - `line`: Single visible line from an open-border `.jsonc` file.
 *
 * # Returns
 * `true` when trimmed `line` starts with `"//"`, contains `"@scripture_seal"` and
 * `"OMNI-SEAL-V2:"`, and has length `<= 120` characters.
 *
 * # Panics & Invariants
 * Pure zero-allocation predicate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1103 | Tryte5 244/0xF4 Rollback]`: Exempts 111-col V2 seal lines from 100-col cap.
 */                                                                                                                  // | || [B.1] DOC_V2E   ||
#[must_use]                                                                                                          // | || [B.1] MU_V2E    ||
pub fn is_jsonc_v2_seal_exempt_line(line: &str) -> bool {                                                            // | || [B.1] FN_V2E    ||
    let t = line.trim_start();                                                                                       // | || [B.1] V2E_TR    ||
    t.starts_with("//")                                                                                              // | || [B.1] V2E_1     ||
        && t.contains("@scripture_seal")                                                                             // | || [B.1] V2E_2     ||
        && t.contains("OMNI-SEAL-V2:")                                                                               // | || [B.1] V2E_3     ||
        && line.chars().count() <= 120                                                                             // ==| || [B.1] V2E_RET   ||
}                                                                                                                    // | || [B.1] FN_V2EE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Scan Outcome Structural Cleanliness Predicate | Z=0 PREDICATE ]-----------------------------+ || [B.2] PREDICATE ||
// || | DOC: WHAT - Exposes `JsoncScanOutcome::is_clean` checking whether all structural findings are empty.            | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives `jsonc::scan` and unit tests a concise O(1) cleanliness summary over all scan fields.         | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Pure read-only method inspecting root braces, block comments, walls, keys, width, secrets & parse.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `JsoncScanOutcome` Cleanliness Method ([STD]) ]---------------------------------------------------- | || [B.2.1] CLEAN   ||
// || | - - [ Group B.2.1.a: `JsoncScanOutcome::is_clean` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
impl JsoncScanOutcome {                                                                                              // | || [B.2] IMPL_O    ||
    /**
     * Returns `true` when root framing, stripped JSON parse, wall, key, width & secret checks pass.
     *
     * # Arguments
     * - `&self`: Reference to [`JsoncScanOutcome`] produced by `jsonc::scan`.
     *
     * # Returns
     * `true` when zero blocking JSONC findings exist.
     *
     * # Panics & Invariants
     * Pure read-only predicate with zero allocation; never panics.
     *
     * # Diagnostic & DAR Codes
     * - `[E-LANG-1101..1103]`: `false` signals at least one blocking JSONC finding.
     */                                                                                                              // | || [B.2] DOC_CLN   ||
    #[must_use]                                                                                                      // | || [B.2] MU_CLN    ||
    pub fn is_clean(&self) -> bool {                                                                                 // | || [B.2] FN_CLN    ||
        self.line1_is_root_open                                                                                      // | || [B.2] CLN_1     ||
            && self.last_line_is_root_close                                                                          // | || [B.2] CLN_2     ||
            && self.block_comment_lines.is_empty()                                                                   // | || [B.2] CLN_3     ||
            && self.wall_lines.is_empty()                                                                            // | || [B.2] CLN_4     ||
            && self.synthetic_block_keys.is_empty()                                                                  // | || [B.2] CLN_5     ||
            && self.width_over_lines.is_empty()                                                                      // | || [B.2] CLN_6     ||
            && self.secret_findings.is_empty()                                                                       // | || [B.2] CLN_7     ||
            && self.parse_error.is_none()                                                                          // ==| || [B.2] CLN_RET   ||
    }                                                                                                                // | || [B.2] FN_CLNE   ||
}                                                                                                                    // | || [B.2] IMPL_OE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Exposes `eval_jsonc_types_status` evaluating Rev 5 and readiness into `JsoncLeafStatus`.            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `FRAMEWORK_SEALED == 1`, `JSON_TYPES_SEALED == 1`, `rev == 5`, and `ready`.                  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_jsonc_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`JsoncLeafStatus`] for `jsonc::types` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when synthetic-key and V2-seal helpers passed self-check.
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
pub const fn eval_jsonc_types_status(rev: u32, ready: bool) -> JsoncLeafStatus {                                     // | || [B.3] FN_EV     ||
    if FRAMEWORK_SEALED != 1 || JSON_TYPES_SEALED != 1 || rev != JSONC_TYPES_INTERFACE_REV {                         // | || [B.3] EV_H0     ||
        JsoncLeafStatus::Halt                                                                                        // | || [B.3] EV_H1     ||
    } else if !ready { JsoncLeafStatus::Rollback }                                                                   // | || [B.3] EV_R      ||
    else { JsoncLeafStatus::Proceed }                                                                              // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps JSONC settings safe for strict editors while allowing sealed 111-col witnesses.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Supplies `is_synthetic_block_key`, `is_jsonc_v2_seal_exempt_line`, and           : || [B.4] INTERMED  ||
// ||   :   `JsoncScanOutcome::is_clean` cleanly for `jsonc::scan` and `jsonc::verify`.                                 : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x01`) interlocking downward on Rung 6 and    : || [B.4] ENGINE    ||
// ||   :   `json::types` (`no_leak=true`).                                                                             : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | JSONC Types 4x4 Bench              | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 9 compile-time calipers locking Rung 6, `json::types`, DAR & 12B/16B PODs.   | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `jsonc_types_self_audit()` verifying synthetic keys & V2 seal exemption.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `jsonc_types_triad_gate(rev)` + `DAR_MAP` escalation ledger (`1101..1104`).  | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving helpers, DAR tags & `0x01` commit.       | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `jsonc_types_proof_sheet()` (1x eval -> `0x01` baton).        | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `FRAMEWORK_SEALED`, `JSON_TYPES_SEALED`, Rev 5, baton `0x01`, DAR `1101..1104` & PODs.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any downward seal, ceiling, or DAR subcode drifts.                 | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Nine zero-cost `const _: () = assert!(...)` assertions verified before runtime.                     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, DAR Code & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Nine Zero-Cost Compile-Time JSONC Types Calipers ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(FRAMEWORK_SEALED == 1 && JSON_TYPES_SEALED == 1);                                            // ==| || [A.1] FW_PIN    ||
const _: () = assert!(JSONC_TYPES_INTERFACE_REV == 5 && JSONC_TYPES_BATON_BIT == 0x01);                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(JSONC_MAX_LINE_COLS == 100);                                                                 // ==| || [A.1] COL_PIN   ||
const _: () = assert!(!JSONC_TYPES_MODULE_ID.is_empty() && !JSONC_AUDITOR_ID.is_empty());                          // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_JSONC_ROOT_OR_BLOCK_CMT.subcode == 1101);                                          // ==| || [A.1] D1101_PIN ||
const _: () = assert!(                                                                                               // | || [A.1] D1102_0   ||
    DIAG_LANG_JSONC_STRIPPED_SYNTAX.subcode == 1102                                                                  // | || [A.1] D1102_1   ||
        && DIAG_LANG_JSONC_WALL_OR_KEY_LEAK.subcode == 1103                                                          // | || [A.1] D1103_1   ||
        && DIAG_LANG_JSONC_SELF_AUDIT_HALT.subcode == 1104,                                                          // | || [A.1] D1104_1   ||
);                                                                                                                 // ==| || [A.1] D1104_E   ||
const _: () = assert!(core::mem::size_of::<JsoncLeafStatus>() == 1);                                               // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<JsoncTypesFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<JsoncTypesProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `is_synthetic_block_key`, `is_jsonc_v2_seal_exempt_line` & `JsoncScanOutcome::is_clean`.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies JSONC taxonomy helpers stay sound before `jsonc::scan` inspects real config files.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `jsonc_types_self_audit()` returning static `E-LANG-1104` messages on drift.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `jsonc_types_self_audit` Probe ([MIN/REQ]) ]--------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `jsonc_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `jsonc::types` predicates and outcome checks.
 *
 * # Arguments
 * None (validates compiled helper behavior strictly in memory).
 *
 * # Returns
 * `Ok(())` when synthetic-key detection, V2 seal exemption, and `is_clean` hold.
 *
 * # Errors
 * Returns a static `[E-LANG-1104]` reason if any helper or predicate drifts.
 *
 * # Panics & Invariants
 * Never panics and never touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1104 | Tryte5 243/0xF3 Halt]`: Emitted on any leaf invariant drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn jsonc_types_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] FN_SA     ||
    if !is_synthetic_block_key("block_1_metadata") || is_synthetic_block_key("$schema") {                            // | || [A.2] SA_C1     ||
        return Err("[E-LANG-1104] jsonc::types self-audit failed: synthetic key guard drifted");                     // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    let seal = "  // @scripture_seal OMNI-SEAL-V2:O:000000000000000000000000:0000000000000000";                      // | || [A.2] SA_SL     ||
    if !is_jsonc_v2_seal_exempt_line(seal) || is_jsonc_v2_seal_exempt_line("  // plain comment") {                   // | || [A.2] SA_C2     ||
        return Err("[E-LANG-1104] jsonc::types self-audit failed: V2 seal exemption drifted");                       // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    let ok = JsoncScanOutcome {                                                                                      // | || [A.2] SA_OK0    ||
        line1_is_root_open: true, last_line_is_root_close: true, ..Default::default()                                // | || [A.2] SA_OK1    ||
    };                                                                                                               // | || [A.2] SA_OKE    ||
    if !ok.is_clean() || JsoncScanOutcome::default().is_clean() {                                                    // | || [A.2] SA_C3     ||
        return Err("[E-LANG-1104] jsonc::types self-audit failed: is_clean predicate drifted");                      // | || [A.2] SA_E3     ||
    }                                                                                                                // | || [A.2] SA_C3E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `jsonc_types_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_LANG_JSONC_*`.                      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x01`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `jsonc_types_self_audit()` then `eval_jsonc_types_status(rev, true)`.                         | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `jsonc_types_triad_gate` & O(1) DAR Fault Map ([STD]) ]-------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `jsonc_types_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `jsonc::types` Signal Triad gate for revision `rev`.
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
pub fn jsonc_types_triad_gate(rev: u32) -> JsoncLeafStatus {                                                         // | || [A.3] FN_TG     ||
    if jsonc_types_self_audit().is_err() { return JsoncLeafStatus::Halt; }                                           // | || [A.3] TG_SA     ||
    eval_jsonc_types_status(rev, true)                                                                             // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies synthetic-key guard, V2 seal exemption, DAR tags & 16B Proof Sheet `0x01` commit.          | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `jsonc::types` foundation stays green under `cargo test --lib`.                    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `jsonc::types` Unit Suite ([STD]) ]--------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying standard JSONC keys and clean outcomes.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when standard keys stay allowed and clean outcomes return `true`.
     *
     * # Panics & Invariants
     * Panics via `assert!` on helper regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` helper behavior without false `[E-LANG-1103]`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_jsonc_types_sec1_always_pass_keys_and_clean_outcome() {                                                  // | || [A.4] T1_FN     ||
        assert!(!is_synthetic_block_key("customizations"));                                                          // | || [A.4] T1_A1     ||
        assert!(!is_synthetic_block_key("files.eol"));                                                               // | || [A.4] T1_A2     ||
        let clean = JsoncScanOutcome {                                                                               // | || [A.4] T1_CL0    ||
            line1_is_root_open: true, last_line_is_root_close: true, ..Default::default()                            // | || [A.4] T1_CL1    ||
        };                                                                                                           // | || [A.4] T1_CLE    ||
        assert!(clean.is_clean());                                                                                   // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying synthetic key rejection and status guards.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `"block_*"` keys flag `true`, bad rev halts, and unready rolls back.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if fail-closed guards leak.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-LANG-1103]` key screening and `[E-LANG-1104]` revision halt.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_jsonc_types_sec2_never_fail_synthetic_keys_and_status() {                                                // | || [A.4] T2_FN     ||
        assert!(is_synthetic_block_key("block_3_body"));                                                             // | || [A.4] T2_A1     ||
        assert_eq!(eval_jsonc_types_status(4, true), JsoncLeafStatus::Halt);                                         // | || [A.4] T2_A2     ||
        assert_eq!(eval_jsonc_types_status(5, false), JsoncLeafStatus::Rollback);                                    // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying DAR tags `E-LANG-1101..1104` & triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when all 4 `DIAG_LANG_JSONC_*` tags and `jsonc_types_self_audit()` hold cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on tag or self-audit drift.
     *
     * # Diagnostic & DAR Codes
     * Locks `E-LANG-1101..E-LANG-1104` formatting cleanly.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_jsonc_types_sec3_invariants_dar_codes_and_self_audit() {                                                 // | || [A.4] T3_FN     ||
        assert_eq!(DIAG_LANG_JSONC_ROOT_OR_BLOCK_CMT.format_tag(), "E-LANG-1101");                                   // | || [A.4] T3_A1     ||
        assert_eq!(DIAG_LANG_JSONC_STRIPPED_SYNTAX.format_tag(), "E-LANG-1102");                                     // | || [A.4] T3_A2     ||
        assert_eq!(DIAG_LANG_JSONC_WALL_OR_KEY_LEAK.format_tag(), "E-LANG-1103");                                    // | || [A.4] T3_A3     ||
        assert_eq!(DIAG_LANG_JSONC_SELF_AUDIT_HALT.format_tag(), "E-LANG-1104");                                     // | || [A.4] T3_A4     ||
        assert!(jsonc_types_self_audit().is_ok());                                                                   // | || [A.4] T3_A5     ||
        assert_eq!(jsonc_types_triad_gate(5), JsoncLeafStatus::Proceed);                                             // | || [A.4] T3_A6     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `jsonc_types_proof_sheet` packs `0x01` and `commit_jsonc_types_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-LANG-1104 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_jsonc_types_sec4_emergence_proof_sheet_and_commit() {                                                    // | || [A.4] T4_FN     ||
        let ps = jsonc_types_proof_sheet();                                                                          // | || [A.4] T4_PS     ||
        let card = jsonc_types_flight_card();                                                                        // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_jsonc_types_ready());                                                                             // | || [A.4] T4_RD     ||
        assert_eq!(commit_jsonc_types_baton(&card), Ok(JSONC_TYPES_BATON_BIT));                                      // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `JsoncTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `jsonc/mod.rs` verify `jsonc::types` in O(1) without cascading re-evaluations.                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `jsonc_types_flight_card` and `is_jsonc_types_ready`.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `jsonc_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `jsonc::types` criteria once (`1x`) and synthesizes a 16-byte
 * [`JsoncTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`jsonc_types_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`JsoncTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 1104` (`[E-LANG-1104 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn jsonc_types_proof_sheet() -> JsoncTypesProofSheet {                                                           // | || [A.5] FN_PS     ||
    let s1: i8 = if FRAMEWORK_SEALED == 1 && JSON_TYPES_SEALED == 1                                                  // | || [A.5] PS_S1A    ||
        && JSONC_TYPES_INTERFACE_REV == 5                                                                            // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if jsonc_types_self_audit().is_ok() { 1 } else { -2 };                                              // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_jsonc_types_status(JSONC_TYPES_INTERFACE_REV, true) as i8                                               // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && JSONC_TYPES_SEALED == 1 { s3 } else { -2 };                                // | || [A.5] PS_S4     ||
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
        (JSONC_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                            // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    JsoncTypesProofSheet {                                                                                           // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves synthetic key guards and V2 seal width exemptions stay accurate.                : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 9 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSONC types leaf (`0x01`) `rust_audit.lib` bench releasing      : || [A.6] ENGINE    ||
// ||   :   `0x01` strictly when helpers and `DIAG_LANG_JSONC_*` subcodes hold (`no_leak=true`).                        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `jsonc_types_flight_card` & `is_jsonc_types_ready`.                        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_jsonc_types_rail` & `project_jsonc_types_tryte5`.                 | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `JSONC_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).             | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_jsonc_types` & `commit_jsonc_types_baton`.                     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `JsoncTypesFlightCard` via 1x `jsonc_types_proof_sheet` & exposes leaf readiness.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `jsonc_types_flight_card` & `is_jsonc_types_ready` ([MIN/REQ]) ]----------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`JsoncTypesFlightCard`] by evaluating [`jsonc_types_proof_sheet`]
 * once.
 *
 * # Arguments
 * None (evaluates Block 4 `jsonc_types_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`JsoncTypesFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 1`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x01`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 1104` (`[E-LANG-1104 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn jsonc_types_flight_card() -> JsoncTypesFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = jsonc_types_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    JsoncTypesFlightCard {                                                                                           // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { JSONC_TYPES_BATON_BIT } else { 0 },                                    // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 1,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `jsonc::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `jsonc_types_proof_sheet()` once).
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
pub fn is_jsonc_types_ready() -> bool { jsonc_types_proof_sheet().earned_baton != 0 }                              // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `JsoncTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B JSONC telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rail labels.        | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_jsonc_types_rail` & `project_jsonc_types_tryte5` ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`JsoncTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsoncTypesFlightCard`].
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
pub const fn project_jsonc_types_rail(card: &JsoncTypesFlightCard) -> &'static str {                                 // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`JsoncTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsoncTypesFlightCard`].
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
pub const fn project_jsonc_types_tryte5(card: &JsoncTypesFlightCard) -> u8 {                                         // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `JSONC_TYPES_SEALED = 1` consumed by `scan`, `verify` & hub.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `jsonc/` without recursive runtime audits.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `jsonc::scan` `A.1`.                 | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `JSONC_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `jsonc::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify synthetic-key and V2-seal predicates plus
 * 12B/16B PODs; read by `jsonc::scan`, `jsonc::verify`, and `jsonc/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-1104 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const JSONC_TYPES_SEALED: u32 = 1;                                                                             // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `JSONC_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_jsonc_types` pure predicate gating `commit_jsonc_types_baton`.                          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_jsonc_types` & `commit_jsonc_types_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsoncTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x01`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 1`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_jsonc_types_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-1104 | Tryte5 243/0xF3 Halt]` in [`commit_jsonc_types_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_jsonc_types(card: &JsoncTypesFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    JSONC_TYPES_SEALED == 1 && card.baton_mask == JSONC_TYPES_BATON_BIT && card.dar_code == 0                        // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 1 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_jsonc_types`] before releasing `JSONC_TYPES_BATON_BIT`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsoncTypesFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(JSONC_TYPES_BATON_BIT)` (`0x01`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-1104")` whenever [`can_commit_jsonc_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-1104 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_JSONC_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_jsonc_types_baton(card: &JsoncTypesFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if can_commit_jsonc_types(card) { Ok(JSONC_TYPES_BATON_BIT) } else { Err("E-LANG-1104") }                      // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes JSONC key/seal labels cleanly before any config comment stripping begins.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `JsoncScanOutcome`, synthetic-key guards, DAR codes & `0x01` seal.       : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSONC types (`0x01`) leaf closing with 12B/16B PODs & seal.     : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Synthetic-key guard, V2 exemption & DAR codes clear `0x01` cleanly.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory JSONC posture resting calmly at `0:AWAIT`.                        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Helper or outcome mismatch isolated before stripping runs.                 : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Interlock or self-audit trip stops fail-closed (`E-LANG-1104`).            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Nehemiah 9:28 (open:WEB) [C51.148[0+000]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "But after they had rest, they did evil again before you; therefore left you them in the hand of their      : || [C.5] 3RD_TXT   ||
// ||   :    enemies, so that they had the dominion over them: yet when they returned, and cried to you, you heard      : || [C.5] 3RD_TXT+  ||
// ||   :    from heaven; and many times did you deliver them according to your mercies,"                               : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
