// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung-9 Dual-Mode POSIX CLI Hub (`0x0800`)| [Z:+1] META   || [Z:+1] METADATA ||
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
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Mod-Hub Ontology ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/cli/mod.rs                                                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.cli                                                          | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 9 Hub - 7-Leaf Dual-Mode POSIX CLI Orchestrator (`0x7F -> 0x0800`)                  | || [M.2] LAYER     ||
// || | @archetype     rust_mod_hub | split_orchestrator | std_only | zero_deps | zero_unsafe | tier_1_working          | || [M.2] KIND      ||
// || | @ontology      <ACTIVE> [ rust_vault_mod_hub ] | Option A 143+1 LF = 144 B | Rust 2024                          | || [M.2] ONTOLOGY  ||
// || | - - [ Group M.1.1.b: Version, Coordinate & Provenance ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.1.1.b   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV5 LOCK ||
// || | @created       2026-11-21                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHORS   ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] ORIGIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS & SCALE | M.6: SEAMS & INVARIANTS | Z=0 CONTRACT ]-------------------+ || [REQ] M.4..M.6  ||
// || | ---[ M.4.1: Architectural Role, Chassis Envelope & Rust Seams ([MIN/REQ]) ]------------------------------------ | || [M.4.1] ROLE_SM ||
// || | - - [ Group M.4.1.a: System Role, Maturity & Chassis Profile ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.a   ||
// || | @system        OmniCode Track 7 Unified Chain (`omnitool`) & Standalone Validator (`omnicheck`)                 | || [M.4] SYSTEM    ||
// || | @role          Orchestrate 7 CLI Leaves (`catalog..toolchain` -> `0x7F`) & Emit Rung-9 Baton `0x0800`           | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-9 Dual-Mode CLI Hub)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(7) flat leaf cascade (`0x7F -> 0x0800`) across catalog, args, bundles, render..toolchain       | || [M.5] SCALE     ||
// || | @format        rust_vault_mod_hub                                                                               | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=0x01 (catalog) | IDEAL=0x7F (7 leaves) | MAX=0x0800 Rung-9 Baton            | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:rust_metadata.mod_hub schema_tier:standard                                      | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         children: catalog, args, bundles, render, seal_cmd, dispatch, toolchain | out: lib, main, bin    | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero external CLI crates; preserves 100% flat `omnicheck::cli::*` compatibility re-exports.   | || [M.6] INVAR 2   ||
// || |                3. Links `E/W-CLI-0801..0804` and releases `CLI_SEALED = 1` strictly when all 7 leaves clear.    | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 7:6                                                                                     : || [Z:-1] KJV (0)  ||
// ||   :   "Arise, O LORD, in thine anger, lift up thyself because of the rage of mine enemies: and awake for me to    : || [Z:-1] KJV_TXT  ||
// ||   :    the judgment that thou hast commanded."                                                                    : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web Proverbs 3:11                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "My son, don't despise Yahweh's discipline, neither be weary of his reproof:"                               : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C57.150[0+0+-]] (Psalms 7:6) | [C67.185[+-+0+]] (Proverbs 3:11) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Seven modular CLI leaves converge cleanly under one Rung-9 hub uniting standalone and toolchain: || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:296c2a3eafdb56c0704b0559:154e91d4b2c1c469b3d5b0c7be17fba36d14731b96edd422      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Keeps every flag (`-v`, `-q`, `-s`, `--scope`, `--format`) and all 23 auditors       : || [M.8] HUMAN     ||
// ||   :     working identically whether called through `omnicheck` directly or chained via `omnitool`.                : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Mounts 7 single-responsibility CLI leaves (`catalog`, `args`, `bundles`,       : || [M.8] INTERMED  ||
// ||   :     `render`, `seal_cmd`, `dispatch`, `toolchain`) and re-exports the complete dual-mode public API flatly.   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9 `rust_mod_hub` (`0x7F -> 0x0800`, `CLI_SEALED = 1`)   : || [M.8] ENGINE    ||
// ||   :     cascading 1x self-audit, 12B FlightCard & 16B ProofSheet under `DIAG_CLI_HUB_0801..0804` into `lib.rs`.   : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.mod_hub | modules=10 | tags=24 | seal=V2 | no_leak=true            : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-9 7-leaf CLI hub ontology, and ALGO-02 witness locked; yielding Static Hemisphere X.           : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rung-9 7-Leaf CLI Hub & Baton Mask| [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Hub Doc | O.2 Child Mods | O.3 Bitmasks | O.4 Hub PODs | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-9 CLI Mod-Hub Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.mod_hub : Downward-DAG 7-leaf CLI hub (`0x7F -> 0x0800`) uniting `omnicheck`/`omnitool`.| || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Hub Rustdoc          : Closed `/*! ... */` hub doc + `E-CLI-0801..0804` DAR codes.         | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Child Mods  : Mounts `catalog`, `args`, `bundles`, `render`, `seal_cmd`..`chain`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Baton Bitmask Pins   : Rev 5, `0x01..0x40`, `CLI_FULL_MASK = 0x7F` & Rung-9 `0x0800`.      | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Hub Card & Proof     : `CliHubStatus`, 12B `CliHubFlightCard` & 16B `CliHubProofSheet`.    | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module-Hub Rustdoc & Rung-9 CLI Anchor | Z=0 THRESHOLD ]-----------------------------------------------+ || [O.1] HUB_DOC   ||
// || | DOC: WHAT - Declares closed `/*! ... */` hub rustdoc binding Rung-9 CLI rollup to `E-CLI-0801..0804`.           | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `cli/mod.rs` thin, acyclic, and 100% flat-compatible with all `omnicheck::cli::*` callers.    | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closes `/*! ... */` strictly before `// | ||` rails so rustdoc output stays completely clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Hub Rustdoc ([MIN/REQ]) ]---------------------------------------------------------  | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Hub Module Header & DAR Contract ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Rung 9 dual-mode POSIX CLI hub orchestrating 7 focused CLI leaves (`0x7F -> 0x0800`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0801 | Tryte5 243/0xF3 Halt     | NULL:HALT ]`: Rung-9 CLI hub mask or self-audit halt.
 * - `[E-CLI-0802 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Zero active CLI leaves (`0x00`).
 * - `[E-CLI-0803 | Tryte5 245/0xF5 Await    | 0:AWAIT   ]`: Partial Rung-9 leaf rollup (`< 0x7F`).
 * - `[E-CLI-0804 | Tryte5 251/0xFB Parity   | NULL:HALT ]`: CLI hub leaf registry parity drift.
 *
 * # For Everyday Builders & Non-Programmers
 * Gives both `omnicheck` and `omnitool` one unified doorway covering all 23 auditors and tools.
 *
 * # For Systems Programmers & Engine Architects
 * Downward-DAG `rust_mod_hub` aggregating 7 leaf Proof Sheets into Rung-9 baton `0x0800`.
 */                                                                                                                  // | || [O.1] HUB_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward-DAG Child Module Firewall | Z=0 FIREWALL ]----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Mounts all 7 single-responsibility CLI leaf submodules in strict downward DAG order (`0x01..0x40`). | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps CLI capability growth modular (`catalog`..`toolchain`) without monolithic file sprawl.        | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Declares 7 `pub mod` leaves + downward `DIAG_CLI_HUB_*` presets inside `O.2.1`.                     | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Mounted Seven-Leaf CLI Submodule Roster ([MIN/REQ]) ]---------------------------------------------  | || [O.2.1] MOD_LIST||
// || | - - [ Group O.2.1.a: Seven Mounted CLI Leaves & Hub Error Seams ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
/** Rung-9A CLI command descriptor, alias & 23-auditor capability catalog (`0x01`). */                               // | || [O.2] DOC_CAT   ||
pub mod catalog;                                                                                                     // | || [O.2] MOD_CAT   ||
/** Rung-9B zero-dependency POSIX CLI argument, flag & scope parser (`0x02`). */                                     // | || [O.2] DOC_ARG   ||
pub mod args;                                                                                                        // | || [O.2] MOD_ARG   ||
/** Rung-9C deterministic sorted directory-bundle expansion & skip filter (`0x04`). */                               // | || [O.2] DOC_BND   ||
pub mod bundles;                                                                                                     // | || [O.2] MOD_BND   ||
/** Rung-9D text, compact, 7-bit JSON & structured DAR report renderer (`0x08`). */                                  // | || [O.2] DOC_RND   ||
pub mod render;                                                                                                      // | || [O.2] MOD_RND   ||
/** Rung-9E `omnicheck seal` Scripture study, grounding & ALGO-02 V2 seal executor (`0x10`). */                      // | || [O.2] DOC_SL    ||
pub mod seal_cmd;                                                                                                    // | || [O.2] MOD_SL    ||
/** Rung-9F standalone `omnicheck` 23-auditor, 24-fmt, rules & seal router (`0x20`). */                              // | || [O.2] DOC_DSP   ||
pub mod dispatch;                                                                                                    // | || [O.2] MOD_DSP   ||
/** Rung-9G unified Track 7 `omnitool` chain parser, stage roster & runner (`0x40`). */                              // | || [O.2] DOC_TC    ||
pub mod toolchain;                                                                                                   // | || [O.2] MOD_TC    ||
use crate::error::{                                                                                                  // | || [O.2] IMP_ERR0  ||
    DIAG_CLI_HUB_EMPTY, DIAG_CLI_HUB_HALT, DIAG_CLI_HUB_PARTIAL, DIAG_CLI_HUB_REGISTRY,                              // | || [O.2] IMP_ERR1  ||
};                                                                                                                   // | || [O.2] IMP_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Rung-9 Hub Revision & Seven-Leaf Baton Bitmask Pins | Z=0 PINS ]-----------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, 7 leaf bit positions (`0x01..0x40`), `CLI_FULL_MASK = 0x7F` & Rung-9 baton `0x0800`.   | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - O(1) bitmask batons let `lib.rs` and `main.rs` verify all 7 CLI leaves cleanly in a single probe.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions (`0x01 | ... | 0x40 == 0x7F`).                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Rung-9 Hub ABI & Seven-Leaf Cumulative Baton Masks ([MIN/REQ]) ]----------------------------------  | || [O.3.1] MASKS   ||
// || | - - [ Group O.3.1.a: Rev 5, Leaf Bits `0x01..0x40`, Full Mask `0x7F` & Rung-9 `0x0800` ] - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Rung-9 CLI hub ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Pinned strictly to `5` and verified statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Revision drift trips `[E-CLI-0801 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLI_HUB_INTERFACE_REV: u32 = 5;                                                                          // ==| || [PIN] REV=5     ||
/**
 * Crate-level Rung-9 baton bit emitted by `omnicheck::cli` (`0x0800`).
 *
 * # Value & Invariants
 * Occupies bit `11` (`0x0800`) directly above Rung-8 `auditors` (`0x0400`) in `build.rs`.
 *
 * # Diagnostic & DAR Codes
 * Released strictly when all 7 CLI leaves clear (`[E-CLI-0801]` if violated).
 */                                                                                                                  // | || [O.3] DOC_CRB   ||
pub const CLI_CRATE_BATON_RUNG9: u32 = 0x0800;                                                                     // ==| || [PIN] R9=0x0800 ||
/** Earned leaf baton bit for `cli::catalog` (`0x01`). */                                                            // | || [O.3] DOC_B01   ||
pub const CLI_BIT_CATALOG: u32 = catalog::CLI_CATALOG_BATON_BIT;                                                     // | || [PIN] BIT_01    ||
/** Earned leaf baton bit for `cli::args` (`0x02`). */                                                               // | || [O.3] DOC_B02   ||
pub const CLI_BIT_ARGS: u32 = args::CLI_ARGS_BATON_BIT;                                                              // | || [PIN] BIT_02    ||
/** Earned leaf baton bit for `cli::bundles` (`0x04`). */                                                            // | || [O.3] DOC_B03   ||
pub const CLI_BIT_BUNDLES: u32 = bundles::CLI_BUNDLES_BATON_BIT;                                                     // | || [PIN] BIT_04    ||
/** Earned leaf baton bit for `cli::render` (`0x08`). */                                                             // | || [O.3] DOC_B04   ||
pub const CLI_BIT_RENDER: u32 = render::CLI_RENDER_BATON_BIT;                                                        // | || [PIN] BIT_08    ||
/** Earned leaf baton bit for `cli::seal_cmd` (`0x10`). */                                                           // | || [O.3] DOC_B05   ||
pub const CLI_BIT_SEAL_CMD: u32 = seal_cmd::CLI_SEAL_CMD_BATON_BIT;                                                  // | || [PIN] BIT_10    ||
/** Earned leaf baton bit for `cli::dispatch` (`0x20`). */                                                           // | || [O.3] DOC_B06   ||
pub const CLI_BIT_DISPATCH: u32 = dispatch::CLI_DISPATCH_BATON_BIT;                                                  // | || [PIN] BIT_20    ||
/** Earned leaf baton bit for `cli::toolchain` (`0x40`). */                                                          // | || [O.3] DOC_B07   ||
pub const CLI_BIT_TOOLCHAIN: u32 = toolchain::CLI_CHAIN_BATON_BIT;                                                   // | || [PIN] BIT_40    ||
/**
 * Complete cumulative 7-leaf CLI hub baton mask (`0x7F`).
 *
 * # Value & Invariants
 * Equals bitwise OR of all `7` disjoint CLI leaf bits (`0x01..=0x40`).
 *
 * # Diagnostic & DAR Codes
 * Partial mask routes to `[E-CLI-0803 | Tryte5 245/0xF5 Await]`; zero to `[E-CLI-0802]`.
 */                                                                                                                  // | || [O.3] DOC_FULL  ||
pub const CLI_FULL_MASK: u32 = CLI_BIT_CATALOG                                                                       // | || [PIN] FULL_0    ||
    | CLI_BIT_ARGS                                                                                                   // | || [PIN] FULL_1    ||
    | CLI_BIT_BUNDLES                                                                                                // | || [PIN] FULL_2    ||
    | CLI_BIT_RENDER                                                                                                 // | || [PIN] FULL_3    ||
    | CLI_BIT_SEAL_CMD                                                                                               // | || [PIN] FULL_4    ||
    | CLI_BIT_DISPATCH                                                                                               // | || [PIN] FULL_5    ||
    | CLI_BIT_TOOLCHAIN;                                                                                           // ==| || [PIN] MASK=0x7F ||
/**
 * Exact count of mounted child CLI leaf modules (`7`).
 *
 * # Value & Invariants
 * Equals `CLI_FULL_MASK.count_ones() as usize` (`7`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Registry count mismatch trips `[E-CLI-0804 | Tryte5 251/0xFB TrapParityCrc]`.
 */                                                                                                                  // | || [O.3] DOC_CNT   ||
pub const CLI_LEAF_COUNT: usize = 7;                                                                               // ==| || [PIN] CNT=7     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Hub Quad-State Status & 12B/16B C-ABI Rollup PODs | Z=0 ONTOLOGY ]-------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CliHubStatus`, 12-byte `CliHubFlightCard` & 16-byte `CliHubProofSheet` PODs.               | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Exposes exact missing CLI leaf bits to `lib.rs` and `main.rs` with zero heap allocation.            | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - `#[repr(i8)]` status + zero-padding `#[repr(C)]` PODs pinned statically in Block 4 `A.1`.           | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Rung-9 Hub T4 Enum, 12B Flight Card & 16B Proof Sheet ([STD]) ]-----------------------------------  | || [O.4.1] PODS    ||
// || | - - [ Group O.4.1.a: `CliHubStatus`, `CliHubFlightCard` & `CliHubProofSheet` ] - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Quad-state T4 outcome for Rung-9 `cli` hub baton aggregation (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All 7 mounted CLI leaves earned full `CLI_FULL_MASK` (`0x7F`).
 * - `Await (0)`: Partial leaf rollup resting calmly (`0 < active < 0x7F`).
 * - `Rollback (-1)`: Zero active CLI leaves ready (`0x00`).
 * - `Halt (-2)`: Hub mask pin, registry, or `cli_self_audit()` halted fail-closed.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `Rollback` -> `[E-CLI-0802]` | `Await` -> `[E-CLI-0803]` | `Halt` -> `[E-CLI-0801]`/`0804`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CliHubStatus {                                                                                              // | || [O.4] ST_DEF    ||
    /** All 7 CLI leaves cleared and earned full `CLI_FULL_MASK` (`0x7F`). */                                        // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Partial CLI leaf rollout holding calmly at `0:AWAIT`. */                                                     // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Zero active CLI leaves passed readiness checks (`0x00`). */                                                  // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Hub mask, registry, or self-audit invariant tripped fail-closed. */                                          // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Hub Flight Card POD summarizing `omnicheck::cli`.
 *
 * # Fields
 * - `active_mask`: Observed bitmask of ready CLI leaves (`0x00..=0x7F`).
 * - `expected_mask`: Expected full bitmask required for `+1:PROCEED` (`0x7F`).
 * - `macro_cpi`: Macro CPI- hub self-audit clarity (`+1` or `-2`).
 * - `micro_si`: Micro -SI hub rollup verdict (`+1`, `0`, `-1`, `-2`).
 * - `child_count`: Count of mounted CLI leaves (`7`).
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`12` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_cli_hub_rail_label` and `project_cli_hub_missing_mask`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CliHubFlightCard {                                                                                        // | || [O.4] FC_DEF    ||
    /** Observed bitmask of ready CLI leaves (`0x00..=CLI_FULL_MASK`). */                                            // | || [O.4] FC_F1     ||
    pub active_mask: u32,                                                                                            // | || [POD] ACTIVE    ||
    /** Expected full bitmask required for `+1:PROCEED` (`CLI_FULL_MASK == 0x7F`). */                                // | || [O.4] FC_F2     ||
    pub expected_mask: u32,                                                                                          // | || [POD] EXPECT    ||
    /** Macro CPI- self-audit clarity (`+1` or `-2`). */                                                             // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution disposition (`+1`, `0`, `-1`, `-2`). */                                                  // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Count of mounted child CLI leaf modules (`CLI_LEAF_COUNT as u8 == 7`). */                                    // | || [O.4] FC_F5     ||
    pub child_count: u8,                                                                                             // | || [POD] CHILDREN  ||
    /** Explicit zero tail locking 12-byte ABI layout (`0`). */                                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Hub Proof Sheet POD synthesized by `cli/mod.rs` `A.5`.
 *
 * # Fields
 * - `earned_baton`: Earned Rung-9 baton (`CLI_CRATE_BATON_RUNG9 == 0x0800`), or `0` on failure.
 * - `criteria_mask`: 4-bit pass mask across `A.1..A.4` (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `DIAG_CLI_HUB_*` subcode (`801..=804`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: proof lattice.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`16` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `801..=804` matching `[E-CLI-0801..0804]` on any hub fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CliHubProofSheet {                                                                                        // | || [O.4] PS_DEF    ||
    /** Earned Rung-9 baton (`CLI_CRATE_BATON_RUNG9 == 0x0800`), or `0` on failure. */                               // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass). */                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else hub DAR subcode (`801..=804`). */                                                      // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static leaf seals & masks T4 verdict (`+1` or `-2`). */                                            // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 cascading 7-leaf `cli_self_audit()` T4 verdict (`+1` or `-2`). */                                  // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 active vs expected 7-leaf mask verdict (`+1`, `0`, `-1`, `-2`). */                                 // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Organizes all 7 CLI pieces behind one clean doorway for `omnicheck` and `omnitool`.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Mounts `catalog..toolchain` (`0x01..0x40`) and locks `CLI_FULL_MASK = 0x7F`      : || [O.5] INTERMED  ||
// ||   :   ahead of Block 3 flat `pub use` re-exports and O(1) 7-leaf readiness rollups.                               : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9 `rust_opening.mod_hub` (`0x7F -> 0x0800`) binding       : || [O.5] ENGINE    ||
// ||   :   `DIAG_CLI_HUB_0801..0804` and 12B/16B C-ABI PODs directly into `lib.rs` and binary entrypoints.             : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.mod_hub | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true   : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rung-9 Flat CLI Portal & 7-Leaf Rollup    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Chambers: [B.0] Map | B.1 Flat Dual-Mode Re-Exports | B.2 7-Leaf Mask & Gate | B.3 Contract                 || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Body Index & Rung-9 CLI Portal Map (class=rust_body.mod_hub | B.1..B.2 -> B.3 | BODY --> AUDIT) | Z=0 ]+ || [REQ] B.0 INDEX ||
// || | - [B.1] [Square]   [MIN/REQ] Flat Portal      : Complete `pub use` re-exports across all 7 CLI leaves (`0x7F`). | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] 7-Leaf Rollup    : `cli_active_leaf_mask()` (`0x7F`) & `eval_cli_hub_status()`.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Tri-Aud WHY/Gate : Zero-heap Rung-9 CLI hub boundary + `@body_contract`.           | || [B.0] ITEM_3    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Curated Flat Dual-Mode Re-Export Surface | Z=0 PORTAL ]---------------------------------------+ || [B.1] PORTAL    ||
// || | DOC: WHAT - Re-exports all standalone `omnicheck` and unified `omnitool` public APIs flatly at `cli::*`.        | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Preserves 100% caller compatibility while expanding the CLI surface to all 23 auditors & 7 stages.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Explicit named `pub use` statements across `catalog..toolchain` with zero glob re-exports.          | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Curated Flat Re-Exports Across Seven CLI Leaves ([MIN/REQ]) ]-------------------------------------  | || [B.1.1] EXPORTS ||
// || | - - [ Group B.1.1.a: `catalog`, `args`, `bundles`, `render`, `seal_cmd`, `dispatch` & `toolchain` ] - - - - -   | || [GRP] B.1.1.a   ||
pub use self::args::{                                                                                                // | || [B.1] EXP_A0    ||
    BINARY_NAME, BINARY_VERSION, CheckCmd, CheckInvocation, CliError, EXIT_PROCEED, EXIT_ROLLBACK,                   // | || [B.1] EXP_A1    ||
    EXIT_USAGE, FmtCmd, FmtMode, FrameworkBlockKind, GlobalOpts, OutputFormat, SealCmd,                              // | || [B.1] EXP_A2    ||
    TOOLCHAIN_BINARY_NAME, is_option_flag, parse_check_args,                                                         // | || [B.1] EXP_A3    ||
};                                                                                                                   // | || [B.1] EXP_AE    ||
pub use self::bundles::{SKIPPED_BUNDLE_DIRS, is_skipped_bundle_dir};                                                 // | || [B.1] EXP_BND   ||
pub use self::catalog::{                                                                                             // | || [B.1] EXP_C0    ||
    CLI_COMMAND_CATALOG, CLI_REGISTERED_AUDITOR_COUNT, CLI_REGISTERED_COMMAND_COUNT,                                 // | || [B.1] EXP_C1    ||
    CLI_REGISTERED_FMT_PROFILES, CLI_REGISTERED_FMT_TEMPLATES, CliCommandFamily, CliCommandSpec,                     // | || [B.1] EXP_C2    ||
    canonical_command_name, is_registered_command, lookup_command_spec,                                              // | || [B.1] EXP_C3    ||
};                                                                                                                   // | || [B.1] EXP_CE    ||
pub use self::dispatch::{is_known_top_command, run_check_invocation, run_standalone_cli};                            // | || [B.1] EXP_DSP   ||
pub use self::render::{                                                                                              // | || [B.1] EXP_R0    ||
    effective_verdict, format_verdict_summary, format_verdict_summary_with_strict,                                   // | || [B.1] EXP_R1    ||
    issue_to_log_record, verdict_to_exit_code, write_check_help, write_toolchain_help,                               // | || [B.1] EXP_R2    ||
};                                                                                                                   // | || [B.1] EXP_RE    ||
pub use self::seal_cmd::can_mint_local_seals;                                                                        // | || [B.1] EXP_SL    ||
pub use self::toolchain::{                                                                                           // | || [B.1] EXP_T0    ||
    CLI_CHAIN_STAGE_COUNT, TOOLCHAIN_STAGES, ToolchainCmd, ToolchainStageSpec,                                       // | || [B.1] EXP_T1    ||
    lookup_toolchain_stage, parse_toolchain_args, render_toolchain_stages, run_toolchain_cli,                        // | || [B.1] EXP_T2    ||
    run_toolchain_invocation,                                                                                        // | || [B.1] EXP_T3    ||
};                                                                                                                   // | || [B.1] EXP_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Seven-Leaf Readiness Rollup & Pure Quad-State Hub Gate | Z=0 ROLLUP ]-----------------------+ || [B.2] ROLLUP    ||
// || | DOC: WHAT - Probes all 7 CLI leaves (`0x01..0x40`) into `0x00..=0x7F` & classifies `CliHubStatus`.              | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Pinpoints any failing CLI leaf in O(1) before emitting Rung-9 baton `0x0800` into `lib.rs`.         | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `cli_active_leaf_mask()` ORs all 7 readiness checks; `eval_cli_hub_status` runs pure `const fn`.    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `cli_active_leaf_mask` & `eval_cli_hub_status` ([MIN/REQ]) ]--------------------------------------  | || [B.2.1] GATE    ||
// || | - - [ Group B.2.1.a: 7-Leaf Readiness Collector & Pure Quad-State Hub Evaluator ] - - - - - - - - - - - - - -   | || [GRP] B.2.1.a   ||
/**
 * Computes the live 7-leaf readiness bitmask (`0x00..=0x7F`) across `catalog..toolchain`.
 *
 * # Arguments
 * None (probes each of the seven CLI leaf readiness functions once).
 *
 * # Returns
 * `u32` bitmask where `CLI_FULL_MASK` (`0x7F`) certifies all 7 CLI leaves passed self-audit.
 *
 * # Panics & Invariants
 * Pure zero-heap O(1) rollup; never panics or touches disk.
 *
 * # Diagnostic & DAR Codes
 * - `0x00` -> `[E-CLI-0802]` | `0 < mask < 0x7F` -> `[E-CLI-0803]` | `0x7F` -> `Tryte5 246`.
 */                                                                                                                  // | || [B.2] DOC_AM    ||
#[must_use]                                                                                                          // | || [B.2] MU_AM     ||
pub fn cli_active_leaf_mask() -> u32 {                                                                               // | || [B.2] FN_AM     ||
    let mut mask: u32 = 0;                                                                                           // | || [B.2] AM_0      ||
    if catalog::is_catalog_ready() { mask |= CLI_BIT_CATALOG; }                                                      // | || [B.2] AM_01     ||
    if args::is_args_ready() { mask |= CLI_BIT_ARGS; }                                                               // | || [B.2] AM_02     ||
    if bundles::is_bundles_ready() { mask |= CLI_BIT_BUNDLES; }                                                      // | || [B.2] AM_04     ||
    if render::is_render_ready() { mask |= CLI_BIT_RENDER; }                                                         // | || [B.2] AM_08     ||
    if seal_cmd::is_seal_cmd_ready() { mask |= CLI_BIT_SEAL_CMD; }                                                   // | || [B.2] AM_10     ||
    if dispatch::is_dispatch_ready() { mask |= CLI_BIT_DISPATCH; }                                                   // | || [B.2] AM_20     ||
    if toolchain::is_toolchain_ready() { mask |= CLI_BIT_TOOLCHAIN; }                                                // | || [B.2] AM_40     ||
    mask                                                                                                           // ==| || [B.2] AM_RET    ||
}                                                                                                                    // | || [B.2] FN_AME    ||
/**
 * Classifies `(rev, active_mask, expected_mask)` into a quad-state [`CliHubStatus`].
 *
 * # Arguments
 * - `rev`: Interface revision pin (nominal `CLI_HUB_INTERFACE_REV == 5`).
 * - `active_mask`: Observed 7-leaf readiness mask (`0x00..=0x7F`).
 * - `expected_mask`: Required bitmask for `+1:PROCEED` (`CLI_FULL_MASK == 0x7F`).
 *
 * # Returns
 * [`CliHubStatus::Halt`], `Rollback`, `Await`, or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - Bad rev/expected -> `[E-CLI-0801]` | zero active -> `[E-CLI-0802]` | partial -> `0803`.
 */                                                                                                                  // | || [B.2] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.2] MU_EV     ||
pub const fn eval_cli_hub_status(rev: u32, active_mask: u32, expected_mask: u32) -> CliHubStatus {                   // | || [B.2] FN_EV     ||
    let _ = (DIAG_CLI_HUB_HALT, DIAG_CLI_HUB_EMPTY, DIAG_CLI_HUB_PARTIAL, DIAG_CLI_HUB_REGISTRY);                    // | || [B.2] EV_D0     ||
    if rev != CLI_HUB_INTERFACE_REV || expected_mask == 0 || (expected_mask & !CLI_FULL_MASK) != 0 {                 // | || [B.2] EV_H0     ||
        CliHubStatus::Halt                                                                                           // | || [B.2] EV_H      ||
    } else if active_mask == 0 {                                                                                     // | || [B.2] EV_R0     ||
        CliHubStatus::Rollback                                                                                       // | || [B.2] EV_R      ||
    } else if (expected_mask & !active_mask) != 0 {                                                                  // | || [B.2] EV_A0     ||
        CliHubStatus::Await                                                                                          // | || [B.2] EV_A      ||
    } else {                                                                                                         // | || [B.2] EV_P0     ||
        CliHubStatus::Proceed                                                                                      // ==| || [B.2] EV_P      ||
    }                                                                                                                // | || [B.2] EV_END    ||
}                                                                                                                    // | || [B.2] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// ||   + - [ B.3: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.3 WHY  ||
// ||   : For Everyday Builders: Exposes every `omnicheck` and `omnitool` capability from one steady, tidy front door.  : || [B.3] HUMAN     ||
// ||   : For Intermediate Developers: Re-exports all 7 CLI leaves flatly while computing the `0x7F` readiness mask     : || [B.3] INTERMED  ||
// ||   :   cleanly without duplicating parsing, rendering, or dispatch logic inside the hub.                           : || [B.3] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9 `rust_body.mod_hub` (`0x7F -> 0x0800`) enforcing        : || [B.3] ENGINE    ||
// ||   :   strict `no_leak=true` separation ahead of Block 4 `A.1..A.5` 1x Proof Sheet rollup.                         : || [B.3] ENGINE+   ||
// ||   : @body_contract class=rust_body.mod_hub | archetype=split_orchestrator | subsystems=2 | zero_deps=true         : || [B.3] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.3] CONTRACT+ ||
// ||   : @body_contract+ subsections=2 | groups=2                                                                      : || [B.3] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.3] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9 CLI Hub 4x4 DAR  | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-9 CLI Hub 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.mod_hub : Rung-9 7-leaf CLI hub 4x4 bench (`0x7F -> 0x0800`) uniting standalone & chain.   | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers pinning Rev 5, 7 leaf seals, `0x7F`, `0x0800` & PODs.| || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `cli_self_audit` cascading 1x across all 7 CLI leaves & POSIX/fmt probes.    | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `cli_hub_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite preserving all CLI regression & bundle tests. | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `cli_hub_proof_sheet` (16B POD, 1x eval, earned baton `0x0800`).  | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED (`0x7F`) | 0:AWAIT (E-CLI-0803) | -1:ROLLBACK (E-CLI-0802) | NULL:HALT (0801/0804).    | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (7 Compile-Time CLI Hub Calipers) | Z=0 CALIBERS ]--------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 7 compile-time `const _: () = assert!` calipers across 7 leaf seals, `0x7F`, `0x0800` & PODs. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if any CLI leaf seal or bitmask overlaps or drifts out of sync.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` prior to Block 5 `cli_hub_flight_card()` compilation.     | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Seven-Leaf Seals, Disjoint Masks & POD Calipers ([MIN/REQ]) ]------------------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time Calipers ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CLI_HUB_INTERFACE_REV == 5 && CLI_CRATE_BATON_RUNG9 == 0x0800);                              // ==| || [A.1] REV_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] MSK_0     ||
    CLI_FULL_MASK == 0x7F && (CLI_FULL_MASK.count_ones() as usize) == CLI_LEAF_COUNT                                 // | || [A.1] MSK_1     ||
);                                                                                                                 // ==| || [A.1] MASK_PIN  ||
const _: () = assert!(                                                                                               // | || [A.1] SLD_0     ||
    catalog::CLI_CATALOG_SEALED == 1 && args::CLI_ARGS_SEALED == 1                                                   // | || [A.1] SLD_1     ||
        && bundles::CLI_BUNDLES_SEALED == 1 && render::CLI_RENDER_SEALED == 1                                        // | || [A.1] SLD_2     ||
        && seal_cmd::CLI_SEAL_CMD_SEALED == 1 && dispatch::CLI_DISPATCH_SEALED == 1                                  // | || [A.1] SLD_3     ||
        && toolchain::CLI_CHAIN_SEALED == 1                                                                          // | || [A.1] SLD_4     ||
);                                                                                                                 // ==| || [A.1] SLD_PIN   ||
const _: () = assert!(core::mem::size_of::<CliHubFlightCard>() == 12);                                             // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CliHubProofSheet>() == 16);                                             // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(CLI_REGISTERED_COMMAND_COUNT == 34 && CLI_REGISTERED_AUDITOR_COUNT == 25);                   // ==| || [A.1] CNT_PIN   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CliHubStatus::Proceed as i8) == 1 && (CliHubStatus::Await as i8) == 0                                           // | || [A.1] T4_POS    ||
        && (CliHubStatus::Rollback as i8) == -1 && (CliHubStatus::Halt as i8) == -2                                  // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Cascading 7-Leaf CLI Hub Self-Audit) | Z=0 RUNTIME PROBE ]----------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `cli_self_audit` cascading 1x across all 7 CLI leaves plus binary identity & `fmt` parse.      | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Gives `lib.rs` and `main.rs` one authoritative O(1) Rung-9 verification gate.                       | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory probes invoked by Block 4 Triad and `lib.rs::audit_library_invariants()`. | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Seven-Leaf Cascading CLI Hub Self-Audit ([MIN/REQ]) ]---------------------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `cli_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies CLI identity pins, all 7 leaf self-audits, POSIX parser contracts, and exit maps.
 *
 * # Arguments
 * None (cascades cleanly across all 7 mounted CLI leaves in memory).
 *
 * # Returns
 * `Ok(())` when all 7 CLI leaf self-audits and end-to-end `fmt` parse parity pass.
 *
 * # Errors
 * Returns `Err(...)` carrying `[E-CLI-0801]` or the failing leaf's `[E-CLI-0*04]` DAR tag.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Hub drift -> `[E-CLI-0801 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn cli_self_audit() -> Result<(), &'static str> {                                                                // | || [A.2] SELF      ||
    if BINARY_NAME != "omnicheck"                                                                                    // | || [A.2] SA_ID1    ||
        || TOOLCHAIN_BINARY_NAME != "omnitool"                                                                       // | || [A.2] SA_ID2    ||
        || CLI_MODULE_ID != "omnicode.track7.validator.omnicheck.cli"                                                // | || [A.2] SA_ID3    ||
    {                                                                                                                // | || [A.2] SA_ID4    ||
        return Err("[E-CLI-0801] cli self-audit failed: binary or module identity drifted");                         // | || [A.2] SA_IDE    ||
    }                                                                                                                // | || [A.2] SA_IDZ    ||
    catalog::catalog_self_audit()?;                                                                                  // | || [A.2] SA_L1     ||
    args::args_self_audit()?;                                                                                        // | || [A.2] SA_L2     ||
    bundles::bundles_self_audit()?;                                                                                  // | || [A.2] SA_L3     ||
    render::render_self_audit()?;                                                                                    // | || [A.2] SA_L4     ||
    seal_cmd::seal_cmd_self_audit()?;                                                                                // | || [A.2] SA_L5     ||
    dispatch::dispatch_self_audit()?;                                                                                // | || [A.2] SA_L6     ||
    toolchain::toolchain_self_audit()?;                                                                              // | || [A.2] SA_L7     ||
    let fmt_args = vec![                                                                                             // | || [A.2] SA_FM0    ||
        "fmt".to_string(), "--diff".to_string(), "--tolerance=6".to_string(),                                        // | || [A.2] SA_FM1    ||
        "--templates=/tmp/t".to_string(), "sample.rs".to_string(),                                                   // | || [A.2] SA_FM2    ||
    ];                                                                                                               // | || [A.2] SA_FM3    ||
    let Ok(fmt_inv) = parse_check_args(&fmt_args) else {                                                             // | || [A.2] SA_FM4    ||
        return Err("[E-CLI-0801] cli self-audit failed: fmt invocation parse failed");                               // | || [A.2] SA_FM5    ||
    };                                                                                                               // | || [A.2] SA_FM6    ||
    if fmt_inv.cmd                                                                                                   // | || [A.2] SA_FM7    ||
        != CheckCmd::Fmt(FmtCmd {                                                                                    // | || [A.2] SA_FM8    ||
            mode: FmtMode::Diff, tolerance: 6,                                                                       // | || [A.2] SA_FM9    ||
            templates_dir: Some(std::path::PathBuf::from("/tmp/t")),                                                 // | || [A.2] SA_FM10   ||
            paths: vec![std::path::PathBuf::from("sample.rs")],                                                      // | || [A.2] SA_FM11   ||
        })                                                                                                           // | || [A.2] SA_FM12   ||
    {                                                                                                                // | || [A.2] SA_FM13   ||
        return Err("[E-CLI-0801] cli self-audit failed: fmt command state drifted");                                 // | || [A.2] SA_FM14   ||
    }                                                                                                                // | || [A.2] SA_FME    ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `cli_hub_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if any leaf audit breaks before Block 5 emits Rung-9 baton `0x0800`.          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `cli_self_audit`, `cli_active_leaf_mask`, and `eval_cli_hub_status` inside `A.3.1`.        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `cli_hub_triad_gate` & O(1) DAR Localization ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for Rung-9 `omnicheck::cli`, returning [`CliHubStatus`].
 *
 * # Arguments
 * - `expected_mask`: Expected leaf mask required for `+1:PROCEED` (nominal `CLI_FULL_MASK`).
 *
 * # Returns
 * `Halt` (self-audit or mask invalid), `Rollback` (`0x00`), `Await` (partial), or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics; fails closed on self-audit regression.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0801]` halt | `[E-CLI-0802]` empty | `[E-CLI-0803]` partial.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn cli_hub_triad_gate(expected_mask: u32) -> CliHubStatus {                                                      // | || [A.3] TRIAD_FN  ||
    if cli_self_audit().is_err() { return CliHubStatus::Halt; }                                                      // | || [A.3] GATE_WIRE ||
    eval_cli_hub_status(CLI_HUB_INTERFACE_REV, cli_active_leaf_mask(), expected_mask)                              // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_masks@R20 | A.2=cli_self_audit@R10 | A.3=cli_hub_triad_gate@R15 | A.4=unit_suite@R5          | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4-section inline `#[cfg(test)]` suite preserving every CLI regression + 23-auditor test.       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Guards standalone/chain parsing, seal mint/remint, cmake, bundles, make/scope & Rung-9 `0x0800`.    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline Rung-9 CLI Hub Tests ([STD]) ]------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use std::fs;                                                                                                     // | || [A.4] USE_FS    ||
    use std::path::PathBuf;                                                                                          // | || [A.4] USE_PB    ||
    use std::process::ExitCode;                                                                                      // | || [A.4] USE_EC    ||
    use super::seal_cmd::replace_scripture_seal_in_place;                                                            // | || [A.4] USE_RIP   ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    use crate::T4Verdict;                                                                                            // | || [A.4] USE_T4    ||
    use crate::core::ScopeMode;                                                                                      // | || [A.4] USE_SCP   ||
    fn vec_args(items: &[&str]) -> Vec<String> { items.iter().map(|s| (*s).to_string()).collect() }                  // | || [A.4] HLP_VA    ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_cli_sec1_always_pass_standalone_and_toolchain_routing() {                                                // | || [A.4] SEC1_PASS ||
        let inv = parse_check_args(&vec_args(&["-vs", "rules", "--format=json"])).unwrap();                          // | || [A.4] T1_1      ||
        assert!(inv.opts.verbose && inv.opts.strict);                                                                // | || [A.4] T1_2      ||
        assert_eq!(inv.opts.format, OutputFormat::Json);                                                             // | || [A.4] T1_3      ||
        assert_eq!(inv.cmd, CheckCmd::Rules { dir: None });                                                          // | || [A.4] T1_4      ||
        match parse_toolchain_args(&vec_args(&["-v", "--omnicheck", "status"])).unwrap() {                           // | || [A.4] T1_5      ||
            ToolchainCmd::Check(inner) => {                                                                          // | || [A.4] T1_5A     ||
                assert!(inner.opts.verbose);                                                                         // | || [A.4] T1_5B     ||
                assert_eq!(inner.cmd, CheckCmd::Status);                                                             // | || [A.4] T1_5C     ||
            }                                                                                                        // | || [A.4] T1_5D     ||
            other => panic!("unexpected toolchain cmd: {other:?}"),                                                  // | || [A.4] T1_5E     ||
        }                                                                                                            // | || [A.4] T1_5Z     ||
        let fmt_toks = vec_args(&["fmt", "--write", "--tolerance", "10", "a.h"]);                                    // | || [A.4] T1_6_0    ||
        match parse_toolchain_args(&fmt_toks).unwrap() {                                                             // | || [A.4] T1_6      ||
            ToolchainCmd::Check(inner) => assert_eq!(                                                                // | || [A.4] T1_6A     ||
                inner.cmd,                                                                                           // | || [A.4] T1_6B     ||
                CheckCmd::Fmt(FmtCmd {                                                                               // | || [A.4] T1_6C     ||
                    mode: FmtMode::Write, tolerance: 10, templates_dir: None,                                        // | || [A.4] T1_6D     ||
                    paths: vec![PathBuf::from("a.h")],                                                               // | || [A.4] T1_6E     ||
                }),                                                                                                  // | || [A.4] T1_6F     ||
            ),                                                                                                       // | || [A.4] T1_6G     ||
            other => panic!("unexpected fmt toolchain cmd: {other:?}"),                                              // | || [A.4] T1_6H     ||
        }                                                                                                            // | || [A.4] T1_6Z     ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T1_7      ||
        let mut err = Vec::new();                                                                                    // | || [A.4] T1_8      ||
        assert_eq!(run_standalone_cli(&vec_args(&["-V"]), &mut out, &mut err), ExitCode::from(0));                   // | || [A.4] T1_9      ||
        assert!(String::from_utf8_lossy(&out).contains("omnicheck") && err.is_empty());                              // | || [A.4] T1_10     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_cli_sec2_never_fail_rejects_unknown_flags_and_bad_arity() {                                              // | || [A.4] SEC2_FAIL ||
        assert!(parse_check_args(&[]).is_err());                                                                     // | || [A.4] T2_1      ||
        assert!(parse_check_args(&vec_args(&["doc", "--unknown-flag"])).is_err());                                   // | || [A.4] T2_2      ||
        assert!(parse_check_args(&vec_args(&["status", "extra.rs"])).is_err());                                      // | || [A.4] T2_3      ||
        assert!(parse_check_args(&vec_args(&["doc"])).is_err());                                                     // | || [A.4] T2_4      ||
        assert!(parse_toolchain_args(&vec_args(&["-x"])).is_err());                                                  // | || [A.4] T2_5      ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T2_6      ||
        let mut err = Vec::new();                                                                                    // | || [A.4] T2_7      ||
        assert_eq!(                                                                                                  // | || [A.4] T2_8A     ||
            run_standalone_cli(&vec_args(&["doc", "--bogus"]), &mut out, &mut err),                                  // | || [A.4] T2_8B     ||
            ExitCode::from(EXIT_USAGE),                                                                              // | || [A.4] T2_8C     ||
        );                                                                                                           // | || [A.4] T2_8E     ||
        assert!(!err.is_empty());                                                                                    // | || [A.4] T2_9      ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3A_ATTR  ||
    fn test_cli_sec3_invariants_double_dash_and_per_command_help() {                                                 // | || [A.4] SEC3A     ||
        let escaped = parse_check_args(&vec_args(&["doc", "--", "-literal-name.adoc"])).unwrap();                    // | || [A.4] T3A_1     ||
        assert_eq!(escaped.cmd, CheckCmd::Doc { paths: vec![PathBuf::from("-literal-name.adoc")] });                 // | || [A.4] T3A_2     ||
        let topic_help = parse_check_args(&vec_args(&["doc", "-h"])).unwrap();                                       // | || [A.4] T3A_3     ||
        assert_eq!(topic_help.cmd, CheckCmd::Help { topic: Some("doc".to_string()) });                               // | || [A.4] T3A_4     ||
        let md_p = parse_check_args(&vec_args(&["md", "a.md"])).unwrap();                                            // | || [A.4] T3A_5     ||
        assert_eq!(md_p.cmd, CheckCmd::Md { paths: vec![PathBuf::from("a.md")] });                                   // | || [A.4] T3A_6     ||
        let sh_p = parse_check_args(&vec_args(&["sh", "run.sh"])).unwrap();                                          // | || [A.4] T3A_7     ||
        assert_eq!(sh_p.cmd, CheckCmd::Shell { paths: vec![PathBuf::from("run.sh")] });                              // | || [A.4] T3A_8     ||
        let fw_p = parse_check_args(&vec_args(&["fw", "a.rs"])).unwrap();                                            // | || [A.4] T3A_9     ||
        assert_eq!(fw_p.cmd, CheckCmd::Framework { paths: vec![PathBuf::from("a.rs")] });                            // | || [A.4] T3A_10    ||
        assert_eq!(verdict_to_exit_code(T4Verdict::Proceed, false, 1), ExitCode::from(0));                           // | || [A.4] T3A_11    ||
        assert_eq!(verdict_to_exit_code(T4Verdict::Proceed, true, 1), ExitCode::from(1));                            // | || [A.4] T3A_12    ||
        assert_eq!(verdict_to_exit_code(T4Verdict::Rollback, false, 0), ExitCode::from(1));                          // | || [A.4] T3A_13    ||
    }                                                                                                                // | || [A.4] T3A_END   ||
    #[test]                                                                                                          // | || [A.4] T3B_ATTR  ||
    fn test_cli_sec3_seal_mint_remint_cmake_bundle_and_scope() {                                                     // | || [A.4] SEC3B     ||
        let parsed = parse_check_args(&vec_args(&["make", "--block", "Makefile"])).unwrap();                         // | || [A.4] T3B_1     ||
        assert_eq!(parsed.opts.scope, ScopeMode::Block);                                                             // | || [A.4] T3B_2     ||
        let old_seal = concat!(                                                                                      // | || [A.4] T3B_S0    ||
            "OMNI-SEAL-V2:O:000000000000000000000000:",                                                              // | || [A.4] T3B_S1    ||
            "000000000000000000000000000000000000000000000000",                                                      // | || [A.4] T3B_S2    ||
        );                                                                                                           // | || [A.4] T3B_S3    ||
        let new_seal = concat!(                                                                                      // | || [A.4] T3B_N0    ||
            "OMNI-SEAL-V2:O:111111111111111111111111:",                                                              // | || [A.4] T3B_N1    ||
            "222222222222222222222222222222222222222222222222",                                                      // | || [A.4] T3B_N2    ||
        );                                                                                                           // | || [A.4] T3B_N3    ||
        let line = format!("# ||   : @scripture_seal {old_seal}       : || [Z:-1] CIPHER   ||");                     // | || [A.4] T3B_LN    ||
        assert_eq!(line.len(), 143);                                                                                 // | || [A.4] T3B_L143  ||
        let updated = replace_scripture_seal_in_place(&format!("{line}\n"), new_seal).unwrap();                      // | || [A.4] T3B_UP    ||
        assert_eq!(updated.lines().next().unwrap().len(), 143);                                                      // | || [A.4] T3B_U143  ||
        let stamp = std::time::SystemTime::now()                                                                     // | || [A.4] T3B_T0    ||
            .duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());                                      // | || [A.4] T3B_T1    ||
        let tmp = std::env::temp_dir().join(format!("omni_cli_hub_bundle_{stamp}"));                                 // | || [A.4] T3B_TMP   ||
        let _ = fs::remove_dir_all(&tmp);                                                                            // | || [A.4] T3B_RM    ||
        fs::create_dir_all(&tmp).unwrap();                                                                           // | || [A.4] T3B_MK    ||
        let ok_src = "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";                            // | || [A.4] T3B_WR0   ||
        fs::write(tmp.join("ok.rs"), ok_src).unwrap();                                                               // | || [A.4] T3B_WR1   ||
        fs::write(tmp.join("notes.txt"), "plain\n").unwrap();                                                        // | || [A.4] T3B_WR2   ||
        let mut out = Vec::new();                                                                                    // | || [A.4] T3B_OUT   ||
        let mut err = Vec::new();                                                                                    // | || [A.4] T3B_ERR   ||
        let t_arg = tmp.display().to_string();                                                                       // | || [A.4] T3B_TA    ||
        let c = run_standalone_cli(&vec_args(&["rust", &t_arg]), &mut out, &mut err);                                // | || [A.4] T3B_RUN   ||
        assert_eq!(c, ExitCode::from(EXIT_PROCEED));                                                                 // | || [A.4] T3B_EX    ||
        assert!(String::from_utf8_lossy(&out).contains("can audit 1 file(s): ok.rs"));                               // | || [A.4] T3B_CHK   ||
        let _ = fs::remove_dir_all(&tmp);                                                                            // | || [A.4] T3B_CLN   ||
    }                                                                                                                // | || [A.4] T3B_END   ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_cli_sec4_emergence_self_audit_and_rung9_baton() {                                                        // | || [A.4] SEC4_EMER ||
        let ps = cli_hub_proof_sheet(CLI_FULL_MASK);                                                                 // | || [A.4] T4_PS     ||
        let card = cli_hub_flight_card();                                                                            // | || [A.4] T4_CARD   ||
        assert!(cli_hub_static_proof());                                                                             // | || [A.4] T4_SP     ||
        assert!(cli_self_audit().is_ok());                                                                           // | || [A.4] T4_SA     ||
        assert!(is_cli_ready() && cli_status() == "READY");                                                          // | || [A.4] T4_RDY    ||
        assert_eq!(cli_active_leaf_mask(), CLI_FULL_MASK);                                                           // | || [A.4] T4_MSK    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_PM     ||
        assert_eq!(ps.earned_baton, CLI_CRATE_BATON_RUNG9);                                                          // | || [A.4] T4_BTN    ||
        assert_eq!(project_cli_hub_rail_label(&card), "CLEAR:PROCEED");                                              // | || [A.4] T4_RL     ||
        assert_eq!(project_cli_hub_missing_mask(&card), 0);                                                          // | || [A.4] T4_MM     ||
        assert!(can_commit_cli_hub(&card));                                                                          // | || [A.4] T4_CMT    ||
        assert_eq!(commit_cli_hub_baton(&card), Ok(CLI_CRATE_BATON_RUNG9));                                          // | || [A.4] T4_OK     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Rung-9 Hub Proof Sheet Synthesizer (1x Eval) | Z=0 PROOF SYNTHESIS ]------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CliHubProofSheet` rolling all 7 CLI leaves (`0x7F`) into Rung-9 baton `0x0800`.    | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `cli_self_audit()` re-runs in Block 5 and feeds `lib.rs` `0x1000` in O(1).     | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `cli_hub_static_proof` certifies A.1 at compile time; `cli_hub_proof_sheet` drives `C.1` in `1x`.   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Rung-9 Proof Sheet Synthesizer ([STD]) ]--------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `cli_hub_static_proof` & `cli_hub_proof_sheet` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-9 hub masks, 7 leaf seals, `0x0800` & POD sizes.
 *
 * # Arguments
 * None (zero-argument compile-time axiom predicate).
 *
 * # Returns
 * `true` when Rev 5, `CLI_FULL_MASK == 0x7F`, `CLI_CRATE_BATON_RUNG9 == 0x0800`, all 7 leaf
 * seals equal `1`, and 12B/16B POD sizes hold.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Returning `false` triggers `[E-CLI-0801 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn cli_hub_static_proof() -> bool {                                                                        // | || [A.5] FN_SP     ||
    CLI_HUB_INTERFACE_REV == 5                                                                                       // | || [A.5] SP_1      ||
        && CLI_CRATE_BATON_RUNG9 == 0x0800                                                                           // | || [A.5] SP_2      ||
        && CLI_FULL_MASK == 0x7F                                                                                     // | || [A.5] SP_3      ||
        && CLI_LEAF_COUNT == 7                                                                                       // | || [A.5] SP_4      ||
        && core::mem::size_of::<CliHubFlightCard>() == 12                                                            // | || [A.5] SP_5      ||
        && core::mem::size_of::<CliHubProofSheet>() == 16                                                          // ==| || [A.5] SP_6      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates all 7 CLI leaves once (`1x`) and synthesizes a 16-byte [`CliHubProofSheet`].
 *
 * # Arguments
 * - `expected_mask`: Expected 7-leaf bitmask required for `+1:PROCEED` (nominal `CLI_FULL_MASK`).
 *
 * # Returns
 * Fixed 16-byte [`CliHubProofSheet`] releasing `earned_baton = CLI_CRATE_BATON_RUNG9` (`0x0800`)
 * strictly when `validity > 0` and `t4_verdict == +1`.
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` evaluation (`reserved == 0`).
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `0` | halt -> `801` | empty -> `802` | partial -> `803`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn cli_hub_proof_sheet(expected_mask: u32) -> CliHubProofSheet {                                                 // | || [A.5] FN_PS     ||
    let sec1: i8 = if cli_hub_static_proof() { 1 } else { -2 };                                                      // | || [A.5] PS_S1     ||
    let sec2: i8 = if cli_self_audit().is_ok() { 1 } else { -2 };                                                    // | || [A.5] PS_S2     ||
    let active = cli_active_leaf_mask();                                                                             // | || [A.5] PS_ACT    ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_cli_hub_status(CLI_HUB_INTERFACE_REV, active, expected_mask) as i8                                      // | || [A.5] PS_S3B    ||
    } else { CliHubStatus::Halt as i8 };                                                                             // | || [A.5] PS_S3E    ||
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
    let escalation_code: u16 = if validity > 0 && t4 == 1 { 0 }                                                      // | || [A.5] PS_E0     ||
        else if sec1 <= 0 || sec2 <= 0 || sec3 <= (CliHubStatus::Halt as i8) { 801 }                                 // | || [A.5] PS_E1     ||
        else if active == 0 { 802 }                                                                                  // | || [A.5] PS_E2     ||
        else { 803 };                                                                                                // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 == 1 { CLI_CRATE_BATON_RUNG9 } else { 0 };                       // ==| || [A.5] PS_BTN    ||
    CliHubProofSheet {                                                                                               // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code,                                                          // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L3     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms all 7 CLI pieces work together before either binary touches your project.     : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 compile-time calipers, 7-leaf cascading `cli_self_audit`, Signal Triad,  : || [A.6] INTERMED  ||
// ||   :   DAR_MAP, 4-section regression tests, and a 16B `CliHubProofSheet` rolling `0x7F -> 0x0800`.                 : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9 `rust_audit.mod_hub` bench certifying all 7 CLI leaves  : || [A.6] ENGINE    ||
// ||   :   under `DIAG_CLI_HUB_0801..0804` ahead of Block 5 `C.1` Flight Card & `C.4` Commit Law (`0x0800`).           : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.mod_hub | archetype=rust_mod_hub_qa | domain=cli | subsystems=2              : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=7 | self_audit=true             : || [A.6] CONTRACT+ ||
// ||   : @audit_contract+ unit_tests=5 | four_sections=true | live_assertions=true | proof_sheet=true | dar_table=true : || [A.6] CONTR_3   ||
// ||   : @audit_contract+ dar_cell=true | signal_triad=true | t4_tripwires=true | bounds_checked=true                  : || [A.6] CONTR_4   ||
// ||   : @audit_contract+ non_destructive=true | no_leak=true | audience=tri | schema_tier=standard                    : || [A.6] CONTR_5   ||
// ||   : @audit_contract+ subsections=5 | groups=5                                                                     : || [A.6] CONTR_6   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.mod_hub | role=mod_orchestrator | AUDIT --> CLOSING) | Z=0 PORT ]----+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Hub Flight Card : Sandwich `cli_hub_flight_card`, `is_cli_ready` & `cli_status`.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors  : Double-Rail, missing-mask & Tryte5 projectors + 4 safe-stop exits.| || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Hub Seal        : `CLI_MODULE_ID`, `CLI_SEALED = 1` & Block 4 A.5 proof ref.        | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate     : `can_commit_cli_hub`, `commit_cli_hub_baton` (`0x0800`) & law.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rd  : Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.       | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Hub Flight Card & Readiness Probes | Z=0 EXEC ]--------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `cli_hub_proof_sheet` once (`1x`), builds 12B `CliHubFlightCard` & readiness API.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Lets `lib.rs`, `main.rs`, and `bin/omnitool.rs` verify all 7 CLI leaves in one O(1) probe.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `cli_hub_flight_card`, `is_cli_ready`, and `cli_status` delegate cleanly to `cli_hub_proof_sheet`.  | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Hub Rollup Flight Card & Readiness Handshake ([MIN/REQ]) ]----------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Rollup & Non-Panicking Status Port ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`CliHubFlightCard`] from Block 4 `A.5` [`cli_hub_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None (evaluates [`cli_hub_proof_sheet`] against `CLI_FULL_MASK` (`0x7F`) once).
 *
 * # Returns
 * Fixed 12-byte [`CliHubFlightCard`] packing `active_mask`, `expected_mask = 0x7F`, `macro_cpi`,
 * `micro_si`, `child_count = 7`, and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; invokes [`cli_hub_proof_sheet`] strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Full `0x7F` -> `Tryte5 246` | partial -> `[E-CLI-0803]` | empty -> `0802` | halt -> `0801`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn cli_hub_flight_card() -> CliHubFlightCard {                                                                   // | || [C.1] FN_FC     ||
    let ps = cli_hub_proof_sheet(CLI_FULL_MASK);                                                                     // | || [C.1] FC_PS     ||
    let active = if ps.earned_baton == CLI_CRATE_BATON_RUNG9 && ps.t4_verdict == 1 {                                 // | || [C.1] FC_ACTA   ||
        CLI_FULL_MASK                                                                                                // | || [C.1] FC_ACTB   ||
    } else {                                                                                                         // | || [C.1] FC_ACTC   ||
        cli_active_leaf_mask()                                                                                       // | || [C.1] FC_ACTD   ||
    };                                                                                                               // | || [C.1] FC_ACTE   ||
    CliHubFlightCard {                                                                                               // | || [C.1] FC_LIT    ||
        active_mask: active,                                                                                         // | || [C.1] FC_AM     ||
        expected_mask: CLI_FULL_MASK,                                                                                // | || [C.1] FC_EM     ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        child_count: CLI_LEAF_COUNT as u8,                                                                           // | || [C.1] FC_CNT    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when all 7 CLI leaves clear and earn Rung-9 baton `0x0800` (`1x`).
 *
 * # Arguments
 * None (inspects `cli_hub_proof_sheet(CLI_FULL_MASK).earned_baton`).
 *
 * # Returns
 * `true` strictly when `earned_baton == CLI_CRATE_BATON_RUNG9` (`0x0800`), else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/0xF6 Proceed` | `false` -> `[E-CLI-0801..0804]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_cli_ready() -> bool {                                                                                      // | || [C.1] FN_RDY    ||
    cli_hub_proof_sheet(CLI_FULL_MASK).earned_baton == CLI_CRATE_BATON_RUNG9                                         // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-9 CLI hub health checks.
 *
 * # Arguments
 * None (inspects [`is_cli_ready`]).
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `Tryte5 246` | `"UNAVAILABLE"` -> `[E-CLI-0801..0804]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn cli_status() -> &'static str {                                                                                // | || [C.1] FN_STS    ||
    if is_cli_ready() { "READY" } else { "UNAVAILABLE" }                                                             // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CliHubFlightCard` onto 4 safe-stop exits, missing-leaf bitmask & Tryte5 sentinel octets.  | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping pinpoints any missing CLI leaf bit (`0x01..0x40`) instead of masking partial closure. | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors `project_cli_hub_{rail_label,missing_mask,tryte5}` inside `C.2.1`.       | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 7 CLI leaves sealed; active_mask == 0x7F & Rung-9 baton 0x0800 earned )         | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Partial leaf availability resting calmly; missing bits exposed in missing_mask )    | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Zero active leaves (`0x00`) -> Closing <-- Audit localization )                     | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Overlapping leaf bits or failed `cli_self_audit()` locks Rung-9 hub closed )        | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CliHubFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliHubFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `0801` | `"THROW:ROLLBACK"` -> `0802` | `"CLEAR:AWAIT"` -> `0803`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_cli_hub_rail_label(card: &CliHubFlightCard) -> &'static str {                                   // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliHubStatus::Halt as i8) {                                          // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CliHubStatus::Rollback as i8) {                                                      // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CliHubStatus::Await as i8) {                                                         // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Returns the exact bitmask of expected CLI leaves (`0x01..0x40`) missing from `card.active_mask`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliHubFlightCard`].
 *
 * # Returns
 * Bitmask `card.expected_mask & !card.active_mask` (`0` when all 7 CLI leaves are active).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); pure bitwise mask operation.
 *
 * # Diagnostic & DAR Codes
 * - `0` -> `Tryte5 246` | non-zero -> pinpoints missing leaf bit under `[E-CLI-0802..0803]`.
 */                                                                                                                  // | || [C.2] DOC_PMM   ||
#[must_use]                                                                                                          // | || [C.2] MU_PMM    ||
pub const fn project_cli_hub_missing_mask(card: &CliHubFlightCard) -> u32 {                                          // | || [C.2] FN_PMM    ||
    card.expected_mask & !card.active_mask                                                                         // ==| || [C.2] PMM_RET   ||
}                                                                                                                    // | || [C.2] FN_PMME   ||
/**
 * Projects a [`CliHubFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=246`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliHubFlightCard`].
 *
 * # Returns
 * Raw Tryte5 sentinel byte: `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); mirrors `project_cli_hub_rail_label` precedence.
 *
 * # Diagnostic & DAR Codes
 * - `246` Proceed | `245` `[E-CLI-0803]` | `244` `[E-CLI-0802]` | `243` `[E-CLI-0801]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_cli_hub_tryte5(card: &CliHubFlightCard) -> u8 {                                                 // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliHubStatus::Halt as i8) {                                          // | || [C.2] PT5_H     ||
        243                                                                                                          // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (CliHubStatus::Rollback as i8) {                                                      // | || [C.2] PT5_R     ||
        244                                                                                                          // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (CliHubStatus::Await as i8) {                                                         // | || [C.2] PT5_A     ||
        245                                                                                                          // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        246                                                                                                        // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Hub Identity Seal & Earned Joint Baton | Z=0 RECORD ]-------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLI_MODULE_ID` matching Block 1 `@id` and `CLI_SEALED = 1` earned joint baton constant.  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Lets `lib.rs` (`0x1000`) and binary crates verify Rung-9 closure in O(1) at compile time.           | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Hub Identity Constant & Joint Baton ([MIN/REQ]) ]-------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Hub ID & Joint Baton ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated hub identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII module-hub identifier verified by [`can_commit_cli_hub`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLI-0801 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CLI_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli";                                           // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Rung-9 7-leaf CLI hub closure cleanly (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` for O(1) compile-time checks by `lib.rs`, `main.rs`, and `bin/omnitool`.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-0801 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLI_SEALED: u32 = 1;                                                                                     // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Hub Commit Gate & @closing_contract | Z=0 COMMIT ]-------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_cli_hub` & `commit_cli_hub_baton`) + contract.  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases crate Rung-9 baton `0x0800` ONLY when all 7 CLI leaves earn full `CLI_FULL_MASK` (`0x7F`). | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_cli_hub` checks POD pins in `const fn`; `commit_cli_hub_baton` returns `0x0800`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Rung-9 Baton Releaser ([STD]) ]-------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On Predicate & Atomic Baton Gate ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release Rung-9 baton `0x0800`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliHubFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLI_SEALED == 1`, `expected_mask == CLI_FULL_MASK`,
 * `project_cli_hub_missing_mask(card) == 0`, `macro_cpi > 0`, `micro_si == Proceed`, and
 * `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); refuses partial, rollback, or halted hub cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> Rung-9 baton `0x0800` eligible | `false` -> `[E-CLI-0801..0803]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_cli_hub(card: &CliHubFlightCard) -> bool {                                                   // | || [C.4] FN_CAN    ||
    CLI_SEALED == 1                                                                                                  // | || [C.4] CAN_SLD   ||
        && !CLI_MODULE_ID.is_empty()                                                                                 // | || [C.4] CAN_ID    ||
        && card.expected_mask == CLI_FULL_MASK                                                                       // | || [C.4] CAN_EXP   ||
        && project_cli_hub_missing_mask(card) == 0                                                                   // | || [C.4] CAN_MISS  ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si == (CliHubStatus::Proceed as i8)                                                            // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_cli_hub`] before releasing crate Rung-9 baton `0x0800`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliHubFlightCard`].
 *
 * # Returns
 * `Ok(CLI_CRATE_BATON_RUNG9)` (`0x0800`) when [`can_commit_cli_hub`] holds.
 *
 * # Errors
 * Returns `Err(CliHubStatus::Halt)` (`[E-CLI-0801]`), `Err(CliHubStatus::Await)` (`0803`), or
 * `Err(CliHubStatus::Rollback)` (`0802`).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject baton gate.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x0800)` -> `Tryte5 246` | `Err(Await)` -> `E-CLI-0803` | `Err(Rollback)` -> `E-CLI-0802`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_cli_hub_baton(card: &CliHubFlightCard) -> Result<u32, CliHubStatus> {                            // | || [C.4] FN_CMT    ||
    if !can_commit_cli_hub(card) {                                                                                   // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (CliHubStatus::Halt as i8) {                                      // | || [C.4] CMT_H     ||
            return Err(CliHubStatus::Halt);                                                                          // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        if card.micro_si == (CliHubStatus::Await as i8) {                                                            // | || [C.4] CMT_A     ||
            return Err(CliHubStatus::Await);                                                                         // | || [C.4] CMT_AE    ||
        }                                                                                                            // | || [C.4] CMT_AEND  ||
        return Err(CliHubStatus::Rollback);                                                                          // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CLI_CRATE_BATON_RUNG9)                                                                                      // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Confirms every `omnicheck` and `omnitool` command is wired cleanly behind one door.    : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `cli_hub_flight_card()`, `is_cli_ready()`, `CLI_MODULE_ID` &           : || [C.5] INTERMED  ||
// ||   :   `CLI_SEALED = 1` across 7 single-responsibility CLI leaves (`catalog..toolchain` -> `0x7F`).                : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9 `rust_closing.mod_hub` port releasing crate baton       : || [C.5] ENGINE    ||
// ||   :   `0x0800` into `lib.rs` (`0x1000`) & binaries (`0x2000`) with zero circular imports or test leakage.         : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 7 CLI leaves pass; active_mask == 0x7F & 12B card commits `0x0800`.    : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Partial leaf rollout rests calmly; missing bits exposed cleanly via mask.  : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk isolates zero-leaf outage cleanly back to failing leaf.       : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken disjoint mask or failed self-audit locks Rung-9 CLI hub closed.     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key John 7:40 (open:WEB) [C108.132[00++-]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "Many of the multitude therefore, when they heard these words, said, "This is truly the                     : || [C.5] 3RD_TXT   ||
// ||   :   prophet.""                                                                                                  : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
