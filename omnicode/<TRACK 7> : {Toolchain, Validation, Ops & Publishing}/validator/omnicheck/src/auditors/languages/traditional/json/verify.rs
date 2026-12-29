// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B JSON Auditor Verify Leaf        | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/json/verify.rs                            | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.json.verify                   | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.json                                   | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0200`) - Strict JSON Policy Verifier, Spine Gate & DAR Emitter (`0x04`)      | || [M.2] LAYER     ||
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
// || | @role          Enforce RFC-8259 Strictness, Data-Only 5-Block Spine, Secret Guard & Emit `DIAG_LANG_JSON_*`     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B JSON Verify Leaf)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(N) whole-file strict JSON audit + `json_self_audit()` in-memory fixture gate                   | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x04 (verify) | IDEAL=RFC-8259 + 5-Block Keys | MAX=All Workspace JSON      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: json/mod.rs | below: json/types.rs + json/scan.rs + Rungs 1..6 (`0x007F`)                | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Enforces zero comments, valid RFC-8259 syntax, secret-free values, and `<= 100` col ceiling.  | || [M.6] INVAR 2   ||
// || |                3. Emits coded `DIAG_LANG_JSON_1001..1004` tickets and dispatches `MetadataFileKind::Json`.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Revelation 20:15                                                                               : || [Z:-1] KJV (0)  ||
// ||   :   "And whosoever was not found written in the book of life was cast into the lake of fire."                   : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Numbers 5:23                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "\"The priest shall write these curses in a book, and he shall blot them out into the water of bitterness." : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C127.192[+0-0-]] (Revelation 20:15) | [C15.170[+--++]] (Numbers 5:23) dual-witness anchor     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Strict JSON verification keeps every machine-readable record spotless, secret-free, and valid  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:1acb3772db30dbe16e6a002c:5ee6525a4b343d8eef512486dc01d42b64e721f83afe2f07      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Verifies strict `.json` files so syntax bugs, stray comments, accidental secrets,    : || [M.8] HUMAN     ||
// ||   :     or missing 5-Block spine keys get caught cleanly without external tools.                                  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Implements `audit_json_content_with_rules`, `audit_json_file_with_rules`, and  : || [M.8] INTERMED  ||
// ||   :     `json_self_audit()` backed by `DIAG_LANG_JSON_1001..1004` DAR tickets and `MetadataFileKind::Json`.       : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B JSON verify leaf (`0x04`) completing the 3-leaf capsule DAG   : || [M.8] ENGINE    ||
// ||   :     (`0x01|0x02|0x04 == 0x07`) strictly downward over Rungs `1..6` (`0x007F`).                                : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, strict JSON verifier contract, and ALGO-02 V2 witness locked; yielding Static Hemisphere X.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | JSON Verifier & PODs              | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `json::verify`.            | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : `json::{types,scan}`, Rung 6 framework & `core` hygiene/scope helpers.     | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `JSON_VERIFY_INTERFACE_REV`, `JSON_VERIFY_BATON_BIT` (`0x04`) & ID.        | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     C-ABI PODs       : 12B `JsonVerifyFlightCard` & 16B `JsonVerifyProofSheet`.                   | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining coded DAR strict JSON verification.        | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::json::verify`.                   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming public entrypoints, DAR codes (`1001..1004`), and Rung 6 dispatch.  | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `json::verify` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Strict RFC-8259 JSON policy verifier and Rung-6 5-Block dispatcher (`traditional::json::verify`,
 * leaf baton `0x04`).
 *
 * # Purpose
 * Translates `JsonScanOutcome` into structured coded DAR tickets, enforces commentless RFC-8259
 * validity, ordered 5-Block root object spine (`block_1_metadata..block_5_closing`), zero secret
 * leakage, and `<= 100`-col line width, then dispatches Rung-6 `MetadataFileKind::Json` checks.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`: Malformed RFC-8259 syntax or illegal comment.
 * - `[E-LANG-1002 | Tryte5 244/0xF4 Rollback]`: Missing or out-of-order 5-Block root object keys.
 * - `[E-LANG-1003 | Tryte5 244/0xF4 Rollback]`: Secret key/value leak or line width > 100 cols.
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit or Commit Law failure.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports `json::{types,scan}`, Rung-6 5-Block auditors & `core` hygiene/scope helpers.               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict intra-capsule downward flow (`types -> scan -> verify`) with zero upward coupling.  | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward `json::{types,scan}` & Rung 6 Framework Imports ] - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::Path;                                                                                                 // | || [O.2] USE_PATH  ||
use super::scan::{JSON_SCAN_SEALED, scan_json_source};                                                               // | || [O.2] USE_SC    ||
use super::types::{                                                                                                  // | || [O.2] USE_TY0   ||
    DIAG_LANG_JSON_BLOCK_SPINE, DIAG_LANG_JSON_SECRET_OR_WIDTH,                                                      // | || [O.2] USE_TY1   ||
    DIAG_LANG_JSON_SYNTAX_OR_COMMENT, JSON_MAX_LINE_COLS, JSON_TYPES_SEALED, JsonLeafStatus,                         // | || [O.2] USE_TY2   ||
};                                                                                                                   // | || [O.2] USE_TYE   ||
use crate::auditors::framework::audit::audit_audit_scoped;                                                           // | || [O.2] USE_AU    ||
use crate::auditors::framework::body::audit_body_scoped;                                                             // | || [O.2] USE_BD    ||
use crate::auditors::framework::closing::audit_closing_scoped;                                                       // | || [O.2] USE_CL    ||
use crate::auditors::framework::metadata::{MetadataFileKind, audit_metadata_scoped};                                 // | || [O.2] USE_MT    ||
use crate::auditors::framework::opening::audit_opening_scoped;                                                       // | || [O.2] USE_OP    ||
use crate::core::{                                                                                                   // | || [O.2] USE_CR0   ||
    AuditScope, CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,                  // | || [O.2] USE_CR1   ||
};                                                                                                                   // | || [O.2] USE_CRE   ||
use crate::rules::RuleSet;                                                                                           // | || [O.2] USE_RL    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x04`, and `JSON_VERIFY_MODULE_ID`.                                        | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors downward interlocks (`types` + `scan`) and static ABI calipers in Block 4 `A.1`.            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identity ([MIN/REQ]) ]------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x04` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::json::verify` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_json_verify_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const JSON_VERIFY_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Intra-capsule earned baton bit owned by `json::verify` (`0x04`, Bit 2).
 *
 * # Value & Invariants
 * Disjoint bit `0x04` OR'd with `types` (`0x01`) and `scan` (`0x02`) into `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Refused when self-audit fails.
 */                                                                                                                  // | || [O.3] DOC_BTN   ||
pub const JSON_VERIFY_BATON_BIT: u32 = 0x04;                                                                       // ==| || [PIN] BATON=04  ||
/**
 * Canonical dot-separated module identity for `traditional::json::verify`.
 *
 * # Value & Invariants
 * Non-empty static string matching Block 1 `@id`.
 *
 * # Diagnostic & DAR Codes
 * Checked non-empty at compile time in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const JSON_VERIFY_MODULE_ID: &str =                                                                              // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.json.verify";                              // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Fixed 12B/16B C-ABI Flight Card & Proof Sheet PODs | Z=0 DATA ]----------------------------------------+ || [O.4] DATA      ||
// || | DOC: WHAT - Declares exact 12B `JsonVerifyFlightCard` and 16B `JsonVerifyProofSheet` C-ABI PODs.                | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Allows `json/mod.rs` to verify `json::verify` in O(1) without redundant audit passes.               | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-padding `#[repr(C)]` structs locked by compile-time `size_of` calipers in Block 4 `A.1`.       | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Exact 12B Flight Card & 16B Proof Sheet C-ABI PODs ([STD]) ]--------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `JsonVerifyFlightCard` & `JsonVerifyProofSheet` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `json::verify` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x04` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `1004` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`3`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct JsonVerifyFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x04` when ready, else `0x00`).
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
     * Leaf ordinal inside the JSON capsule (`3` for `verify`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `json::verify` Block 4.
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
pub struct JsonVerifyProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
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
// ||   : For Everyday Builders: Verifies pure JSON contracts & registries cleanly with clear line-numbered messages.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Translates `JsonScanOutcome` into coded `DIAG_LANG_JSON_1001..1003` errors and   : || [O.5] INTERMED  ||
// ||   :   dispatches Rung-6 `MetadataFileKind::Json` 5-Block checks over both JSON wireframe templates.               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSON verifier leaf (`0x04`) interlocking downward on `0x01` and : || [O.5] ENGINE    ||
// ||   :   `0x02` inside Static Hemisphere X ahead of Block 3 policy dispatch.                                         : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Strict JSON Policy Verifier & Dispatch    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Scoped Verifier | [B.2] Wrappers | [B.3] Status Gate | [B.4] Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Scoped Verifier    : `audit_json_content_scoped` emitting `1001..1003` + Rung 6.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [STD]     Audit Wrappers     : `audit_json_content_with_rules` & `audit_json_content`.       | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [MIN/REQ] Leaf Status Gate   : `eval_json_verify_status` pure T4 selector (`+1/0/-1/-2`).    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational JSON verifier boundary + `@body_contract`.        | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Scoped Strict RFC-8259 JSON Verifier & Rung-6 Dispatcher | Z=0 VERIFY ]-----------------------+ || [B.1] VERIFY    ||
// || | DOC: WHAT - Audits UTF-8/ASCII/LF hygiene, strict RFC-8259 syntax, 5-Block spine, width, secrets & Rung 6.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Ensures pure JSON contracts & 1:1 registries stay commentless, secret-free, and machine-parseable.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Calls `audit_common_hygiene_scoped`, `scan_json_source`, emits `1001..1003`, then Rung 6.           | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `audit_json_content_scoped` ([MIN/REQ]) ]---------------------------------------------------------- | || [B.1.1] SCOPED  ||
// || | - - [ Group B.1.1.a: `audit_json_content_scoped` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Audits pure RFC-8259 JSON content with explicit [`RuleSet`] and [`ScopeMode`], emitting coded
 * `DIAG_LANG_JSON_1001..1003` DAR tickets and Rung-6 5-Block framework checks.
 *
 * # Arguments
 * - `path`: Display path associated with the audited `.json` file.
 * - `content`: Raw UTF-8 JSON bytes to verify.
 * - `rules`: Active Track 7 [`RuleSet`] controlling hygiene and 5-Block evaluation.
 * - `scope_mode`: Whole-file or single-block [`ScopeMode`] selector.
 * - `report`: Mutable [`CheckReport`] collecting coded errors, warnings, and counts.
 *
 * # Returns
 * `()` after updating `report.items_checked` and pushing any coded findings.
 *
 * # Panics & Invariants
 * Pure in-memory audit over `content`; never touches disk and never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1001 | Tryte5 244/0xF4 Rollback]`: Illegal comment or RFC-8259 parse failure.
 * - `[E-LANG-1002 | Tryte5 244/0xF4 Rollback]`: Non-object root or broken 5-Block root spine.
 * - `[E-LANG-1003 | Tryte5 244/0xF4 Rollback]`: Line width > `100` cols or suspected secret leak.
 */                                                                                                                  // | || [B.1] DOC_AJS   ||
pub fn audit_json_content_scoped(                                                                                    // | || [B.1] FN_AJS    ||
    path: &Path, content: &[u8], rules: &RuleSet, scope_mode: ScopeMode, report: &mut CheckReport,                   // | || [B.1] AJS_ARG   ||
) {                                                                                                                  // | || [B.1] AJS_SIG   ||
    report.items_checked += 1;                                                                                       // | || [B.1] AJS_CNT   ||
    let Ok(preview) = std::str::from_utf8(content) else {                                                            // | || [B.1] AJS_UT0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AJS_UT1   ||
            path, None, DIAG_LANG_JSON_SYNTAX_OR_COMMENT, "JSON file is not valid UTF-8",                            // | || [B.1] AJS_UT2   ||
        );                                                                                                           // | || [B.1] AJS_UT3   ||
        return;                                                                                                      // | || [B.1] AJS_UT4   ||
    };                                                                                                               // | || [B.1] AJS_UTE   ||
    let mut scope = detect_audit_scope(path, preview, scope_mode);                                                   // | || [B.1] AJS_SC    ||
    if scope_mode != ScopeMode::Whole && preview.contains("\"template_schema\"") {                                   // | || [B.1] AJS_SC1   ||
        scope = AuditScope::BlockUnit { present_mask: 0x1F, is_template_schema: true };                              // | || [B.1] AJS_SC2   ||
    }                                                                                                                // | || [B.1] AJS_SCE   ||
    let mut hygiene_rules = rules.clone();                                                                           // | || [B.1] AJS_HR0   ||
    hygiene_rules.require_5block = false;                                                                            // | || [B.1] AJS_HR1   ||
    let Some(text) = audit_common_hygiene_scoped(                                                                    // | || [B.1] AJS_HY0   ||
        path, content, false, &hygiene_rules, scope, report,                                                         // | || [B.1] AJS_HY1   ||
    ) else { return; };                                                                                              // | || [B.1] AJS_HYE   ||
    let scan = scan_json_source(&text, JSON_MAX_LINE_COLS);                                                          // | || [B.1] AJS_SCN   ||
    for &ln in &scan.comment_lines {                                                                                 // | || [B.1] AJS_CM0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AJS_CM1   ||
            path, Some(ln), DIAG_LANG_JSON_SYNTAX_OR_COMMENT,                                                        // | || [B.1] AJS_CM2   ||
            "Comments are forbidden in pure RFC-8259 JSON (use .jsonc for commented configs)",                       // | || [B.1] AJS_CM3   ||
        );                                                                                                           // | || [B.1] AJS_CM4   ||
    }                                                                                                                // | || [B.1] AJS_CME   ||
    if let Some(ref err) = scan.parse_error {                                                                        // | || [B.1] AJS_PE0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AJS_PE1   ||
            path, Some(err.line), DIAG_LANG_JSON_SYNTAX_OR_COMMENT,                                                  // | || [B.1] AJS_PE2   ||
            format!("RFC-8259 syntax error at col {}: {}", err.col, err.message),                                    // | || [B.1] AJS_PE3   ||
        );                                                                                                           // | || [B.1] AJS_PE4   ||
    } else if !scan.root_is_object {                                                                                 // | || [B.1] AJS_RO0   ||
        report.push_coded_error(                                                                                     // | || [B.1] AJS_RO1   ||
            path, Some(1), DIAG_LANG_JSON_BLOCK_SPINE,                                                               // | || [B.1] AJS_RO2   ||
            "5-Block JSON root must be an object with block_1_metadata..block_5_closing",                            // | || [B.1] AJS_RO3   ||
        );                                                                                                           // | || [B.1] AJS_RO4   ||
    } else {                                                                                                         // | || [B.1] AJS_SP0   ||
        for &missing in &scan.missing_spine_keys {                                                                   // | || [B.1] AJS_MS0   ||
            report.push_coded_error(                                                                                 // | || [B.1] AJS_MS1   ||
                path, Some(1), DIAG_LANG_JSON_BLOCK_SPINE,                                                           // | || [B.1] AJS_MS2   ||
                format!("Missing required 5-Block JSON root key '{missing}'"),                                       // | || [B.1] AJS_MS3   ||
            );                                                                                                       // | || [B.1] AJS_MS4   ||
        }                                                                                                            // | || [B.1] AJS_MSE   ||
        if scan.out_of_order_spine {                                                                                 // | || [B.1] AJS_OO0   ||
            report.push_coded_error(                                                                                 // | || [B.1] AJS_OO1   ||
                path, Some(1), DIAG_LANG_JSON_BLOCK_SPINE,                                                           // | || [B.1] AJS_OO2   ||
                "5-Block JSON root keys must stay ordered block_1_metadata..block_5_closing",                        // | || [B.1] AJS_OO3   ||
            );                                                                                                       // | || [B.1] AJS_OO4   ||
        }                                                                                                            // | || [B.1] AJS_OOE   ||
    }                                                                                                                // | || [B.1] AJS_PEE   ||
    for &(ln, len) in &scan.width_over_lines {                                                                       // | || [B.1] AJS_W0    ||
        report.push_coded_error(                                                                                     // | || [B.1] AJS_W1    ||
            path, Some(ln), DIAG_LANG_JSON_SECRET_OR_WIDTH,                                                          // | || [B.1] AJS_W2    ||
            format!("JSON line length {len} exceeds {JSON_MAX_LINE_COLS} cols"),                                     // | || [B.1] AJS_W3    ||
        );                                                                                                           // | || [B.1] AJS_W4    ||
    }                                                                                                                // | || [B.1] AJS_WE    ||
    for (ln, detail) in &scan.secret_findings {                                                                      // | || [B.1] AJS_S0    ||
        report.push_coded_error(                                                                                     // | || [B.1] AJS_S1    ||
            path, Some(*ln), DIAG_LANG_JSON_SECRET_OR_WIDTH, detail.as_str(),                                        // | || [B.1] AJS_S2    ||
        );                                                                                                           // | || [B.1] AJS_S3    ||
    }                                                                                                                // | || [B.1] AJS_SE    ||
    let kind = MetadataFileKind::Json;                                                                               // | || [B.1] AJS_KND   ||
    audit_metadata_scoped(path, &text, kind, rules, scope, report);                                                  // | || [B.1] AJS_FW1   ||
    audit_opening_scoped(path, &text, kind, rules, scope, report);                                                   // | || [B.1] AJS_FW2   ||
    audit_body_scoped(path, &text, kind, rules, scope, report);                                                      // | || [B.1] AJS_FW3   ||
    audit_audit_scoped(path, &text, kind, rules, scope, report);                                                     // | || [B.1] AJS_FW4   ||
    audit_closing_scoped(path, &text, kind, rules, scope, report);                                                   // | || [B.1] AJS_FW5   ||
}                                                                                                                    // | || [B.1] FN_AJSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Convenience Audit Entrypoints | Z=0 WRAPPERS ]----------------------------------------------+ || [B.2] WRAPPERS  ||
// || | DOC: WHAT - Exposes `audit_json_content_with_rules` and `audit_json_content` delegating to scoped verifier.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI and integration-test call sites ergonomic without duplicating policy dispatch.            | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Thin wrappers forwarding `ScopeMode::Auto` and `RuleSet::builtin_rev5()`.                           | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `audit_json_content_with_rules` & `audit_json_content` ([STD]) ]----------------------------------- | || [B.2.1] WRAP    ||
// || | - - [ Group B.2.1.a: RuleSet & Default Builtin Rev 5 Entrypoints ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Audits pure RFC-8259 JSON content using `rules` under `ScopeMode::Auto`.
 *
 * # Arguments
 * - `path`: Display path associated with the `.json` file.
 * - `content`: Raw UTF-8 bytes to verify.
 * - `rules`: Active Track 7 [`RuleSet`].
 * - `report`: Mutable [`CheckReport`] collecting coded findings.
 *
 * # Returns
 * `()` after delegating to [`audit_json_content_scoped`].
 *
 * # Panics & Invariants
 * Never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * Delegates `[E-LANG-1001..1003]` and Rung-6 framework checks verbatim.
 */                                                                                                                  // | || [B.2] DOC_WR    ||
pub fn audit_json_content_with_rules(                                                                                // | || [B.2] FN_WR     ||
    path: &Path, content: &[u8], rules: &RuleSet, report: &mut CheckReport,                                          // | || [B.2] WR_ARG    ||
) {                                                                                                                  // | || [B.2] WR_SIG    ||
    audit_json_content_scoped(path, content, rules, ScopeMode::Auto, report);                                        // | || [B.2] WR_CALL   ||
}                                                                                                                    // | || [B.2] FN_WRE    ||
/**
 * Audits pure RFC-8259 JSON content using `RuleSet::builtin_rev5()` and `ScopeMode::Auto`.
 *
 * # Arguments
 * - `path`: Display path associated with the `.json` file.
 * - `content`: Raw UTF-8 bytes to verify.
 * - `report`: Mutable [`CheckReport`] collecting coded findings.
 *
 * # Returns
 * `()` after delegating to [`audit_json_content_with_rules`].
 *
 * # Panics & Invariants
 * Never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * Delegates `[E-LANG-1001..1003]` and Rung-6 framework checks verbatim.
 */                                                                                                                  // | || [B.2] DOC_DF    ||
pub fn audit_json_content(path: &Path, content: &[u8], report: &mut CheckReport) {                                   // | || [B.2] FN_DF     ||
    let rules = RuleSet::builtin_rev5();                                                                             // | || [B.2] DF_RL     ||
    audit_json_content_with_rules(path, content, &rules, report);                                                    // | || [B.2] DF_CALL   ||
}                                                                                                                    // | || [B.2] FN_DFE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Exposes `eval_json_verify_status` evaluating Rev 5 and readiness into `JsonLeafStatus`.             | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `JSON_TYPES_SEALED == 1`, `JSON_SCAN_SEALED == 1`, `rev == 5`, and `ready`.                  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_json_verify_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`JsonLeafStatus`] for `json::verify` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when verifier self-audit probes passed.
 *
 * # Returns
 * - [`JsonLeafStatus::Halt`] (`-2`) if lower seals drift or `rev != 5`.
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
pub const fn eval_json_verify_status(rev: u32, ready: bool) -> JsonLeafStatus {                                      // | || [B.3] FN_EV     ||
    if JSON_TYPES_SEALED != 1 || JSON_SCAN_SEALED != 1 || rev != JSON_VERIFY_INTERFACE_REV {                         // | || [B.3] EV_H0     ||
        JsonLeafStatus::Halt                                                                                         // | || [B.3] EV_H1     ||
    } else if !ready { JsonLeafStatus::Rollback }                                                                    // | || [B.3] EV_R      ||
    else { JsonLeafStatus::Proceed }                                                                               // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Reports exact line errors for broken JSON syntax, comments, width, or secrets.         : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Translates `JsonScanOutcome` into coded `DIAG_LANG_JSON_1001..1003` errors and   : || [B.4] INTERMED  ||
// ||   :   runs Rung-6 `MetadataFileKind::Json` 5-Block checks over contracts and 1:1 registries.                      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x04`) interlocking downward on `0x01`/`0x02` : || [B.4] ENGINE    ||
// ||   :   and Rungs `1..6` (`0x007F`) with zero external crates (`no_leak=true`).                                     : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | JSON Verifier 4x4 Bench            | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers locking `types`/`scan` seals, Rev 5 & 12B/16B PODs.  | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `json_self_audit()` verifying valid JSON & negative DAR `1001..1003` trips.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `json_verify_triad_gate(rev)` + `DAR_MAP` escalation ledger (`1001..1004`).  | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline tests covering both `templates/json/*.json` wireframes & `0x04`.      | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `json_verify_proof_sheet()` (1x eval -> `0x04` baton).        | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `JSON_TYPES_SEALED`, `JSON_SCAN_SEALED`, Rev 5, baton `0x04` & exact 12B/16B POD sizes.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any downward leaf seal or POD layout drifts.                       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Six zero-cost `const _: () = assert!(...)` assertions verified at compile time.                     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock & C-ABI Layout Assertions ([MIN/REQ]) ]------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time JSON Verifier Calipers ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(JSON_TYPES_SEALED == 1 && JSON_SCAN_SEALED == 1);                                            // ==| || [A.1] TY_PIN    ||
const _: () = assert!(JSON_VERIFY_INTERFACE_REV == 5 && JSON_VERIFY_BATON_BIT == 0x04);                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!JSON_VERIFY_MODULE_ID.is_empty());                                                          // ==| || [A.1] ID_PIN    ||
const _: () = assert!(core::mem::size_of::<JsonLeafStatus>() == 1);                                                // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<JsonVerifyFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<JsonVerifyProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Verifier Self-Audit) | Z=0 VALIDATE ]---------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `audit_json_content` accepts clean 5-Block JSON & rejects comments, bad spine & secrets.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies JSON policy verification stays sound before CLI or Track 7 suites invoke it.              | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `json_self_audit()` running 4 in-memory probes with zero disk I/O.                  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `json_self_audit` Probe ([MIN/REQ]) ]---------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `json_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit verifying `audit_json_content` positive and
 * negative DAR paths (`1001..1003`).
 *
 * # Arguments
 * None (evaluates synthetic in-memory JSON payloads with zero disk I/O).
 *
 * # Returns
 * `Ok(())` when clean 5-Block JSON passes (`+1:PROCEED`) and commented, broken-spine, and
 * secret-bearing JSON payloads all trip `-1:ROLLBACK`.
 *
 * # Errors
 * Returns a static `[E-LANG-1004]` reason if any positive or negative probe fails.
 *
 * # Panics & Invariants
 * Pure in-memory audit; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1004 | Tryte5 243/0xF3 Halt]`: Returned if any self-audit probe fails.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn json_self_audit() -> Result<(), &'static str> {                                                               // | || [A.2] FN_SA     ||
    let ok_json = concat!(                                                                                           // | || [A.2] SA_OK0    ||
        "{\n  \"block_1_metadata\": {\n",                                                                            // | || [A.2] SA_OK1    ||
        "    \"project\": \"OmniCode\", \"file\": \"p.json\", \"id\": \"p.id\",\n",                                  // | || [A.2] SA_OK2    ||
        "    \"version\": \"0.2.0-dev\", \"role\": \"probe\", \"wx_safe\": true,\n",                                 // | || [A.2] SA_OK3    ||
        "    \"invariants\": [\"1\"],\n",                                                                            // | || [A.2] SA_OK4    ||
        "    \"metadata_contract\": {\"schema_tier\": \"template_schema\"}\n  },\n",                                 // | || [A.2] SA_OK5    ||
        "  \"block_2_opening\": {\"o0_index\": {}, \"intake_posture\": {}},\n",                                      // | || [A.2] SA_OK6    ||
        "  \"block_3_body\": {\"b0_order_map\": {}, \"body_contract\": {}},\n",                                      // | || [A.2] SA_OK7    ||
        "  \"block_4_audit\": {\n",                                                                                  // | || [A.2] SA_OK8    ||
        "    \"a0_qa_index\": {}, \"a1_always_pass\": [\"ok\"], \"a2_never_fail\": [\"ok\"],\n",                     // | || [A.2] SA_OK9    ||
        "    \"a5_proof_sheet\": {}, \"audit_contract\": {}\n  },\n",                                                // | || [A.2] SA_OK10   ||
        "  \"block_5_closing\": {\n",                                                                                // | || [A.2] SA_OK11   ||
        "    \"c0_closing_ledger\": {}, \"c1_readiness\": {}, \"c5_triadic_witness\": {},\n",                        // | || [A.2] SA_OK12   ||
        "    \"closing_contract\": {}\n  }\n}\n",                                                                    // | || [A.2] SA_OK13   ||
    );                                                                                                               // | || [A.2] SA_OKE    ||
    let mut r_ok = CheckReport::default();                                                                           // | || [A.2] SA_R1     ||
    audit_json_content(Path::new("probe.ok.json"), ok_json.as_bytes(), &mut r_ok);                                   // | || [A.2] SA_C1     ||
    if r_ok.verdict() != T4Verdict::Proceed {                                                                        // | || [A.2] SA_E10    ||
        return Err("[E-LANG-1004] json self-audit failed: valid 5-Block JSON rejected");                             // | || [A.2] SA_E11    ||
    }                                                                                                                // | || [A.2] SA_E1E    ||
    let mut r_cmt = CheckReport::default();                                                                          // | || [A.2] SA_R2     ||
    audit_json_content(Path::new("probe.cmt.json"), b"// bad\n{}\n", &mut r_cmt);                                    // | || [A.2] SA_C2     ||
    if r_cmt.verdict() != T4Verdict::Rollback {                                                                      // | || [A.2] SA_E20    ||
        return Err("[E-LANG-1004] json self-audit failed: illegal JSON comment escaped");                            // | || [A.2] SA_E21    ||
    }                                                                                                                // | || [A.2] SA_E2E    ||
    let mut r_spn = CheckReport::default();                                                                          // | || [A.2] SA_R3     ||
    audit_json_content(Path::new("probe.spn.json"), b"{\"only\": 1}\n", &mut r_spn);                                 // | || [A.2] SA_C3     ||
    if r_spn.verdict() != T4Verdict::Rollback {                                                                      // | || [A.2] SA_E30    ||
        return Err("[E-LANG-1004] json self-audit failed: missing 5-Block spine escaped");                           // | || [A.2] SA_E31    ||
    }                                                                                                                // | || [A.2] SA_E3E    ||
    let mut r_sec = CheckReport::default();                                                                          // | || [A.2] SA_R4     ||
    let bad_sec = b"{\"api_key\": \"sk-1234567890abcdef\"}\n";                                                       // | || [A.2] SA_BS     ||
    audit_json_content(Path::new("probe.sec.json"), bad_sec, &mut r_sec);                                            // | || [A.2] SA_C4     ||
    if r_sec.verdict() != T4Verdict::Rollback {                                                                      // | || [A.2] SA_E40    ||
        return Err("[E-LANG-1004] json self-audit failed: hardcoded JSON secret escaped");                           // | || [A.2] SA_E41    ||
    }                                                                                                                // | || [A.2] SA_E4E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `json_verify_triad_gate(rev)` and pins `DAR_MAP` for `json::verify`.                           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x04`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `json_self_audit()` then `eval_json_verify_status(rev, true)`.                                | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `json_verify_triad_gate` & O(1) DAR Fault Map ([STD]) ]-------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `json_verify_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=json_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5              | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `json::verify` Signal Triad gate for revision `rev`.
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
pub fn json_verify_triad_gate(rev: u32) -> JsonLeafStatus {                                                          // | || [A.3] FN_TG     ||
    if json_self_audit().is_err() { return JsonLeafStatus::Halt; }                                                   // | || [A.3] TG_SA     ||
    eval_json_verify_status(rev, true)                                                                             // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies `json_self_audit`, coded `1001..1003` emission, both disk wireframes & `0x04` commit.      | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `json::verify` audits live `validator/templates/json/*.json` with zero errors.     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `json::verify` Unit Suite ([STD]) ]--------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Disk Wireframes / Emergence ] - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying `json_self_audit` and triad gate.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `json_self_audit()` returns `Ok(())` and triad gate returns `Proceed`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on self-audit regression.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` verifier baseline.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_json_verify_sec1_always_pass_self_audit_and_triad() {                                                    // | || [A.4] T1_FN     ||
        assert!(json_self_audit().is_ok());                                                                          // | || [A.4] T1_A1     ||
        assert_eq!(json_verify_triad_gate(5), JsonLeafStatus::Proceed);                                              // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test verifying exact coded DAR emission (`1001..1003`).
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when comment/syntax emits `1001`, bad spine emits `1002`, and width/secret emits `1003`.
     *
     * # Panics & Invariants
     * Panics via `assert!` if any coded diagnostic fails to fire.
     *
     * # Diagnostic & DAR Codes
     * Asserts `1001`, `1002`, and `1003` (`SYNTAX_OR_COMMENT`, `BLOCK_SPINE`, `SECRET_OR_WIDTH`).
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_json_verify_sec2_never_fail_emits_coded_dar_tickets() {                                                  // | || [A.4] T2_FN     ||
        let mut r1 = CheckReport::default();                                                                         // | || [A.4] T2_R1     ||
        audit_json_content(Path::new("bad1.json"), b"// cmt\n{\"a\": 1,}\n", &mut r1);                               // | || [A.4] T2_C1     ||
        assert!(r1.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_JSON_SYNTAX_OR_COMMENT)));                    // | || [A.4] T2_A1     ||
        let mut r2 = CheckReport::default();                                                                         // | || [A.4] T2_R2     ||
        audit_json_content(Path::new("bad2.json"), b"{\"only\": 1}\n", &mut r2);                                     // | || [A.4] T2_C2     ||
        assert!(r2.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_JSON_BLOCK_SPINE)));                          // | || [A.4] T2_A2     ||
        let mut r3 = CheckReport::default();                                                                         // | || [A.4] T2_R3     ||
        let wide = format!("{{\"password\": \"{}\"}}\n", "x".repeat(95));                                            // | || [A.4] T2_W3     ||
        audit_json_content(Path::new("bad3.json"), wide.as_bytes(), &mut r3);                                        // | || [A.4] T2_C3     ||
        assert!(r3.issues.iter().any(|i| i.diag_code == Some(DIAG_LANG_JSON_SECRET_OR_WIDTH)));                      // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test auditing both disk JSON wireframes with zero errors.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `contract_wireframe.json` and `registry_wireframe.json` both pass at `0` errors.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` if either Track 7 JSON template drifts.
     *
     * # Diagnostic & DAR Codes
     * Confirms `0` `E-LANG-1001..1003` errors across both authoritative JSON wireframes.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_json_verify_sec3_invariants_both_disk_wireframes_pass() {                                                // | || [A.4] T3_FN     ||
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates/json");                                  // | || [A.4] T3_DIR    ||
        for name in ["contract_wireframe.json", "registry_wireframe.json"] {                                         // | || [A.4] T3_LP     ||
            let path = base.join(name);                                                                              // | || [A.4] T3_P      ||
            let raw = std::fs::read(&path).expect("read json template");                                             // | || [A.4] T3_RD     ||
            let mut rep = CheckReport::default();                                                                    // | || [A.4] T3_RP     ||
            audit_json_content(&path, &raw, &mut rep);                                                               // | || [A.4] T3_AU     ||
            assert_eq!(rep.error_count(), 0, "{name} errors: {:?}", rep.issues);                                     // | || [A.4] T3_AS     ||
        }                                                                                                            // | || [A.4] T3_ELP    ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x04` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `json_verify_proof_sheet` packs `0x04` and `commit_json_verify_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x04` release without `[E-LANG-1004 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_json_verify_sec4_emergence_proof_sheet_and_commit() {                                                    // | || [A.4] T4_FN     ||
        let ps = json_verify_proof_sheet();                                                                          // | || [A.4] T4_PS     ||
        let card = json_verify_flight_card();                                                                        // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_json_verify_ready());                                                                             // | || [A.4] T4_RD     ||
        assert_eq!(commit_json_verify_baton(&card), Ok(JSON_VERIFY_BATON_BIT));                                      // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `JsonVerifyProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x04`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `json/mod.rs` verify `json::verify` in O(1) without cascading re-evaluations.                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `json_verify_flight_card` and `is_json_verify_ready`.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `json_verify_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `json::verify` criteria once (`1x`) and synthesizes a 16-byte [`JsonVerifyProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`json_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`JsonVerifyProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x04` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 1004` (`[E-LANG-1004 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn json_verify_proof_sheet() -> JsonVerifyProofSheet {                                                           // | || [A.5] FN_PS     ||
    let s1: i8 = if JSON_TYPES_SEALED == 1 && JSON_SCAN_SEALED == 1                                                  // | || [A.5] PS_S1A    ||
        && JSON_VERIFY_INTERFACE_REV == 5                                                                            // | || [A.5] PS_S1B    ||
    { 1 } else { -2 };                                                                                               // | || [A.5] PS_S1E    ||
    let s2: i8 = if json_self_audit().is_ok() { 1 } else { -2 };                                                     // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_json_verify_status(JSON_VERIFY_INTERFACE_REV, true) as i8                                               // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && JSON_VERIFY_SEALED == 1 { s3 } else { -2 };                                // | || [A.5] PS_S4     ||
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
        (JSON_VERIFY_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                            // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    JsonVerifyProofSheet {                                                                                           // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms strict JSON auditing passes both contract and registry wireframes cleanly.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 6 compile-time calipers, self-audit, disk wireframe tests & Proof Sheet.   : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSON verify leaf (`0x04`) `rust_audit.lib` bench releasing      : || [A.6] ENGINE    ||
// ||   :   `0x04` strictly when `1001..1003` gates and Rung-6 dispatch clear (`no_leak=true`).                         : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `json_verify_flight_card` & `is_json_verify_ready`.                        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_json_verify_rail` & `project_json_verify_tryte5`.                 | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `JSON_VERIFY_SEALED = 1` & Proof Card reconciliation (`0x04`).             | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_json_verify` & `commit_json_verify_baton`.                     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `JsonVerifyFlightCard` via 1x `json_verify_proof_sheet` & exposes leaf readiness.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `json_verify_flight_card` & `is_json_verify_ready` ([MIN/REQ]) ]----------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`JsonVerifyFlightCard`] by evaluating [`json_verify_proof_sheet`]
 * once.
 *
 * # Arguments
 * None (evaluates Block 4 `json_verify_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`JsonVerifyFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 3`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x04`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 1004` (`[E-LANG-1004 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn json_verify_flight_card() -> JsonVerifyFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = json_verify_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    JsonVerifyFlightCard {                                                                                           // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { JSON_VERIFY_BATON_BIT } else { 0 },                                    // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 3,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `json::verify` earns its `0x04` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `json_verify_proof_sheet()` once).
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
pub fn is_json_verify_ready() -> bool { json_verify_proof_sheet().earned_baton != 0 }                              // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `JsonVerifyFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B JSON verifier telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rails.      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_json_verify_rail` & `project_json_verify_tryte5` ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`JsonVerifyFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonVerifyFlightCard`].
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
pub const fn project_json_verify_rail(card: &JsonVerifyFlightCard) -> &'static str {                                 // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`JsonVerifyFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonVerifyFlightCard`].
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
pub const fn project_json_verify_tryte5(card: &JsonVerifyFlightCard) -> u8 {                                         // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x04`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `JSON_VERIFY_SEALED = 1` consumed by `json/mod.rs`.             | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `json/` without recursive runtime audits.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `json/mod.rs` `A.1`.                 | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `JSON_VERIFY_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `json::verify` (`0x04`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify `audit_json_*`, wireframe tests, and
 * 12B/16B PODs; read by `json/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-1004 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const JSON_VERIFY_SEALED: u32 = 1;                                                                             // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `JSON_VERIFY_BATON_BIT` (`0x04`) strictly when `card` clears Commit Law invariants.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_json_verify` pure predicate gating `commit_json_verify_baton`.                          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_json_verify` & `commit_json_verify_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonVerifyFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x04`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 3`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_json_verify_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-1004 | Tryte5 243/0xF3 Halt]` in [`commit_json_verify_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_json_verify(card: &JsonVerifyFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    JSON_VERIFY_SEALED == 1 && card.baton_mask == JSON_VERIFY_BATON_BIT && card.dar_code == 0                        // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 3 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_json_verify`] before releasing `JSON_VERIFY_BATON_BIT`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`JsonVerifyFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(JSON_VERIFY_BATON_BIT)` (`0x04`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-1004")` whenever [`can_commit_json_verify`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-1004 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_JSON_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_json_verify_baton(card: &JsonVerifyFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if can_commit_json_verify(card) { Ok(JSON_VERIFY_BATON_BIT) } else { Err("E-LANG-1004") }                      // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes strict JSON contract & registry checks cleanly under structured DAR tickets.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `audit_json_content*`, `json_self_audit` & `0x04` baton seal.            : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B JSON verify (`0x04`) leaf closing with 12B/16B PODs & seal.     : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Strict JSON verifier, wireframes & self-audit clear `0x04` baton cleanly.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory JSON state resting calmly at `0:AWAIT`.                           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Syntax, comment, spine, width, or secret emitted as `E-LANG-1001..03`.     : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Interlock or self-audit trip stops fail-closed (`E-LANG-1004`).            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key James 2:12 (open:WEB) [C124.184[+-+00]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "So speak, and so do, as men who are to be judged by a law of freedom."                                     : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
