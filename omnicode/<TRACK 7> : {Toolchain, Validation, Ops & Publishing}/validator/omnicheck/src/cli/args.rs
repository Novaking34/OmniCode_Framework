// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung-9B POSIX CLI Argument Parser Leaf   | [Z:+1] META   || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/cli/args.rs                                                              | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.cli.args                                                     | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 9B - Zero-Dep POSIX CLI Flag, Scope & Subcommand Argument Parser (`0x02`)           | || [M.2] LAYER     ||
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
// || | @role          Parse POSIX Flags, Scopes & All 23-Auditor + Fmt + Seal Subcommands Deterministically (`0x02`)   | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-9B POSIX CLI Parser Leaf)                    | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(A) single-pass deterministic scan over CLI argument vector length A                            | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 Subcommand | IDEAL=23 Auditors + Tools | MAX=Arbitrary POSIX argv         | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:rust_metadata.lib schema_tier:standard                                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: cli/mod.rs | peers: catalog, bundles, render, seal_cmd, dispatch, toolchain              | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Zero external CLI crates (strict `std`-only POSIX parser supporting `--`, `-vs`, `--k=v`).    | || [M.6] INVAR 2   ||
// || |                3. Rejects unknown `-*` flags and invalid arity fail-closed with coded `DIAG_CLI_ARGS_*` tags.   | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Genesis 50:16                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And they sent a messenger unto Joseph, saying, Thy father did command before he died, saying,"             : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Proverbs 4:20                                                                                  : || [Z:-1] WEB (+1) ||
// ||   :   "My son, attend to my words. Turn your ear to my sayings."                                                  : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C6.64[-+0-0]] (Genesis 50:16) | [C67.229[++000]] (Proverbs 4:20) dual-witness coordinates     : || [Z:-1] ANCHOR   ||
// ||   : @principle     Strict POSIX argument scanning parses every verb and flag honestly while failing fast on drift : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:bb80df3aa0dc746ed98c1dfb:d37ad1b60c635f7ac8c2b9dcdcf6356c7e68ff74a28162db      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Reads flags like `-v`, `--json`, `--scope block`, and subcommands (`shell`, `json`,  : || [M.8] HUMAN     ||
// ||   :     `omni`, `tape`, `framework`, `metadata..closing`) cleanly and explains typos right away.                  : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Defines `OutputFormat`, `GlobalOpts`, `FrameworkBlockKind`, `CheckCmd`,        : || [M.8] INTERMED  ||
// ||   :     `FmtCmd`, `SealCmd`, `CheckInvocation`, `CliError`, and pure `parse_check_args` without touching disk.    : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9B POSIX parser (`0x02`, `DIAG_CLI_ARGS_0101..0104`)    : || [M.8] ENGINE    ||
// ||   :     exposing full 23-auditor CLI range with 12B FlightCard, 16B ProofSheet & C.4 commit gates.                : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-9B POSIX parser ontology, and ALGO-02 witness locked; yielding Static Hemisphere X.            : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rung-9B POSIX CLI Parser Ontology | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 Commands & PODs | O.5 Model | O.6 Gate   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-9B POSIX Parser Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Zero-dep POSIX CLI option, scope, subcommand & DAR error intake (`0x02`).         | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` parser doc + `E-CLI-0101..0104` DAR codes.      | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall      : `std` + `core::ScopeMode`, `fmt::FmtMode` & `error::DIAG_CLI_ARGS`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable ABI Pins   : Rev 5, baton `0x02`, binary names, version & POSIX exits `0..2`.    | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     CLI Types & PODs     : `OutputFormat`, `GlobalOpts`, `CheckCmd`, `CliError` & 12B/16B PODs.| || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-9B Parser Anchor | Z=0 THRESHOLD ]-----------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Declares closed `/*! ... */` module rustdoc binding Rung-9B POSIX parsing to `E-CLI-0101..0104`.    | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates pure zero-I/O argv parsing cleanly from filesystem bundling and auditor dispatch.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closes `/*! ... */` strictly before `// | ||` rails so rustdoc output stays completely clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A POSIX Parser Rustdoc ([MIN/REQ]) ]------------------------------------------------  | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & DAR Contract ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 9B zero-dependency POSIX CLI flag, scope, and 23-auditor subcommand parser (`0x02`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0101 | Tryte5 244/0xF4 Rollback | -1:ROLLBACK]`: Unknown CLI option or subcommand.
 * - `[E-CLI-0102 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Missing operand or bad arity.
 * - `[E-CLI-0103 | Tryte5 249/0xF9 TrapBounds | -1:ROLLBACK]`: Invalid option value or cube coord.
 * - `[E-CLI-0104 | Tryte5 243/0xF3 Halt     | NULL:HALT ]`: `cli::args` self-audit tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Reads flags like `-v`, `--json`, `--scope block`, and subcommands cleanly with helpful errors.
 *
 * # For Systems Programmers & Engine Architects
 * Pure deterministic `O(A)` POSIX scanner emitting `CheckInvocation` and coded `CliError`.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Std-Only Zero-Dep Import Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::{fmt, path}`, `core::ScopeMode`, `fmt::FmtMode`, `error` & `catalog` only.             | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero external CLI parser crates guarantees reproducible offline builds across Mode A and Mode B.    | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports `DIAG_CLI_ARGS_*` presets and re-exports `FmtMode` cleanly inside `O.2.1`.                  | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Downward Crate Imports ([MIN/REQ]) ]-------------------------------------------  | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Core, Formatter, Error & Catalog Seams ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::fmt;                                                                                                        // | || [O.2] IMP_FMT   ||
use std::path::PathBuf;                                                                                              // | || [O.2] IMP_PATH  ||
use super::catalog::canonical_command_name;                                                                          // | || [O.2] IMP_CAT   ||
use crate::core::ScopeMode;                                                                                          // | || [O.2] IMP_SCP   ||
use crate::error::{                                                                                                  // | || [O.2] IMP_ERR0  ||
    DIAG_CLI_ARGS_BAD_ARITY, DIAG_CLI_ARGS_BAD_VALUE, DIAG_CLI_ARGS_SELF_AUDIT_HALT,                                 // | || [O.2] IMP_ERR1  ||
    DIAG_CLI_ARGS_UNKNOWN_FLAG, OmniDiagCode,                                                                        // | || [O.2] IMP_ERR2  ||
};                                                                                                                   // | || [O.2] IMP_ERRE  ||
pub use crate::fmt::FmtMode;                                                                                         // | || [O.2] REX_FMD   ||
use crate::fmt::{DEFAULT_FMT_TOLERANCE, parse_tolerance_value};                                                      // | || [O.2] IMP_TOL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Rung-9B ABI, Identity & Exit-Code Pins | Z=0 PINS ]------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x02`, `omnicheck`/`omnitool` names, version & POSIX exit codes `0`/`1`/`2`.    | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Shell scripts, Makefiles, and `infra/omni` rely on exact immutable POSIX exit status semantics.     | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Pinned statically in Block 4 `A.1` const assertions ahead of Block 3 parsing logic.                 | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Binary Identities & POSIX Exit Constants ([MIN/REQ]) ]----------------------------------  | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Leaf Baton `0x02`, Names & Exit Codes ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Rung-9B CLI argument parser ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Pinned strictly to `5` and verified statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Revision drift trips `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_IREV  ||
pub const CLI_ARGS_INTERFACE_REV: u32 = 5;                                                                         // ==| || [PIN] REV=5     ||
/**
 * Legacy compatibility alias for [`CLI_ARGS_INTERFACE_REV`] (`Rev 5`).
 *
 * # Value & Invariants
 * Strictly equal to `CLI_ARGS_INTERFACE_REV` (`5`).
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLI_ARGS_REV: u32 = CLI_ARGS_INTERFACE_REV;                                                              // ==| || [PIN] AREV=5    ||
/**
 * Rung-9B earned leaf baton bit assigned to `cli::args` (`0x02`).
 *
 * # Value & Invariants
 * Disjoint bit `1` rolled into Rung-9 hub mask `0x7F -> 0x0800`.
 *
 * # Diagnostic & DAR Codes
 * Missing bit routes Rung-9 hub to `[E-CLI-0803 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const CLI_ARGS_BATON_BIT: u32 = 0x02;                                                                          // ==| || [PIN] BIT=0x02  ||
/**
 * Standalone validator executable name (`"omnicheck"`).
 *
 * # Value & Invariants
 * Non-empty 7-bit ASCII binary name matching `Cargo.toml` `[[bin]]`.
 *
 * # Diagnostic & DAR Codes
 * Identity drift fails `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_BIN   ||
pub const BINARY_NAME: &str = "omnicheck";                                                                           // | || [PIN] BIN_NM    ||
/**
 * Unified Track 7 chain executable name (`"omnitool"`).
 *
 * # Value & Invariants
 * Non-empty 7-bit ASCII binary name matching `Cargo.toml` `[[bin]]`.
 *
 * # Diagnostic & DAR Codes
 * Identity drift fails `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_TBIN  ||
pub const TOOLCHAIN_BINARY_NAME: &str = "omnitool";                                                                  // | || [PIN] TBIN_NM   ||
/**
 * Workspace package version string injected at compile time from `Cargo.toml`.
 *
 * # Value & Invariants
 * Non-empty SemVer token matching `CARGO_PKG_VERSION`.
 *
 * # Diagnostic & DAR Codes
 * Empty version string fails `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_VER   ||
pub const BINARY_VERSION: &str = env!("CARGO_PKG_VERSION");                                                          // | || [PIN] PKG_VER   ||
/**
 * POSIX exit code for clean `+1:PROCEED` outcomes (`0`).
 *
 * # Value & Invariants
 * Strictly `0` (`EXIT_PROCEED < EXIT_ROLLBACK < EXIT_USAGE`).
 *
 * # Diagnostic & DAR Codes
 * Corresponds to `[T-CLI-1001 | Tryte5 246/0xF6 Proceed]`.
 */                                                                                                                  // | || [O.3] DOC_EX0   ||
pub const EXIT_PROCEED: u8 = 0;                                                                                      // | || [PIN] EXIT_0    ||
/**
 * POSIX exit code for `-1:ROLLBACK`, `0:AWAIT`, `NULL:HALT`, or strict warnings (`1`).
 *
 * # Value & Invariants
 * Strictly `1` (`EXIT_PROCEED < EXIT_ROLLBACK < EXIT_USAGE`).
 *
 * # Diagnostic & DAR Codes
 * Corresponds to `[E-CLI-1003 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [O.3] DOC_EX1   ||
pub const EXIT_ROLLBACK: u8 = 1;                                                                                     // | || [PIN] EXIT_1    ||
/**
 * POSIX exit code for malformed CLI syntax, unknown flags, or invalid arity (`2`).
 *
 * # Value & Invariants
 * Strictly `2` (`EXIT_PROCEED < EXIT_ROLLBACK < EXIT_USAGE`).
 *
 * # Diagnostic & DAR Codes
 * Corresponds to `[E-CLI-0101..0103]` and `[E-CLI-1002 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.3] DOC_EX2   ||
pub const EXIT_USAGE: u8 = 2;                                                                                        // | || [PIN] EXIT_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: CLI Option Structs, Full 23-Auditor CheckCmd & C-ABI PODs | Z=0 ONTOLOGY ]-----------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `OutputFormat`, `GlobalOpts`, `FrameworkBlockKind`, `CheckCmd`, `FmtCmd`, `SealCmd` & PODs. | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Exposes all 23 active auditors, `auditors`, `framework`, `metadata..closing`, `fmt` & `seal` types. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 declares CLI value types & coded `CliError`; O.4.2 defines Status, 12B Card & 16B Proof PODs. | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Global Options, Subcommand Payloads & Coded CliError ([MIN/REQ]) ]--------------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: `OutputFormat`, `GlobalOpts`, `FrameworkBlockKind` & `CheckCmd` ] - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Diagnostic output rendering mode selected via `-f` / `--format`.
 *
 * # Variants
 * - `Text`: Human-friendly multi-line output with cards, notes, and optional `[TRACE]` lines.
 * - `Compact`: Single summary footer line alongside blocking errors/warnings.
 * - `Json`: Deterministic single-line 7-bit ASCII JSON payload.
 *
 * # Diagnostic & DAR Codes
 * Invalid format tokens fail with `[E-CLI-0103 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.4] DOC_OF    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]                                                                // | || [O.4] OF_DRV    ||
pub enum OutputFormat {                                                                                              // | || [O.4] OF_DEF    ||
    /** Human-friendly multi-line output with optional cards and `[TRACE]` lines. */                                 // | || [O.4] OF_D1     ||
    #[default]                                                                                                       // | || [O.4] OF_DFL    ||
    Text,                                                                                                            // | || [O.4] OF_V1     ||
    /** Single summary footer line alongside any blocking errors. */                                                 // | || [O.4] OF_D2     ||
    Compact,                                                                                                         // | || [O.4] OF_V2     ||
    /** Machine-readable deterministic single-line 7-bit ASCII JSON document. */                                     // | || [O.4] OF_D3     ||
    Json,                                                                                                            // | || [O.4] OF_V3     ||
}                                                                                                                  // ==| || [O.4] OF_END    ||
/**
 * Shared global CLI options accepted before or after subcommands until `--`.
 *
 * # Fields
 * - `verbose`: Emit per-file `[TRACE]` provenance lines (`-v` / `--verbose`).
 * - `quiet`: Suppress `[INFO]` notes, cards, and non-strict `[WARN]` noise (`-q` / `--quiet`).
 * - `strict`: Promote warnings to `-1:ROLLBACK` (`-s` / `--strict`).
 * - `no_tools`: Skip external subprocess compilers (`asciidoctor`, `gcc`/`g++`).
 * - `rules_dir`: Explicit rules directory overriding `validator/rules/` discovery.
 * - `format`: Output renderer (`Text`, `Compact`, or `Json`).
 * - `scope`: Audit granularity (`Auto`, `Whole`, or `Block`).
 *
 * # Diagnostic & DAR Codes
 * Bad `--scope` or `--format` values trip `[E-CLI-0103 | Tryte5 249/0xF9 TrapBounds]`.
 */                                                                                                                  // | || [O.4] DOC_GO    ||
#[derive(Debug, Clone, PartialEq, Eq, Default)]                                                                      // | || [O.4] GO_DRV    ||
pub struct GlobalOpts {                                                                                              // | || [O.4] GO_DEF    ||
    /** Emit per-file `[TRACE]` provenance diagnostics (`-v` / `--verbose`). */                                      // | || [O.4] GO_D1     ||
    pub verbose: bool,                                                                                               // | || [O.4] GO_V1     ||
    /** Suppress `[INFO]` banners, cards, and non-strict `[WARN]` noise (`-q` / `--quiet`). */                       // | || [O.4] GO_D2     ||
    pub quiet: bool,                                                                                                 // | || [O.4] GO_V2     ||
    /** Treat warnings as blocking `-1:ROLLBACK` errors (`-s` / `--strict`). */                                      // | || [O.4] GO_D3     ||
    pub strict: bool,                                                                                                // | || [O.4] GO_V3     ||
    /** Skip external subprocess compilers such as `asciidoctor` and `gcc`/`g++`. */                                 // | || [O.4] GO_D4     ||
    pub no_tools: bool,                                                                                              // | || [O.4] GO_V4     ||
    /** Explicit rule directory overriding default `validator/rules/` discovery. */                                  // | || [O.4] GO_D5     ||
    pub rules_dir: Option<PathBuf>,                                                                                  // | || [O.4] GO_V5     ||
    /** Output rendering mode (`Text`, `Compact`, or `Json`). */                                                     // | || [O.4] GO_D6     ||
    pub format: OutputFormat,                                                                                        // | || [O.4] GO_V6     ||
    /** Audit granularity (`Auto`, `Whole`, or `Block` via `--block`/`--scope`). */                                  // | || [O.4] GO_D7     ||
    pub scope: ScopeMode,                                                                                            // | || [O.4] GO_V7     ||
}                                                                                                                  // ==| || [O.4] GO_END    ||
/**
 * Selector identifying one of the 5 Universal Block capsules for direct CLI auditing.
 *
 * # Variants
 * - `Metadata`: Block 1 Metadata Vault capsule (`metadata` / `meta`).
 * - `Opening`: Block 2 Opening chambers capsule (`opening` / `open`).
 * - `Body`: Block 3 Body rooms capsule (`body`).
 * - `Audit`: Block 4 4x4 proof bench capsule (`audit`).
 * - `Closing`: Block 5 Closing port capsule (`closing` / `close`).
 *
 * # Diagnostic & DAR Codes
 * Dispatches directly to `crate::auditors::{metadata,opening,body,audit,closing}`.
 */                                                                                                                  // | || [O.4] DOC_FBK   ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] FBK_DRV   ||
pub enum FrameworkBlockKind {                                                                                        // | || [O.4] FBK_DEF   ||
    /** Block 1 Metadata Vault capsule (`metadata` / `meta`). */                                                     // | || [O.4] FBK_D1    ||
    Metadata,                                                                                                        // | || [O.4] FBK_V1    ||
    /** Block 2 Opening chambers capsule (`opening` / `open`). */                                                    // | || [O.4] FBK_D2    ||
    Opening,                                                                                                         // | || [O.4] FBK_V2    ||
    /** Block 3 Body rooms capsule (`body`). */                                                                      // | || [O.4] FBK_D3    ||
    Body,                                                                                                            // | || [O.4] FBK_V3    ||
    /** Block 4 Audit 4x4 bench capsule (`audit`). */                                                                // | || [O.4] FBK_D4    ||
    Audit,                                                                                                           // | || [O.4] FBK_V4    ||
    /** Block 5 Closing port capsule (`closing` / `close`). */                                                       // | || [O.4] FBK_D5    ||
    Closing,                                                                                                         // | || [O.4] FBK_V5    ||
}                                                                                                                  // ==| || [O.4] FBK_END   ||
/**
 * Complete subcommand payload enum supported by standalone `omnicheck` (`32` CLI verbs).
 *
 * # Variants
 * Covers system (`Status`, `SelfAudit`, `Auditors`, `Version`, `Help`), tooling (`Rules`, `Fmt`,
 * `Seal`), all `11` traditional language auditors (`Doc..Go` incl. `Shell`, `Json`, `Jsonc`), all
 * `6` OmniCode format auditors (`Tablet..OmniTape` incl. `Tape`), unified `Framework` plus
 * single-block `Block(FrameworkBlockKind)`, and whole-Track `Track`.
 *
 * # Diagnostic & DAR Codes
 * Unknown subcommands fail `[E-CLI-0101]`; bad operand counts fail `[E-CLI-0102]`.
 */                                                                                                                  // | || [O.4] DOC_CMD   ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] CMD_DRV   ||
pub enum CheckCmd {                                                                                                  // | || [O.4] CMD_DEF   ||
    /** Run full crate self-audit + disk rule parity + print telemetry card. */                                      // | || [O.4] C_D01     ||
    Status,                                                                                                          // | || [O.4] C_V01     ||
    /** Run full crate self-audit + disk rule parity without card banner. */                                         // | || [O.4] C_D02     ||
    SelfAudit,                                                                                                       // | || [O.4] C_V02     ||
    /** List all 23 registered auditor capsules and 24 Option A fmt profiles. */                                     // | || [O.4] C_D03     ||
    Auditors,                                                                                                        // | || [O.4] C_V03     ||
    /** Inspect and verify `structural_rulers.{toml,tablet}` & `language_policies`. */                               // | || [O.4] C_D04     ||
    Rules {                                                                                                          // | || [O.4] C_V04     ||
        /** Optional explicit rules directory. */                                                                    // | || [O.4] C_F04     ||
        dir: Option<PathBuf>,                                                                                        // | || [O.4] C_P04     ||
    },                                                                                                               // | || [O.4] C_E04     ||
    /** Audit one or more AsciiDoc documents (`doc` / `adoc`). */                                                    // | || [O.4] C_D05     ||
    Doc {                                                                                                            // | || [O.4] C_V05     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F05     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P05     ||
    },                                                                                                               // | || [O.4] C_E05     ||
    /** Audit one or more Markdown documents (`md`). */                                                              // | || [O.4] C_D06     ||
    Md {                                                                                                             // | || [O.4] C_V06     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F06     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P06     ||
    },                                                                                                               // | || [O.4] C_E06     ||
    /** Audit one or more TOML manifests or data contracts (`toml`). */                                              // | || [O.4] C_D07     ||
    Toml {                                                                                                           // | || [O.4] C_V07     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F07     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P07     ||
    },                                                                                                               // | || [O.4] C_E07     ||
    /** Audit one or more CMake orchestrators or module scripts (`cmake`). */                                        // | || [O.4] C_D08     ||
    Cmake {                                                                                                          // | || [O.4] C_V08     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F08     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P08     ||
    },                                                                                                               // | || [O.4] C_E08     ||
    /** Audit one or more GNU Makefiles (`make` / `makefile`). */                                                    // | || [O.4] C_D09     ||
    Make {                                                                                                           // | || [O.4] C_V09     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F09     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P09     ||
    },                                                                                                               // | || [O.4] C_E09     ||
    /** Audit one or more POSIX/Bash scripts or runners (`shell` / `sh`). */                                         // | || [O.4] C_D10     ||
    Shell {                                                                                                          // | || [O.4] C_V10     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F10     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P10     ||
    },                                                                                                               // | || [O.4] C_E10     ||
    /** Audit one or more strict RFC-8259 JSON containers (`json`). */                                               // | || [O.4] C_D11     ||
    Json {                                                                                                           // | || [O.4] C_V11     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F11     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P11     ||
    },                                                                                                               // | || [O.4] C_E11     ||
    /** Audit one or more JSONC configuration containers (`jsonc`). */                                               // | || [O.4] C_D12     ||
    Jsonc {                                                                                                          // | || [O.4] C_V12     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F12     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P12     ||
    },                                                                                                               // | || [O.4] C_E12     ||
    /** Audit one or more 100/143-column geometric `.tablet` vaults (`tablet`). */                                   // | || [O.4] C_D13     ||
    Tablet {                                                                                                         // | || [O.4] C_V13     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F13     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P13     ||
    },                                                                                                               // | || [O.4] C_E13     ||
    /** Audit one or more 80/143-column architectural `.frame` envelopes (`frame`). */                               // | || [O.4] C_D14     ||
    Frame {                                                                                                          // | || [O.4] C_V14     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F14     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P14     ||
    },                                                                                                               // | || [O.4] C_E14     ||
    /** Audit one or more working `.slate` build and config rosters (`slate`). */                                    // | || [O.4] C_D15     ||
    Slate {                                                                                                          // | || [O.4] C_V15     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F15     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P15     ||
    },                                                                                                               // | || [O.4] C_E15     ||
    /** Audit one or more Rust source files (`rust`). */                                                             // | || [O.4] C_D16     ||
    Rust {                                                                                                           // | || [O.4] C_V16     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F16     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P16     ||
    },                                                                                                               // | || [O.4] C_E16     ||
    /** Audit one or more C/C++/ASM header or source files (`c`). */                                                 // | || [O.4] C_D17     ||
    C {                                                                                                              // | || [O.4] C_V17     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F17     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P17     ||
    },                                                                                                               // | || [O.4] C_E17     ||
    /** Audit one or more Go source files or `go.mod` manifests (`go`). */                                           // | || [O.4] C_D18     ||
    Go {                                                                                                             // | || [O.4] C_V18     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F18     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P18     ||
    },                                                                                                               // | || [O.4] C_E18     ||
    /** Audit one or more NASM (`.asm`/`.nasm`/`.inc`) or GNU GAS (`.s`/`.S`) files (`asm`). */                      // | || [O.4] C_D18B    ||
    Asm {                                                                                                            // | || [O.4] C_V18B    ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F18B    ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P18B    ||
    },                                                                                                               // | || [O.4] C_E18B    ||
    /** Audit one or more GNU `ld`/LLVM `lld` linker scripts (`.ld`/`.lds`) (`ld`). */                               // | || [O.4] C_D18C    ||
    Ld {                                                                                                             // | || [O.4] C_V18C    ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F18C    ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P18C    ||
    },                                                                                                               // | || [O.4] C_E18C    ||
    /** Audit one or more systemd unit files (`.service`/`.timer`/..) (`systemd`). */                                // | || [O.4] C_D18D    ||
    Systemd {                                                                                                        // | || [O.4] C_V18D    ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F18D    ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P18D    ||
    },                                                                                                               // | || [O.4] C_E18D    ||
    /** Audit one or more YAML 1.2 files (`.yaml`/`.yml`) (`yaml`). */                                               // | || [O.4] C_D18E    ||
    Yaml {                                                                                                           // | || [O.4] C_V18E    ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F18E    ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P18E    ||
    },                                                                                                               // | || [O.4] C_E18E    ||
    /** Audit one or more Ollama Modelfiles (`Modelfile*`/`.modelfile`) (`modelfile`). */                            // | || [O.4] C_D18F    ||
    Modelfile {                                                                                                      // | || [O.4] C_V18F    ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F18F    ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P18F    ||
    },                                                                                                               // | || [O.4] C_E18F    ||
    /** Audit one or more `.omni` files (or paired `.omni`/`.tape` bundles) (`omni`). */                             // | || [O.4] C_D19     ||
    Omni {                                                                                                           // | || [O.4] C_V19     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F19     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P19     ||
    },                                                                                                               // | || [O.4] C_E19     ||
    /** Audit one or more passive `.tape` linear streams (`tape`). */                                                // | || [O.4] C_D20     ||
    Tape {                                                                                                           // | || [O.4] C_V20     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F20     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P20     ||
    },                                                                                                               // | || [O.4] C_E20     ||
    /** Audit one or more paired `.omni`/`.tape` W^X bridge specs (`omni-tape`). */                                  // | || [O.4] C_D21     ||
    OmniTape {                                                                                                       // | || [O.4] C_V21     ||
        /** File or directory bundle paths to audit. */                                                              // | || [O.4] C_F21     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P21     ||
    },                                                                                                               // | || [O.4] C_E21     ||
    /** Evaluate all five Universal 5-Block framework capsules (`framework` / `fw`). */                              // | || [O.4] C_D22     ||
    Framework {                                                                                                      // | || [O.4] C_V22     ||
        /** File or directory bundle paths to evaluate across Blocks 1..5. */                                        // | || [O.4] C_F22     ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P22     ||
    },                                                                                                               // | || [O.4] C_E22     ||
    /** Evaluate one targeted Universal Block capsule (`metadata..closing`). */                                      // | || [O.4] C_D23     ||
    Block {                                                                                                          // | || [O.4] C_V23     ||
        /** Targeted Block 1..5 capsule selector. */                                                                 // | || [O.4] C_F23A    ||
        kind: FrameworkBlockKind,                                                                                    // | || [O.4] C_P23A    ||
        /** File or directory bundle paths to inspect. */                                                            // | || [O.4] C_F23B    ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] C_P23B    ||
    },                                                                                                               // | || [O.4] C_E23     ||
    /** Audit an entire Track directory driven by its `track.toml` contract (`track`). */                            // | || [O.4] C_D24     ||
    Track {                                                                                                          // | || [O.4] C_V24     ||
        /** Root directory of the target Track. */                                                                   // | || [O.4] C_F24     ||
        dir: PathBuf,                                                                                                // | || [O.4] C_P24     ||
    },                                                                                                               // | || [O.4] C_E24     ||
    /** Format or verify Option A (`143`-col) Sovereign Vault spacing safely (`fmt`). */                             // | || [O.4] C_D25     ||
    Fmt(FmtCmd),                                                                                                     // | || [O.4] C_V25     ||
    /** Study Track 3 Scripture, mint ALGO-02 seals, or verify contracts (`seal`). */                                // | || [O.4] C_D26     ||
    Seal(SealCmd),                                                                                                   // | || [O.4] C_V26     ||
    /** Display `omnicheck` version and Rev 5 identity (`version`). */                                               // | || [O.4] C_D27     ||
    Version,                                                                                                         // | || [O.4] C_V27     ||
    /** Display top-level or subcommand-specific CLI help (`help`). */                                               // | || [O.4] C_D28     ||
    Help {                                                                                                           // | || [O.4] C_V28     ||
        /** Optional subcommand name requested alongside `-h` / `help`. */                                           // | || [O.4] C_F28     ||
        topic: Option<String>,                                                                                       // | || [O.4] C_P28     ||
    },                                                                                                               // | || [O.4] C_E28     ||
}                                                                                                                  // ==| || [O.4] CMD_END   ||
/**
 * Parsed options and file operands for `omnicheck fmt` / `omnitool fmt`.
 *
 * # Fields
 * - `mode`: Formatting action (`Check`, `Diff`, or `Write`).
 * - `tolerance`: Horizontal column repair tolerance around `143` (`1..=24`).
 * - `templates_dir`: Optional explicit disk templates directory override.
 * - `paths`: File or directory bundle operands to inspect or repair.
 *
 * # Diagnostic & DAR Codes
 * Invalid tolerance or missing paths fail `[E-CLI-0102]` / `[E-CLI-0103]`.
 */                                                                                                                  // | || [O.4] DOC_FMC   ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] FMC_DRV   ||
pub struct FmtCmd {                                                                                                  // | || [O.4] FMC_DEF   ||
    /** Formatting mode (`--check`, `--diff`, or `--write`). */                                                      // | || [O.4] FMC_D1    ||
    pub mode: FmtMode,                                                                                               // | || [O.4] FMC_V1    ||
    /** Horizontal spacing repair tolerance around `143` columns (`1..=24`). */                                      // | || [O.4] FMC_D2    ||
    pub tolerance: usize,                                                                                            // | || [O.4] FMC_V2    ||
    /** Optional explicit templates directory overriding `validator/templates/`. */                                  // | || [O.4] FMC_D3    ||
    pub templates_dir: Option<PathBuf>,                                                                              // | || [O.4] FMC_V3    ||
    /** Candidate file or directory bundle paths to inspect or repair. */                                            // | || [O.4] FMC_D4    ||
    pub paths: Vec<PathBuf>,                                                                                         // | || [O.4] FMC_V4    ||
}                                                                                                                  // ==| || [O.4] FMC_END   ||
/**
 * Parsed options and action mode for `omnicheck seal`.
 *
 * # Variants
 * - `Study`: Offline Track 3 KJV/WEB Scripture search & optional 4-stage `--ground` counsel.
 * - `Mint`: Mint or update an `OMNI-SEAL-V2` entry in the hash ledger (Mode A).
 * - `Remint`: Re-evaluate, re-mint, and update `@scripture_seal` in-place (Mode A).
 * - `Verify`: Inspect Block 1..5 tiers and cryptographic seals (Mode A/B).
 *
 * # Diagnostic & DAR Codes
 * Conflicting modes or missing required flags fail `[E-CLI-0102]` / `[E-CLI-0103]`.
 */                                                                                                                  // | || [O.4] DOC_SLC   ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] SLC_DRV   ||
pub enum SealCmd {                                                                                                   // | || [O.4] SLC_DEF   ||
    /** Search offline Track 3 (or legacy Track 4) Scripture (`--study <query>`). */                                 // | || [O.4] SL_D1     ||
    Study {                                                                                                          // | || [O.4] SL_V1     ||
        /** Case-insensitive citation, keywords, or phrase to reflect upon. */                                       // | || [O.4] SL_S01    ||
        query: String,                                                                                               // | || [O.4] SL_P01    ||
        /** Maximum matching verse pairs to display (`1..=50`). */                                                   // | || [O.4] SL_S02    ||
        limit: usize,                                                                                                // | || [O.4] SL_P02    ||
        /** Optional path to ledger TOML for combinator role and principle mining. */                                // | || [O.4] SL_S03    ||
        ledger_path: Option<PathBuf>,                                                                                // | || [O.4] SL_P03    ||
        /** Exclude verses already claimed in the hash ledger (strictly virgin `OPEN`). */                           // | || [O.4] SL_S04    ||
        unclaimed_only: bool,                                                                                        // | || [O.4] SL_P04    ||
        /** Restrict to combinator-eligible KJV anchors (`OPEN` or `KJV_MINT`). */                                   // | || [O.4] SL_S05    ||
        for_kjv: bool,                                                                                               // | || [O.4] SL_P05    ||
        /** Restrict to combinator-eligible WEB links (`OPEN` or `WEB_LINK`). */                                     // | || [O.4] SL_S06    ||
        for_web: bool,                                                                                               // | || [O.4] SL_P06    ||
        /** Optional KJV anchor citation paired with `--for-web`. */                                                 // | || [O.4] SL_S07    ||
        with_kjv: Option<String>,                                                                                    // | || [O.4] SL_P07    ||
        /** Emit full 4-stage CPI-SI Concept-to-Scripture Epistemic Grounding Counsel. */                            // | || [O.4] SL_S08    ||
        ground: bool,                                                                                                // | || [O.4] SL_P08    ||
        /** Optional book filter (e.g., `"Exodus"` or `"Proverbs"`). */                                              // | || [O.4] SL_S09    ||
        book_filter: Option<String>,                                                                                 // | || [O.4] SL_P09    ||
        /** Optional testament filter (`"OT"` or `"NT"`). */                                                         // | || [O.4] SL_S10    ||
        testament_filter: Option<String>,                                                                            // | || [O.4] SL_P10    ||
        /** Optional `(anchor, cube_pos)` 243-cube cell filter (e.g., `2.11`). */                                    // | || [O.4] SL_S11    ||
        cube_filter: Option<(usize, usize)>,                                                                         // | || [O.4] SL_P11    ||
        /** Optional content string or module ID for `parallel-ascii-key` resonance. */                              // | || [O.4] SL_S12    ||
        content_seed: Option<String>,                                                                                // | || [O.4] SL_P12    ||
        /** Optional ledger group affinity tag for book resonance. */                                                // | || [O.4] SL_S13    ||
        group_affinity: Option<String>,                                                                              // | || [O.4] SL_P13    ||
    },                                                                                                               // | || [O.4] SL_E1     ||
    /** Mint or update an `OMNI-SEAL-V2` token in the growing hash ledger. */                                        // | || [O.4] SL_D2     ||
    Mint {                                                                                                           // | || [O.4] SL_V2     ||
        /** Canonical file identifier (`@id`). */                                                                    // | || [O.4] SL_M01    ||
        file_id: String,                                                                                             // | || [O.4] SL_Q01    ||
        /** Workspace-relative file path (`@file`). */                                                               // | || [O.4] SL_M02    ||
        file_path: String,                                                                                           // | || [O.4] SL_Q02    ||
        /** Architectural group tag (`@group`). */                                                                   // | || [O.4] SL_M03    ||
        group_tag: String,                                                                                           // | || [O.4] SL_Q03    ||
        /** KJV encrypting anchor (`@scripture_kjv`). */                                                             // | || [O.4] SL_M04    ||
        kjv_ref: String,                                                                                             // | || [O.4] SL_Q04    ||
        /** WEB decrypting light (`@scripture_web`). */                                                              // | || [O.4] SL_M05    ||
        web_ref: String,                                                                                             // | || [O.4] SL_Q05    ||
        /** Governing principle (`@principle`). */                                                                   // | || [O.4] SL_M06    ||
        principle: String,                                                                                           // | || [O.4] SL_Q06    ||
        /** Triadic 3rd-key resolution posture (`--open`, `--close`, or `--cross-lock`). */                          // | || [O.4] SL_M07    ||
        seal_mode: crate::scripture::SealMode,                                                                       // | || [O.4] SL_Q07    ||
        /** Optional explicit 3rd-key reference or `243..=255` cross-lock sentinel selector. */                      // | || [O.4] SL_M08    ||
        explicit_third: Option<String>,                                                                              // | || [O.4] SL_Q08    ||
        /** Allow pre-creation bootstrap minting without evaluating a live file on disk. */                          // | || [O.4] SL_M09    ||
        bootstrap: bool,                                                                                             // | || [O.4] SL_Q09    ||
        /** Optional explicit path to ledger TOML. */                                                                // | || [O.4] SL_M10    ||
        ledger_path: Option<PathBuf>,                                                                                // | || [O.4] SL_Q10    ||
    },                                                                                                               // | || [O.4] SL_E2     ||
    /** Re-mint existing ledger entries and update `@scripture_seal` in-place. */                                    // | || [O.4] SL_D3     ||
    Remint {                                                                                                         // | || [O.4] SL_V3     ||
        /** File or directory paths to validate, re-mint, and re-seal in-place. */                                   // | || [O.4] SL_R01    ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] SL_X01    ||
        /** Optional explicit path to ledger TOML. */                                                                // | || [O.4] SL_R02    ||
        ledger_path: Option<PathBuf>,                                                                                // | || [O.4] SL_X02    ||
    },                                                                                                               // | || [O.4] SL_E3     ||
    /** Verify format metadata tiers and live cryptographic seals on `paths`. */                                     // | || [O.4] SL_D4     ||
    Verify {                                                                                                         // | || [O.4] SL_V4     ||
        /** File or directory paths to inspect and verify. */                                                        // | || [O.4] SL_Y01    ||
        paths: Vec<PathBuf>,                                                                                         // | || [O.4] SL_Z01    ||
        /** Optional ledger cross-check path. */                                                                     // | || [O.4] SL_Y02    ||
        ledger_path: Option<PathBuf>,                                                                                // | || [O.4] SL_Z02    ||
    },                                                                                                               // | || [O.4] SL_E4     ||
}                                                                                                                  // ==| || [O.4] SLC_END   ||
/**
 * Complete parsed invocation for standalone `omnicheck`.
 *
 * # Fields
 * - `opts`: Normalized [`GlobalOpts`] parsed across leading and trailing flags.
 * - `cmd`: Concrete [`CheckCmd`] payload ready for [`super::dispatch::run_check_invocation`].
 *
 * # Diagnostic & DAR Codes
 * Produced strictly after all `E-CLI-0101..0103` syntax checks clear.
 */                                                                                                                  // | || [O.4] DOC_INV   ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] INV_DRV   ||
pub struct CheckInvocation {                                                                                         // | || [O.4] INV_DEF   ||
    /** Global behavioral flags parsed from the argument vector. */                                                  // | || [O.4] INV_D1    ||
    pub opts: GlobalOpts,                                                                                            // | || [O.4] INV_V1    ||
    /** Concrete subcommand and operands to execute. */                                                              // | || [O.4] INV_D2    ||
    pub cmd: CheckCmd,                                                                                               // | || [O.4] INV_V2    ||
}                                                                                                                  // ==| || [O.4] INV_END   ||
/**
 * Structured CLI argument or usage error rendered to stderr with `EXIT_USAGE` (`2`).
 *
 * # Fields
 * - `message`: Plain-English explanation of the malformed option, flag value, or arity.
 * - `diag_code`: Rung-1 [`OmniDiagCode`] pinpointing the exact CLI fault (`E-CLI-0101..0103`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0101]`: Unknown flag/verb | `[E-CLI-0102]`: Bad arity | `[E-CLI-0103]`: Bad value.
 */                                                                                                                  // | || [O.4] DOC_ERR   ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] ERR_DRV   ||
pub struct CliError {                                                                                                // | || [O.4] ERR_DEF   ||
    /** Plain-English explanation of the malformed option, flag value, or arity. */                                  // | || [O.4] ERR_D1    ||
    pub message: String,                                                                                             // | || [O.4] ERR_V1    ||
    /** Coded Rung-1 DAR diagnostic pinpointing the CLI parsing fault. */                                            // | || [O.4] ERR_D2    ||
    pub diag_code: OmniDiagCode,                                                                                     // | || [O.4] ERR_V2    ||
}                                                                                                                  // ==| || [O.4] ERR_END   ||
// || | ---[ O.4.2: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs ([STD]) ]-------------------------------  | || [O.4.2] PODS    ||
// || | - - [ Group O.4.2.a: `CliArgsStatus`, `CliArgsFlightCard` & `CliArgsProofSheet` ] - - - - - - - - - - - - - -   | || [GRP] O.4.2.a   ||
/**
 * Quad-state T4 outcome for Rung-9B `cli::args` verification (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Argument vector parsed cleanly into a valid [`CheckInvocation`].
 * - `Await (0)`: Help or version inquiry resolved cleanly without running auditors.
 * - `Rollback (-1)`: Unknown option, bad arity, or invalid value rejected fail-closed.
 * - `Halt (-2)`: Static caliper or `args_self_audit()` invariant tripped.
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `Rollback` -> `[E-CLI-0101..0103]` | `Halt` -> `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CliArgsStatus {                                                                                             // | || [O.4] ST_DEF    ||
    /** Argument vector parsed cleanly into an actionable invocation. */                                             // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Help or version request settled cleanly at calm rest. */                                                     // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Malformed option, value, or arity rejected with `EXIT_USAGE` (`2`). */                                       // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Static pin or `args_self_audit()` tripwire tripped fail-closed. */                                           // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD summarizing `cli::args` readiness.
 *
 * # Fields
 * - `arg_count`: Observed CLI argument count evaluated by the probe.
 * - `dar_subcode`: Zero when clean, else `DIAG_CLI_ARGS_*` subcode (`101..=104`).
 * - `macro_cpi`: Macro CPI- self-audit clarity (`+1` or `-2`).
 * - `micro_si`: Micro -SI parse verdict (`+1`, `0`, `-1`, `-2`).
 * - `leaf_bit`: Earned Rung-9B leaf bit (`0x02` when ready, else `0x00`).
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`12` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_args_rail_label` and `project_args_tryte5`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CliArgsFlightCard {                                                                                       // | || [O.4] FC_DEF    ||
    /** Count of arguments inspected during the parse probe. */                                                      // | || [O.4] FC_F1     ||
    pub arg_count: u32,                                                                                              // | || [POD] ARG_CNT   ||
    /** Zero when clean, else `DIAG_CLI_ARGS_*` subcode (`101..=104`). */                                            // | || [O.4] FC_F2     ||
    pub dar_subcode: u32,                                                                                            // | || [POD] DAR_SUB   ||
    /** Macro CPI- self-audit clarity (`+1` or `-2`). */                                                             // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution disposition (`+1`, `0`, `-1`, `-2`). */                                                  // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Earned Rung-9B leaf bit (`CLI_ARGS_BATON_BIT as u8 == 0x02`). */                                             // | || [O.4] FC_F5     ||
    pub leaf_bit: u8,                                                                                                // | || [POD] LEAF_BIT  ||
    /** Explicit zero tail locking 12-byte ABI layout (`0`). */                                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized by `cli::args` `A.5`.
 *
 * # Fields
 * - `earned_baton`: Packed baton (`0x02 << 16 | ...`), or `0` on failure.
 * - `criteria_mask`: 4-bit pass mask across `A.1..A.4` (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `101..=104`.
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: proof lattice.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`16` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `101..=104` matching `[E-CLI-0101..0104]` on parse or audit faults.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CliArgsProofSheet {                                                                                       // | || [O.4] PS_DEF    ||
    /** Earned Rung-9B baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                             // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass). */                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else args DAR subcode (`101..=104`). */                                                     // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers T4 verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit T4 verdict (`+1` or `-2`). */                                                           // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 argv probe T4 verdict (`+1`, `0`, `-1`, `-2`). */                                                  // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Defines clear flags, output modes, and every `omnicheck` command before parsing argv.  : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Models `GlobalOpts`, `FrameworkBlockKind`, `CheckCmd` (`32` verbs), `FmtCmd`,    : || [O.5] INTERMED  ||
// ||   :   `SealCmd`, and DAR-coded `CliError` cleanly decoupled from `toolchain.rs` and filesystem dispatch.          : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9B `rust_opening.lib` (`0x02`) locking POSIX exit pins,   : || [O.5] ENGINE    ||
// ||   :   12B/16B C-ABI PODs, and `DIAG_CLI_ARGS_0101..0104` ahead of Block 3 deterministic `O(A)` POSIX scanning.    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rung-9B POSIX Flag & 32-Command Parser    | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] Flags & Error | [B.2] Check/Fmt/Seal | [B.3] Status Gate | [B.4] Contract     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] Options & Error  : `OutputFormat::parse`, `GlobalOpts`, `CliError`, flag scanner.  | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] 32-Verb Parsers  : `parse_check_args`, `parse_seal_invocation`, `parse_fmt_*`.     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Evaluator : `eval_args_status` (`Proceed`/`Await`/`Rollback`/`Halt`).       | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure Y-Space boundary free of tests/main + `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Option Parsers, Coded CliError & Shared POSIX Flag Scanner | Z=0 SCANNER ]--------------------+ || [B.1] SCANNER   ||
// || | DOC: WHAT - Parses format/block tokens, merges global flags, constructs coded `CliError` & scans POSIX flags.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Shared `pub(crate)` flag helpers keep `args.rs` and `toolchain.rs` 100% consistent on `-vs`/`--`.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Zero external crates; deterministic index cursor over `&[String]` inside `B.1.1`.                   | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Value Parsers, DAR-Coded CliError & Flag Scanner ([MIN/REQ]) ]------------------------------------  | || [B.1.1] SCAN    ||
// || | - - [ Group B.1.1.a: `OutputFormat`, `GlobalOpts`, `FrameworkBlockKind`, `CliError` & `try_consume_global_flag`]| || [GRP] B.1.1.a   ||
impl OutputFormat {                                                                                                  // | || [B.1] IMP_OF    ||
    /**
     * Parses a format selector token (`text`, `compact`, or `json`).
     *
     * # Arguments
     * - `token`: CLI value supplied to `-f` / `--format`.
     *
     * # Returns
     * `Ok(OutputFormat)` for `"text"`, `"compact"`, or `"json"`.
     *
     * # Errors
     * Returns `Err(CliError)` carrying `[E-CLI-0103 | Tryte5 249/0xF9]` on unknown token.
     *
     * # Panics & Invariants
     * Never panics; pure string match.
     *
     * # Diagnostic & DAR Codes
     * - Invalid value -> `[E-CLI-0103 | Tryte5 249/0xF9 TrapBounds]`.
     */                                                                                                              // | || [B.1] DOC_OFP   ||
    pub fn parse(token: &str) -> Result<Self, CliError> {                                                            // | || [B.1] FN_OFP    ||
        match token {                                                                                                // | || [B.1] OFP_M     ||
            "text" => Ok(Self::Text),                                                                                // | || [B.1] OFP_1     ||
            "compact" => Ok(Self::Compact),                                                                          // | || [B.1] OFP_2     ||
            "json" => Ok(Self::Json),                                                                                // | || [B.1] OFP_3     ||
            other => Err(CliError::with_code(                                                                        // | || [B.1] OFP_E0    ||
                DIAG_CLI_ARGS_BAD_VALUE,                                                                             // | || [B.1] OFP_E1    ||
                format!("invalid --format '{other}' (expected text, compact, or json)"),                             // | || [B.1] OFP_E2    ||
            )),                                                                                                      // | || [B.1] OFP_EE    ||
        }                                                                                                            // | || [B.1] OFP_ME    ||
    }                                                                                                                // | || [B.1] FN_OFPE   ||
}                                                                                                                    // | || [B.1] IMP_OFE   ||
impl GlobalOpts {                                                                                                    // | || [B.1] IMP_GO    ||
    /**
     * Merges outer `omnitool` leading flags cleanly into an inner `omnicheck` config.
     *
     * # Arguments
     * - `&mut self`: Inner option set to augment.
     * - `outer`: Leading option set parsed before subcommand delegation.
     *
     * # Returns
     * `()` (updates `self` in place without overwriting explicit inner `--format`/`--scope`).
     *
     * # Panics & Invariants
     * Never panics; OR-merges booleans and fills unset optional overrides.
     *
     * # Diagnostic & DAR Codes
     * Shared by `cli::toolchain::parse_toolchain_args`.
     */                                                                                                              // | || [B.1] DOC_MRG   ||
    pub(crate) fn merge_from(&mut self, outer: &Self) {                                                              // | || [B.1] FN_MRG    ||
        self.verbose |= outer.verbose;                                                                               // | || [B.1] MRG_1     ||
        self.quiet |= outer.quiet;                                                                                   // | || [B.1] MRG_2     ||
        self.strict |= outer.strict;                                                                                 // | || [B.1] MRG_3     ||
        self.no_tools |= outer.no_tools;                                                                             // | || [B.1] MRG_4     ||
        if self.rules_dir.is_none() { self.rules_dir.clone_from(&outer.rules_dir); }                                 // | || [B.1] MRG_5     ||
        if self.format == OutputFormat::Text && outer.format != OutputFormat::Text {                                 // | || [B.1] MRG_6A    ||
            self.format = outer.format;                                                                              // | || [B.1] MRG_6B    ||
        }                                                                                                            // | || [B.1] MRG_6E    ||
        if self.scope == ScopeMode::Auto && outer.scope != ScopeMode::Auto {                                         // | || [B.1] MRG_7A    ||
            self.scope = outer.scope;                                                                                // | || [B.1] MRG_7B    ||
        }                                                                                                            // | || [B.1] MRG_7E    ||
    }                                                                                                                // | || [B.1] FN_MRGE   ||
}                                                                                                                    // | || [B.1] IMP_GOE   ||
impl FrameworkBlockKind {                                                                                            // | || [B.1] IMP_FBK   ||
    /**
     * Returns the canonical lowercase CLI verb label for this [`FrameworkBlockKind`].
     *
     * # Arguments
     * - `self`: Block capsule selector.
     *
     * # Returns
     * Static ASCII verb (`"metadata"`, `"opening"`, `"body"`, `"audit"`, or `"closing"`).
     *
     * # Panics & Invariants
     * Never panics (`const fn`, zero heap).
     *
     * # Diagnostic & DAR Codes
     * Used as the summary report label in `cli::dispatch::run_check_invocation`.
     */                                                                                                              // | || [B.1] DOC_FBKS  ||
    #[must_use]                                                                                                      // | || [B.1] MU_FBKS   ||
    pub const fn as_str(self) -> &'static str {                                                                      // | || [B.1] FN_FBKS   ||
        match self {                                                                                                 // | || [B.1] FBKS_M    ||
            Self::Metadata => "metadata",                                                                            // | || [B.1] FBKS_1    ||
            Self::Opening => "opening",                                                                              // | || [B.1] FBKS_2    ||
            Self::Body => "body",                                                                                    // | || [B.1] FBKS_3    ||
            Self::Audit => "audit",                                                                                  // | || [B.1] FBKS_4    ||
            Self::Closing => "closing",                                                                              // | || [B.1] FBKS_5    ||
        }                                                                                                            // | || [B.1] FBKS_ME   ||
    }                                                                                                                // | || [B.1] FN_FBKSE  ||
}                                                                                                                    // | || [B.1] IMP_FBKE  ||
impl CliError {                                                                                                      // | || [B.1] IMP_ERR   ||
    /**
     * Constructs a new [`CliError`] with default `[E-CLI-0101]` code from any string message.
     *
     * # Arguments
     * - `message`: Human-readable description of the syntax or usage failure.
     *
     * # Returns
     * [`CliError`] carrying `DIAG_CLI_ARGS_UNKNOWN_FLAG` (`E-CLI-0101`).
     *
     * # Panics & Invariants
     * Never panics.
     *
     * # Diagnostic & DAR Codes
     * Defaults to `[E-CLI-0101 | Tryte5 244/0xF4 Rollback]`.
     */                                                                                                              // | || [B.1] DOC_ENW   ||
    pub fn new(message: impl Into<String>) -> Self {                                                                 // | || [B.1] FN_ENW    ||
        Self { message: message.into(), diag_code: DIAG_CLI_ARGS_UNKNOWN_FLAG }                                      // | || [B.1] ENW_RET   ||
    }                                                                                                                // | || [B.1] FN_ENWE   ||
    /**
     * Constructs a new [`CliError`] stamped with an explicit Rung-1 [`OmniDiagCode`].
     *
     * # Arguments
     * - `diag_code`: Explicit Rung-1 DAR diagnostic code (`DIAG_CLI_*`).
     * - `message`: Human-readable description of the syntax or usage failure.
     *
     * # Returns
     * [`CliError`] carrying `diag_code` and `message`.
     *
     * # Panics & Invariants
     * Never panics.
     *
     * # Diagnostic & DAR Codes
     * Stamps exact `[E-CLI-0101..0103]` or `[E-CLI-0701]` code onto CLI error output.
     */                                                                                                              // | || [B.1] DOC_EWC   ||
    pub fn with_code(diag_code: OmniDiagCode, message: impl Into<String>) -> Self {                                  // | || [B.1] FN_EWC    ||
        Self { message: message.into(), diag_code }                                                                  // | || [B.1] EWC_RET   ||
    }                                                                                                                // | || [B.1] FN_EWCE   ||
}                                                                                                                    // | || [B.1] IMP_ERRE  ||
impl fmt::Display for CliError {                                                                                     // | || [B.1] IMP_DSP   ||
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.message) }                          // | || [B.1] DSP_FN    ||
}                                                                                                                    // | || [B.1] IMP_DSPE  ||
impl std::error::Error for CliError {}                                                                               // | || [B.1] IMP_STDE  ||
/**
 * Returns `true` when `arg` is a POSIX long or short option flag (excluding `"-"` and `"--"`).
 *
 * # Arguments
 * - `arg`: Raw CLI token string to inspect.
 *
 * # Returns
 * `true` if `arg` begins with `'-'` and is neither `"-"` nor `"--"`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * Verified in `args_self_audit()` (`[E-CLI-0104 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [B.1] DOC_IOF   ||
#[must_use]                                                                                                          // | || [B.1] MU_IOF    ||
pub fn is_option_flag(arg: &str) -> bool {                                                                           // | || [B.1] FN_IOF    ||
    arg.starts_with('-') && arg != "-" && arg != "--"                                                                // | || [B.1] IOF_RET   ||
}                                                                                                                    // | || [B.1] FN_IOFE   ||
pub(crate) enum FlagStep {                                                                                           // | || [B.1] FS_DEF    ||
    NotAnOption,                                                                                                     // | || [B.1] FS_1      ||
    DoubleDash,                                                                                                      // | || [B.1] FS_2      ||
    Consumed,                                                                                                        // | || [B.1] FS_3      ||
}                                                                                                                    // | || [B.1] FS_END    ||
pub(crate) fn try_consume_global_flag(                                                                               // | || [B.1] FN_CG0    ||
    args: &[String], idx: &mut usize, opts: &mut GlobalOpts,                                                         // | || [B.1] FN_CG1    ||
    help_req: &mut bool, ver_req: &mut bool,                                                                         // | || [B.1] FN_CG2    ||
) -> Result<FlagStep, CliError> {                                                                                    // | || [B.1] FN_CG3    ||
    let arg = &args[*idx];                                                                                           // | || [B.1] CG_ARG    ||
    if arg == "--" { *idx += 1; return Ok(FlagStep::DoubleDash); }                                                   // | || [B.1] CG_DD     ||
    match arg.as_str() {                                                                                             // | || [B.1] CG_M      ||
        "--help" => { *help_req = true; *idx += 1; return Ok(FlagStep::Consumed); }                                  // | || [B.1] CG_HLP    ||
        "--version" => { *ver_req = true; *idx += 1; return Ok(FlagStep::Consumed); }                                // | || [B.1] CG_VER    ||
        "--verbose" => { opts.verbose = true; *idx += 1; return Ok(FlagStep::Consumed); }                            // | || [B.1] CG_VRB    ||
        "--quiet" => { opts.quiet = true; *idx += 1; return Ok(FlagStep::Consumed); }                                // | || [B.1] CG_QT     ||
        "--strict" => { opts.strict = true; *idx += 1; return Ok(FlagStep::Consumed); }                              // | || [B.1] CG_STR    ||
        "--no-tools" => { opts.no_tools = true; *idx += 1; return Ok(FlagStep::Consumed); }                          // | || [B.1] CG_NT     ||
        "--block" => { opts.scope = ScopeMode::Block; *idx += 1; return Ok(FlagStep::Consumed); }                    // | || [B.1] CG_BLK    ||
        "--scope" => {                                                                                               // | || [B.1] CG_SC0    ||
            let val = args.get(*idx + 1).ok_or_else(|| CliError::with_code(                                          // | || [B.1] CG_SC1    ||
                DIAG_CLI_ARGS_BAD_ARITY, "--scope requires auto, whole, or block",                                   // | || [B.1] CG_SC2    ||
            ))?;                                                                                                     // | || [B.1] CG_SC3    ||
            opts.scope = ScopeMode::parse(val)                                                                       // | || [B.1] CG_SC4    ||
                .map_err(|m| CliError::with_code(DIAG_CLI_ARGS_BAD_VALUE, m))?;                                      // | || [B.1] CG_SC5    ||
            *idx += 2;                                                                                               // | || [B.1] CG_SC6    ||
            return Ok(FlagStep::Consumed);                                                                           // | || [B.1] CG_SC7    ||
        }                                                                                                            // | || [B.1] CG_SCE    ||
        "--rules" => {                                                                                               // | || [B.1] CG_RL0    ||
            let val = args.get(*idx + 1).ok_or_else(|| CliError::with_code(                                          // | || [B.1] CG_RL1    ||
                DIAG_CLI_ARGS_BAD_ARITY, "--rules requires a directory path",                                        // | || [B.1] CG_RL2    ||
            ))?;                                                                                                     // | || [B.1] CG_RL3    ||
            opts.rules_dir = Some(PathBuf::from(val));                                                               // | || [B.1] CG_RL4    ||
            *idx += 2;                                                                                               // | || [B.1] CG_RL5    ||
            return Ok(FlagStep::Consumed);                                                                           // | || [B.1] CG_RL6    ||
        }                                                                                                            // | || [B.1] CG_RLE    ||
        "--format" => {                                                                                              // | || [B.1] CG_FM0    ||
            let val = args.get(*idx + 1).ok_or_else(|| CliError::with_code(                                          // | || [B.1] CG_FM1    ||
                DIAG_CLI_ARGS_BAD_ARITY, "--format requires text, compact, or json",                                 // | || [B.1] CG_FM2    ||
            ))?;                                                                                                     // | || [B.1] CG_FM3    ||
            opts.format = OutputFormat::parse(val)?;                                                                 // | || [B.1] CG_FM4    ||
            *idx += 2;                                                                                               // | || [B.1] CG_FM5    ||
            return Ok(FlagStep::Consumed);                                                                           // | || [B.1] CG_FM6    ||
        }                                                                                                            // | || [B.1] CG_FME    ||
        _ => {}                                                                                                      // | || [B.1] CG_OTH    ||
    }                                                                                                                // | || [B.1] CG_ME     ||
    if let Some(val) = arg.strip_prefix("--rules=") {                                                                // | || [B.1] CG_EQ1    ||
        if val.is_empty() {                                                                                          // | || [B.1] CG_EQ1E   ||
            return Err(CliError::with_code(                                                                          // | || [B.1] CG_EQ1A   ||
                DIAG_CLI_ARGS_BAD_VALUE, "--rules= requires a non-empty directory path",                             // | || [B.1] CG_EQ1B   ||
            ));                                                                                                      // | || [B.1] CG_EQ1C   ||
        }                                                                                                            // | || [B.1] CG_EQ1D   ||
        opts.rules_dir = Some(PathBuf::from(val));                                                                   // | || [B.1] CG_EQ1F   ||
        *idx += 1;                                                                                                   // | || [B.1] CG_EQ1G   ||
        return Ok(FlagStep::Consumed);                                                                               // | || [B.1] CG_EQ1H   ||
    }                                                                                                                // | || [B.1] CG_EQ1Z   ||
    if let Some(val) = arg.strip_prefix("--format=") {                                                               // | || [B.1] CG_EQ2    ||
        opts.format = OutputFormat::parse(val)?;                                                                     // | || [B.1] CG_EQ2A   ||
        *idx += 1;                                                                                                   // | || [B.1] CG_EQ2B   ||
        return Ok(FlagStep::Consumed);                                                                               // | || [B.1] CG_EQ2C   ||
    }                                                                                                                // | || [B.1] CG_EQ2Z   ||
    if let Some(val) = arg.strip_prefix("--scope=") {                                                                // | || [B.1] CG_EQ3    ||
        opts.scope = ScopeMode::parse(val)                                                                           // | || [B.1] CG_EQ3A   ||
            .map_err(|m| CliError::with_code(DIAG_CLI_ARGS_BAD_VALUE, m))?;                                          // | || [B.1] CG_EQ3B   ||
        *idx += 1;                                                                                                   // | || [B.1] CG_EQ3C   ||
        return Ok(FlagStep::Consumed);                                                                               // | || [B.1] CG_EQ3D   ||
    }                                                                                                                // | || [B.1] CG_EQ3Z   ||
    if arg.starts_with("--") {                                                                                       // | || [B.1] CG_UL0    ||
        return Err(CliError::with_code(                                                                              // | || [B.1] CG_UL1    ||
            DIAG_CLI_ARGS_UNKNOWN_FLAG, format!("unknown option '{arg}'"),                                           // | || [B.1] CG_UL2    ||
        ));                                                                                                          // | || [B.1] CG_UL3    ||
    }                                                                                                                // | || [B.1] CG_ULE    ||
    if !arg.starts_with('-') || arg.len() == 1 { return Ok(FlagStep::NotAnOption); }                                 // | || [B.1] CG_NO     ||
    let cluster = &arg[1..];                                                                                         // | || [B.1] CG_CL     ||
    if let Some(val) = cluster.strip_prefix("r=") {                                                                  // | || [B.1] CG_SR0    ||
        if val.is_empty() {                                                                                          // | || [B.1] CG_SR1    ||
            return Err(CliError::with_code(                                                                          // | || [B.1] CG_SR2    ||
                DIAG_CLI_ARGS_BAD_VALUE, "-r= requires a non-empty directory path",                                  // | || [B.1] CG_SR3    ||
            ));                                                                                                      // | || [B.1] CG_SR4    ||
        }                                                                                                            // | || [B.1] CG_SR5    ||
        opts.rules_dir = Some(PathBuf::from(val));                                                                   // | || [B.1] CG_SR6    ||
        *idx += 1;                                                                                                   // | || [B.1] CG_SR7    ||
        return Ok(FlagStep::Consumed);                                                                               // | || [B.1] CG_SR8    ||
    }                                                                                                                // | || [B.1] CG_SRE    ||
    if let Some(val) = cluster.strip_prefix("f=") {                                                                  // | || [B.1] CG_SF0    ||
        opts.format = OutputFormat::parse(val)?;                                                                     // | || [B.1] CG_SF1    ||
        *idx += 1;                                                                                                   // | || [B.1] CG_SF2    ||
        return Ok(FlagStep::Consumed);                                                                               // | || [B.1] CG_SF3    ||
    }                                                                                                                // | || [B.1] CG_SFE    ||
    let chars: Vec<char> = cluster.chars().collect();                                                                // | || [B.1] CG_CV     ||
    for (pos, &ch) in chars.iter().enumerate() {                                                                     // | || [B.1] CG_CLP    ||
        let is_last = pos + 1 == chars.len();                                                                        // | || [B.1] CG_LST    ||
        match ch {                                                                                                   // | || [B.1] CG_CM     ||
            'v' => opts.verbose = true,                                                                              // | || [B.1] CG_CV1    ||
            'q' => opts.quiet = true,                                                                                // | || [B.1] CG_CV2    ||
            's' => opts.strict = true,                                                                               // | || [B.1] CG_CV3    ||
            'h' => *help_req = true,                                                                                 // | || [B.1] CG_CV4    ||
            'V' => *ver_req = true,                                                                                  // | || [B.1] CG_CV5    ||
            'r' => {                                                                                                 // | || [B.1] CG_CR0    ||
                if !is_last {                                                                                        // | || [B.1] CG_CR1    ||
                    return Err(CliError::with_code(                                                                  // | || [B.1] CG_CR2    ||
                        DIAG_CLI_ARGS_BAD_ARITY,                                                                     // | || [B.1] CG_CR3    ||
                        "-r must appear at the end of a flag group (use -r <dir> or -r=<dir>)",                      // | || [B.1] CG_CR4    ||
                    ));                                                                                              // | || [B.1] CG_CR5    ||
                }                                                                                                    // | || [B.1] CG_CR6    ||
                let val = args.get(*idx + 1).ok_or_else(|| CliError::with_code(                                      // | || [B.1] CG_CR7    ||
                    DIAG_CLI_ARGS_BAD_ARITY, "-r requires a directory path",                                         // | || [B.1] CG_CR8    ||
                ))?;                                                                                                 // | || [B.1] CG_CR9    ||
                opts.rules_dir = Some(PathBuf::from(val));                                                           // | || [B.1] CG_CR10   ||
                *idx += 2;                                                                                           // | || [B.1] CG_CR11   ||
                return Ok(FlagStep::Consumed);                                                                       // | || [B.1] CG_CR12   ||
            }                                                                                                        // | || [B.1] CG_CRE    ||
            'f' => {                                                                                                 // | || [B.1] CG_CF0    ||
                if !is_last {                                                                                        // | || [B.1] CG_CF1    ||
                    return Err(CliError::with_code(                                                                  // | || [B.1] CG_CF2    ||
                        DIAG_CLI_ARGS_BAD_ARITY,                                                                     // | || [B.1] CG_CF3    ||
                        "-f must appear at the end of a flag group (use -f <fmt> or -f=<fmt>)",                      // | || [B.1] CG_CF4    ||
                    ));                                                                                              // | || [B.1] CG_CF5    ||
                }                                                                                                    // | || [B.1] CG_CF6    ||
                let val = args.get(*idx + 1).ok_or_else(|| CliError::with_code(                                      // | || [B.1] CG_CF7    ||
                    DIAG_CLI_ARGS_BAD_ARITY, "-f requires text, compact, or json",                                   // | || [B.1] CG_CF8    ||
                ))?;                                                                                                 // | || [B.1] CG_CF9    ||
                opts.format = OutputFormat::parse(val)?;                                                             // | || [B.1] CG_CF10   ||
                *idx += 2;                                                                                           // | || [B.1] CG_CF11   ||
                return Ok(FlagStep::Consumed);                                                                       // | || [B.1] CG_CF12   ||
            }                                                                                                        // | || [B.1] CG_CFE    ||
            other => {                                                                                               // | || [B.1] CG_CU0    ||
                return Err(CliError::with_code(                                                                      // | || [B.1] CG_CU1    ||
                    DIAG_CLI_ARGS_UNKNOWN_FLAG, format!("unknown option '-{other}'"),                                // | || [B.1] CG_CU2    ||
                ));                                                                                                  // | || [B.1] CG_CU3    ||
            }                                                                                                        // | || [B.1] CG_CUE    ||
        }                                                                                                            // | || [B.1] CG_CME    ||
    }                                                                                                                // | || [B.1] CG_CLPE   ||
    *idx += 1;                                                                                                       // | || [B.1] CG_INC    ||
    Ok(FlagStep::Consumed)                                                                                         // ==| || [B.1] CG_RET    ||
}                                                                                                                    // | || [B.1] FN_CGE    ||
pub(crate) fn collect_check_tokens(                                                                                  // | || [B.1] FN_CT0    ||
    args: &[String],                                                                                                 // | || [B.1] FN_CT1    ||
) -> Result<(GlobalOpts, Vec<&str>, bool, bool), CliError> {                                                         // | || [B.1] FN_CT2    ||
    let mut opts = GlobalOpts::default();                                                                            // | || [B.1] CT_OPTS   ||
    let mut positionals = Vec::new();                                                                                // | || [B.1] CT_POS    ||
    let mut help_req = false;                                                                                        // | || [B.1] CT_HLP    ||
    let mut ver_req = false;                                                                                         // | || [B.1] CT_VER    ||
    let mut after_double_dash = false;                                                                               // | || [B.1] CT_DD     ||
    let mut i = 0usize;                                                                                              // | || [B.1] CT_IDX    ||
    while i < args.len() {                                                                                           // | || [B.1] CT_LP     ||
        if after_double_dash { positionals.push(args[i].as_str()); i += 1; continue; }                               // | || [B.1] CT_ADD    ||
        match try_consume_global_flag(args, &mut i, &mut opts, &mut help_req, &mut ver_req)? {                       // | || [B.1] CT_M      ||
            FlagStep::Consumed => {}                                                                                 // | || [B.1] CT_C      ||
            FlagStep::DoubleDash => after_double_dash = true,                                                        // | || [B.1] CT_D      ||
            FlagStep::NotAnOption => { positionals.push(args[i].as_str()); i += 1; }                                 // | || [B.1] CT_N      ||
        }                                                                                                            // | || [B.1] CT_ME     ||
    }                                                                                                                // | || [B.1] CT_LPE    ||
    Ok((opts, positionals, help_req, ver_req))                                                                     // ==| || [B.1] CT_RET    ||
}                                                                                                                    // | || [B.1] FN_CTE    ||
fn require_paths(cmd: &str, rest: &[&str]) -> Result<Vec<PathBuf>, CliError> {                                       // | || [B.1] FN_RP     ||
    if rest.is_empty() {                                                                                             // | || [B.1] RP_CHK    ||
        return Err(CliError::with_code(                                                                              // | || [B.1] RP_E0     ||
            DIAG_CLI_ARGS_BAD_ARITY,                                                                                 // | || [B.1] RP_E1     ||
            format!("'{cmd}' requires at least one file path (run 'omnicheck {cmd} --help')"),                       // | || [B.1] RP_E2     ||
        ));                                                                                                          // | || [B.1] RP_E3     ||
    }                                                                                                                // | || [B.1] RP_END    ||
    Ok(rest.iter().map(PathBuf::from).collect())                                                                   // ==| || [B.1] RP_RET    ||
}                                                                                                                    // | || [B.1] FN_RPE    ||
pub(crate) fn require_no_operands(cmd: &str, rest: &[&str]) -> Result<(), CliError> {                                // | || [B.1] FN_RN     ||
    if !rest.is_empty() {                                                                                            // | || [B.1] RN_CHK    ||
        return Err(CliError::with_code(                                                                              // | || [B.1] RN_E0     ||
            DIAG_CLI_ARGS_BAD_ARITY,                                                                                 // | || [B.1] RN_E1     ||
            format!("unexpected argument '{}' for '{cmd}'", rest[0]),                                                // | || [B.1] RN_E2     ||
        ));                                                                                                          // | || [B.1] RN_E3     ||
    }                                                                                                                // | || [B.1] RN_END    ||
    Ok(())                                                                                                         // ==| || [B.1] RN_RET    ||
}                                                                                                                    // | || [B.1] FN_RNE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Standalone `omnicheck` 32-Verb, `fmt` & `seal` Parsers | Z=0 PARSERS ]----------------------+ || [B.2] PARSERS   ||
// || | DOC: WHAT - Parses all 32 `omnicheck` subcommands, aliases, `fmt` modes/tolerances & `seal` study/mint flags.   | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Exposes 100% of active auditors (`shell`, `json`, `jsonc`, `tape`, `framework`, `metadata..closing`)| || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `parse_check_args` delegates custom flag tables to `parse_seal_invocation` & `parse_fmt_invocation`.| || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Standalone 32-Command, Seal & Fmt Argument Parsers ([MIN/REQ]) ]----------------------------------  | || [B.2.1] CHECK   ||
// || | - - [ Group B.2.1.a: `parse_check_args`, `parse_seal_invocation`, `parse_cube_flag`, `parse_fmt_invocation` ]   | || [GRP] B.2.1.a   ||
/**
 * Parses standalone `omnicheck` arguments (excluding `argv[0]`) across all `32` CLI commands.
 *
 * Supports global flags before or after the subcommand, `--flag=value`, short-flag bundling
 * (`-vs`, `-qv`), `-h` per subcommand, strict unknown-flag rejection, aliases (`adoc`, `sh`,
 * `makefile`, `fw`, `meta`, `open`, `close`), and `--` end-of-options separation.
 *
 * # Arguments
 * - `args`: Slice of CLI arguments excluding executable name `argv[0]`.
 *
 * # Returns
 * `Ok(CheckInvocation)` on valid syntax and operand counts.
 *
 * # Errors
 * Returns `Err(CliError)` carrying `[E-CLI-0101..0103]` on unknown flags, missing operands,
 * or invalid option values.
 *
 * # Panics & Invariants
 * Never panics; pure zero-I/O single-pass parser.
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0101]` unknown verb/flag | `[E-CLI-0102]` bad arity | `[E-CLI-0103]` bad value.
 */                                                                                                                  // | || [B.2] DOC_PCA   ||
pub fn parse_check_args(args: &[String]) -> Result<CheckInvocation, CliError> {                                      // | || [B.2] FN_PCA    ||
    if let Some(seal_idx) = find_custom_subcommand_index(args, "seal") {                                             // | || [B.2] PCA_SL    ||
        return parse_seal_invocation(args, seal_idx);                                                                // | || [B.2] PCA_SLR   ||
    }                                                                                                                // | || [B.2] PCA_SLE   ||
    if let Some(fmt_idx) = find_custom_subcommand_index(args, "fmt") {                                               // | || [B.2] PCA_FM    ||
        return parse_fmt_invocation(args, fmt_idx);                                                                  // | || [B.2] PCA_FMR   ||
    }                                                                                                                // | || [B.2] PCA_FME   ||
    let (opts, pos, help_req, ver_req) = collect_check_tokens(args)?;                                                // | || [B.2] PCA_TOK   ||
    if help_req {                                                                                                    // | || [B.2] PCA_H0    ||
        let topic = pos.first().map(|s| canonical_command_name(s).unwrap_or(s).to_string());                         // | || [B.2] PCA_H1    ||
        return Ok(CheckInvocation { opts, cmd: CheckCmd::Help { topic } });                                          // | || [B.2] PCA_H2    ||
    }                                                                                                                // | || [B.2] PCA_HE    ||
    if ver_req {                                                                                                     // | || [B.2] PCA_V0    ||
        if pos.is_empty() || (pos.len() == 1 && pos[0] == "version") {                                               // | || [B.2] PCA_V1    ||
            return Ok(CheckInvocation { opts, cmd: CheckCmd::Version });                                             // | || [B.2] PCA_V2    ||
        }                                                                                                            // | || [B.2] PCA_V3    ||
        return Err(CliError::with_code(                                                                              // | || [B.2] PCA_VE0   ||
            DIAG_CLI_ARGS_BAD_ARITY, "unexpected arguments alongside -V/--version",                                  // | || [B.2] PCA_VE1   ||
        ));                                                                                                          // | || [B.2] PCA_VE2   ||
    }                                                                                                                // | || [B.2] PCA_VE    ||
    let Some(&sub) = pos.first() else {                                                                              // | || [B.2] PCA_MS0   ||
        return Err(CliError::with_code(                                                                              // | || [B.2] PCA_MS1   ||
            DIAG_CLI_ARGS_BAD_ARITY, "missing subcommand (run 'omnicheck --help')",                                  // | || [B.2] PCA_MS2   ||
        ));                                                                                                          // | || [B.2] PCA_MS3   ||
    };                                                                                                               // | || [B.2] PCA_MSE   ||
    let rest = &pos[1..];                                                                                            // | || [B.2] PCA_RST   ||
    let cmd = match sub {                                                                                            // | || [B.2] PCA_M     ||
        "status" => { require_no_operands("status", rest)?; CheckCmd::Status }                                       // | || [B.2] M_01      ||
        "self-audit" => { require_no_operands("self-audit", rest)?; CheckCmd::SelfAudit }                            // | || [B.2] M_02      ||
        "auditors" => { require_no_operands("auditors", rest)?; CheckCmd::Auditors }                                 // | || [B.2] M_03      ||
        "rules" => {                                                                                                 // | || [B.2] M_04A     ||
            if rest.len() > 1 {                                                                                      // | || [B.2] M_04B     ||
                return Err(CliError::with_code(                                                                      // | || [B.2] M_04C     ||
                    DIAG_CLI_ARGS_BAD_ARITY, "'rules' accepts at most one directory argument",                       // | || [B.2] M_04D     ||
                ));                                                                                                  // | || [B.2] M_04E     ||
            }                                                                                                        // | || [B.2] M_04F     ||
            CheckCmd::Rules { dir: rest.first().map(PathBuf::from) }                                                 // | || [B.2] M_04G     ||
        }                                                                                                            // | || [B.2] M_04Z     ||
        "doc" | "adoc" => CheckCmd::Doc { paths: require_paths("doc", rest)? },                                      // | || [B.2] M_05      ||
        "md" => CheckCmd::Md { paths: require_paths("md", rest)? },                                                  // | || [B.2] M_06      ||
        "toml" => CheckCmd::Toml { paths: require_paths("toml", rest)? },                                            // | || [B.2] M_07      ||
        "cmake" => CheckCmd::Cmake { paths: require_paths("cmake", rest)? },                                         // | || [B.2] M_08      ||
        "make" | "makefile" => CheckCmd::Make { paths: require_paths("make", rest)? },                               // | || [B.2] M_09      ||
        "shell" | "sh" => CheckCmd::Shell { paths: require_paths("shell", rest)? },                                  // | || [B.2] M_10      ||
        "json" => CheckCmd::Json { paths: require_paths("json", rest)? },                                            // | || [B.2] M_11      ||
        "jsonc" => CheckCmd::Jsonc { paths: require_paths("jsonc", rest)? },                                         // | || [B.2] M_12      ||
        "tablet" => CheckCmd::Tablet { paths: require_paths("tablet", rest)? },                                      // | || [B.2] M_13      ||
        "frame" => CheckCmd::Frame { paths: require_paths("frame", rest)? },                                         // | || [B.2] M_14      ||
        "slate" => CheckCmd::Slate { paths: require_paths("slate", rest)? },                                         // | || [B.2] M_15      ||
        "rust" => CheckCmd::Rust { paths: require_paths("rust", rest)? },                                            // | || [B.2] M_16      ||
        "c" => CheckCmd::C { paths: require_paths("c", rest)? },                                                     // | || [B.2] M_17      ||
        "go" => CheckCmd::Go { paths: require_paths("go", rest)? },                                                  // | || [B.2] M_18      ||
        "asm" | "nasm" | "gas" | "s" => CheckCmd::Asm { paths: require_paths("asm", rest)? },                        // | || [B.2] M_18B     ||
        "ld" | "linker" | "lds" => CheckCmd::Ld { paths: require_paths("ld", rest)? },                               // | || [B.2] M_18C     ||
        "systemd" | "unit" | "service" => {                                                                          // | || [B.2] M_18D0    ||
            CheckCmd::Systemd { paths: require_paths("systemd", rest)? }                                             // | || [B.2] M_18D1    ||
        }                                                                                                            // | || [B.2] M_18D     ||
        "yaml" | "yml" => CheckCmd::Yaml { paths: require_paths("yaml", rest)? },                                    // | || [B.2] M_18E     ||
        "modelfile" | "ollama" => {                                                                                  // | || [B.2] M_18F0    ||
            CheckCmd::Modelfile { paths: require_paths("modelfile", rest)? }                                         // | || [B.2] M_18F1    ||
        }                                                                                                            // | || [B.2] M_18F     ||
        "omni" => CheckCmd::Omni { paths: require_paths("omni", rest)? },                                            // | || [B.2] M_19      ||
        "tape" => CheckCmd::Tape { paths: require_paths("tape", rest)? },                                            // | || [B.2] M_20      ||
        "omni-tape" => CheckCmd::OmniTape { paths: require_paths("omni-tape", rest)? },                              // | || [B.2] M_21      ||
        "framework" | "fw" => CheckCmd::Framework { paths: require_paths("framework", rest)? },                      // | || [B.2] M_22      ||
        "metadata" | "meta" => CheckCmd::Block {                                                                     // | || [B.2] M_23A     ||
            kind: FrameworkBlockKind::Metadata, paths: require_paths("metadata", rest)?,                             // | || [B.2] M_23B     ||
        },                                                                                                           // | || [B.2] M_23E     ||
        "opening" | "open" => CheckCmd::Block {                                                                      // | || [B.2] M_24A     ||
            kind: FrameworkBlockKind::Opening, paths: require_paths("opening", rest)?,                               // | || [B.2] M_24B     ||
        },                                                                                                           // | || [B.2] M_24E     ||
        "body" => CheckCmd::Block {                                                                                  // | || [B.2] M_25A     ||
            kind: FrameworkBlockKind::Body, paths: require_paths("body", rest)?,                                     // | || [B.2] M_25B     ||
        },                                                                                                           // | || [B.2] M_25E     ||
        "audit" => CheckCmd::Block {                                                                                 // | || [B.2] M_26A     ||
            kind: FrameworkBlockKind::Audit, paths: require_paths("audit", rest)?,                                   // | || [B.2] M_26B     ||
        },                                                                                                           // | || [B.2] M_26E     ||
        "closing" | "close" => CheckCmd::Block {                                                                     // | || [B.2] M_27A     ||
            kind: FrameworkBlockKind::Closing, paths: require_paths("closing", rest)?,                               // | || [B.2] M_27B     ||
        },                                                                                                           // | || [B.2] M_27E     ||
        "track" => {                                                                                                 // | || [B.2] M_28A     ||
            if rest.len() != 1 {                                                                                     // | || [B.2] M_28B     ||
                return Err(CliError::with_code(                                                                      // | || [B.2] M_28C     ||
                    DIAG_CLI_ARGS_BAD_ARITY, "'track' requires exactly one <track_dir>",                             // | || [B.2] M_28D     ||
                ));                                                                                                  // | || [B.2] M_28E     ||
            }                                                                                                        // | || [B.2] M_28F     ||
            CheckCmd::Track { dir: PathBuf::from(rest[0]) }                                                          // | || [B.2] M_28G     ||
        }                                                                                                            // | || [B.2] M_28Z     ||
        "version" => { require_no_operands("version", rest)?; CheckCmd::Version }                                    // | || [B.2] M_29      ||
        "help" => {                                                                                                  // | || [B.2] M_30A     ||
            if rest.len() > 1 {                                                                                      // | || [B.2] M_30B     ||
                return Err(CliError::with_code(                                                                      // | || [B.2] M_30C     ||
                    DIAG_CLI_ARGS_BAD_ARITY, "'help' accepts at most one topic",                                     // | || [B.2] M_30D     ||
                ));                                                                                                  // | || [B.2] M_30E     ||
            }                                                                                                        // | || [B.2] M_30F     ||
            let topic = rest.first().map(|s| canonical_command_name(s).unwrap_or(s).to_string());                    // | || [B.2] M_30G     ||
            CheckCmd::Help { topic }                                                                                 // | || [B.2] M_30H     ||
        }                                                                                                            // | || [B.2] M_30Z     ||
        other => {                                                                                                   // | || [B.2] M_UK0     ||
            return Err(CliError::with_code(                                                                          // | || [B.2] M_UK1     ||
                DIAG_CLI_ARGS_UNKNOWN_FLAG,                                                                          // | || [B.2] M_UK2     ||
                format!("unknown subcommand '{other}' (run 'omnicheck --help')"),                                    // | || [B.2] M_UK3     ||
            ));                                                                                                      // | || [B.2] M_UK4     ||
        }                                                                                                            // | || [B.2] M_UKE     ||
    };                                                                                                               // | || [B.2] PCA_ME    ||
    Ok(CheckInvocation { opts, cmd })                                                                              // ==| || [B.2] PCA_RET   ||
}                                                                                                                    // | || [B.2] FN_PCAE   ||
fn find_custom_subcommand_index(args: &[String], name: &str) -> Option<usize> {                                      // | || [B.2] FN_FCS    ||
    let mut dummy = GlobalOpts::default();                                                                           // | || [B.2] FCS_0     ||
    let mut help = false;                                                                                            // | || [B.2] FCS_1     ||
    let mut ver = false;                                                                                             // | || [B.2] FCS_2     ||
    let mut i = 0usize;                                                                                              // | || [B.2] FCS_3     ||
    while i < args.len() {                                                                                           // | || [B.2] FCS_LP    ||
        match try_consume_global_flag(args, &mut i, &mut dummy, &mut help, &mut ver) {                               // | || [B.2] FCS_M     ||
            Ok(FlagStep::Consumed) => {}                                                                             // | || [B.2] FCS_C     ||
            Ok(FlagStep::DoubleDash) | Err(_) => return None,                                                        // | || [B.2] FCS_D     ||
            Ok(FlagStep::NotAnOption) => return (args[i] == name).then_some(i),                                      // | || [B.2] FCS_N     ||
        }                                                                                                            // | || [B.2] FCS_ME    ||
    }                                                                                                                // | || [B.2] FCS_LPE   ||
    None                                                                                                             // | || [B.2] FCS_RET   ||
}                                                                                                                    // | || [B.2] FN_FCSE   ||
fn parse_seal_invocation(args: &[String], seal_idx: usize) -> Result<CheckInvocation, CliError> {                    // | || [B.2] FN_PSI    ||
    let (mut opts, _, help_head, _) = collect_check_tokens(&args[..seal_idx])?;                                      // | || [B.2] PSI_HD    ||
    if help_head {                                                                                                   // | || [B.2] PSI_HH0   ||
        let cmd = CheckCmd::Help { topic: Some("seal".to_string()) };                                                // | || [B.2] PSI_HH0B  ||
        return Ok(CheckInvocation { opts, cmd });                                                                    // | || [B.2] PSI_HH1   ||
    }                                                                                                                // | || [B.2] PSI_HHE   ||
    let mut study_q: Option<String> = None;                                                                          // | || [B.2] PSI_01    ||
    let mut limit = 12usize;                                                                                         // | || [B.2] PSI_02    ||
    let mut unclaimed_only = false;                                                                                  // | || [B.2] PSI_03    ||
    let mut for_kjv = false;                                                                                         // | || [B.2] PSI_04    ||
    let mut for_web = false;                                                                                         // | || [B.2] PSI_05    ||
    let mut with_kjv: Option<String> = None;                                                                         // | || [B.2] PSI_06    ||
    let mut ground = false;                                                                                          // | || [B.2] PSI_07    ||
    let mut book_filter: Option<String> = None;                                                                      // | || [B.2] PSI_08    ||
    let mut testament_filter: Option<String> = None;                                                                 // | || [B.2] PSI_09    ||
    let mut cube_filter: Option<(usize, usize)> = None;                                                              // | || [B.2] PSI_10    ||
    let mut content_seed: Option<String> = None;                                                                     // | || [B.2] PSI_11    ||
    let mut do_mint = false;                                                                                         // | || [B.2] PSI_12    ||
    let mut do_remint = false;                                                                                       // | || [B.2] PSI_13    ||
    let mut do_verify = false;                                                                                       // | || [B.2] PSI_14    ||
    let mut file_id = String::new();                                                                                 // | || [B.2] PSI_15    ||
    let mut file_path = String::new();                                                                               // | || [B.2] PSI_16    ||
    let mut group_tag = String::new();                                                                               // | || [B.2] PSI_17    ||
    let mut kjv_ref = String::new();                                                                                 // | || [B.2] PSI_18    ||
    let mut web_ref = String::new();                                                                                 // | || [B.2] PSI_19    ||
    let mut principle = String::new();                                                                               // | || [B.2] PSI_20    ||
    let mut explicit_third: Option<String> = None;                                                                   // | || [B.2] PSI_21    ||
    let mut ledger_path: Option<PathBuf> = None;                                                                     // | || [B.2] PSI_22    ||
    let mut verify_paths: Vec<PathBuf> = Vec::new();                                                                 // | || [B.2] PSI_23    ||
    let mut seal_open = false;                                                                                       // | || [B.2] PSI_24    ||
    let mut seal_close = false;                                                                                      // | || [B.2] PSI_25    ||
    let mut seal_cross = false;                                                                                      // | || [B.2] PSI_26    ||
    let mut bootstrap = false;                                                                                       // | || [B.2] PSI_27    ||
    let mut tail_help = false;                                                                                       // | || [B.2] PSI_28    ||
    let mut tail_ver = false;                                                                                        // | || [B.2] PSI_29    ||
    let tail = &args[seal_idx + 1..];                                                                                // | || [B.2] PSI_TL    ||
    let mut i = 0usize;                                                                                              // | || [B.2] PSI_I     ||
    while i < tail.len() {                                                                                           // | || [B.2] PSI_LP    ||
        let tok = tail[i].as_str();                                                                                  // | || [B.2] PSI_TK    ||
        let next_val = |idx: &mut usize, flag: &str| -> Result<String, CliError> {                                   // | || [B.2] PSI_NV0   ||
            let v = tail.get(*idx + 1).ok_or_else(|| CliError::with_code(                                            // | || [B.2] PSI_NV1   ||
                DIAG_CLI_ARGS_BAD_ARITY, format!("{flag} requires a value"),                                         // | || [B.2] PSI_NV2   ||
            ))?;                                                                                                     // | || [B.2] PSI_NV3   ||
            *idx += 2;                                                                                               // | || [B.2] PSI_NV4   ||
            Ok(v.clone())                                                                                            // | || [B.2] PSI_NV5   ||
        };                                                                                                           // | || [B.2] PSI_NVE   ||
        match tok {                                                                                                  // | || [B.2] PSI_M     ||
            "--study" => study_q = Some(next_val(&mut i, "--study")?),                                               // | || [B.2] PS_01     ||
            "--limit" => {                                                                                           // | || [B.2] PS_02A    ||
                let raw = next_val(&mut i, "--limit")?;                                                              // | || [B.2] PS_02B    ||
                limit = raw.parse().map_err(|_| CliError::with_code(                                                 // | || [B.2] PS_02C    ||
                    DIAG_CLI_ARGS_BAD_VALUE, format!("invalid --limit '{raw}'"),                                     // | || [B.2] PS_02D    ||
                ))?;                                                                                                 // | || [B.2] PS_02E    ||
            }                                                                                                        // | || [B.2] PS_02Z    ||
            "--unclaimed" => { unclaimed_only = true; i += 1; }                                                      // | || [B.2] PS_03     ||
            "--for-kjv" => { for_kjv = true; i += 1; }                                                               // | || [B.2] PS_04     ||
            "--for-web" => { for_web = true; i += 1; }                                                               // | || [B.2] PS_05     ||
            "--with-kjv" => with_kjv = Some(next_val(&mut i, "--with-kjv")?),                                        // | || [B.2] PS_06     ||
            "--ground" => { ground = true; i += 1; }                                                                 // | || [B.2] PS_07     ||
            "--book" => book_filter = Some(next_val(&mut i, "--book")?),                                             // | || [B.2] PS_08     ||
            "--testament" => {                                                                                       // | || [B.2] PS_09A    ||
                let raw = next_val(&mut i, "--testament")?.to_ascii_uppercase();                                     // | || [B.2] PS_09B    ||
                if raw != "OT" && raw != "NT" {                                                                      // | || [B.2] PS_09C    ||
                    return Err(CliError::with_code(                                                                  // | || [B.2] PS_09D    ||
                        DIAG_CLI_ARGS_BAD_VALUE,                                                                     // | || [B.2] PS_09E    ||
                        format!("invalid --testament '{raw}' (expected OT or NT)"),                                  // | || [B.2] PS_09F    ||
                    ));                                                                                              // | || [B.2] PS_09G    ||
                }                                                                                                    // | || [B.2] PS_09H    ||
                testament_filter = Some(raw);                                                                        // | || [B.2] PS_09I    ||
            }                                                                                                        // | || [B.2] PS_09Z    ||
            "--cube" => {                                                                                            // | || [B.2] PS_10A    ||
                let raw = next_val(&mut i, "--cube")?;                                                               // | || [B.2] PS_10B    ||
                cube_filter = Some(parse_cube_flag(&raw)?);                                                          // | || [B.2] PS_10C    ||
            }                                                                                                        // | || [B.2] PS_10Z    ||
            "--for-content" => content_seed = Some(next_val(&mut i, "--for-content")?),                              // | || [B.2] PS_11     ||
            "--mint" => { do_mint = true; i += 1; }                                                                  // | || [B.2] PS_12     ||
            "--open" => { seal_open = true; i += 1; }                                                                // | || [B.2] PS_13     ||
            "--close" => { seal_close = true; i += 1; }                                                              // | || [B.2] PS_14     ||
            "--cross-lock" => {                                                                                      // | || [B.2] PS_15A    ||
                seal_cross = true;                                                                                   // | || [B.2] PS_15B    ||
                if let Some(nt) = tail.get(i + 1) && !nt.starts_with('-') {                                          // | || [B.2] PS_15C    ||
                    explicit_third = Some(nt.clone());                                                               // | || [B.2] PS_15D    ||
                    i += 2;                                                                                          // | || [B.2] PS_15E    ||
                } else { i += 1; }                                                                                   // | || [B.2] PS_15F    ||
            }                                                                                                        // | || [B.2] PS_15Z    ||
            "--third" => explicit_third = Some(next_val(&mut i, "--third")?),                                        // | || [B.2] PS_16     ||
            "--bootstrap" => { bootstrap = true; i += 1; }                                                           // | || [B.2] PS_17     ||
            "--remint" => { do_remint = true; i += 1; }                                                              // | || [B.2] PS_18     ||
            "--verify" => { do_verify = true; i += 1; }                                                              // | || [B.2] PS_19     ||
            "--id" => file_id = next_val(&mut i, "--id")?,                                                           // | || [B.2] PS_20     ||
            "--file" => file_path = next_val(&mut i, "--file")?,                                                     // | || [B.2] PS_21     ||
            "--group" => group_tag = next_val(&mut i, "--group")?,                                                   // | || [B.2] PS_22     ||
            "--kjv" => kjv_ref = next_val(&mut i, "--kjv")?,                                                         // | || [B.2] PS_23     ||
            "--web" => web_ref = next_val(&mut i, "--web")?,                                                         // | || [B.2] PS_24     ||
            "--principle" => principle = next_val(&mut i, "--principle")?,                                           // | || [B.2] PS_25     ||
            "--ledger" => ledger_path = Some(PathBuf::from(next_val(&mut i, "--ledger")?)),                          // | || [B.2] PS_26     ||
            _ => match try_consume_global_flag(                                                                      // | || [B.2] PS_G0     ||
                tail, &mut i, &mut opts, &mut tail_help, &mut tail_ver,                                              // | || [B.2] PS_G1     ||
            )? {                                                                                                     // | || [B.2] PS_G2     ||
                FlagStep::Consumed => {                                                                              // | || [B.2] PS_GC0    ||
                    if tail_help {                                                                                   // | || [B.2] PS_GC1    ||
                        return Ok(CheckInvocation {                                                                  // | || [B.2] PS_GC2    ||
                            opts, cmd: CheckCmd::Help { topic: Some("seal".to_string()) },                           // | || [B.2] PS_GC3    ||
                        });                                                                                          // | || [B.2] PS_GC4    ||
                    }                                                                                                // | || [B.2] PS_GC5    ||
                    if tail_ver {                                                                                    // | || [B.2] PS_GC6    ||
                        return Err(CliError::with_code(                                                              // | || [B.2] PS_GC7    ||
                            DIAG_CLI_ARGS_BAD_ARITY, "unexpected -V/--version with 'seal'",                          // | || [B.2] PS_GC8    ||
                        ));                                                                                          // | || [B.2] PS_GC9    ||
                    }                                                                                                // | || [B.2] PS_GCE    ||
                }                                                                                                    // | || [B.2] PS_GCZ    ||
                FlagStep::DoubleDash => {                                                                            // | || [B.2] PS_DD0    ||
                    for p in &tail[i..] { verify_paths.push(PathBuf::from(p)); }                                     // | || [B.2] PS_DD1    ||
                    break;                                                                                           // | || [B.2] PS_DD2    ||
                }                                                                                                    // | || [B.2] PS_DDE    ||
                FlagStep::NotAnOption => { verify_paths.push(PathBuf::from(tok)); i += 1; }                          // | || [B.2] PS_NO     ||
            },                                                                                                       // | || [B.2] PS_GE     ||
        }                                                                                                            // | || [B.2] PSI_ME    ||
    }                                                                                                                // | || [B.2] PSI_LPE   ||
    let do_study = study_q.is_some() || cube_filter.is_some() || content_seed.is_some();                             // | || [B.2] PSI_ST    ||
    let modes = usize::from(do_study) + usize::from(do_mint) + usize::from(do_remint)                                // | || [B.2] PSI_MD1   ||
        + usize::from(do_verify);                                                                                    // | || [B.2] PSI_MD2   ||
    if modes != 1 {                                                                                                  // | || [B.2] PSI_M0    ||
        return Err(CliError::with_code(                                                                              // | || [B.2] PSI_M1    ||
            DIAG_CLI_ARGS_BAD_ARITY,                                                                                 // | || [B.2] PSI_M2    ||
            "'seal' requires --study <q>, --mint, --remint <files>, or --verify <files>",                            // | || [B.2] PSI_M3    ||
        ));                                                                                                          // | || [B.2] PSI_M4    ||
    }                                                                                                                // | || [B.2] PSI_M5    ||
    let seal_cmd = if do_study {                                                                                     // | || [B.2] PSI_B0    ||
        SealCmd::Study {                                                                                             // | || [B.2] PSI_B1    ||
            query: study_q.unwrap_or_default(), limit, ledger_path, unclaimed_only, for_kjv,                         // | || [B.2] PSI_B2    ||
            for_web, with_kjv, ground, book_filter, testament_filter, cube_filter, content_seed,                     // | || [B.2] PSI_B3    ||
            group_affinity: (!group_tag.is_empty()).then_some(group_tag),                                            // | || [B.2] PSI_B4    ||
        }                                                                                                            // | || [B.2] PSI_B5    ||
    } else if do_mint {                                                                                              // | || [B.2] PSI_MNT   ||
        let mf = usize::from(seal_open) + usize::from(seal_close) + usize::from(seal_cross);                         // | || [B.2] PSI_MF    ||
        if mf > 1 {                                                                                                  // | || [B.2] PSI_MF0   ||
            return Err(CliError::with_code(                                                                          // | || [B.2] PSI_MF1   ||
                DIAG_CLI_ARGS_BAD_VALUE,                                                                             // | || [B.2] PSI_MF2   ||
                "'seal --mint' accepts at most one of --open, --close, or --cross-lock",                             // | || [B.2] PSI_MF3   ||
            ));                                                                                                      // | || [B.2] PSI_MF4   ||
        }                                                                                                            // | || [B.2] PSI_MFE   ||
        let seal_mode = if seal_cross {                                                                              // | || [B.2] PSI_SM0   ||
            crate::scripture::SealMode::CrossLock                                                                    // | || [B.2] PSI_SM1   ||
        } else if seal_close {                                                                                       // | || [B.2] PSI_SM2   ||
            crate::scripture::SealMode::Close                                                                        // | || [B.2] PSI_SM3   ||
        } else {                                                                                                     // | || [B.2] PSI_SM4   ||
            crate::scripture::SealMode::Open                                                                         // | || [B.2] PSI_SM5   ||
        };                                                                                                           // | || [B.2] PSI_SME   ||
        if file_id.is_empty() || file_path.is_empty() || group_tag.is_empty()                                        // | || [B.2] PSI_RQ0   ||
            || kjv_ref.is_empty() || web_ref.is_empty() || principle.is_empty()                                      // | || [B.2] PSI_RQ1   ||
        {                                                                                                            // | || [B.2] PSI_RQ2   ||
            return Err(CliError::with_code(                                                                          // | || [B.2] PSI_RQ3   ||
                DIAG_CLI_ARGS_BAD_ARITY,                                                                             // | || [B.2] PSI_RQ4   ||
                "'seal --mint' requires --id, --file, --group, --kjv, --web, and --principle",                       // | || [B.2] PSI_RQ5   ||
            ));                                                                                                      // | || [B.2] PSI_RQ6   ||
        }                                                                                                            // | || [B.2] PSI_RQE   ||
        SealCmd::Mint {                                                                                              // | || [B.2] PSI_ML0   ||
            file_id, file_path, group_tag, kjv_ref, web_ref, principle, seal_mode,                                   // | || [B.2] PSI_ML1   ||
            explicit_third, bootstrap, ledger_path,                                                                  // | || [B.2] PSI_ML2   ||
        }                                                                                                            // | || [B.2] PSI_MLE   ||
    } else if do_remint {                                                                                            // | || [B.2] PSI_RM0   ||
        if verify_paths.is_empty() {                                                                                 // | || [B.2] PSI_RM1   ||
            return Err(CliError::with_code(                                                                          // | || [B.2] PSI_RM2   ||
                DIAG_CLI_ARGS_BAD_ARITY, "'seal --remint' requires at least one file path",                          // | || [B.2] PSI_RM3   ||
            ));                                                                                                      // | || [B.2] PSI_RM4   ||
        }                                                                                                            // | || [B.2] PSI_RM5   ||
        SealCmd::Remint { paths: verify_paths, ledger_path }                                                         // | || [B.2] PSI_RM6   ||
    } else {                                                                                                         // | || [B.2] PSI_VR0   ||
        if verify_paths.is_empty() {                                                                                 // | || [B.2] PSI_VR1   ||
            return Err(CliError::with_code(                                                                          // | || [B.2] PSI_VR2   ||
                DIAG_CLI_ARGS_BAD_ARITY, "'seal --verify' requires at least one file path",                          // | || [B.2] PSI_VR3   ||
            ));                                                                                                      // | || [B.2] PSI_VR4   ||
        }                                                                                                            // | || [B.2] PSI_VR5   ||
        SealCmd::Verify { paths: verify_paths, ledger_path }                                                         // | || [B.2] PSI_VR6   ||
    };                                                                                                               // | || [B.2] PSI_BE    ||
    Ok(CheckInvocation { opts, cmd: CheckCmd::Seal(seal_cmd) })                                                    // ==| || [B.2] PSI_RET   ||
}                                                                                                                    // | || [B.2] FN_PSIE   ||
fn parse_cube_flag(raw: &str) -> Result<(usize, usize), CliError> {                                                  // | || [B.2] FN_CBF    ||
    let cleaned = raw.trim().trim_start_matches(['C', 'c', 'A', 'a']).replace(':', ".");                             // | || [B.2] CBF_CL    ||
    let (a_s, p_s) = cleaned.split_once('.').ok_or_else(|| CliError::with_code(                                      // | || [B.2] CBF_SP0   ||
        DIAG_CLI_ARGS_BAD_VALUE, format!("invalid --cube '{raw}' (expected A.P like 2.11)"),                         // | || [B.2] CBF_SP1   ||
    ))?;                                                                                                             // | || [B.2] CBF_SP2   ||
    let anchor: usize = a_s.trim().trim_start_matches(['A', 'a']).parse().map_err(|_| {                              // | || [B.2] CBF_A0    ||
        CliError::with_code(DIAG_CLI_ARGS_BAD_VALUE, format!("invalid --cube anchor '{raw}'"))                       // | || [B.2] CBF_A1    ||
    })?;                                                                                                             // | || [B.2] CBF_A2    ||
    let pos: usize = p_s.trim().trim_start_matches(['P', 'p']).parse().map_err(|_| {                                 // | || [B.2] CBF_P0    ||
        CliError::with_code(DIAG_CLI_ARGS_BAD_VALUE, format!("invalid --cube position '{raw}'"))                     // | || [B.2] CBF_P1    ||
    })?;                                                                                                             // | || [B.2] CBF_P2    ||
    if anchor >= 9 || pos >= 27 {                                                                                    // | || [B.2] CBF_RG0   ||
        return Err(CliError::with_code(                                                                              // | || [B.2] CBF_RG1   ||
            DIAG_CLI_ARGS_BAD_VALUE,                                                                                 // | || [B.2] CBF_RG2   ||
            format!("--cube '{raw}' out of range (anchor 0..8, pos 0..26)"),                                         // | || [B.2] CBF_RG3   ||
        ));                                                                                                          // | || [B.2] CBF_RG4   ||
    }                                                                                                                // | || [B.2] CBF_RGE   ||
    Ok((anchor, pos))                                                                                              // ==| || [B.2] CBF_RET   ||
}                                                                                                                    // | || [B.2] FN_CBFE   ||
fn parse_fmt_invocation(args: &[String], fmt_idx: usize) -> Result<CheckInvocation, CliError> {                      // | || [B.2] FN_PFI    ||
    let (mut opts, _, help_head, ver_head) = collect_check_tokens(&args[..fmt_idx])?;                                // | || [B.2] PFI_HD    ||
    if help_head {                                                                                                   // | || [B.2] PFI_HH0   ||
        return Ok(CheckInvocation { opts, cmd: CheckCmd::Help { topic: Some("fmt".to_string()) } });                 // | || [B.2] PFI_HH1   ||
    }                                                                                                                // | || [B.2] PFI_HHE   ||
    if ver_head {                                                                                                    // | || [B.2] PFI_VH0   ||
        return Err(CliError::with_code(                                                                              // | || [B.2] PFI_VH1   ||
            DIAG_CLI_ARGS_BAD_ARITY, "unexpected -V/--version with 'fmt'",                                           // | || [B.2] PFI_VH2   ||
        ));                                                                                                          // | || [B.2] PFI_VH3   ||
    }                                                                                                                // | || [B.2] PFI_VHE   ||
    let mut mode = FmtMode::Check;                                                                                   // | || [B.2] PFI_01    ||
    let mut mode_count = 0usize;                                                                                     // | || [B.2] PFI_02    ||
    let mut tolerance = DEFAULT_FMT_TOLERANCE;                                                                       // | || [B.2] PFI_03    ||
    let mut templates_dir: Option<PathBuf> = None;                                                                   // | || [B.2] PFI_04    ||
    let mut paths = Vec::new();                                                                                      // | || [B.2] PFI_05    ||
    let mut tail_help = false;                                                                                       // | || [B.2] PFI_06    ||
    let mut tail_ver = false;                                                                                        // | || [B.2] PFI_07    ||
    let tail = &args[fmt_idx + 1..];                                                                                 // | || [B.2] PFI_TL    ||
    let mut i = 0usize;                                                                                              // | || [B.2] PFI_I     ||
    while i < tail.len() {                                                                                           // | || [B.2] PFI_LP    ||
        let tok = tail[i].as_str();                                                                                  // | || [B.2] PFI_TK    ||
        match tok {                                                                                                  // | || [B.2] PFI_M     ||
            "--check" => { mode = FmtMode::Check; mode_count += 1; i += 1; }                                         // | || [B.2] PF_01     ||
            "--diff" => { mode = FmtMode::Diff; mode_count += 1; i += 1; }                                           // | || [B.2] PF_02     ||
            "--write" => { mode = FmtMode::Write; mode_count += 1; i += 1; }                                         // | || [B.2] PF_03     ||
            "--tolerance" => {                                                                                       // | || [B.2] PF_04A    ||
                let raw = tail.get(i + 1).ok_or_else(|| CliError::with_code(                                         // | || [B.2] PF_04B    ||
                    DIAG_CLI_ARGS_BAD_ARITY, "--tolerance requires a value (1..=24)",                                // | || [B.2] PF_04C    ||
                ))?;                                                                                                 // | || [B.2] PF_04D    ||
                tolerance = parse_tolerance_value(raw)                                                               // | || [B.2] PF_04E    ||
                    .map_err(|m| CliError::with_code(DIAG_CLI_ARGS_BAD_VALUE, m))?;                                  // | || [B.2] PF_04F    ||
                i += 2;                                                                                              // | || [B.2] PF_04G    ||
            }                                                                                                        // | || [B.2] PF_04Z    ||
            "--templates" => {                                                                                       // | || [B.2] PF_05A    ||
                let raw = tail.get(i + 1).ok_or_else(|| CliError::with_code(                                         // | || [B.2] PF_05B    ||
                    DIAG_CLI_ARGS_BAD_ARITY, "--templates requires a directory path",                                // | || [B.2] PF_05C    ||
                ))?;                                                                                                 // | || [B.2] PF_05D    ||
                if raw.is_empty() {                                                                                  // | || [B.2] PF_05E    ||
                    return Err(CliError::with_code(                                                                  // | || [B.2] PF_05F    ||
                        DIAG_CLI_ARGS_BAD_VALUE, "--templates requires a non-empty directory path",                  // | || [B.2] PF_05G    ||
                    ));                                                                                              // | || [B.2] PF_05H    ||
                }                                                                                                    // | || [B.2] PF_05I    ||
                templates_dir = Some(PathBuf::from(raw));                                                            // | || [B.2] PF_05J    ||
                i += 2;                                                                                              // | || [B.2] PF_05K    ||
            }                                                                                                        // | || [B.2] PF_05Z    ||
            _ => {                                                                                                   // | || [B.2] PF_OT0    ||
                if let Some(val) = tok.strip_prefix("--tolerance=") {                                                // | || [B.2] PF_EQ1    ||
                    tolerance = parse_tolerance_value(val)                                                           // | || [B.2] PF_EQ1A   ||
                        .map_err(|m| CliError::with_code(DIAG_CLI_ARGS_BAD_VALUE, m))?;                              // | || [B.2] PF_EQ1B   ||
                    i += 1;                                                                                          // | || [B.2] PF_EQ1C   ||
                    continue;                                                                                        // | || [B.2] PF_EQ1D   ||
                }                                                                                                    // | || [B.2] PF_EQ1E   ||
                if let Some(val) = tok.strip_prefix("--templates=") {                                                // | || [B.2] PF_EQ2    ||
                    if val.is_empty() {                                                                              // | || [B.2] PF_EQ2A   ||
                        return Err(CliError::with_code(                                                              // | || [B.2] PF_EQ2B   ||
                            DIAG_CLI_ARGS_BAD_VALUE,                                                                 // | || [B.2] PF_EQ2C   ||
                            "--templates= requires a non-empty directory path",                                      // | || [B.2] PF_EQ2D   ||
                        ));                                                                                          // | || [B.2] PF_EQ2E   ||
                    }                                                                                                // | || [B.2] PF_EQ2F   ||
                    templates_dir = Some(PathBuf::from(val));                                                        // | || [B.2] PF_EQ2G   ||
                    i += 1;                                                                                          // | || [B.2] PF_EQ2H   ||
                    continue;                                                                                        // | || [B.2] PF_EQ2I   ||
                }                                                                                                    // | || [B.2] PF_EQ2Z   ||
                match try_consume_global_flag(                                                                       // | || [B.2] PF_G0     ||
                    tail, &mut i, &mut opts, &mut tail_help, &mut tail_ver,                                          // | || [B.2] PF_G1     ||
                )? {                                                                                                 // | || [B.2] PF_G2     ||
                    FlagStep::Consumed => {                                                                          // | || [B.2] PF_GC0    ||
                        if tail_help {                                                                               // | || [B.2] PF_GC1    ||
                            return Ok(CheckInvocation {                                                              // | || [B.2] PF_GC2    ||
                                opts, cmd: CheckCmd::Help { topic: Some("fmt".to_string()) },                        // | || [B.2] PF_GC3    ||
                            });                                                                                      // | || [B.2] PF_GC4    ||
                        }                                                                                            // | || [B.2] PF_GC5    ||
                        if tail_ver {                                                                                // | || [B.2] PF_GC6    ||
                            return Err(CliError::with_code(                                                          // | || [B.2] PF_GC7    ||
                                DIAG_CLI_ARGS_BAD_ARITY, "unexpected -V/--version with 'fmt'",                       // | || [B.2] PF_GC8    ||
                            ));                                                                                      // | || [B.2] PF_GC9    ||
                        }                                                                                            // | || [B.2] PF_GCE    ||
                    }                                                                                                // | || [B.2] PF_GCZ    ||
                    FlagStep::DoubleDash => {                                                                        // | || [B.2] PF_DD0    ||
                        for p in &tail[i..] { paths.push(PathBuf::from(p)); }                                        // | || [B.2] PF_DD1    ||
                        break;                                                                                       // | || [B.2] PF_DD2    ||
                    }                                                                                                // | || [B.2] PF_DDE    ||
                    FlagStep::NotAnOption => { paths.push(PathBuf::from(tok)); i += 1; }                             // | || [B.2] PF_NO     ||
                }                                                                                                    // | || [B.2] PF_GE     ||
            }                                                                                                        // | || [B.2] PF_OTE    ||
        }                                                                                                            // | || [B.2] PFI_ME    ||
    }                                                                                                                // | || [B.2] PFI_LPE   ||
    if mode_count > 1 {                                                                                              // | || [B.2] PFI_MC0   ||
        return Err(CliError::with_code(                                                                              // | || [B.2] PFI_MC1   ||
            DIAG_CLI_ARGS_BAD_VALUE,                                                                                 // | || [B.2] PFI_MC2   ||
            "'fmt' flags --check, --diff, and --write are mutually exclusive",                                       // | || [B.2] PFI_MC3   ||
        ));                                                                                                          // | || [B.2] PFI_MC4   ||
    }                                                                                                                // | || [B.2] PFI_MCE   ||
    if paths.is_empty() {                                                                                            // | || [B.2] PFI_PE0   ||
        return Err(CliError::with_code(                                                                              // | || [B.2] PFI_PE1   ||
            DIAG_CLI_ARGS_BAD_ARITY,                                                                                 // | || [B.2] PFI_PE2   ||
            "'fmt' requires at least one file path (run 'omnicheck fmt --help')",                                    // | || [B.2] PFI_PE3   ||
        ));                                                                                                          // | || [B.2] PFI_PE4   ||
    }                                                                                                                // | || [B.2] PFI_PEE   ||
    Ok(CheckInvocation {                                                                                             // | || [B.2] PFI_OK0   ||
        opts, cmd: CheckCmd::Fmt(FmtCmd { mode, tolerance, templates_dir, paths }),                                  // | || [B.2] PFI_OK1   ||
    })                                                                                                             // ==| || [B.2] PFI_RET   ||
}                                                                                                                    // | || [B.2] FN_PFIE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Argument Parse Evaluator | Z=0 PROTOCOL SURFACE ]-----------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Classifies `Result<CheckInvocation, CliError>` cleanly into `CliArgsStatus`.                        | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Drives Block 4 Proof Sheet and Block 5 Flight Card cleanly with zero disk I/O.                      | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `eval_args_status` inside `B.3.1` distinguishing actionable commands from Help/Version `Await`.| || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Parse Status Selector ([STD]) ]--------------------------------------------------------  | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_args_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Classifies a `parse_check_args` result into a quad-state [`CliArgsStatus`].
 *
 * # Arguments
 * - `parsed`: Result returned by [`parse_check_args`].
 *
 * # Returns
 * `Proceed` for actionable commands, `Await` for `Help`/`Version`, or `Rollback` on `Err`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `Err(e)` carries `e.diag_code` (`[E-CLI-0101..0103]`).
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub fn eval_args_status(parsed: &Result<CheckInvocation, CliError>) -> CliArgsStatus {                               // | || [B.3] FN_EV     ||
    match parsed {                                                                                                   // | || [B.3] EV_M      ||
        Ok(inv) if matches!(inv.cmd, CheckCmd::Help { .. } | CheckCmd::Version) => {                                 // | || [B.3] EV_A0     ||
            CliArgsStatus::Await                                                                                     // | || [B.3] EV_A      ||
        }                                                                                                            // | || [B.3] EV_AE     ||
        Ok(_) => CliArgsStatus::Proceed,                                                                           // ==| || [B.3] EV_P      ||
        Err(_) => CliArgsStatus::Rollback,                                                                           // | || [B.3] EV_R      ||
    }                                                                                                                // | || [B.3] EV_ME     ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Parses flags, short clusters (`-vs`), and all 32 commands with clear error hints.      : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Covers all 23 auditors (`shell`, `json`, `jsonc`, `tape`, `omni-tape`,           : || [B.4] INTERMED  ||
// ||   :   `framework`, `metadata..closing`), `auditors`, `fmt`, and `seal` while stamping exact DAR error codes.      : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9B `rust_body.lib` decoupling `omnitool` parsing into     : || [B.4] ENGINE    ||
// ||   :   `toolchain.rs` with strict `no_leak=true` separation ahead of Block 4 `A.1..A.5` proof synthesis.           : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9B Args 4x4 DAR    | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-9B POSIX Parser 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]--------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-9B zero-dep POSIX parser 4x4 bench verifying flags, scopes & all 32 commands.   | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x02`, exit codes & 12B/16B PODs.    | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `args_self_audit` proving option predicates, clusters & unknown rejections.  | || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `args_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.         | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite across all new verbs, `--`, Proof & Commit.   | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `args_proof_sheet` (16B POD, 1x eval, earned baton `0x02`).       | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (Help/Version) | -1:ROLLBACK (E-CLI-0101..0103) | NULL:HALT (E-CLI-0104).    | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Parser Calipers) | Z=0 CALIBERS ]---------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time `const _: () = assert!` calipers across Rev 5, `0x02`, exits & POD sizes.      | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if POSIX exit status codes, baton bit, or POD sizes ever drift.       | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` before Block 5 constructs `CliArgsFlightCard`.            | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Parser ABI, Exit-Code & POD Layout Calipers ([MIN/REQ]) ]----------------------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Calipers ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CLI_ARGS_INTERFACE_REV == 5 && CLI_ARGS_REV == 5);                                           // ==| || [A.1] REV_PIN   ||
const _: () = assert!(CLI_ARGS_BATON_BIT == 0x02);                                                                 // ==| || [A.1] BIT_PIN   ||
const _: () = assert!(EXIT_PROCEED == 0 && EXIT_ROLLBACK == 1 && EXIT_USAGE == 2);                                 // ==| || [A.1] EXIT_PIN  ||
const _: () = assert!(core::mem::size_of::<CliArgsFlightCard>() == 12);                                            // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CliArgsProofSheet>() == 16);                                            // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CliArgsStatus::Proceed as i8) == 1 && (CliArgsStatus::Await as i8) == 0                                         // | || [A.1] T4_POS    ||
        && (CliArgsStatus::Rollback as i8) == -1 && (CliArgsStatus::Halt as i8) == -2                                // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Parser Self-Audit) | Z=0 RUNTIME PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `args_self_audit` proving option detection, short clusters, new verbs & unknown rejections.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees bad flags fail closed with coded `DIAG_CLI_ARGS_*` before any command can dispatch.      | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Pure in-memory argv probes invoked by Block 4 Triad and `cli::mod::cli_self_audit()`.               | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Option & POSIX Parser Probe ([MIN/REQ]) ]-----------------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `args_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Verifies option detection, short-flag clustering, and fault rejection for `cli::args`.
 *
 * # Arguments
 * None (pure in-memory argv verification; zero disk I/O).
 *
 * # Returns
 * `Ok(())` when option predicates, `-vs` clustering, new 23-auditor verbs, and rejections hold.
 *
 * # Errors
 * Returns `Err("[E-CLI-0104] cli::args self-audit failed: ...")` on any parser drift.
 *
 * # Panics & Invariants
 * Never panics; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Failure trips `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn args_self_audit() -> Result<(), &'static str> {                                                               // | || [A.2] SELF      ||
    let _ = DIAG_CLI_ARGS_SELF_AUDIT_HALT;                                                                           // | || [A.2] SA_D0     ||
    if BINARY_NAME.is_empty() || TOOLCHAIN_BINARY_NAME.is_empty() || BINARY_VERSION.is_empty() {                     // | || [A.2] SA_ID0    ||
        return Err("[E-CLI-0104] cli::args self-audit failed: empty binary identity");                               // | || [A.2] SA_ID1    ||
    }                                                                                                                // | || [A.2] SA_IDE    ||
    if !is_option_flag("--json") || !is_option_flag("-v") || is_option_flag("--") {                                  // | || [A.2] SA_OPT0   ||
        return Err("[E-CLI-0104] cli::args self-audit failed: option predicate drifted");                            // | || [A.2] SA_OPT1   ||
    }                                                                                                                // | || [A.2] SA_OPTE   ||
    let bogus = vec!["doc".to_string(), "--unknown-flag".to_string()];                                               // | || [A.2] SA_BOG    ||
    match parse_check_args(&bogus) {                                                                                 // | || [A.2] SA_BM     ||
        Err(e) if e.diag_code == DIAG_CLI_ARGS_UNKNOWN_FLAG => {}                                                    // | || [A.2] SA_BOK    ||
        _ => return Err("[E-CLI-0104] cli::args self-audit failed: unknown flag not coded"),                         // | || [A.2] SA_BERR   ||
    }                                                                                                                // | || [A.2] SA_BE     ||
    let bundled = vec!["-vs".to_string(), "status".to_string()];                                                     // | || [A.2] SA_BND    ||
    let Ok(inv) = parse_check_args(&bundled) else {                                                                  // | || [A.2] SA_B0     ||
        return Err("[E-CLI-0104] cli::args self-audit failed: short bundle -vs failed");                             // | || [A.2] SA_B1     ||
    };                                                                                                               // | || [A.2] SA_B2     ||
    let sh = vec!["sh".to_string(), "run.sh".to_string()];                                                           // | || [A.2] SA_SH     ||
    let asm_v = vec!["nasm".to_string(), "boot.asm".to_string()];                                                    // | || [A.2] SA_ASM    ||
    let ld_v = vec!["linker".to_string(), "kernel.ld".to_string()];                                                  // | || [A.2] SA_LD     ||
    let meta = vec!["meta".to_string(), "a.rs".to_string()];                                                         // | || [A.2] SA_MT     ||
    if !inv.opts.verbose || !inv.opts.strict || inv.cmd != CheckCmd::Status                                          // | || [A.2] SA_C1     ||
        || !matches!(parse_check_args(&sh), Ok(x) if matches!(x.cmd, CheckCmd::Shell { .. }))                        // | || [A.2] SA_C2     ||
        || !matches!(parse_check_args(&asm_v), Ok(x) if matches!(x.cmd, CheckCmd::Asm { .. }))                       // | || [A.2] SA_C2B    ||
        || !matches!(parse_check_args(&ld_v), Ok(x) if matches!(x.cmd, CheckCmd::Ld { .. }))                         // | || [A.2] SA_C2C    ||
        || !matches!(                                                                                                // | || [A.2] SA_C3A    ||
            parse_check_args(&meta),                                                                                 // | || [A.2] SA_C3B    ||
            Ok(x) if matches!(x.cmd, CheckCmd::Block { kind: FrameworkBlockKind::Metadata, .. })                     // | || [A.2] SA_C3C    ||
        )                                                                                                            // | || [A.2] SA_C3D    ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-CLI-0104] cli::args self-audit failed: parser contract drifted");                             // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `args_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.        | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if self-audit breaks before Block 5 emits Flight Cards or commits batons.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `args_self_audit`, `parse_check_args`, and `eval_args_status` cleanly inside `A.3.1`.      | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `args_triad_gate` & O(1) DAR Localization ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `cli::args` over `argv`, returning [`CliArgsStatus`].
 *
 * # Arguments
 * - `argv`: Candidate CLI argument slice to evaluate after `args_self_audit()` clears.
 *
 * # Returns
 * `Halt` (self-audit fail), `Rollback` (parse error), `Await` (`Help`/`Version`), or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics; runs [`args_self_audit`] fail-closed prior to parsing.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit fail -> `[E-CLI-0104]` | syntax/arity/value errors -> `[E-CLI-0101..0103]`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn args_triad_gate(argv: &[String]) -> CliArgsStatus {                                                           // | || [A.3] TRIAD_FN  ||
    if args_self_audit().is_err() { return CliArgsStatus::Halt; }                                                    // | || [A.3] GATE_WIRE ||
    eval_args_status(&parse_check_args(argv))                                                                      // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=args_self_audit@R10 | A.3=args_triad_gate@R15 | A.4=unit_suite@R5             | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies all 23-auditor verbs, aliases, `--`, DAR error codes, Proof Sheet & C.4 Commit Law.       | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline CLI Args Tests ([STD]) ]------------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    fn v(items: &[&str]) -> Vec<String> { items.iter().map(|s| (*s).to_string()).collect() }                         // | || [A.4] HLP_V     ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_args_sec1_always_pass_new_verbs_and_aliases() {                                                          // | || [A.4] SEC1_PASS ||
        let p = |xs: &[&str]| parse_check_args(&v(xs)).unwrap().cmd;                                                 // | || [A.4] T1_P      ||
        assert!(matches!(p(&["auditors"]), CheckCmd::Auditors));                                                     // | || [A.4] T1_1      ||
        assert!(matches!(p(&["sh", "a.sh"]), CheckCmd::Shell { .. }));                                               // | || [A.4] T1_2      ||
        assert!(matches!(p(&["json", "a.json"]), CheckCmd::Json { .. }));                                            // | || [A.4] T1_3      ||
        assert!(matches!(p(&["jsonc", "a.jsonc"]), CheckCmd::Jsonc { .. }));                                         // | || [A.4] T1_4      ||
        assert!(matches!(p(&["nasm", "boot.asm"]), CheckCmd::Asm { .. }));                                           // | || [A.4] T1_4B     ||
        assert!(matches!(p(&["linker", "link.ld"]), CheckCmd::Ld { .. }));                                           // | || [A.4] T1_4C     ||
        assert!(matches!(p(&["tape", "a.tape"]), CheckCmd::Tape { .. }));                                            // | || [A.4] T1_5      ||
        assert!(matches!(p(&["omni-tape", "a.omni"]), CheckCmd::OmniTape { .. }));                                   // | || [A.4] T1_6      ||
        assert!(matches!(p(&["fw", "a.rs"]), CheckCmd::Framework { .. }));                                           // | || [A.4] T1_7      ||
        assert!(matches!(                                                                                            // | || [A.4] T1_8A     ||
            p(&["close", "a.rs"]),                                                                                   // | || [A.4] T1_8B     ||
            CheckCmd::Block { kind: FrameworkBlockKind::Closing, .. },                                               // | || [A.4] T1_8C     ||
        ));                                                                                                          // | || [A.4] T1_8E     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_args_sec2_never_fail_coded_usage_errors() {                                                              // | || [A.4] SEC2_FAIL ||
        let e1 = parse_check_args(&v(&["--bogus"])).unwrap_err();                                                    // | || [A.4] T2_1      ||
        assert_eq!(e1.diag_code, DIAG_CLI_ARGS_UNKNOWN_FLAG);                                                        // | || [A.4] T2_2      ||
        let e2 = parse_check_args(&v(&["shell"])).unwrap_err();                                                      // | || [A.4] T2_3      ||
        assert_eq!(e2.diag_code, DIAG_CLI_ARGS_BAD_ARITY);                                                           // | || [A.4] T2_4      ||
        let e3 = parse_check_args(&v(&["--scope=bogus", "status"])).unwrap_err();                                    // | || [A.4] T2_5      ||
        assert_eq!(e3.diag_code, DIAG_CLI_ARGS_BAD_VALUE);                                                           // | || [A.4] T2_6      ||
        let ps_bad = args_proof_sheet(&v(&["shell"]));                                                               // | || [A.4] T2_PS     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T2_BTN    ||
        assert_eq!(ps_bad.escalation_code, 102);                                                                     // | || [A.4] T2_ESC    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_args_sec3_invariants_double_dash_and_help_await() {                                                      // | || [A.4] SEC3_INV  ||
        assert!(args_static_proof());                                                                                // | || [A.4] T3_1      ||
        let inv = parse_check_args(&v(&["json", "--", "-odd.json"])).unwrap();                                       // | || [A.4] T3_2      ||
        assert_eq!(inv.cmd, CheckCmd::Json { paths: vec![PathBuf::from("-odd.json")] });                             // | || [A.4] T3_3      ||
        assert_eq!(args_triad_gate(&v(&["-h"])), CliArgsStatus::Await);                                              // | || [A.4] T3_4      ||
        assert_eq!(args_triad_gate(&v(&["-V"])), CliArgsStatus::Await);                                              // | || [A.4] T3_5      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_args_sec4_emergence_proof_card_and_commit() {                                                            // | || [A.4] SEC4_EMER ||
        let ok = v(&["status"]);                                                                                     // | || [A.4] T4_OKV    ||
        let ps = args_proof_sheet(&ok);                                                                              // | || [A.4] T4_PS     ||
        let card = args_flight_card(&ok);                                                                            // | || [A.4] T4_CARD   ||
        assert!(args_self_audit().is_ok());                                                                          // | || [A.4] T4_SA     ||
        assert!(is_args_ready() && args_status() == "READY");                                                        // | || [A.4] T4_RDY    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MSK    ||
        assert_eq!(ps.earned_baton >> 16, CLI_ARGS_BATON_BIT);                                                       // | || [A.4] T4_BTN    ||
        assert_eq!(project_args_rail_label(&card), "CLEAR:PROCEED");                                                 // | || [A.4] T4_RL     ||
        assert!(can_commit_args(&card));                                                                             // | || [A.4] T4_CMT    ||
        assert_eq!(commit_args_baton(&card), Ok(CLI_ARGS_BATON_BIT));                                                // | || [A.4] T4_OK     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]---------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CliArgsProofSheet` evaluating A.1..A.4 once (`1x`) & releasing `0x02`.             | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `args_self_audit()` re-runs in Block 5 and feeds Rung-9 hub `0x7F`.            | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `args_static_proof` certifies A.1 at compile time; `args_proof_sheet` drives `C.1` in `1x`.         | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `args_static_proof` & `args_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-9B parser ABI, exit codes, baton `0x02` & POD sizes.
 *
 * # Arguments
 * None (zero-argument compile-time axiom predicate).
 *
 * # Returns
 * `true` when Rev 5, baton `0x02`, exit codes `0/1/2`, and 12B/16B POD sizes hold.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Returning `false` triggers `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn args_static_proof() -> bool {                                                                           // | || [A.5] FN_SP     ||
    CLI_ARGS_INTERFACE_REV == 5                                                                                      // | || [A.5] SP_1      ||
        && CLI_ARGS_REV == 5                                                                                         // | || [A.5] SP_2      ||
        && CLI_ARGS_BATON_BIT == 0x02                                                                                // | || [A.5] SP_3      ||
        && EXIT_PROCEED == 0 && EXIT_ROLLBACK == 1 && EXIT_USAGE == 2                                                // | || [A.5] SP_4      ||
        && core::mem::size_of::<CliArgsFlightCard>() == 12                                                           // | || [A.5] SP_5      ||
        && core::mem::size_of::<CliArgsProofSheet>() == 16                                                         // ==| || [A.5] SP_6      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`CliArgsProofSheet`].
 *
 * # Arguments
 * - `argv`: Candidate CLI argument slice evaluated inside Section 3.
 *
 * # Returns
 * Fixed 16-byte [`CliArgsProofSheet`] releasing `earned_baton` (`0x02 << 16 | ...`) strictly
 * when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` evaluation (`reserved == 0`).
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `0` | parse error -> `e.diag_code.subcode` (`101..=103`) | self-audit -> `104`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn args_proof_sheet(argv: &[String]) -> CliArgsProofSheet {                                                      // | || [A.5] FN_PS     ||
    let sec1: i8 = if args_static_proof() { 1 } else { -2 };                                                         // | || [A.5] PS_S1     ||
    let sec2: i8 = if args_self_audit().is_ok() { 1 } else { -2 };                                                   // | || [A.5] PS_S2     ||
    let parsed = parse_check_args(argv);                                                                             // | || [A.5] PS_PRS    ||
    let err_sub: u16 = match &parsed {                                                                               // | || [A.5] PS_ES0    ||
        Ok(_) => 0,                                                                                                  // | || [A.5] PS_ES1    ||
        Err(e) => e.diag_code.subcode,                                                                               // | || [A.5] PS_ES2    ||
    };                                                                                                               // | || [A.5] PS_ESE    ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_args_status(&parsed) as i8                                                                              // | || [A.5] PS_S3B    ||
    } else { CliArgsStatus::Halt as i8 };                                                                            // | || [A.5] PS_S3E    ||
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
        else if sec1 <= 0 || sec2 <= 0 { 104 }                                                                       // | || [A.5] PS_E1     ||
        else if err_sub != 0 { err_sub }                                                                             // | || [A.5] PS_E2     ||
        else { 101 };                                                                                                // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CLI_ARGS_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                   // ==| || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    CliArgsProofSheet {                                                                                              // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code,                                                          // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L3     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Catches typos, bad flags, and missing arguments immediately with clear error codes.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 6 compile-time calipers, POSIX flag self-audit, Signal Triad, DAR_MAP,     : || [A.6] INTERMED  ||
// ||   :   4-section tests, and a 16B `CliArgsProofSheet` with zero disk I/O.                                          : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9B DAR bench releasing baton `0x02` strictly when POSIX   : || [A.6] ENGINE    ||
// ||   :   parsing and `E-CLI-0101..0104` coding verify ahead of Block 5 `C.1` Flight Card & `C.4` Commit Law.         : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=cli | subsystems=3                      : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `args_flight_card`, `is_args_ready` & `args_status`.             | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Double-Rail / Tryte5 projectors + 4 safe-stop exit positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CLI_ARGS_MODULE_ID`, `CLI_ARGS_SEALED` & Block 4 A.5 proof ref. | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_args`, `commit_args_baton` & verified contract.      | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `args_proof_sheet` once (`1x`), builds 12B `CliArgsFlightCard` & readiness probes.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect prevents unverified POSIX parsers from releasing leaf baton `0x02` upward.          | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `args_flight_card`, `is_args_ready`, and `args_status` inside `C.1.1`.                              | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------  | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`CliArgsFlightCard`] from Block 4 `A.5` [`args_proof_sheet`].
 *
 * # Arguments
 * - `argv`: Candidate CLI argument slice evaluated once via [`args_proof_sheet`].
 *
 * # Returns
 * Fixed 12-byte [`CliArgsFlightCard`] packing `arg_count`, `dar_subcode`, `macro_cpi`,
 * `micro_si`, `leaf_bit` (`0x02` or `0x00`), and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation beyond `parse_check_args`; evaluates Block 4 once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Ready -> `leaf_bit = 0x02` (`Tryte5 246/245`) | fault -> `0x00` (`[E-CLI-0101..0104]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn args_flight_card(argv: &[String]) -> CliArgsFlightCard {                                                      // | || [C.1] FN_FC     ||
    let ps = args_proof_sheet(argv);                                                                                 // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    CliArgsFlightCard {                                                                                              // | || [C.1] FC_LIT    ||
        arg_count: argv.len() as u32,                                                                                // | || [C.1] FC_CNT    ||
        dar_subcode: u32::from(ps.escalation_code),                                                                  // | || [C.1] FC_DAR    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        leaf_bit: if ready { CLI_ARGS_BATON_BIT as u8 } else { 0x00 },                                               // | || [C.1] FC_BIT    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `cli::args` earns leaf baton `0x02` via [`args_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None (evaluates nominal `["status"]` probe once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/0xF6 Proceed` | `false` -> `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_args_ready() -> bool {                                                                                     // | || [C.1] FN_RDY    ||
    let probe = ["status".to_string()];                                                                              // | || [C.1] RDY_PR    ||
    args_proof_sheet(&probe).earned_baton != 0                                                                       // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-9B POSIX parser health checks.
 *
 * # Arguments
 * None (inspects [`is_args_ready`]).
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `Tryte5 246` | `"UNAVAILABLE"` -> `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn args_status() -> &'static str {                                                                               // | || [C.1] FN_STS    ||
    if is_args_ready() { "READY" } else { "UNAVAILABLE" }                                                            // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CliArgsFlightCard` onto 4 safe-stop T4 positions and Tryte5 sentinel octets.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping guarantees syntax, arity, or value faults surface immediately as `EXIT_USAGE` (`2`).  | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors `project_args_rail_label` & `project_args_tryte5` inside `C.2.1`.        | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Actionable subcommand parsed cleanly with 0 unknown options; leaf baton 0x02 )      | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Help or version inquiry parsed calmly without triggering downstream execution )     | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Unknown flag, missing operand, or invalid value -> Closing <-- Audit localization ) | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static caliper or `args_self_audit()` tripwire locks Rung-9B parser closed )        | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CliArgsFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliArgsFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `[E-CLI-0104]` | `"THROW:ROLLBACK"` -> `[E-CLI-0101..0103]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_args_rail_label(card: &CliArgsFlightCard) -> &'static str {                                     // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliArgsStatus::Halt as i8) {                                         // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CliArgsStatus::Rollback as i8) {                                                     // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CliArgsStatus::Await as i8) {                                                        // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CliArgsFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=249`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliArgsFlightCard`].
 *
 * # Returns
 * Raw Tryte5 sentinel byte: `243` (`Halt`), `249` (`TrapBounds`), `245` (`Await`), or `246`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); mirrors `project_args_rail_label` precedence.
 *
 * # Diagnostic & DAR Codes
 * - `246` Proceed | `245` Await | `249` `[E-CLI-0102..0103]` | `243` `[E-CLI-0104]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_args_tryte5(card: &CliArgsFlightCard) -> u8 {                                                   // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliArgsStatus::Halt as i8) {                                         // | || [C.2] PT5_H     ||
        243                                                                                                          // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (CliArgsStatus::Rollback as i8) {                                                     // | || [C.2] PT5_R     ||
        249                                                                                                          // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (CliArgsStatus::Await as i8) {                                                        // | || [C.2] PT5_A     ||
        245                                                                                                          // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        246                                                                                                        // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLI_ARGS_MODULE_ID` matching Block 1 `@id` and `CLI_ARGS_SEALED = 1` joint baton.        | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rung-9 hub `cli/mod.rs` an O(1) compile-time baton and unique telemetry identity string.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII module identifier verified by [`can_commit_args`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CLI_ARGS_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.args";                                 // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `cli::args` (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` for O(1) compile-time checks by `cli/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-0104 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLI_ARGS_SEALED: u32 = 1;                                                                                // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_args` & `commit_args_baton`) + contract.        | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-9B baton `0x02` ONLY on verified `+1:PROCEED` or `0:AWAIT` with zero DAR faults.      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_args` checks POD pins in `const fn`; `commit_args_baton` returns `Result`.              | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliArgsFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLI_ARGS_SEALED == 1`, `leaf_bit == 0x02`, `dar_subcode == 0`,
 * `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); refuses `-1:ROLLBACK` and `NULL:HALT` cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/245` | `false` -> `[E-CLI-0101..0104]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_args(card: &CliArgsFlightCard) -> bool {                                                     // | || [C.4] FN_CAN    ||
    CLI_ARGS_SEALED == 1                                                                                             // | || [C.4] CAN_SLD   ||
        && !CLI_ARGS_MODULE_ID.is_empty()                                                                            // | || [C.4] CAN_ID    ||
        && card.leaf_bit == (CLI_ARGS_BATON_BIT as u8)                                                               // | || [C.4] CAN_BTN   ||
        && card.dar_subcode == 0                                                                                     // | || [C.4] CAN_DAR   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (CliArgsStatus::Await as i8)                                                             // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_args`] before releasing Rung-9B baton `0x02`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliArgsFlightCard`].
 *
 * # Returns
 * `Ok(CLI_ARGS_BATON_BIT)` (`0x02`) strictly when [`can_commit_args`] returns `true`.
 *
 * # Errors
 * Returns `Err(CliArgsStatus::Halt)` (`[E-CLI-0104]`) or `Err(CliArgsStatus::Rollback)`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject commit boundary.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x02)` -> `Tryte5 246/245` | `Err(Rollback)` -> `E-CLI-0101..0103` | `Err(Halt)` -> `0104`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_args_baton(card: &CliArgsFlightCard) -> Result<u32, CliArgsStatus> {                             // | || [C.4] FN_CMT    ||
    if !can_commit_args(card) {                                                                                      // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (CliArgsStatus::Halt as i8) {                                     // | || [C.4] CMT_H     ||
            return Err(CliArgsStatus::Halt);                                                                         // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(CliArgsStatus::Rollback);                                                                         // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CLI_ARGS_BATON_BIT)                                                                                         // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Turns flags and subcommands into clear commands while explaining syntax mistakes fast. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `args_flight_card`, `is_args_ready`, `CLI_ARGS_MODULE_ID`, and         : || [C.5] INTERMED  ||
// ||   :   `CLI_ARGS_SEALED = 1` cleanly into Rung-9 hub `cli/mod.rs` with zero external CLI crates or test leakage.   : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9B Block 5 port certifying POSIX flag parsing across all  : || [C.5] ENGINE    ||
// ||   :   32 commands via 12B Flight Card, `commit_args_baton` (`0x02`) & derived ALGO-02 V2 3rd key.                 : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Valid CLI invocation parsed cleanly; 12B Flight Card commits `0x02`.       : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Help or version request settled calmly at rest with zero side effects.     : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit isolates bad flag, arity, or option value.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or failed self-audit locks Rung-9B POSIX parser closed.     : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Deuteronomy 28:29 (open:WEB) [C23.52[-0++0]]                                             : || [C.5] 3RD_KEY   ||
// ||   :   "and you shall grope at noonday, as the blind gropes in darkness, and you shall not prosper                 : || [C.5] 3RD_TXT   ||
// ||   :   in your ways: and you shall be only oppressed and robbed always, and there shall be none to                 : || [C.5] 3RD_TXT2  ||
// ||   :   save you."                                                                                                  : || [C.5] 3RD_TXT3  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
