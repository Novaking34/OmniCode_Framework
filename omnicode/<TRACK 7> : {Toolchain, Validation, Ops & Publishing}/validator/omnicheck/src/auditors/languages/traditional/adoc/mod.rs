// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( AsciiDoc Auditor: Implicit 5-Block Prose, Delimiters, Links & Compiler )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/traditional/adoc/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.adoc
// @layer         Track 7: Automated Toolchain - AsciiDoc Format Auditor
// @archetype     operational | adoc_syntax_and_link_auditor
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Enforce Implicit 5-Block AsciiDoc, Delimiters & Real File Links
// @maturity      Rev 5 5-Block Hardened | Dual-State Delimiter & Link Engine
// @chassis       zero-deps | Rust 2024 std-only (optional asciidoctor probe)
// @scale         O(N) bytes in-memory scan; optional subprocess asciidoctor gate
// @seams         in: core::{audit_common_hygiene, CheckReport} | out: lib + track
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Tracks `////` independently from `----` listing blocks.
//                3. Verifies all local non-fence `link:<target>` paths on disk.
//                4. Degrades with advisory warning if `asciidoctor` is absent.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Validates clean-room AsciiDoc manuals (`.adoc`) for plain 7-bit ASCII,
//   hidden 5-Block structural walls (`////` comment blocks <= 100 cols),
//   balanced `----` code listings, suppressed scaffold headings, live local
//   cross-reference links, and clean `asciidoctor --failure-level=WARN` builds.
//
//   ### For Everyday Builders & Non-Programmers:
//   Acts like an editor proofreading every manual before publication: catches
//   broken file links, unclosed code boxes, accidental scaffold titles, and
//   smart quotes that garble plain terminals.
//
//   ### For Systems Programmers & Crate Architects:
//   Implements an orthogonal two-flag delimiter FSM (`in_comment` vs
//   `in_listing`) decoupled from external compiler execution (`run_compiler`
//   toggle) so micro unit tests and `adoc_self_audit()` run purely in memory.
// =============================================================================

//! Structural and link integrity auditor for pure-ASCII AsciiDoc (`.adoc`) docs.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Library & Core Hygiene Imports )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Crate Core Imports
// -----------------------------------------------------------------------------

use std::path::Path;
use std::process::Command;

use crate::core::{
    CheckReport, ScopeMode, T4Verdict, audit_common_hygiene_scoped, detect_audit_scope,
    is_scaffold_heading_with, url_decode_ascii,
};
use crate::rules::RuleSet;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( AsciiDoc Fence Machine, Local Link Resolver & Asciidoctor Runner )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Dual-State Comment & Listing Delimiter Engine
// -----------------------------------------------------------------------------

/// Audits an AsciiDoc document using a supplied [`RuleSet`].
///
/// ### For Everyday Builders & Non-Programmers
/// Scans `.adoc` guides line by line to make sure invisible comment walls close
/// cleanly, example code blocks never trap real errors, and clickable file links
/// actually exist in the repository.
///
/// ### For Systems Programmers & Future API Consumers
/// Tracks `////` comment blocks independently of `----` listing blocks so
/// example snippets never toggle comment parsing (and vice versa). Inside `////`
/// walls, line length stays bounded at `rules.max_line_cols`; outside listings,
/// every local `link:<target>[...]` resolves on disk via [`verify_adoc_links_on_line`].
/// Audits an AsciiDoc document using a supplied [`RuleSet`] and explicit [`ScopeMode`].
pub fn audit_adoc_content_scoped(
    path: &Path,
    raw: &[u8],
    run_compiler: bool,
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let raw_str = std::str::from_utf8(raw).unwrap_or("");
    let scope = detect_audit_scope(path, raw_str, scope_mode);
    let Some(text) = audit_common_hygiene_scoped(path, raw, false, rules, scope, report) else {
        return;
    };
    let scope = detect_audit_scope(path, &text, scope_mode);
    let eff_adoc_max = crate::core::effective_adoc_max_line_cols(&text, rules);
    let lines: Vec<&str> = text.lines().collect();

    let mut in_comment = false;
    let mut in_listing = false;
    let mut in_literal = false;
    let mut comment_open_line = 0usize;
    let mut listing_open_line = 0usize;
    let mut literal_open_line = 0usize;

    for (idx, line) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let trimmed = line.trim();

        if trimmed == "////" && !in_listing && !in_literal {
            in_comment = !in_comment;
            if in_comment {
                comment_open_line = line_no;
            }
            continue;
        }
        if trimmed == "----" && !in_comment && !in_literal {
            in_listing = !in_listing;
            if in_listing {
                listing_open_line = line_no;
            }
            continue;
        }
        if trimmed == "...." && !in_comment && !in_listing {
            in_literal = !in_literal;
            if in_literal {
                literal_open_line = line_no;
            }
            continue;
        }

        if in_comment {
            let is_closed_vault = crate::core::is_sovereign_vault_line(line, rules.vault_cols);
            let is_open_beam = crate::core::is_open_border_beam(line, rules.adoc_ceiling_cols);
            if !is_closed_vault && !is_open_beam && line.len() > eff_adoc_max {
                report.push_error(
                    path,
                    Some(line_no),
                    format!("Comment block line {} > {eff_adoc_max} cols", line.len()),
                );
            }
            continue;
        }

        if line.len() > eff_adoc_max {
            report.push_error(
                path,
                Some(line_no),
                format!("AsciiDoc line {} > {eff_adoc_max} cols", line.len()),
            );
        }

        if !in_listing && !in_literal && trimmed.starts_with('=') {
            let hashes = trimmed.bytes().take_while(|&b| b == b'=').count();
            let rest = &trimmed[hashes..];
            if hashes <= 6
                && rest.starts_with(' ')
                && is_scaffold_heading_with(rest.trim(), &rules.scaffold_heads)
            {
                report.push_error(
                    path,
                    Some(line_no),
                    format!("Exposed Block scaffold heading '{trimmed}' (must be implicit)"),
                );
            }
        }

        if !in_listing && !in_literal && !trimmed.starts_with("//") {
            verify_adoc_links_on_line(path, line_no, line, report);
        }
    }

    if in_comment {
        report.push_error(
            path,
            Some(comment_open_line),
            "Unclosed AsciiDoc comment delimiter '////'",
        );
    }
    if in_listing {
        report.push_error(
            path,
            Some(listing_open_line),
            "Unclosed AsciiDoc listing delimiter '----'",
        );
    }
    if in_literal {
        report.push_error(
            path,
            Some(literal_open_line),
            "Unclosed AsciiDoc literal delimiter '....'",
        );
    }

    if crate::core::is_tagged_open_border_adoc_doc(&text) {
        for (ln, msg) in
            crate::core::audit_tagged_open_border_pairs(&lines, false, rules.adoc_ceiling_cols)
        {
            report.push_error(path, Some(ln), msg);
        }
        for (ln, msg) in crate::core::audit_optional_page_markers(&lines, false) {
            report.push_error(path, Some(ln), msg);
        }
        let b1_ln = lines
            .iter()
            .position(|l| crate::core::is_block_banner_line(l, "BLOCK 1:"))
            .map_or(usize::MAX, |i| i + 1);
        let b2_ln = lines
            .iter()
            .position(|l| crate::core::is_block_banner_line(l, "BLOCK 2:"))
            .map_or(lines.len() + 1, |i| i + 1);
        if let Some((start_ln, end_ln)) =
            crate::core::find_open_border_adoc_span(&lines, b1_ln, b2_ln, rules.adoc_ceiling_cols)
        {
            for (rel_idx, &bline) in lines[start_ln - 1..end_ln].iter().enumerate() {
                if bline.trim().is_empty() {
                    report.push_error(
                        path,
                        Some(start_ln + rel_idx),
                        concat!(
                            "AsciiDoc Block 1 Header contains blank line ",
                            "(attribute header must stay unbroken)"
                        ),
                    );
                }
            }
        }
    }

    if run_compiler {
        run_asciidoctor_warn_check(path, report);
    }

    if scope.has_block(1) {
        crate::auditors::metadata::audit_metadata_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::Adoc,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(2) {
        crate::auditors::opening::audit_opening_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::Adoc,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(3) {
        crate::auditors::body::audit_body_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::Adoc,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(4) {
        crate::auditors::audit::audit_audit_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::Adoc,
            rules,
            scope,
            report,
        );
    }
    if scope.has_block(5) {
        crate::auditors::closing::audit_closing_scoped(
            path,
            &text,
            crate::auditors::metadata::MetadataFileKind::Adoc,
            rules,
            scope,
            report,
        );
    }

    let line_count = text.lines().count();
    let mode = if run_compiler {
        "5-Block + ASCII + links + asciidoctor"
    } else {
        "5-Block + ASCII + links"
    };
    report.push_trace("adoc", path, format!("{line_count} lines; {mode}"));
}

/// Audits an AsciiDoc document using a supplied [`RuleSet`] and [`ScopeMode::Auto`].
pub fn audit_adoc_content_with_rules(
    path: &Path,
    raw: &[u8],
    run_compiler: bool,
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_adoc_content_scoped(path, raw, run_compiler, rules, ScopeMode::Auto, report);
}

/// Audits an AsciiDoc document using compiled Rev 5 defaults.
pub fn audit_adoc_content(
    path: &Path,
    raw: &[u8],
    run_compiler: bool,
    report: &mut CheckReport,
) {
    let defaults = RuleSet::builtin_rev5();
    audit_adoc_content_with_rules(path, raw, run_compiler, &defaults, report);
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Local Relative Link Target Verifier
// -----------------------------------------------------------------------------

fn strip_inline_backticks(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut in_bt = false;
    for ch in line.chars() {
        if ch == '`' {
            in_bt = !in_bt;
            out.push(' ');
        } else if in_bt {
            out.push(' ');
        } else {
            out.push(ch);
        }
    }
    out
}

/// Checks every `link:<target>[...]` and local file `xref:<target>[...]` macro on `line`.
///
/// Strips inline backtick spans first so documentation syntax examples never trigger false
/// errors, skips external `http(s)://` links, intra-document `xref:` section IDs, and
/// whitespace tokens, and flags nonexistent local targets with exact 1-based line numbers.
pub fn verify_adoc_links_on_line(
    path: &Path,
    line_no: usize,
    line: &str,
    report: &mut CheckReport,
) {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let scan = strip_inline_backticks(line);
    for (macro_kw, is_xref) in [("link:", false), ("xref:", true)] {
        let mut search_from = 0usize;
        while let Some(rel) = scan[search_from..].find(macro_kw) {
            let start = search_from + rel;
            if start > 0 {
                let prev = scan.as_bytes()[start - 1];
                if prev.is_ascii_alphanumeric() || prev == b'_' {
                    search_from = start + macro_kw.len();
                    continue;
                }
            }
            let target_start = start + macro_kw.len();
            let Some(bracket_rel) = scan[target_start..].find('[') else {
                break;
            };
            let raw_target = &scan[target_start..target_start + bracket_rel];
            search_from = target_start + bracket_rel + 1;

            if raw_target.is_empty()
                || raw_target.contains(' ')
                || raw_target.starts_with("http://")
                || raw_target.starts_with("https://")
            {
                continue;
            }
            if is_xref && !raw_target.contains(".adoc") && !raw_target.contains('/') {
                continue;
            }

            let no_frag = raw_target.split('#').next().unwrap_or(raw_target);
            if no_frag.is_empty() {
                continue;
            }
            let decoded = url_decode_ascii(no_frag);
            let candidate = parent.join(&decoded);
            if !candidate.exists() {
                let label = if is_xref { "xref" } else { "link" };
                report.push_error(
                    path,
                    Some(line_no),
                    format!(
                        "Broken AsciiDoc {label} target '{raw_target}' -> {}",
                        candidate.display()
                    ),
                );
            }
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: External `asciidoctor` Warning Gate
// -----------------------------------------------------------------------------

/// Invokes `asciidoctor --failure-level=WARN -o /dev/null` on a real `.adoc` file.
///
/// Emits a non-blocking warning if `asciidoctor` is absent from `PATH` so offline
/// rescue shells can still run structural checks cleanly.
fn run_asciidoctor_warn_check(path: &Path, report: &mut CheckReport) {
    let output = Command::new("asciidoctor")
        .env("TMPDIR", std::env::temp_dir())
        .arg("--failure-level=WARN")
        .arg("-o")
        .arg("/dev/null")
        .arg(path)
        .output();
    match output {
        Ok(out) if out.status.success() => {}
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            report.push_error(
                path,
                None,
                format!("asciidoctor --failure-level=WARN failed: {stderr}"),
            );
        }
        Err(e) => {
            report.push_warn(path, None, format!("asciidoctor unavailable in PATH: {e}"));
        }
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Self-Audit Probe & Four-Section Ontological Unit Suite )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal AsciiDoc Auditor Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes fast O(1) pure-memory self-checks for the AsciiDoc auditor.
///
/// Verifies nominal implicit 5-Block acceptance (`run_compiler = false`) plus
/// fault inversion on unclosed `----` delimiters and exposed `== Block N` headings.
///
/// # Errors
/// Returns a static diagnostic reason if valid docs fail or broken fixtures pass.
pub fn adoc_self_audit() -> Result<(), &'static str> {
    let valid_doc = concat!(
        "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
        "= Probe Title\n\n== Purpose\n\nPlain body.\n"
    );
    let mut ok_report = CheckReport::default();
    audit_adoc_content(
        Path::new("adoc.probe.ok.adoc"),
        valid_doc.as_bytes(),
        false,
        &mut ok_report,
    );
    if ok_report.verdict() != T4Verdict::Proceed {
        return Err("adoc self-audit failed: valid implicit document rejected");
    }

    let unclosed_doc = "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n----\nx\n";
    let mut fence_report = CheckReport::default();
    audit_adoc_content(
        Path::new("adoc.probe.fence.adoc"),
        unclosed_doc.as_bytes(),
        false,
        &mut fence_report,
    );
    if fence_report.verdict() != T4Verdict::Rollback {
        return Err("adoc self-audit failed: unclosed listing fence escaped");
    }

    let exposed_doc = concat!(
        "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
        "== Block 2\n"
    );
    let mut head_report = CheckReport::default();
    audit_adoc_content(
        Path::new("adoc.probe.heading.adoc"),
        exposed_doc.as_bytes(),
        false,
        &mut head_report,
    );
    if head_report.verdict() != T4Verdict::Rollback {
        return Err("adoc self-audit failed: exposed Block scaffold heading escaped");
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

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_adoc_sec1_always_pass_implicit_doc() {
        let doc = concat!(
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
            "= Clean Title\n\n== Purpose\n\n[source,text]\n----\n",
            "link:nonexistent_inside_fence.adoc[ok]\n----\n"
        );
        let mut r = CheckReport::default();
        audit_adoc_content(Path::new("clean.adoc"), doc.as_bytes(), false, &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_adoc_sec2_never_fail_catches_unclosed_fences_and_links() {
        let broken = concat!(
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
            "----\nlink:missing_outside_check.adoc[broken]\n"
        );
        let mut r = CheckReport::default();
        audit_adoc_content(Path::new("broken.adoc"), broken.as_bytes(), false, &mut r);
        assert!(r.error_count() >= 1);

        let missing_link = concat!(
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
            "See link:definitely_missing_target.adoc[here].\n"
        );
        let mut r2 = CheckReport::default();
        audit_adoc_content(Path::new("link.adoc"), missing_link.as_bytes(), false, &mut r2);
        assert_eq!(r2.error_count(), 1);

        let missing_xref = concat!(
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
            "See xref:missing_sibling.adoc#sec[here] and <<local-sec>>.\n"
        );
        let mut r3 = CheckReport::default();
        audit_adoc_content(Path::new("xref.adoc"), missing_xref.as_bytes(), false, &mut r3);
        assert_eq!(r3.error_count(), 1);

        let literal_doc = concat!(
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
            "....\nlink:not_checked_inside_literal.adoc[ok]\n"
        );
        let mut r4 = CheckReport::default();
        audit_adoc_content(Path::new("lit.adoc"), literal_doc.as_bytes(), false, &mut r4);
        assert!(r4.issues.iter().any(|i| i.message.contains("Unclosed AsciiDoc literal")));
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Structural Bounds & Mathematical Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_adoc_sec3_invariants_rejects_scaffold_heading() {
        let bad_head = concat!(
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
            "== Block 2 (Opening)\n"
        );
        let mut r = CheckReport::default();
        audit_adoc_content(Path::new("h.adoc"), bad_head.as_bytes(), false, &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);

        let mut r_skip = CheckReport::default();
        let comment_and_bt = concat!(
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
            "// HOW : Example link:path/file.rs[f] in single-line comment\n",
            "Inline `link:path/file.rs[bt]` and xref:same-file-anchor[ok].\n",
            "....\nlink:literal_example.rs[lit]\n....\n"
        );
        audit_adoc_content(Path::new("skip.adoc"), comment_and_bt.as_bytes(), false, &mut r_skip);
        assert_eq!(r_skip.verdict(), T4Verdict::Proceed, "{:?}", r_skip.issues);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_adoc_sec4_emergence_long_comment_inside_wall_rejected() {
        let rules = RuleSet::builtin_rev5();
        let over = format!(
            "////\nBLOCK 1:\n{}\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n",
            "x".repeat(crate::core::LEGACY_ADOC_MAX_LINE_COLS + 1)
        );
        let mut r = CheckReport::default();
        audit_adoc_content(Path::new("wall.adoc"), over.as_bytes(), false, &mut r);
        assert_eq!(r.verdict(), T4Verdict::Rollback);

        let modern_b1 = concat!(
            "// ===[ BLOCK 1: METADATA ]=================================================",
            " tag::block-1-metadata[]\n"
        );
        let modern_over = format!(
            "{modern_b1}{}\n// BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",
            "x".repeat(rules.adoc_max_line_cols + 1)
        );
        let mut rm = CheckReport::default();
        audit_adoc_content(Path::new("modern_over.adoc"), modern_over.as_bytes(), false, &mut rm);
        assert_eq!(rm.verdict(), T4Verdict::Rollback);

        let beam = "=".repeat(crate::core::SOVEREIGN_VAULT_COLS);
        let bad_wall = format!(
            "////\n{beam}\nBLOCK 1:\n|| illegal side wall ||\n{beam}\n////\n\
             ////\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n"
        );
        let mut rw = CheckReport::default();
        audit_adoc_content(Path::new("open_bad_wall.adoc"), bad_wall.as_bytes(), false, &mut rw);
        assert_eq!(rw.verdict(), T4Verdict::Rollback);
        assert!(rw.issues.iter().any(|i| i.message.contains("side walls")));

        let prose_300 = format!(
            "////\nBLOCK 1:\nBLOCK 2:\nBLOCK 3:\nBLOCK 4:\nBLOCK 5:\n////\n\
             = Open Guide\n\n{}\n",
            "word ".repeat(60)
        );
        let mut rok = CheckReport::default();
        audit_adoc_content(Path::new("open_long.adoc"), prose_300.as_bytes(), false, &mut rok);
        assert_eq!(rok.verdict(), T4Verdict::Proceed, "{:?}", rok.issues);
        let long_in_beam = "word ".repeat(60);
        let beam_errs_legacy = crate::auditors::metadata::inspect_open_border_adoc_span(
            &[&beam, "@project OmniCode", &long_in_beam, &beam],
            1,
            "Open Beam",
            crate::core::SOVEREIGN_VAULT_COLS,
            crate::core::LEGACY_ADOC_MAX_LINE_COLS,
        );
        assert!(beam_errs_legacy.is_empty(), "{beam_errs_legacy:?}");

        let short_beam = "=".repeat(rules.adoc_ceiling_cols);
        let beam_errs_modern = crate::auditors::metadata::inspect_open_border_adoc_span(
            &[&short_beam, ":doc-project: OmniCode", &short_beam],
            1,
            "Modern Open Beam",
            rules.adoc_ceiling_cols,
            rules.adoc_max_line_cols,
        );
        assert!(beam_errs_modern.is_empty(), "{beam_errs_modern:?}");
    }

    #[test]
    fn test_adoc_sec4_emergence_self_audit_and_readiness() {
        assert!(adoc_self_audit().is_ok());
        assert!(is_adoc_auditor_ready());
        assert_eq!(adoc_auditor_status(), "READY");
        assert_eq!(ADOC_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.adoc");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & AsciiDoc Auditor Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the AsciiDoc structural auditor passes [`adoc_self_audit`].
pub fn is_adoc_auditor_ready() -> bool {
    adoc_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 auditor health checks.
pub fn adoc_auditor_status() -> &'static str {
    if is_adoc_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical AsciiDoc Auditor Identity Seal
// -----------------------------------------------------------------------------

/// Canonical identifier for the AsciiDoc structural auditor.
pub const ADOC_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.adoc";
