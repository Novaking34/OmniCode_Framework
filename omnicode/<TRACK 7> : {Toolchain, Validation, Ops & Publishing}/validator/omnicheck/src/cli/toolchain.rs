// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung-9G Unified `omnitool` Chain Leaf   | [Z:+1] META    || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/cli/toolchain.rs                                                         | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.cli.toolchain                                                | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 9G - Unified Track 7 `omnitool` Chain Parser & Stage Orchestrator (`0x40`)          | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_module ] | Option A 143+1 LF = 144 B | Rust 2024                           | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-12-29                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Unified Toolchain (`omnitool` via `omnicheck::cli`)                             | || [M.4] SYSTEM    ||
// || | @role          Parse & Execute Unified `omnitool` Chain Verbs (`all`, `gate`, `stages`, `fmt`, `seal`, `track`) | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-9G Unified Chain Leaf)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(S) over S=7 registered Track 7 chain stages & O(A) POSIX argument scan                         | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=2 Gates (`all`) | IDEAL=7 Chain Stages | MAX=Full Track 7 Pipeline          | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:rust_metadata.lib schema_tier:standard                                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: cli/mod.rs | peers: args, render, dispatch | out: src/bin/omnitool.rs                    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Inherits leading global flags into delegated `omnicheck` commands without flag loss.          | || [M.6] INVAR 2   ||
// || |                3. Preserves `OMNITOOL [chain-all] gates=2 VERDICT:` contract and adds `stages` / `gate` modes.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Isaiah 28:6                                                                                    : || [Z:-1] KJV (0)  ||
// ||   :   "And for a spirit of judgment to him that sitteth in judgment, and for strength to them that turn the       : || [Z:-1] KJV_TXT  ||
// ||   :    battle to the gate."                                                                                       : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 1 Corinthians 7:25                                                                             : || [Z:-1] WEB (+1) ||
// ||   :   "Now concerning virgins, I have no commandment from the Lord, but I give my judgment as one who has         : || [Z:-1] WEB_TXT  ||
// ||   :    obtained mercy from the Lord to be trustworthy."                                                           : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C74.188[+-+++]] (Isaiah 28:6) | [C117.81[0----]] (1 Corinthians 7:25) dual-witness coords     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Unified toolchain chaining orchestrates validator stages with steady order and shared judgment : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:7d552e848b51333937f74dd6:c9b9c107f84082a2e1e085fa274d8d4b8b95a9e150275861      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Powers `omnitool` so one command can list stages, run `status + rules` (`--all`),    : || [M.8] HUMAN     ||
// ||   :     or chain `fmt`, `seal`, `track`, and any `omnicheck` check without typing long repetitive flags.          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Decouples `ToolchainCmd`, `parse_toolchain_args`, `run_toolchain_invocation`,  : || [M.8] INTERMED  ||
// ||   :     and `run_toolchain_cli` cleanly out of `args.rs` & `dispatch.rs` into a focused Rung-9G leaf (`0x40`).    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9G leaf (`DIAG_CLI_CHAIN_0701..0704`) gating `omnitool` : || [M.8] ENGINE    ||
// ||   :     multi-stage execution (`status -> rules -> optional fmt/seal gate`) under 12B FlightCard & 16B ProofSheet.: || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-9G unified toolchain ontology, and ALGO-02 witness locked; yielding Static Hemisphere X.       : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rung-9G Unified `omnitool` Chain  | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Stages & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-9G Unified Chain Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Unified Track 7 `omnitool` chain parser, stage roster & runner (`0x40`).          | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` chain doc + `E/I-CLI-0701..0704` DAR codes.     | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall      : Peer CLI leaves (`args`, `render`, `dispatch`) + `error` & crate.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable ABI Pins   : Rev 5, baton `0x40` & `CLI_CHAIN_STAGE_COUNT = 7`.                  | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Stages, Cmd & PODs   : `ToolchainStageSpec`, `TOOLCHAIN_STAGES` (`7`), `ToolchainCmd` PODs.| || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-9G Toolchain Anchor | Z=0 THRESHOLD ]--------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Declares closed `/*! ... */` module rustdoc binding Rung-9G `omnitool` chain to `E/I-CLI-0701..0704`| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Decouples `omnitool` multi-stage workflows cleanly from standalone `omnicheck` parsing/dispatch.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closes `/*! ... */` strictly before `// | ||` rails so rustdoc output stays completely clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Toolchain Rustdoc ([MIN/REQ]) ]---------------------------------------------------  | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & DAR Contract ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 9G unified Track 7 `omnitool` chain parser, stage registry, and runner (`0x40`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0701 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unknown `omnitool` chain verb.
 * - `[E-CLI-0702 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Chained stage returned rollback.
 * - `[I-CLI-0703 | Tryte5 245/0xF5 Await    | 0:AWAIT   ]`: `omnitool stages` listing rendered.
 * - `[E-CLI-0704 | Tryte5 243/0xF3 Halt     | NULL:HALT ]`: `cli::toolchain` self-audit tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Lets `omnitool` list stages, run `status + rules` (`all`), run `gate`, or forward to `omnicheck`.
 *
 * # For Systems Programmers & Engine Architects
 * Inherits leading global flags into delegated commands and preserves `OMNITOOL [chain-all]` CLI.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Std-Only Downward Import Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::{io, path, process}`, peer `args`/`render`/`dispatch`, `error` & `CRATE_STANDARD`.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Layers cleanly above `dispatch.rs` without ever creating circular CLI dependencies.                 | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Reuses `args::{FlagStep, try_consume_global_flag, collect_check_tokens}` cleanly inside `O.2.1`.    | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Peer CLI Imports ([MIN/REQ]) ]-------------------------------------------------  | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Writer, Args, Render, Dispatch & Error Seams ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::io::Write;                                                                                                  // | || [O.2] IMP_IO    ||
use std::path::PathBuf;                                                                                              // | || [O.2] IMP_PATH  ||
use std::process::ExitCode;                                                                                          // | || [O.2] IMP_EXIT  ||
use super::args::{                                                                                                   // | || [O.2] IMP_ARG0  ||
    BINARY_VERSION, CheckCmd, CheckInvocation, CliError, EXIT_PROCEED, EXIT_USAGE, FlagStep,                         // | || [O.2] IMP_ARG1  ||
    GlobalOpts, OutputFormat, TOOLCHAIN_BINARY_NAME, collect_check_tokens, parse_check_args,                         // | || [O.2] IMP_ARG2  ||
    require_no_operands, try_consume_global_flag,                                                                    // | || [O.2] IMP_ARG3  ||
};                                                                                                                   // | || [O.2] IMP_ARGE  ||
use super::dispatch::run_check_invocation;                                                                           // | || [O.2] IMP_DSP   ||
use super::render::{escape_json_str, write_toolchain_help};                                                          // | || [O.2] IMP_RND   ||
use crate::CRATE_STANDARD;                                                                                           // | || [O.2] IMP_STD   ||
use crate::error::{                                                                                                  // | || [O.2] IMP_ERR0  ||
    DIAG_CLI_CHAIN_LIST_AWAIT, DIAG_CLI_CHAIN_SELF_AUDIT_HALT, DIAG_CLI_CHAIN_STAGE_ROLLBACK,                        // | || [O.2] IMP_ERR1  ||
    DIAG_CLI_CHAIN_UNKNOWN_STAGE,                                                                                    // | || [O.2] IMP_ERR2  ||
};                                                                                                                   // | || [O.2] IMP_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Rung-9G ABI, Baton & Stage Count Pins | Z=0 PINS ]-------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, earned baton bit `0x40`, and `CLI_CHAIN_STAGE_COUNT = 7`.                              | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Compile-time calipers in Block 4 `A.1` pin unified chain stage inventory before execution runs.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Publishes `CLI_CHAIN_INTERFACE_REV`, `CLI_CHAIN_BATON_BIT`, and `CLI_CHAIN_STAGE_COUNT`.            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Toolchain Revision, Baton Bit & Stage Count ([MIN/REQ]) ]-----------------------------------------  | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Leaf Baton `0x40` & `7` Stages ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Rung-9G unified toolchain ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Pinned strictly to `5` and verified statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Revision drift trips `[E-CLI-0704 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLI_CHAIN_INTERFACE_REV: u32 = 5;                                                                        // ==| || [PIN] REV=5     ||
/**
 * Rung-9G earned leaf baton bit assigned to `cli::toolchain` (`0x40`).
 *
 * # Value & Invariants
 * Disjoint bit `6` rolled into Rung-9 hub mask `0x7F -> 0x0800`.
 *
 * # Diagnostic & DAR Codes
 * Missing bit routes Rung-9 hub to `[E-CLI-0803 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const CLI_CHAIN_BATON_BIT: u32 = 0x40;                                                                         // ==| || [PIN] BIT=0x40  ||
/**
 * Exact count of registered Track 7 unified `omnitool` stages (`7`).
 *
 * # Value & Invariants
 * Covers `status`, `self-audit`, `rules`, `auditors`, `fmt`, `seal`, and `track`.
 *
 * # Diagnostic & DAR Codes
 * Count drift trips `[E-CLI-0704 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_STG   ||
pub const CLI_CHAIN_STAGE_COUNT: usize = 7;                                                                        // ==| || [PIN] STG=7     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Stage Roster, ToolchainCmd Enum & C-ABI PODs | Z=0 ONTOLOGY ]------------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ToolchainStageSpec`, `TOOLCHAIN_STAGES` (`7`), `ToolchainCmd` & 12B/16B C-ABI PODs.        | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Exposes `omnitool stages`, `omnitool gate`, `omnitool all`, and direct `fmt`/`seal`/`track` verbs.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 defines stage specs & `ToolchainCmd`; O.4.2 defines Status, 12B Card & 16B ProofSheet PODs.   | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Seven-Stage Track 7 Roster & `ToolchainCmd` Tree ([MIN/REQ]) ]------------------------------------  | || [O.4.1] STAGES  ||
// || | - - [ Group O.4.1.a: `ToolchainStageSpec`, `TOOLCHAIN_STAGES` & `ToolchainCmd` ] - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Descriptor for one Track 7 stage exposed through `omnitool stages` and `omnitool gate`.
 *
 * # Fields
 * - `id`: Short stage identifier (e.g. `"status"` or `"rules"`).
 * - `command`: Underlying `omnicheck` command verb invoked by this stage.
 * - `summary`: Plain-English description of the stage's verification duty.
 *
 * # Diagnostic & DAR Codes
 * Non-empty fields verified in `toolchain_self_audit()` (`E-CLI-0704`).
 */                                                                                                                  // | || [O.4] DOC_SS    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] SS_DRV    ||
pub struct ToolchainStageSpec {                                                                                      // | || [O.4] SS_DEF    ||
    /** Short lowercase stage identifier. */                                                                         // | || [O.4] SS_F1     ||
    pub id: &'static str,                                                                                            // | || [O.4] SS_V1     ||
    /** Delegated `omnicheck` subcommand executed by this stage. */                                                  // | || [O.4] SS_F2     ||
    pub command: &'static str,                                                                                       // | || [O.4] SS_V2     ||
    /** Plain-English summary of what this stage verifies. */                                                        // | || [O.4] SS_F3     ||
    pub summary: &'static str,                                                                                       // | || [O.4] SS_V3     ||
}                                                                                                                  // ==| || [O.4] SS_END    ||
/**
 * Canonical ordered roster of the `7` Track 7 unified toolchain stages.
 *
 * # Value & Invariants
 * Exactly `7` unique stages verified non-empty and pairwise distinct in `toolchain_self_audit()`.
 *
 * # Diagnostic & DAR Codes
 * Roster drift fails `[E-CLI-0704 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_STBL  ||
pub const TOOLCHAIN_STAGES: [ToolchainStageSpec; CLI_CHAIN_STAGE_COUNT] = [                                          // | || [O.4] ST_0      ||
    ToolchainStageSpec {                                                                                             // | || [O.4] S1_0      ||
        id: "status", command: "status",                                                                             // | || [O.4] S1_1      ||
        summary: "Run full crate self-audit, rule parity check, and 62-col card",                                    // | || [O.4] S1_2      ||
    },                                                                                                               // | || [O.4] S1_E      ||
    ToolchainStageSpec {                                                                                             // | || [O.4] S2_0      ||
        id: "self-audit", command: "self-audit",                                                                     // | || [O.4] S2_1      ||
        summary: "Run 4-section fixture, rule, and crate self-audit cleanly",                                        // | || [O.4] S2_2      ||
    },                                                                                                               // | || [O.4] S2_E      ||
    ToolchainStageSpec {                                                                                             // | || [O.4] S3_0      ||
        id: "rules", command: "rules",                                                                               // | || [O.4] S3_1      ||
        summary: "Verify structural_rulers.{toml,tablet} and builtin parity",                                        // | || [O.4] S3_2      ||
    },                                                                                                               // | || [O.4] S3_E      ||
    ToolchainStageSpec {                                                                                             // | || [O.4] S4_0      ||
        id: "auditors", command: "auditors",                                                                         // | || [O.4] S4_1      ||
        summary: "Inspect all 28 registered auditors and 28 Option A fmt profiles",                                  // | || [O.4] S4_2      ||
    },                                                                                                               // | || [O.4] S4_E      ||
    ToolchainStageSpec {                                                                                             // | || [O.4] S5_0      ||
        id: "fmt", command: "fmt",                                                                                   // | || [O.4] S5_1      ||
        summary: "Format or verify 143-col Option A framing across 28 profiles",                                     // | || [O.4] S5_2      ||
    },                                                                                                               // | || [O.4] S5_E      ||
    ToolchainStageSpec {                                                                                             // | || [O.4] S6_0      ||
        id: "seal", command: "seal",                                                                                 // | || [O.4] S6_1      ||
        summary: "Study Track 3 Scripture, mint, remint, or verify V2 seals",                                        // | || [O.4] S6_2      ||
    },                                                                                                               // | || [O.4] S6_E      ||
    ToolchainStageSpec {                                                                                             // | || [O.4] S7_0      ||
        id: "track", command: "track",                                                                               // | || [O.4] S7_1      ||
        summary: "Audit an entire Track directory driven by track.toml policy",                                      // | || [O.4] S7_2      ||
    },                                                                                                               // | || [O.4] S7_E      ||
];                                                                                                                 // ==| || [O.4] ST_END    ||
/**
 * Top-level command tree supported by the unified Track 7 binary `omnitool`.
 *
 * # Variants
 * - `Check`: Delegate directly to the modular `omnicheck` validator subcommand tree.
 * - `ChainAll`: Run the registered Track 7 baseline chain (`status` -> `rules`).
 * - `Gate`: Run `status` -> `rules` -> optional `track <dir>` composite verification gate.
 * - `Stages`: List all `7` registered Track 7 chain stages in text, compact, or JSON format.
 * - `Status`: Print unified Track 7 toolchain and validator readiness summary.
 * - `Version`: Print unified Track 7 toolchain version and coordinate metadata.
 * - `Help`: Print unified Track 7 toolchain usage guide.
 *
 * # Diagnostic & DAR Codes
 * Unknown toolchain verbs fail `[E-CLI-0701]`; failing chained gates emit `[E-CLI-0702]`.
 */                                                                                                                  // | || [O.4] DOC_TCMD  ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] TCMD_DRV  ||
#[allow(clippy::large_enum_variant)]                                                                                 // | || [O.4] TCMD_ALW  ||
pub enum ToolchainCmd {                                                                                              // | || [O.4] TCMD_DEF  ||
    /** Delegate directly to the modular `omnicheck` validator subcommand tree. */                                   // | || [O.4] TC_D1     ||
    Check(CheckInvocation),                                                                                          // | || [O.4] TC_V1     ||
    /** Run the registered Track 7 chain sequentially (`status` -> `rules`). */                                      // | || [O.4] TC_D2     ||
    ChainAll(GlobalOpts),                                                                                            // | || [O.4] TC_V2     ||
    /** Run composite Track 7 gate (`status` -> `rules` -> optional `track <dir>`). */                               // | || [O.4] TC_D3     ||
    Gate {                                                                                                           // | || [O.4] TC_V3     ||
        /** Merged global options controlling verbosity, strictness, and output format. */                           // | || [O.4] TC_F3A    ||
        opts: GlobalOpts,                                                                                            // | || [O.4] TC_P3A    ||
        /** Optional Track directory appended as Stage 3 of the gate pipeline. */                                    // | || [O.4] TC_F3B    ||
        dir: Option<PathBuf>,                                                                                        // | || [O.4] TC_P3B    ||
    },                                                                                                               // | || [O.4] TC_E3     ||
    /** Display all `7` registered Track 7 unified toolchain stages. */                                              // | || [O.4] TC_D4     ||
    Stages(GlobalOpts),                                                                                              // | || [O.4] TC_V4     ||
    /** Show unified Track 7 toolchain and validator readiness summary. */                                           // | || [O.4] TC_D5     ||
    Status(GlobalOpts),                                                                                              // | || [O.4] TC_V5     ||
    /** Print unified Track 7 toolchain version and coordinate metadata. */                                          // | || [O.4] TC_D6     ||
    Version,                                                                                                         // | || [O.4] TC_V6     ||
    /** Print unified Track 7 toolchain usage guide. */                                                              // | || [O.4] TC_D7     ||
    Help,                                                                                                            // | || [O.4] TC_V7     ||
}                                                                                                                  // ==| || [O.4] TCMD_END  ||
// || | ---[ O.4.2: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs ([STD]) ]-------------------------------  | || [O.4.2] PODS    ||
// || | - - [ Group O.4.2.a: `CliChainStatus`, `CliChainFlightCard` & `CliChainProofSheet` ] - - - - - - - - - - - - -  | || [GRP] O.4.2.a   ||
/**
 * Quad-state T4 outcome for Rung-9G `cli::toolchain` verification (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Chain command parsed and executed cleanly (`EXIT_PROCEED`).
 * - `Await (0)`: Stage listing, version, or help inquiry settled calmly (`I-CLI-0703`).
 * - `Rollback (-1)`: Unknown stage verb (`E-CLI-0701`) or stage rollback (`E-CLI-0702`).
 * - `Halt (-2)`: Static caliper or `toolchain_self_audit()` tripwire tripped (`E-CLI-0704`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `Rollback` -> `[E-CLI-0701]` / `[E-CLI-0702]` | `Await` -> `[I-CLI-0703]` | `Halt` -> `0704`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CliChainStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /** Unified chain parsed and ran every stage cleanly (`EXIT_PROCEED`). */                                        // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Stage catalog, help, or version inquiry rested calmly (`0:AWAIT`). */                                        // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Unknown stage verb or chained stage failure rejected cleanly. */                                             // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Static pin or `toolchain_self_audit()` invariant halted fail-closed. */                                      // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD summarizing `cli::toolchain` readiness.
 *
 * # Fields
 * - `stage_count`: Registered Track 7 chain stages (`7`).
 * - `dar_subcode`: Zero when clean, else `DIAG_CLI_CHAIN_*` subcode (`701..=704`).
 * - `macro_cpi`: Macro CPI- self-audit clarity (`+1` or `-2`).
 * - `micro_si`: Micro -SI chain verdict (`+1`, `0`, `-1`, `-2`).
 * - `leaf_bit`: Earned Rung-9G leaf bit (`0x40` when ready, else `0x00`).
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`12` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_toolchain_rail_label` and `project_toolchain_tryte5`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CliChainFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /** Registered Track 7 unified toolchain stage count (`7`). */                                                   // | || [O.4] FC_F1     ||
    pub stage_count: u32,                                                                                            // | || [POD] STG_CNT   ||
    /** Zero when clean, else `DIAG_CLI_CHAIN_*` subcode (`701..=704`). */                                           // | || [O.4] FC_F2     ||
    pub dar_subcode: u32,                                                                                            // | || [POD] DAR_SUB   ||
    /** Macro CPI- self-audit clarity (`+1` or `-2`). */                                                             // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution disposition (`+1`, `0`, `-1`, `-2`). */                                                  // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Earned Rung-9G leaf bit (`CLI_CHAIN_BATON_BIT as u8 == 0x40`). */                                            // | || [O.4] FC_F5     ||
    pub leaf_bit: u8,                                                                                                // | || [POD] LEAF_BIT  ||
    /** Explicit zero tail locking 12-byte ABI layout (`0`). */                                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized by `cli::toolchain` `A.5`.
 *
 * # Fields
 * - `earned_baton`: Packed baton (`0x40 << 16 | ...`), or `0` on failure.
 * - `criteria_mask`: 4-bit pass mask across `A.1..A.4` (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `701`, `702`, or `704`.
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: proof lattice.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`16` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `701`, `702`, or `704` matching `[E-CLI-0701..0704]` on any fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CliChainProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned Rung-9G baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                             // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass). */                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else toolchain DAR subcode (`701`, `702`, or `704`). */                                     // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers T4 verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit T4 verdict (`+1` or `-2`). */                                                           // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 chain probe T4 verdict (`+1`, `0`, `-1`, `-2`). */                                                 // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Organizes `omnitool` commands (`stages`, `all`, `gate`, `fmt`, `seal`, `track`) neatly.: || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `TOOLCHAIN_STAGES` (`7` stages) and `ToolchainCmd` cleanly above `dispatch` : || [O.5] INTERMED  ||
// ||   :   so both `omnitool` binary entrypoints and library callers share one testable chain dispatcher.              : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9G `rust_opening.lib` (`0x40`) locking 12B/16B C-ABI PODs : || [O.5] ENGINE    ||
// ||   :   and `DIAG_CLI_CHAIN_0701..0704` before Block 3 argument parsing and composite gate chaining run.            : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rung-9G Unified `omnitool` Parser & Runner| [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Chain Parser | [B.2] Chain Runner | [B.3] Status Gate | [B.4] Contract        || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Chain Parser     : `lookup_toolchain_stage` & `parse_toolchain_args` (`omnitool`). | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Chain Runner     : `render_toolchain_stages`, `run_toolchain_invocation` & CLI.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Evaluator : `eval_toolchain_status` (`Proceed`/`Await`/`Rollback`/`Halt`).  | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure Y-Space boundary free of tests/main + `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Unified Toolchain Stage Lookup & POSIX Argument Parser | Z=0 PARSER ]-------------------------+ || [B.1] PARSER    ||
// || | DOC: WHAT - Resolves Track 7 stages and parses `omnitool` argv while inheriting leading global flags cleanly.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets builders run `omnitool all`, `gate`, `stages`, `fmt`, `seal`, `track`, or `--omnicheck` flatly.| || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Reuses `args::{try_consume_global_flag, collect_check_tokens, parse_check_args}` inside `B.1.1`.    | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Stage Lookup & Unified `omnitool` Argument Parser ([MIN/REQ]) ]-----------------------------------  | || [B.1.1] PARSE   ||
// || | - - [ Group B.1.1.a: `lookup_toolchain_stage` & `parse_toolchain_args` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/**
 * Looks up a Track 7 [`ToolchainStageSpec`] by stage identifier inside [`TOOLCHAIN_STAGES`].
 *
 * # Arguments
 * - `id`: Candidate lowercase stage ID (e.g. `"status"`, `"rules"`, `"fmt"`, `"seal"`, `"track"`).
 *
 * # Returns
 * `Some(&ToolchainStageSpec)` when registered, else `None`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; deterministic `O(7)` scan.
 *
 * # Diagnostic & DAR Codes
 * - `None` corresponds to `[E-CLI-0701 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.1] DOC_LKP   ||
#[must_use]                                                                                                          // | || [B.1] MU_LKP    ||
pub fn lookup_toolchain_stage(id: &str) -> Option<&'static ToolchainStageSpec> {                                     // | || [B.1] FN_LKP    ||
    TOOLCHAIN_STAGES.iter().find(|s| s.id == id)                                                                     // | || [B.1] LKP_RET   ||
}                                                                                                                    // | || [B.1] FN_LKPE   ||
/**
 * Parses unified Track 7 chain arguments for `omnitool` (excluding `argv[0]`).
 *
 * Accepts `omnicheck`/`check`/`--omnicheck`/`-c` (forwarding tail into [`parse_check_args`] while
 * inheriting leading global options), direct Track 7 tools (`fmt`, `seal`, `rules`, `track`,
 * `self-audit`, `auditors`), `all`/`--all`, `gate [track_dir]`, `stages`, `status`, `version`,
 * and `help`.
 *
 * # Arguments
 * - `args`: Slice of CLI arguments excluding executable name `argv[0]`.
 *
 * # Returns
 * `Ok(ToolchainCmd)` when syntax and operand arity are valid.
 *
 * # Errors
 * Returns `Err(CliError)` carrying `[E-CLI-0701]` or `[E-CLI-0101..0103]` on unknown verbs or
 * invalid operands.
 *
 * # Panics & Invariants
 * Never panics; pure zero-I/O POSIX argument scanner.
 *
 * # Diagnostic & DAR Codes
 * - Unknown verb -> `[E-CLI-0701 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.1] DOC_PRS   ||
pub fn parse_toolchain_args(args: &[String]) -> Result<ToolchainCmd, CliError> {                                     // | || [B.1] FN_PRS    ||
    let mut lead_opts = GlobalOpts::default();                                                                       // | || [B.1] P_OPTS    ||
    let mut help_req = false;                                                                                        // | || [B.1] P_HLP     ||
    let mut ver_req = false;                                                                                         // | || [B.1] P_VER     ||
    let mut i = 0usize;                                                                                              // | || [B.1] P_IDX     ||
    while i < args.len() {                                                                                           // | || [B.1] P_LP      ||
        let tok = args[i].as_str();                                                                                  // | || [B.1] P_TOK     ||
        if tok == "--omnicheck" || tok == "-c" || tok == "omnicheck" || tok == "check" {                             // | || [B.1] P_CHK0    ||
            let mut inv = parse_check_args(&args[i + 1..])?;                                                         // | || [B.1] P_CHK1    ||
            inv.opts.merge_from(&lead_opts);                                                                         // | || [B.1] P_CHK2    ||
            return Ok(ToolchainCmd::Check(inv));                                                                     // | || [B.1] P_CHK3    ||
        }                                                                                                            // | || [B.1] P_CHKE    ||
        if matches!(tok, "fmt" | "seal" | "rules" | "track" | "self-audit" | "auditors") {                           // | || [B.1] P_DIR0    ||
            let mut inv = parse_check_args(&args[i..])?;                                                             // | || [B.1] P_DIR1    ||
            inv.opts.merge_from(&lead_opts);                                                                         // | || [B.1] P_DIR2    ||
            return Ok(ToolchainCmd::Check(inv));                                                                     // | || [B.1] P_DIR3    ||
        }                                                                                                            // | || [B.1] P_DIRE    ||
        if tok == "--all" || tok == "all" {                                                                          // | || [B.1] P_ALL0    ||
            let (mut t_opts, t_pos, t_hlp, t_ver) = collect_check_tokens(&args[i + 1..])?;                           // | || [B.1] P_ALL1    ||
            if t_hlp { return Ok(ToolchainCmd::Help); }                                                              // | || [B.1] P_ALL2    ||
            if t_ver {                                                                                               // | || [B.1] P_ALL3    ||
                return Err(CliError::with_code(                                                                      // | || [B.1] P_ALL4    ||
                    DIAG_CLI_CHAIN_UNKNOWN_STAGE, "unexpected -V/--version with 'all'",                              // | || [B.1] P_ALL5    ||
                ));                                                                                                  // | || [B.1] P_ALL6    ||
            }                                                                                                        // | || [B.1] P_ALL7    ||
            require_no_operands("all", &t_pos)?;                                                                     // | || [B.1] P_ALL8    ||
            t_opts.merge_from(&lead_opts);                                                                           // | || [B.1] P_ALL9    ||
            return Ok(ToolchainCmd::ChainAll(t_opts));                                                               // | || [B.1] P_ALL10   ||
        }                                                                                                            // | || [B.1] P_ALLE    ||
        if tok == "gate" {                                                                                           // | || [B.1] P_GT0     ||
            let (mut t_opts, t_pos, t_hlp, t_ver) = collect_check_tokens(&args[i + 1..])?;                           // | || [B.1] P_GT1     ||
            if t_hlp { return Ok(ToolchainCmd::Help); }                                                              // | || [B.1] P_GT2     ||
            if t_ver {                                                                                               // | || [B.1] P_GT3     ||
                return Err(CliError::with_code(                                                                      // | || [B.1] P_GT4     ||
                    DIAG_CLI_CHAIN_UNKNOWN_STAGE, "unexpected -V/--version with 'gate'",                             // | || [B.1] P_GT5     ||
                ));                                                                                                  // | || [B.1] P_GT6     ||
            }                                                                                                        // | || [B.1] P_GT7     ||
            if t_pos.len() > 1 {                                                                                     // | || [B.1] P_GT8     ||
                return Err(CliError::with_code(                                                                      // | || [B.1] P_GT9     ||
                    DIAG_CLI_CHAIN_UNKNOWN_STAGE, "'gate' accepts at most one <track_dir>",                          // | || [B.1] P_GT10    ||
                ));                                                                                                  // | || [B.1] P_GT11    ||
            }                                                                                                        // | || [B.1] P_GT12    ||
            t_opts.merge_from(&lead_opts);                                                                           // | || [B.1] P_GT13    ||
            return Ok(ToolchainCmd::Gate { opts: t_opts, dir: t_pos.first().map(PathBuf::from) });                   // | || [B.1] P_GT14    ||
        }                                                                                                            // | || [B.1] P_GTE     ||
        if tok == "stages" {                                                                                         // | || [B.1] P_SG0     ||
            let (mut t_opts, t_pos, t_hlp, t_ver) = collect_check_tokens(&args[i + 1..])?;                           // | || [B.1] P_SG1     ||
            if t_hlp { return Ok(ToolchainCmd::Help); }                                                              // | || [B.1] P_SG2     ||
            if t_ver {                                                                                               // | || [B.1] P_SG3     ||
                return Err(CliError::with_code(                                                                      // | || [B.1] P_SG4     ||
                    DIAG_CLI_CHAIN_UNKNOWN_STAGE, "unexpected -V/--version with 'stages'",                           // | || [B.1] P_SG5     ||
                ));                                                                                                  // | || [B.1] P_SG6     ||
            }                                                                                                        // | || [B.1] P_SG7     ||
            require_no_operands("stages", &t_pos)?;                                                                  // | || [B.1] P_SG8     ||
            t_opts.merge_from(&lead_opts);                                                                           // | || [B.1] P_SG9     ||
            return Ok(ToolchainCmd::Stages(t_opts));                                                                 // | || [B.1] P_SG10    ||
        }                                                                                                            // | || [B.1] P_SGE     ||
        if tok == "status" {                                                                                         // | || [B.1] P_ST0     ||
            let (mut t_opts, t_pos, t_hlp, t_ver) = collect_check_tokens(&args[i + 1..])?;                           // | || [B.1] P_ST1     ||
            if t_hlp { return Ok(ToolchainCmd::Help); }                                                              // | || [B.1] P_ST2     ||
            if t_ver {                                                                                               // | || [B.1] P_ST3     ||
                return Err(CliError::with_code(                                                                      // | || [B.1] P_ST4     ||
                    DIAG_CLI_CHAIN_UNKNOWN_STAGE, "unexpected -V/--version with 'status'",                           // | || [B.1] P_ST5     ||
                ));                                                                                                  // | || [B.1] P_ST6     ||
            }                                                                                                        // | || [B.1] P_ST7     ||
            require_no_operands("status", &t_pos)?;                                                                  // | || [B.1] P_ST8     ||
            t_opts.merge_from(&lead_opts);                                                                           // | || [B.1] P_ST9     ||
            return Ok(ToolchainCmd::Status(t_opts));                                                                 // | || [B.1] P_ST10    ||
        }                                                                                                            // | || [B.1] P_STE     ||
        if tok == "version" {                                                                                        // | || [B.1] P_VR0     ||
            let rest: Vec<&str> = args[i + 1..].iter().map(String::as_str).collect();                                // | || [B.1] P_VR1     ||
            require_no_operands("version", &rest)?;                                                                  // | || [B.1] P_VR2     ||
            return Ok(ToolchainCmd::Version);                                                                        // | || [B.1] P_VR3     ||
        }                                                                                                            // | || [B.1] P_VRE     ||
        if tok == "help" { return Ok(ToolchainCmd::Help); }                                                          // | || [B.1] P_HLP2    ||
        match try_consume_global_flag(args, &mut i, &mut lead_opts, &mut help_req, &mut ver_req)? {                  // | || [B.1] P_FLG     ||
            FlagStep::Consumed => {                                                                                  // | || [B.1] P_FC0     ||
                if help_req { return Ok(ToolchainCmd::Help); }                                                       // | || [B.1] P_FC1     ||
                if ver_req { return Ok(ToolchainCmd::Version); }                                                     // | || [B.1] P_FC2     ||
            }                                                                                                        // | || [B.1] P_FCE     ||
            FlagStep::DoubleDash => {                                                                                // | || [B.1] P_DD0     ||
                return Err(CliError::with_code(                                                                      // | || [B.1] P_DD1     ||
                    DIAG_CLI_CHAIN_UNKNOWN_STAGE,                                                                    // | || [B.1] P_DD2     ||
                    "unexpected '--' without toolchain subcommand (run 'omnitool --help')",                          // | || [B.1] P_DD3     ||
                ));                                                                                                  // | || [B.1] P_DD4     ||
            }                                                                                                        // | || [B.1] P_DDE     ||
            FlagStep::NotAnOption => {                                                                               // | || [B.1] P_UK0     ||
                return Err(CliError::with_code(                                                                      // | || [B.1] P_UK1     ||
                    DIAG_CLI_CHAIN_UNKNOWN_STAGE,                                                                    // | || [B.1] P_UK2     ||
                    format!("unknown toolchain command '{tok}' (run 'omnitool --help')"),                            // | || [B.1] P_UK3     ||
                ));                                                                                                  // | || [B.1] P_UK4     ||
            }                                                                                                        // | || [B.1] P_UKE     ||
        }                                                                                                            // | || [B.1] P_FLGE    ||
    }                                                                                                                // | || [B.1] P_LPE     ||
    if help_req { return Ok(ToolchainCmd::Help); }                                                                   // | || [B.1] P_EH      ||
    if ver_req { return Ok(ToolchainCmd::Version); }                                                                 // | || [B.1] P_EV      ||
    Err(CliError::with_code(                                                                                         // | || [B.1] P_MS0     ||
        DIAG_CLI_CHAIN_UNKNOWN_STAGE, "missing toolchain command (run 'omnitool --help')",                           // | || [B.1] P_MS1     ||
    ))                                                                                                             // ==| || [B.1] P_MSE     ||
}                                                                                                                    // | || [B.1] FN_PRSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Unified `omnitool` Stage Renderer & Chain Executor | Z=0 EXECUTOR ]-------------------------+ || [B.2] EXECUTOR  ||
// || | DOC: WHAT - Executes `ToolchainCmd` (`Check`, `ChainAll`, `Gate`, `Stages`, `Status`, `Version`, `Help`).       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `omnitool` binary entrypoints thin and testable against arbitrary in-memory `Write` sinks.    | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `render_toolchain_stages`, `run_toolchain_invocation`, and `run_toolchain_cli` inside `B.2.1`.      | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Stage Listing, Invocation Dispatch & Top-Level Runner ([MIN/REQ]) ]-------------------------------  | || [B.2.1] RUN     ||
// || | - - [ Group B.2.1.a: `render_toolchain_stages`, `run_toolchain_invocation` & `run_toolchain_cli` ] - - - - - -  | || [GRP] B.2.1.a   ||
/**
 * Renders the `7`-stage Track 7 toolchain roster into `out` in Text, Compact, or JSON format.
 *
 * # Arguments
 * - `opts`: Active [`GlobalOpts`] controlling `Text`, `Compact`, or `Json` rendering.
 * - `out`: Mutable [`Write`] sink receiving the formatted stage roster.
 *
 * # Returns
 * `()` (best-effort terminal writer).
 *
 * # Panics & Invariants
 * Never panics; emits single-line valid 7-bit ASCII JSON when `opts.format == OutputFormat::Json`.
 *
 * # Diagnostic & DAR Codes
 * - Informational listing aligns with `[I-CLI-0703 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [B.2] DOC_STG   ||
pub fn render_toolchain_stages(opts: &GlobalOpts, out: &mut impl Write) {                                            // | || [B.2] FN_STG    ||
    match opts.format {                                                                                              // | || [B.2] STG_M     ||
        OutputFormat::Json => {                                                                                      // | || [B.2] STG_J0    ||
            let mut s = format!(                                                                                     // | || [B.2] STG_J1    ||
                concat!(                                                                                             // | || [B.2] STG_J2A   ||
                    "{{\"tool\":\"{}\",\"label\":\"stages\",",                                                       // | || [B.2] STG_J2B   ||
                    "\"stage_count\":{},\"verdict\":\"+1:PROCEED\",\"stages\":[",                                    // | || [B.2] STG_J2C   ||
                ),                                                                                                   // | || [B.2] STG_J2D   ||
                TOOLCHAIN_BINARY_NAME, TOOLCHAIN_STAGES.len(),                                                       // | || [B.2] STG_J3    ||
            );                                                                                                       // | || [B.2] STG_J4    ||
            for (idx, st) in TOOLCHAIN_STAGES.iter().enumerate() {                                                   // | || [B.2] STG_JLP   ||
                if idx > 0 { s.push(','); }                                                                          // | || [B.2] STG_JC    ||
                s.push_str(&format!(                                                                                 // | || [B.2] STG_JO0   ||
                    "{{\"id\":\"{}\",\"command\":\"{}\",\"summary\":\"{}\"}}",                                       // | || [B.2] STG_JO1   ||
                    escape_json_str(st.id),                                                                          // | || [B.2] STG_JO2   ||
                    escape_json_str(st.command),                                                                     // | || [B.2] STG_JO3   ||
                    escape_json_str(st.summary),                                                                     // | || [B.2] STG_JO4   ||
                ));                                                                                                  // | || [B.2] STG_JO5   ||
            }                                                                                                        // | || [B.2] STG_JLPE  ||
            s.push_str("]}");                                                                                        // | || [B.2] STG_J5    ||
            let _ = writeln!(out, "{s}");                                                                            // | || [B.2] STG_J6    ||
        }                                                                                                            // | || [B.2] STG_JE    ||
        OutputFormat::Compact => {                                                                                   // | || [B.2] STG_C0    ||
            let _ = writeln!(                                                                                        // | || [B.2] STG_C1    ||
                out, "[stages] count={} verdict=+1:PROCEED", TOOLCHAIN_STAGES.len(),                                 // | || [B.2] STG_C2    ||
            );                                                                                                       // | || [B.2] STG_C3    ||
        }                                                                                                            // | || [B.2] STG_CE    ||
        OutputFormat::Text => {                                                                                      // | || [B.2] STG_T0    ||
            if !opts.quiet {                                                                                         // | || [B.2] STG_TQ    ||
                let tag = DIAG_CLI_CHAIN_LIST_AWAIT.format_tag();                                                    // | || [B.2] STG_T1    ||
                let _ = writeln!(                                                                                    // | || [B.2] STG_T2    ||
                    out, "OMNITOOL [{tag}] REGISTERED STAGES ({}):", TOOLCHAIN_STAGES.len(),                         // | || [B.2] STG_T3    ||
                );                                                                                                   // | || [B.2] STG_T4    ||
                for (idx, st) in TOOLCHAIN_STAGES.iter().enumerate() {                                               // | || [B.2] STG_TLP   ||
                    let _ = writeln!(out, "  {}. {:<12} {}", idx + 1, st.id, st.summary);                            // | || [B.2] STG_TLN   ||
                }                                                                                                    // | || [B.2] STG_TLPE  ||
            }                                                                                                        // | || [B.2] STG_TQE   ||
            let _ = writeln!(                                                                                        // | || [B.2] STG_TS0   ||
                out, "OMNITOOL [stages] count={} VERDICT: +1:PROCEED", TOOLCHAIN_STAGES.len(),                       // | || [B.2] STG_TS1   ||
            );                                                                                                       // | || [B.2] STG_TS2   ||
        }                                                                                                            // | || [B.2] STG_TE    ||
    }                                                                                                                // | || [B.2] STG_ME    ||
}                                                                                                                    // | || [B.2] FN_STGE   ||
/**
 * Executes a parsed [`ToolchainCmd`] for the unified `omnitool` Track 7 chain.
 *
 * # Arguments
 * - `cmd`: Parsed [`ToolchainCmd`] to execute.
 * - `out`: Mutable stdout [`Write`] sink.
 * - `err`: Mutable stderr [`Write`] sink.
 *
 * # Returns
 * POSIX [`ExitCode`] (`0` on `+1:PROCEED`, `1` on `-1:ROLLBACK`/`NULL:HALT`).
 *
 * # Panics & Invariants
 * Never panics; stops chained pipelines fail-fast as soon as any earlier gate fails.
 *
 * # Diagnostic & DAR Codes
 * - Chained gate failure aligns with `[E-CLI-0702 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.2] DOC_RUN   ||
pub fn run_toolchain_invocation(                                                                                     // | || [B.2] FN_RUN0   ||
    cmd: &ToolchainCmd, out: &mut impl Write, err: &mut impl Write,                                                  // | || [B.2] FN_RUN1   ||
) -> ExitCode {                                                                                                      // | || [B.2] FN_RUN2   ||
    match cmd {                                                                                                      // | || [B.2] RUN_M     ||
        ToolchainCmd::Check(inv) => run_check_invocation(inv, out, err),                                             // | || [B.2] RUN_CHK   ||
        ToolchainCmd::Status(opts) => run_check_invocation(                                                          // | || [B.2] RUN_ST0   ||
            &CheckInvocation { opts: opts.clone(), cmd: CheckCmd::Status }, out, err,                                // | || [B.2] RUN_ST1   ||
        ),                                                                                                           // | || [B.2] RUN_STE   ||
        ToolchainCmd::Stages(opts) => {                                                                              // | || [B.2] RUN_SG0   ||
            render_toolchain_stages(opts, out);                                                                      // | || [B.2] RUN_SG1   ||
            ExitCode::from(EXIT_PROCEED)                                                                             // | || [B.2] RUN_SG2   ||
        }                                                                                                            // | || [B.2] RUN_SGE   ||
        ToolchainCmd::ChainAll(opts) => {                                                                            // | || [B.2] RUN_AL0   ||
            let st_code = run_check_invocation(                                                                      // | || [B.2] RUN_AL1   ||
                &CheckInvocation { opts: opts.clone(), cmd: CheckCmd::Status }, out, err,                            // | || [B.2] RUN_AL2   ||
            );                                                                                                       // | || [B.2] RUN_AL3   ||
            if st_code != ExitCode::from(EXIT_PROCEED) { return st_code; }                                           // | || [B.2] RUN_AL4   ||
            let rl_code = run_check_invocation(                                                                      // | || [B.2] RUN_AL5   ||
                &CheckInvocation {                                                                                   // | || [B.2] RUN_AL6   ||
                    opts: opts.clone(),                                                                              // | || [B.2] RUN_AL7   ||
                    cmd: CheckCmd::Rules { dir: opts.rules_dir.clone() },                                            // | || [B.2] RUN_AL8   ||
                },                                                                                                   // | || [B.2] RUN_AL9   ||
                out, err,                                                                                            // | || [B.2] RUN_AL10  ||
            );                                                                                                       // | || [B.2] RUN_AL11  ||
            if opts.format == OutputFormat::Text && !opts.quiet {                                                    // | || [B.2] RUN_AL12  ||
                let ok = rl_code == ExitCode::from(EXIT_PROCEED);                                                    // | || [B.2] RUN_AL12B ||
                let v = if ok { "+1:PROCEED" } else { "-1:ROLLBACK" };                                               // | || [B.2] RUN_AL13  ||
                let _ = writeln!(out, "OMNITOOL [chain-all] gates=2 VERDICT: {v}");                                  // | || [B.2] RUN_AL14  ||
            }                                                                                                        // | || [B.2] RUN_AL15  ||
            rl_code                                                                                                  // | || [B.2] RUN_AL16  ||
        }                                                                                                            // | || [B.2] RUN_ALE   ||
        ToolchainCmd::Gate { opts, dir } => {                                                                        // | || [B.2] RUN_GT0   ||
            let st_code = run_check_invocation(                                                                      // | || [B.2] RUN_GT1   ||
                &CheckInvocation { opts: opts.clone(), cmd: CheckCmd::Status }, out, err,                            // | || [B.2] RUN_GT2   ||
            );                                                                                                       // | || [B.2] RUN_GT3   ||
            if st_code != ExitCode::from(EXIT_PROCEED) { return st_code; }                                           // | || [B.2] RUN_GT4   ||
            let rl_code = run_check_invocation(                                                                      // | || [B.2] RUN_GT5   ||
                &CheckInvocation {                                                                                   // | || [B.2] RUN_GT6   ||
                    opts: opts.clone(),                                                                              // | || [B.2] RUN_GT7   ||
                    cmd: CheckCmd::Rules { dir: opts.rules_dir.clone() },                                            // | || [B.2] RUN_GT8   ||
                },                                                                                                   // | || [B.2] RUN_GT9   ||
                out, err,                                                                                            // | || [B.2] RUN_GT10  ||
            );                                                                                                       // | || [B.2] RUN_GT11  ||
            if rl_code != ExitCode::from(EXIT_PROCEED) { return rl_code; }                                           // | || [B.2] RUN_GT12  ||
            let (gates, final_code) = if let Some(d) = dir {                                                         // | || [B.2] RUN_GT13  ||
                let tk_code = run_check_invocation(                                                                  // | || [B.2] RUN_GT14  ||
                    &CheckInvocation {                                                                               // | || [B.2] RUN_GT15  ||
                        opts: opts.clone(),                                                                          // | || [B.2] RUN_GT16  ||
                        cmd: CheckCmd::Track { dir: d.clone() },                                                     // | || [B.2] RUN_GT17  ||
                    },                                                                                               // | || [B.2] RUN_GT18  ||
                    out, err,                                                                                        // | || [B.2] RUN_GT19  ||
                );                                                                                                   // | || [B.2] RUN_GT20  ||
                (3usize, tk_code)                                                                                    // | || [B.2] RUN_GT21  ||
            } else {                                                                                                 // | || [B.2] RUN_GT22  ||
                (2usize, rl_code)                                                                                    // | || [B.2] RUN_GT23  ||
            };                                                                                                       // | || [B.2] RUN_GT24  ||
            if opts.format == OutputFormat::Text && !opts.quiet {                                                    // | || [B.2] RUN_GT25  ||
                let ok = final_code == ExitCode::from(EXIT_PROCEED);                                                 // | || [B.2] RUN_GT25B ||
                let v = if ok { "+1:PROCEED" } else { "-1:ROLLBACK" };                                               // | || [B.2] RUN_GT26  ||
                let _ = writeln!(out, "OMNITOOL [gate] gates={gates} VERDICT: {v}");                                 // | || [B.2] RUN_GT27  ||
            }                                                                                                        // | || [B.2] RUN_GT28  ||
            final_code                                                                                               // | || [B.2] RUN_GT29  ||
        }                                                                                                            // | || [B.2] RUN_GTE   ||
        ToolchainCmd::Version => {                                                                                   // | || [B.2] RUN_V0    ||
            let _ = write!(out, "{TOOLCHAIN_BINARY_NAME} v{BINARY_VERSION} ");                                       // | || [B.2] RUN_V1    ||
            let _ = writeln!(out, "(Track 7 Unified Chain | {CRATE_STANDARD})");                                     // | || [B.2] RUN_V2    ||
            ExitCode::from(EXIT_PROCEED)                                                                             // | || [B.2] RUN_V3    ||
        }                                                                                                            // | || [B.2] RUN_VE    ||
        ToolchainCmd::Help => {                                                                                      // | || [B.2] RUN_H0    ||
            write_toolchain_help(out);                                                                               // | || [B.2] RUN_H1    ||
            ExitCode::from(EXIT_PROCEED)                                                                             // | || [B.2] RUN_H2    ||
        }                                                                                                            // | || [B.2] RUN_HE    ||
    }                                                                                                                // | || [B.2] RUN_ME    ||
}                                                                                                                    // | || [B.2] FN_RUNE   ||
/**
 * Runs the unified `omnitool` Track 7 CLI over `args` (excluding `argv[0]`).
 *
 * # Arguments
 * - `args`: CLI arguments excluding executable name `argv[0]`.
 * - `out`: Mutable stdout [`Write`] sink.
 * - `err`: Mutable stderr [`Write`] sink.
 *
 * # Returns
 * POSIX [`ExitCode`] (`0` on proceed, `1` on rollback/halt, `2` on usage error).
 *
 * # Panics & Invariants
 * Never panics; writes coded `[ERR ] [<DAR>] <msg>` + usage guide on parse failure.
 *
 * # Diagnostic & DAR Codes
 * - Parse errors carry `[E-CLI-0701]` or `[E-CLI-0101..0103]` and return `EXIT_USAGE` (`2`).
 */                                                                                                                  // | || [B.2] DOC_CLI   ||
pub fn run_toolchain_cli(                                                                                            // | || [B.2] FN_CLI0   ||
    args: &[String], out: &mut impl Write, err: &mut impl Write,                                                     // | || [B.2] FN_CLI1   ||
) -> ExitCode {                                                                                                      // | || [B.2] FN_CLI2   ||
    match parse_toolchain_args(args) {                                                                               // | || [B.2] CLI_M     ||
        Ok(cmd) => run_toolchain_invocation(&cmd, out, err),                                                         // | || [B.2] CLI_OK    ||
        Err(e) => {                                                                                                  // | || [B.2] CLI_ERR0  ||
            let _ = writeln!(err, "[ERR ] [{}] {e}", e.diag_code.format_tag());                                      // | || [B.2] CLI_ERR1  ||
            write_toolchain_help(err);                                                                               // | || [B.2] CLI_ERR2  ||
            ExitCode::from(EXIT_USAGE)                                                                               // | || [B.2] CLI_ERR3  ||
        }                                                                                                            // | || [B.2] CLI_ERRE  ||
    }                                                                                                                // | || [B.2] CLI_ME    ||
}                                                                                                                    // | || [B.2] FN_CLIE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Toolchain Evaluator | Z=0 PROTOCOL SURFACE ]----------------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Classifies `(stage_count, stage_ok, list_only)` into `CliChainStatus` without executing subprocess. | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Drives Block 4 Proof Sheet and Block 5 Flight Card cleanly with zero side-effects.                  | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn eval_toolchain_status` inside `B.3.1`.                                               | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Toolchain Status Selector ([STD]) ]----------------------------------------------------  | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_toolchain_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Classifies unified toolchain stage counts and run state into a [`CliChainStatus`].
 *
 * # Arguments
 * - `stage_count`: Observed count of registered Track 7 chain stages (`7`).
 * - `stage_ok`: `true` when the chained stage exited cleanly (`EXIT_PROCEED`).
 * - `list_only`: `true` when rendering `stages`/`help`/`version` at calm `0:AWAIT`.
 *
 * # Returns
 * [`CliChainStatus::Proceed`], `Await`, `Rollback`, or `Halt`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - Zero stages -> `[E-CLI-0704]` | `!stage_ok` -> `[E-CLI-0702]` | `list_only` -> `I-CLI-0703`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_toolchain_status(                                                                                  // | || [B.3] FN_EV0    ||
    stage_count: usize, stage_ok: bool, list_only: bool,                                                             // | || [B.3] FN_EV1    ||
) -> CliChainStatus {                                                                                                // | || [B.3] FN_EV2    ||
    let _ = DIAG_CLI_CHAIN_STAGE_ROLLBACK;                                                                           // | || [B.3] EV_D0     ||
    if stage_count != CLI_CHAIN_STAGE_COUNT {                                                                        // | || [B.3] EV_CNT    ||
        CliChainStatus::Halt                                                                                         // | || [B.3] EV_H      ||
    } else if !stage_ok {                                                                                            // | || [B.3] EV_RB     ||
        CliChainStatus::Rollback                                                                                     // | || [B.3] EV_R      ||
    } else if list_only {                                                                                            // | || [B.3] EV_AW     ||
        CliChainStatus::Await                                                                                        // | || [B.3] EV_A      ||
    } else {                                                                                                         // | || [B.3] EV_OK     ||
        CliChainStatus::Proceed                                                                                    // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Runs `omnitool stages`, `all`, `gate`, `fmt`, `seal`, and `track` with clear verdicts. : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Reuses `args.rs` flag scanning and `dispatch.rs` execution cleanly so leading    : || [B.4] INTERMED  ||
// ||   :   flags merge without losing `-v`, `-q`, `-s`, `--format`, or `--scope`.                                      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9G `rust_body.lib` emitting coded `DIAG_CLI_CHAIN_*`      : || [B.4] ENGINE    ||
// ||   :   diagnostics with strict `no_leak=true` separation ahead of Block 4 `A.1..A.5` proofs.                       : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9G Chain 4x4 DAR   | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-9G Toolchain 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-----------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-9G unified `omnitool` chain 4x4 bench verifying 7 stages & flag inheritance.    | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 5 compile-time calipers pinning Rev 5, `0x40`, `7` stages & 12B/16B PODs.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `toolchain_self_audit` verifying unique stages, `gate`/`all` & fault reject. | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `toolchain_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.    | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite across `stages`, `gate`, `all` & C.4 Commit.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `toolchain_proof_sheet` (16B POD, 1x eval, earned baton `0x40`).  | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (I-CLI-0703) | -1:ROLLBACK (E-CLI-0701/0702) | NULL:HALT (E-CLI-0704).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (5 Compile-Time Chain Calipers) | Z=0 CALIBERS ]----------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 5 compile-time `const _: () = assert!` calipers across Rev 5, baton `0x40`, 7 stages & PODs.  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if stage counts, baton bit, or 12B/16B C-ABI layouts drift.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` prior to Block 5 Flight Card construction.                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Toolchain ABI, Stage Count & POD Layout Calipers ([MIN/REQ]) ]-----------------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Five Zero-Cost Compile-Time Calipers ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(CLI_CHAIN_INTERFACE_REV == 5 && CLI_CHAIN_BATON_BIT == 0x40);                                // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] STG_0     ||
    TOOLCHAIN_STAGES.len() == CLI_CHAIN_STAGE_COUNT && CLI_CHAIN_STAGE_COUNT == 7                                    // | || [A.1] STG_1     ||
);                                                                                                                 // ==| || [A.1] STG_PIN   ||
const _: () = assert!(core::mem::size_of::<CliChainFlightCard>() == 12);                                           // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CliChainProofSheet>() == 16);                                           // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CliChainStatus::Proceed as i8) == 1 && (CliChainStatus::Await as i8) == 0                                       // | || [A.1] T4_POS    ||
        && (CliChainStatus::Rollback as i8) == -1 && (CliChainStatus::Halt as i8) == -2                              // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Chain Self-Audit) | Z=0 RUNTIME PROBE ]-------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `toolchain_self_audit` proving 7 unique stages, `all`/`gate`/`stages` parsing & fault reject.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures unified `omnitool` flag inheritance and unknown-verb rejection stay locked before release.  | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory probes invoked by Block 4 Triad and `cli::mod::cli_self_audit()`.         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Stage & Parser Self-Audit ([MIN/REQ]) ]-------------------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `toolchain_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies stage registry uniqueness, flag merging, and fault rejection for `cli::toolchain`.
 *
 * # Arguments
 * None (pure in-memory stage and parser audit; zero disk I/O).
 *
 * # Returns
 * `Ok(())` when all `7` stages are non-empty and unique and `parse_toolchain_args` contracts hold.
 *
 * # Errors
 * Returns `Err("[E-CLI-0704] cli::toolchain self-audit failed: ...")` on any chain drift.
 *
 * # Panics & Invariants
 * Never panics; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Failure trips `[E-CLI-0704 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn toolchain_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] SELF      ||
    let _ = DIAG_CLI_CHAIN_SELF_AUDIT_HALT;                                                                          // | || [A.2] SA_D0     ||
    for (i, a) in TOOLCHAIN_STAGES.iter().enumerate() {                                                              // | || [A.2] SA_LP1    ||
        if a.id.is_empty() || a.command.is_empty() || a.summary.is_empty() {                                         // | || [A.2] SA_EMP0   ||
            return Err("[E-CLI-0704] cli::toolchain self-audit failed: empty stage field");                          // | || [A.2] SA_EMP1   ||
        }                                                                                                            // | || [A.2] SA_EMPE   ||
        for b in TOOLCHAIN_STAGES.iter().skip(i + 1) {                                                               // | || [A.2] SA_LP2    ||
            if a.id == b.id {                                                                                        // | || [A.2] SA_DUP0   ||
                return Err("[E-CLI-0704] cli::toolchain self-audit failed: duplicate stage id");                     // | || [A.2] SA_DUP1   ||
            }                                                                                                        // | || [A.2] SA_DUPE   ||
        }                                                                                                            // | || [A.2] SA_LP2E   ||
    }                                                                                                                // | || [A.2] SA_LP1E   ||
    let bogus = vec!["bogus-chain".to_string()];                                                                     // | || [A.2] SA_BOG    ||
    let ok_all = vec!["-v".to_string(), "all".to_string()];                                                          // | || [A.2] SA_ALL    ||
    let ok_stg = vec!["stages".to_string()];                                                                         // | || [A.2] SA_STG    ||
    if lookup_toolchain_stage("status").is_none()                                                                    // | || [A.2] SA_C1     ||
        || lookup_toolchain_stage("track").is_none()                                                                 // | || [A.2] SA_C2     ||
        || parse_toolchain_args(&bogus).is_ok()                                                                      // | || [A.2] SA_C3     ||
        || !matches!(parse_toolchain_args(&ok_all), Ok(ToolchainCmd::ChainAll(o)) if o.verbose)                      // | || [A.2] SA_C4     ||
        || !matches!(parse_toolchain_args(&ok_stg), Ok(ToolchainCmd::Stages(_)))                                     // | || [A.2] SA_C5     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-CLI-0704] cli::toolchain self-audit failed: parser contract drifted");                        // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `toolchain_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.   | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if self-audit breaks before Block 5 emits Flight Cards or commits batons.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `toolchain_self_audit` + `eval_toolchain_status` cleanly inside `A.3.1`.                   | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `toolchain_triad_gate` & O(1) DAR Localization ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `cli::toolchain`, returning [`CliChainStatus`].
 *
 * # Arguments
 * - `stage_ok`: `true` when chained stages exited cleanly (`EXIT_PROCEED`).
 * - `list_only`: `true` when probing informational `stages`/`help`/`version` rest state.
 *
 * # Returns
 * `Halt` (self-audit fail), `Rollback` (`!stage_ok`), `Await` (`list_only`), or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics; runs [`toolchain_self_audit`] fail-closed first.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit fail -> `[E-CLI-0704]` | stage rollback -> `0702` | list -> `I-CLI-0703`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn toolchain_triad_gate(stage_ok: bool, list_only: bool) -> CliChainStatus {                                     // | || [A.3] TRIAD_FN  ||
    if toolchain_self_audit().is_err() { return CliChainStatus::Halt; }                                              // | || [A.3] GATE_WIRE ||
    eval_toolchain_status(TOOLCHAIN_STAGES.len(), stage_ok, list_only)                                             // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=toolchain_self_audit@R10 | A.3=toolchain_triad_gate@R15 | A.4=unit_suite@R5   | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies `stages`, `gate`, `all`, direct tool forwarding, Proof Sheet & C.4 Commit Law cleanly.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline CLI Toolchain Tests ([STD]) ]-------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    fn v(items: &[&str]) -> Vec<String> { items.iter().map(|s| (*s).to_string()).collect() }                         // | || [A.4] HLP_V     ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_toolchain_sec1_always_pass_stages_gate_and_forwarding() {                                                // | || [A.4] SEC1_PASS ||
        assert!(matches!(parse_toolchain_args(&v(&["-v", "gate"])), Ok(ToolchainCmd::Gate { .. })));                 // | || [A.4] T1_1      ||
        assert!(matches!(parse_toolchain_args(&v(&["auditors"])), Ok(ToolchainCmd::Check(_))));                      // | || [A.4] T1_2      ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T1_OUT    ||
        let mut err = Vec::new();                                                                                    // | || [A.4] T1_ERR    ||
        let c = run_toolchain_cli(&v(&["stages", "--format=json"]), &mut out, &mut err);                             // | || [A.4] T1_RUN    ||
        assert_eq!(c, ExitCode::from(EXIT_PROCEED));                                                                 // | || [A.4] T1_EX     ||
        assert!(String::from_utf8_lossy(&out).contains("\"stage_count\":7"));                                        // | || [A.4] T1_CHK    ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_toolchain_sec2_never_fail_rejects_unknown_stage() {                                                      // | || [A.4] SEC2_FAIL ||
        assert!(parse_toolchain_args(&v(&[])).is_err());                                                             // | || [A.4] T2_1      ||
        assert!(parse_toolchain_args(&v(&["unknown-stage"])).is_err());                                              // | || [A.4] T2_2      ||
        assert!(parse_toolchain_args(&v(&["gate", "a", "b"])).is_err());                                             // | || [A.4] T2_3      ||
        assert_eq!(toolchain_triad_gate(false, false), CliChainStatus::Rollback);                                    // | || [A.4] T2_4      ||
        let ps_bad = toolchain_proof_sheet(false, false);                                                            // | || [A.4] T2_PS     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T2_BTN    ||
        assert_eq!(ps_bad.escalation_code, 702);                                                                     // | || [A.4] T2_ESC    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_toolchain_sec3_invariants_seven_stages_and_await() {                                                     // | || [A.4] SEC3_INV  ||
        assert!(toolchain_static_proof());                                                                           // | || [A.4] T3_1      ||
        assert_eq!(TOOLCHAIN_STAGES.len(), 7);                                                                       // | || [A.4] T3_2      ||
        assert_eq!(toolchain_triad_gate(true, true), CliChainStatus::Await);                                         // | || [A.4] T3_3      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_toolchain_sec4_emergence_proof_card_and_commit() {                                                       // | || [A.4] SEC4_EMER ||
        let ps = toolchain_proof_sheet(true, false);                                                                 // | || [A.4] T4_PS     ||
        let card = toolchain_flight_card(true, false);                                                               // | || [A.4] T4_CARD   ||
        assert!(toolchain_self_audit().is_ok());                                                                     // | || [A.4] T4_SA     ||
        assert!(is_toolchain_ready() && toolchain_status() == "READY");                                              // | || [A.4] T4_RDY    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MSK    ||
        assert_eq!(ps.earned_baton >> 16, CLI_CHAIN_BATON_BIT);                                                      // | || [A.4] T4_BTN    ||
        assert_eq!(project_toolchain_rail_label(&card), "CLEAR:PROCEED");                                            // | || [A.4] T4_RL     ||
        assert!(can_commit_toolchain(&card));                                                                        // | || [A.4] T4_CMT    ||
        assert_eq!(commit_toolchain_baton(&card), Ok(CLI_CHAIN_BATON_BIT));                                          // | || [A.4] T4_OK     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]---------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CliChainProofSheet` evaluating A.1..A.4 once (`1x`) & releasing `0x40`.            | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `toolchain_self_audit()` re-runs in Block 5 and feeds Rung-9 hub `0x7F`.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `toolchain_static_proof` certifies A.1 at compile time; `toolchain_proof_sheet` drives `C.1`.       | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `toolchain_static_proof` & `toolchain_proof_sheet` ] - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-9G chain ABI, baton `0x40`, 7 stages & POD sizes.
 *
 * # Arguments
 * None (zero-argument compile-time axiom predicate).
 *
 * # Returns
 * `true` when Rev 5, baton `0x40`, `7` stages, and 12B/16B C-ABI POD sizes hold.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Returning `false` triggers `[E-CLI-0704 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn toolchain_static_proof() -> bool {                                                                      // | || [A.5] FN_SP     ||
    CLI_CHAIN_INTERFACE_REV == 5                                                                                     // | || [A.5] SP_1      ||
        && CLI_CHAIN_BATON_BIT == 0x40                                                                               // | || [A.5] SP_2      ||
        && TOOLCHAIN_STAGES.len() == CLI_CHAIN_STAGE_COUNT                                                           // | || [A.5] SP_3      ||
        && core::mem::size_of::<CliChainFlightCard>() == 12                                                          // | || [A.5] SP_4      ||
        && core::mem::size_of::<CliChainProofSheet>() == 16                                                        // ==| || [A.5] SP_5      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`CliChainProofSheet`].
 *
 * # Arguments
 * - `stage_ok`: `true` when chained stages exited cleanly (`EXIT_PROCEED`).
 * - `list_only`: `true` when rendering informational `stages`/`help`/`version` at `0:AWAIT`.
 *
 * # Returns
 * Fixed 16-byte [`CliChainProofSheet`] releasing `earned_baton` (`0x40 << 16 | ...`) strictly
 * when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` evaluation (`reserved == 0`).
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `0` | stage rollback -> `702` | self-audit fail -> `704`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn toolchain_proof_sheet(stage_ok: bool, list_only: bool) -> CliChainProofSheet {                                // | || [A.5] FN_PS     ||
    let sec1: i8 = if toolchain_static_proof() { 1 } else { -2 };                                                    // | || [A.5] PS_S1     ||
    let sec2: i8 = if toolchain_self_audit().is_ok() { 1 } else { -2 };                                              // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_toolchain_status(TOOLCHAIN_STAGES.len(), stage_ok, list_only) as i8                                     // | || [A.5] PS_S3B    ||
    } else { CliChainStatus::Halt as i8 };                                                                           // | || [A.5] PS_S3E    ||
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
        else if sec1 <= 0 || sec2 <= 0 { 704 }                                                                       // | || [A.5] PS_E1     ||
        else { 702 };                                                                                                // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CLI_CHAIN_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                  // ==| || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    CliChainProofSheet {                                                                                             // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code,                                                          // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L3     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms `omnitool stages`, `all`, and `gate` parse cleanly and reject bad commands.   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 5 compile-time calipers, 7-stage self-audit, Signal Triad, DAR_MAP,        : || [A.6] INTERMED  ||
// ||   :   4-section tests, and a 16B `CliChainProofSheet` with zero disk mutation.                                    : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9G DAR bench releasing baton `0x40` strictly when unified : || [A.6] ENGINE    ||
// ||   :   chain stages and parsers verify cleanly ahead of Block 5 `C.1` Flight Card & `C.4` Commit Law.              : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=cli | subsystems=3                      : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=4 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true                  : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `toolchain_flight_card`, `is_toolchain_ready` & status probe.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Double-Rail / Tryte5 projectors + 4 safe-stop exit positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CLI_CHAIN_MODULE_ID`, `CLI_CHAIN_SEALED` & Block 4 A.5 ref.     | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_toolchain`, `commit_toolchain_baton` & contract.     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `toolchain_proof_sheet` once (`1x`), builds 12B `CliChainFlightCard` & readiness API.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect prevents unverified chain stage rosters from releasing leaf baton `0x40` upward.    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `toolchain_flight_card`, `is_toolchain_ready`, and `toolchain_status` inside `C.1.1`.               | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------  | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`CliChainFlightCard`] from Block 4 `A.5` [`toolchain_proof_sheet`].
 *
 * # Arguments
 * - `stage_ok`: `true` when chained stages closed cleanly (`EXIT_PROCEED`).
 * - `list_only`: `true` when probing informational `stages`/`help`/`version` rest state.
 *
 * # Returns
 * Fixed 12-byte [`CliChainFlightCard`] packing `stage_count = 7`, `dar_subcode`, `macro_cpi`,
 * `micro_si`, `leaf_bit` (`0x40` or `0x00`), and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; evaluates Block 4 criteria strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Ready -> `leaf_bit = 0x40` (`Tryte5 246/245`) | fault -> `0x00` (`[E-CLI-0701..0704]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn toolchain_flight_card(stage_ok: bool, list_only: bool) -> CliChainFlightCard {                                // | || [C.1] FN_FC     ||
    let ps = toolchain_proof_sheet(stage_ok, list_only);                                                             // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    CliChainFlightCard {                                                                                             // | || [C.1] FC_LIT    ||
        stage_count: TOOLCHAIN_STAGES.len() as u32,                                                                  // | || [C.1] FC_STG    ||
        dar_subcode: u32::from(ps.escalation_code),                                                                  // | || [C.1] FC_DAR    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        leaf_bit: if ready { CLI_CHAIN_BATON_BIT as u8 } else { 0x00 },                                              // | || [C.1] FC_BIT    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `cli::toolchain` earns leaf baton `0x40` via [`toolchain_proof_sheet`].
 *
 * # Arguments
 * None (evaluates nominal `toolchain_proof_sheet(true, false)` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/0xF6 Proceed` | `false` -> `[E-CLI-0704 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_toolchain_ready() -> bool {                                                                                // | || [C.1] FN_RDY    ||
    toolchain_proof_sheet(true, false).earned_baton != 0                                                             // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-9G toolchain health checks.
 *
 * # Arguments
 * None (inspects [`is_toolchain_ready`]).
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `Tryte5 246` | `"UNAVAILABLE"` -> `[E-CLI-0704 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn toolchain_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_toolchain_ready() { "READY" } else { "UNAVAILABLE" }                                                       // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CliChainFlightCard` onto 4 safe-stop T4 positions and Tryte5 sentinel octets.             | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees failing chain stages surface immediately without masking exit codes.       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors `project_toolchain_rail_label` & `project_toolchain_tryte5` in `C.2.1`.  | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 7 stages valid & chained run exited cleanly; leaf baton 0x40 earned )           | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Informational `stages`, `help`, or `version` inquiry settled calmly at rest )       | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Unknown chain verb or stage rollback -> Closing <-- Audit localization )            | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static caliper or `toolchain_self_audit()` tripwire locks Rung-9G closed )          | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CliChainFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliChainFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `[E-CLI-0704]` | `"THROW:ROLLBACK"` -> `[E-CLI-0701..0702]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_toolchain_rail_label(card: &CliChainFlightCard) -> &'static str {                               // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliChainStatus::Halt as i8) {                                        // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CliChainStatus::Rollback as i8) {                                                    // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CliChainStatus::Await as i8) {                                                       // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CliChainFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliChainFlightCard`].
 *
 * # Returns
 * Raw Tryte5 sentinel byte: `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); mirrors `project_toolchain_rail_label` precedence.
 *
 * # Diagnostic & DAR Codes
 * - `246` Proceed | `245` `[I-CLI-0703]` | `244` `[E-CLI-0702]` | `243` `[E-CLI-0704]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_toolchain_tryte5(card: &CliChainFlightCard) -> u8 {                                             // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliChainStatus::Halt as i8) {                                        // | || [C.2] PT5_H     ||
        243                                                                                                          // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (CliChainStatus::Rollback as i8) {                                                    // | || [C.2] PT5_R     ||
        244                                                                                                          // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (CliChainStatus::Await as i8) {                                                       // | || [C.2] PT5_A     ||
        245                                                                                                          // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        246                                                                                                        // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLI_CHAIN_MODULE_ID` matching Block 1 `@id` and `CLI_CHAIN_SEALED = 1` joint baton.      | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rung-9 hub `cli/mod.rs` and `bin/omnitool` an O(1) compile-time baton & unique module ID.     | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII module identifier verified by [`can_commit_toolchain`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLI-0704 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CLI_CHAIN_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.toolchain";                           // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `cli::toolchain` (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` for O(1) compile-time checks by `cli/mod.rs` and `bin/omnitool`.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-0704 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLI_CHAIN_SEALED: u32 = 1;                                                                               // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_toolchain` & `commit_toolchain_baton`) + gate.  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-9G baton `0x40` ONLY on verified `+1:PROCEED` or `0:AWAIT` with clean Flight Card.    | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_toolchain` checks POD pins in `const fn`; `commit_toolchain_baton` returns `Result`.    | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x40`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliChainFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLI_CHAIN_SEALED == 1`, `leaf_bit == 0x40`, `stage_count == 7`,
 * `dar_subcode == 0`, `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); refuses `-1:ROLLBACK` and `NULL:HALT` cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/245` | `false` -> `[E-CLI-0701..0702]` / `[E-CLI-0704]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_toolchain(card: &CliChainFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    CLI_CHAIN_SEALED == 1                                                                                            // | || [C.4] CAN_SLD   ||
        && !CLI_CHAIN_MODULE_ID.is_empty()                                                                           // | || [C.4] CAN_ID    ||
        && card.leaf_bit == (CLI_CHAIN_BATON_BIT as u8)                                                              // | || [C.4] CAN_BTN   ||
        && card.stage_count == (CLI_CHAIN_STAGE_COUNT as u32)                                                        // | || [C.4] CAN_STG   ||
        && card.dar_subcode == 0                                                                                     // | || [C.4] CAN_DAR   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (CliChainStatus::Await as i8)                                                            // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_toolchain`] before releasing Rung-9G baton `0x40`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliChainFlightCard`].
 *
 * # Returns
 * `Ok(CLI_CHAIN_BATON_BIT)` (`0x40`) strictly when [`can_commit_toolchain`] returns `true`.
 *
 * # Errors
 * Returns `Err(CliChainStatus::Halt)` (`[E-CLI-0704]`) or `Err(CliChainStatus::Rollback)`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject commit boundary.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x40)` -> `Tryte5 246/245` | `Err(Rollback)` -> `E-CLI-0702` | `Err(Halt)` -> `E-CLI-0704`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_toolchain_baton(card: &CliChainFlightCard) -> Result<u32, CliChainStatus> {                      // | || [C.4] FN_CMT    ||
    if !can_commit_toolchain(card) {                                                                                 // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (CliChainStatus::Halt as i8) {                                    // | || [C.4] CMT_H     ||
            return Err(CliChainStatus::Halt);                                                                        // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(CliChainStatus::Rollback);                                                                        // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CLI_CHAIN_BATON_BIT)                                                                                        // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Keeps `omnitool` simple so one command runs stages, gates, or any validator check.     : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `toolchain_flight_card`, `is_toolchain_ready`, `CLI_CHAIN_MODULE_ID`,  : || [C.5] INTERMED  ||
// ||   :   and `CLI_CHAIN_SEALED = 1` cleanly into Rung-9 hub `cli/mod.rs` and `src/bin/omnitool.rs`.                  : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9G Block 5 port certifying 7 Track 7 stages and           : || [C.5] ENGINE    ||
// ||   :   composite gates via 12B Flight Card, `commit_toolchain_baton` (`0x40`) & derived ALGO-02 V2 3rd key.        : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Chained stages clear cleanly; 12B Flight Card commits leaf baton `0x40`.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Stage listing, help, or version inquiry rests calmly with zero mutation.   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit isolates unknown verb or stage rollback.    : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or failed self-audit locks Rung-9G chain runner closed.     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Acts 27:25 (open:WEB) [C114.186[+-++-]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "Therefore, sirs, cheer up! For I believe God, that it will be just as it has been spoken                   : || [C.5] 3RD_TXT   ||
// ||   :   to me."                                                                                                     : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
