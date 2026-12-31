// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Scaffold Rung 3 Core Kernel (`core.rs`) | [Z:+1] META    || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Role/Seams | M.7 V2 Seal | M.8 Purpose | M.9 Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX & BLOCK-UNIT MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]-----------------+ || [REQ] M.0 INDEX ||
// || | - [M.1..M.3] [MIN/REQ] Identity & Lifecycle : Project, file, @id, @group, @layer, bounded @archetype & dates.   | || [M.0] ITEM_1    ||
// || | - [M.4..M.6] [MIN/REQ] Role, Chassis & Seams: System, role, maturity, zero-dep core kernel chassis & laws.      | || [M.0] ITEM_2    ||
// || | - [M.7]      [MIN/REQ] Triadic V2 Seal      : Track 3 KJV (0) + WEB (+1) witness pair + ALGO-02 V2 HMAC96.      | || [M.0] ITEM_3    ||
// || | - [M.8]      [STD]     Tri-Audience Purpose : Everyday Builders + Intermediate Devs + Senior/CPI-SI Agents.     | || [M.0] ITEM_4    ||
// || | - [M.9]      [STD]     @metadata_contract   : Block 1 handoff lock (`METADATA --> OPENING`) & schema tier.      | || [M.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [REQ] M.1..M.3  ||
// || | ---[ M.1.1: Project, File, Identity & Lifecycle Coordinates ([MIN/REQ]) ]-------------------------------------- | || [M.1.1] ID_LIFE ||
// || | - - [ Group M.1.1.a: Header Lineage & Bounded Rust Identity Ontology ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.1.1.a   ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omniscaffold/src/core.rs                                                               | || [M.1] FILE      ||
// || | @id            omnicode.track7.validator.omniscaffold.core                                                      | || [M.2] ID        ||
// || | @group         track7.validator.omniscaffold                                                                    | || [M.2] GROUP     ||
// || | @layer         Track 7 Rung 3 - Scaffold Core Types (`BlockSlot`, `BorderMode`, `StampOptions`, `0x0008`)       | || [M.2] LAYER     ||
// || | @archetype     rust_lib | operational | std_only | zero_deps | zero_unsafe | tier_1_working                     | || [M.2] KIND      ||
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
// || | @role          Anchor `BlockSlot` (1..=5), `BorderMode`, `StampOptions`, `CoreProofSheet` & Rung-3 Baton 0x0008 | || [M.4] ROLE      ||
// || | @maturity      Option A Active (143+1 LF = 144 B; +1:STANDARD Rung-3 Minimal-Root Kernel)                       | || [M.4] MATURITY  ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | repr_c                                            | || [M.5] PROFILE   ||
// || | @scale         O(1) block-slot parsing (`1..=5` / `metadata..closing`), option normalization & 16B Proof Sheet  | || [M.5] SCALE     ||
// || | @format        rust_vault_module                                                                                | || [EXT] FORMAT    ||
// || | @width_ladder  16-bit..64-bit <=> 8-trit..32-bit <=> Option A 143+1 LF = 144 B                                  | || [EXT] LADDER    ||
// || | @envelope      NULL:HALT (-2) | MIN=1 (Block 1) | IDEAL=5 (5-Block) | MAX=0x0008 Rung-3 Baton                   | || [EXT] ENVELOPE  ||
// || | @tags          domain:toolchain class:rust_metadata.lib schema_tier:standard                                    | || [EXT] CUSTOM    ||
// || | - - [ Group M.4.1.b: Directional Seams & Hard Invariants ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.4.1.b   ||
// || | @seams         in: error, common | out: catalog, blocks, stamp, cli, lib                                        | || [M.6] WIRING    ||
// || | @invariants    1. Universal 5-Block Protocol (Option A 143+1 LF = 144 B; <=100 active; multi-line rustdoc).     | || [M.6] INVAR 1   ||
// || |                2. Strictly downward imports (`error` + `common` only); zero filesystem side effects in core.rs. | || [M.6] INVAR 2   ||
// || |                3. `BlockSlot::parse` maps `1..=5` and canonical block names identically with zero panics.       | || [M.6] INVAR 3   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [Z:0] FLOOR     ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: TRIADIC WITNESS SEAL (KJV=0 + WEB=+1 --> BLOCK 5 3RD KEY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - + || [REQ] M.7 SEAL  ||
// ||   : @scripture_kjv Job 38:4                                                                                       : || [Z:-1] KJV (0)  ||
// ||   :   "Where wast thou when I laid the foundations of the earth? declare, if thou hast understanding."            : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web 1 Timothy 6:19                                                                                 : || [Z:-1] WEB (+1) ||
// ||   :   "laying up in store for themselves a good foundation against the time to come..." [C122.161[0++++]]         : || [Z:-1] WEB_TXT  ||
// ||   :   Coordinates: [C56.189[+0---]] (Job 38:4) | [C122.161[0++++]] (1 Timothy 6:19) dual-witness coordinates      : || [Z:-1] ANCHOR   ||
// ||   : @principle     A good shared core foundation locks Block 1..5 semantics cleanly before stamping begins        : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:cb9bf89be9585334924f5f89:1681601055f2d739a7f9a1dd960a8e953714f3de687dc7b8      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.8] OPEN      ||
// ||   + - [ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE STEWARDSHIP) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.8 BRIEF ||
// ||   : PURPOSE & ARCHITECTURAL ROLE:                                                                                 : || [M.8] PURPOSE   ||
// ||   :   For Everyday Builders: Defines the shared concepts (`Block 1..5`, closed vs. open borders, and metadata     : || [M.8] HUMAN     ||
// ||   :     substitution fields) that every `omniscaffold` subcommand speaks uniformly.                               : || [M.8] HUMAN+    ||
// ||   :   For Intermediate Developers: Provides `BlockSlot`, `BorderMode`, `StampOptions`, and `StampReport` cleanly  : || [M.8] INTERMED  ||
// ||   :     in minimal-root `src/core.rs` with zero I/O or circular edges back to `catalog`/`stamp`/`cli`.            : || [M.8] INTERMED+ ||
// ||   :   For Senior Engineers & CPI-SI Agents: Zero-dep Rung-3 kernel (`0x0008`) bridging Rung 1 `error` + Rung 2    : || [M.8] ENGINE    ||
// ||   :     `common` upward into `catalog`, `blocks`, `stamp`, and `cli` via O(1) `CORE_SEALED == 1`.                 : || [M.8] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [REQ] M.9 GATE  ||
// ||   : @metadata_contract archetype=rust_metadata.lib | modules=10 | tags=24 | seal=V2 | no_leak=true                : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=2 | groups=4                            : || [M.9] CONTR_2   ||
// ||   : Identity, bounded Rust ontology, and ALGO-02 V2 witness locked; yielding Static Hemisphere X to Block 2.      : || [M.9] HANDOFF   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [Z:-1] FLOOR    ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Core BlockSlot & Stamp Ontology  | [Z:+1] OPEN     || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Doc | O.2 Imports | O.3 Pins | O.4 Core Ontology | O.5 Model | O.6 Gate         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Core-Kernel Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]---------------+ || [REQ] O.0 INDEX ||
// || | - [class]  rust_opening.lib : Rung-3 minimal-root kernel defining `BlockSlot`, `BorderMode` & `StampOptions`.   | || [O.0] HOST_CLS  ||
// || | - [O.1]    [MIN/REQ] Module Rustdoc       : Closed `/*! ... */` docs with `[E-SCAF-0301]` block-slot contract.  | || [O.0] ITEM_1    ||
// || | - [O.2]    [MIN/REQ] Downward Imports     : Strictly `std::path::PathBuf`, `crate::error` & `crate::common`.    | || [O.0] ITEM_2    ||
// || | - [O.3]    [MIN/REQ] Core ABI Pins        : Rev 5, `BLOCK_COUNT = 5`, `CORE_RUNG_BATON = 0x0008`, `CORE_SEALED`.| || [O.0] ITEM_3    ||
// || | - [O.4]    [STD]     Core Ontology & PODs : `BlockSlot`, `BorderMode`, `LayoutKind`, `StampOptions/Report`.     | || [O.0] ITEM_4    ||
// || | - [O.5..6] [STD]     Tri-Audience & Gate  : Everyday/Intermediate/Systems model + verified `@intake_posture`.   | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Documentation | Z=0 THRESHOLD ]-----------------------------------------------------------------+ || [O.1] MOD_DOC   ||
// || | DOC: WHAT - Documents shared `omniscaffold` data types (`BlockSlot`, `BorderMode`, `StampOptions`, `Report`).   | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Anchors all upper engines (`catalog`, `blocks`, `stamp`, `cli`) on one pure zero-I/O kernel.        | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed Option A `/*! ... */` block keeping `cargo doc` clean.                                       | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Option A Core-Kernel Documentation ([MIN/REQ]) ]-------------------------------------------- | || [O.1.1] DOC_STD ||
// || | - - [ Group O.1.1.a: Inner Core-Kernel Documentation ] - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Rung 3 minimal-root core ontology (`0x0008`): [`BlockSlot`], [`BorderMode`], [`LayoutKind`],
 * [`StampOptions`], and [`StampReport`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0301 | 249/0xF9 Bounds]`: Invalid block number or block name supplied to parser.
 * - `[E-SCAF-0901 | 243/0xF3 Halt  ]`: Lower-rung prerequisite (`error`/`common`) broken.
 */                                                                                                                  // | || [O.1] MOD_DOC7  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Strict Downward Import Firewall | Z=0 FIREWALL ]-------------------------------------------------------+ || [O.2] FIREWALL  ||
// || | DOC: WHAT - Admits strictly `std::path::PathBuf`, Rung-1 `crate::error`, and Rung-2 `crate::common`.            | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps `src/core.rs` strictly downward with zero I/O or circular edges back to upper rungs.          | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Named imports confined to O.2.1.                                                                    | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Standard PathBuf & Rung 1..2 Imports ([MIN/REQ]) ]------------------------------------------------- | || [O.2.1] IMPORTS ||
// || | - - [ Group O.2.1.a: Downward PathBuf, Error & Common Seals ] - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.2.1.a   ||
use std::path::PathBuf;                                                                                              // | || [O.2] USE_PB    ||
use crate::common::COMMON_SEALED;                                                                                    // | || [O.2] USE_R2    ||
use crate::error::{DIAG_CORE_BAD_BLOCK, ERROR_SEALED, ScaffoldError, ScaffoldResult};                                // | || [O.2] USE_R1    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Immutable Core Revision & Rung-3 Baton Pins | Z=0 PINS ]-----------------------------------------------+ || [REQ] O.3 PINS  ||
// || | DOC: WHAT - Locks Rev 5, `BLOCK_COUNT = 5`, Rung-3 baton `0x0008`, and O(1) `CORE_SEALED` gate.                 | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Ensures every upper engine agrees on exact 5-Block cardinality and Rung 1..2 prerequisite closure.  | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Checked statically in Block 4 `A.1` const assertions.                                               | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Interface Revision, Block Cardinality & Rung-3 Baton ([MIN/REQ]) ]--------------------------------- | || [O.3.1] PINS    ||
// || | - - [ Group O.3.1.a: Immutable Core Constants ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/** Core kernel interface ABI revision pin (`Rev 5`). */                                                             // | || [O.3] DOC_REV   ||
pub const CORE_INTERFACE_REV: u32 = 5;                                                                             // ==| || [PIN] REV=5     ||
/** Universal OmniCode block count (`5`). */                                                                         // | || [O.3] DOC_BC    ||
pub const BLOCK_COUNT: usize = 5;                                                                                    // | || [PIN] BLKS=5    ||
/** Rung-3 crate baton bit published to `lib.rs` (`0x0008`). */                                                      // | || [O.3] DOC_RB    ||
pub const CORE_RUNG_BATON: u32 = 0x0008;                                                                             // | || [PIN] R3_BATON  ||
/** Compile-time O(1) sealed flag for Rung 3 (`1`). */                                                               // | || [O.3] DOC_SL    ||
pub const CORE_SEALED: u32 = if ERROR_SEALED == 1 && COMMON_SEALED == 1 { 1 } else { 0 };                            // | || [PIN] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Core Scaffolding Enums, Options, Report & 16B ProofSheet | Z=0 ONTOLOGY ]------------------------------+ || [O.4] ONTOLOGY  ||
// || | DOC: WHAT - Defines `BlockSlot`, `BorderMode`, `LayoutKind`, `StampOptions`, `StampReport` & `CoreProofSheet`.  | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Gives `catalog`, `blocks`, `stamp`, and `cli` one shared strongly-typed language.                   | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Compact `#[repr(u8)]` enums + clean option/report structs + 16B `#[repr(C)]` Proof Sheet.           | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: BlockSlot, BorderMode, LayoutKind, Options & ProofSheet ([STD]) ]---------------------------------- | || [O.4.1] TYPES   ||
// || | - - [ Group O.4.1.a: Core Enums, Request/Report Records & ProofSheet ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.a   ||
/** Canonical 5-Block slot (`1..=5`: Metadata, Opening, Body, Audit, Closing). */                                    // | || [O.4] DOC_BS    ||
#[repr(u8)]                                                                                                          // | || [O.4] BS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]                                                        // | || [O.4] BS_DRV    ||
pub enum BlockSlot {                                                                                                 // | || [O.4] BS_ENUM   ||
    /** Block 1: Metadata Vault (`1`). */                                                                            // | || [O.4] BS_D1     ||
    Metadata = 1,                                                                                                    // | || [O.4] BS_1      ||
    /** Block 2: Opening / Axioms (`2`). */                                                                          // | || [O.4] BS_D2     ||
    Opening = 2,                                                                                                     // | || [O.4] BS_2      ||
    /** Block 3: Body / Theorem (`3`). */                                                                            // | || [O.4] BS_D3     ||
    Body = 3,                                                                                                        // | || [O.4] BS_3      ||
    /** Block 4: Audit / Proofs (`4`). */                                                                            // | || [O.4] BS_D4     ||
    Audit = 4,                                                                                                       // | || [O.4] BS_4      ||
    /** Block 5: Closing / Statement (`5`). */                                                                       // | || [O.4] BS_D5     ||
    Closing = 5,                                                                                                     // | || [O.4] BS_5      ||
}                                                                                                                    // | || [O.4] BS_END    ||
/** Border framing discipline applied when stamping or substituting metadata lines. */                               // | || [O.4] DOC_BM    ||
#[repr(u8)]                                                                                                          // | || [O.4] BM_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] BM_DRV    ||
pub enum BorderMode {                                                                                                // | || [O.4] BM_ENUM   ||
    /** Option A `143`-column closed-wall frame (`+ 1 LF = 144 B`). */                                               // | || [O.4] BM_D1     ||
    Closed143 = 1,                                                                                                   // | || [O.4] BM_143    ||
    /** Option A `<= 100`-column open-border tagged document/config frame. */                                        // | || [O.4] BM_D2     ||
    Open100 = 2,                                                                                                     // | || [O.4] BM_100    ||
    /** Structured JSON/JSONC schema frame (`<= 100` cols, comment-aware). */                                        // | || [O.4] BM_D3     ||
    JsonData = 3,                                                                                                    // | || [O.4] BM_JSN    ||
}                                                                                                                    // | || [O.4] BM_END    ||
/** Disk layout used by a template profile inside `validator/templates/`. */                                         // | || [O.4] DOC_LK    ||
#[repr(u8)]                                                                                                          // | || [O.4] LK_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] LK_DRV    ||
pub enum LayoutKind {                                                                                                // | || [O.4] LK_ENUM   ||
    /** Five separate files on disk (`metadata_block.*` .. `closing_block.*`). */                                    // | || [O.4] LK_D1     ||
    SplitFiveFiles = 1,                                                                                              // | || [O.4] LK_SPL    ||
    /** Single complete wireframe file sliced by Block `1..5` headers. */                                            // | || [O.4] LK_D2     ||
    SingleWireframe = 2,                                                                                             // | || [O.4] LK_WIR    ||
}                                                                                                                    // | || [O.4] LK_END    ||
/** Caller options configuring a template render or disk stamp operation. */                                         // | || [O.4] DOC_OPT   ||
#[derive(Clone, Debug, Default, Eq, PartialEq)]                                                                      // | || [O.4] OPT_DRV   ||
pub struct StampOptions {                                                                                            // | || [O.4] OPT_DEF   ||
    /** Requested profile or family name (e.g. `"rust"`, `"go"`, `"md.readme"`). */                                  // | || [O.4] OPT_F1    ||
    pub profile: String,                                                                                             // | || [O.4] OPT_PRF   ||
    /** Optional single block to emit (`--block 1..5`). */                                                           // | || [O.4] OPT_F2    ||
    pub block: Option<BlockSlot>,                                                                                    // | || [O.4] OPT_BLK   ||
    /** Optional monotonic block to append to an existing file (`--append-block 2..5`). */                           // | || [O.4] OPT_F3    ||
    pub append_block: Option<BlockSlot>,                                                                             // | || [O.4] OPT_APP   ||
    /** Optional output file path (`None` prints rendered text to stdout). */                                        // | || [O.4] OPT_F4    ||
    pub out_path: Option<PathBuf>,                                                                                   // | || [O.4] OPT_OUT   ||
    /** Optional explicit `validator/templates/` root directory override. */                                         // | || [O.4] OPT_F5    ||
    pub templates_dir: Option<PathBuf>,                                                                              // | || [O.4] OPT_TPL   ||
    /** Optional `@id` / `@doc-id:` / `:doc-id:` substitution value. */                                              // | || [O.4] OPT_F6    ||
    pub doc_id: Option<String>,                                                                                      // | || [O.4] OPT_ID    ||
    /** Optional `@file` / `@doc-file:` / `:doc-file:` substitution value. */                                        // | || [O.4] OPT_F7    ||
    pub doc_file: Option<String>,                                                                                    // | || [O.4] OPT_FIL   ||
    /** Optional `@group` / `@doc-group:` / `:doc-group:` substitution value. */                                     // | || [O.4] OPT_F8    ||
    pub doc_group: Option<String>,                                                                                   // | || [O.4] OPT_GRP   ||
    /** Optional `@created` / `@updated` `YYYY-MM-DD` substitution value. */                                         // | || [O.4] OPT_F9    ||
    pub date: Option<String>,                                                                                        // | || [O.4] OPT_DAT   ||
    /** When `true`, renders and validates without mutating disk. */                                                 // | || [O.4] OPT_F10   ||
    pub dry_run: bool,                                                                                               // | || [O.4] OPT_DRY   ||
    /** When `true`, allows overwriting an existing `--out` target (still quarantined!). */                          // | || [O.4] OPT_F11   ||
    pub force: bool,                                                                                                 // | || [O.4] OPT_FRC   ||
}                                                                                                                    // | || [O.4] OPT_END   ||
/** Structured summary returned after rendering or stamping a template. */                                           // | || [O.4] DOC_RPT   ||
#[derive(Clone, Debug, Eq, PartialEq)]                                                                               // | || [O.4] RPT_DRV   ||
pub struct StampReport {                                                                                             // | || [O.4] RPT_DEF   ||
    /** Canonical resolved profile ID. */                                                                            // | || [O.4] RPT_F1    ||
    pub profile: String,                                                                                             // | || [O.4] RPT_PRF   ||
    /** Parent template family folder name. */                                                                       // | || [O.4] RPT_F2    ||
    pub family: String,                                                                                              // | || [O.4] RPT_FAM   ||
    /** Ordered list of block slots emitted in this operation. */                                                    // | || [O.4] RPT_F3    ||
    pub blocks_emitted: Vec<BlockSlot>,                                                                              // | || [O.4] RPT_BLK   ||
    /** Rendered byte length. */                                                                                     // | || [O.4] RPT_F4    ||
    pub bytes_written: usize,                                                                                        // | || [O.4] RPT_BYT   ||
    /** Rendered LF line count. */                                                                                   // | || [O.4] RPT_F5    ||
    pub line_count: usize,                                                                                           // | || [O.4] RPT_LIN   ||
    /** Destination path if written to disk. */                                                                      // | || [O.4] RPT_F6    ||
    pub out_path: Option<PathBuf>,                                                                                   // | || [O.4] RPT_OUT   ||
    /** True when executed in `--dry-run` or stdout-only mode. */                                                    // | || [O.4] RPT_F7    ||
    pub dry_run: bool,                                                                                               // | || [O.4] RPT_DRY   ||
    /** Final rendered ASCII+LF payload. */                                                                          // | || [O.4] RPT_F8    ||
    pub rendered: String,                                                                                            // | || [O.4] RPT_TXT   ||
}                                                                                                                    // | || [O.4] RPT_END   ||
/** Fixed 16-byte `#[repr(C)]` Proof Sheet certifying `core.rs` Block 4 checks. */                                   // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Copy, Clone, Debug, Eq, PartialEq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct CoreProofSheet {                                                                                          // | || [O.4] PS_DEF    ||
    /** Earned Rung-3 crate baton (`0x0008` or `0`). */                                                              // | || [O.4] PS_F1     ||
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
    /** Structural validity. */                                                                                      // | || [O.4] PS_F8     ||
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
// ||   : For Everyday Builders: Names Blocks 1..5 and stamping flags cleanly so every command speaks one vocabulary.   : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `BlockSlot`, `BorderMode`, `StampOptions`, and `StampReport`.        : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-3 kernel (`0x0008`) bridging Rung 1..2 upward cleanly.    : || [O.5] ENGINE    ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.lib | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true       : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=4                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | BlockSlot Parser & Option Helpers         | [Z:+1] BODY    || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Org Chart | [B.1] BlockSlot | [B.2] Border/Options | [B.3] Status Gate | [B.4] Contract         || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Org Chart (class=rust_body.lib | B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]-----+ || [B.0] ORG CHART ||
// || | - [B.1] [Square]   [MIN/REQ] BlockSlot Ops    : `as_num`, `canonical_name`, `banner_marker`, `parse` & `all`.   | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> [MIN/REQ] Border & Options : `BorderMode::max_cols` & `StampOptions::requested_blocks`.      | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   [STD]     Status Gate      : `eval_core_verdict` certifying Rung-3 readiness cleanly.        | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   [STD]     Tri-Aud WHY/Gate : Pure zero-I/O Rung-3 boundary + `@body_contract`.               | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] BlockSlot Methods & Deterministic Slot Parser | Z=0 BLOCK_SLOT ]------------------------------+ || [B.1] SLOT_OPS  ||
// || | DOC: WHAT - Implements `BlockSlot` numeric, name, marker, predecessor, and string-parsing operations.           | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Unifies `--block 1..5`, `--block metadata..closing` and `--append-block` parsing in one kernel.     | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Exhaustive matches over `BlockSlot` with zero panics and `[E-SCAF-0301]` on bad inputs.             | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: BlockSlot Implementation ([MIN/REQ]) ]------------------------------------------------------------- | || [B.1.1] IMPL_BS ||
// || | - - [ Group B.1.1.a: `impl BlockSlot` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
impl BlockSlot {                                                                                                     // | || [B.1] IMPL_0    ||
    /**
     * Returns all 5 canonical block slots in monotonic order (`[1, 2, 3, 4, 5]`).
     *
     * # Returns
     * Fixed 5-element array `[Metadata, Opening, Body, Audit, Closing]`.
     *
     * # Panics & Invariants
     * Pure `const fn`; never panics.
     *
     * # Diagnostic & DAR Codes
     * Verified against `BLOCK_COUNT == 5` in Block 4 `A.1`.
     */                                                                                                              // | || [B.1] DOC_ALL   ||
    #[must_use]                                                                                                      // | || [B.1] MU_ALL    ||
    pub const fn all() -> [Self; BLOCK_COUNT] {                                                                      // | || [B.1] FN_ALL    ||
        [Self::Metadata, Self::Opening, Self::Body, Self::Audit, Self::Closing]                                      // | || [B.1] ALL_VAL   ||
    }                                                                                                                // | || [B.1] FN_ALLE   ||
    /**
     * Returns the 1-based OmniCode block number (`1..=5`).
     *
     * # Returns
     * `u8` in `1..=5`.
     *
     * # Panics & Invariants
     * Pure `const fn`; never panics.
     *
     * # Diagnostic & DAR Codes
     * Maps 1:1 to `BLOCK <N>:` structural headers.
     */                                                                                                              // | || [B.1] DOC_NUM   ||
    #[must_use]                                                                                                      // | || [B.1] MU_NUM    ||
    pub const fn as_num(self) -> u8 { self as u8 }                                                                   // | || [B.1] FN_NUM    ||
    /**
     * Returns the 0-based slice index (`0..=4`) corresponding to this block slot.
     *
     * # Returns
     * `usize` in `0..=4`.
     *
     * # Panics & Invariants
     * Pure `const fn`; strictly `< BLOCK_COUNT`.
     *
     * # Diagnostic & DAR Codes
     * Prevents out-of-bounds indexing into 5-element template arrays.
     */                                                                                                              // | || [B.1] DOC_IDX   ||
    #[must_use]                                                                                                      // | || [B.1] MU_IDX    ||
    pub const fn as_index(self) -> usize { (self as usize) - 1 }                                                     // | || [B.1] FN_IDX    ||
    /**
     * Returns the canonical lowercase block stem (`"metadata"` .. `"closing"`).
     *
     * # Returns
     * Static ASCII stem matching `validator/templates/<fam>/<stem>_block.*`.
     *
     * # Panics & Invariants
     * Pure `const fn`; never panics.
     *
     * # Diagnostic & DAR Codes
     * Consumed by `catalog` and `blocks` during disk lookup.
     */                                                                                                              // | || [B.1] DOC_NM    ||
    #[must_use]                                                                                                      // | || [B.1] MU_NM     ||
    pub const fn canonical_name(self) -> &'static str {                                                              // | || [B.1] FN_NM     ||
        match self {                                                                                                 // | || [B.1] NM_M      ||
            Self::Metadata => "metadata",                                                                            // | || [B.1] NM_1      ||
            Self::Opening => "opening",                                                                              // | || [B.1] NM_2      ||
            Self::Body => "body",                                                                                    // | || [B.1] NM_3      ||
            Self::Audit => "audit",                                                                                  // | || [B.1] NM_4      ||
            Self::Closing => "closing",                                                                              // | || [B.1] NM_5      ||
        }                                                                                                            // | || [B.1] NM_ME     ||
    }                                                                                                                // | || [B.1] FN_NME    ||
    /**
     * Returns the uppercase banner marker (`"BLOCK 1:"` .. `"BLOCK 5:"`).
     *
     * # Returns
     * Static uppercase marker matching `omnicheck::core::REQUIRED_BLOCKS`.
     *
     * # Panics & Invariants
     * Pure `const fn`; never panics.
     *
     * # Diagnostic & DAR Codes
     * Consumed by `blocks::extract` & `blocks::order`.
     */                                                                                                              // | || [B.1] DOC_MRK   ||
    #[must_use]                                                                                                      // | || [B.1] MU_MRK    ||
    pub const fn banner_marker(self) -> &'static str {                                                               // | || [B.1] FN_MRK    ||
        match self {                                                                                                 // | || [B.1] MRK_M     ||
            Self::Metadata => "BLOCK 1:",                                                                            // | || [B.1] MRK_1     ||
            Self::Opening => "BLOCK 2:",                                                                             // | || [B.1] MRK_2     ||
            Self::Body => "BLOCK 3:",                                                                                // | || [B.1] MRK_3     ||
            Self::Audit => "BLOCK 4:",                                                                               // | || [B.1] MRK_4     ||
            Self::Closing => "BLOCK 5:",                                                                             // | || [B.1] MRK_5     ||
        }                                                                                                            // | || [B.1] MRK_ME    ||
    }                                                                                                                // | || [B.1] FN_MRKE   ||
    /**
     * Returns the immediate predecessor block (`None` for Block 1, `Some(K-1)` for `2..=5`).
     *
     * # Returns
     * `Option<BlockSlot>` for monotonic `--append-block` checks.
     *
     * # Panics & Invariants
     * Pure `const fn`; never panics.
     *
     * # Diagnostic & DAR Codes
     * Feeds `[E-SCAF-0502]` out-of-order append detection in `blocks::order`.
     */                                                                                                              // | || [B.1] DOC_PRV   ||
    #[must_use]                                                                                                      // | || [B.1] MU_PRV    ||
    pub const fn previous(self) -> Option<Self> {                                                                    // | || [B.1] FN_PRV    ||
        match self {                                                                                                 // | || [B.1] PRV_M     ||
            Self::Metadata => None,                                                                                  // | || [B.1] PRV_1     ||
            Self::Opening => Some(Self::Metadata),                                                                   // | || [B.1] PRV_2     ||
            Self::Body => Some(Self::Opening),                                                                       // | || [B.1] PRV_3     ||
            Self::Audit => Some(Self::Body),                                                                         // | || [B.1] PRV_4     ||
            Self::Closing => Some(Self::Audit),                                                                      // | || [B.1] PRV_5     ||
        }                                                                                                            // | || [B.1] PRV_ME    ||
    }                                                                                                                // | || [B.1] FN_PRVE   ||
    /**
     * Parses a block number (`"1"`..`"5"`) or name (`"metadata"`..`"closing"`) into [`BlockSlot`].
     *
     * # Arguments
     * - `raw`: Caller-supplied block selector string (case-insensitive, trimmed).
     *
     * # Returns
     * `Ok(BlockSlot)` on valid input, or `Err(ScaffoldError)` with `[E-SCAF-0301]`.
     *
     * # Panics & Invariants
     * Never panics; accepts numeric `1..5`, `b1..b5`, and canonical names `metadata..closing`.
     *
     * # Diagnostic & DAR Codes
     * - `[E-SCAF-0301 | Tryte5 249/0xF9 TrapBounds]`: Unrecognized block selector.
     */                                                                                                              // | || [B.1] DOC_PRS   ||
    pub fn parse(raw: &str) -> ScaffoldResult<Self> {                                                                // | || [B.1] FN_PRS    ||
        match raw.trim().to_ascii_lowercase().as_str() {                                                             // | || [B.1] PRS_M     ||
            "1" | "b1" | "metadata" | "meta" => Ok(Self::Metadata),                                                  // | || [B.1] PRS_1     ||
            "2" | "b2" | "opening" | "open" | "axioms" => Ok(Self::Opening),                                         // | || [B.1] PRS_2     ||
            "3" | "b3" | "body" | "theorem" => Ok(Self::Body),                                                       // | || [B.1] PRS_3     ||
            "4" | "b4" | "audit" | "proofs" => Ok(Self::Audit),                                                      // | || [B.1] PRS_4     ||
            "5" | "b5" | "closing" | "close" | "statement" => Ok(Self::Closing),                                     // | || [B.1] PRS_5     ||
            other => Err(ScaffoldError::new(                                                                         // | || [B.1] PRS_ER0   ||
                DIAG_CORE_BAD_BLOCK,                                                                                 // | || [B.1] PRS_ER1   ||
                format!("Invalid block slot '{other}' (expected 1..5 or metadata..closing)"),                        // | || [B.1] PRS_ER2   ||
            )),                                                                                                      // | || [B.1] PRS_ER3   ||
        }                                                                                                            // | || [B.1] PRS_ME    ||
    }                                                                                                                // | || [B.1] FN_PRSE   ||
}                                                                                                                    // | || [B.1] IMPL_E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> BorderMode & StampOptions Helpers | Z=0 OPTIONS ]-------------------------------------------+ || [B.2] OPTIONS   ||
// || | DOC: WHAT - Exposes column ceilings for `BorderMode` and resolves active `StampOptions` block lists cleanly.    | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps border width limits and single/append/full block selection consistent across `stamp` & `cli`. | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `BorderMode::max_cols` (`143` vs `100`) and `StampOptions::requested_blocks` inside `B.2.1`.        | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: BorderMode & StampOptions Implementations ([MIN/REQ]) ]-------------------------------------------- | || [B.2.1] OPT_IMP ||
// || | - - [ Group B.2.1.a: `impl BorderMode` & `impl StampOptions` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl BorderMode {                                                                                                    // | || [B.2] BM_IMP    ||
    /**
     * Returns the visible column ceiling enforced for this border discipline (`143` or `100`).
     *
     * # Returns
     * `143` for [`BorderMode::Closed143`], `100` for [`BorderMode::Open100`] and `JsonData`.
     *
     * # Panics & Invariants
     * Pure `const fn`; never panics.
     *
     * # Diagnostic & DAR Codes
     * Aligns 1:1 with `omnicheck::common::vault::SOVEREIGN_VAULT_COLS` (`143`).
     */                                                                                                              // | || [B.2] DOC_MC    ||
    #[must_use]                                                                                                      // | || [B.2] MU_MC     ||
    pub const fn max_cols(self) -> usize {                                                                           // | || [B.2] FN_MC     ||
        match self {                                                                                                 // | || [B.2] MC_M      ||
            Self::Closed143 => 143,                                                                                  // | || [B.2] MC_143    ||
            Self::Open100 | Self::JsonData => 100,                                                                   // | || [B.2] MC_100    ||
        }                                                                                                            // | || [B.2] MC_ME     ||
    }                                                                                                                // | || [B.2] FN_MCE    ||
}                                                                                                                    // | || [B.2] BM_IMPE   ||
impl StampOptions {                                                                                                  // | || [B.2] SO_IMP    ||
    /**
     * Returns the ordered [`BlockSlot`] list requested by `block`, `append_block`, or full-file.
     *
     * # Returns
     * Single-element vector for `--block` / `--append-block`, or all 5 blocks when neither is set.
     *
     * # Panics & Invariants
     * Never panics; prioritizes `append_block` if explicitly populated alongside `block`.
     *
     * # Diagnostic & DAR Codes
     * Consumed by `stamp::render` & `stamp::verify` to distinguish single-block vs 5-block mode.
     */                                                                                                              // | || [B.2] DOC_RB    ||
    #[must_use]                                                                                                      // | || [B.2] MU_RB     ||
    pub fn requested_blocks(&self) -> Vec<BlockSlot> {                                                               // | || [B.2] FN_RB     ||
        if let Some(b) = self.append_block { vec![b] }                                                               // | || [B.2] RB_APP    ||
        else if let Some(b) = self.block { vec![b] }                                                                 // | || [B.2] RB_BLK    ||
        else { BlockSlot::all().to_vec() }                                                                         // ==| || [B.2] RB_ALL    ||
    }                                                                                                                // | || [B.2] FN_RBE    ||
}                                                                                                                    // | || [B.2] SO_IMPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Core-Kernel Readiness Gate | Z=0 GATE ]--------------------------------------------------+ || [B.3] GATE      ||
// || | DOC: WHAT - Evaluates Rung-3 readiness from revision pin, lower seals and self-audit flag.                      | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Grounds Block 4 Proof Sheet and Block 5 Flight Card on one pure `const fn`.                         | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn eval_core_verdict` returning `+1`, `-1`, or `-2`.                               | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `eval_core_verdict` Pure Const Gate ([MIN/REQ]) ]-------------------------------------------------- | || [B.3.1] EVAL    ||
// || | - - [ Group B.3.1.a: `eval_core_verdict` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Evaluates Rung-3 core readiness as a quad-state T4 weight (`+1`, `-1`, `-2`).
 *
 * # Arguments
 * - `rev`: Observed `core` revision (`5`).
 * - `ready`: `true` when Rung-3 self-audit passed.
 *
 * # Returns
 * `-2` on revision/lower-seal halt, `-1` when `!ready`, or `+1` when ready.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-SCAF-0901 | Tryte5 243/0xF3 Halt]`: Returned as `-2`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn eval_core_verdict(rev: u32, ready: bool) -> i8 {                                                        // | || [B.3] FN_EV     ||
    if CORE_SEALED != 1 || rev != CORE_INTERFACE_REV { -2 } else if !ready { -1 } else { 1 }                       // ==| || [B.3] EV_RET    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [B.4] CONTRACT  ||
// ||   : For Everyday Builders: Turns block names and numbers cleanly into exact 5-Block template slots.               : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Keeps `BlockSlot`, `BorderMode` & `StampOptions` pure and zero-I/O in Rung 3.    : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Acyclic `rust_body.lib` grounding Rungs 4..8 on `CORE_SEALED == 1`.     : || [B.4] ENGINE    ||
// ||   : @body_contract class=rust_body.lib | subsystems=3 | zero_deps=true | zero_unsafe=true | no_leak=true          : || [B.4] CONTR_1   ||
// ||   : @body_contract+ audience=tri | schema_tier=standard | subsections=3 | groups=3                                : || [B.4] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+


// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT PROCEDURES BLOCK | [V&V] T4 INTERLOCK | AUDIT --> CLOSING | Rung-3 Core Kernel QA    | [Z:+1] AUDIT  || [Z:+1] AUDIT    ||
// || Level 2 Rooms: [A.0] Index | [A.1] Calipers | [A.2] Self-Audit | [A.3] Triad | [A.4] Tests | [A.5] Proof | [A.6]    || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: QA INDEX (class=rust_audit.lib | A.0 -> A.1..A.6 | AUDIT --> CLOSING) | Z=0 ATRIUM ]-------------------+ || [MIN/REQ] A.0   ||
// || | - [A.1..A.3] [VERIFY]/[VALIDATE]/[ASSERT] : Calipers (`BLOCK_COUNT == 5`, `0x0008`), self-audit & triad gate.   | || [A.0] STEP_1    ||
// || | - [A.4..A.6] [EMERGE]/[PROOF]/[WHY]       : Inline 4-section tests, 1x `core_proof_sheet` & `@audit_contract`.  | || [A.0] STEP_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Section 1 - Always Pass (Compile-Time Calipers) | Z=0 VERIFY ]--------------------------------+ || [A.1] VERIFY    ||
// || | DOC: WHAT - Locks Rev 5, `BLOCK_COUNT == 5`, `CORE_SEALED == 1`, `0x0008` & exact 16B `CoreProofSheet`.         | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Stops compilation immediately if 5-Block cardinality or lower-rung seals drift.                     | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Static `const _: () = assert!(...)` assertions verified before runtime.                             | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static Pins & POD Size Assertions ([MIN/REQ]) ]---------------------------------------------------- | || [A.1.1] ASSERTS ||
// || | - - [ Group A.1.1.a: Const Calipers & `core_static_proof` ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(CORE_INTERFACE_REV == 5 && CORE_SEALED == 1);                                                  // | || [A.1] CAL_REV   ||
const _: () = assert!(BLOCK_COUNT == 5 && CORE_RUNG_BATON == 0x0008);                                                // | || [A.1] CAL_BLK   ||
const _: () = assert!(std::mem::size_of::<CoreProofSheet>() == 16);                                                  // | || [A.1] CAL_PS    ||
/** Certifies Rung-3 compile-time invariants (`Rev 5`, `BLOCK_COUNT == 5`, `0x0008`). */                             // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn core_static_proof() -> bool {                                                                           // | || [A.1] FN_SP     ||
    CORE_INTERFACE_REV == 5 && CORE_SEALED == 1 && BLOCK_COUNT == 5                                                  // | || [A.1] SP_RET    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Section 2 - Never Fail (Runtime Self-Audit) | Z=0 VALIDATE ]--------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies `BlockSlot::parse` for `1..5` + names, rejects `0`/`6` & checks `BorderMode::max_cols`.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every upper rung receives exact 5-Block slot semantics without panics.                   | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - `core_self_audit` exercises positive and negative slot parsers in memory.                           | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: Runtime Core Self-Audit ([MIN/REQ]) ]-------------------------------------------------------------- | || [A.2.1] AUDIT   ||
// || | - - [ Group A.2.1.a: `core_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/** Runs in-memory self-audit proving `BlockSlot`, `BorderMode` & `StampOptions` invariants. */                      // | || [A.2] DOC_SA    ||
#[must_use]                                                                                                          // | || [A.2] MU_SA     ||
pub fn core_self_audit() -> bool {                                                                                   // | || [A.2] FN_SA     ||
    core_static_proof()                                                                                              // | || [A.2] SA_1      ||
        && BlockSlot::parse("1") == Ok(BlockSlot::Metadata)                                                          // | || [A.2] SA_2      ||
        && BlockSlot::parse("closing") == Ok(BlockSlot::Closing)                                                     // | || [A.2] SA_3      ||
        && BlockSlot::parse("0").is_err()                                                                            // | || [A.2] SA_4      ||
        && BlockSlot::parse("6").is_err()                                                                            // | || [A.2] SA_5      ||
        && BlockSlot::Metadata.previous().is_none()                                                                  // | || [A.2] SA_6      ||
        && BlockSlot::Closing.previous() == Some(BlockSlot::Audit)                                                   // | || [A.2] SA_7      ||
        && BorderMode::Closed143.max_cols() == 143                                                                   // | || [A.2] SA_8      ||
        && BorderMode::Open100.max_cols() == 100                                                                   // ==| || [A.2] SA_9      ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [TRIAD] Section 3 - Live Triad Gate | Z=0 TRIAD ]------------------------------------------------------+ || [A.3] TRIAD     ||
// || | DOC: WHAT - Evaluates `core_triad_gate` mapping static proof & self-audit onto T4 weights (`+1/-1/-2`).         | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies Block 4 `A.5` `core_proof_sheet` with one exact section-3 verdict.                         | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Calls `eval_core_verdict(CORE_INTERFACE_REV, audit_ok)`.                                            | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: `core_triad_gate` ([MIN/REQ]) ]-------------------------------------------------------------------- | || [A.3.1] GATE    ||
// || | - - [ Group A.3.1.a: `core_triad_gate` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
/** Grades Rung-3 core readiness as `+1`, `-1`, or `-2`. */                                                          // | || [A.3] DOC_TG    ||
#[must_use]                                                                                                          // | || [A.3] MU_TG     ||
pub const fn core_triad_gate(audit_ok: bool) -> i8 {                                                                 // | || [A.3] FN_TG     ||
    eval_core_verdict(CORE_INTERFACE_REV, audit_ok)                                                                // ==| || [A.3] TG_RET    ||
}                                                                                                                    // | || [A.3] FN_TGE    ||
// || | +1:CLEAR | 0:CATCH | -1:THROW | NULL:TRIPWIRE -> Quad-State Rung-3 Core Kernel Signal Semantics                 | || [A.3] SIG_QUAD  ||
// || | DAR_MAP  : A.1=O.3_block_count@R20 | A.2=core_self_audit@R10 | A.3=core_triad_gate@R15 | A.4=core_tests@R5      | || [A.3] DAR_MAP   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Section 4 - Always Pass/Never Fail/Assertions/Emergence Suite | Z=0 UNIT ]--------------------+ || [A.4] UNIT      ||
// || | DOC: WHAT - Exercises `BlockSlot`, `StampOptions::requested_blocks` & Proof Sheet under `#[cfg(test)]`.         | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Catches any regression inside `src/core.rs` locally during `cargo test --lib`.                      | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Targeted unit check inside `mod tests`.                                                             | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: Inline Verification Suite ([STD]) ]---------------------------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: `core::tests` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_T     ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW_IT  ||
mod tests {                                                                                                          // | || [A.4] MOD_T     ||
    use super::*;                                                                                                    // | || [A.4] USE_S     ||
    #[test]                                                                                                          // | || [A.4] T1_AT     ||
    fn sec1_to_sec4_core_slots_and_proof_sheet() {                                                                   // | || [A.4] T1_FN     ||
        let sheet = core_proof_sheet();                                                                              // | || [A.4] T1_SH     ||
        assert_eq!(sheet.earned_baton, CORE_RUNG_BATON);                                                             // | || [A.4] T1_A1     ||
        assert_eq!(StampOptions::default().requested_blocks().len(), 5);                                             // | || [A.4] T1_A2     ||
    }                                                                                                                // | || [A.4] T1_END    ||
}                                                                                                                    // | || [A.4] MOD_TE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16B Proof Sheet Synthesizer | Z=0 PROOF ]-------------------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16-byte `CoreProofSheet` certifying Rung-3 (`0x0008`) in 1x pass.                       | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Consumed directly by `src/lib.rs` to earn Rung-3 crate baton `0x0008`.                              | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates static proof, self-audit & triad gate once into a C-ABI `16B` POD.                        | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `core_proof_sheet` ([MIN/REQ]) ]------------------------------------------------------------------- | || [A.5.1] SYNTH   ||
// || | - - [ Group A.5.1.a: `core_proof_sheet` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
/** Synthesizes [`CoreProofSheet`] certifying Rung-3 (`earned_baton == 0x0008` when clean). */                       // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn core_proof_sheet() -> CoreProofSheet {                                                                        // | || [A.5] FN_PS     ||
    let s1 = if core_static_proof() { 1 } else { -2 };                                                               // | || [A.5] PS_S1     ||
    let sa = core_self_audit();                                                                                      // | || [A.5] PS_SA     ||
    let s2 = if sa { 1 } else { -2 };                                                                                // | || [A.5] PS_S2     ||
    let s3 = core_triad_gate(sa);                                                                                    // | || [A.5] PS_S3     ||
    let s4 = s3;                                                                                                     // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let ok = s1 > 0 && t4 > 0;                                                                                       // | || [A.5] PS_OK     ||
    CoreProofSheet {                                                                                                 // | || [A.5] PS_R0     ||
        earned_baton: if ok { CORE_RUNG_BATON } else { 0 },                                                          // | || [A.5] PS_BTN    ||
        criteria_mask: if ok { 0x000F } else { 0 },                                                                  // | || [A.5] PS_MSK    ||
        escalation_code: if ok { 0 } else { 301 },                                                                   // | || [A.5] PS_ESC    ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_SECS   ||
        validity: if s1 > 0 && s2 > 0 { 1 } else { -2 }, soundness: s3, t4_verdict: t4, reserved: 0,                 // | || [A.5] PS_TAIL   ||
    }                                                                                                              // ==| || [A.5] PS_END    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms block names, numbers, and border limits behave predictably everywhere.        : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Synthesizes 16B `CoreProofSheet` releasing Rung-3 baton `0x0008`.                : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.lib` certifying Rung-3 before `catalog`/`stamp`.   : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.lib | four_sections=true | proof_sheet=true | zero_deps=true | no_leak=true  : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ audience=tri | schema_tier=standard | subsections=5 | groups=5                               : || [A.6] CONTR_2   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+



// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.lib | role=library_module | AUDIT --> CLOSING) | Z=0 T4 PORT ]-------+ || [C.0] INDEX     ||
// || | - [C.1] [PLAY]    [MIN/REQ] Exec & Readiness : `core_ready_sheet`, `is_core_ready` & `core_status`.             | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] [MIN/REQ] DAR Projectors   : `project_core_rail_label`, `project_core_tryte5` & 4 exits.      | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  [STD]     Module Seal      : `CORE_MODULE_ID`, `CORE_CLOSING_SEALED` & Block 4 A.5 ref.       | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  [STD]     Commit Gate      : `can_commit_core`, `commit_core_baton` & `@closing_contract`.    | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] [MIN/REQ] 4 Voices & 3rdKey: Tri-Audience WHY, 4 witness lines & `@scripture_third_key`.      | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Sandwich-Effect Readiness & Baton Probe | Z=0 EXEC ]-------------------------------------+ || [C.1] EXEC      ||
// || | DOC: WHAT - Runs Block 4 `core_proof_sheet` once and exposes `is_core_ready` and `core_status`.                 | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees `BlockSlot`, `BorderMode` & `StampOptions` clear before `lib.rs` collects `0x0008`.      | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only probes delegating strictly to Block 4 `A.5` `core_proof_sheet`.                          | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: Live Readiness Handshake ([MIN/REQ]) ]------------------------------------------------------------- | ||[C.1.1] EXEC_PORT||
// || | - - [ Group C.1.1.a: `core_ready_sheet`, `is_core_ready` & `core_status` ] - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Returns the synthesized 16-byte [`CoreProofSheet`] certifying Rung-3 core types (`1x`).
 *
 * # Returns
 * A stack [`CoreProofSheet`] with `earned_baton == 0x0008` when all core invariants hold.
 *
 * # Panics & Invariants
 * Never panics; zero I/O.
 *
 * # Diagnostic & DAR Codes
 * - `earned_baton == 0x0008` -> `[I-SCAF-0001]` | `0` -> `[E-SCAF-0301]`.
 */                                                                                                                  // | || [C.1] DOC_SH    ||
#[must_use]                                                                                                          // | || [C.1] MU_SH     ||
pub fn core_ready_sheet() -> CoreProofSheet {                                                                        // | || [C.1] FN_SH     ||
    core_proof_sheet()                                                                                               // | || [C.1] SH_RET    ||
}                                                                                                                    // | || [C.1] FN_SHE    ||
/** Returns the 16-byte [`CoreProofSheet`] Flight Card alias certifying Rung-3 readiness (`1x`). */                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn core_flight_card() -> CoreProofSheet { core_proof_sheet() }                                                 // ==| || [C.1] FN_FC     ||
/**
 * Returns `true` when Rung-3 `core` earns its `0x0008` baton cleanly.
 *
 * # Returns
 * `true` when `core_proof_sheet().earned_baton == 0x0008`, else `false`.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-SCAF-0001]` | `false` -> `[E-SCAF-0301]`.
 */                                                                                                                  // | || [C.1] DOC_RDY   ||
#[must_use]                                                                                                          // | || [C.1] MU_RDY    ||
pub fn is_core_ready() -> bool {                                                                                     // | || [C.1] FN_RDY    ||
    core_proof_sheet().earned_baton == 0x0008                                                                        // | || [C.1] RDY_RET   ||
}                                                                                                                    // | || [C.1] FN_RDYE   ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for lightweight Rung-3 diagnostics.
 *
 * # Returns
 * Static ASCII status string `"READY"` or `"UNAVAILABLE"`.
 *
 * # Panics & Invariants
 * Never panics.
 *
 * # Diagnostic & DAR Codes
 * - `"READY"` -> `[I-SCAF-0001]` | `"UNAVAILABLE"` -> `[E-SCAF-0301]`.
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn core_status() -> &'static str {                                                                               // | || [C.1] FN_STS    ||
    if is_core_ready() { "READY" } else { "UNAVAILABLE" }                                                            // | || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop 4 Exits & Double/Triple-Rail Diagnostics | Z=0 PROJECT ]---------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `CoreProofSheet` onto Double-Rail posture strings and Tryte5 sentinel octets.              | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Safe-stop Halt precedence keeps invalid block-slot states from leaking upward into `catalog`/`cli`. | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - `const fn` projectors `project_core_rail_label` & `project_core_tryte5`.                            | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: Quad-State Exits & Tryte5 Projectors ([MIN/REQ]) ]------------------------------------------------- | || [C.2.1] POS_HDR ||
// || | - - [ Group C.2.1.a: `project_core_rail_label` & `project_core_tryte5` ] - - - - - - - - - - - - - - - - - - -  | || [GRP] C.2.1.a   ||
// || | - proceed  : +1:PROCEED   ( BlockSlot 1..5, BorderMode & StampOptions verified; baton `0x0008` earned )         | || [C.2] POS_1     ||
// || | - await    : 0:AWAIT      ( Pure kernel type definitions resting cleanly without side effects )                 | || [C.2] POS_2     ||
// || | - rollback : -1:ROLLBACK  ( Closing <-- Audit <-- Body: unknown block name or number `[E-SCAF-0301]` )          | || [C.2] POS_3     ||
// || | - halt     : NULL:HALT    ( Broken Rev-5 pin or lower seal mismatch locks Rung-3 closed )                       | || [C.2] POS_4     ||
// || | - rails    : Double-Rail Macro CPI- <-> Micro -SI + Triple-Rail Proof Card (proof_sheet_ref: Block 4 A.5)       | || [C.2] RAILS     ||
/**
 * Projects a [`CoreProofSheet`] onto its Double-Rail posture label.
 *
 * # Arguments
 * - `sheet`: Borrowed [`CoreProofSheet`].
 *
 * # Returns
 * `"TRIP:HALT"`, `"THROW:ROLLBACK"`, `"CLEAR:AWAIT"`, or `"CLEAR:PROCEED"`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly to `[I-SCAF-0001]`, `[E-SCAF-0301]`, and `[E-SCAF-0901]`.
 */                                                                                                                  // | || [C.2] DOC_PRL   ||
#[must_use]                                                                                                          // | || [C.2] MU_PRL    ||
pub const fn project_core_rail_label(sheet: &CoreProofSheet) -> &'static str {                                       // | || [C.2] FN_PRL    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { "TRIP:HALT" }                                                 // | || [C.2] PRL_H     ||
    else if sheet.t4_verdict == -1 { "THROW:ROLLBACK" }                                                              // | || [C.2] PRL_R     ||
    else if sheet.t4_verdict == 0 { "CLEAR:AWAIT" }                                                                  // | || [C.2] PRL_A     ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] PRL_P     ||
}                                                                                                                    // | || [C.2] FN_PRLE   ||
/**
 * Projects a [`CoreProofSheet`] onto its Track 0 Tryte5 sentinel byte (`243..=249`).
 *
 * # Arguments
 * - `sheet`: Borrowed [`CoreProofSheet`].
 *
 * # Returns
 * `243` (`Halt`), `249` (`TrapBounds`), `245` (`Await`), or `246` (`Proceed`).
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * Aligns directly with `omnicheck::error::Tryte5Trunk`.
 */                                                                                                                  // | || [C.2] DOC_PT5   ||
#[must_use]                                                                                                          // | || [C.2] MU_PT5    ||
pub const fn project_core_tryte5(sheet: &CoreProofSheet) -> u8 {                                                     // | || [C.2] FN_PT5    ||
    if sheet.validity <= 0 || sheet.t4_verdict <= -2 { 243 }                                                         // | || [C.2] PT5_H     ||
    else if sheet.t4_verdict == -1 { 249 }                                                                           // | || [C.2] PT5_R     ||
    else if sheet.t4_verdict == 0 { 245 }                                                                            // | || [C.2] PT5_A     ||
    else { 246 }                                                                                                   // ==| || [C.2] PT5_P     ||
}                                                                                                                    // | || [C.2] FN_PT5E   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Canonical Module Seal & Proof Card Reference | Z=0 RECORD ]-----------------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `CORE_MODULE_ID` matching Block 1 `@id` and `CORE_CLOSING_SEALED` baton constant.         | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives Rungs 4..8 an O(1) identity & seal anchor reconciling Blocks 1..4 cleanly.                    | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static constants bound directly to `CORE_SEALED`.                                                   | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: Module Identity & Closing Seal ([MIN/REQ]) ]------------------------------------------------------- | || [C.3.1] SEAL_HD ||
// || | - - [ Group C.3.1.a: `CORE_MODULE_ID` & `CORE_CLOSING_SEALED` ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical dot-separated module identity constant matching Block 1 `@id`. */                                      // | || [C.3] DOC_ID    ||
pub const CORE_MODULE_ID: &str = "omnicode.track7.validator.omniscaffold.core";                                      // | || [C.3] SEAL_ID   ||
/** Earned compile-time closing baton mirroring `CORE_SEALED` (`1`). */                                              // | || [C.3] DOC_SLD   ||
pub const CORE_CLOSING_SEALED: u32 = CORE_SEALED;                                                                  // ==| || [C.3] SEALED    ||
// || | proof_sheet_ref : Block 4 A.5 (VALID+SOUND) | coordinate : v0.2.0-dev | t4_state : +1:PROCEED                   | || [C.3] PROOF_REF ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Atomic Commit Gate & @closing_contract | Z=0 COMMIT ]-----------------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Enforces Commit Law via `can_commit_core` & `commit_core_baton` alongside `@closing_contract`.      | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Releases Rung-3 baton `0x0008` ONLY when `CoreProofSheet` clears `+1:PROCEED`.                      | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Zero-heap `const fn` predicates verified cleanly by `lib.rs`.                                       | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: Commit Law Predicate & Baton Emitter ([STD]) ]----------------------------------------------------- | || [C.4.1] CMT_FN  ||
// || | - - [ Group C.4.1.a: `can_commit_core` & `commit_core_baton` ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.4.1.a   ||
/**
 * Pure `const` Commit Law predicate verifying whether `sheet` may release baton `0x0008`.
 *
 * # Arguments
 * - `sheet`: Borrowed [`CoreProofSheet`].
 *
 * # Returns
 * `true` strictly when sealed, `earned_baton == 0x0008`, `escalation_code == 0`, `t4_verdict > 0`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `true` -> `[I-SCAF-0001]` | `false` -> `[E-SCAF-0301]`.
 */                                                                                                                  // | || [C.4] DOC_CAN   ||
#[must_use]                                                                                                          // | || [C.4] MU_CAN    ||
pub const fn can_commit_core(sheet: &CoreProofSheet) -> bool {                                                       // | || [C.4] FN_CAN    ||
    CORE_CLOSING_SEALED == 1 && !CORE_MODULE_ID.is_empty()                                                           // | || [C.4] CAN_1     ||
        && sheet.earned_baton == 0x0008 && sheet.escalation_code == 0                                                // | || [C.4] CAN_2     ||
        && sheet.validity > 0 && sheet.t4_verdict > 0 && sheet.reserved == 0                                       // ==| || [C.4] CAN_3     ||
}                                                                                                                    // | || [C.4] FN_CANE   ||
/**
 * Atomically releases Rung-3 baton `0x0008` when [`can_commit_core`] holds.
 *
 * # Arguments
 * - `sheet`: Borrowed [`CoreProofSheet`].
 *
 * # Returns
 * `Ok(0x0008)` when verified, else `Err(sheet.t4_verdict)`.
 *
 * # Panics & Invariants
 * Pure `const fn`; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `Ok(0x0008)` -> `[I-SCAF-0001]` | `Err(_)` -> `[E-SCAF-0301]`.
 */                                                                                                                  // | || [C.4] DOC_CMT   ||
pub const fn commit_core_baton(sheet: &CoreProofSheet) -> Result<u32, i8> {                                          // | || [C.4] FN_CMT    ||
    if can_commit_core(sheet) { Ok(sheet.earned_baton) } else { Err(sheet.t4_verdict) }                            // ==| || [C.4] CMT_RET   ||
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
// ||   : For Everyday Builders: Confirms block names, numbers, and stamping flags are locked and ready to use.         : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Publishes `core_ready_sheet`, Tryte5 projectors & atomic bit `0x0008` commit.    : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Rung-3 closing port anchoring Rungs 4..8 on `CORE_SEALED`.     : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : BlockSlot 1..5, BorderMode & StampOptions clear; bit `0x0008` commits.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Pure kernel types hold calmly at rest with zero allocation.                : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Invalid block selector rejected cleanly via `[E-SCAF-0301]`.               : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken Rev-5 pin or lower seal mismatch locks Rung-3 closed.               : || [C.5] WIT_NULL  ||
// ||   : @scripture_third_key Hebrews 11:33 (open:WEB) [C124.84[0--0-]]                                                : || [C.5] 3RD_KEY   ||
// ||   :   "who, through faith subdued kingdoms, worked out righteousness, obtained promises, stopped the mouths       : || [C.5] 3RD_TXT   ||
// ||   :   of lions,"                                                                                                  : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
