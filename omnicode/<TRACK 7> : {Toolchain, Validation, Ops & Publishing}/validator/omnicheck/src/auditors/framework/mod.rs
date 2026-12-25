// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 4 Universal 5-Block Framework Auditors Hub )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/framework/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.framework
// @layer         Track 7: Automated Toolchain - Rung 4 Framework Auditors Hub
// @archetype     operational | modular_directory_index
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Orchestrate the 5 Universal 5-Block Structural Auditors
// @maturity      Rev 5 5-Block Rung-4 Hub
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(5) cascade over metadata, opening, body, audit & closing
// @seams         children: metadata..closing | parent: auditors/mod.rs
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Groups the 5 Universal 5-Block structural auditors (`metadata`, `opening`,
//   `body`, `audit`, `closing`) cleanly apart from host-language auditors.
//
//   ### For Everyday Builders & Non-Programmers:
//   Keeps all five block inspectors under one roof so the 5-Block protocol is
//   easy to read and maintain.
//
//   ### For Systems Programmers & Crate Architects:
//   Establishes Rung 4 (`auditors::framework`) below Rung 5 (`languages`) and
//   Rung 6 (`track`).
// =============================================================================

//! Universal 5-Block structural auditors (`metadata`, `opening`, `body`, `audit`, `closing`).

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Five Framework Block Submodules )
// =============================================================================

/// Block 4 Audit Procedures (`A.0..A.6`, 4x4 proofs, Signal Triad & DAR map) auditor.
pub mod audit;
/// Block 3 Body Block (`B.0..B.K`, co-located DOC, subsections & `@body_contract`) auditor.
pub mod body;
/// Block 5 Closing Block (`C.0..C.5`, T4 exits, double-rail & `@closing_contract`) auditor.
pub mod closing;
/// Block 1 Metadata Vault (`M.0..M.9`, tags, dates, ALGO-02 seals & contracts) auditor.
pub mod metadata;
/// Block 2 Opening Block (`O.0..O.6`, axioms, firewalls & `@intake_posture`) auditor.
pub mod opening;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Framework Auditor Registry )
// =============================================================================

/// Ordered list of all 5 Universal 5-Block framework auditor identifiers.
pub const FRAMEWORK_AUDITORS: [&str; 5] = [
    metadata::METADATA_AUDITOR_ID,
    opening::OPENING_AUDITOR_ID,
    body::BODY_AUDITOR_ID,
    audit::AUDIT_AUDITOR_ID,
    closing::CLOSING_AUDITOR_ID,
];

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Cascading Framework Self-Audit )
// =============================================================================

/// Cascades self-audit checks across all 5 framework block auditors.
///
/// # Errors
/// Returns the first invariant failure reported by any child block auditor.
pub fn framework_self_audit() -> Result<(), &'static str> {
    metadata::metadata_self_audit()?;
    opening::opening_self_audit()?;
    body::body_self_audit()?;
    audit::audit_self_audit()?;
    closing::closing_self_audit()
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `auditors::framework`.
pub const FRAMEWORK_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.auditors.framework";
