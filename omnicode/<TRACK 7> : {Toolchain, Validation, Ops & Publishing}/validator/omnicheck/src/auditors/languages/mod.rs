// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 5 Language Auditors Umbrella Hub: Traditional vs OmniCode Native )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.languages
// @layer         Track 7: Automated Toolchain - Rung 5 Language Auditors Hub
// @archetype     operational | modular_directory_index
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Separate Traditional Host Languages (8) From OmniCode Native (4)
// @maturity      Rev 5 5-Block Rung-5 Hub
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(12) cascade over traditional (8) + omnicode (4) folders
// @seams         children: traditional, omnicode | parent: auditors/mod.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Splits language-specific auditors cleanly between `traditional` (`c`,
//   `rust`, `go`, `toml`, `cmake`, `makefile`, `adoc`, `md`) and `omnicode`
//   (`omni_tape`, `tablet`, `frame`, `slate`).
//
//   ### For Everyday Builders & Non-Programmers:
//   Keeps standard programming/doc languages neatly separated from OmniCode's
//   own native file formats.
//
//   ### For Systems Programmers & Crate Architects:
//   Establishes Rung 5 (`auditors::languages`) above Rung 4 (`framework`) and
//   below Rung 6 (`track`).
// =============================================================================

//! Language-specific structural auditors split into `traditional` (8) and `omnicode` (4).

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Traditional & OmniCode Wing Submodules )
// =============================================================================

/// Native OmniCode format auditors (`omni_tape`, `tablet`, `frame`, `slate`).
pub mod omnicode;
/// Traditional host-language auditors (`c`, `rust`, `go`, `toml`, `cmake`, `make`, `adoc`, `md`).
pub mod traditional;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Language Wing Counts )
// =============================================================================

/// Total count of language auditors across `traditional` (`8`) and `omnicode` (`4`).
pub const LANGUAGE_AUDITOR_COUNT: usize =
    traditional::TRADITIONAL_AUDITORS.len() + omnicode::OMNICODE_AUDITORS.len();

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Cascading Self-Audit )
// =============================================================================

const _: () = assert!(LANGUAGE_AUDITOR_COUNT == 12);

/// Cascades self-audit checks across both `traditional` and `omnicode` auditor wings.
///
/// # Errors
/// Returns the first invariant failure reported by either language wing.
pub fn languages_self_audit() -> Result<(), &'static str> {
    traditional::traditional_self_audit()?;
    omnicode::omnicode_self_audit()
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `auditors::languages`.
pub const LANGUAGES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.auditors.languages";
