// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Tier-4 System: cli/ (`0x01`)            | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, Tier-4 CLI subprocess probe & laws.       | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Unit-Test Identity ] - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/tests/system/cli/mod.rs                                                   | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.tests.system.cli                                          | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Verification Floor - Tier-4 Live Subprocess CLI & Tool Binary Suite (`0x01`)             | || [M.2] LAYER     ||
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
// || | @system        OmniCode Track 7 Verification Floor (`omniscaffold` Tier-4 Live Subprocess Suite)                | || [M.4] SYSTEM    ||
// || | @role          Spawn `omniscaffold` & `omniscaffold_tool` Subprocesses Proving Exit `0/1/2` & 43-Sweep (`0x01`) | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Tier-4 System Probe)                              | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(B) live process probes across `list`, `stamp`, `verify-templates`, `self-audit` & `tool`       | || [M.5] SCALE     ||
// || | @format        rust_vault_unit_test                                                                             | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0 (exit ok) | IDEAL=2 (binaries) | MAX=0x01 Stage-4 Bit                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:tests class:rust_metadata.unit_test schema_tier:standard                                  | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: tests/system/main.rs | spawns: CARGO_BIN_EXE_omniscaffold, CARGO_BIN_EXE_omniscaffold_to | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Proves real binary `.env` quarantine exits `2` (`NULL:HALT`) without creating any file.       | || [M.6] INVAR 2   ||
// || |                3. Proves `omniscaffold_tool` passes all 4 stages (`43` profiles, `155` schemas) with exit `0`.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv 1 Samuel 17:39                                                                                 : || [Z:-1] KJV (0)  ||
// ||   :   "And David girded his sword upon his armour, and he assayed to go; for he had not proved it."               : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Deuteronomy 4:34                                                                               : || [Z:-1] WEB (+1) ||
// ||   :   "Or has God tried to go and take him a nation from the midst of [another] nation, by trials, by signs..."   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C31.124[000+0]] (1 Samuel 17:39) | [C20.178[+-0+0]] (Deuteronomy 4:34) dual-witness coords    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Never ship an unproven binary: run both compiled executables end-to-end before sealing Track 7 : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:e6cbb44b2e8d56f1d014ca93:7f52682ebbadc079248191fa6d0a7ddab949a99d756ecf63      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs the actual compiled `omniscaffold` & `omniscaffold_tool` commands end-to-end.   : || [M.8] HUMAN     ||
// ||   :   For Intermediate Developers: Verifies `CARGO_BIN_EXE_omniscaffold` and `CARGO_BIN_EXE_omniscaffold_tool`.   : || [M.8] INTERMED  ||
// ||   :   For Senior Engineers & CPI-SI Agents: Tier-4 Clean Water Filter live-binary probe certifying exit `0/1/2`   : || [M.8] ENGINE    ||
// ||   :     and full 4-stage / 43-profile / 155-schema execution under zero third-party deps.                         : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.unit_test | modules=10 | tags=24 | seal=V2 | no_leak=true          : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, unit-test ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Tier-4 Live Subprocess Fixtures   | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Status & PODs | O.5 Model | O.6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & System CLI Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]----------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.unit_test : Tier-4 live subprocess suite spawning `omniscaffold` & `omniscaffold_tool`. | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Suite Rustdoc        : Closed `/*! ... */` docs tying probes to `CARGO_BIN_EXE_*`.         | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Subprocess Imports   : `std::process::Command` + `tests/common` workbench only.            | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] System Pins          : Rev 5, Stage-4 bit `0x01`, `CARGO_BIN_EXE_*` executable paths.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Status & Proof PODs  : `SysCliStatus`, 12B FlightCard & 16B ProofSheet.                    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Suite Multi-Line Rustdoc | Z=0 THRESHOLD ]-------------------------------------------------------------+ || [O.1] SUITE_DOC ||
// || | DOC: WHAT - Documents the Tier-4 live subprocess suite exercising both compiled crate binaries.                 | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves real OS exit codes (`0`/`1`/`2`), stdout/stderr framing & 4-stage `omniscaffold_tool` sweep. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block inside O.1.1.                                                    | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Multi-Line Suite Documentation ([MIN/REQ]) ]------------------------------------------------ | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Tier-4 System CLI Header ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Tier-4 live subprocess system suite spawning `omniscaffold` and `omniscaffold_tool`.
 *
 * Emits Stage-4 baton bit `0x01` into `tests/system/main.rs` strictly when real OS subprocesses
 * prove exit `0` (list/stamp/sweep), exit `1` (bad verb), and exit `2` (quarantine `.env`).
 */                                                                                                                  // | || [O.1] MOD_DOC   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Subprocess & Workbench Import Firewall | Z=0 FIREWALL ]------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports `std::process::Command` and shared `tests/common` temp-dir & receipt helpers.               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Exercises the real compiled binaries end-to-end with zero workspace file pollution.                 | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1.                                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Process & Workbench Imports ([MIN/REQ]) ]---------------------------------------------------------- | || [O.2.1] TARGET  ||
// || | - - [ Group O.2.1.a: Tier-4 System CLI Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::process::Command;                                                                                           // | || [O.2] USE_CMD   ||
use crate::common::{                                                                                                 // | || [O.2] USE_C0    ||
    FILTER_TIER_SYSTEM, ScaffoldFilterReceipt, TempWorkdir, live_templates_dir, make_filter_receipt,                 // | || [O.2] USE_C1    ||
};                                                                                                                   // | || [O.2] USE_CE    ||
use omniscaffold::LIB_SEALED;                                                                                        // | || [O.2] USE_LIB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable System Pins, Baton & Compiled Executable Paths | Z=0 PINS ]----------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, Stage-4 bit `0x01`, `SYS_CLI_SEALED` & `CARGO_BIN_EXE_*` binary constants.             | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates hardcoded target paths so Cargo runs system probes across debug/release/isolated dirs.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `env!("CARGO_BIN_EXE_*")` macros checked in Block 4 `A.1`.                             | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: System Revision, Stage-4 Bit & Binary Paths ([MIN/REQ]) ]------------------------------------------ | || [O.3.1] VECTORS ||
// || | - - [ Group O.3.1.a: Tier-4 System CLI Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Tier-4 system CLI suite ABI revision pin (`Rev 5`). */                                                           // | || [O.3] DOC_REV   ||
pub const SYS_CLI_REV: u32 = 5;                                                                                    // ==| || [PIN] REV=5     ||
/** Disjoint Stage-4 baton bit for `system/cli` (`0x01`). */                                                         // | || [O.3] DOC_BIT   ||
pub const SYS_CLI_BIT: u32 = 0x01;                                                                                 // ==| || [PIN] BIT=0x01  ||
/** Compile-time O(1) seal flag inherited from `LIB_SEALED` (`1`). */                                                // | || [O.3] DOC_SL    ||
pub const SYS_CLI_SEALED: u32 = if LIB_SEALED == 1 { 1 } else { 0 };                                               // ==| || [PIN] SEALED    ||
/** Cargo-injected path to compiled `omniscaffold` executable. */                                                    // | || [O.3] DOC_B1    ||
pub const OMNISCAFFOLD_BIN: &str = env!("CARGO_BIN_EXE_omniscaffold");                                             // ==| || [PIN] BIN_1     ||
/** Cargo-injected path to compiled `omniscaffold_tool` executable. */                                               // | || [O.3] DOC_B2    ||
pub const OMNISCAFFOLD_TOOL_BIN: &str = env!("CARGO_BIN_EXE_omniscaffold_tool");                                   // ==| || [PIN] BIN_2     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: System CLI Status, 12B Flight Card & 16B Proof Sheet PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `SysCliStatus`, 12B `SysCliFlightCard` & 16B `SysCliProofSheet`.                            | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Uniform C-ABI telemetry for Tier-4 live subprocess verification.                                    | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Exact 12B and 16B `#[repr(C)]` PODs pinned statically in Block 4 `A.1`.                             | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Status Enum & Proof PODs ([STD]) ]----------------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: SysCliStatus, Flight Card & Proof Sheet ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for Tier-4 `system/cli` (`+1/0/-1/-2`). */                                                 // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum SysCliStatus { Proceed = 1, Await = 0, Rollback = -1, Halt = -2 }                                           // | || [O.4] ST_DEF    ||
/** Fixed 12-byte `#[repr(C)]` Flight Card for Tier-4 `system/cli`. */                                               // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct SysCliFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /** Static assertions count (`5`). */ pub static_asserts: u32,                                                   // | || [POD] ASSERTS   ||
    /** Live tests count (`4`). */ pub unit_tests: u32,                                                              // | || [POD] TESTS     ||
    /** Macro CPI- clarity. */ pub macro_cpi: i8,                                                                    // | || [POD] MACRO     ||
    /** Micro -SI verdict. */ pub micro_si: i8,                                                                      // | || [POD] MICRO     ||
    /** Canonical sections (`4`). */ pub sections: u8,                                                               // | || [POD] SECS      ||
    /** Zero pad byte (`0`). */ pub reserved: u8,                                                                    // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet for Tier-4 `system/cli`. */                                               // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct SysCliProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /** Earned Stage-4 bit (`0x01` or `0`). */ pub earned_baton: u32,                                                // | || [POD] PS_BTN    ||
    /** Criteria mask (`0x000F`). */ pub criteria_mask: u16,                                                         // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */ pub escalation_code: u16,                                                    // | || [POD] PS_ESC    ||
    /** Sec 1 verdict. */ pub sec1_verify: i8, /** Sec 2 verdict. */ pub sec2_validate: i8,                          // | || [POD] PS_S12    ||
    /** Sec 3 verdict. */ pub sec3_triad: i8, /** Sec 4 verdict. */ pub sec4_emerge: i8,                             // | || [POD] PS_S34    ||
    /** Validity. */ pub validity: i8, /** Soundness. */ pub soundness: i8,                                          // | || [POD] PS_VS     ||
    /** Meet T4 verdict. */ pub t4_verdict: i8, /** Zero pad (`0`). */ pub reserved: u8,                             // | || [POD] PS_T4P    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Runs both compiled `omniscaffold` programs directly to prove real terminal behavior.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Spawns `CARGO_BIN_EXE_omniscaffold` & `_tool` verifying exit codes `0/1/2`.      : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 `rust_opening.unit_test` releasing Stage-4 bit `0x01`.           : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.unit_test | zero_deps=true | zero_unsafe=true | repr_c=true                : || [O.6] POSTURE   ||
// ||   : @intake_posture+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Tier-4 Live Subprocess Binary Probes      | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Sec 1..2 Probes | [B.2] Sec 3..4 Probes | [B.3] Receipt+Status | [B.4] Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.unit_test | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Sec 1..2 Probes  : `probe_sys_cli_sec1` (`list`/`stamp`) & `sec2` (`exit 1`/`2`).  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Sec 3..4 Probes  : `probe_sys_cli_sec3` (append 1->2) & `sec4` (`_tool` sweep).    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Receipt & Status : `system_cli_receipt` (`0x01`) & `eval_sys_cli_status`.          | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Tier-4 real OS executable verification + `@body_contract`.      | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Sec 1 Live `omniscaffold` List/Stamp & Sec 2 Exit `1`/`2` Subprocesses | Z=0 PROBES_12 ]------+ || [B.1] PROBES_12 ||
// || | DOC: WHAT - Spawns `CARGO_BIN_EXE_omniscaffold` proving exit `0` (`list`/`stamp`), exit `1` & exit `2` (`.env`).| || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Confirms real OS process exit codes and stdout/stderr streams match the documented POSIX contract.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - `probe_sys_cli_sec1` & `probe_sys_cli_sec2` via `std::process::Command`.                            | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `probe_sys_cli_sec1` & `probe_sys_cli_sec2` ([MIN/REQ]) ]------------------------------------------ | || [B.1.1] S1_S2   ||
// || | - - [ Group B.1.1.a: Live Subprocess Exit 0 / 1 / 2 Probes ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.1.1.a   ||
/** Sec 1 probe: spawns `omniscaffold list --json` & `stamp rust --out <tmp>` (`exit 0`). */                         // | || [B.1] DOC_S1    ||
#[must_use]                                                                                                          // | || [B.1] MU_S1     ||
pub fn probe_sys_cli_sec1() -> i8 {                                                                                  // | || [B.1] FN_S1     ||
    let dir = TempWorkdir::new("sys_cli_s1");                                                                        // | || [B.1] S1_D      ||
    let out = dir.child("hello.rs");                                                                                 // | || [B.1] S1_OUT    ||
    let tpl = live_templates_dir();                                                                                  // | || [B.1] S1_TPL    ||
    let Ok(r1) = Command::new(OMNISCAFFOLD_BIN).args(["list", "--json"]).output()                                    // | || [B.1] S1_R1A    ||
    else { return -1; };                                                                                             // | || [B.1] S1_R1     ||
    let Ok(r2) = Command::new(OMNISCAFFOLD_BIN)                                                                      // | || [B.1] S1_R2A    ||
        .args(["stamp", "rust", "--out"]).arg(&out).arg("--templates-dir").arg(&tpl).output()                        // | || [B.1] S1_R2B    ||
    else { return -1; };                                                                                             // | || [B.1] S1_R2E    ||
    let s1 = String::from_utf8_lossy(&r1.stdout);                                                                    // | || [B.1] S1_S1     ||
    let ok_s1 = r1.status.code() == Some(0) && s1.contains("\"rust\"");                                              // | || [B.1] S1_OK0    ||
    if ok_s1 && r2.status.code() == Some(0) && out.is_file() {                                                       // | || [B.1] S1_OK     ||
        1                                                                                                            // | || [B.1] S1_Y      ||
    } else { -1 }                                                                                                  // ==| || [B.1] S1_N      ||
}                                                                                                                    // | || [B.1] FN_S1E    ||
/** Sec 2 system probe: spawns `omniscaffold` confirming bad verb exits `1` and `.env` exits `2`. */                 // | || [B.1] DOC_S2    ||
#[must_use]                                                                                                          // | || [B.1] MU_S2     ||
pub fn probe_sys_cli_sec2() -> i8 {                                                                                  // | || [B.1] FN_S2     ||
    let Ok(r1) = Command::new(OMNISCAFFOLD_BIN).args(["bad-verb"]).output() else { return -1; };                     // | || [B.1] S2_R1     ||
    let Ok(r2) = Command::new(OMNISCAFFOLD_BIN).args(["stamp", "rust", "--out", ".env"]).output()                    // | || [B.1] S2_R2A    ||
    else { return -1; };                                                                                             // | || [B.1] S2_R2E    ||
    let e2 = String::from_utf8_lossy(&r2.stderr);                                                                    // | || [B.1] S2_E2     ||
    let ok_codes = r1.status.code() == Some(1) && r2.status.code() == Some(2);                                       // | || [B.1] S2_RET0   ||
    if ok_codes && e2.contains("E-SCAF-0203") { 1 } else { -1 }                                                    // ==| || [B.1] S2_RET    ||
}                                                                                                                    // | || [B.1] FN_S2E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Sec 3 Subprocess Append 1->2 & Sec 4 Live `omniscaffold_tool` Sweep | Z=0 PROBES_34 ]-------+ || [B.2] PROBES_34 ||
// || | DOC: WHAT - Runs subprocess `--block 1` -> `--append-block 2` and spawns `omniscaffold_tool --json`.            | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Proves block-by-block CLI workflow and full 4-stage `43`-profile `155`-schema tool sweep live.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `probe_sys_cli_sec3` + `probe_sys_cli_sec4` via `std::process::Command`.                            | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `probe_sys_cli_sec3` & `probe_sys_cli_sec4` ([MIN/REQ]) ]------------------------------------------ | || [B.2.1] S3_S4   ||
// || | - - [ Group B.2.1.a: Subprocess Append & 4-Stage Tool Sweep Probes ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
/** Sec 3 system probe: spawns `omniscaffold` `--block 1` then `--append-block 2` then `inspect`. */                 // | || [B.2] DOC_S3    ||
#[must_use]                                                                                                          // | || [B.2] MU_S3     ||
pub fn probe_sys_cli_sec3() -> i8 {                                                                                  // | || [B.2] FN_S3     ||
    let dir = TempWorkdir::new("sys_cli_app");                                                                       // | || [B.2] S3_D      ||
    let out = dir.child("step.rs");                                                                                  // | || [B.2] S3_OUT    ||
    let tpl = live_templates_dir();                                                                                  // | || [B.2] S3_TPL    ||
    let Ok(r1) = Command::new(OMNISCAFFOLD_BIN)                                                                      // | || [B.2] S3_R1A    ||
        .args(["stamp", "rust", "--block", "1", "--out"]).arg(&out)                                                  // | || [B.2] S3_R1B0   ||
        .arg("--templates-dir").arg(&tpl).output()                                                                   // | || [B.2] S3_R1B    ||
    else { return -1; };                                                                                             // | || [B.2] S3_R1E    ||
    let Ok(r2) = Command::new(OMNISCAFFOLD_BIN)                                                                      // | || [B.2] S3_R2A    ||
        .args(["stamp", "rust", "--append-block", "2", "--out"]).arg(&out)                                           // | || [B.2] S3_R2B0   ||
        .arg("--templates-dir").arg(&tpl).output()                                                                   // | || [B.2] S3_R2B    ||
    else { return -1; };                                                                                             // | || [B.2] S3_R2E    ||
    let Ok(r3) = Command::new(OMNISCAFFOLD_BIN).arg("inspect").arg(&out).arg("--json").output()                      // | || [B.2] S3_R3A    ||
    else { return -1; };                                                                                             // | || [B.2] S3_R3E    ||
    let s3 = String::from_utf8_lossy(&r3.stdout);                                                                    // | || [B.2] S3_S3     ||
    if r1.status.code() == Some(0) && r2.status.code() == Some(0) && r3.status.code() == Some(0)                     // | || [B.2] S3_C1     ||
        && s3.contains("\"mask\":3") { 1 } else { -1 }                                                             // ==| || [B.2] S3_RET    ||
}                                                                                                                    // | || [B.2] FN_S3E    ||
/** Sec 4 probe: spawns `omniscaffold_tool --json` proving 4 stages, 43 profiles, 155 schemas. */                    // | || [B.2] DOC_S4    ||
#[must_use]                                                                                                          // | || [B.2] MU_S4     ||
pub fn probe_sys_cli_sec4() -> i8 {                                                                                  // | || [B.2] FN_S4     ||
    let tpl = live_templates_dir();                                                                                  // | || [B.2] S4_TPL    ||
    let Ok(r) = Command::new(OMNISCAFFOLD_TOOL_BIN)                                                                  // | || [B.2] S4_RA0    ||
        .arg("--templates-dir").arg(&tpl).arg("--json").output()                                                     // | || [B.2] S4_RA     ||
    else { return -1; };                                                                                             // | || [B.2] S4_RE     ||
    let out = String::from_utf8_lossy(&r.stdout);                                                                    // | || [B.2] S4_OUT    ||
    let ok = SYS_CLI_SEALED == 1 && r.status.code() == Some(0) && out.contains("\"stages\":4")                       // | || [B.2] S4_C1     ||
        && out.contains("\"profiles\":43")                                                                           // | || [B.2] S4_C2A    ||
        && out.contains("\"schemas\":155") && out.contains("+1:PROCEED");                                            // | || [B.2] S4_C2     ||
    if ok { 1 } else { -1 }                                                                                        // ==| || [B.2] S4_RET    ||
}                                                                                                                    // | || [B.2] FN_S4E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Stage-4 System CLI Receipt & Quad-State Classifier | Z=0 RECEIPT ]----------------------------+ || [B.3] RECEIPT   ||
// || | DOC: WHAT - Synthesizes Stage-4 `system_cli_receipt` (`0x01`) and `eval_sys_cli_status`.                        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds `tests/system/main.rs` final release convergence cleanly.                                     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Calls Sec 1..4 live subprocess probes once and emits 16B `ScaffoldFilterReceipt`.                   | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `system_cli_receipt` & `eval_sys_cli_status` ([MIN/REQ]) ]----------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: Stage-4 System CLI Receipt Builder ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/** Emits Stage-4 `system/cli` 16B [`ScaffoldFilterReceipt`] (`earned_baton == 0x01`). */                            // | || [B.3] DOC_RC    ||
#[must_use]                                                                                                          // | || [B.3] MU_RC     ||
pub fn system_cli_receipt() -> ScaffoldFilterReceipt {                                                               // | || [B.3] FN_RC     ||
    make_filter_receipt(                                                                                             // | || [B.3] RC_0      ||
        FILTER_TIER_SYSTEM, SYS_CLI_BIT, 0x0001, 4,                                                                  // | || [B.3] RC_1      ||
        probe_sys_cli_sec1(), probe_sys_cli_sec2(), probe_sys_cli_sec3(), probe_sys_cli_sec4(),                      // | || [B.3] RC_2      ||
    )                                                                                                              // ==| || [B.3] RC_RET    ||
}                                                                                                                    // | || [B.3] FN_RCE    ||
/** Classifies Stage-4 `system/cli` T4 verdict into [`SysCliStatus`]. */                                             // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_sys_cli_status(t4: i8) -> SysCliStatus {                                                           // | || [B.3] FN_EV     ||
    if SYS_CLI_SEALED != 1 || t4 <= -2 { SysCliStatus::Halt }                                                        // | || [B.3] EV_H      ||
    else if t4 > 0 { SysCliStatus::Proceed }                                                                         // | || [B.3] EV_P      ||
    else if t4 == 0 { SysCliStatus::Await }                                                                          // | || [B.3] EV_A      ||
    else { SysCliStatus::Rollback }                                                                                // ==| || [B.3] EV_R      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Confirms real terminal commands exit `0`/`1`/`2` cleanly and pass the 43-profile sweep.: || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Spawns both compiled binaries over RAII `TempWorkdir` with zero debris.          : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 `rust_body.unit_test` releasing final Stage-4 baton `0x01`.      : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.unit_test | archetype=verification_probe | subsystems=3 | zero_deps=true       : || [B.4] CONTR_1   ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri                                                : || [B.4] CONTR_2   ||
// ||   : @body_contract+ schema_tier=standard | subsections=3 | groups=3                                               : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Tier-4 Subprocess QA     | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] 4 Tests | [A.5] Proof | [A.6]  || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.unit_test | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] Static calipers (5 asserts), `sys_cli_self_audit` & triad gate.                                    | || [A.0] STEP_1    ||
// || | - [A.4..A.6] 4 live `#[test]` subprocess probes, 16B `sys_cli_proof_sheet` (`0x01`) & `@audit_contract`.        | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, Stage-4 bit `0x01`, non-empty `CARGO_BIN_EXE_*` & 12B/16B POD layouts.                 | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees both compiled binary paths exist at compile time before spawning OS processes.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Five `const _: () = assert!(...)` assertions verified before runtime.                               | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Five Static Sys-CLI Calipers ([MIN/REQ]) ]--------------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `sys_cli_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(SYS_CLI_REV == 5 && SYS_CLI_SEALED == 1);                                                      // | || [A.1] CAL_REV   ||
const _: () = assert!(SYS_CLI_BIT == 0x01);                                                                          // | || [A.1] CAL_BIT   ||
const _: () = assert!(!OMNISCAFFOLD_BIN.is_empty() && !OMNISCAFFOLD_TOOL_BIN.is_empty());                            // | || [A.1] CAL_BIN   ||
const _: () = assert!(std::mem::size_of::<SysCliFlightCard>() == 12);                                                // | || [A.1] CAL_FC    ||
const _: () = assert!(std::mem::size_of::<SysCliProofSheet>() == 16);                                                // | || [A.1] CAL_PS    ||
/** Certifies Tier-4 `system/cli` compile-time invariants cleanly. */                                                // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn sys_cli_static_proof() -> bool {                                                                        // | || [A.1] FN_SP     ||
    SYS_CLI_REV == 5 && SYS_CLI_SEALED == 1 && SYS_CLI_BIT == 0x01 && !OMNISCAFFOLD_BIN.is_empty()                 // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `system_cli_receipt()` earns exact `0x01` baton cleanly.                                   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms all 4 live subprocess probes pass before releasing Stage-4 baton `0x01`.                   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `sys_cli_self_audit` evaluates `system_cli_receipt()`.                                              | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Sys-CLI Self-Audit ([MIN/REQ]) ]----------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `sys_cli_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/** Runs Tier-4 `system/cli` self-audit confirming receipt earns `0x01`. */                                          // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn sys_cli_self_audit() -> bool {                                                                                // | || [A.2] FN_SA     ||
    let r = system_cli_receipt();                                                                                    // | || [A.2] SA_R      ||
    sys_cli_static_proof() && r.earned_baton == SYS_CLI_BIT && r.t4_verdict == 1                                   // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades `system/cli` verdict into quad-state T4 weight (`+1/0/-1/-2`).                               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Feeds Block 4 `A.5` `sys_cli_proof_sheet` cleanly.                                                  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn sys_cli_triad_gate`.                                                                      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `sys_cli_triad_gate` ([MIN/REQ]) ]----------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `sys_cli_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/** Grades Tier-4 `system/cli` T4 verdict (`+1/0/-1/-2`). */                                                         // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn sys_cli_triad_gate(t4: i8) -> i8 { eval_sys_cli_status(t4) as i8 }                                    // ==| || [A.3] FN_TG     ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=pins@R20 | A.2=self_audit@R10 | A.3=triad_gate@R15 | A.4=four_sec_tests@R5                       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Tests | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Executes 4 live `#[test]` probes spawning `omniscaffold` & `omniscaffold_tool`.                     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves real OS exit `0`/`1`/`2`, incremental append & 4-stage 43-profile sweep under Cargo.         | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four `#[test]` functions covering Sec 1..4 + `sys_cli_proof_sheet`.                                 | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Sys-CLI Subprocess Tests ([STD]) ]---------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1..4 Sys-CLI `#[test]` Cases ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[test]                                                                                                              // | || [A.4] T1_AT     ||
fn sec1_always_pass_subprocess_list_and_stamp_exit_0() { assert_eq!(probe_sys_cli_sec1(), 1); }                      // | || [A.4] T1_FN     ||
#[test]                                                                                                              // | || [A.4] T2_AT     ||
fn sec2_never_fail_subprocess_bad_verb_1_and_env_2() { assert_eq!(probe_sys_cli_sec2(), 1); }                        // | || [A.4] T2_FN     ||
#[test]                                                                                                              // | || [A.4] T3_AT     ||
fn sec3_limits_subprocess_block1_append2_inspect() { assert_eq!(probe_sys_cli_sec3(), 1); }                          // | || [A.4] T3_FN     ||
#[test]                                                                                                              // | || [A.4] T4_AT     ||
fn sec4_emerge_subprocess_tool_43_sweep_and_proof_sheet() {                                                          // | || [A.4] T4_FN     ||
    assert_eq!(probe_sys_cli_sec4(), 1);                                                                             // | || [A.4] T4_A1     ||
    let sheet = sys_cli_proof_sheet();                                                                               // | || [A.4] T4_SH     ||
    assert_eq!(sheet.earned_baton, SYS_CLI_BIT);                                                                     // | || [A.4] T4_A2     ||
    assert!(sys_cli_self_audit());                                                                                   // | || [A.4] T4_A3     ||
}                                                                                                                    // | || [A.4] T4_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Sys-CLI Proof Sheet Synthesizer | Z=0 PROOF ]-----------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `SysCliProofSheet` certifying Tier-4 `system/cli` (`0x01`).                     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 5 Flight Card & final Stage-4 commit gate cleanly.                                    | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates `system_cli_receipt()` once and packs 16B POD.                                            | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `sys_cli_proof_sheet` ([MIN/REQ]) ]---------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `sys_cli_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/** Synthesizes [`SysCliProofSheet`] certifying Tier-4 `system/cli` (`earned_baton == 0x01`). */                     // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn sys_cli_proof_sheet() -> SysCliProofSheet {                                                                   // | || [A.5] FN_PS     ||
    let s1 = if sys_cli_static_proof() { 1 } else { -2 };                                                            // | || [A.5] PS_S1     ||
    let r = system_cli_receipt();                                                                                    // | || [A.5] PS_R      ||
    let s2 = r.sec2_validate;                                                                                        // | || [A.5] PS_S2     ||
    let s3 = sys_cli_triad_gate(r.t4_verdict);                                                                       // | || [A.5] PS_S3     ||
    let s4 = r.sec4_emerge;                                                                                          // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    SysCliProofSheet {                                                                                               // | || [A.5] PS_LIT    ||
        earned_baton: if ok { SYS_CLI_BIT } else { 0 },                                                              // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 411 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms real `omniscaffold` & `_tool` commands exit `0`/`1`/`2` honestly.             : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `SysCliProofSheet` releasing Stage-4 bit `0x01`.                 : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Tier-4 `rust_audit.unit_test` live subprocess verifier.        : || [A.6] ENGINE    ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Flight Card     : `sys_cli_flight_card`, `is_sys_cli_ready` & status.               | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : `project_sys_cli_rail_label`, `project_sys_cli_tryte5`.           | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Suite Seal      : `SYS_CLI_MODULE_ID`, `SYS_CLI_CLOSING_SEALED`.                    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_sys_cli`, `commit_sys_cli_baton`.                     | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probe | Z=0 EXEC ]-------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `SysCliFlightCard` from Block 4 `sys_cli_proof_sheet` once (`1x`).                  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Certifies Stage-4 `system/cli` (`0x01`) cleanly for `tests/system/main.rs`.                         | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `sys_cli_flight_card`, `is_sys_cli_ready` & `sys_cli_status`.                                       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Stage-4 CLI Flight Card & Readiness ([MIN/REQ]) ]-------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `sys_cli_flight_card`, `is_sys_cli_ready` & `sys_cli_status` ] - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/** Populates a 12-byte stack [`SysCliFlightCard`] from Block 4 `sys_cli_proof_sheet` (`1x`). */                     // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn sys_cli_flight_card() -> SysCliFlightCard {                                                                   // | || [C.1] FN_FC     ||
    let ps = sys_cli_proof_sheet();                                                                                  // | || [C.1] FC_PS     ||
    SysCliFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        static_asserts: 5, unit_tests: 4, macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict,                      // | || [C.1] FC_MID    ||
        sections: 4, reserved: 0,                                                                                    // | || [C.1] FC_END    ||
    }                                                                                                              // ==| || [C.1] FC_RET    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when Stage-4 `system/cli` earns `0x01` cleanly. */                                                // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_sys_cli_ready() -> bool { sys_cli_proof_sheet().earned_baton == SYS_CLI_BIT }                            // ==| || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Stage-4 subprocess diagnostics. */                                      // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn sys_cli_status() -> &'static str { if is_sys_cli_ready() { "READY" } else { "UNAVAILABLE" } }               // ==| || [C.1] FN_STS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `SysCliFlightCard` onto Double-Rail labels and Tryte5 sentinel octets.                     | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe-stop Halt precedence keeps broken OS binary behavior from clearing release.                    | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_sys_cli_rail_label` & `project_sys_cli_tryte5`.                      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_sys_cli_rail_label` & `project_sys_cli_tryte5` ] - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Live `omniscaffold` & `omniscaffold_tool` exit `0/1/2` + 43-sweep green; `0x01` )   | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( System CLI subprocess suite resting cleanly at standby )                            | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: subprocess exit code or 4-stage sweep check failed )    | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static ABI caliper or missing `CARGO_BIN_EXE_*` tripped )                           | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`SysCliFlightCard`] onto its Double-Rail posture label. */                                             // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_sys_cli_rail_label(card: &SysCliFlightCard) -> &'static str {                                   // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { "TRIP:HALT" }                                                   // | || [C.2] PRL_H     ||
    else if card.micro_si < 0 { "THROW:ROLLBACK" }                                                                   // | || [C.2] PRL_R     ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`SysCliFlightCard`] onto its Tryte5 verdict byte (`243..=246`). */                                     // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_sys_cli_tryte5(card: &SysCliFlightCard) -> u8 {                                                 // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= -2 || card.micro_si <= -2 { 243 }                                                           // | || [C.2] PT5_H     ||
    else if card.micro_si < 0 { 244 }                                                                                // | || [C.2] PT5_R     ||
    else if card.micro_si == 0 { 245 }                                                                               // | || [C.2] PT5_A     ||
    else { 246 }                                                                                                   // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Immutable Suite Seal & Ledger Anchor | Z=0 RECORD ]-------------------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Locks canonical module ID & closing seal constant for `tests/system/cli/mod.rs`.                    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Stage-4 live subprocess identity cleanly.                                                   | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants aligned to Block 1 `@id` and `SYS_CLI_SEALED`.                                     | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Suite Seal & Anchor ([STD]) ]---------------------------------------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: `SYS_CLI_MODULE_ID` & `SYS_CLI_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical OmniCode module identifier for `tests/system/cli/mod.rs`. */                                           // | || [C.3] DOC_ID    ||
pub const SYS_CLI_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.tests.system.cli";                       // | || [C.3] SEAL_ID   ||
/** Compile-time closing seal bit (`1`). */                                                                          // | || [C.3] DOC_SL    ||
pub const SYS_CLI_CLOSING_SEALED: u32 = SYS_CLI_SEALED;                                                            // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Guarded Baton Pass-On Gate & Closing Contract | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces guarded Stage-4 bit `0x01` commit and pins `@closing_contract`.                            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Prevents Stage-4 release sign-off unless all 4 live subprocess probes pass cleanly.                 | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `const fn can_commit_sys_cli` + `commit_sys_cli_baton`.                                             | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Guarded Commit & Baton Pass-On ([STD]) ]----------------------------------------------------------- | || [C.4.1] GATE    ||
// || | - - [ Group C.4.1.a: `can_commit_sys_cli` & `commit_sys_cli_baton` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Returns `true` strictly when [`SysCliFlightCard`] clears (`+1:PROCEED`). */                                      // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_sys_cli(card: &SysCliFlightCard) -> bool {                                                   // | || [C.4] FN_CAN    ||
    SYS_CLI_CLOSING_SEALED == 1 && card.macro_cpi > 0 && card.micro_si > 0                                         // ==| || [C.4] CAN_RET   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Commits `Ok(0x01)` on clean Stage-4 subprocess proof, else `Err(micro_si)`. */                                   // | || [C.4] DOC_CMT   ||
pub const fn commit_sys_cli_baton(card: &SysCliFlightCard) -> Result<u32, i8> {                                      // | || [C.4] FN_CMT    ||
    if can_commit_sys_cli(card) { Ok(SYS_CLI_BIT) } else { Err(card.micro_si) }                                    // ==| || [C.4] CMT_RET   ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | @closing_contract class=rust_closing.unit_test | archetype=rust_test_suite | role=unit_test_suite               | || [C.4] CONTR_1   ||
// || | @closing_contract+ lifecycle=test_harness | flight_card=true | readiness_probe=true | module_id=true            | || [C.4] CONTR_2   ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=4 | groups=4                | || [C.4] CONTR_5   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, Four Voices & ALGO-02 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms real `omniscaffold` & `omniscaffold_tool` commands behave honestly.           : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Releases Stage-4 bit `0x01` cleanly into `tests/system/main.rs`.                 : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Tier-4 `system/cli` reconciled on 1 Sam 17:39 / Deut 4:34.              : || [C.5] ENGINE    ||
// ||   :   [witness_proceed] CLEAR:PROCEED - Live binaries proved exit `0/1/2` & 43-profile sweep (`0x01`).            : || [C.5] W_PROCEED ||
// ||   :   [witness_await]   CLEAR:AWAIT   - Stage-4 system subprocess probe resting cleanly at standby.               : || [C.5] W_AWAIT   ||
// ||   :   [witness_rollback] THROW:ROLLBACK - Subprocess exit status or 4-stage sweep check failed.                   : || [C.5] W_ROLL    ||
// ||   :   [witness_halt]    TRIP:HALT     - Static ABI caliper or `CARGO_BIN_EXE_*` check halted fail-closed.         : || [C.5] W_HALT    ||
// ||   :   @scripture_third_key Mark 4:9 (open:WEB) [C100.40[-0000]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "He said, 'Whoever has ears to hear, let him hear.'"                                                        : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+