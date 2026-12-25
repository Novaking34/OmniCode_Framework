// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 3 Option A Formatter Profiles Leaf: 20 Families & 89 Templates )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/fmt/profiles.rs
// @id            omnicode.track7.validator.omnicheck.fmt.profiles
// @layer         Track 7: Automated Toolchain - Rung 3 Formatter Profiles Leaf
// @archetype     operational | zero_dep_fmt_profiles
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Host TemplateFamily, FmtTemplateProfile & Embedded Templates
// @maturity      Rev 5 5-Block Rung-3 Leaf
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(20) Option A template profile definitions
// @seams         parent: fmt/mod.rs | peers: zones.rs, engine.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Dedicated leaf inside `src/fmt/` holding all 20 Option A template families,
//   embedded `include_str!` blocks, disk template discovery, and alignment
//   telemetry structs cleanly apart from the Tier 1/2/3 line-repair engine.
//
//   ### For Everyday Builders & Non-Programmers:
//   Maps each language and file type to its official OmniCode Option A blueprint.
//
//   ### For Systems Programmers & Crate Architects:
//   Separates template loading and path classification from formatting transforms.
// =============================================================================

//! Rung 3 Option A formatter profile catalog leaf for `omnicheck::fmt`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports, Active Profile Count Pin & Embedded Template Blueprints )
// =============================================================================

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use super::zones::{
    extract_block1_at_tag_key, extract_chamber_markers, has_contract_marker_line,
    has_z_relief_line, is_bedrock_chamber, is_hull_cap_candidate, split_active_code_marker,
    split_comment_prefix,
};
use crate::common::lex::is_multiline_doc_window_open;
use crate::common::paths::{is_c_sub_orchestrator_path, is_makefile_forwarder_path};
use crate::core::{ColumnZoneMetrics, MAX_LINE_COLS};
use crate::rules::RuleSet;

/// Total count of active Option A formatter template profiles (`20`).
pub const ACTIVE_FMT_PROFILE_COUNT: usize = 20;

/// Embedded compile-time Rust 5-Block Option A templates (offline fallback).
pub(super) const EMBEDDED_RUST_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/rust/metadata_block.rs"),
    include_str!("../../../templates/rust/opening_block.rs"),
    include_str!("../../../templates/rust/body_block.rs"),
    include_str!("../../../templates/rust/audit_block.rs"),
    include_str!("../../../templates/rust/closing_block.rs"),
];

/// Embedded compile-time Rust module-hub (`mod.rs` / `lib.rs`) 5-Block Option A templates.
pub(super) const EMBEDDED_RUST_MOD_HUB_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/rust/metadata_block.rs"),
    include_str!("../../../templates/rust/opening_block_mod_hub.rs"),
    include_str!("../../../templates/rust/body_block_mod_hub.rs"),
    include_str!("../../../templates/rust/audit_block_mod_hub.rs"),
    include_str!("../../../templates/rust/closing_block_mod_hub.rs"),
];

/// Embedded compile-time Rust unit-test (`*_test.rs` / `*_unit.rs`) 5-Block Option A templates.
pub(super) const EMBEDDED_RUST_TEST_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/rust/metadata_block.rs"),
    include_str!("../../../templates/rust/opening_block_test.rs"),
    include_str!("../../../templates/rust/body_block_test.rs"),
    include_str!("../../../templates/rust/audit_block_test.rs"),
    include_str!("../../../templates/rust/closing_block_test.rs"),
];

/// Embedded compile-time Rust CLI binary (`main.rs` / `bin/*.rs`) 5-Block Option A templates.
pub(super) const EMBEDDED_RUST_BIN_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/rust/metadata_block.rs"),
    include_str!("../../../templates/rust/opening_block_bin.rs"),
    include_str!("../../../templates/rust/body_block_bin.rs"),
    include_str!("../../../templates/rust/audit_block_bin.rs"),
    include_str!("../../../templates/rust/closing_block_bin.rs"),
];

/// Embedded compile-time C/C++ 5-Block Option A templates (offline fallback).
pub(super) const EMBEDDED_C_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/c/metadata_block.h"),
    include_str!("../../../templates/c/opening_block.h"),
    include_str!("../../../templates/c/body_block.h"),
    include_str!("../../../templates/c/audit_block.h"),
    include_str!("../../../templates/c/closing_block.h"),
];

/// Embedded compile-time C/C++ split-guard sub-orchestrator 5-Block Option A templates.
pub(super) const EMBEDDED_C_SUB_ORCH_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/c/metadata_block.h"),
    include_str!("../../../templates/c/opening_block_sub_orchestrator.h"),
    include_str!("../../../templates/c/body_block_sub_orchestrator.h"),
    include_str!("../../../templates/c/audit_block_sub_orchestrator.h"),
    include_str!("../../../templates/c/closing_block_sub_orchestrator.h"),
];

/// Embedded compile-time TOML 5-Block Option A templates (offline fallback).
pub(super) const EMBEDDED_TOML_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/toml/metadata_block.toml"),
    include_str!("../../../templates/toml/opening_block.toml"),
    include_str!("../../../templates/toml/body_block.toml"),
    include_str!("../../../templates/toml/audit_block.toml"),
    include_str!("../../../templates/toml/closing_block.toml"),
];

/// Embedded compile-time Cargo crate manifest (`Cargo.toml`) 5-Block templates.
pub(super) const EMBEDDED_TOML_CARGO_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/toml/metadata_block.toml"),
    include_str!("../../../templates/toml/opening_block_cargo.toml"),
    include_str!("../../../templates/toml/body_block_cargo.toml"),
    include_str!("../../../templates/toml/audit_block_cargo.toml"),
    include_str!("../../../templates/toml/closing_block_cargo.toml"),
];

/// Embedded compile-time Cargo workspace config (`.cargo/config.toml`) 5-Block templates.
pub(super) const EMBEDDED_TOML_CARGO_CONFIG_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/toml/metadata_block.toml"),
    include_str!("../../../templates/toml/opening_block_cargo_config.toml"),
    include_str!("../../../templates/toml/body_block_cargo_config.toml"),
    include_str!("../../../templates/toml/audit_block_cargo_config.toml"),
    include_str!("../../../templates/toml/closing_block_cargo_config.toml"),
];

/// Embedded compile-time CMake 5-Block Option A templates (offline fallback).
pub(super) const EMBEDDED_CMAKE_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/cmake/metadata_block.cmake"),
    include_str!("../../../templates/cmake/opening_block.cmake"),
    include_str!("../../../templates/cmake/body_block.cmake"),
    include_str!("../../../templates/cmake/audit_block.cmake"),
    include_str!("../../../templates/cmake/closing_block.cmake"),
];

/// Embedded compile-time CMake module (`*.cmake`) 5-Block Option A templates.
pub(super) const EMBEDDED_CMAKE_MODULE_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/cmake/metadata_block.cmake"),
    include_str!("../../../templates/cmake/opening_block_module.cmake"),
    include_str!("../../../templates/cmake/body_block_module.cmake"),
    include_str!("../../../templates/cmake/audit_block_module.cmake"),
    include_str!("../../../templates/cmake/closing_block_module.cmake"),
];

/// Embedded compile-time Go 5-Block Option A templates (offline fallback).
pub(super) const EMBEDDED_GO_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/go/metadata_block.go"),
    include_str!("../../../templates/go/opening_block.go"),
    include_str!("../../../templates/go/body_block.go"),
    include_str!("../../../templates/go/audit_block.go"),
    include_str!("../../../templates/go/closing_block.go"),
];

/// Embedded compile-time Go module manifest (`go.mod`) 5-Block Option A templates.
pub(super) const EMBEDDED_GO_MOD_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/go/metadata_block.go"),
    include_str!("../../../templates/go/opening_block_gomod.go"),
    include_str!("../../../templates/go/body_block_gomod.go"),
    include_str!("../../../templates/go/audit_block_gomod.go"),
    include_str!("../../../templates/go/closing_block_gomod.go"),
];

/// Embedded compile-time Go CLI conductor (`cmd/*/main.go`) 5-Block Option A templates.
pub(super) const EMBEDDED_GO_CMD_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/go/metadata_block.go"),
    include_str!("../../../templates/go/opening_block_cmd.go"),
    include_str!("../../../templates/go/body_block_cmd.go"),
    include_str!("../../../templates/go/audit_block_cmd.go"),
    include_str!("../../../templates/go/closing_block_cmd.go"),
];

/// Embedded compile-time `.frame` 5-Block Option A templates (offline fallback).
pub(super) const EMBEDDED_FRAME_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/frame/metadata_block.frame"),
    include_str!("../../../templates/frame/opening_block.frame"),
    include_str!("../../../templates/frame/body_block.frame"),
    include_str!("../../../templates/frame/audit_block.frame"),
    include_str!("../../../templates/frame/closing_block.frame"),
];

/// Embedded compile-time `.slate` 5-Block Option A templates (offline fallback).
pub(super) const EMBEDDED_SLATE_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/slate/metadata_block.slate"),
    include_str!("../../../templates/slate/opening_block.slate"),
    include_str!("../../../templates/slate/body_block.slate"),
    include_str!("../../../templates/slate/audit_block.slate"),
    include_str!("../../../templates/slate/closing_block.slate"),
];

/// Embedded compile-time CMake `.slate` (`cmake.slate`) 5-Block Option A templates.
pub(super) const EMBEDDED_SLATE_CMAKE_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/slate/metadata_block.slate"),
    include_str!("../../../templates/slate/opening_block_cmake.slate"),
    include_str!("../../../templates/slate/body_block_cmake.slate"),
    include_str!("../../../templates/slate/audit_block_cmake.slate"),
    include_str!("../../../templates/slate/closing_block_cmake.slate"),
];

/// Embedded compile-time `.tablet` 5-Block Option A monolithic stone templates.
pub(super) const EMBEDDED_TABLET_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/tablet/metadata_block.tablet"),
    include_str!("../../../templates/tablet/opening_block.tablet"),
    include_str!("../../../templates/tablet/body_block.tablet"),
    include_str!("../../../templates/tablet/audit_block.tablet"),
    include_str!("../../../templates/tablet/closing_block.tablet"),
];

/// Embedded compile-time GNU Makefile Class A Hub 5-Block Option A templates.
pub(super) const EMBEDDED_MAKEFILE_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/makefile/metadata_block.mk"),
    include_str!("../../../templates/makefile/opening_block.mk"),
    include_str!("../../../templates/makefile/body_block.mk"),
    include_str!("../../../templates/makefile/audit_block.mk"),
    include_str!("../../../templates/makefile/closing_block.mk"),
];

/// Embedded compile-time GNU Makefile Class B Forwarder 5-Block Option A templates.
pub(super) const EMBEDDED_MAKEFILE_FORWARDER_BLOCKS: [&str; 5] = [
    include_str!("../../../templates/makefile/metadata_block.mk"),
    include_str!("../../../templates/makefile/opening_block_forwarder.mk"),
    include_str!("../../../templates/makefile/body_block_forwarder.mk"),
    include_str!("../../../templates/makefile/audit_block_forwarder.mk"),
    include_str!("../../../templates/makefile/closing_block_forwarder.mk"),
];

const RUST_TEMPLATE_FILES: [&str; 5] = [
    "rust/metadata_block.rs",
    "rust/opening_block.rs",
    "rust/body_block.rs",
    "rust/audit_block.rs",
    "rust/closing_block.rs",
];

const RUST_MOD_HUB_TEMPLATE_FILES: [&str; 5] = [
    "rust/metadata_block.rs",
    "rust/opening_block_mod_hub.rs",
    "rust/body_block_mod_hub.rs",
    "rust/audit_block_mod_hub.rs",
    "rust/closing_block_mod_hub.rs",
];

const RUST_TEST_TEMPLATE_FILES: [&str; 5] = [
    "rust/metadata_block.rs",
    "rust/opening_block_test.rs",
    "rust/body_block_test.rs",
    "rust/audit_block_test.rs",
    "rust/closing_block_test.rs",
];

const RUST_BIN_TEMPLATE_FILES: [&str; 5] = [
    "rust/metadata_block.rs",
    "rust/opening_block_bin.rs",
    "rust/body_block_bin.rs",
    "rust/audit_block_bin.rs",
    "rust/closing_block_bin.rs",
];

const C_TEMPLATE_FILES: [&str; 5] = [
    "c/metadata_block.h",
    "c/opening_block.h",
    "c/body_block.h",
    "c/audit_block.h",
    "c/closing_block.h",
];

const C_SUB_ORCH_TEMPLATE_FILES: [&str; 5] = [
    "c/metadata_block.h",
    "c/opening_block_sub_orchestrator.h",
    "c/body_block_sub_orchestrator.h",
    "c/audit_block_sub_orchestrator.h",
    "c/closing_block_sub_orchestrator.h",
];

const TOML_TEMPLATE_FILES: [&str; 5] = [
    "toml/metadata_block.toml",
    "toml/opening_block.toml",
    "toml/body_block.toml",
    "toml/audit_block.toml",
    "toml/closing_block.toml",
];

const TOML_CARGO_TEMPLATE_FILES: [&str; 5] = [
    "toml/metadata_block.toml",
    "toml/opening_block_cargo.toml",
    "toml/body_block_cargo.toml",
    "toml/audit_block_cargo.toml",
    "toml/closing_block_cargo.toml",
];

const TOML_CARGO_CONFIG_TEMPLATE_FILES: [&str; 5] = [
    "toml/metadata_block.toml",
    "toml/opening_block_cargo_config.toml",
    "toml/body_block_cargo_config.toml",
    "toml/audit_block_cargo_config.toml",
    "toml/closing_block_cargo_config.toml",
];

const CMAKE_TEMPLATE_FILES: [&str; 5] = [
    "cmake/metadata_block.cmake",
    "cmake/opening_block.cmake",
    "cmake/body_block.cmake",
    "cmake/audit_block.cmake",
    "cmake/closing_block.cmake",
];

const CMAKE_MODULE_TEMPLATE_FILES: [&str; 5] = [
    "cmake/metadata_block.cmake",
    "cmake/opening_block_module.cmake",
    "cmake/body_block_module.cmake",
    "cmake/audit_block_module.cmake",
    "cmake/closing_block_module.cmake",
];

const GO_TEMPLATE_FILES: [&str; 5] = [
    "go/metadata_block.go",
    "go/opening_block.go",
    "go/body_block.go",
    "go/audit_block.go",
    "go/closing_block.go",
];

const GO_MOD_TEMPLATE_FILES: [&str; 5] = [
    "go/metadata_block.go",
    "go/opening_block_gomod.go",
    "go/body_block_gomod.go",
    "go/audit_block_gomod.go",
    "go/closing_block_gomod.go",
];

const GO_CMD_TEMPLATE_FILES: [&str; 5] = [
    "go/metadata_block.go",
    "go/opening_block_cmd.go",
    "go/body_block_cmd.go",
    "go/audit_block_cmd.go",
    "go/closing_block_cmd.go",
];

const FRAME_TEMPLATE_FILES: [&str; 5] = [
    "frame/metadata_block.frame",
    "frame/opening_block.frame",
    "frame/body_block.frame",
    "frame/audit_block.frame",
    "frame/closing_block.frame",
];

const SLATE_TEMPLATE_FILES: [&str; 5] = [
    "slate/metadata_block.slate",
    "slate/opening_block.slate",
    "slate/body_block.slate",
    "slate/audit_block.slate",
    "slate/closing_block.slate",
];

const SLATE_CMAKE_TEMPLATE_FILES: [&str; 5] = [
    "slate/metadata_block.slate",
    "slate/opening_block_cmake.slate",
    "slate/body_block_cmake.slate",
    "slate/audit_block_cmake.slate",
    "slate/closing_block_cmake.slate",
];

const TABLET_TEMPLATE_FILES: [&str; 5] = [
    "tablet/metadata_block.tablet",
    "tablet/opening_block.tablet",
    "tablet/body_block.tablet",
    "tablet/audit_block.tablet",
    "tablet/closing_block.tablet",
];

const MAKEFILE_TEMPLATE_FILES: [&str; 5] = [
    "makefile/metadata_block.mk",
    "makefile/opening_block.mk",
    "makefile/body_block.mk",
    "makefile/audit_block.mk",
    "makefile/closing_block.mk",
];

const MAKEFILE_FORWARDER_TEMPLATE_FILES: [&str; 5] = [
    "makefile/metadata_block.mk",
    "makefile/opening_block_forwarder.mk",
    "makefile/body_block_forwarder.mk",
    "makefile/audit_block_forwarder.mk",
    "makefile/closing_block_forwarder.mk",
];

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( TemplateFamily, FmtTemplateProfile, FmtTemplateSet & Disk Discovery )
// =============================================================================

/// Returns `true` when `count` matches the canonical `20` Option A profiles.
#[must_use]
pub const fn is_complete_profile_count(count: usize) -> bool {
    count == ACTIVE_FMT_PROFILE_COUNT
}

/// Template language family selecting target comment markers and chamber goals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TemplateFamily {
    /// Rust Option A (`//` frame, `[cfg(test)]` & `C.1 [EXEC]`).
    #[default]
    Rust,
    /// Rust downward-DAG module hub Option A (`mod.rs` / `lib.rs` / `*_mod_hub.rs`).
    RustModHub,
    /// Rust external 4-section unit-test suite Option A (`*_test.rs` / `*_unit.rs` / `tests/`).
    RustTest,
    /// Rust thin CLI binary entrypoint Option A (`main.rs` / `src/bin/*.rs` / `*_bin.rs`).
    RustBin,
    /// C/C++/ASM Option A (`//` frame, `__ASSEMBLER__` / `extern "C"` & `C.1`).
    C,
    /// C/C++ split-guard sub-orchestrator Option A (`*_sub_orchestrator.{h,hpp}`).
    CSubOrchestrator,
    /// General TOML/Slate/Frame Option A (`#` or beam hull, passive data, no `C.1 [EXEC]`).
    Toml,
    /// Cargo crate manifest TOML (`Cargo.toml`; forbids custom `[opening.*]` & `[build]`/`[net]`).
    TomlCargo,
    /// Cargo workspace config TOML (`.cargo/config.toml`; `[build]`/`[net]`/`[alias]`/`[term]`).
    TomlCargoConfig,
    /// CMake orchestrator Option A (`CMakeLists.txt` & orchestrator templates).
    Cmake,
    /// CMake reusable module Option A (`*.cmake` modules with `include_guard(GLOBAL)`).
    CmakeModule,
    /// Go Option A (`//` frame, stdlib-only, zero CGO, `Preflight*` & `C.1 [EXEC]`).
    Go,
    /// Go zero-dep module manifest Option A (`go.mod` / `*_gomod.go`).
    GoMod,
    /// Go CLI conductor binary Option A (`cmd/*/main.go` / `*_cmd.go`).
    GoCmd,
    /// OmniCode `.frame` architectural skeleton Option A (raw timber hull, `track.frame`).
    Frame,
    /// OmniCode `.slate` mounted switchboard Option A (`#` hull, `cargo/config.slate`).
    Slate,
    /// OmniCode CMake `.slate` build switchboard Option A (`#` hull, `cmake.slate`).
    SlateCmake,
    /// OmniCode `.tablet` monolithic engraved stone vault Option A (`||` walls, zero blanks).
    Tablet,
    /// GNU Makefile Class A Hub Option A (`#` hull, `.RECIPEPREFIX := >`, `.ONESHELL:`).
    Makefile,
    /// GNU Makefile Class B Forwarder Option A (`#` hull, single `$(MAKE) -C` delegation).
    MakefileForwarder,
}

impl TemplateFamily {
    /// Returns compact ASCII identifier for traces and telemetry.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::RustModHub => "rust_mod_hub",
            Self::RustTest => "rust_test",
            Self::RustBin => "rust_bin",
            Self::C => "c",
            Self::CSubOrchestrator => "c_sub_orchestrator",
            Self::Toml => "toml",
            Self::TomlCargo => "toml_cargo",
            Self::TomlCargoConfig => "toml_cargo_config",
            Self::Cmake => "cmake",
            Self::CmakeModule => "cmake_module",
            Self::Go => "go",
            Self::GoMod => "go_mod",
            Self::GoCmd => "go_cmd",
            Self::Frame => "frame",
            Self::Slate => "slate",
            Self::SlateCmake => "slate_cmake",
            Self::Tablet => "tablet",
            Self::Makefile => "makefile",
            Self::MakefileForwarder => "makefile_forwarder",
        }
    }

    /// Selects canonical template family from target file extension or basename.
    pub fn for_path(path: &Path) -> Self {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name.eq_ignore_ascii_case("CMakeLists.txt") {
            return Self::Cmake;
        }
        if name == "Makefile"
            || name == "GNUmakefile"
            || name.starts_with("Makefile.")
            || name.ends_with(".mk")
        {
            return if name.to_ascii_lowercase().contains("forwarder") {
                Self::MakefileForwarder
            } else {
                Self::Makefile
            };
        }
        if name.eq_ignore_ascii_case("go.mod") {
            return Self::GoMod;
        }
        if crate::common::paths::is_cargo_config_toml_path(path) {
            return Self::TomlCargoConfig;
        }
        if crate::common::paths::is_cargo_manifest_toml_path(path) {
            return Self::TomlCargo;
        }
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
        let has_dir = |needle: &str| {
            path.components().any(|c| {
                c.as_os_str()
                    .to_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case(needle))
            })
        };
        if ext.eq_ignore_ascii_case("rs") {
            if name.eq_ignore_ascii_case("mod.rs")
                || name.eq_ignore_ascii_case("lib.rs")
                || stem.ends_with("_mod_hub")
            {
                Self::RustModHub
            } else if stem.ends_with("_test") || stem.ends_with("_unit") || has_dir("tests") {
                Self::RustTest
            } else if name.eq_ignore_ascii_case("main.rs")
                || stem.ends_with("_bin")
                || has_dir("bin")
            {
                Self::RustBin
            } else {
                Self::Rust
            }
        } else if ext.eq_ignore_ascii_case("go") {
            if stem.ends_with("_gomod") {
                Self::GoMod
            } else if stem.ends_with("_cmd")
                || name.eq_ignore_ascii_case("main.go")
                || has_dir("cmd")
            {
                Self::GoCmd
            } else {
                Self::Go
            }
        } else if ext.eq_ignore_ascii_case("frame") {
            Self::Frame
        } else if ext.eq_ignore_ascii_case("slate") {
            if name.eq_ignore_ascii_case("cmake.slate") || name.ends_with("_cmake.slate") {
                Self::SlateCmake
            } else {
                Self::Slate
            }
        } else if ext.eq_ignore_ascii_case("h")
            || ext.eq_ignore_ascii_case("hpp")
            || ext.eq_ignore_ascii_case("hh")
            || ext.eq_ignore_ascii_case("c")
            || ext.eq_ignore_ascii_case("cc")
            || ext.eq_ignore_ascii_case("cpp")
            || ext.eq_ignore_ascii_case("s")
            || ext.eq_ignore_ascii_case("asm")
        {
            if (ext.eq_ignore_ascii_case("h")
                || ext.eq_ignore_ascii_case("hpp")
                || ext.eq_ignore_ascii_case("hh"))
                && name.to_ascii_lowercase().contains("_sub_orchestrator.")
            {
                Self::CSubOrchestrator
            } else {
                Self::C
            }
        } else if ext.eq_ignore_ascii_case("cmake") {
            if crate::common::paths::is_cmake_module_path(path) {
                Self::CmakeModule
            } else {
                Self::Cmake
            }
        } else if ext.eq_ignore_ascii_case("tablet") {
            Self::Tablet
        } else if ext.eq_ignore_ascii_case("toml")
            || ext.eq_ignore_ascii_case("omni")
            || ext.eq_ignore_ascii_case("tape")
        {
            Self::Toml
        } else {
            Self::Rust
        }
    }
}

/// Origin from which a target template profile was loaded.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum TemplateSource {
    /// Loaded live from `validator/templates/` (or `--templates <dir>`) on disk.
    Disk(PathBuf),
    /// Loaded from compile-time `include_str!` embedded template fallback.
    #[default]
    Embedded,
}

impl TemplateSource {
    /// Returns concise provenance description for `[TRACE]` diagnostics.
    pub fn describe(&self) -> String {
        match self {
            Self::Disk(dir) => format!("disk({})", dir.display()),
            Self::Embedded => "embedded".to_string(),
        }
    }
}

/// Assessment posture distinguishing templated files from untemplated code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TemplatePosture {
    /// Matches template Option A geometry, `5/5` blocks & zero Tier 1..3 errors.
    OnTemplate,
    /// Matches clean Option A template geometry on a `1..4`-block fragment.
    OnTemplateFragment,
    /// Follows Option A template with Tier 1 fixable drift inside tolerance.
    NearTemplate,
    /// Follows Option A hull but carries Tier 2 or Tier 3 blocking faults.
    DriftedTemplate,
    /// Untemplated `[80, 100]` 5-block or `140`-col legacy file (never mutated).
    UntemplatedClassic,
    /// Untemplated file lacking both Option A hulls and 5-block framing.
    #[default]
    UntemplatedRaw,
}

impl TemplatePosture {
    /// Returns compact classification token emitted in traces and summaries.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OnTemplate => "OnTemplate",
            Self::OnTemplateFragment => "OnTemplateFragment",
            Self::NearTemplate => "NearTemplate",
            Self::DriftedTemplate => "DriftedTemplate",
            Self::UntemplatedClassic => "UntemplatedClassic",
            Self::UntemplatedRaw => "UntemplatedRaw",
        }
    }
}

/// Target Option A geometry & structural goal extracted directly from templates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtTemplateProfile {
    /// Language family governed by this profile (`rust`, `c`, `toml`, or `cmake`).
    pub family: TemplateFamily,
    /// Provenance (`Disk` vs `Embedded`) from which the profile was extracted.
    pub source: TemplateSource,
    /// Exact Option A frame width extracted from hull caps (typically `143`).
    pub target_cols: usize,
    /// Zero-based start index of central `||` pillar (typically `122`).
    pub pillar_idx: usize,
    /// Zero-based right inner wall column (`pillar_idx - 2`, typically `120`).
    pub room_right_idx: usize,
    /// Outer gutter label payload byte width (`right_cap_len - 4`, `17`).
    pub gutter_width: usize,
    /// Right hull cap segment width (`target_cols - pillar_idx`, `21`).
    pub right_cap_len: usize,
    /// Ordered Block 1..5 banner markers extracted from the 5 block templates.
    pub block_markers: Vec<String>,
    /// Ordered countable chamber IDs (`M.1..M.8`, `O.1..O.8`, ..., `C.0..C.5`).
    pub chamber_markers: Vec<String>,
    /// Required structural bedrock chambers (`M.0..M.9`, `O.1..O.6`, `B.0`, `A.0`, `C.0`).
    pub bedrock_chambers: Vec<String>,
    /// Canonical Block 1 metadata `@tag` keys declared in this family's template.
    pub bedrock_tags: Vec<String>,
    /// Inter-block flow markers extracted from the template (`METADATA --> OPENING`, etc.).
    pub bedrock_flow_markers: Vec<String>,
    /// Governance contract and seal tags present in the templates.
    pub contract_markers: Vec<String>,
    /// Structural depth relief tokens present in the templates (`Z:+1`, `Z:0`, `Z:-1`).
    pub z_relief_markers: Vec<String>,
    /// True when Block 5 template defines an active `C.1 [EXEC]` execution port.
    pub expects_exec_port: bool,
}

/// Complete loaded template suite covering all 20 Option A template profiles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtTemplateSet {
    /// Target profile derived from `templates/rust/{metadata..closing}_block.rs`.
    pub rust: FmtTemplateProfile,
    /// Target profile derived from `templates/rust/*_block_mod_hub.rs` + shared Block 1.
    pub rust_mod_hub: FmtTemplateProfile,
    /// Target profile derived from `templates/rust/*_block_test.rs` + shared Block 1.
    pub rust_test: FmtTemplateProfile,
    /// Target profile derived from `templates/rust/*_block_bin.rs` + shared Block 1.
    pub rust_bin: FmtTemplateProfile,
    /// Target profile derived from `templates/c/{metadata..closing}_block.h`.
    pub c: FmtTemplateProfile,
    /// Target profile derived from `templates/c/*_block_sub_orchestrator.h` + shared Block 1.
    pub c_sub_orchestrator: FmtTemplateProfile,
    /// Target profile derived from `templates/toml/{metadata..closing}_block.toml`.
    pub toml: FmtTemplateProfile,
    /// Target profile derived from `templates/toml/*_block_cargo.toml` + shared Block 1.
    pub toml_cargo: FmtTemplateProfile,
    /// Target profile derived from `templates/toml/*_block_cargo_config.toml` + shared Block 1.
    pub toml_cargo_config: FmtTemplateProfile,
    /// Target profile derived from `templates/cmake/{metadata..closing}_block.cmake`.
    pub cmake: FmtTemplateProfile,
    /// Target profile derived from `templates/cmake/*_block_module.cmake` + shared Block 1.
    pub cmake_module: FmtTemplateProfile,
    /// Target profile derived from `templates/go/{metadata..closing}_block.go`.
    pub go: FmtTemplateProfile,
    /// Target profile derived from `templates/go/*_block_gomod.go` + shared Block 1.
    pub go_mod: FmtTemplateProfile,
    /// Target profile derived from `templates/go/*_block_cmd.go` + shared Block 1.
    pub go_cmd: FmtTemplateProfile,
    /// Target profile derived from `templates/frame/{metadata..closing}_block.frame`.
    pub frame: FmtTemplateProfile,
    /// Target profile derived from `templates/slate/{metadata..closing}_block.slate`.
    pub slate: FmtTemplateProfile,
    /// Target profile derived from `templates/slate/*_block_cmake.slate` + shared Block 1.
    pub slate_cmake: FmtTemplateProfile,
    /// Target profile derived from `templates/tablet/{metadata..closing}_block.tablet`.
    pub tablet: FmtTemplateProfile,
    /// Target profile derived from `templates/makefile/{metadata..closing}_block.mk`.
    pub makefile: FmtTemplateProfile,
    /// Target profile derived from `templates/makefile/*_block_forwarder.mk` + shared Block 1.
    pub makefile_forwarder: FmtTemplateProfile,
}

/// Quantitative comparison showing how on- or off-template a scanned file sits.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TemplateAlignment {
    /// Target template family selected for the scanned file.
    pub family: TemplateFamily,
    /// Origin of the template profile used for assessment.
    pub source: TemplateSource,
    /// Overall template vs untemplated classification posture.
    pub posture: TemplatePosture,
    /// Target column width from loaded template (`143`).
    pub target_cols: usize,
    /// Target pillar start index from loaded template (`122`).
    pub target_pillar_idx: usize,
    /// Count of Block 1..5 markers matched (`0..=5`).
    pub blocks_matched: usize,
    /// Expected Block markers from template (`5`).
    pub blocks_expected: usize,
    /// Count of Bedrock structural chambers matched (`M.0..M.9`, `O.1..O.6`, `B.0`, `A.0`, `C.0`).
    pub chambers_matched: usize,
    /// Expected Bedrock structural chambers for this template family.
    pub chambers_expected: usize,
    /// Count of Bedrock structural chambers matched (explicit alias of `chambers_matched`).
    pub bedrock_chambers_matched: usize,
    /// Expected Bedrock structural chambers (explicit alias of `chambers_expected`).
    pub bedrock_chambers_expected: usize,
    /// Count of canonical Block 1 Bedrock `@tags` matched (`0..=24`).
    pub bedrock_tags_matched: usize,
    /// Canonical Block 1 Bedrock `@tags` expected from this template family.
    pub bedrock_tags_expected: usize,
    /// Count of added/extension Block 1 `@tags` beyond canonical Bedrock tags.
    pub ext_tags_count: usize,
    /// Count of added/extension chambers (`M.10+`, `M.X`, domain cogs beyond bedrock).
    pub ext_chambers_count: usize,
    /// Count of contract/seal directives matched (`@intake_posture`, etc.).
    pub contracts_matched: usize,
    /// Expected template contract/seal directives.
    pub contracts_expected: usize,
    /// Count of `Z`-relief depth layers matched (`Z:+1`, `Z:0`, `Z:-1`).
    pub z_relief_matched: usize,
    /// Expected `Z`-relief depth layers (`3`).
    pub z_relief_expected: usize,
    /// True when `C.1` `[EXEC]` marker appears in the file.
    pub has_exec_port: bool,
    /// Input lines already satisfying clean `target_cols` framing before repair.
    pub aligned_lines: usize,
    /// Total non-blank framed lines evaluated in the file.
    pub framed_lines: usize,
    /// Percentage of `framed_lines` matching Option A template geometry (`0..=100`).
    pub geometry_pct: u8,
    /// Percentage of Bedrock landmarks (blocks/chambers/tags/contracts/Z) matched.
    pub structure_pct: u8,
    /// Weighted template conformance score (`60% geometry + 40% structure`).
    pub alignment_pct: u8,
    /// Column-zone distribution and asymmetric `[-100, +100]` hygiene score.
    pub zone_metrics: ColumnZoneMetrics,
    /// Concise list of missing Bedrock landmarks explaining gaps vs goal.
    pub missing_landmarks: Vec<String>,
}

impl TemplateAlignment {
    /// Formats a compact telemetry string suitable for `[TRACE]` diagnostics.
    pub fn summary_line(&self) -> String {
        let missing = if self.missing_landmarks.is_empty() {
            "none".to_string()
        } else {
            self.missing_landmarks.join(",")
        };
        format!(
            concat!(
                "template={}({}) posture={} align={}% geom={}%({}/{}) ",
                "struct={}% blocks={}/{} chambers={}/{} tags={}/{} ",
                "contracts={}/{} ext=[tags:+{},chambers:+{}] zone={} missing=[{}]"
            ),
            self.family.as_str(),
            self.source.describe(),
            self.posture.as_str(),
            self.alignment_pct,
            self.geometry_pct,
            self.aligned_lines,
            self.framed_lines,
            self.structure_pct,
            self.blocks_matched,
            self.blocks_expected,
            self.bedrock_chambers_matched,
            self.bedrock_chambers_expected,
            self.bedrock_tags_matched,
            self.bedrock_tags_expected,
            self.contracts_matched,
            self.contracts_expected,
            self.ext_tags_count,
            self.ext_chambers_count,
            self.zone_metrics.format_gauge(),
            missing,
        )
    }
}

/// Returns true if all 89 unique canonical Option A template files (20 profiles) exist under `dir`.
fn has_all_template_files(dir: &Path) -> bool {
    RUST_TEMPLATE_FILES
        .iter()
        .chain(RUST_MOD_HUB_TEMPLATE_FILES.iter())
        .chain(RUST_TEST_TEMPLATE_FILES.iter())
        .chain(RUST_BIN_TEMPLATE_FILES.iter())
        .chain(C_TEMPLATE_FILES.iter())
        .chain(C_SUB_ORCH_TEMPLATE_FILES.iter())
        .chain(TOML_TEMPLATE_FILES.iter())
        .chain(TOML_CARGO_TEMPLATE_FILES.iter())
        .chain(TOML_CARGO_CONFIG_TEMPLATE_FILES.iter())
        .chain(CMAKE_TEMPLATE_FILES.iter())
        .chain(CMAKE_MODULE_TEMPLATE_FILES.iter())
        .chain(GO_TEMPLATE_FILES.iter())
        .chain(GO_MOD_TEMPLATE_FILES.iter())
        .chain(GO_CMD_TEMPLATE_FILES.iter())
        .chain(FRAME_TEMPLATE_FILES.iter())
        .chain(SLATE_TEMPLATE_FILES.iter())
        .chain(SLATE_CMAKE_TEMPLATE_FILES.iter())
        .chain(TABLET_TEMPLATE_FILES.iter())
        .chain(MAKEFILE_TEMPLATE_FILES.iter())
        .chain(MAKEFILE_FORWARDER_TEMPLATE_FILES.iter())
        .all(|rel| dir.join(rel).is_file())
}

/// Discovers the default workspace `validator/templates/` directory on disk,
/// mirroring `rules::discover_default_rules_dir` across manifest, exe & cwd.
pub fn discover_default_templates_dir() -> Option<PathBuf> {
    let manifest_rel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates");
    if has_all_template_files(&manifest_rel) {
        return Some(fs::canonicalize(&manifest_rel).unwrap_or(manifest_rel));
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors().take(6) {
            for sub in [
                "templates",
                "validator/templates",
                "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/templates",
            ] {
                let cand = anc.join(sub);
                if has_all_template_files(&cand) {
                    return Some(fs::canonicalize(&cand).unwrap_or(cand));
                }
            }
        }
    }
    for rel in [
        "templates",
        "../templates",
        "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/templates",
    ] {
        let p = Path::new(rel);
        if has_all_template_files(p) {
            return Some(fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()));
        }
    }
    None
}

/// Reads all 5 template files listed in `rel_files` under `dir` into owned Strings.
fn read_five_blocks(dir: &Path, rel_files: [&str; 5]) -> Result<[String; 5], String> {
    let mut out: Vec<String> = Vec::with_capacity(5);
    for rel in rel_files {
        let p = dir.join(rel);
        let text = fs::read_to_string(&p)
            .map_err(|e| format!("failed to read template {}: {e}", p.display()))?;
        out.push(text);
    }
    out.try_into()
        .map_err(|_| "internal template block array error".to_string())
}

impl FmtTemplateProfile {
    /// Parses & self-validates a complete 5-Block Option A template family,
    /// extracting target dimensions and structural landmarks directly from text.
    ///
    /// # Errors
    /// Returns a diagnostic message if any template block breaks exact Option A
    /// hull cap/pillar parity, active `<= 100` lane limits, or 5-block order.
    pub fn from_template_blocks(
        family: TemplateFamily,
        source: TemplateSource,
        blocks: [&str; 5],
    ) -> Result<Self, String> {
        let cap = blocks[0]
            .lines()
            .map(|l| l.strip_suffix('\r').unwrap_or(l))
            .find(|l| {
                is_hull_cap_candidate(l) && {
                    let (_, rest) = split_comment_prefix(l);
                    rest.len() > 2 && rest[1..rest.len() - 1].contains('+')
                }
            })
            .or_else(|| {
                blocks[0]
                    .lines()
                    .map(|l| l.strip_suffix('\r').unwrap_or(l))
                    .find(|l| is_hull_cap_candidate(l))
            })
            .ok_or_else(|| format!("template ({}) block 1 missing hull cap", family.as_str()))?;
        let (prefix, rest) = split_comment_prefix(cap);
        let target_cols = cap.len();
        let inner = &rest[1..rest.len() - 1];
        let plus_pos = inner
            .find('+')
            .ok_or_else(|| format!("template ({}) cap lacks central + joint", family.as_str()))?;
        let pillar_idx = prefix.len() + 1 + plus_pos;
        if pillar_idx < 4 || target_cols <= pillar_idx + 4 {
            return Err(format!(
                "template ({}) cap geometry out of bounds",
                family.as_str()
            ));
        }
        let right_cap_len = target_cols - pillar_idx;
        let gutter_width = right_cap_len - 4;
        let room_right_idx = pillar_idx - 2;

        let mut block_markers = Vec::with_capacity(5);
        for (idx, block_txt) in blocks.iter().enumerate() {
            let tag = format!("BLOCK {}:", idx + 1);
            if !block_txt.lines().any(|l| l.contains(&tag)) {
                return Err(format!(
                    "template ({}) block {} missing '{tag}'",
                    family.as_str(),
                    idx + 1
                ));
            }
            block_markers.push(tag);
            let allow_doc_win = matches!(
                family,
                TemplateFamily::C
                    | TemplateFamily::CSubOrchestrator
                    | TemplateFamily::Rust
                    | TemplateFamily::RustModHub
                    | TemplateFamily::RustTest
                    | TemplateFamily::RustBin
                    | TemplateFamily::Go
                    | TemplateFamily::GoMod
                    | TemplateFamily::GoCmd
            );
            let mut in_multiline_doc = false;
            for (lno, raw) in block_txt.lines().enumerate() {
                let line = raw.strip_suffix('\r').unwrap_or(raw);
                let trimmed = line.trim();
                if allow_doc_win
                    && !in_multiline_doc
                    && is_multiline_doc_window_open(line)
                {
                    if !line.is_ascii()
                        || line.len() > MAX_LINE_COLS
                        || line.len() != line.trim_end().len()
                    {
                        return Err(format!(
                            "template ({}) invalid multi-line docstring open at {}:{}",
                            family.as_str(),
                            idx + 1,
                            lno + 1
                        ));
                    }
                    in_multiline_doc = true;
                    continue;
                }
                if in_multiline_doc {
                    if line.contains("*/") {
                        in_multiline_doc = false;
                    } else {
                        if !line.is_ascii()
                            || line.len() > MAX_LINE_COLS
                            || !line.trim_start().starts_with('*')
                            || line.contains("||")
                            || line.len() != line.trim_end().len()
                        {
                            return Err(format!(
                                "template ({}) invalid multi-line docstring line at {}:{}",
                                family.as_str(),
                                idx + 1,
                                lno + 1
                            ));
                        }
                        continue;
                    }
                }
                if trimmed.is_empty() || (trimmed.starts_with("#endif") && !line.contains("||")) {
                    continue;
                }
                if !line.is_ascii() || line.len() != target_cols {
                    return Err(format!(
                        "template ({}) block {}:{} width {} != target {}",
                        family.as_str(),
                        idx + 1,
                        lno + 1,
                        line.len(),
                        target_cols
                    ));
                }
                let b = line.as_bytes();
                if is_hull_cap_candidate(line) {
                    if b[pillar_idx] != b'+' && b[pillar_idx] != b'=' {
                        return Err(format!(
                            "template ({}) cap joint misaligned at {}:{}",
                            family.as_str(),
                            idx + 1,
                            lno + 1
                        ));
                    }
                } else if &b[pillar_idx..pillar_idx + 2] != b"||"
                    || &b[target_cols - 2..target_cols] != b"||"
                {
                    return Err(format!(
                        "template ({}) pillar misaligned at {}:{}",
                        family.as_str(),
                        idx + 1,
                        lno + 1
                    ));
                }
                if let Some((left, _, _)) = split_active_code_marker(line) {
                    let active = left.trim_end();
                    if active.len() > MAX_LINE_COLS || active.ends_with('\\') {
                        return Err(format!(
                            "template ({}) active lane exceeds 100 or has \\ at {}:{}",
                            family.as_str(),
                            idx + 1,
                            lno + 1
                        ));
                    }
                }
            }
            if in_multiline_doc {
                return Err(format!(
                    "template ({}) block {} has unclosed multi-line docstring window",
                    family.as_str(),
                    idx + 1
                ));
            }
        }

        let chamber_markers = extract_chamber_markers(&blocks);
        let bedrock_chambers: Vec<String> = chamber_markers
            .iter()
            .filter(|tok| is_bedrock_chamber(tok))
            .cloned()
            .collect();
        let rules = RuleSet::builtin_rev5();
        let std_tags: BTreeSet<&str> = rules.all_standard_metadata_tags().into_iter().collect();
        let mut bedrock_tags: Vec<String> = Vec::new();
        for line in blocks[0].lines() {
            if let Some(key) = extract_block1_at_tag_key(line, target_cols)
                && std_tags.contains(key.as_str())
                && !bedrock_tags.iter().any(|t| t == &key)
            {
                bedrock_tags.push(key);
            }
        }
        let flow_candidates = [
            "METADATA --> OPENING",
            "OPENING --> BODY",
            "BODY --> AUDIT",
            "AUDIT --> CLOSING",
        ];
        let bedrock_flow_markers: Vec<String> = flow_candidates
            .iter()
            .filter(|&&tok| blocks.iter().any(|b| b.contains(tok)))
            .map(|&s| s.to_string())
            .collect();
        let contract_candidates = [
            "@metadata_contract",
            "@scripture_seal",
            "@intake_posture",
            "@body_contract",
            "@audit_contract",
            "@closing_contract",
            "@scripture_third_key",
            "@scripture_web_echo",
        ];
        let contract_markers: Vec<String> = contract_candidates
            .iter()
            .filter(|&&tok| {
                blocks
                    .iter()
                    .any(|b| b.lines().any(|l| has_contract_marker_line(l, tok)))
            })
            .map(|&s| s.to_string())
            .collect();
        let z_relief_markers: Vec<String> = ["Z:+1", "Z:0", "Z:-1"]
            .iter()
            .filter(|&&tok| {
                blocks
                    .iter()
                    .any(|b| b.lines().any(|l| has_z_relief_line(l, tok)))
            })
            .map(|&s| s.to_string())
            .collect();
        let expects_exec_port = blocks[4]
            .lines()
            .any(|l| l.contains("C.1") && l.contains("[EXEC]"));

        Ok(Self {
            family,
            source,
            target_cols,
            pillar_idx,
            room_right_idx,
            gutter_width,
            right_cap_len,
            block_markers,
            chamber_markers,
            bedrock_chambers,
            bedrock_tags,
            bedrock_flow_markers,
            contract_markers,
            z_relief_markers,
            expects_exec_port,
        })
    }

    /// Compares extracted geometry & landmarks ignoring [`TemplateSource`].
    pub fn same_target_shape(&self, other: &Self) -> bool {
        self.family == other.family
            && self.target_cols == other.target_cols
            && self.pillar_idx == other.pillar_idx
            && self.room_right_idx == other.room_right_idx
            && self.gutter_width == other.gutter_width
            && self.right_cap_len == other.right_cap_len
            && self.block_markers == other.block_markers
            && self.chamber_markers == other.chamber_markers
            && self.bedrock_chambers == other.bedrock_chambers
            && self.bedrock_tags == other.bedrock_tags
            && self.bedrock_flow_markers == other.bedrock_flow_markers
            && self.contract_markers == other.contract_markers
            && self.z_relief_markers == other.z_relief_markers
            && self.expects_exec_port == other.expects_exec_port
    }
}

/// Loads one 5-block template family directly from disk into a validated profile.
fn load_disk_profile(
    dir: &Path,
    family: TemplateFamily,
    rel_files: [&str; 5],
) -> Result<FmtTemplateProfile, String> {
    let owned = read_five_blocks(dir, rel_files)?;
    let refs = [
        owned[0].as_str(),
        owned[1].as_str(),
        owned[2].as_str(),
        owned[3].as_str(),
        owned[4].as_str(),
    ];
    FmtTemplateProfile::from_template_blocks(family, TemplateSource::Disk(dir.to_path_buf()), refs)
}

impl FmtTemplateSet {
    /// Builds target profiles purely from compile-time embedded templates.
    ///
    /// # Errors
    /// Returns a diagnostic if any embedded template fails Option A verification.
    pub fn load_embedded() -> Result<Self, String> {
        let load = |family, blocks| {
            FmtTemplateProfile::from_template_blocks(family, TemplateSource::Embedded, blocks)
        };
        Ok(Self {
            rust: load(TemplateFamily::Rust, EMBEDDED_RUST_BLOCKS)?,
            rust_mod_hub: load(TemplateFamily::RustModHub, EMBEDDED_RUST_MOD_HUB_BLOCKS)?,
            rust_test: load(TemplateFamily::RustTest, EMBEDDED_RUST_TEST_BLOCKS)?,
            rust_bin: load(TemplateFamily::RustBin, EMBEDDED_RUST_BIN_BLOCKS)?,
            c: load(TemplateFamily::C, EMBEDDED_C_BLOCKS)?,
            c_sub_orchestrator: load(
                TemplateFamily::CSubOrchestrator,
                EMBEDDED_C_SUB_ORCH_BLOCKS,
            )?,
            toml: load(TemplateFamily::Toml, EMBEDDED_TOML_BLOCKS)?,
            toml_cargo: load(TemplateFamily::TomlCargo, EMBEDDED_TOML_CARGO_BLOCKS)?,
            toml_cargo_config: load(
                TemplateFamily::TomlCargoConfig,
                EMBEDDED_TOML_CARGO_CONFIG_BLOCKS,
            )?,
            cmake: load(TemplateFamily::Cmake, EMBEDDED_CMAKE_BLOCKS)?,
            cmake_module: load(TemplateFamily::CmakeModule, EMBEDDED_CMAKE_MODULE_BLOCKS)?,
            go: load(TemplateFamily::Go, EMBEDDED_GO_BLOCKS)?,
            go_mod: load(TemplateFamily::GoMod, EMBEDDED_GO_MOD_BLOCKS)?,
            go_cmd: load(TemplateFamily::GoCmd, EMBEDDED_GO_CMD_BLOCKS)?,
            frame: load(TemplateFamily::Frame, EMBEDDED_FRAME_BLOCKS)?,
            slate: load(TemplateFamily::Slate, EMBEDDED_SLATE_BLOCKS)?,
            slate_cmake: load(TemplateFamily::SlateCmake, EMBEDDED_SLATE_CMAKE_BLOCKS)?,
            tablet: load(TemplateFamily::Tablet, EMBEDDED_TABLET_BLOCKS)?,
            makefile: load(TemplateFamily::Makefile, EMBEDDED_MAKEFILE_BLOCKS)?,
            makefile_forwarder: load(
                TemplateFamily::MakefileForwarder,
                EMBEDDED_MAKEFILE_FORWARDER_BLOCKS,
            )?,
        })
    }

    /// Loads all 20 Option A template profiles directly from `dir`.
    ///
    /// # Errors
    /// Returns a diagnostic if any expected template file is unreadable or malformed.
    pub fn load_from_dir(dir: &Path) -> Result<Self, String> {
        Ok(Self {
            rust: load_disk_profile(dir, TemplateFamily::Rust, RUST_TEMPLATE_FILES)?,
            rust_mod_hub: load_disk_profile(
                dir,
                TemplateFamily::RustModHub,
                RUST_MOD_HUB_TEMPLATE_FILES,
            )?,
            rust_test: load_disk_profile(
                dir,
                TemplateFamily::RustTest,
                RUST_TEST_TEMPLATE_FILES,
            )?,
            rust_bin: load_disk_profile(
                dir,
                TemplateFamily::RustBin,
                RUST_BIN_TEMPLATE_FILES,
            )?,
            c: load_disk_profile(dir, TemplateFamily::C, C_TEMPLATE_FILES)?,
            c_sub_orchestrator: load_disk_profile(
                dir,
                TemplateFamily::CSubOrchestrator,
                C_SUB_ORCH_TEMPLATE_FILES,
            )?,
            toml: load_disk_profile(dir, TemplateFamily::Toml, TOML_TEMPLATE_FILES)?,
            toml_cargo: load_disk_profile(
                dir,
                TemplateFamily::TomlCargo,
                TOML_CARGO_TEMPLATE_FILES,
            )?,
            toml_cargo_config: load_disk_profile(
                dir,
                TemplateFamily::TomlCargoConfig,
                TOML_CARGO_CONFIG_TEMPLATE_FILES,
            )?,
            cmake: load_disk_profile(dir, TemplateFamily::Cmake, CMAKE_TEMPLATE_FILES)?,
            cmake_module: load_disk_profile(
                dir,
                TemplateFamily::CmakeModule,
                CMAKE_MODULE_TEMPLATE_FILES,
            )?,
            go: load_disk_profile(dir, TemplateFamily::Go, GO_TEMPLATE_FILES)?,
            go_mod: load_disk_profile(dir, TemplateFamily::GoMod, GO_MOD_TEMPLATE_FILES)?,
            go_cmd: load_disk_profile(dir, TemplateFamily::GoCmd, GO_CMD_TEMPLATE_FILES)?,
            frame: load_disk_profile(dir, TemplateFamily::Frame, FRAME_TEMPLATE_FILES)?,
            slate: load_disk_profile(dir, TemplateFamily::Slate, SLATE_TEMPLATE_FILES)?,
            slate_cmake: load_disk_profile(
                dir,
                TemplateFamily::SlateCmake,
                SLATE_CMAKE_TEMPLATE_FILES,
            )?,
            tablet: load_disk_profile(dir, TemplateFamily::Tablet, TABLET_TEMPLATE_FILES)?,
            makefile: load_disk_profile(dir, TemplateFamily::Makefile, MAKEFILE_TEMPLATE_FILES)?,
            makefile_forwarder: load_disk_profile(
                dir,
                TemplateFamily::MakefileForwarder,
                MAKEFILE_FORWARDER_TEMPLATE_FILES,
            )?,
        })
    }

    /// Loads live disk templates when `validator/templates/` is discovered,
    /// falling back cleanly to compile-time embedded templates offline.
    ///
    /// # Errors
    /// Returns an error if discovered disk or embedded templates fail verification.
    pub fn load_default() -> Result<Self, String> {
        if let Some(dir) = discover_default_templates_dir() {
            Self::load_from_dir(&dir)
        } else {
            Self::load_embedded()
        }
    }

    /// Returns the matching [`FmtTemplateProfile`] for `path`'s language family.
    pub fn profile_for_path(&self, path: &Path) -> &FmtTemplateProfile {
        match TemplateFamily::for_path(path) {
            TemplateFamily::Rust => &self.rust,
            TemplateFamily::RustModHub => &self.rust_mod_hub,
            TemplateFamily::RustTest => &self.rust_test,
            TemplateFamily::RustBin => &self.rust_bin,
            TemplateFamily::C => &self.c,
            TemplateFamily::CSubOrchestrator => &self.c_sub_orchestrator,
            TemplateFamily::Toml => &self.toml,
            TemplateFamily::TomlCargo => &self.toml_cargo,
            TemplateFamily::TomlCargoConfig => &self.toml_cargo_config,
            TemplateFamily::Cmake => &self.cmake,
            TemplateFamily::CmakeModule => &self.cmake_module,
            TemplateFamily::Go => &self.go,
            TemplateFamily::GoMod => &self.go_mod,
            TemplateFamily::GoCmd => &self.go_cmd,
            TemplateFamily::Frame => &self.frame,
            TemplateFamily::Slate => &self.slate,
            TemplateFamily::SlateCmake => &self.slate_cmake,
            TemplateFamily::Tablet => &self.tablet,
            TemplateFamily::Makefile => &self.makefile,
            TemplateFamily::MakefileForwarder => &self.makefile_forwarder,
        }
    }

    /// Returns the matching [`FmtTemplateProfile`] using both `path` and `text` cues
    /// (distinguishing Class B Makefile forwarders and Class B C/C++ sub-orchestrators).
    pub fn profile_for_path_and_text(&self, path: &Path, text: &str) -> &FmtTemplateProfile {
        let base = self.profile_for_path(path);
        if base.family == TemplateFamily::Makefile
            && is_makefile_forwarder_path(path, text)
        {
            &self.makefile_forwarder
        } else if base.family == TemplateFamily::C
            && is_c_sub_orchestrator_path(path, text)
        {
            &self.c_sub_orchestrator
        } else {
            base
        }
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(ACTIVE_FMT_PROFILE_COUNT == 20);

/// Verifies profile catalog constants and routing for `fmt::profiles`.
///
/// # Errors
/// Returns a static diagnostic string if profile count constants drift.
pub fn profiles_self_audit() -> Result<(), &'static str> {
    if !is_complete_profile_count(20)
        || TemplateFamily::for_path(Path::new("src/main.rs")) != TemplateFamily::RustBin
    {
        return Err("fmt::profiles self-audit failed: profile count or routing drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `fmt::profiles`.
pub const FMT_PROFILES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.fmt.profiles";
