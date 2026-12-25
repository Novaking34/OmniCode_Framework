// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( OmniCode .omni / .tape Auditor: W^X, 5-Block Spine & Spatial Framing )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/omnicode/omni_tape/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.omni_tape
// @layer         Track 7: Automated Toolchain - OmniCode .omni/.tape Auditor
// @archetype     operational | omnicode_source_auditor
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Audit Native .omni Objects & .tape Ribbons Without Freezing Grammar
// @maturity      Rev 5 5-Block Hardened | W^X + Spine Guard (tier_1 Safe)
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) bytes per audited `.omni` or `.tape` source file
// @seams         in: core::audit_common_hygiene | out: track + cli omni cmd
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces 7-bit printable ASCII, W^X (no `#!` shebangs), and
//                   `<= 80` col `====` banners.
//                3. Enforces `.tape` 5-Block spine (`METADATA..HEAD..BODY..AUDIT..REEL`)
//                   on active non-comment lines while leaving `tier_1` grammar free.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Audits native OmniCode `.omni` assembly objects and `.tape` keyword ribbons
//   for Rev 5 framing compliance, ASCII cleanliness, W^X passivity, and `.tape`
//   5-Block envelope integrity without freezing unquarantined `tier_1_working`
//   keywords or application expressions.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks `.omni` and `.tape` files for the same plain-text hygiene, readable
//   100-column margins, and ordered `METADATA -> HEAD -> BODY -> AUDIT -> REEL`
//   sections while giving builders room to evolve new ribbons.
//
//   ### For Language Architects & Transpiler Builders:
//   Scans strictly stripped non-comment lines when locating `.tape` envelope
//   sections so comment banners or doc lists mentioning `METADATA..REEL` never
//   produce ordering false positives.
// =============================================================================

//! Structural and W^X framing auditor for native `.omni` and `.tape` sources.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Imports & Canonical 5-Block Tape Spine Table )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Core Hygiene Imports
// -----------------------------------------------------------------------------

use std::path::Path;

use crate::core::{CheckReport, T4Verdict, audit_common_hygiene_with_rules};
use crate::rules::RuleSet;

/// Canonical monotonic top-level section sequence for `.tape` ribbons.
pub const TAPE_SPINE_KEYWORDS: [&str; 5] = ["METADATA", "HEAD", "BODY", "AUDIT", "REEL"];

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Comment Stripping, Spine Order & Spatial Framing Checks )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Comment Stripping & Token Classification Helpers
// -----------------------------------------------------------------------------

/// Strips `# ...` comments outside quoted strings on a single `.omni`/`.tape` line.
fn strip_hash_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_quote = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            let escaped = i > 0 && bytes[i - 1] == b'\\';
            if !escaped {
                in_quote = !in_quote;
            }
        } else if b == b'#' && !in_quote {
            return &line[..i];
        }
        i += 1;
    }
    line
}

/// Returns `true` when `trimmed_code` opens with a standalone section `kw`.
fn opens_spine_keyword(trimmed_code: &str, kw: &str) -> bool {
    let Some(rest) = trimmed_code.strip_prefix(kw) else {
        return false;
    };
    rest.is_empty()
        || rest.starts_with(char::is_whitespace)
        || rest.starts_with('[')
        || rest.starts_with('{')
        || rest.starts_with('<')
        || rest.starts_with('(')
}

/// Counts spatial border delimiters (`[`, `{`, `<`, `(`) present on active code.
fn count_spatial_borders(code: &str) -> usize {
    code.bytes()
        .filter(|b| matches!(*b, b'[' | b'{' | b'<' | b'('))
        .count()
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Primary `.omni` / `.tape` Structural Auditor Pass
// -----------------------------------------------------------------------------

/// Audits native `.omni` and `.tape` files using a loaded [`RuleSet`].
///
/// ### For Everyday Builders & Non-Programmers
/// Checks that `.omni` and `.tape` files keep Block 1..5 walls, fit inside the
/// configured column limit, stay passive plain data (no `#!` shebangs), and
/// maintain all five `.tape` ribbon sections (`METADATA`, `HEAD`, `BODY`,
/// `AUDIT`, `REEL`).
///
/// ### For Systems Programmers & Future API Consumers
/// Enforces optional `#!` shebang rejection and [`audit_common_hygiene_with_rules`],
/// validates monotonic `rules.tape_spine` ordering on `.tape` non-comment lines,
/// and emits advisories when spatial borders or `rules.flow_operators` are absent.
pub fn audit_omni_tape_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    report.items_checked += 1;

    if rules.forbid_shebang && raw.starts_with(b"#!") {
        report.push_error(
            path,
            Some(1),
            "W^X violation: OmniCode .omni/.tape must not begin with '#!' shebang",
        );
    }

    let Some(text) = audit_common_hygiene_with_rules(path, raw, true, rules, report) else {
        return;
    };

    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("omni");
    let is_tape = ext == "tape";
    let mut spine_lines: Vec<Option<usize>> = vec![None; rules.tape_spine.len()];
    let mut border_count = 0usize;
    let mut has_flow_op = false;

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let code = strip_hash_comment(line).trim();
        if code.is_empty() {
            continue;
        }
        border_count += count_spatial_borders(code);
        if rules
            .flow_operators
            .iter()
            .any(|op| code.contains(op.as_str()))
        {
            has_flow_op = true;
        }
        if is_tape {
            for (k_idx, kw) in rules.tape_spine.iter().enumerate() {
                if opens_spine_keyword(code, kw) && spine_lines[k_idx].is_none() {
                    spine_lines[k_idx] = Some(line_no);
                }
            }
        }
    }

    if is_tape {
        let mut prev_line = 0usize;
        for (k_idx, kw) in rules.tape_spine.iter().enumerate() {
            match spine_lines[k_idx] {
                Some(line_no) => {
                    if line_no < prev_line {
                        report.push_error(
                            path,
                            Some(line_no),
                            format!("Out-of-order .tape spine section '{kw}'"),
                        );
                    }
                    prev_line = line_no;
                }
                None => report.push_error(
                    path,
                    None,
                    format!("Tape missing mandatory top-level '{kw}' envelope section"),
                ),
            }
        }
    }

    if border_count == 0 {
        report.push_warn(
            path,
            None,
            "OmniCode source contains no spatial border groups (`[ ]`, `{ }`, `< >`)",
        );
    } else if !has_flow_op {
        report.push_warn(
            path,
            None,
            "OmniCode source contains no directional flow operators (`-->`, `:=`, `<=>`)",
        );
    }

    crate::auditors::metadata::audit_metadata_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::OmniTape,
        rules,
        report,
    );
    crate::auditors::opening::audit_opening_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::OmniTape,
        rules,
        report,
    );
    crate::auditors::body::audit_body_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::OmniTape,
        rules,
        report,
    );
    crate::auditors::audit::audit_audit_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::OmniTape,
        rules,
        report,
    );
    crate::auditors::closing::audit_closing_with_rules(
        path,
        &text,
        crate::auditors::metadata::MetadataFileKind::OmniTape,
        rules,
        report,
    );

    report.push_trace(
        "omni-tape",
        path,
        format!(
            "{} lines; 5-Block, <={} cols, kind=.{ext}, borders={border_count}",
            text.lines().count(),
            rules.max_line_cols
        ),
    );
}

/// Audits native `.omni` and `.tape` files using compiled Rev 5 defaults.
pub fn audit_omni_tape_content(path: &Path, raw: &[u8], report: &mut CheckReport) {
    let defaults = RuleSet::builtin_rev5();
    audit_omni_tape_content_with_rules(path, raw, &defaults, report);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Suite )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal Omni/Tape Auditor Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) pure in-memory preflight checks over `.omni` and `.tape` rules.
///
/// Verifies nominal `.tape` and `.omni` fixtures pass with zero issues and one
/// trace, while `#!` shebangs and missing `.tape` spine keywords trigger `Rollback`.
///
/// # Errors
/// Returns a static diagnostic string if `.tape` spine or W^X checks drift.
pub fn omni_tape_self_audit() -> Result<(), &'static str> {
    let valid_tape = "# BLOCK 1:\nMETADATA [ Probe ] { [ X ] --> [ Y ] }\n\
                      # BLOCK 2:\nHEAD [ H ] { [ A ] }\n\
                      # BLOCK 3:\nBODY [ B ] { [ C ] }\n\
                      # BLOCK 4:\nAUDIT [ A ] { [ D ] }\n\
                      # BLOCK 5:\nREEL [ R ] { [ E ] }\n";
    let mut ok = CheckReport::default();
    audit_omni_tape_content(Path::new("probe.ok.tape"), valid_tape.as_bytes(), &mut ok);
    if ok.verdict() != T4Verdict::Proceed || !ok.issues.is_empty() || ok.traces.len() != 1 {
        return Err("omni_tape self-audit failed: valid .tape fixture rejected");
    }

    let missing_reel = "# BLOCK 1:\nMETADATA [ P ] { [ X ] --> [ Y ] }\n\
                        # BLOCK 2:\nHEAD [ H ] {}\n# BLOCK 3:\nBODY [ B ] {}\n\
                        # BLOCK 4:\nAUDIT [ A ] {}\n# BLOCK 5:\n";
    let mut bad = CheckReport::default();
    audit_omni_tape_content(Path::new("probe.bad.tape"), missing_reel.as_bytes(), &mut bad);
    if bad.verdict() != T4Verdict::Rollback {
        return Err("omni_tape self-audit failed: missing REEL escaped");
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
    use crate::core::Severity;

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_omni_tape_sec1_always_pass_valid_tape_and_omni() {
        let tape = "# BLOCK 1:\nMETADATA [ M ] { [ A ] --> [ B ] }\n\
                    # BLOCK 2:\nHEAD [ H ] {}\n# BLOCK 3:\nBODY [ B ] {}\n\
                    # BLOCK 4:\nAUDIT [ A ] {}\n# BLOCK 5:\nREEL [ R ] {}\n";
        let mut r1 = CheckReport::default();
        audit_omni_tape_content(Path::new("ok.tape"), tape.as_bytes(), &mut r1);
        assert_eq!(r1.verdict(), T4Verdict::Proceed);
        assert!(r1.issues.is_empty());
        assert_eq!(r1.traces.len(), 1);
        assert!(r1.traces[0].contains("[TRACE] [omni-tape] ok.tape:"));

        let omni = "# BLOCK 1:\n[ Manifest ] --> { Block1 }\n\
                    # BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
        let mut r2 = CheckReport::default();
        audit_omni_tape_content(Path::new("ok.omni"), omni.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Proceed);
        assert!(r2.issues.is_empty());
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_omni_tape_sec2_never_fail_rejects_shebang_and_broken_spine() {
        let shebang = "#!/bin/sh\n# BLOCK 1:\n[ A ] --> [ B ]\n\
                       # BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
        let mut r1 = CheckReport::default();
        audit_omni_tape_content(Path::new("bad.omni"), shebang.as_bytes(), &mut r1);
        assert_eq!(r1.verdict(), T4Verdict::Rollback);

        let swapped = "# BLOCK 1:\nHEAD [ H ] { [ A ] --> [ B ] }\n\
                       # BLOCK 2:\nMETADATA [ M ] {}\n# BLOCK 3:\nBODY [ B ] {}\n\
                       # BLOCK 4:\nAUDIT [ A ] {}\n# BLOCK 5:\nREEL [ R ] {}\n";
        let mut r2 = CheckReport::default();
        audit_omni_tape_content(Path::new("swap.tape"), swapped.as_bytes(), &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Comment Spine Immunity & Flow Advisory)
    // -------------------------------------------------------------------------

    #[test]
    fn test_omni_tape_sec3_invariants_ignores_comments_and_warns_noflow() {
        let src = "# BLOCK 1: REEL METADATA AUDIT in comment\n\
                   [ Manifest = [ Passive ] ]\n\
                   # BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
        let mut r = CheckReport::default();
        audit_omni_tape_content(Path::new("static.omni"), src.as_bytes(), &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert_eq!(r.issues.len(), 1);
        assert_eq!(r.issues[0].severity, Severity::Warn);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_omni_tape_sec4_emergence_self_audit_and_readiness() {
        assert!(omni_tape_self_audit().is_ok());
        assert!(is_omni_tape_auditor_ready());
        assert_eq!(omni_tape_auditor_status(), "READY");
        assert_eq!(
            OMNI_TAPE_AUDITOR_ID,
            "omnicode.track7.validator.omnicheck.auditors.omni_tape"
        );
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Omni/Tape Auditor Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the `.omni`/`.tape` auditor passes [`omni_tape_self_audit`].
pub fn is_omni_tape_auditor_ready() -> bool {
    omni_tape_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 auditor health checks.
pub fn omni_tape_auditor_status() -> &'static str {
    if is_omni_tape_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Omni/Tape Auditor Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the `.omni` and `.tape` structural auditor.
pub const OMNI_TAPE_AUDITOR_ID: &str =
    "omnicode.track7.validator.omnicheck.auditors.omni_tape";
