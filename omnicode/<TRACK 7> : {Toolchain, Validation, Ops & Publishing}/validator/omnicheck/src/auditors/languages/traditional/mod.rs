// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 5A Traditional Host-Language Auditors Hub: 8 Language Folders )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/traditional/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.languages.traditional
// @layer         Track 7: Automated Toolchain - Rung 5A Traditional Languages
// @archetype     operational | modular_directory_index
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Orchestrate the 8 Traditional Language Auditor Folders
// @maturity      Rev 5 5-Block Rung-5A Hub
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(8) cascade across c, rust, go, toml, cmake, makefile, adoc, md
// @seams         children: c..md | parent: languages/mod.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Orchestrates the 8 traditional language auditor folders (`c`, `rust`, `go`,
//   `toml`, `cmake`, `makefile`, `adoc`, `md`) so each language scales inside
//   its own dedicated folder without bloating sibling modules.
//
//   ### For Everyday Builders & Non-Programmers:
//   Gives each standard language and doc format its own clean inspector folder.
//
//   ### For Systems Programmers & Crate Architects:
//   Prepares dedicated folder seams for future Track 0 C/Rust header bindings.
// =============================================================================

//! Traditional host-language auditors (`c`, `rust`, `go`, `toml`, `cmake`, `make`, `adoc`, `md`).

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Eight Traditional Host-Language Submodule Folders )
// =============================================================================

/// AsciiDoc `100`-col open-border documentation auditor folder.
pub mod adoc;
/// C99..C23, C++20/23 & GNU ASM polyglot header/source auditor folder.
pub mod c;
/// CMakeLists.txt & reusable `*.cmake` 8-Floor CMake House auditor folder.
pub mod cmake;
/// Go 1.26+ stdlib-only / zero-CGO source auditor folder.
pub mod go;
/// GNU Makefile Class A Hub & Class B Forwarder auditor folder.
pub mod makefile;
/// Markdown `100`-col open-border documentation auditor folder.
pub mod md;
/// Rust 2024 clean-room zero-dep/no_std source auditor folder.
pub mod rust;
/// TOML manifest, Cargo.toml & rule schema auditor folder.
pub mod toml;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Traditional Auditor Registry )
// =============================================================================

/// Ordered list of all 8 traditional host-language auditor identifiers.
pub const TRADITIONAL_AUDITORS: [&str; 8] = [
    c::C_AUDITOR_ID,
    rust::RUST_AUDITOR_ID,
    go::GO_AUDITOR_ID,
    toml::TOML_AUDITOR_ID,
    cmake::CMAKE_AUDITOR_ID,
    makefile::MAKEFILE_AUDITOR_ID,
    adoc::ADOC_AUDITOR_ID,
    md::MD_AUDITOR_ID,
];

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Cascading Traditional Self-Audit )
// =============================================================================

/// Cascades self-audit checks across all 8 traditional host-language auditors.
///
/// # Errors
/// Returns the first invariant failure reported by any language auditor.
pub fn traditional_self_audit() -> Result<(), &'static str> {
    c::c_src_self_audit()?;
    rust::rust_self_audit()?;
    go::go_self_audit()?;
    toml::toml_self_audit()?;
    cmake::cmake_self_audit()?;
    makefile::makefile_self_audit()?;
    adoc::adoc_self_audit()?;
    md::md_self_audit()
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `auditors::languages::traditional`.
pub const TRADITIONAL_MODULE_ID: &str =
    "omnicode.track7.validator.omnicheck.auditors.languages.traditional";
