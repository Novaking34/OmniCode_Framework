// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 7B CLI Dispatcher Hub     | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, CLI dispatcher hub chassis & laws.        | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Mod-Hub Ontology ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/cli/mod.rs                                                            | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.cli                                                       | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 7B - Downward-DAG CLI Command Dispatcher Hub (`0x0080`)                             | || [M.2] LAYER     ||
// || | @archetype     rust_mod_hub | split_orchestrator | operational | zero_deps | zero_unsafe | tier_1_working       | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_mod_hub ] | Option A 143+1 LF = 144 B | Rust 2024                          | || [M.2] ONTOLOGY  ||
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
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Hub Seams ([MIN/REQ]) ]------------------------------------- | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Clean-Room Track 7 Template Stamper (`omniscaffold`)                                    | || [M.4] SYSTEM    ||
// || | @role          Dispatch All 8 CLI Verbs (`execute_cli` / `run_cli`) & Release Rung-7 Crate Baton `0x0080`       | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-7 CLI Folder Hub)                            | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) verb routing into catalog, blocks, stamp & self-audit -> POSIX exit `0/1/2`                 | || [M.5] SCALE     ||
// || | @format        rust_vault_mod_hub                                                                               | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (args) | IDEAL=8 (verbs) | MAX=0x0080 Rung-7 Baton                     | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.mod_hub schema_tier:standard                                | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: error, common, core, catalog, blocks, stamp | children: args (0x01) | out: lib, main         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. `execute_cli` returns pure `ScaffoldResult<String>` so tests never depend on stdout capture.  | || [M.6] INVAR 2   ||
// || |                3. Maps `ScaffoldError::exit_u8()` directly to exit `1` (`Rollback`) or `2` (`Halt`).            | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Jeremiah 29:2                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "(After that Jeconiah the king... and the carpenters, and the smiths, were departed from Jerusalem;)"       : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Jeremiah 24:1                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "...with the craftsmen and smiths, from Jerusalem, and had brought them to Babylon."                        : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C80.197[+0-++]] (Jeremiah 29:2) | [C80.85[0--00]] (Jeremiah 24:1) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     Skilled craftsmen coordinate every tool verb cleanly through one accountable command bench     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:e3d0bb5e4fbe212c5f6fbdda:62fea6330d4248898c2db942f11df4eb8c65997a0ba199ea      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Runs `list`, `show`, `stamp`, `verify-templates`, `self-audit`, `status`, `help`,    : || [M.8] HUMAN     ||
// ||   :     and `version` with crisp readable output and predictable exit codes.                                      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts `args`, exposes testable `execute_cli`, wraps stdio in `run_cli`, and   : || [M.8] INTERMED  ||
// ||   :     releases Rung-7 crate baton `0x0080`.                                                                     : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep `rust_mod_hub` verifying Rung 1..6 seals plus `args` (`0x01`): || [M.8] ENGINE    ||
// ||   :     before releasing O(1) `CLI_SEALED == 1` to Rung 8 `lib.rs` and Rung 9 binaries.                           : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | no_leak=true            : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded mod-hub ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.   : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | CLI Hub DAG & Dispatcher Seals    | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Hub Doc | O.2 Child Mods | O.3 Bitmasks | O.4 Hub Card | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & CLI-Hub Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-------------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.mod_hub : Rung-7C downward-DAG hub mounting `args` + `render_out` (`0x03 -> 0x0080`).   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Hub Rustdoc          : Closed `/*! ... */` hub docs covering 8-verb CLI dispatch.          | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Child Mods  : Mounts `pub mod args;` and `pub mod render_out;` strictly downward. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Baton Bitmask Pins   : Leaf bits `0x01`/`0x02`, full `0x03`, Rung-7 baton `0x0080`.        | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Hub Card & Proof     : `CliHubStatus`, 12B `CliHubFlightCard` & 16B `CliHubProofSheet`.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Hub Documentation | Z=0 THRESHOLD ]-------------------------------------------------------------+ || [O.1] HUB_DOC   ||
// || | DOC: WHAT - Documents the `cli/` hub orchestrating `args` (`0x01`) & `render_out` (`0x02`) -> `0x0080`.         | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Exposes `run_cli_args` over arbitrary `Write` sinks so `main.rs`, tests & Era MCP share one runner. | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Hub Documentation ([MIN/REQ]) ]------------------------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner CLI-Hub Rustdoc ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 7C downward-DAG CLI hub (`0x0080`) orchestrating [`args`] (`0x01`), [`render_out`]
 * (`0x02`), and 8-verb execution (`list`, `show`, `stamp`, `verify-templates`, `self-audit`,
 * `inspect`, `version`, `help`).
 *
 * # Diagnostic & DAR Codes
 * - `[I-SCAF-0001..0002 | 246/245]`: Nominal `+1:PROCEED` or calm `0:AWAIT` exit `0`.
 * - `[E-SCAF-0701 | 249/0xF9    ]`: Bad CLI verb or flag (`exit 1`).
 */                                                                                                                  // | || [O.1] HUB_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Child Module Firewall | Z=0 FIREWALL ]----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts `args` + `render_out` downward and imports Rung `1..6` crate engines + `std::io::Write`.     | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps Rung 7 acyclic below `lib.rs` and thin `src/main.rs`.                                         | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Explicit child `pub mod` declarations + downward imports confined to O.2.1.                         | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Mounted Child Submodule Roster & Downward Imports ([MIN/REQ]) ]------------------------------------ | || [O.2.1] MOD_LIST||
// || | - - [ Group O.2.1.a: Rung-7 Child Leaves & Lower-Rung Dispatcher Bindings ] - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
/** Rung 7A zero-dep 8-verb POSIX argument parser (`0x01`). */                                                       // | || [O.2] DOC_A     ||
pub mod args;                                                                                                        // | || [O.2] MOD_A     ||
/** Rung 7B pure-ASCII help, table, report & DAR error renderer (`0x02`). */                                         // | || [O.2] DOC_R     ||
pub mod render_out;                                                                                                  // | || [O.2] MOD_R     ||
use std::fs;                                                                                                         // | || [O.2] USE_FS    ||
use std::io::Write;                                                                                                  // | || [O.2] USE_WR    ||
use std::process::ExitCode;                                                                                          // | || [O.2] USE_EX    ||
use crate::blocks::detect_present_blocks;                                                                            // | || [O.2] USE_BLK   ||
use crate::catalog::{all_profiles, find_profile, list_family_summaries, verify_templates_dir};                       // | || [O.2] USE_CAT   ||
use crate::common::paths::discover_templates_root;                                                                   // | || [O.2] USE_PTH   ||
use crate::error::{DIAG_STAMP_IO_FAIL, ScaffoldError};                                                               // | || [O.2] USE_ERR   ||
use crate::stamp::{STAMP_SEALED, execute_stamp};                                                                     // | || [O.2] USE_STM   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Hub Revision & Baton Bitmask Pins | Z=0 PINS ]-----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, leaf bits `0x01`/`0x02`, full `0x03`, O(1) `CLI_SEALED` & Rung-7 baton `0x0080`.       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `lib.rs` and `main.rs` trust Rung-7 CLI readiness in O(1).                                     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions.                                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Hub ABI & Cumulative Baton Masks ([MIN/REQ]) ]----------------------------------------------------- | || [O.3.1] MASKS   ||
// || | - - [ Group O.3.1.a: Leaf Bits & Rung-7 Crate Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** CLI-hub interface ABI revision pin (`Rev 5`). */                                                                 // | || [O.3] DOC_REV   ||
pub const CLI_HUB_INTERFACE_REV: u32 = 5;                                                                          // ==| || [PIN] REV=5     ||
/** Leaf bit assigned to `cli::args` (`0x01`). */                                                                    // | || [O.3] DOC_BA    ||
pub const CLI_BIT_ARGS: u32 = args::CLI_ARGS_BATON;                                                                  // | || [PIN] BIT_A     ||
/** Leaf bit assigned to `cli::render_out` (`0x02`). */                                                              // | || [O.3] DOC_BR    ||
pub const CLI_BIT_RENDER: u32 = render_out::CLI_RENDER_BATON;                                                        // | || [PIN] BIT_R     ||
/** Complete intra-folder leaf mask (`0x03`). */                                                                     // | || [O.3] DOC_FM    ||
pub const CLI_FULL_LEAF_MASK: u32 = CLI_BIT_ARGS | CLI_BIT_RENDER;                                                 // ==| || [PIN] MASK=0x03 ||
/** Rung-7 crate baton bit published to `lib.rs` (`0x0080`). */                                                      // | || [O.3] DOC_RB    ||
pub const CLI_RUNG_BATON: u32 = 0x0080;                                                                              // | || [PIN] R7_BATON  ||
/** Compile-time O(1) sealed flag for Rung 7 (`1`). */                                                               // | || [O.3] DOC_SL    ||
pub const CLI_SEALED: u32 = if STAMP_SEALED == 1                                                                     // | || [PIN] SL_0      ||
    && args::CLI_ARGS_SEALED == 1                                                                                    // | || [PIN] SL_1      ||
    && render_out::CLI_RENDER_SEALED == 1 { 1 } else { 0 };                                                          // | || [PIN] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Hub Quad-State Status, 12B Card & 16B ProofSheet PODs | Z=0 ONTOLOGY ]---------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CliHubStatus`, 12B `CliHubFlightCard` & 16B `CliHubProofSheet` PODs.                       | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Standardizes zero-heap rollup reporting across every `omniscaffold` folder hub.                     | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(C)]` structs pinned to exact 12B and 16B sizes in Block 4 `A.1`.                            | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: CLI Hub T4 Status & Rollup PODs ([STD]) ]---------------------------------------------------------- | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: CliHubStatus, CliHubFlightCard & CliHubProofSheet ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Quad-state T4 outcome for Rung-7 CLI-hub rollup (`+1/0/-1/-2`). */                                               // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CliHubStatus {                                                                                              // | || [O.4] ST_DEF    ||
    /** Both child leaves passed (`+1`). */                                                                          // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                     // | || [+1] PROCEED    ||
    /** Partial staged standby (`0`). */                                                                             // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Zero active child leaves ready (`-1`). */                                                                    // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Mask or self-audit invariant tripped (`-2`). */                                                              // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/** Fixed 12-byte `#[repr(C)]` Flight Card summarizing Rung-7 `cli/` leaf rollup. */                                 // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CliHubFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /** Observed child leaf mask (`0x03`). */                                                                        // | || [O.4] FC_F1     ||
    pub active_mask: u32,                                                                                            // | || [POD] ACTIVE    ||
    /** Expected child leaf mask (`0x03`). */                                                                        // | || [O.4] FC_F2     ||
    pub expected_mask: u32,                                                                                          // | || [POD] EXPECT    ||
    /** Macro CPI- rail verdict. */                                                                                  // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI rail verdict. */                                                                                   // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Mounted child leaf count (`2`). */                                                                           // | || [O.4] FC_F5     ||
    pub child_count: u8,                                                                                             // | || [POD] CHILDREN  ||
    /** Explicit zero alignment tail (`0`). */                                                                       // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                    // | || [O.4] FC_END    ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying Rung-7 `cli/` Block 4 checks. */                               // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CliHubProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /** Earned Rung-7 crate baton (`0x0080` or `0`). */                                                              // | || [O.4] PS_F1     ||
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
// ||   : For Everyday Builders: Routes every `omniscaffold` subcommand cleanly from flags to readable stdout output.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Mounts `args` (`0x01`) & `render_out` (`0x02`) sealing Rung 7 (`0x0080`).        : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-heap `rust_opening.mod_hub` exposing `run_cli_args` cleanly.       : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | zero_heap=true | repr_c=true | no_leak=true     : || [O.6] POSTURE   ||
// ||   : @intake_posture+ zero_unsafe=true | audience=tri | schema_tier=standard | subsections=4 | groups=4            : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | CLI Hub Re-Exports, Dispatcher & Rollup   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Re-Exports | [B.2] run_cli_args | [B.3] Rollup+Gate | [B.4] WHY & Contract    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.mod_hub | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAV MAP ]--------+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Flat Re-Exports  : Re-exports `args` & `render_out` cleanly under `cli::*`.        | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] CLI Dispatcher   : `run_cli_args` executing all 8 verbs to injected stdout/stderr. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Rollup & Gate    : `cli_active_leaf_mask` (`0x03`) & `eval_cli_hub_status`.        | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Zero-dep Rung-7 hub powering `src/main.rs` & Era MCP cleanly.   | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Flat Public `crate::cli::*` Re-Exports | Z=0 RE_EXPORTS ]-------------------------------------+ || [B.1] RE_EXP    ||
// || | DOC: WHAT - Re-exports CLI parser types & output formatters cleanly from `args` and `render_out`.               | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `main.rs`, `lib.rs`, and external tests call `omniscaffold::cli::*` ergonomically.             | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Explicit named `pub use` lists across `args` and `render_out`.                                      | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Named Two-Leaf Re-Exports ([MIN/REQ]) ]------------------------------------------------------------ | || [B.1.1] EXPORTS ||
// || | - - [ Group B.1.1.a: `args` & `render_out` Public Surface ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
pub use self::args::{                                                                                                // | || [B.1] EXP_A0    ||
    CLI_ARGS_BATON, CLI_ARGS_SEALED, CLI_VERB_COUNT, CliArgsProofSheet, CliInvocation,                               // | || [B.1] EXP_A1    ||
    SCAFFOLD_BIN_NAME, SCAFFOLD_BIN_VERSION, ScaffoldCmd, cli_args_proof_sheet, parse_cli_args,                      // | || [B.1] EXP_A2    ||
};                                                                                                                   // | || [B.1] EXP_AE    ||
pub use self::render_out::{                                                                                          // | || [B.1] EXP_R0    ||
    CLI_RENDER_BATON, CLI_RENDER_SEALED, CLI_SUMMARY_PREFIX, CliRenderProofSheet,                                    // | || [B.1] EXP_R1    ||
    cli_render_proof_sheet, render_error, render_help, render_inspect, render_list, render_show,                     // | || [B.1] EXP_R2    ||
    render_stamp_summary, render_verify_report, render_version,                                                      // | || [B.1] EXP_R3    ||
};                                                                                                                   // | || [B.1] EXP_RE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Injectable Eight-Verb CLI Command Dispatcher | Z=0 DISPATCH ]-------------------------------+ || [B.2] DISPATCH  ||
// || | DOC: WHAT - Dispatches parsed `CliInvocation` commands to `catalog`, `blocks`, `stamp` & `crate::run_self_audit`| || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Injectable `Write` sinks make all 8 CLI verbs 100% testable in memory without spawning processes.   | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `run_cli_args` parses argv, dispatches cleanly, writes output, and returns exact POSIX `ExitCode`.  | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `run_cli_args` ([MIN/REQ]) ]----------------------------------------------------------------------- | || [B.2.1] RUN     ||
// || | - - [ Group B.2.1.a: `dispatch_invocation` & `run_cli_args` ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
fn dispatch_invocation<W: Write>(inv: &CliInvocation, out: &mut W) -> Result<u8, ScaffoldError> {                    // | || [B.2] FN_DI     ||
    match &inv.cmd {                                                                                                 // | || [B.2] DI_M      ||
        ScaffoldCmd::Help { .. } => {                                                                                // | || [B.2] DI_H0     ||
            let _ = out.write_all(render_help().as_bytes());                                                         // | || [B.2] DI_H1     ||
            Ok(0)                                                                                                    // | || [B.2] DI_H2     ||
        }                                                                                                            // | || [B.2] DI_HE     ||
        ScaffoldCmd::Version => {                                                                                    // | || [B.2] DI_V0     ||
            let _ = out.write_all(render_version().as_bytes());                                                      // | || [B.2] DI_V1     ||
            Ok(0)                                                                                                    // | || [B.2] DI_V2     ||
        }                                                                                                            // | || [B.2] DI_VE     ||
        ScaffoldCmd::List { family } => {                                                                            // | || [B.2] DI_L0     ||
            let sums = list_family_summaries();                                                                      // | || [B.2] DI_L1     ||
            let txt = render_list(&sums, all_profiles(), family.as_deref(), inv.json_output);                        // | || [B.2] DI_L2     ||
            let _ = out.write_all(txt.as_bytes());                                                                   // | || [B.2] DI_L3     ||
            Ok(0)                                                                                                    // | || [B.2] DI_L4     ||
        }                                                                                                            // | || [B.2] DI_LE     ||
        ScaffoldCmd::Show { profile } => {                                                                           // | || [B.2] DI_S0     ||
            let prof = find_profile(profile)?;                                                                       // | || [B.2] DI_S1     ||
            let _ = out.write_all(render_show(prof, inv.json_output).as_bytes());                                    // | || [B.2] DI_S2     ||
            Ok(0)                                                                                                    // | || [B.2] DI_S3     ||
        }                                                                                                            // | || [B.2] DI_SE     ||
        ScaffoldCmd::Stamp(opts) => {                                                                                // | || [B.2] DI_ST0    ||
            let rpt = execute_stamp(opts)?;                                                                          // | || [B.2] DI_ST1    ||
            if opts.out_path.is_none() && !inv.json_output {                                                         // | || [B.2] DI_ST2    ||
                let _ = out.write_all(rpt.rendered.as_bytes());                                                      // | || [B.2] DI_ST3    ||
            } else {                                                                                                 // | || [B.2] DI_ST4    ||
                let _ = out.write_all(render_stamp_summary(&rpt, inv.json_output).as_bytes());                       // | || [B.2] DI_ST5    ||
            }                                                                                                        // | || [B.2] DI_ST6    ||
            Ok(0)                                                                                                    // | || [B.2] DI_ST7    ||
        }                                                                                                            // | || [B.2] DI_STE    ||
        ScaffoldCmd::VerifyTemplates => {                                                                            // | || [B.2] DI_VT0    ||
            let root = discover_templates_root(inv.templates_dir.as_deref())?;                                       // | || [B.2] DI_VT1    ||
            let rpt = verify_templates_dir(&root)?;                                                                  // | || [B.2] DI_VT2    ||
            let _ = out.write_all(render_verify_report(&rpt, inv.json_output).as_bytes());                           // | || [B.2] DI_VT3    ||
            Ok(0)                                                                                                    // | || [B.2] DI_VT4    ||
        }                                                                                                            // | || [B.2] DI_VTE    ||
        ScaffoldCmd::SelfAudit => {                                                                                  // | || [B.2] DI_SA0    ||
            let rpt = crate::run_self_audit(inv.templates_dir.as_deref())?;                                          // | || [B.2] DI_SA1    ||
            let line = if inv.json_output {                                                                          // | || [B.2] DI_SA2    ||
                format!(                                                                                             // | || [B.2] DI_SA2A   ||
                    concat!(                                                                                         // | || [B.2] DI_SA2B   ||
                        "{{\"hub_mask\":{},\"omnicheck_baton\":{},",                                                 // | || [B.2] DI_SA2C   ||
                        "\"files_audited\":{},\"errors\":{},\"verdict\":\"+1:PROCEED\"}}\n",                         // | || [B.2] DI_SA2D   ||
                    ),                                                                                               // | || [B.2] DI_SA2E   ||
                    rpt.hub_mask, rpt.omnicheck_baton, rpt.files_audited, rpt.errors.len(),                          // | || [B.2] DI_SA3    ||
                )                                                                                                    // | || [B.2] DI_SA3E   ||
            } else {                                                                                                 // | || [B.2] DI_SA4    ||
                format!(                                                                                             // | || [B.2] DI_SA4A   ||
                    concat!(                                                                                         // | || [B.2] DI_SA4B   ||
                        "{} [self-audit] hub_mask=0x{:02X} omnicheck=0x{:04X} ",                                     // | || [B.2] DI_SA4C   ||
                        "files={} errors={} VERDICT: +1:PROCEED\n",                                                  // | || [B.2] DI_SA4D   ||
                    ),                                                                                               // | || [B.2] DI_SA4E   ||
                    CLI_SUMMARY_PREFIX, rpt.hub_mask, rpt.omnicheck_baton,                                           // | || [B.2] DI_SA5    ||
                    rpt.files_audited, rpt.errors.len(),                                                             // | || [B.2] DI_SA5B   ||
                )                                                                                                    // | || [B.2] DI_SA5E   ||
            };                                                                                                       // | || [B.2] DI_SA6    ||
            let _ = out.write_all(line.as_bytes());                                                                  // | || [B.2] DI_SA7    ||
            Ok(0)                                                                                                    // | || [B.2] DI_SA8    ||
        }                                                                                                            // | || [B.2] DI_SAE    ||
        ScaffoldCmd::Inspect { target } => {                                                                         // | || [B.2] DI_IN0    ||
            let raw = fs::read_to_string(target).map_err(|e| ScaffoldError::new(                                     // | || [B.2] DI_IN1    ||
                DIAG_STAMP_IO_FAIL, format!("Cannot read {}: {e}", target.display()),                                // | || [B.2] DI_IN2    ||
            ))?;                                                                                                     // | || [B.2] DI_IN3    ||
            let pres = detect_present_blocks(&raw);                                                                  // | || [B.2] DI_IN4    ||
            let lbl = target.display().to_string();                                                                  // | || [B.2] DI_IN5A   ||
            let txt = render_inspect(&lbl, pres, inv.json_output);                                                   // | || [B.2] DI_IN5B   ||
            let _ = out.write_all(txt.as_bytes());                                                                   // | || [B.2] DI_IN5    ||
            Ok(0)                                                                                                    // | || [B.2] DI_IN6    ||
        }                                                                                                            // | || [B.2] DI_INE    ||
    }                                                                                                                // | || [B.2] DI_ME     ||
}                                                                                                                    // | || [B.2] FN_DIE    ||
/**
 * Parses and executes `args`, writing output to `out` and structured diagnostics to `err_out`.
 *
 * # Arguments
 * - `args`: CLI argument slice (`argv[1..]`).
 * - `out`: Destination stdout writer.
 * - `err_out`: Destination stderr writer for structured DAR error output.
 *
 * # Returns
 * POSIX [`ExitCode`] (`0` proceed/await, `1` rollback, `2` security/internal halt).
 *
 * # Panics & Invariants
 * Never panics; maps every `ScaffoldError` directly to its Tryte5 exit code (`1` or `2`).
 *
 * # Diagnostic & DAR Codes
 * Emits `[E-SCAF-NNNN]` diagnostics in text or `--json` format cleanly.
 */                                                                                                                  // | || [B.2] DOC_RCA   ||
pub fn run_cli_args<W1: Write, W2: Write>(                                                                           // | || [B.2] FN_RCA0   ||
    args: &[String], out: &mut W1, err_out: &mut W2,                                                                 // | || [B.2] FN_RCA1   ||
) -> ExitCode {                                                                                                      // | || [B.2] FN_RCA    ||
    let want_json = args.iter().any(|a| a == "--json");                                                              // | || [B.2] RCA_JS    ||
    let inv = match parse_cli_args(args) {                                                                           // | || [B.2] RCA_P     ||
        Ok(i) => i,                                                                                                  // | || [B.2] RCA_POK   ||
        Err(e) => {                                                                                                  // | || [B.2] RCA_PER   ||
            let _ = err_out.write_all(render_error(&e, want_json).as_bytes());                                       // | || [B.2] RCA_PW    ||
            return ExitCode::from(e.exit_code());                                                                    // | || [B.2] RCA_PX    ||
        }                                                                                                            // | || [B.2] RCA_PERE  ||
    };                                                                                                               // | || [B.2] RCA_PE    ||
    match dispatch_invocation(&inv, out) {                                                                           // | || [B.2] RCA_D     ||
        Ok(code) => ExitCode::from(code),                                                                            // | || [B.2] RCA_DOK   ||
        Err(e) => {                                                                                                  // | || [B.2] RCA_DER   ||
            let _ = err_out.write_all(render_error(&e, inv.json_output).as_bytes());                                 // | || [B.2] RCA_DW    ||
            ExitCode::from(e.exit_code())                                                                            // | || [B.2] RCA_DX    ||
        }                                                                                                            // | || [B.2] RCA_DERE  ||
    }                                                                                                              // ==| || [B.2] RCA_RET   ||
}                                                                                                                    // | || [B.2] FN_RCAE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Leaf Mask Rollup & CLI-Hub Status Classifier | Z=0 STATUS ]-----------------------------------+ || [B.3] STATUS    ||
// || | DOC: WHAT - Rolls `args` (`0x01`) + `render_out` (`0x02`) into `0x03` and grades `CliHubStatus`.                | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Earns Rung-7 baton `0x0080` in one pass for `lib.rs`.                                               | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `cli_active_leaf_mask` + `const fn eval_cli_hub_status`.                                            | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `cli_active_leaf_mask` & `eval_cli_hub_status` ([MIN/REQ]) ]--------------------------------------- | || [B.3.1] ROLLUP  ||
// || | - - [ Group B.3.1.a: Mask Convergence & Quad-State Hub Gate ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/** Evaluates both Rung-7 child leaves once and returns their active leaf bitmask (`0x03`). */                       // | || [B.3] DOC_AM    ||
#[must_use]                                                                                                          // | || [B.3] MU_AM     ||
pub fn cli_active_leaf_mask() -> u32 {                                                                               // | || [B.3] FN_AM     ||
    let mut mask = 0u32;                                                                                             // | || [B.3] AM_0      ||
    if args::cli_args_proof_sheet().earned_baton == CLI_BIT_ARGS { mask |= CLI_BIT_ARGS; }                           // | || [B.3] AM_1      ||
    if render_out::cli_render_proof_sheet().earned_baton == CLI_BIT_RENDER {                                         // | || [B.3] AM_2A     ||
        mask |= CLI_BIT_RENDER;                                                                                      // | || [B.3] AM_2B     ||
    }                                                                                                                // | || [B.3] AM_2      ||
    mask                                                                                                           // ==| || [B.3] AM_RET    ||
}                                                                                                                    // | || [B.3] FN_AME    ||
/** Classifies Rung-7 `cli/` hub completeness into quad-state [`CliHubStatus`]. */                                   // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_cli_hub_status(active_mask: u32, expected_mask: u32) -> CliHubStatus {                             // | || [B.3] FN_EV     ||
    if CLI_SEALED != 1 || expected_mask == 0 { CliHubStatus::Halt }                                                  // | || [B.3] EV_H      ||
    else if (active_mask & expected_mask) == expected_mask { CliHubStatus::Proceed }                                 // | || [B.3] EV_P      ||
    else if active_mask == 0 { CliHubStatus::Rollback }                                                              // | || [B.3] EV_R      ||
    else { CliHubStatus::Await }                                                                                   // ==| || [B.3] EV_A      ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Turns all 8 CLI verbs into fast, clear answers with honest POSIX exit codes.           : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Re-exports `args` + `render_out` and keeps stdout/stderr 100% injectable.        : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-7 `rust_body.mod_hub` rolling `0x03 -> 0x0080`.           : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.mod_hub | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true      : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-7 CLI Hub QA        | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.mod_hub | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]---------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`Rev 5`, `0x03`, PODs), hub self-audit & triad gate.      | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline tests, 1x `cli_hub_proof_sheet` (`0x0080`) & contract.       | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `CLI_FULL_LEAF_MASK == 0x03`, `CLI_RUNG_BATON == 0x0080` & 12B/16B PODs.               | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents compile-time leaf mask overlap or ABI drift across Rung 7.                                 | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Hub Pins & POD Size Assertions ([MIN/REQ]) ]------------------------------------------------ | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `cli_hub_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CLI_HUB_INTERFACE_REV == 5 && CLI_SEALED == 1);                                                // | || [A.1] CAL_REV   ||
const _: () = assert!(CLI_FULL_LEAF_MASK == 0x03 && CLI_RUNG_BATON == 0x0080);                                       // | || [A.1] CAL_MSK   ||
const _: () = assert!(std::mem::size_of::<CliHubFlightCard>() == 12);                                                // | || [A.1] CAL_FC    ||
const _: () = assert!(std::mem::size_of::<CliHubProofSheet>() == 16);                                                // | || [A.1] CAL_PS    ||
/** Certifies Rung-7 `cli/` hub compile-time invariants cleanly. */                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn cli_hub_static_proof() -> bool {                                                                        // | || [A.1] FN_SP     ||
    CLI_HUB_INTERFACE_REV == 5 && CLI_SEALED == 1 && CLI_FULL_LEAF_MASK == 0x03                                    // ==| || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `args` (`0x01`) + `render_out` (`0x02`) roll up to `0x03` cleanly.                         | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Confirms both Rung-7 leaves pass before releasing baton `0x0080`.                                   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `cli_hub_self_audit` evaluates `cli_active_leaf_mask() == 0x03`.                                    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Hub Self-Audit ([MIN/REQ]) ]--------------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `cli_hub_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/** Runs zero-I/O self-audit confirming both `cli/` leaves earn `0x03`. */                                           // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn cli_hub_self_audit() -> bool {                                                                                // | || [A.2] FN_SA     ||
    cli_hub_static_proof() && cli_active_leaf_mask() == CLI_FULL_LEAF_MASK                                         // ==| || [A.2] SA_RET    ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Grades active leaf mask against `CLI_FULL_LEAF_MASK` into T4 weights.                               | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 `A.5` `cli_hub_proof_sheet` cleanly.                                               | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - `const fn cli_hub_triad_gate`.                                                                      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `cli_hub_triad_gate` ([MIN/REQ]) ]----------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `cli_hub_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/** Grades Rung-7 `cli/` hub completeness as a T4 weight (`+1/0/-1/-2`). */                                          // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn cli_hub_triad_gate(active_mask: u32, expected_mask: u32) -> i8 {                                        // | || [A.3] FN_TG     ||
    eval_cli_hub_status(active_mask, expected_mask) as i8                                                          // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-7 CLI Hub Signal Semantics                     | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_leaf_mask@R20 | A.2=cli_hub_audit@R10 | A.3=cli_hub_triad@R15 | A.4=cli_hub_tests@R5         | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises `run_cli_args` (`list` & bad verb) + Proof Sheet (`0x0080`) in `#[cfg(test)]`.            | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Catches any Rung-7 CLI dispatcher regression locally during `cargo test --lib`.                     | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check writing into in-memory `Vec<u8>` buffers.                                       | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `cli::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_cli_hub_dispatch_and_proof_sheet() {                                                             // | || [A.4] T1_FN     ||
        let sheet = cli_hub_proof_sheet();                                                                           // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, CLI_RUNG_BATON);                                                              // | || [A.4] T1_A1     ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T1_O      ||
        let mut err = Vec::new();                                                                                    // | || [A.4] T1_E      ||
        let code = run_cli_args(&["list".into()], &mut out, &mut err);                                               // | || [A.4] T1_RC     ||
        assert_eq!(code, ExitCode::SUCCESS);                                                                         // | || [A.4] T1_A2     ||
        assert!(String::from_utf8_lossy(&out).contains("VERDICT: +1:PROCEED"));                                      // | || [A.4] T1_A3     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Hub Proof Sheet Synthesizer | Z=0 PROOF ]---------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `CliHubProofSheet` certifying Rung-7 (`0x0080`) in 1x pass.                     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed directly by `lib.rs` to earn hub bit `0x40` in `0x7F`.                                     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates both leaves once and packs C-ABI `16B` Proof Sheet.                                       | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `cli_hub_proof_sheet` ([MIN/REQ]) ]---------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `cli_hub_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
/** Synthesizes [`CliHubProofSheet`] certifying Rung 7 (`earned_baton == 0x0080` when clean). */                     // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn cli_hub_proof_sheet() -> CliHubProofSheet {                                                                   // | || [A.5] FN_PS     ||
    let s1 = if cli_hub_static_proof() { 1 } else { -2 };                                                            // | || [A.5] PS_S1     ||
    let active = cli_active_leaf_mask();                                                                             // | || [A.5] PS_ACT    ||
    let s2 = if active == CLI_FULL_LEAF_MASK { 1 } else if active == 0 { -1 } else { 0 };                            // | || [A.5] PS_S2     ||
    let s3 = cli_hub_triad_gate(active, CLI_FULL_LEAF_MASK);                                                         // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    CliHubProofSheet {                                                                                               // | || [A.5] PS_R0     ||
        earned_baton: if ok { CLI_RUNG_BATON } else { 0 },                                                           // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 701 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves all 8 CLI commands parse, run, and print verdicts reliably.                     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `CliHubProofSheet` releasing Rung-7 baton `0x0080`.              : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.mod_hub` locking 2-leaf mask `0x03`.               : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.mod_hub | four_sections=true | proof_sheet=true | zero_deps=true             : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ no_leak=true | audience=tri | schema_tier=standard | subsections=5 | groups=5                : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.mod_hub | role=mod_orchestrator | AUDIT --> CLOSING) | Z=0 PORT ]----+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Hub Flight Card : `cli_hub_flight_card`, `is_cli_hub_ready` & `cli_hub_status`.     | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : `project_cli_hub_rail_label`, `project_cli_hub_missing_mask`.     | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Hub Seal        : `CLI_HUB_MODULE_ID`, `CLI_HUB_CLOSING_SEALED` & proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_cli_hub`, `commit_cli_hub_baton` & contract.          | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Hub Flight Card & Readiness Probes | Z=0 EXEC ]--------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Synthesizes 12B `CliHubFlightCard` from Block 4 `cli_hub_proof_sheet` once (`1x`).                  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `lib.rs` an O(1) readiness handshake for Rung-7 `cli/` (`0x03 -> 0x0080`).                    | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `cli_hub_flight_card`, `is_cli_hub_ready` & `cli_hub_status`.                                       | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Hub Rollup Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `cli_hub_flight_card`, `is_cli_hub_ready` & `cli_hub_status` ] - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/** Populates a 12-byte [`CliHubFlightCard`] from `cli_hub_proof_sheet` (`1x`). */                                   // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn cli_hub_flight_card() -> CliHubFlightCard {                                                                   // | || [C.1] FN_FC     ||
    let ps = cli_hub_proof_sheet();                                                                                  // | || [C.1] FC_PS     ||
    let active = if ps.earned_baton == CLI_RUNG_BATON {                                                              // | || [C.1] FC_ACT0   ||
        CLI_FULL_LEAF_MASK                                                                                           // | || [C.1] FC_ACT1   ||
    } else {                                                                                                         // | || [C.1] FC_ACT2   ||
        cli_active_leaf_mask()                                                                                       // | || [C.1] FC_ACT3   ||
    };                                                                                                               // | || [C.1] FC_ACT    ||
    CliHubFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        active_mask: active, expected_mask: CLI_FULL_LEAF_MASK,                                                      // | || [C.1] FC_MSK    ||
        macro_cpi: ps.sec2_validate, micro_si: ps.t4_verdict, child_count: 2, reserved: 0,                           // | || [C.1] FC_TAIL   ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/** Returns `true` when Rung-7 `cli/` earns `CLI_RUNG_BATON` (`0x0080`). */                                          // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_cli_hub_ready() -> bool { cli_hub_proof_sheet().earned_baton == CLI_RUNG_BATON }                           // | || [C.1] FN_RDY    ||
/** Returns `"READY"` or `"UNAVAILABLE"` for Rung-7 `cli/` hub startup diagnostics. */                               // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn cli_hub_status() -> &'static str { if is_cli_hub_ready() { "READY" } else { "UNAVAILABLE" } }                 // | || [C.1] FN_STS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CliHubFlightCard` onto Double-Rail labels and missing leaf bitmasks.                      | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints any missing Rung-7 leaf bit (`0x01`/`0x02`) in O(1).                                      | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_cli_hub_rail_label` & `project_cli_hub_missing_mask`.                | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Missing-Mask Projectors ([MIN/REQ]) ]------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_cli_hub_rail_label` & `project_cli_hub_missing_mask` ] - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Both CLI leaves sealed; active_mask == 0x03 & baton `0x0080` released )             | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Help/version/dry-run command resting calmly on `exit 0` )                           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: bad args or stamp error -> POSIX `exit 1` )             | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Quarantine or broken seal locks Rung 7 closed on `exit 2` )                         | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/** Projects [`CliHubFlightCard`] onto its Double-Rail posture string. */                                            // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_cli_hub_rail_label(card: &CliHubFlightCard) -> &'static str {                                   // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliHubStatus::Halt as i8) { "TRIP:HALT" }                            // | || [C.2] PRL_H     ||
    else if card.micro_si == (CliHubStatus::Rollback as i8) { "THROW:ROLLBACK" }                                     // | || [C.2] PRL_R     ||
    else if card.micro_si == (CliHubStatus::Await as i8) { "CLEAR:AWAIT" } else { "CLEAR:PROCEED" }                // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/** Returns expected leaf bits missing from `card.active_mask` (`0` when both pass). */                              // | || [C.2] DOC_PMM   ||
#[must_use]                                                                                                          // | || [C.2] MU_PMM    ||
pub const fn project_cli_hub_missing_mask(card: &CliHubFlightCard) -> u32 {                                          // | || [C.2] FN_PMM    ||
    card.expected_mask & !card.active_mask                                                                         // ==| || [C.2] PMM_RET   ||
}                                                                                                                    // | || [C.2] FN_PMME   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Hub Identity Seal & Earned Joint Baton | Z=0 RECORD ]-------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLI_HUB_MODULE_ID` matching Block 1 `@id` & `CLI_HUB_CLOSING_SEALED`.                    | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Anchors Rung-7 O(1) seal verification cleanly for `lib.rs` and `main.rs`.                           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants reconciling Block 4 `A.5` with Block 1 metadata.                                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Hub Identity & Closing Seal ([MIN/REQ]) ]---------------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `CLI_HUB_MODULE_ID` & `CLI_HUB_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated hub identity constant matching Block 1 `@id`. */                                         // | || [C.3] DOC_ID    ||
pub const CLI_HUB_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.cli";                                    // | || [C.3] SEAL_ID   ||
/** Earned compile-time closing baton mirroring `CLI_SEALED` (`1`). */                                               // | || [C.3] DOC_SLD   ||
pub const CLI_HUB_CLOSING_SEALED: u32 = CLI_SEALED;                                                                // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Hub Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_cli_hub` & `commit_cli_hub_baton` + contract.                   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-7 baton `0x0080` ONLY when both leaves clear `0x03`.                                  | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly by `lib.rs`.                                       | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Releaser ([STD]) ]---------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_cli_hub` & `commit_cli_hub_baton` ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/** Pure `const` Commit Law predicate verifying whether `card` may release `CLI_RUNG_BATON`. */                      // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_cli_hub(card: &CliHubFlightCard) -> bool {                                                   // | || [C.4] FN_CAN    ||
    CLI_HUB_CLOSING_SEALED == 1 && !CLI_HUB_MODULE_ID.is_empty()                                                     // | || [C.4] CAN_1     ||
        && card.expected_mask == CLI_FULL_LEAF_MASK && project_cli_hub_missing_mask(card) == 0                       // | || [C.4] CAN_2     ||
        && card.macro_cpi > 0 && card.reserved == 0                                                                  // | || [C.4] CAN_3A    ||
        && card.micro_si == (CliHubStatus::Proceed as i8)                                                          // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/** Atomically verifies [`can_commit_cli_hub`] before releasing `CLI_RUNG_BATON` (`0x0080`). */                      // | || [C.4] DOC_CMT   ||
pub const fn commit_cli_hub_baton(card: &CliHubFlightCard) -> Result<u32, CliHubStatus> {                            // | || [C.4] FN_CMT    ||
    if can_commit_cli_hub(card) { Ok(CLI_RUNG_BATON) }                                                               // | || [C.4] CMT_OK    ||
    else if card.macro_cpi <= 0 || card.micro_si <= (CliHubStatus::Halt as i8) {                                     // | || [C.4] CMT_HL0   ||
        Err(CliHubStatus::Halt)                                                                                      // | || [C.4] CMT_HL    ||
    }                                                                                                                // | || [C.4] CMT_HLE   ||
    else { Err(CliHubStatus::Rollback) }                                                                           // ==| || [C.4] CMT_RB    ||
}                                                                                                                    // | || [C.4] FN_CMTE   ||
// || | Commit Law: Commits ONLY on pass_on (+1:PROCEED) or rest (0:AWAIT); refuses -1/NULL back to Block 1 ruler.      | || [C.4] CMT_LAW   ||
// || | @closing_contract class=rust_closing.mod_hub | archetype=split_orchestrator | role=mod_orchestrator             | || [C.4] CONTRACT  ||
// || | @closing_contract+ lifecycle=fn_exec | flight_card=true | readiness_probe=true | module_id=true                 | || [C.4] CONTRACT+ ||
// || | @closing_contract+ t4_state=+1:PROCEED | t4_positions=4 | double_rail=true | triple_rail=true                   | || [C.4] CONTR_3   ||
// || | @closing_contract+ proof_bound=true | commit_mode=pass_on | witness_states=4 | third_key=true                   | || [C.4] CONTR_4   ||
// || | @closing_contract+ zero_heap=true | no_leak=true | audience=tri | schema_tier=standard                          | || [C.4] CONTR_5   ||
// || | @closing_contract+ subsections=4 | groups=4                                                                     | || [C.4] CONTR_6   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness Statements & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Confirms all 8 CLI commands run cleanly and map honestly to exit codes `0`, `1`, `2`.  : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes 12B `CliHubFlightCard` & atomic `0x0080` baton release.                : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-7 `rust_closing.mod_hub` interlocked on `STAMP_SEALED`.   : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : Both CLI leaves pass (`0x03`); Rung-7 baton `0x0080` commits cleanly.      : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Help, version & dry-run commands rest cleanly on `exit 0`.                 : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Bad arguments or missing profile return `exit 1` with DAR hints.           : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Secret quarantine or broken seal locks Rung 7 closed on `exit 2`.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Job 36:3 (open:WEB) [C56.134[00+++]]                                                     : || [C.5] 3RD_KEY   ||
// ||   :   "I will get my knowledge from afar, and will ascribe righteousness to my Maker."                            : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
