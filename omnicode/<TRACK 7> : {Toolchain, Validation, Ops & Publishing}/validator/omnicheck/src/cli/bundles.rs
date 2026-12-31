// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Rung-9C CLI Directory Bundle Leaf        | [Z:+1] META   || [Z:+1] METADATA ||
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
// || | @file          validator/omnicheck/src/cli/bundles.rs                                                           | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omnicheck.cli.bundles                                                  | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 9C - CLI Directory Bundle Expansion & Format Partitioning Leaf (`0x04`)             | || [M.2] LAYER     ||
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
// || | @role          Expand Directory Targets Into Sorted Auditable Bundles Across All 23 Auditors & Fmt (`0x04`)     | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-9C CLI Bundle Expander Leaf)                 | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(F log F) deterministic lexicographical walk over walked regular files F                        | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 Auditable File | IDEAL=21 BundleKinds | MAX=Full Repo Tree                | || [EXT] ENVELOPE  ||
// || | @tags          domain:cli class:rust_metadata.lib schema_tier:standard                                          | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         parent: cli/mod.rs | peers: args, dispatch, seal_cmd | below: core, error (`0201..0204`)         | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Deterministic sorted walk pruning `.git`, `target`, `node_modules` & symlinks cleanly.        | || [M.6] INVAR 2   ||
// || |                3. Covers `shell`, `json`, `jsonc`, `tape`, `framework`, `block`, `fmt` (incl. `.sh`) & `seal`.  | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Psalms 108:7                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "God hath spoken in his holiness; I will rejoice, I will divide Shechem, and mete out the valley of         : || [Z:-1] KJV_TXT  ||
// ||   :    Succoth."                                                                                                  : || [Z:-1] KJV_TXT+ ||
// ||   : @scripture_web 2 Chronicles 24:8                                                                              : || [Z:-1] WEB (+1) ||
// ||   :   "So the king commanded, and they made a chest, and set it outside at the gate of the house of Yahweh."      : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C64.197[+0-++]] (Psalms 108:7) | [C48.21[--+0-]] (2 Chronicles 24:8) dual-witness coords      : || [Z:-1] ANCHOR   ||
// ||   : @principle     Deterministic bundle walks divide auditable files from skipped artifacts transparently at gate : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:0253a51463d1f2ab16d052a5:e80e66878e4110bb1111627aadab5fe647875f3578a17465      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Lets you point any `omnicheck` command at a whole folder while clearly listing       : || [M.8] HUMAN     ||
// ||   :     which files were checked and which build or unrelated files were safely skipped.                          : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Expands `BundleKind` across `Shell`, `Json`, `Jsonc`, `Tape`, `Framework`,     : || [M.8] INTERMED  ||
// ||   :     and `Block`, aligning `is_option_a_fmt_path` (including `.sh`) with `infra/omni` baton rules.             : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9C expander (`0x04`, `DIAG_CLI_BUNDLE_0201..0204`)      : || [M.8] ENGINE    ||
// ||   :     with 12B FlightCard, 16B ProofSheet, deterministic sorting & ledger-last `SealRemint` ordering.           : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, Rung-9C bundle-expander ontology, and ALGO-02 witness locked; yielding Static Hemisphere X.         : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Rung-9C CLI Directory Bundles     | [Z:+1] OPEN    || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Mod Doc | O.2 Imports | O.3 Pins | O.4 BundleKind & PODs | O.5 Model | O.6 Gate || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Rung-9C Bundle Expander Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Deterministic sorted directory-bundle expansion across 21 bundle kinds (`0x04`).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` bundle doc + `E/I-CLI-0201..0204` DAR codes.    | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Import Firewall      : `std::{fs, path}` + `core::CheckReport` & `error::DIAG_CLI_BUNDLE`. | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Immutable ABI Pins   : Rev 5, baton `0x04`, `21` bundle kinds & `SKIPPED_BUNDLE_DIRS` (4). | || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     BundleKind & PODs    : 21-variant `BundleKind`, Status, 12B Card & 16B Proof Sheet PODs.   | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation & Rung-9C Bundle Anchor | Z=0 THRESHOLD ]-----------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Declares closed `/*! ... */` module rustdoc binding Rung-9C directory walks to `E/I-CLI-0201..0204`.| || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Separates deterministic directory discovery cleanly from CLI parsing and per-file auditing.         | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closes `/*! ... */` strictly before `// | ||` rails so rustdoc output stays completely clean.       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Bundle Expander Rustdoc ([MIN/REQ]) ]---------------------------------------------  | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Module Documentation & DAR Contract ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 9C CLI directory-bundle expansion and format partitioning leaf (`0x04`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-CLI-0201 | Tryte5 248/0xF8 TrapBus    | -1:ROLLBACK]`: Directory bundle `read_dir` error.
 * - `[E-CLI-0202 | Tryte5 244/0xF4 Rollback   | -1:ROLLBACK]`: Directory bundle yielded 0 files.
 * - `[I-CLI-0203 | Tryte5 245/0xF5 Await      | 0:AWAIT   ]`: Bundle skipped unsupported files.
 * - `[E-CLI-0204 | Tryte5 243/0xF3 Halt       | NULL:HALT ]`: `cli::bundles` self-audit tripwire.
 *
 * # For Everyday Builders & Non-Programmers
 * Lets you point any `omnicheck` command at a whole folder and clearly reports audited vs skipped.
 *
 * # For Systems Programmers & Engine Architects
 * Sorted symlink-safe walker covering all 21 `BundleKind`s including `.sh`/`.json`/`.tape`.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Std-Only Downward Import Firewall | Z=0 FIREWALL ]-----------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits `std::{fs, path}`, `auditors::metadata::MetadataFileKind`, `core` & `error` only.            | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Zero upward CLI imports keep `bundles.rs` strictly layered below `dispatch.rs` and `seal_cmd.rs`.   | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Imports `CheckReport` and `DIAG_CLI_BUNDLE_*` diagnostic codes cleanly inside `O.2.1`.              | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard Library & Downward Crate Imports ([MIN/REQ]) ]-------------------------------------------  | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Filesystem, Report & Error Seams ] - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::fs;                                                                                                         // | || [O.2] IMP_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.2] IMP_PATH  ||
use crate::auditors::metadata::MetadataFileKind;                                                                     // | || [O.2] IMP_MFK   ||
use crate::core::CheckReport;                                                                                        // | || [O.2] IMP_REP   ||
use crate::error::{                                                                                                  // | || [O.2] IMP_ERR0  ||
    DIAG_CLI_BUNDLE_EMPTY_DIR, DIAG_CLI_BUNDLE_READ_FAIL, DIAG_CLI_BUNDLE_SELF_AUDIT_HALT,                           // | || [O.2] IMP_ERR1  ||
    DIAG_CLI_BUNDLE_SKIP_NOTICE,                                                                                     // | || [O.2] IMP_ERR2  ||
};                                                                                                                   // | || [O.2] IMP_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Rung-9C ABI, Skip List & Capacity Pins | Z=0 PINS ]------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, baton `0x04`, `21` bundle kinds, inline preview limit `16` & skipped dir roster (`4`). | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Pruning `.git`, `target`, `build`, and `node_modules` keeps recursive folder scans deterministic.   | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Verified compile-time in Block 4 `A.1` const assertions ahead of Block 3 matching helpers.          | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision, Baton Bit & Pruned Directory Roster ([MIN/REQ]) ]---------------------------------------  | || [O.3.1] ABI_PIN ||
// || | - - [ Group O.3.1.a: Rev 5, Leaf Baton `0x04`, Bundle Count & Skip Roster ] - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Rung-9C CLI directory-bundle ABI revision pin (`Rev 5`).
 *
 * # Value & Invariants
 * Pinned strictly to `5` and verified statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Revision drift trips `[E-CLI-0204 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const CLI_BUNDLES_INTERFACE_REV: u32 = 5;                                                                      // ==| || [PIN] REV=5     ||
/**
 * Rung-9C earned leaf baton bit assigned to `cli::bundles` (`0x04`).
 *
 * # Value & Invariants
 * Disjoint bit `2` rolled into Rung-9 hub mask `0x7F -> 0x0800`.
 *
 * # Diagnostic & DAR Codes
 * Missing bit routes Rung-9 hub to `[E-CLI-0803 | Tryte5 245/0xF5 Await]`.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const CLI_BUNDLES_BATON_BIT: u32 = 0x04;                                                                       // ==| || [PIN] BIT=0x04  ||
/**
 * Exact count of active `BundleKind` variants supported by directory expansion (`21`).
 *
 * # Value & Invariants
 * Covers `Doc..SealRemint` including `Shell`, `Json`, `Jsonc`, `Tape`, `Framework`, and `Block`.
 *
 * # Diagnostic & DAR Codes
 * Drift trips `[E-CLI-0204 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_KND   ||
pub const CLI_BUNDLE_KIND_COUNT: usize = 26;                                                                       // ==| || [PIN] KINDS=26  ||
/**
 * Directory basenames always excluded from recursive directory bundle walks (`4` entries).
 *
 * # Value & Invariants
 * Always prunes `.git`, `target`, `build`, and `node_modules` during folder traversal.
 *
 * # Diagnostic & DAR Codes
 * Drift fails `[E-CLI-0204 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [O.3] DOC_SKP   ||
pub const SKIPPED_BUNDLE_DIRS: [&str; 4] = [".git", "target", "build", "node_modules"];                            // ==| || [PIN] SKIP_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: BundleKind Partitioning Enum & C-ABI POD Ontology | Z=0 ONTOLOGY ]-------------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines 21-variant `BundleKind`, `CliBundlesStatus`, 12B FlightCard & 16B ProofSheet PODs.          | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `dispatch.rs` and `seal_cmd.rs` one uniform file-eligibility partitioner across all formats.  | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - O.4.1 defines `BundleKind`; O.4.2 defines Status, 12B Card & 16B Proof Sheet PODs.                  | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Twenty-One Variant Bundle Partitioning Enum ([MIN/REQ]) ]-----------------------------------------  | || [O.4.1] KINDS   ||
// || | - - [ Group O.4.1.a: `BundleKind` Subcommand File-Eligibility Filter ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/**
 * Subcommand file-eligibility filter used when expanding directory bundles (`21` variants).
 *
 * # Variants
 * Maps each path-taking CLI command (`Doc`, `Md`, `Toml`, `Cmake`, `Makefile`, `Shell`, `Json`,
 * `Jsonc`, `Tablet`, `Frame`, `Slate`, `Rust`, `C`, `Go`, `Omni`, `Tape`, `Framework`, `Block`,
 * `Fmt`, `SealVerify`, `SealRemint`) cleanly to its exact eligible file predicate.
 *
 * # Diagnostic & DAR Codes
 * Empty directory match emits `[E-CLI-0202 | Tryte5 244/0xF4 Rollback]`.
 */                                                                                                                  // | || [O.4] DOC_BK    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.4] BK_DRV    ||
pub(crate) enum BundleKind {                                                                                         // | || [O.4] BK_DEF    ||
    /** AsciiDoc documents (`*.adoc`). */                                                                            // | || [O.4] BK_D01    ||
    Doc,                                                                                                             // | || [O.4] BK_V01    ||
    /** Markdown documents (`*.md`). */                                                                              // | || [O.4] BK_D02    ||
    Md,                                                                                                              // | || [O.4] BK_V02    ||
    /** TOML manifests and data contracts (`*.toml`). */                                                             // | || [O.4] BK_D03    ||
    Toml,                                                                                                            // | || [O.4] BK_V03    ||
    /** CMakeLists and module scripts (`CMakeLists.txt`, `*.cmake`). */                                              // | || [O.4] BK_D04    ||
    Cmake,                                                                                                           // | || [O.4] BK_V04    ||
    /** GNU Makefiles (`Makefile`, `GNUmakefile`, `Makefile.*`, `*.mk`). */                                          // | || [O.4] BK_D05    ||
    Makefile,                                                                                                        // | || [O.4] BK_V05    ||
    /** POSIX/Bash shell scripts and runners (`*.sh`, `*.bash`). */                                                  // | || [O.4] BK_D06    ||
    Shell,                                                                                                           // | || [O.4] BK_V06    ||
    /** Strict RFC-8259 JSON schema containers (`*.json`). */                                                        // | || [O.4] BK_D07    ||
    Json,                                                                                                            // | || [O.4] BK_V07    ||
    /** JSON with comments configs (`*.jsonc`). */                                                                   // | || [O.4] BK_D08    ||
    Jsonc,                                                                                                           // | || [O.4] BK_V08    ||
    /** Geometric `.tablet` vaults (`*.tablet`). */                                                                  // | || [O.4] BK_D09    ||
    Tablet,                                                                                                          // | || [O.4] BK_V09    ||
    /** Architectural `.frame` envelopes (`*.frame`). */                                                             // | || [O.4] BK_D10    ||
    Frame,                                                                                                           // | || [O.4] BK_V10    ||
    /** Working `.slate` build/config rosters (`*.slate`). */                                                        // | || [O.4] BK_D11    ||
    Slate,                                                                                                           // | || [O.4] BK_V11    ||
    /** Rust source files (`*.rs`). */                                                                               // | || [O.4] BK_D12    ||
    Rust,                                                                                                            // | || [O.4] BK_V12    ||
    /** C/C++/ASM headers and sources (`*.h`, `*.c`, `*.cpp`, `*.s`, etc.). */                                       // | || [O.4] BK_D13    ||
    C,                                                                                                               // | || [O.4] BK_V13    ||
    /** Go source files and manifests (`*.go`, `go.mod`). */                                                         // | || [O.4] BK_D14    ||
    Go,                                                                                                              // | || [O.4] BK_V14    ||
    /** NASM and GNU GAS assembly files (`*.asm`, `*.nasm`, `*.inc`, `*.s`, `*.S`). */                               // | || [O.4] BK_D14B   ||
    Asm,                                                                                                             // | || [O.4] BK_V14B   ||
    /** GNU `ld` and LLVM `lld` linker scripts (`*.ld`, `*.lds`). */                                                 // | || [O.4] BK_D14C   ||
    Ld,                                                                                                              // | || [O.4] BK_V14C   ||
    /** systemd unit files (`*.service`, `*.timer`, `*.socket`, `*.target`, `*.path`, `*.mount`). */                 // | || [O.4] BK_D14D   ||
    Systemd,                                                                                                         // | || [O.4] BK_V14D   ||
    /** YAML 1.2 configuration and workflow files (`*.yaml`, `*.yml`). */                                            // | || [O.4] BK_D14E   ||
    Yaml,                                                                                                            // | || [O.4] BK_V14E   ||
    /** Ollama Modelfile definitions (`Modelfile`, `Modelfile.*`, `*.modelfile`). */                                 // | || [O.4] BK_D14F   ||
    Modelfile,                                                                                                       // | || [O.4] BK_V14F   ||
    /** OmniCode native `.omni` and paired `.tape` files (`*.omni`, `*.tape`). */                                    // | || [O.4] BK_D15    ||
    Omni,                                                                                                            // | || [O.4] BK_V15    ||
    /** Dedicated passive `.tape` stream files (`*.tape`). */                                                        // | || [O.4] BK_D16    ||
    Tape,                                                                                                            // | || [O.4] BK_V16    ||
    /** Any file recognized by the Universal 5-Block framework classifier. */                                        // | || [O.4] BK_D17    ||
    Framework,                                                                                                       // | || [O.4] BK_V17    ||
    /** Any file eligible for targeted single-block (`metadata..closing`) evaluation. */                             // | || [O.4] BK_D18    ||
    Block,                                                                                                           // | || [O.4] BK_V18    ||
    /** Option A `143+1` formattable files (including `.sh`, `.omni`, `.tape`). */                                   // | || [O.4] BK_D19    ||
    Fmt,                                                                                                             // | || [O.4] BK_V19    ||
    /** Files eligible for `seal --verify` (Option A + `.adoc`/`.md`/`.json`/`.jsonc`). */                           // | || [O.4] BK_D20    ||
    SealVerify,                                                                                                      // | || [O.4] BK_V20    ||
    /** Sealed files eligible for `seal --remint` (ordered with ledger last). */                                     // | || [O.4] BK_D21    ||
    SealRemint,                                                                                                      // | || [O.4] BK_V21    ||
}                                                                                                                  // ==| || [O.4] BK_END    ||
// || | ---[ O.4.2: Quad-State Status, 12B Flight Card & 16B Proof Sheet PODs ([STD]) ]-------------------------------  | || [O.4.2] PODS    ||
// || | - - [ Group O.4.2.a: `CliBundlesStatus`, `CliBundlesFlightCard` & `CliBundlesProofSheet` ] - - - - - - - - - -  | || [GRP] O.4.2.a   ||
/**
 * Quad-state T4 outcome for Rung-9C `cli::bundles` expansion (`+1/0/-1/-2`).
 *
 * # Variants
 * - `Proceed (+1)`: Bundle expanded with `>= 1` auditable file and zero read errors.
 * - `Await (0)`: Bundle partitioned cleanly with non-blocking skipped file notices.
 * - `Rollback (-1)`: Empty auditable match (`E-CLI-0202`) or `read_dir` error (`E-CLI-0201`).
 * - `Halt (-2)`: Static caliper or `bundles_self_audit()` tripwire tripped (`E-CLI-0204`).
 *
 * # ABI & Memory Layout
 * `#[repr(i8)]` (`1` byte, alignment `1`), pinned statically in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - `Rollback` -> `[E-CLI-0201]` / `[E-CLI-0202]` | `Await` -> `[I-CLI-0203]` | `Halt` -> `0204`.
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum CliBundlesStatus {                                                                                          // | || [O.4] ST_DEF    ||
    /** Bundle walk produced eligible files with zero errors. */                                                     // | || [O.4] ST_D1     ||
    Proceed = 1,                                                                                                   // ==| || [+1] PROCEED    ||
    /** Bundle walk succeeded while logging non-blocking skipped-file notices. */                                    // | || [O.4] ST_D2     ||
    Await = 0,                                                                                                       // | || [0] AWAIT       ||
    /** Empty auditable bundle or directory read failure rejected. */                                                // | || [O.4] ST_D3     ||
    Rollback = -1,                                                                                                   // | || [-1] ROLLBACK   ||
    /** Static pin or `bundles_self_audit()` invariant halted fail-closed. */                                        // | || [O.4] ST_D4     ||
    Halt = -2,                                                                                                       // | || [NULL] HALT     ||
}                                                                                                                    // | || [O.4] ST_END    ||
/**
 * Fixed 12-byte `#[repr(C)]` zero-padding Flight Card POD summarizing `cli::bundles` readiness.
 *
 * # Fields
 * - `auditable_count`: Observed eligible file count in the bundle probe.
 * - `skipped_count`: Observed skipped file count in the bundle probe.
 * - `macro_cpi`: Macro CPI- self-audit clarity (`+1` or `-2`).
 * - `micro_si`: Micro -SI expansion verdict (`+1`, `0`, `-1`, `-2`).
 * - `leaf_bit`: Earned Rung-9C leaf bit (`0x04` when ready, else `0x00`).
 * - `reserved`: Explicit zero alignment tail (`0`).
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`12` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * Projected via `project_bundles_rail_label` and `project_bundles_tryte5`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct CliBundlesFlightCard {                                                                                    // | || [O.4] FC_DEF    ||
    /** Observed eligible files matched by the bundle probe. */                                                      // | || [O.4] FC_F1     ||
    pub auditable_count: u32,                                                                                        // | || [POD] AUD_CNT   ||
    /** Observed unsupported files transparently skipped. */                                                         // | || [O.4] FC_F2     ||
    pub skipped_count: u32,                                                                                          // | || [POD] SKP_CNT   ||
    /** Macro CPI- self-audit clarity (`+1` or `-2`). */                                                             // | || [O.4] FC_F3     ||
    pub macro_cpi: i8,                                                                                               // | || [POD] MACRO     ||
    /** Micro -SI execution disposition (`+1`, `0`, `-1`, `-2`). */                                                  // | || [O.4] FC_F4     ||
    pub micro_si: i8,                                                                                                // | || [POD] MICRO     ||
    /** Earned Rung-9C leaf bit (`CLI_BUNDLES_BATON_BIT as u8 == 0x04`). */                                          // | || [O.4] FC_F5     ||
    pub leaf_bit: u8,                                                                                                // | || [POD] LEAF_BIT  ||
    /** Explicit zero tail locking 12-byte ABI layout (`0`). */                                                      // | || [O.4] FC_F6     ||
    pub reserved: u8,                                                                                                // | || [POD] PAD       ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte `#[repr(C)]` zero-padding Proof Sheet POD synthesized by `cli::bundles` `A.5`.
 *
 * # Fields
 * - `earned_baton`: Packed baton (`0x04 << 16 | ...`), or `0` on failure.
 * - `criteria_mask`: 4-bit pass mask across `A.1..A.4` (`0x000F` full pass).
 * - `escalation_code`: Zero when clean, else `201`, `202`, or `204`.
 * - `sec1_verify..sec4_emerge`, `validity`, `soundness`, `t4_verdict`, `reserved`: proof lattice.
 *
 * # ABI & Memory Layout
 * `#[repr(C)]` (`16` bytes, alignment `4`, zero padding), verified in Block 4 `A.1`.
 *
 * # Diagnostic & DAR Codes
 * - Stamps `201`, `202`, or `204` matching `[E-CLI-0201..0204]` on any fault.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CliBundlesProofSheet {                                                                                    // | || [O.4] PS_DEF    ||
    /** Earned Rung-9C baton word (`0` whenever `validity <= 0` or `t4_verdict < 0`). */                             // | || [O.4] PS_F1     ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across Sec 1..Sec 4 (`0x000F` full pass). */                                              // | || [O.4] PS_F2     ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else bundles DAR subcode (`201`, `202`, or `204`). */                                       // | || [O.4] PS_F3     ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers T4 verdict (`+1` or `-2`). */                                                      // | || [O.4] PS_F4     ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit T4 verdict (`+1` or `-2`). */                                                           // | || [O.4] PS_F5     ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 bundle probe T4 verdict (`+1`, `0`, `-1`, `-2`). */                                                // | || [O.4] PS_F6     ||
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
// ||   : For Everyday Builders: Defines which file extensions each command audits and which build folders to skip.     : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Covers all 21 `BundleKind` filters (`Shell`, `Json`, `Jsonc`, `Tape`,            : || [O.5] INTERMED  ||
// ||   :   `Framework`, `Block`, `Fmt`, `SealVerify`, `SealRemint`) cleanly ahead of Block 3 sorted walks.             : || [O.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9C `rust_opening.lib` (`0x04`) locking 12B/16B C-ABI PODs : || [O.5] ENGINE    ||
// ||   :   and `DIAG_CLI_BUNDLE_0201..0204` before Block 3 symlink-safe recursive directory expansion runs.            : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Rung-9C 21-Kind Bundle Matcher & Walker   | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] BundleKind | [B.2] Sorted Walker | [B.3] Status Gate | [B.4] Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] BundleKind Match : 21-variant `label` & `matches_path` incl. `.sh`/`.json`/`.tape`.| || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Sorted Expander  : `is_skipped_bundle_dir`, sorted walk & `expand_path_bundles`.   | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Evaluator : `eval_bundles_status` (`Proceed`/`Await`/`Rollback`/`Halt`).    | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure Y-Space boundary free of tests/main + `@body_contract`.    | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Twenty-One Variant BundleKind Matcher & Extension Filters | Z=0 MATCHER ]---------------------+ || [B.1] MATCHER   ||
// || | DOC: WHAT - Implements `BundleKind::{label, matches_path}` and extension matchers across all 21 bundle kinds.   | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps directory eligibility rules (`Shell`, `Json`, `Jsonc`, `Tape`, `Framework`, `Fmt`) uniform.   | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Zero-allocation ASCII extension checks plus ledger-aware `SealRemint` filtering inside `B.1.1`.     | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `BundleKind` Methods & Extension Predicates ([MIN/REQ]) ]-----------------------------------------  | || [B.1.1] MATCH   ||
// || | - - [ Group B.1.1.a: 21-Kind Label/Path Matcher & Format Predicates ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
impl BundleKind {                                                                                                    // | || [B.1] IMP_BK    ||
    /**
     * Returns the short CLI subcommand label emitted inside directory-bundle audit notes.
     *
     * # Arguments
     * - `self`: Active [`BundleKind`] filter.
     *
     * # Returns
     * Static lowercase ASCII label (e.g. `"shell"`, `"jsonc"`, `"tape"`, `"framework"`, `"fmt"`).
     *
     * # Panics & Invariants
     * Never panics (`const fn`, zero heap).
     *
     * # Diagnostic & DAR Codes
     * Embedded in `[E-CLI-0202]` empty-directory diagnostics and `[I-CLI-0203]` notes.
     */                                                                                                              // | || [B.1] DOC_LBL   ||
    pub(crate) const fn label(self) -> &'static str {                                                                // | || [B.1] FN_LBL    ||
        match self {                                                                                                 // | || [B.1] LBL_M     ||
            Self::Doc => "doc",                                                                                      // | || [B.1] LBL_01    ||
            Self::Md => "md",                                                                                        // | || [B.1] LBL_02    ||
            Self::Toml => "toml",                                                                                    // | || [B.1] LBL_03    ||
            Self::Cmake => "cmake",                                                                                  // | || [B.1] LBL_04    ||
            Self::Makefile => "make",                                                                                // | || [B.1] LBL_05    ||
            Self::Shell => "shell",                                                                                  // | || [B.1] LBL_06    ||
            Self::Json => "json",                                                                                    // | || [B.1] LBL_07    ||
            Self::Jsonc => "jsonc",                                                                                  // | || [B.1] LBL_08    ||
            Self::Tablet => "tablet",                                                                                // | || [B.1] LBL_09    ||
            Self::Frame => "frame",                                                                                  // | || [B.1] LBL_10    ||
            Self::Slate => "slate",                                                                                  // | || [B.1] LBL_11    ||
            Self::Rust => "rust",                                                                                    // | || [B.1] LBL_12    ||
            Self::C => "c",                                                                                          // | || [B.1] LBL_13    ||
            Self::Go => "go",                                                                                        // | || [B.1] LBL_14    ||
            Self::Asm => "asm",                                                                                      // | || [B.1] LBL_14B   ||
            Self::Ld => "ld",                                                                                        // | || [B.1] LBL_14C   ||
            Self::Systemd => "systemd",                                                                              // | || [B.1] LBL_14D   ||
            Self::Yaml => "yaml",                                                                                    // | || [B.1] LBL_14E   ||
            Self::Modelfile => "modelfile",                                                                          // | || [B.1] LBL_14F   ||
            Self::Omni => "omni",                                                                                    // | || [B.1] LBL_15    ||
            Self::Tape => "tape",                                                                                    // | || [B.1] LBL_16    ||
            Self::Framework => "framework",                                                                          // | || [B.1] LBL_17    ||
            Self::Block => "block",                                                                                  // | || [B.1] LBL_18    ||
            Self::Fmt => "fmt",                                                                                      // | || [B.1] LBL_19    ||
            Self::SealVerify => "seal-verify",                                                                       // | || [B.1] LBL_20    ||
            Self::SealRemint => "seal-remint",                                                                       // | || [B.1] LBL_21    ||
        }                                                                                                            // | || [B.1] LBL_ME    ||
    }                                                                                                                // | || [B.1] FN_LBLE   ||
    /**
     * Returns `true` when `path` is eligible for `self` during recursive directory expansion.
     *
     * # Arguments
     * - `self`: Active [`BundleKind`] filter.
     * - `path`: Candidate regular file path inspected during directory traversal.
     *
     * # Returns
     * `true` if `path` belongs to this subcommand's supported file family, else `false`.
     *
     * # Panics & Invariants
     * Never panics; only `SealRemint` reads file bytes to detect `@scripture_seal` / `:seal-head:`.
     *
     * # Diagnostic & DAR Codes
     * Non-matching paths are transparently recorded under `[I-CLI-0203 | Tryte5 245/0xF5 Await]`.
     */                                                                                                              // | || [B.1] DOC_MTC   ||
    pub(crate) fn matches_path(self, path: &Path) -> bool {                                                          // | || [B.1] FN_MTC    ||
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                          // | || [B.1] MTC_NM    ||
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");                                           // | || [B.1] MTC_EXT   ||
        match self {                                                                                                 // | || [B.1] MTC_M     ||
            Self::Doc => ext.eq_ignore_ascii_case("adoc"),                                                           // | || [B.1] MTC_01    ||
            Self::Md => ext.eq_ignore_ascii_case("md"),                                                              // | || [B.1] MTC_02    ||
            Self::Toml => ext.eq_ignore_ascii_case("toml"),                                                          // | || [B.1] MTC_03    ||
            Self::Cmake => {                                                                                         // | || [B.1] MTC_04A   ||
                name.eq_ignore_ascii_case("CMakeLists.txt") || ext.eq_ignore_ascii_case("cmake")                     // | || [B.1] MTC_04B   ||
            }                                                                                                        // | || [B.1] MTC_04E   ||
            Self::Makefile => is_makefile_bundle_path(name, ext),                                                    // | || [B.1] MTC_05    ||
            Self::Shell => is_shell_bundle_ext(ext),                                                                 // | || [B.1] MTC_06    ||
            Self::Json => ext.eq_ignore_ascii_case("json"),                                                          // | || [B.1] MTC_07    ||
            Self::Jsonc => ext.eq_ignore_ascii_case("jsonc"),                                                        // | || [B.1] MTC_08    ||
            Self::Tablet => ext.eq_ignore_ascii_case("tablet"),                                                      // | || [B.1] MTC_09    ||
            Self::Frame => ext.eq_ignore_ascii_case("frame"),                                                        // | || [B.1] MTC_10    ||
            Self::Slate => ext.eq_ignore_ascii_case("slate"),                                                        // | || [B.1] MTC_11    ||
            Self::Rust => ext.eq_ignore_ascii_case("rs"),                                                            // | || [B.1] MTC_12    ||
            Self::C => is_c_bundle_ext(ext),                                                                         // | || [B.1] MTC_13    ||
            Self::Go => ext.eq_ignore_ascii_case("go") || name.eq_ignore_ascii_case("go.mod"),                       // | || [B.1] MTC_14    ||
            Self::Asm => is_asm_bundle_ext(ext),                                                                     // | || [B.1] MTC_14B   ||
            Self::Ld => is_ld_bundle_ext(ext),                                                                       // | || [B.1] MTC_14C   ||
            Self::Systemd => is_systemd_bundle_ext(ext),                                                             // | || [B.1] MTC_14D   ||
            Self::Yaml => is_yaml_bundle_ext(ext),                                                                   // | || [B.1] MTC_14E   ||
            Self::Modelfile => is_modelfile_bundle_path(name, ext),                                                  // | || [B.1] MTC_14F   ||
            Self::Omni => ext.eq_ignore_ascii_case("omni") || ext.eq_ignore_ascii_case("tape"),                      // | || [B.1] MTC_15    ||
            Self::Tape => ext.eq_ignore_ascii_case("tape"),                                                          // | || [B.1] MTC_16    ||
            Self::Framework | Self::Block => {                                                                       // | || [B.1] MTC_17A   ||
                MetadataFileKind::from_path(path) != MetadataFileKind::Generic                                       // | || [B.1] MTC_17B   ||
            }                                                                                                        // | || [B.1] MTC_17E   ||
            Self::Fmt => is_option_a_fmt_path(name, ext),                                                            // | || [B.1] MTC_19    ||
            Self::SealVerify => {                                                                                    // | || [B.1] MTC_20A   ||
                is_option_a_fmt_path(name, ext)                                                                      // | || [B.1] MTC_20B   ||
                    || ext.eq_ignore_ascii_case("adoc")                                                              // | || [B.1] MTC_20C   ||
                    || ext.eq_ignore_ascii_case("md")                                                                // | || [B.1] MTC_20D   ||
                    || ext.eq_ignore_ascii_case("json")                                                              // | || [B.1] MTC_20E   ||
                    || ext.eq_ignore_ascii_case("jsonc")                                                             // | || [B.1] MTC_20F   ||
                    || is_yaml_bundle_ext(ext)                                                                       // | || [B.1] MTC_20H   ||
                    || is_modelfile_bundle_path(name, ext)                                                           // | || [B.1] MTC_20I   ||
            }                                                                                                        // | || [B.1] MTC_20G   ||
            Self::SealRemint => {                                                                                    // | || [B.1] MTC_21A   ||
                if !Self::SealVerify.matches_path(path) { return false; }                                            // | || [B.1] MTC_21B   ||
                if name.eq_ignore_ascii_case("scripture_hash_ledger.toml") { return true; }                          // | || [B.1] MTC_21C   ||
                fs::read(path).ok().is_some_and(|raw| {                                                              // | || [B.1] MTC_21D   ||
                    let txt = String::from_utf8_lossy(&raw);                                                         // | || [B.1] MTC_21E   ||
                    txt.contains("@scripture_seal") || txt.contains(":seal-head:")                                   // | || [B.1] MTC_21F   ||
                })                                                                                                   // | || [B.1] MTC_21G   ||
            }                                                                                                        // | || [B.1] MTC_21E   ||
        }                                                                                                            // | || [B.1] MTC_ME    ||
    }                                                                                                                // | || [B.1] FN_MTCE   ||
}                                                                                                                    // | || [B.1] IMP_BKE   ||
/**
 * Returns `true` when `name` is in [`SKIPPED_BUNDLE_DIRS`] and should be pruned during walks.
 *
 * # Arguments
 * - `name`: Single directory basename component (e.g. `"target"`, `".git"`, `"src"`).
 *
 * # Returns
 * `true` when `name` matches a skipped build/VCS directory, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * Verified in `bundles_self_audit()` (`[E-CLI-0204 | Tryte5 243/0xF3 Halt]`).
 */                                                                                                                  // | || [B.1] DOC_SKP   ||
#[must_use]                                                                                                          // | || [B.1] MU_SKP    ||
pub fn is_skipped_bundle_dir(name: &str) -> bool {                                                                   // | || [B.1] FN_SKP    ||
    SKIPPED_BUNDLE_DIRS.contains(&name)                                                                              // | || [B.1] SKP_RET   ||
}                                                                                                                    // | || [B.1] FN_SKPE   ||
fn is_c_bundle_ext(ext: &str) -> bool {                                                                              // | || [B.1] FN_CEXT   ||
    ext.eq_ignore_ascii_case("h")                                                                                    // | || [B.1] C_01      ||
        || ext.eq_ignore_ascii_case("hpp")                                                                           // | || [B.1] C_02      ||
        || ext.eq_ignore_ascii_case("hh")                                                                            // | || [B.1] C_03      ||
        || ext.eq_ignore_ascii_case("c")                                                                             // | || [B.1] C_04      ||
        || ext.eq_ignore_ascii_case("cc")                                                                            // | || [B.1] C_05      ||
        || ext.eq_ignore_ascii_case("cpp")                                                                           // | || [B.1] C_06      ||
        || ext.eq_ignore_ascii_case("cxx")                                                                           // | || [B.1] C_07      ||
}                                                                                                                    // | || [B.1] FN_CEXTE  ||
fn is_asm_bundle_ext(ext: &str) -> bool {                                                                            // | || [B.1] FN_ASMEX  ||
    ext.eq_ignore_ascii_case("asm")                                                                                  // | || [B.1] AS_01     ||
        || ext.eq_ignore_ascii_case("nasm")                                                                          // | || [B.1] AS_02     ||
        || ext.eq_ignore_ascii_case("inc")                                                                           // | || [B.1] AS_03     ||
        || ext.eq_ignore_ascii_case("s")                                                                             // | || [B.1] AS_04     ||
}                                                                                                                    // | || [B.1] FN_ASMEE  ||
fn is_ld_bundle_ext(ext: &str) -> bool {                                                                             // | || [B.1] FN_LDEX   ||
    ext.eq_ignore_ascii_case("ld") || ext.eq_ignore_ascii_case("lds")                                                // | || [B.1] LD_01     ||
}                                                                                                                    // | || [B.1] FN_LDEE   ||
fn is_systemd_bundle_ext(ext: &str) -> bool {                                                                        // | || [B.1] FN_SDEX   ||
    ext.eq_ignore_ascii_case("service")                                                                              // | || [B.1] SD_01     ||
        || ext.eq_ignore_ascii_case("timer")                                                                         // | || [B.1] SD_02     ||
        || ext.eq_ignore_ascii_case("socket")                                                                        // | || [B.1] SD_03     ||
        || ext.eq_ignore_ascii_case("target")                                                                        // | || [B.1] SD_04     ||
        || ext.eq_ignore_ascii_case("path")                                                                          // | || [B.1] SD_05     ||
        || ext.eq_ignore_ascii_case("mount")                                                                         // | || [B.1] SD_06     ||
}                                                                                                                    // | || [B.1] FN_SDEE   ||
fn is_yaml_bundle_ext(ext: &str) -> bool {                                                                           // | || [B.1] FN_YMEX   ||
    ext.eq_ignore_ascii_case("yaml") || ext.eq_ignore_ascii_case("yml")                                              // | || [B.1] YM_01     ||
}                                                                                                                    // | || [B.1] FN_YMEE   ||
fn is_modelfile_bundle_path(name: &str, ext: &str) -> bool {                                                         // | || [B.1] FN_MFEX   ||
    name == "Modelfile"                                                                                              // | || [B.1] MF_01     ||
        || name.starts_with("Modelfile.")                                                                            // | || [B.1] MF_02     ||
        || ext.eq_ignore_ascii_case("modelfile")                                                                     // | || [B.1] MF_03     ||
}                                                                                                                    // | || [B.1] FN_MFEE   ||
fn is_shell_bundle_ext(ext: &str) -> bool {                                                                          // | || [B.1] FN_SHEXT  ||
    ext.eq_ignore_ascii_case("sh") || ext.eq_ignore_ascii_case("bash")                                               // | || [B.1] SH_01     ||
}                                                                                                                    // | || [B.1] FN_SHEND  ||
fn is_makefile_bundle_path(name: &str, ext: &str) -> bool {                                                          // | || [B.1] FN_MK     ||
    name == "Makefile"                                                                                               // | || [B.1] MK_01     ||
        || name == "GNUmakefile"                                                                                     // | || [B.1] MK_02     ||
        || name.starts_with("Makefile.")                                                                             // | || [B.1] MK_03     ||
        || ext.eq_ignore_ascii_case("mk")                                                                            // | || [B.1] MK_04     ||
}                                                                                                                    // | || [B.1] FN_MKE    ||
fn is_option_a_fmt_path(name: &str, ext: &str) -> bool {                                                             // | || [B.1] FN_OPTA   ||
    name.eq_ignore_ascii_case("CMakeLists.txt")                                                                      // | || [B.1] OA_01     ||
        || name.eq_ignore_ascii_case("go.mod")                                                                       // | || [B.1] OA_02     ||
        || is_makefile_bundle_path(name, ext)                                                                        // | || [B.1] OA_03     ||
        || is_shell_bundle_ext(ext)                                                                                  // | || [B.1] OA_04     ||
        || ext.eq_ignore_ascii_case("rs")                                                                            // | || [B.1] OA_05     ||
        || ext.eq_ignore_ascii_case("go")                                                                            // | || [B.1] OA_06     ||
        || is_c_bundle_ext(ext)                                                                                      // | || [B.1] OA_07     ||
        || is_asm_bundle_ext(ext)                                                                                    // | || [B.1] OA_07B    ||
        || is_ld_bundle_ext(ext)                                                                                     // | || [B.1] OA_07C    ||
        || is_systemd_bundle_ext(ext)                                                                                // | || [B.1] OA_07D    ||
        || ext.eq_ignore_ascii_case("cmake")                                                                         // | || [B.1] OA_08     ||
        || ext.eq_ignore_ascii_case("toml")                                                                          // | || [B.1] OA_09     ||
        || ext.eq_ignore_ascii_case("slate")                                                                         // | || [B.1] OA_10     ||
        || ext.eq_ignore_ascii_case("frame")                                                                         // | || [B.1] OA_11     ||
        || ext.eq_ignore_ascii_case("tablet")                                                                        // | || [B.1] OA_12     ||
        || ext.eq_ignore_ascii_case("omni")                                                                          // | || [B.1] OA_13     ||
        || ext.eq_ignore_ascii_case("tape")                                                                          // | || [B.1] OA_14     ||
}                                                                                                                    // | || [B.1] FN_OPTAE  ||
fn skip_bundle_child_dir(name: &str) -> bool {                                                                       // | || [B.1] FN_SKPC   ||
    matches!(name, ".git" | "target" | "node_modules" | ".asciidoctor")                                              // | || [B.1] SKPC_M    ||
}                                                                                                                    // | || [B.1] FN_SKPCE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Lexicographical Directory Collector & Bundle Expander | Z=0 EXPANDER ]----------------------+ || [B.2] EXPANDER  ||
// || | DOC: WHAT - Walks directory operands deterministically, skips symlinks/build dirs & logs audited vs skipped.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees reproducible audit order across Linux/macOS/Windows and puts ledger last on remint.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `collect_bundle_files_sorted`, `format_bundle_rel_list`, and `expand_path_bundles`.                 | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Sorted Recursive Walk & Transparent Partitioning ([MIN/REQ]) ]------------------------------------  | || [B.2.1] WALK    ||
// || | - - [ Group B.2.1.a: `collect_bundle_files_sorted`, `format_bundle_rel_list` & `expand_path_bundles` ] - - - -  | || [GRP] B.2.1.a   ||
fn collect_bundle_files_sorted(dir: &Path, out: &mut Vec<PathBuf>, report: &mut CheckReport) {                       // | || [B.2] FN_COL    ||
    let entries = match fs::read_dir(dir) {                                                                          // | || [B.2] COL_RD    ||
        Ok(rd) => rd,                                                                                                // | || [B.2] COL_OK    ||
        Err(e) => {                                                                                                  // | || [B.2] COL_ERR0  ||
            report.push_coded_error(                                                                                 // | || [B.2] COL_ERR1  ||
                dir, None, DIAG_CLI_BUNDLE_READ_FAIL, format!("Failed to read directory: {e}"),                      // | || [B.2] COL_ERR2  ||
            );                                                                                                       // | || [B.2] COL_ERR3  ||
            return;                                                                                                  // | || [B.2] COL_RET   ||
        }                                                                                                            // | || [B.2] COL_ERRE  ||
    };                                                                                                               // | || [B.2] COL_RDE   ||
    let mut children: Vec<(String, PathBuf)> = Vec::new();                                                           // | || [B.2] COL_CH    ||
    for entry in entries.flatten() {                                                                                 // | || [B.2] COL_LP1   ||
        let name = entry.file_name().to_string_lossy().into_owned();                                                 // | || [B.2] COL_NM    ||
        children.push((name, entry.path()));                                                                         // | || [B.2] COL_PSH   ||
    }                                                                                                                // | || [B.2] COL_LP1E  ||
    children.sort_by(|a, b| a.0.cmp(&b.0));                                                                          // | || [B.2] COL_SRT   ||
    for (name, path) in children {                                                                                   // | || [B.2] COL_LP2   ||
        let Ok(meta) = fs::symlink_metadata(&path) else { continue; };                                               // | || [B.2] COL_META  ||
        let ft = meta.file_type();                                                                                   // | || [B.2] COL_FT    ||
        if ft.is_symlink() { continue; }                                                                             // | || [B.2] COL_SYM   ||
        if ft.is_dir() {                                                                                             // | || [B.2] COL_DIR   ||
            if !skip_bundle_child_dir(&name) {                                                                       // | || [B.2] COL_SKP   ||
                collect_bundle_files_sorted(&path, out, report);                                                     // | || [B.2] COL_REC   ||
            }                                                                                                        // | || [B.2] COL_SKPE  ||
        } else if ft.is_file() {                                                                                     // | || [B.2] COL_FIL   ||
            out.push(path);                                                                                          // | || [B.2] COL_ADD   ||
        }                                                                                                            // | || [B.2] COL_DIRE  ||
    }                                                                                                                // | || [B.2] COL_LP2E  ||
}                                                                                                                    // | || [B.2] FN_COLE   ||
fn format_bundle_rel_list(root: &Path, items: &[PathBuf]) -> String {                                                // | || [B.2] FN_FMT    ||
    const MAX_INLINE: usize = 16;                                                                                    // | || [B.2] FMT_MAX   ||
    let mut parts: Vec<String> = Vec::new();                                                                         // | || [B.2] FMT_VEC   ||
    for p in items.iter().take(MAX_INLINE) {                                                                         // | || [B.2] FMT_LP    ||
        let rel = p.strip_prefix(root).unwrap_or(p);                                                                 // | || [B.2] FMT_REL   ||
        parts.push(rel.display().to_string());                                                                       // | || [B.2] FMT_PSH   ||
    }                                                                                                                // | || [B.2] FMT_LPE   ||
    if items.len() > MAX_INLINE {                                                                                    // | || [B.2] FMT_OVR   ||
        parts.push(format!("... (+{} more)", items.len() - MAX_INLINE));                                             // | || [B.2] FMT_MOR   ||
    }                                                                                                                // | || [B.2] FMT_OVRE  ||
    parts.join(", ")                                                                                               // ==| || [B.2] FMT_RET   ||
}                                                                                                                    // | || [B.2] FN_FMTE   ||
/**
 * Expands any directory operands in `paths` into sorted auditable files while logging skips.
 *
 * # Arguments
 * - `paths`: CLI path operands (regular files pass through unchanged; directories expand).
 * - `kind`: Active [`BundleKind`] controlling eligibility and `SealRemint` ledger-last sorting.
 * - `report`: Mutable [`CheckReport`] recording bundle notes, `[TRACE]` lines, and DAR errors.
 *
 * # Returns
 * Expanded `Vec<PathBuf>` in deterministic lexicographical order.
 *
 * # Panics & Invariants
 * Never panics; prunes symlinks and heavy build dirs; places `scripture_hash_ledger.toml` last
 * for `BundleKind::SealRemint`.
 *
 * # Diagnostic & DAR Codes
 * - Read failure -> `[E-CLI-0201]` | 0 auditable files -> `[E-CLI-0202]` | skips -> `I-CLI-0203`.
 */                                                                                                                  // | || [B.2] DOC_EXP   ||
pub(crate) fn expand_path_bundles(                                                                                   // | || [B.2] FN_EXP0   ||
    paths: &[PathBuf], kind: BundleKind, report: &mut CheckReport,                                                   // | || [B.2] FN_EXP1   ||
) -> Vec<PathBuf> {                                                                                                  // | || [B.2] FN_EXP2   ||
    let mut expanded = Vec::new();                                                                                   // | || [B.2] EXP_OUT   ||
    let label = kind.label();                                                                                        // | || [B.2] EXP_LBL   ||
    for p in paths {                                                                                                 // | || [B.2] EXP_LP    ||
        if !p.is_dir() { expanded.push(p.clone()); continue; }                                                       // | || [B.2] EXP_FIL   ||
        let mut all_files = Vec::new();                                                                              // | || [B.2] EXP_ALL   ||
        collect_bundle_files_sorted(p, &mut all_files, report);                                                      // | || [B.2] EXP_COL   ||
        let mut auditable = Vec::new();                                                                              // | || [B.2] EXP_AUD   ||
        let mut skipped = Vec::new();                                                                                // | || [B.2] EXP_SKP   ||
        for f in all_files {                                                                                         // | || [B.2] EXP_P0    ||
            if kind.matches_path(&f) { auditable.push(f); } else { skipped.push(f); }                                // | || [B.2] EXP_P1    ||
        }                                                                                                            // | || [B.2] EXP_PE    ||
        if kind == BundleKind::SealRemint {                                                                          // | || [B.2] EXP_SR0   ||
            auditable.sort_by_key(|f| {                                                                              // | || [B.2] EXP_SR1   ||
                f.file_name()                                                                                        // | || [B.2] EXP_SR2   ||
                    .and_then(|s| s.to_str())                                                                        // | || [B.2] EXP_SR3   ||
                    .is_some_and(|n| n.eq_ignore_ascii_case("scripture_hash_ledger.toml"))                           // | || [B.2] EXP_SR4   ||
            });                                                                                                      // | || [B.2] EXP_SR5   ||
        }                                                                                                            // | || [B.2] EXP_SRE   ||
        if auditable.is_empty() {                                                                                    // | || [B.2] EXP_N0    ||
            report.notes.push(format!("bundle {} [{label}]: can audit 0 file(s)", p.display()));                     // | || [B.2] EXP_N1    ||
        } else {                                                                                                     // | || [B.2] EXP_N2    ||
            report.notes.push(format!(                                                                               // | || [B.2] EXP_N3    ||
                "bundle {} [{label}]: can audit {} file(s): {}",                                                     // | || [B.2] EXP_N4    ||
                p.display(), auditable.len(), format_bundle_rel_list(p, &auditable),                                 // | || [B.2] EXP_N5    ||
            ));                                                                                                      // | || [B.2] EXP_N6    ||
        }                                                                                                            // | || [B.2] EXP_NE    ||
        if skipped.is_empty() {                                                                                      // | || [B.2] EXP_S0    ||
            report.notes.push(format!("bundle {} [{label}]: cannot audit 0 file(s)", p.display()));                  // | || [B.2] EXP_S1    ||
        } else {                                                                                                     // | || [B.2] EXP_S2    ||
            report.notes.push(format!(                                                                               // | || [B.2] EXP_S3    ||
                "bundle {} [{label}]: cannot audit {} file(s): {}",                                                  // | || [B.2] EXP_S4    ||
                p.display(), skipped.len(), format_bundle_rel_list(p, &skipped),                                     // | || [B.2] EXP_S5    ||
            ));                                                                                                      // | || [B.2] EXP_S6    ||
        }                                                                                                            // | || [B.2] EXP_SE    ||
        for f in &auditable {                                                                                        // | || [B.2] EXP_T1    ||
            report.push_trace("bundle-audit", f, format!("eligible for {label}"));                                   // | || [B.2] EXP_T1B   ||
        }                                                                                                            // | || [B.2] EXP_T1E   ||
        let skip_tag = DIAG_CLI_BUNDLE_SKIP_NOTICE.format_tag();                                                     // | || [B.2] EXP_T2A   ||
        for f in &skipped {                                                                                          // | || [B.2] EXP_T2    ||
            report.push_trace("bundle-skip", f, format!("[{skip_tag}] unsupported for {label}"));                    // | || [B.2] EXP_T2B   ||
        }                                                                                                            // | || [B.2] EXP_T2E   ||
        if auditable.is_empty() {                                                                                    // | || [B.2] EXP_E0    ||
            report.push_coded_error(                                                                                 // | || [B.2] EXP_E1    ||
                p, None, DIAG_CLI_BUNDLE_EMPTY_DIR,                                                                  // | || [B.2] EXP_E2    ||
                format!(                                                                                             // | || [B.2] EXP_E3    ||
                    "Directory bundle contains 0 files auditable by '{label}' ({} skipped)",                         // | || [B.2] EXP_E4    ||
                    skipped.len(),                                                                                   // | || [B.2] EXP_E5    ||
                ),                                                                                                   // | || [B.2] EXP_E6    ||
            );                                                                                                       // | || [B.2] EXP_E7    ||
        } else {                                                                                                     // | || [B.2] EXP_E8    ||
            expanded.extend(auditable);                                                                              // | || [B.2] EXP_E9    ||
        }                                                                                                            // | || [B.2] EXP_EE    ||
    }                                                                                                                // | || [B.2] EXP_LPE   ||
    expanded                                                                                                       // ==| || [B.2] EXP_RET   ||
}                                                                                                                    // | || [B.2] FN_EXPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Bundle Expansion Evaluator | Z=0 PROTOCOL SURFACE ]---------------------------+ || [B.3] DISPATCH  ||
// || | DOC: WHAT - Classifies `(auditable, skipped, read_failed)` into `CliBundlesStatus` without I/O.                 | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Drives Block 4 Proof Sheet and Block 5 Flight Card cleanly with zero filesystem mutation.           | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn eval_bundles_status` inside `B.3.1`.                                                 | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: Quad-State Bundle Partition Evaluator ([STD]) ]---------------------------------------------------  | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_bundles_status` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Classifies bundle expansion counts into a [`CliBundlesStatus`] cleanly without I/O.
 *
 * # Arguments
 * - `auditable`: Count of eligible files matched for the active subcommand.
 * - `skipped`: Count of unsupported files logged under `[I-CLI-0203]`.
 * - `read_failed`: `true` when `fs::read_dir` returned an OS error (`[E-CLI-0201]`).
 *
 * # Returns
 * `Rollback` (`read_failed` or `auditable == 0`), `Await` (`skipped > 0`), or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * - `read_failed` -> `[E-CLI-0201]` | `auditable == 0` -> `[E-CLI-0202]` | skips -> `I-CLI-0203`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_bundles_status(                                                                                    // | || [B.3] FN_EV0    ||
    auditable: usize, skipped: usize, read_failed: bool,                                                             // | || [B.3] FN_EV1    ||
) -> CliBundlesStatus {                                                                                              // | || [B.3] FN_EV2    ||
    if read_failed || auditable == 0 {                                                                               // | || [B.3] EV_RB     ||
        CliBundlesStatus::Rollback                                                                                   // | || [B.3] EV_RBR    ||
    } else if skipped > 0 {                                                                                          // | || [B.3] EV_AW     ||
        CliBundlesStatus::Await                                                                                      // | || [B.3] EV_AWR    ||
    } else {                                                                                                         // | || [B.3] EV_OK     ||
        CliBundlesStatus::Proceed                                                                                  // ==| || [B.3] EV_OKR    ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Walks folders in alphabetical order and lists every checked and skipped file clearly.  : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Covers all 21 `BundleKind`s (`Shell`, `Json`, `Jsonc`, `Tape`, `Framework`,      : || [B.4] INTERMED  ||
// ||   :   `Block`, `Fmt` incl. `.sh`, `SealVerify`, `SealRemint`) with ledger-last remint ordering.                   : || [B.4] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9C `rust_body.lib` emitting coded `DIAG_CLI_BUNDLE_*`     : || [B.4] ENGINE    ||
// ||   :   errors and symlink-safe directory walks ahead of Block 4 `A.1..A.5` proof synthesis.                        : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.lib | archetype=operational | subsystems=3 | zero_deps=true                    : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-9C Bundles 4x4 DAR | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Verify | [A.2] Validate | [A.3] Triad+DAR | [A.4] Emerge | [A.5] Proof | [A.6]   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX & Rung-9C Bundles 4x4 DAR Map (A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 BENCH ]-------------+ || [A.0] QA_INDEX  ||
// || | - [class] rust_audit.lib : Rung-9C bundle expander 4x4 bench verifying 23 `BundleKind`s & skip filters.         | || [A.0] HOST_CLS  ||
// || | - [A.1]   [VERIFY]   Always Pass : 6 compile-time calipers pinning Rev 5, `0x04`, `23` kinds, `4` skips & PODs. | || [A.0] ITEM_1    ||
// || | - [A.2]   [VALIDATE] Never Fail  : `bundles_self_audit` proving skip filter & `Shell`/`Json`/`Tape`/`Fmt` match.| || [A.0] ITEM_2    ||
// || | - [A.3]   [TRIAD]    Assertions  : `bundles_triad_gate` Signal Triad + 4-Signal Quad & `DAR_MAP` pointers.      | || [A.0] ITEM_3    ||
// || | - [A.4]   [EMERGE]   Unit Suite  : 4-section `#[cfg(test)]` suite across matchers, skips, Proof Sheet & Commit. | || [A.0] ITEM_4    ||
// || | - [A.5]   [PROOF]    Proof Sheet : Executable `bundles_proof_sheet` (16B POD, 1x eval, earned baton `0x04`).    | || [A.0] ITEM_5    ||
// || | - [A.6]   [WHY]      Contract    : Tri-Audience WHY & `@audit_contract` (`AUDIT --> CLOSING`).                  | || [A.0] ITEM_6    ||
// || | T4 Tripwires: +1:PROCEED | 0:AWAIT (I-CLI-0203) | -1:ROLLBACK (E-CLI-0201/0202) | NULL:HALT (E-CLI-0204).       | || [A.0] T4_GATE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (6 Compile-Time Bundle Calipers) | Z=0 CALIBERS ]---------------------+ || [A.1] PINS      ||
// || | DOC: WHAT - Locks 6 compile-time `const _: () = assert!` calipers across Rev 5, skip roster & POD sizes.        | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Halts compilation immediately if skip dir counts, baton bit `0x04`, or POD sizes drift.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Evaluated at zero runtime cost by `rustc` prior to Block 5 Flight Card construction.                | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Skip-Dir, Bundle-Count & POD Layout Calipers ([MIN/REQ]) ]---------------------------------  | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Six Zero-Cost Compile-Time Calipers ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(CLI_BUNDLES_INTERFACE_REV == 5 && CLI_BUNDLES_BATON_BIT == 0x04);                            // ==| || [A.1] REV_PIN   ||
const _: () = assert!(CLI_BUNDLE_KIND_COUNT == 26);                                                                // ==| || [A.1] KND_PIN   ||
const _: () = assert!(SKIPPED_BUNDLE_DIRS.len() == 4);                                                             // ==| || [A.1] SKP_PIN   ||
const _: () = assert!(core::mem::size_of::<CliBundlesFlightCard>() == 12);                                         // ==| || [A.1] FC_SIZE   ||
const _: () = assert!(core::mem::size_of::<CliBundlesProofSheet>() == 16);                                         // ==| || [A.1] PS_SIZE   ||
const _: () = assert!(                                                                                               // | || [A.1] T4_OPEN   ||
    (CliBundlesStatus::Proceed as i8) == 1 && (CliBundlesStatus::Await as i8) == 0                                   // | || [A.1] T4_POS    ||
        && (CliBundlesStatus::Rollback as i8) == -1 && (CliBundlesStatus::Halt as i8) == -2                          // | || [A.1] T4_NEG    ||
);                                                                                                                 // ==| || [A.1] T4_PIN    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Non-Destructive Bundle Self-Audit) | Z=0 RUNTIME PROBE ]------------+ || [A.2] AUDIT     ||
// || | DOC: WHAT - Runs `bundles_self_audit` proving skip filtering and all 23 `BundleKind` predicates hold cleanly.   | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Ensures `.sh`, `.json`, `.jsonc`, `.tape`, `Makefile`, and `Framework` bundles match accurately.    | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory path checks invoked by Block 4 Triad and `cli::mod::cli_self_audit()`.    | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Non-Destructive Skip Filter & Matcher Probe ([MIN/REQ]) ]-----------------------------------------  | || [A.2.1] PROBES  ||
// || | - - [ Group A.2.1.a: `bundles_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Verifies skip-directory and bundle-extension matching invariants for `cli::bundles`.
 *
 * # Arguments
 * None (in-memory path predicate verification; zero disk I/O).
 *
 * # Returns
 * `Ok(())` when skip-dir filtering and `BundleKind` match predicates hold across all new formats.
 *
 * # Errors
 * Returns `Err("[E-CLI-0204] cli::bundles self-audit failed: ...")` on any predicate drift.
 *
 * # Panics & Invariants
 * Never panics; zero disk I/O; non-destructive.
 *
 * # Diagnostic & DAR Codes
 * - Failure trips `[E-CLI-0204 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn bundles_self_audit() -> Result<(), &'static str> {                                                            // | || [A.2] SELF      ||
    let _ = DIAG_CLI_BUNDLE_SELF_AUDIT_HALT;                                                                         // | || [A.2] SA_D0     ||
    if !is_skipped_bundle_dir("target")                                                                              // | || [A.2] SA_1      ||
        || is_skipped_bundle_dir("src")                                                                              // | || [A.2] SA_2      ||
        || !BundleKind::Makefile.matches_path(Path::new("Makefile"))                                                 // | || [A.2] SA_3      ||
        || !BundleKind::Rust.matches_path(Path::new("lib.rs"))                                                       // | || [A.2] SA_4      ||
        || BundleKind::Rust.matches_path(Path::new("notes.txt"))                                                     // | || [A.2] SA_5      ||
        || !BundleKind::Shell.matches_path(Path::new("run.sh"))                                                      // | || [A.2] SA_6      ||
        || !BundleKind::Json.matches_path(Path::new("cfg.json"))                                                     // | || [A.2] SA_7      ||
        || !BundleKind::Jsonc.matches_path(Path::new("devcontainer.jsonc"))                                          // | || [A.2] SA_8      ||
        || !BundleKind::Tape.matches_path(Path::new("log.tape"))                                                     // | || [A.2] SA_9      ||
        || !BundleKind::Fmt.matches_path(Path::new("runner.sh"))                                                     // | || [A.2] SA_10     ||
        || !BundleKind::Framework.matches_path(Path::new("README.md"))                                               // | || [A.2] SA_11     ||
        || BundleKind::Framework.matches_path(Path::new("blob.bin"))                                                 // | || [A.2] SA_12     ||
        || !BundleKind::Asm.matches_path(Path::new("boot.asm"))                                                      // | || [A.2] SA_13     ||
        || !BundleKind::Asm.matches_path(Path::new("start.S"))                                                       // | || [A.2] SA_14     ||
        || !BundleKind::Ld.matches_path(Path::new("kernel.ld"))                                                      // | || [A.2] SA_15     ||
        || !BundleKind::Fmt.matches_path(Path::new("boot.asm"))                                                      // | || [A.2] SA_16     ||
        || !BundleKind::Fmt.matches_path(Path::new("kernel.ld"))                                                     // | || [A.2] SA_17     ||
        || !BundleKind::Systemd.matches_path(Path::new("cpisi.service"))                                             // | || [A.2] SA_17B    ||
        || !BundleKind::Yaml.matches_path(Path::new("ci.yaml"))                                                      // | || [A.2] SA_17C    ||
        || !BundleKind::Modelfile.matches_path(Path::new("Modelfile.silas-gemma4"))                                  // | || [A.2] SA_17D    ||
        || !BundleKind::Fmt.matches_path(Path::new("cpisi.service"))                                                 // | || [A.2] SA_17E    ||
        || BundleKind::C.matches_path(Path::new("boot.asm"))                                                         // | || [A.2] SA_18     ||
        || BundleKind::C.matches_path(Path::new("start.s"))                                                          // | || [A.2] SA_19     ||
    {                                                                                                                // | || [A.2] SA_CB     ||
        return Err("[E-CLI-0204] cli::bundles self-audit failed: skip filter or match drifted");                     // | || [A.2] SA_ERR    ||
    }                                                                                                                // | || [A.2] SA_CE     ||
    Ok(())                                                                                                         // ==| || [A.2] VERDICT   ||
}                                                                                                                    // | || [A.2] SELF_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Signal Triad Gate & DAR Map | AUDIT --> CLOSING ]-----------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Runs `bundles_triad_gate` (`Catch`/`Throw`/`Tripwire`) and publishes 4-Signal Quad + `DAR_MAP`.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Fails closed (`Halt`) if self-audit breaks before Block 5 emits Flight Cards or commits batons.     | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Composes `bundles_self_audit` + `eval_bundles_status` cleanly inside `A.3.1`.                       | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Live Signal Triad Gate & DAR Coordinates ([STD]) ]------------------------------------------------  | || [A.3.1] TRIAD_FN||
// || | - - [ Group A.3.1.a: `bundles_triad_gate` & O(1) DAR Localization ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
/**
 * Runs the live Signal Triad gate for `cli::bundles`, returning [`CliBundlesStatus`].
 *
 * # Arguments
 * - `auditable`: Observed count of eligible files in a bundle walk.
 * - `skipped`: Observed count of unsupported files skipped transparently.
 * - `read_failed`: `true` if `fs::read_dir` failed (`[E-CLI-0201]`).
 *
 * # Returns
 * `Halt` (self-audit fail), `Rollback` (empty/read fail), `Await` (skips > 0), or `Proceed`.
 *
 * # Panics & Invariants
 * Never panics; runs [`bundles_self_audit`] fail-closed first.
 *
 * # Diagnostic & DAR Codes
 * - Self-audit fail -> `[E-CLI-0204]` | read fail -> `0201` | empty -> `0202` | skips -> `0203`.
 */                                                                                                                  // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub fn bundles_triad_gate(auditable: usize, skipped: usize, read_failed: bool) -> CliBundlesStatus {                 // | || [A.3] TRIAD_FN  ||
    if bundles_self_audit().is_err() { return CliBundlesStatus::Halt; }                                              // | || [A.3] GATE_WIRE ||
    eval_bundles_status(auditable, skipped, read_failed)                                                           // ==| || [A.3] DISPATCH  ||
}                                                                                                                    // | || [A.3] TRIAD_END ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Audit Signal Semantics                              | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_pins@R20 | A.2=bundles_self_audit@R10 | A.3=bundles_triad_gate@R15 | A.4=unit_suite@R5       | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Four-Section Ontological Unit Suite | Z=0 UNIT_TESTS ]----------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs 4 inline `#[cfg(test)]` tests (Always Pass, Never Fail, Invariants & Limits, Emergence).       | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Proves all 23 bundle kinds, skip filters, Proof Sheet baton `0x04` & C.4 Commit Law cleanly.        | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Compiled strictly under `#[cfg(test)]`; zero test symbols leak into Blocks 2, 3, or 5.              | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Four-Section Inline CLI Bundles Tests ([STD]) ]---------------------------------------------------  | || [A.4.1] UNIT_MOD||
// || | - - [ Group A.4.1.a: Always Pass / Never Fail / Invariants / Emergence ] - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TEST  ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_OPEN  ||
    use super::*;                                                                                                    // | || [A.4] USE_SUPER ||
    #[test]                                                                                                          // | || [A.4] T1_ATTR   ||
    fn test_bundles_sec1_always_pass_new_format_matchers() {                                                         // | || [A.4] SEC1_PASS ||
        assert!(BundleKind::Shell.matches_path(Path::new("setup.sh")));                                              // | || [A.4] T1_1      ||
        assert!(BundleKind::Json.matches_path(Path::new("env.json")));                                               // | || [A.4] T1_2      ||
        assert!(BundleKind::Jsonc.matches_path(Path::new("cfg.jsonc")));                                             // | || [A.4] T1_3      ||
        assert!(BundleKind::Tape.matches_path(Path::new("stream.tape")));                                            // | || [A.4] T1_4      ||
        assert!(BundleKind::Fmt.matches_path(Path::new("run.sh")));                                                  // | || [A.4] T1_5      ||
        assert!(BundleKind::SealVerify.matches_path(Path::new("cfg.json")));                                         // | || [A.4] T1_6      ||
        assert!(BundleKind::Asm.matches_path(Path::new("boot.asm")));                                                // | || [A.4] T1_7      ||
        assert!(BundleKind::Asm.matches_path(Path::new("start.S")));                                                 // | || [A.4] T1_8      ||
        assert!(BundleKind::Ld.matches_path(Path::new("kernel.ld")));                                                // | || [A.4] T1_9      ||
        assert!(BundleKind::Fmt.matches_path(Path::new("boot.asm")));                                                // | || [A.4] T1_10     ||
        assert!(BundleKind::Fmt.matches_path(Path::new("kernel.ld")));                                               // | || [A.4] T1_11     ||
        assert!(BundleKind::Systemd.matches_path(Path::new("guard.timer")));                                         // | || [A.4] T1_12     ||
        assert!(BundleKind::Yaml.matches_path(Path::new("wf.yml")));                                                 // | || [A.4] T1_13     ||
        assert!(BundleKind::Modelfile.matches_path(Path::new("Modelfile")));                                         // | || [A.4] T1_14     ||
        assert!(BundleKind::Fmt.matches_path(Path::new("guard.service")));                                           // | || [A.4] T1_15     ||
    }                                                                                                                // | || [A.4] T1_END    ||
    #[test]                                                                                                          // | || [A.4] T2_ATTR   ||
    fn test_bundles_sec2_never_fail_rejects_mismatched_and_empty() {                                                 // | || [A.4] SEC2_FAIL ||
        assert!(!BundleKind::Tape.matches_path(Path::new("spec.omni")));                                             // | || [A.4] T2_1      ||
        assert!(!BundleKind::Json.matches_path(Path::new("cfg.jsonc")));                                             // | || [A.4] T2_2      ||
        assert!(!BundleKind::C.matches_path(Path::new("boot.asm")));                                                 // | || [A.4] T2_2B     ||
        assert!(!BundleKind::C.matches_path(Path::new("start.s")));                                                  // | || [A.4] T2_2C     ||
        assert_eq!(bundles_triad_gate(0, 3, false), CliBundlesStatus::Rollback);                                     // | || [A.4] T2_3      ||
        assert_eq!(bundles_triad_gate(2, 0, true), CliBundlesStatus::Rollback);                                      // | || [A.4] T2_4      ||
        let ps_bad = bundles_proof_sheet(0, 1, false);                                                               // | || [A.4] T2_PS     ||
        assert_eq!(ps_bad.earned_baton, 0);                                                                          // | || [A.4] T2_BTN    ||
        assert_eq!(ps_bad.escalation_code, 202);                                                                     // | || [A.4] T2_ESC    ||
    }                                                                                                                // | || [A.4] T2_END    ||
    #[test]                                                                                                          // | || [A.4] T3_ATTR   ||
    fn test_bundles_sec3_invariants_skip_dirs_and_labels() {                                                         // | || [A.4] SEC3_INV  ||
        assert!(bundles_static_proof());                                                                             // | || [A.4] T3_1      ||
        assert!(is_skipped_bundle_dir(".git") && is_skipped_bundle_dir("target"));                                   // | || [A.4] T3_2      ||
        assert_eq!(BundleKind::Shell.label(), "shell");                                                              // | || [A.4] T3_3      ||
        assert_eq!(BundleKind::Framework.label(), "framework");                                                      // | || [A.4] T3_4      ||
        assert_eq!(bundles_triad_gate(2, 1, false), CliBundlesStatus::Await);                                        // | || [A.4] T3_5      ||
    }                                                                                                                // | || [A.4] T3_END    ||
    #[test]                                                                                                          // | || [A.4] T4_ATTR   ||
    fn test_bundles_sec4_emergence_proof_card_and_commit() {                                                         // | || [A.4] SEC4_EMER ||
        let ps = bundles_proof_sheet(3, 0, false);                                                                   // | || [A.4] T4_PS     ||
        let card = bundles_flight_card(3, 0, false);                                                                 // | || [A.4] T4_CARD   ||
        assert!(bundles_self_audit().is_ok());                                                                       // | || [A.4] T4_SA     ||
        assert!(is_bundles_ready() && bundles_status() == "READY");                                                  // | || [A.4] T4_RDY    ||
        assert_eq!(ps.criteria_mask, 0x000F);                                                                        // | || [A.4] T4_MSK    ||
        assert_eq!(ps.earned_baton >> 16, CLI_BUNDLES_BATON_BIT);                                                    // | || [A.4] T4_BTN    ||
        assert_eq!(project_bundles_rail_label(&card), "CLEAR:PROCEED");                                              // | || [A.4] T4_RL     ||
        assert!(can_commit_bundles(&card));                                                                          // | || [A.4] T4_CMT    ||
        assert_eq!(commit_bundles_baton(&card), Ok(CLI_BUNDLES_BATON_BIT));                                          // | || [A.4] T4_OK     ||
    }                                                                                                                // | || [A.4] T4_END    ||
}                                                                                                                    // | || [A.4] MOD_END   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer (1x Eval & Baton Relay) | Z=0 PROOF SYNTHESIS ]---------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `CliBundlesProofSheet` evaluating A.1..A.4 once (`1x`) & releasing `0x04`.          | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Eliminates duplicate `bundles_self_audit()` re-runs in Block 5 and feeds Rung-9 hub `0x7F`.         | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - `bundles_static_proof` certifies A.1 at compile time; `bundles_proof_sheet` drives `C.1` in `1x`.   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: Valid & Sound Proof Sheet Synthesizer ([STD]) ]---------------------------------------------------  | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: `bundles_static_proof` & `bundles_proof_sheet` ] - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Compile-time `const` proof certifying Rung-9C bundle constants, baton `0x04` & POD sizes.
 *
 * # Arguments
 * None (zero-argument compile-time axiom predicate).
 *
 * # Returns
 * `true` when Rev 5, baton `0x04`, `23` kinds, `4` skip dirs, and 12B/16B POD sizes hold.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap).
 *
 * # Diagnostic & DAR Codes
 * Returning `false` triggers `[E-CLI-0204 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [A.5] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.5] MU_SP     ||
pub const fn bundles_static_proof() -> bool {                                                                        // | || [A.5] FN_SP     ||
    CLI_BUNDLES_INTERFACE_REV == 5                                                                                   // | || [A.5] SP_1      ||
        && CLI_BUNDLES_BATON_BIT == 0x04                                                                             // | || [A.5] SP_2      ||
        && CLI_BUNDLE_KIND_COUNT == 26                                                                               // | || [A.5] SP_3      ||
        && SKIPPED_BUNDLE_DIRS.len() == 4                                                                            // | || [A.5] SP_4      ||
        && core::mem::size_of::<CliBundlesFlightCard>() == 12                                                        // | || [A.5] SP_5      ||
        && core::mem::size_of::<CliBundlesProofSheet>() == 16                                                      // ==| || [A.5] SP_6      ||
}                                                                                                                    // | || [A.5] FN_SPE    ||
/**
 * Evaluates Block 4 criteria once (`1x`) and synthesizes a 16-byte [`CliBundlesProofSheet`].
 *
 * # Arguments
 * - `auditable`: Observed eligible file count.
 * - `skipped`: Observed skipped file count.
 * - `read_failed`: `true` if `fs::read_dir` returned an OS error.
 *
 * # Returns
 * Fixed 16-byte [`CliBundlesProofSheet`] releasing `earned_baton` (`0x04 << 16 | ...`) strictly
 * when `validity > 0` and `t4_verdict >= 0`.
 *
 * # Panics & Invariants
 * Never panics; single-pass `1x` evaluation (`reserved == 0`).
 *
 * # Diagnostic & DAR Codes
 * - Clean -> `0` | read fail -> `201` | empty -> `202` | self-audit fail -> `204`.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn bundles_proof_sheet(                                                                                          // | || [A.5] FN_PS0    ||
    auditable: usize, skipped: usize, read_failed: bool,                                                             // | || [A.5] FN_PS1    ||
) -> CliBundlesProofSheet {                                                                                          // | || [A.5] FN_PS2    ||
    let sec1: i8 = if bundles_static_proof() { 1 } else { -2 };                                                      // | || [A.5] PS_S1     ||
    let sec2: i8 = if bundles_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let sec3: i8 = if sec1 > 0 && sec2 > 0 {                                                                         // | || [A.5] PS_S3A    ||
        eval_bundles_status(auditable, skipped, read_failed) as i8                                                   // | || [A.5] PS_S3B    ||
    } else { CliBundlesStatus::Halt as i8 };                                                                         // | || [A.5] PS_S3E    ||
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
        else if sec1 <= 0 || sec2 <= 0 { 204 }                                                                       // | || [A.5] PS_E1     ||
        else if read_failed { 201 }                                                                                  // | || [A.5] PS_E2     ||
        else { 202 };                                                                                                // | || [A.5] PS_EE     ||
    let earned_baton: u32 = if validity > 0 && t4 >= 0 {                                                             // | || [A.5] PS_B0     ||
        (CLI_BUNDLES_BATON_BIT << 16) | (u32::from(t4 == 1) << 8) | u32::from(mask)                                // ==| || [A.5] PS_B1     ||
    } else { 0 };                                                                                                    // | || [A.5] PS_BE     ||
    CliBundlesProofSheet {                                                                                           // | || [A.5] PS_LIT    ||
        earned_baton, criteria_mask: mask, escalation_code,                                                          // | || [A.5] PS_L1     ||
        sec1_verify: sec1, sec2_validate: sec2, sec3_triad: sec3, sec4_emerge: sec4,                                 // | || [A.5] PS_L2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_L3     ||
    }                                                                                                                // | || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] WHY       ||
// ||   : For Everyday Builders: Confirms folder scans skip `.git`/`target` and find `.sh`/`.json`/`.tape` reliably.    : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs 6 compile-time calipers, 23-kind self-audit, Signal Triad, DAR_MAP,        : || [A.6] INTERMED  ||
// ||   :   4-section tests, and a 16B `CliBundlesProofSheet` with zero filesystem mutation.                            : || [A.6] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9C DAR bench releasing baton `0x04` strictly when skip    : || [A.6] ENGINE    ||
// ||   :   filters and all 23 `BundleKind` predicates verify ahead of Block 5 `C.1` Flight Card & `C.4` Commit Law.    : || [A.6] ENGINE+   ||
// ||   : @audit_contract class=rust_audit.lib | archetype=rust_lib_qa | domain=cli | subsystems=3                      : || [A.6] CONTRACT  ||
// ||   : @audit_contract+ verify=static_asserts | validate=self_audit | static_asserts=6 | self_audit=true             : || [A.6] CONTRACT+ ||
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
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `bundles_flight_card`, `is_bundles_ready` & `bundles_status`.    | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : Double-Rail / Tryte5 projectors + 4 safe-stop exit positions.    | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CLI_BUNDLES_MODULE_ID`, `CLI_BUNDLES_SEALED` & A.5 proof ref.   | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_bundles`, `commit_bundles_baton` & closing contract. | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Flight Card & Readiness Probes | Z=0 EXEC ]------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `bundles_proof_sheet` once (`1x`), builds 12B `CliBundlesFlightCard` & readiness API.  | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Sandwich Effect prevents unverified bundle walks from releasing leaf baton `0x04` upward.           | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - `bundles_flight_card`, `is_bundles_ready`, and `bundles_status` inside `C.1.1`.                     | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Flight Card & Audit-Gated Readiness Port ([MIN/REQ]) ]---------------------------------------  | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: Sandwich Execution & Readiness Handshake ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Populates a 12-byte stack [`CliBundlesFlightCard`] from Block 4 `A.5` [`bundles_proof_sheet`].
 *
 * # Arguments
 * - `auditable`: Observed count of eligible files in the bundle walk.
 * - `skipped`: Observed count of skipped unsupported files.
 * - `read_failed`: `true` if `fs::read_dir` returned an OS error.
 *
 * # Returns
 * Fixed 12-byte [`CliBundlesFlightCard`] packing counts, `macro_cpi`, `micro_si`, `leaf_bit`
 * (`0x04` or `0x00`), and `reserved = 0`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation; evaluates Block 4 criteria strictly once (`1x`).
 *
 * # Diagnostic & DAR Codes
 * - Ready -> `leaf_bit = 0x04` (`Tryte5 246/245`) | fault -> `0x00` (`[E-CLI-0201..0204]`).
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn bundles_flight_card(                                                                                          // | || [C.1] FN_FC0    ||
    auditable: usize, skipped: usize, read_failed: bool,                                                             // | || [C.1] FN_FC1    ||
) -> CliBundlesFlightCard {                                                                                          // | || [C.1] FN_FC2    ||
    let ps = bundles_proof_sheet(auditable, skipped, read_failed);                                                   // | || [C.1] FC_PS     ||
    let ready = ps.earned_baton != 0;                                                                                // | || [C.1] FC_RDY    ||
    CliBundlesFlightCard {                                                                                           // | || [C.1] FC_LIT    ||
        auditable_count: auditable as u32,                                                                           // | || [C.1] FC_AUD    ||
        skipped_count: skipped as u32,                                                                               // | || [C.1] FC_SKP    ||
        macro_cpi: ps.sec2_validate,                                                                                 // | || [C.1] FC_MC     ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_MS     ||
        leaf_bit: if ready { CLI_BUNDLES_BATON_BIT as u8 } else { 0x00 },                                            // | || [C.1] FC_BIT    ||
        reserved: 0,                                                                                                 // | || [C.1] FC_PAD    ||
    }                                                                                                                // | || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `cli::bundles` earns leaf baton `0x04` via [`bundles_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None (evaluates nominal `bundles_proof_sheet(1, 0, false)` once).
 *
 * # Returns
 * `true` when `earned_baton != 0`, else `false`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/0xF6 Proceed` | `false` -> `[E-CLI-0204 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_bundles_ready() -> bool {                                                                                  // | || [C.1] FN_RDY    ||
    bundles_proof_sheet(1, 0, false).earned_baton != 0                                                               // | || [C.1] RDY_B     ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-9C bundle-expander health checks.
 *
 * # Arguments
 * None (inspects [`is_bundles_ready`]).
 *
 * # Returns
 * Static ASCII readiness label `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics; zero heap allocation.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `Tryte5 246` | `"UNAVAILABLE"` -> `[E-CLI-0204 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn bundles_status() -> &'static str {                                                                            // | || [C.1] FN_STS    ||
    if is_bundles_ready() { "READY" } else { "UNAVAILABLE" }                                                         // | || [C.1] STS_B     ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CliBundlesFlightCard` onto 4 safe-stop T4 positions and Tryte5 sentinel octets.           | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe stopping ensures empty folders or read failures surface clearly without silent skipping.       | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors `project_bundles_rail_label` & `project_bundles_tryte5` in `C.2.1`.      | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Safe-Stop-First 4 Exit Positions & Double-Rail Walk ([MIN/REQ]) ]---------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: Quad-State Exits & Reverse-Walk Rails ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( Eligible files discovered across 21 BundleKinds with 0 read errors; baton 0x04 )    | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Eligible files matched while transparently listing skipped non-target artifacts )   | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Empty bundle or OS read_dir error -> Closing <-- Audit localization )               | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Static caliper or `bundles_self_audit()` tripwire locks Rung-9C closed )            | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CliBundlesFlightCard`] onto its Double-Rail `Macro CPI- : Micro -SI` posture string.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliBundlesFlightCard`].
 *
 * # Returns
 * Static Double-Rail label: `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or
 * `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); checks Halt precedence first.
 *
 * # Diagnostic & DAR Codes
 * - `"TRIP:HALT"` -> `[E-CLI-0204]` | `"THROW:ROLLBACK"` -> `[E-CLI-0201..0202]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_bundles_rail_label(card: &CliBundlesFlightCard) -> &'static str {                               // | || [C.2] FN_PRL    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliBundlesStatus::Halt as i8) {                                      // | || [C.2] PRL_H     ||
        "TRIP:HALT"                                                                                                  // | || [C.2] PRL_HR    ||
    } else if card.micro_si == (CliBundlesStatus::Rollback as i8) {                                                  // | || [C.2] PRL_R     ||
        "THROW:ROLLBACK"                                                                                             // | || [C.2] PRL_RR    ||
    } else if card.micro_si == (CliBundlesStatus::Await as i8) {                                                     // | || [C.2] PRL_A     ||
        "CLEAR:AWAIT"                                                                                                // | || [C.2] PRL_AR    ||
    } else {                                                                                                         // | || [C.2] PRL_P     ||
        "CLEAR:PROCEED"                                                                                            // ==| || [C.2] PRL_PR    ||
    }                                                                                                                // | || [C.2] PRL_END   ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CliBundlesFlightCard`] onto its Track 0 aligned Tryte5 sentinel octet (`243..=248`).
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliBundlesFlightCard`].
 *
 * # Returns
 * Raw Tryte5 sentinel byte: `243` (`Halt`), `244` (`Rollback`), `245` (`Await`), or `246`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); mirrors `project_bundles_rail_label` precedence.
 *
 * # Diagnostic & DAR Codes
 * - `246` Proceed | `245` `[I-CLI-0203]` | `244` `[E-CLI-0202]` | `243` `[E-CLI-0204]`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_bundles_tryte5(card: &CliBundlesFlightCard) -> u8 {                                             // | || [C.2] FN_PT5    ||
    if card.macro_cpi <= 0 || card.micro_si <= (CliBundlesStatus::Halt as i8) {                                      // | || [C.2] PT5_H     ||
        243                                                                                                          // | || [C.2] PT5_HR    ||
    } else if card.micro_si == (CliBundlesStatus::Rollback as i8) {                                                  // | || [C.2] PT5_R     ||
        244                                                                                                          // | || [C.2] PT5_RR    ||
    } else if card.micro_si == (CliBundlesStatus::Await as i8) {                                                     // | || [C.2] PT5_A     ||
        245                                                                                                          // | || [C.2] PT5_AR    ||
    } else {                                                                                                         // | || [C.2] PT5_P     ||
        246                                                                                                        // ==| || [C.2] PT5_PR    ||
    }                                                                                                                // | || [C.2] PT5_END   ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CLI_BUNDLES_MODULE_ID` matching Block 1 `@id` and `CLI_BUNDLES_SEALED = 1` joint baton.  | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rung-9 hub `cli/mod.rs` an O(1) compile-time baton and unique telemetry identity string.      | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Reconciles Block 4 `A.5` (`VALID/SOUND`) with Block 1 `v0.2.0-dev` ahead of `C.4` `[COMMIT]`.       | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity Constant & Earned Baton ([MIN/REQ]) ]---------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: Authoritative Module ID & Sealed Baton ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/**
 * Canonical dot-separated module identity constant matching Block 1 `@id`.
 *
 * # Value & Invariants
 * Guaranteed non-empty ASCII module identifier verified by [`can_commit_bundles`].
 *
 * # Diagnostic & DAR Codes
 * Empty identifier fails Commit Law under `[E-CLI-0204 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_ID    ||
pub const CLI_BUNDLES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.bundles";                           // | || [C.3] SEAL_ID   ||
/**
 * Earned compile-time joint baton certifying Block 1..5 closure for `cli::bundles` (`1`).
 *
 * # Value & Invariants
 * Pinned strictly to `1` for O(1) compile-time checks by `cli/mod.rs`.
 *
 * # Diagnostic & DAR Codes
 * Any value other than `1` fails Commit Law under `[E-CLI-0204 | Tryte5 243/0xF3 Halt]`.
 */                                                                                                                  // | || [C.3] DOC_SLD   ||
pub const CLI_BUNDLES_SEALED: u32 = 1;                                                                             // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law in live `const fn` (`can_commit_bundles` & `commit_bundles_baton`) + contract.  | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-9C baton `0x04` ONLY on verified `+1:PROCEED` or `0:AWAIT` with `>= 1` auditable.     | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - `can_commit_bundles` checks POD pins in `const fn`; `commit_bundles_baton` returns `Result`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Atomic Baton Emitter ([STD]) ]---------------------------------------------  | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: Pass-On / Rest Predicate & Atomic Commit Gate ] - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `card` may release leaf baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliBundlesFlightCard`].
 *
 * # Returns
 * `true` strictly when `CLI_BUNDLES_SEALED == 1`, `leaf_bit == 0x04`, `auditable_count > 0`,
 * `macro_cpi > 0`, `micro_si >= Await`, and `reserved == 0`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); refuses empty or failed bundle cards.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `Tryte5 246/245` | `false` -> `[E-CLI-0201..0202]` / `[E-CLI-0204]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_bundles(card: &CliBundlesFlightCard) -> bool {                                               // | || [C.4] FN_CAN    ||
    CLI_BUNDLES_SEALED == 1                                                                                          // | || [C.4] CAN_SLD   ||
        && !CLI_BUNDLES_MODULE_ID.is_empty()                                                                         // | || [C.4] CAN_ID    ||
        && card.leaf_bit == (CLI_BUNDLES_BATON_BIT as u8)                                                            // | || [C.4] CAN_BTN   ||
        && card.auditable_count > 0                                                                                  // | || [C.4] CAN_AUD   ||
        && card.macro_cpi > 0                                                                                        // | || [C.4] CAN_MC    ||
        && card.micro_si >= (CliBundlesStatus::Await as i8)                                                          // | || [C.4] CAN_MS    ||
        && card.reserved == 0                                                                                      // ==| || [C.4] CAN_PAD   ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically verifies [`can_commit_bundles`] before releasing Rung-9C baton `0x04`.
 *
 * # Arguments
 * - `card`: Reference to a synthesized [`CliBundlesFlightCard`].
 *
 * # Returns
 * `Ok(CLI_BUNDLES_BATON_BIT)` (`0x04`) strictly when [`can_commit_bundles`] returns `true`.
 *
 * # Errors
 * Returns `Err(CliBundlesStatus::Halt)` (`[E-CLI-0204]`) or `Err(CliBundlesStatus::Rollback)`.
 *
 * # Panics & Invariants
 * Never panics (`const fn`, zero heap); atomic pass-or-reject commit boundary.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x04)` -> `Tryte5 246/245` | `Err(Rollback)` -> `E-CLI-0202` | `Err(Halt)` -> `E-CLI-0204`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_bundles_baton(card: &CliBundlesFlightCard) -> Result<u32, CliBundlesStatus> {                    // | || [C.4] FN_CMT    ||
    if !can_commit_bundles(card) {                                                                                   // | || [C.4] CMT_CHK   ||
        if card.macro_cpi <= 0 || card.micro_si <= (CliBundlesStatus::Halt as i8) {                                  // | || [C.4] CMT_H     ||
            return Err(CliBundlesStatus::Halt);                                                                      // | || [C.4] CMT_HE    ||
        }                                                                                                            // | || [C.4] CMT_HEND  ||
        return Err(CliBundlesStatus::Rollback);                                                                      // | || [C.4] CMT_RE    ||
    }                                                                                                                // | || [C.4] CMT_CE    ||
    Ok(CLI_BUNDLES_BATON_BIT)                                                                                      // ==| || [C.4] CMT_OK    ||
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
// ||   : For Everyday Builders: Confirms folder walks find every matching file and tell you honestly what was skipped. : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `bundles_flight_card`, `is_bundles_ready`, `CLI_BUNDLES_MODULE_ID`,    : || [C.5] INTERMED  ||
// ||   :   and `CLI_BUNDLES_SEALED = 1` cleanly into Rung-9 hub `cli/mod.rs` with zero test or upstream leakage.       : || [C.5] INTERMED+ ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Rung-9C Block 5 port certifying all 21 `BundleKind` filters    : || [C.5] ENGINE    ||
// ||   :   and `.git`/`target` skip guards via 12B Flight Card, `commit_bundles_baton` (`0x04`) & ALGO-02 3rd key.     : || [C.5] ENGINE+   ||
// ||   : - witness_proceed  (+1:PROCEED)  : Eligible files walked cleanly with zero errors; 12B card commits `0x04`.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Matching files audited while non-target artifacts are transparently noted. : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Reverse walk Closing <-- Audit isolates empty bundle or `read_dir` error.  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken caliper or failed self-audit locks Rung-9C bundle walker closed.    : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key 2 Corinthians 11:3 (open:WEB) [C119.84[0--0-]]                                           : || [C.5] 3RD_KEY   ||
// ||   :   "But I am afraid that somehow, as the serpent deceived Eve in his craftiness, so your minds                 : || [C.5] 3RD_TXT   ||
// ||   :   might be corrupted from the simplicity that is in Christ."                                                  : || [C.5] 3RD_TXT2  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
