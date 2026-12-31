// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Modelfile Types Leaf            | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/modelfile/types.rs                        | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.modelfile.types               | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.modelfile                              | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0100`) - Ollama Modelfile Types, Wall Guards & `DIAG_LANG_MODELFILE_*` (0x01)| || [M.2] LAYER     ||
// || | @archetype     rust_lib | rust_auditor | std_only | zero_deps | zero_unsafe | tier_1_working                    | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-30                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-30                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Ollama Modelfile Capsule)             | || [M.4] SYSTEM    ||
// || | @role          Define Ollama Modelfile Taxonomy, Scan Carrier, Wall Guard & `DIAG_LANG_MODELFILE_*` (`1701..04`)| || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Modelfile Types Leaf)                     | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across Ollama `Modelfile*` / `.modelfile` schemas   | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=100-Col Open-Border | MAX=All Local Vocal Organs       | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: modelfile/mod.rs | below: Rungs 1..6 (`0x007F`) | out: modelfile/scan, modelfile/verify  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG over Rungs 1..6 (`0x007F`); zero sibling language imports.                | || [M.6] INVAR 2   ||
// || |                3. Pins `MODELFILE_AUDITOR_ID`, `MODELFILE_MAX_LINE_COLS = 100`, `ModelfileScanOutcome` & 1701.. | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Exodus 25:24                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And thou shalt overlay it with pure gold, and make thereto a crown of gold round about."                   : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Exodus 37:23                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "He made its seven lamps, and its snuffers, and its snuff dishes, of pure gold."                            : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C9.32[-0-0+]] (Exodus 25:24) | [C10.197[+0-++]] (Exodus 37:23) dual-witness anchor            : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clean Modelfile types keep vocal-organ prompts wall-free, calibrated, and grounded in truth    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:82b75db80350689b2a2edb88:33608bdbcdd1e7a29ae18562f4832c323422fef8e8278d80      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names plain safety rules for local Ollama Modelfiles -- valid `FROM`, balanced       : || [M.8] HUMAN     ||
// ||   :     `"""` prompts, 100-col open `#` borders without right walls, and calibrated chassis `PARAMETER` lines.    : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `MODELFILE_AUDITOR_ID`, `ModelfileLeafStatus`,                     : || [M.8] INTERMED  ||
// ||   :     `ModelfileScanOutcome`, and wall/instruction predicates cleanly for `modelfile::scan` & `verify`.         : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Modelfile types leaf (`0x01`) binding `DIAG_LANG_MODELFILE_*` : || [M.8] ENGINE    ||
// ||   :     (`1701..1704`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Ollama Modelfile taxonomy, and ALGO-02 V2 witness slot locked; yielding Static Hemisphere X.        : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Modelfile Types & PODs            | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `modelfile::types`.        | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : Rung 1..6 sealed constants & `DIAG_LANG_MODELFILE_*` presets.              | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `MODELFILE_TYPES_INTERFACE_REV`, `BATON_BIT` (`0x01`), `100` & IDs.        | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     Ontology & PODs  : `ModelfileLeafStatus`, `ModelfileScanOutcome` & 12B/16B C-ABI POD records. | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining Ollama Modelfile taxonomy & wall guards.   | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::modelfile::types`.               | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming Modelfile rules, DAR codes (`1701..1704`) & Option A bounds.        | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `modelfile::types` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Taxonomy, open-border wall & directive guards, scan carrier, and C-ABI PODs for the Wing-7B
 * Ollama Modelfile auditor capsule (`traditional::modelfile::types`, baton `0x01`).
 *
 * # Purpose
 * Isolates pure Modelfile auditing structures (`ModelfileLeafStatus`, `ModelfileScanOutcome`),
 * `MODELFILE_AUDITOR_ID`, `MODELFILE_MAX_LINE_COLS`, closed-wall & instruction predicates, and
 * fixed 12B/16B POD records from scanning (`modelfile::scan`) and verification (`verify`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1701 | Tryte5 244/0xF4 Rollback]`: Missing `FROM` or unclosed triple-quote `"""`.
 * - `[E-LANG-1702 | Tryte5 249/0xF9 TrapBounds]`: Closed double-pipe right wall or width > 100.
 * - `[W-LANG-1703 | Tryte5 245/0xF5 Await]`: Advisory missing `PARAMETER` chassis floor or doc.
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit or Commit Law failure.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports Rung-1 `Tryte5Trunk` + `DIAG_LANG_MODELFILE_*` presets and Rung-6 `FRAMEWORK_SEALED`.       | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG flow into Wing 7B with zero upward or lateral imports.                 | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Rung 1..6 Types & `DIAG_LANG_MODELFILE_*` Imports ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_LANG_MODELFILE_BORDER_OR_WIDTH, DIAG_LANG_MODELFILE_CHASSIS_OR_DOC_WARN,                                    // | || [O.2] USE_ER1   ||
    DIAG_LANG_MODELFILE_FROM_OR_SYNTAX, DIAG_LANG_MODELFILE_SELF_AUDIT_HALT, Tryte5Trunk,                            // | || [O.2] USE_ER2   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
use crate::auditors::framework::FRAMEWORK_SEALED;                                                                    // | || [O.2] USE_FW    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, baton `0x01`, `MODELFILE_MAX_LINE_COLS = 100`, `AUDITOR_ID` & `MODULE_ID`.             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Wing-7B Modelfile capsule identity and static ABI calipers in Block 4 `A.1`.                | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified by `const _: () = assert!(...)` in Block 4 `A.1`.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identifiers ([MIN/REQ]) ]---------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x01`, Ceiling `100` & Identity Constants ] - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::modelfile::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_modelfile_types_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const MODELFILE_TYPES_INTERFACE_REV: u32 = 5;                                                                  // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::modelfile::types` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` rolled by `modelfile/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withheld if proof fails.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const MODELFILE_TYPES_BATON_BIT: u32 = 0x01;                                                                   // ==| || [PIN] BIT=0x01  ||
/**
 * Default maximum column width for open-border Ollama Modelfiles (`100`).
 *
 * # Value & Invariants
 * Matches `RuleSet::modelfile_max_line_cols` (`100`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1702 | Tryte5 249/0xF9 TrapBounds]`: Lines exceeding ceiling fail open-border gate.
 */                                                                                                                  // | || [O.3] DOC_MAX   ||
pub const MODELFILE_MAX_LINE_COLS: usize = 100;                                                                    // ==| || [PIN] COLS=100  ||
/**
 * Canonical dot-separated identifier for the Ollama Modelfile auditor capsule.
 *
 * # Value & Invariants
 * Published to `traditional::TRADITIONAL_AUDITORS` and Track 7 CLI registry consumers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Pinned non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const MODELFILE_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.modelfile";                   // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated module identity constant for `modelfile::types` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `modelfile/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const MODELFILE_TYPES_MODULE_ID: &str =                                                                          // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.modelfile.types";                          // ==| || [PIN] MOD_ID    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Modelfile Status, Scan Outcome & C-ABI POD Ontology | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ModelfileLeafStatus`, `ModelfileScanOutcome` & 12B/16B C-ABI PODs.                         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps pure Modelfile scanning cleanly decoupled from `CheckReport` mutation in `verify`.            | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` status + `#[repr(C)]` 12B/16B PODs verified in Block 4 `A.1`.                         | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: T4 Status, Scan Outcome & POD Records ([STD]) ]---------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `ModelfileLeafStatus`, `ModelfileScanOutcome` & 12B/16B PODs ] - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `traditional::modelfile` self-audits and proof sheets (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All leaf invariants verified cleanly.
 * - `Await (0)`: Standby or partial observation resting cleanly.
 * - `Rollback (-1)`: Recoverable Modelfile policy or structure failure.
 * - `Halt (-2)`: Hard ABI caliper or self-audit invariant tripwire.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Hard tripwire status `-2`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum ModelfileLeafStatus {                                                                                       // | || [O.4] ST_DEF    ||
    /** Nominal `+1:PROCEED` leaf verdict: all checks passed cleanly. */                                             // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Balanced `0:AWAIT` leaf verdict: standby or partial state resting cleanly. */                                // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Reject `-1:ROLLBACK` leaf verdict: recoverable Modelfile rule fault isolated. */                             // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Fail-closed `NULL:HALT` leaf verdict (`-2`): hard invariant tripwire tripped. */                             // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Complete read-only Modelfile scan findings emitted by `modelfile::scan` for `modelfile::verify`.
 *
 * # Fields
 * - `has_from`: `true` when an active `FROM <base>` instruction is declared.
 * - `has_parameter`: `true` when at least one `PARAMETER <k> <v>` chassis directive appears.
 * - `has_system`: `true` when a `SYSTEM ...` prompt block is declared.
 * - `has_doc_comments`: `true` when `DOC:` comment headers appear.
 * - `unclosed_triple_quote`: `true` when a triple-quoted `"""` block stays open at EOF.
 * - `unknown_instruction_lines`: 1-based active lines outside `"""` starting with unknown verbs.
 * - `wall_lines`: 1-based lines containing closed Option A double-pipe frame walls.
 * - `width_over_lines`: `(line_no, cols)` pairs exceeding the configured ceiling (`100`).
 *
 * # Invariants
 * Pure read-only observation carrier with zero side effects on `CheckReport`.
 *
 * # Diagnostic & DAR Codes
 * Mapped by `modelfile::verify` onto `DIAG_LANG_MODELFILE_FROM_OR_SYNTAX` (`1701`),
 * `BORDER_OR_WIDTH` (`1702`), and `CHASSIS_OR_DOC_WARN` (`1703`).
 */                                                                                                                  // | || [O.4] DOC_SCO   ||
#[derive(Clone, Debug, PartialEq, Eq)]                                                                               // | || [O.4] SCO_DRV   ||
pub struct ModelfileScanOutcome {                                                                                    // | || [O.4] SCO_DEF   ||
    /** `true` when active `FROM <base>` instruction is present. */                                                  // | || [O.4] SCO_F1    ||
    pub has_from: bool,                                                                                              // | || [O.4] SCO_FRM   ||
    /** `true` when active `PARAMETER <key> <val>` directive is present. */                                          // | || [O.4] SCO_F2    ||
    pub has_parameter: bool,                                                                                         // | || [O.4] SCO_PRM   ||
    /** `true` when active `SYSTEM` prompt declaration is present. */                                                // | || [O.4] SCO_F3    ||
    pub has_system: bool,                                                                                            // | || [O.4] SCO_SYS   ||
    /** `true` when `DOC:` header comments are present. */                                                           // | || [O.4] SCO_F4    ||
    pub has_doc_comments: bool,                                                                                      // | || [O.4] SCO_DOC   ||
    /** `true` when a triple-quoted `"""` prompt remained unclosed at EOF. */                                        // | || [O.4] SCO_F5    ||
    pub unclosed_triple_quote: bool,                                                                                 // | || [O.4] SCO_UTQ   ||
    /** 1-based lines starting with unrecognized Modelfile directives outside `"""`. */                              // | || [O.4] SCO_F6    ||
    pub unknown_instruction_lines: Vec<usize>,                                                                       // | || [O.4] SCO_UNK   ||
    /** 1-based lines containing closed Option A double-pipe frame walls. */                                         // | || [O.4] SCO_F7    ||
    pub wall_lines: Vec<usize>,                                                                                      // | || [O.4] SCO_WLL   ||
    /** `(line_no, cols)` pairs exceeding the configured open-border width cap. */                                   // | || [O.4] SCO_F8    ||
    pub width_over_lines: Vec<(usize, usize)>,                                                                       // | || [O.4] SCO_WDT   ||
}                                                                                                                    // | || [O.4] SCO_END   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `modelfile::types` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x01` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `1704` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`1`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct ModelfileTypesFlightCard {                                                                                // | || [O.4] FC_DEF    ||
    /** Earned intra-capsule baton bitmask (`0x01` when ready, else `0x00`). */                                      // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /** DAR diagnostic subcode (`0` when clean, `1704` on self-audit halt). */                                       // | || [O.4] FC_F2     ||
    pub dar_code: u32,                                                                                               // | || [POD] DAR       ||
    /** Macro CPI- rail ground clarity (`+1` clear, `-2` trip). */                                                   // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution verdict (`+1`, `0`, `-1`, `-2`). */                                                      // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Leaf ordinal inside the Modelfile capsule (`1` for `types`). */                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /** Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`). */                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD for `modelfile::types` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `1704` (`E-LANG-1704`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 1704`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ModelfileTypesProofSheet {                                                                                // | || [O.4] PS_DEF    ||
    /** Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                                     // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass). */                                      // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else DAR escalation subcode `1704` (`E-LANG-1704`). */                                      // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static ABI caliper verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 runtime self-audit verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 triad gate verdict (`+1`, `0`, `-1`, or `-2`). */                                                  // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent leaf readiness verdict (`+1`, `0`, `-1`, or `-2`). */                                     // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail locking exact 16-byte C-ABI size (`0`). */                                      // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps local Ollama Modelfiles grounded on `FROM`, balanced `"""`, and open borders.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `ModelfileLeafStatus`, `ModelfileScanOutcome`, wall & directive      : || [O.5] INTERMED  ||
// ||   :   predicates, and `DIAG_LANG_MODELFILE_1701..1704` cleanly for `modelfile::scan` and `modelfile::verify`.     : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Modelfile types leaf (`0x01`) downward over Rungs `1..6`        : || [O.5] ENGINE    ||
// ||   :   (`0x007F`), locking 12B/16B `#[repr(C)]` POD layouts inside Static Hemisphere X before Block 3 executes.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Modelfile Lexical Guards & Status Gate    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Wall & Verb Guards | [B.2] Status Gate | [B.3] Tri-Aud WHY & Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.3 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Wall/Verb Guards   : `has_modelfile_closed_wall` & `is_known_modelfile_instruction`| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Leaf Status Gate   : `eval_modelfile_types_status` pure T4 selector (`+1/0/-1/-2`).| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational Modelfile types boundary + `@body_contract`.      | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Open-Border Wall & Ollama Directive Predicates | Z=0 LEXICAL ]--------------------------------+ || [B.1] LEXICAL   ||
// || | DOC: WHAT - Detects closed Option A right walls and validates official Ollama Modelfile directive verbs.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `SYSTEM` prompt blocks wall-free and rejects misspelled instructions before `ollama create`.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-allocation prefix/suffix frame matcher plus ASCII case-insensitive directive whitelist.        | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Open-Border Wall & Directive Predicates ([MIN/REQ]) ]---------------------------------------------- | || [B.1.1] GRD_FNS ||
// || | - - [ Group B.1.1.a: `has_modelfile_closed_wall` & `is_known_modelfile_instruction` ] - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `line` carries a closed Option A right-wall frame forbidden in Modelfiles.
 *
 * # Arguments
 * - `line`: Raw Ollama Modelfile source line.
 *
 * # Returns
 * `true` when trimmed `line` ends with double-pipe walls or starts with `#` box-wall borders,
 * else `false` (prose comments mentioning backticked wall examples return `false`).
 *
 * # Panics & Invariants
 * Pure zero-allocation slice predicate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1702 | Tryte5 249/0xF9 TrapBounds]` (`DIAG_LANG_MODELFILE_BORDER_OR_WIDTH`).
 */                                                                                                                  // | || [B.1] DOC_WL    ||
#[must_use]                                                                                                          // | || [B.1] MU_WL     ||
pub fn has_modelfile_closed_wall(line: &str) -> bool {                                                               // | || [B.1] FN_WL     ||
    let t = line.trim_end();                                                                                         // | || [B.1] WL_T      ||
    let s = t.trim_start();                                                                                          // | || [B.1] WL_S      ||
    t.ends_with("||") || s.starts_with("# ||") || s.starts_with("# +===")                                          // ==| || [B.1] WL_RET    ||
}                                                                                                                    // | || [B.1] FN_WLE    ||
/**
 * Returns `true` when `verb` matches an official Ollama Modelfile top-level directive.
 *
 * # Arguments
 * - `verb`: First whitespace-delimited token on an active Modelfile instruction line.
 *
 * # Returns
 * `true` when `verb` case-insensitively matches `FROM`, `PARAMETER`, `TEMPLATE`, `SYSTEM`,
 * `ADAPTER`, `LICENSE`, `MESSAGE`, `RENDERER`, or `PARSER`, else `false`.
 *
 * # Panics & Invariants
 * Pure zero-allocation ASCII matcher; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1701 | Tryte5 244/0xF4 Rollback]` (`DIAG_LANG_MODELFILE_FROM_OR_SYNTAX`).
 */                                                                                                                  // | || [B.1] DOC_INS   ||
#[must_use]                                                                                                          // | || [B.1] MU_INS    ||
pub fn is_known_modelfile_instruction(verb: &str) -> bool {                                                          // | || [B.1] FN_INS    ||
    const VERBS: [&str; 9] = [                                                                                       // | || [B.1] INS_V0    ||
        "FROM", "PARAMETER", "TEMPLATE", "SYSTEM", "ADAPTER", "LICENSE", "MESSAGE", "RENDERER",                      // | || [B.1] INS_V1    ||
        "PARSER",                                                                                                    // | || [B.1] INS_V2    ||
    ];                                                                                                               // | || [B.1] INS_VE    ||
    VERBS.iter().any(|v| verb.eq_ignore_ascii_case(v))                                                             // ==| || [B.1] INS_RET   ||
}                                                                                                                    // | || [B.1] FN_INSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]------------------------------------------+ || [B.2] GATE      ||
// || | DOC: WHAT - Exposes `eval_modelfile_types_status` evaluating Rev 5 and readiness into `ModelfileLeafStatus`.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Checks `FRAMEWORK_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.2.1] EVAL    ||
// || | - - [ Group B.2.1.a: `eval_modelfile_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Evaluates [`ModelfileLeafStatus`] for `modelfile::types` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when open-border wall and directive predicates passed self-check.
 *
 * # Returns
 * - [`ModelfileLeafStatus::Halt`] (`-2`) if `FRAMEWORK_SEALED != 1` or `rev != 5`.
 * - [`ModelfileLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`ModelfileLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_modelfile_types_status(rev: u32, ready: bool) -> ModelfileLeafStatus {                             // | || [B.2] FN_EV     ||
    if FRAMEWORK_SEALED != 1 || rev != MODELFILE_TYPES_INTERFACE_REV { ModelfileLeafStatus::Halt }                   // | || [B.2] EV_H      ||
    else if !ready { ModelfileLeafStatus::Rollback }                                                                 // | || [B.2] EV_R      ||
    else { ModelfileLeafStatus::Proceed }                                                                          // ==| || [B.2] EV_P      ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.3] WHY       ||
// ||   : For Everyday Builders: Keeps local Ollama Modelfiles wall-free with valid top-level instructions.             : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `has_modelfile_closed_wall` and `is_known_modelfile_instruction`     : || [B.3] INTERMED  ||
// ||   :   cleanly for `modelfile::scan` and `modelfile::verify`.                                                      : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x01`) handing pure Modelfile guards          : || [B.3] ENGINE    ||
// ||   :   downward with zero report mutation (`no_leak=true`).                                                        : || [B.3] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.3] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=2 | groups=2                                               : || [B.3] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Modelfile Types 4x4 Bench          | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 8 compile-time calipers locking Rung 6, Rev 5, DAR codes & 12B/16B PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `modelfile_types_self_audit()` verifying wall guard & Ollama verbs.          | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `modelfile_types_triad_gate(rev)` + `DAR_MAP` escalation ledger (`1701..04`).| || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving wall/verb guards, DAR & `0x01`.          | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `modelfile_types_proof_sheet()` (1x eval -> `0x01` baton).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `FRAMEWORK_SEALED == 1`, Rev 5, baton `0x01`, `100` cols, DAR `1701..1704` & POD sizes.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any ABI pin, enum size, or DAR code drifts.                        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Eight zero-cost `const _: () = assert!(...)` assertions verified before runtime.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, DAR Code & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Eight Zero-Cost Compile-Time Modelfile Types Calipers ] - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(FRAMEWORK_SEALED == 1 && MODELFILE_MAX_LINE_COLS == 100);                                    // ==| || [A.1] FW_PIN    ||
const _: () = assert!(MODELFILE_TYPES_INTERFACE_REV == 5 && MODELFILE_TYPES_BATON_BIT == 0x01);                    // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!MODELFILE_TYPES_MODULE_ID.is_empty() && !MODELFILE_AUDITOR_ID.is_empty());                  // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_MODELFILE_FROM_OR_SYNTAX.subcode == 1701);                                         // ==| || [A.1] D1701_PIN ||
const _: () = assert!(                                                                                               // | || [A.1] D1702_0   ||
    DIAG_LANG_MODELFILE_BORDER_OR_WIDTH.subcode == 1702                                                              // | || [A.1] D1702_1   ||
        && DIAG_LANG_MODELFILE_CHASSIS_OR_DOC_WARN.subcode == 1703                                                   // | || [A.1] D1703_1   ||
        && DIAG_LANG_MODELFILE_SELF_AUDIT_HALT.subcode == 1704,                                                      // | || [A.1] D1704_1   ||
);                                                                                                                 // ==| || [A.1] D1704_E   ||
const _: () = assert!(core::mem::size_of::<ModelfileLeafStatus>() == 1);                                           // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<ModelfileTypesFlightCard>() == 12);                                     // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<ModelfileTypesProofSheet>() == 16);                                     // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies open-border wall guard and Ollama Modelfile directive whitelist in memory.                 | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Modelfile lexical primitives stay sound before `modelfile::scan` runs.                    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `modelfile_types_self_audit()` returning static `E-LANG-1704` messages on drift.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `modelfile_types_self_audit` Probe ([MIN/REQ]) ]----------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `modelfile_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `modelfile::types` lexical guards.
 *
 * # Arguments
 * None (validates compiled open-border wall and Ollama directive predicates in memory).
 *
 * # Returns
 * `Ok(())` when all lexical helpers match Modelfile Wing-7B invariants.
 *
 * # Errors
 * Returns a static `[E-LANG-1704]` reason if any helper drifts.
 *
 * # Panics & Invariants
 * Never panics and never touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt]`: Emitted on any leaf invariant drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn modelfile_types_self_audit() -> Result<(), &'static str> {                                                    // | || [A.2] FN_SA     ||
    if !has_modelfile_closed_wall("# || closed wall ||")                                                             // | || [A.2] SA_C1A    ||
        || has_modelfile_closed_wall("# zero closed `||` walls")                                                     // | || [A.2] SA_C1B    ||
    {                                                                                                                // | || [A.2] SA_C1C    ||
        return Err("[E-LANG-1704] modelfile::types self-audit failed: wall guard drifted");                          // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    if !is_known_modelfile_instruction("FROM") || !is_known_modelfile_instruction("parameter")                       // | || [A.2] SA_C2A    ||
        || is_known_modelfile_instruction("RUN")                                                                     // | || [A.2] SA_C2B    ||
    {                                                                                                                // | || [A.2] SA_C2C    ||
        return Err("[E-LANG-1704] modelfile::types self-audit failed: directive guard drifted");                     // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `modelfile_types_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_LANG_MODELFILE_*`.              | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x01`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `modelfile_types_self_audit()` then `eval_modelfile_types_status(rev, true)`.                 | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `modelfile_types_triad_gate` & O(1) DAR Fault Map ([STD]) ]---------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `modelfile_types_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `modelfile::types` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`ModelfileLeafStatus::Proceed`] when self-audit passes at Rev 5, else `Halt`.
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-1704 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn modelfile_types_triad_gate(rev: u32) -> ModelfileLeafStatus {                                                 // | || [A.3] FN_TG     ||
    if modelfile_types_self_audit().is_err() { return ModelfileLeafStatus::Halt; }                                   // | || [A.3] TG_SA     ||
    eval_modelfile_types_status(rev, true)                                                                         // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Suite | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies wall guard, Ollama directive whitelist, triad gate & `0x01` baton commit.                  | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `modelfile::types` lexical invariants hold under `cargo test --lib`.               | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `modelfile::types` Unit Suite ([STD]) ]----------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying open-border beams & official Ollama verbs.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when open-border comments and `FROM`/`PARAMETER`/`SYSTEM` verbs pass cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!` on lexical drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` classification for Ollama Modelfile syntax.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_modelfile_types_sec1_always_pass_verbs() {                                                               // | || [A.4] T1_FN     ||
        let hdr = "# ===[ BLOCK 1: METADATA ]=== tag::block-1-metadata[]";                                           // | || [A.4] T1_A1A    ||
        assert!(!has_modelfile_closed_wall(hdr));                                                                    // | || [A.4] T1_A1     ||
        assert!(is_known_modelfile_instruction("FROM") && is_known_modelfile_instruction("SYSTEM"));                 // | || [A.4] T1_A2     ||
        assert!(                                                                                                     // | || [A.4] T1_A3A    ||
            is_known_modelfile_instruction("TEMPLATE") && is_known_modelfile_instruction("MESSAGE"),                 // | || [A.4] T1_A3     ||
        );                                                                                                           // | || [A.4] T1_A3E    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test catching closed walls & invalid Dockerfile verbs.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when closed Option A walls and non-Ollama verbs (`RUN`/`COPY`) are caught accurately.
     *
     * # Panics & Invariants
     * Panics via `assert!` if either defect escapes.
     *
     * # Diagnostic & DAR Codes
     * Exercises `[E-LANG-1701]` and `[E-LANG-1702]` detection primitives.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_modelfile_types_sec2_never_fail_walls_and_verbs() {                                                      // | || [A.4] T2_FN     ||
        assert!(has_modelfile_closed_wall("# +=======================================+"));                           // | || [A.4] T2_A1     ||
        assert!(has_modelfile_closed_wall("FROM gemma4:e4b # | || [O.1] TAG ||"));                                   // | || [A.4] T2_A2     ||
        assert!(!is_known_modelfile_instruction("RUN") && !is_known_modelfile_instruction("COPY"));                  // | || [A.4] T2_A3     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test checking triad gate & fail-closed status evaluation.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when Rev 5 proceeds and bad revision halts fail-closed.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` on status drift.
     *
     * # Diagnostic & DAR Codes
     * Locks `[E-LANG-1704 | Tryte5 243/0xF3 Halt]` fail-closed status mapping.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_modelfile_types_sec3_invariants_triad_gate() {                                                           // | || [A.4] T3_FN     ||
        assert_eq!(modelfile_types_triad_gate(5), ModelfileLeafStatus::Proceed);                                     // | || [A.4] T3_A1     ||
        assert_eq!(modelfile_types_triad_gate(0), ModelfileLeafStatus::Halt);                                        // | || [A.4] T3_A2     ||
        assert_eq!(eval_modelfile_types_status(5, false), ModelfileLeafStatus::Rollback);                            // | || [A.4] T3_A3     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `modelfile_types_proof_sheet` packs `0x01` and `commit_modelfile_types_baton` ok.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-LANG-1704 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_modelfile_types_sec4_emergence_proof_sheet_and_commit() {                                                // | || [A.4] T4_FN     ||
        let ps = modelfile_types_proof_sheet();                                                                      // | || [A.4] T4_PS     ||
        let card = modelfile_types_flight_card();                                                                    // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_modelfile_types_ready());                                                                         // | || [A.4] T4_RD     ||
        assert_eq!(commit_modelfile_types_baton(&card), Ok(MODELFILE_TYPES_BATON_BIT));                              // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `ModelfileTypesProofSheet` evaluating Sec 1..4 once (`1x`) & releasing `0x01`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `modelfile/mod.rs` verify `modelfile::types` in O(1) without cascading re-evaluations.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `modelfile_types_flight_card` and `is_modelfile_types_ready`.                | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `modelfile_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `modelfile::types` criteria once (`1x`) and synthesizes a 16-byte
 * [`ModelfileTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates downward `FRAMEWORK_SEALED` and [`modelfile_types_self_audit`] once).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`ModelfileTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 1704` (`[E-LANG-1704 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn modelfile_types_proof_sheet() -> ModelfileTypesProofSheet {                                                   // | || [A.5] FN_PS     ||
    let s1: i8 = if FRAMEWORK_SEALED == 1 && MODELFILE_TYPES_INTERFACE_REV == 5 { 1 } else { -2 };                   // | || [A.5] PS_S1     ||
    let s2: i8 = if modelfile_types_self_audit().is_ok() { 1 } else { -2 };                                          // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_modelfile_types_status(MODELFILE_TYPES_INTERFACE_REV, true) as i8                                       // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && MODELFILE_TYPES_SEALED == 1 { s3 } else { -2 };                            // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 1704 } else { 0 };                                                                    // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (MODELFILE_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                        // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    ModelfileTypesProofSheet {                                                                                       // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves Modelfile wall and verb checks work cleanly before creating local models.       : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 8 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Modelfile types leaf (`0x01`) `rust_audit.lib` bench releasing  : || [A.6] ENGINE    ||
// ||   :   `0x01` strictly when downward `FRAMEWORK_SEALED == 1` and lexical checks hold (`no_leak=true`).             : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `modelfile_types_flight_card` & `is_modelfile_types_ready`.                | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_modelfile_types_rail` & `project_modelfile_types_tryte5`.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `MODELFILE_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).         | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_modelfile_types` & `commit_modelfile_types_baton`.             | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `ModelfileTypesFlightCard` via 1x `modelfile_types_proof_sheet` & exposes ready.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `modelfile_types_flight_card` & `is_modelfile_types_ready` ([MIN/REQ]) ]--------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes 12B [`ModelfileTypesFlightCard`] by evaluating [`modelfile_types_proof_sheet`] once.
 *
 * # Arguments
 * None (evaluates Block 4 `modelfile_types_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`ModelfileTypesFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 1`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x01`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 1704` (`[E-LANG-1704 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn modelfile_types_flight_card() -> ModelfileTypesFlightCard {                                                   // | || [C.1] FN_FC     ||
    let ps = modelfile_types_proof_sheet();                                                                          // | || [C.1] FC_PS     ||
    ModelfileTypesFlightCard {                                                                                       // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { MODELFILE_TYPES_BATON_BIT } else { 0 },                                // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 1,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `modelfile::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `modelfile_types_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-1704 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_modelfile_types_ready() -> bool { modelfile_types_proof_sheet().earned_baton != 0 }                      // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ModelfileTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.        | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Modelfile types telemetry aligned with Track 0 Tryte5 (`243..246`) & Double-Rails.    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_modelfile_types_rail` & `project_modelfile_types_tryte5` ] - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`ModelfileTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`ModelfileTypesFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-1704 | Tryte5 243/0xF3 Halt]`, `-1` -> `ROLLBACK`, `+1` -> `PROCEED`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_modelfile_types_rail(card: &ModelfileTypesFlightCard) -> &'static str {                         // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`ModelfileTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`ModelfileTypesFlightCard`].
 *
 * # Returns
 * `246` (`Proceed`), `245` (`Await`), `244` (`Rollback`), or `243` (`Halt`).
 *
 * # Panics & Invariants
 * Pure `const fn` grounded on `Tryte5Trunk::as_u8`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to Track 0 Tryte5 sentinels (`243/0xF3 Halt` through `246/0xF6 Proceed`).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_modelfile_types_tryte5(card: &ModelfileTypesFlightCard) -> u8 {                                 // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt.as_u8() }                                      // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::Rollback.as_u8() }                                                    // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await.as_u8() }                                                        // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed.as_u8() }                                                                          // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `MODELFILE_TYPES_SEALED = 1` for `scan`, `verify`, `mod`.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `modelfile/` without recursive runtime audits.| || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified downstream in `A.1`.                    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `MODELFILE_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `modelfile::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify POD sizes and DAR pins.
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-1704 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const MODELFILE_TYPES_SEALED: u32 = 1;                                                                         // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `MODELFILE_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_modelfile_types` pure predicate gating `commit_modelfile_types_baton`.                  | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_modelfile_types` & `commit_modelfile_types_baton` ] - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`ModelfileTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x01`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 1`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_modelfile_types_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-1704 | Tryte5 243/0xF3 Halt]` in [`commit_modelfile_types_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_modelfile_types(card: &ModelfileTypesFlightCard) -> bool {                                   // | || [C.4] FN_CAN    ||
    MODELFILE_TYPES_SEALED == 1 && card.baton_mask == MODELFILE_TYPES_BATON_BIT                                      // | || [C.4] CAN_1     ||
        && card.dar_code == 0 && card.macro_cpi > 0 && card.micro_si >= 0                                            // | || [C.4] CAN_2A    ||
        && card.leaf_index == 1 && card.reserved == 0                                                              // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_modelfile_types`] before releasing `MODELFILE_TYPES_BATON_BIT`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`ModelfileTypesFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(MODELFILE_TYPES_BATON_BIT)` (`0x01`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-1704")` whenever [`can_commit_modelfile_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-1704 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_MODELFILE_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_modelfile_types_baton(                                                                           // | || [C.4] FN_CMT0   ||
    card: &ModelfileTypesFlightCard,                                                                                 // | || [C.4] FN_CMT1   ||
) -> Result<u32, &'static str> {                                                                                     // | || [C.4] FN_CMT    ||
    if can_commit_modelfile_types(card) {                                                                            // | || [C.4] CMT_IF    ||
        Ok(MODELFILE_TYPES_BATON_BIT)                                                                                // | || [C.4] CMT_OK    ||
    } else {                                                                                                         // | || [C.4] CMT_EL    ||
        Err("E-LANG-1704")                                                                                           // | || [C.4] CMT_ER    ||
    }                                                                                                              // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes Ollama Modelfile safety types cleanly under structured DAR tickets.             : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `ModelfileScanOutcome`, wall/verb guards & `0x01` baton seal.            : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Modelfile types (`0x01`) leaf closing with 12B/16B PODs & seal. : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Modelfile types, guards & self-audit clear `0x01` baton cleanly.           : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory chassis notes rest calmly at `0:AWAIT`.                           : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Wall or directive defect routes under `E-LANG-1701..1702`.                 : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Interlock or self-audit trip stops fail-closed (`E-LANG-1704`).            : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Romans 15:7 (open:WEB) [C116.130[00+00]]                                                 : || [C.5] 3RD_KEY   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+