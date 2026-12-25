// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Format Auditors Namespace Index & Cascading Suite Preflight )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors
// @layer         Track 7: Automated Toolchain - Auditor Modules Portal
// @archetype     operational | modular_directory_index
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Export Domain Auditors & Cascade Pre-Flight Across Suite
// @maturity      Rev 5 5-Block Hardened | 18-Auditor 3-Wing Portal & Cascade
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(M) O(1)-cost cascade over M=18 registered domain auditors
// @seams         wings: framework (5), languages/{trad (8), omni (4)}, track (1)
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Non-flat per-format isolation mirroring future Track crates.
//                3. Unique non-empty module IDs registered inside ACTIVE_AUDITORS.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Single portal organizing `omnicheck`'s 18 domain auditors across three
//   architectural wings (`framework/` for Block 1..5, `languages/traditional/`
//   for 8 external/host formats, `languages/omnicode/` for 4 native OmniCode
//   formats, and `track/` for whole-Track orchestration) and cascading their
//   O(1) self-audits into [`auditors_self_audit`] and [`is_auditors_suite_ready`].
//
//   ### For Everyday Builders & Non-Programmers:
//   Acts like the supervisor's checklist at the start of every shift: makes
//   sure all 18 inspectors (5-Block framework, traditional source/build/docs,
//   OmniCode native formats, and whole Tracks) report `READY` before running.
//
//   ### For Systems Programmers & Crate Architects:
//   Prevents future auditor additions from bloating `lib.rs` by enforcing 1:1
//   module ownership, explicit registry indexing (`ACTIVE_AUDITORS`), and
//   recursive self-audit cascading.
// =============================================================================

//! Modular per-format structural auditors powering `omnicheck`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Public Format Auditor Submodule Declarations )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Public Per-Format Auditor Submodules
// -----------------------------------------------------------------------------

pub mod framework;
pub mod languages;
pub mod track;

// Backward-compatible flat re-exports preserving `omnicheck::auditors::<name>::*` paths.
pub use self::framework::{audit, body, closing, metadata, opening};
pub use self::languages::omnicode::{frame, omni_tape, slate, tablet};
pub use self::languages::traditional::{
    adoc, c as c_src, cmake, go as go_src, makefile, md, rust as rust_src, toml,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Auditor Module Directory Registry )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Ordered Active Format Auditor Registry
// -----------------------------------------------------------------------------

/// Ordered list of active format auditor submodule identifiers.
pub const ACTIVE_AUDITORS: [&str; 18] = [
    adoc::ADOC_AUDITOR_ID,
    toml::TOML_AUDITOR_ID,
    tablet::TABLET_AUDITOR_ID,
    frame::FRAME_AUDITOR_ID,
    slate::SLATE_AUDITOR_ID,
    rust_src::RUST_AUDITOR_ID,
    c_src::C_AUDITOR_ID,
    go_src::GO_AUDITOR_ID,
    omni_tape::OMNI_TAPE_AUDITOR_ID,
    track::TRACK_AUDITOR_ID,
    metadata::METADATA_AUDITOR_ID,
    opening::OPENING_AUDITOR_ID,
    body::BODY_AUDITOR_ID,
    audit::AUDIT_AUDITOR_ID,
    closing::CLOSING_AUDITOR_ID,
    cmake::CMAKE_AUDITOR_ID,
    md::MD_AUDITOR_ID,
    makefile::MAKEFILE_AUDITOR_ID,
];

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Cascading Suite Self-Audit Probe & Four-Section Ontological Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Cascading Suite Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies registry uniqueness and cascades in-memory self-audits across all
/// sixteen auditor modules (`adoc` through `closing` and `cmake`).
///
/// # Errors
/// Returns the first encountered invariant violation across [`ACTIVE_AUDITORS`]
/// or any child format auditor's `Sub-Assembly 4.1` probe.
pub fn auditors_self_audit() -> Result<(), &'static str> {
    if ACTIVE_AUDITORS.len() != 18 {
        return Err("auditors suite self-audit failed: expected 18 active auditors");
    }
    for (i, id_a) in ACTIVE_AUDITORS.iter().enumerate() {
        if id_a.is_empty() {
            return Err("auditors suite self-audit failed: empty auditor identifier");
        }
        for id_b in ACTIVE_AUDITORS.iter().skip(i + 1) {
            if id_a == id_b {
                return Err("auditors suite self-audit failed: duplicate auditor identifier");
            }
        }
    }

    adoc::adoc_self_audit()?;
    toml::toml_self_audit()?;
    tablet::tablet_self_audit()?;
    frame::frame_self_audit()?;
    slate::slate_self_audit()?;
    rust_src::rust_self_audit()?;
    c_src::c_src_self_audit()?;
    go_src::go_self_audit()?;
    omni_tape::omni_tape_self_audit()?;
    track::track_self_audit()?;
    metadata::metadata_self_audit()?;
    opening::opening_self_audit()?;
    body::body_self_audit()?;
    audit::audit_self_audit()?;
    closing::closing_self_audit()?;
    cmake::cmake_self_audit()?;
    md::md_self_audit()?;
    makefile::makefile_self_audit()?;

    Ok(())
}

// -----------------------------------------------------------------------------
// Sub-Assembly 4.2: Four-Section Ontological Unit Tests
// -----------------------------------------------------------------------------

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_auditors_sec1_always_pass_registry_populated() {
        assert_eq!(ACTIVE_AUDITORS[0], adoc::ADOC_AUDITOR_ID);
        assert_eq!(ACTIVE_AUDITORS[2], tablet::TABLET_AUDITOR_ID);
        assert_eq!(ACTIVE_AUDITORS[3], frame::FRAME_AUDITOR_ID);
        assert_eq!(ACTIVE_AUDITORS[4], slate::SLATE_AUDITOR_ID);
        assert_eq!(ACTIVE_AUDITORS[6], c_src::C_AUDITOR_ID);
        assert_eq!(ACTIVE_AUDITORS[7], go_src::GO_AUDITOR_ID);
        assert_eq!(ACTIVE_AUDITORS[8], omni_tape::OMNI_TAPE_AUDITOR_ID);
        assert_eq!(ACTIVE_AUDITORS[9], track::TRACK_AUDITOR_ID);
        assert_eq!(ACTIVE_AUDITORS[16], md::MD_AUDITOR_ID);
        assert_eq!(ACTIVE_AUDITORS[17], makefile::MAKEFILE_AUDITOR_ID);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_auditors_sec2_never_fail_all_nine_sub_audits_ok() {
        assert!(adoc::is_adoc_auditor_ready());
        assert!(toml::is_toml_auditor_ready());
        assert!(tablet::is_tablet_auditor_ready());
        assert!(frame::is_frame_auditor_ready());
        assert!(slate::is_slate_auditor_ready());
        assert!(rust_src::is_rust_auditor_ready());
        assert!(c_src::is_c_auditor_ready());
        assert!(go_src::is_go_auditor_ready());
        assert!(omni_tape::is_omni_tape_auditor_ready());
        assert!(track::is_track_auditor_ready());
        assert!(metadata::is_metadata_auditor_ready());
        assert!(opening::is_opening_auditor_ready());
        assert!(body::is_body_auditor_ready());
        assert!(audit::is_audit_auditor_ready());
        assert!(closing::is_closing_auditor_ready());
        assert!(cmake::is_cmake_auditor_ready());
        assert!(md::is_md_auditor_ready());
        assert!(makefile::is_makefile_auditor_ready());
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Structural Bounds & Mathematical Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_auditors_sec3_invariants_unique_ids_and_count() {
        assert_eq!(ACTIVE_AUDITORS.len(), 18);
        for (i, id_a) in ACTIVE_AUDITORS.iter().enumerate() {
            assert!(!id_a.is_empty());
            for id_b in ACTIVE_AUDITORS.iter().skip(i + 1) {
                assert_ne!(id_a, id_b);
            }
        }
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_auditors_sec4_emergence_suite_readiness_cascade() {
        assert!(auditors_self_audit().is_ok());
        assert!(is_auditors_suite_ready());
        assert_eq!(auditors_suite_status(), "READY");
        assert_eq!(
            AUDITORS_MODULE_ID,
            "omnicode.track7.validator.omnicheck.auditors"
        );
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Auditors Suite Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when all nine format auditors pass [`auditors_self_audit`].
pub fn is_auditors_suite_ready() -> bool {
    auditors_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for the aggregated auditor suite.
pub fn auditors_suite_status() -> &'static str {
    if is_auditors_suite_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Auditors Namespace Identity Seal
// -----------------------------------------------------------------------------

/// Canonical namespace identifier for the auditors submodule tree.
pub const AUDITORS_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.auditors";
