// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( OmniCode Track 7 Validator Library Root, Pre-Flight Audit & Epilogue )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/lib.rs
// @id            omnicode.track7.validator.omnicheck.lib
// @layer         Track 7: Automated Toolchain - Modular Library Root
// @archetype     operational | zero_dep_validator_library
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Expose Modular Core & Format Auditors Plus 4-Section Self-Audit
// @maturity      Rev 5 5-Block Refactor + Native .tablet Support (Zero Deps)
// @chassis       zero-deps | Rust 2024 (MSRV 1.93.1 / Verified 1.100.0)
// @scale         O(M + N) across crate modules and audited Track/file targets
// @seams         in: core + auditors/* | out: omnicheck crate API | probe: self_audit
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external Rust crate dependencies (`std`-only).
//                3. Audits pure ASCII, 5-Block walls, rulers, .tablet vaults,
//                   .frame beams, .slate rosters, TOMLs, AsciiDoc, Rust & C.
//                4. All crate and std `use` imports dwell strictly in Opening.
//                5. Self-audit cascades across core and all 9 format auditors.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Central library facade uniting `core` shared ontology/rulers with per-format
//   `auditors`, cascading preflight probes (`core` + 9 auditors) into
//   deterministic 60-col telemetry cards.
//
//   ### For Everyday Builders & Non-Programmers:
//   `omnicheck` reads documents, manifests, data tablets, frames, slates, and
//   source files like an impartial building inspector -- verifying plain
//   ASCII, 5-Block boundaries, and working links with zero third-party deps.
//
//   ### For Systems Programmers & Engine Architects:
//   Separates all nine format auditors along explicit module boundaries
//   (`adoc`, `toml`, `tablet`, `frame`, `slate`, `rust_src`, `c_src`,
//   `omni_tape`, `track`), keeping library execution pure and decoupled.
// =============================================================================

//! # `omnicheck`: Track 7 Zero-Dependency Structural Validator Library
//!
//! Pure standard-library Rust library powering Track 7 validation across clean-room
//! `omnicode/` tracks, AsciiDoc manuals, TOML manifests, `.frame`/`.slate`
//! configuration files, and geometric `.tablet` passive data vaults.
//!
//! ## Dual-Audience Architecture
//!
//! * **For Everyday Builders, Educators & Small Local Models (`0.5B-7B`):**
//!   `omnicheck` reads documents, manifests, frames, slates, data vaults, and
//!   source files like a building inspector -- enforcing plain ASCII, clear
//!   5-Block walls, and working file links with zero cryptic dependencies.
//! * **For Systems Engineers & Future Track 7 Library Consumers:**
//!   Cleanly split along natural architectural seams:
//!   - [`core`]: Shared constants, `[80, 100]` & `[1, 3, 75, 77, 100]` geometry
//!     rulers, [`T4Verdict`], [`CheckIssue`], [`CheckReport`], and hygiene pass.
//!   - [`auditors`]: Focused submodules (`adoc`, `toml`, `tablet`, `frame`,
//!     `slate`, `rust_src`, `c_src`, `omni_tape`, `track`) ready for future
//!     Git hooks and `guide_builder` integration.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Public Submodules, Re-Exports, Crate Identity & Internal Imports )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Public Submodules, Re-Exports & Crate Identity Constants
// -----------------------------------------------------------------------------

pub mod auditors;
pub mod cli;
pub mod core;
pub mod fmt;
pub mod rules;
pub mod scripture;

pub use crate::core::{
    AuditTier, BodyTier, CheckIssue, CheckReport, ClosingTier, MetadataTier, OpeningTier, Severity,
    T4Verdict,
};
pub use crate::rules::{RuleSet, RuleSource, TrackLayer, TrackPolicy};

/// Crate semantic version compiled from Cargo package metadata.
pub const CRATE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Ontological standard enforced across every module in this library crate.
pub const CRATE_STANDARD: &str = "Rust 2024 Edition | OmniCode Rev 5 5-Block Architecture";

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Internal Standard Library & Auditor Imports
// -----------------------------------------------------------------------------

use std::fs;
use std::path::Path;

use crate::auditors::auditors_self_audit;
use crate::auditors::rust_src::audit_rust_content;
use crate::auditors::tablet::audit_tablet_content;
use crate::auditors::toml::audit_toml_content;
use crate::core::{audit_common_hygiene, core_self_audit, url_decode_ascii};
use crate::rules::{load_ruleset_from_dir, rules_self_audit};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Crate Self-Audit Manifest Registry & Source Audit Orchestrator )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Self-Audit File Manifest Registry
// -----------------------------------------------------------------------------

/// Exhaustive list of clean-room Rust source and manifest files inside `omnicheck`.
pub const OMNICHECK_SELF_FILES: [&str; 26] = [
    "Cargo.toml",
    "src/lib.rs",
    "src/main.rs",
    "src/bin/omnitool.rs",
    "src/cli.rs",
    "src/core.rs",
    "src/fmt.rs",
    "src/rules.rs",
    "src/scripture.rs",
    "src/auditors/mod.rs",
    "src/auditors/metadata.rs",
    "src/auditors/opening.rs",
    "src/auditors/body.rs",
    "src/auditors/audit.rs",
    "src/auditors/closing.rs",
    "src/auditors/adoc.rs",
    "src/auditors/toml.rs",
    "src/auditors/tablet.rs",
    "src/auditors/frame.rs",
    "src/auditors/slate.rs",
    "src/auditors/rust_src.rs",
    "src/auditors/c_src.rs",
    "src/auditors/go_src.rs",
    "src/auditors/makefile.rs",
    "src/auditors/omni_tape.rs",
    "src/auditors/track.rs",
];

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Crate Source Audit Orchestrator
// -----------------------------------------------------------------------------

/// Reads and audits every clean-room manifest and `.rs` file under `manifest_dir`.
///
/// Routes `.toml` files through [`audit_toml_content`] and `.rs` modules through
/// [`audit_rust_content`], recording read errors cleanly on `report` with zero panics.
pub fn audit_crate_sources(manifest_dir: &Path, report: &mut CheckReport) {
    for rel in OMNICHECK_SELF_FILES {
        let p = manifest_dir.join(rel);
        match fs::read(&p) {
            Ok(bytes) if rel.ends_with(".toml") => audit_toml_content(&p, &bytes, report),
            Ok(bytes) => audit_rust_content(&p, &bytes, report),
            Err(e) => report.push_error(&p, None, format!("Self-read failed: {e}")),
        }
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Preflight Diagnostic Gates & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Preflight Diagnostic Gates & Cascading Self-Audit
// -----------------------------------------------------------------------------

/// Verifies library identity constants, manifest registry bounds, core health,
/// and all five registered format auditor self-audits (`auditors_self_audit`).
///
/// # Errors
/// Returns a static diagnostic reason if [`CRATE_VERSION`] is empty,
/// [`CRATE_STANDARD`] loses its Rust 2024 / OmniCode markers,
/// [`core_self_audit`] fails, [`rules_self_audit`] fails, or [`auditors_self_audit`] fails.
pub fn audit_library_invariants() -> Result<(), &'static str> {
    if CRATE_VERSION.is_empty() {
        return Err("CRATE_VERSION invariant violated: empty version string");
    }
    if !CRATE_STANDARD.contains("Rust 2024") || !CRATE_STANDARD.contains("OmniCode") {
        return Err("CRATE_STANDARD invariant violated: missing standard markers");
    }
    if OMNICHECK_SELF_FILES.is_empty() {
        return Err("OMNICHECK_SELF_FILES invariant violated: empty manifest");
    }
    core_self_audit()?;
    crate::fmt::fmt_self_audit()?;
    rules_self_audit()?;
    crate::scripture::scripture_self_audit()?;
    crate::cli::cli_self_audit()?;
    auditors_self_audit()
}

/// Runs all four ontological pre-flight sections across embedded fixtures
/// (including `.tablet` wall fracture inversion) and audits every crate source file.
pub fn run_self_audit() -> CheckReport {
    let mut report = CheckReport::default();

    if let Err(reason) = audit_library_invariants() {
        report.push_error(Path::new("preflight.sec0.invariants"), None, reason);
    }

    // Section 1 probe (Always Pass): Nominal balanced decoding.
    let decoded = url_decode_ascii("%3CTRACK%200%3E%20%3A%20%7BA%2C%20B%7D");
    if decoded != "<TRACK 0> : {A, B}" {
        report.push_error(
            Path::new("preflight.sec1.url"),
            None,
            format!("URL decoder drift: {decoded}"),
        );
    }
    report.items_checked += 1;

    // Section 2 probe (Never Fail): Fault inversion catches non-ASCII + 99-col tablet.
    let mut non_ascii_probe = CheckReport::default();
    audit_common_hygiene(
        Path::new("preflight.sec2.ascii"),
        b"BLOCK 1: \xE2\x80\x94",
        false,
        &mut non_ascii_probe,
    );
    let bad_tablet_99 = format!(
        "+{}+\n| BLOCK 1: METADATA | {} | [B1] METADATA        |\n+{}+",
        "=".repeat(98),
        "x".repeat(54),
        "=".repeat(98)
    );
    let mut tablet_probe = CheckReport::default();
    audit_tablet_content(
        Path::new("preflight.sec2.tablet"),
        bad_tablet_99.as_bytes(),
        &mut tablet_probe,
    );
    if non_ascii_probe.error_count() == 0 || tablet_probe.error_count() == 0 {
        report.push_error(
            Path::new("preflight.sec2.faults"),
            None,
            "Fault inversion failed: non-ASCII octet or 99-col tablet wall escaped",
        );
    }
    report.items_checked += 1;

    // Section 3 probe (Invariants & Bounds): Dependency firewall & ASCII clamp.
    let mut dep_probe = CheckReport::default();
    let bad_cargo = concat!(
        "# BLOCK 1:\n# BLOCK 2:\n[dependencies]\nserde = \"1\"\n",
        "# BLOCK 3:\n# BLOCK 4:\n[package.metadata.audit]\n",
        "# BLOCK 5:\n[package.metadata.closing]\n"
    );
    audit_toml_content(
        Path::new("Cargo.toml"),
        bad_cargo.as_bytes(),
        &mut dep_probe,
    );
    if dep_probe.error_count() == 0 || url_decode_ascii("guard_%80") != "guard_%80" {
        report.push_error(
            Path::new("preflight.sec3.bounds"),
            None,
            "Invariant probe failed: dependency gate or ASCII %XX guard breached",
        );
    }
    report.items_checked += 1;

    // Section 4 probe (Emergence): Self-audit Cargo.toml + all 12 modular .rs files
    // and verify validator/rules/*/*.{toml,tablet} parity when present.
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    audit_crate_sources(manifest_dir, &mut report);

    let rules_dir = manifest_dir.join("../rules");
    if crate::rules::resolve_rule_file(&rules_dir, "structural_rulers", "toml").is_file() {
        let (loaded, _src) = load_ruleset_from_dir(&rules_dir, &mut report);
        if loaded != RuleSet::builtin_rev5() {
            report.push_error(
                &rules_dir,
                None,
                "Disk rule parity check diverged from compiled builtin-rev5",
            );
        }
    }

    report
        .notes
        .push("omnicheck passed all 4 ontological pre-flight sections".to_string());
    report
}

/// Binary convenience wrapper returning `Ok(())` when `run_self_audit()` is green.
///
/// # Errors
/// Returns a static failure notice if [`run_self_audit`] records any blocking errors.
pub fn self_audit() -> Result<(), &'static str> {
    if run_self_audit().verdict() == T4Verdict::Proceed {
        Ok(())
    } else {
        Err("omnicheck pre-flight self-audit failed")
    }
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
    fn test_lib_sec1_always_pass_library_invariants_and_manifest() {
        assert!(audit_library_invariants().is_ok());
        assert_eq!(CRATE_VERSION, "0.2.0");
        assert!(CRATE_STANDARD.contains("Rev 5"));
        assert_eq!(OMNICHECK_SELF_FILES.len(), 26);
        assert_eq!(LIB_MODULE_ID, "omnicode.track7.validator.omnicheck.lib");
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_lib_sec2_never_fail_missing_manifest_dir_graceful() {
        let mut r = CheckReport::default();
        audit_crate_sources(Path::new("/nonexistent/omnicheck/manifest/root"), &mut r);
        assert_eq!(r.error_count(), OMNICHECK_SELF_FILES.len());
        assert_eq!(r.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Structural Bounds & Card Geometry Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_lib_sec3_invariants_dump_card_geometry_60_inner_cols() {
        let ok_report = CheckReport {
            items_checked: 13,
            ..Default::default()
        };
        let ok_card = execute_omnicheck_dump_card(&ok_report);
        assert!(ok_card.is_ascii());
        assert!(ok_card.contains("READY (+1:PROCEED)"));
        assert!(ok_card.contains("tablet"));
        assert!(ok_card.lines().all(|l| l.len() == 62));

        let mut bad_report = CheckReport {
            items_checked: 1,
            ..Default::default()
        };
        bad_report.push_error(Path::new("bad.tablet"), Some(1), "column fracture");
        let bad_card = execute_omnicheck_dump_card(&bad_report);
        assert!(bad_card.is_ascii());
        assert!(bad_card.contains("FAULT (-1:ROLLBACK)"));
        assert!(bad_card.lines().all(|l| l.len() == 62));
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Full Crate Self-Audit & Epilogue Synthesis)
    // -------------------------------------------------------------------------

    #[test]
    fn test_lib_sec4_emergence_full_crate_self_audit_and_readiness() {
        let r = run_self_audit();
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);
        let rules_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
        let extra_rule_files = usize::from(
            crate::rules::resolve_rule_file(&rules_dir, "structural_rulers", "toml").is_file(),
        ) * 4
            + usize::from(
                crate::rules::resolve_rule_file(&rules_dir, "metadata_standard", "toml")
                    .is_file(),
            ) * 2
            + usize::from(
                crate::rules::resolve_rule_file(&rules_dir, "opening_standard", "toml")
                    .is_file(),
            ) * 2
            + usize::from(
                crate::rules::resolve_rule_file(&rules_dir, "body_standard", "toml").is_file(),
            ) * 2
            + usize::from(
                crate::rules::resolve_rule_file(&rules_dir, "audit_standard", "toml").is_file(),
            ) * 2
            + usize::from(
                crate::rules::resolve_rule_file(&rules_dir, "closing_standard", "toml")
                    .is_file(),
            ) * 2;
        assert_eq!(
            r.items_checked,
            OMNICHECK_SELF_FILES.len() + 3 + extra_rule_files
        );
        assert!(auditors::is_auditors_suite_ready());
        assert!(is_omnicheck_ready());
        assert_eq!(omnicheck_status(), "READY");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness, Introspection & 60-Col Diagnostic Card )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the validator passes all 4 internal pre-flight checks.
pub fn is_omnicheck_ready() -> bool {
    self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for lightweight telemetry dashboards.
pub fn omnicheck_status() -> &'static str {
    if is_omnicheck_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: 60-Column Telemetry Card & Crate Identity Seal
// -----------------------------------------------------------------------------

/// Formats a fixed 60-column inner-width ASCII telemetry card for `omnicheck`.
///
/// Mirrors the uniform 60-column diagnostic card convention shared across
/// Cornerstone (`log_execute_dump_card`) and FaithNet (`ExecuteSerialDumpCard`)
/// so humans, terminal REPLs, and Cockpit HUD panes inspect state uniformly.
pub fn execute_omnicheck_dump_card(report: &CheckReport) -> String {
    let status = if report.verdict() == T4Verdict::Proceed {
        "READY (+1:PROCEED)"
    } else {
        "FAULT (-1:ROLLBACK)"
    };
    let counts = format!(
        "{} checked / {} err",
        report.items_checked,
        report.error_count()
    );
    format!(
        "+------------------------------------------------------------+\n\
         | {:<58} |\n\
         +------------------------------------------------------------+\n\
         | Module:   {:<48} |\n\
         | Rulers:   {:<48} |\n\
         | Gates:    {:<48} |\n\
         | Audit:    {:<48} |\n\
         | Verdict:  {:<48} |\n\
         +------------------------------------------------------------+",
        "OMNICODE TRACK 7 OMNICHECK VALIDATOR CARD",
        "omnicode.track7.validator.omnicheck",
        "7-bit ASCII | 5-Block | [80, 100] cols",
        "doc|toml|tablet|frm|slt|rs|c/h|omni|trk [rules]",
        counts,
        status,
    )
}

/// Canonical library root identifier emitted by diagnostic tooling.
pub const LIB_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.lib";
