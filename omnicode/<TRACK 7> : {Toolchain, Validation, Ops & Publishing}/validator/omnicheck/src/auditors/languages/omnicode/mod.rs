// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 5B Native OmniCode Format Auditors Hub: 4 Native Format Folders )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/omnicode/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.languages.omnicode
// @layer         Track 7: Automated Toolchain - Rung 5B Native OmniCode Wing
// @archetype     operational | modular_directory_index
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Orchestrate the 4 Native OmniCode Format Auditor Folders
// @maturity      Rev 5 5-Block Rung-5B Hub
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(4) cascade across omni_tape, tablet, frame & slate
// @seams         children: omni_tape..slate | parent: languages/mod.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Orchestrates the 4 native OmniCode format auditor folders (`omni_tape`,
//   `tablet`, `frame`, `slate`) clearly apart from traditional host languages.
//
//   ### For Everyday Builders & Non-Programmers:
//   Keeps inspectors for `.omni`/`.tape`, `.tablet`, `.frame`, and `.slate`
//   together in one clean native wing.
//
//   ### For Systems Programmers & Crate Architects:
//   Isolates native OmniCode format rules cleanly ahead of Track 1 & 2 growth.
// =============================================================================

//! Native OmniCode format auditors (`omni_tape`, `tablet`, `frame`, `slate`).

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Four Native OmniCode Submodule Folders )
// =============================================================================

/// `.frame` architectural Track skeleton timber hull auditor folder.
pub mod frame;
/// `.omni` and `.tape` native OmniCode source reel/tape auditor folder.
pub mod omni_tape;
/// `.slate` mounted passive switchboard roster (`cargo/cmake/config.slate`) auditor folder.
pub mod slate;
/// `.tablet` monolithic geometric passive stone data vault auditor folder.
pub mod tablet;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Native OmniCode Auditor Registry )
// =============================================================================

/// Ordered list of all 4 native OmniCode format auditor identifiers.
pub const OMNICODE_AUDITORS: [&str; 4] = [
    omni_tape::OMNI_TAPE_AUDITOR_ID,
    tablet::TABLET_AUDITOR_ID,
    frame::FRAME_AUDITOR_ID,
    slate::SLATE_AUDITOR_ID,
];

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Cascading OmniCode Self-Audit )
// =============================================================================

/// Cascades self-audit checks across all 4 native OmniCode format auditors.
///
/// # Errors
/// Returns the first invariant failure reported by any native format auditor.
pub fn omnicode_self_audit() -> Result<(), &'static str> {
    omni_tape::omni_tape_self_audit()?;
    tablet::tablet_self_audit()?;
    frame::frame_self_audit()?;
    slate::slate_self_audit()
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `auditors::languages::omnicode`.
pub const OMNICODE_MODULE_ID: &str =
    "omnicode.track7.validator.omnicheck.auditors.languages.omnicode";
