// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Template-Driven Option A 143-Col Sovereign Auto-Formatter )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/fmt.rs
// @id            omnicode.track7.validator.omnicheck.fmt
// @layer         Track 7: Automated Toolchain - Template-Driven Frame Formatter
// @archetype     operational | template_driven_near_aligned_formatter
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-26
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck` / `omnitool`)
// @role          Template-Driven 3-Tier Option A Formatter & Alignment Scorer
// @maturity      Rev 5 5-Block Hardened | Live Template Loading + Tier 1..3 Locks
// @chassis       zero-deps | Rust 2024 std-only | embedded+disk template targets
// @scale         O(N) bytes per file; idempotent horizontal padding within tol
// @seams         in: validator/templates/{rust,c,toml,cmake} + cli + core | out: omnicheck fmt
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Loads live Rust, C, TOML & CMake block templates dynamically
//                   (disk first, embedded fallback) for target geometry & goal.
//                3. Tier 3 Hard Lock: NEVER alters @scripture_*, @principle,
//                   or non-ASCII lines.
//                4. Tier 2 Report-Only: Refuses >100-col active lanes, C `\`
//                   continuations & drift beyond tolerance.
//                5. Distinguishes OnTemplate / NearTemplate / DriftedTemplate
//                   from UntemplatedClassic ([80, 100] & 140) and UntemplatedRaw.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements the template-driven three-tier Option A (143+1 LF = 144 B)
//   horizontal auto-formatter and conformance scorer for OmniCode Rust, C/C++,
//   TOML/Slate/Frame, and CMake Sovereign Vault files.
//
//   ### For Everyday Builders & Non-Programmers:
//   Reads all four live template blueprints (Rust, C, TOML, CMake) to learn what
//   a cleanly framed file looks like, fixes small spacing slips automatically,
//   protects Scripture seals and long code lines untouched, and reports how
//   closely any file matches its target template vs. classic untemplated code.
//
//   ### For Systems Programmers & Toolchain Architects:
//   Extracts exact Option A hull geometry (`target_cols`, `pillar_idx`,
//   `gutter_width`) and structural goals (5 blocks, chambers, contracts,
//   `Z`-relief, `C.1 [EXEC]`) from `validator/templates/{rust,c,toml,cmake}/`
//   with offline `include_str!` fallback, bounded `--tolerance` repair, and
//   deterministic `TemplatePosture` / `TemplateAlignment` telemetry.
// =============================================================================

//! Template-driven three-tier Option A (`143`-col) auto-formatter and
//! structural alignment assessor (`omnicheck fmt` / `omnitool fmt`).

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports, Live Template Sources, Target Goals & Three-Tier Contracts )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library Imports & Template Blueprint Embeddings
// -----------------------------------------------------------------------------

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::auditors::metadata::{contains_z_compact, strip_metadata_line_decor};
use crate::core::{
    BANNER_COLS, CheckReport, ColumnZone, ColumnZoneMetrics, LEGACY_VAULT_COLS, MAX_LINE_COLS,
    SOVEREIGN_VAULT_COLS, classify_framed_code_zone, detect_framed_code_rail,
    is_block_banner_line,
};
use crate::rules::RuleSet;

/// Default near-alignment repair tolerance (`+/- 8` columns around `143`).
pub const DEFAULT_FMT_TOLERANCE: usize = 8;

/// Minimum allowed `--tolerance` setting (`1` column).
pub const MIN_FMT_TOLERANCE: usize = 1;

/// Maximum allowed `--tolerance` setting (`24` columns).
pub const MAX_FMT_TOLERANCE: usize = 24;

/// Embedded compile-time Rust 5-Block Option A templates (offline fallback).
const EMBEDDED_RUST_BLOCKS: [&str; 5] = [
    include_str!("../../templates/rust/metadata_block.rs"),
    include_str!("../../templates/rust/opening_block.rs"),
    include_str!("../../templates/rust/body_block.rs"),
    include_str!("../../templates/rust/audit_block.rs"),
    include_str!("../../templates/rust/closing_block.rs"),
];

/// Embedded compile-time C/C++ 5-Block Option A templates (offline fallback).
const EMBEDDED_C_BLOCKS: [&str; 5] = [
    include_str!("../../templates/c/metadata_block.h"),
    include_str!("../../templates/c/opening_block.h"),
    include_str!("../../templates/c/body_block.h"),
    include_str!("../../templates/c/audit_block.h"),
    include_str!("../../templates/c/closing_block.h"),
];

/// Embedded compile-time C/C++ split-guard sub-orchestrator 5-Block Option A templates.
const EMBEDDED_C_SUB_ORCH_BLOCKS: [&str; 5] = [
    include_str!("../../templates/c/metadata_block.h"),
    include_str!("../../templates/c/opening_block_sub_orchestrator.h"),
    include_str!("../../templates/c/body_block_sub_orchestrator.h"),
    include_str!("../../templates/c/audit_block_sub_orchestrator.h"),
    include_str!("../../templates/c/closing_block_sub_orchestrator.h"),
];

/// Embedded compile-time TOML 5-Block Option A templates (offline fallback).
const EMBEDDED_TOML_BLOCKS: [&str; 5] = [
    include_str!("../../templates/toml/metadata_block.toml"),
    include_str!("../../templates/toml/opening_block.toml"),
    include_str!("../../templates/toml/body_block.toml"),
    include_str!("../../templates/toml/audit_block.toml"),
    include_str!("../../templates/toml/closing_block.toml"),
];

/// Embedded compile-time Cargo crate manifest (`Cargo.toml`) 5-Block templates.
const EMBEDDED_TOML_CARGO_BLOCKS: [&str; 5] = [
    include_str!("../../templates/toml/metadata_block.toml"),
    include_str!("../../templates/toml/opening_block_cargo.toml"),
    include_str!("../../templates/toml/body_block_cargo.toml"),
    include_str!("../../templates/toml/audit_block_cargo.toml"),
    include_str!("../../templates/toml/closing_block_cargo.toml"),
];

/// Embedded compile-time Cargo workspace config (`.cargo/config.toml`) 5-Block templates.
const EMBEDDED_TOML_CARGO_CONFIG_BLOCKS: [&str; 5] = [
    include_str!("../../templates/toml/metadata_block.toml"),
    include_str!("../../templates/toml/opening_block_cargo_config.toml"),
    include_str!("../../templates/toml/body_block_cargo_config.toml"),
    include_str!("../../templates/toml/audit_block_cargo_config.toml"),
    include_str!("../../templates/toml/closing_block_cargo_config.toml"),
];

/// Embedded compile-time CMake 5-Block Option A templates (offline fallback).
const EMBEDDED_CMAKE_BLOCKS: [&str; 5] = [
    include_str!("../../templates/cmake/metadata_block.cmake"),
    include_str!("../../templates/cmake/opening_block.cmake"),
    include_str!("../../templates/cmake/body_block.cmake"),
    include_str!("../../templates/cmake/audit_block.cmake"),
    include_str!("../../templates/cmake/closing_block.cmake"),
];

/// Embedded compile-time CMake module (`*.cmake`) 5-Block Option A templates.
const EMBEDDED_CMAKE_MODULE_BLOCKS: [&str; 5] = [
    include_str!("../../templates/cmake/metadata_block.cmake"),
    include_str!("../../templates/cmake/opening_block_module.cmake"),
    include_str!("../../templates/cmake/body_block_module.cmake"),
    include_str!("../../templates/cmake/audit_block_module.cmake"),
    include_str!("../../templates/cmake/closing_block_module.cmake"),
];

/// Embedded compile-time Go 5-Block Option A templates (offline fallback).
const EMBEDDED_GO_BLOCKS: [&str; 5] = [
    include_str!("../../templates/go/metadata_block.go"),
    include_str!("../../templates/go/opening_block.go"),
    include_str!("../../templates/go/body_block.go"),
    include_str!("../../templates/go/audit_block.go"),
    include_str!("../../templates/go/closing_block.go"),
];

/// Embedded compile-time `.frame` 5-Block Option A templates (offline fallback).
const EMBEDDED_FRAME_BLOCKS: [&str; 5] = [
    include_str!("../../templates/frame/metadata_block.frame"),
    include_str!("../../templates/frame/opening_block.frame"),
    include_str!("../../templates/frame/body_block.frame"),
    include_str!("../../templates/frame/audit_block.frame"),
    include_str!("../../templates/frame/closing_block.frame"),
];

/// Embedded compile-time `.slate` 5-Block Option A templates (offline fallback).
const EMBEDDED_SLATE_BLOCKS: [&str; 5] = [
    include_str!("../../templates/slate/metadata_block.slate"),
    include_str!("../../templates/slate/opening_block.slate"),
    include_str!("../../templates/slate/body_block.slate"),
    include_str!("../../templates/slate/audit_block.slate"),
    include_str!("../../templates/slate/closing_block.slate"),
];

/// Embedded compile-time CMake `.slate` (`cmake.slate`) 5-Block Option A templates.
const EMBEDDED_SLATE_CMAKE_BLOCKS: [&str; 5] = [
    include_str!("../../templates/slate/metadata_block.slate"),
    include_str!("../../templates/slate/opening_block_cmake.slate"),
    include_str!("../../templates/slate/body_block_cmake.slate"),
    include_str!("../../templates/slate/audit_block_cmake.slate"),
    include_str!("../../templates/slate/closing_block_cmake.slate"),
];

/// Embedded compile-time `.tablet` 5-Block Option A monolithic stone templates.
const EMBEDDED_TABLET_BLOCKS: [&str; 5] = [
    include_str!("../../templates/tablet/metadata_block.tablet"),
    include_str!("../../templates/tablet/opening_block.tablet"),
    include_str!("../../templates/tablet/body_block.tablet"),
    include_str!("../../templates/tablet/audit_block.tablet"),
    include_str!("../../templates/tablet/closing_block.tablet"),
];

/// Embedded compile-time GNU Makefile Class A Hub 5-Block Option A templates.
const EMBEDDED_MAKEFILE_BLOCKS: [&str; 5] = [
    include_str!("../../templates/makefile/metadata_block.mk"),
    include_str!("../../templates/makefile/opening_block.mk"),
    include_str!("../../templates/makefile/body_block.mk"),
    include_str!("../../templates/makefile/audit_block.mk"),
    include_str!("../../templates/makefile/closing_block.mk"),
];

/// Embedded compile-time GNU Makefile Class B Forwarder 5-Block Option A templates.
const EMBEDDED_MAKEFILE_FORWARDER_BLOCKS: [&str; 5] = [
    include_str!("../../templates/makefile/metadata_block.mk"),
    include_str!("../../templates/makefile/opening_block_forwarder.mk"),
    include_str!("../../templates/makefile/body_block_forwarder.mk"),
    include_str!("../../templates/makefile/audit_block_forwarder.mk"),
    include_str!("../../templates/makefile/closing_block_forwarder.mk"),
];

/// Canonical relative Rust template filenames expected under `validator/templates/`.
const RUST_TEMPLATE_FILES: [&str; 5] = [
    "rust/metadata_block.rs",
    "rust/opening_block.rs",
    "rust/body_block.rs",
    "rust/audit_block.rs",
    "rust/closing_block.rs",
];

/// Canonical relative C template filenames expected under `validator/templates/`.
const C_TEMPLATE_FILES: [&str; 5] = [
    "c/metadata_block.h",
    "c/opening_block.h",
    "c/body_block.h",
    "c/audit_block.h",
    "c/closing_block.h",
];

/// Canonical relative C sub-orchestrator template filenames under `validator/templates/`.
const C_SUB_ORCH_TEMPLATE_FILES: [&str; 5] = [
    "c/metadata_block.h",
    "c/opening_block_sub_orchestrator.h",
    "c/body_block_sub_orchestrator.h",
    "c/audit_block_sub_orchestrator.h",
    "c/closing_block_sub_orchestrator.h",
];

/// Canonical relative TOML template filenames expected under `validator/templates/`.
const TOML_TEMPLATE_FILES: [&str; 5] = [
    "toml/metadata_block.toml",
    "toml/opening_block.toml",
    "toml/body_block.toml",
    "toml/audit_block.toml",
    "toml/closing_block.toml",
];

/// Canonical relative Cargo crate manifest TOML template filenames under `validator/templates/`.
const TOML_CARGO_TEMPLATE_FILES: [&str; 5] = [
    "toml/metadata_block.toml",
    "toml/opening_block_cargo.toml",
    "toml/body_block_cargo.toml",
    "toml/audit_block_cargo.toml",
    "toml/closing_block_cargo.toml",
];

/// Canonical relative Cargo workspace config TOML template filenames under `validator/templates/`.
const TOML_CARGO_CONFIG_TEMPLATE_FILES: [&str; 5] = [
    "toml/metadata_block.toml",
    "toml/opening_block_cargo_config.toml",
    "toml/body_block_cargo_config.toml",
    "toml/audit_block_cargo_config.toml",
    "toml/closing_block_cargo_config.toml",
];

/// Canonical relative CMake template filenames under `validator/templates/`.
const CMAKE_TEMPLATE_FILES: [&str; 5] = [
    "cmake/metadata_block.cmake",
    "cmake/opening_block.cmake",
    "cmake/body_block.cmake",
    "cmake/audit_block.cmake",
    "cmake/closing_block.cmake",
];

/// Canonical relative CMake module (`*.cmake`) template filenames under `validator/templates/`.
const CMAKE_MODULE_TEMPLATE_FILES: [&str; 5] = [
    "cmake/metadata_block.cmake",
    "cmake/opening_block_module.cmake",
    "cmake/body_block_module.cmake",
    "cmake/audit_block_module.cmake",
    "cmake/closing_block_module.cmake",
];

/// Canonical relative Go template filenames expected under `validator/templates/`.
const GO_TEMPLATE_FILES: [&str; 5] = [
    "go/metadata_block.go",
    "go/opening_block.go",
    "go/body_block.go",
    "go/audit_block.go",
    "go/closing_block.go",
];

/// Canonical relative `.frame` template filenames expected under `validator/templates/`.
const FRAME_TEMPLATE_FILES: [&str; 5] = [
    "frame/metadata_block.frame",
    "frame/opening_block.frame",
    "frame/body_block.frame",
    "frame/audit_block.frame",
    "frame/closing_block.frame",
];

/// Canonical relative `.slate` template filenames expected under `validator/templates/`.
const SLATE_TEMPLATE_FILES: [&str; 5] = [
    "slate/metadata_block.slate",
    "slate/opening_block.slate",
    "slate/body_block.slate",
    "slate/audit_block.slate",
    "slate/closing_block.slate",
];

/// Canonical relative CMake `.slate` template filenames under `validator/templates/`.
const SLATE_CMAKE_TEMPLATE_FILES: [&str; 5] = [
    "slate/metadata_block.slate",
    "slate/opening_block_cmake.slate",
    "slate/body_block_cmake.slate",
    "slate/audit_block_cmake.slate",
    "slate/closing_block_cmake.slate",
];

/// Canonical relative `.tablet` template filenames expected under `validator/templates/`.
const TABLET_TEMPLATE_FILES: [&str; 5] = [
    "tablet/metadata_block.tablet",
    "tablet/opening_block.tablet",
    "tablet/body_block.tablet",
    "tablet/audit_block.tablet",
    "tablet/closing_block.tablet",
];

/// Canonical relative GNU Makefile Class A Hub template filenames under `validator/templates/`.
const MAKEFILE_TEMPLATE_FILES: [&str; 5] = [
    "makefile/metadata_block.mk",
    "makefile/opening_block.mk",
    "makefile/body_block.mk",
    "makefile/audit_block.mk",
    "makefile/closing_block.mk",
];

/// Relative GNU Makefile Class B Forwarder template paths under `validator/templates/`.
const MAKEFILE_FORWARDER_TEMPLATE_FILES: [&str; 5] = [
    "makefile/metadata_block.mk",
    "makefile/opening_block_forwarder.mk",
    "makefile/body_block_forwarder.mk",
    "makefile/audit_block_forwarder.mk",
    "makefile/closing_block_forwarder.mk",
];

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Public Template Target, Posture & Diagnostic Contracts
// -----------------------------------------------------------------------------

/// Execution mode for `omnicheck fmt` and `omnitool fmt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FmtMode {
    /// Non-mutating verification mode; exits `1` if any Tier 1/2/3 issue exists.
    #[default]
    Check,
    /// Non-mutating diff preview mode; prints line-by-line diffs and notices.
    Diff,
    /// Safe atomic repair mode; writes Tier 1 fixes unless Tier 3 lock refuses.
    Write,
}

/// Three-tier formatting classification aligned with OmniCode safety locks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FmtTier {
    /// Safe horizontal padding or `CRLF -> LF` repair inside `target +/- tol`.
    Tier1AutoFix,
    /// Report-only structural defect requiring manual edit (never auto-rewritten).
    Tier2ReportOnly,
    /// Hard immutable lock (`@scripture_*`, `@principle`, or non-ASCII bytes).
    Tier3Locked,
}

impl fmt::Display for FmtTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tier1AutoFix => f.write_str("Tier1:AutoFix"),
            Self::Tier2ReportOnly => f.write_str("Tier2:ReportOnly"),
            Self::Tier3Locked => f.write_str("Tier3:Locked"),
        }
    }
}

/// Template language family selecting target comment markers and chamber goals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TemplateFamily {
    /// Rust Option A (`//` frame, `[cfg(test)]` & `C.1 [EXEC]`).
    #[default]
    Rust,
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
            Self::C => "c",
            Self::CSubOrchestrator => "c_sub_orchestrator",
            Self::Toml => "toml",
            Self::TomlCargo => "toml_cargo",
            Self::TomlCargoConfig => "toml_cargo_config",
            Self::Cmake => "cmake",
            Self::CmakeModule => "cmake_module",
            Self::Go => "go",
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
            return Self::Go;
        }
        if crate::auditors::opening::is_cargo_config_toml_path(path) {
            return Self::TomlCargoConfig;
        }
        if crate::auditors::opening::is_cargo_manifest_toml_path(path) {
            return Self::TomlCargo;
        }
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        if ext.eq_ignore_ascii_case("rs") {
            Self::Rust
        } else if ext.eq_ignore_ascii_case("go") {
            Self::Go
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
            if crate::auditors::opening::is_cmake_module_path(path) {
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

/// Complete loaded template suite covering Rust, C/C++, TOML, CMake, and Go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtTemplateSet {
    /// Target profile derived from `templates/rust/{metadata..closing}_block.rs`.
    pub rust: FmtTemplateProfile,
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

/// Non-auto-fixed diagnostic notice emitted during Option A formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtDiagnostic {
    /// One-based source line number where the condition occurred.
    pub line: usize,
    /// Safety tier governing why automatic rewriting was skipped or blocked.
    pub tier: FmtTier,
    /// Concise human-readable diagnostic summary.
    pub message: String,
}

/// Line-level before/after delta produced by safe Tier 1 formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtLineDiff {
    /// One-based line number modified cleanly by Tier 1 auto-fix.
    pub line: usize,
    /// Exact original line text (stripped of line ending).
    pub before: String,
    /// Repaired Option A line text matching template `target_cols`.
    pub after: String,
}

/// Complete deterministic outcome of formatting one text buffer in memory.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FmtFileResult {
    /// Output text buffer (`formatted == original` whenever `changed == false`).
    pub formatted: String,
    /// True when Tier 1 line repair or `CRLF -> LF` normalization altered text.
    pub changed: bool,
    /// True when skipped cleanly as untemplated `[80, 100]` or `140`-col legacy.
    pub skipped_legacy: bool,
    /// Count of Option A lines repaired cleanly to template `target_cols`.
    pub lines_fixed: usize,
    /// Count of `\r\n` endings normalized to `\n`.
    pub crlf_normalized: usize,
    /// Ordered Tier 1 per-line diffs suitable for `--diff` output.
    pub diffs: Vec<FmtLineDiff>,
    /// Tier 2 report-only and Tier 3 immutable lock diagnostics.
    pub diagnostics: Vec<FmtDiagnostic>,
    /// Quantitative conformance assessment against the active loaded template.
    pub alignment: TemplateAlignment,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Live Template Loader, Option A Repair Engine & Alignment Assessor )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Live Template Discovery, Validation & Target Extraction
// -----------------------------------------------------------------------------

/// Returns true if all 69 unique canonical Option A template files (15 profiles) exist under `dir`.
fn has_all_template_files(dir: &Path) -> bool {
    RUST_TEMPLATE_FILES
        .iter()
        .chain(C_TEMPLATE_FILES.iter())
        .chain(C_SUB_ORCH_TEMPLATE_FILES.iter())
        .chain(TOML_TEMPLATE_FILES.iter())
        .chain(TOML_CARGO_TEMPLATE_FILES.iter())
        .chain(TOML_CARGO_CONFIG_TEMPLATE_FILES.iter())
        .chain(CMAKE_TEMPLATE_FILES.iter())
        .chain(CMAKE_MODULE_TEMPLATE_FILES.iter())
        .chain(GO_TEMPLATE_FILES.iter())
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

/// Returns `true` when chamber token `tok` belongs to the fixed Bedrock spine
/// (`M.0..M.9`, `O.1..O.6`, `B.0`, `A.0`, `C.0`) rather than extension/domain cogs.
fn is_bedrock_chamber(tok: &str) -> bool {
    let Some((head, num)) = tok.split_once('.') else {
        return false;
    };
    let Ok(n) = num.parse::<usize>() else {
        return false;
    };
    match head {
        "M" => n <= 9,
        "O" => n <= 6,
        "B" | "A" | "C" => n == 0,
        _ => false,
    }
}

/// Checks whether a line declares `tok`, guarding `@metadata_contract` against prose.
fn has_contract_marker_line(line: &str, tok: &str) -> bool {
    if tok == "@metadata_contract" {
        let inner = line
            .trim()
            .trim_start_matches(['/', '#', '*', ' '])
            .trim_start_matches([' ', '|', ':']);
        return inner.starts_with(tok);
    }
    line.contains(tok)
}

/// Extracts an `@tag` key from one Block 1 line after stripping Vault borders.
fn extract_block1_at_tag_key(line: &str, vault_cols: usize) -> Option<String> {
    let inner = strip_metadata_line_decor(line, vault_cols);
    let after_at = inner.strip_prefix('@')?;
    let end = after_at
        .bytes()
        .position(|b| !(b.is_ascii_alphanumeric() || b == b'_'))
        .unwrap_or(after_at.len());
    (end > 0).then(|| after_at[..end].to_ascii_lowercase())
}

/// Extracts countable `<CH>.<N>` or `M.X` chamber IDs in declaration order
/// from box and Level 2 banner headers inside `lines`.
fn extract_chamber_tokens<'a, I>(lines: I) -> Vec<String>
where
    I: IntoIterator<Item = &'a str>,
{
    let mut markers: Vec<String> = Vec::new();
    for raw_line in lines {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if !(line.contains("+---[")
            || line.contains("+ - [")
            || line.contains("| - [")
            || line.contains("Level 2 "))
        {
            continue;
        }
        let bytes = line.as_bytes();
        let mut i = 0usize;
        while i + 2 < bytes.len() {
            let ch = bytes[i];
            let prev_ok = i == 0
                || matches!(bytes[i - 1], b' ' | b'[' | b'|' | b'.' | b',' | b'/' | b'(');
            let third_ok = bytes[i + 2].is_ascii_digit()
                || (ch == b'M' && bytes[i + 2] == b'X');
            if prev_ok
                && matches!(ch, b'M' | b'O' | b'B' | b'A' | b'C')
                && bytes[i + 1] == b'.'
                && third_ok
            {
                let mut end = i + 3;
                if bytes[i + 2].is_ascii_digit()
                    && end < bytes.len()
                    && bytes[end].is_ascii_digit()
                {
                    end += 1;
                }
                let next_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
                if next_ok {
                    let tok = &line[i..end];
                    if !markers.iter().any(|m| m == tok) {
                        markers.push(tok.to_string());
                    }
                }
                i = end;
                continue;
            }
            i += 1;
        }
    }
    markers
}

/// Extracts countable `<CH>.<N>` chamber IDs (`M.1..8`, `O.1..8`, `B.0..4`,
/// `A.0..4`, `C.0..5`) in declaration order from box/agenda headers.
fn extract_chamber_markers(blocks: &[&str; 5]) -> Vec<String> {
    extract_chamber_tokens(blocks.iter().flat_map(|b| b.lines()))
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
                    | TemplateFamily::Go
            );
            let mut in_multiline_doc = false;
            for (lno, raw) in block_txt.lines().enumerate() {
                let line = raw.strip_suffix('\r').unwrap_or(raw);
                let trimmed = line.trim();
                if allow_doc_win
                    && !in_multiline_doc
                    && crate::auditors::metadata::is_multiline_doc_window_open(line)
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

    /// Loads live Rust, C, TOML, CMake, Go, Frame, Slate, Tablet & Makefile templates from `dir`.
    ///
    /// # Errors
    /// Returns a diagnostic if any expected template file is unreadable or malformed.
    pub fn load_from_dir(dir: &Path) -> Result<Self, String> {
        Ok(Self {
            rust: load_disk_profile(dir, TemplateFamily::Rust, RUST_TEMPLATE_FILES)?,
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
            TemplateFamily::C => &self.c,
            TemplateFamily::CSubOrchestrator => &self.c_sub_orchestrator,
            TemplateFamily::Toml => &self.toml,
            TemplateFamily::TomlCargo => &self.toml_cargo,
            TemplateFamily::TomlCargoConfig => &self.toml_cargo_config,
            TemplateFamily::Cmake => &self.cmake,
            TemplateFamily::CmakeModule => &self.cmake_module,
            TemplateFamily::Go => &self.go,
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
            && crate::auditors::opening::is_makefile_forwarder_path(path, text)
        {
            &self.makefile_forwarder
        } else if base.family == TemplateFamily::C
            && crate::auditors::opening::is_c_sub_orchestrator_path(path, text)
        {
            &self.c_sub_orchestrator
        } else {
            base
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Option A Detection, Locks & Tier 1 Repair Primitives
// -----------------------------------------------------------------------------

/// Parses optional `--tolerance` numeric string and clamps into `[1, 24]`.
///
/// # Errors
/// Returns a static diagnostic message if `raw` is not an integer in `1..=24`.
pub fn parse_tolerance_value(raw: &str) -> Result<usize, &'static str> {
    let Ok(val) = raw.parse::<usize>() else {
        return Err("--tolerance requires an integer between 1 and 24");
    };
    if !(MIN_FMT_TOLERANCE..=MAX_FMT_TOLERANCE).contains(&val) {
        return Err("--tolerance must lie between 1 and 24");
    }
    Ok(val)
}

/// Splits leading Option A comment prefix (`"// "`, `"# "`, or `""`).
fn split_comment_prefix(line: &str) -> (&str, &str) {
    if let Some(rest) = line.strip_prefix("// ") {
        ("// ", rest)
    } else if let Some(rest) = line.strip_prefix("# ") {
        ("# ", rest)
    } else {
        ("", line)
    }
}

/// Returns true if `line` is a horizontal Option A hull or `<FRAME>` cap.
fn is_hull_cap_candidate(line: &str) -> bool {
    let (_, rest) = split_comment_prefix(line);
    (rest.starts_with("+===") || rest.starts_with("+==[")) && rest.ends_with('+')
}

/// Returns true if `line` carries a Tier 3 immutable Scripture/Seal directive.
fn is_tier3_immutable_line(line: &str) -> bool {
    line.contains("@scripture_kjv")
        || line.contains("@scripture_third_key")
        || line.contains("@scripture_web_echo")
        || line.contains("@scripture_web")
        || line.contains("@principle")
        || line.contains("@scripture_seal")
}

/// Returns true when a file is untemplated (`[80, 100]` or exact `140` legacy)
/// rather than targeting Option A `profile.target_cols` framing.
fn should_skip_as_legacy(lines: &[&str], tolerance: usize, profile: &FmtTemplateProfile) -> bool {
    let mut cap_widths = Vec::new();
    for &line in lines {
        let trimmed_cr = line.strip_suffix('\r').unwrap_or(line);
        if is_hull_cap_candidate(trimmed_cr) && trimmed_cr.len() >= profile.room_right_idx {
            cap_widths.push(trimmed_cr.len());
        }
    }
    if cap_widths.is_empty() {
        return true;
    }
    let all_exact_140 = cap_widths.iter().all(|&w| w == LEGACY_VAULT_COLS);
    let has_near_target = lines.iter().any(|l| {
        let len = l.strip_suffix('\r').unwrap_or(l).len();
        len > LEGACY_VAULT_COLS && len.abs_diff(profile.target_cols) <= tolerance
    });
    all_exact_140 && !has_near_target
}

/// Returns true when `path` requires a `+` pillar junction on commented Option A hull caps.
pub fn should_enforce_cap_junction(path: &Path) -> bool {
    !matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .as_deref(),
        Some("tablet" | "slate" | "frame" | "omni" | "tape")
    )
}

/// Checks whether a line at `profile.target_cols` satisfies Option A framing.
fn is_clean_option_a_line(
    line: &str,
    profile: &FmtTemplateProfile,
    enforce_cap_junction: bool,
) -> bool {
    if line.len() != profile.target_cols || !line.is_ascii() {
        return false;
    }
    let b = line.as_bytes();
    let p = profile.pillar_idx;
    if is_hull_cap_candidate(line) {
        let (prefix, _) = split_comment_prefix(line);
        if enforce_cap_junction && !prefix.is_empty() {
            return b[p] == b'+';
        }
        return b[p] == b'=' || b[p] == b'+';
    }
    &b[p..p + 2] == b"||" && &b[profile.target_cols - 2..profile.target_cols] == b"||"
}

/// Normalizes outer gutter payload into an exact `width`-byte ` <label> ` slice.
fn normalize_gutter(raw: &str, width: usize) -> Result<String, String> {
    if raw.len() == width {
        return Ok(raw.to_string());
    }
    let core = raw.trim();
    if width < 2 {
        return Err("template gutter budget below minimum width".to_string());
    }
    if core.len() > width {
        let over = core.len() - width;
        return Err(format!(
            "outer gutter label is {}/{} cols (+{over} over)",
            core.len(),
            width
        ));
    }
    if core.len() == width {
        return Ok(core.to_string());
    }
    let pad = width - 1 - core.len();
    Ok(format!(" {core}{}", " ".repeat(pad)))
}

/// Repairs Pattern 1 horizontal hull caps (`+===...=+` & `+==[ sec ]==...+`).
fn try_repair_hull_cap(
    line: &str,
    profile: &FmtTemplateProfile,
    enforce_cap_junction: bool,
) -> Result<Option<String>, (String, FmtTier)> {
    let (prefix, rest) = split_comment_prefix(line);
    let is_cap = rest.starts_with("+===") || rest.starts_with("+==[");
    if !(is_cap && rest.ends_with('+') && rest.len() >= 26) {
        return Ok(None);
    }
    let inner = &rest[1..rest.len() - 1];
    if inner.bytes().all(|b| b == b'=') {
        if enforce_cap_junction && !prefix.is_empty() {
            let left_eq = profile.pillar_idx - prefix.len() - 1;
            let right_eq = profile.right_cap_len - 2;
            return Ok(Some(format!(
                "{prefix}+{}+{}+",
                "=".repeat(left_eq),
                "=".repeat(right_eq)
            )));
        }
        let eq_count = profile.target_cols - prefix.len() - 2;
        return Ok(Some(format!("{prefix}+{}+", "=".repeat(eq_count))));
    }
    let label_end = if inner.starts_with("==[") {
        inner.find(']').map_or(inner.len(), |i| i + 1)
    } else {
        0
    };
    if let Some(plus_rel) = inner[label_end..].find('+') {
        let plus_pos = label_end + plus_rel;
        let label_prefix = &inner[..label_end];
        let left_eq = &inner[label_end..plus_pos];
        let right_eq = &inner[plus_pos + 1..];
        let pillar_eq_len = profile.pillar_idx - prefix.len() - 1;
        if left_eq.bytes().all(|b| b == b'=')
            && right_eq.bytes().all(|b| b == b'=')
            && (!right_eq.is_empty() || plus_pos.abs_diff(pillar_eq_len) <= MAX_FMT_TOLERANCE)
        {
            if pillar_eq_len <= label_end {
                return Err((
                    "hull cap label collides with gutter pillar".to_string(),
                    FmtTier::Tier2ReportOnly,
                ));
            }
            let fill_left = pillar_eq_len - label_end;
            let target_right = profile.right_cap_len - 2;
            return Ok(Some(format!(
                "{prefix}+{label_prefix}{}+{}+",
                "=".repeat(fill_left),
                "=".repeat(target_right)
            )));
        }
    }
    Err((
        "unrecognized hull cap structure inside Tier 1".to_string(),
        FmtTier::Tier2ReportOnly,
    ))
}

/// Matches a canonical active code rail marker (`// | ||`, `# ==| ||`, etc.).
fn split_active_code_marker(line: &str) -> Option<(&str, &str, &str)> {
    let (left, marker, gutter) = detect_framed_code_rail(line)?;
    Some((left, marker.as_str(), gutter))
}

/// Validates and repairs Pattern 2 active framed code/doc/TOML lines without cutting code.
fn check_or_repair_active_line(
    line: &str,
    profile: &FmtTemplateProfile,
) -> Result<Option<String>, (String, FmtTier)> {
    let Some((left, marker, gutter_raw)) = detect_framed_code_rail(line) else {
        return Ok(None);
    };
    let marker_str = marker.as_str();
    let code_trimmed = left.trim_end();
    if code_trimmed.ends_with('\\') {
        return Err((
            "C backslash continuation inside framed lane is forbidden".to_string(),
            FmtTier::Tier2ReportOnly,
        ));
    }
    let code_len = code_trimmed.len();
    let max_code = marker.max_code_cols_for_pillar(profile.pillar_idx);
    if code_len > max_code {
        let over = code_len - max_code;
        return Err((
            format!(
                "Zone4:GutterCut: active code is {code_len}/{max_code} cols (+{over} over) \
                 -- cuts into OmniCode hotlink gutter; stop and rethink line structure"
            ),
            FmtTier::Tier2ReportOnly,
        ));
    }
    if code_len > MAX_LINE_COLS {
        let over = code_len - MAX_LINE_COLS;
        return Err((
            format!(
                "Zone3:Refactor: active code is {code_len}/{MAX_LINE_COLS} cols (+{over} over) \
                 -- lies in 101..max refactor/optimize zone; simplify before auto-format"
            ),
            FmtTier::Tier2ReportOnly,
        ));
    }
    let target_left_len = profile.pillar_idx + 2 - marker_str.len();
    let gutter = normalize_gutter(gutter_raw, profile.gutter_width)
        .map_err(|e| (e, FmtTier::Tier2ReportOnly))?;
    let pad = target_left_len - code_len;
    Ok(Some(format!(
        "{code_trimmed}{}{marker_str}{gutter}||",
        " ".repeat(pad)
    )))
}

/// Adjusts an interior `mid` slice of a Z=0 or Z=+1 solid/notched border line.
fn repair_solid_border_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    if !(work.starts_with(" +---")
        || work.starts_with(" +--[")
        || work.starts_with(" +===")
        || work.starts_with(" +-"))
    {
        return None;
    }
    let target_rail = target_mid - 1;
    let body = work.strip_suffix('+')?;
    let (prefix_core, notch_suffix, fill_char) = if let Some(b) = body.strip_suffix("====")
        && b.ends_with('-')
    {
        (b.trim_end_matches('-'), "====", '-')
    } else if body.starts_with(" +===") {
        (body.trim_end_matches('='), "", '=')
    } else {
        (body.trim_end_matches('-'), "", '-')
    };
    let fixed_len = prefix_core.len() + notch_suffix.len() + 1;
    if fixed_len > target_rail {
        return None;
    }
    let fill_count = target_rail - fixed_len;
    let mut out = String::with_capacity(target_mid);
    out.push_str(prefix_core);
    for _ in 0..fill_count {
        out.push(fill_char);
    }
    out.push_str(notch_suffix);
    out.push('+');
    out.push(' ');
    Some(out)
}

/// Adjusts an interior `mid` slice of a Z=-1 `- ` sanctuary border line.
fn repair_recessed_border_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    if !(work.starts_with("   + -") && work.ends_with('+')) {
        return None;
    }
    let target_rail = target_mid - 1;
    let body = work.strip_suffix('+')?;
    let stripped = body.trim_end_matches(['-', ' ']);
    if stripped.len() + 1 >= target_rail {
        return None;
    }
    let mut out = String::with_capacity(target_mid);
    out.push_str(stripped);
    while out.len() + 2 < target_rail {
        out.push_str(" -");
    }
    while out.len() < target_rail - 1 {
        out.push(' ');
    }
    out.push('+');
    out.push(' ');
    (out.len() == target_mid).then_some(out)
}

/// Adjusts an interior ` | ---[ X.Y.Z: Title ]---...--- |` 3-level subsection row cleanly.
fn repair_subsection_divider_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    let inner = work.strip_prefix(" |")?.strip_suffix('|')?;
    let trimmed = inner.trim_start();
    if !trimmed.starts_with("---[") {
        return None;
    }
    let close_rel = inner.find(']')?;
    let tail = &inner[close_rel + 1..];
    if !tail.contains('-') || !tail.bytes().all(|b| b == b'-' || b == b' ') {
        return None;
    }
    let target_rail = target_mid - 1;
    let prefix = format!(" |{}", &inner[..=close_rel]);
    if prefix.len() + 2 >= target_rail {
        return None;
    }
    let fill_count = target_rail - 2 - prefix.len();
    let mut out = String::with_capacity(target_mid);
    out.push_str(&prefix);
    for _ in 0..fill_count {
        out.push('-');
    }
    out.push_str(" | ");
    (out.len() == target_mid).then_some(out)
}

/// Adjusts an interior ` | - - ... - |` unlabeled OR labeled ` | - - [ Group ... ] - - ... |`
/// dashed sub-divider row cleanly in Tier 1.
fn repair_dashed_divider_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    let inner = work.strip_prefix(" |")?.strip_suffix('|')?;
    let target_rail = target_mid - 1;
    if inner.contains('-') && inner.bytes().all(|b| b == b'-' || b == b' ') {
        let mut out = String::with_capacity(target_mid);
        out.push_str(" | ");
        while out.len() + 2 < target_rail {
            out.push_str("- ");
        }
        while out.len() + 1 < target_rail {
            out.push(' ');
        }
        out.push('|');
        out.push(' ');
        return (out.len() == target_mid).then_some(out);
    }
    let trimmed = inner.trim_start();
    if trimmed.starts_with("- - [")
        && let Some(close_rel) = inner.find(']')
    {
        let tail = &inner[close_rel + 1..];
        if tail.bytes().all(|b| b == b'-' || b == b' ') {
            let prefix = format!(" |{}", &inner[..=close_rel]);
            if prefix.len() + 3 >= target_rail {
                return None;
            }
            let mut out = String::with_capacity(target_mid);
            out.push_str(&prefix);
            while out.len() + 4 < target_rail {
                out.push_str(" -");
            }
            while out.len() + 1 < target_rail {
                out.push(' ');
            }
            out.push('|');
            out.push(' ');
            return (out.len() == target_mid).then_some(out);
        }
    }
    None
}

/// Adjusts a bordered box content row (` | ... |` or `   : ... :`) cleanly.
fn repair_bordered_content_mid(
    mid: &str,
    border: char,
    target_mid: usize,
) -> Result<Option<String>, (String, FmtTier)> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    let Some(before_border) = work.strip_suffix(border) else {
        return Ok(None);
    };
    let trimmed_left = before_border.trim_end();
    if trimmed_left.is_empty() {
        return Ok(None);
    }
    let content_budget = target_mid - 2;
    if trimmed_left.len() > content_budget {
        let over = trimmed_left.len() - content_budget;
        return Err((
            format!(
                "inner box content is {}/{content_budget} cols (+{over} over) \
                 -- collides with inner right border rail",
                trimmed_left.len()
            ),
            FmtTier::Tier2ReportOnly,
        ));
    }
    let pad = content_budget - trimmed_left.len();
    Ok(Some(format!("{trimmed_left}{}{border} ", " ".repeat(pad))))
}

/// Adjusts Block header banners (` BLOCK ...`, ` Level 2 ...`, etc.).
fn repair_banner_mid(mid: &str, target_mid: usize) -> Option<String> {
    let is_banner_text = mid.starts_with(" BLOCK ")
        || mid.starts_with(" Level 2 ")
        || mid.starts_with(" Chambers:")
        || mid.starts_with(" Chambers ")
        || mid.starts_with(" Cogs:")
        || mid.starts_with(" Route ")
        || mid.starts_with(" Org Map:")
        || mid.starts_with(" AUDIT -->");
    if !is_banner_text {
        return None;
    }
    let clean = mid.trim_end();
    let trail_len = mid.len() - clean.len();
    if mid.len() < target_mid {
        if trail_len <= 1
            && let Some(idx) = mid.rfind(" | [Z:")
            && mid[..idx].ends_with(' ')
        {
            let left = mid[..idx].trim_end();
            let right = mid[idx + 1..].trim_end();
            let keep_trail = trail_len.max(1);
            let target_right_end = target_mid.saturating_sub(keep_trail);
            if left.len() + right.len() < target_right_end {
                let pad = target_right_end - left.len() - right.len();
                return Some(format!(
                    "{left}{}{right}{}",
                    " ".repeat(pad),
                    " ".repeat(keep_trail)
                ));
            }
            return None;
        }
        return Some(format!("{mid}{}", " ".repeat(target_mid - mid.len())));
    }
    if clean.len() < target_mid {
        return Some(format!("{clean}{}", " ".repeat(target_mid - clean.len())));
    }
    if let Some(idx) = mid.rfind(" | [Z:")
        && mid[..idx].ends_with(' ')
    {
        let left = mid[..idx].trim_end();
        let right = mid[idx + 1..].trim_end();
        let target_right_end = target_mid - 1;
        if left.len() + right.len() < target_right_end {
            let pad = target_right_end - left.len() - right.len();
            return Some(format!("{left}{}{right} ", " ".repeat(pad)));
        }
    }
    None
}

/// Repairs Pattern 3 Sovereign hull interior rows (`<prefix>|| ... ||<gutter>||`).
fn try_repair_hull_interior(
    line: &str,
    profile: &FmtTemplateProfile,
) -> Result<Option<String>, (String, FmtTier)> {
    let (prefix, rest) = split_comment_prefix(line);
    let Some(after_left) = rest.strip_prefix("||") else {
        return Ok(None);
    };
    let Some(without_right_wall) = after_left.strip_suffix("||") else {
        return Ok(None);
    };
    let Some(pillar_rel) = without_right_wall.rfind("||") else {
        return Ok(None);
    };
    let mid_inner = &without_right_wall[..pillar_rel];
    let gutter_raw = &without_right_wall[pillar_rel + 2..];
    let outer_gutter = normalize_gutter(gutter_raw, profile.gutter_width)
        .map_err(|e| (e, FmtTier::Tier2ReportOnly))?;
    let target_mid = profile.pillar_idx - prefix.len() - 2;

    let repaired_mid = if mid_inner.trim().is_empty() {
        " ".repeat(target_mid)
    } else if let Some(s) = repair_solid_border_mid(mid_inner, target_mid) {
        s
    } else if let Some(s) = repair_recessed_border_mid(mid_inner, target_mid) {
        s
    } else if let Some(s) = repair_subsection_divider_mid(mid_inner, target_mid) {
        s
    } else if let Some(s) = repair_dashed_divider_mid(mid_inner, target_mid) {
        s
    } else if mid_inner.trim_start().starts_with(':') && mid_inner.trim_end().ends_with(':') {
        match repair_bordered_content_mid(mid_inner, ':', target_mid)? {
            Some(s) => s,
            None => {
                return Err((
                    "unrecognized sanctuary box line in Tier 1".to_string(),
                    FmtTier::Tier2ReportOnly,
                ));
            }
        }
    } else if mid_inner.trim_start().starts_with('|') && mid_inner.trim_end().ends_with('|') {
        match repair_bordered_content_mid(mid_inner, '|', target_mid)? {
            Some(s) => s,
            None => {
                return Err((
                    "unrecognized inner box content row in Tier 1".to_string(),
                    FmtTier::Tier2ReportOnly,
                ));
            }
        }
    } else if let Some(s) = repair_banner_mid(mid_inner, target_mid) {
        s
    } else {
        return Err((
            "unrecognized drifted hull interior row".to_string(),
            FmtTier::Tier2ReportOnly,
        ));
    };

    Ok(Some(format!("{prefix}||{repaired_mid}||{outer_gutter}||")))
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Template Conformance Scoring vs Untemplated Assessment
// -----------------------------------------------------------------------------

/// Returns true if `line` contains `tok` cleanly bounded outside numbers/words.
fn has_bounded_chamber_token(line: &str, tok: &str) -> bool {
    let mut start = 0usize;
    let bytes = line.as_bytes();
    while let Some(pos) = line[start..].find(tok) {
        let abs = start + pos;
        let end = abs + tok.len();
        let prev_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric() && bytes[abs - 1] != b'_';
        let next_ok =
            end == bytes.len() || !bytes[end].is_ascii_alphanumeric() && bytes[end] != b'_';
        if prev_ok && next_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

/// Checks whether a line declares `BLOCK <N>:` via classic or Option A banner.
fn has_block_marker_line(line: &str, marker: &str) -> bool {
    is_block_banner_line(line, marker)
        || (line.contains("||") && line.contains(marker))
        || line.trim_start().starts_with(&format!("// {marker}"))
        || line.trim_start().starts_with(&format!("# {marker}"))
}

/// Checks whether `line` contains compact `Z:+1`/`Z:0`/`Z:-1` or `Z=` equivalent.
fn has_z_relief_line(line: &str, z_tok: &str) -> bool {
    let eq_tok = match z_tok {
        "Z:+1" => "Z=+1",
        "Z:0" => "Z=0",
        "Z:-1" => "Z=-1",
        other => other,
    };
    contains_z_compact(line, z_tok) || line.contains(eq_tok)
}

/// Returns true when a slice of lines contains Option A hull caps or framed rails.
fn is_segment_option_a_framed(
    seg: &[&str],
    tolerance: usize,
    profile: &FmtTemplateProfile,
) -> bool {
    seg.iter().any(|&raw| {
        let t = raw.strip_suffix('\r').unwrap_or(raw);
        let wide_cap = is_hull_cap_candidate(t)
            && t.len() >= profile.room_right_idx
            && t.len() != LEGACY_VAULT_COLS;
        let framed_rail = (t.ends_with("||") || detect_framed_code_rail(t).is_some())
            && t.len().abs_diff(profile.target_cols) <= tolerance;
        wide_cap || framed_rail
    })
}

/// Computes per-line mask of Option A framed blocks vs classic `[80, 100]` blocks,
/// returning `(mask, framed_banner_block_count)` for hybrid block-by-block upgrades.
fn compute_option_a_block_mask(
    raw_lines: &[&str],
    tolerance: usize,
    profile: &FmtTemplateProfile,
) -> (Vec<bool>, usize) {
    let banners: [&str; 5] = [
        "BLOCK 1:", "BLOCK 2:", "BLOCK 3:", "BLOCK 4:", "BLOCK 5:",
    ];
    let mut segs: Vec<(usize, bool)> = Vec::new();
    for (idx, &raw) in raw_lines.iter().enumerate() {
        if !banners.iter().any(|m| is_block_banner_line(raw, m)) {
            continue;
        }
        let mut start = idx;
        if idx > 0 {
            let prev = raw_lines[idx - 1].strip_suffix('\r').unwrap_or(raw_lines[idx - 1]);
            let (_, prev_rest) = split_comment_prefix(prev);
            let is_classic_beam =
                prev_rest.len() >= 20 && prev_rest.bytes().all(|b| b == b'=');
            let is_shared_floor = idx >= 2
                && raw_lines[idx - 2]
                    .strip_suffix('\r')
                    .unwrap_or(raw_lines[idx - 2])
                    .contains("||");
            if is_classic_beam || (is_hull_cap_candidate(prev) && !is_shared_floor) {
                start = idx - 1;
            }
        }
        if segs.last().is_none_or(|&(prev_s, _)| start > prev_s) {
            segs.push((start, true));
        }
    }

    if segs.is_empty() {
        return (vec![true; raw_lines.len()], 1);
    }

    let mut mask = vec![false; raw_lines.len()];
    if segs[0].0 > 0 {
        let lead_framed =
            is_segment_option_a_framed(&raw_lines[..segs[0].0], tolerance, profile);
        for slot in &mut mask[..segs[0].0] {
            *slot = lead_framed;
        }
    }

    let mut framed_blocks = 0usize;
    for i in 0..segs.len() {
        let start = segs[i].0;
        let end = segs.get(i + 1).map_or(raw_lines.len(), |&(s, _)| s);
        let seg_lines = &raw_lines[start..end];
        let framed = is_segment_option_a_framed(seg_lines, tolerance, profile);
        if framed && segs[i].1 {
            framed_blocks += 1;
        }
        let is_ledger_stream = framed
            && seg_lines.iter().any(|l| l.trim() == "[[seals]]")
            && seg_lines.iter().any(|l| l.trim().starts_with("[groups."));
        if is_ledger_stream {
            let mut in_card = false;
            for (rel_idx, &raw) in seg_lines.iter().enumerate() {
                let t = raw.strip_suffix('\r').unwrap_or(raw);
                let wide_cap = is_hull_cap_candidate(t)
                    && t.len() >= profile.room_right_idx
                    && t.len() != LEGACY_VAULT_COLS;
                if wide_cap {
                    mask[start + rel_idx] = true;
                    if !in_card {
                        in_card = true;
                    } else {
                        let continues_inside_frame = seg_lines[rel_idx + 1..]
                            .iter()
                            .map(|l| l.strip_suffix('\r').unwrap_or(l))
                            .find(|l| !l.trim().is_empty())
                            .is_some_and(|next| next.starts_with("# || "));
                        in_card = continues_inside_frame;
                    }
                } else if in_card {
                    mask[start + rel_idx] = !t.trim().is_empty();
                }
            }
        } else {
            for slot in &mut mask[start..end] {
                *slot = framed;
            }
        }
    }

    (mask, framed_blocks)
}

/// Computes `TemplateAlignment` comparing file lines against `profile` goal.
#[allow(clippy::too_many_arguments)]
fn assess_template_alignment(
    raw_lines: &[&str],
    skipped_legacy: bool,
    changed: bool,
    diagnostics: &[FmtDiagnostic],
    profile: &FmtTemplateProfile,
    line_counts: (usize, usize),
    framed_blocks: usize,
    zone_metrics: ColumnZoneMetrics,
) -> TemplateAlignment {
    let (aligned_lines, framed_lines) = line_counts;
    let mut present_mask = 0u8;
    let mut blocks_matched = 0usize;
    let mut missing_landmarks = Vec::new();
    if skipped_legacy {
        missing_landmarks.push(format!("Option A {}-col hull", profile.target_cols));
    }
    for (idx, b) in profile.block_markers.iter().enumerate() {
        if raw_lines.iter().any(|l| has_block_marker_line(l, b)) {
            blocks_matched += 1;
            if idx < 5 {
                present_mask |= 1u8 << idx;
            }
        }
    }
    let is_block_fragment = !skipped_legacy && present_mask != 0 && present_mask != 0x1F;
    let has_blk = |b_num: usize| -> bool {
        !is_block_fragment
            || ((1..=5).contains(&b_num) && (present_mask & (1u8 << (b_num - 1))) != 0)
    };
    let blocks_expected = if is_block_fragment {
        blocks_matched
    } else {
        for (idx, b) in profile.block_markers.iter().enumerate() {
            if idx < 5 && (present_mask & (1u8 << idx)) == 0 {
                missing_landmarks.push(b.trim_end_matches(':').to_string());
            }
        }
        profile.block_markers.len()
    };

    let expected_chambers: Vec<&String> = profile
        .bedrock_chambers
        .iter()
        .filter(|ch| {
            let b_num = match ch.as_bytes().first().copied() {
                Some(b'M') => 1,
                Some(b'O') => 2,
                Some(b'B') => 3,
                Some(b'A') => 4,
                Some(b'C') => 5,
                _ => 0,
            };
            b_num == 0 || has_blk(b_num)
        })
        .collect();
    let mut bedrock_chambers_matched = 0usize;
    let mut missing_chambers_list = Vec::new();
    for ch in &expected_chambers {
        if raw_lines.iter().any(|l| has_bounded_chamber_token(l, ch)) {
            bedrock_chambers_matched += 1;
        } else {
            missing_chambers_list.push((*ch).clone());
        }
    }
    if !missing_chambers_list.is_empty() {
        if missing_chambers_list.len() <= 10 {
            missing_landmarks.extend(missing_chambers_list);
        } else {
            missing_landmarks.push(format!("chambers(-{})", missing_chambers_list.len()));
        }
    }

    let rules = RuleSet::builtin_rev5();
    let std_tags: BTreeSet<&str> = rules.all_standard_metadata_tags().into_iter().collect();
    let mut found_block1_tags: BTreeSet<String> = BTreeSet::new();
    if has_blk(1) {
        for l in raw_lines {
            if has_block_marker_line(l, "BLOCK 2:") {
                break;
            }
            if let Some(key) = extract_block1_at_tag_key(l, profile.target_cols) {
                found_block1_tags.insert(key);
            }
        }
    }
    let expected_tags: &[String] = if has_blk(1) {
        &profile.bedrock_tags
    } else {
        &[]
    };
    let mut bedrock_tags_matched = 0usize;
    let mut missing_tags = Vec::new();
    for tag in expected_tags {
        if found_block1_tags.contains(tag.as_str()) {
            bedrock_tags_matched += 1;
        } else {
            missing_tags.push(format!("@{tag}"));
        }
    }
    if !missing_tags.is_empty() {
        if missing_tags.len() <= 6 {
            missing_landmarks.extend(missing_tags);
        } else {
            missing_landmarks.push(format!("tags(-{})", missing_tags.len()));
        }
    }
    let ext_tags_count = found_block1_tags
        .iter()
        .filter(|k| !std_tags.contains(k.as_str()) && k.as_str() != "metadata_contract")
        .count();
    let ext_chambers_count = extract_chamber_tokens(raw_lines.iter().copied())
        .into_iter()
        .filter(|tok| !is_bedrock_chamber(tok))
        .count();

    let expected_flows: Vec<&String> = profile
        .bedrock_flow_markers
        .iter()
        .filter(|f| match f.as_str() {
            "METADATA --> OPENING" => has_blk(1),
            "OPENING --> BODY" => has_blk(2),
            "BODY --> AUDIT" => has_blk(3),
            "AUDIT --> CLOSING" => has_blk(4) || has_blk(5),
            _ => true,
        })
        .collect();
    let mut flow_matched = 0usize;
    for f in &expected_flows {
        if raw_lines.iter().any(|l| l.contains(f.as_str())) {
            flow_matched += 1;
        } else {
            missing_landmarks.push((*f).clone());
        }
    }

    let expected_contracts: Vec<&String> = profile
        .contract_markers
        .iter()
        .filter(|c| match c.as_str() {
            "@metadata_contract" | "@scripture_seal" => has_blk(1),
            "@intake_posture" => has_blk(2),
            "@body_contract" => has_blk(3),
            "@audit_contract" => has_blk(4),
            "@closing_contract" | "@scripture_third_key" | "@scripture_web_echo" => has_blk(5),
            _ => true,
        })
        .collect();
    let mut contracts_matched = 0usize;
    for c in &expected_contracts {
        if raw_lines.iter().any(|l| has_contract_marker_line(l, c)) {
            contracts_matched += 1;
        } else {
            missing_landmarks.push((*c).clone());
        }
    }

    let z_relief_matched = profile
        .z_relief_markers
        .iter()
        .filter(|z| raw_lines.iter().any(|l| has_z_relief_line(l, z)))
        .count();

    let expects_exec_here = profile.expects_exec_port && has_blk(5);
    let has_exec_port = raw_lines
        .iter()
        .any(|l| l.contains("C.1") && l.contains("[EXEC]"));
    if expects_exec_here && !has_exec_port {
        missing_landmarks.push("C.1 [EXEC]".to_string());
    }

    let geometry_pct = if skipped_legacy || framed_lines == 0 {
        0u8
    } else {
        ((aligned_lines * 100) / framed_lines).min(100) as u8
    };

    let matched_landmarks = blocks_matched
        + bedrock_chambers_matched
        + bedrock_tags_matched
        + flow_matched
        + contracts_matched
        + z_relief_matched
        + usize::from(expects_exec_here && has_exec_port);
    let expected_landmarks = blocks_expected
        + expected_chambers.len()
        + expected_tags.len()
        + expected_flows.len()
        + expected_contracts.len()
        + profile.z_relief_markers.len()
        + usize::from(expects_exec_here);

    let structure_pct = (matched_landmarks * 100)
        .checked_div(expected_landmarks)
        .map_or(100, |v| v.min(100)) as u8;

    let alignment_pct = if skipped_legacy {
        if structure_pct == 0 {
            0
        } else {
            ((usize::from(structure_pct) * 40) / 100).clamp(1, 100) as u8
        }
    } else {
        ((usize::from(geometry_pct) * 60 + usize::from(structure_pct) * 40) / 100).min(100) as u8
    };

    let has_140_cap = raw_lines.iter().any(|l| {
        let t = l.strip_suffix('\r').unwrap_or(l);
        is_hull_cap_candidate(t) && t.len() == LEGACY_VAULT_COLS
    });

    let posture = if skipped_legacy {
        if blocks_matched > 0 || has_140_cap {
            TemplatePosture::UntemplatedClassic
        } else {
            TemplatePosture::UntemplatedRaw
        }
    } else if !diagnostics.is_empty() {
        TemplatePosture::DriftedTemplate
    } else if changed {
        TemplatePosture::NearTemplate
    } else if blocks_matched == profile.block_markers.len()
        && framed_blocks >= profile.block_markers.len()
    {
        TemplatePosture::OnTemplate
    } else {
        TemplatePosture::OnTemplateFragment
    };

    TemplateAlignment {
        family: profile.family,
        source: profile.source.clone(),
        posture,
        target_cols: profile.target_cols,
        target_pillar_idx: profile.pillar_idx,
        blocks_matched,
        blocks_expected,
        chambers_matched: bedrock_chambers_matched,
        chambers_expected: expected_chambers.len(),
        bedrock_chambers_matched,
        bedrock_chambers_expected: expected_chambers.len(),
        bedrock_tags_matched,
        bedrock_tags_expected: expected_tags.len(),
        ext_tags_count,
        ext_chambers_count,
        contracts_matched,
        contracts_expected: expected_contracts.len(),
        z_relief_matched,
        z_relief_expected: profile.z_relief_markers.len(),
        has_exec_port,
        aligned_lines,
        framed_lines,
        geometry_pct,
        structure_pct,
        alignment_pct,
        zone_metrics,
        missing_landmarks,
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.4: Public Buffer & File Formatting Engines
// -----------------------------------------------------------------------------

/// Safely formats an in-memory Option A buffer using an explicit loaded
/// [`FmtTemplateProfile`] and hull-cap pillar-junction toggle.
pub fn format_option_a_content_with_options(
    text: &str,
    tolerance: usize,
    profile: &FmtTemplateProfile,
    enforce_cap_junction: bool,
) -> FmtFileResult {
    let mut res = FmtFileResult::default();
    if text.is_empty() {
        res.alignment = assess_template_alignment(
            &[],
            true,
            false,
            &[],
            profile,
            (0, 0),
            0,
            ColumnZoneMetrics::default(),
        );
        return res;
    }

    let ends_with_lf = text.ends_with('\n');
    let body = text.strip_suffix('\n').unwrap_or(text);
    let raw_lines: Vec<&str> = body.split('\n').collect();

    if should_skip_as_legacy(&raw_lines, tolerance, profile) {
        res.formatted = text.to_string();
        res.skipped_legacy = true;
        let framed = raw_lines
            .iter()
            .filter(|l| {
                let t = l.strip_suffix('\r').unwrap_or(l).trim();
                !t.is_empty() && !(t.starts_with("#endif") && !t.contains("||"))
            })
            .count();
        res.alignment = assess_template_alignment(
            &raw_lines,
            true,
            false,
            &[],
            profile,
            (0, framed),
            0,
            ColumnZoneMetrics::default(),
        );
        return res;
    }

    let (opt_a_mask, framed_blocks) = compute_option_a_block_mask(&raw_lines, tolerance, profile);
    let mut out_lines = Vec::with_capacity(raw_lines.len());
    let mut aligned_lines = 0usize;
    let mut framed_lines = 0usize;
    let mut zone_metrics = ColumnZoneMetrics::default();
    let mut in_tier3_multiline_principle = false;
    let allow_doc_win = matches!(
        profile.family,
        TemplateFamily::C
            | TemplateFamily::CSubOrchestrator
            | TemplateFamily::Rust
            | TemplateFamily::Go
    );
    let mut in_multiline_doc = false;

    for (idx, &raw_line) in raw_lines.iter().enumerate() {
        let line_no = idx + 1;
        let had_cr = raw_line.ends_with('\r');
        let line = match raw_line.strip_suffix('\r') {
            Some(stripped) => {
                res.crlf_normalized += 1;
                res.changed = true;
                stripped
            }
            None => raw_line,
        };

        let trimmed = line.trim();
        if trimmed.is_empty() || (trimmed.starts_with("#endif") && !line.contains("||")) {
            out_lines.push(line.to_string());
            continue;
        }
        if !opt_a_mask[idx] {
            if !line.is_ascii() {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier: FmtTier::Tier3Locked,
                    message: "non-ASCII byte(s) refuse auto-formatting".to_string(),
                });
            }
            out_lines.push(line.to_string());
            continue;
        }
        framed_lines += 1;

        if !line.is_ascii() {
            res.diagnostics.push(FmtDiagnostic {
                line: line_no,
                tier: FmtTier::Tier3Locked,
                message: "non-ASCII byte(s) refuse auto-formatting".to_string(),
            });
            out_lines.push(line.to_string());
            continue;
        }

        if matches!(
            profile.family,
            TemplateFamily::Makefile | TemplateFamily::MakefileForwarder
        ) && line.contains('\t')
        {
            res.diagnostics.push(FmtDiagnostic {
                line: line_no,
                tier: FmtTier::Tier2ReportOnly,
                message: "literal TAB (0x09) forbidden in Option A Makefile; use .RECIPEPREFIX := >"
                    .to_string(),
            });
            out_lines.push(line.to_string());
            continue;
        }

        if allow_doc_win
            && !in_multiline_doc
            && crate::auditors::metadata::is_multiline_doc_window_open(line)
        {
            in_multiline_doc = true;
            let trimmed_end = line.trim_end();
            if trimmed_end.len() > MAX_LINE_COLS {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier: FmtTier::Tier2ReportOnly,
                    message: format!(
                        "Multi-line docstring open line is {}/{MAX_LINE_COLS} cols",
                        trimmed_end.len()
                    ),
                });
                out_lines.push(line.to_string());
            } else if trimmed_end.len() < line.len() {
                res.changed = true;
                res.lines_fixed += 1;
                res.diffs.push(FmtLineDiff {
                    line: line_no,
                    before: line.to_string(),
                    after: trimmed_end.to_string(),
                });
                out_lines.push(trimmed_end.to_string());
            } else {
                if !had_cr {
                    aligned_lines += 1;
                }
                zone_metrics.record(if line.len() <= BANNER_COLS {
                    ColumnZone::Golden
                } else {
                    ColumnZone::RiskyValid
                });
                out_lines.push(line.to_string());
            }
            continue;
        }

        if in_multiline_doc {
            if line.contains("*/") {
                in_multiline_doc = false;
            } else if line.contains("||") || line.trim_start().starts_with("//") {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier: FmtTier::Tier2ReportOnly,
                    message: "Unclosed multi-line docstring window collided with frame border"
                        .to_string(),
                });
                in_multiline_doc = false;
                out_lines.push(line.to_string());
                continue;
            } else {
                let trimmed_end = line.trim_end();
                if trimmed_end.len() > MAX_LINE_COLS {
                    res.diagnostics.push(FmtDiagnostic {
                        line: line_no,
                        tier: FmtTier::Tier2ReportOnly,
                        message: format!(
                            "Multi-line docstring line is {}/{MAX_LINE_COLS} cols",
                            trimmed_end.len()
                        ),
                    });
                    out_lines.push(line.to_string());
                } else if !trimmed_end.trim_start().starts_with('*') {
                    res.diagnostics.push(FmtDiagnostic {
                        line: line_no,
                        tier: FmtTier::Tier2ReportOnly,
                        message: "Multi-line docstring interior line must start with '*'"
                            .to_string(),
                    });
                    out_lines.push(line.to_string());
                } else if trimmed_end.len() < line.len() {
                    res.changed = true;
                    res.lines_fixed += 1;
                    res.diffs.push(FmtLineDiff {
                        line: line_no,
                        before: line.to_string(),
                        after: trimmed_end.to_string(),
                    });
                    out_lines.push(trimmed_end.to_string());
                } else {
                    if !had_cr {
                        aligned_lines += 1;
                    }
                    zone_metrics.record(if line.len() <= BANNER_COLS {
                        ColumnZone::Golden
                    } else {
                        ColumnZone::RiskyValid
                    });
                    out_lines.push(line.to_string());
                }
                continue;
            }
        }

        if let Some((left, marker, _)) = detect_framed_code_rail(line) {
            let eff_len = if line.len() > profile.target_cols {
                line.len()
            } else {
                profile.target_cols
            };
            zone_metrics.record(classify_framed_code_zone(
                left.trim_end().len(),
                eff_len,
                marker,
                profile.target_cols,
            ));
        } else if line.len() > profile.target_cols && !is_tier3_immutable_line(line) {
            zone_metrics.record(ColumnZone::HullOverflow);
        }

        if line.contains("@principle") {
            in_tier3_multiline_principle = true;
        } else if is_block_banner_line(line, "BLOCK 2:")
            || line.contains("@scripture_seal")
            || line.contains("+ - -")
        {
            in_tier3_multiline_principle = false;
        }

        if is_tier3_immutable_line(line) || in_tier3_multiline_principle {
            if is_clean_option_a_line(line, profile, enforce_cap_junction) {
                if !had_cr {
                    aligned_lines += 1;
                }
            } else {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier: FmtTier::Tier3Locked,
                    message: "Tier 3 immutable scripture/seal line drifted; manual repair needed"
                        .to_string(),
                });
            }
            out_lines.push(line.to_string());
            continue;
        }

        if is_clean_option_a_line(line, profile, enforce_cap_junction) {
            if let Err((msg, tier)) = check_or_repair_active_line(line, profile) {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier,
                    message: msg,
                });
            } else if !had_cr {
                aligned_lines += 1;
            }
            out_lines.push(line.to_string());
            continue;
        }

        let within_tol = line.len().abs_diff(profile.target_cols) <= tolerance;
        let repaired = if detect_framed_code_rail(line).is_some() {
            match check_or_repair_active_line(line, profile) {
                Ok(Some(fixed)) => Ok(fixed),
                Ok(None) => Err((
                    "unrecognized framed code rail".to_string(),
                    FmtTier::Tier2ReportOnly,
                )),
                Err(e) => Err(e),
            }
        } else {
            match try_repair_hull_cap(line, profile, enforce_cap_junction) {
                Ok(Some(fixed)) => Ok(fixed),
                Err((msg, tier)) if within_tol || msg.contains("collides") => Err((msg, tier)),
                Err(_) | Ok(None) => match try_repair_hull_interior(line, profile) {
                    Ok(Some(fixed)) => Ok(fixed),
                    Err((msg, tier))
                        if within_tol || msg != "unrecognized drifted hull interior row" =>
                    {
                        Err((msg, tier))
                    }
                    _ if !within_tol => Err((
                        format!(
                            "line length {} drifts beyond tolerance (+/-{tolerance} around {})",
                            line.len(),
                            profile.target_cols
                        ),
                        FmtTier::Tier2ReportOnly,
                    )),
                    Ok(None) | Err(_) => Err((
                        "drifted Option A line does not match safe Tier 1 geometry".to_string(),
                        FmtTier::Tier2ReportOnly,
                    )),
                },
            }
        };

        match repaired {
            Ok(after) if after == line => out_lines.push(line.to_string()),
            Ok(after) => {
                res.changed = true;
                res.lines_fixed += 1;
                res.diffs.push(FmtLineDiff {
                    line: line_no,
                    before: line.to_string(),
                    after: after.clone(),
                });
                out_lines.push(after);
            }
            Err((msg, tier)) => {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier,
                    message: msg,
                });
                out_lines.push(line.to_string());
            }
        }
    }
    if in_multiline_doc {
        res.diagnostics.push(FmtDiagnostic {
            line: raw_lines.len(),
            tier: FmtTier::Tier2ReportOnly,
            message: "Unclosed multi-line docstring window at EOF".to_string(),
        });
    }

    res.formatted = out_lines.join("\n");
    if ends_with_lf {
        res.formatted.push('\n');
    }
    res.alignment = assess_template_alignment(
        &raw_lines,
        false,
        res.changed,
        &res.diagnostics,
        profile,
        (aligned_lines, framed_lines),
        framed_blocks,
        zone_metrics,
    );
    res
}

/// Safely formats an in-memory Option A buffer against an explicit loaded
/// [`FmtTemplateProfile`], enforcing commented hull-cap pillar junctions.
pub fn format_option_a_content_with_profile(
    text: &str,
    tolerance: usize,
    profile: &FmtTemplateProfile,
) -> FmtFileResult {
    format_option_a_content_with_options(text, tolerance, profile, true)
}

/// Formats an Option A buffer using `path`'s extension to select cap-junction rules.
pub fn format_option_a_content_for_path(
    path: &Path,
    text: &str,
    tolerance: usize,
    profile: &FmtTemplateProfile,
) -> FmtFileResult {
    format_option_a_content_with_options(
        text,
        tolerance,
        profile,
        should_enforce_cap_junction(path),
    )
}

/// Safely formats an in-memory Option A buffer using the embedded Rust template
/// goal, skipping untemplated `[80, 100]` and `140`-col legacy files cleanly.
pub fn format_option_a_content(text: &str, tolerance: usize) -> FmtFileResult {
    match FmtTemplateSet::load_embedded() {
        Ok(set) => format_option_a_content_with_profile(text, tolerance, &set.rust),
        Err(msg) => FmtFileResult {
            formatted: text.to_string(),
            diagnostics: vec![FmtDiagnostic {
                line: 1,
                tier: FmtTier::Tier2ReportOnly,
                message: msg,
            }],
            ..Default::default()
        },
    }
}

/// Runs `omnicheck fmt` on one file using a loaded [`FmtTemplateSet`] and emits
/// template-alignment telemetry, diffs, or atomic Tier 1 writes safely.
pub fn format_option_a_file_with_templates(
    path: &Path,
    mode: FmtMode,
    tolerance: usize,
    templates: &FmtTemplateSet,
    report: &mut CheckReport,
    out: &mut impl Write,
) -> FmtFileResult {
    report.items_checked += 1;
    let raw_bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            report.push_error(path, None, format!("Failed to read file: {e}"));
            return FmtFileResult::default();
        }
    };
    let text = match String::from_utf8(raw_bytes) {
        Ok(s) => s,
        Err(_) => {
            report.push_error(
                path,
                None,
                "Tier3:Locked non-UTF-8/non-ASCII bytes refuse auto-formatting",
            );
            return FmtFileResult {
                diagnostics: vec![FmtDiagnostic {
                    line: 1,
                    tier: FmtTier::Tier3Locked,
                    message: "non-UTF-8 bytes refuse auto-formatting".to_string(),
                }],
                ..Default::default()
            };
        }
    };

    let profile = templates.profile_for_path_and_text(path, &text);
    let res = format_option_a_content_for_path(path, &text, tolerance, profile);
    report.push_trace("fmt", path, res.alignment.summary_line());
    if res.skipped_legacy {
        return res;
    }

    let has_tier3 = res
        .diagnostics
        .iter()
        .any(|d| d.tier == FmtTier::Tier3Locked);

    match mode {
        FmtMode::Check => {
            if res.crlf_normalized > 0 {
                report.push_error(
                    path,
                    None,
                    format!(
                        "{} CRLF line ending(s) need LF normalization (run --write)",
                        res.crlf_normalized
                    ),
                );
            }
            for diff in &res.diffs {
                report.push_error(
                    path,
                    Some(diff.line),
                    format!(
                        "Option A spacing drift ({} -> {} cols; fixable via --write)",
                        diff.before.len(),
                        diff.after.len()
                    ),
                );
            }
            for diag in &res.diagnostics {
                report.push_error(
                    path,
                    Some(diag.line),
                    format!("{}: {}", diag.tier, diag.message),
                );
            }
        }
        FmtMode::Diff => {
            for diff in &res.diffs {
                let _ = writeln!(
                    out,
                    "--- {}:{}\n- {}\n+ {}",
                    path.display(),
                    diff.line,
                    diff.before,
                    diff.after
                );
                report.push_error(
                    path,
                    Some(diff.line),
                    "Option A spacing diff pending (--write to apply)",
                );
            }
            if res.crlf_normalized > 0 && res.diffs.is_empty() {
                report.push_error(
                    path,
                    None,
                    format!(
                        "{} CRLF ending(s) pending LF normalization (--write)",
                        res.crlf_normalized
                    ),
                );
            }
            for diag in &res.diagnostics {
                report.push_error(
                    path,
                    Some(diag.line),
                    format!("{}: {}", diag.tier, diag.message),
                );
            }
        }
        FmtMode::Write => {
            if has_tier3 {
                report.push_error(
                    path,
                    None,
                    "Refused --write: Tier 3 immutable lock error present; file untouched",
                );
                for diag in &res.diagnostics {
                    report.push_error(
                        path,
                        Some(diag.line),
                        format!("{}: {}", diag.tier, diag.message),
                    );
                }
                return res;
            }
            if res.changed {
                if let Err(e) = fs::write(path, res.formatted.as_bytes()) {
                    report.push_error(path, None, format!("Failed to write formatted file: {e}"));
                    return res;
                }
                report.notes.push(format!(
                    "Formatted {}: {} line(s) repaired, {} CRLF normalized [{}]",
                    path.display(),
                    res.lines_fixed,
                    res.crlf_normalized,
                    res.alignment.family.as_str()
                ));
            }
            for diag in &res.diagnostics {
                report.push_error(
                    path,
                    Some(diag.line),
                    format!("{}: {}", diag.tier, diag.message),
                );
            }
        }
    }

    res
}

/// Runs `omnicheck fmt` on one file resolving default disk/embedded templates.
pub fn format_option_a_file(
    path: &Path,
    mode: FmtMode,
    tolerance: usize,
    report: &mut CheckReport,
    out: &mut impl Write,
) -> FmtFileResult {
    match FmtTemplateSet::load_default() {
        Ok(set) => format_option_a_file_with_templates(path, mode, tolerance, &set, report, out),
        Err(msg) => {
            report.items_checked += 1;
            report.push_error(path, None, msg);
            FmtFileResult::default()
        }
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Live-Template Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Template-Dogfooding Formatter Self-Audit Probe
// -----------------------------------------------------------------------------

/// Joins an array of 5 template block slices with a single blank divider row.
fn concat_template_blocks(blocks: [&str; 5]) -> String {
    let mut out = String::new();
    for (idx, b) in blocks.iter().enumerate() {
        if idx > 0 && !out.ends_with("\n\n") {
            out.push('\n');
        }
        out.push_str(b.trim_end_matches('\n'));
        out.push('\n');
    }
    out
}

/// Joins 5 template blocks honoring `.tablet` monolithic stone continuity
/// (zero blank lines + deduplicating the shared inter-block T-joint cap).
fn concat_template_blocks_for_family(family: TemplateFamily, blocks: [&str; 5]) -> String {
    if family != TemplateFamily::Tablet {
        return concat_template_blocks(blocks);
    }
    let mut out = String::new();
    let mut prev_last: Option<&str> = None;
    for b in blocks {
        let trimmed = b.trim_end_matches('\n');
        let mut lines = trimmed.lines();
        if let Some(first) = lines.next() {
            if prev_last != Some(first) {
                out.push_str(first);
                out.push('\n');
            }
            let mut last = first;
            for ln in lines {
                out.push_str(ln);
                out.push('\n');
                last = ln;
            }
            prev_last = Some(last);
        }
    }
    out
}

/// Runs self-audit proving Rust, C, TOML, CMake, Go, Frame, Slate & Tablet
/// templates validate cleanly, score `OnTemplate`, restore perturbed rows,
/// enforce Tier 3, and skip legacy.
///
/// # Errors
/// Returns a static diagnostic string if any template invariant or tier check fails.
pub fn fmt_self_audit() -> Result<(), &'static str> {
    let embedded = FmtTemplateSet::load_embedded()
        .map_err(|_| "fmt self-audit failed: embedded template load failed")?;
    for (prof, expect_exec) in [
        (&embedded.rust, true),
        (&embedded.c, true),
        (&embedded.c_sub_orchestrator, true),
        (&embedded.toml, false),
        (&embedded.toml_cargo, false),
        (&embedded.toml_cargo_config, false),
        (&embedded.cmake, true),
        (&embedded.cmake_module, true),
        (&embedded.go, true),
        (&embedded.frame, false),
        (&embedded.slate, false),
        (&embedded.slate_cmake, false),
        (&embedded.tablet, false),
        (&embedded.makefile, true),
        (&embedded.makefile_forwarder, true),
    ] {
        let is_upgraded_7 = matches!(
            prof.family,
            TemplateFamily::C
                | TemplateFamily::CSubOrchestrator
                | TemplateFamily::Toml
                | TemplateFamily::TomlCargo
                | TemplateFamily::TomlCargoConfig
                | TemplateFamily::Cmake
                | TemplateFamily::CmakeModule
                | TemplateFamily::Frame
                | TemplateFamily::Slate
                | TemplateFamily::SlateCmake
                | TemplateFamily::Tablet
                | TemplateFamily::Makefile
                | TemplateFamily::MakefileForwarder
        );
        let expect_contracts = if is_upgraded_7 { 7 } else { 6 };
        let tags_24_ok = !is_upgraded_7 || prof.bedrock_tags.len() == 24;
        if prof.target_cols != SOVEREIGN_VAULT_COLS
            || prof.pillar_idx != 122
            || prof.room_right_idx != 120
            || prof.gutter_width != 17
            || prof.right_cap_len != 21
            || prof.block_markers.len() != 5
            || prof.bedrock_chambers.is_empty()
            || !tags_24_ok
            || prof.bedrock_flow_markers.is_empty()
            || prof.contract_markers.len() != expect_contracts
            || prof.z_relief_markers.len() != 3
            || prof.expects_exec_port != expect_exec
        {
            return Err(
                "fmt self-audit failed: loaded template goal geometry or landmarks drifted",
            );
        }
    }

    if let Some(disk_dir) = discover_default_templates_dir() {
        let disk = FmtTemplateSet::load_from_dir(&disk_dir)
            .map_err(|_| "fmt self-audit failed: disk template load failed")?;
        if !disk.rust.same_target_shape(&embedded.rust)
            || !disk.c.same_target_shape(&embedded.c)
            || !disk
                .c_sub_orchestrator
                .same_target_shape(&embedded.c_sub_orchestrator)
            || !disk.toml.same_target_shape(&embedded.toml)
            || !disk.toml_cargo.same_target_shape(&embedded.toml_cargo)
            || !disk
                .toml_cargo_config
                .same_target_shape(&embedded.toml_cargo_config)
            || !disk.cmake.same_target_shape(&embedded.cmake)
            || !disk.cmake_module.same_target_shape(&embedded.cmake_module)
            || !disk.go.same_target_shape(&embedded.go)
            || !disk.frame.same_target_shape(&embedded.frame)
            || !disk.slate.same_target_shape(&embedded.slate)
            || !disk.slate_cmake.same_target_shape(&embedded.slate_cmake)
            || !disk.tablet.same_target_shape(&embedded.tablet)
            || !disk.makefile.same_target_shape(&embedded.makefile)
            || !disk
                .makefile_forwarder
                .same_target_shape(&embedded.makefile_forwarder)
        {
            return Err("fmt self-audit failed: disk templates diverged from embedded templates");
        }
    }

    for (prof, blocks) in [
        (&embedded.rust, EMBEDDED_RUST_BLOCKS),
        (&embedded.c, EMBEDDED_C_BLOCKS),
        (&embedded.c_sub_orchestrator, EMBEDDED_C_SUB_ORCH_BLOCKS),
        (&embedded.toml, EMBEDDED_TOML_BLOCKS),
        (&embedded.toml_cargo, EMBEDDED_TOML_CARGO_BLOCKS),
        (&embedded.toml_cargo_config, EMBEDDED_TOML_CARGO_CONFIG_BLOCKS),
        (&embedded.cmake, EMBEDDED_CMAKE_BLOCKS),
        (&embedded.cmake_module, EMBEDDED_CMAKE_MODULE_BLOCKS),
        (&embedded.go, EMBEDDED_GO_BLOCKS),
        (&embedded.frame, EMBEDDED_FRAME_BLOCKS),
        (&embedded.slate, EMBEDDED_SLATE_BLOCKS),
        (&embedded.slate_cmake, EMBEDDED_SLATE_CMAKE_BLOCKS),
        (&embedded.tablet, EMBEDDED_TABLET_BLOCKS),
        (&embedded.makefile, EMBEDDED_MAKEFILE_BLOCKS),
        (&embedded.makefile_forwarder, EMBEDDED_MAKEFILE_FORWARDER_BLOCKS),
    ] {
        let gold = concat_template_blocks_for_family(prof.family, blocks);
        let res = format_option_a_content_with_profile(&gold, DEFAULT_FMT_TOLERANCE, prof);
        if res.changed
            || !res.diagnostics.is_empty()
            || res.skipped_legacy
            || res.alignment.posture != TemplatePosture::OnTemplate
            || res.alignment.geometry_pct != 100
            || res.alignment.alignment_pct != 100
        {
            return Err(
                "fmt self-audit failed: concatenated live template did not score OnTemplate",
            );
        }
    }

    let rust_gold = concat_template_blocks(EMBEDDED_RUST_BLOCKS);
    let drifted_rust = rust_gold
        .replacen("===", "=", 1)
        .replacen(" || [Z:+1] SOVEREIGN", "  || [Z:+1] SOVEREIGN", 1)
        .replacen("---+", "-+", 1)
        .replacen(" // ==| || [PIN] NO_STD", "// ==| || [PIN] NO_STD", 1)
        .replacen(" // | || [B.1] FN_VAL", "// | || [B.1] FN_VAL", 1);
    let fixed =
        format_option_a_content_with_profile(&drifted_rust, DEFAULT_FMT_TOLERANCE, &embedded.rust);
    if fixed.formatted != rust_gold
        || fixed.lines_fixed < 3
        || !fixed.diagnostics.is_empty()
        || fixed.alignment.posture != TemplatePosture::NearTemplate
    {
        return Err("fmt self-audit failed: Tier 1 template repair did not restore Rust gold");
    }

    let cmake_gold = concat_template_blocks(EMBEDDED_CMAKE_BLOCKS);
    let drifted_cmake = cmake_gold
        .replacen("===", "=", 1)
        .replacen("---+", "-+", 1)
        .replacen(" # | || [O.1] CMAKE_MIN", "# | || [O.1] CMAKE_MIN", 1);
    let fixed_cm = format_option_a_content_with_profile(
        &drifted_cmake,
        DEFAULT_FMT_TOLERANCE,
        &embedded.cmake,
    );
    if fixed_cm.formatted != cmake_gold
        || fixed_cm.lines_fixed < 3
        || !fixed_cm.diagnostics.is_empty()
        || fixed_cm.alignment.posture != TemplatePosture::NearTemplate
    {
        return Err("fmt self-audit failed: Tier 1 template repair did not restore CMake gold");
    }

    let cmake_mod_gold = concat_template_blocks(EMBEDDED_CMAKE_MODULE_BLOCKS);
    let drifted_cm_mod = cmake_mod_gold
        .replacen("===", "=", 1)
        .replacen("---+", "-+", 1)
        .replacen(" # | || [O.1] INC_GUARD", "# | || [O.1] INC_GUARD", 1);
    let fixed_cm_mod = format_option_a_content_with_profile(
        &drifted_cm_mod,
        DEFAULT_FMT_TOLERANCE,
        &embedded.cmake_module,
    );
    if fixed_cm_mod.formatted != cmake_mod_gold
        || fixed_cm_mod.lines_fixed < 3
        || !fixed_cm_mod.diagnostics.is_empty()
        || fixed_cm_mod.alignment.posture != TemplatePosture::NearTemplate
    {
        return Err(
            "fmt self-audit failed: Tier 1 template repair did not restore CMake module gold",
        );
    }

    let seal_drifted = rust_gold.replacen("@scripture_seal OMNI-SEAL-V2:", "@scripture_seal O:", 1);
    let locked =
        format_option_a_content_with_profile(&seal_drifted, DEFAULT_FMT_TOLERANCE, &embedded.rust);
    if locked.changed
        || locked.alignment.posture != TemplatePosture::DriftedTemplate
        || !locked
            .diagnostics
            .iter()
            .any(|d| d.tier == FmtTier::Tier3Locked)
    {
        return Err("fmt self-audit failed: Tier 3 lock did not protect template seal line");
    }

    let classic = concat!(
        "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n",
        "// BLOCK 4:\n// BLOCK 5:\npub fn c() {}\n"
    );
    let classic_res =
        format_option_a_content_with_profile(classic, DEFAULT_FMT_TOLERANCE, &embedded.rust);
    if !classic_res.skipped_legacy
        || classic_res.changed
        || classic_res.alignment.posture != TemplatePosture::UntemplatedClassic
        || classic_res.alignment.blocks_matched != 5
    {
        return Err("fmt self-audit failed: classic 5-block file misclassified");
    }

    let raw_res = format_option_a_content_with_profile(
        "pub fn raw_only() {}\n",
        DEFAULT_FMT_TOLERANCE,
        &embedded.rust,
    );
    if !raw_res.skipped_legacy
        || raw_res.changed
        || raw_res.alignment.posture != TemplatePosture::UntemplatedRaw
        || raw_res.alignment.alignment_pct != 0
    {
        return Err("fmt self-audit failed: raw untemplated snippet misclassified");
    }
    Ok(())
}

// -----------------------------------------------------------------------------
// Sub-Assembly 4.2: Four-Section Ontological Unit Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;

    /// Perturbs exact line patterns drawn directly from Rust, C, TOML, and
    /// CMake templates so tests verify all 4 real template blueprints cleanly.
    fn perturb_line_once(line: &str) -> String {
        for pat in [" // ==| ||", " // | ||", " # ==| ||", " # | ||", " | ||"] {
            if let Some(pos) = line.rfind(pat) {
                return format!("{}{}", &line[..pos], &line[pos + 1..]);
            }
        }
        for pat in [
            "====",
            "----",
            " - - - ",
            "  | ||",
            "  : ||",
            "  || [Z:+1]",
            "   | [Z:",
        ] {
            if let Some(pos) = line.find(pat) {
                let drop_n = if pat == "====" || pat == " - - - " { 2 } else { 1 };
                return format!("{}{}", &line[..pos], &line[pos + drop_n..]);
            }
        }
        line.to_string()
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Live 4-Family Templates & Exact Tier 1 Repair)
    // -------------------------------------------------------------------------

    #[test]
    fn test_fmt_sec1_always_pass_template_roundtrip_and_idempotency() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates valid");

        for (blocks, prof) in [
            (EMBEDDED_RUST_BLOCKS, &set.rust),
            (EMBEDDED_C_BLOCKS, &set.c),
            (EMBEDDED_TOML_BLOCKS, &set.toml),
            (EMBEDDED_TOML_CARGO_BLOCKS, &set.toml_cargo),
            (EMBEDDED_TOML_CARGO_CONFIG_BLOCKS, &set.toml_cargo_config),
            (EMBEDDED_CMAKE_BLOCKS, &set.cmake),
            (EMBEDDED_CMAKE_MODULE_BLOCKS, &set.cmake_module),
            (EMBEDDED_GO_BLOCKS, &set.go),
            (EMBEDDED_FRAME_BLOCKS, &set.frame),
            (EMBEDDED_SLATE_BLOCKS, &set.slate),
            (EMBEDDED_SLATE_CMAKE_BLOCKS, &set.slate_cmake),
            (EMBEDDED_TABLET_BLOCKS, &set.tablet),
            (EMBEDDED_MAKEFILE_BLOCKS, &set.makefile),
            (EMBEDDED_MAKEFILE_FORWARDER_BLOCKS, &set.makefile_forwarder),
        ] {
            for block in blocks {
                let r = format_option_a_content_with_profile(block, DEFAULT_FMT_TOLERANCE, prof);
                assert!(!r.changed && r.diagnostics.is_empty() && !r.skipped_legacy);
                assert_eq!(r.alignment.posture, TemplatePosture::OnTemplateFragment);
                assert_eq!(r.alignment.geometry_pct, 100);
                assert_eq!(
                    r.alignment.alignment_pct, 100,
                    "single-block prefab ({}) missed landmarks: {:?}",
                    prof.family.as_str(),
                    r.alignment.missing_landmarks
                );
            }

            let gold = concat_template_blocks_for_family(prof.family, blocks);
            let mut mutated = Vec::new();
            let mut expected_edits = 0usize;
            for line in gold.lines() {
                let is_target = line.starts_with("// +=")
                    || line.starts_with("# +=")
                    || line.starts_with("+===")
                    || line.starts_with("// || BLOCK ")
                    || line.starts_with("# || BLOCK ")
                    || line.starts_with("|| BLOCK ")
                    || line.starts_with("// || +---[ M.1")
                    || line.starts_with("# || +---[ M.1")
                    || line.starts_with("|| +---[ M.1")
                    || line.starts_with("// || | - -")
                    || line.starts_with("# || | - -")
                    || line.starts_with("|| | - -")
                    || line.starts_with("// || | @file")
                    || line.starts_with("# || | @file")
                    || line.starts_with("|| | @file")
                    || line.starts_with("// ||   + - -")
                    || line.starts_with("# ||   + - -")
                    || line.starts_with("||   + - -")
                    || line.starts_with("// ||   :   For Everyday")
                    || line.starts_with("# ||   :   For Everyday")
                    || line.starts_with("||   :   For Everyday")
                    || line.contains("[POD] END_CF")
                    || line.contains("[B.1] FN_VAL")
                    || line.contains("[C.2] SEAL_ID")
                    || line.contains("[O.1] ID")
                    || line.contains("[O.1] CRATE_NAME")
                    || line.contains("[B.1] T0_NAME")
                    || line.contains("[B.1] FN_BIND")
                    || line.contains("[C.2] POS_1")
                    || line.contains("[C.2.1] POS_1");
                if is_target && !is_tier3_immutable_line(line) {
                    let p = perturb_line_once(line);
                    if p != line {
                        expected_edits += 1;
                    }
                    mutated.push(p);
                } else {
                    mutated.push(line.to_string());
                }
            }
            assert!(expected_edits >= 8, "expected >=8 perturbed rows");
            let crlf_input = format!("{}\r\n", mutated.join("\r\n"));
            let fixed =
                format_option_a_content_with_profile(&crlf_input, DEFAULT_FMT_TOLERANCE, prof);
            assert!(
                fixed.diagnostics.is_empty(),
                "diags ({}): {:?}",
                prof.family.as_str(),
                fixed.diagnostics
            );
            assert_eq!(fixed.alignment.posture, TemplatePosture::NearTemplate);
            assert_eq!(fixed.lines_fixed, expected_edits);
            assert_eq!(fixed.formatted, gold);

            let idem =
                format_option_a_content_with_profile(&fixed.formatted, DEFAULT_FMT_TOLERANCE, prof);
            assert!(!idem.changed);
            assert_eq!(idem.alignment.posture, TemplatePosture::OnTemplate);
            assert_eq!(idem.alignment.alignment_pct, 100);
        }
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Tier 2 Report-Only & Tier 3 Hard Locks)
    // -------------------------------------------------------------------------

    #[test]
    fn test_fmt_sec2_never_fail_tier2_and_tier3_refuse_mutation() {
        let set = FmtTemplateSet::load_embedded().unwrap();
        let cap = EMBEDDED_RUST_BLOCKS[0].lines().next().unwrap();
        let over_100 = format!(
            "const X: &str = \"{}\";  // | || [B.1] OVER      ||",
            "a".repeat(86)
        );
        let cont = format!(
            "#define BAD(x) \\{}// | || [O.3] CONT      ||",
            " ".repeat(101)
        );
        let seal = "// ||   : @scripture_seal OMNI-SEAL-V1:drifted : || [SEAL] ALGO-02  ||";
        let too_wide_drift =
            "// short line that drifts well beyond tolerance ||                 ||";
        let buf = format!("{cap}\n{over_100}\n{cont}\n{seal}\n{too_wide_drift}\n{cap}\n");

        let out = format_option_a_content_with_profile(&buf, DEFAULT_FMT_TOLERANCE, &set.c);
        assert!(!out.changed);
        assert_eq!(out.formatted, buf);
        assert_eq!(out.alignment.posture, TemplatePosture::DriftedTemplate);
        assert!(
            out.diagnostics
                .iter()
                .any(|d| d.line == 2 && d.tier == FmtTier::Tier2ReportOnly)
        );
        assert!(
            out.diagnostics
                .iter()
                .any(|d| d.line == 3 && d.tier == FmtTier::Tier2ReportOnly)
        );
        assert!(
            out.diagnostics
                .iter()
                .any(|d| d.line == 4 && d.tier == FmtTier::Tier3Locked)
        );
        assert!(
            out.diagnostics
                .iter()
                .any(|d| d.line == 5 && d.tier == FmtTier::Tier2ReportOnly)
        );
    }

    #[test]
    fn test_fmt_sec2_zone3_refactor_and_zone4_gutter_cut_never_truncate() {
        let set = FmtTemplateSet::load_embedded().unwrap();
        let cap = EMBEDDED_RUST_BLOCKS[0].lines().next().unwrap();
        let zone3_line = format!("let x: usize = 1;{}// | || [B.1] ZONE3     ||", " ".repeat(88));
        let mut zone3_chars = format!("let x = \"{}\";", "a".repeat(95));
        while zone3_chars.len() < 117 {
            zone3_chars.push(' ');
        }
        let z3 = format!("{zone3_chars}// | || [B.1] Z3_REF    ||");
        let mut z4_code = format!("let cut = \"{}\";", "b".repeat(106));
        let z4 = format!("{z4_code}// | || [B.1] Z4_CUT    ||");
        let _ = zone3_line;
        let _ = &mut z4_code;
        let buf = format!("{cap}\n{z3}\n{z4}\n{cap}\n");
        let res = format_option_a_content_with_profile(&buf, DEFAULT_FMT_TOLERANCE, &set.rust);
        assert!(!res.changed, "formatter must never truncate zone 3/4 code");
        assert_eq!(res.formatted, buf);
        assert!(
            res.diagnostics
                .iter()
                .any(|d| d.line == 2
                    && d.message.contains("Zone3:Refactor")
                    && d.message.contains("/100 cols")),
            "diags: {:?}",
            res.diagnostics
        );
        assert!(
            res.diagnostics
                .iter()
                .any(|d| d.line == 3
                    && d.message.contains("Zone4:GutterCut")
                    && d.message.contains("cols (+")),
            "diags: {:?}",
            res.diagnostics
        );
        assert!(res.alignment.zone_metrics.asymmetric_score_100() < 0);
    }

    #[test]
    fn test_fmt_sec2_smart_wide_gap_rail_box_and_tablet_auto_align() {
        let set = FmtTemplateSet::load_embedded().unwrap();
        assert_eq!(
            TemplateFamily::for_path(Path::new("x.tablet")),
            TemplateFamily::Tablet
        );
        assert_eq!(TemplateFamily::for_path(Path::new("x.omni")), TemplateFamily::Toml);
        assert_eq!(TemplateFamily::for_path(Path::new("x.tape")), TemplateFamily::Toml);

        let cap_rs = EMBEDDED_RUST_BLOCKS[0].lines().next().unwrap();
        let tight_code = "pub const X: u8 = 1; // | || [O.3] WIDE_SNAP ||";
        let tight_box = "// || | @file  short.rs | || [M.1] FILE ||";
        let buf = format!("{cap_rs}\n{tight_code}\n{tight_box}\n{cap_rs}\n");
        let rep = format_option_a_content_with_profile(&buf, DEFAULT_FMT_TOLERANCE, &set.rust);
        assert!(rep.diagnostics.is_empty(), "diags: {:?}", rep.diagnostics);
        assert!(rep.changed && rep.lines_fixed == 2);
        for line in rep.formatted.lines() {
            assert_eq!(line.len(), SOVEREIGN_VAULT_COLS);
        }

        let tab_cap = format!("+{}+", "=".repeat(141));
        let tab_box = "|| | id : short | || [O.1] ID ||";
        let tab_buf = format!("{tab_cap}\n{tab_box}\n{tab_cap}\n");
        let tab_rep =
            format_option_a_content_with_profile(&tab_buf, DEFAULT_FMT_TOLERANCE, &set.tablet);
        assert!(tab_rep.diagnostics.is_empty(), "diags: {:?}", tab_rep.diagnostics);
        assert_eq!(tab_rep.lines_fixed, 1);
        assert_eq!(tab_rep.formatted.lines().nth(1).unwrap().len(), SOVEREIGN_VAULT_COLS);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Templated vs Untemplated & Disk Parity Bounds)
    // -------------------------------------------------------------------------

    #[test]
    fn test_fmt_sec3_invariants_untemplated_vs_templated_and_parity() {
        let set = FmtTemplateSet::load_default().expect("default templates load");
        let emb = FmtTemplateSet::load_embedded().expect("embedded templates load");
        assert!(set.rust.same_target_shape(&emb.rust));
        assert!(set.c.same_target_shape(&emb.c));
        assert!(set.toml.same_target_shape(&emb.toml));
        assert!(set.toml_cargo.same_target_shape(&emb.toml_cargo));
        assert!(
            set.c_sub_orchestrator
                .same_target_shape(&emb.c_sub_orchestrator)
        );
        assert!(set.toml_cargo_config.same_target_shape(&emb.toml_cargo_config));
        assert!(set.cmake.same_target_shape(&emb.cmake));
        assert!(set.cmake_module.same_target_shape(&emb.cmake_module));
        assert!(set.go.same_target_shape(&emb.go));
        assert!(set.frame.same_target_shape(&emb.frame));
        assert!(set.slate.same_target_shape(&emb.slate));
        assert!(set.slate_cmake.same_target_shape(&emb.slate_cmake));
        assert!(set.tablet.same_target_shape(&emb.tablet));
        assert!(set.makefile.same_target_shape(&emb.makefile));
        assert!(
            set.makefile_forwarder
                .same_target_shape(&emb.makefile_forwarder)
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("Makefile")),
            TemplateFamily::Makefile
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_forwarder.mk")),
            TemplateFamily::MakefileForwarder
        );

        assert_eq!(TemplateFamily::for_path(Path::new("x.rs")), TemplateFamily::Rust);
        assert_eq!(TemplateFamily::for_path(Path::new("Cargo.toml")), TemplateFamily::TomlCargo);
        assert_eq!(
            TemplateFamily::for_path(Path::new(".cargo/config.toml")),
            TemplateFamily::TomlCargoConfig
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_cargo.toml")),
            TemplateFamily::TomlCargo
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_cargo_config.toml")),
            TemplateFamily::TomlCargoConfig
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block.toml")),
            TemplateFamily::Toml
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("body_block_cargo.toml")),
            TemplateFamily::TomlCargo
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("body_block_cargo_config.toml")),
            TemplateFamily::TomlCargoConfig
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("audit_block_cargo.toml")),
            TemplateFamily::TomlCargo
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("audit_block_cargo_config.toml")),
            TemplateFamily::TomlCargoConfig
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("closing_block_cargo.toml")),
            TemplateFamily::TomlCargo
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("closing_block_cargo_config.toml")),
            TemplateFamily::TomlCargoConfig
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("closing_block.toml")),
            TemplateFamily::Toml
        );
        assert!(emb.toml.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.toml_cargo.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.toml_cargo_config.bedrock_chambers.iter().any(|c| c == "O.0"));
        for blk in EMBEDDED_TOML_BLOCKS
            .iter()
            .chain(EMBEDDED_TOML_CARGO_BLOCKS.iter())
            .chain(EMBEDDED_TOML_CARGO_CONFIG_BLOCKS.iter())
        {
            assert!(!blk.lines().any(|l| l.ends_with("||                 ||")));
            assert!(blk.ends_with('\n'), "TOML template must end with LF");
        }
        assert_eq!(TemplateFamily::for_path(Path::new("main.go")), TemplateFamily::Go);
        assert_eq!(TemplateFamily::for_path(Path::new("go.mod")), TemplateFamily::Go);
        assert_eq!(TemplateFamily::for_path(Path::new("x.h")), TemplateFamily::C);
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_sub_orchestrator.h")),
            TemplateFamily::CSubOrchestrator
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("registry.toml")),
            TemplateFamily::Toml
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("track.frame")),
            TemplateFamily::Frame
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("cargo.slate")),
            TemplateFamily::Slate
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("CMakeLists.txt")),
            TemplateFamily::Cmake
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("cmake.slate")),
            TemplateFamily::SlateCmake
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("demo.tablet")),
            TemplateFamily::Tablet
        );
        assert!(emb.frame.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.slate.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.slate_cmake.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.tablet.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert_eq!(emb.tablet.bedrock_tags.len(), 24);
        assert_eq!(emb.tablet.contract_markers.len(), 7);
        for blk in EMBEDDED_FRAME_BLOCKS
            .iter()
            .chain(EMBEDDED_SLATE_BLOCKS.iter())
            .chain(EMBEDDED_SLATE_CMAKE_BLOCKS.iter())
            .chain(EMBEDDED_TABLET_BLOCKS.iter())
        {
            assert!(!blk.lines().any(|l| l.ends_with("||                 ||")));
            assert!(blk.ends_with('\n'), "Frame/Slate/Tablet template must end with LF");
        }
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block.cmake")),
            TemplateFamily::Cmake
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_module.cmake")),
            TemplateFamily::CmakeModule
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("closing_block_module.cmake")),
            TemplateFamily::CmakeModule
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("rules.cmake")),
            TemplateFamily::CmakeModule
        );
        assert!(emb.cmake.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.cmake_module.bedrock_chambers.iter().any(|c| c == "O.0"));
        for blk in EMBEDDED_CMAKE_BLOCKS
            .iter()
            .chain(EMBEDDED_CMAKE_MODULE_BLOCKS.iter())
        {
            assert!(!blk.lines().any(|l| l.ends_with("||                 ||")));
            assert!(blk.ends_with('\n'), "CMake template must end with LF");
        }
        assert!(emb.c.bedrock_chambers.iter().any(|c| c == "M.0"));
        assert!(emb.c.bedrock_chambers.iter().any(|c| c == "M.9"));
        assert!(emb.c.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert_eq!(emb.c.bedrock_chambers.len(), 20);
        assert!(emb.c.contract_markers.iter().any(|c| c == "@metadata_contract"));
        for (idx, blk) in EMBEDDED_C_BLOCKS
            .iter()
            .chain(EMBEDDED_C_SUB_ORCH_BLOCKS.iter())
            .enumerate()
        {
            assert!(
                !blk.lines().any(|l| l.ends_with("||                 ||")),
                "EMBEDDED_C*_BLOCKS[{idx}] must have 0 blank gutters"
            );
            assert!(
                blk.ends_with('\n'),
                "EMBEDDED_C*_BLOCKS[{idx}] must end with LF"
            );
        }
        let full_c_families: [(&str, [&str; 5], &FmtTemplateProfile); 5] = [
            ("tmpl.h", EMBEDDED_C_BLOCKS, &set.c),
            (
                "tmpl_sub_orchestrator.h",
                EMBEDDED_C_SUB_ORCH_BLOCKS,
                &set.c_sub_orchestrator,
            ),
            (
                "tmpl.c",
                [
                    include_str!("../../templates/c/metadata_block.c"),
                    include_str!("../../templates/c/opening_block.c"),
                    include_str!("../../templates/c/body_block.c"),
                    include_str!("../../templates/c/audit_block.c"),
                    include_str!("../../templates/c/closing_block.c"),
                ],
                &set.c,
            ),
            (
                "tmpl.hpp",
                [
                    include_str!("../../templates/c/metadata_block.hpp"),
                    include_str!("../../templates/c/opening_block.hpp"),
                    include_str!("../../templates/c/body_block.hpp"),
                    include_str!("../../templates/c/audit_block.hpp"),
                    include_str!("../../templates/c/closing_block.hpp"),
                ],
                &set.c,
            ),
            (
                "tmpl.cpp",
                [
                    include_str!("../../templates/c/metadata_block.cpp"),
                    include_str!("../../templates/c/opening_block.cpp"),
                    include_str!("../../templates/c/body_block.cpp"),
                    include_str!("../../templates/c/audit_block.cpp"),
                    include_str!("../../templates/c/closing_block.cpp"),
                ],
                &set.c,
            ),
        ];
        for (fname, blocks, prof) in full_c_families {
            let joined = blocks.join("\n");
            let rep = format_option_a_content_with_profile(
                &joined,
                DEFAULT_FMT_TOLERANCE,
                prof,
            );
            assert!(
                !rep.changed && rep.diagnostics.is_empty(),
                "{fname} must format clean: changed={} diags={:?}",
                rep.changed,
                rep.diagnostics
            );
            assert_eq!(
                rep.alignment.posture,
                TemplatePosture::OnTemplate,
                "{fname} must achieve OnTemplate posture"
            );
        }

        let frame_gold = format!("+==[ track ]{}+{}+", "=".repeat(110), "=".repeat(19));
        assert_eq!(frame_gold.len(), SOVEREIGN_VAULT_COLS);
        let frame_drifted = format!("+==[ track ]{}+{}+", "=".repeat(108), "=".repeat(19));
        let frame_rep = format_option_a_content_with_profile(
            &format!("{frame_gold}\n{frame_drifted}\n{frame_gold}\n"),
            DEFAULT_FMT_TOLERANCE,
            &set.toml,
        );
        assert!(frame_rep.changed && frame_rep.diagnostics.is_empty());

        let ledger_cap = format!("# +={}+{}+", "=".repeat(118), "=".repeat(19));
        assert_eq!(ledger_cap.len(), SOVEREIGN_VAULT_COLS);
        let ledger_hdr = format!(
            "# || BLOCK 3: BODY BLOCK {}|| [Z:+1] BODY     ||",
            " ".repeat(97)
        );
        let ledger_row_ok = format!(
            "# || +---[ B.0: Ledger Body Map ]{}+ || [REQ] B.0 INDEX ||",
            "-".repeat(87)
        );
        let ledger_row_drift = format!(
            "# || | DOC: WHAT - Drifted width inside ledger card.{}| || [B.0] DOC_WHAT  ||",
            " ".repeat(66)
        );
        assert_eq!(ledger_hdr.len(), SOVEREIGN_VAULT_COLS);
        assert_eq!(ledger_row_ok.len(), SOVEREIGN_VAULT_COLS);
        assert_eq!(ledger_row_drift.len(), SOVEREIGN_VAULT_COLS - 2);
        let hybrid_ledger = format!(
            "{ledger_cap}\n{ledger_hdr}\n{ledger_cap}\n\n\
             {ledger_cap}\n{ledger_row_ok}\n{ledger_row_drift}\n{ledger_cap}\n\n\
             # ---[ B.1.1: DOMAIN 01 ]---\n\
             [[seals]]\n\
             seq = 1\n\
             [groups.demo]\n\
             count = 1\n"
        );
        let ledger_fmt = format_option_a_content_with_profile(
            &hybrid_ledger,
            DEFAULT_FMT_TOLERANCE,
            &set.toml,
        );
        assert!(
            ledger_fmt.changed && ledger_fmt.diagnostics.is_empty(),
            "expected hybrid ledger fmt repair with 0 diagnostics, got {:?}",
            ledger_fmt.diagnostics
        );
        assert!(ledger_fmt.formatted.contains("[[seals]]\nseq = 1\n[groups.demo]\ncount = 1\n"));
        assert!(
            ledger_fmt
                .formatted
                .lines()
                .filter(|l| l.starts_with("# +=") || l.starts_with("# || "))
                .all(|l| l.len() == SOVEREIGN_VAULT_COLS)
        );
        assert_eq!(frame_rep.lines_fixed, 1);
        assert_eq!(
            frame_rep.formatted,
            format!("{frame_gold}\n{frame_gold}\n{frame_gold}\n")
        );

        let cap_140 = format!("// +{}+{}+", "=".repeat(115), "=".repeat(19));
        let legacy_140 = format!("{cap_140}\n// || BLOCK 1: LEGACY 140 ||\n{cap_140}\n");
        let skip_140 = format_option_a_content(&legacy_140, DEFAULT_FMT_TOLERANCE);
        assert!(skip_140.skipped_legacy);
        assert!(!skip_140.changed);
        assert_eq!(
            skip_140.alignment.posture,
            TemplatePosture::UntemplatedClassic
        );

        let raw = format_option_a_content("fn plain() {}\n", DEFAULT_FMT_TOLERANCE);
        assert_eq!(raw.alignment.posture, TemplatePosture::UntemplatedRaw);
        assert_eq!(raw.alignment.alignment_pct, 0);

        let rust_gold = concat_template_blocks(EMBEDDED_RUST_BLOCKS);
        let on_tmpl = format_option_a_content(&rust_gold, DEFAULT_FMT_TOLERANCE);
        assert!(raw.alignment.alignment_pct < skip_140.alignment.alignment_pct);
        assert!(skip_140.alignment.alignment_pct < on_tmpl.alignment.alignment_pct);

        assert_eq!(parse_tolerance_value("8"), Ok(8));
        assert!(parse_tolerance_value("0").is_err());
        assert!(parse_tolerance_value("25").is_err());
        assert!(parse_tolerance_value("abc").is_err());
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Epilogue Readiness Probe)
    // -------------------------------------------------------------------------

    #[test]
    fn test_fmt_sec3_bedrock_vs_ext_awareness_and_toml_protection() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates load");
        assert_eq!(set.toml.bedrock_tags.len(), 24);
        assert!(set.toml.bedrock_chambers.iter().any(|c| c == "M.0"));
        assert!(set.toml.bedrock_chambers.iter().any(|c| c == "M.9"));
        assert!(set.toml.contract_markers.iter().any(|c| c == "@metadata_contract"));

        let base_toml = concat_template_blocks(EMBEDDED_TOML_BLOCKS);
        let base =
            format_option_a_content_with_profile(&base_toml, DEFAULT_FMT_TOLERANCE, &set.toml);
        let status_body = "@status        verified_probe | custom Option A tag";
        let status_cell = format!("| {status_body:<113}|");
        let custom_tag = format!("# || {status_cell} ||{:<17}||\n", " [EXT] STATUS");
        let m10_banner = "M.10: EXPLORATORY TELEMETRY DRAWER ] ";
        let m10_drawer = format!("# || +---[ {m10_banner:-<109}+ ||{:<17}||\n", " [EXT] M.10");
        let hdr_m10 = "# ||   + - [ M.7";
        let mut ext_toml =
            base_toml.replacen("# || | @tags", &format!("{custom_tag}# || | @tags"), 1);
        ext_toml = ext_toml.replacen(hdr_m10, &format!("{m10_drawer}{hdr_m10}"), 1);
        assert!(ext_toml.contains("M.10: EXPLORATORY TELEMETRY DRAWER"));

        let clean =
            format_option_a_content_with_profile(&ext_toml, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert!(clean.diagnostics.is_empty(), "diags: {:?}", clean.diagnostics);
        assert_eq!(clean.alignment.geometry_pct, 100);
        assert_eq!(clean.alignment.structure_pct, 100);
        assert_eq!(clean.alignment.bedrock_tags_matched, 24);
        assert_eq!(
            clean.alignment.ext_tags_count,
            base.alignment.ext_tags_count + 1
        );
        assert_eq!(
            clean.alignment.ext_chambers_count,
            base.alignment.ext_chambers_count + 1
        );

        let legacy_missing = ext_toml
            .replace("M.0", "MX0")
            .replace("M.9", "MX9")
            .replace("@metadata_contract", "legacy_note_marker")
            .replace("METADATA --> OPENING", "LEGACY_X --> OPENING");
        let leg =
            format_option_a_content_with_profile(&legacy_missing, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert!(leg.alignment.structure_pct < 100);
        for tok in ["M.0", "M.9", "@metadata_contract", "METADATA --> OPENING"] {
            assert!(
                leg.alignment.missing_landmarks.iter().any(|m| m == tok),
                "expected missing {tok} in {:?}",
                leg.alignment.missing_landmarks
            );
        }

        let drift_status_cell = format!("| {status_body:<111}|");
        let drift_m10 = format!("# || +---[ {m10_banner:-<107}+ ||{:<17}||\n", " [EXT] M.10");
        let drifted = ext_toml
            .replacen(&status_cell, &drift_status_cell, 1)
            .replacen(&m10_drawer, &drift_m10, 1)
            .replacen(
                "wx_safe=true | no_leak=true      :",
                "wx_safe=true | no_leak=true    :",
                1,
            );
        let repaired =
            format_option_a_content_with_profile(&drifted, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert!(repaired.changed && repaired.diagnostics.is_empty());
        assert_eq!(repaired.lines_fixed, 3);
        assert!(repaired.formatted.contains(status_body));
        assert!(repaired.formatted.contains("M.10: EXPLORATORY TELEMETRY DRAWER"));
        assert!(repaired.formatted.contains("wx_safe=true | no_leak=true"));
        for line in repaired.formatted.lines().filter(|l| !l.trim().is_empty()) {
            assert_eq!(line.len(), SOVEREIGN_VAULT_COLS);
        }
    }

    #[test]
    fn test_fmt_sec3_hybrid_block_scoped_option_a_and_classic_blocks() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates load");
        let block1 = EMBEDDED_TOML_BLOCKS[0];
        let bar = format!("# {}\n", "=".repeat(78));
        let mut buf = String::from(block1);
        buf.push('\n');
        buf.push_str(&bar);
        buf.push_str("# BLOCK 2: OPENING BLOCK\n");
        buf.push_str(&bar);
        buf.push_str("[ledger]\nalgorithm = \"ALGO-02\"\n\n");
        buf.push_str(&bar);
        buf.push_str("# BLOCK 3: BODY BLOCK\n");
        buf.push_str(&bar);
        buf.push_str("[[seals]]\nseq = 1\n\n");
        buf.push_str(&bar);
        buf.push_str("# BLOCK 4: AUDIT PROCEDURES BLOCK\n");
        buf.push_str(&bar);
        buf.push_str("[audit.ledger]\nexpected_entries = 1\n\n");
        buf.push_str(&bar);
        buf.push_str("# BLOCK 5: CLOSING BLOCK\n");
        buf.push_str(&bar);
        buf.push_str("[closing.seal]\nt4_state = \"+1:PROCEED\"\n");

        let clean = format_option_a_content_with_profile(&buf, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert!(
            !clean.changed && clean.diagnostics.is_empty(),
            "unexpected diags: {:?}",
            clean.diagnostics
        );
        assert_eq!(clean.alignment.posture, TemplatePosture::OnTemplateFragment);
        assert_eq!(clean.alignment.geometry_pct, 100);

        let drifted = buf.replacen("# || | @wx_safe", "# || | drifted_b1", 1);
        let bad_line = drifted
            .lines()
            .position(|l| l.contains("drifted_b1"))
            .unwrap()
            + 1;
        let bad_s = drifted.replacen(
            &drifted.lines().nth(bad_line - 1).unwrap().to_string(),
            "# || | drifted_short_in_framed_block1 ||                 ||",
            1,
        );
        let bad = format_option_a_content_with_profile(&bad_s, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert_eq!(bad.alignment.posture, TemplatePosture::DriftedTemplate);
        assert!(
            bad.diagnostics
                .iter()
                .any(|d| d.line == bad_line && d.tier == FmtTier::Tier2ReportOnly)
        );
    }

    #[test]
    fn test_fmt_sec3_commented_hull_cap_pillar_junction_repair() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates load");
        let unbroken = format!("# +{}+", "=".repeat(139));
        assert_eq!(unbroken.len(), SOVEREIGN_VAULT_COLS);
        let row = format!("# || {} || [Z:+1] AUDIT    ||", " ".repeat(116));
        let buf = format!("{unbroken}\n{row}\n{unbroken}\n");

        let fixed = format_option_a_content_for_path(
            Path::new("track.toml"),
            &buf,
            DEFAULT_FMT_TOLERANCE,
            &set.toml,
        );
        assert!(fixed.diagnostics.is_empty(), "diags: {:?}", fixed.diagnostics);
        assert_eq!(fixed.lines_fixed, 2);
        let cap0 = fixed.formatted.lines().next().unwrap();
        assert_eq!(cap0.as_bytes()[set.toml.pillar_idx], b'+');
        assert_eq!(cap0.len(), SOVEREIGN_VAULT_COLS);

        let slate = format_option_a_content_for_path(
            Path::new("cargo.slate"),
            &buf,
            DEFAULT_FMT_TOLERANCE,
            &set.toml,
        );
        assert!(!slate.changed && slate.diagnostics.is_empty());
    }

    #[test]
    fn test_fmt_sec3_multiline_docstring_window_clean_trim_and_reject() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates load");
        let cap = EMBEDDED_C_BLOCKS[2].lines().next().unwrap();
        let close = format!("{:<117}// | || {:<16}||", " */", "[B.2] DOC_FN");
        let fn_ln = format!("{:<117}// | || {:<16}||", "int step(int a, int b);", "[B.2] FN_STP");

        // Clean multi-line docstring window formats cleanly with 0 diagnostics.
        let clean = format!(
            "{cap}\n/**\n * @brief Step batch.\n * @param[in] a First.\n \
             * @param[in] b Second.\n{close}\n{fn_ln}\n{cap}\n"
        );
        let r_clean = format_option_a_content_with_profile(&clean, DEFAULT_FMT_TOLERANCE, &set.c);
        assert!(!r_clean.changed && r_clean.diagnostics.is_empty(), "{:?}", r_clean.diagnostics);
        assert_eq!(r_clean.alignment.posture, TemplatePosture::OnTemplateFragment);

        // Tier 1 trims trailing spaces inside multi-line docstring interior lines.
        let trail = format!(
            "{cap}\n/**\n * @brief Step batch.   \n{close}\n{fn_ln}\n{cap}\n"
        );
        let r_trail = format_option_a_content_with_profile(&trail, DEFAULT_FMT_TOLERANCE, &set.c);
        assert!(r_trail.changed && r_trail.diagnostics.is_empty(), "{:?}", r_trail.diagnostics);
        assert!(r_trail.formatted.contains("\n * @brief Step batch.\n"));

        // Tier 2 reports >100-col interior line and unclosed docstring windows.
        let wide_body = format!(" * {}", "x".repeat(100));
        let too_wide = format!("{cap}\n/**\n{wide_body}\n{close}\n{cap}\n");
        let r_wide = format_option_a_content_with_profile(&too_wide, DEFAULT_FMT_TOLERANCE, &set.c);
        assert!(
            r_wide
                .diagnostics
                .iter()
                .any(|d| d.tier == FmtTier::Tier2ReportOnly && d.message.contains("100")),
            "{:?}",
            r_wide.diagnostics
        );

        let unclosed = format!("{cap}\n/**\n * @brief Never closed.\n{cap}\n");
        let r_unc = format_option_a_content_with_profile(&unclosed, DEFAULT_FMT_TOLERANCE, &set.c);
        assert!(
            r_unc
                .diagnostics
                .iter()
                .any(|d| d.tier == FmtTier::Tier2ReportOnly && d.message.contains("Unclosed")),
            "{:?}",
            r_unc.diagnostics
        );
    }

    #[test]
    fn test_fmt_sec4_emergence_self_audit_and_readiness() {
        assert!(fmt_self_audit().is_ok());
        assert!(is_fmt_ready());
        assert_eq!(fmt_status(), "READY");
        assert_eq!(FMT_MODULE_ID, "omnicode.track7.validator.omnicheck.fmt");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Live Output Port, Epilogue Readiness Probes & T4 Switch Positions )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when [`fmt_self_audit`] verifies all formatter invariants.
pub fn is_fmt_ready() -> bool {
    fmt_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for lightweight Track 7 readiness probes.
pub fn fmt_status() -> &'static str {
    if is_fmt_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

/// Canonical dot-separated module identity emitted by Track 7 telemetry.
pub const FMT_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.fmt";
