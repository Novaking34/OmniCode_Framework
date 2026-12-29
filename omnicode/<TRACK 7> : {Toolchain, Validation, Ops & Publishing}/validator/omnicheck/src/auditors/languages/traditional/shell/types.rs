// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7B Shell Auditor Types Leaf        | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/auditors/languages/traditional/shell/types.rs                            | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional.shell.types                   | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck.auditors.languages.traditional.shell                                  | || [M.2] GROUP     ||
// || | @layer         Track 7 Wing 7B (`0x0100`) - POSIX/Bash Shell Auditor Types, Dialects & DAR Constants (`0x01`)   | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck` Wing 7B Shell Capsule)                        | || [M.4] SYSTEM    ||
// || | @role          Define Shell Auditor Identity, POSIX/Bash Dialect Modes, Scan PODs & `DIAG_LANG_SHELL_*` Codes   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Wing-7B Shell Types Leaf)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) stack POD contracts & `16B` Proof Sheet across POSIX/Bash runners and setup scripts         | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (types) | IDEAL=POSIX sh + Bash | MAX=All Runners & Cloud Scripts      | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: shell/mod.rs | below: Rungs 1..6 (`0x007F`) | out: shell/scan.rs, shell/verify.rs        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strict downward DAG over Rungs 1..6 (`0x007F`); zero sibling language imports.                | || [M.6] INVAR 2   ||
// || |                3. Pins `SHELL_AUDITOR_ID`, `ShellDialect`, `ShellScanOutcome`, and `DIAG_LANG_SHELL_0901..0904`.| || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Corinthians 14:2                                                                             : || [Z:-1] KJV (0)  ||
// ||   :   "For he that speaketh in an unknown tongue speaketh not unto men, but unto God: for no man understandeth    : || [Z:-1] KJV_TXT  ||
// ||   :    him; howbeit in the spirit he speaketh mysteries."                                                         : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Revelation 13:7                                                                                : || [Z:-1] WEB (+1) ||
// ||   :   "It was given to him to make war with the saints, and to overcome them. Authority over every tribe, people, : || [Z:-1] WEB_TXT  ||
// ||   :    language, and nation was given to him."                                                                    : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C118.6[---+-]] (1 Corinthians 14:2) | [C127.54[-+---]] (Revelation 13:7) dual-witness anchor  : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clear shell dialect types keep thin POSIX/Bash launchers strict, readable, and Python-free     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:34a76df0c81bc70bbd898f6c:9fceec483f4ec206dbc667ba7c71d1de787051181df7edaa      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Names the plain rules for workspace shell scripts -- Line-1 shebang, fail-fast       : || [M.8] HUMAN     ||
// ||   :     `set -eu` strict mode, zero hidden Python calls, and clear `#`-framed documentation blocks.               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `SHELL_AUDITOR_ID`, `ShellDialect`, `ShellScanOutcome`, and        : || [M.8] INTERMED  ||
// ||   :     forbidden Python token tables shared cleanly between `shell::scan` and `shell::verify`.                   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Wing-7B Shell types leaf (`0x01`) binding `DIAG_LANG_SHELL_*`         : || [M.8] ENGINE    ||
// ||   :     (`0901..0904`), 12B FlightCard & 16B ProofSheet PODs strictly downward over Rungs `1..6` (`0x007F`).      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, POSIX/Bash shell taxonomy, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.  : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Shell Types & PODs                | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | [O.1] Module Doc | [O.2] Imports | [O.3] Pins | [O.4] PODs | [O.5] Model | [O.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: OPENING INDEX (class=rust_opening.lib | O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------------+ || [REQ] O.0 INDEX ||
// || | - [O.1] [MIN/REQ] Module Docstring : Closed `/*! ... */` multi-line crate header for `shell::types`.            | || [O.0] ITEM_1    ||
// || | - [O.2] [MIN/REQ] Downward Imports : Rung 1..6 sealed constants & `DIAG_LANG_SHELL_*` presets.                  | || [O.0] ITEM_2    ||
// || | - [O.3] [MIN/REQ] Static Pins      : `SHELL_TYPES_INTERFACE_REV`, `SHELL_TYPES_BATON_BIT` (`0x01`) & IDs.       | || [O.0] ITEM_3    ||
// || | - [O.4] [STD]     Ontology & PODs  : `ShellLeafStatus`, `ShellScriptClass`, `ShellScanOutcome` & 12B/16B PODs.  | || [O.0] ITEM_4    ||
// || | - [O.5] [STD]     Mental Model     : Tri-Audience summary explaining POSIX/Bash Class A/B script taxonomy.      | || [O.0] ITEM_5    ||
// || | - [O.6] [STD]     Intake Posture   : `@intake_posture` gate locking Hemisphere X before Block 3 executes.       | || [O.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation Standard | Z=0 DOCSTRING ]--------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Publishes closed multi-line `/*! ... */` rustdoc for `traditional::shell::types`.                   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps crate-level rustdoc clean under `RUSTDOCFLAGS="-D warnings"` with zero right-rail bleed.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed inner doc comment naming Class A/B shells, DAR codes (`0901..0904`), and Option A bounds.    | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Module Documentation ([MIN/REQ]) ]----------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: `shell::types` Crate Module Docstring ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Taxonomy, Class A/B script classifier, lexical guards, scan outcome carrier, and C-ABI PODs
 * for the Wing-7B POSIX/Bash Shell (`.sh`) auditor capsule (`traditional::shell::types`, `0x01`).
 *
 * # Purpose
 * Isolates pure shell auditing structures (`ShellLeafStatus`, `ShellScriptClass`,
 * `ShellScanOutcome`), `SHELL_AUDITOR_ID`, quote-safe Python/shebang/function-header helpers,
 * and fixed 12B/16B POD records from scanning (`shell::scan`) and policy emission
 * (`shell::verify`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0901 | Tryte5 244/0xF4 Rollback]`: Missing/invalid Line-1 shebang or strict mode.
 * - `[E-LANG-0902 | Tryte5 244/0xF4 Rollback]`: Active Python call in durable shell script.
 * - `[W-LANG-0903 | Tryte5 245/0xF5 Await]`: Advisory shell function docblock warning.
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Self-audit or Commit Law failure.
 */                                                                                                                  // | || [O.1] MOD_DOCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Approved Downward Crate Imports | Z=0 IMPORTS ]--------------------------------------------------------+ || [O.2] IMPORTS   ||
// || | DOC: WHAT - Imports Rung-1 `Tryte5Trunk` + `DIAG_LANG_SHELL_*` presets and Rung-6 `FRAMEWORK_SEALED`.           | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces strict downward DAG flow into Wing 7B with zero upward or lateral imports.                 | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports only (`zero_deps`, zero glob imports).                                       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Approved Downward Crate Imports ([MIN/REQ]) ]------------------------------------------------------ | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Rung 1..6 Types & `DIAG_LANG_SHELL_*` Imports ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
pub use crate::error::{                                                                                              // | || [O.2] USE_ER0   ||
    DIAG_LANG_SHELL_DOCBLOCK_WARN, DIAG_LANG_SHELL_PYTHON_FORBIDDEN,                                                 // | || [O.2] USE_ER1   ||
    DIAG_LANG_SHELL_SELF_AUDIT_HALT, DIAG_LANG_SHELL_SHEBANG_OR_STRICT, Tryte5Trunk,                                 // | || [O.2] USE_ER2   ||
};                                                                                                                   // | || [O.2] USE_ERE   ||
use crate::auditors::framework::FRAMEWORK_SEALED;                                                                    // | || [O.2] USE_FW    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Revision, Leaf Baton & Module Identity Pins | Z=0 CONSTANTS ]--------------------------------+ || [O.3] PINS      ||
// || | DOC: WHAT - Locks Rev 5, leaf baton `0x01`, `SHELL_AUDITOR_ID`, and `SHELL_TYPES_MODULE_ID`.                    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Wing-7B Shell capsule identity and static ABI calipers in Block 4 `A.1`.                    | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified by `const _: () = assert!(...)` in Block 4 `A.1`.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Immutable Revision, Leaf Baton & Module Identifiers ([MIN/REQ]) ]---------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Rev 5, Baton `0x01` & Module Identity Constants ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Immutable interface revision pin for `traditional::shell::types` (`Rev 5`).
 *
 * # Value & Invariants
 * Fixed at `5`; mismatch halts [`eval_shell_types_status`] fail-closed.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on revision drift.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const SHELL_TYPES_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Earned intra-capsule baton bit for `traditional::shell::types` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0x01` rolled by `shell/mod.rs` into capsule mask `0x07`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Withheld if proof fails.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const SHELL_TYPES_BATON_BIT: u32 = 0x01;                                                                       // ==| || [PIN] BIT=0x01  ||
/**
 * Canonical dot-separated identifier for the POSIX/Bash shell script auditor.
 *
 * # Value & Invariants
 * Published to `traditional::TRADITIONAL_AUDITORS` and Track 7 CLI registry consumers.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Pinned non-empty in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_AID   ||
pub const SHELL_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.shell";                           // ==| || [PIN] AUD_ID    ||
/**
 * Canonical dot-separated module identity constant for `shell::types` matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Published to `shell/mod.rs` submodule roster and verified non-empty in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Empty ID fails leaf commit gate.
 */                                                                                                                  // | || [O.3] DOC_MID   ||
pub const SHELL_TYPES_MODULE_ID: &str =                                                                              // | || [O.3] MID_DEF   ||
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional.shell.types";                              // ==| || [PIN] MOD_ID    ||
/**
 * Bounded list of approved POSIX/Bash Line-1 bare shebang prefixes for OmniCode `.sh` scripts.
 *
 * # Value & Invariants
 * Enforces portable POSIX (`#!/bin/sh`, `#!/usr/bin/env sh`) and Bash (`#!/usr/bin/env bash`,
 * `#!/bin/bash`) launchers while rejecting Python or exotic interpreters.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0901 | Tryte5 244/0xF4 Rollback]`: Non-matching shebang fails verification.
 */                                                                                                                  // | || [O.3] DOC_SHB   ||
pub const ALLOWED_SHELL_SHEBANGS: [&str; 4] = [                                                                      // | || [O.3] SHB_DEF   ||
    "#!/bin/sh", "#!/usr/bin/env sh", "#!/usr/bin/env bash", "#!/bin/bash",                                          // | || [O.3] SHB_1     ||
];                                                                                                                 // ==| || [O.3] SHB_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Shell Script Class, Scan Outcome & C-ABI POD Ontology | Z=0 ONTOLOGY ]---------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ShellLeafStatus`, `ShellScriptClass`, `ShellScanOutcome` & 12B/16B PODs.                   | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Keeps pure shell lexical scanning cleanly decoupled from `CheckReport` mutation in `shell::verify`. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]`/`#[repr(u8)]` enums + `#[repr(C)]` 12B/16B PODs verified in Block 4 `A.1`.            | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: T4 Status, Class A/B Enum, Scan Outcome & POD Records ([STD]) ]------------------------------------ | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: Status Enum, Class A/B, Scan Carrier & 12B/16B PODs ] - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for `traditional::shell` leaf self-audits and proof sheets (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All leaf invariants verified cleanly.
 * - `Await (0)`: Standby or partial observation awaiting completion.
 * - `Rollback (-1)`: Recoverable shell policy or structure failure.
 * - `Halt (-2)`: Hard ABI caliper or self-audit invariant tripwire.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Hard tripwire status `-2`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum ShellLeafStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /**
     * Nominal `+1:PROCEED` leaf verdict: all checks passed cleanly.
     */                                                                                                              // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /**
     * Balanced `0:AWAIT` leaf verdict: standby or partial state resting cleanly.
     */                                                                                                              // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /**
     * Reject `-1:ROLLBACK` leaf verdict: recoverable shell rule fault isolated.
     */                                                                                                              // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /**
     * Fail-closed `NULL:HALT` leaf verdict (`-2`): hard invariant tripwire tripped.
     */                                                                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Option A living-schema class distinguishing Class A operational scripts from Class B runners.
 *
 * # Variants
 * - `Script`: Class A standalone operational POSIX/Bash script (`shell_<blk>.script`).
 * - `Runner`: Class B zero-binary launcher (`shell_<blk>.runner`, `zero_repo_bins=true`).
 *
 * # ABI & Memory Layout
 * `#[repr(u8)]` (`1` byte, alignment `1`), pinned in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0901 | Tryte5 244/0xF4 Rollback]`: Drives strict-mode & shebang class expectations.
 */                                                                                                                  // | || [O.4] DOC_CLS   ||
#[repr(u8)]                                                                                                          // | || [O.4] CLS_REPR  ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] CLS_DRV   ||
pub enum ShellScriptClass {                                                                                          // | || [O.4] CLS_DEF   ||
    /**
     * Class A operational shell script (`shell_<blk>.script`).
     */                                                                                                              // | || [O.4] CLS_D1    ||
    Script = 0,                                                                                                      // | || [O.4] CLS_SCR   ||
    /**
     * Class B zero-binary Go/tool runner (`shell_<blk>.runner`).
     */                                                                                                              // | || [O.4] CLS_D2    ||
    Runner = 1,                                                                                                      // | || [O.4] CLS_RUN   ||
}                                                                                                                    // | || [O.4] CLS_END   ||
/**
 * Complete read-only shell structural scan findings emitted by `shell::scan` for `shell::verify`.
 *
 * # Fields
 * - `script_class`: Classified [`ShellScriptClass`] (`Script` or `Runner`).
 * - `has_shebang`: `true` when Line 1 starts with `#!`.
 * - `shebang_valid`: `true` when Line 1 matches [`ALLOWED_SHELL_SHEBANGS`] cleanly.
 * - `shebang_over_100`: `true` when Line-1 shebang exceeds 100 columns.
 * - `has_strict_mode`: `true` when `set -euo pipefail`, `set -eu`, or `set -e` + `set -u` appear.
 * - `python_lines`: 1-based line numbers containing unquoted, active `python`/`python3` commands.
 * - `undoc_fn_lines`: `(line_no, fn_name)` shell functions missing a preceding `#` docblock.
 *
 * # Invariants
 * Pure read-only observation carrier with zero side effects on `CheckReport`.
 *
 * # Diagnostic & DAR Codes
 * Mapped by `shell::verify` onto `DIAG_LANG_SHELL_SHEBANG_OR_STRICT` (`0901`),
 * `DIAG_LANG_SHELL_PYTHON_FORBIDDEN` (`0902`), and `DIAG_LANG_SHELL_DOCBLOCK_WARN` (`0903`).
 */                                                                                                                  // | || [O.4] DOC_SCO   ||
#[derive(Clone, Debug, PartialEq, Eq)]                                                                               // | || [O.4] SCO_DRV   ||
pub struct ShellScanOutcome {                                                                                        // | || [O.4] SCO_DEF   ||
    /**
     * Classified Option A shell script class (`Script` vs `Runner`).
     */                                                                                                              // | || [O.4] SCO_F1    ||
    pub script_class: ShellScriptClass,                                                                              // | || [O.4] SCO_CLS   ||
    /**
     * `true` when Line 1 starts with a `#!` shebang prefix.
     */                                                                                                              // | || [O.4] SCO_F2    ||
    pub has_shebang: bool,                                                                                           // | || [O.4] SCO_SHB   ||
    /**
     * `true` when Line 1 matches an approved POSIX/Bash shebang cleanly.
     */                                                                                                              // | || [O.4] SCO_F3    ||
    pub shebang_valid: bool,                                                                                         // | || [O.4] SCO_SV    ||
    /**
     * `true` when Line-1 shebang exceeds the 100-column bare-shebang ceiling.
     */                                                                                                              // | || [O.4] SCO_F4    ||
    pub shebang_over_100: bool,                                                                                      // | || [O.4] SCO_S100  ||
    /**
     * `true` when active code enables strict mode (`set -euo pipefail` or `set -eu`).
     */                                                                                                              // | || [O.4] SCO_F5    ||
    pub has_strict_mode: bool,                                                                                       // | || [O.4] SCO_STR   ||
    /**
     * 1-based line numbers containing active unquoted `python`/`python3` invocations.
     */                                                                                                              // | || [O.4] SCO_F6    ||
    pub python_lines: Vec<usize>,                                                                                    // | || [O.4] SCO_PY    ||
    /**
     * Shell functions missing a preceding `#` docblock line as `(line_no, fn_name)`.
     */                                                                                                              // | || [O.4] SCO_F7    ||
    pub undoc_fn_lines: Vec<(usize, String)>,                                                                        // | || [O.4] SCO_DOC   ||
}                                                                                                                    // | || [O.4] SCO_END   ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD for `shell::types` leaf readiness.
 *
 * # Fields
 * - `baton_mask`: Earned leaf baton (`0x01` when ready, else `0x00`).
 * - `dar_code`: Escalation subcode (`0` clean, `904` halt).
 * - `macro_cpi` / `micro_si`: Double-Rail CPI-SI posture (`+1/0/-1/-2`).
 * - `leaf_index` / `reserved`: Leaf ordinal (`1`) and zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `12` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Emitted on halt card projection.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct ShellTypesFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /**
     * Earned intra-capsule baton bitmask (`0x01` when ready, else `0x00`).
     */                                                                                                              // | || [O.4] FC_F1     ||
    pub baton_mask: u32,                                                                                             // | || [POD] BATON     ||
    /**
     * DAR diagnostic subcode (`0` when clean, `904` on self-audit halt).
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
     * Leaf ordinal inside the Shell capsule (`1` for `types`).
     */                                                                                                              // | || [O.4] FC_F5     ||
    pub leaf_index: u8,                                                                                              // | || [POD] LEAF      ||
    /**
     * Explicit zero alignment tail locking exact 12-byte C-ABI size (`0`).
     */                                                                                                              // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized in `shell::types` Block 4.
 *
 * # Fields
 * - `earned_baton`: Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
 * - `criteria_mask`: 4-bit section pass mask (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `904` (`E-LANG-0904`).
 * - `sec1_verify..sec4_emerge`: Section 1..4 verdicts (`+1/0/-1/-2`).
 * - `validity` / `soundness` / `t4_verdict` / `reserved`: Formal proof summary and zero pad.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]`, exact size `16` bytes, alignment `4`, zero hidden padding.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt | NULL:HALT]`: Non-zero `escalation_code = 904`.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ShellTypesProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /**
     * Earned baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`).
     */                                                                                                              // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /**
     * Four-bit pass mask across Section 1..Section 4 (`0x000F` full pass).
     */                                                                                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /**
     * Zero when clean, else DAR escalation subcode `904` (`E-LANG-0904`).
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
// ||   : For Everyday Builders: Keeps shell launchers safe, portable, strict, and free of hidden Python traps.         : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `ShellScriptClass`, `ShellScanOutcome`, approved shebangs, and       : || [O.5] INTERMED  ||
// ||   :   `DIAG_LANG_SHELL_0901..0904` cleanly for `shell::scan` and `shell::verify`.                                 : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Shell types leaf (`0x01`) downward over Rungs `1..6`            : || [O.5] ENGINE    ||
// ||   :   (`0x007F`), locking 12B/16B `#[repr(C)]` POD layouts inside Static Hemisphere X before Block 3 executes.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Shell Lexical Guards & Status Gate        | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Shebang & Rail | [B.2] Python & Fn Guard | [B.3] Status Gate | [B.4] WHY      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION ]---------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Shebang & Rail     : `is_valid_shell_shebang` & `strip_shell_option_a_rail`.       | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Python & Fn Guard  : `has_active_shell_python_call` & `extract_shell_fn_name`.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [MIN/REQ] Leaf Status Gate   : `eval_shell_types_status` pure T4 selector (`+1/0/-1/-2`).    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate   : Operational Shell types boundary + `@body_contract`.          | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Approved Shebang & Option A Right-Rail Stripper | Z=0 LEXICAL ]-------------------------------+ || [B.1] LEXICAL   ||
// || | DOC: WHAT - Validates Line-1 POSIX/Bash shebangs and strips Option A right comment rails from shell lines.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps active code extraction clean across both bare and Option A 143-col framed `.sh` scripts.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Pure slice checks against `ALLOWED_SHELL_SHEBANGS` and right-hand comment rail markers.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Shebang Predicate & Option A Rail Stripper ([MIN/REQ]) ]------------------------------------------- | || [B.1.1] SHB_FNS ||
// || | - - [ Group B.1.1.a: `is_valid_shell_shebang` & `strip_shell_option_a_rail` ] - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `line` matches one of [`ALLOWED_SHELL_SHEBANGS`] cleanly on Line 1.
 *
 * # Arguments
 * - `line`: First line of a `.sh` script.
 *
 * # Returns
 * `true` when trimmed `line` equals an approved bare POSIX/Bash shebang (with optional `-e`/`-u`
 * flag arguments on `#!/bin/sh` or `#!/bin/bash`), else `false`.
 *
 * # Panics & Invariants
 * Pure slice predicate; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0901 | Tryte5 244/0xF4 Rollback]`: Drives Line-1 shebang validation.
 */                                                                                                                  // | || [B.1] DOC_SHB   ||
#[must_use]                                                                                                          // | || [B.1] MU_SHB    ||
pub fn is_valid_shell_shebang(line: &str) -> bool {                                                                  // | || [B.1] FN_SHB    ||
    let t = line.trim();                                                                                             // | || [B.1] SHB_T     ||
    ALLOWED_SHELL_SHEBANGS.iter().any(|&pfx| {                                                                       // | || [B.1] SHB_ANY   ||
        t == pfx || t.strip_prefix(pfx).is_some_and(|rest| rest.starts_with(' '))                                    // | || [B.1] SHB_CHK   ||
    })                                                                                                             // ==| || [B.1] SHB_RET   ||
}                                                                                                                    // | || [B.1] FN_SHBE   ||
/**
 * Strips Option A right-hand comment rail suffixes from a framed shell line, returning active code.
 *
 * # Arguments
 * - `line`: Raw `.sh` source line (bare or Option A 143-col framed).
 *
 * # Returns
 * Borrowed active-code slice preceding an Option A right-rail marker with trailing spaces trimmed.
 *
 * # Panics & Invariants
 * Pure zero-allocation slice operation; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Supports `[E-LANG-0901]`, `[E-LANG-0902]`, and `[W-LANG-0903]` without right-rail pollution.
 */                                                                                                                  // | || [B.1] DOC_RL    ||
#[must_use]                                                                                                          // | || [B.1] MU_RL     ||
pub fn strip_shell_option_a_rail(line: &str) -> &str {                                                               // | || [B.1] FN_RL     ||
    let cut = line.find("# ==| ||").or_else(|| line.find("# | ||"));                                                 // | || [B.1] RL_CUT    ||
    match cut {                                                                                                      // | || [B.1] RL_MT     ||
        Some(idx) => line[..idx].trim_end(),                                                                         // | || [B.1] RL_S      ||
        None => line.trim_end(),                                                                                     // | || [B.1] RL_N      ||
    }                                                                                                              // ==| || [B.1] RL_RET    ||
}                                                                                                                    // | || [B.1] FN_RLE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Quote-Safe Python Call Guard & Shell Function Extractor | Z=0 GUARDS ]----------------------+ || [B.2] GUARDS    ||
// || | DOC: WHAT - Detects active unquoted `python`/`python3` invocations and extracts shell function names.           | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Enforces the Four-Language Line in the Sand without false positives in comments or quoted strings.  | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Blanks `'...'` and `"..."` literals, trims trailing `#` comments, and inspects active tokens.       | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Quote-Safe Python Guard & Shell Function Name Extractor ([MIN/REQ]) ]------------------------------ | || [B.2.1] GRD_FNS ||
// || | - - [ Group B.2.1.a: `strip_shell_quotes_and_comment`, `has_active_shell_python_call` & `extract_shell_fn` ] -  | || [GRP] B.2.1.a   ||
/**
 * Blanks single/double-quoted string literals and trims unquoted `#` comments on a shell line.
 *
 * # Arguments
 * - `active`: Active shell line slice (after Option A rail stripping).
 *
 * # Returns
 * Owned `String` preserving unquoted command tokens while replacing quoted contents with spaces.
 *
 * # Panics & Invariants
 * Handles backslash escapes inside double quotes cleanly; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0902 | Tryte5 244/0xF4 Rollback]`: Protects Python guard against quoted string noise.
 */                                                                                                                  // | || [B.2] DOC_SQ    ||
#[must_use]                                                                                                          // | || [B.2] MU_SQ     ||
pub fn strip_shell_quotes_and_comment(active: &str) -> String {                                                      // | || [B.2] FN_SQ     ||
    let bytes = active.as_bytes();                                                                                   // | || [B.2] SQ_B      ||
    let mut out = String::with_capacity(active.len());                                                               // | || [B.2] SQ_O      ||
    let mut in_sq = false;                                                                                           // | || [B.2] SQ_S      ||
    let mut in_dq = false;                                                                                           // | || [B.2] SQ_D      ||
    let mut i = 0usize;                                                                                              // | || [B.2] SQ_I      ||
    while i < bytes.len() {                                                                                          // | || [B.2] SQ_WH     ||
        let b = bytes[i];                                                                                            // | || [B.2] SQ_C      ||
        if in_sq {                                                                                                   // | || [B.2] SQ_IS0    ||
            if b == b'\'' { in_sq = false; }                                                                         // | || [B.2] SQ_IS1    ||
            out.push(' ');                                                                                           // | || [B.2] SQ_IS2    ||
            i += 1;                                                                                                  // | || [B.2] SQ_IS3    ||
            continue;                                                                                                // | || [B.2] SQ_IS4    ||
        }                                                                                                            // | || [B.2] SQ_ISE    ||
        if in_dq {                                                                                                   // | || [B.2] SQ_ID0    ||
            if b == b'\\' && i + 1 < bytes.len() { out.push(' '); i += 2; continue; }                                // | || [B.2] SQ_ID1    ||
            if b == b'"' { in_dq = false; }                                                                          // | || [B.2] SQ_ID2    ||
            out.push(' ');                                                                                           // | || [B.2] SQ_ID3    ||
            i += 1;                                                                                                  // | || [B.2] SQ_ID4    ||
            continue;                                                                                                // | || [B.2] SQ_ID5    ||
        }                                                                                                            // | || [B.2] SQ_IDE    ||
        if b == b'#' { break; }                                                                                      // | || [B.2] SQ_CMT    ||
        if b == b'\'' { in_sq = true; out.push(' '); i += 1; continue; }                                             // | || [B.2] SQ_OP1    ||
        if b == b'"' { in_dq = true; out.push(' '); i += 1; continue; }                                              // | || [B.2] SQ_OP2    ||
        if b == b'\\' && i + 1 < bytes.len() { out.push(' '); i += 2; continue; }                                    // | || [B.2] SQ_ESC    ||
        out.push(b as char);                                                                                         // | || [B.2] SQ_PSH    ||
        i += 1;                                                                                                      // | || [B.2] SQ_INC    ||
    }                                                                                                                // | || [B.2] SQ_EWH    ||
    out                                                                                                            // ==| || [B.2] SQ_RET    ||
}                                                                                                                    // | || [B.2] FN_SQE    ||
/**
 * Returns `true` when `active` invokes `python`, `python3`, or `python3.<N>` outside quotes.
 *
 * # Arguments
 * - `active`: Active shell line slice (after Option A rail stripping).
 *
 * # Returns
 * `true` when an unquoted command token (or its path basename) is `python`, `python3`, or
 * `python3.<digit>...`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; safely ignores comments (`#`) and quoted strings (`'python3'` / `"python"`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0902 | Tryte5 244/0xF4 Rollback]` (`DIAG_LANG_SHELL_PYTHON_FORBIDDEN`).
 */                                                                                                                  // | || [B.2] DOC_PY    ||
#[must_use]                                                                                                          // | || [B.2] MU_PY     ||
pub fn has_active_shell_python_call(active: &str) -> bool {                                                          // | || [B.2] FN_PY     ||
    let clean = strip_shell_quotes_and_comment(active);                                                              // | || [B.2] PY_CL     ||
    for raw_tok in clean.split(|c: char| {                                                                           // | || [B.2] PY_FOR    ||
        c.is_ascii_whitespace() || matches!(c, ';' | '&' | '|' | '(' | ')' | '`' | '$')                              // | || [B.2] PY_SEP    ||
    }) {                                                                                                             // | || [B.2] PY_BD     ||
        let base = raw_tok.rsplit('/').next().unwrap_or(raw_tok);                                                    // | || [B.2] PY_BS     ||
        let is_py3x = base                                                                                           // | || [B.2] PY_3X0    ||
            .strip_prefix("python3.")                                                                                // | || [B.2] PY_3X1    ||
            .is_some_and(|r| r.as_bytes().first().is_some_and(u8::is_ascii_digit));                                  // | || [B.2] PY_3X2    ||
        if base == "python" || base == "python3" || is_py3x { return true; }                                         // | || [B.2] PY_HIT    ||
    }                                                                                                                // | || [B.2] PY_EFOR   ||
    false                                                                                                          // ==| || [B.2] PY_RET    ||
}                                                                                                                    // | || [B.2] FN_PYE    ||
/**
 * Extracts a shell function definition name (`name() {` or `function name`) from an active line.
 *
 * # Arguments
 * - `active`: Active shell line slice (after Option A rail stripping).
 *
 * # Returns
 * `Some(fn_name)` when `active` opens a valid POSIX or Bash shell function header, else `None`.
 *
 * # Panics & Invariants
 * Pure slice extractor with zero heap allocation; rejects keyword calls and comments cleanly.
 *
 * # Diagnostic & DAR Codes
 * - `[W-LANG-0903 | Tryte5 245/0xF5 Await]` (`DIAG_LANG_SHELL_DOCBLOCK_WARN`): Drives doc checks.
 */                                                                                                                  // | || [B.2] DOC_FN    ||
#[must_use]                                                                                                          // | || [B.2] MU_FN     ||
pub fn extract_shell_fn_name(active: &str) -> Option<&str> {                                                         // | || [B.2] FN_EXF    ||
    let t = active.trim_start();                                                                                     // | || [B.2] EXF_T     ||
    if t.is_empty() || t.starts_with('#') { return None; }                                                           // | || [B.2] EXF_SK    ||
    let cand = if let Some(rest) = t.strip_prefix("function ") {                                                     // | || [B.2] EXF_KW0   ||
        rest.trim_start().split(|c: char| c.is_ascii_whitespace() || c == '(' || c == '{').next()?                   // | || [B.2] EXF_KW1   ||
    } else {                                                                                                         // | || [B.2] EXF_PR0   ||
        let idx = t.find("()")?;                                                                                     // | || [B.2] EXF_PR0B  ||
        let after = t[idx + 2..].trim_start();                                                                       // | || [B.2] EXF_PR1   ||
        if !after.is_empty() && !after.starts_with('{') { return None; }                                             // | || [B.2] EXF_PR2   ||
        t[..idx].trim_end()                                                                                          // | || [B.2] EXF_PR3   ||
    };                                                                                                               // | || [B.2] EXF_EIF   ||
    let valid = !cand.is_empty()                                                                                     // | || [B.2] EXF_V0    ||
        && cand.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')                                              // | || [B.2] EXF_V1    ||
        && !cand.as_bytes()[0].is_ascii_digit();                                                                     // | || [B.2] EXF_V2    ||
    if valid { Some(cand) } else { None }                                                                          // ==| || [B.2] EXF_RET   ||
}                                                                                                                    // | || [B.2] FN_EXFE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Evaluator | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Exposes `eval_shell_types_status` evaluating Rev 5 and readiness into `ShellLeafStatus`.            | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Section 3 assertions and 16B Proof Sheet synthesis on one pure `const fn`.          | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Checks `FRAMEWORK_SEALED == 1`, `rev == 5`, and `ready` with zero heap allocation.                  | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Pure `const fn` Quad-State Status Evaluator ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_shell_types_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates [`ShellLeafStatus`] for `shell::types` from ABI revision and readiness flag.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 * - `ready`: `true` when shebang, Python, and function-header helpers passed self-check.
 *
 * # Returns
 * - [`ShellLeafStatus::Halt`] (`-2`) if `FRAMEWORK_SEALED != 1` or `rev != 5`.
 * - [`ShellLeafStatus::Rollback`] (`-1`) if `ready` is `false`.
 * - [`ShellLeafStatus::Proceed`] (`+1`) otherwise.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt]`: Maps directly to `Halt (-2)`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_shell_types_status(rev: u32, ready: bool) -> ShellLeafStatus {                                     // | || [B.3] FN_EV     ||
    if FRAMEWORK_SEALED != 1 || rev != SHELL_TYPES_INTERFACE_REV { ShellLeafStatus::Halt }                           // | || [B.3] EV_H      ||
    else if !ready { ShellLeafStatus::Rollback }                                                                     // | || [B.3] EV_R      ||
    else { ShellLeafStatus::Proceed }                                                                              // ==| || [B.3] EV_P      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] WHY       ||
// ||   : For Everyday Builders: Keeps shell shebangs, Python guards, and function headers easy to read and verify.     : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `is_valid_shell_shebang`, `strip_shell_option_a_rail`,               : || [B.4] INTERMED  ||
// ||   :   `has_active_shell_python_call`, and `extract_shell_fn_name` cleanly for `shell::scan` & `shell::verify`.    : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B `rust_body.lib` (`0x01`) handing pure shell lexical guards      : || [B.4] ENGINE    ||
// ||   :   downward with zero report mutation (`no_leak=true`).                                                        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | domain=toolchain | pure=true | no_leak=true | audience=tri               : || [B.4] CONTRACT  ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Shell Types 4x4 Bench              | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Chambers: [A.0] Index | [A.1] Static | [A.2] Self-Audit | [A.3] DAR | [A.4] Tests | [A.5] Proof | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.lib | A.1..A.6 | AUDIT --> CLOSING) | Z=0 INDEX ]------------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1]   [VERIFY]   Always Pass : 8 compile-time calipers locking Rung 6, Rev 5, DAR codes & 12B/16B PODs.     | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `shell_types_self_audit()` verifying shebangs, Python & function parser.     | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    DAR Matrix  : `shell_types_triad_gate(rev)` + `DAR_MAP` escalation ledger (`0901..0904`).  | || [A.0] ITEM_3    ||
// || | - [A.4]   [UNIT]     Tests (1..4): Inline `#[cfg(test)]` suite proving lexical guards, DAR & `0x01` commit.     | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable 16B `shell_types_proof_sheet()` (1x eval -> `0x01` baton).        | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` handoff to Block 5 Closing.             | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 STATIC ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks `FRAMEWORK_SEALED == 1`, Rev 5, baton `0x01`, DAR subcodes `901..904` & 12B/16B PODs.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if any ABI pin, enum size, or DAR code drifts.                        | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Eight zero-cost `const _: () = assert!(...)` assertions verified before runtime.                    | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Interlock, DAR Code & C-ABI Layout Assertions ([MIN/REQ]) ]--------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Eight Zero-Cost Compile-Time Shell Types Calipers ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(FRAMEWORK_SEALED == 1);                                                                      // ==| || [A.1] FW_PIN    ||
const _: () = assert!(SHELL_TYPES_INTERFACE_REV == 5 && SHELL_TYPES_BATON_BIT == 0x01);                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(!SHELL_TYPES_MODULE_ID.is_empty() && !SHELL_AUDITOR_ID.is_empty());                          // ==| || [A.1] ID_PIN    ||
const _: () = assert!(DIAG_LANG_SHELL_SHEBANG_OR_STRICT.subcode == 901);                                           // ==| || [A.1] D901_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] D902_0    ||
    DIAG_LANG_SHELL_PYTHON_FORBIDDEN.subcode == 902                                                                  // | || [A.1] D902_1    ||
        && DIAG_LANG_SHELL_DOCBLOCK_WARN.subcode == 903                                                              // | || [A.1] D903_1    ||
        && DIAG_LANG_SHELL_SELF_AUDIT_HALT.subcode == 904,                                                           // | || [A.1] D904_1    ||
);                                                                                                                 // ==| || [A.1] D904_E    ||
const _: () = assert!(core::mem::size_of::<ShellLeafStatus>() == 1);                                               // ==| || [A.1] ENM_PIN   ||
const _: () = assert!(core::mem::size_of::<ShellTypesFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<ShellTypesProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (In-Memory Self-Audit Probe) | Z=0 VALIDATE ]------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies shebang validation, quote-safe Python guard & function name extraction in memory.          | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Shell lexical primitives stay sound before `shell::scan` inspects scripts.                | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `shell_types_self_audit()` returning static `E-LANG-0904` messages on drift.        | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive `shell_types_self_audit` Probe ([MIN/REQ]) ]--------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `shell_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Runs a non-destructive in-memory self-audit over `shell::types` lexical guards and extractors.
 *
 * # Arguments
 * None (validates compiled shebang, Python guard, and function-header helpers in memory).
 *
 * # Returns
 * `Ok(())` when all lexical helpers match POSIX/Bash Wing-7B invariants.
 *
 * # Errors
 * Returns a static `[E-LANG-0904]` reason if any helper drifts.
 *
 * # Panics & Invariants
 * Never panics and never touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt]`: Emitted on any leaf invariant drift.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn shell_types_self_audit() -> Result<(), &'static str> {                                                        // | || [A.2] FN_SA     ||
    if !is_valid_shell_shebang("#!/bin/sh") || is_valid_shell_shebang("#!/usr/bin/env python3") {                    // | || [A.2] SA_C1     ||
        return Err("[E-LANG-0904] shell::types self-audit failed: shebang validator drifted");                       // | || [A.2] SA_E1     ||
    }                                                                                                                // | || [A.2] SA_C1E    ||
    if has_active_shell_python_call("echo 'python3' # python")                                                       // | || [A.2] SA_C2A    ||
        || !has_active_shell_python_call("env python3.12 run.py")                                                    // | || [A.2] SA_C2B    ||
        || extract_shell_fn_name("run_probe() {") != Some("run_probe")                                               // | || [A.2] SA_C2C    ||
    {                                                                                                                // | || [A.2] SA_C2D    ||
        return Err("[E-LANG-0904] shell::types self-audit failed: python or fn helper drifted");                     // | || [A.2] SA_E2     ||
    }                                                                                                                // | || [A.2] SA_C2E    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate & Tryte5 DAR Ledger | Z=0 TRIAD ]----------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `shell_types_triad_gate(rev)` and pins `DAR_MAP` for `DIAG_LANG_SHELL_*`.                      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) on revision drift or self-audit fault before releasing baton `0x01`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `shell_types_self_audit()` then `eval_shell_types_status(rev, true)`.                         | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `shell_types_triad_gate` & O(1) DAR Fault Map ([STD]) ]-------------------------------------------- | || [A.3.1] TRIAD   ||
// || | - - [ Group A.3.1.a: `shell_types_triad_gate` & O(1) `DAR_MAP` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | DAR_MAP  : A.1=O.3_pins_12B@R20 | A.2=types_self_audit@R10 | A.3=triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
/**
 * Runs the Wing-7B `shell::types` Signal Triad gate for revision `rev`.
 *
 * # Arguments
 * - `rev`: Observed interface revision pin (expected `5`).
 *
 * # Returns
 * [`ShellLeafStatus::Proceed`] when self-audit passes at Rev 5, else [`ShellLeafStatus::Halt`].
 *
 * # Panics & Invariants
 * Fails closed on any self-audit failure or revision mismatch; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-LANG-0904 | Tryte5 243/0xF3 Halt]`: Returned whenever self-audit or revision fails.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn shell_types_triad_gate(rev: u32) -> ShellLeafStatus {                                                         // | || [A.3] FN_TG     ||
    if shell_types_self_audit().is_err() { return ShellLeafStatus::Halt; }                                           // | || [A.3] TG_SA     ||
    eval_shell_types_status(rev, true)                                                                             // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [UNIT] Section 4 - Four-Section Inline Unit Tests | Z=0 UNIT_TESTS ]-----------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies shebangs, Option A rail strip, Python guard, fn names, DAR tags & `0x01` commit.           | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Wing-7B `shell::types` foundation stays green under `cargo test --lib`.                    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]` with zero test leakage outside Block 4.                      | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section `shell::types` Unit Suite ([STD]) ]--------------------------------------------------- | || [A.4.1] SUITE   ||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] CLIPPY    ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    /**
     * Section 1 (`Always Pass`) inline test verifying POSIX/Bash shebangs, rail strip & fns.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when approved shebangs, rail stripping, and POSIX/Bash function headers parse cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` on lexical helper drift.
     *
     * # Diagnostic & DAR Codes
     * Confirms clean `+1:PROCEED` helper behavior without `[E-LANG-0901]` or `[E-LANG-0902]`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn test_shell_types_sec1_always_pass_shebang_rail_and_fns() {                                                    // | || [A.4] T1_FN     ||
        assert!(is_valid_shell_shebang("#!/usr/bin/env bash"));                                                      // | || [A.4] T1_A1     ||
        assert_eq!(strip_shell_option_a_rail("set -eu   # | || [O.2] ST ||"), "set -eu");                            // | || [A.4] T1_A2     ||
        assert_eq!(extract_shell_fn_name("function deploy_app {"), Some("deploy_app"));                              // | || [A.4] T1_A3     ||
        assert_eq!(extract_shell_fn_name("check_all() {"), Some("check_all"));                                       // | || [A.4] T1_A4     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    /**
     * Section 2 (`Never Fail`) inline test catching Python shebang/calls & status gates.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when Python shebang/calls trigger and bad rev / unready return `Halt` / `Rollback`.
     *
     * # Panics & Invariants
     * Panics via `assert!` / `assert_eq!` if fail-closed guards leak.
     *
     * # Diagnostic & DAR Codes
     * Verifies `[E-LANG-0901]`, `[E-LANG-0902]`, and `[E-LANG-0904]` guard paths.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] T2_AT     ||
    fn test_shell_types_sec2_never_fail_python_and_status() {                                                        // | || [A.4] T2_FN     ||
        assert!(!is_valid_shell_shebang("#!/usr/bin/env python3"));                                                  // | || [A.4] T2_A1     ||
        assert!(has_active_shell_python_call("/usr/bin/python3 script.py"));                                         // | || [A.4] T2_A2     ||
        assert!(!has_active_shell_python_call("grep -q \"python3\" file.txt"));                                      // | || [A.4] T2_A3     ||
        assert_eq!(eval_shell_types_status(4, true), ShellLeafStatus::Halt);                                         // | || [A.4] T2_A4     ||
        assert_eq!(eval_shell_types_status(5, false), ShellLeafStatus::Rollback);                                    // | || [A.4] T2_A5     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    /**
     * Section 3 (`Invariants`) inline test verifying DAR tags and `shell_types_self_audit`.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `E-LANG-0901..0904` (with `W-LANG-0903`) tags and triad gate pass cleanly.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on tag or self-audit drift.
     *
     * # Diagnostic & DAR Codes
     * Verifies `E-LANG-0901`, `E-LANG-0902`, `W-LANG-0903`, and `E-LANG-0904` tags cleanly.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] T3_AT     ||
    fn test_shell_types_sec3_invariants_dar_codes_and_self_audit() {                                                 // | || [A.4] T3_FN     ||
        assert_eq!(DIAG_LANG_SHELL_SHEBANG_OR_STRICT.format_tag(), "E-LANG-0901");                                   // | || [A.4] T3_A1     ||
        assert_eq!(DIAG_LANG_SHELL_PYTHON_FORBIDDEN.format_tag(), "E-LANG-0902");                                    // | || [A.4] T3_A2     ||
        assert_eq!(DIAG_LANG_SHELL_DOCBLOCK_WARN.format_tag(), "W-LANG-0903");                                       // | || [A.4] T3_A3     ||
        assert_eq!(DIAG_LANG_SHELL_SELF_AUDIT_HALT.format_tag(), "E-LANG-0904");                                     // | || [A.4] T3_A4     ||
        assert!(shell_types_self_audit().is_ok());                                                                   // | || [A.4] T3_A5     ||
        assert_eq!(shell_types_triad_gate(5), ShellLeafStatus::Proceed);                                             // | || [A.4] T3_A6     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    /**
     * Section 4 (`Emergence`) inline test verifying 16B Proof Sheet, Flight Card & `0x01` commit.
     *
     * # Arguments
     * None (`#[test]` harness entrypoint).
     *
     * # Returns
     * `()` when `shell_types_proof_sheet` packs `0x01` and `commit_shell_types_baton` succeeds.
     *
     * # Panics & Invariants
     * Panics via `assert_eq!` / `assert!` on proof or commit law regression.
     *
     * # Diagnostic & DAR Codes
     * Verifies `+1:PROCEED` `0x01` release without `[E-LANG-0904 | Tryte5 243/0xF3 Halt]`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] T4_AT     ||
    fn test_shell_types_sec4_emergence_proof_sheet_and_commit() {                                                    // | || [A.4] T4_FN     ||
        let ps = shell_types_proof_sheet();                                                                          // | || [A.4] T4_PS     ||
        let card = shell_types_flight_card();                                                                        // | || [A.4] T4_FC     ||
        assert_ne!(ps.earned_baton, 0);                                                                              // | || [A.4] T4_BT     ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MK     ||
        assert!(is_shell_types_ready());                                                                             // | || [A.4] T4_RD     ||
        assert_eq!(commit_shell_types_baton(&card), Ok(SHELL_TYPES_BATON_BIT));                                      // | || [A.4] T4_CM     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]---------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `ShellTypesProofSheet` evaluating Sec 1..Sec 4 once (`1x`) & releasing `0x01`.      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Lets `shell/mod.rs` verify `shell::types` in O(1) without cascading re-evaluations.                 | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Consumed 1x by Block 5 `shell_types_flight_card` and `is_shell_types_ready`.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `shell_types_proof_sheet` & Baton Interlock ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `shell::types` criteria once (`1x`) and synthesizes a 16-byte
 * [`ShellTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates compiled static pins and [`shell_types_self_audit`] in a single pass).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`ShellTypesProofSheet`] packing `earned_baton`, criteria mask,
 * section verdicts, validity, soundness, and escalation subcode.
 *
 * # Panics & Invariants
 * Single-pass zero-heap evaluation consumed once by Block 5 Flight Card builders; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Releases `earned_baton` (`0x01` in high 16 bits) strictly when `validity > 0` and `t4 >= 0`.
 * - Encodes `escalation_code = 904` (`[E-LANG-0904 | Tryte5 243/0xF3 Halt]`) on failure.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn shell_types_proof_sheet() -> ShellTypesProofSheet {                                                           // | || [A.5] FN_PS     ||
    let s1: i8 = if FRAMEWORK_SEALED == 1 && SHELL_TYPES_INTERFACE_REV == 5 { 1 } else { -2 };                       // | || [A.5] PS_S1     ||
    let s2: i8 = if shell_types_self_audit().is_ok() { 1 } else { -2 };                                              // | || [A.5] PS_S2     ||
    let s3: i8 = if s2 == 1 {                                                                                        // | || [A.5] PS_S3A    ||
        eval_shell_types_status(SHELL_TYPES_INTERFACE_REV, true) as i8                                               // | || [A.5] PS_S3B    ||
    } else { -2 };                                                                                                   // | || [A.5] PS_S3E    ||
    let s4: i8 = if s1 == 1 && s2 == 1 && SHELL_TYPES_SEALED == 1 { s3 } else { -2 };                                // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 < 0 { 904 } else { 0 };                                                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 0 {                                                                   // | || [A.5] PS_E0     ||
        (SHELL_TYPES_BATON_BIT << 16) | (u32::from(soundness > 0) << 8) | u32::from(mask)                            // | || [A.5] PS_E1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_EE     ||
    ShellTypesProofSheet {                                                                                           // | || [A.5] PS_RET0   ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_RET1   ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_RET2   ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_RET3   ||
    }                                                                                                              // ==| || [A.5] PS_RETE   ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms shell shebang, Python, and function-header checks stay accurate.              : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Locks 8 compile-time calipers, self-audit, 4 unit tests & 16B Proof Sheet.       : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Shell types leaf (`0x01`) `rust_audit.lib` bench releasing      : || [A.6] ENGINE    ||
// ||   :   `0x01` strictly when helpers and `DIAG_LANG_SHELL_*` subcodes hold (`no_leak=true`).                        : || [A.6] ENGINE+   ||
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
// || | - [C.1] [PLAY]    Readiness & Card : `shell_types_flight_card` & `is_shell_types_ready`.                        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Double-Rail/T5   : `project_shell_types_rail` & `project_shell_types_tryte5`.                 | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Earned Baton     : `SHELL_TYPES_SEALED = 1` & Proof Card reconciliation (`0x01`).             | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_shell_types` & `commit_shell_types_baton`.                     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness states, `@closing_contract` & 3rd key.         | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live Readiness & 12B Flight Card Synthesizer | Z=0 PLAY ]--------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `ShellTypesFlightCard` via 1x `shell_types_proof_sheet` & exposes leaf readiness.   | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: Flight Card reads `ProofSheet` once (`1x`) and maps its verdict onto both rails.  | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning exact 12B POD and boolean readiness predicate.                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `shell_types_flight_card` & `is_shell_types_ready` ([MIN/REQ]) ]----------------------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Flight Card & Readiness Predicate ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`ShellTypesFlightCard`] by evaluating [`shell_types_proof_sheet`]
 * once.
 *
 * # Arguments
 * None (evaluates Block 4 `shell_types_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`ShellTypesFlightCard`] carrying `baton_mask`, `dar_code`,
 * CPI-/SI rails, `leaf_index = 1`, and zero `reserved`.
 *
 * # Panics & Invariants
 * Single-pass zero-heap synthesis avoiding double evaluation of Block 4 checks; never panics.
 *
 * # Diagnostic & DAR Codes
 * - Valid proof -> `baton_mask = 0x01`, `dar_code = 0`, `macro_cpi = +1`, `micro_si = +1`
 * - Self-audit halt -> `dar_code = 904` (`[E-LANG-0904 | Tryte5 243/0xF3 Halt]`)
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn shell_types_flight_card() -> ShellTypesFlightCard {                                                           // | || [C.1] FN_FC     ||
    let ps = shell_types_proof_sheet();                                                                              // | || [C.1] FC_PS     ||
    ShellTypesFlightCard {                                                                                           // | || [C.1] FC_0      ||
        baton_mask: if ps.earned_baton != 0 { SHELL_TYPES_BATON_BIT } else { 0 },                                    // | || [C.1] FC_1      ||
        dar_code: u32::from(ps.escalation_code),                                                                     // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_index: 1,                                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `shell::types` earns its `0x01` leaf baton cleanly.
 *
 * # Arguments
 * None (evaluates `shell_types_proof_sheet()` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Non-destructive readiness check; never panics or writes disk.
 *
 * # Diagnostic & DAR Codes
 * Returns `false` whenever `[E-LANG-0904 | Tryte5 243/0xF3 Halt]` trips in Block 4.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_shell_types_ready() -> bool { shell_types_proof_sheet().earned_baton != 0 }                              // ==| || [C.1] FN_RD     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Double-Rail Label & Tryte5 Sentinel Projectors | Z=0 PROJECT ]-------------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ShellTypesFlightCard` onto CPI-/SI Double-Rail labels & Tryte5 sentinel bytes.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Wing-7B Shell telemetry aligned with Track 0 Tryte5 (`243..246`) & CPI-SI Double-Rail labels. | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` matchers reverse-walking `Closing <-- Audit` over `(macro_cpi, micro_si)`.          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Double-Rail & Tryte5 Projection Functions ([STD]) ]------------------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: `project_shell_types_rail` & `project_shell_types_tryte5` ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
/**
 * Projects [`ShellTypesFlightCard`] onto its CPI-/SI Double-Rail status label.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`ShellTypesFlightCard`].
 *
 * # Returns
 * `"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, or `"TRIPWIRE:HALT"`.
 *
 * # Panics & Invariants
 * Pure `const fn` matching `(card.macro_cpi, card.micro_si)`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps `-2` -> `[E-LANG-0904 | Tryte5 243/0xF3 Halt]`, `-1` ->
 * `[E-LANG-0901 | Tryte5 244/0xF4 Rollback]`, `0` -> `0:AWAIT`, `+1` -> `+1:PROCEED`.
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_shell_types_rail(card: &ShellTypesFlightCard) -> &'static str {                                 // | || [C.2] FN_RL     ||
    match (card.macro_cpi, card.micro_si) {                                                                          // | || [C.2] RL_MT     ||
        (1, 1) => "CLEAR:PROCEED",                                                                                   // | || [C.2] RL_1      ||
        (1, 0) => "CLEAR:AWAIT",                                                                                     // | || [C.2] RL_2      ||
        (_, -1) => "THROW:ROLLBACK",                                                                                 // | || [C.2] RL_3      ||
        _ => "TRIPWIRE:HALT",                                                                                        // | || [C.2] RL_4      ||
    }                                                                                                                // | || [C.2] RL_MTE    ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`ShellTypesFlightCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`ShellTypesFlightCard`].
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
pub const fn project_shell_types_tryte5(card: &ShellTypesFlightCard) -> u8 {                                         // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { crate::error::Tryte5Trunk::Halt.as_u8() }                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { crate::error::Tryte5Trunk::Rollback.as_u8() }                                      // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { crate::error::Tryte5Trunk::Await.as_u8() }                                          // | || [C.2] T5_A      ||
    else { crate::error::Tryte5Trunk::Proceed.as_u8() }                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Earned Leaf Baton Seal (`0x01`) | Z=0 RECORD ]------------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes compile-time sealed baton `SHELL_TYPES_SEALED = 1` consumed by `scan`, `verify` & hub.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Enables O(1) earned-baton interlocking across Wing-7B `shell/` without recursive runtime audits.    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Single `pub const u32` locked by Block 4 `A.5` and verified by `shell::scan` `A.1`.                 | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Compile-Time Earned Baton Lock ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] BATON   ||
// || | - - [ Group C.3.1.a: `SHELL_TYPES_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Compile-time earned baton seal confirming Wing-7B `shell::types` (`0x01`) stands sealed.
 *
 * # Value & Invariants
 * Fixed at `1` after Block 4 static calipers verify POSIX/Bash taxonomy, dialect classifiers,
 * and 12B/16B PODs; read by `shell::scan`, `shell::verify`, and `shell/mod.rs` in O(1).
 *
 * # Diagnostic & DAR Codes
 * Any non-`1` drift halts downstream compile-time assertions and `[E-LANG-0904 | Tryte5 243/0xF3]`.
 */                                                                                                                  // | || [C.3] DOC_SL    ||
pub const SHELL_TYPES_SEALED: u32 = 1;                                                                             // ==| || [PIN] SEALED=1  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Law Gate | Z=0 COMMIT ]---------------------------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Releases `SHELL_TYPES_BATON_BIT` (`0x01`) strictly when `card` clears Commit Law invariants.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Refuses to release a baton when padding, leaf ordinal, or T4 state drifts (`-1`/`-2`).              | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_shell_types` pure predicate gating `commit_shell_types_baton`.                          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Release ([MIN/REQ]) ]------------------------------------------------- | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: `can_commit_shell_types` & `commit_shell_types_baton` ] - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`ShellTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when `baton_mask == 0x01`, `dar_code == 0`, `macro_cpi > 0`,
 * `micro_si >= 0`, `leaf_index == 1`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Pure `const fn` gating [`commit_shell_types_baton`]; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal maps to `[E-LANG-0904 | Tryte5 243/0xF3 Halt]` in [`commit_shell_types_baton`].
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_shell_types(card: &ShellTypesFlightCard) -> bool {                                           // | || [C.4] FN_CAN    ||
    SHELL_TYPES_SEALED == 1 && card.baton_mask == SHELL_TYPES_BATON_BIT && card.dar_code == 0                        // | || [C.4] CAN_1     ||
        && card.macro_cpi > 0 && card.micro_si >= 0 && card.leaf_index == 1 && card.reserved == 0                  // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_shell_types`] before releasing `SHELL_TYPES_BATON_BIT` (`0x01`).
 *
 * # Arguments
 * - `card`: Reference to a 12-byte [`ShellTypesFlightCard`] seeking leaf baton release.
 *
 * # Returns
 * `Ok(SHELL_TYPES_BATON_BIT)` (`0x01`) when all Commit Law invariants pass cleanly.
 *
 * # Errors
 * Returns `Err("E-LANG-0904")` whenever [`can_commit_shell_types`] returns `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` atomic gate with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * Refusal emits `[E-LANG-0904 | Tryte5 243/0xF3 Halt]` (`DIAG_LANG_SHELL_SELF_AUDIT_HALT`).
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_shell_types_baton(card: &ShellTypesFlightCard) -> Result<u32, &'static str> {                    // | || [C.4] FN_CMT    ||
    if can_commit_shell_types(card) { Ok(SHELL_TYPES_BATON_BIT) } else { Err("E-LANG-0904") }                      // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes POSIX/Bash launcher labels cleanly so script checks start on solid ground.      : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes `ShellDialect`, `ShellScanOutcome`, DAR codes & `0x01` baton seal.       : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7B Shell types (`0x01`) leaf closing with 12B/16B PODs & seal.     : || [C.5] ENGINE    ||
// ||   : @closing_contract class=rust_closing.lib | archetype=operational | t4_state=+1:PROCEED | t4_positions=4       : || [C.5] CONTRACT  ||
// ||   : @closing_contract+ double_rail=true | proof_bound=true | commit_mode=pass_on | witness_states=4 | no_leak=true: || [C.5] CONTRACT+ ||
// ||   : @closing_contract+ audience=tri | schema_tier=standard | third_key=true | subsections=4 | groups=4            : || [C.5] CONTR_3   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Shell dialect classifier, outcome & DAR codes clear `0x01` baton cleanly.  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Advisory Shell posture resting calmly at `0:AWAIT`.                        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Classifier or outcome mismatch isolated before script scanning runs.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Rung-6 interlock or self-audit trip stops fail-closed (`E-LANG-0904`).     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Kings 19:15 (open:WEB) [C38.169[+--+0]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "Yahweh said to him, Go, return on your way to the wilderness of Damascus: and when you come, you shall     : || [C.5] 3RD_TXT   ||
// ||   :    anoint Hazael to be king over Syria;"                                                                      : || [C.5] 3RD_TXT+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
