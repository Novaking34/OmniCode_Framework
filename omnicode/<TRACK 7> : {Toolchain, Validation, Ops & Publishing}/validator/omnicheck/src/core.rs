// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Shared Constants, T4 Ontology, Pure Predicates & Universal Hygiene )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/core.rs
// @id            omnicode.track7.validator.omnicheck.core
// @layer         Track 7: Automated Toolchain - Core Rulers & T4 Ontology
// @archetype     operational | shared_validator_bedrock
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          T4Verdict, CheckReport, Geometric Rulers & Common Hygiene Pass
// @maturity      Rev 5 5-Block Bedrock | Full Self-Audit & Epilogue Probe
// @chassis       zero-deps | Rust 2024 std-only (bounded Vec reports)
// @scale         O(N) bytes per audited buffer; O(1) internal ruler self-audit
// @seams         in: auditors/* | out: CheckReport + T4Verdict | probe: self_audit
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external Rust crate dependencies (`std`-only).
//                3. Pure 7-bit printable ASCII & explicit file/line errors.
//                4. Zero panics in core predicates and hygiene passes.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Supplies the shared diagnostic types, `[80, 100]` framing constants,
//   `[1, 3, 75, 77, 100]` geometric `.tablet` pillar coordinates, pure helper
//   predicates, and cross-format hygiene checks consumed by every Track 7
//   format auditor.
//
//   ### For Everyday Builders & Non-Programmers:
//   Think of this module as the inspector's ruler bag and clipboard. Before any
//   manual, manifest, data tablet, or source file is signed off, these shared
//   rulers verify plain ASCII text, numbered structure sections, and exact
//   line-width boundaries so tools stay readable on any screen.
//
//   ### For Systems Programmers & Crate Architects:
//   Decouples core validation primitives from format-specific parsers under
//   `auditors/`, allowing zero-dep reuse across CLI binaries, future Git
//   commit hooks, and Track 7 book/documentation assemblers.
// =============================================================================

//! Core constants, quad-state [`T4Verdict`] ontology, stateless predicates,
//! and universal hygiene checks shared across every `omnicheck` auditor.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports, Global Rulers, Tablet Pillar Geometry & Diagnostic Ontology )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Imports & Structural Geometry Rulers
// -----------------------------------------------------------------------------

use std::path::{Path, PathBuf};

/// Canonical width of structural `====` comment banners (`[STANDARD BEDROCK]`).
///
/// Kept at 80 columns so block dividers align cleanly in classic split panes,
/// rescue serial TTYs, and Sovereign Vellum vault walls while body prose and
/// deep file paths share the 100-column ceiling ([`MAX_LINE_COLS`]).
pub const BANNER_COLS: usize = 80;

/// Maximum permitted column width for normal code, TOML lines, and comment prose.
pub const MAX_LINE_COLS: usize = 100;

/// Exact line length required on every row of a geometric `.tablet` vault.
pub const TABLET_VAULT_COLS: usize = 100;

/// One-based column index of the solid central pillar separating Inner Court
/// machine data (`cols 2..76`) from the Outer Court Gutter (`cols 78..99`).
pub const TABLET_PILLAR_COL: usize = 77;

/// One-based left outer column index of an Inner Room inside a `.tablet` vault.
pub const TABLET_ROOM_LEFT_COL: usize = 3;

/// One-based right outer column index of an Inner Room inside a `.tablet` vault.
pub const TABLET_ROOM_RIGHT_COL: usize = 75;

/// Sequential 5-Block envelope markers required across clean-room artifacts.
pub const REQUIRED_BLOCKS: [&str; 5] = [
    "BLOCK 1:",
    "BLOCK 2:",
    "BLOCK 3:",
    "BLOCK 4:",
    "BLOCK 5:",
];

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Public Tagged Ontology (T4 Verdict, Severity & Report)
// -----------------------------------------------------------------------------

/// Quad-state OmniCode execution verdict returned by every audit pass.
///
/// ### For Everyday Builders & Non-Programmers
/// Instead of a bare pass/fail boolean, OmniCode speaks in four clear motion
/// states: keep going (`+1:PROCEED`), pause and wait (`0:AWAIT`), step back and
/// fix what broke (`-1:ROLLBACK`), or pull the emergency breaker (`NULL:HALT`).
///
/// ### For Systems Programmers & Future API Consumers
/// Maps cleanly from validator reports to shell exit codes (`0` on `Proceed`,
/// non-zero otherwise) and serves as the shared library verdict type across
/// future Track 7 Git hooks and Book builders.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum T4Verdict {
    /// All invariant checks passed with zero blocking errors (`+1:PROCEED`).
    Proceed,
    /// Audit intentionally parked awaiting missing prerequisites (`0:AWAIT`).
    Await,
    /// Structural or contract violation found; reverse and repair (`-1:ROLLBACK`).
    Rollback,
    /// Hard safety or boundary tripwire fired (`NULL:HALT`).
    Halt,
}

impl T4Verdict {
    /// Returns the canonical ASCII protocol token for CLI logs and CI hooks.
    pub fn as_token(self) -> &'static str {
        match self {
            T4Verdict::Proceed => "+1:PROCEED",
            T4Verdict::Await => "0:AWAIT",
            T4Verdict::Rollback => "-1:ROLLBACK",
            T4Verdict::Halt => "NULL:HALT",
        }
    }
}

/// Diagnostic impact level attached to each [`CheckIssue`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Advisory notice; informs the operator without failing the run.
    Warn,
    /// Blocking defect; forces [`T4Verdict::Rollback`] and non-zero exit status.
    Error,
}

/// Single localized validation defect or notice recorded against a target file.
///
/// ### For Everyday Builders & Non-Programmers
/// Acts like an inspector's clipboard line: which file had a snag, which line
/// number to jump to, how serious it is, and what needs fixing in plain words.
///
/// ### For Systems Programmers & Future API Consumers
/// Designed as pure owned POD data (zero lifetime coupling to input buffers) so
/// Track 7 hooks, JSON exporters, and Track 5 cockpit buses consume it directly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckIssue {
    /// Path to the inspected file (or synthetic fixture identifier in tests).
    pub file: PathBuf,
    /// Optional 1-based source line number where the violation surfaced.
    pub line: Option<usize>,
    /// Advisory [`Severity::Warn`] vs. blocking [`Severity::Error`].
    pub severity: Severity,
    /// Clear, self-contained explanation of the violated invariant.
    pub message: String,
}

/// Aggregated validation outcome collected across one or more audited targets.
#[derive(Debug, Default)]
pub struct CheckReport {
    /// Count of files, Track directories, or fixture suites inspected.
    pub items_checked: usize,
    /// Informational notes emitted during execution (e.g., pending C headers).
    pub notes: Vec<String>,
    /// Ordered list of warnings and errors discovered across checked items.
    pub issues: Vec<CheckIssue>,
}

impl CheckReport {
    /// Records a blocking [`Severity::Error`] tied to `file` and optional `line`.
    pub fn push_error(&mut self, file: &Path, line: Option<usize>, msg: impl Into<String>) {
        self.issues.push(CheckIssue {
            file: file.to_path_buf(),
            line,
            severity: Severity::Error,
            message: msg.into(),
        });
    }

    /// Records a non-blocking [`Severity::Warn`] tied to `file` and optional `line`.
    pub fn push_warn(&mut self, file: &Path, line: Option<usize>, msg: impl Into<String>) {
        self.issues.push(CheckIssue {
            file: file.to_path_buf(),
            line,
            severity: Severity::Warn,
            message: msg.into(),
        });
    }

    /// Returns the total count of blocking errors recorded in this report.
    pub fn error_count(&self) -> usize {
        self.issues.iter().filter(|i| i.severity == Severity::Error).count()
    }

    /// Computes the overall [`T4Verdict`] (`Proceed` only when zero errors exist).
    pub fn verdict(&self) -> T4Verdict {
        if self.error_count() == 0 {
            T4Verdict::Proceed
        } else {
            T4Verdict::Rollback
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 2.3: Pure Stateless Helper Predicates
// -----------------------------------------------------------------------------

/// Scans raw file bytes for the first non-7-bit-ASCII octet (`> 127`).
///
/// Returns `Some((line_number, byte_value))` using 1-based line counting so
/// editors jump straight to accidental smart quotes, em-dashes, or UTF-8 glyphs.
pub fn find_non_ascii(bytes: &[u8]) -> Option<(usize, u8)> {
    let mut line = 1usize;
    for &b in bytes {
        if b == b'\n' {
            line += 1;
        } else if b > 127 {
            return Some((line, b));
        }
    }
    None
}

/// Decodes `%XX` ASCII escape sequences inside local AsciiDoc file links.
///
/// High bytes (`val > 127`) remain percent-encoded so link resolution never
/// introduces non-ASCII bytes into checked filesystem paths.
pub fn url_decode_ascii(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = String::with_capacity(raw.len());
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3])
            && let Ok(val) = u8::from_str_radix(hex, 16)
            && val <= 127
        {
            out.push(val as char);
            i += 3;
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

/// Identifies leaked explicit scaffold headings (`== Block N`, `=== PLAY`, etc.).
///
/// Inspects strictly the *leading* word of a visible heading so domain terms
/// mid-title (such as `PROJECT` in syntax tables) never false-positive.
pub fn is_scaffold_heading(trimmed_heading_text: &str) -> bool {
    let words: Vec<&str> = trimmed_heading_text.split_whitespace().collect();
    let Some(&first) = words.first() else {
        return false;
    };
    if first.eq_ignore_ascii_case("block")
        && let Some(&second) = words.get(1)
    {
        return second.trim_end_matches(':').chars().all(|c| c.is_ascii_digit());
    }
    matches!(first, "PLAY" | "PROJECT" | "RECORD" | "COMMIT")
}

/// Returns `Some(len)` if a comment `====` structural banner exceeds [`BANNER_COLS`].
pub fn banner_line_over_limit(line: &str) -> Option<usize> {
    let stripped = line
        .trim_start_matches("//")
        .trim_start_matches('#')
        .trim();
    if stripped.len() >= 16 && stripped.bytes().all(|b| b == b'=') && line.len() > BANNER_COLS {
        return Some(line.len());
    }
    None
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Universal Cross-Format Hygiene Pass: ASCII, 5-Block & [80, 100] Rulers )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Universal Cross-Format Hygiene Pass
// -----------------------------------------------------------------------------

/// Enforces cross-language hygiene common to `.adoc`, `.toml`, `.rs`, and `.tablet`.
///
/// Verifies 7-bit printable ASCII, monotonic 5-Block envelope markers,
/// 80-column `====` structural dividers, and optional 100-column line limits.
///
/// # Arguments
/// * `path` - File path or synthetic test identifier attached to diagnostics.
/// * `raw` - Raw file byte slice to audit in memory.
/// * `enforce_line_limit` - When `true`, flags lines exceeding [`MAX_LINE_COLS`].
/// * `report` - Mutable [`CheckReport`] collecting discovered errors/warnings.
///
/// # Returns
/// * `Some(String)` containing validated UTF-8 ASCII text when decoding succeeds.
/// * `None` if non-ASCII bytes or invalid UTF-8 halt structural scanning.
///
/// # Invariants
/// - Never panics on empty, malformed, or binary payloads.
/// - Every recorded [`CheckIssue`] carries `path` and explicit 1-based lines when applicable.
pub fn audit_common_hygiene(
    path: &Path,
    raw: &[u8],
    enforce_line_limit: bool,
    report: &mut CheckReport,
) -> Option<String> {
    if let Some((line_no, byte_val)) = find_non_ascii(raw) {
        report.push_error(
            path,
            Some(line_no),
            format!("Non-ASCII byte 0x{byte_val:02X} violates 7-bit plain-ASCII floor"),
        );
        return None;
    }

    let text = match std::str::from_utf8(raw) {
        Ok(s) => s,
        Err(e) => {
            report.push_error(path, None, format!("UTF-8 decode failure: {e}"));
            return None;
        }
    };

    let mut prev_pos = 0usize;
    for marker in REQUIRED_BLOCKS {
        match text.find(marker) {
            Some(pos) => {
                if pos < prev_pos {
                    report.push_error(
                        path,
                        None,
                        format!("Out-of-order structural banner '{marker}'"),
                    );
                }
                prev_pos = pos;
            }
            None => report.push_error(
                path,
                None,
                format!("Missing mandatory 5-Block banner '{marker}'"),
            ),
        }
    }

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        if let Some(len) = banner_line_over_limit(line) {
            report.push_error(
                path,
                Some(line_no),
                format!("Structural divider banner {len} cols exceeds {BANNER_COLS} cols"),
            );
        } else if enforce_line_limit && line.len() > MAX_LINE_COLS {
            report.push_error(
                path,
                Some(line_no),
                format!("Line length {} cols exceeds {MAX_LINE_COLS} cols", line.len()),
            );
        }
    }

    Some(text.to_string())
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Core Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal Subsystem Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) in-memory preflight checks over core geometry constants,
/// [`T4Verdict`] tokens, clean hygiene flow, and negative fault inversion.
///
/// # Errors
/// Returns a static diagnostic string if ruler bounds, T4 token strings, or
/// fault-inversion guards fail to catch invalid inputs.
pub fn core_self_audit() -> Result<(), &'static str> {
    let valid_geometry = BANNER_COLS == 80
        && MAX_LINE_COLS == 100
        && TABLET_VAULT_COLS == 100
        && TABLET_ROOM_LEFT_COL < TABLET_ROOM_RIGHT_COL
        && TABLET_ROOM_RIGHT_COL < TABLET_PILLAR_COL
        && TABLET_PILLAR_COL < TABLET_VAULT_COLS;
    if !valid_geometry {
        return Err("core self-audit failed: ruler or tablet geometry out of order");
    }

    if T4Verdict::Proceed.as_token() != "+1:PROCEED"
        || T4Verdict::Await.as_token() != "0:AWAIT"
        || T4Verdict::Rollback.as_token() != "-1:ROLLBACK"
        || T4Verdict::Halt.as_token() != "NULL:HALT"
    {
        return Err("core self-audit failed: T4Verdict token mismatch");
    }

    if url_decode_ascii("%3CT0%3E") != "<T0>" || url_decode_ascii("guard_%80") != "guard_%80" {
        return Err("core self-audit failed: ASCII URL decoder clamp drifted");
    }

    let mut clean_report = CheckReport::default();
    let clean_fixture = "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\nok\n# BLOCK 4:\n# BLOCK 5:\n";
    let decoded = audit_common_hygiene(
        Path::new("core.probe.ok"),
        clean_fixture.as_bytes(),
        true,
        &mut clean_report,
    );
    if decoded.is_none() || clean_report.verdict() != T4Verdict::Proceed {
        return Err("core self-audit failed: nominal fixture rejected");
    }

    let mut dirty_report = CheckReport::default();
    let non_ascii = audit_common_hygiene(
        Path::new("core.probe.bad"),
        b"BLOCK 1:\n\xFF",
        true,
        &mut dirty_report,
    );
    if non_ascii.is_some() || dirty_report.verdict() != T4Verdict::Rollback {
        return Err("core self-audit failed: non-ASCII fault escaped");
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

    fn sample_block(extra: &str) -> String {
        format!("# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n{extra}\n# BLOCK 4:\n# BLOCK 5:\n")
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Surface Path)
    // -------------------------------------------------------------------------

    #[test]
    fn test_core_sec1_always_pass_verdicts_and_clean_rulers() {
        assert_eq!(T4Verdict::Proceed.as_token(), "+1:PROCEED");
        assert_eq!(T4Verdict::Await.as_token(), "0:AWAIT");
        assert_eq!(T4Verdict::Rollback.as_token(), "-1:ROLLBACK");
        assert_eq!(T4Verdict::Halt.as_token(), "NULL:HALT");

        let enc = "../%3CTRACK%200%3E%20%3A%20%7BA%2C%20B%7D";
        assert_eq!(url_decode_ascii(enc), "../<TRACK 0> : {A, B}");

        let mut report = CheckReport::default();
        let banner80 = format!("// {}", "=".repeat(77));
        let line100 = format!("// {}", "x".repeat(97));
        let clean = sample_block(&format!("{banner80}\n{line100}"));
        let checked = audit_common_hygiene(Path::new("ok.rs"), clean.as_bytes(), true, &mut report);
        assert!(checked.is_some());
        assert_eq!(report.verdict(), T4Verdict::Proceed);
    }

    #[test]
    fn test_core_sec1_always_pass_geometry_constants() {
        assert_eq!(BANNER_COLS, 80);
        assert_eq!(MAX_LINE_COLS, 100);
        assert_eq!(TABLET_VAULT_COLS, 100);
        assert_eq!(TABLET_ROOM_LEFT_COL, 3);
        assert_eq!(TABLET_ROOM_RIGHT_COL, 75);
        assert_eq!(TABLET_PILLAR_COL, 77);
        assert_eq!(REQUIRED_BLOCKS.len(), 5);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Graceful Degradation)
    // -------------------------------------------------------------------------

    #[test]
    fn test_core_sec2_never_fail_rejects_bad_bytes_and_order() {
        let mut r1 = CheckReport::default();
        let res = audit_common_hygiene(Path::new("bad.rs"), b"BLOCK 1:\n\xFF", false, &mut r1);
        assert!(res.is_none());
        assert_eq!(r1.verdict(), T4Verdict::Rollback);

        let mut r2 = CheckReport::default();
        let swapped = "# BLOCK 2:\n# BLOCK 1:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
        audit_common_hygiene(Path::new("swap.rs"), swapped.as_bytes(), true, &mut r2);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    #[test]
    fn test_core_sec2_never_fail_empty_input_graceful() {
        let mut r = CheckReport::default();
        let out = audit_common_hygiene(Path::new("empty.rs"), b"", true, &mut r);
        assert!(out.is_some());
        assert_eq!(r.error_count(), 5);
        assert_eq!(r.verdict(), T4Verdict::Rollback);
        assert!(!is_scaffold_heading("   "));
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Structural Bounds & Mathematical Guards)
    // -------------------------------------------------------------------------

    #[test]
    fn test_core_sec3_invariants_rulers_and_ascii_clamps() {
        let mut r = CheckReport::default();
        let line101 = format!("// {}", "x".repeat(98));
        audit_common_hygiene(
            Path::new("over.rs"),
            sample_block(&line101).as_bytes(),
            true,
            &mut r,
        );
        assert_eq!(r.verdict(), T4Verdict::Rollback);
        assert_eq!(url_decode_ascii("guard_%80"), "guard_%80");
        assert!(!is_scaffold_heading("Statically Dynamic (`[ }` `PROJECT`)"));
        assert!(is_scaffold_heading("PROJECT -- Seams"));
    }

    #[test]
    fn test_core_sec3_invariants_banner_over_80_detected() {
        let banner81 = format!("// {}", "=".repeat(78));
        assert_eq!(banner_line_over_limit(&banner81), Some(81));

        let banner80 = format!("// {}", "=".repeat(77));
        assert_eq!(banner_line_over_limit(&banner80), None);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Readiness Synthesis)
    // -------------------------------------------------------------------------

    #[test]
    fn test_core_sec4_emergence_report_warning_vs_error() {
        let mut r = CheckReport::default();
        r.push_warn(Path::new("a.rs"), None, "advisory");
        assert_eq!(r.error_count(), 0);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        r.push_error(Path::new("a.rs"), Some(1), "blocker");
        assert_eq!(r.error_count(), 1);
        assert_eq!(r.verdict(), T4Verdict::Rollback);
    }

    #[test]
    fn test_core_sec4_emergence_self_audit_and_epilogue() {
        assert!(core_self_audit().is_ok());
        assert!(is_core_ready());
        assert_eq!(core_status(), "READY");
        assert_eq!(CORE_MODULE_ID, "omnicode.track7.validator.omnicheck.core");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Telemetry Status & Core Identity Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Telemetry Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the shared core subsystem passes [`core_self_audit`].
pub fn is_core_ready() -> bool {
    core_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for lightweight core telemetry cards.
pub fn core_status() -> &'static str {
    if is_core_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Core Identity Seal
// -----------------------------------------------------------------------------

/// Canonical module identifier emitted by core telemetry cards.
pub const CORE_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.core";
