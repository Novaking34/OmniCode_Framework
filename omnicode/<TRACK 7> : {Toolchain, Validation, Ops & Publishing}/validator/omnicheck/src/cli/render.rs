// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung-9D CLI Report & DAR Renderer Leaf   | [Z:+1] META   || [Z:+1] METADATA ||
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
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Leaf Ontology ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/cli/render.rs                                                            | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.cli.render                                                   | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 9D - CLI Text, Compact, JSON & Structured DAR Report Renderer (`0x08`)              | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck::cli`)                                         | || [M.4] SYSTEM    ||
// || | @role          Render CheckReports, DAR Codes, Usage Guides & T4 Verdict Exits Across Text/Compact/JSON (`0x08`)| || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-9D CLI Renderer Leaf)                        | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(I + T) over report issues I and verbose trace lines T                                          | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=Compact | IDEAL=Text + DAR | MAX=JSON + Traces                              | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:rust_metadata.lib schema_tier:standard                                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: cli/mod.rs | peers: catalog, args | below: crate::error (`0301..0304`), crate::core      | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Pure 7-bit ASCII JSON escaping with additive `code`/`tryte5` DAR telemetry fields.            | || [M.6] INVAR 2   ||
// || |                3. Delegates subcommand help topics to `cli::catalog` so help stays 1:1 with all 23 auditors.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Proverbs 2:2                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "So that thou incline thine ear unto wisdom, and apply thine heart to understanding;"                       : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Psalms 34:13                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Keep your tongue from evil, and your lips from speaking lies."                                             : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C67.154[0++-0]] (Proverbs 2:2) | [C59.64[-+0-0]] (Psalms 34:13) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clean text, compact, and JSON renderers report every verdict and DAR code without disguise     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:9c7ee1d2492f0aa95ec8743f:f3df7b7ac290cd0a192fbce66ecb98e1340474b5ed333792      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Prints clear terminal summaries, help guides, and machine-readable JSON reports      : || [M.8] HUMAN     ||
// ||   :     so both humans and automation scripts see exact pass/fail verdicts and repair coordinates.                : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Centralizes `effective_verdict`, `verdict_to_exit_code`, `issue_to_log_record`,: || [M.8] INTERMED  ||
// ||   :     `write_check_help`, `write_toolchain_help`, and `render_report` cleanly inside one leaf.                  : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9D emitter (`0x08`, `DIAG_CLI_RENDER_0301..0304`)       : || [M.8] ENGINE    ||
// ||   :     wiring Rung-1 `StructuredLogRecord` + `OmniDiagCode` directly into CLI output streams & 16B ProofSheet.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-9D renderer ontology, and ALGO-02 witness locked; yielding Static Hemisphere X.                : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rung-9D CLI Renderer & DAR PODs   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-9D Renderer Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Text, compact, 7-bit JSON & structured DAR CLI report renderer (`0x08`).          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` renderer doc + `W/E/I-CLI-0301..0304` codes.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall      : `std::{io, path, process}` + `args`, `catalog`, `core` & `error`.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable ABI Pins   : Rev 5, `CLI_RENDER_REV = 5` & baton bit `0x08`.                     | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & PODs        : `CliRenderStatus`, 12B `CliRenderFlightCard` & 16B ProofSheet.      | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-9D Renderer Anchor | Z=0 THRESHOLD ]---------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Declares closed `/*! ... */` module rustdoc binding Rung-9D rendering to `W/E/I-CLI-0301..0304`.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Text, Compact, JSON, help guides, and DAR log telemetry in one verifiable emitter leaf.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closes `/*! ... */` strictly before `// | ||` rails so rustdoc output stays completely clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Renderer Rustdoc ([MIN/REQ]) ]----------------------------------------------------  | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & DAR Contract ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 9D CLI text, compact, 7-bit ASCII JSON, help, and structured DAR report renderer (`0x08`).
 *
 * # Diagnostic & DAR Codes
 * - `[W-CLI-0301 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: `--strict` promoted warnings.
 * - `[E-CLI-0302 | Tryte5 248/0xF8 TrapBus  | -1:ROLLBACK]`: Output sink write failure.
 * - `[I-CLI-0303 | Tryte5 245/0xF5 Await    | 0:AWAIT   ]`: Help topic fallback rendered.
 * - `[E-CLI-0304 | Tryte5 243/0xF3 Halt     | NULL:HALT ]`: `cli::render` self-audit tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Prints readable pass/fail summaries, topic help guides, and clean JSON for scripts and CI.
 *
 * # For Systems Programmers & Engine Architects
 * Projects `CheckIssue` into Rung-1 `StructuredLogRecord` with additive `code`/`tryte5` JSON keys.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Std-Only Downward Import Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::{io, path, process}`, `args`, `catalog`, `core` & `error` only.                        | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps rendering strictly below `dispatch.rs` and `toolchain.rs` with zero circular imports.         | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports `StructuredLogRecord`, `CLI_COMMAND_CATALOG`, and `DIAG_CLI_RENDER_*` inside `O.2.1`.       | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Peer/Crate Imports ([MIN/REQ]) ]-----------------------------------------------  | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Writer, Args, Catalog, Core & Error Seams ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::io::Write;                                                                                                  // | || [O.2] IMP_IO    ||
use std::path::Path;                                                                                                 // | || [O.2] IMP_PATH  ||
use std::process::ExitCode;                                                                                          // | || [O.2] IMP_EXIT  ||
use super::args::{                                                                                                   // | || [O.2] IMP_ARG0  ||
    BINARY_NAME, BINARY_VERSION, EXIT_PROCEED, EXIT_ROLLBACK, GlobalOpts, OutputFormat,                              // | || [O.2] IMP_ARG1  ||
    TOOLCHAIN_BINARY_NAME,                                                                                           // | || [O.2] IMP_ARG2  ||
};                                                                                                                   // | || [O.2] IMP_ARGE  ||
use super::catalog::{                                                                                                // | || [O.2] IMP_CAT0  ||
    CLI_COMMAND_CATALOG, CLI_REGISTERED_AUDITOR_COUNT, CLI_REGISTERED_FMT_PROFILES,                                  // | || [O.2] IMP_CAT1  ||
    CLI_REGISTERED_FMT_TEMPLATES, CliCommandFamily, lookup_command_spec,                                             // | || [O.2] IMP_CAT2  ||
};                                                                                                                   // | || [O.2] IMP_CATE  ||
use crate::auditors::ACTIVE_AUDITORS;                                                                                // | || [O.2] IMP_AUD   ||
use crate::core::{CheckIssue, CheckReport, Severity, T4Verdict};                                                     // | || [O.2] IMP_CORE  ||
use crate::error::{                                                                                                  // | || [O.2] IMP_ERR0  ||
    DIAG_CLI_RENDER_HELP_AWAIT, DIAG_CLI_RENDER_SELF_AUDIT_HALT, DIAG_CLI_RENDER_STRICT_PROMOTE,                     // | || [O.2] IMP_ERR1  ||
    DIAG_CLI_RENDER_WRITE_FAIL, DiagLevel, StructuredLogRecord,                                                      // | || [O.2] IMP_ERR2  ||
};                                                                                                                   // | || [O.2] IMP_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Rung-9D ABI & Baton Pins | Z=0 PINS ]--------------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, legacy alias `CLI_RENDER_REV = 5` & earned baton bit `0x08`.                           | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Compile-time calipers in Block 4 `A.1` lock renderer ABI before Block 3 formats reports.            | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Exposes `CLI_RENDER_INTERFACE_REV`, `CLI_RENDER_REV`, and `CLI_RENDER_BATON_BIT`.                   | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Renderer Revision & Baton Bit ([MIN/REQ]) ]-------------------------------------------------------  | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5 & Leaf Baton `0x08` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Rung-9D CLI renderer ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Pinned strictly to `5` and verified statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Revision drift trips `[E-CLI-0304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_IREV  ||
pub const CLI_RENDER_INTERFACE_REV: u32 = 5;                                                                       // ==| || [PIN] REV=5     ||
/**
 * Legacy compatibility alias for [`CLI_RENDER_INTERFACE_REV`] (`Rev 5`).
 *
 * # Value & Invariants
 * Strictly equal to `CLI_RENDER_INTERFACE_REV` (`5`).
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-0304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLI_RENDER_REV: u32 = CLI_RENDER_INTERFACE_REV;                                                          // ==| || [PIN] RREV=5    ||
/**
 * Rung-9D earned leaf baton bit assigned to `cli::render` (`0x08`).
 *
 * # Value & Invariants
 * Disjoint bit `3` rolled into Rung-9 hub mask `0x7F -> 0x0800`.
 *
 * # Diagnostic & DAR Codes
 * Missing bit routes Rung-9 hub to `[E-CLI-0803 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const CLI_RENDER_BATON_BIT: u32 = 0x08;                                                                        // ==| || [PIN] BIT=0x08  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Renderer Quad-State Status & 12B/16B C-ABI PODs | Z=0 ONTOLOGY ]---------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CliRenderStatus`, 12-byte `CliRenderFlightCard` & 16-byte `CliRenderProofSheet`.           | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies report formatting, JSON escaping, and strict verdict mapping with zero heap telemetry.    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` status + zero-padding `#[repr(C)]` PODs pinned statically in Block 4 `A.1`.           | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs ([STD]) ]-------------------------------  | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `CliRenderStatus`, `CliRenderFlightCard` & `CliRenderProofSheet` ] - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for Rung-9D `cli::render` verification (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Report rendered cleanly with zero errors and valid exit mapping.
 * - `Await (0)`: Non-blocking help fallback or informational standby rendered calmly.
 * - `Rollback (-1)`: Strict warning promotion (`W-CLI-0301`) or write failure (`E-CLI-0302`).
 * - `Halt (-2)`: Static caliper or `render_self_audit()` tripwire tripped (`E-CLI-0304`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `Rollback` -> `[W-CLI-0301]` / `[E-CLI-0302]` | `Await` -> `[I-CLI-0303]` | `Halt` -> `0304`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CliRenderStatus {                                                                                           // | || [O.4] ST_DEF    ||
    /** Report formatted cleanly with nominal `+1:PROCEED` exit mapping. */                                          // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Help fallback or calm standby rendered cleanly. */                                                           // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Strict promotion or render write fault rejected. */                                                          // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Static pin or `render_self_audit()` invariant halted fail-closed. */                                         // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD summarizing `cli::render` readiness.
 *
 * # Fields
 * - `items_checked`: Observed item count in the rendered report probe.
 * - `issue_count`: Observed total issue count (warnings + errors) in the probe.
 * - `macro_cpi`: Macro CPI- self-audit clarity (`+1` or `-2`).
 * - `micro_si`: Micro -SI render verdict (`+1`, `0`, `-1`, `-2`).
 * - `leaf_bit`: Earned Rung-9D leaf bit (`0x08` when ready, else `0x00`).
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`12` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_render_rail_label` and `project_render_tryte5`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CliRenderFlightCard {                                                                                     // | || [O.4] FC_DEF    ||
    /** Count of audited items reflected by the rendered report probe. */                                            // | || [O.4] FC_F1     ||
    pub items_checked: u32,                                                                                          // | || [POD] ITEMS     ||
    /** Count of warnings and errors formatted by the report probe. */                                               // | || [O.4] FC_F2     ||
    pub issue_count: u32,                                                                                            // | || [POD] ISSUES    ||
    /** Macro CPI- self-audit clarity (`+1` or `-2`). */                                                             // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution disposition (`+1`, `0`, `-1`, `-2`). */                                                  // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Earned Rung-9D leaf bit (`CLI_RENDER_BATON_BIT as u8 == 0x08`). */                                           // | || [O.4] FC_F5     ||
    pub leaf_bit: u8,                                                                                                // | || [POD] LEAF_BIT  ||
    /** Explicit zero tail locking 12-byte ABI layout (`0`). */                                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized by `cli::render` `A.5`.
 *
 * # Fields
 * - `earned_baton`: Packed baton (`0x08 << 16 | ...`), or `0` on failure.
 * - `criteria_mask`: 4-bit pass mask across `A.1..A.4` (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `301`, `302`, or `304`.
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: proof lattice.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`16` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `301`, `302`, or `304` matching `[W/E-CLI-0301..0304]` on any fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CliRenderProofSheet {                                                                                     // | || [O.4] PS_DEF    ||
    /** Earned Rung-9D baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                             // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass). */                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else renderer DAR subcode (`301`, `302`, or `304`). */                                      // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers T4 verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit T4 verdict (`+1` or `-2`). */                                                           // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 verdict probe T4 verdict (`+1`, `0`, `-1`, `-2`). */                                               // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, `-2`). */                                             // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero tail locking 16-byte C-ABI layout (`0`). */                                                    // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Prepares clean text summaries, JSON output, and catalog-backed help manuals upfront.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Bridges `CheckReport` and `CheckIssue` directly to Rung-1 `StructuredLogRecord`  : || [O.5] INTERMED  ||
// ||   :   and `CLI_COMMAND_CATALOG` (`32` commands / `23` auditors) cleanly ahead of Block 3 formatters.              : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9D `rust_opening.lib` (`0x08`) locking 12B/16B C-ABI PODs : || [O.5] ENGINE    ||
// ||   :   and `DIAG_CLI_RENDER_0301..0304` before Block 3 verdict math and JSON serialization execute.                : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rung-9D Report, JSON & Catalog Renderers  | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Verdict & Log | [B.2] Help & Report | [B.3] Status Gate | [B.4] Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Verdict & Log    : `issue_to_log_record`, `effective_verdict`, exit & JSON escape. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Help & Renderers : Catalog-driven help, `render_auditors_catalog`, `render_report`.| || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Evaluator : `eval_render_status` (`Proceed`/`Await`/`Rollback`/`Halt`).     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure Y-Space boundary free of tests/main + `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Verdict Algebra, Rung-1 Log Adapter & JSON Escaper | Z=0 VERDICTS ]---------------------------+ || [B.1] VERDICTS  ||
// || | DOC: WHAT - Converts `CheckIssue` -> `StructuredLogRecord`, maps strict verdicts to `ExitCode` & escapes JSON.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees uniform exit codes, 7-bit ASCII JSON safety & exact DAR tag propagation everywhere.      | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Six focused pure helpers inside `B.1.1` with zero disk I/O or global mutable state.                 | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Log Record Adapter, Strict Verdict & 7-Bit JSON Escaper ([MIN/REQ]) ]-----------------------------  | || [B.1.1] LOG_VER ||
// || | - - [ Group B.1.1.a: `issue_to_log_record`, `effective_verdict`, `verdict_to_exit_code` & `escape_json_str` ]   | || [GRP] B.1.1.a   ||
/**
 * Converts a [`CheckIssue`] into a Rung-1 [`StructuredLogRecord`] preserving DAR codes & tickets.
 *
 * # Arguments
 * - `issue`: Reference to a diagnostic [`CheckIssue`] emitted by any auditor or bundle walk.
 *
 * # Returns
 * Populated [`StructuredLogRecord`] carrying level, path, line, message, `code`, and `dar_ticket`.
 *
 * # Panics & Invariants
 * Never panics; lossless mapping across `Severity::Warn` and `Severity::Error`.
 *
 * # Diagnostic & DAR Codes
 * Preserves attached `OmniDiagCode` (`code`) and `DarTicket` verbatim.
 */                                                                                                                  // | || [B.1] DOC_LOG   ||
#[must_use]                                                                                                          // | || [B.1] MU_LOG    ||
pub fn issue_to_log_record(issue: &CheckIssue) -> StructuredLogRecord {                                              // | || [B.1] FN_LOG    ||
    let level = match issue.severity {                                                                               // | || [B.1] LOG_LVL   ||
        Severity::Error => DiagLevel::Error,                                                                         // | || [B.1] LOG_ERR   ||
        Severity::Warn => DiagLevel::Warn,                                                                           // | || [B.1] LOG_WRN   ||
    };                                                                                                               // | || [B.1] LOG_LE    ||
    StructuredLogRecord {                                                                                            // | || [B.1] LOG_LIT   ||
        level,                                                                                                       // | || [B.1] LOG_F1    ||
        target: issue.file.display().to_string(),                                                                    // | || [B.1] LOG_F2    ||
        line: issue.line,                                                                                            // | || [B.1] LOG_F3    ||
        message: issue.message.clone(),                                                                              // | || [B.1] LOG_F4    ||
        code: issue.diag_code,                                                                                       // | || [B.1] LOG_F5    ||
        dar_ticket: issue.dar_ticket.clone(),                                                                        // | || [B.1] LOG_F6    ||
    }                                                                                                              // ==| || [B.1] LOG_END   ||
}                                                                                                                    // | || [B.1] FN_LOGE   ||
/**
 * Computes effective [`T4Verdict`], promoting warnings to `-1:ROLLBACK` under `--strict`.
 *
 * # Arguments
 * - `report`: Completed [`CheckReport`] to classify.
 * - `strict`: When `true`, any non-zero warning count promotes `Proceed` to `Rollback`.
 *
 * # Returns
 * Effective [`T4Verdict`] (`Proceed`, `Await`, `Rollback`, or `Halt`).
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - Strict promotion corresponds to `[W-CLI-0301 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.1] DOC_EFF   ||
#[must_use]                                                                                                          // | || [B.1] MU_EFF    ||
pub fn effective_verdict(report: &CheckReport, strict: bool) -> T4Verdict {                                          // | || [B.1] FN_EFF    ||
    let v = report.verdict();                                                                                        // | || [B.1] EFF_V     ||
    if v == T4Verdict::Proceed && strict && report.warning_count() > 0 {                                             // | || [B.1] EFF_CHK   ||
        T4Verdict::Rollback                                                                                          // | || [B.1] EFF_RB    ||
    } else {                                                                                                         // | || [B.1] EFF_ELS   ||
        v                                                                                                          // ==| || [B.1] EFF_OK    ||
    }                                                                                                                // | || [B.1] EFF_END   ||
}                                                                                                                    // | || [B.1] FN_EFFE   ||
/**
 * Formats the canonical `OMNICHECK [<label>]` summary footer line with `strict = false`.
 *
 * # Arguments
 * - `label`: Short subcommand label (e.g. `"rust"`, `"shell"`, `"framework"`).
 * - `report`: Completed [`CheckReport`].
 *
 * # Returns
 * Owned ASCII footer string (`OMNICHECK [<label>] checked=N errors=M VERDICT: ...`).
 *
 * # Panics & Invariants
 * Never panics; delegates directly to [`format_verdict_summary_with_strict`].
 *
 * # Diagnostic & DAR Codes
 * Verified in `render_self_audit()` (`[E-CLI-0304 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [B.1] DOC_SUM   ||
#[must_use]                                                                                                          // | || [B.1] MU_SUM    ||
pub fn format_verdict_summary(label: &str, report: &CheckReport) -> String {                                         // | || [B.1] FN_SUM    ||
    format_verdict_summary_with_strict(label, report, false)                                                         // | || [B.1] SUM_RET   ||
}                                                                                                                    // | || [B.1] FN_SUME   ||
/**
 * Formats the canonical summary footer accounting for optional `--strict` warning promotion.
 *
 * # Arguments
 * - `label`: Short subcommand label.
 * - `report`: Completed [`CheckReport`].
 * - `strict`: Whether warnings promote `Proceed` to `-1:ROLLBACK`.
 *
 * # Returns
 * Owned ASCII footer string with effective T4 verdict token.
 *
 * # Panics & Invariants
 * Never panics; pure formatting over [`effective_verdict`].
 *
 * # Diagnostic & DAR Codes
 * - Promotes warnings under `[W-CLI-0301 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.1] DOC_SUS   ||
#[must_use]                                                                                                          // | || [B.1] MU_SUS    ||
pub fn format_verdict_summary_with_strict(                                                                           // | || [B.1] FN_SUS0   ||
    label: &str, report: &CheckReport, strict: bool,                                                                 // | || [B.1] FN_SUS1   ||
) -> String {                                                                                                        // | || [B.1] FN_SUS2   ||
    format!(                                                                                                         // | || [B.1] SUS_F0    ||
        "OMNICHECK [{label}] checked={} errors={} VERDICT: {}",                                                      // | || [B.1] SUS_F1    ||
        report.items_checked,                                                                                        // | || [B.1] SUS_F2    ||
        report.error_count(),                                                                                        // | || [B.1] SUS_F3    ||
        effective_verdict(report, strict).as_token(),                                                                // | || [B.1] SUS_F4    ||
    )                                                                                                              // ==| || [B.1] SUS_FE    ||
}                                                                                                                    // | || [B.1] FN_SUSE   ||
/**
 * Maps any [`T4Verdict`] and strict warning state cleanly onto a POSIX [`ExitCode`].
 *
 * # Arguments
 * - `verdict`: Base [`T4Verdict`] computed from a report.
 * - `strict`: Whether warnings promote `Proceed` to `EXIT_ROLLBACK` (`1`).
 * - `warn_count`: Count of warnings present in the report.
 *
 * # Returns
 * `ExitCode::from(0)` strictly on clean `Proceed`, else `ExitCode::from(1)`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - Non-zero exit aligns with `[W-CLI-0301]` / `[E-CLI-0603]`.
 */                                                                                                                  // | || [B.1] DOC_EX    ||
pub fn verdict_to_exit_code(verdict: T4Verdict, strict: bool, warn_count: usize) -> ExitCode {                       // | || [B.1] FN_EX     ||
    if verdict != T4Verdict::Proceed || (strict && warn_count > 0) {                                                 // | || [B.1] EX_CHK    ||
        ExitCode::from(EXIT_ROLLBACK)                                                                                // | || [B.1] EX_1      ||
    } else {                                                                                                         // | || [B.1] EX_ELS    ||
        ExitCode::from(EXIT_PROCEED)                                                                               // ==| || [B.1] EX_0      ||
    }                                                                                                                // | || [B.1] EX_END    ||
}                                                                                                                    // | || [B.1] FN_EXE    ||
/**
 * Escapes printable quotes, backslashes, and ASCII control bytes for valid 7-bit JSON strings.
 *
 * # Arguments
 * - `s`: Unescaped string slice to encode into a JSON string literal interior.
 *
 * # Returns
 * Owned JSON-safe escaped `String` without enclosing quotes.
 *
 * # Panics & Invariants
 * Never panics; escapes `"`, `\`, `\n`, `\r`, `\t`, and all ASCII control codes `0x00..=0x1F`.
 *
 * # Diagnostic & DAR Codes
 * Protects JSON telemetry streams against malformed output (`[E-CLI-0302]`).
 */                                                                                                                  // | || [B.1] DOC_ESC   ||
pub(crate) fn escape_json_str(s: &str) -> String {                                                                   // | || [B.1] FN_ESC    ||
    let mut out = String::with_capacity(s.len());                                                                    // | || [B.1] ESC_OUT   ||
    for ch in s.chars() {                                                                                            // | || [B.1] ESC_LP    ||
        match ch {                                                                                                   // | || [B.1] ESC_M     ||
            '"' => out.push_str("\\\""),                                                                             // | || [B.1] ESC_Q     ||
            '\\' => out.push_str("\\\\"),                                                                            // | || [B.1] ESC_BS    ||
            '\n' => out.push_str("\\n"),                                                                             // | || [B.1] ESC_LF    ||
            '\r' => out.push_str("\\r"),                                                                             // | || [B.1] ESC_CR    ||
            '\t' => out.push_str("\\t"),                                                                             // | || [B.1] ESC_TB    ||
            c if c.is_ascii_control() => {                                                                           // | || [B.1] ESC_C0    ||
                let code = c as u32;                                                                                 // | || [B.1] ESC_C1    ||
                out.push_str(&format!("\\u{code:04x}"));                                                             // | || [B.1] ESC_C2    ||
            }                                                                                                        // | || [B.1] ESC_CE    ||
            c => out.push(c),                                                                                        // | || [B.1] ESC_CH    ||
        }                                                                                                            // | || [B.1] ESC_ME    ||
    }                                                                                                                // | || [B.1] ESC_LPE   ||
    out                                                                                                            // ==| || [B.1] ESC_RET   ||
}                                                                                                                    // | || [B.1] FN_ESCE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Catalog-Driven Help, Auditors Listing & Report Renderers | Z=0 EMITTERS ]-------------------+ || [B.2] EMITTERS  ||
// || | DOC: WHAT - Renders full/topic help from `CLI_COMMAND_CATALOG`, `omnicheck auditors` & Text/Compact/JSON.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures help output never drifts behind the 32 commands, 23 auditors, or additive DAR JSON keys.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `write_check_help`, `write_toolchain_help`, `render_auditors_catalog` & `render_report`.            | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Help Guides, Auditors Catalog & Multi-Format Report Renderers ([MIN/REQ]) ]-----------------------  | || [B.2.1] RENDER  ||
// || | - - [ Group B.2.1.a: `write_check_help`, `write_toolchain_help`, `render_auditors_catalog`, `render_report` ]   | || [GRP] B.2.1.a   ||
/**
 * Writes general or topic-scoped `omnicheck` help cleanly to `out` backed by `cli::catalog`.
 *
 * # Arguments
 * - `topic`: Optional subcommand or alias requested alongside `-h` / `help`.
 * - `out`: Mutable [`Write`] sink receiving formatted 7-bit ASCII help text.
 *
 * # Returns
 * `()` (best-effort terminal writer).
 *
 * # Panics & Invariants
 * Never panics; covers all `32` registered commands and every alias (`sh`, `adoc`, `make`, `fw`).
 *
 * # Diagnostic & DAR Codes
 * - Unknown help topic falls back calmly to full usage under `[I-CLI-0303 | Tryte5 245]`.
 */                                                                                                                  // | || [B.2] DOC_HLP   ||
pub fn write_check_help(topic: Option<&str>, out: &mut impl Write) {                                                 // | || [B.2] FN_HLP    ||
    if let Some(sub) = topic {                                                                                       // | || [B.2] HLP_T0    ||
        if let Some(spec) = lookup_command_spec(sub) {                                                               // | || [B.2] HLP_FND   ||
            let _ = writeln!(out, "{BINARY_NAME} {}: {}", spec.usage, spec.summary);                                 // | || [B.2] HLP_L1    ||
            if !spec.aliases.is_empty() {                                                                            // | || [B.2] HLP_AL0   ||
                let _ = writeln!(out, "Aliases: {}", spec.aliases.join(", "));                                       // | || [B.2] HLP_AL1   ||
            }                                                                                                        // | || [B.2] HLP_ALE   ||
            if let Some(aid) = spec.auditor_id {                                                                     // | || [B.2] HLP_ID0   ||
                let _ = writeln!(out, "Auditor: {aid} [family={}]", spec.family.as_str());                           // | || [B.2] HLP_ID1   ||
            }                                                                                                        // | || [B.2] HLP_IDE   ||
            if spec.name == "seal" {                                                                                 // | || [B.2] HLP_SL0   ||
                let _ = writeln!(                                                                                    // | || [B.2] HLP_SL1   ||
                    out,                                                                                             // | || [B.2] HLP_SL2   ||
                    concat!(                                                                                         // | || [B.2] HLP_SL3A  ||
                        "Modes: --study <q> [--ground] [--unclaimed|--for-kjv|--for-web] ",                          // | || [B.2] HLP_SL3B  ||
                        "[--book B] [--testament OT|NT] [--cube A.P] | --mint [--open|--close|",                     // | || [B.2] HLP_SL4   ||
                        "--cross-lock] [--bootstrap] | --remint <paths...> | --verify <paths...>",                   // | || [B.2] HLP_SL5   ||
                    ),                                                                                               // | || [B.2] HLP_SL5E  ||
                );                                                                                                   // | || [B.2] HLP_SL6   ||
            } else if spec.name == "fmt" {                                                                           // | || [B.2] HLP_FM0   ||
                let _ = writeln!(                                                                                    // | || [B.2] HLP_FM1   ||
                    out,                                                                                             // | || [B.2] HLP_FM2   ||
                    "Options: [--check|--diff|--write] [--tolerance 1..=24] [--templates DIR]",                      // | || [B.2] HLP_FM3   ||
                );                                                                                                   // | || [B.2] HLP_FM4   ||
            }                                                                                                        // | || [B.2] HLP_SLE   ||
            let _ = writeln!(                                                                                        // | || [B.2] HLP_FL0   ||
                out,                                                                                                 // | || [B.2] HLP_FL1   ||
                concat!(                                                                                             // | || [B.2] HLP_FL2A  ||
                    "Flags: [-v|--verbose] [-q|--quiet] [-s|--strict] [--no-tools] ",                                // | || [B.2] HLP_FL2B  ||
                    "[--block|--scope auto|whole|block] [-r|--rules <dir>] ",                                        // | || [B.2] HLP_FL3   ||
                    "[-f|--format text|compact|json]",                                                               // | || [B.2] HLP_FL4   ||
                ),                                                                                                   // | || [B.2] HLP_FL4E  ||
            );                                                                                                       // | || [B.2] HLP_FL5   ||
            return;                                                                                                  // | || [B.2] HLP_RET   ||
        }                                                                                                            // | || [B.2] HLP_FNDE  ||
        let tag = DIAG_CLI_RENDER_HELP_AWAIT.format_tag();                                                           // | || [B.2] HLP_UNK0  ||
        let _ = writeln!(out, "[{tag}] No help topic for '{sub}'; showing full usage:\n");                           // | || [B.2] HLP_UNK1  ||
    }                                                                                                                // | || [B.2] HLP_TE    ||
    let _ = writeln!(                                                                                                // | || [B.2] HLP_H0    ||
        out,                                                                                                         // | || [B.2] HLP_H1    ||
        "{BINARY_NAME} v{BINARY_VERSION} (Track 7 Zero-Dep Rev 5 | {} Auditors | {} Fmt)",                           // | || [B.2] HLP_H2    ||
        CLI_REGISTERED_AUDITOR_COUNT, CLI_REGISTERED_FMT_PROFILES,                                                   // | || [B.2] HLP_H3    ||
    );                                                                                                               // | || [B.2] HLP_H4    ||
    let _ = writeln!(out, "Usage: omnicheck [flags] <command> [paths...] [-- [literal...]]");                        // | || [B.2] HLP_U0    ||
    let _ = writeln!(out, "Flags:");                                                                                 // | || [B.2] HLP_F0    ||
    let _ = writeln!(out, "  -v, --verbose         Emit per-file [TRACE] provenance");                               // | || [B.2] HLP_F1    ||
    let _ = writeln!(out, "  -q, --quiet           Suppress cards, [INFO], and [WARN]");                             // | || [B.2] HLP_F2    ||
    let _ = writeln!(out, "  -s, --strict          Promote warnings to -1:ROLLBACK");                                // | || [B.2] HLP_F3    ||
    let _ = writeln!(out, "      --no-tools        Skip asciidoctor and gcc/g++ subprocesses");                      // | || [B.2] HLP_F4    ||
    let _ = writeln!(out, "      --block           Grade 1-block prefabs or WIP slices");                            // | || [B.2] HLP_F5    ||
    let _ = writeln!(out, "      --scope <mode>    Audit scope: auto, whole, or block");                             // | || [B.2] HLP_F6    ||
    let _ = writeln!(out, "  -r, --rules <dir>     Load rule pair from explicit directory");                         // | || [B.2] HLP_F7    ||
    let _ = writeln!(out, "  -f, --format <fmt>    Render output as text, compact, or json");                        // | || [B.2] HLP_F8    ||
    let _ = writeln!(out, "  -V, --version         Print validator version and exit");                               // | || [B.2] HLP_F9    ||
    let _ = writeln!(out, "  -h, --help            Print usage (or subcommand help)");                               // | || [B.2] HLP_F10   ||
    let _ = writeln!(out, "Commands:");                                                                              // | || [B.2] HLP_C0    ||
    for spec in &CLI_COMMAND_CATALOG {                                                                               // | || [B.2] HLP_CLP   ||
        let _ = writeln!(out, "  {:<28} {}", spec.usage, spec.summary);                                              // | || [B.2] HLP_CLN   ||
    }                                                                                                                // | || [B.2] HLP_CLPE  ||
}                                                                                                                    // | || [B.2] FN_HLPE   ||
/**
 * Writes unified `omnitool` Track 7 toolchain usage guide cleanly to `out`.
 *
 * # Arguments
 * - `out`: Mutable [`Write`] sink receiving formatted 7-bit ASCII usage instructions.
 *
 * # Returns
 * `()` (best-effort terminal writer).
 *
 * # Panics & Invariants
 * Never panics; documents `omnicheck`/`check`, `stages`, `gate`, `all`, `fmt`, `seal`, `track`.
 *
 * # Diagnostic & DAR Codes
 * - Invoked by `omnitool --help` and on `[E-CLI-0701]` usage errors.
 */                                                                                                                  // | || [B.2] DOC_THLP  ||
pub fn write_toolchain_help(out: &mut impl Write) {                                                                  // | || [B.2] FN_THLP   ||
    let _ = writeln!(                                                                                                // | || [B.2] TH_0      ||
        out, "{TOOLCHAIN_BINARY_NAME} v{BINARY_VERSION} (Track 7 Unified Toolchain Dispatcher)",                     // | || [B.2] TH_1      ||
    );                                                                                                               // | || [B.2] TH_2      ||
    let _ = writeln!(out, "Usage: omnitool [flags] <command> [args...]");                                            // | || [B.2] TH_3      ||
    let _ = writeln!(out, "Chain Commands:");                                                                        // | || [B.2] TH_4      ||
    let _ = writeln!(out, "  omnicheck | check | -c [args...]   Delegate to omnicheck suite");                       // | || [B.2] TH_5      ||
    let _ = writeln!(out, "  stages                             List 7 Track 7 chain stages");                       // | || [B.2] TH_6      ||
    let _ = writeln!(out, "  gate [track_dir]                   Run status -> rules [-> track]");                    // | || [B.2] TH_7      ||
    let _ = writeln!(out, "  all | --all                        Run status -> rules chain");                         // | || [B.2] TH_8      ||
    let _ = writeln!(out, "  status | self-audit | auditors     Run Track 7 readiness probes");                      // | || [B.2] TH_9      ||
    let _ = writeln!(out, "  rules | fmt | seal | track [...]   Run Track 7 tool directly");                         // | || [B.2] TH_10     ||
    let _ = writeln!(out, "  version | -V | --version           Print Track 7 version info");                        // | || [B.2] TH_11     ||
    let _ = writeln!(out, "  help | -h | --help                 Print this usage manual");                           // | || [B.2] TH_12     ||
}                                                                                                                    // | || [B.2] FN_THLPE  ||
/**
 * Renders the complete 23-auditor and 24-profile `fmt` capability catalog to `out`.
 *
 * # Arguments
 * - `opts`: Active [`GlobalOpts`] controlling `Text`, `Compact`, or `Json` rendering.
 * - `out`: Mutable [`Write`] sink receiving the formatted catalog output.
 *
 * # Returns
 * `()` (best-effort terminal writer).
 *
 * # Panics & Invariants
 * Never panics; emits single-line valid 7-bit ASCII JSON when `opts.format == OutputFormat::Json`.
 *
 * # Diagnostic & DAR Codes
 * - Backed by `CLI_COMMAND_CATALOG` (`32` commands) and `ACTIVE_AUDITORS` (`23` capsules).
 */                                                                                                                  // | || [B.2] DOC_AUD   ||
pub(crate) fn render_auditors_catalog(opts: &GlobalOpts, out: &mut impl Write) {                                     // | || [B.2] FN_AUD    ||
    match opts.format {                                                                                              // | || [B.2] AUD_M     ||
        OutputFormat::Json => {                                                                                      // | || [B.2] AUD_J0    ||
            let mut s = format!(                                                                                     // | || [B.2] AUD_J1    ||
                concat!(                                                                                             // | || [B.2] AUD_J2A   ||
                    "{{\"tool\":\"{}\",\"label\":\"auditors\",\"auditor_count\":{},",                                // | || [B.2] AUD_J2B   ||
                    "\"fmt_profiles\":{},\"fmt_templates\":{},\"command_count\":{},",                                // | || [B.2] AUD_J2C   ||
                    "\"verdict\":\"+1:PROCEED\",\"auditors\":[",                                                     // | || [B.2] AUD_J2D   ||
                ),                                                                                                   // | || [B.2] AUD_J2E   ||
                BINARY_NAME,                                                                                         // | || [B.2] AUD_J2F   ||
                ACTIVE_AUDITORS.len(),                                                                               // | || [B.2] AUD_J3    ||
                CLI_REGISTERED_FMT_PROFILES,                                                                         // | || [B.2] AUD_J4    ||
                CLI_REGISTERED_FMT_TEMPLATES,                                                                        // | || [B.2] AUD_J5    ||
                CLI_COMMAND_CATALOG.len(),                                                                           // | || [B.2] AUD_J6    ||
            );                                                                                                       // | || [B.2] AUD_J7    ||
            let mut first = true;                                                                                    // | || [B.2] AUD_J8    ||
            for spec in &CLI_COMMAND_CATALOG {                                                                       // | || [B.2] AUD_JLP   ||
                let Some(aid) = spec.auditor_id else { continue; };                                                  // | || [B.2] AUD_J9    ||
                if !first { s.push(','); }                                                                           // | || [B.2] AUD_J10   ||
                first = false;                                                                                       // | || [B.2] AUD_J11   ||
                s.push_str(&format!(                                                                                 // | || [B.2] AUD_J12   ||
                    "{{\"cmd\":\"{}\",\"family\":\"{}\",\"id\":\"{}\"}}",                                            // | || [B.2] AUD_J13   ||
                    escape_json_str(spec.name),                                                                      // | || [B.2] AUD_J14   ||
                    escape_json_str(spec.family.as_str()),                                                           // | || [B.2] AUD_J15   ||
                    escape_json_str(aid),                                                                            // | || [B.2] AUD_J16   ||
                ));                                                                                                  // | || [B.2] AUD_J17   ||
            }                                                                                                        // | || [B.2] AUD_JLPE  ||
            s.push_str("]}");                                                                                        // | || [B.2] AUD_J18   ||
            let _ = writeln!(out, "{s}");                                                                            // | || [B.2] AUD_J19   ||
        }                                                                                                            // | || [B.2] AUD_JE    ||
        OutputFormat::Compact => {                                                                                   // | || [B.2] AUD_C0    ||
            let _ = writeln!(                                                                                        // | || [B.2] AUD_C1    ||
                out,                                                                                                 // | || [B.2] AUD_C2    ||
                "[auditors] active={} fmt_profiles={} fmt_templates={} cmds={} verdict=+1:PROCEED",                  // | || [B.2] AUD_C3    ||
                ACTIVE_AUDITORS.len(),                                                                               // | || [B.2] AUD_C4    ||
                CLI_REGISTERED_FMT_PROFILES,                                                                         // | || [B.2] AUD_C5    ||
                CLI_REGISTERED_FMT_TEMPLATES,                                                                        // | || [B.2] AUD_C6    ||
                CLI_COMMAND_CATALOG.len(),                                                                           // | || [B.2] AUD_C7    ||
            );                                                                                                       // | || [B.2] AUD_C8    ||
        }                                                                                                            // | || [B.2] AUD_CE    ||
        OutputFormat::Text => {                                                                                      // | || [B.2] AUD_T0    ||
            if !opts.quiet {                                                                                         // | || [B.2] AUD_TQ    ||
                let _ = writeln!(                                                                                    // | || [B.2] AUD_T1    ||
                    out,                                                                                             // | || [B.2] AUD_T2    ||
                    "OMNICHECK CAPABILITY CATALOG [auditors={} fmt_profiles={} fmt_templates={}]",                   // | || [B.2] AUD_T3    ||
                    ACTIVE_AUDITORS.len(),                                                                           // | || [B.2] AUD_T4    ||
                    CLI_REGISTERED_FMT_PROFILES,                                                                     // | || [B.2] AUD_T5    ||
                    CLI_REGISTERED_FMT_TEMPLATES,                                                                    // | || [B.2] AUD_T6    ||
                );                                                                                                   // | || [B.2] AUD_T7    ||
                for fam in [                                                                                         // | || [B.2] AUD_FLP   ||
                    CliCommandFamily::Traditional,                                                                   // | || [B.2] AUD_F1    ||
                    CliCommandFamily::OmniCode,                                                                      // | || [B.2] AUD_F2    ||
                    CliCommandFamily::Framework,                                                                     // | || [B.2] AUD_F3    ||
                    CliCommandFamily::Track,                                                                         // | || [B.2] AUD_F4    ||
                ] {                                                                                                  // | || [B.2] AUD_F5    ||
                    let _ = writeln!(out, "  [{}]", fam.as_str());                                                   // | || [B.2] AUD_FH    ||
                    for spec in CLI_COMMAND_CATALOG.iter().filter(|s| s.family == fam) {                             // | || [B.2] AUD_SLP   ||
                        if let Some(aid) = spec.auditor_id {                                                         // | || [B.2] AUD_S0    ||
                            let _ = writeln!(out, "    {:<12} -> {}", spec.name, aid);                               // | || [B.2] AUD_S1    ||
                        }                                                                                            // | || [B.2] AUD_S2    ||
                    }                                                                                                // | || [B.2] AUD_SLPE  ||
                }                                                                                                    // | || [B.2] AUD_FLPE  ||
            }                                                                                                        // | || [B.2] AUD_TQE   ||
        }                                                                                                            // | || [B.2] AUD_TE    ||
    }                                                                                                                // | || [B.2] AUD_ME    ||
}                                                                                                                    // | || [B.2] FN_AUDE   ||
fn write_tier_line(                                                                                                  // | || [B.2] FN_TR0    ||
    tag: &str, std_c: usize, min_c: usize, out_c: usize, mis_c: usize, out: &mut impl Write,                         // | || [B.2] FN_TR1    ||
) {                                                                                                                  // | || [B.2] FN_TR2    ||
    if std_c + min_c + out_c + mis_c > 0 {                                                                           // | || [B.2] TR_CHK    ||
        let _ = writeln!(                                                                                            // | || [B.2] TR_LN0    ||
            out, "[{tag}] standard={std_c} minimal={min_c} outdated={out_c} misaligned={mis_c}",                     // | || [B.2] TR_LN1    ||
        );                                                                                                           // | || [B.2] TR_LN2    ||
    }                                                                                                                // | || [B.2] TR_END    ||
}                                                                                                                    // | || [B.2] FN_TRE    ||
/**
 * Renders `report` into `out` according to `opts.format`, `opts.verbose`, `opts.quiet`, & strict.
 *
 * # Arguments
 * - `label`: Subcommand label displayed in text, compact, and JSON headers.
 * - `report`: Completed [`CheckReport`] carrying issues, notes, traces, and Block 1..5 tallies.
 * - `opts`: Active [`GlobalOpts`] controlling formatting and verbosity.
 * - `out`: Mutable [`Write`] sink receiving the rendered output.
 *
 * # Returns
 * `()` (best-effort terminal writer).
 *
 * # Panics & Invariants
 * Never panics; emits additive `"code"` and `"tryte5"` JSON fields whenever `issue.diag_code` is
 * present while remaining 100% backward compatible with existing JSON consumers.
 *
 * # Diagnostic & DAR Codes
 * - Strict warning promotion surfaces `[W-CLI-0301 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_RPT   ||
pub(crate) fn render_report(                                                                                         // | || [B.2] FN_RPT0   ||
    label: &str, report: &CheckReport, opts: &GlobalOpts, out: &mut impl Write,                                      // | || [B.2] FN_RPT1   ||
) {                                                                                                                  // | || [B.2] FN_RPT2   ||
    let verdict = effective_verdict(report, opts.strict);                                                            // | || [B.2] RPT_VER   ||
    match opts.format {                                                                                              // | || [B.2] RPT_M     ||
        OutputFormat::Json => {                                                                                      // | || [B.2] RPT_J0    ||
            let mut s = format!(                                                                                     // | || [B.2] RPT_J1    ||
                concat!(                                                                                             // | || [B.2] RPT_J2A   ||
                    "{{\"tool\":\"{}\",\"label\":\"{}\",",                                                           // | || [B.2] RPT_J2B   ||
                    "\"checked\":{},\"warnings\":{},\"errors\":{},",                                                 // | || [B.2] RPT_J2C   ||
                    "\"meta_standard\":{},\"meta_minimal\":{},\"meta_outdated\":{},",                                // | || [B.2] RPT_J2D   ||
                    "\"meta_misaligned\":{},\"open_standard\":{},\"open_minimal\":{},",                              // | || [B.2] RPT_J2E   ||
                    "\"open_outdated\":{},\"open_misaligned\":{},",                                                  // | || [B.2] RPT_J2F   ||
                    "\"body_standard\":{},\"body_minimal\":{},\"body_outdated\":{},",                                // | || [B.2] RPT_J2G   ||
                    "\"body_misaligned\":{},\"audit_standard\":{},\"audit_minimal\":{},",                            // | || [B.2] RPT_J2H   ||
                    "\"audit_outdated\":{},\"audit_misaligned\":{},",                                                // | || [B.2] RPT_J2I   ||
                    "\"closing_standard\":{},\"closing_minimal\":{},\"closing_outdated\":{},",                       // | || [B.2] RPT_J2J   ||
                    "\"closing_misaligned\":{},\"verdict\":\"{}\",\"issues\":[",                                     // | || [B.2] RPT_J2K   ||
                ),                                                                                                   // | || [B.2] RPT_J2L   ||
                BINARY_NAME,                                                                                         // | || [B.2] RPT_J2M   ||
                escape_json_str(label),                                                                              // | || [B.2] RPT_J3    ||
                report.items_checked,                                                                                // | || [B.2] RPT_J4    ||
                report.warning_count(),                                                                              // | || [B.2] RPT_J5    ||
                report.error_count(),                                                                                // | || [B.2] RPT_J6    ||
                report.metadata_standard,                                                                            // | || [B.2] RPT_J7    ||
                report.metadata_minimal,                                                                             // | || [B.2] RPT_J8    ||
                report.metadata_outdated,                                                                            // | || [B.2] RPT_J9    ||
                report.metadata_misaligned,                                                                          // | || [B.2] RPT_J10   ||
                report.opening_standard,                                                                             // | || [B.2] RPT_J11   ||
                report.opening_minimal,                                                                              // | || [B.2] RPT_J12   ||
                report.opening_outdated,                                                                             // | || [B.2] RPT_J13   ||
                report.opening_misaligned,                                                                           // | || [B.2] RPT_J14   ||
                report.body_standard,                                                                                // | || [B.2] RPT_J15   ||
                report.body_minimal,                                                                                 // | || [B.2] RPT_J16   ||
                report.body_outdated,                                                                                // | || [B.2] RPT_J17   ||
                report.body_misaligned,                                                                              // | || [B.2] RPT_J18   ||
                report.audit_standard,                                                                               // | || [B.2] RPT_J19   ||
                report.audit_minimal,                                                                                // | || [B.2] RPT_J20   ||
                report.audit_outdated,                                                                               // | || [B.2] RPT_J21   ||
                report.audit_misaligned,                                                                             // | || [B.2] RPT_J22   ||
                report.closing_standard,                                                                             // | || [B.2] RPT_J23   ||
                report.closing_minimal,                                                                              // | || [B.2] RPT_J24   ||
                report.closing_outdated,                                                                             // | || [B.2] RPT_J25   ||
                report.closing_misaligned,                                                                           // | || [B.2] RPT_J26   ||
                escape_json_str(verdict.as_token()),                                                                 // | || [B.2] RPT_J27   ||
            );                                                                                                       // | || [B.2] RPT_J28   ||
            for (idx, issue) in report.issues.iter().enumerate() {                                                   // | || [B.2] RPT_ILP   ||
                if idx > 0 { s.push(','); }                                                                          // | || [B.2] RPT_IC    ||
                let sev = match issue.severity {                                                                     // | || [B.2] RPT_IS0   ||
                    Severity::Warn => "WARN", Severity::Error => "ERR",                                              // | || [B.2] RPT_IS1   ||
                };                                                                                                   // | || [B.2] RPT_IS    ||
                let ln = issue.line.map_or_else(|| "null".to_string(), |n| n.to_string());                           // | || [B.2] RPT_IL    ||
                let code_kv = issue.diag_code.map_or_else(String::new, |dc| {                                        // | || [B.2] RPT_ID0   ||
                    format!(",\"code\":\"{}\",\"tryte5\":{}", dc.format_tag(), dc.tryte5_trunk)                      // | || [B.2] RPT_ID1   ||
                });                                                                                                  // | || [B.2] RPT_ID2   ||
                s.push_str(&format!(                                                                                 // | || [B.2] RPT_IO0   ||
                    concat!(                                                                                         // | || [B.2] RPT_IO1A  ||
                        "{{\"severity\":\"{}\",\"file\":\"{}\",\"line\":{}{},",                                      // | || [B.2] RPT_IO1B  ||
                        "\"message\":\"{}\"}}",                                                                      // | || [B.2] RPT_IO1C  ||
                    ),                                                                                               // | || [B.2] RPT_IO1D  ||
                    sev,                                                                                             // | || [B.2] RPT_IO1E  ||
                    escape_json_str(&issue.file.display().to_string()),                                              // | || [B.2] RPT_IO2   ||
                    ln, code_kv,                                                                                     // | || [B.2] RPT_IO2B  ||
                    escape_json_str(&issue.message),                                                                 // | || [B.2] RPT_IO3   ||
                ));                                                                                                  // | || [B.2] RPT_IO4   ||
            }                                                                                                        // | || [B.2] RPT_ILPE  ||
            s.push(']');                                                                                             // | || [B.2] RPT_IC2   ||
            if opts.verbose {                                                                                        // | || [B.2] RPT_JV0   ||
                s.push_str(",\"traces\":[");                                                                         // | || [B.2] RPT_JV1   ||
                for (idx, tr) in report.traces.iter().enumerate() {                                                  // | || [B.2] RPT_JVLP  ||
                    if idx > 0 { s.push(','); }                                                                      // | || [B.2] RPT_JVC   ||
                    s.push_str(&format!("\"{}\"", escape_json_str(tr)));                                             // | || [B.2] RPT_JVT   ||
                }                                                                                                    // | || [B.2] RPT_JVLE  ||
                s.push(']');                                                                                         // | || [B.2] RPT_JV2   ||
            }                                                                                                        // | || [B.2] RPT_JVE   ||
            s.push('}');                                                                                             // | || [B.2] RPT_JEND  ||
            let _ = writeln!(out, "{s}");                                                                            // | || [B.2] RPT_JWR   ||
        }                                                                                                            // | || [B.2] RPT_JE    ||
        OutputFormat::Compact => {                                                                                   // | || [B.2] RPT_C0    ||
            for issue in &report.issues {                                                                            // | || [B.2] RPT_CLP   ||
                if opts.quiet && issue.severity == Severity::Warn && !opts.strict { continue; }                      // | || [B.2] RPT_CQ    ||
                let _ = writeln!(out, "{}", issue_to_log_record(issue).format_ascii());                              // | || [B.2] RPT_CLN   ||
            }                                                                                                        // | || [B.2] RPT_CLPE  ||
            let _ = writeln!(                                                                                        // | || [B.2] RPT_CF0   ||
                out, "[{label}] checked={} warn={} err={} verdict={}",                                               // | || [B.2] RPT_CF1   ||
                report.items_checked, report.warning_count(), report.error_count(),                                  // | || [B.2] RPT_CF2   ||
                verdict.as_token(),                                                                                  // | || [B.2] RPT_CF3   ||
            );                                                                                                       // | || [B.2] RPT_CF4   ||
        }                                                                                                            // | || [B.2] RPT_CE    ||
        OutputFormat::Text => {                                                                                      // | || [B.2] RPT_T0    ||
            if !opts.quiet {                                                                                         // | || [B.2] RPT_TQ0   ||
                for note in &report.notes { let _ = writeln!(out, "[INFO] {note}"); }                                // | || [B.2] RPT_TN    ||
                if opts.verbose {                                                                                    // | || [B.2] RPT_TV0   ||
                    for trace in &report.traces { let _ = writeln!(out, "{trace}"); }                                // | || [B.2] RPT_TV1   ||
                }                                                                                                    // | || [B.2] RPT_TVE   ||
            }                                                                                                        // | || [B.2] RPT_TQE   ||
            for issue in &report.issues {                                                                            // | || [B.2] RPT_TLP   ||
                if opts.quiet && issue.severity == Severity::Warn && !opts.strict { continue; }                      // | || [B.2] RPT_TQ1   ||
                let tag = match issue.severity {                                                                     // | || [B.2] RPT_TS0   ||
                    Severity::Warn => "WARN", Severity::Error => "ERR ",                                             // | || [B.2] RPT_TS1   ||
                };                                                                                                   // | || [B.2] RPT_TS    ||
                let loc = match issue.line {                                                                         // | || [B.2] RPT_TL0   ||
                    Some(n) => format!("{}:{n}", issue.file.display()),                                              // | || [B.2] RPT_TL1   ||
                    None => issue.file.display().to_string(),                                                        // | || [B.2] RPT_TL2   ||
                };                                                                                                   // | || [B.2] RPT_TLE   ||
                let _ = writeln!(out, "[{tag}] {loc}: {}", issue.message);                                           // | || [B.2] RPT_TLN   ||
            }                                                                                                        // | || [B.2] RPT_TLPE  ||
            if opts.strict && report.warning_count() > 0 && !opts.quiet {                                            // | || [B.2] RPT_ST0   ||
                let st_tag = DIAG_CLI_RENDER_STRICT_PROMOTE.format_tag();                                            // | || [B.2] RPT_ST1   ||
                let _ = writeln!(                                                                                    // | || [B.2] RPT_ST2   ||
                    out, "[INFO] [{st_tag}] strict mode promoted {} warning(s) to -1:ROLLBACK",                      // | || [B.2] RPT_ST3   ||
                    report.warning_count(),                                                                          // | || [B.2] RPT_ST4   ||
                );                                                                                                   // | || [B.2] RPT_ST5   ||
            }                                                                                                        // | || [B.2] RPT_STE   ||
            if !opts.quiet {                                                                                         // | || [B.2] RPT_TT0   ||
                write_tier_line(                                                                                     // | || [B.2] RPT_TT1   ||
                    "META", report.metadata_standard, report.metadata_minimal,                                       // | || [B.2] RPT_TT1B  ||
                    report.metadata_outdated, report.metadata_misaligned, out,                                       // | || [B.2] RPT_TT1C  ||
                );                                                                                                   // | || [B.2] RPT_TT1E  ||
                write_tier_line(                                                                                     // | || [B.2] RPT_TT2   ||
                    "OPEN", report.opening_standard, report.opening_minimal,                                         // | || [B.2] RPT_TT2B  ||
                    report.opening_outdated, report.opening_misaligned, out,                                         // | || [B.2] RPT_TT2C  ||
                );                                                                                                   // | || [B.2] RPT_TT2E  ||
                write_tier_line(                                                                                     // | || [B.2] RPT_TT3   ||
                    "BODY", report.body_standard, report.body_minimal,                                               // | || [B.2] RPT_TT3B  ||
                    report.body_outdated, report.body_misaligned, out,                                               // | || [B.2] RPT_TT3C  ||
                );                                                                                                   // | || [B.2] RPT_TT3E  ||
                write_tier_line(                                                                                     // | || [B.2] RPT_TT4   ||
                    "AUDIT", report.audit_standard, report.audit_minimal,                                            // | || [B.2] RPT_TT4B  ||
                    report.audit_outdated, report.audit_misaligned, out,                                             // | || [B.2] RPT_TT4C  ||
                );                                                                                                   // | || [B.2] RPT_TT4E  ||
                write_tier_line(                                                                                     // | || [B.2] RPT_TT5   ||
                    "CLOSING", report.closing_standard, report.closing_minimal,                                      // | || [B.2] RPT_TT5B  ||
                    report.closing_outdated, report.closing_misaligned, out,                                         // | || [B.2] RPT_TT5C  ||
                );                                                                                                   // | || [B.2] RPT_TT5E  ||
            }                                                                                                        // | || [B.2] RPT_TTE   ||
            let summary = format_verdict_summary_with_strict(label, report, opts.strict);                            // | || [B.2] RPT_SUM0  ||
            let _ = writeln!(out, "{summary}");                                                                      // | || [B.2] RPT_SUM   ||
        }                                                                                                            // | || [B.2] RPT_TE    ||
    }                                                                                                                // | || [B.2] RPT_ME    ||
}                                                                                                                    // | || [B.2] FN_RPTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Render Evaluator | Z=0 PROTOCOL SURFACE ]-------------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Classifies a `CheckReport`, `strict` flag & sink health into `CliRenderStatus`.                     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Drives Block 4 Proof Sheet and Block 5 Flight Card cleanly with zero terminal side-effects.         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `eval_render_status` maps effective verdicts + write health onto `CliRenderStatus`.                 | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Renderer Status Selector ([STD]) ]-----------------------------------------------------  | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_render_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Classifies `report`, `strict`, and `write_ok` into a [`CliRenderStatus`] without terminal I/O.
 *
 * # Arguments
 * - `report`: Reference to a [`CheckReport`] to inspect.
 * - `strict`: Whether warnings promote `Proceed` to `Rollback`.
 * - `write_ok`: `false` when the output stream rejected bytes (`[E-CLI-0302]`).
 *
 * # Returns
 * [`CliRenderStatus::Proceed`], `Await`, `Rollback`, or `Halt`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `!write_ok` -> `[E-CLI-0302]` | strict rollback -> `[W-CLI-0301]` | Halt -> `[E-CLI-0304]`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_render_status(report: &CheckReport, strict: bool, write_ok: bool) -> CliRenderStatus {                   // | || [B.3] FN_EV     ||
    if !write_ok {                                                                                                   // | || [B.3] EV_WR     ||
        let _ = DIAG_CLI_RENDER_WRITE_FAIL;                                                                          // | || [B.3] EV_WRD    ||
        return CliRenderStatus::Rollback;                                                                            // | || [B.3] EV_WRR    ||
    }                                                                                                                // | || [B.3] EV_WRE    ||
    match effective_verdict(report, strict) {                                                                        // | || [B.3] EV_M      ||
        T4Verdict::Proceed => CliRenderStatus::Proceed,                                                            // ==| || [B.3] EV_P      ||
        T4Verdict::Await => CliRenderStatus::Await,                                                                  // | || [B.3] EV_A      ||
        T4Verdict::Rollback => CliRenderStatus::Rollback,                                                            // | || [B.3] EV_R      ||
        T4Verdict::Halt => CliRenderStatus::Halt,                                                                    // | || [B.3] EV_H      ||
    }                                                                                                                // | || [B.3] EV_ME     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Renders clear summaries, 32-command help topics, and 23-auditor listings cleanly.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Bridges `CheckIssue` to Rung-1 `StructuredLogRecord` and emits additive `code`/  : || [B.4] INTERMED  ||
// ||   :   `tryte5` JSON keys without breaking legacy parsers or shell scripts.                                        : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9D `rust_body.lib` driving `write_check_help` straight    : || [B.4] ENGINE    ||
// ||   :   from `CLI_COMMAND_CATALOG` with strict `no_leak=true` separation ahead of Block 4 `A.1..A.5` proofs.        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9D Render 4x4 DAR  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-9D Render 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-9D CLI renderer 4x4 bench verifying log adapter, JSON DAR keys & strict exits.  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x08`, `CLI_RENDER_REV` & POD sizes. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `render_self_audit` proving log adapter, JSON escaping & strict promotion.   | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `render_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.       | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite across text/compact/JSON, help & C.4 Commit.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `render_proof_sheet` (16B POD, 1x eval, earned baton `0x08`).     | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (I-CLI-0303) | -1:ROLLBACK (W/E-CLI-0301/0302) | NULL:HALT (E-CLI-0304).     | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Renderer Calipers) | Z=0 CALIBERS ]-------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time `const _: () = assert!` calipers across Rev 5, baton `0x08` & POD sizes.       | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if renderer revision, baton bit, or 12B/16B C-ABI layouts drift.      | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` prior to Block 5 Flight Card construction.                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Renderer ABI & POD Layout Calipers ([MIN/REQ]) ]-------------------------------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Calipers ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(CLI_RENDER_INTERFACE_REV == 5 && CLI_RENDER_REV == 5);                                       // ==| || [A.1] REV_PIN   ||
const _: () = assert!(CLI_RENDER_BATON_BIT == 0x08);                                                               // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(core::mem::size_of::<CliRenderFlightCard>() == 12);                                          // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CliRenderProofSheet>() == 16);                                          // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CliRenderStatus::Proceed as i8) == 1 && (CliRenderStatus::Await as i8) == 0                                     // | || [A.1] T4_POS    ||
        && (CliRenderStatus::Rollback as i8) == -1 && (CliRenderStatus::Halt as i8) == -2                            // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Renderer Self-Audit) | Z=0 RUNTIME PROBE ]----------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `render_self_audit` proving log adapter, JSON escaping, verdict footer & strict promotion.     | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures CLI output never drops warnings under `--strict` or emits unescaped JSON control bytes.     | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory buffer probes invoked by Block 4 Triad and `cli::mod::cli_self_audit()`.  | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Log Adapter & Strict Verdict Probe ([MIN/REQ]) ]----------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `render_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Verifies structured log conversion, JSON escaping, and strict verdict mapping for `cli::render`.
 *
 * # Arguments
 * None (in-memory report and escaping verification; zero disk I/O).
 *
 * # Returns
 * `Ok(())` when structured log formatting, JSON escaping, and strict warning promotion hold.
 *
 * # Errors
 * Returns `Err("[E-CLI-0304] cli::render self-audit failed: ...")` on any renderer drift.
 *
 * # Panics & Invariants
 * Never panics; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Failure trips `[E-CLI-0304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn render_self_audit() -> Result<(), &'static str> {                                                             // | || [A.2] SELF      ||
    let _ = DIAG_CLI_RENDER_SELF_AUDIT_HALT;                                                                         // | || [A.2] SA_D0     ||
    let sample = CheckIssue {                                                                                        // | || [A.2] SA_SMP0   ||
        file: std::path::PathBuf::from("sample.rs"), line: Some(7), severity: Severity::Warn,                        // | || [A.2] SA_SMP1   ||
        message: "check".to_string(), diag_code: None, dar_ticket: None,                                             // | || [A.2] SA_SMP2   ||
    };                                                                                                               // | || [A.2] SA_SMPE   ||
    if issue_to_log_record(&sample).format_ascii() != "[WARN] sample.rs:7: check" {                                  // | || [A.2] SA_LOG0   ||
        return Err("[E-CLI-0304] cli::render self-audit failed: log adapter drifted");                               // | || [A.2] SA_LOG1   ||
    }                                                                                                                // | || [A.2] SA_LOGE   ||
    if escape_json_str("a\"b\\c\n") != "a\\\"b\\\\c\\n" {                                                            // | || [A.2] SA_JS0    ||
        return Err("[E-CLI-0304] cli::render self-audit failed: JSON escaper drifted");                              // | || [A.2] SA_JS1    ||
    }                                                                                                                // | || [A.2] SA_JSE    ||
    let mut report = CheckReport { items_checked: 2, ..Default::default() };                                         // | || [A.2] SA_REP    ||
    if format_verdict_summary("tablet", &report)                                                                     // | || [A.2] SA_V0     ||
        != "OMNICHECK [tablet] checked=2 errors=0 VERDICT: +1:PROCEED"                                               // | || [A.2] SA_V1     ||
    {                                                                                                                // | || [A.2] SA_V2     ||
        return Err("[E-CLI-0304] cli::render self-audit failed: verdict formatting drifted");                        // | || [A.2] SA_V3     ||
    }                                                                                                                // | || [A.2] SA_VE     ||
    report.push_warn(Path::new("warn.rs"), Some(1), "missing doc");                                                  // | || [A.2] SA_WRN    ||
    if effective_verdict(&report, true) != T4Verdict::Rollback                                                       // | || [A.2] SA_S0     ||
        || effective_verdict(&report, false) != T4Verdict::Proceed                                                   // | || [A.2] SA_S1     ||
    {                                                                                                                // | || [A.2] SA_S2     ||
        return Err("[E-CLI-0304] cli::render self-audit failed: strict promotion drifted");                          // | || [A.2] SA_S3     ||
    }                                                                                                                // | || [A.2] SA_SE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `render_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.      | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if self-audit breaks before Block 5 emits Flight Cards or commits batons.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `render_self_audit` + `eval_render_status` cleanly inside `A.3.1`.                         | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `render_triad_gate` & O(1) DAR Localization ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `cli::render`, returning [`CliRenderStatus`].
 *
 * # Arguments
 * - `report`: Completed [`CheckReport`] to classify.
 * - `strict`: Whether warnings promote `Proceed` to `Rollback`.
 * - `write_ok`: `false` if output stream failed (`[E-CLI-0302]`).
 *
 * # Returns
 * `Halt` (self-audit fail), `Rollback` (error/strict/write fail), `Await`, or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics; runs [`render_self_audit`] fail-closed first.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit fail -> `[E-CLI-0304]` | write fail -> `0302` | strict -> `W-CLI-0301`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn render_triad_gate(report: &CheckReport, strict: bool, write_ok: bool) -> CliRenderStatus {                    // | || [A.3] TRIAD_FN  ||
    if render_self_audit().is_err() { return CliRenderStatus::Halt; }                                                // | || [A.3] GATE_WIRE ||
    eval_render_status(report, strict, write_ok)                                                                   // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=render_self_audit@R10 | A.3=render_triad_gate@R15 | A.4=unit_suite@R5         | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves JSON DAR telemetry, catalog-driven topic help, strict exit codes & C.4 Commit Law cleanly.   | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline CLI Render Tests ([STD]) ]----------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_render_sec1_always_pass_json_dar_and_catalog() {                                                         // | || [A.4] SEC1_PASS ||
        let mut rep = CheckReport { items_checked: 1, ..Default::default() };                                        // | || [A.4] T1_REP    ||
        rep.push_coded_error(                                                                                        // | || [A.4] T1_ERR0   ||
            Path::new("x.sh"), Some(3), DIAG_CLI_RENDER_WRITE_FAIL, "write failed",                                  // | || [A.4] T1_ERR1   ||
        );                                                                                                           // | || [A.4] T1_ERRE   ||
        let opts = GlobalOpts { format: OutputFormat::Json, ..Default::default() };                                  // | || [A.4] T1_OPT    ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T1_OUT    ||
        render_report("shell", &rep, &opts, &mut out);                                                               // | || [A.4] T1_RND    ||
        let txt = String::from_utf8_lossy(&out);                                                                     // | || [A.4] T1_TXT    ||
        assert!(txt.contains("\"code\":\"E-CLI-0302\"") && txt.contains("\"tryte5\":248"));                          // | || [A.4] T1_CHK    ||
        let mut cat = Vec::new();                                                                                    // | || [A.4] T1_CAT    ||
        render_auditors_catalog(&opts, &mut cat);                                                                    // | || [A.4] T1_CRND   ||
        assert!(String::from_utf8_lossy(&cat).contains("\"auditor_count\":25"));                                     // | || [A.4] T1_CCK    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_render_sec2_never_fail_strict_and_write_faults() {                                                       // | || [A.4] SEC2_FAIL ||
        let mut rep = CheckReport { items_checked: 1, ..Default::default() };                                        // | || [A.4] T2_REP    ||
        rep.push_warn(Path::new("a.rs"), Some(2), "warn");                                                           // | || [A.4] T2_WRN    ||
        assert_eq!(render_triad_gate(&rep, true, true), CliRenderStatus::Rollback);                                  // | || [A.4] T2_1      ||
        assert_eq!(render_triad_gate(&rep, false, false), CliRenderStatus::Rollback);                                // | || [A.4] T2_2      ||
        let ps_bad = render_proof_sheet(&rep, true, true);                                                           // | || [A.4] T2_PS     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T2_BTN    ||
        assert_eq!(ps_bad.escalation_code, 301);                                                                     // | || [A.4] T2_ESC    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_render_sec3_invariants_help_topics_and_exit_codes() {                                                    // | || [A.4] SEC3_INV  ||
        assert!(render_static_proof());                                                                              // | || [A.4] T3_1      ||
        let mut h = Vec::new();                                                                                      // | || [A.4] T3_H      ||
        write_check_help(Some("sh"), &mut h);                                                                        // | || [A.4] T3_HW     ||
        assert!(String::from_utf8_lossy(&h).contains("omnicheck shell"));                                            // | || [A.4] T3_HC     ||
        assert_eq!(verdict_to_exit_code(T4Verdict::Proceed, false, 1), ExitCode::from(0));                           // | || [A.4] T3_E0     ||
        assert_eq!(verdict_to_exit_code(T4Verdict::Proceed, true, 1), ExitCode::from(1));                            // | || [A.4] T3_E1     ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_render_sec4_emergence_proof_card_and_commit() {                                                          // | || [A.4] SEC4_EMER ||
        let rep = CheckReport { items_checked: 2, ..Default::default() };                                            // | || [A.4] T4_REP    ||
        let ps = render_proof_sheet(&rep, false, true);                                                              // | || [A.4] T4_PS     ||
        let card = render_flight_card(&rep, false, true);                                                            // | || [A.4] T4_CARD   ||
        assert!(render_self_audit().is_ok());                                                                        // | || [A.4] T4_SA     ||
        assert!(is_render_ready() && render_status() == "READY");                                                    // | || [A.4] T4_RDY    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MSK    ||
        assert_eq!(ps.earned_baton >> 16, CLI_RENDER_BATON_BIT);                                                     // | || [A.4] T4_BTN    ||
        assert_eq!(project_render_rail_label(&card), "CLEAR:PROCEED");                                               // | || [A.4] T4_RL     ||
        assert!(can_commit_render(&card));                                                                           // | || [A.4] T4_CMT    ||
        assert_eq!(commit_render_baton(&card), Ok(CLI_RENDER_BATON_BIT));                                            // | || [A.4] T4_OK     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]---------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CliRenderProofSheet` evaluating A.1..A.4 once (`1x`) & releasing `0x08`.           | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `render_self_audit()` re-runs in Block 5 and feeds Rung-9 hub `0x7F`.          | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `render_static_proof` certifies A.1 at compile time; `render_proof_sheet` drives `C.1` in `1x`.     | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `render_static_proof` & `render_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-9D renderer ABI, baton `0x08` & POD sizes (`true`).
 *
 * # Arguments
 * None (zero-argument compile-time axiom predicate).
 *
 * # Returns
 * `true` when Rev 5, baton `0x08`, and 12B/16B C-ABI POD sizes hold simultaneously.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Returning `false` triggers `[E-CLI-0304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn render_static_proof() -> bool {                                                                         // | || [A.5] FN_SP     ||
    CLI_RENDER_INTERFACE_REV == 5                                                                                    // | || [A.5] SP_1      ||
        && CLI_RENDER_REV == 5                                                                                       // | || [A.5] SP_2      ||
        && CLI_RENDER_BATON_BIT == 0x08                                                                              // | || [A.5] SP_3      ||
        && core::mem::size_of::<CliRenderFlightCard>() == 12                                                         // | || [A.5] SP_4      ||
        && core::mem::size_of::<CliRenderProofSheet>() == 16                                                       // ==| || [A.5] SP_5      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`CliRenderProofSheet`].
 *
 * # Arguments
 * - `report`: Completed [`CheckReport`] to classify.
 * - `strict`: Whether warnings promote `Proceed` to `Rollback`.
 * - `write_ok`: `false` when the output stream rejected bytes.
 *
 * # Returns
 * Fixed 16-byte [`CliRenderProofSheet`] releasing `earned_baton` (`0x08 << 16 | ...`) strictly
 * when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` evaluation (`reserved == 0`).
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `0` | strict -> `301` | write fail -> `302` | self-audit fail -> `304`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn render_proof_sheet(                                                                                           // | || [A.5] FN_PS0    ||
    report: &CheckReport, strict: bool, write_ok: bool,                                                              // | || [A.5] FN_PS1    ||
) -> CliRenderProofSheet {                                                                                           // | || [A.5] FN_PS2    ||
    let sec1: i8 = if render_static_proof() { 1 } else { -2 };                                                       // | || [A.5] PS_S1     ||
    let sec2: i8 = if render_self_audit().is_ok() { 1 } else { -2 };                                                 // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_render_status(report, strict, write_ok) as i8                                                           // | || [A.5] PS_S3B    ||
    } else { CliRenderStatus::Halt as i8 };                                                                          // | || [A.5] PS_S3E    ||
    let sec4: i8 = if sec1 > 0 && sec2 > 0 && sec3 >= 0 { 1 } else { sec3 };                                         // | || [A.5] PS_S4     ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if sec1 >= 0 { mask |= 0x0001; }                                                                                 // | || [A.5] PS_M1     ||
    if sec2 >= 0 { mask |= 0x0002; }                                                                                 // | || [A.5] PS_M2     ||
    if sec3 >= 0 { mask |= 0x0004; }                                                                                 // | || [A.5] PS_M3     ||
    if sec4 >= 0 { mask |= 0x0008; }                                                                                 // | || [A.5] PS_M4     ||
    let mut t4 = sec1;                                                                                               // | || [A.5] PS_T0     ||
    if sec2 < t4 { t4 = sec2; }                                                                                      // | || [A.5] PS_T1     ||
    if sec3 < t4 { t4 = sec3; }                                                                                      // | || [A.5] PS_T2     ||
    if sec4 < t4 { t4 = sec4; }                                                                                      // | || [A.5] PS_T3     ||
    let validity: i8 = if mask == 0x000F && t4 >= 0 { 1 } else if mask == 0x000F { -2 } else { -1 };                 // | || [A.5] PS_VAL    ||
    let soundness: i8 = if validity == 1 && t4 == 1 { 1 } else if validity == 1 { 0 } else { -1 };                   // | || [A.5] PS_SND    ||
    let escalation_code: u16 = if validity > 0 { 0 }                                                                 // | || [A.5] PS_E0     ||
        else if sec1 <= 0 || sec2 <= 0 { 304 }                                                                       // | || [A.5] PS_E1     ||
        else if !write_ok { 302 }                                                                                    // | || [A.5] PS_E2     ||
        else { 301 };                                                                                                // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CLI_RENDER_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                 // ==| || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    CliRenderProofSheet {                                                                                            // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code,                                                          // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L3     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Verifies summaries, JSON output, and strict exit codes stay clear and truthful.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 5 compile-time calipers, log/JSON/strict self-audit, Signal Triad,         : || [A.6] INTERMED  ||
// ||   :   DAR_MAP, 4-section tests, and a 16B `CliRenderProofSheet` with zero terminal side-effects.                  : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9D DAR bench releasing baton `0x08` strictly when report  : || [A.6] ENGINE    ||
// ||   :   rendering and JSON DAR emission verify cleanly ahead of Block 5 `C.1` Flight Card & `C.4` Commit Law.       : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=cli | subsystems=3                      : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true | zero_heap=true : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `render_flight_card`, `is_render_ready` & `render_status`.       | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Double-Rail / Tryte5 projectors + 4 safe-stop exit positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CLI_RENDER_MODULE_ID`, `CLI_RENDER_SEALED` & A.5 proof ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_render`, `commit_render_baton` & closing contract.   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `render_proof_sheet` once (`1x`), builds 12B `CliRenderFlightCard` & readiness API.    | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect prevents drifting JSON/strict renderers from releasing leaf baton `0x08` upward.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `render_flight_card`, `is_render_ready`, and `render_status` inside `C.1.1`.                        | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------  | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`CliRenderFlightCard`] from Block 4 `A.5` [`render_proof_sheet`].
 *
 * # Arguments
 * - `report`: Completed [`CheckReport`] to evaluate.
 * - `strict`: Whether warnings promote `Proceed` to `Rollback`.
 * - `write_ok`: `false` when the output stream rejected bytes.
 *
 * # Returns
 * Fixed 12-byte [`CliRenderFlightCard`] packing `items_checked`, `issue_count`, `macro_cpi`,
 * `micro_si`, `leaf_bit` (`0x08` or `0x00`), and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; evaluates Block 4 criteria strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Ready -> `leaf_bit = 0x08` (`Tryte5 246/245`) | fault -> `0x00` (`[W/E-CLI-0301..0304]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn render_flight_card(                                                                                           // | || [C.1] FN_FC0    ||
    report: &CheckReport, strict: bool, write_ok: bool,                                                              // | || [C.1] FN_FC1    ||
) -> CliRenderFlightCard {                                                                                           // | || [C.1] FN_FC2    ||
    let ps = render_proof_sheet(report, strict, write_ok);                                                           // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    CliRenderFlightCard {                                                                                            // | || [C.1] FC_LIT    ||
        items_checked: report.items_checked as u32,                                                                  // | || [C.1] FC_ITM    ||
        issue_count: report.issues.len() as u32,                                                                     // | || [C.1] FC_ISS    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        leaf_bit: if ready { CLI_RENDER_BATON_BIT as u8 } else { 0x00 },                                             // | || [C.1] FC_BIT    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `cli::render` earns leaf baton `0x08` via [`render_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None (evaluates a clean 1-item standby report once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/0xF6 Proceed` | `false` -> `[E-CLI-0304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_render_ready() -> bool {                                                                                   // | || [C.1] FN_RDY    ||
    let probe = CheckReport { items_checked: 1, ..Default::default() };                                              // | || [C.1] RDY_PR    ||
    render_proof_sheet(&probe, false, true).earned_baton != 0                                                        // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-9D renderer health checks.
 *
 * # Arguments
 * None (inspects [`is_render_ready`]).
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `Tryte5 246` | `"UNAVAILABLE"` -> `[E-CLI-0304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn render_status() -> &'static str {                                                                             // | || [C.1] FN_STS    ||
    if is_render_ready() { "READY" } else { "UNAVAILABLE" }                                                          // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CliRenderFlightCard` onto 4 safe-stop T4 positions and Tryte5 sentinel octets.            | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees `--strict` promotions and write errors never masquerade as `+1:PROCEED`.   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors `project_render_rail_label` & `project_render_tryte5` in `C.2.1`.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Text/Compact/JSON & DAR records rendered cleanly with 0 errors; baton 0x08 earned ) | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Catalog-backed help topic or informational Await report rendered calmly )           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Strict warning promotion or output write error -> Closing <-- Audit localization )  | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static caliper or `render_self_audit()` tripwire locks Rung-9D closed )             | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CliRenderFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliRenderFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `[E-CLI-0304]` | `"THROW:ROLLBACK"` -> `[W/E-CLI-0301..0302]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_render_rail_label(card: &CliRenderFlightCard) -> &'static str {                                 // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliRenderStatus::Halt as i8) {                                       // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CliRenderStatus::Rollback as i8) {                                                   // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CliRenderStatus::Await as i8) {                                                      // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CliRenderFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliRenderFlightCard`].
 *
 * # Returns
 * Raw Tryte5 sentinel byte: `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); mirrors `project_render_rail_label` precedence.
 *
 * # Diagnostic & DAR Codes
 * - `246` Proceed | `245` `[I-CLI-0303]` | `244` `[W-CLI-0301]` | `243` `[E-CLI-0304]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_render_tryte5(card: &CliRenderFlightCard) -> u8 {                                               // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliRenderStatus::Halt as i8) {                                       // | || [C.2] PT5_H     ||
        243                                                                                                          // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (CliRenderStatus::Rollback as i8) {                                                   // | || [C.2] PT5_R     ||
        244                                                                                                          // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (CliRenderStatus::Await as i8) {                                                      // | || [C.2] PT5_A     ||
        245                                                                                                          // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        246                                                                                                        // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLI_RENDER_MODULE_ID` matching Block 1 `@id` and `CLI_RENDER_SEALED = 1` joint baton.    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rung-9 hub `cli/mod.rs` an O(1) compile-time baton and unique telemetry identity string.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII module identifier verified by [`can_commit_render`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLI-0304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CLI_RENDER_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.render";                             // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `cli::render` (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` for O(1) compile-time checks by `cli/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-0304 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLI_RENDER_SEALED: u32 = 1;                                                                              // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_render` & `commit_render_baton`) + contract.    | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-9D baton `0x08` ONLY on verified `+1:PROCEED` or `0:AWAIT` with clean Flight Card.    | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_render` checks POD pins in `const fn`; `commit_render_baton` returns `Result`.          | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x08`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliRenderFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLI_RENDER_SEALED == 1`, `leaf_bit == 0x08`, `macro_cpi > 0`,
 * `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); refuses `-1:ROLLBACK` and `NULL:HALT` cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/245` | `false` -> `[W/E-CLI-0301..0302]` / `[E-CLI-0304]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_render(card: &CliRenderFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    CLI_RENDER_SEALED == 1                                                                                           // | || [C.4] CAN_SLD   ||
        && !CLI_RENDER_MODULE_ID.is_empty()                                                                          // | || [C.4] CAN_ID    ||
        && card.leaf_bit == (CLI_RENDER_BATON_BIT as u8)                                                             // | || [C.4] CAN_BTN   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (CliRenderStatus::Await as i8)                                                           // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_render`] before releasing Rung-9D baton `0x08`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliRenderFlightCard`].
 *
 * # Returns
 * `Ok(CLI_RENDER_BATON_BIT)` (`0x08`) strictly when [`can_commit_render`] returns `true`.
 *
 * # Errors
 * Returns `Err(CliRenderStatus::Halt)` (`[E-CLI-0304]`) or `Err(CliRenderStatus::Rollback)`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject commit boundary.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x08)` -> `Tryte5 246/245` | `Err(Rollback)` -> `W-CLI-0301` | `Err(Halt)` -> `E-CLI-0304`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_render_baton(card: &CliRenderFlightCard) -> Result<u32, CliRenderStatus> {                       // | || [C.4] FN_CMT    ||
    if !can_commit_render(card) {                                                                                    // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (CliRenderStatus::Halt as i8) {                                   // | || [C.4] CMT_H     ||
            return Err(CliRenderStatus::Halt);                                                                       // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(CliRenderStatus::Rollback);                                                                       // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CLI_RENDER_BATON_BIT)                                                                                       // ==| || [C.4] CMT_OK    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.lib | archetype=rust_closing_port | role=library_module                    | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=standard                          | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Prints honest summaries, clean JSON, and accurate help guides for every command.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `render_flight_card`, `is_render_ready`, `CLI_RENDER_MODULE_ID`,       : || [C.5] INTERMED  ||
// ||   :   and `CLI_RENDER_SEALED = 1` cleanly into Rung-9 hub `cli/mod.rs` with zero test or upstream leakage.        : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9D Block 5 port certifying Rung-1 `StructuredLogRecord`,  : || [C.5] ENGINE    ||
// ||   :   7-bit JSON DAR telemetry & strict verdicts via 12B Flight Card, `commit_render_baton` (`0x08`) & 3rd key.   : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Report formatted cleanly with zero errors; 12B card commits `0x08`.        : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Help topic or calm informational report rendered cleanly at rest.          : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit isolates `--strict` promote or I/O error.   : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or failed self-audit locks Rung-9D renderer closed.         : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Ezekiel 29:20 (open:WEB) [C87.67[-+000]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "I have given him the land of Egypt as his recompense for which he served, because they                     : || [C.5] 3RD_TXT   ||
// ||   :   worked for me, says the Lord Yahweh."                                                                       : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
