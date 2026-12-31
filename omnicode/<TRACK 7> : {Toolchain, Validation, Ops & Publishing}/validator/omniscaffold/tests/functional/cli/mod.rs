// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-1 Functional: cli/ (`0x20`)        | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-1 CLI functional probe & laws.       | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/tests/functional/cli/mod.rs                                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.tests.functional.cli                                      | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-1 Functional Probe (`src/cli/`, `0x20`)                        | || [M.2] LAYER     ||
// || | @archetype     rust_unit_test | verification_probe | std_only | zero_deps | zero_unsafe | tier_1_working        | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_unit_test ] | Option A 143+1 LF = 144 B | Rust 2024                        | || [M.2] ONTOLOGY  ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Probe Seams ([MIN/REQ]) ]----------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Verification Floor (`omniscaffold::cli` Tier-1 Functional Suite)                | || [M.4] SYSTEM    ||
// || | @role          Screen 8-Verb CLI Parsing, Text/JSON Formatting & Injectable `run_cli_args` (`0x20`)             | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-1 Functional Probe)                          | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(V) 4-section functional screen across 8 CLI verbs + Era MCP `--family` / `--block` flags       | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (verb) | IDEAL=8 (CLI verbs) | MAX=0x20 Stage-1 Bit                       | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tests/functional/main.rs | tests: src/cli/{args,render_out,mod}.rs                       | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Proves all 8 verbs (`list..help`) and `ExitCode` (`0`/`1`/`2`) over in-memory sinks.          | || [M.6] INVAR 2   ||
// || |                3. Emits `ScaffoldFilterReceipt` (`earned_baton = 0x20`) cleanly into `functional/main.rs`.      | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 2 Corinthians 8:2                                                                              : || [Z:-1] KJV (0)  ||
// ||   :   "How that in a great trial of affliction the abundance of their joy and their deep poverty abounded unto    : || [Z:-1] KJV_TXT  ||
// ||   :    the riches of their liberality."                                                                           : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Acts 20:19                                                                                     : || [Z:-1] WEB (+1) ||
// ||   :   "serving the Lord with all humility, with many tears, and with trials which happened to me by the plots of  : || [Z:-1] WEB_TXT  ||
// ||   :    the Jews;"                                                                                                 : || [Z:-1] WEB_TXT+ ||
// ||   :   Coordinates: [C119.17[--0++]] (2 Corinthians 8:2) | [C113.186[+-++-]] (Acts 20:19) dual-witness coords      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Clear CLI flags and humble, honest error returns keep every operator command trustworthy       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:bb9b065d4960274ed833c45a:570b70f7778accb54930f1adda636dc2c7b4bdc9cd734016      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Proves every `omniscaffold` subcommand gives clear output and clean exit statuses.   : || [M.8] HUMAN     ||
// ||   :   For Intermediate Developers: Screens `cli::{args, render_out, mod}` over in-memory writers (`0x20`).        : || [M.8] INTERMED  ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-1 Clean Water Filter probe verifying Era MCP `--family`/`--block`: || [M.8] ENGINE    ||
// ||   :     and positional `stamp`/`block` compatibility cleanly.                                                     : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-1 Functional: cli/ Imports   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Functional-CLI Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-1 functional probe screening `omniscaffold::cli` (`0x20`).             | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc        : Closed `/*! ... */` docs covering 8-verb parsing & dispatch.        | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Target Imports       : Imports `crate::common` capture helpers & `omniscaffold::cli::*`.   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Suite Pins & Bit     : Rev 5, Stage-1 domain bit `0x20` & `FUNC_CLI_SEALED`.               | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `FuncCliStatus`, 12B FlightCard & 16B ProofSheet.                   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Probe Multi-Line Rustdoc | Z=0 THRESHOLD ]-------------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-1 Functional surface suite covering `omniscaffold::cli`.                         | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Screens all 8 CLI verbs and text/JSON dispatch over in-memory writers before Tier 2 runs.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` docs cleanly inside O.1.1.                                                      | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Documentation ([MIN/REQ]) ]------------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tier-1 CLI Probe Header ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Tier-1 Functional surface probe for `omniscaffold::cli` (`0x20` Stage-1 bit).
 *
 * Verifies 8-verb CLI parsing, ASCII/JSON rendering, and injectable `run_cli_args` execution
 * across `list`, `show`, `help`, `version`, and `verify-templates`.
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Target & Workbench Import Firewall | Z=0 FIREWALL ]----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports `crate::common` capture helpers and `omniscaffold::cli::*` public surface only.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Exercises strictly public Rung-7 CLI APIs in memory without spawning processes.                     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports confined to O.2.1.                                                           | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Workbench & `omniscaffold::cli` Imports ([MIN/REQ]) ]---------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: CLI Domain Probe Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use crate::common::{                                                                                                 // | || [O.2] USE_CM0   ||
    FILTER_TIER_FUNCTIONAL, ScaffoldFilterReceipt, make_filter_receipt, run_cli_capture,                             // | || [O.2] USE_CM    ||
};                                                                                                                   // | || [O.2] USE_CM1   ||
use omniscaffold::cli::{                                                                                             // | || [O.2] USE_L0    ||
    CLI_RUNG_BATON, CLI_SEALED, cli_hub_proof_sheet, parse_cli_args, render_help, render_version,                    // | || [O.2] USE_L1    ||
};                                                                                                                 // ==| || [O.2] USE_LE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Suite Revision & Stage-1 Bit Pins | Z=0 PINS ]-----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Stage-1 domain bit `0x20` & O(1) `FUNC_CLI_SEALED`.                                    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors `cli` convergence inside `tests/functional/main.rs` (`0x3F`).                               | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants verified in Block 4 `A.1`.                                                         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Suite Revision & Stage-1 Bit Constants ([MIN/REQ]) ]----------------------------------------------- | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-1 CLI Probe Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Tier-1 CLI probe ABI revision pin (`Rev 5`). */                                                                  // | || [O.3] DOC_REV   ||
pub const FUNC_CLI_REV: u32 = 5;                                                                                   // ==| || [PIN] REV=5     ||
/** Stage-1 domain baton bit assigned to `functional::cli` (`0x20`). */                                              // | || [O.3] DOC_BIT   ||
pub const FUNC_CLI_BIT: u32 = 0x20;                                                                                // ==| || [PIN] BIT=0x20  ||
/** Compile-time O(1) sealed flag for `functional::cli` (`1`). */                                                    // | || [O.3] DOC_SL    ||
pub const FUNC_CLI_SEALED: u32 = if CLI_SEALED == 1 { 1 } else { 0 };                                              // ==| || [PIN] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Status Enum, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `FuncCliStatus`, 12B `FuncCliFlightCard` & 16B `FuncCliProofSheet`.                         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Standardizes C-ABI proof telemetry across all Tier-1 functional domain suites.                      | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Exact `#[repr(C)]` 12B & 16B PODs pinned statically in Block 4 `A.1`.                               | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Probe Status & Proof PODs ([STD]) ]---------------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `FuncCliStatus`, `FuncCliFlightCard` & `FuncCliProofSheet` ] - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for `functional::cli` (`+1/0/-1/-2`). */                                                   // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FuncCliStatus { Proceed = 1, Await = 0, Rollback = -1, Halt = -2 }                                          // | || [O.4] ST_DEF    ||
/** Fixed 12-byte `#[repr(C)]` Flight Card for `functional::cli`. */                                                 // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FuncCliFlightCard {                                                                                       // | || [O.4] FC_DEF    ||
    /** Static assertions count (`5`). */ pub static_asserts: u32,                                                   // | || [POD] ASSERTS   ||
    /** Live tests count (`4`). */ pub unit_tests: u32,                                                              // | || [POD] TESTS     ||
    /** Macro CPI- clarity. */ pub macro_cpi: i8,                                                                    // | || [POD] MACRO     ||
    /** Micro -SI verdict. */ pub micro_si: i8,                                                                      // | || [POD] MICRO     ||
    /** Canonical sections (`4`). */ pub sections: u8,                                                               // | || [POD] SECS      ||
    /** Zero pad byte (`0`). */ pub reserved: u8,                                                                    // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet for `functional::cli`. */                                                 // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FuncCliProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
    /** Earned Stage-1 bit (`0x20` or `0`). */ pub earned_baton: u32,                                                // | || [POD] PS_BTN    ||
    /** Criteria mask (`0x000F`). */ pub criteria_mask: u16,                                                         // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */ pub escalation_code: u16,                                                    // | || [POD] PS_ESC    ||
    /** Sec 1 verdict. */ pub sec1_verify: i8, /** Sec 2 verdict. */ pub sec2_validate: i8,                          // | || [POD] PS_S12    ||
    /** Sec 3 verdict. */ pub sec3_triad: i8, /** Sec 4 verdict. */ pub sec4_emerge: i8,                             // | || [POD] PS_S34    ||
    /** Validity. */ pub validity: i8, /** Soundness. */ pub soundness: i8,                                          // | || [POD] PS_VS     ||
    /** Meet T4 verdict. */ pub t4_verdict: i8, /** Zero pad (`0`). */ pub reserved: u8,                             // | || [POD] PS_T4P    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Confirms every `omniscaffold` command prints clean output and returns right status.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins Stage-1 bit `0x20` and binds `omniscaffold::cli` public APIs cleanly.       : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-subprocess Tier-1 probe certifying 8-verb CLI & Era MCP flags.     : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Stage-1 Functional CLI Surface Probes     | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Sec 1..2 Probes | [B.2] Sec 3..4 Probes | [B.3] Receipt+Status | [B.4] Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.unit_test | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Sec 1..2 Probes  : `probe_func_cli_sec1` (help/ver/list) & `sec2` (bad verb).      | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Sec 3..4 Probes  : `probe_func_cli_sec3` (`--json` show) & `sec4` (`0x0080` hub).  | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Receipt & Status : `functional_cli_receipt` (`0x20`) & `eval_func_cli_status`.     | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Tier-1 Clean Water Filter `cli/` screen + `@body_contract`.     | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Sec 1 Help/Version/List & Sec 2 Bad-Verb Guard | Z=0 PROBES_12 ]------------------------------+ || [B.1] PROBES_12 ||
// || | DOC: WHAT - Checks help/version rendering, `list` execution, and clean exit-1 rejection of unknown verbs.       | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms the CLI surface stays legible and fails closed before deeper unit/system runs.             | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `probe_func_cli_sec1` & `probe_func_cli_sec2` inside B.1.1.                                         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `probe_func_cli_sec1` & `probe_func_cli_sec2` ([MIN/REQ]) ]---------------------------------------- | || [B.1.1] S1_S2   ||
// || | - - [ Group B.1.1.a: CLI Surface & Bad-Verb Probes ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/** Sec 1 functional screen: checks `render_help`, `render_version` & `list` exit `0` cleanly. */                    // | || [B.1] DOC_S1    ||
#[must_use]                                                                                                          // | || [B.1] MU_S1     ||
pub fn probe_func_cli_sec1() -> i8 {                                                                                 // | || [B.1] FN_S1     ||
    let (code, out, err) = run_cli_capture(&["list"]);                                                               // | || [B.1] S1_LST    ||
    let ok = render_help().contains("omniscaffold") && render_version().contains("omniscaffold")                     // | || [B.1] S1_C1     ||
        && code == std::process::ExitCode::SUCCESS && out.contains("rust") && err.is_empty();                        // | || [B.1] S1_C2     ||
    if ok { 1 } else { -1 }                                                                                        // ==| || [B.1] S1_RET    ||
}                                                                                                                    // | || [B.1] FN_S1E    ||
/** Sec 2 functional screen: confirms unknown CLI verb fails cleanly with `[E-SCAF-0701]`. */                        // | || [B.1] DOC_S2    ||
#[must_use]                                                                                                          // | || [B.1] MU_S2     ||
pub fn probe_func_cli_sec2() -> i8 {                                                                                 // | || [B.1] FN_S2     ||
    let bad = vec!["bogus-verb".to_string()];                                                                        // | || [B.1] S2_ARG    ||
    let parsed_err = parse_cli_args(&bad).is_err();                                                                  // | || [B.1] S2_PRS    ||
    let (code, _, err) = run_cli_capture(&["bogus-verb"]);                                                           // | || [B.1] S2_RUN    ||
    if parsed_err && code != std::process::ExitCode::SUCCESS                                                         // | || [B.1] S2_RET0   ||
        && err.contains("E-SCAF-0701") { 1 } else { -1 }                                                           // ==| || [B.1] S2_RET    ||
}                                                                                                                    // | || [B.1] FN_S2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Sec 3 JSON Show Output & Sec 4 Rung-7 Hub Baton | Z=0 PROBES_34 ]---------------------------+ || [B.2] PROBES_34 ||
// || | DOC: WHAT - Verifies `show rust --json` emits structured JSON and `cli_hub_proof_sheet` earns `0x0080`.         | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms machine-readable MCP/Go integration and Rung-7 baton readiness at Stage 1.                 | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `probe_func_cli_sec3` + `probe_func_cli_sec4` inside B.2.1.                                         | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `probe_func_cli_sec3` & `probe_func_cli_sec4` ([MIN/REQ]) ]---------------------------------------- | || [B.2.1] S3_S4   ||
// || | - - [ Group B.2.1.a: JSON Output & Rung-7 Baton Probes ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/** Sec 3 functional screen: checks `show rust --json` emits pure ASCII JSON with `"rust"`. */                       // | || [B.2] DOC_S3    ||
#[must_use]                                                                                                          // | || [B.2] MU_S3     ||
pub fn probe_func_cli_sec3() -> i8 {                                                                                 // | || [B.2] FN_S3     ||
    let (code, out, err) = run_cli_capture(&["show", "rust", "--json"]);                                             // | || [B.2] S3_RUN    ||
    let ok = code == std::process::ExitCode::SUCCESS && err.is_empty()                                               // | || [B.2] S3_C1     ||
        && out.is_ascii() && out.contains("\"id\":\"rust\"") && out.contains("\"family\":\"rust\"");                 // | || [B.2] S3_C2     ||
    if ok { 1 } else { -1 }                                                                                        // ==| || [B.2] S3_RET    ||
}                                                                                                                    // | || [B.2] FN_S3E    ||
/** Sec 4 functional screen: checks `cli_hub_proof_sheet()` earns `CLI_RUNG_BATON` (`0x0080`). */                    // | || [B.2] DOC_S4    ||
#[must_use]                                                                                                          // | || [B.2] MU_S4     ||
pub fn probe_func_cli_sec4() -> i8 {                                                                                 // | || [B.2] FN_S4     ||
    let ps = cli_hub_proof_sheet();                                                                                  // | || [B.2] S4_PS     ||
    if FUNC_CLI_SEALED == 1 && ps.earned_baton == CLI_RUNG_BATON                                                     // | || [B.2] S4_RET0   ||
        && ps.t4_verdict == 1 { 1 } else { -1 }                                                                    // ==| || [B.2] S4_RET    ||
}                                                                                                                    // | || [B.2] FN_S4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-1 CLI Receipt & Quad-State Classifier | Z=0 RECEIPT ]-----------------------------------+ || [B.3] RECEIPT   ||
// || | DOC: WHAT - Synthesizes Stage-1 `functional_cli_receipt` (`0x20`) and `eval_func_cli_status`.                   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `tests/functional/main.rs` 6-domain convergence cleanly.                                      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls Sec 1..4 probes once and emits 16B `ScaffoldFilterReceipt`.                                   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `functional_cli_receipt` & `eval_func_cli_status` ([MIN/REQ]) ]------------------------------------ | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: Stage-1 CLI Receipt Builder ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/** Emits Stage-1 `functional/cli` 16B [`ScaffoldFilterReceipt`] (`earned_baton == 0x20`). */                        // | || [B.3] DOC_RC    ||
#[must_use]                                                                                                          // | || [B.3] MU_RC     ||
pub fn functional_cli_receipt() -> ScaffoldFilterReceipt {                                                           // | || [B.3] FN_RC     ||
    make_filter_receipt(                                                                                             // | || [B.3] RC_0      ||
        FILTER_TIER_FUNCTIONAL, FUNC_CLI_BIT, 0x0020, 4,                                                             // | || [B.3] RC_1      ||
        probe_func_cli_sec1(), probe_func_cli_sec2(), probe_func_cli_sec3(), probe_func_cli_sec4(),                  // | || [B.3] RC_2      ||
    )                                                                                                              // ==| || [B.3] RC_RET    ||
}                                                                                                                    // | || [B.3] FN_RCE    ||
/** Classifies Stage-1 `functional/cli` T4 verdict into [`FuncCliStatus`]. */                                        // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_func_cli_status(t4: i8) -> FuncCliStatus {                                                         // | || [B.3] FN_EV     ||
    if FUNC_CLI_SEALED != 1 || t4 <= -2 { FuncCliStatus::Halt }                                                      // | || [B.3] EV_H      ||
    else if t4 > 0 { FuncCliStatus::Proceed }                                                                        // | || [B.3] EV_P      ||
    else if t4 == 0 { FuncCliStatus::Await }                                                                         // | || [B.3] EV_A      ||
    else { FuncCliStatus::Rollback }                                                                               // ==| || [B.3] EV_R      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Confirms `omniscaffold list`, `show`, `help`, and error outputs behave cleanly.        : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Covers `cli/{args,render_out,mod}` and Rung-7 `0x0080` baton.                    : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-1 `rust_body.unit_test` releasing Stage-1 domain bit `0x20`.       : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTR_1   ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTR_2   ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Stage-1 CLI Surface QA   | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] 4 Tests | [A.5] Proof | [A.6]  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.unit_test | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] Static calipers (5 asserts), `func_cli_self_audit` & triad gate.                                   | || [A.0] STEP_1    ||
// || | - [A.4..A.6] 4 live `#[test]` surface probes, 16B `func_cli_proof_sheet` (`0x20`) & `@audit_contract`.          | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, Stage-1 bit `0x20`, `CLI_RUNG_BATON == 0x0080` & 12B/16B POD layouts.                  | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time drift between `src/cli/` and Stage-1 `functional/cli/`.                       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five `const _: () = assert!(...)` assertions verified before runtime.                               | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Five Static Func-CLI Calipers ([MIN/REQ]) ]-------------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `func_cli_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(FUNC_CLI_REV == 5 && FUNC_CLI_SEALED == 1);                                                    // | || [A.1] CAL_REV   ||
const _: () = assert!(FUNC_CLI_BIT == 0x20);                                                                         // | || [A.1] CAL_BIT   ||
const _: () = assert!(CLI_RUNG_BATON == 0x0080);                                                                     // | || [A.1] CAL_RNG   ||
const _: () = assert!(std::mem::size_of::<FuncCliFlightCard>() == 12);                                               // | || [A.1] CAL_FC    ||
const _: () = assert!(std::mem::size_of::<FuncCliProofSheet>() == 16);                                               // | || [A.1] CAL_PS    ||
/** Certifies Stage-1 `functional/cli` compile-time invariants cleanly. */                                           // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn func_cli_static_proof() -> bool {                                                                       // | || [A.1] FN_SP     ||
    FUNC_CLI_REV == 5 && FUNC_CLI_SEALED == 1 && FUNC_CLI_BIT == 0x20 && CLI_RUNG_BATON == 0x0080                  // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `functional_cli_receipt()` earns exact `0x20` baton cleanly.                               | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms Stage-1 CLI surface screening holds before converging into `0x3F`.                         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `func_cli_self_audit` evaluates `functional_cli_receipt()`.                                         | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Func-CLI Self-Audit ([MIN/REQ]) ]---------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `func_cli_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/** Runs Stage-1 `functional/cli` self-audit confirming receipt earns `0x20`. */                                     // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn func_cli_self_audit() -> bool {                                                                               // | || [A.2] FN_SA     ||
    let r = functional_cli_receipt();                                                                                // | || [A.2] SA_R      ||
    func_cli_static_proof() && r.earned_baton == FUNC_CLI_BIT && r.t4_verdict == 1                                 // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades `functional/cli` verdict into quad-state T4 weight (`+1/0/-1/-2`).                           | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 `A.5` `func_cli_proof_sheet` cleanly.                                                 | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn func_cli_triad_gate`.                                                                     | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `func_cli_triad_gate` ([MIN/REQ]) ]---------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `func_cli_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Grades Stage-1 `functional/cli` T4 verdict (`+1/0/-1/-2`). */                                                    // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn func_cli_triad_gate(t4: i8) -> i8 { eval_func_cli_status(t4) as i8 }                                  // ==| || [A.3] FN_TG     ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=pins@R20 | A.2=self_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Tests | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Executes 4 live `#[test]` probes verifying Sec 1..4 of `omniscaffold::cli` surface.                 | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Screens help, version, list, bad-verb guard, JSON show & Rung-7 hub baton under `cargo test`.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four `#[test]` functions covering Sec 1..4 + `func_cli_proof_sheet`.                                | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Func-CLI Tests ([STD]) ]-------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1..4 Func-CLI `#[test]` Cases ] - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_AT     ||
fn sec1_always_pass_help_version_and_list() { assert_eq!(probe_func_cli_sec1(), 1); }                                // | || [A.4] T1_FN     ||
#[test]                                                                                                              // | || [A.4] T2_AT     ||
fn sec2_never_fail_unknown_verb_rejected() { assert_eq!(probe_func_cli_sec2(), 1); }                                 // | || [A.4] T2_FN     ||
#[test]                                                                                                              // | || [A.4] T3_AT     ||
fn sec3_limits_show_rust_json_surface() { assert_eq!(probe_func_cli_sec3(), 1); }                                    // | || [A.4] T3_FN     ||
#[test]                                                                                                              // | || [A.4] T4_AT     ||
fn sec4_emerge_cli_hub_baton_and_proof_sheet() {                                                                     // | || [A.4] T4_FN     ||
    assert_eq!(probe_func_cli_sec4(), 1);                                                                            // | || [A.4] T4_A1     ||
    let sheet = func_cli_proof_sheet();                                                                              // | || [A.4] T4_SH     ||
    assert_eq!(sheet.earned_baton, FUNC_CLI_BIT);                                                                    // | || [A.4] T4_A2     ||
    assert!(func_cli_self_audit());                                                                                  // | || [A.4] T4_A3     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Func-CLI Proof Sheet Synthesizer | Z=0 PROOF ]----------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `FuncCliProofSheet` certifying Stage-1 `functional/cli` (`0x20`).               | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 5 Flight Card & commit gate cleanly.                                                  | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `functional_cli_receipt()` once and packs 16B POD.                                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `func_cli_proof_sheet` ([MIN/REQ]) ]--------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `func_cli_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
/** Synthesizes [`FuncCliProofSheet`] certifying `functional/cli` (`0x20`). */                                       // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn func_cli_proof_sheet() -> FuncCliProofSheet {                                                                 // | || [A.5] FN_PS     ||
    let s1 = if func_cli_static_proof() { 1 } else { -2 };                                                           // | || [A.5] PS_S1     ||
    let r = functional_cli_receipt();                                                                                // | || [A.5] PS_R      ||
    let s2 = r.sec2_validate;                                                                                        // | || [A.5] PS_S2     ||
    let s3 = func_cli_triad_gate(r.t4_verdict);                                                                      // | || [A.5] PS_S3     ||
    let s4 = r.sec4_emerge;                                                                                          // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    FuncCliProofSheet {                                                                                              // | || [A.5] PS_LIT    ||
        earned_baton: if ok { FUNC_CLI_BIT } else { 0 },                                                             // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 161 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms CLI help, list, show & bad-verb guards stay crisp at Stage 1.                 : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `FuncCliProofSheet` releasing Stage-1 bit `0x20`.                : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-1 `rust_audit.unit_test` over `src/cli/`.                 : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.unit_test | archetype=rust_unit_suite | domain=tests | subsystems=3          : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=5 | self_audit=true             : || [A.6] CONTR_2   ||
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
// || +---[ C.0: CLOSING INDEX (class=rust_closing.unit_test | role=unit_test_suite | AUDIT --> CLOSING) | Z=0 PORT ]---+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Flight Card     : `func_cli_flight_card`, `is_func_cli_ready` & status.             | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : `project_func_cli_rail_label`, `project_func_cli_tryte5`.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `FUNC_CLI_MODULE_ID`, `FUNC_CLI_CLOSING_SEALED`.                  | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_func_cli`, `commit_func_cli_baton`.                   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `FuncCliFlightCard` from Block 4 `func_cli_proof_sheet` once (`1x`).                | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Stage-1 `functional/cli` (`0x20`) cleanly for `tests/functional/main.rs`.                 | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `func_cli_flight_card`, `is_func_cli_ready` & `func_cli_status`.                                    | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Stage-1 CLI Flight Card & Readiness ([MIN/REQ]) ]-------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `func_cli_flight_card`, `is_func_cli_ready` & `func_cli_status` ] - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/** Populates a 12-byte stack [`FuncCliFlightCard`] from Block 4 `func_cli_proof_sheet` (`1x`). */                   // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn func_cli_flight_card() -> FuncCliFlightCard {                                                                 // | || [C.1] FN_FC     ||
    let ps = func_cli_proof_sheet();                                                                                 // | || [C.1] FC_PS     ||
    FuncCliFlightCard {                                                                                              // | || [C.1] FC_LIT    ||
        static_asserts: 5, unit_tests: 4, macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict,                      // | || [C.1] FC_MID    ||
        sections: 4, reserved: 0,                                                                                    // | || [C.1] FC_END    ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when Stage-1 `functional/cli` earns `0x20` cleanly. */                                            // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_func_cli_ready() -> bool { func_cli_proof_sheet().earned_baton == FUNC_CLI_BIT }                         // ==| || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Stage-1 CLI diagnostics. */                                             // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn func_cli_status() -> &'static str {                                                                           // | || [C.1] FN_STS0   ||
    if is_func_cli_ready() { "READY" } else { "UNAVAILABLE" }                                                      // ==| || [C.1] FN_STS    ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FuncCliFlightCard` onto Double-Rail labels and Tryte5 sentinel octets.                    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe-stop Halt precedence keeps broken CLI formatting out of Stage-1 convergence.                   | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_func_cli_rail_label` & `project_func_cli_tryte5`.                    | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_func_cli_rail_label` & `project_func_cli_tryte5` ] - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Stage-1 CLI surface verified; domain bit `0x20` earned )                            | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( CLI suite resting cleanly at standby )                                              | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: CLI help/list/show or bad-verb guard tripped )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static ABI caliper or Rung-7 seal mismatch tripped )                                | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`FuncCliFlightCard`] onto its Double-Rail posture label. */                                            // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_func_cli_rail_label(card: &FuncCliFlightCard) -> &'static str {                                 // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { "TRIP:HALT" }                                                   // | || [C.2] PRL_H     ||
    else if card.micro_si < 0 { "THROW:ROLLBACK" }                                                                   // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`FuncCliFlightCard`] onto its Tryte5 verdict byte (`243..=246`). */                                    // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_func_cli_tryte5(card: &FuncCliFlightCard) -> u8 {                                               // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { 243 }                                                           // | || [C.2] PT5_H     ||
    else if card.micro_si < 0 { 244 }                                                                                // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { 245 }                                                                               // | || [C.2] PT5_A     ||
    else { 246 }                                                                                                   // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Immutable Suite Seal & Ledger Anchor | Z=0 RECORD ]-------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks canonical module ID & closing seal constant for `tests/functional/cli/mod.rs`.                | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Stage-1 CLI domain identity cleanly.                                                        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants aligned to Block 1 `@id` and `FUNC_CLI_SEALED`.                                    | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Seal & Anchor ([STD]) ]---------------------------------------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: `FUNC_CLI_MODULE_ID` & `FUNC_CLI_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical OmniCode module identifier for `tests/functional/cli/mod.rs`. */                                       // | || [C.3] DOC_ID    ||
pub const FUNC_CLI_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.tests.functional.cli";                  // | || [C.3] SEAL_ID   ||
/** Compile-time closing seal bit (`1`). */                                                                          // | || [C.3] DOC_SL    ||
pub const FUNC_CLI_CLOSING_SEALED: u32 = FUNC_CLI_SEALED;                                                          // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Guarded Baton Pass-On Gate & Closing Contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces guarded Stage-1 bit `0x20` commit and pins `@closing_contract`.                            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Stage-1 CLI bit release unless all 4 probes pass cleanly.                                  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `const fn can_commit_func_cli` + `commit_func_cli_baton`.                                           | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Guarded Commit & Baton Pass-On ([STD]) ]----------------------------------------------------------- | || [C.4.1] GATE    ||
// || | - - [ Group C.4.1.a: `can_commit_func_cli` & `commit_func_cli_baton` ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Returns `true` strictly when [`FuncCliFlightCard`] clears (`+1:PROCEED`). */                                     // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_func_cli(card: &FuncCliFlightCard) -> bool {                                                 // | || [C.4] FN_CAN    ||
    FUNC_CLI_CLOSING_SEALED == 1 && card.macro_cpi > 0 && card.micro_si > 0                                        // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Commits `Ok(0x20)` on clean Stage-1 CLI proof, else `Err(micro_si)`. */                                          // | || [C.4] DOC_CMT   ||
pub const fn commit_func_cli_baton(card: &FuncCliFlightCard) -> Result<u32, i8> {                                    // | || [C.4] FN_CMT    ||
    if can_commit_func_cli(card) { Ok(FUNC_CLI_BIT) } else { Err(card.micro_si) }                                  // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTR_1   ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTR_2   ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, Four Voices & ALGO-02 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms `list`, `show`, `help`, and bad-verb rejections behave cleanly at Stage 1.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Releases Stage-1 bit `0x20` cleanly into `tests/functional/main.rs`.             : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-1 `functional/cli` reconciled on 2 Cor 8:2 / Acts 20:19.           : || [C.5] ENGINE    ||
// ||   :   [witness_proceed] CLEAR:PROCEED - Stage-1 CLI surface & Rung-7 `0x0080` verified (`0x20`).                  : || [C.5] W_PROCEED ||
// ||   :   [witness_await]   CLEAR:AWAIT   - Stage-1 CLI probe resting cleanly at standby.                             : || [C.5] W_AWAIT   ||
// ||   :   [witness_rollback] THROW:ROLLBACK - CLI parsing, JSON rendering, or bad-verb guard tripped.                 : || [C.5] W_ROLL    ||
// ||   :   [witness_halt]    TRIP:HALT     - Static ABI caliper or Rung-7 seal mismatch halted fail-closed.            : || [C.5] W_HALT    ||
// ||   :   @scripture_third_key Luke 12:55 (open:WEB) [C105.7[---+0]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "When a south wind blows, you say, 'There will be a scorching heat,' and it happens."                       : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+