// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung-9 CLI Command & 23-Auditor Catalog  | [Z:+1] META   || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/cli/catalog.rs                                                           | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.cli.catalog                                                  | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 9A - CLI Command Descriptor, Alias & 23-Auditor Capability Catalog (`0x01`)         | || [M.2] LAYER     ||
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
// || | @system        OmniCode Clean-Room Track 7 Validator (`omnicheck::cli`)                                         | || [M.4] SYSTEM    ||
// || | @role          Centralize CLI Command Specs, Verb Aliases, Topic Help & 23-Auditor + 24-Fmt Catalog (`0x01`)    | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-9A CLI Catalog Leaf)                         | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(C) over C=32 top-level CLI commands & 23 registered auditor capsules (`0x01`)                  | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=23 Auditors | IDEAL=32 Commands | MAX=24 Fmt Profiles                       | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:rust_metadata.lib schema_tier:standard                                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: cli/mod.rs | below: auditors (23), fmt (24), error (`E/I-CLI-0501..0504`)                | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Single SSOT mapping every verb, alias (`adoc`/`sh`/`make`/`omni-tape`), & help topic cleanly. | || [M.6] INVAR 2   ||
// || |                3. Exposes all 23 `ACTIVE_AUDITORS` & 24 `fmt` profiles via text, compact, and JSON renderers.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 119:66                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "Teach me good judgment and knowledge: for I have believed thy commandments."                               : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Proverbs 4:5                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "Get wisdom. Get understanding. Don't forget, neither swerve from the words of my mouth."                   : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C65.169[+--+0]] (Psalms 119:66) | [C67.214[+0++0]] (Proverbs 4:5) dual-witness coordinates    : || [Z:-1] ANCHOR   ||
// ||   : @principle     A complete command catalog names every active auditor and profile clearly without omission     : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:015cc7882ed53271d2ff1bcf:984936e369e832ebf57d9411dfe36eaaefbee8edbc41afc5      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Lists every `omnicheck` command and short alias (`sh`, `adoc`, `make`) in one plain  : || [M.8] HUMAN     ||
// ||   :     directory so help guides and live auditor listings always tell the exact same truth.                      : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Decouples command metadata, alias canonicalization, and `omnicheck auditors`   : || [M.8] INTERMED  ||
// ||   :     output cleanly from POSIX flag parsing (`args.rs`) and report formatting (`render.rs`).                   : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9A catalog leaf (`0x01`, `DIAG_CLI_CATALOG_0501..0504`) : || [M.8] ENGINE    ||
// ||   :     verifying 1:1 coverage across all `23` `ACTIVE_AUDITORS` and `24` `fmt` profiles in O(1) self-audit.      : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-9A command catalog ontology, and ALGO-02 witness locked; yielding Static Hemisphere X.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rung-9A CLI Catalog & 23-Aud Spec| [Z:+1] OPEN     || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Specs & PODs | O.5 Model | O.6 Gate      || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-9A Catalog Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Std-only zero-dep CLI command, alias & 23-auditor capability catalog (`0x01`).    | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` catalog doc + `E/I-CLI-0501..0504` DAR codes.   | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall      : Downward imports from `auditors`, `fmt` & `error` (`0` sideways).   | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable ABI Pins   : Rev 5, baton `0x01`, `32` cmds, `23` auditors & `24`/`108` fmt.     | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Catalog Specs & PODs : `CliCommandFamily`, `CliCommandSpec`, `32`-entry table & PODs.      | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-9A Catalog Anchor | Z=0 THRESHOLD ]----------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Declares closed `/*! ... */` module rustdoc binding Rung-9A catalog to `E/I-CLI-0501..0504`.        | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Gives `args`, `render`, and `dispatch` one authoritative verb/alias/auditor catalog SSOT.           | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closes `/*! ... */` strictly before `// | ||` rails so rustdoc output stays unpolluted.             | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Catalog Rustdoc ([MIN/REQ]) ]-----------------------------------------------------  | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & DAR Contract ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 9A CLI command descriptor, verb alias, and 23-auditor capability catalog (`0x01`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0501 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unknown CLI subcommand or topic.
 * - `[E-CLI-0502 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Catalog count or arity drift.
 * - `[I-CLI-0503 | Tryte5 245/0xF5 Await    | 0:AWAIT   ]`: Help topic fallback lookup.
 * - `[E-CLI-0504 | Tryte5 243/0xF3 Halt     | NULL:HALT ]`: `cli::catalog` self-audit tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Keeps every `omnicheck` command, shortcut alias, and help line in one readable registry.
 *
 * # For Systems Programmers & Engine Architects
 * Verifies 1:1 parity across `32` CLI commands, `23` `ACTIVE_AUDITORS`, and `24` `fmt` profiles.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Downward Zero-Dep Import Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly downward crate seams (`auditors`, `fmt`, `error`) and `std::io::Write`.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero sideways CLI imports keep `catalog.rs` the acyclic floor leaf (`0x01`) of Rung 9.              | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports auditor counts, formatter counts, and `DIAG_CLI_CATALOG_*` presets inside `O.2.1`.          | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Downward Crate & Std Imports ([MIN/REQ]) ]--------------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Auditor, Formatter & Error Seams ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::io::Write;                                                                                                  // | || [O.2] IMP_IO    ||
use crate::auditors::{ACTIVE_AUDITORS, AUDITORS_CAPSULE_COUNT};                                                      // | || [O.2] IMP_AUD   ||
use crate::error::{                                                                                                  // | || [O.2] IMP_ERR0  ||
    DIAG_CLI_CATALOG_ARITY_MISMATCH, DIAG_CLI_CATALOG_HELP_TOPIC, DIAG_CLI_CATALOG_SELF_AUDIT_HALT,                  // | || [O.2] IMP_ERR1  ||
    DIAG_CLI_CATALOG_UNKNOWN_CMD, OmniDiagCode,                                                                      // | || [O.2] IMP_ERR2  ||
};                                                                                                                   // | || [O.2] IMP_ERRE  ||
use crate::fmt::{ACTIVE_FMT_PROFILE_COUNT, ACTIVE_FMT_TEMPLATE_FILES};                                               // | || [O.2] IMP_FMT   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Rung-9A ABI, Baton & Capacity Pins | Z=0 PINS ]----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton bit `0x01`, `32` CLI commands, `23` auditors & `24`/`108` fmt pins.              | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Compile-time calipers in Block 4 `A.1` halt immediately if any auditor lacks a CLI entrypoint.      | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Publishes const pins mirrored from `crate::auditors` and `crate::fmt`.                              | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Rung-9A Catalog Revision & Registry Counts ([MIN/REQ]) ]------------------------------------------  | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Interface Rev, Leaf Bit & Exact Capability Counts ] - - - - - - - - - - - - - - - - - - -  | || [GRP] O.3.1.a   ||
/**
 * Rung-9A CLI catalog interface ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Pinned strictly to `5` and verified statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Any mismatch trips `[E-CLI-0504 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLI_CATALOG_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Rung-9A earned leaf baton bit assigned to `cli::catalog` (`0x01`).
 *
 * # Value & Invariants
 * Disjoint bit `0` rolled into Rung-9 hub mask `0x7F -> 0x0800`.
 *
 * # Diagnostic & DAR Codes
 * Missing bit routes Rung-9 hub to `[E-CLI-0803 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const CLI_CATALOG_BATON_BIT: u32 = 0x01;                                                                       // ==| || [PIN] BIT=0x01  ||
/**
 * Exact count of top-level `omnicheck` commands registered in [`CLI_COMMAND_CATALOG`] (`32`).
 *
 * # Value & Invariants
 * Covers `11` traditional + `6` OmniCode + `6` framework + `1` track + `8` tooling verbs (`32`).
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-0502 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.3] DOC_CMD   ||
pub const CLI_REGISTERED_COMMAND_COUNT: usize = 37;                                                                // ==| || [PIN] CMD=37    ||
/**
 * Exact count of active domain auditor capsules wired into the CLI (`23`).
 *
 * # Value & Invariants
 * Mirrors `crate::auditors::AUDITORS_CAPSULE_COUNT` (`23`) identically.
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-0502 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.3] DOC_AUD   ||
pub const CLI_REGISTERED_AUDITOR_COUNT: usize = AUDITORS_CAPSULE_COUNT;                                            // ==| || [PIN] AUD=23    ||
/**
 * Exact count of active Option A `fmt` profiles advertised by the CLI (`24`).
 *
 * # Value & Invariants
 * Mirrors `crate::fmt::ACTIVE_FMT_PROFILE_COUNT` (`24`) identically.
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-0502 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.3] DOC_FMP   ||
pub const CLI_REGISTERED_FMT_PROFILES: usize = ACTIVE_FMT_PROFILE_COUNT;                                           // ==| || [PIN] FMP=24    ||
/**
 * Exact count of embedded Option A template files advertised by the CLI (`108`).
 *
 * # Value & Invariants
 * Mirrors `crate::fmt::ACTIVE_FMT_TEMPLATE_FILES` (`108`) identically.
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-0502 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.3] DOC_FMT   ||
pub const CLI_REGISTERED_FMT_TEMPLATES: usize = ACTIVE_FMT_TEMPLATE_FILES;                                         // ==| || [PIN] FMT=108   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Command Descriptor Ontology, 32-Entry Catalog & C-ABI PODs | Z=0 ONTOLOGY ]----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `CliCommandFamily`, `CliCommandSpec`, `CLI_COMMAND_CATALOG` (`32`) & 12B/16B PODs.          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Anchors all 32 CLI verbs, short aliases & help lines in one compile-time table before Block 3 runs. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 declares family/spec structs & the 32-entry table; O.4.2 defines Status, 12B Card & 16B Proof.| || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Command Family Enum, Descriptor Spec & 32-Verb Table ([MIN/REQ]) ]--------------------------------- | || [O.4.1] SPECS   ||
// || | - - [ Group O.4.1.a: `CliCommandFamily`, `CliCommandSpec` & `CLI_COMMAND_CATALOG` ] - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Logical grouping of a top-level `omnicheck` command for help guides and catalog listings.
 *
 * # Variants
 * - `System`: Crate self-audit, status cards, version, help, and auditor catalog commands.
 * - `Traditional`: Traditional code/markup/build auditors (`adoc..jsonc`, `11` capsules).
 * - `OmniCode`: OmniCode native format auditors (`tablet..tape`, `6` capsules).
 * - `Framework`: Unified `framework` plus single-block `metadata..closing` capsules (`6` cmds).
 * - `Track`: Whole-track manifest and directory policy auditor (`1` capsule).
 * - `Tooling`: Rule parity, Option A `fmt`, and Track 3 `seal` commands (`3` cmds).
 *
 * # Diagnostic & DAR Codes
 * Used for deterministic `omnicheck auditors` and help formatting under `I-CLI-0503`.
 */                                                                                                                  // | || [O.4] DOC_FAM   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] FAM_DRV   ||
pub enum CliCommandFamily {                                                                                          // | || [O.4] FAM_DEF   ||
    /** System inspection, self-audit, version, help, and auditor catalog commands. */                               // | || [O.4] FAM_D1    ||
    System,                                                                                                          // | || [O.4] FAM_V1    ||
    /** Traditional language, doc, config, and build-system auditors (`11` capsules). */                             // | || [O.4] FAM_D2    ||
    Traditional,                                                                                                     // | || [O.4] FAM_V2    ||
    /** OmniCode native data/schema/language format auditors (`6` capsules). */                                      // | || [O.4] FAM_D3    ||
    OmniCode,                                                                                                        // | || [O.4] FAM_V3    ||
    /** Universal 5-Block framework & per-block capsule auditors (`6` commands). */                                  // | || [O.4] FAM_D4    ||
    Framework,                                                                                                       // | || [O.4] FAM_V4    ||
    /** Track-level policy & directory completeness auditor (`track.toml`). */                                       // | || [O.4] FAM_D5    ||
    Track,                                                                                                           // | || [O.4] FAM_V5    ||
    /** Cross-cutting Track 7 validation utilities (`rules`, `fmt`, `seal`). */                                      // | || [O.4] FAM_D6    ||
    Tooling,                                                                                                         // | || [O.4] FAM_V6    ||
}                                                                                                                  // ==| || [O.4] FAM_END   ||
/**
 * Immutable descriptor binding one canonical CLI verb to its aliases, auditor ID, and help line.
 *
 * # Fields
 * - `name`: Canonical lowercase CLI subcommand token (e.g. `"shell"`).
 * - `aliases`: Accepted shorthand or alternate spellings (e.g. `&["sh"]`).
 * - `family`: Logical [`CliCommandFamily`] bucket for grouped help and catalog output.
 * - `auditor_id`: Optional matching `ACTIVE_AUDITORS` capsule ID (`Some` for all `23` auditors).
 * - `usage`: Concise operand usage signature shown in `omnicheck --help`.
 * - `summary`: Single-line plain-English description of what the command inspects or executes.
 *
 * # Invariants
 * Every entry has non-empty `name`, `usage`, and `summary`; all `23` `ACTIVE_AUDITORS` appear
 * exactly once across `CLI_COMMAND_CATALOG`.
 *
 * # Diagnostic & DAR Codes
 * Missing or duplicate auditor mappings fail `[E-CLI-0502 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.4] DOC_SPC   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] SPC_DRV   ||
pub struct CliCommandSpec {                                                                                          // | || [O.4] SPC_DEF   ||
    /** Canonical lowercase subcommand token. */                                                                     // | || [O.4] SPC_F1    ||
    pub name: &'static str,                                                                                          // | || [O.4] SPC_V1    ||
    /** Accepted alias tokens mapping directly onto `name`. */                                                       // | || [O.4] SPC_F2    ||
    pub aliases: &'static [&'static str],                                                                            // | || [O.4] SPC_V2    ||
    /** Logical capability family grouping this command. */                                                          // | || [O.4] SPC_F3    ||
    pub family: CliCommandFamily,                                                                                    // | || [O.4] SPC_V3    ||
    /** Optional canonical `ACTIVE_AUDITORS` capsule ID covered by this command. */                                  // | || [O.4] SPC_F4    ||
    pub auditor_id: Option<&'static str>,                                                                            // | || [O.4] SPC_V4    ||
    /** Concise CLI operand usage pattern shown in help output. */                                                   // | || [O.4] SPC_F5    ||
    pub usage: &'static str,                                                                                         // | || [O.4] SPC_V5    ||
    /** Plain-English one-line command summary. */                                                                   // | || [O.4] SPC_F6    ||
    pub summary: &'static str,                                                                                       // | || [O.4] SPC_V6    ||
}                                                                                                                  // ==| || [O.4] SPC_END   ||
/**
 * Authoritative 32-command `omnicheck` registry covering all `23` active auditor capsules.
 *
 * # Value & Invariants
 * Every entry has a unique canonical `name`, zero alias collisions, and exact `1:1` coverage of
 * `crate::auditors::ACTIVE_AUDITORS` (`23/23`), verified in `catalog_self_audit()`.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0501]` on unknown lookup | `[E-CLI-0502]` on count or 23-auditor parity drift.
 */                                                                                                                  // | || [O.4] DOC_CAT   ||
pub const CLI_COMMAND_CATALOG: [CliCommandSpec; CLI_REGISTERED_COMMAND_COUNT] = [                                    // | || [O.4] CAT_0     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C01_0     ||
        name: "status", aliases: &[], family: CliCommandFamily::System, auditor_id: None,                            // | || [O.4] C01_1     ||
        usage: "status", summary: "Run self-audit, rule parity check, and print telemetry card",                     // | || [O.4] C01_2     ||
    },                                                                                                               // | || [O.4] C01_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C02_0     ||
        name: "self-audit", aliases: &[], family: CliCommandFamily::System, auditor_id: None,                        // | || [O.4] C02_1     ||
        usage: "self-audit", summary: "Run 4-section fixture, rule, and crate self-audit",                           // | || [O.4] C02_2     ||
    },                                                                                                               // | || [O.4] C02_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C03_0     ||
        name: "auditors", aliases: &[], family: CliCommandFamily::System, auditor_id: None,                          // | || [O.4] C03_1     ||
        usage: "auditors", summary: "List all 28 active auditors and 28 Option A fmt profiles",                      // | || [O.4] C03_2     ||
    },                                                                                                               // | || [O.4] C03_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C04_0     ||
        name: "rules", aliases: &[], family: CliCommandFamily::Tooling, auditor_id: None,                            // | || [O.4] C04_1     ||
        usage: "rules [dir]", summary: "Verify .toml == .tablet == builtin rule parity",                             // | || [O.4] C04_2     ||
    },                                                                                                               // | || [O.4] C04_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C05_0     ||
        name: "doc", aliases: &["adoc"], family: CliCommandFamily::Traditional,                                      // | || [O.4] C05_1     ||
        auditor_id: Some(crate::auditors::adoc::ADOC_AUDITOR_ID), usage: "doc <file|dir...>",                        // | || [O.4] C05_2     ||
        summary: "Audit AsciiDoc 5-Block, 100-col open borders, links & CLI",                                        // | || [O.4] C05_3     ||
    },                                                                                                               // | || [O.4] C05_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C06_0     ||
        name: "md", aliases: &[], family: CliCommandFamily::Traditional,                                             // | || [O.4] C06_1     ||
        auditor_id: Some(crate::auditors::md::MD_AUDITOR_ID), usage: "md <file|dir...>",                             // | || [O.4] C06_2     ||
        summary: "Audit Markdown 5-Block, 100-col open borders, fences & links",                                     // | || [O.4] C06_3     ||
    },                                                                                                               // | || [O.4] C06_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C07_0     ||
        name: "toml", aliases: &[], family: CliCommandFamily::Traditional,                                           // | || [O.4] C07_1     ||
        auditor_id: Some(crate::auditors::toml::TOML_AUDITOR_ID), usage: "toml <file|dir...>",                       // | || [O.4] C07_2     ||
        summary: "Audit TOML 5-Block, Block 4/5 contracts & zero-deps",                                              // | || [O.4] C07_3     ||
    },                                                                                                               // | || [O.4] C07_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C08_0     ||
        name: "cmake", aliases: &[], family: CliCommandFamily::Traditional,                                          // | || [O.4] C08_1     ||
        auditor_id: Some(crate::auditors::cmake::CMAKE_AUDITOR_ID), usage: "cmake <file|dir...>",                    // | || [O.4] C08_2     ||
        summary: "Audit CMake orchestrators, modules, parens & live T4",                                             // | || [O.4] C08_3     ||
    },                                                                                                               // | || [O.4] C08_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C09_0     ||
        name: "make", aliases: &["makefile"], family: CliCommandFamily::Traditional,                                 // | || [O.4] C09_1     ||
        auditor_id: Some(crate::auditors::makefile::MAKEFILE_AUDITOR_ID),                                            // | || [O.4] C09_2     ||
        usage: "make <file|dir...>",                                                                                 // | || [O.4] C09_3     ||
        summary: "Audit GNU Makefiles (Hub/Forwarder, literal tabs & *.mk)",                                         // | || [O.4] C09_4     ||
    },                                                                                                               // | || [O.4] C09_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C10_0     ||
        name: "shell", aliases: &["sh"], family: CliCommandFamily::Traditional,                                      // | || [O.4] C10_1     ||
        auditor_id: Some(crate::auditors::shell::SHELL_AUDITOR_ID), usage: "shell <file|dir...>",                    // | || [O.4] C10_2     ||
        summary: "Audit POSIX/Bash scripts & runners (Option A 5-Block & safety)",                                   // | || [O.4] C10_3     ||
    },                                                                                                               // | || [O.4] C10_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C11_0     ||
        name: "json", aliases: &[], family: CliCommandFamily::Traditional,                                           // | || [O.4] C11_1     ||
        auditor_id: Some(crate::auditors::json::JSON_AUDITOR_ID), usage: "json <file|dir...>",                       // | || [O.4] C11_2     ||
        summary: "Audit strict RFC-8259 JSON 5-Block schema containers",                                             // | || [O.4] C11_3     ||
    },                                                                                                               // | || [O.4] C11_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C12_0     ||
        name: "jsonc", aliases: &[], family: CliCommandFamily::Traditional,                                          // | || [O.4] C12_1     ||
        auditor_id: Some(crate::auditors::jsonc::JSONC_AUDITOR_ID), usage: "jsonc <file|dir...>",                    // | || [O.4] C12_2     ||
        summary: "Audit JSONC devcontainer/IDE configs & safe comment framing",                                      // | || [O.4] C12_3     ||
    },                                                                                                               // | || [O.4] C12_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C13_0     ||
        name: "rust", aliases: &[], family: CliCommandFamily::Traditional,                                           // | || [O.4] C13_1     ||
        auditor_id: Some(crate::auditors::rust_src::RUST_AUDITOR_ID), usage: "rust <file|dir...>",                   // | || [O.4] C13_2     ||
        summary: "Audit Rust 5-Block, Option A framing, docstrings & safety",                                        // | || [O.4] C13_3     ||
    },                                                                                                               // | || [O.4] C13_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C14_0     ||
        name: "c", aliases: &[], family: CliCommandFamily::Traditional,                                              // | || [O.4] C14_1     ||
        auditor_id: Some(crate::auditors::c_src::C_AUDITOR_ID), usage: "c <file|dir...>",                            // | || [O.4] C14_2     ||
        summary: "Audit C/C++ headers, guards & Track 0 bedrock laws",                                               // | || [O.4] C14_3     ||
    },                                                                                                               // | || [O.4] C14_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C15_0     ||
        name: "go", aliases: &[], family: CliCommandFamily::Traditional,                                             // | || [O.4] C15_1     ||
        auditor_id: Some(crate::auditors::go_src::GO_AUDITOR_ID), usage: "go <file|dir...>",                         // | || [O.4] C15_2     ||
        summary: "Audit Go 5-Block, 0-dep go.mod & pure-Go invariants",                                              // | || [O.4] C15_3     ||
    },                                                                                                               // | || [O.4] C15_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C15B_0    ||
        name: "asm", aliases: &["nasm", "gas", "s"], family: CliCommandFamily::Traditional,                          // | || [O.4] C15B_1    ||
        auditor_id: Some(crate::auditors::asm::ASM_AUDITOR_ID), usage: "asm <file|dir...>",                          // | || [O.4] C15B_2    ||
        summary: "Audit NASM (.asm) & GNU GAS (.s/.S) 5-Block & Track 0 laws",                                       // | || [O.4] C15B_3    ||
    },                                                                                                               // | || [O.4] C15B_E    ||
    CliCommandSpec {                                                                                                 // | || [O.4] C15C_0    ||
        name: "ld", aliases: &["linker", "lds"], family: CliCommandFamily::Traditional,                              // | || [O.4] C15C_1    ||
        auditor_id: Some(crate::auditors::ld::LD_AUDITOR_ID), usage: "ld <file|dir...>",                             // | || [O.4] C15C_2    ||
        summary: "Audit GNU ld/lld linker scripts (.ld/.lds) 5-Block & W^X laws",                                    // | || [O.4] C15C_3    ||
    },                                                                                                               // | || [O.4] C15C_E    ||
    CliCommandSpec {                                                                                                 // | || [O.4] C15D_0    ||
        name: "systemd", aliases: &["unit", "service"], family: CliCommandFamily::Traditional,                       // | || [O.4] C15D_1    ||
        auditor_id: Some(crate::auditors::systemd::SYSTEMD_AUDITOR_ID),                                              // | || [O.4] C15D_2A   ||
        usage: "systemd <file|dir...>",                                                                              // | || [O.4] C15D_2B   ||
        summary: "Audit systemd units (.service/.timer/..) 143-col vault & INI rules",                               // | || [O.4] C15D_3    ||
    },                                                                                                               // | || [O.4] C15D_E    ||
    CliCommandSpec {                                                                                                 // | || [O.4] C15E_0    ||
        name: "yaml", aliases: &["yml"], family: CliCommandFamily::Traditional,                                      // | || [O.4] C15E_1    ||
        auditor_id: Some(crate::auditors::yaml::YAML_AUDITOR_ID), usage: "yaml <file|dir...>",                       // | || [O.4] C15E_2    ||
        summary: "Audit YAML 1.2 (.yaml/.yml) 100-col open borders, tabs & safety",                                  // | || [O.4] C15E_3    ||
    },                                                                                                               // | || [O.4] C15E_E    ||
    CliCommandSpec {                                                                                                 // | || [O.4] C15F_0    ||
        name: "modelfile", aliases: &["ollama"], family: CliCommandFamily::Traditional,                              // | || [O.4] C15F_1    ||
        auditor_id: Some(crate::auditors::modelfile::MODELFILE_AUDITOR_ID),                                          // | || [O.4] C15F_2A   ||
        usage: "modelfile <file|dir...>",                                                                            // | || [O.4] C15F_2B   ||
        summary: "Audit Ollama Modelfile 5-Block framing, FROM pin & safety guards",                                 // | || [O.4] C15F_3    ||
    },                                                                                                               // | || [O.4] C15F_E    ||
    CliCommandSpec {                                                                                                 // | || [O.4] C16_0     ||
        name: "tablet", aliases: &[], family: CliCommandFamily::OmniCode,                                            // | || [O.4] C16_1     ||
        auditor_id: Some(crate::auditors::tablet::TABLET_AUDITOR_ID),                                                // | || [O.4] C16_2     ||
        usage: "tablet <file|dir...>", summary: "Audit 100/143-col .tablet vaults & pillars",                        // | || [O.4] C16_3     ||
    },                                                                                                               // | || [O.4] C16_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C17_0     ||
        name: "frame", aliases: &[], family: CliCommandFamily::OmniCode,                                             // | || [O.4] C17_1     ||
        auditor_id: Some(crate::auditors::frame::FRAME_AUDITOR_ID), usage: "frame <file|dir...>",                    // | || [O.4] C17_2     ||
        summary: "Audit 80/143-col .frame envelopes, W^X & Track parity",                                            // | || [O.4] C17_3     ||
    },                                                                                                               // | || [O.4] C17_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C18_0     ||
        name: "slate", aliases: &[], family: CliCommandFamily::OmniCode,                                             // | || [O.4] C18_1     ||
        auditor_id: Some(crate::auditors::slate::SLATE_AUDITOR_ID), usage: "slate <file|dir...>",                    // | || [O.4] C18_2     ||
        summary: "Audit .slate manifests, build rosters & zero-deps",                                                // | || [O.4] C18_3     ||
    },                                                                                                               // | || [O.4] C18_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C19_0     ||
        name: "omni", aliases: &[], family: CliCommandFamily::OmniCode,                                              // | || [O.4] C19_1     ||
        auditor_id: Some(crate::auditors::omni::OMNI_AUDITOR_ID), usage: "omni <file|dir...>",                       // | || [O.4] C19_2     ||
        summary: "Audit .omni executable specs (and paired .tape streams)",                                          // | || [O.4] C19_3     ||
    },                                                                                                               // | || [O.4] C19_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C20_0     ||
        name: "tape", aliases: &[], family: CliCommandFamily::OmniCode,                                              // | || [O.4] C20_1     ||
        auditor_id: Some(crate::auditors::tape::TAPE_AUDITOR_ID), usage: "tape <file|dir...>",                       // | || [O.4] C20_2     ||
        summary: "Audit passive .tape linear data/log streams & spine",                                              // | || [O.4] C20_3     ||
    },                                                                                                               // | || [O.4] C20_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C21_0     ||
        name: "omni-tape", aliases: &[], family: CliCommandFamily::OmniCode,                                         // | || [O.4] C21_1     ||
        auditor_id: Some(crate::auditors::omni_tape::OMNI_TAPE_AUDITOR_ID),                                          // | || [O.4] C21_2     ||
        usage: "omni-tape <file|dir...>",                                                                            // | || [O.4] C21_3     ||
        summary: "Audit paired .omni/.tape W^X bridge & stem parity",                                                // | || [O.4] C21_4     ||
    },                                                                                                               // | || [O.4] C21_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C22_0     ||
        name: "framework", aliases: &["fw"], family: CliCommandFamily::Framework, auditor_id: None,                  // | || [O.4] C22_1     ||
        usage: "framework <file|dir...>",                                                                            // | || [O.4] C22_2     ||
        summary: "Evaluate all 5 Universal Block capsules (B1..B5) over any file",                                   // | || [O.4] C22_3     ||
    },                                                                                                               // | || [O.4] C22_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C23_0     ||
        name: "metadata", aliases: &["meta"], family: CliCommandFamily::Framework,                                   // | || [O.4] C23_1     ||
        auditor_id: Some(crate::auditors::metadata::METADATA_AUDITOR_ID),                                            // | || [O.4] C23_2     ||
        usage: "metadata <file|dir...>", summary: "Audit Block 1 Metadata Vault & seal contract",                    // | || [O.4] C23_3     ||
    },                                                                                                               // | || [O.4] C23_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C24_0     ||
        name: "opening", aliases: &["open"], family: CliCommandFamily::Framework,                                    // | || [O.4] C24_1     ||
        auditor_id: Some(crate::auditors::opening::OPENING_AUDITOR_ID),                                              // | || [O.4] C24_2     ||
        usage: "opening <file|dir...>", summary: "Audit Block 2 Opening chambers & intake posture",                  // | || [O.4] C24_3     ||
    },                                                                                                               // | || [O.4] C24_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C25_0     ||
        name: "body", aliases: &[], family: CliCommandFamily::Framework,                                             // | || [O.4] C25_1     ||
        auditor_id: Some(crate::auditors::body::BODY_AUDITOR_ID), usage: "body <file|dir...>",                       // | || [O.4] C25_2     ||
        summary: "Audit Block 3 Body rooms, zero test leak & body contract",                                         // | || [O.4] C25_3     ||
    },                                                                                                               // | || [O.4] C25_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C26_0     ||
        name: "audit", aliases: &[], family: CliCommandFamily::Framework,                                            // | || [O.4] C26_1     ||
        auditor_id: Some(crate::auditors::audit::AUDIT_AUDITOR_ID), usage: "audit <file|dir...>",                    // | || [O.4] C26_2     ||
        summary: "Audit Block 4 4x4 bench, Proof Sheet & audit contract",                                            // | || [O.4] C26_3     ||
    },                                                                                                               // | || [O.4] C26_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C27_0     ||
        name: "closing", aliases: &["close"], family: CliCommandFamily::Framework,                                   // | || [O.4] C27_1     ||
        auditor_id: Some(crate::auditors::closing::CLOSING_AUDITOR_ID),                                              // | || [O.4] C27_2     ||
        usage: "closing <file|dir...>", summary: "Audit Block 5 Closing port, 3rd key & commit",                     // | || [O.4] C27_3     ||
    },                                                                                                               // | || [O.4] C27_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C28_0     ||
        name: "track", aliases: &[], family: CliCommandFamily::Track,                                                // | || [O.4] C28_1     ||
        auditor_id: Some(crate::auditors::track::TRACK_AUDITOR_ID), usage: "track <track_dir>",                      // | || [O.4] C28_2     ||
        summary: "Audit whole Track directory driven by track.toml policy",                                          // | || [O.4] C28_3     ||
    },                                                                                                               // | || [O.4] C28_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C29_0     ||
        name: "fmt", aliases: &[], family: CliCommandFamily::Tooling, auditor_id: None,                              // | || [O.4] C29_1     ||
        usage: "fmt [--check|--diff|--write] <file|dir...>",                                                         // | || [O.4] C29_2     ||
        summary: "Template-driven 143-col Option A formatter across 28 profiles",                                    // | || [O.4] C29_3     ||
    },                                                                                                               // | || [O.4] C29_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C30_0     ||
        name: "seal", aliases: &[], family: CliCommandFamily::Tooling, auditor_id: None,                             // | || [O.4] C30_1     ||
        usage: "seal (--study|--mint|--remint|--verify) [opts]",                                                     // | || [O.4] C30_2     ||
        summary: "Study Track 3 Scripture, mint, remint or verify ALGO-02 V2 seals",                                 // | || [O.4] C30_3     ||
    },                                                                                                               // | || [O.4] C30_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C31_0     ||
        name: "version", aliases: &[], family: CliCommandFamily::System, auditor_id: None,                           // | || [O.4] C31_1     ||
        usage: "version", summary: "Print omnicheck version and Rev 5 platform identity",                            // | || [O.4] C31_2     ||
    },                                                                                                               // | || [O.4] C31_E     ||
    CliCommandSpec {                                                                                                 // | || [O.4] C32_0     ||
        name: "help", aliases: &[], family: CliCommandFamily::System, auditor_id: None,                              // | || [O.4] C32_1     ||
        usage: "help [subcommand]", summary: "Display full CLI usage or per-command help topic",                     // | || [O.4] C32_2     ||
    },                                                                                                               // | || [O.4] C32_E     ||
];                                                                                                                 // ==| || [O.4] CAT_END   ||
// || | ---[ O.4.2: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs ([STD]) ]-------------------------------  | || [O.4.2] PODS    ||
// || | - - [ Group O.4.2.a: `CliCatalogStatus`, `CliCatalogFlightCard` & `CliCatalogProofSheet` ] - - - - - - - - - -  | || [GRP] O.4.2.a   ||
/**
 * Quad-state T4 outcome for Rung-9A `cli::catalog` verification (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: All 32 commands, 23 auditors, and 24 fmt profiles match cleanly.
 * - `Await (0)`: Optional help topic absent; graceful fallback to full usage guide.
 * - `Rollback (-1)`: Unknown verb lookup or catalog count mismatch detected.
 * - `Halt (-2)`: Static caliper or `catalog_self_audit()` tripwire tripped.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `Rollback` -> `[E-CLI-0501]` / `[E-CLI-0502]` | `Await` -> `[I-CLI-0503]` | `Halt` -> `0504`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CliCatalogStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /** All 32 CLI commands and 23 auditor capsules verified cleanly. */                                             // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Optional help lookup fell back calmly to general usage overview. */                                          // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Unknown command lookup or arity/count mismatch rejected. */                                                  // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Static pin or `catalog_self_audit()` invariant halted fail-closed. */                                        // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD summarizing `cli::catalog` readiness.
 *
 * # Fields
 * - `command_count`: Registered CLI commands (`32`).
 * - `auditor_count`: Registered active auditor capsules (`23`).
 * - `macro_cpi`: Macro CPI- self-audit posture (`+1` or `-2`).
 * - `micro_si`: Micro -SI quad-state verdict (`+1`, `0`, `-1`, `-2`).
 * - `leaf_bit`: Earned Rung-9A leaf bit (`0x01` when ready, else `0x00`).
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`12` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_catalog_rail_label` and `project_catalog_tryte5`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CliCatalogFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /** Registered CLI command count (`32` when complete). */                                                        // | || [O.4] FC_F1     ||
    pub command_count: u32,                                                                                          // | || [POD] CMD_CNT   ||
    /** Registered active auditor capsule count (`23` when complete). */                                             // | || [O.4] FC_F2     ||
    pub auditor_count: u32,                                                                                          // | || [POD] AUD_CNT   ||
    /** Macro CPI- self-audit clarity (`+1` or `-2`). */                                                             // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution disposition (`+1`, `0`, `-1`, `-2`). */                                                  // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Earned Rung-9A leaf bit (`CLI_CATALOG_BATON_BIT as u8 == 0x01`). */                                          // | || [O.4] FC_F5     ||
    pub leaf_bit: u8,                                                                                                // | || [POD] LEAF_BIT  ||
    /** Explicit zero tail locking 12-byte ABI layout (`0`). */                                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized by `cli::catalog` `A.5`.
 *
 * # Fields
 * - `earned_baton`: Packed baton (`0x01 << 16 | ...`), or `0` on failure.
 * - `criteria_mask`: 4-bit pass mask across `A.1..A.4` (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `DIAG_CLI_CATALOG_*` subcode (`501..=504`).
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: proof lattice.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`16` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `501`, `502`, or `504` matching `[E-CLI-0501..0504]` on any fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CliCatalogProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /** Earned Rung-9A baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                             // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass). */                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else catalog DAR subcode (`501`, `502`, or `504`). */                                       // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers T4 verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit T4 verdict (`+1` or `-2`). */                                                           // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 command lookup triad T4 verdict (`+1`, `0`, `-1`, `-2`). */                                        // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Lists all 32 `omnicheck` commands and short names (`sh`, `adoc`, `make`) in one map.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Pins `CliCommandSpec`, `CLI_COMMAND_CATALOG`, and `23`-auditor / `24`-fmt counts : || [O.5] INTERMED  ||
// ||   :   ahead of Block 3 lookup helpers and `omnicheck auditors` renderers.                                         : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9A `rust_opening.lib` (`0x01`) locking 12B/16B C-ABI PODs : || [O.5] ENGINE    ||
// ||   :   and `DIAG_CLI_CATALOG_0501..0504` before Block 3 pure lookup and formatting logic runs.                     : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rung-9A Catalog Lookup & Parity Checks    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Command Lookup | [B.2] 23-Auditor Parity | [B.3] Status Gate | [B.4] Contract || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Lookup & Aliases : `CliCommandFamily::as_str`, `lookup_command_spec`, aliases.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Auditor Parity   : `auditor_command_count`, `has_all_active_auditors` & writer.    | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status & DAR Map : `eval_catalog_status` & `catalog_diag_for_status`.              | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure Y-Space boundary free of tests/main + `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Command Descriptor Lookup & Alias Canonicalizer | Z=0 LOOKUP ]--------------------------------+ || [B.1] LOOKUP    ||
// || | DOC: WHAT - Resolves any CLI verb or short alias (`adoc`, `sh`, `make`, `fw`, `meta`) to its `CliCommandSpec`.  | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `args.rs`, `render.rs`, and `dispatch.rs` aligned on one exact set of 32 verbs and aliases.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Linear `O(32)` scan over `CLI_COMMAND_CATALOG` with zero heap allocation or panics.                 | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Family Label, Spec Lookup & Alias Normalization ([MIN/REQ]) ]-------------------------------------  | || [B.1.1] FIND    ||
// || | - - [ Group B.1.1.a: `as_str`, `lookup_command_spec`, `canonical_command_name` & `is_registered_command` ] - -  | || [GRP] B.1.1.a   ||
impl CliCommandFamily {                                                                                              // | || [B.1] IMP_FAM   ||
    /**
     * Returns the stable lowercase ASCII group label for this [`CliCommandFamily`].
     *
     * # Arguments
     * - `self`: Family discriminant to label.
     *
     * # Returns
     * Static ASCII family tag (`"system"`, `"traditional"`, `"omnicode"`, `"framework"`,
     * `"track"`, or `"tooling"`).
     *
     * # Panics & Invariants
     * Never panics (`const fn`, zero heap).
     *
     * # Diagnostic & DAR Codes
     * Used across `omnicheck auditors` and topic help under `[I-CLI-0503 | Tryte5 245]`.
     */                                                                                                              // | || [B.1] DOC_STR   ||
    #[must_use]                                                                                                      // | || [B.1] MU_STR    ||
    pub const fn as_str(self) -> &'static str {                                                                      // | || [B.1] FN_STR    ||
        match self {                                                                                                 // | || [B.1] STR_M     ||
            Self::System => "system",                                                                                // | || [B.1] STR_1     ||
            Self::Traditional => "traditional",                                                                      // | || [B.1] STR_2     ||
            Self::OmniCode => "omnicode",                                                                            // | || [B.1] STR_3     ||
            Self::Framework => "framework",                                                                          // | || [B.1] STR_4     ||
            Self::Track => "track",                                                                                  // | || [B.1] STR_5     ||
            Self::Tooling => "tooling",                                                                              // | || [B.1] STR_6     ||
        }                                                                                                            // | || [B.1] STR_ME    ||
    }                                                                                                                // | || [B.1] FN_STRE   ||
}                                                                                                                    // | || [B.1] IMP_FAME  ||
/**
 * Looks up a [`CliCommandSpec`] by canonical verb name or any registered short alias.
 *
 * # Arguments
 * - `token`: Candidate CLI subcommand token (e.g. `"shell"`, `"sh"`, `"adoc"`, or `"makefile"`).
 *
 * # Returns
 * `Some(&CliCommandSpec)` when `token` matches a canonical name or alias, else `None`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; deterministic `O(32)` scan over [`CLI_COMMAND_CATALOG`].
 *
 * # Diagnostic & DAR Codes
 * - `None` maps to `[E-CLI-0501 | Tryte5 244/0xF4 Rollback]` on dispatch or `[I-CLI-0503]` help.
 */                                                                                                                  // | || [B.1] DOC_LKP   ||
#[must_use]                                                                                                          // | || [B.1] MU_LKP    ||
pub fn lookup_command_spec(token: &str) -> Option<&'static CliCommandSpec> {                                         // | || [B.1] FN_LKP    ||
    CLI_COMMAND_CATALOG                                                                                              // | || [B.1] LKP_IT    ||
        .iter()                                                                                                      // | || [B.1] LKP_I2    ||
        .find(|spec| spec.name == token || spec.aliases.contains(&token))                                          // ==| || [B.1] LKP_FND   ||
}                                                                                                                    // | || [B.1] FN_LKPE   ||
/**
 * Resolves a CLI subcommand token or alias to its canonical verb name.
 *
 * # Arguments
 * - `token`: Candidate verb or alias (e.g. `"sh"` -> `Some("shell")`, `"adoc"` -> `Some("doc")`).
 *
 * # Returns
 * `Some(&'static str)` canonical verb name when registered, else `None`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; pure projection over [`lookup_command_spec`].
 *
 * # Diagnostic & DAR Codes
 * - `None` corresponds to `[E-CLI-0501 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.1] DOC_CAN   ||
#[must_use]                                                                                                          // | || [B.1] MU_CAN    ||
pub fn canonical_command_name(token: &str) -> Option<&'static str> {                                                 // | || [B.1] FN_CAN    ||
    lookup_command_spec(token).map(|spec| spec.name)                                                                 // | || [B.1] CAN_RET   ||
}                                                                                                                    // | || [B.1] FN_CANE   ||
/**
 * Returns `true` when `token` matches any registered `omnicheck` command name or alias.
 *
 * # Arguments
 * - `token`: Candidate subcommand string to test.
 *
 * # Returns
 * `true` if `token` is recognized in [`CLI_COMMAND_CATALOG`], else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `false` corresponds to `[E-CLI-0501 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [B.1] DOC_REG   ||
#[must_use]                                                                                                          // | || [B.1] MU_REG    ||
pub fn is_registered_command(token: &str) -> bool {                                                                  // | || [B.1] FN_REG    ||
    lookup_command_spec(token).is_some()                                                                             // | || [B.1] REG_RET   ||
}                                                                                                                    // | || [B.1] FN_REGE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> 23-Auditor Parity Predicates & Formatted Roster Writer | Z=0 PARITY ]-----------------------+ || [B.2] PARITY    ||
// || | DOC: WHAT - Verifies 1:1 CLI coverage over `ACTIVE_AUDITORS` (`23`) & formats concise command roster lines.     | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Prevents any active auditor capsule from remaining dark or unreachable through `omnicheck` CLI.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `auditor_command_count`, `has_all_active_auditors`, and `write_command_catalog_lines`.              | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Auditor Parity Counters & Roster Writer ([MIN/REQ]) ]---------------------------------------------  | || [B.2.1] PARITY  ||
// || | - - [ Group B.2.1.a: `auditor_command_count`, `has_all_active_auditors` & `write_command_catalog_lines` ] - -   | || [GRP] B.2.1.a   ||
/**
 * Counts how many entries in [`CLI_COMMAND_CATALOG`] bind directly to an `ACTIVE_AUDITORS` ID.
 *
 * # Arguments
 * None (inspects [`CLI_COMMAND_CATALOG`] directly).
 *
 * # Returns
 * Exact count of auditor-backed CLI commands (`23` when in parity).
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - Mismatch with `CLI_REGISTERED_AUDITOR_COUNT` trips `[E-CLI-0502 | Tryte5 249/0xF9]`.
 */                                                                                                                  // | || [B.2] DOC_CNT   ||
#[must_use]                                                                                                          // | || [B.2] MU_CNT    ||
pub const fn auditor_command_count() -> usize {                                                                      // | || [B.2] FN_CNT    ||
    let mut n = 0usize;                                                                                              // | || [B.2] CNT_0     ||
    let mut i = 0usize;                                                                                              // | || [B.2] CNT_I     ||
    while i < CLI_COMMAND_CATALOG.len() {                                                                            // | || [B.2] CNT_LP    ||
        if CLI_COMMAND_CATALOG[i].auditor_id.is_some() { n += 1; }                                                   // | || [B.2] CNT_INC   ||
        i += 1;                                                                                                      // | || [B.2] CNT_NXT   ||
    }                                                                                                                // | || [B.2] CNT_LPE   ||
    n                                                                                                              // ==| || [B.2] CNT_RET   ||
}                                                                                                                    // | || [B.2] FN_CNTE   ||
/**
 * Returns `true` strictly when every capsule in `ACTIVE_AUDITORS` (`23`) is exposed in the CLI.
 *
 * # Arguments
 * None (cross-checks `ACTIVE_AUDITORS` against [`CLI_COMMAND_CATALOG`]).
 *
 * # Returns
 * `true` when every active auditor ID matches one catalog entry and counts agree (`23 == 23`).
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; `O(23 * 32)` deterministic loop.
 *
 * # Diagnostic & DAR Codes
 * - `false` trips `[E-CLI-0502 | Tryte5 249/0xF9 TrapBounds]` in `catalog_self_audit()`.
 */                                                                                                                  // | || [B.2] DOC_ALL   ||
#[must_use]                                                                                                          // | || [B.2] MU_ALL    ||
pub fn has_all_active_auditors() -> bool {                                                                           // | || [B.2] FN_ALL    ||
    if auditor_command_count() != CLI_REGISTERED_AUDITOR_COUNT { return false; }                                     // | || [B.2] ALL_CNT   ||
    ACTIVE_AUDITORS.iter().all(|id| {                                                                                // | || [B.2] ALL_IT    ||
        CLI_COMMAND_CATALOG.iter().any(|spec| spec.auditor_id == Some(*id))                                          // | || [B.2] ALL_ANY   ||
    })                                                                                                             // ==| || [B.2] ALL_RET   ||
}                                                                                                                    // | || [B.2] FN_ALLE   ||
/**
 * Writes aligned single-line command summaries from [`CLI_COMMAND_CATALOG`] to `out`.
 *
 * # Arguments
 * - `out`: Mutable [`Write`] sink receiving formatted 7-bit ASCII command usage lines.
 *
 * # Returns
 * `()` (non-fatal best-effort CLI help rendering).
 *
 * # Panics & Invariants
 * Never panics; emits exactly `CLI_REGISTERED_COMMAND_COUNT` (`32`) command lines.
 *
 * # Diagnostic & DAR Codes
 * - Used by `cli::render::write_check_help` under `[I-CLI-0503 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [B.2] DOC_WRT   ||
pub fn write_command_catalog_lines(out: &mut impl Write) {                                                           // | || [B.2] FN_WRT    ||
    for spec in &CLI_COMMAND_CATALOG {                                                                               // | || [B.2] WRT_LP    ||
        let _ = writeln!(out, "  {:<28} {}", spec.usage, spec.summary);                                              // | || [B.2] WRT_LN    ||
    }                                                                                                                // | || [B.2] WRT_LPE   ||
}                                                                                                                    // | || [B.2] FN_WRTE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Catalog Evaluator & DAR Mapper | Z=0 PROTOCOL SURFACE ]-----------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Classifies `(cmd_count, aud_count, help_fallback)` into `CliCatalogStatus` & maps `OmniDiagCode`.   | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure Y-Space status/DAR selection cleanly from Block 4 self-audit and Block 5 commit.     | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `eval_catalog_status` and `catalog_diag_for_status` bind all 4 `DIAG_CLI_CATALOG_*` presets.        | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Status & DAR Selector ([STD]) ]--------------------------------------------------------  | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_catalog_status` & `catalog_diag_for_status` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates catalog counts and optional lookup fallback into a [`CliCatalogStatus`].
 *
 * # Arguments
 * - `cmd_count`: Observed command count (nominal `CLI_REGISTERED_COMMAND_COUNT == 32`).
 * - `aud_count`: Observed auditor count (nominal `CLI_REGISTERED_AUDITOR_COUNT == 23`).
 * - `help_fallback`: `true` when rendering calm fallback help (`0:AWAIT`).
 *
 * # Returns
 * [`CliCatalogStatus::Proceed`], [`CliCatalogStatus::Await`], [`CliCatalogStatus::Rollback`], or
 * [`CliCatalogStatus::Halt`].
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - Zero counts -> `Halt` (`[E-CLI-0504]`) | count drift -> `Rollback` (`[E-CLI-0502]`).
 * - `help_fallback` -> `Await` (`[I-CLI-0503]`) | parity -> `Proceed` (`Tryte5 246`).
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_catalog_status(                                                                                    // | || [B.3] FN_EV0    ||
    cmd_count: usize, aud_count: usize, help_fallback: bool,                                                         // | || [B.3] FN_EV1    ||
) -> CliCatalogStatus {                                                                                              // | || [B.3] FN_EV2    ||
    if cmd_count == 0 || aud_count == 0 {                                                                            // | || [B.3] EV_Z      ||
        CliCatalogStatus::Halt                                                                                       // | || [B.3] EV_H      ||
    } else if cmd_count != CLI_REGISTERED_COMMAND_COUNT                                                              // | || [B.3] EV_C1     ||
        || aud_count != CLI_REGISTERED_AUDITOR_COUNT                                                                 // | || [B.3] EV_C2     ||
    {                                                                                                                // | || [B.3] EV_C3     ||
        CliCatalogStatus::Rollback                                                                                   // | || [B.3] EV_R      ||
    } else if help_fallback {                                                                                        // | || [B.3] EV_A0     ||
        CliCatalogStatus::Await                                                                                      // | || [B.3] EV_A      ||
    } else {                                                                                                         // | || [B.3] EV_P0     ||
        CliCatalogStatus::Proceed                                                                                  // ==| || [B.3] EV_P      ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
/**
 * Maps a [`CliCatalogStatus`] and unknown-verb flag to its Rung-1 [`OmniDiagCode`].
 *
 * # Arguments
 * - `status`: Evaluated [`CliCatalogStatus`].
 * - `unknown_cmd`: `true` when rollback came from an unknown verb rather than count drift.
 *
 * # Returns
 * `None` for `Proceed`, or `Some(OmniDiagCode)` from `DIAG_CLI_CATALOG_0501..0504`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `Proceed` -> `None` | `Await` -> `0503` | `Rollback` -> `0501`/`0502` | `Halt` -> `0504`.
 */                                                                                                                  // | || [B.3] DOC_DG    ||
#[must_use]                                                                                                          // | || [B.3] MU_DG     ||
pub const fn catalog_diag_for_status(                                                                                // | || [B.3] FN_DG0    ||
    status: CliCatalogStatus, unknown_cmd: bool,                                                                     // | || [B.3] FN_DG1    ||
) -> Option<OmniDiagCode> {                                                                                          // | || [B.3] FN_DG2    ||
    match status {                                                                                                   // | || [B.3] DG_M      ||
        CliCatalogStatus::Proceed => None,                                                                           // | || [B.3] DG_P      ||
        CliCatalogStatus::Await => Some(DIAG_CLI_CATALOG_HELP_TOPIC),                                                // | || [B.3] DG_A      ||
        CliCatalogStatus::Rollback => Some(if unknown_cmd {                                                          // | || [B.3] DG_R0     ||
            DIAG_CLI_CATALOG_UNKNOWN_CMD                                                                             // | || [B.3] DG_R1     ||
        } else {                                                                                                     // | || [B.3] DG_R2     ||
            DIAG_CLI_CATALOG_ARITY_MISMATCH                                                                          // | || [B.3] DG_R3     ||
        }),                                                                                                          // | || [B.3] DG_R4     ||
        CliCatalogStatus::Halt => Some(DIAG_CLI_CATALOG_SELF_AUDIT_HALT),                                            // | || [B.3] DG_H      ||
    }                                                                                                                // | || [B.3] DG_ME     ||
}                                                                                                                    // | || [B.3] FN_DGE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Resolves aliases (`sh`, `adoc`, `make`) and prints aligned help lines automatically.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps command lookup, 23-auditor parity validation, and formatted catalog        : || [B.4] INTERMED  ||
// ||   :   printing cleanly decoupled from POSIX parsing and report formatting.                                        : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9A `rust_body.lib` proving 1:1 `ACTIVE_AUDITORS` (`23`)   : || [B.4] ENGINE    ||
// ||   :   coverage with strict `no_leak=true` separation ahead of Block 4 `A.1..A.5` proof synthesis.                 : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9A Catalog 4x4 DAR | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-9A Catalog 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-9A CLI catalog 4x4 bench verifying 32 commands, 23 auditors & 24 fmt profiles.  | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 7 compile-time calipers pinning Rev 5, `0x01`, `32`/`23`/`24`/`108` & PODs.  | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `catalog_self_audit` verifying unique names, aliases & `23/23` parity.       | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `catalog_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite across lookup, aliases, parity & C.4 commit.  | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `catalog_proof_sheet` (16B POD, 1x eval, earned baton `0x01`).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (I-CLI-0503) | -1:ROLLBACK (E-CLI-0501/0502) | NULL:HALT (E-CLI-0504).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (7 Compile-Time Catalog Calipers) | Z=0 CALIBERS ]--------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 7 compile-time `const _: () = assert!` calipers across counts, baton bit & C-ABI POD sizes.   | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if any auditor count or POD size ever drifts out of parity.           | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` before Block 5 builds `CliCatalogFlightCard`.             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Catalog Count, Baton & POD Layout Calipers ([MIN/REQ]) ]-----------------------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Seven Zero-Cost Compile-Time Calipers ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CLI_CATALOG_INTERFACE_REV == 5 && CLI_CATALOG_BATON_BIT == 0x01);                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(CLI_COMMAND_CATALOG.len() == CLI_REGISTERED_COMMAND_COUNT);                                  // ==| || [A.1] CMD_PIN   ||
const _: () = assert!(auditor_command_count() == CLI_REGISTERED_AUDITOR_COUNT);                                    // ==| || [A.1] AUD_PIN   ||
const _: () = assert!(CLI_REGISTERED_FMT_PROFILES == 28 && CLI_REGISTERED_FMT_TEMPLATES == 128);                   // ==| || [A.1] FMT_PIN   ||
const _: () = assert!(core::mem::size_of::<CliCatalogFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CliCatalogProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CliCatalogStatus::Proceed as i8) == 1 && (CliCatalogStatus::Await as i8) == 0                                   // | || [A.1] T4_POS    ||
        && (CliCatalogStatus::Rollback as i8) == -1 && (CliCatalogStatus::Halt as i8) == -2                          // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Catalog Self-Audit) | Z=0 RUNTIME PROBE ]-----------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `catalog_self_audit` verifying unique names, collision-free aliases & 23/23 auditor coverage.  | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees zero duplicate verbs, zero alias shadowing, and zero dark auditors reach the CLI.        | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive `O(C^2)` verification over `CLI_COMMAND_CATALOG` and `ACTIVE_AUDITORS`.             | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Catalog Uniqueness & 23-Auditor Parity Probe ([MIN/REQ]) ]------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `catalog_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes non-destructive Rung-9A self-audit across all `32` CLI commands and `23` auditors.
 *
 * # Arguments
 * None (inspects [`CLI_COMMAND_CATALOG`] and `ACTIVE_AUDITORS` purely in memory).
 *
 * # Returns
 * `Ok(())` when every command name/alias is non-empty and unique, every active auditor ID is
 * bound `1:1`, and alias canonicalization (`adoc`, `sh`, `makefile`, `fw`, `meta`) holds.
 *
 * # Errors
 * Returns `Err("[E-CLI-0504] cli::catalog self-audit failed: ...")` on any catalog drift.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Failure trips `[E-CLI-0504 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn catalog_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] SELF      ||
    if !has_all_active_auditors() {                                                                                  // | || [A.2] SA_AUD0   ||
        return Err("[E-CLI-0504] cli::catalog self-audit failed: 23-auditor parity drifted");                        // | || [A.2] SA_AUD1   ||
    }                                                                                                                // | || [A.2] SA_AUDE   ||
    for (i, a) in CLI_COMMAND_CATALOG.iter().enumerate() {                                                           // | || [A.2] SA_LP1    ||
        if a.name.is_empty() || a.usage.is_empty() || a.summary.is_empty() {                                         // | || [A.2] SA_EMP0   ||
            return Err("[E-CLI-0504] cli::catalog self-audit failed: empty command field");                          // | || [A.2] SA_EMP1   ||
        }                                                                                                            // | || [A.2] SA_EMPE   ||
        for b in CLI_COMMAND_CATALOG.iter().skip(i + 1) {                                                            // | || [A.2] SA_LP2    ||
            if a.name == b.name || b.aliases.contains(&a.name) || a.aliases.contains(&b.name) {                      // | || [A.2] SA_COL0   ||
                return Err("[E-CLI-0504] cli::catalog self-audit failed: verb/alias clash");                         // | || [A.2] SA_COL1   ||
            }                                                                                                        // | || [A.2] SA_COLE   ||
        }                                                                                                            // | || [A.2] SA_LP2E   ||
    }                                                                                                                // | || [A.2] SA_LP1E   ||
    if canonical_command_name("sh") != Some("shell")                                                                 // | || [A.2] SA_C1     ||
        || canonical_command_name("adoc") != Some("doc")                                                             // | || [A.2] SA_C2     ||
        || canonical_command_name("makefile") != Some("make")                                                        // | || [A.2] SA_C3     ||
        || canonical_command_name("nasm") != Some("asm")                                                             // | || [A.2] SA_C3B    ||
        || canonical_command_name("linker") != Some("ld")                                                            // | || [A.2] SA_C3C    ||
        || canonical_command_name("unit") != Some("systemd")                                                         // | || [A.2] SA_C3D    ||
        || canonical_command_name("yml") != Some("yaml")                                                             // | || [A.2] SA_C3E    ||
        || canonical_command_name("ollama") != Some("modelfile")                                                     // | || [A.2] SA_C3F    ||
        || canonical_command_name("fw") != Some("framework")                                                         // | || [A.2] SA_C4     ||
        || canonical_command_name("meta") != Some("metadata")                                                        // | || [A.2] SA_C5     ||
        || is_registered_command("python-legacy")                                                                    // | || [A.2] SA_C6     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-CLI-0504] cli::catalog self-audit failed: alias lookup drifted");                             // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `catalog_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Halts fail-closed on broken self-audit before Block 5 emits Flight Cards or commits catalog specs.  | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `catalog_self_audit` + `eval_catalog_status` cleanly inside `A.3.1`.                       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `catalog_triad_gate` & O(1) DAR Localization ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `cli::catalog`, returning [`CliCatalogStatus`].
 *
 * # Arguments
 * - `topic`: Optional command token to probe (`None` evaluates full catalog nominal state).
 *
 * # Returns
 * `Halt` (self-audit fail), `Await` (unknown optional help fallback), or `Proceed` (valid).
 *
 * # Panics & Invariants
 * Never panics; runs [`catalog_self_audit`] fail-closed prior to lookup.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit fail -> `[E-CLI-0504]` | unknown help topic -> `[I-CLI-0503]`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn catalog_triad_gate(topic: Option<&str>) -> CliCatalogStatus {                                                 // | || [A.3] TRIAD_FN  ||
    if catalog_self_audit().is_err() { return CliCatalogStatus::Halt; }                                              // | || [A.3] GATE_WIRE ||
    let fallback = topic.is_some_and(|t| !is_registered_command(t));                                                 // | || [A.3] GATE_FB   ||
    eval_catalog_status(CLI_COMMAND_CATALOG.len(), auditor_command_count(), fallback)                              // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=catalog_self_audit@R10 | A.3=catalog_triad_gate@R15 | A.4=unit_suite@R5       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies all 32 commands, 23 auditors, aliases, roster writer, Proof Sheet & C.4 Commit Law.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline CLI Catalog Tests ([STD]) ]---------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_catalog_sec1_always_pass_lookup_and_aliases() {                                                          // | || [A.4] SEC1_PASS ||
        assert_eq!(canonical_command_name("sh"), Some("shell"));                                                     // | || [A.4] T1_1      ||
        assert_eq!(canonical_command_name("adoc"), Some("doc"));                                                     // | || [A.4] T1_2      ||
        assert_eq!(canonical_command_name("fw"), Some("framework"));                                                 // | || [A.4] T1_3      ||
        assert_eq!(canonical_command_name("jsonc"), Some("jsonc"));                                                  // | || [A.4] T1_4      ||
        assert_eq!(canonical_command_name("tape"), Some("tape"));                                                    // | || [A.4] T1_5      ||
        assert_eq!(canonical_command_name("nasm"), Some("asm"));                                                     // | || [A.4] T1_5B     ||
        assert_eq!(canonical_command_name("linker"), Some("ld"));                                                    // | || [A.4] T1_5C     ||
        assert_eq!(canonical_command_name("unit"), Some("systemd"));                                                 // | || [A.4] T1_5D     ||
        assert_eq!(canonical_command_name("yml"), Some("yaml"));                                                     // | || [A.4] T1_5E     ||
        assert_eq!(canonical_command_name("ollama"), Some("modelfile"));                                             // | || [A.4] T1_5F     ||
        let mut buf = Vec::new();                                                                                    // | || [A.4] T1_BUF    ||
        write_command_catalog_lines(&mut buf);                                                                       // | || [A.4] T1_WRT    ||
        assert_eq!(String::from_utf8_lossy(&buf).lines().count(), 37);                                               // | || [A.4] T1_LN     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_catalog_sec2_never_fail_unknown_and_fault_states() {                                                     // | || [A.4] SEC2_FAIL ||
        assert!(!is_registered_command("python-legacy"));                                                            // | || [A.4] T2_1      ||
        assert_eq!(eval_catalog_status(0, 28, false), CliCatalogStatus::Halt);                                       // | || [A.4] T2_2      ||
        assert_eq!(eval_catalog_status(36, 28, false), CliCatalogStatus::Rollback);                                  // | || [A.4] T2_3      ||
        assert_eq!(catalog_triad_gate(Some("bogus")), CliCatalogStatus::Await);                                      // | || [A.4] T2_4      ||
        assert_eq!(                                                                                                  // | || [A.4] T2_5A     ||
            catalog_diag_for_status(CliCatalogStatus::Rollback, true),                                               // | || [A.4] T2_5B     ||
            Some(DIAG_CLI_CATALOG_UNKNOWN_CMD),                                                                      // | || [A.4] T2_5C     ||
        );                                                                                                           // | || [A.4] T2_5E     ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_catalog_sec3_invariants_all_23_auditors_covered() {                                                      // | || [A.4] SEC3_INV  ||
        assert!(catalog_static_proof());                                                                             // | || [A.4] T3_1      ||
        assert_eq!(CLI_COMMAND_CATALOG.len(), 37);                                                                   // | || [A.4] T3_2      ||
        assert_eq!(auditor_command_count(), 28);                                                                     // | || [A.4] T3_3      ||
        assert!(has_all_active_auditors());                                                                          // | || [A.4] T3_4      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_catalog_sec4_emergence_proof_card_and_commit() {                                                         // | || [A.4] SEC4_EMER ||
        let ps = catalog_proof_sheet(None);                                                                          // | || [A.4] T4_PS     ||
        let card = catalog_flight_card(None);                                                                        // | || [A.4] T4_CARD   ||
        assert!(catalog_self_audit().is_ok());                                                                       // | || [A.4] T4_SA     ||
        assert!(is_catalog_ready() && catalog_status() == "READY");                                                  // | || [A.4] T4_RDY    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MSK    ||
        assert_eq!(ps.earned_baton >> 16, CLI_CATALOG_BATON_BIT);                                                    // | || [A.4] T4_BTN    ||
        assert_eq!(project_catalog_rail_label(&card), "CLEAR:PROCEED");                                              // | || [A.4] T4_RL     ||
        assert!(can_commit_catalog(&card));                                                                          // | || [A.4] T4_CMT    ||
        assert_eq!(commit_catalog_baton(&card), Ok(CLI_CATALOG_BATON_BIT));                                          // | || [A.4] T4_OK     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]---------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CliCatalogProofSheet` evaluating A.1..A.4 once (`1x`) & releasing `0x01`.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `catalog_self_audit()` re-runs in Block 5 and feeds Rung-9 hub `0x7F`.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `catalog_static_proof` certifies A.1 at compile time; `catalog_proof_sheet` drives `C.1` in `1x`.   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `catalog_static_proof` & `catalog_proof_sheet` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-9A catalog counts, baton bit & POD sizes (`true`).
 *
 * # Arguments
 * None (zero-argument compile-time axiom predicate).
 *
 * # Returns
 * `true` when Rev 5, baton `0x01`, `32` commands, `23` auditors, `24`/`108` fmt, and 12B/16B PODs
 * all hold simultaneously.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Returning `false` triggers `[E-CLI-0504 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn catalog_static_proof() -> bool {                                                                        // | || [A.5] FN_SP     ||
    CLI_CATALOG_INTERFACE_REV == 5                                                                                   // | || [A.5] SP_1      ||
        && CLI_CATALOG_BATON_BIT == 0x01                                                                             // | || [A.5] SP_2      ||
        && CLI_COMMAND_CATALOG.len() == CLI_REGISTERED_COMMAND_COUNT                                                 // | || [A.5] SP_3      ||
        && auditor_command_count() == CLI_REGISTERED_AUDITOR_COUNT                                                   // | || [A.5] SP_4      ||
        && core::mem::size_of::<CliCatalogFlightCard>() == 12                                                        // | || [A.5] SP_5      ||
        && core::mem::size_of::<CliCatalogProofSheet>() == 16                                                      // ==| || [A.5] SP_6      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`CliCatalogProofSheet`].
 *
 * # Arguments
 * - `topic`: Optional command token to probe (`None` for nominal full catalog verification).
 *
 * # Returns
 * Fixed 16-byte [`CliCatalogProofSheet`] releasing `earned_baton` (`0x01 << 16 | ...`) strictly
 * when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` evaluation (`reserved == 0`).
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `escalation_code = 0` | fault -> `501`, `502`, or `504`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn catalog_proof_sheet(topic: Option<&str>) -> CliCatalogProofSheet {                                            // | || [A.5] FN_PS     ||
    let sec1: i8 = if catalog_static_proof() { 1 } else { -2 };                                                      // | || [A.5] PS_S1     ||
    let sec2: i8 = if catalog_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        let fb = topic.is_some_and(|t| !is_registered_command(t));                                                   // | || [A.5] PS_S3B    ||
        eval_catalog_status(CLI_COMMAND_CATALOG.len(), auditor_command_count(), fb) as i8                            // | || [A.5] PS_S3C    ||
    } else { CliCatalogStatus::Halt as i8 };                                                                         // | || [A.5] PS_S3E    ||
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
    let escalation_code: u16 = if validity > 0 { 0 }                                                                 // | || [A.5] PS_ESC0   ||
        else if sec1 <= 0 || sec2 <= 0 { 504 }                                                                       // | || [A.5] PS_ESC1   ||
        else { 502 };                                                                                                // | || [A.5] PS_ESC    ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CLI_CATALOG_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                // ==| || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    CliCatalogProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code,                                                          // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L3     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms every command, shortcut alias, and help line is spelled and wired right.      : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 7 compile-time calipers, uniqueness/23-auditor parity self-audit, Signal   : || [A.6] INTERMED  ||
// ||   :   Triad, DAR_MAP, 4-section tests, and a 16B `CliCatalogProofSheet` with zero disk I/O.                       : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9A DAR bench releasing baton `0x01` strictly when all 32  : || [A.6] ENGINE    ||
// ||   :   CLI verbs and 23 `ACTIVE_AUDITORS` align 1:1 ahead of Block 5 `C.1` Flight Card & `C.4` Commit Law.         : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=cli | subsystems=3                      : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=7 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `catalog_flight_card`, `is_catalog_ready` & `catalog_status`.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Double-Rail / Tryte5 projectors + 4 safe-stop exit positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CLI_CATALOG_MODULE_ID`, `CLI_CATALOG_SEALED` & A.5 proof ref.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_catalog`, `commit_catalog_baton` & closing contract. | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `catalog_proof_sheet` once (`1x`), builds 12B `CliCatalogFlightCard` & readiness API.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect prevents unverified command catalogs from releasing leaf baton `0x01` upward.       | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `catalog_flight_card`, `is_catalog_ready`, and `catalog_status` inside `C.1.1`.                     | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------  | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`CliCatalogFlightCard`] from Block 4 `A.5` [`catalog_proof_sheet`].
 *
 * # Arguments
 * - `topic`: Optional command token to evaluate (`None` probes full nominal catalog state).
 *
 * # Returns
 * Fixed 12-byte [`CliCatalogFlightCard`] packing `command_count`, `auditor_count`, `macro_cpi`,
 * `micro_si`, `leaf_bit` (`0x01` or `0x00`), and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; evaluates Block 4 criteria strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Ready -> `leaf_bit = 0x01` (`Tryte5 246/0xF6 Proceed` or `245/0xF5 Await`).
 * - Fault -> `leaf_bit = 0x00` (`[E-CLI-0501..0504]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn catalog_flight_card(topic: Option<&str>) -> CliCatalogFlightCard {                                            // | || [C.1] FN_FC     ||
    let ps = catalog_proof_sheet(topic);                                                                             // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    CliCatalogFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        command_count: CLI_COMMAND_CATALOG.len() as u32,                                                             // | || [C.1] FC_CMD    ||
        auditor_count: auditor_command_count() as u32,                                                               // | || [C.1] FC_AUD    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        leaf_bit: if ready { CLI_CATALOG_BATON_BIT as u8 } else { 0x00 },                                            // | || [C.1] FC_BIT    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `cli::catalog` earns leaf baton `0x01` via [`catalog_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None (evaluates nominal `catalog_proof_sheet(None)` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/0xF6 Proceed` | `false` -> `[E-CLI-0504 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_catalog_ready() -> bool {                                                                                  // | || [C.1] FN_RDY    ||
    catalog_proof_sheet(None).earned_baton != 0                                                                      // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-9A catalog health checks.
 *
 * # Arguments
 * None (inspects [`is_catalog_ready`]).
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `Tryte5 246` | `"UNAVAILABLE"` -> `[E-CLI-0504 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn catalog_status() -> &'static str {                                                                            // | || [C.1] FN_STS    ||
    if is_catalog_ready() { "READY" } else { "UNAVAILABLE" }                                                         // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CliCatalogFlightCard` onto 4 safe-stop T4 positions and Tryte5 sentinel octets.           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping ensures catalog count or alias drift surfaces immediately without silent masking.     | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors `project_catalog_rail_label` & `project_catalog_tryte5` in `C.2.1`.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( All 32 CLI commands, 23 auditors & 24 fmt profiles aligned 1:1; baton 0x01 earned ) | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Optional unknown help topic falls back calmly to general usage overview )           | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Unknown verb lookup or catalog count mismatch -> Closing <-- Audit localization )   | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static caliper or `catalog_self_audit()` tripwire locks Rung-9A closed )            | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CliCatalogFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliCatalogFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `[E-CLI-0504]` | `"THROW:ROLLBACK"` -> `[E-CLI-0501..0502]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_catalog_rail_label(card: &CliCatalogFlightCard) -> &'static str {                               // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliCatalogStatus::Halt as i8) {                                      // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CliCatalogStatus::Rollback as i8) {                                                  // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CliCatalogStatus::Await as i8) {                                                     // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CliCatalogFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=249`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliCatalogFlightCard`].
 *
 * # Returns
 * Raw Tryte5 sentinel byte: `243` (`Halt`), `249` (`TrapBounds`), `245` (`Await`), or `246`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); mirrors `project_catalog_rail_label` precedence.
 *
 * # Diagnostic & DAR Codes
 * - `246` Proceed | `245` `[I-CLI-0503]` | `249` `[E-CLI-0502]` | `243` `[E-CLI-0504]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_catalog_tryte5(card: &CliCatalogFlightCard) -> u8 {                                             // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliCatalogStatus::Halt as i8) {                                      // | || [C.2] PT5_H     ||
        243                                                                                                          // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (CliCatalogStatus::Rollback as i8) {                                                  // | || [C.2] PT5_R     ||
        249                                                                                                          // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (CliCatalogStatus::Await as i8) {                                                     // | || [C.2] PT5_A     ||
        245                                                                                                          // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        246                                                                                                        // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLI_CATALOG_MODULE_ID` matching Block 1 `@id` and `CLI_CATALOG_SEALED = 1` joint baton.  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rung-9 hub `cli/mod.rs` an O(1) compile-time baton and unique telemetry identity string.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII module identifier verified by [`can_commit_catalog`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLI-0504 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CLI_CATALOG_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.catalog";                           // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `cli::catalog` (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` for O(1) compile-time checks by `cli/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-0504 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLI_CATALOG_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_catalog` & `commit_catalog_baton`) + contract.  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-9A baton `0x01` ONLY on verified `+1:PROCEED` or `0:AWAIT` with clean Flight Card.    | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_catalog` checks POD pins in `const fn`; `commit_catalog_baton` returns `Result`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliCatalogFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLI_CATALOG_SEALED == 1`, `leaf_bit == 0x01`, counts match `32`/`23`,
 * `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); refuses `-1:ROLLBACK` and `NULL:HALT` cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/245` | `false` -> `[E-CLI-0502]` / `[E-CLI-0504]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_catalog(card: &CliCatalogFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    CLI_CATALOG_SEALED == 1                                                                                          // | || [C.4] CAN_SLD   ||
        && !CLI_CATALOG_MODULE_ID.is_empty()                                                                         // | || [C.4] CAN_ID    ||
        && card.leaf_bit == (CLI_CATALOG_BATON_BIT as u8)                                                            // | || [C.4] CAN_BTN   ||
        && card.command_count == (CLI_REGISTERED_COMMAND_COUNT as u32)                                               // | || [C.4] CAN_CMD   ||
        && card.auditor_count == (CLI_REGISTERED_AUDITOR_COUNT as u32)                                               // | || [C.4] CAN_AUD   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (CliCatalogStatus::Await as i8)                                                          // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_catalog`] before releasing Rung-9A baton `0x01`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliCatalogFlightCard`].
 *
 * # Returns
 * `Ok(CLI_CATALOG_BATON_BIT)` (`0x01`) strictly when [`can_commit_catalog`] returns `true`.
 *
 * # Errors
 * Returns `Err(CliCatalogStatus::Halt)` (`[E-CLI-0504]`) or `Err(CliCatalogStatus::Rollback)`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject commit boundary.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x01)` -> `Tryte5 246/245` | `Err(Rollback)` -> `E-CLI-0502` | `Err(Halt)` -> `E-CLI-0504`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_catalog_baton(card: &CliCatalogFlightCard) -> Result<u32, CliCatalogStatus> {                    // | || [C.4] FN_CMT    ||
    if !can_commit_catalog(card) {                                                                                   // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (CliCatalogStatus::Halt as i8) {                                  // | || [C.4] CMT_H     ||
            return Err(CliCatalogStatus::Halt);                                                                      // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(CliCatalogStatus::Rollback);                                                                      // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CLI_CATALOG_BATON_BIT)                                                                                      // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Guarantees every `omnicheck` command and alias shown in help exists and matches truth. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `catalog_flight_card`, `is_catalog_ready`, `CLI_CATALOG_MODULE_ID`,    : || [C.5] INTERMED  ||
// ||   :   and `CLI_CATALOG_SEALED = 1` cleanly into Rung-9 hub `cli/mod.rs` with zero test or upstream leakage.       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9A Block 5 port certifying 32 commands, 23 auditors, and  : || [C.5] ENGINE    ||
// ||   :   24 fmt profiles via 12B Flight Card, `commit_catalog_baton` (`0x01`), and derived ALGO-02 V2 3rd key.       : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 32 commands & 23 auditors align 1:1; 12B Flight Card commits `0x01`.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Unknown optional help topic falls back calmly to general usage overview.   : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit <-- Body isolates bad verb or count drift.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or failed self-audit locks Rung-9A catalog closed.          : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 1 Kings 4:27 (open:WEB) [C36.124[000+0]]                                                 : || [C.5] 3RD_KEY   ||
// ||   :   "Those officers provided food for king Solomon, and for all who came to king Solomon's                      : || [C.5] 3RD_TXT   ||
// ||   :   table, every man in his month; they let nothing be lacking."                                                : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
