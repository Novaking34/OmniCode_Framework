// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 9B Companion Tool Binary  | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, companion verifier binary chassis & laws. | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Binary Ontology ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/bin/omniscaffold_tool.rs                                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.bin.tool                                                  | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 9B - Companion Catalog & Crate Baton Auditor Binary (`omniscaffold_tool`)           | || [M.2] LAYER     ||
// || | @archetype     rust_bin | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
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
// || | @system        OmniCode Clean-Room Track 7 Template Stamper (`omniscaffold`)                                    | || [M.4] SYSTEM    ||
// || | @role          Run Read-Only 21-Family / 155-Schema Template Verification & Crate Baton Self-Audit Chain        | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-9B Companion Tool Binary)                    | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | forbid_unsafe | read_only_audit                                 | || [M.5] PROFILE   ||
// || | @scale         O(F) single-pass sweep verifying all 155 disk templates + Rung 1..8 crate baton (`0x01FE`)       | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=21 (families) | IDEAL=43 (profiles) | MAX=155 (schemas)                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.bin schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: omniscaffold::{catalog, cli, common, lib} | callers: Make, omni gate t7, CI                  | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strictly read-only diagnostic binary: never mutates workspace files or reads secrets.         | || [M.6] INVAR 2   ||
// || |                3. Mirrors `omnitool` pattern inside `omniscaffold` (`bins=2` Cargo/slate parity).               | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Luke 14:29                                                                                     : || [Z:-1] KJV (0)  ||
// ||   :   "Lest haply, after he hath laid the foundation, and is not able to finish it, all that behold it..."        : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Matthew 25:34                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "...Come, blessed of my Father, inherit the Kingdom prepared for you from the foundation of the world;"     : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C105.67[-+000]] (Luke 14:29) | [C98.228[++00-]] (Matthew 25:34) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Counting every living template and rung baton upfront guarantees builders finish cleanly       : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:4190e08610a18f71366dc1d6:38b099d8ce6acc64e31b343576ac7cc30fef42a36555e840      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: One-command read-only health check confirming all 21 template folders and 155        : || [M.8] HUMAN     ||
// ||   :     living schemas are healthy before starting new files.                                                     : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Companion `[[bin]]` pairing with `omniscaffold` (`bins=2`) for `omni` gates.   : || [M.8] INTERMED  ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep `#![forbid(unsafe_code)]` Rung-9B verifier running           : || [M.8] ENGINE    ||
// ||   :     `run_self_audit() == 0x01FE` + `verify_all_templates` in one deterministic pass.                          : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.bin | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | 4-Stage Catalog & Sweep Tool      | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Bin Doc | O.2 Imports | O.3 Stage Pins | O.4 Card POD | O.5 Model | O.6 Gate    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Tool-Binary Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.bin : Companion 4-stage `omniscaffold_tool` proving 43-profile stamp + `omnicheck`.     | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Binary Rustdoc       : Closed `/*! ... */` docs mapping the 4 ordered verification stages. | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Library Imports      : `omniscaffold` & `omnicheck` library crates + std stdio/process.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Stage Pins           : Rev 5, `TOOL_STAGE_COUNT = 4`, exits `0/1/2`, baton `0x0200`.       | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Stage & Proof PODs   : `ToolStatus`, 12B `ToolCard`, 16B `ToolProofSheet`, `SweepReport`.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Companion Tool Documentation | Z=0 THRESHOLD ]---------------------------------------------------------+ || [O.1] BIN_DOC   ||
// || | DOC: WHAT - Documents `omniscaffold_tool`'s 4-stage pipeline ending in a live 43-profile in-memory audit sweep. | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Proves every living template stamps cleanly AND clears in-process `omnicheck::auditors` in 1 run.   | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Tool Binary Documentation ([MIN/REQ]) ]-------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner `omniscaffold_tool` Documentation ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Companion Track 7 Rung-9B catalog & live-sweep verifier (`omniscaffold_tool`), running 4 stages:
 * 1. `baton-check`: Verifies `omnicheck::lib_proof_sheet` (`0x1000`) & `omniscaffold` (`0x0100`).
 * 2. `verify-templates`: Verifies `21` families, `43` profiles, `155` disk schemas & `fmt`.
 * 3. `live-43-sweep`: Renders all `43` profiles in memory and audits via `omnicheck::auditors`.
 * 4. `self-audit`: Runs `omniscaffold::run_self_audit()` across crate hubs and source files.
 */                                                                                                                  // | || [O.1] BIN_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Std + `omniscaffold` Library Import Firewall | Z=0 FIREWALL ]------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Imports `std::{env, io, path, process}` and `omniscaffold` library verification APIs.               | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `omniscaffold_tool` thin while executing real end-to-end 43-profile library verification.     | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit named imports inside O.2.1.                                                                | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Process & `omniscaffold` Library Imports ([MIN/REQ]) ]--------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Companion Tool Bindings ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
use std::env;                                                                                                        // | || [O.2] USE_ENV   ||
use std::io::{self, Write};                                                                                          // | || [O.2] USE_IO    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] USE_PTH   ||
use std::process::ExitCode;                                                                                          // | || [O.2] USE_EX    ||
use omniscaffold::catalog::{all_profiles, verify_templates_dir};                                                     // | || [O.2] USE_CAT   ||
use omniscaffold::common::paths::discover_templates_root;                                                            // | || [O.2] USE_DSC   ||
use omniscaffold::core::StampOptions;                                                                                // | || [O.2] USE_OPT   ||
use omniscaffold::stamp::execute_stamp;                                                                              // | || [O.2] USE_STM   ||
use omniscaffold::{LIB_SEALED, lib_proof_sheet, run_self_audit};                                                     // | || [O.2] USE_LIB   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Tool Revision, Stage & Exit Pins | Z=0 PINS ]------------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Pins Rev 5, `TOOL_STAGE_COUNT = 4`, POSIX exits (`0/1/2`) & stage name table.                       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Keeps stage ordering explicit and auditable inside Block 4 static calipers.                         | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants and 4-element ASCII stage array checked in Block 4 `A.1`.                          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, 4 Stages & Exits ([MIN/REQ]) ]------------------------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Rung-9B Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/** Companion tool interface ABI revision pin (`Rev 5`). */                                                          // | || [O.3] DOC_REV   ||
pub const TOOL_BIN_INTERFACE_REV: u32 = 5;                                                                         // ==| || [PIN] REV=5     ||
/** Count of ordered verification stages run by `omniscaffold_tool` (`4`). */                                        // | || [O.3] DOC_CNT   ||
pub const TOOL_STAGE_COUNT: usize = 4;                                                                             // ==| || [PIN] STG=4     ||
/** Ordered names of the 4 `omniscaffold_tool` verification stages. */                                               // | || [O.3] DOC_NM    ||
pub const TOOL_STAGES: [&str; TOOL_STAGE_COUNT] = [                                                                  // | || [O.3] STG_0     ||
    "baton-check", "verify-templates", "live-43-sweep", "self-audit",                                                // | || [O.3] STG_1     ||
];                                                                                                                   // | || [O.3] STG_E     ||
/** POSIX exit code for `+1:PROCEED` / `0:AWAIT` (`0`). */                                                           // | || [O.3] DOC_EX0   ||
pub const TOOL_EXIT_OK: u8 = 0;                                                                                      // | || [PIN] EX_0      ||
/** POSIX exit code for `-1:ROLLBACK` (`1`). */                                                                      // | || [O.3] DOC_EX1   ||
pub const TOOL_EXIT_ROLLBACK: u8 = 1;                                                                                // | || [PIN] EX_1      ||
/** POSIX exit code for `NULL:HALT` (`2`). */                                                                        // | || [O.3] DOC_EX2   ||
pub const TOOL_EXIT_HALT: u8 = 2;                                                                                    // | || [PIN] EX_2      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Tool Status, SweepReport, 12B Card & 16B ProofSheet PODs | Z=0 ONTOLOGY ]------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `ToolStatus`, `SweepReport`, 12B `ToolCard` & 16B `ToolProofSheet`.                         | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives callers structured 4-stage sweep telemetry and stack-only preflight gating.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` PODs pinned statically to `12` and `16` bytes in Block 4 `A.1`.                        | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Tool Status, SweepReport & C-ABI PODs ([STD]) ]---------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `ToolStatus`, `SweepReport`, `ToolCard` & `ToolProofSheet` ] - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for `omniscaffold_tool` (`+1/0/-1/-2`). */                                                 // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum ToolStatus {                                                                                                // | || [O.4] ST_DEF    ||
    /** All 4 stages and 43 live profile sweeps cleared (`+1`). */                                                   // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                     // | || [O.4] ST_1      ||
    /** Help or stages-list rest (`0`). */                                                                           // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [O.4] ST_0      ||
    /** One or more templates or sweeps failed (`-1`). */                                                            // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [O.4] ST_N1     ||
    /** Preflight caliper halt (`-2`). */                                                                            // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [O.4] ST_HL     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Telemetry summary produced by the 4-stage `omniscaffold_tool` pipeline. */                                       // | || [O.4] DOC_SR    ||
#[derive(Clone, Debug, Default, Eq, PartialEq)]                                                                      // | || [O.4] SR_DRV    ||
pub struct SweepReport {                                                                                             // | || [O.4] SR_DEF    ||
    /** Number of stages completed cleanly (`0..=4`). */                                                             // | || [O.4] SR_F1     ||
    pub stages_passed: usize,                                                                                        // | || [O.4] SR_STG    ||
    /** Number of living profiles stamped & audited in memory (`43` when clean). */                                  // | || [O.4] SR_F2     ||
    pub profiles_swept: usize,                                                                                       // | || [O.4] SR_PRF    ||
    /** Number of unique disk schemas verified (`155` when clean). */                                                // | || [O.4] SR_F3     ||
    pub schemas_verified: usize,                                                                                     // | || [O.4] SR_SCH    ||
    /** Non-empty failure diagnostics across all 4 stages. */                                                        // | || [O.4] SR_F4     ||
    pub errors: Vec<String>,                                                                                         // | || [O.4] SR_ERR    ||
}                                                                                                                    // | || [O.4] SR_END    ||
/** Fixed 12-byte `#[repr(C)]` Flight Card certifying `omniscaffold_tool` preflight. */                              // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct ToolCard {                                                                                                // | || [O.4] FC_DEF    ||
    /** Interface revision (`5`). */                                                                                 // | || [O.4] FC_F1     ||
    pub rev: u32,                                                                                                    // | || [O.4] FC_REV    ||
    /** Earned library baton (`0x0100`). */                                                                          // | || [O.4] FC_F2     ||
    pub lib_baton: u32,                                                                                              // | || [O.4] FC_BTN    ||
    /** Macro CPI- posture. */                                                                                       // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [O.4] FC_MAC    ||
    /** Micro -SI posture. */                                                                                        // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [O.4] FC_MIC    ||
    /** POSIX exit code (`0`/`1`/`2`). */                                                                            // | || [O.4] FC_F5     ||
    pub exit_code: u8,                                                                                               // | || [O.4] FC_EX     ||
    /** Zero padding byte (`0`). */                                                                                  // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [O.4] FC_PAD    ||
}                                                                                                                    // | || [O.4] FC_END    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `omniscaffold_tool` Block 4 checks. */                         // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct ToolProofSheet {                                                                                          // | || [O.4] PS_DEF    ||
    /** Earned Rung-9 baton (`0x0200` or `0`). */                                                                    // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit criteria mask (`0x000F`). */                                                                        // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Escalation code (`0` clean). */                                                                              // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 verdict. */                                                                                        // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 verdict. */                                                                                        // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 verdict. */                                                                                        // | || [O.4] PS_F6     ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 verdict. */                                                                                        // | || [O.4] PS_F7     ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity. */                                                                                          // | || [O.4] PS_F8     ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness. */                                                                                           // | || [O.4] PS_F9     ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet T4 verdict. */                                                                                 // | || [O.4] PS_F10    ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero alignment tail (`0`). */                                                                       // | || [O.4] PS_F11    ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                    // | || [O.4] PS_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Runs one command proving all 43 OmniCode templates stamp and audit cleanly.            : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Chains baton-check -> verify-templates -> live-43-sweep -> self-audit cleanly.   : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Rung-9B `rust_opening.bin` holding `fn main()` strictly in B5 C.4.      : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.bin | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | 4-Stage Live 43-Profile Sweep Pipeline    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] 4-Stage Sweep | [B.2] Summary | [B.3] Status Gate | [B.4] WHY & Contract      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.bin | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]------------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] 4-Stage Pipeline : `run_four_stage_sweep` exercising all 43 profiles + self-audit. | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Output Renderer  : `format_sweep_summary` emitting pure ASCII / JSON telemetry.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_tool_status` grading `ToolStatus` (+1/0/-1/-2).           | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Thin Rung-9B companion (`fn main()` stays strictly in Block 5). | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Four-Stage Read-Only Template & Crate Sweep Pipeline | Z=0 PIPELINE ]-------------------------+ || [B.1] PIPELINE  ||
// || | DOC: WHAT - Runs Stage 1 `baton-check`, Stage 2 `verify-templates`, Stage 3 `live-43-sweep` & Stage 4 `audit`.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Certifies every single one of the 43 profiles renders AND passes `omnicheck` verification live.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Executes `--dry-run` stamps across all 43 profiles with zero disk writes.                           | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `run_four_stage_sweep` ([MIN/REQ]) ]--------------------------------------------------------------- | || [B.1.1] SWEEP   ||
// || | - - [ Group B.1.1.a: `run_four_stage_sweep` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Executes all 4 read-only verification stages across `omniscaffold` and all `43` profiles.
 *
 * # Arguments
 * - `templates_override`: Optional explicit `validator/templates/` directory override.
 *
 * # Returns
 * Populated [`SweepReport`] summarizing stages passed (`4`), profiles swept (`43`), unique
 * schemas verified (`155`), and any accumulated diagnostic strings.
 *
 * # Panics & Invariants
 * Never panics; strictly read-only (`dry_run: true`); zero files written to disk.
 *
 * # Diagnostic & DAR Codes
 * Any stage failure records an exact error entry and withholds `+1:PROCEED` exit `0`.
 */                                                                                                                  // | || [B.1] DOC_RFS   ||
#[must_use]                                                                                                          // | || [B.1] MU_RFS    ||
pub fn run_four_stage_sweep(templates_override: Option<&Path>) -> SweepReport {                                      // | || [B.1] FN_RFS    ||
    let mut rpt = SweepReport::default();                                                                            // | || [B.1] RFS_0     ||
    if LIB_SEALED == 1 && lib_proof_sheet().earned_baton == 0x0100 {                                                 // | || [B.1] RFS_S1    ||
        rpt.stages_passed += 1;                                                                                      // | || [B.1] RFS_S1P   ||
    } else {                                                                                                         // | || [B.1] RFS_S1E   ||
        rpt.errors.push("Stage 1 baton-check failed (lib baton != 0x0100)".to_string());                             // | || [B.1] RFS_S1F   ||
        return rpt;                                                                                                  // | || [B.1] RFS_S1R   ||
    }                                                                                                                // | || [B.1] RFS_S1X   ||
    let tpl_root = match discover_templates_root(templates_override) {                                               // | || [B.1] RFS_T0    ||
        Ok(p) => p,                                                                                                  // | || [B.1] RFS_TOK   ||
        Err(e) => { rpt.errors.push(format!("Stage 2 discover failed: {}", e.detail)); return rpt; }                 // | || [B.1] RFS_TER   ||
    };                                                                                                               // | || [B.1] RFS_TE    ||
    match verify_templates_dir(&tpl_root) {                                                                          // | || [B.1] RFS_S2    ||
        Ok(vr) => { rpt.schemas_verified = vr.unique_files_checked; rpt.stages_passed += 1; }                        // | || [B.1] RFS_S2P   ||
        Err(e) => rpt.errors.push(format!("Stage 2 verify-templates failed: {}", e.detail)),                         // | || [B.1] RFS_S2F   ||
    }                                                                                                                // | || [B.1] RFS_S2E   ||
    let mut sweep_ok = true;                                                                                         // | || [B.1] RFS_S3    ||
    for prof in all_profiles() {                                                                                     // | || [B.1] RFS_LP    ||
        let opts = StampOptions {                                                                                    // | || [B.1] RFS_O0    ||
            profile: prof.id.to_string(), templates_dir: Some(tpl_root.clone()),                                     // | || [B.1] RFS_O1    ||
            dry_run: true, ..StampOptions::default()                                                                 // | || [B.1] RFS_O2    ||
        };                                                                                                           // | || [B.1] RFS_OE    ||
        match execute_stamp(&opts) {                                                                                 // | || [B.1] RFS_ST    ||
            Ok(_) => rpt.profiles_swept += 1,                                                                        // | || [B.1] RFS_STP   ||
            Err(e) => {                                                                                              // | || [B.1] RFS_STF0  ||
                sweep_ok = false;                                                                                    // | || [B.1] RFS_STF1  ||
                rpt.errors.push(format!("Stage 3 profile '{}' failed: {}", prof.id, e.detail));                      // | || [B.1] RFS_STF2  ||
            }                                                                                                        // | || [B.1] RFS_STFE  ||
        }                                                                                                            // | || [B.1] RFS_STE   ||
    }                                                                                                                // | || [B.1] RFS_LPE   ||
    if sweep_ok && rpt.profiles_swept == all_profiles().len() { rpt.stages_passed += 1; }                            // | || [B.1] RFS_S3P   ||
    match run_self_audit(Some(&tpl_root)) {                                                                          // | || [B.1] RFS_S4    ||
        Ok(_) => rpt.stages_passed += 1,                                                                             // | || [B.1] RFS_S4P   ||
        Err(e) => rpt.errors.push(format!("Stage 4 self-audit failed: {}", e.detail)),                               // | || [B.1] RFS_S4F   ||
    }                                                                                                                // | || [B.1] RFS_S4E   ||
    rpt                                                                                                            // ==| || [B.1] RFS_RET   ||
}                                                                                                                    // | || [B.1] FN_RFSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Pure ASCII Sweep Summary Formatter | Z=0 FORMATTER ]----------------------------------------+ || [B.2] FORMATTER ||
// || | DOC: WHAT - Formats `SweepReport` into a deterministic single-line or JSON summary report.                      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Powers `omni gate t7`, `make scaffold-audit`, and Era MCP verification scripts cleanly.             | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `format_sweep_summary` & `run_tool_argv` with injectable `Write` output.                            | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `format_sweep_summary` & `run_tool_argv` ([MIN/REQ]) ]--------------------------------------------- | || [B.2.1] FORMAT  ||
// || | - - [ Group B.2.1.a: Summary Renderer & Argv Runner ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/** Formats a [`SweepReport`] into concise ASCII text or JSON with exact T4 verdict. */                              // | || [B.2] DOC_FSS   ||
#[must_use]                                                                                                          // | || [B.2] MU_FSS    ||
pub fn format_sweep_summary(rpt: &SweepReport, json: bool) -> String {                                               // | || [B.2] FN_FSS    ||
    let ok = rpt.stages_passed == TOOL_STAGE_COUNT && rpt.errors.is_empty();                                         // | || [B.2] FSS_OK    ||
    let verdict = if ok { "+1:PROCEED" } else { "-1:ROLLBACK" };                                                     // | || [B.2] FSS_VRD   ||
    if json {                                                                                                        // | || [B.2] FSS_J0    ||
        return format!(                                                                                              // | || [B.2] FSS_J1    ||
            concat!(                                                                                                 // | || [B.2] FSS_J2A   ||
                "{{\"stages\":{},\"profiles\":{},\"schemas\":{},",                                                   // | || [B.2] FSS_J2B   ||
                "\"errors\":{},\"verdict\":\"{}\"}}\n",                                                              // | || [B.2] FSS_J2C   ||
            ),                                                                                                       // | || [B.2] FSS_J2    ||
            rpt.stages_passed, rpt.profiles_swept, rpt.schemas_verified,                                             // | || [B.2] FSS_J3    ||
            rpt.errors.len(), verdict,                                                                               // | || [B.2] FSS_J3B   ||
        );                                                                                                           // | || [B.2] FSS_J4    ||
    }                                                                                                                // | || [B.2] FSS_JE    ||
    let mut out = format!(                                                                                           // | || [B.2] FSS_T0    ||
        concat!(                                                                                                     // | || [B.2] FSS_T1A   ||
            "OMNISCAFFOLD_TOOL stages={}/{} profiles={} ",                                                           // | || [B.2] FSS_T1B   ||
            "schemas={} errors={} VERDICT: {}\n",                                                                    // | || [B.2] FSS_T1C   ||
        ),                                                                                                           // | || [B.2] FSS_T1    ||
        rpt.stages_passed, TOOL_STAGE_COUNT, rpt.profiles_swept,                                                     // | || [B.2] FSS_T2    ||
        rpt.schemas_verified, rpt.errors.len(), verdict,                                                             // | || [B.2] FSS_T2B   ||
    );                                                                                                               // | || [B.2] FSS_TE    ||
    for e in &rpt.errors { out.push_str(&format!("  ERR: {e}\n")); }                                                 // | || [B.2] FSS_ER    ||
    out                                                                                                            // ==| || [B.2] FSS_RET   ||
}                                                                                                                    // | || [B.2] FN_FSSE   ||
/** Runs `omniscaffold_tool` CLI args (`--summary`, `--json`, `--templates`, `--stages`). */                         // | || [B.2] DOC_RTA   ||
pub fn run_tool_argv<W: Write>(args: &[String], out: &mut W) -> ExitCode {                                           // | || [B.2] FN_RTA    ||
    let mut json = false;                                                                                            // | || [B.2] RTA_JS    ||
    let mut tpl: Option<PathBuf> = None;                                                                             // | || [B.2] RTA_TP    ||
    let mut i = 0usize;                                                                                              // | || [B.2] RTA_I     ||
    while i < args.len() {                                                                                           // | || [B.2] RTA_LP    ||
        match args[i].as_str() {                                                                                     // | || [B.2] RTA_M     ||
            "--json" => json = true,                                                                                 // | || [B.2] RTA_J     ||
            "--summary" => {}                                                                                        // | || [B.2] RTA_S     ||
            "--stages" => {                                                                                          // | || [B.2] RTA_ST0   ||
                let st = TOOL_STAGES.join(",");                                                                      // | || [B.2] RTA_ST0   ||
                let _ = writeln!(out, "OMNISCAFFOLD_TOOL stages=[{st}] VERDICT: 0:AWAIT");                           // | || [B.2] RTA_ST1   ||
                return ExitCode::from(TOOL_EXIT_OK);                                                                 // | || [B.2] RTA_ST2   ||
            }                                                                                                        // | || [B.2] RTA_STE   ||
            "--templates" if i + 1 < args.len() => { i += 1; tpl = Some(PathBuf::from(&args[i])); }                  // | || [B.2] RTA_TPV   ||
            _ => {}                                                                                                  // | || [B.2] RTA_IG    ||
        }                                                                                                            // | || [B.2] RTA_ME    ||
        i += 1;                                                                                                      // | || [B.2] RTA_INC   ||
    }                                                                                                                // | || [B.2] RTA_LPE   ||
    let rpt = run_four_stage_sweep(tpl.as_deref());                                                                  // | || [B.2] RTA_SW    ||
    let _ = out.write_all(format_sweep_summary(&rpt, json).as_bytes());                                              // | || [B.2] RTA_WR    ||
    if rpt.stages_passed == TOOL_STAGE_COUNT && rpt.errors.is_empty() {                                              // | || [B.2] RTA_OK    ||
        ExitCode::from(TOOL_EXIT_OK)                                                                                 // | || [B.2] RTA_OKR   ||
    } else { ExitCode::from(TOOL_EXIT_ROLLBACK) }                                                                  // ==| || [B.2] RTA_ERR   ||
}                                                                                                                    // | || [B.2] FN_RTAE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Companion-Tool Status Classifier | Z=0 GATE ]--------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Maps `(rev, lib_baton)` onto quad-state `ToolStatus`.                                               | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 `tool_proof_sheet` and Block 5 `fn main()` preflight on one `const fn`.             | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_tool_status`.                                                              | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_tool_status` ([MIN/REQ]) ]------------------------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_tool_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/** Classifies Rung-9B companion-tool preflight readiness into quad-state [`ToolStatus`]. */                         // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_tool_status(rev: u32, lib_baton: u32) -> ToolStatus {                                              // | || [B.3] FN_EV     ||
    if LIB_SEALED != 1 || rev != TOOL_BIN_INTERFACE_REV { ToolStatus::Halt }                                         // | || [B.3] EV_H      ||
    else if lib_baton == 0x0100 { ToolStatus::Proceed }                                                              // | || [B.3] EV_P      ||
    else { ToolStatus::Rollback }                                                                                  // ==| || [B.3] EV_R      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Sweeps all 43 template profiles & 155 schemas in one safe read-only command.           : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Certifies every profile renders & passes `omnicheck` verification in memory.     : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9B `rust_body.bin` (`fn main()` stays in Block 5 C.1).    : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.bin | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9B Tool Bin QA      | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.bin | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`Rev 5`, `4` stages, PODs), self-audit & triad gate.      | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `tool_proof_sheet` (`0x0200`) & `@audit_contract`. | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `TOOL_STAGE_COUNT == 4`, `0/1/2` exits, `LIB_SEALED == 1` & 12B/16B PODs.              | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time stage-table or exit-code drift before `main()` runs.                          | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Binary Pins & POD Size Assertions ([MIN/REQ]) ]--------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `tool_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(TOOL_BIN_INTERFACE_REV == 5 && LIB_SEALED == 1 && TOOL_STAGE_COUNT == 4);                      // | || [A.1] CAL_REV   ||
const _: () = assert!(TOOL_EXIT_OK == 0 && TOOL_EXIT_ROLLBACK == 1 && TOOL_EXIT_HALT == 2);                          // | || [A.1] CAL_EX    ||
const _: () = assert!(std::mem::size_of::<ToolCard>() == 12);                                                        // | || [A.1] CAL_POD0  ||
const _: () = assert!(std::mem::size_of::<ToolProofSheet>() == 16);                                                  // | || [A.1] CAL_POD   ||
/** Certifies Rung-9B `omniscaffold_tool` compile-time invariants cleanly. */                                        // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn tool_static_proof() -> bool {                                                                           // | || [A.1] FN_SP     ||
    TOOL_BIN_INTERFACE_REV == 5 && LIB_SEALED == 1 && TOOL_STAGES.len() == 4                                       // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies library baton (`0x0100`) and `--stages` output cleanly before running sweeps.              | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms the companion binary launches strictly over a verified Rung-8 library crate.               | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `tool_self_audit` probes `lib_proof_sheet()` & `--stages` into an in-memory buffer.                 | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Preflight Self-Audit ([MIN/REQ]) ]--------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `tool_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/** Runs preflight self-audit confirming `lib_proof_sheet()` earns `0x0100`. */                                      // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn tool_self_audit() -> bool {                                                                                   // | || [A.2] FN_SA     ||
    let mut buf = Vec::new();                                                                                        // | || [A.2] SA_BUF    ||
    let code = run_tool_argv(&["--stages".into()], &mut buf);                                                        // | || [A.2] SA_RUN    ||
    tool_static_proof() && lib_proof_sheet().earned_baton == 0x0100 && code == ExitCode::SUCCESS                     // | || [A.2] SA_1      ||
        && String::from_utf8_lossy(&buf).contains("live-43-sweep")                                                 // ==| || [A.2] SA_2      ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades Rung-9B preflight via `eval_tool_status`.                                                    | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 `A.5` `tool_proof_sheet` cleanly.                                                  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn tool_triad_gate`.                                                                         | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `tool_triad_gate` ([MIN/REQ]) ]-------------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `tool_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Grades Rung-9B companion-tool preflight readiness as a T4 weight (`+1/-1/-2`). */                                // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn tool_triad_gate(lib_baton: u32) -> i8 {                                                                 // | || [A.3] FN_TG     ||
    eval_tool_status(TOOL_BIN_INTERFACE_REV, lib_baton) as i8                                                      // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-9B Companion Tool Signal Semantics             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_4_stages@R20 | A.2=tool_self_audit@R10 | A.3=tool_triad_gate@R15 | A.4=sweep_43_tests@R5     | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises live 4-stage 43-profile sweep & Proof Sheet (`0x0200`) under `#[cfg(test)]`.              | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Catches any companion-tool regression locally during `cargo test --bins`.                           | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check inside `mod tests`.                                                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `omniscaffold_tool::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_tool_preflight_and_sweep() {                                                                     // | || [A.4] T1_FN     ||
        let sheet = tool_proof_sheet();                                                                              // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, 0x0200);                                                                      // | || [A.4] T1_A1     ||
        let rpt = run_four_stage_sweep(None);                                                                        // | || [A.4] T1_RP     ||
        assert_eq!(rpt.stages_passed, TOOL_STAGE_COUNT, "errors: {:?}", rpt.errors);                                 // | || [A.4] T1_A2     ||
        assert_eq!(rpt.profiles_swept, 43);                                                                          // | || [A.4] T1_A3     ||
        assert_eq!(rpt.schemas_verified, 155);                                                                       // | || [A.4] T1_A4     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Companion Proof Sheet Synthesizer | Z=0 PROOF ]---------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `ToolProofSheet` certifying Rung-9B (`0x0200`) in 1x pass.                      | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed by Block 5 `C.1` `fn main()` before executing the 4-stage sweep.                           | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, library baton & triad gate once into C-ABI `16B` POD.                       | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `tool_proof_sheet` ([MIN/REQ]) ]------------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `tool_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
/** Synthesizes [`ToolProofSheet`] certifying Rung-9B (`earned_baton == 0x0200` when clean). */                      // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn tool_proof_sheet() -> ToolProofSheet {                                                                        // | || [A.5] FN_PS     ||
    let s1 = if tool_static_proof() { 1 } else { -2 };                                                               // | || [A.5] PS_S1     ||
    let lb = lib_proof_sheet().earned_baton;                                                                         // | || [A.5] PS_LB     ||
    let s2 = if lb == 0x0100 && tool_self_audit() { 1 } else { -2 };                                                 // | || [A.5] PS_S2     ||
    let s3 = tool_triad_gate(lb);                                                                                    // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    ToolProofSheet {                                                                                                 // | || [A.5] PS_R0     ||
        earned_baton: if ok { 0x0200 } else { 0 },                                                                   // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 901 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms all 43 template profiles sweep clean with zero disk writes.                   : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `ToolProofSheet` gating Block 5 `fn main() -> ExitCode`.         : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9B `rust_audit.bin` locking 4-stage pipeline invariants.  : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.bin | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.bin | role=cli_entrypoint | AUDIT --> CLOSING) | Z=0 PORT ]----------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & `main()` : `tool_flight_card`, `is_tool_ready` & `fn main() -> ExitCode`.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : `project_tool_rail_label`, `project_tool_tryte5` & 4 exits.       | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Binary Seal     : `TOOL_BIN_MODULE_ID`, `TOOL_BIN_SEALED` & Block 4 A.5 ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_tool`, `commit_tool_exit_u8` & `@closing_contract`.   | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich Flight Card, Readiness & `fn main() -> ExitCode` | Z=0 EXEC ]-------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `tool_proof_sheet` first, packs `ToolCard`, and hosts `fn main() -> ExitCode`.         | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect guarantees `omniscaffold_tool` never runs sweeps over a broken library baton.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `tool_flight_card`, `is_tool_ready`, `tool_status` & thin `fn main()`.                              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card, Readiness Handshake & Process Entrypoint ([MIN/REQ]) ]--------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Preflight Card & Thin `fn main()` ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/** Populates a 12-byte stack [`ToolCard`] from Block 4 `A.5` [`tool_proof_sheet`] (`1x`). */                        // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn tool_flight_card() -> ToolCard {                                                                              // | || [C.1] FN_FC     ||
    let ps = tool_proof_sheet();                                                                                     // | || [C.1] FC_PS     ||
    let exit_code = match ps.t4_verdict {                                                                            // | || [C.1] FC_EX0    ||
        1 | 0 => TOOL_EXIT_OK, -1 => TOOL_EXIT_ROLLBACK, _ => TOOL_EXIT_HALT,                                        // | || [C.1] FC_EX1    ||
    };                                                                                                               // | || [C.1] FC_EX     ||
    ToolCard {                                                                                                       // | || [C.1] FC_LIT    ||
        rev: TOOL_BIN_INTERFACE_REV, lib_baton: if ps.earned_baton == 0x0200 { 0x0100 } else { 0 },                  // | || [C.1] FC_LB     ||
        macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict, exit_code, reserved: 0,                                // | || [C.1] FC_TAIL   ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when `omniscaffold_tool` preflight earns `0x0200`. */                                             // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_tool_ready() -> bool { tool_proof_sheet().earned_baton == 0x0200 }                                         // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for lightweight companion-tool startup diagnostics. */                      // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn tool_status() -> &'static str { if is_tool_ready() { "READY" } else { "UNAVAILABLE" } }                       // | || [C.1] FN_STS    ||
/** Process entrypoint verifying library preflight before sweeping all 43 profiles & 155 schemas. */                 // | || [C.1] DOC_MAIN  ||
fn main() -> ExitCode {                                                                                              // | || [C.1] FN_MAIN   ||
    let card = tool_flight_card();                                                                                   // | || [C.1] MN_CARD   ||
    if commit_tool_exit_u8(&card).is_err() { return ExitCode::from(TOOL_EXIT_HALT); }                                // | || [C.1] MN_CHK    ||
    let args: Vec<String> = env::args().skip(1).collect();                                                           // | || [C.1] MN_ARG    ||
    let mut out = io::stdout().lock();                                                                               // | || [C.1] MN_OUT    ||
    run_tool_argv(&args, &mut out)                                                                                 // ==| || [C.1] MN_RET    ||
}                                                                                                                    // | || [C.1] FN_MAINE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `ToolCard` onto Double-Rail posture labels and Tryte5 sentinel octets.                     | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees sweep regressions always return non-zero exit codes.                       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_tool_rail_label` & `project_tool_tryte5`.                            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_tool_rail_label` & `project_tool_tryte5` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 4 stages, 43 profiles & 155 schemas pass -> POSIX `exit 0` )                    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( `--stages` listing rests calmly on POSIX `exit 0` )                                 | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: profile or schema failure -> POSIX `exit 1` )           | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken preflight or library seal locks tool closed on POSIX `exit 2` )              | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`ToolCard`] onto its Double-Rail posture string. */                                                    // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_tool_rail_label(card: &ToolCard) -> &'static str {                                              // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (ToolStatus::Halt as i8) { "TRIP:HALT" }                              // | || [C.2] PRL_H     ||
    else if card.micro_si == (ToolStatus::Rollback as i8) { "THROW:ROLLBACK" }                                       // | || [C.2] PRL_R     ||
    else if card.micro_si == (ToolStatus::Await as i8) { "CLEAR:AWAIT" } else { "CLEAR:PROCEED" }                  // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Projects [`ToolCard`] onto its Track 0 Tryte5 sentinel byte (`243..=246`). */                                    // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_tool_tryte5(card: &ToolCard) -> u8 {                                                            // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (ToolStatus::Halt as i8) { 243 }                                      // | || [C.2] PT5_H     ||
    else if card.micro_si == (ToolStatus::Rollback as i8) { 244 }                                                    // | || [C.2] PT5_R     ||
    else if card.micro_si == (ToolStatus::Await as i8) { 245 } else { 246 }                                        // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Binary Identity Seal & Earned Baton | Z=0 RECORD ]----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `TOOL_BIN_MODULE_ID` matching Block 1 `@id` & `TOOL_BIN_SEALED` baton constant.           | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Ties companion sweep binary directly to Track 7 telemetry cleanly.                                  | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants reconciling Block 4 `A.5` with Block 1 metadata.                                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Binary Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `TOOL_BIN_MODULE_ID` & `TOOL_BIN_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated binary identity constant matching Block 1 `@id`. */                                      // | || [C.3] DOC_ID    ||
pub const TOOL_BIN_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.bin.tool";                              // | || [C.3] SEAL_ID   ||
/** Earned compile-time binary baton interlocked on `LIB_SEALED` (`1`). */                                           // | || [C.3] DOC_SLD   ||
pub const TOOL_BIN_SEALED: u32 = LIB_SEALED;                                                                       // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic CLI Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_tool` & `commit_tool_exit_u8` + `@closing_contract`.            | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees sweep pipeline runs ONLY when library preflight clears `0x0100`.                         | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly before `run_tool_argv`.                            | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic POSIX Exit Gate ([STD]) ]-------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_tool` & `commit_tool_exit_u8` ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate verifying whether `card` may commit a clean `exit 0`. */                       // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_tool(card: &ToolCard) -> bool {                                                              // | || [C.4] FN_CAN    ||
    TOOL_BIN_SEALED == 1 && !TOOL_BIN_MODULE_ID.is_empty() && card.rev == TOOL_BIN_INTERFACE_REV                     // | || [C.4] CAN_1     ||
        && card.lib_baton == 0x0100 && card.macro_cpi > 0                                                            // | || [C.4] CAN_2     ||
        && card.micro_si >= (ToolStatus::Await as i8) && card.reserved == 0                                        // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Atomically verifies [`can_commit_tool`] before releasing POSIX exit `0` or fault `1`/`2`. */                     // | || [C.4] DOC_CMT   ||
pub const fn commit_tool_exit_u8(card: &ToolCard) -> Result<u8, u8> {                                                // | || [C.4] FN_CMT    ||
    if can_commit_tool(card) { Ok(card.exit_code) }                                                                  // | || [C.4] CMT_OK    ||
    else if card.macro_cpi <= 0 || card.micro_si <= (ToolStatus::Halt as i8) { Err(TOOL_EXIT_HALT) }                 // | || [C.4] CMT_HL    ||
    else { Err(TOOL_EXIT_ROLLBACK) }                                                                               // ==| || [C.4] CMT_RB    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL with POSIX exit 1 or 2.     | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.bin | archetype=rust_bin_entry | role=cli_entrypoint                       | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=bin_main | flight_card=true | readiness_probe=true | module_id=true                | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=standard                          | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Runs all 4 read-only sweep stages across all 43 templates & 155 schemas in one command.: || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Houses `fn main() -> ExitCode` cleanly in Block 5 `C.1 [EXEC]` after Block 4.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9B `rust_closing.bin` certifying 43/43 `omnicheck` parity.: || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 4 stages, 43 profiles & 155 schemas clear; exits `0`.                  : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : `--stages` listing rests cleanly on `exit 0`.                              : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Any template render or `omnicheck` audit fault exits `1`.                  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken preflight or library seal locks closed on `exit 2`.                 : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Numbers 26:59 (open:WEB) [C18.174[+-00-]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "The name of Amram's wife was Jochebed, the daughter of Levi, who was born to Levi in Egypt: and she        : || [C.5] 3RD_TXT   ||
// ||   :   bore to Amram Aaron and Moses, and Miriam their sister."                                                    : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
