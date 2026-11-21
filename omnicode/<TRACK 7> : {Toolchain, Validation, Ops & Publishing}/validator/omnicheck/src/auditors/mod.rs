// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Format Auditors Namespace Index & Cascading Suite Preflight )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors
// @layer         Track 7: Automated Toolchain - Auditor Modules Portal
// @archetype     operational | modular_directory_index
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Export Domain Auditors & Cascade Pre-Flight Across Suite
// @maturity      Rev 5 5-Block Hardened | 5-Auditor Portal & Cascade Probe
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(M) O(1)-cost cascade over M=5 registered format auditors
// @seams         in: adoc, toml, tablet, rust_src, track | out: lib + main
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Non-flat per-format isolation mirroring future Track crates.
//                3. Unique non-empty module IDs registered inside ACTIVE_AUDITORS.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Single portal organizing `omnicheck`'s five domain auditors (`adoc`,
//   `toml`, `tablet`, `rust_src`, `track`) and aggregating their O(1) self-audit
//   probes into [`auditors_self_audit`] and [`is_auditors_suite_ready`].
//
//   ### For Everyday Builders & Non-Programmers:
//   Acts like the supervisor's checklist at the start of every shift: makes
//   sure all five format inspectors (manuals, manifests, data tablets, Rust
//   files, and Track folders) report `READY` before inspecting your files.
//
//   ### For Systems Programmers & Crate Architects:
//   Prevents future auditor additions (`.omni`, `.tape`, C/C++ AST) from
//   bloating `lib.rs` by enforcing 1:1 module ownership, explicit registry
//   indexing (`ACTIVE_AUDITORS`), and recursive self-audit cascading.
// =============================================================================

//! Modular per-format structural auditors powering `omnicheck`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Public Format Auditor Submodule Declarations )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Public Per-Format Auditor Submodules
// -----------------------------------------------------------------------------

pub mod adoc;
pub mod rust_src;
pub mod tablet;
pub mod toml;
pub mod track;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Auditor Module Directory Registry )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Ordered Active Format Auditor Registry
// -----------------------------------------------------------------------------

/// Ordered list of active format auditor submodule identifiers.
pub const ACTIVE_AUDITORS: [&str; 5] = [
    adoc::ADOC_AUDITOR_ID,
    toml::TOML_AUDITOR_ID,
    tablet::TABLET_AUDITOR_ID,
    rust_src::RUST_AUDITOR_ID,
    track::TRACK_AUDITOR_ID,
];

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Cascading Suite Self-Audit Probe & Four-Section Ontological Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Cascading Suite Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies registry uniqueness and cascades in-memory self-audits across all
/// five format auditor submodules (`adoc`, `toml`, `tablet`, `rust_src`, `track`).
///
/// # Errors
/// Returns the first encountered invariant violation across [`ACTIVE_AUDITORS`]
/// or any child format auditor's `Sub-Assembly 4.1` probe.
pub fn auditors_self_audit() -> Result<(), &'static str> {
    if ACTIVE_AUDITORS.len() != 5 {
        return Err("auditors suite self-audit failed: expected 5 active auditors");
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
    rust_src::rust_self_audit()?;
    track::track_self_audit()?;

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
        assert_eq!(ACTIVE_AUDITORS[4], track::TRACK_AUDITOR_ID);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_auditors_sec2_never_fail_all_five_sub_audits_ok() {
        assert!(adoc::is_adoc_auditor_ready());
        assert!(toml::is_toml_auditor_ready());
        assert!(tablet::is_tablet_auditor_ready());
        assert!(rust_src::is_rust_auditor_ready());
        assert!(track::is_track_auditor_ready());
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Structural Bounds & Mathematical Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_auditors_sec3_invariants_unique_ids_and_count() {
        assert_eq!(ACTIVE_AUDITORS.len(), 5);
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

/// Returns `true` when all five format auditors pass [`auditors_self_audit`].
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
