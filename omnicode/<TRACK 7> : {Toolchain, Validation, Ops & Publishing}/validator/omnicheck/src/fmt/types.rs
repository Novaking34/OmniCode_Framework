// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7A Formatter Leaf: types (`0x0001`) | [Z:+1] META   || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SUBCLASS MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]----+ || [MIN/REQ] M.0   ||
// || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional domain drawer.              | || [M.0] TIER_KEY  ||
// || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]).| || [M.0] HIERARCHY ||
// || | - [class]  rust_opening.leaf : Wing 7A formatter types leaf (`24` families, `108` templates, `0x0001`).         | || [M.0] LEAF_CLS  ||
// || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT].                    | || [M.0] ITEM_1    ||
// || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.       | || [M.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [MIN/REQ] M1..3 ||
// || | ---[ M.1.1: Project & File Lineage ([MIN/REQ]) ]--------------------------------------------------------------- | || [M.1.1] LINEAGE ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/fmt/types.rs                                                             | || [M.1] FILE      ||
// || | ---[ M.2.1: Identity, Strata & Formatter Types Ontology ([STD]) ]---------------------------------------------- | || [M.2.1] IDENT   ||
// || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.a   ||
// || | @id            omnicode.track7.validator.omnicheck.fmt.types                                                    | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7: Automated Toolchain - Wing 7A Option A Formatter Types Leaf (`0x0001`)                  | || [M.2] LAYER     ||
// || | - - [ Group M.2.1.b: Archetype & Executable Types Ontology ] - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.b   ||
// || | @archetype     operational | zero_deps | zero_unsafe | tier_1_working                                           | || [M.2] KIND      ||
// || | @ontology      ACTIVE <leaf> [ rust_vault ] | Wing 7A `fmt::types` (`0x0001`) | Option A 143+1 LF = 144 B       | || [M.2] ONTOLOGY  ||
// || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]----------------------------------------------- | || [M.3.1] LIFE    ||
// || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.a   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV       ||
// || | - - [ Group M.3.1.b: Provenance, Authorship & Repository ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.b   ||
// || | @created       2026-12-29                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHOR    ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] REPO      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.3] END       ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: PLACEMENT | M.5: HARDWARE & SCALE | M.6: SEAMS, INVARIANTS & DRAWER | Z=0 PLACEMENT ]------------------+ || [MIN/REQ] M4..6 ||
// || | ---[ M.4.1: System Placement, Role & Maturity ([STD]) ]-------------------------------------------------------- | || [M.4.1] PLACE   ||
// || | @system        OmniCode Track 7 Structural Validator (`omnicheck::fmt::types`)                                  | || [M.4] SYSTEM    ||
// || | @role          Define 24 TemplateFamily Variants, FmtMode/FmtTier, Profile & Alignment Telemetry Structs        | || [M.4] ROLE      ||
// || | @maturity      Rev 5 5-Block Hardened | Option A 143+1 `+1:STANDARD` Wing-7A Leaf (`0x0001`)                    | || [M.4] MATURITY  ||
// || | ---[ M.5.1: Hardware Chassis & Complexity Bounds ([STD]) ]----------------------------------------------------- | || [M.5.1] CHASSIS ||
// || | @chassis       zero-deps | Rust 2024 std-only | zero_unsafe | 12B FlightCard | 16B ProofSheet (`0x0001`)        | || [M.5] CHASSIS   ||
// || | @scale         O(1) path family routing across 24 Option A template profiles (`108` embedded template files)    | || [M.5] SCALE     ||
// || | ---[ M.6.1: Architectural Seams, Invariants & Domain Drawer ([MIN/REQ] + [OPT/EXT]) ]-------------------------- | || [M.6.1] SEAMS   ||
// || | @seams         in: crate::common::paths + crate::core + crate::error | out: fmt/{zones..mod}.rs & cli           | || [M.6] SEAMS     ||
// || | @invariants    5-Block Rev 5; ACTIVE_FMT_PROFILE_COUNT == 24; preserves all 20 prior variants + Shell/Omni/Tape | || [M.6] INVAR     ||
// || | @wx_safe       executable_rust_lib (pure value types & path classification; zero filesystem writes)             | || [M.6] WX_SAFE   ||
// || | - - [ Group M.6.1.a: Optional Domain Metadata Drawer ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.6.1.a   ||
// || | @format        rust-2024-option-a-143-col-leaf                                                                  | || [OPT/EXT] FMT   ||
// || | @envelope      closed-143+1-lf-144b-fmt-types                                                                   | || [OPT/EXT] ENV   ||
// || | @tags          wing7a, fmt, types, 24-profiles, shell, shell-runner, omni, tape, tier1-3, 0x0001                | || [OPT/EXT] TAGS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.6] END       ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: SCRIPTURE GROUNDING & ALGO-02 V2 SEAL | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
// ||   : @scripture_kjv Ezekiel 43:17                                                                                  : || [Z:-1] KJV (0)  ||
// ||   :   "And the settle shall be fourteen cubits long and fourteen broad in the four squares thereof; and the border: || [Z:-1] KJV_TXT  ||
// ||   :   about it shall be half a cubit; and the bottom thereof shall be a cubit about..."                           : || [Z:-1] KJV_TXT2 ||
// ||   : @scripture_web 1 Kings 7:31                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "The mouth of it within the capital and above was a cubit... and also on the mouth of it were engravings,   : || [Z:-1] WEB_TXT  ||
// ||   :   and their panels were foursquare, not round."                                                               : || [Z:-1] WEB_TXT2 ||
// ||   : @principle     Measured four-square types pin every Option A family, tier, posture, and diagnostic cleanly    : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:87cc2942248f61383cc7c096:b6313737bdb6d75f96bec46e3a3786431e5cfe4e01969b9b      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.7] FLOOR     ||
// ||                                                                                                                     || [M.8] OPEN      ||
// || +---[ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE BRIEF) | Z=0 ORIENTATION ]----------------------------------+ || [MIN/REQ] M.8   ||
// || | PURPOSE & ARCHITECTURAL ROLE:                                                                                   | || [M.8] HEADER    ||
// || |   Houses all shared Wing 7A formatter types: 24-variant `TemplateFamily` (including `Shell`, `ShellRunner`,     | || [M.8] SUMMARY   ||
// || |   `Omni`, and `Tape`), `FmtMode`, `FmtTier`, `FmtTemplateProfile`, `TemplateAlignment`, and `FmtFileResult`.    | || [M.8] SUMMARY+  ||
// || |   For Everyday Builders: Gives every supported OmniCode language a clean named identity and status report card. | || [M.8] HUMAN     ||
// || |   For Intermediate Developers: Centralizes formatter enums/structs once so leaves never duplicate definitions.  | || [M.8] INTERMED  ||
// || |   For Senior Engineers & CPI-SI Agents: Zero-dep Wing-7A foundation leaf (`0x0001`, `DIAG_FMT_TYPES_0101..0104`)| || [M.8] ENGINE    ||
// || |     preserving 100% public struct/enum field compatibility for `src/cli/` and downstream Track 7 callers.       | || [M.8] ENGINE+   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.8] END       ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [MIN/REQ] M.9   ||
// ||   : @metadata_contract archetype=rust_metadata | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true   : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=5                            : || [M.9] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.9] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Wing 7A Formatter Types (`0x0001`) | [Z:+1] OPEN   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Pins | O.3 Core Types | O.4 PODs | O.5 Model | O.6 Gate           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & Formatter Types Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]-----------+ || [O.0] INDEX     ||
// || | - [class]  rust_opening.leaf : Shared types for Wing 7A (`24` profiles, `108` templates, Tier 1..3, `0x0001`).  | || [O.0] HOST_CLS  ||
// || | - [O.1]    Module Doc & Uses : Closed `/*! ... */` doc, `std::fmt`, `PathBuf`, `ColumnZoneMetrics`, `error`.    | || [O.0] ITEM_1    ||
// || | - [O.2]    Revision & Pins   : `FMT_TYPES_REV == 5`, `ACTIVE_FMT_PROFILE_COUNT == 24`, `108` templates.         | || [O.0] ITEM_2    ||
// || | - [O.3]    Domain Types      : `TemplateFamily` (24), `TemplateSource`, `TemplatePosture`, `FmtMode`, `FmtTier`.| || [O.0] ITEM_3    ||
// || | - [O.4]    Telemetry & PODs  : `FmtTemplateProfile`, `TemplateAlignment`, `FmtFileResult` + 12B/16B leaf PODs.  | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Gate    : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.               | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Rustdoc & Core Imports | Z=0 IMPORTS ]----------------------------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Declares inner module rustdoc and imports path/zone/error primitives for `fmt::types`.              | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps all Wing 7A type definitions zero-dep and directly tied to `DIAG_FMT_TYPES_0101..0104`.       | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` documentation followed by explicit named imports inside `O.1.1`.                | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Rustdoc & Named Imports ([MIN/REQ]) ]------------------------------------------------------- | || [O.1.1] IMPORTS ||
// || | - - [ Group O.1.1.a: Inner Docstring & Crate Seam Imports ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.1.1.a   ||
/*!
 * Wing 7A shared value types leaf (`omnicheck::fmt::types`, `0x0001`).
 *
 * Houses the `24`-variant [`TemplateFamily`] catalog (`108` unique Option A templates including
 * `Shell`, `ShellRunner`, `Omni`, and `Tape`), [`TemplateSource`], [`TemplatePosture`],
 * [`FmtMode`], [`FmtTier`], [`FmtDiagnostic`], [`FmtLineDiff`], [`FmtTemplateProfile`],
 * [`TemplateAlignment`], and [`FmtFileResult`].
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0101 | Tryte5 251/0xFB TrapParityCrc | -1:ROLLBACK]`: `DIAG_FMT_TYPES_COUNT_DRIFT`.
 * - `[E-FMT-0102 | Tryte5 249/0xF9 TrapBounds    | -1:ROLLBACK]`: `DIAG_FMT_TYPES_POSTURE_DRIFT`.
 * - `[I-FMT-0103 | Tryte5 245/0xF5 Await         | 0:AWAIT    ]`: `DIAG_FMT_TYPES_LEGACY_AWAIT`.
 * - `[E-FMT-0104 | Tryte5 243/0xF3 Halt          | NULL:HALT  ]`: `DIAG_FMT_TYPES_SELF_AUDIT_HALT`.
 */                                                                                                                  // | || [O.1] DOC_END   ||
use std::fmt;                                                                                                        // | || [O.1] USE_FMT   ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.1] USE_PATH  ||
use crate::common::paths::{                                                                                          // | || [O.1] USE_PTH0  ||
    is_cargo_config_toml_path, is_cargo_manifest_toml_path, is_cmake_module_path,                                    // | || [O.1] USE_PTH1  ||
    is_shell_script_path, is_systemd_unit_path,                                                                      // | || [O.1] USE_PTH2  ||
};                                                                                                                   // | || [O.1] USE_PTHE  ||
use crate::core::ColumnZoneMetrics;                                                                                  // | || [O.1] USE_CORE  ||
use crate::error::{                                                                                                  // | || [O.1] USE_ERR0  ||
    DIAG_FMT_TYPES_COUNT_DRIFT, DIAG_FMT_TYPES_LEGACY_AWAIT, DIAG_FMT_TYPES_POSTURE_DRIFT,                           // | || [O.1] USE_ERR1  ||
    DIAG_FMT_TYPES_SELF_AUDIT_HALT, Tryte5Trunk,                                                                     // | || [O.1] USE_ERR2  ||
};                                                                                                                   // | || [O.1] USE_ERRE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Revision, Profile Count & Template Quota Pins | Z=0 PINS ]---------------------------------------------+ || [O.2] PINS      ||
// || | DOC: WHAT - Locks `FMT_TYPES_REV == 5`, `ACTIVE_FMT_PROFILE_COUNT == 24` & `ACTIVE_FMT_TEMPLATE_FILES == 108`.  | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Fixes exact Wing 7A profile and template cardinality statically across profiles, hub & tests.       | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - Compile-time `pub const` pins verified statically in Block 4 `A.1`.                                 | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Revision & 24-Profile / 108-Template Constants ([MIN/REQ]) ]--------------------------------------- | || [O.2.1] CONSTS  ||
// || | - - [ Group O.2.1.a: Rev 5, 24 Profiles, 108 Unique Templates & Bit 0x0001 ] - - - - - - - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
/**
 * Interface revision pin for Wing 7A `omnicheck::fmt::types` (`5`).
 *
 * # Value & Invariants
 * Fixed at `5u32` (Rev 5); verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.2] DOC_REV   ||
pub const FMT_TYPES_REV: u32 = 5;                                                                                  // ==| || [O.2] PIN_REV   ||
/**
 * Leaf bitmask slot for `fmt::types` inside Wing 7A `FMT_FULL_MASK` (`0x0001`).
 *
 * # Value & Invariants
 * Fixed at `0x0001u32`; bit 0 of the 6-leaf `0x003F` Wing 7A mask.
 */                                                                                                                  // | || [O.2] DOC_BIT   ||
pub const FMT_TYPES_BIT: u32 = 0x0001;                                                                             // ==| || [O.2] PIN_BIT   ||
/**
 * Total count of active Option A formatter template profiles (`28`).
 *
 * # Value & Invariants
 * Covers all `27` prior profiles plus `Systemd` (`28`).
 */                                                                                                                  // | || [O.2] DOC_CNT   ||
pub const ACTIVE_FMT_PROFILE_COUNT: usize = 28;                                                                    // ==| || [O.2] PIN_CNT   ||
/**
 * Total count of unique canonical Option A template files embedded across `28` profiles (`128`).
 *
 * # Value & Invariants
 * Expands prior `123` unique templates by `+5` Systemd unit files (`128`).
 */                                                                                                                  // | || [O.2] DOC_TPL   ||
pub const ACTIVE_FMT_TEMPLATE_FILES: usize = 128;                                                                  // ==| || [O.2] PIN_TPL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Core Formatter Enums (`TemplateFamily`, `FmtMode`, `FmtTier`) | Z=0 ENUMS ]----------------------------+ || [O.3] ENUMS     ||
// || | DOC: WHAT - Defines `TemplateFamily` (27), `TemplateSource`, `TemplatePosture`, `FmtMode`, and `FmtTier`.       | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Gives every Wing 7A leaf and `src/cli/` one canonical set of formatter domain enums.                | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Plain Rust enums with full multi-line docstrings cleanly inside `O.3.1`.                            | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Template Family, Source, Posture, Mode & Tier Enums ([MIN/REQ]) ]---------------------------------- | || [O.3.1] ENUMS   ||
// || | - - [ Group O.3.1.a: 27-Variant `TemplateFamily` & Provenance/Mode/Tier Enums ] - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Template language family selecting target comment markers, bare-line exemptions, and goals.
 *
 * # Variants
 * Covers all `27` Option A template profiles across Rust (4), C/C++ (2), TOML (3), CMake (2),
 * Go (3), Frame (1), Slate (2), Tablet (1), Makefile (2), Shell (2), Omni (1), Tape (1),
 * Assembly NASM/GAS (2), and Linker Scripts (1).
 */                                                                                                                  // | || [O.3] DOC_TF    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]                                                                // | || [O.3] TF_DRV    ||
pub enum TemplateFamily {                                                                                            // | || [O.3] TF_DEF    ||
    /** Rust Option A (`//` frame, `[cfg(test)]` & `C.1 [EXEC]`). */                                                 // | || [O.3] TF_01     ||
    #[default]                                                                                                       // | || [O.3] TF_01D    ||
    Rust,                                                                                                            // | || [O.3] TF_01V    ||
    /** Rust downward-DAG module hub Option A (`mod.rs` / `lib.rs` / `*_mod_hub.rs`). */                             // | || [O.3] TF_02     ||
    RustModHub,                                                                                                      // | || [O.3] TF_02V    ||
    /** Rust external 4-section test suite Option A (`*_test.rs` / `*_unit.rs` / `tests/`). */                       // | || [O.3] TF_03     ||
    RustTest,                                                                                                        // | || [O.3] TF_03V    ||
    /** Rust thin CLI binary entrypoint Option A (`main.rs` / `src/bin/<name>.rs`). */                               // | || [O.3] TF_04     ||
    RustBin,                                                                                                         // | || [O.3] TF_04V    ||
    /** C/C++ Option A (`//` frame, `__ASSEMBLER__` / `extern "C"` & `C.1 [EXEC]`). */                               // | || [O.3] TF_05     ||
    C,                                                                                                               // | || [O.3] TF_05V    ||
    /** C/C++ split-guard sub-orchestrator Option A (`*_sub_orchestrator.{h,hpp}`). */                               // | || [O.3] TF_06     ||
    CSubOrchestrator,                                                                                                // | || [O.3] TF_06V    ||
    /** General TOML Option A (`#` hull, passive data, no `C.1 [EXEC]`). */                                          // | || [O.3] TF_07     ||
    Toml,                                                                                                            // | || [O.3] TF_07V    ||
    /** Cargo crate manifest TOML (`Cargo.toml`; forbids custom `[opening.*]` & `[build]`). */                       // | || [O.3] TF_08     ||
    TomlCargo,                                                                                                       // | || [O.3] TF_08V    ||
    /** Cargo workspace config TOML (`.cargo/config.toml`; `[build]`/`[net]`/`[alias]`). */                          // | || [O.3] TF_09     ||
    TomlCargoConfig,                                                                                                 // | || [O.3] TF_09V    ||
    /** CMake orchestrator Option A (`CMakeLists.txt` & orchestrator templates). */                                  // | || [O.3] TF_10     ||
    Cmake,                                                                                                           // | || [O.3] TF_10V    ||
    /** CMake reusable module Option A (`*.cmake` modules with `include_guard(GLOBAL)`). */                          // | || [O.3] TF_11     ||
    CmakeModule,                                                                                                     // | || [O.3] TF_11V    ||
    /** Go Option A (`//` frame, stdlib-only, zero CGO, `Preflight*` & `C.1 [EXEC]`). */                             // | || [O.3] TF_12     ||
    Go,                                                                                                              // | || [O.3] TF_12V    ||
    /** Go zero-dep module manifest Option A (`go.mod` / `*_gomod.go`). */                                           // | || [O.3] TF_13     ||
    GoMod,                                                                                                           // | || [O.3] TF_13V    ||
    /** Go CLI conductor binary Option A (`cmd/<app>/main.go` / `*_cmd.go`). */                                      // | || [O.3] TF_14     ||
    GoCmd,                                                                                                           // | || [O.3] TF_14V    ||
    /** OmniCode `.frame` architectural skeleton Option A (raw timber hull, `track.frame`). */                       // | || [O.3] TF_15     ||
    Frame,                                                                                                           // | || [O.3] TF_15V    ||
    /** OmniCode `.slate` mounted switchboard Option A (`#` hull, `cargo/config.slate`). */                          // | || [O.3] TF_16     ||
    Slate,                                                                                                           // | || [O.3] TF_16V    ||
    /** OmniCode CMake `.slate` build switchboard Option A (`#` hull, `cmake.slate`). */                             // | || [O.3] TF_17     ||
    SlateCmake,                                                                                                      // | || [O.3] TF_17V    ||
    /** OmniCode `.tablet` monolithic engraved stone vault Option A (`||` walls, zero blanks). */                    // | || [O.3] TF_18     ||
    Tablet,                                                                                                          // | || [O.3] TF_18V    ||
    /** GNU Makefile Class A Hub Option A (`#` hull, `.RECIPEPREFIX := >`, `.ONESHELL:`). */                         // | || [O.3] TF_19     ||
    Makefile,                                                                                                        // | || [O.3] TF_19V    ||
    /** GNU Makefile Class B Forwarder Option A (`#` hull, single `$(MAKE) -C` delegation). */                       // | || [O.3] TF_20     ||
    MakefileForwarder,                                                                                               // | || [O.3] TF_20V    ||
    /** POSIX/Bash operational script Option A (`*.sh`, bare Line-1 `#!`, `C.1 [EXEC]`). */                          // | || [O.3] TF_21     ||
    Shell,                                                                                                           // | || [O.3] TF_21V    ||
    /** POSIX/Bash thin zero-repo-bin runner (`*_runner.sh`/`run.sh`/`runners/<name>.sh`). */                        // | || [O.3] TF_22     ||
    ShellRunner,                                                                                                     // | || [O.3] TF_22V    ||
    /** Native OmniCode `.omni` symbolic assembly Option A (`#` hull, passive W^X IR). */                            // | || [O.3] TF_23     ||
    Omni,                                                                                                            // | || [O.3] TF_23V    ||
    /** Native OmniCode `.tape` 5-stage keyword ribbon Option A (`#` hull, passive IR). */                           // | || [O.3] TF_24     ||
    Tape,                                                                                                            // | || [O.3] TF_24V    ||
    /** NASM/Intel assembly Option A (`;` hull/rail, `.asm`/`.nasm`/`.inc`, `C.1 [EXEC]`). */                        // | || [O.3] TF_25     ||
    Asm,                                                                                                             // | || [O.3] TF_25V    ||
    /** GNU GAS assembly Option A (C-block hull/rail, `.s`/`.S`, `C.1 [EXEC]`). */                                   // | || [O.3] TF_26     ||
    AsmGas,                                                                                                          // | || [O.3] TF_26V    ||
    /** GNU ld / LLVM lld linker script Option A (C-block hull/rail, `.ld`/`.lds`, passive). */                      // | || [O.3] TF_27     ||
    Ld,                                                                                                              // | || [O.3] TF_27V    ||
    /** Systemd unit/timer Option A (`#` hull, bare col-1 INI `<= 100`, passive). */                                 // | || [O.3] TF_28     ||
    Systemd,                                                                                                         // | || [O.3] TF_28V    ||
}                                                                                                                  // ==| || [O.3] TF_END    ||
/**
 * Origin from which a target template profile was loaded.
 *
 * # Variants
 * - `Disk(PathBuf)`: Loaded live from `validator/templates/` (or `--templates <dir>`).
 * - `Embedded`: Loaded offline from compile-time `include_str!` blocks.
 */                                                                                                                  // | || [O.3] DOC_TS    ||
#[derive(Debug, Clone, PartialEq, Eq, Default)]                                                                      // | || [O.3] TS_DRV    ||
pub enum TemplateSource {                                                                                            // | || [O.3] TS_DEF    ||
    /** Loaded live from `validator/templates/` (or `--templates <dir>`) on disk. */                                 // | || [O.3] TS_D0     ||
    Disk(PathBuf),                                                                                                   // | || [O.3] TS_D1     ||
    /** Loaded from compile-time `include_str!` embedded template fallback. */                                       // | || [O.3] TS_E0     ||
    #[default]                                                                                                       // | || [O.3] TS_E1     ||
    Embedded,                                                                                                        // | || [O.3] TS_E2     ||
}                                                                                                                  // ==| || [O.3] TS_END    ||
/**
 * Assessment posture distinguishing templated files from untemplated legacy/raw code.
 *
 * # Variants
 * Maps every evaluated buffer onto one of six deterministic postures from `OnTemplate` down to
 * `UntemplatedRaw`.
 */                                                                                                                  // | || [O.3] DOC_TP    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]                                                                // | || [O.3] TP_DRV    ||
pub enum TemplatePosture {                                                                                           // | || [O.3] TP_DEF    ||
    /** Matches template Option A geometry, `5/5` blocks & zero Tier 1..3 errors. */                                 // | || [O.3] TP_1      ||
    OnTemplate,                                                                                                      // | || [O.3] TP_1V     ||
    /** Matches clean Option A template geometry on a `1..4`-block fragment. */                                      // | || [O.3] TP_2      ||
    OnTemplateFragment,                                                                                              // | || [O.3] TP_2V     ||
    /** Follows Option A template with Tier 1 fixable drift inside tolerance. */                                     // | || [O.3] TP_3      ||
    NearTemplate,                                                                                                    // | || [O.3] TP_3V     ||
    /** Follows Option A hull but carries Tier 2 or Tier 3 blocking faults. */                                       // | || [O.3] TP_4      ||
    DriftedTemplate,                                                                                                 // | || [O.3] TP_4V     ||
    /** Untemplated `[80, 100]` 5-block or `140`-col legacy file (never mutated). */                                 // | || [O.3] TP_5      ||
    UntemplatedClassic,                                                                                              // | || [O.3] TP_5V     ||
    /** Untemplated file lacking both Option A hulls and 5-block framing. */                                         // | || [O.3] TP_6      ||
    #[default]                                                                                                       // | || [O.3] TP_6D     ||
    UntemplatedRaw,                                                                                                  // | || [O.3] TP_6V     ||
}                                                                                                                  // ==| || [O.3] TP_END    ||
/**
 * Execution mode for `omnicheck fmt` and `omnitool fmt`.
 *
 * # Variants
 * - `Check`: Non-mutating verification; fails if any Tier 1/2/3 issue exists.
 * - `Diff`: Non-mutating diff preview printing before/after lines and notices.
 * - `Write`: Safe atomic Tier-1 repair; aborts untouched if any Tier-3 lock exists.
 */                                                                                                                  // | || [O.3] DOC_FM    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]                                                                // | || [O.3] FM_DRV    ||
pub enum FmtMode {                                                                                                   // | || [O.3] FM_DEF    ||
    /** Non-mutating verification mode; exits `1` if any Tier 1/2/3 issue exists. */                                 // | || [O.3] FM_1      ||
    #[default]                                                                                                       // | || [O.3] FM_1D     ||
    Check,                                                                                                           // | || [O.3] FM_1V     ||
    /** Non-mutating diff preview mode; prints line-by-line diffs and notices. */                                    // | || [O.3] FM_2      ||
    Diff,                                                                                                            // | || [O.3] FM_2V     ||
    /** Safe atomic repair mode; writes Tier 1 fixes unless Tier 3 lock refuses. */                                  // | || [O.3] FM_3      ||
    Write,                                                                                                           // | || [O.3] FM_3V     ||
}                                                                                                                  // ==| || [O.3] FM_END    ||
/**
 * Three-tier formatting classification aligned with OmniCode safety locks.
 *
 * # Variants
 * Separates safe Tier-1 auto-fixes from report-only Tier-2 defects and immutable Tier-3 locks.
 */                                                                                                                  // | || [O.3] DOC_FT    ||
#[derive(Debug, Clone, Copy, PartialEq, Eq)]                                                                         // | || [O.3] FT_DRV    ||
pub enum FmtTier {                                                                                                   // | || [O.3] FT_DEF    ||
    /** Safe horizontal padding or `CRLF -> LF` repair inside `target +/- tol`. */                                   // | || [O.3] FT_1      ||
    Tier1AutoFix,                                                                                                    // | || [O.3] FT_1V     ||
    /** Report-only structural defect requiring manual edit (never auto-rewritten). */                               // | || [O.3] FT_2      ||
    Tier2ReportOnly,                                                                                                 // | || [O.3] FT_2V     ||
    /** Hard immutable lock (Scripture, seal, principle, or non-ASCII bytes). */                                     // | || [O.3] FT_3      ||
    Tier3Locked,                                                                                                     // | || [O.3] FT_3V     ||
}                                                                                                                  // ==| || [O.3] FT_END    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: Formatter Telemetry Structs & 12B/16B Leaf PODs | Z=0 TYPES ]------------------------------------------+ || [O.4] TYPES     ||
// || | DOC: WHAT - Defines `FmtDiagnostic`, `FmtLineDiff`, `FmtTemplateProfile`, `TemplateAlignment` & leaf PODs.      | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves every public struct field expected by `src/cli/` while anchoring 12B/16B leaf proof PODs. | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain Rust structs plus `#[repr(C)]` PODs verified statically in Block 4 `A.1`.                     | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: Public Result/Profile Structs & Leaf POD Telemetry ([MIN/REQ]) ]----------------------------------- | || [O.4.1] STRUCTS ||
// || | - - [ Group O.4.1.a: `FmtDiagnostic`, `FmtLineDiff`, `FmtTemplateProfile`, `TemplateAlignment`, `Result` ] - -  | || [GRP] O.4.1.a   ||
/**
 * Non-auto-fixed diagnostic notice emitted during Option A formatting.
 *
 * # Fields
 * Captures 1-based line number, [`FmtTier`], and concise human-readable diagnostic summary.
 */                                                                                                                  // | || [O.4] DOC_FD    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] FD_DRV    ||
pub struct FmtDiagnostic {                                                                                           // | || [O.4] FD_DEF    ||
    /** One-based source line number where the condition occurred. */                                                // | || [O.4] FD_1      ||
    pub line: usize,                                                                                                 // | || [O.4] FD_1V     ||
    /** Safety tier governing why automatic rewriting was skipped or blocked. */                                     // | || [O.4] FD_2      ||
    pub tier: FmtTier,                                                                                               // | || [O.4] FD_2V     ||
    /** Concise human-readable diagnostic summary. */                                                                // | || [O.4] FD_3      ||
    pub message: String,                                                                                             // | || [O.4] FD_3V     ||
}                                                                                                                  // ==| || [O.4] FD_END    ||
/**
 * Line-level before/after delta produced by safe Tier 1 formatting.
 *
 * # Fields
 * Stores 1-based line index alongside exact `before` and `after` trimmed-LF lines.
 */                                                                                                                  // | || [O.4] DOC_FL    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] FL_DRV    ||
pub struct FmtLineDiff {                                                                                             // | || [O.4] FL_DEF    ||
    /** One-based line number modified cleanly by Tier 1 auto-fix. */                                                // | || [O.4] FL_1      ||
    pub line: usize,                                                                                                 // | || [O.4] FL_1V     ||
    /** Exact original line text (stripped of line ending). */                                                       // | || [O.4] FL_2      ||
    pub before: String,                                                                                              // | || [O.4] FL_2V     ||
    /** Repaired Option A line text matching template `target_cols`. */                                              // | || [O.4] FL_3      ||
    pub after: String,                                                                                               // | || [O.4] FL_3V     ||
}                                                                                                                  // ==| || [O.4] FL_END    ||
/**
 * Target Option A geometry and structural goal extracted directly from live templates.
 *
 * # Fields
 * Captures target frame width (`143`), pillar column (`122`), room edge (`120`), gutter width
 * (`17`), right cap width (`21`), and Bedrock landmarks across Blocks 1..5.
 */                                                                                                                  // | || [O.4] DOC_FP    ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] FP_DRV    ||
pub struct FmtTemplateProfile {                                                                                      // | || [O.4] FP_DEF    ||
    /** Language family governed by this profile (`rust`, `shell`, `omni`, `tape`, etc.). */                         // | || [O.4] FP_01     ||
    pub family: TemplateFamily,                                                                                      // | || [O.4] FP_01V    ||
    /** Provenance (`Disk` vs `Embedded`) from which the profile was extracted. */                                   // | || [O.4] FP_02     ||
    pub source: TemplateSource,                                                                                      // | || [O.4] FP_02V    ||
    /** Exact Option A frame width extracted from hull caps (typically `143`). */                                    // | || [O.4] FP_03     ||
    pub target_cols: usize,                                                                                          // | || [O.4] FP_03V    ||
    /** Zero-based start index of central pillar (typically `122`). */                                               // | || [O.4] FP_04     ||
    pub pillar_idx: usize,                                                                                           // | || [O.4] FP_04V    ||
    /** Zero-based right inner wall column (`pillar_idx - 2`, typically `120`). */                                   // | || [O.4] FP_05     ||
    pub room_right_idx: usize,                                                                                       // | || [O.4] FP_05V    ||
    /** Outer gutter label payload byte width (`right_cap_len - 4`, `17`). */                                        // | || [O.4] FP_06     ||
    pub gutter_width: usize,                                                                                         // | || [O.4] FP_06V    ||
    /** Right hull cap segment width (`target_cols - pillar_idx`, `21`). */                                          // | || [O.4] FP_07     ||
    pub right_cap_len: usize,                                                                                        // | || [O.4] FP_07V    ||
    /** Ordered Block 1..5 banner markers extracted from the 5 block templates. */                                   // | || [O.4] FP_08     ||
    pub block_markers: Vec<String>,                                                                                  // | || [O.4] FP_08V    ||
    /** Ordered countable chamber IDs (`M.0..M.9`, `O.0..O.6`, ..., `C.0..C.5`). */                                  // | || [O.4] FP_09     ||
    pub chamber_markers: Vec<String>,                                                                                // | || [O.4] FP_09V    ||
    /** Required structural bedrock chambers (`M.0..M.9`, `O.0..O.6`, `B.0`, `A.0`, `C.0`). */                       // | || [O.4] FP_10     ||
    pub bedrock_chambers: Vec<String>,                                                                               // | || [O.4] FP_10V    ||
    /** Canonical Block 1 metadata `@tag` keys declared in this family's template. */                                // | || [O.4] FP_11     ||
    pub bedrock_tags: Vec<String>,                                                                                   // | || [O.4] FP_11V    ||
    /** Inter-block flow markers extracted from the template (`METADATA --> OPENING`, etc.). */                      // | || [O.4] FP_12     ||
    pub bedrock_flow_markers: Vec<String>,                                                                           // | || [O.4] FP_12V    ||
    /** Governance contract and seal tags present in the templates. */                                               // | || [O.4] FP_13     ||
    pub contract_markers: Vec<String>,                                                                               // | || [O.4] FP_13V    ||
    /** Structural depth relief tokens present in the templates (`Z:+1`, `Z:0`, `Z:-1`). */                          // | || [O.4] FP_14     ||
    pub z_relief_markers: Vec<String>,                                                                               // | || [O.4] FP_14V    ||
    /** True when Block 5 template defines an active `C.1 [EXEC]` execution port. */                                 // | || [O.4] FP_15     ||
    pub expects_exec_port: bool,                                                                                     // | || [O.4] FP_15V    ||
}                                                                                                                  // ==| || [O.4] FP_END    ||
/**
 * Quantitative comparison showing how on- or off-template a scanned file sits.
 *
 * # Fields
 * Combines `60%` geometry alignment with `40%` Bedrock landmark alignment, plus extension counts
 * and asymmetric column-zone hygiene telemetry.
 */                                                                                                                  // | || [O.4] DOC_TA    ||
#[derive(Debug, Clone, PartialEq, Eq, Default)]                                                                      // | || [O.4] TA_DRV    ||
pub struct TemplateAlignment {                                                                                       // | || [O.4] TA_DEF    ||
    /** Target template family selected for the scanned file. */                                                     // | || [O.4] TA_01     ||
    pub family: TemplateFamily,                                                                                      // | || [O.4] TA_01V    ||
    /** Origin of the template profile used for assessment. */                                                       // | || [O.4] TA_02     ||
    pub source: TemplateSource,                                                                                      // | || [O.4] TA_02V    ||
    /** Overall template vs untemplated classification posture. */                                                   // | || [O.4] TA_03     ||
    pub posture: TemplatePosture,                                                                                    // | || [O.4] TA_03V    ||
    /** Target column width from loaded template (`143`). */                                                         // | || [O.4] TA_04     ||
    pub target_cols: usize,                                                                                          // | || [O.4] TA_04V    ||
    /** Target pillar start index from loaded template (`122`). */                                                   // | || [O.4] TA_05     ||
    pub target_pillar_idx: usize,                                                                                    // | || [O.4] TA_05V    ||
    /** Count of Block 1..5 markers matched (`0..=5`). */                                                            // | || [O.4] TA_06     ||
    pub blocks_matched: usize,                                                                                       // | || [O.4] TA_06V    ||
    /** Expected Block markers from template (`5`, or `1..4` on fragments). */                                       // | || [O.4] TA_07     ||
    pub blocks_expected: usize,                                                                                      // | || [O.4] TA_07V    ||
    /** Count of Bedrock structural chambers matched (`M.0..M.9`, `O.0..O.6`, etc.). */                              // | || [O.4] TA_08     ||
    pub chambers_matched: usize,                                                                                     // | || [O.4] TA_08V    ||
    /** Expected Bedrock structural chambers for this template family. */                                            // | || [O.4] TA_09     ||
    pub chambers_expected: usize,                                                                                    // | || [O.4] TA_09V    ||
    /** Count of Bedrock structural chambers matched (explicit alias of `chambers_matched`). */                      // | || [O.4] TA_10     ||
    pub bedrock_chambers_matched: usize,                                                                             // | || [O.4] TA_10V    ||
    /** Expected Bedrock structural chambers (explicit alias of `chambers_expected`). */                             // | || [O.4] TA_11     ||
    pub bedrock_chambers_expected: usize,                                                                            // | || [O.4] TA_11V    ||
    /** Count of canonical Block 1 Bedrock `@tags` matched (`0..=24`). */                                            // | || [O.4] TA_12     ||
    pub bedrock_tags_matched: usize,                                                                                 // | || [O.4] TA_12V    ||
    /** Canonical Block 1 Bedrock `@tags` expected from this template family. */                                     // | || [O.4] TA_13     ||
    pub bedrock_tags_expected: usize,                                                                                // | || [O.4] TA_13V    ||
    /** Count of added/extension Block 1 `@tags` beyond canonical Bedrock tags. */                                   // | || [O.4] TA_14     ||
    pub ext_tags_count: usize,                                                                                       // | || [O.4] TA_14V    ||
    /** Count of added/extension chambers (`M.10+`, `M.X`, domain cogs beyond bedrock). */                           // | || [O.4] TA_15     ||
    pub ext_chambers_count: usize,                                                                                   // | || [O.4] TA_15V    ||
    /** Count of contract/seal directives matched (`@intake_posture`, etc.). */                                      // | || [O.4] TA_16     ||
    pub contracts_matched: usize,                                                                                    // | || [O.4] TA_16V    ||
    /** Expected template contract/seal directives. */                                                               // | || [O.4] TA_17     ||
    pub contracts_expected: usize,                                                                                   // | || [O.4] TA_17V    ||
    /** Count of `Z`-relief depth layers matched (`Z:+1`, `Z:0`, `Z:-1`). */                                         // | || [O.4] TA_18     ||
    pub z_relief_matched: usize,                                                                                     // | || [O.4] TA_18V    ||
    /** Expected `Z`-relief depth layers (`3`). */                                                                   // | || [O.4] TA_19     ||
    pub z_relief_expected: usize,                                                                                    // | || [O.4] TA_19V    ||
    /** True when `C.1 [EXEC]` marker appears in the file. */                                                        // | || [O.4] TA_20     ||
    pub has_exec_port: bool,                                                                                         // | || [O.4] TA_20V    ||
    /** Input lines already satisfying clean `target_cols` framing before repair. */                                 // | || [O.4] TA_21     ||
    pub aligned_lines: usize,                                                                                        // | || [O.4] TA_21V    ||
    /** Total non-blank framed lines evaluated in the file. */                                                       // | || [O.4] TA_22     ||
    pub framed_lines: usize,                                                                                         // | || [O.4] TA_22V    ||
    /** Percentage of `framed_lines` matching Option A template geometry (`0..=100`). */                             // | || [O.4] TA_23     ||
    pub geometry_pct: u8,                                                                                            // | || [O.4] TA_23V    ||
    /** Percentage of Bedrock landmarks (blocks/chambers/tags/contracts/Z) matched. */                               // | || [O.4] TA_24     ||
    pub structure_pct: u8,                                                                                           // | || [O.4] TA_24V    ||
    /** Weighted template conformance score (`60% geometry + 40% structure`). */                                     // | || [O.4] TA_25     ||
    pub alignment_pct: u8,                                                                                           // | || [O.4] TA_25V    ||
    /** Column-zone distribution and asymmetric `[-100, +100]` hygiene score. */                                     // | || [O.4] TA_26     ||
    pub zone_metrics: ColumnZoneMetrics,                                                                             // | || [O.4] TA_26V    ||
    /** Concise list of missing Bedrock landmarks explaining gaps vs goal. */                                        // | || [O.4] TA_27     ||
    pub missing_landmarks: Vec<String>,                                                                              // | || [O.4] TA_27V    ||
}                                                                                                                  // ==| || [O.4] TA_END    ||
/**
 * Complete deterministic outcome of formatting one text buffer in memory.
 *
 * # Fields
 * Captures formatted text, mutation/legacy flags, repaired counts, diffs, diagnostics, and full
 * [`TemplateAlignment`] conformance report.
 */                                                                                                                  // | || [O.4] DOC_FR    ||
#[derive(Debug, Clone, PartialEq, Eq, Default)]                                                                      // | || [O.4] FR_DRV    ||
pub struct FmtFileResult {                                                                                           // | || [O.4] FR_DEF    ||
    /** Output text buffer (`formatted == original` whenever `changed == false`). */                                 // | || [O.4] FR_01     ||
    pub formatted: String,                                                                                           // | || [O.4] FR_01V    ||
    /** True when Tier 1 line repair or `CRLF -> LF` normalization altered text. */                                  // | || [O.4] FR_02     ||
    pub changed: bool,                                                                                               // | || [O.4] FR_02V    ||
    /** True when skipped cleanly as untemplated `[80, 100]` or `140`-col legacy. */                                 // | || [O.4] FR_03     ||
    pub skipped_legacy: bool,                                                                                        // | || [O.4] FR_03V    ||
    /** Count of Option A lines repaired cleanly to template `target_cols`. */                                       // | || [O.4] FR_04     ||
    pub lines_fixed: usize,                                                                                          // | || [O.4] FR_04V    ||
    /** Count of `\r\n` endings normalized to `\n`. */                                                               // | || [O.4] FR_05     ||
    pub crlf_normalized: usize,                                                                                      // | || [O.4] FR_05V    ||
    /** Ordered Tier 1 per-line diffs suitable for `--diff` output. */                                               // | || [O.4] FR_06     ||
    pub diffs: Vec<FmtLineDiff>,                                                                                     // | || [O.4] FR_06V    ||
    /** Tier 2 report-only and Tier 3 immutable lock diagnostics. */                                                 // | || [O.4] FR_07     ||
    pub diagnostics: Vec<FmtDiagnostic>,                                                                             // | || [O.4] FR_07V    ||
    /** Quantitative conformance assessment against the active loaded template. */                                   // | || [O.4] FR_08     ||
    pub alignment: TemplateAlignment,                                                                                // | || [O.4] FR_08V    ||
}                                                                                                                  // ==| || [O.4] FR_END    ||
// || | - - [ Group O.4.1.b: `FmtTypesStatus`, 12B `FmtTypesFlightCard` & 16B `FmtTypesProofSheet` ] - - - - - - - - -  | || [GRP] O.4.1.b   ||
/**
 * Quad-state T4 status enum for Wing 7A `omnicheck::fmt::types`.
 *
 * # Variants
 * - `Proceed (+1)`: All 24 profiles and routing invariants verified.
 * - `Await (0)`: Non-blocking legacy/standby posture held cleanly.
 * - `Rollback (-1)`: Count or posture drift detected (`E-FMT-0101`/`0102`).
 * - `Halt (-2)`: Broken caliper or failed self-audit (`E-FMT-0104`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FmtTypesStatus {                                                                                            // | || [O.4] ST_DEF    ||
    /** `+1:PROCEED` -- all 24 formatter families & value types verified cleanly. */                                 // | || [O.4] ST_P      ||
    Proceed = 1,                                                                                                     // | || [O.4] ST_PV     ||
    /** `0:AWAIT` -- legacy/standby posture held cleanly without mutation. */                                        // | || [O.4] ST_A      ||
    Await = 0,                                                                                                       // | || [O.4] ST_AV     ||
    /** `-1:ROLLBACK` -- profile count or posture drift detected. */                                                 // | || [O.4] ST_R      ||
    Rollback = -1,                                                                                                   // | || [O.4] ST_RV     ||
    /** `NULL:HALT` -- static caliper or self-audit invariant halted. */                                             // | || [O.4] ST_H      ||
    Halt = -2,                                                                                                       // | || [O.4] ST_HV     ||
}                                                                                                                  // ==| || [O.4] ST_END    ||
/**
 * Fixed 12-byte C-ABI stack flight card summarizing `fmt::types` readiness.
 *
 * # Layout & Invariants
 * `#[repr(C)]` POD (`12` bytes, alignment `4`); zero padding bytes; verified in Block 4 `A.1`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FmtTypesFlightCard {                                                                                      // | || [O.4] FC_DEF    ||
    /** Observed profile count (`24` when complete). */                                                              // | || [O.4] FC_1      ||
    pub observed_profiles: u32,                                                                                      // | || [POD] FC_OBS    ||
    /** Expected profile count (`ACTIVE_FMT_PROFILE_COUNT == 24`). */                                                // | || [O.4] FC_2      ||
    pub expected_profiles: u32,                                                                                      // | || [POD] FC_EXP    ||
    /** Macro CPI- self-audit posture (`+1` or `-2`). */                                                             // | || [O.4] FC_3      ||
    pub macro_cpi: i8,                                                                                               // | || [POD] FC_MAC    ||
    /** Micro -SI T4 verdict (`+1`, `0`, `-1`, `-2`). */                                                             // | || [O.4] FC_4      ||
    pub micro_si: i8,                                                                                                // | || [POD] FC_MIC    ||
    /** Explicit leaf bit slot (`0x01`). */                                                                          // | || [O.4] FC_5      ||
    pub leaf_bit: u8,                                                                                                // | || [POD] FC_BIT    ||
    /** Explicit zero tail locking 12-byte C-ABI layout (`0`). */                                                    // | || [O.4] FC_6      ||
    pub reserved: u8,                                                                                                // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte C-ABI stack Proof Sheet certifying `fmt::types` (`0x0001`).
 *
 * # Layout & Invariants
 * `#[repr(C)]` POD (`16` bytes, alignment `4`); `earned_baton == 0x0001` strictly when valid.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FmtTypesProofSheet {                                                                                      // | || [O.4] PS_DEF    ||
    /** Earned leaf baton (`FMT_TYPES_BIT == 0x0001`), or `0` on failure. */                                         // | || [O.4] PS_1      ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 hold). */                                          // | || [O.4] PS_2      ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else `DIAG_FMT_TYPES_*` subcode (`101..=104`). */                                           // | || [O.4] PS_3      ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_4      ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_5      ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live routing verdict (`+1`, `0`, `-1`, `-2`). */                                                   // | || [O.4] PS_6      ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, `-2`). */                                             // | || [O.4] PS_7      ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_8      ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_9      ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_10     ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero tail locking 16-byte C-ABI layout (`0`). */                                                    // | || [O.4] PS_11     ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Names all 24 OmniCode file blueprints and formatting modes in one clear dictionary.    : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Centralizes `TemplateFamily`, `FmtTemplateProfile`, `TemplateAlignment` & diffs. : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-dep Wing-7A type bedrock (`0x0001`, `12B/16B` PODs) ensuring zero  : || [O.5] ENGINE    ||
// ||   :   circular imports across `zones`, `profiles`, `repair`, `assess`, `engine`, and `mod.rs`.                    : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.module | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true    : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=5                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Wing 7A Formatter Types & Routing        | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Family Routing | [B.2] Display/Shape | [B.3] Status | [B.4] WHY & Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.leaf : 24-profile path routing, shape parity & alignment summary rendering (`0x0001`).      | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Family Route : `is_complete_profile_count`, `TemplateFamily::{as_str, for_path}`.            | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Formatting   : `TemplateSource`, `TemplatePosture`, `FmtTier`, `same_target_shape`, summary. | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   Status Gate  : `fmt_types_eval_status` pure const T4 selector over `24` profiles.            | || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY  : Strict zero-`#[test]` Body boundary + `@body_contract`.                       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] 24-Profile Count Predicate & Path Family Classification | Z=0 ROUTING ]-----------------------+ || [B.1] ROUTING   ||
// || | DOC: WHAT - Implements `is_complete_profile_count`, `TemplateFamily::as_str` & `TemplateFamily::for_path`.      | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Routes all 24 Option A template profiles (incl. `Shell`, `ShellRunner`, `Omni`, `Tape`) cleanly.    | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Deterministic basename/extension/component classifier using `crate::common::paths` helpers.         | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: `is_complete_profile_count` & `TemplateFamily` Methods ([MIN/REQ]) ]------------------------------- | || [B.1.1] FAMILY  ||
// || | - - [ Group B.1.1.a: 24-Profile Cardinality & Path Router ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when `count` matches the canonical `24` Option A formatter profiles.
 *
 * # Arguments
 * - `count`: Observed profile count to verify against `ACTIVE_FMT_PROFILE_COUNT`.
 *
 * # Returns
 * `true` strictly when `count == 24`.
 */                                                                                                                  // | || [B.1] DOC_CNT   ||
#[must_use]                                                                                                          // | || [B.1] MU_CNT    ||
pub const fn is_complete_profile_count(count: usize) -> bool {                                                       // | || [B.1] FN_CNT    ||
    count == ACTIVE_FMT_PROFILE_COUNT                                                                              // ==| || [B.1] CNT_RET   ||
}                                                                                                                    // | || [B.1] FN_CNTE   ||
impl TemplateFamily {                                                                                                // | || [B.1] IMPL_TF   ||
    /**
     * Returns compact ASCII identifier for traces and telemetry.
     *
     * # Returns
     * Static snake_case family token (`"rust"`, `"shell"`, `"shell_runner"`, `"omni"`, `"tape"`).
     */                                                                                                              // | || [B.1] DOC_STR   ||
    #[must_use]                                                                                                      // | || [B.1] MU_STR    ||
    pub fn as_str(&self) -> &'static str {                                                                           // | || [B.1] FN_STR    ||
        match self {                                                                                                 // | || [B.1] STR_M     ||
            Self::Rust => "rust",                                                                                    // | || [B.1] STR_01    ||
            Self::RustModHub => "rust_mod_hub",                                                                      // | || [B.1] STR_02    ||
            Self::RustTest => "rust_test",                                                                           // | || [B.1] STR_03    ||
            Self::RustBin => "rust_bin",                                                                             // | || [B.1] STR_04    ||
            Self::C => "c",                                                                                          // | || [B.1] STR_05    ||
            Self::CSubOrchestrator => "c_sub_orchestrator",                                                          // | || [B.1] STR_06    ||
            Self::Toml => "toml",                                                                                    // | || [B.1] STR_07    ||
            Self::TomlCargo => "toml_cargo",                                                                         // | || [B.1] STR_08    ||
            Self::TomlCargoConfig => "toml_cargo_config",                                                            // | || [B.1] STR_09    ||
            Self::Cmake => "cmake",                                                                                  // | || [B.1] STR_10    ||
            Self::CmakeModule => "cmake_module",                                                                     // | || [B.1] STR_11    ||
            Self::Go => "go",                                                                                        // | || [B.1] STR_12    ||
            Self::GoMod => "go_mod",                                                                                 // | || [B.1] STR_13    ||
            Self::GoCmd => "go_cmd",                                                                                 // | || [B.1] STR_14    ||
            Self::Frame => "frame",                                                                                  // | || [B.1] STR_15    ||
            Self::Slate => "slate",                                                                                  // | || [B.1] STR_16    ||
            Self::SlateCmake => "slate_cmake",                                                                       // | || [B.1] STR_17    ||
            Self::Tablet => "tablet",                                                                                // | || [B.1] STR_18    ||
            Self::Makefile => "makefile",                                                                            // | || [B.1] STR_19    ||
            Self::MakefileForwarder => "makefile_forwarder",                                                         // | || [B.1] STR_20    ||
            Self::Shell => "shell",                                                                                  // | || [B.1] STR_21    ||
            Self::ShellRunner => "shell_runner",                                                                     // | || [B.1] STR_22    ||
            Self::Omni => "omni",                                                                                    // | || [B.1] STR_23    ||
            Self::Tape => "tape",                                                                                    // | || [B.1] STR_24    ||
            Self::Asm => "asm",                                                                                      // | || [B.1] STR_25    ||
            Self::AsmGas => "asm_gas",                                                                               // | || [B.1] STR_26    ||
            Self::Ld => "ld",                                                                                        // | || [B.1] STR_27    ||
            Self::Systemd => "systemd",                                                                              // | || [B.1] STR_28    ||
        }                                                                                                            // | || [B.1] STR_ME    ||
    }                                                                                                                // | || [B.1] FN_STRE   ||
    /**
     * Returns optional trailing comment closer required on closed Option A frames.
     *
     * # Returns
     * C-block closing suffix (`" *"` + `'/'`) for `AsmGas` and `Ld`, or `""` for all others.
     */                                                                                                              // | || [B.1] DOC_SFX   ||
    #[must_use]                                                                                                      // | || [B.1] MU_SFX    ||
    pub const fn comment_suffix(self) -> &'static str {                                                              // | || [B.1] FN_SFX    ||
        match self {                                                                                                 // | || [B.1] SFX_M     ||
            Self::AsmGas | Self::Ld => " */",                                                                        // | || [B.1] SFX_CB    ||
            _ => "",                                                                                                 // | || [B.1] SFX_OT    ||
        }                                                                                                          // ==| || [B.1] SFX_ME    ||
    }                                                                                                                // | || [B.1] FN_SFXE   ||
    /**
     * Selects the canonical [`TemplateFamily`] from target file extension, basename, or directory.
     *
     * # Arguments
     * - `path`: File path whose basename, parent directory, and extension select a profile.
     *
     * # Returns
     * Matching [`TemplateFamily`] across all `24` Option A profiles (defaulting to `Rust`).
     */                                                                                                              // | || [B.1] DOC_FP    ||
    #[must_use]                                                                                                      // | || [B.1] MU_FP     ||
    pub fn for_path(path: &Path) -> Self {                                                                           // | || [B.1] FN_FP     ||
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");                                          // | || [B.1] FP_NM     ||
        if name.eq_ignore_ascii_case("CMakeLists.txt") {                                                             // | || [B.1] FP_CM0    ||
            return Self::Cmake;                                                                                      // | || [B.1] FP_CM1    ||
        }                                                                                                            // | || [B.1] FP_CME    ||
        if name == "Makefile" || name == "GNUmakefile"                                                               // | || [B.1] FP_MK0    ||
            || name.starts_with("Makefile.") || name.ends_with(".mk")                                                // | || [B.1] FP_MK1    ||
        {                                                                                                            // | || [B.1] FP_MK2    ||
            return if name.to_ascii_lowercase().contains("forwarder") {                                              // | || [B.1] FP_MK3    ||
                Self::MakefileForwarder                                                                              // | || [B.1] FP_MK4    ||
            } else {                                                                                                 // | || [B.1] FP_MK5    ||
                Self::Makefile                                                                                       // | || [B.1] FP_MK6    ||
            };                                                                                                       // | || [B.1] FP_MK7    ||
        }                                                                                                            // | || [B.1] FP_MKE    ||
        if name.eq_ignore_ascii_case("go.mod") {                                                                     // | || [B.1] FP_GM0    ||
            return Self::GoMod;                                                                                      // | || [B.1] FP_GM1    ||
        }                                                                                                            // | || [B.1] FP_GME    ||
        if is_cargo_config_toml_path(path) {                                                                         // | || [B.1] FP_CC0    ||
            return Self::TomlCargoConfig;                                                                            // | || [B.1] FP_CC1    ||
        }                                                                                                            // | || [B.1] FP_CCE    ||
        if is_cargo_manifest_toml_path(path) {                                                                       // | || [B.1] FP_CMN0   ||
            return Self::TomlCargo;                                                                                  // | || [B.1] FP_CMN1   ||
        }                                                                                                            // | || [B.1] FP_CMNE   ||
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");                                           // | || [B.1] FP_EXT    ||
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");                                          // | || [B.1] FP_STM    ||
        let has_dir = |needle: &str| {                                                                               // | || [B.1] FP_HD0    ||
            path.components().any(|c| {                                                                              // | || [B.1] FP_HD1    ||
                c.as_os_str().to_str().is_some_and(|s| s.eq_ignore_ascii_case(needle))                               // | || [B.1] FP_HD2    ||
            })                                                                                                       // | || [B.1] FP_HD3    ||
        };                                                                                                           // | || [B.1] FP_HDE    ||
        if is_systemd_unit_path(path) {                                                                              // | || [B.1] FP_SD0    ||
            return Self::Systemd;                                                                                    // | || [B.1] FP_SD1    ||
        }                                                                                                            // | || [B.1] FP_SDE    ||
        if is_shell_script_path(path) {                                                                              // | || [B.1] FP_SH0    ||
            return if stem.ends_with("_runner") || name.eq_ignore_ascii_case("run.sh")                               // | || [B.1] FP_SH1    ||
                || name.eq_ignore_ascii_case("hook.sh") || has_dir("runners")                                        // | || [B.1] FP_SH2    ||
            {                                                                                                        // | || [B.1] FP_SH3    ||
                Self::ShellRunner                                                                                    // | || [B.1] FP_SH4    ||
            } else {                                                                                                 // | || [B.1] FP_SH5    ||
                Self::Shell                                                                                          // | || [B.1] FP_SH6    ||
            };                                                                                                       // | || [B.1] FP_SH7    ||
        }                                                                                                            // | || [B.1] FP_SHE    ||
        if ext.eq_ignore_ascii_case("rs") {                                                                          // | || [B.1] FP_RS0    ||
            let parent_is_bin = path.parent()                                                                        // | || [B.1] FP_PB0    ||
                .and_then(|p| p.file_name())                                                                         // | || [B.1] FP_PB1    ||
                .and_then(|s| s.to_str())                                                                            // | || [B.1] FP_PB2    ||
                .is_some_and(|s| s.eq_ignore_ascii_case("bin"));                                                     // | || [B.1] FP_PB3    ||
            if name.eq_ignore_ascii_case("mod.rs") || name.eq_ignore_ascii_case("lib.rs")                            // | || [B.1] FP_RS1    ||
                || stem.ends_with("_mod_hub")                                                                        // | || [B.1] FP_RS2    ||
            {                                                                                                        // | || [B.1] FP_RS3    ||
                Self::RustModHub                                                                                     // | || [B.1] FP_RS4    ||
            } else if stem.ends_with("_test") || stem.ends_with("_unit") || has_dir("tests") {                       // | || [B.1] FP_RS5    ||
                Self::RustTest                                                                                       // | || [B.1] FP_RS6    ||
            } else if name.eq_ignore_ascii_case("main.rs")                                                           // | || [B.1] FP_RS7    ||
                || name.eq_ignore_ascii_case("build.rs")                                                             // | || [B.1] FP_RS7B   ||
                || stem.ends_with("_bin") || parent_is_bin                                                           // | || [B.1] FP_RS8    ||
            {                                                                                                        // | || [B.1] FP_RS9    ||
                Self::RustBin                                                                                        // | || [B.1] FP_RSA    ||
            } else {                                                                                                 // | || [B.1] FP_RSB    ||
                Self::Rust                                                                                           // | || [B.1] FP_RSC    ||
            }                                                                                                        // | || [B.1] FP_RSD    ||
        } else if ext.eq_ignore_ascii_case("go") {                                                                   // | || [B.1] FP_GO0    ||
            if stem.ends_with("_gomod") {                                                                            // | || [B.1] FP_GO1    ||
                Self::GoMod                                                                                          // | || [B.1] FP_GO2    ||
            } else if stem.ends_with("_cmd") || name.eq_ignore_ascii_case("main.go")                                 // | || [B.1] FP_GO3    ||
                || has_dir("cmd")                                                                                    // | || [B.1] FP_GO4    ||
            {                                                                                                        // | || [B.1] FP_GO5    ||
                Self::GoCmd                                                                                          // | || [B.1] FP_GO6    ||
            } else {                                                                                                 // | || [B.1] FP_GO7    ||
                Self::Go                                                                                             // | || [B.1] FP_GO8    ||
            }                                                                                                        // | || [B.1] FP_GOE    ||
        } else if ext.eq_ignore_ascii_case("frame") {                                                                // | || [B.1] FP_FR0    ||
            Self::Frame                                                                                              // | || [B.1] FP_FR1    ||
        } else if ext.eq_ignore_ascii_case("slate") {                                                                // | || [B.1] FP_SL0    ||
            if name.eq_ignore_ascii_case("cmake.slate") || name.ends_with("_cmake.slate") {                          // | || [B.1] FP_SL1    ||
                Self::SlateCmake                                                                                     // | || [B.1] FP_SL2    ||
            } else {                                                                                                 // | || [B.1] FP_SL3    ||
                Self::Slate                                                                                          // | || [B.1] FP_SL4    ||
            }                                                                                                        // | || [B.1] FP_SLE    ||
        } else if ext.eq_ignore_ascii_case("h") || ext.eq_ignore_ascii_case("hpp")                                   // | || [B.1] FP_C0     ||
            || ext.eq_ignore_ascii_case("hh") || ext.eq_ignore_ascii_case("c")                                       // | || [B.1] FP_C1     ||
            || ext.eq_ignore_ascii_case("cc") || ext.eq_ignore_ascii_case("cpp")                                     // | || [B.1] FP_C2     ||
        {                                                                                                            // | || [B.1] FP_C4     ||
            let is_hdr = ext.eq_ignore_ascii_case("h") || ext.eq_ignore_ascii_case("hpp")                            // | || [B.1] FP_C5     ||
                || ext.eq_ignore_ascii_case("hh");                                                                   // | || [B.1] FP_C6     ||
            if is_hdr && name.to_ascii_lowercase().contains("_sub_orchestrator.") {                                  // | || [B.1] FP_C7     ||
                Self::CSubOrchestrator                                                                               // | || [B.1] FP_C8     ||
            } else {                                                                                                 // | || [B.1] FP_C9     ||
                Self::C                                                                                              // | || [B.1] FP_CA     ||
            }                                                                                                        // | || [B.1] FP_CE     ||
        } else if ext.eq_ignore_ascii_case("asm") || ext.eq_ignore_ascii_case("nasm")                                // | || [B.1] FP_AS0    ||
            || ext.eq_ignore_ascii_case("inc")                                                                       // | || [B.1] FP_AS1    ||
        {                                                                                                            // | || [B.1] FP_AS2    ||
            Self::Asm                                                                                                // | || [B.1] FP_AS3    ||
        } else if ext.eq_ignore_ascii_case("s") {                                                                    // | || [B.1] FP_GS0    ||
            Self::AsmGas                                                                                             // | || [B.1] FP_GS1    ||
        } else if ext.eq_ignore_ascii_case("ld") || ext.eq_ignore_ascii_case("lds") {                                // | || [B.1] FP_LD0    ||
            Self::Ld                                                                                                 // | || [B.1] FP_LD1    ||
        } else if ext.eq_ignore_ascii_case("cmake") {                                                                // | || [B.1] FP_K0     ||
            if is_cmake_module_path(path) { Self::CmakeModule } else { Self::Cmake }                                 // | || [B.1] FP_K1     ||
        } else if ext.eq_ignore_ascii_case("tablet") {                                                               // | || [B.1] FP_TB0    ||
            Self::Tablet                                                                                             // | || [B.1] FP_TB1    ||
        } else if ext.eq_ignore_ascii_case("omni") {                                                                 // | || [B.1] FP_OM0    ||
            Self::Omni                                                                                               // | || [B.1] FP_OM1    ||
        } else if ext.eq_ignore_ascii_case("tape") {                                                                 // | || [B.1] FP_TP0    ||
            Self::Tape                                                                                               // | || [B.1] FP_TP1    ||
        } else if ext.eq_ignore_ascii_case("toml") {                                                                 // | || [B.1] FP_TM0    ||
            Self::Toml                                                                                               // | || [B.1] FP_TM1    ||
        } else {                                                                                                     // | || [B.1] FP_DF0    ||
            Self::Rust                                                                                               // | || [B.1] FP_DF1    ||
        }                                                                                                            // | || [B.1] FP_END    ||
    }                                                                                                                // | || [B.1] FN_FPE    ||
}                                                                                                                    // | || [B.1] IMPL_END  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Display, Provenance, Shape Parity & Summary Methods | Z=0 DISPLAY ]-------------------------+ || [B.2] DISPLAY   ||
// || | DOC: WHAT - Implements `TemplateSource::describe`, `TemplatePosture::as_str`, `Display` & `summary_line`.       | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Keeps human-readable trace lines and disk-vs-embedded parity checks uniform across all leaves.      | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - Clean impl blocks over the Block 2 types inside `B.2.1`.                                            | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: Provenance, Posture, Tier Display, Shape Parity & Summary ([MIN/REQ]) ]---------------------------- | || [B.2.1] IMPLS   ||
// || | - - [ Group B.2.1.a: Source, Posture, Tier & Profile/Alignment Telemetry Methods ] - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl TemplateSource {                                                                                                // | || [B.2] IMPL_TS   ||
    /**
     * Returns concise provenance description for `[TRACE]` diagnostics.
     *
     * # Returns
     * `"disk(<dir>)"` when loaded from disk, or `"embedded"` when hydrated offline.
     */                                                                                                              // | || [B.2] DOC_DSC   ||
    #[must_use]                                                                                                      // | || [B.2] MU_DSC    ||
    pub fn describe(&self) -> String {                                                                               // | || [B.2] FN_DSC    ||
        match self {                                                                                                 // | || [B.2] DSC_M     ||
            Self::Disk(dir) => format!("disk({})", dir.display()),                                                   // | || [B.2] DSC_D     ||
            Self::Embedded => "embedded".to_string(),                                                                // | || [B.2] DSC_E     ||
        }                                                                                                            // | || [B.2] DSC_ME    ||
    }                                                                                                                // | || [B.2] FN_DSCE   ||
}                                                                                                                    // | || [B.2] IMPL_TSE  ||
impl TemplatePosture {                                                                                               // | || [B.2] IMPL_TP   ||
    /**
     * Returns compact classification token emitted in traces and summaries.
     *
     * # Returns
     * Static PascalCase posture string (`"OnTemplate"`, `"NearTemplate"`, etc.).
     */                                                                                                              // | || [B.2] DOC_PAS   ||
    #[must_use]                                                                                                      // | || [B.2] MU_PAS    ||
    pub fn as_str(&self) -> &'static str {                                                                           // | || [B.2] FN_PAS    ||
        match self {                                                                                                 // | || [B.2] PAS_M     ||
            Self::OnTemplate => "OnTemplate",                                                                        // | || [B.2] PAS_1     ||
            Self::OnTemplateFragment => "OnTemplateFragment",                                                        // | || [B.2] PAS_2     ||
            Self::NearTemplate => "NearTemplate",                                                                    // | || [B.2] PAS_3     ||
            Self::DriftedTemplate => "DriftedTemplate",                                                              // | || [B.2] PAS_4     ||
            Self::UntemplatedClassic => "UntemplatedClassic",                                                        // | || [B.2] PAS_5     ||
            Self::UntemplatedRaw => "UntemplatedRaw",                                                                // | || [B.2] PAS_6     ||
        }                                                                                                            // | || [B.2] PAS_ME    ||
    }                                                                                                                // | || [B.2] FN_PASE   ||
}                                                                                                                    // | || [B.2] IMPL_TPE  ||
impl fmt::Display for FmtTier {                                                                                      // | || [B.2] IMPL_FT   ||
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {                                                       // | || [B.2] FN_FTD    ||
        match self {                                                                                                 // | || [B.2] FTD_M     ||
            Self::Tier1AutoFix => f.write_str("Tier1:AutoFix"),                                                      // | || [B.2] FTD_1     ||
            Self::Tier2ReportOnly => f.write_str("Tier2:ReportOnly"),                                                // | || [B.2] FTD_2     ||
            Self::Tier3Locked => f.write_str("Tier3:Locked"),                                                        // | || [B.2] FTD_3     ||
        }                                                                                                            // | || [B.2] FTD_ME    ||
    }                                                                                                                // | || [B.2] FN_FTDE   ||
}                                                                                                                    // | || [B.2] IMPL_FTE  ||
impl FmtTemplateProfile {                                                                                            // | || [B.2] IMPL_FP   ||
    /**
     * Compares extracted geometry and structural landmarks ignoring [`TemplateSource`].
     *
     * # Arguments
     * - `other`: Second [`FmtTemplateProfile`] (typically embedded vs disk) to compare.
     *
     * # Returns
     * `true` when every geometric bound and landmark vector matches identically.
     */                                                                                                              // | || [B.2] DOC_SHP   ||
    #[must_use]                                                                                                      // | || [B.2] MU_SHP    ||
    pub fn same_target_shape(&self, other: &Self) -> bool {                                                          // | || [B.2] FN_SHP    ||
        self.family == other.family                                                                                  // | || [B.2] SHP_01    ||
            && self.target_cols == other.target_cols                                                                 // | || [B.2] SHP_02    ||
            && self.pillar_idx == other.pillar_idx                                                                   // | || [B.2] SHP_03    ||
            && self.room_right_idx == other.room_right_idx                                                           // | || [B.2] SHP_04    ||
            && self.gutter_width == other.gutter_width                                                               // | || [B.2] SHP_05    ||
            && self.right_cap_len == other.right_cap_len                                                             // | || [B.2] SHP_06    ||
            && self.block_markers == other.block_markers                                                             // | || [B.2] SHP_07    ||
            && self.chamber_markers == other.chamber_markers                                                         // | || [B.2] SHP_08    ||
            && self.bedrock_chambers == other.bedrock_chambers                                                       // | || [B.2] SHP_09    ||
            && self.bedrock_tags == other.bedrock_tags                                                               // | || [B.2] SHP_10    ||
            && self.bedrock_flow_markers == other.bedrock_flow_markers                                               // | || [B.2] SHP_11    ||
            && self.contract_markers == other.contract_markers                                                       // | || [B.2] SHP_12    ||
            && self.z_relief_markers == other.z_relief_markers                                                       // | || [B.2] SHP_13    ||
            && self.expects_exec_port == other.expects_exec_port                                                   // ==| || [B.2] SHP_RET   ||
    }                                                                                                                // | || [B.2] FN_SHPE   ||
}                                                                                                                    // | || [B.2] IMPL_FPE  ||
impl TemplateAlignment {                                                                                             // | || [B.2] IMPL_TA   ||
    /**
     * Formats a compact telemetry string suitable for `[TRACE]` diagnostics.
     *
     * # Returns
     * Single-line summary covering family, posture, geometry/structure pct, landmarks & zones.
     */                                                                                                              // | || [B.2] DOC_SUM   ||
    #[must_use]                                                                                                      // | || [B.2] MU_SUM    ||
    pub fn summary_line(&self) -> String {                                                                           // | || [B.2] FN_SUM    ||
        let missing = if self.missing_landmarks.is_empty() {                                                         // | || [B.2] SUM_M0    ||
            "none".to_string()                                                                                       // | || [B.2] SUM_M1    ||
        } else {                                                                                                     // | || [B.2] SUM_M2    ||
            self.missing_landmarks.join(",")                                                                         // | || [B.2] SUM_M3    ||
        };                                                                                                           // | || [B.2] SUM_ME    ||
        format!(                                                                                                     // | || [B.2] SUM_F0    ||
            concat!(                                                                                                 // | || [B.2] SUM_F1    ||
                "template={}({}) posture={} align={}% geom={}%({}/{}) ",                                             // | || [B.2] SUM_F2    ||
                "struct={}% blocks={}/{} chambers={}/{} tags={}/{} ",                                                // | || [B.2] SUM_F3    ||
                "contracts={}/{} ext=[tags:+{},chambers:+{}] zone={} missing=[{}]"                                   // | || [B.2] SUM_F4    ||
            ),                                                                                                       // | || [B.2] SUM_F5    ||
            self.family.as_str(), self.source.describe(), self.posture.as_str(),                                     // | || [B.2] SUM_F6    ||
            self.alignment_pct, self.geometry_pct, self.aligned_lines, self.framed_lines,                            // | || [B.2] SUM_F7    ||
            self.structure_pct, self.blocks_matched, self.blocks_expected,                                           // | || [B.2] SUM_F8    ||
            self.bedrock_chambers_matched, self.bedrock_chambers_expected,                                           // | || [B.2] SUM_F9    ||
            self.bedrock_tags_matched, self.bedrock_tags_expected,                                                   // | || [B.2] SUM_FA    ||
            self.contracts_matched, self.contracts_expected,                                                         // | || [B.2] SUM_FB    ||
            self.ext_tags_count, self.ext_chambers_count,                                                            // | || [B.2] SUM_FC    ||
            self.zone_metrics.format_gauge(), missing,                                                               // | || [B.2] SUM_FD    ||
        )                                                                                                          // ==| || [B.2] SUM_RET   ||
    }                                                                                                                // | || [B.2] FN_SUME   ||
}                                                                                                                    // | || [B.2] IMPL_TAE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Pure Quad-State Leaf Status Selector | Z=0 STATUS ]-------------------------------------------+ || [B.3] STATUS    ||
// || | DOC: WHAT - Evaluates `(observed_profiles, expected_profiles)` into [`FmtTypesStatus`].                         | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Separates Halt (zero expected), Proceed (24/24), Rollback (0) & Await (partial) cleanly.            | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` executing strictly on stack inside `B.3.1`.                                         | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `fmt_types_eval_status` Quad-State Selector ([MIN/REQ]) ]------------------------------------------ | || [B.3.1] EVAL_FN ||
// || | - - [ Group B.3.1.a: Pure Const Profile Cardinality Evaluator ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] B.3.1.a   ||
/**
 * Classifies `(observed_profiles, expected_profiles)` into a [`FmtTypesStatus`].
 *
 * # Arguments
 * - `observed_profiles`: Observed active Option A profile count (`24` when full).
 * - `expected_profiles`: Required profile count (normally `ACTIVE_FMT_PROFILE_COUNT as u32`).
 *
 * # Returns
 * `Halt` if `expected == 0`, `Proceed` if equal, `Rollback` if `0`, else `Await`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn fmt_types_eval_status(                                                                                  // | || [B.3] FN_EV0    ||
    observed_profiles: u32,                                                                                          // | || [B.3] FN_EV1    ||
    expected_profiles: u32,                                                                                          // | || [B.3] FN_EV2    ||
) -> FmtTypesStatus {                                                                                                // | || [B.3] FN_EV     ||
    if expected_profiles == 0 {                                                                                      // | || [B.3] EV_H0     ||
        return FmtTypesStatus::Halt;                                                                                 // | || [B.3] EV_H1     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    if observed_profiles == expected_profiles {                                                                      // | || [B.3] EV_P0     ||
        FmtTypesStatus::Proceed                                                                                    // ==| || [B.3] EV_P1     ||
    } else if observed_profiles == 0 {                                                                               // | || [B.3] EV_R0     ||
        FmtTypesStatus::Rollback                                                                                     // | || [B.3] EV_R1     ||
    } else {                                                                                                         // | || [B.3] EV_A0     ||
        FmtTypesStatus::Await                                                                                        // | || [B.3] EV_A1     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Maps any file path cleanly to its exact OmniCode language blueprint (`24` families).   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Routes `*.sh`, `*_runner.sh`, `*.omni`, and `*.tape` into dedicated families.    : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O Wing-7A `rust_body.leaf` (`0x0001`) cleanly separated from     : || [B.4] ENGINE    ||
// ||   :   Block 4 verification (`#[test]` strictly excluded from Block 3).                                            : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.module | archetype=operational | subsystems=3 | zero_deps=true                 : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Formatter Types Calipers & 1x Proof | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.leaf | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]-------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B/16B PODs, Rev 5, `24` profiles, `108` templates & subcodes. | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [MIN/REQ] Self-Audit Probe : `fmt_types_self_audit()` proving 24-family routing & parity.    | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad & DAR Map  : Quad-state Signal Triad (`E/I-FMT-0101..0104` -> Tryte5).       | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` 4-section ontological tests (`Sec 1..Sec 4`).    | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `fmt_types_proof_sheet()` certifying `0x0001` in 1x pass.       | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI, 24-Profile & DAR Subcode Calipers | Z=0 STATIC ]----------------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B/16B PODs, Rev 5, bit `0x0001`, `24` profiles, `108` templates & `DIAG_FMT_TYPES_0101..04`. | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents `fmt::types` from compiling if profile cardinality or C-ABI POD layout drifts.             | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Individual `const _: () = assert!(...)` calipers paired with `pub const fn fmt_types_static_proof`. | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static POD, Cardinality & DAR Subcode Calipers ([MIN/REQ]) ]--------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: `size_of`/`align_of`, `24`/`108`, `0x0001` & `DIAG_FMT_TYPES_0101..0104` ] - - - - - - -   | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<FmtTypesStatus>() == 1);                                                  // | || [A.1] SZ_ST     ||
const _: () = assert!(core::mem::size_of::<FmtTypesFlightCard>() == 12);                                             // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<FmtTypesFlightCard>() == 4);                                             // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<FmtTypesProofSheet>() == 16);                                             // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<FmtTypesProofSheet>() == 4);                                             // | || [A.1] AL_PS     ||
const _: () = assert!(FMT_TYPES_REV == 5 && FMT_TYPES_BIT == 0x0001);                                                // | || [A.1] PIN_REV   ||
const _: () = assert!(ACTIVE_FMT_PROFILE_COUNT == 28 && ACTIVE_FMT_TEMPLATE_FILES == 128);                           // | || [A.1] PIN_CNT   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D0    ||
    DIAG_FMT_TYPES_COUNT_DRIFT.subcode == 101                                                                        // | || [A.1] PIN_D1A   ||
        && DIAG_FMT_TYPES_POSTURE_DRIFT.subcode == 102                                                               // | || [A.1] PIN_D1B   ||
        && DIAG_FMT_TYPES_LEGACY_AWAIT.subcode == 103                                                                // | || [A.1] PIN_D2A   ||
        && DIAG_FMT_TYPES_SELF_AUDIT_HALT.subcode == 104                                                             // | || [A.1] PIN_D2B   ||
);                                                                                                                   // | || [A.1] PIN_DE    ||
/**
 * Compile-time `const` proof certifying `fmt::types` ABI, `24`/`108` quotas & bit `0x0001`.
 *
 * # Arguments
 * None (evaluates compile-time POD, profile cardinality, and leaf-bit constants).
 *
 * # Returns
 * `true` when all static calipers hold, else `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0104 | Tryte5 243/0xF3 Halt]`: Failure withholds `FMT_TYPES_BIT` (`0x0001`).
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn fmt_types_static_proof() -> bool {                                                                      // | || [A.1] FN_SP     ||
    core::mem::size_of::<FmtTypesFlightCard>() == 12                                                                 // | || [A.1] SP_FC     ||
        && core::mem::size_of::<FmtTypesProofSheet>() == 16                                                          // | || [A.1] SP_PS     ||
        && FMT_TYPES_REV == 5 && FMT_TYPES_BIT == 0x0001                                                             // | || [A.1] SP_REV    ||
        && ACTIVE_FMT_PROFILE_COUNT == 28 && ACTIVE_FMT_TEMPLATE_FILES == 128                                        // | || [A.1] SP_CNT    ||
        && is_complete_profile_count(ACTIVE_FMT_PROFILE_COUNT)                                                     // ==| || [A.1] SP_OK     ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] Pure 24-Family Routing & Telemetry Self-Audit | Z=0 VALIDATE ]------------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Verifies 24-family routing (`Shell`, `ShellRunner`, `Omni`, `Tape`, `Cargo`, `Tablet`) & labels.    | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees every new and legacy file extension routes deterministically with zero disk I/O.         | || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Non-destructive in-memory probes returning `Result<(), &'static str>` inside `A.2.1`.               | || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: `fmt_types_self_audit` Pure Routing Probe ([MIN/REQ]) ]-------------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `fmt_types_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] A.2.1.a   ||
/**
 * Executes zero-I/O self-audit across all `24` `TemplateFamily` path routes and posture labels.
 *
 * # Arguments
 * None (inspects static calipers, 24-family routing samples, and posture tokens).
 *
 * # Returns
 * `Ok(())` when all routing, count, and posture invariants hold cleanly.
 *
 * # Errors
 * Returns `Err("E-FMT-0104")` on caliper drift, `Err("E-FMT-0101")` on family count/routing
 * drift, or `Err("E-FMT-0102")` on posture token drift.
 *
 * # Panics & Invariants
 * Pure zero-I/O check; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0101]`, `[E-FMT-0102]`, `[E-FMT-0104]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn fmt_types_self_audit() -> Result<(), &'static str> {                                                          // | || [A.2] FN_SA     ||
    if !fmt_types_static_proof() { return Err("E-FMT-0104"); }                                                       // | || [A.2] SA_SP     ||
    let cases = [                                                                                                    // | || [A.2] SA_C0     ||
        ("a.rs", TemplateFamily::Rust), ("src/mod.rs", TemplateFamily::RustModHub),                                  // | || [A.2] SA_C1     ||
        ("tests/unit/a.rs", TemplateFamily::RustTest), ("src/main.rs", TemplateFamily::RustBin),                     // | || [A.2] SA_C2     ||
        ("a.h", TemplateFamily::C), ("x_sub_orchestrator.h", TemplateFamily::CSubOrchestrator),                      // | || [A.2] SA_C3     ||
        ("a.toml", TemplateFamily::Toml), ("Cargo.toml", TemplateFamily::TomlCargo),                                 // | || [A.2] SA_C4     ||
        (".cargo/config.toml", TemplateFamily::TomlCargoConfig),                                                     // | || [A.2] SA_C5     ||
        ("CMakeLists.txt", TemplateFamily::Cmake), ("a.cmake", TemplateFamily::CmakeModule),                         // | || [A.2] SA_C6     ||
        ("a.go", TemplateFamily::Go), ("go.mod", TemplateFamily::GoMod),                                             // | || [A.2] SA_C7     ||
        ("cmd/app/main.go", TemplateFamily::GoCmd), ("track.frame", TemplateFamily::Frame),                          // | || [A.2] SA_C8     ||
        ("a.slate", TemplateFamily::Slate), ("cmake.slate", TemplateFamily::SlateCmake),                             // | || [A.2] SA_C9     ||
        ("a.tablet", TemplateFamily::Tablet), ("Makefile", TemplateFamily::Makefile),                                // | || [A.2] SA_CA     ||
        ("Makefile.forwarder", TemplateFamily::MakefileForwarder),                                                   // | || [A.2] SA_CB     ||
        ("setup.sh", TemplateFamily::Shell), ("runners/run.sh", TemplateFamily::ShellRunner),                        // | || [A.2] SA_CC     ||
        ("a.omni", TemplateFamily::Omni), ("a.tape", TemplateFamily::Tape),                                          // | || [A.2] SA_CD     ||
        ("boot.asm", TemplateFamily::Asm), ("entry.S", TemplateFamily::AsmGas),                                      // | || [A.2] SA_CD1    ||
        ("kernel.ld", TemplateFamily::Ld), ("cpisi.service", TemplateFamily::Systemd),                               // | || [A.2] SA_CD2    ||
    ];                                                                                                               // | || [A.2] SA_CE     ||
    if !is_complete_profile_count(cases.len()) { return Err("E-FMT-0101"); }                                         // | || [A.2] SA_LN     ||
    for (p, want) in cases {                                                                                         // | || [A.2] SA_LP     ||
        if TemplateFamily::for_path(Path::new(p)) != want || want.as_str().is_empty() {                              // | || [A.2] SA_CK     ||
            return Err("E-FMT-0101");                                                                                // | || [A.2] SA_ER     ||
        }                                                                                                            // | || [A.2] SA_CKE    ||
    }                                                                                                                // | || [A.2] SA_LPE    ||
    if TemplatePosture::OnTemplate.as_str() != "OnTemplate"                                                          // | || [A.2] SA_P0     ||
        || TemplatePosture::UntemplatedRaw.as_str() != "UntemplatedRaw"                                              // | || [A.2] SA_P1     ||
    {                                                                                                                // | || [A.2] SA_P2     ||
        return Err("E-FMT-0102");                                                                                    // | || [A.2] SA_P3     ||
    }                                                                                                                // | || [A.2] SA_PE     ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Signal Triad & DAR Fault Routing Table | Z=0 ASSERT ]-----------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Maps `FmtTypesStatus` onto `DIAG_FMT_TYPES_0101..0104` and Quad-State Signal Triad semantics.       | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Localizes profile count or posture faults in O(1) before template hydration starts.                 | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Signal Triad line, DAR_MAP coordinates & `const fn fmt_types_dar_subcode` inside `A.3.1`.           | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Signal Triad Gate & DAR Subcode Mapper ([STD]) ]--------------------------------------------------- | || [A.3.1] DAR_TBL ||
// || | - - [ Group A.3.1.a: `fmt_types_dar_subcode` & Signal Triad Semantics ] - - - - - - - - - - - - - - - - - - -   | || [GRP] A.3.1.a   ||
// || | Signal Triad: +1:CLEAR | Catch(0:CATCH) | Throw(-1:THROW) | Tripwire(NULL:TRIPWIRE)                             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP: A.1=O.2_quotas@R20 | A.2=types_self_audit@R10 | A.3=dar_subcode@R15 | A.4=types_tests@R5               | || [A.3] DAR_MAP   ||
/**
 * Maps a [`FmtTypesStatus`] verdict onto its canonical DAR escalation subcode.
 *
 * # Arguments
 * - `st`: Observed [`FmtTypesStatus`] from [`fmt_types_eval_status`].
 *
 * # Returns
 * `0` (`Proceed`), `103` (`Await`), `101` (`Rollback`), or `104` (`Halt`).
 *
 * # Panics & Invariants
 * Pure total `const fn` over all 4 enum variants; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto `DIAG_FMT_TYPES_0101`, `0103`, and `0104`.
 */                                                                                                                  // | || [A.3] DOC_DC    ||
#[must_use]                                                                                                          // | || [A.3] MU_DC     ||
pub const fn fmt_types_dar_subcode(st: FmtTypesStatus) -> u16 {                                                      // | || [A.3] FN_DC     ||
    match st {                                                                                                       // | || [A.3] DC_M0     ||
        FmtTypesStatus::Proceed => 0,                                                                                // | || [A.3] DC_P      ||
        FmtTypesStatus::Await => DIAG_FMT_TYPES_LEGACY_AWAIT.subcode,                                                // | || [A.3] DC_A      ||
        FmtTypesStatus::Rollback => DIAG_FMT_TYPES_COUNT_DRIFT.subcode,                                              // | || [A.3] DC_R      ||
        FmtTypesStatus::Halt => DIAG_FMT_TYPES_SELF_AUDIT_HALT.subcode,                                              // | || [A.3] DC_H      ||
    }                                                                                                              // ==| || [A.3] DC_ME     ||
}                                                                                                                    // | || [A.3] FN_DCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline Four-Section Ontological Unit Tests | Z=0 TESTS ]--------------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Runs Sec 1 nominal routing, Sec 2 degraded states, Sec 3 summary/display & Sec 4 1x Proof Sheet.    | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies all 24 `TemplateFamily` routes (incl. `Shell`/`ShellRunner`/`Omni`/`Tape`) in isolation.  | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four documented `#[test]` hooks (`Sec 1..Sec 4`) compiled strictly under `#[cfg(test)]`.            | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: `#[cfg(test)] mod tests` Four-Section Suite ([STD]) ]---------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1 Pass, Sec 2 Faults, Sec 3 Display & Sec 4 Leaf Emergence ] - - - - - - - - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TST   ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW     ||
mod tests {                                                                                                          // | || [A.4] MOD_TST   ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (Always Pass): Verifies Shell, ShellRunner, Omni, Tape, and Rust path routing.
     *
     * # Invariants
     * Every Wing 7A family routes cleanly and reports its canonical snake_case `as_str()` token.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T1   ||
    fn test_fmt_types_sec1_always_pass_new_and_core_routing() {                                                      // | || [A.4] FN_T1     ||
        assert_eq!(TemplateFamily::for_path(Path::new("x.omni")), TemplateFamily::Omni);                             // | || [A.4] T1_1      ||
        assert_eq!(TemplateFamily::for_path(Path::new("x.tape")), TemplateFamily::Tape);                             // | || [A.4] T1_2      ||
        assert_eq!(TemplateFamily::for_path(Path::new("build.sh")), TemplateFamily::Shell);                          // | || [A.4] T1_3      ||
        assert_eq!(TemplateFamily::for_path(Path::new("run.sh")), TemplateFamily::ShellRunner);                      // | || [A.4] T1_4      ||
        let runner = TemplateFamily::for_path(Path::new("foo_runner.sh"));                                           // | || [A.4] T1_5A     ||
        assert_eq!(runner, TemplateFamily::ShellRunner);                                                             // | || [A.4] T1_5      ||
        assert_eq!(TemplateFamily::ShellRunner.as_str(), "shell_runner");                                            // | || [A.4] T1_6      ||
        assert_eq!(TemplateFamily::for_path(Path::new("x.asm")), TemplateFamily::Asm);                               // | || [A.4] T1_7      ||
        assert_eq!(TemplateFamily::for_path(Path::new("x.inc")), TemplateFamily::Asm);                               // | || [A.4] T1_8      ||
        assert_eq!(TemplateFamily::for_path(Path::new("x.S")), TemplateFamily::AsmGas);                              // | || [A.4] T1_9      ||
        assert_eq!(TemplateFamily::for_path(Path::new("x.s")), TemplateFamily::AsmGas);                              // | || [A.4] T1_A      ||
        assert_eq!(TemplateFamily::for_path(Path::new("x.ld")), TemplateFamily::Ld);                                 // | || [A.4] T1_B      ||
        assert_eq!(TemplateFamily::AsmGas.comment_suffix(), " */");                                                  // | || [A.4] T1_C      ||
        assert_eq!(TemplateFamily::Ld.comment_suffix(), " */");                                                      // | || [A.4] T1_D      ||
        assert_eq!(TemplateFamily::Asm.comment_suffix(), "");                                                        // | || [A.4] T1_E      ||
    }                                                                                                                // | || [A.4] FN_T1E    ||
    /**
     * Section 2 (Never Fail): Verifies degraded count states map cleanly onto Halt/Rollback/Await.
     *
     * # Invariants
     * Zero expected -> `Halt (104)`; zero observed -> `Rollback (101)`; partial -> `Await (103)`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T2   ||
    fn test_fmt_types_sec2_never_fail_degraded_states() {                                                            // | || [A.4] FN_T2     ||
        assert_eq!(fmt_types_eval_status(27, 0), FmtTypesStatus::Halt);                                              // | || [A.4] T2_1      ||
        assert_eq!(fmt_types_eval_status(0, 27), FmtTypesStatus::Rollback);                                          // | || [A.4] T2_2      ||
        assert_eq!(fmt_types_eval_status(20, 27), FmtTypesStatus::Await);                                            // | || [A.4] T2_3      ||
        assert_eq!(fmt_types_dar_subcode(FmtTypesStatus::Halt), 104);                                                // | || [A.4] T2_4      ||
        assert_eq!(fmt_types_dar_subcode(FmtTypesStatus::Rollback), 101);                                            // | || [A.4] T2_5      ||
        assert!(!is_complete_profile_count(20));                                                                     // | || [A.4] T2_6      ||
    }                                                                                                                // | || [A.4] FN_T2E    ||
    /**
     * Section 3 (Invariants): Verifies `FmtTier` display, `TemplateSource`, and `summary_line`.
     *
     * # Invariants
     * All display strings remain pure ASCII and preserve canonical telemetry tokens.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T3   ||
    fn test_fmt_types_sec3_invariants_display_and_summary() {                                                        // | || [A.4] FN_T3     ||
        assert_eq!(FmtTier::Tier1AutoFix.to_string(), "Tier1:AutoFix");                                              // | || [A.4] T3_1      ||
        assert_eq!(FmtTier::Tier2ReportOnly.to_string(), "Tier2:ReportOnly");                                        // | || [A.4] T3_2      ||
        assert_eq!(FmtTier::Tier3Locked.to_string(), "Tier3:Locked");                                                // | || [A.4] T3_3      ||
        assert_eq!(TemplateSource::Embedded.describe(), "embedded");                                                 // | || [A.4] T3_4      ||
        let al = TemplateAlignment::default();                                                                       // | || [A.4] T3_5      ||
        assert!(al.summary_line().contains("posture=UntemplatedRaw"));                                               // | || [A.4] T3_6      ||
    }                                                                                                                // | || [A.4] FN_T3E    ||
    /**
     * Section 4 (Emergence): Verifies 1x Proof Sheet, Flight Card, and `0x0001` baton commit.
     *
     * # Invariants
     * `fmt_types_self_audit().is_ok()`, `is_fmt_types_ready()`, and commit returns `0x0001`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T4   ||
    fn test_fmt_types_sec4_emergence_proof_and_commit() {                                                            // | || [A.4] FN_T4     ||
        assert!(fmt_types_self_audit().is_ok());                                                                     // | || [A.4] T4_1      ||
        assert!(is_fmt_types_ready());                                                                               // | || [A.4] T4_2      ||
        assert_eq!(fmt_types_status(), "READY");                                                                     // | || [A.4] T4_3      ||
        let ps = fmt_types_proof_sheet();                                                                            // | || [A.4] T4_4      ||
        assert_eq!(ps.earned_baton, FMT_TYPES_BIT);                                                                  // | || [A.4] T4_5      ||
        let card = fmt_types_flight_card();                                                                          // | || [A.4] T4_6      ||
        assert_eq!(commit_fmt_types_baton(&card), Ok(FMT_TYPES_BIT));                                                // | || [A.4] T4_7      ||
    }                                                                                                                // | || [A.4] FN_T4E    ||
}                                                                                                                    // | || [A.4] MOD_TSTE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Leaf Proof Sheet Synthesizer | Z=0 PROOF ]----------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FmtTypesProofSheet` evaluating A.1..A.4 once (`1x`) and releasing `0x0001`.        | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives `fmt::mod` O(1) proof consumption without re-running `fmt_types_self_audit` repeatedly.       | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers, self-audit, status gate & seal flag into `FmtTypesProofSheet` inside `A.5.1`.   | || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `fmt_types_proof_sheet` 1x Synthesizer ([STD]) ]--------------------------------------------------- | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 16B `FmtTypesProofSheet` & `0x0001` Baton Interlock ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `fmt::types` criteria once (`1x`) and synthesizes a 16-byte [`FmtTypesProofSheet`].
 *
 * # Arguments
 * None (evaluates static proof, `fmt_types_self_audit`, count gate, and `FMT_TYPES_SEALED`).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`FmtTypesProofSheet`] earning `FMT_TYPES_BIT` (`0x0001`) on pass.
 *
 * # Panics & Invariants
 * Pure zero-I/O single-pass proof synthesizer; never panics.
 *
 * # Diagnostic & DAR Codes
 * Encodes `0` on clean pass or `DIAG_FMT_TYPES_*` (`101..=104`) on fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn fmt_types_proof_sheet() -> FmtTypesProofSheet {                                                               // | || [A.5] FN_PS     ||
    let s1: i8 = if fmt_types_static_proof() { 1 } else { -2 };                                                      // | || [A.5] PS_S1     ||
    let s2: i8 = if fmt_types_self_audit().is_ok() { 1 } else { -2 };                                                // | || [A.5] PS_S2     ||
    let n = ACTIVE_FMT_PROFILE_COUNT as u32;                                                                         // | || [A.5] PS_N      ||
    let st = fmt_types_eval_status(n, n);                                                                            // | || [A.5] PS_ST     ||
    let s3: i8 = if s1 > 0 && s2 > 0 { st as i8 } else { -2 };                                                       // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 == 1 && FMT_TYPES_SEALED == 1 { s3 } else { -2 };                                             // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 >= 1 { 0 } else { fmt_types_dar_subcode(st).max(104) };                                     // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 1 { FMT_TYPES_BIT } else { 0 };                                       // | || [A.5] PS_ERN    ||
    FmtTypesProofSheet {                                                                                             // | || [A.5] PS_R0     ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_R1     ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_R2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_R3     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Confirms all 24 language blueprints route cleanly before formatting runs.              : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Pairs static POD calipers, routing checks & 4 unit tests inside Block 4.         : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.leaf` certifying `0x0001` via 16B Proof Sheet.     : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.module | domain=toolchain | verify=true | validate=true | zero_unsafe=true   : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.leaf | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]-------+ || [REQ] C.0 INDEX ||
// || | - [C.1] [PLAY]    Readiness & Card : `fmt_types_flight_card`, `is_fmt_types_ready` & `fmt_types_status`.        | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Leaf Projectors  : `project_fmt_types_{rail,diag_tag,tryte5}` + 4 safe-stop T4 exits.         | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Leaf Baton Seal  : `FMT_TYPES_MODULE_ID` & compile-time `FMT_TYPES_SEALED = 1` (`0x0001`).    | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_fmt_types` & `commit_fmt_types_baton` (`0x0001`).              | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness lines, `@closing_contract` & 3rd key.          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live 1x Flight Card & Readiness Probes | Z=0 PLAY ]--------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `FmtTypesFlightCard` via 1x `fmt_types_proof_sheet` & exposes readiness/status.     | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: supplies `fmt::mod::fmt_hub_active_mask()` with O(1) readiness (`0x0001`).        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning 12B POD, boolean readiness, and `"READY"` / `"UNAVAILABLE"`.      | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `fmt_types_flight_card`, `is_fmt_types_ready` & `fmt_types_status` ([MIN/REQ]) ]------------------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Types Flight Card & Readiness Probes ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`FmtTypesFlightCard`] from [`fmt_types_proof_sheet`] in one pass (`1x`).
 *
 * # Arguments
 * None (evaluates `fmt_types_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`FmtTypesFlightCard`] with profile counts, CPI-/SI rails & `0x01`.
 *
 * # Panics & Invariants
 * Single-pass zero-I/O synthesis; never panics.
 *
 * # Diagnostic & DAR Codes
 * Clean pass maps `CLEAR:PROCEED`; degradation maps `E/I-FMT-0101..0104`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn fmt_types_flight_card() -> FmtTypesFlightCard {                                                               // | || [C.1] FN_FC     ||
    let ps = fmt_types_proof_sheet();                                                                                // | || [C.1] FC_PS     ||
    FmtTypesFlightCard {                                                                                             // | || [C.1] FC_0      ||
        observed_profiles: if ps.earned_baton != 0 { ACTIVE_FMT_PROFILE_COUNT as u32 } else { 0 },                   // | || [C.1] FC_1      ||
        expected_profiles: ACTIVE_FMT_PROFILE_COUNT as u32,                                                          // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_bit: FMT_TYPES_BIT as u8,                                                                               // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `fmt::types` earns leaf baton `FMT_TYPES_BIT` (`0x0001`).
 *
 * # Returns
 * `true` when `fmt_types_proof_sheet().earned_baton == FMT_TYPES_BIT`, else `false`.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_fmt_types_ready() -> bool {                                                                                // | || [C.1] FN_RD     ||
    fmt_types_proof_sheet().earned_baton == FMT_TYPES_BIT                                                          // ==| || [C.1] RD_RET    ||
}                                                                                                                    // | || [C.1] FN_RDE    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Wing 7A formatter orchestrator telemetry.
 *
 * # Returns
 * Static status label reflecting [`is_fmt_types_ready`].
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn fmt_types_status() -> &'static str {                                                                          // | || [C.1] FN_STS    ||
    if is_fmt_types_ready() { "READY" } else { "UNAVAILABLE" }                                                     // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop Exits & Double-Rail / Tryte5 Projectors | Z=0 PROJECT ]----------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FmtTypesFlightCard` onto Double-Rail label, DAR tag & Tryte5 byte + 4 safe-stop exits.    | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Surfaces O(1) leaf health without allocating or re-running Block 4 probes.                          | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors cleanly grouped inside `C.2.1`.                                          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_fmt_types_{rail,diag_tag,tryte5}` Projectors ([STD]) ]------------------------------------ | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail, DAR Tag & Tryte5 Projectors ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
/**
 * Projects [`FmtTypesFlightCard`] onto its Double-Rail `Macro:Micro` diagnostic label.
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtTypesFlightCard`].
 *
 * # Returns
 * Static Double-Rail label (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, `"TRIP:HALT"`).
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_fmt_types_rail(card: &FmtTypesFlightCard) -> &'static str {                                     // | || [C.2] FN_RL     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] RL_H      ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] RL_R      ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] RL_A      ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] RL_P      ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`FmtTypesFlightCard`] onto its canonical DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtTypesFlightCard`].
 *
 * # Returns
 * `"OK"`, `"I-FMT-0103"`, `"E-FMT-0101"`, or `"E-FMT-0104"`.
 */                                                                                                                  // | || [C.2] DOC_DT    ||
#[must_use]                                                                                                          // | || [C.2] MU_DT     ||
pub const fn project_fmt_types_diag_tag(card: &FmtTypesFlightCard) -> &'static str {                                 // | || [C.2] FN_DT     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "E-FMT-0104" }                                                   // | || [C.2] DT_H      ||
    else if card.micro_si == -1 { "E-FMT-0101" }                                                                     // | || [C.2] DT_R      ||
    else if card.micro_si == 0 { "I-FMT-0103" }                                                                      // | || [C.2] DT_A      ||
    else { "OK" }                                                                                                  // ==| || [C.2] DT_P      ||
}                                                                                                                    // | || [C.2] FN_DTE    ||
/**
 * Projects [`FmtTypesFlightCard`] onto its Track 0 Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtTypesFlightCard`].
 *
 * # Returns
 * Tryte5 sentinel byte (`246` Proceed, `245` Await, `251` TrapParityCrc, or `243` Halt).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_fmt_types_tryte5(card: &FmtTypesFlightCard) -> u8 {                                             // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt as u8 }                                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::TrapParityCrc as u8 }                                                 // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await as u8 }                                                          // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed as u8 }                                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Authoritative Leaf Identity & Compile-Time Seal Baton | Z=0 RECORD ]--------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FMT_TYPES_MODULE_ID` & `FMT_TYPES_SEALED = 1` certifying `0x0001` at compile time.       | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `fmt::mod` with O(1) compile-time leaf seal verification without runtime re-climbs.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static `&str` identity and `u8 = 1` baton seal inside `C.3.1`.                                      | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `FMT_TYPES_MODULE_ID` & `FMT_TYPES_SEALED` ([MIN/REQ]) ]------------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: Canonical Leaf Identity & Compile-Time Baton ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical module identity string for Wing 7A `omnicheck::fmt::types`. */                                         // | || [C.3] DOC_ID    ||
pub const FMT_TYPES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.fmt.types";                             // ==| || [C.3] MOD_ID    ||
/** Compile-time seal baton (`1`) certifying `fmt::types` (`0x0001`) for `fmt::mod`. */                              // | || [C.3] DOC_SL    ||
pub const FMT_TYPES_SEALED: u8 = 1;                                                                                // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Interlock & `0x0001` Baton Release | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Implements `can_commit_fmt_types` and `commit_fmt_types_baton` gating `FMT_TYPES_BIT` (`0x0001`).   | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Enforces Commit Law: releases `0x0001` strictly on `+1:PROCEED` (`24/24` verified).                 | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` commit predicate & `Result<u32, &'static str>` baton release inside `C.4.1`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_fmt_types` & `commit_fmt_types_baton` ([MIN/REQ]) ]------------------------------------ | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Commit Law Predicate & Leaf Baton Release (`0x0001`) ] - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` when `card` satisfies Commit Law for `fmt::types` (`0x0001`).
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtTypesFlightCard`].
 *
 * # Returns
 * `true` strictly when macro/micro rails pass, observed == expected == 24, and seal == 1.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_fmt_types(card: &FmtTypesFlightCard) -> bool {                                               // | || [C.4] FN_CC     ||
    FMT_TYPES_SEALED == 1 && card.macro_cpi > 0 && card.micro_si >= 1                                                // | || [C.4] CC_1      ||
        && card.observed_profiles == ACTIVE_FMT_PROFILE_COUNT as u32                                                 // | || [C.4] CC_2      ||
        && card.expected_profiles == ACTIVE_FMT_PROFILE_COUNT as u32                                                 // | || [C.4] CC_3      ||
        && card.leaf_bit == FMT_TYPES_BIT as u8 && card.reserved == 0                                              // ==| || [C.4] CC_RET    ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Releases leaf baton `FMT_TYPES_BIT` (`0x0001`) when `card` clears [`can_commit_fmt_types`].
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtTypesFlightCard`].
 *
 * # Returns
 * `Ok(FMT_TYPES_BIT)` on `+1:PROCEED`.
 *
 * # Errors
 * Returns `Err(project_fmt_types_diag_tag(card))` on any degraded or halted rail state.
 */                                                                                                                  // | || [C.4] DOC_CB    ||
pub const fn commit_fmt_types_baton(card: &FmtTypesFlightCard) -> Result<u32, &'static str> {                        // | || [C.4] FN_CB     ||
    if can_commit_fmt_types(card) {                                                                                  // | || [C.4] CB_OK0    ||
        Ok(FMT_TYPES_BIT)                                                                                          // ==| || [C.4] CB_OK     ||
    } else {                                                                                                         // | || [C.4] CB_EL     ||
        Err(project_fmt_types_diag_tag(card))                                                                        // | || [C.4] CB_ERR    ||
    }                                                                                                                // | || [C.4] CB_RET    ||
}                                                                                                                    // | || [C.4] FN_CBE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes the 24-language blueprint dictionary cleanly with verified status labels.       : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes O(1) `is_fmt_types_ready()`, flight card & `0x0001` baton commit.        : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Sealed Wing-7A `rust_closing.leaf` (`0x0001`) handing baton upward.     : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 24 profiles & value types verified; releasing leaf baton `0x0001`.     : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Legacy/standby posture held cleanly (`I-FMT-0103`).                        : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Profile count or posture mismatch caught (`E-FMT-0101`/`0102`).            : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken POD caliper or failed self-audit halts leaf (`E-FMT-0104`).         : || [C.5] WIT_NULL  ||
// ||   : @closing_contract class=rust_closing.module | role=library_module | t4_positions=4 | zero_unsafe=true         : || [C.5] CONTR_1   ||
// ||   : @closing_contract+ proof_bound=true | third_key=true | no_leak=true | audience=tri | schema_tier=standard     : || [C.5] CONTR_2   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_3   ||
// ||   : @scripture_third_key Luke 24:14 (open:WEB) [C107.12[--00-]]                                                   : || [C.5] 3RD_KEY   ||
// ||   :   "They talked with each other about all of these things which had happened."                                 : || [C.5] 3RD_TXT   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
