// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Template-Driven Option A 143-Col Sovereign Auto-Formatter )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/fmt.rs
// @id            omnicode.track7.validator.omnicheck.fmt
// @layer         Track 7: Automated Toolchain - Template-Driven Frame Formatter
// @archetype     operational | template_driven_near_aligned_formatter
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-26
// @updated       2026-11-26
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck` / `omnitool`)
// @role          Template-Driven 3-Tier Option A Formatter & Alignment Scorer
// @maturity      Rev 5 5-Block Hardened | Live Template Loading + Tier 1..3 Locks
// @chassis       zero-deps | Rust 2024 std-only | embedded+disk template targets
// @scale         O(N) bytes per file; idempotent horizontal padding within tol
// @seams         in: validator/templates/{rust,c,toml,cmake} + cli + core | out: omnicheck fmt
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Loads live Rust, C, TOML & CMake block templates dynamically
//                   (disk first, embedded fallback) for target geometry & goal.
//                3. Tier 3 Hard Lock: NEVER alters @scripture_*, @principle,
//                   or non-ASCII lines.
//                4. Tier 2 Report-Only: Refuses >100-col active lanes, C `\`
//                   continuations & drift beyond tolerance.
//                5. Distinguishes OnTemplate / NearTemplate / DriftedTemplate
//                   from UntemplatedClassic ([80, 100] & 140) and UntemplatedRaw.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Implements the template-driven three-tier Option A (143+1 LF = 144 B)
//   horizontal auto-formatter and conformance scorer for OmniCode Rust, C/C++,
//   TOML/Slate/Frame, and CMake Sovereign Vault files.
//
//   ### For Everyday Builders & Non-Programmers:
//   Reads all four live template blueprints (Rust, C, TOML, CMake) to learn what
//   a cleanly framed file looks like, fixes small spacing slips automatically,
//   protects Scripture seals and long code lines untouched, and reports how
//   closely any file matches its target template vs. classic untemplated code.
//
//   ### For Systems Programmers & Toolchain Architects:
//   Extracts exact Option A hull geometry (`target_cols`, `pillar_idx`,
//   `gutter_width`) and structural goals (5 blocks, chambers, contracts,
//   `Z`-relief, `C.1 [EXEC]`) from `validator/templates/{rust,c,toml,cmake}/`
//   with offline `include_str!` fallback, bounded `--tolerance` repair, and
//   deterministic `TemplatePosture` / `TemplateAlignment` telemetry.
// =============================================================================

//! Template-driven three-tier Option A (`143`-col) auto-formatter and
//! structural alignment assessor (`omnicheck fmt` / `omnitool fmt`).

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports, Live Template Sources, Target Goals & Three-Tier Contracts )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library Imports & Template Blueprint Embeddings
// -----------------------------------------------------------------------------

use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::auditors::metadata::contains_z_compact;
use crate::core::{
    CheckReport, ColumnZone, ColumnZoneMetrics, LEGACY_VAULT_COLS, MAX_LINE_COLS,
    SOVEREIGN_VAULT_COLS, classify_framed_code_zone, detect_framed_code_rail,
    is_block_banner_line,
};

/// Default near-alignment repair tolerance (`+/- 8` columns around `143`).
pub const DEFAULT_FMT_TOLERANCE: usize = 8;

/// Minimum allowed `--tolerance` setting (`1` column).
pub const MIN_FMT_TOLERANCE: usize = 1;

/// Maximum allowed `--tolerance` setting (`24` columns).
pub const MAX_FMT_TOLERANCE: usize = 24;

/// Embedded compile-time Rust 5-Block Option A templates (offline fallback).
const EMBEDDED_RUST_BLOCKS: [&str; 5] = [
    include_str!("../../templates/rust/metadata_block.rs"),
    include_str!("../../templates/rust/opening_block.rs"),
    include_str!("../../templates/rust/body_block.rs"),
    include_str!("../../templates/rust/audit_block.rs"),
    include_str!("../../templates/rust/closing_block.rs"),
];

/// Embedded compile-time C/C++ 5-Block Option A templates (offline fallback).
const EMBEDDED_C_BLOCKS: [&str; 5] = [
    include_str!("../../templates/c/metadata_block.h"),
    include_str!("../../templates/c/opening_block.h"),
    include_str!("../../templates/c/body_block.h"),
    include_str!("../../templates/c/audit_block.h"),
    include_str!("../../templates/c/closing_block.h"),
];

/// Embedded compile-time TOML 5-Block Option A templates (offline fallback).
const EMBEDDED_TOML_BLOCKS: [&str; 5] = [
    include_str!("../../templates/toml/metadata_block.toml"),
    include_str!("../../templates/toml/opening_block.toml"),
    include_str!("../../templates/toml/body_block.toml"),
    include_str!("../../templates/toml/audit_block.toml"),
    include_str!("../../templates/toml/closing_block.toml"),
];

/// Embedded compile-time CMake 5-Block Option A templates (offline fallback).
const EMBEDDED_CMAKE_BLOCKS: [&str; 5] = [
    include_str!("../../templates/cmake/metadata_block.cmake"),
    include_str!("../../templates/cmake/opening_block.cmake"),
    include_str!("../../templates/cmake/body_block.cmake"),
    include_str!("../../templates/cmake/audit_block.cmake"),
    include_str!("../../templates/cmake/closing_block.cmake"),
];

/// Embedded compile-time Go 5-Block Option A templates (offline fallback).
const EMBEDDED_GO_BLOCKS: [&str; 5] = [
    include_str!("../../templates/go/metadata_block.go"),
    include_str!("../../templates/go/opening_block.go"),
    include_str!("../../templates/go/body_block.go"),
    include_str!("../../templates/go/audit_block.go"),
    include_str!("../../templates/go/closing_block.go"),
];

/// Canonical relative Rust template filenames expected under `validator/templates/`.
const RUST_TEMPLATE_FILES: [&str; 5] = [
    "rust/metadata_block.rs",
    "rust/opening_block.rs",
    "rust/body_block.rs",
    "rust/audit_block.rs",
    "rust/closing_block.rs",
];

/// Canonical relative C template filenames expected under `validator/templates/`.
const C_TEMPLATE_FILES: [&str; 5] = [
    "c/metadata_block.h",
    "c/opening_block.h",
    "c/body_block.h",
    "c/audit_block.h",
    "c/closing_block.h",
];

/// Canonical relative TOML template filenames expected under `validator/templates/`.
const TOML_TEMPLATE_FILES: [&str; 5] = [
    "toml/metadata_block.toml",
    "toml/opening_block.toml",
    "toml/body_block.toml",
    "toml/audit_block.toml",
    "toml/closing_block.toml",
];

/// Canonical relative CMake template filenames under `validator/templates/`.
const CMAKE_TEMPLATE_FILES: [&str; 5] = [
    "cmake/metadata_block.cmake",
    "cmake/opening_block.cmake",
    "cmake/body_block.cmake",
    "cmake/audit_block.cmake",
    "cmake/closing_block.cmake",
];

/// Canonical relative Go template filenames expected under `validator/templates/`.
const GO_TEMPLATE_FILES: [&str; 5] = [
    "go/metadata_block.go",
    "go/opening_block.go",
    "go/body_block.go",
    "go/audit_block.go",
    "go/closing_block.go",
];

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Public Template Target, Posture & Diagnostic Contracts
// -----------------------------------------------------------------------------

/// Execution mode for `omnicheck fmt` and `omnitool fmt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FmtMode {
    /// Non-mutating verification mode; exits `1` if any Tier 1/2/3 issue exists.
    #[default]
    Check,
    /// Non-mutating diff preview mode; prints line-by-line diffs and notices.
    Diff,
    /// Safe atomic repair mode; writes Tier 1 fixes unless Tier 3 lock refuses.
    Write,
}

/// Three-tier formatting classification aligned with OmniCode safety locks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FmtTier {
    /// Safe horizontal padding or `CRLF -> LF` repair inside `target +/- tol`.
    Tier1AutoFix,
    /// Report-only structural defect requiring manual edit (never auto-rewritten).
    Tier2ReportOnly,
    /// Hard immutable lock (`@scripture_*`, `@principle`, or non-ASCII bytes).
    Tier3Locked,
}

impl fmt::Display for FmtTier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tier1AutoFix => f.write_str("Tier1:AutoFix"),
            Self::Tier2ReportOnly => f.write_str("Tier2:ReportOnly"),
            Self::Tier3Locked => f.write_str("Tier3:Locked"),
        }
    }
}

/// Template language family selecting target comment markers and chamber goals.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TemplateFamily {
    /// Rust Option A (`//` frame, `[cfg(test)]` & `C.1 [EXEC]`).
    #[default]
    Rust,
    /// C/C++/ASM Option A (`//` frame, `__ASSEMBLER__` / `extern "C"` & `C.1`).
    C,
    /// TOML/Slate/Frame Option A (`#` or beam hull, passive data, no `C.1 [EXEC]`).
    Toml,
    /// CMake Option A (`#` frame, `CTest` parity, `OMNI_TEMPLATE_T4_*` & `C.1`).
    Cmake,
    /// Go Option A (`//` frame, stdlib-only, zero CGO, `Preflight*` & `C.1 [EXEC]`).
    Go,
}

impl TemplateFamily {
    /// Returns compact ASCII identifier for traces and telemetry.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::C => "c",
            Self::Toml => "toml",
            Self::Cmake => "cmake",
            Self::Go => "go",
        }
    }

    /// Selects canonical template family from target file extension or basename.
    pub fn for_path(path: &Path) -> Self {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name.eq_ignore_ascii_case("CMakeLists.txt") || name.eq_ignore_ascii_case("cmake.slate") {
            return Self::Cmake;
        }
        if name.eq_ignore_ascii_case("go.mod") {
            return Self::Go;
        }
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        if ext.eq_ignore_ascii_case("rs") {
            Self::Rust
        } else if ext.eq_ignore_ascii_case("go") {
            Self::Go
        } else if ext.eq_ignore_ascii_case("h")
            || ext.eq_ignore_ascii_case("hpp")
            || ext.eq_ignore_ascii_case("c")
            || ext.eq_ignore_ascii_case("cc")
            || ext.eq_ignore_ascii_case("cpp")
            || ext.eq_ignore_ascii_case("s")
            || ext.eq_ignore_ascii_case("asm")
        {
            Self::C
        } else if ext.eq_ignore_ascii_case("cmake") {
            Self::Cmake
        } else if ext.eq_ignore_ascii_case("toml")
            || ext.eq_ignore_ascii_case("slate")
            || ext.eq_ignore_ascii_case("frame")
            || ext.eq_ignore_ascii_case("tablet")
            || ext.eq_ignore_ascii_case("omni")
            || ext.eq_ignore_ascii_case("tape")
        {
            Self::Toml
        } else {
            Self::Rust
        }
    }
}

/// Origin from which a target template profile was loaded.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum TemplateSource {
    /// Loaded live from `validator/templates/` (or `--templates <dir>`) on disk.
    Disk(PathBuf),
    /// Loaded from compile-time `include_str!` embedded template fallback.
    #[default]
    Embedded,
}

impl TemplateSource {
    /// Returns concise provenance description for `[TRACE]` diagnostics.
    pub fn describe(&self) -> String {
        match self {
            Self::Disk(dir) => format!("disk({})", dir.display()),
            Self::Embedded => "embedded".to_string(),
        }
    }
}

/// Assessment posture distinguishing templated files from untemplated code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TemplatePosture {
    /// Matches template Option A geometry, `5/5` blocks & zero Tier 1..3 errors.
    OnTemplate,
    /// Matches clean Option A template geometry on a `1..4`-block fragment.
    OnTemplateFragment,
    /// Follows Option A template with Tier 1 fixable drift inside tolerance.
    NearTemplate,
    /// Follows Option A hull but carries Tier 2 or Tier 3 blocking faults.
    DriftedTemplate,
    /// Untemplated `[80, 100]` 5-block or `140`-col legacy file (never mutated).
    UntemplatedClassic,
    /// Untemplated file lacking both Option A hulls and 5-block framing.
    #[default]
    UntemplatedRaw,
}

impl TemplatePosture {
    /// Returns compact classification token emitted in traces and summaries.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::OnTemplate => "OnTemplate",
            Self::OnTemplateFragment => "OnTemplateFragment",
            Self::NearTemplate => "NearTemplate",
            Self::DriftedTemplate => "DriftedTemplate",
            Self::UntemplatedClassic => "UntemplatedClassic",
            Self::UntemplatedRaw => "UntemplatedRaw",
        }
    }
}

/// Target Option A geometry & structural goal extracted directly from templates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtTemplateProfile {
    /// Language family governed by this profile (`rust`, `c`, `toml`, or `cmake`).
    pub family: TemplateFamily,
    /// Provenance (`Disk` vs `Embedded`) from which the profile was extracted.
    pub source: TemplateSource,
    /// Exact Option A frame width extracted from hull caps (typically `143`).
    pub target_cols: usize,
    /// Zero-based start index of central `||` pillar (typically `122`).
    pub pillar_idx: usize,
    /// Zero-based right inner wall column (`pillar_idx - 2`, typically `120`).
    pub room_right_idx: usize,
    /// Outer gutter label payload byte width (`right_cap_len - 4`, `17`).
    pub gutter_width: usize,
    /// Right hull cap segment width (`target_cols - pillar_idx`, `21`).
    pub right_cap_len: usize,
    /// Ordered Block 1..5 banner markers extracted from the 5 block templates.
    pub block_markers: Vec<String>,
    /// Ordered countable chamber IDs (`M.1..M.8`, `O.1..O.8`, ..., `C.0..C.5`).
    pub chamber_markers: Vec<String>,
    /// Governance contract and seal tags present in the templates.
    pub contract_markers: Vec<String>,
    /// Structural depth relief tokens present in the templates (`Z:+1`, `Z:0`, `Z:-1`).
    pub z_relief_markers: Vec<String>,
    /// True when Block 5 template defines an active `C.1 [EXEC]` execution port.
    pub expects_exec_port: bool,
}

/// Complete loaded template suite covering Rust, C/C++, TOML, CMake, and Go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtTemplateSet {
    /// Target profile derived from `templates/rust/{metadata..closing}_block.rs`.
    pub rust: FmtTemplateProfile,
    /// Target profile derived from `templates/c/{metadata..closing}_block.h`.
    pub c: FmtTemplateProfile,
    /// Target profile derived from `templates/toml/{metadata..closing}_block.toml`.
    pub toml: FmtTemplateProfile,
    /// Target profile derived from `templates/cmake/{metadata..closing}_block.cmake`.
    pub cmake: FmtTemplateProfile,
    /// Target profile derived from `templates/go/{metadata..closing}_block.go`.
    pub go: FmtTemplateProfile,
}

/// Quantitative comparison showing how on- or off-template a scanned file sits.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TemplateAlignment {
    /// Target template family selected for the scanned file.
    pub family: TemplateFamily,
    /// Origin of the template profile used for assessment.
    pub source: TemplateSource,
    /// Overall template vs untemplated classification posture.
    pub posture: TemplatePosture,
    /// Target column width from loaded template (`143`).
    pub target_cols: usize,
    /// Target pillar start index from loaded template (`122`).
    pub target_pillar_idx: usize,
    /// Count of Block 1..5 markers matched (`0..=5`).
    pub blocks_matched: usize,
    /// Expected Block markers from template (`5`).
    pub blocks_expected: usize,
    /// Count of countable chamber headers matched (`M.*`, `O.*`, `B.*`, `A.*`, `C.*`).
    pub chambers_matched: usize,
    /// Expected template chambers.
    pub chambers_expected: usize,
    /// Count of contract/seal directives matched (`@intake_posture`, etc.).
    pub contracts_matched: usize,
    /// Expected template contract/seal directives.
    pub contracts_expected: usize,
    /// Count of `Z`-relief depth layers matched (`Z:+1`, `Z:0`, `Z:-1`).
    pub z_relief_matched: usize,
    /// Expected `Z`-relief depth layers (`3`).
    pub z_relief_expected: usize,
    /// True when `C.1` `[EXEC]` marker appears in the file.
    pub has_exec_port: bool,
    /// Input lines already satisfying clean `target_cols` framing before repair.
    pub aligned_lines: usize,
    /// Total non-blank framed lines evaluated in the file.
    pub framed_lines: usize,
    /// Percentage of `framed_lines` matching Option A template geometry (`0..=100`).
    pub geometry_pct: u8,
    /// Percentage of structural landmarks (blocks/chambers/contracts/Z) matched.
    pub structure_pct: u8,
    /// Weighted template conformance score (`60% geometry + 40% structure`).
    pub alignment_pct: u8,
    /// Column-zone distribution and asymmetric `[-100, +100]` hygiene score.
    pub zone_metrics: ColumnZoneMetrics,
    /// Concise list of missing template landmarks explaining gaps vs goal.
    pub missing_landmarks: Vec<String>,
}

impl TemplateAlignment {
    /// Formats a compact telemetry string suitable for `[TRACE]` diagnostics.
    pub fn summary_line(&self) -> String {
        let missing = if self.missing_landmarks.is_empty() {
            "none".to_string()
        } else {
            self.missing_landmarks.join(",")
        };
        format!(
            "template={}({}) posture={} align={}% geom={}%({}/{}) \
             struct={}% blocks={}/{} chambers={}/{} contracts={}/{} zone={} missing=[{}]",
            self.family.as_str(),
            self.source.describe(),
            self.posture.as_str(),
            self.alignment_pct,
            self.geometry_pct,
            self.aligned_lines,
            self.framed_lines,
            self.structure_pct,
            self.blocks_matched,
            self.blocks_expected,
            self.chambers_matched,
            self.chambers_expected,
            self.contracts_matched,
            self.contracts_expected,
            self.zone_metrics.format_gauge(),
            missing,
        )
    }
}

/// Non-auto-fixed diagnostic notice emitted during Option A formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtDiagnostic {
    /// One-based source line number where the condition occurred.
    pub line: usize,
    /// Safety tier governing why automatic rewriting was skipped or blocked.
    pub tier: FmtTier,
    /// Concise human-readable diagnostic summary.
    pub message: String,
}

/// Line-level before/after delta produced by safe Tier 1 formatting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtLineDiff {
    /// One-based line number modified cleanly by Tier 1 auto-fix.
    pub line: usize,
    /// Exact original line text (stripped of line ending).
    pub before: String,
    /// Repaired Option A line text matching template `target_cols`.
    pub after: String,
}

/// Complete deterministic outcome of formatting one text buffer in memory.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FmtFileResult {
    /// Output text buffer (`formatted == original` whenever `changed == false`).
    pub formatted: String,
    /// True when Tier 1 line repair or `CRLF -> LF` normalization altered text.
    pub changed: bool,
    /// True when skipped cleanly as untemplated `[80, 100]` or `140`-col legacy.
    pub skipped_legacy: bool,
    /// Count of Option A lines repaired cleanly to template `target_cols`.
    pub lines_fixed: usize,
    /// Count of `\r\n` endings normalized to `\n`.
    pub crlf_normalized: usize,
    /// Ordered Tier 1 per-line diffs suitable for `--diff` output.
    pub diffs: Vec<FmtLineDiff>,
    /// Tier 2 report-only and Tier 3 immutable lock diagnostics.
    pub diagnostics: Vec<FmtDiagnostic>,
    /// Quantitative conformance assessment against the active loaded template.
    pub alignment: TemplateAlignment,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Live Template Loader, Option A Repair Engine & Alignment Assessor )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Live Template Discovery, Validation & Target Extraction
// -----------------------------------------------------------------------------

/// Returns true if all 25 canonical Rust, C, TOML, CMake & Go templates exist under `dir`.
fn has_all_template_files(dir: &Path) -> bool {
    RUST_TEMPLATE_FILES
        .iter()
        .chain(C_TEMPLATE_FILES.iter())
        .chain(TOML_TEMPLATE_FILES.iter())
        .chain(CMAKE_TEMPLATE_FILES.iter())
        .chain(GO_TEMPLATE_FILES.iter())
        .all(|rel| dir.join(rel).is_file())
}

/// Discovers the default workspace `validator/templates/` directory on disk,
/// mirroring `rules::discover_default_rules_dir` across manifest, exe & cwd.
pub fn discover_default_templates_dir() -> Option<PathBuf> {
    let manifest_rel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates");
    if has_all_template_files(&manifest_rel) {
        return Some(fs::canonicalize(&manifest_rel).unwrap_or(manifest_rel));
    }
    if let Ok(exe) = std::env::current_exe() {
        for anc in exe.ancestors().take(6) {
            for sub in [
                "templates",
                "validator/templates",
                "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/templates",
            ] {
                let cand = anc.join(sub);
                if has_all_template_files(&cand) {
                    return Some(fs::canonicalize(&cand).unwrap_or(cand));
                }
            }
        }
    }
    for rel in [
        "templates",
        "../templates",
        "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/templates",
    ] {
        let p = Path::new(rel);
        if has_all_template_files(p) {
            return Some(fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()));
        }
    }
    None
}

/// Reads all 5 template files listed in `rel_files` under `dir` into owned Strings.
fn read_five_blocks(dir: &Path, rel_files: [&str; 5]) -> Result<[String; 5], String> {
    let mut out: Vec<String> = Vec::with_capacity(5);
    for rel in rel_files {
        let p = dir.join(rel);
        let text = fs::read_to_string(&p)
            .map_err(|e| format!("failed to read template {}: {e}", p.display()))?;
        out.push(text);
    }
    out.try_into()
        .map_err(|_| "internal template block array error".to_string())
}

/// Extracts countable `<CH>.<N>` chamber IDs (`M.1..8`, `O.1..8`, `B.0..4`,
/// `A.0..4`, `C.0..5`) in declaration order from box/agenda headers.
fn extract_chamber_markers(blocks: &[&str; 5]) -> Vec<String> {
    let mut markers: Vec<String> = Vec::new();
    for block in blocks {
        for raw_line in block.lines() {
            let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
            if !(line.contains("+---[")
                || line.contains("+ - [")
                || line.contains("| - [")
                || line.contains("Level 2 "))
            {
                continue;
            }
            let bytes = line.as_bytes();
            let mut i = 0usize;
            while i + 2 < bytes.len() {
                let ch = bytes[i];
                let prev_ok = i == 0
                    || matches!(bytes[i - 1], b' ' | b'[' | b'|' | b'.' | b',' | b'/' | b'(');
                if prev_ok
                    && matches!(ch, b'M' | b'O' | b'B' | b'A' | b'C')
                    && bytes[i + 1] == b'.'
                    && bytes[i + 2].is_ascii_digit()
                {
                    let mut end = i + 3;
                    if end < bytes.len() && bytes[end].is_ascii_digit() {
                        end += 1;
                    }
                    let next_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
                    if next_ok {
                        let tok = &line[i..end];
                        if !markers.iter().any(|m| m == tok) {
                            markers.push(tok.to_string());
                        }
                    }
                    i = end;
                    continue;
                }
                i += 1;
            }
        }
    }
    markers
}

impl FmtTemplateProfile {
    /// Parses & self-validates a complete 5-Block Option A template family,
    /// extracting target dimensions and structural landmarks directly from text.
    ///
    /// # Errors
    /// Returns a diagnostic message if any template block breaks exact Option A
    /// hull cap/pillar parity, active `<= 100` lane limits, or 5-block order.
    pub fn from_template_blocks(
        family: TemplateFamily,
        source: TemplateSource,
        blocks: [&str; 5],
    ) -> Result<Self, String> {
        let cap = blocks[0]
            .lines()
            .map(|l| l.strip_suffix('\r').unwrap_or(l))
            .find(|l| is_hull_cap_candidate(l))
            .ok_or_else(|| format!("template ({}) block 1 missing hull cap", family.as_str()))?;
        let (prefix, rest) = split_comment_prefix(cap);
        let target_cols = cap.len();
        let inner = &rest[1..rest.len() - 1];
        let plus_pos = inner
            .find('+')
            .ok_or_else(|| format!("template ({}) cap lacks central + joint", family.as_str()))?;
        let pillar_idx = prefix.len() + 1 + plus_pos;
        if pillar_idx < 4 || target_cols <= pillar_idx + 4 {
            return Err(format!(
                "template ({}) cap geometry out of bounds",
                family.as_str()
            ));
        }
        let right_cap_len = target_cols - pillar_idx;
        let gutter_width = right_cap_len - 4;
        let room_right_idx = pillar_idx - 2;

        let mut block_markers = Vec::with_capacity(5);
        for (idx, block_txt) in blocks.iter().enumerate() {
            let tag = format!("BLOCK {}:", idx + 1);
            if !block_txt.lines().any(|l| l.contains(&tag)) {
                return Err(format!(
                    "template ({}) block {} missing '{tag}'",
                    family.as_str(),
                    idx + 1
                ));
            }
            block_markers.push(tag);
            for (lno, raw) in block_txt.lines().enumerate() {
                let line = raw.strip_suffix('\r').unwrap_or(raw);
                let trimmed = line.trim();
                if trimmed.is_empty() || (trimmed.starts_with("#endif") && !line.contains("||")) {
                    continue;
                }
                if !line.is_ascii() || line.len() != target_cols {
                    return Err(format!(
                        "template ({}) block {}:{} width {} != target {}",
                        family.as_str(),
                        idx + 1,
                        lno + 1,
                        line.len(),
                        target_cols
                    ));
                }
                let b = line.as_bytes();
                if is_hull_cap_candidate(line) {
                    if b[pillar_idx] != b'+' && b[pillar_idx] != b'=' {
                        return Err(format!(
                            "template ({}) cap joint misaligned at {}:{}",
                            family.as_str(),
                            idx + 1,
                            lno + 1
                        ));
                    }
                } else if &b[pillar_idx..pillar_idx + 2] != b"||"
                    || &b[target_cols - 2..target_cols] != b"||"
                {
                    return Err(format!(
                        "template ({}) pillar misaligned at {}:{}",
                        family.as_str(),
                        idx + 1,
                        lno + 1
                    ));
                }
                if let Some((left, _, _)) = split_active_code_marker(line) {
                    let active = left.trim_end();
                    if active.len() > MAX_LINE_COLS || active.ends_with('\\') {
                        return Err(format!(
                            "template ({}) active lane exceeds 100 or has \\ at {}:{}",
                            family.as_str(),
                            idx + 1,
                            lno + 1
                        ));
                    }
                }
            }
        }

        let chamber_markers = extract_chamber_markers(&blocks);
        let contract_candidates = [
            "@scripture_seal",
            "@intake_posture",
            "@body_contract",
            "@audit_contract",
            "@closing_contract",
            "@scripture_third_key",
            "@scripture_web_echo",
        ];
        let contract_markers: Vec<String> = contract_candidates
            .iter()
            .filter(|&&tok| blocks.iter().any(|b| b.contains(tok)))
            .map(|&s| s.to_string())
            .collect();
        let z_relief_markers: Vec<String> = ["Z:+1", "Z:0", "Z:-1"]
            .iter()
            .filter(|&&tok| {
                blocks
                    .iter()
                    .any(|b| b.lines().any(|l| has_z_relief_line(l, tok)))
            })
            .map(|&s| s.to_string())
            .collect();
        let expects_exec_port = blocks[4]
            .lines()
            .any(|l| l.contains("C.1") && l.contains("[EXEC]"));

        Ok(Self {
            family,
            source,
            target_cols,
            pillar_idx,
            room_right_idx,
            gutter_width,
            right_cap_len,
            block_markers,
            chamber_markers,
            contract_markers,
            z_relief_markers,
            expects_exec_port,
        })
    }

    /// Compares extracted geometry & landmarks ignoring [`TemplateSource`].
    pub fn same_target_shape(&self, other: &Self) -> bool {
        self.family == other.family
            && self.target_cols == other.target_cols
            && self.pillar_idx == other.pillar_idx
            && self.room_right_idx == other.room_right_idx
            && self.gutter_width == other.gutter_width
            && self.right_cap_len == other.right_cap_len
            && self.block_markers == other.block_markers
            && self.chamber_markers == other.chamber_markers
            && self.contract_markers == other.contract_markers
            && self.z_relief_markers == other.z_relief_markers
            && self.expects_exec_port == other.expects_exec_port
    }
}

/// Loads one 5-block template family directly from disk into a validated profile.
fn load_disk_profile(
    dir: &Path,
    family: TemplateFamily,
    rel_files: [&str; 5],
) -> Result<FmtTemplateProfile, String> {
    let owned = read_five_blocks(dir, rel_files)?;
    let refs = [
        owned[0].as_str(),
        owned[1].as_str(),
        owned[2].as_str(),
        owned[3].as_str(),
        owned[4].as_str(),
    ];
    FmtTemplateProfile::from_template_blocks(family, TemplateSource::Disk(dir.to_path_buf()), refs)
}

impl FmtTemplateSet {
    /// Builds target profiles purely from compile-time embedded templates.
    ///
    /// # Errors
    /// Returns a diagnostic if any embedded template fails Option A verification.
    pub fn load_embedded() -> Result<Self, String> {
        let load = |family, blocks| {
            FmtTemplateProfile::from_template_blocks(family, TemplateSource::Embedded, blocks)
        };
        Ok(Self {
            rust: load(TemplateFamily::Rust, EMBEDDED_RUST_BLOCKS)?,
            c: load(TemplateFamily::C, EMBEDDED_C_BLOCKS)?,
            toml: load(TemplateFamily::Toml, EMBEDDED_TOML_BLOCKS)?,
            cmake: load(TemplateFamily::Cmake, EMBEDDED_CMAKE_BLOCKS)?,
            go: load(TemplateFamily::Go, EMBEDDED_GO_BLOCKS)?,
        })
    }

    /// Loads live Rust, C, TOML, CMake & Go templates from explicit directory `dir`.
    ///
    /// # Errors
    /// Returns a diagnostic if any expected template file is unreadable or malformed.
    pub fn load_from_dir(dir: &Path) -> Result<Self, String> {
        Ok(Self {
            rust: load_disk_profile(dir, TemplateFamily::Rust, RUST_TEMPLATE_FILES)?,
            c: load_disk_profile(dir, TemplateFamily::C, C_TEMPLATE_FILES)?,
            toml: load_disk_profile(dir, TemplateFamily::Toml, TOML_TEMPLATE_FILES)?,
            cmake: load_disk_profile(dir, TemplateFamily::Cmake, CMAKE_TEMPLATE_FILES)?,
            go: load_disk_profile(dir, TemplateFamily::Go, GO_TEMPLATE_FILES)?,
        })
    }

    /// Loads live disk templates when `validator/templates/` is discovered,
    /// falling back cleanly to compile-time embedded templates offline.
    ///
    /// # Errors
    /// Returns an error if discovered disk or embedded templates fail verification.
    pub fn load_default() -> Result<Self, String> {
        if let Some(dir) = discover_default_templates_dir() {
            Self::load_from_dir(&dir)
        } else {
            Self::load_embedded()
        }
    }

    /// Returns the matching [`FmtTemplateProfile`] for `path`'s language family.
    pub fn profile_for_path(&self, path: &Path) -> &FmtTemplateProfile {
        match TemplateFamily::for_path(path) {
            TemplateFamily::Rust => &self.rust,
            TemplateFamily::C => &self.c,
            TemplateFamily::Toml => &self.toml,
            TemplateFamily::Cmake => &self.cmake,
            TemplateFamily::Go => &self.go,
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Option A Detection, Locks & Tier 1 Repair Primitives
// -----------------------------------------------------------------------------

/// Parses optional `--tolerance` numeric string and clamps into `[1, 24]`.
///
/// # Errors
/// Returns a static diagnostic message if `raw` is not an integer in `1..=24`.
pub fn parse_tolerance_value(raw: &str) -> Result<usize, &'static str> {
    let Ok(val) = raw.parse::<usize>() else {
        return Err("--tolerance requires an integer between 1 and 24");
    };
    if !(MIN_FMT_TOLERANCE..=MAX_FMT_TOLERANCE).contains(&val) {
        return Err("--tolerance must lie between 1 and 24");
    }
    Ok(val)
}

/// Splits leading Option A comment prefix (`"// "`, `"# "`, or `""`).
fn split_comment_prefix(line: &str) -> (&str, &str) {
    if let Some(rest) = line.strip_prefix("// ") {
        ("// ", rest)
    } else if let Some(rest) = line.strip_prefix("# ") {
        ("# ", rest)
    } else {
        ("", line)
    }
}

/// Returns true if `line` is a horizontal Option A hull or `<FRAME>` cap.
fn is_hull_cap_candidate(line: &str) -> bool {
    let (_, rest) = split_comment_prefix(line);
    (rest.starts_with("+===") || rest.starts_with("+==[")) && rest.ends_with('+')
}

/// Returns true if `line` carries a Tier 3 immutable Scripture/Seal directive.
fn is_tier3_immutable_line(line: &str) -> bool {
    line.contains("@scripture_kjv")
        || line.contains("@scripture_third_key")
        || line.contains("@scripture_web_echo")
        || line.contains("@scripture_web")
        || line.contains("@principle")
        || line.contains("@scripture_seal")
}

/// Returns true when a file is untemplated (`[80, 100]` or exact `140` legacy)
/// rather than targeting Option A `profile.target_cols` framing.
fn should_skip_as_legacy(lines: &[&str], tolerance: usize, profile: &FmtTemplateProfile) -> bool {
    let mut cap_widths = Vec::new();
    for &line in lines {
        let trimmed_cr = line.strip_suffix('\r').unwrap_or(line);
        if is_hull_cap_candidate(trimmed_cr) && trimmed_cr.len() >= profile.room_right_idx {
            cap_widths.push(trimmed_cr.len());
        }
    }
    if cap_widths.is_empty() {
        return true;
    }
    let all_exact_140 = cap_widths.iter().all(|&w| w == LEGACY_VAULT_COLS);
    let has_near_target = lines.iter().any(|l| {
        let len = l.strip_suffix('\r').unwrap_or(l).len();
        len > LEGACY_VAULT_COLS && len.abs_diff(profile.target_cols) <= tolerance
    });
    all_exact_140 && !has_near_target
}

/// Checks whether a line at `profile.target_cols` satisfies Option A framing.
fn is_clean_option_a_line(line: &str, profile: &FmtTemplateProfile) -> bool {
    if line.len() != profile.target_cols || !line.is_ascii() {
        return false;
    }
    let b = line.as_bytes();
    let p = profile.pillar_idx;
    if is_hull_cap_candidate(line) {
        return b[p] == b'=' || b[p] == b'+';
    }
    &b[p..p + 2] == b"||" && &b[profile.target_cols - 2..profile.target_cols] == b"||"
}

/// Normalizes outer gutter payload into an exact `width`-byte ` <label> ` slice.
fn normalize_gutter(raw: &str, width: usize) -> Result<String, String> {
    if raw.len() == width {
        return Ok(raw.to_string());
    }
    let core = raw.trim();
    if width < 2 {
        return Err("template gutter budget below minimum width".to_string());
    }
    if core.len() > width {
        let over = core.len() - width;
        return Err(format!(
            "outer gutter label is {}/{} cols (+{over} over)",
            core.len(),
            width
        ));
    }
    if core.len() == width {
        return Ok(core.to_string());
    }
    let pad = width - 1 - core.len();
    Ok(format!(" {core}{}", " ".repeat(pad)))
}

/// Repairs Pattern 1 horizontal hull caps (`+===...=+` & `+==[ sec ]==...+`).
fn try_repair_hull_cap(
    line: &str,
    profile: &FmtTemplateProfile,
) -> Result<Option<String>, (String, FmtTier)> {
    let (prefix, rest) = split_comment_prefix(line);
    let is_cap = rest.starts_with("+===") || rest.starts_with("+==[");
    if !(is_cap && rest.ends_with('+') && rest.len() >= 26) {
        return Ok(None);
    }
    let inner = &rest[1..rest.len() - 1];
    if inner.bytes().all(|b| b == b'=') {
        let eq_count = profile.target_cols - prefix.len() - 2;
        return Ok(Some(format!("{prefix}+{}+", "=".repeat(eq_count))));
    }
    let label_end = if inner.starts_with("==[") {
        inner.find(']').map_or(inner.len(), |i| i + 1)
    } else {
        0
    };
    if let Some(plus_rel) = inner[label_end..].find('+') {
        let plus_pos = label_end + plus_rel;
        let label_prefix = &inner[..label_end];
        let left_eq = &inner[label_end..plus_pos];
        let right_eq = &inner[plus_pos + 1..];
        let pillar_eq_len = profile.pillar_idx - prefix.len() - 1;
        if left_eq.bytes().all(|b| b == b'=')
            && right_eq.bytes().all(|b| b == b'=')
            && (!right_eq.is_empty() || plus_pos.abs_diff(pillar_eq_len) <= MAX_FMT_TOLERANCE)
        {
            if pillar_eq_len <= label_end {
                return Err((
                    "hull cap label collides with gutter pillar".to_string(),
                    FmtTier::Tier2ReportOnly,
                ));
            }
            let fill_left = pillar_eq_len - label_end;
            let target_right = profile.right_cap_len - 2;
            return Ok(Some(format!(
                "{prefix}+{label_prefix}{}+{}+",
                "=".repeat(fill_left),
                "=".repeat(target_right)
            )));
        }
    }
    Err((
        "unrecognized hull cap structure inside Tier 1".to_string(),
        FmtTier::Tier2ReportOnly,
    ))
}

/// Matches a canonical active code rail marker (`// | ||`, `# ==| ||`, etc.).
fn split_active_code_marker(line: &str) -> Option<(&str, &str, &str)> {
    let (left, marker, gutter) = detect_framed_code_rail(line)?;
    Some((left, marker.as_str(), gutter))
}

/// Validates and repairs Pattern 2 active framed code/doc/TOML lines without cutting code.
fn check_or_repair_active_line(
    line: &str,
    profile: &FmtTemplateProfile,
) -> Result<Option<String>, (String, FmtTier)> {
    let Some((left, marker, gutter_raw)) = detect_framed_code_rail(line) else {
        return Ok(None);
    };
    let marker_str = marker.as_str();
    let code_trimmed = left.trim_end();
    if code_trimmed.ends_with('\\') {
        return Err((
            "C backslash continuation inside framed lane is forbidden".to_string(),
            FmtTier::Tier2ReportOnly,
        ));
    }
    let code_len = code_trimmed.len();
    let max_code = marker.max_code_cols_for_pillar(profile.pillar_idx);
    if code_len > max_code {
        let over = code_len - max_code;
        return Err((
            format!(
                "Zone4:GutterCut: active code is {code_len}/{max_code} cols (+{over} over) \
                 -- cuts into OmniCode hotlink gutter; stop and rethink line structure"
            ),
            FmtTier::Tier2ReportOnly,
        ));
    }
    if code_len > MAX_LINE_COLS {
        let over = code_len - MAX_LINE_COLS;
        return Err((
            format!(
                "Zone3:Refactor: active code is {code_len}/{MAX_LINE_COLS} cols (+{over} over) \
                 -- lies in 101..max refactor/optimize zone; simplify before auto-format"
            ),
            FmtTier::Tier2ReportOnly,
        ));
    }
    let target_left_len = profile.pillar_idx + 2 - marker_str.len();
    let gutter = normalize_gutter(gutter_raw, profile.gutter_width)
        .map_err(|e| (e, FmtTier::Tier2ReportOnly))?;
    let pad = target_left_len - code_len;
    Ok(Some(format!(
        "{code_trimmed}{}{marker_str}{gutter}||",
        " ".repeat(pad)
    )))
}

/// Adjusts an interior `mid` slice of a Z=0 or Z=+1 solid/notched border line.
fn repair_solid_border_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    if !(work.starts_with(" +---")
        || work.starts_with(" +--[")
        || work.starts_with(" +===")
        || work.starts_with(" +-"))
    {
        return None;
    }
    let target_rail = target_mid - 1;
    let body = work.strip_suffix('+')?;
    let (prefix_core, notch_suffix, fill_char) = if let Some(b) = body.strip_suffix("====")
        && b.ends_with('-')
    {
        (b.trim_end_matches('-'), "====", '-')
    } else if body.starts_with(" +===") {
        (body.trim_end_matches('='), "", '=')
    } else {
        (body.trim_end_matches('-'), "", '-')
    };
    let fixed_len = prefix_core.len() + notch_suffix.len() + 1;
    if fixed_len > target_rail {
        return None;
    }
    let fill_count = target_rail - fixed_len;
    let mut out = String::with_capacity(target_mid);
    out.push_str(prefix_core);
    for _ in 0..fill_count {
        out.push(fill_char);
    }
    out.push_str(notch_suffix);
    out.push('+');
    out.push(' ');
    Some(out)
}

/// Adjusts an interior `mid` slice of a Z=-1 `- ` sanctuary border line.
fn repair_recessed_border_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    if !(work.starts_with("   + -") && work.ends_with('+')) {
        return None;
    }
    let target_rail = target_mid - 1;
    let body = work.strip_suffix('+')?;
    let stripped = body.trim_end_matches(['-', ' ']);
    if stripped.len() + 1 >= target_rail {
        return None;
    }
    let mut out = String::with_capacity(target_mid);
    out.push_str(stripped);
    while out.len() + 2 < target_rail {
        out.push_str(" -");
    }
    while out.len() < target_rail - 1 {
        out.push(' ');
    }
    out.push('+');
    out.push(' ');
    (out.len() == target_mid).then_some(out)
}

/// Adjusts an interior ` | - - ... - |` dashed sub-divider row cleanly.
fn repair_dashed_divider_mid(mid: &str, target_mid: usize) -> Option<String> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    let inner = work.strip_prefix(" |")?.strip_suffix('|')?;
    if !inner.contains('-') || !inner.bytes().all(|b| b == b'-' || b == b' ') {
        return None;
    }
    let target_rail = target_mid - 1;
    let mut out = String::with_capacity(target_mid);
    out.push_str(" | ");
    while out.len() + 2 < target_rail {
        out.push_str("- ");
    }
    while out.len() + 1 < target_rail {
        out.push(' ');
    }
    out.push('|');
    out.push(' ');
    (out.len() == target_mid).then_some(out)
}

/// Adjusts a bordered box content row (` | ... |` or `   : ... :`) cleanly.
fn repair_bordered_content_mid(
    mid: &str,
    border: char,
    target_mid: usize,
) -> Result<Option<String>, (String, FmtTier)> {
    let work = mid.strip_suffix(' ').unwrap_or(mid).trim_end();
    let Some(before_border) = work.strip_suffix(border) else {
        return Ok(None);
    };
    let trimmed_left = before_border.trim_end();
    if trimmed_left.is_empty() {
        return Ok(None);
    }
    let content_budget = target_mid - 2;
    if trimmed_left.len() > content_budget {
        let over = trimmed_left.len() - content_budget;
        return Err((
            format!(
                "inner box content is {}/{content_budget} cols (+{over} over) \
                 -- collides with inner right border rail",
                trimmed_left.len()
            ),
            FmtTier::Tier2ReportOnly,
        ));
    }
    let pad = content_budget - trimmed_left.len();
    Ok(Some(format!("{trimmed_left}{}{border} ", " ".repeat(pad))))
}

/// Adjusts Block header banners (` BLOCK ...`, ` Level 2 ...`, etc.).
fn repair_banner_mid(mid: &str, target_mid: usize) -> Option<String> {
    let is_banner_text = mid.starts_with(" BLOCK ")
        || mid.starts_with(" Level 2 ")
        || mid.starts_with(" Chambers:")
        || mid.starts_with(" Chambers ")
        || mid.starts_with(" Cogs:")
        || mid.starts_with(" Route ")
        || mid.starts_with(" Org Map:")
        || mid.starts_with(" AUDIT -->");
    if !is_banner_text {
        return None;
    }
    let clean = mid.trim_end();
    let trail_len = mid.len() - clean.len();
    if mid.len() < target_mid {
        if trail_len <= 1
            && let Some(idx) = mid.rfind(" | [Z:")
            && mid[..idx].ends_with(' ')
        {
            let left = mid[..idx].trim_end();
            let right = mid[idx + 1..].trim_end();
            let keep_trail = trail_len.max(1);
            let target_right_end = target_mid.saturating_sub(keep_trail);
            if left.len() + right.len() < target_right_end {
                let pad = target_right_end - left.len() - right.len();
                return Some(format!(
                    "{left}{}{right}{}",
                    " ".repeat(pad),
                    " ".repeat(keep_trail)
                ));
            }
            return None;
        }
        return Some(format!("{mid}{}", " ".repeat(target_mid - mid.len())));
    }
    if clean.len() < target_mid {
        return Some(format!("{clean}{}", " ".repeat(target_mid - clean.len())));
    }
    if let Some(idx) = mid.rfind(" | [Z:")
        && mid[..idx].ends_with(' ')
    {
        let left = mid[..idx].trim_end();
        let right = mid[idx + 1..].trim_end();
        let target_right_end = target_mid - 1;
        if left.len() + right.len() < target_right_end {
            let pad = target_right_end - left.len() - right.len();
            return Some(format!("{left}{}{right} ", " ".repeat(pad)));
        }
    }
    None
}

/// Repairs Pattern 3 Sovereign hull interior rows (`<prefix>|| ... ||<gutter>||`).
fn try_repair_hull_interior(
    line: &str,
    profile: &FmtTemplateProfile,
) -> Result<Option<String>, (String, FmtTier)> {
    let (prefix, rest) = split_comment_prefix(line);
    let Some(after_left) = rest.strip_prefix("||") else {
        return Ok(None);
    };
    let Some(without_right_wall) = after_left.strip_suffix("||") else {
        return Ok(None);
    };
    let Some(pillar_rel) = without_right_wall.rfind("||") else {
        return Ok(None);
    };
    let mid_inner = &without_right_wall[..pillar_rel];
    let gutter_raw = &without_right_wall[pillar_rel + 2..];
    let outer_gutter = normalize_gutter(gutter_raw, profile.gutter_width)
        .map_err(|e| (e, FmtTier::Tier2ReportOnly))?;
    let target_mid = profile.pillar_idx - prefix.len() - 2;

    let repaired_mid = if mid_inner.trim().is_empty() {
        " ".repeat(target_mid)
    } else if let Some(s) = repair_solid_border_mid(mid_inner, target_mid) {
        s
    } else if let Some(s) = repair_recessed_border_mid(mid_inner, target_mid) {
        s
    } else if let Some(s) = repair_dashed_divider_mid(mid_inner, target_mid) {
        s
    } else if mid_inner.trim_start().starts_with(':') && mid_inner.trim_end().ends_with(':') {
        match repair_bordered_content_mid(mid_inner, ':', target_mid)? {
            Some(s) => s,
            None => {
                return Err((
                    "unrecognized sanctuary box line in Tier 1".to_string(),
                    FmtTier::Tier2ReportOnly,
                ));
            }
        }
    } else if mid_inner.trim_start().starts_with('|') && mid_inner.trim_end().ends_with('|') {
        match repair_bordered_content_mid(mid_inner, '|', target_mid)? {
            Some(s) => s,
            None => {
                return Err((
                    "unrecognized inner box content row in Tier 1".to_string(),
                    FmtTier::Tier2ReportOnly,
                ));
            }
        }
    } else if let Some(s) = repair_banner_mid(mid_inner, target_mid) {
        s
    } else {
        return Err((
            "unrecognized drifted hull interior row".to_string(),
            FmtTier::Tier2ReportOnly,
        ));
    };

    Ok(Some(format!("{prefix}||{repaired_mid}||{outer_gutter}||")))
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Template Conformance Scoring vs Untemplated Assessment
// -----------------------------------------------------------------------------

/// Returns true if `line` contains `tok` cleanly bounded outside numbers/words.
fn has_bounded_chamber_token(line: &str, tok: &str) -> bool {
    let mut start = 0usize;
    let bytes = line.as_bytes();
    while let Some(pos) = line[start..].find(tok) {
        let abs = start + pos;
        let end = abs + tok.len();
        let prev_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric() && bytes[abs - 1] != b'_';
        let next_ok =
            end == bytes.len() || !bytes[end].is_ascii_alphanumeric() && bytes[end] != b'_';
        if prev_ok && next_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

/// Checks whether a line declares `BLOCK <N>:` via classic or Option A banner.
fn has_block_marker_line(line: &str, marker: &str) -> bool {
    is_block_banner_line(line, marker)
        || (line.contains("||") && line.contains(marker))
        || line.trim_start().starts_with(&format!("// {marker}"))
        || line.trim_start().starts_with(&format!("# {marker}"))
}

/// Checks whether `line` contains compact `Z:+1`/`Z:0`/`Z:-1` or `Z=` equivalent.
fn has_z_relief_line(line: &str, z_tok: &str) -> bool {
    let eq_tok = match z_tok {
        "Z:+1" => "Z=+1",
        "Z:0" => "Z=0",
        "Z:-1" => "Z=-1",
        other => other,
    };
    contains_z_compact(line, z_tok) || line.contains(eq_tok)
}

/// Computes `TemplateAlignment` comparing file lines against `profile` goal.
fn assess_template_alignment(
    raw_lines: &[&str],
    skipped_legacy: bool,
    changed: bool,
    diagnostics: &[FmtDiagnostic],
    profile: &FmtTemplateProfile,
    line_counts: (usize, usize),
    zone_metrics: ColumnZoneMetrics,
) -> TemplateAlignment {
    let (aligned_lines, framed_lines) = line_counts;
    let mut blocks_matched = 0usize;
    let mut missing_landmarks = Vec::new();
    if skipped_legacy {
        missing_landmarks.push(format!("Option A {}-col hull", profile.target_cols));
    }
    for b in &profile.block_markers {
        if raw_lines.iter().any(|l| has_block_marker_line(l, b)) {
            blocks_matched += 1;
        } else {
            missing_landmarks.push(b.trim_end_matches(':').to_string());
        }
    }

    let chambers_matched = profile
        .chamber_markers
        .iter()
        .filter(|ch| raw_lines.iter().any(|l| has_bounded_chamber_token(l, ch)))
        .count();

    let mut contracts_matched = 0usize;
    for c in &profile.contract_markers {
        if raw_lines.iter().any(|l| l.contains(c.as_str())) {
            contracts_matched += 1;
        } else {
            missing_landmarks.push(c.clone());
        }
    }

    let z_relief_matched = profile
        .z_relief_markers
        .iter()
        .filter(|z| raw_lines.iter().any(|l| has_z_relief_line(l, z)))
        .count();

    let has_exec_port = raw_lines
        .iter()
        .any(|l| l.contains("C.1") && l.contains("[EXEC]"));
    if profile.expects_exec_port && !has_exec_port {
        missing_landmarks.push("C.1 [EXEC]".to_string());
    }

    let missing_chambers = profile
        .chamber_markers
        .len()
        .saturating_sub(chambers_matched);
    if missing_chambers > 0 {
        missing_landmarks.push(format!("chambers(-{missing_chambers})"));
    }

    let geometry_pct = if skipped_legacy || framed_lines == 0 {
        0u8
    } else {
        ((aligned_lines * 100) / framed_lines).min(100) as u8
    };

    let matched_landmarks = blocks_matched
        + chambers_matched
        + contracts_matched
        + z_relief_matched
        + usize::from(profile.expects_exec_port && has_exec_port);
    let expected_landmarks = profile.block_markers.len()
        + profile.chamber_markers.len()
        + profile.contract_markers.len()
        + profile.z_relief_markers.len()
        + usize::from(profile.expects_exec_port);

    let structure_pct = (matched_landmarks * 100)
        .checked_div(expected_landmarks)
        .map_or(100, |v| v.min(100)) as u8;

    let alignment_pct = if skipped_legacy {
        if structure_pct == 0 {
            0
        } else {
            ((usize::from(structure_pct) * 40) / 100).clamp(1, 100) as u8
        }
    } else {
        ((usize::from(geometry_pct) * 60 + usize::from(structure_pct) * 40) / 100).min(100) as u8
    };

    let has_140_cap = raw_lines.iter().any(|l| {
        let t = l.strip_suffix('\r').unwrap_or(l);
        is_hull_cap_candidate(t) && t.len() == LEGACY_VAULT_COLS
    });

    let posture = if skipped_legacy {
        if blocks_matched > 0 || has_140_cap {
            TemplatePosture::UntemplatedClassic
        } else {
            TemplatePosture::UntemplatedRaw
        }
    } else if !diagnostics.is_empty() {
        TemplatePosture::DriftedTemplate
    } else if changed {
        TemplatePosture::NearTemplate
    } else if blocks_matched == profile.block_markers.len() {
        TemplatePosture::OnTemplate
    } else {
        TemplatePosture::OnTemplateFragment
    };

    TemplateAlignment {
        family: profile.family,
        source: profile.source.clone(),
        posture,
        target_cols: profile.target_cols,
        target_pillar_idx: profile.pillar_idx,
        blocks_matched,
        blocks_expected: profile.block_markers.len(),
        chambers_matched,
        chambers_expected: profile.chamber_markers.len(),
        contracts_matched,
        contracts_expected: profile.contract_markers.len(),
        z_relief_matched,
        z_relief_expected: profile.z_relief_markers.len(),
        has_exec_port,
        aligned_lines,
        framed_lines,
        geometry_pct,
        structure_pct,
        alignment_pct,
        zone_metrics,
        missing_landmarks,
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.4: Public Buffer & File Formatting Engines
// -----------------------------------------------------------------------------

/// Safely formats an in-memory Option A buffer against an explicit loaded
/// [`FmtTemplateProfile`], scoring templated vs untemplated conformance.
pub fn format_option_a_content_with_profile(
    text: &str,
    tolerance: usize,
    profile: &FmtTemplateProfile,
) -> FmtFileResult {
    let mut res = FmtFileResult::default();
    if text.is_empty() {
        res.alignment = assess_template_alignment(
            &[],
            true,
            false,
            &[],
            profile,
            (0, 0),
            ColumnZoneMetrics::default(),
        );
        return res;
    }

    let ends_with_lf = text.ends_with('\n');
    let body = text.strip_suffix('\n').unwrap_or(text);
    let raw_lines: Vec<&str> = body.split('\n').collect();

    if should_skip_as_legacy(&raw_lines, tolerance, profile) {
        res.formatted = text.to_string();
        res.skipped_legacy = true;
        let framed = raw_lines
            .iter()
            .filter(|l| {
                let t = l.strip_suffix('\r').unwrap_or(l).trim();
                !t.is_empty() && !(t.starts_with("#endif") && !t.contains("||"))
            })
            .count();
        res.alignment = assess_template_alignment(
            &raw_lines,
            true,
            false,
            &[],
            profile,
            (0, framed),
            ColumnZoneMetrics::default(),
        );
        return res;
    }

    let mut out_lines = Vec::with_capacity(raw_lines.len());
    let mut aligned_lines = 0usize;
    let mut framed_lines = 0usize;
    let mut zone_metrics = ColumnZoneMetrics::default();
    let mut in_tier3_multiline_principle = false;

    for (idx, &raw_line) in raw_lines.iter().enumerate() {
        let line_no = idx + 1;
        let had_cr = raw_line.ends_with('\r');
        let line = match raw_line.strip_suffix('\r') {
            Some(stripped) => {
                res.crlf_normalized += 1;
                res.changed = true;
                stripped
            }
            None => raw_line,
        };

        let trimmed = line.trim();
        if trimmed.is_empty() || (trimmed.starts_with("#endif") && !line.contains("||")) {
            out_lines.push(line.to_string());
            continue;
        }
        framed_lines += 1;

        if !line.is_ascii() {
            res.diagnostics.push(FmtDiagnostic {
                line: line_no,
                tier: FmtTier::Tier3Locked,
                message: "non-ASCII byte(s) refuse auto-formatting".to_string(),
            });
            out_lines.push(line.to_string());
            continue;
        }

        if let Some((left, marker, _)) = detect_framed_code_rail(line) {
            let eff_len = if line.len() > profile.target_cols {
                line.len()
            } else {
                profile.target_cols
            };
            zone_metrics.record(classify_framed_code_zone(
                left.trim_end().len(),
                eff_len,
                marker,
                profile.target_cols,
            ));
        } else if line.len() > profile.target_cols && !is_tier3_immutable_line(line) {
            zone_metrics.record(ColumnZone::HullOverflow);
        }

        if line.contains("@principle") {
            in_tier3_multiline_principle = true;
        } else if is_block_banner_line(line, "BLOCK 2:")
            || line.contains("@scripture_seal")
            || line.contains("+ - -")
        {
            in_tier3_multiline_principle = false;
        }

        if is_tier3_immutable_line(line) || in_tier3_multiline_principle {
            if is_clean_option_a_line(line, profile) {
                if !had_cr {
                    aligned_lines += 1;
                }
            } else {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier: FmtTier::Tier3Locked,
                    message: "Tier 3 immutable scripture/seal line drifted; manual repair needed"
                        .to_string(),
                });
            }
            out_lines.push(line.to_string());
            continue;
        }

        if is_clean_option_a_line(line, profile) {
            if let Err((msg, tier)) = check_or_repair_active_line(line, profile) {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier,
                    message: msg,
                });
            } else if !had_cr {
                aligned_lines += 1;
            }
            out_lines.push(line.to_string());
            continue;
        }

        let within_tol = line.len().abs_diff(profile.target_cols) <= tolerance;
        let repaired = if detect_framed_code_rail(line).is_some() {
            match check_or_repair_active_line(line, profile) {
                Ok(Some(fixed)) => Ok(fixed),
                Ok(None) => Err((
                    "unrecognized framed code rail".to_string(),
                    FmtTier::Tier2ReportOnly,
                )),
                Err(e) => Err(e),
            }
        } else {
            match try_repair_hull_cap(line, profile) {
                Ok(Some(fixed)) => Ok(fixed),
                Err((msg, tier)) if within_tol || msg.contains("collides") => Err((msg, tier)),
                Err(_) | Ok(None) => match try_repair_hull_interior(line, profile) {
                    Ok(Some(fixed)) => Ok(fixed),
                    Err((msg, tier))
                        if within_tol || msg != "unrecognized drifted hull interior row" =>
                    {
                        Err((msg, tier))
                    }
                    _ if !within_tol => Err((
                        format!(
                            "line length {} drifts beyond tolerance (+/-{tolerance} around {})",
                            line.len(),
                            profile.target_cols
                        ),
                        FmtTier::Tier2ReportOnly,
                    )),
                    Ok(None) | Err(_) => Err((
                        "drifted Option A line does not match safe Tier 1 geometry".to_string(),
                        FmtTier::Tier2ReportOnly,
                    )),
                },
            }
        };

        match repaired {
            Ok(after) if after == line => out_lines.push(line.to_string()),
            Ok(after) => {
                res.changed = true;
                res.lines_fixed += 1;
                res.diffs.push(FmtLineDiff {
                    line: line_no,
                    before: line.to_string(),
                    after: after.clone(),
                });
                out_lines.push(after);
            }
            Err((msg, tier)) => {
                res.diagnostics.push(FmtDiagnostic {
                    line: line_no,
                    tier,
                    message: msg,
                });
                out_lines.push(line.to_string());
            }
        }
    }

    res.formatted = out_lines.join("\n");
    if ends_with_lf {
        res.formatted.push('\n');
    }
    res.alignment = assess_template_alignment(
        &raw_lines,
        false,
        res.changed,
        &res.diagnostics,
        profile,
        (aligned_lines, framed_lines),
        zone_metrics,
    );
    res
}

/// Safely formats an in-memory Option A buffer using the embedded Rust template
/// goal, skipping untemplated `[80, 100]` and `140`-col legacy files cleanly.
pub fn format_option_a_content(text: &str, tolerance: usize) -> FmtFileResult {
    match FmtTemplateSet::load_embedded() {
        Ok(set) => format_option_a_content_with_profile(text, tolerance, &set.rust),
        Err(msg) => FmtFileResult {
            formatted: text.to_string(),
            diagnostics: vec![FmtDiagnostic {
                line: 1,
                tier: FmtTier::Tier2ReportOnly,
                message: msg,
            }],
            ..Default::default()
        },
    }
}

/// Runs `omnicheck fmt` on one file using a loaded [`FmtTemplateSet`] and emits
/// template-alignment telemetry, diffs, or atomic Tier 1 writes safely.
pub fn format_option_a_file_with_templates(
    path: &Path,
    mode: FmtMode,
    tolerance: usize,
    templates: &FmtTemplateSet,
    report: &mut CheckReport,
    out: &mut impl Write,
) -> FmtFileResult {
    report.items_checked += 1;
    let raw_bytes = match fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            report.push_error(path, None, format!("Failed to read file: {e}"));
            return FmtFileResult::default();
        }
    };
    let text = match String::from_utf8(raw_bytes) {
        Ok(s) => s,
        Err(_) => {
            report.push_error(
                path,
                None,
                "Tier3:Locked non-UTF-8/non-ASCII bytes refuse auto-formatting",
            );
            return FmtFileResult {
                diagnostics: vec![FmtDiagnostic {
                    line: 1,
                    tier: FmtTier::Tier3Locked,
                    message: "non-UTF-8 bytes refuse auto-formatting".to_string(),
                }],
                ..Default::default()
            };
        }
    };

    let profile = templates.profile_for_path(path);
    let res = format_option_a_content_with_profile(&text, tolerance, profile);
    report.push_trace("fmt", path, res.alignment.summary_line());
    if res.skipped_legacy {
        return res;
    }

    let has_tier3 = res
        .diagnostics
        .iter()
        .any(|d| d.tier == FmtTier::Tier3Locked);

    match mode {
        FmtMode::Check => {
            if res.crlf_normalized > 0 {
                report.push_error(
                    path,
                    None,
                    format!(
                        "{} CRLF line ending(s) need LF normalization (run --write)",
                        res.crlf_normalized
                    ),
                );
            }
            for diff in &res.diffs {
                report.push_error(
                    path,
                    Some(diff.line),
                    format!(
                        "Option A spacing drift ({} -> {} cols; fixable via --write)",
                        diff.before.len(),
                        diff.after.len()
                    ),
                );
            }
            for diag in &res.diagnostics {
                report.push_error(
                    path,
                    Some(diag.line),
                    format!("{}: {}", diag.tier, diag.message),
                );
            }
        }
        FmtMode::Diff => {
            for diff in &res.diffs {
                let _ = writeln!(
                    out,
                    "--- {}:{}\n- {}\n+ {}",
                    path.display(),
                    diff.line,
                    diff.before,
                    diff.after
                );
                report.push_error(
                    path,
                    Some(diff.line),
                    "Option A spacing diff pending (--write to apply)",
                );
            }
            if res.crlf_normalized > 0 && res.diffs.is_empty() {
                report.push_error(
                    path,
                    None,
                    format!(
                        "{} CRLF ending(s) pending LF normalization (--write)",
                        res.crlf_normalized
                    ),
                );
            }
            for diag in &res.diagnostics {
                report.push_error(
                    path,
                    Some(diag.line),
                    format!("{}: {}", diag.tier, diag.message),
                );
            }
        }
        FmtMode::Write => {
            if has_tier3 {
                report.push_error(
                    path,
                    None,
                    "Refused --write: Tier 3 immutable lock error present; file untouched",
                );
                for diag in &res.diagnostics {
                    report.push_error(
                        path,
                        Some(diag.line),
                        format!("{}: {}", diag.tier, diag.message),
                    );
                }
                return res;
            }
            if res.changed {
                if let Err(e) = fs::write(path, res.formatted.as_bytes()) {
                    report.push_error(path, None, format!("Failed to write formatted file: {e}"));
                    return res;
                }
                report.notes.push(format!(
                    "Formatted {}: {} line(s) repaired, {} CRLF normalized [{}]",
                    path.display(),
                    res.lines_fixed,
                    res.crlf_normalized,
                    res.alignment.family.as_str()
                ));
            }
            for diag in &res.diagnostics {
                report.push_error(
                    path,
                    Some(diag.line),
                    format!("{}: {}", diag.tier, diag.message),
                );
            }
        }
    }

    res
}

/// Runs `omnicheck fmt` on one file resolving default disk/embedded templates.
pub fn format_option_a_file(
    path: &Path,
    mode: FmtMode,
    tolerance: usize,
    report: &mut CheckReport,
    out: &mut impl Write,
) -> FmtFileResult {
    match FmtTemplateSet::load_default() {
        Ok(set) => format_option_a_file_with_templates(path, mode, tolerance, &set, report, out),
        Err(msg) => {
            report.items_checked += 1;
            report.push_error(path, None, msg);
            FmtFileResult::default()
        }
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Live-Template Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Template-Dogfooding Formatter Self-Audit Probe
// -----------------------------------------------------------------------------

/// Joins an array of 5 template block slices with a single blank divider row.
fn concat_template_blocks(blocks: [&str; 5]) -> String {
    let mut out = String::new();
    for (idx, b) in blocks.iter().enumerate() {
        if idx > 0 && !out.ends_with("\n\n") {
            out.push('\n');
        }
        out.push_str(b.trim_end_matches('\n'));
        out.push('\n');
    }
    out
}

/// Runs self-audit proving Rust, C, TOML & CMake templates validate cleanly,
/// score `OnTemplate`, restore perturbed rows, enforce Tier 3, and skip legacy.
///
/// # Errors
/// Returns a static diagnostic string if any template invariant or tier check fails.
pub fn fmt_self_audit() -> Result<(), &'static str> {
    let embedded = FmtTemplateSet::load_embedded()
        .map_err(|_| "fmt self-audit failed: embedded template load failed")?;
    for (prof, expect_exec) in [
        (&embedded.rust, true),
        (&embedded.c, true),
        (&embedded.toml, false),
        (&embedded.cmake, true),
        (&embedded.go, true),
    ] {
        if prof.target_cols != SOVEREIGN_VAULT_COLS
            || prof.pillar_idx != 122
            || prof.room_right_idx != 120
            || prof.gutter_width != 17
            || prof.right_cap_len != 21
            || prof.block_markers.len() != 5
            || prof.contract_markers.len() != 6
            || prof.z_relief_markers.len() != 3
            || prof.expects_exec_port != expect_exec
        {
            return Err(
                "fmt self-audit failed: loaded template goal geometry or landmarks drifted",
            );
        }
    }

    if let Some(disk_dir) = discover_default_templates_dir() {
        let disk = FmtTemplateSet::load_from_dir(&disk_dir)
            .map_err(|_| "fmt self-audit failed: disk template load failed")?;
        if !disk.rust.same_target_shape(&embedded.rust)
            || !disk.c.same_target_shape(&embedded.c)
            || !disk.toml.same_target_shape(&embedded.toml)
            || !disk.cmake.same_target_shape(&embedded.cmake)
            || !disk.go.same_target_shape(&embedded.go)
        {
            return Err("fmt self-audit failed: disk templates diverged from embedded templates");
        }
    }

    for (prof, blocks) in [
        (&embedded.rust, EMBEDDED_RUST_BLOCKS),
        (&embedded.c, EMBEDDED_C_BLOCKS),
        (&embedded.toml, EMBEDDED_TOML_BLOCKS),
        (&embedded.cmake, EMBEDDED_CMAKE_BLOCKS),
        (&embedded.go, EMBEDDED_GO_BLOCKS),
    ] {
        let gold = concat_template_blocks(blocks);
        let res = format_option_a_content_with_profile(&gold, DEFAULT_FMT_TOLERANCE, prof);
        if res.changed
            || !res.diagnostics.is_empty()
            || res.skipped_legacy
            || res.alignment.posture != TemplatePosture::OnTemplate
            || res.alignment.geometry_pct != 100
            || res.alignment.alignment_pct != 100
        {
            return Err(
                "fmt self-audit failed: concatenated live template did not score OnTemplate",
            );
        }
    }

    let rust_gold = concat_template_blocks(EMBEDDED_RUST_BLOCKS);
    let drifted_rust = rust_gold
        .replacen("===", "=", 1)
        .replacen(" || [Z:+1] SOVEREIGN", "  || [Z:+1] SOVEREIGN", 1)
        .replacen("---+", "-+", 1)
        .replacen(" // ==| || [PIN] NO_STD", "// ==| || [PIN] NO_STD", 1)
        .replacen(" // | || [B.1] FN_VAL", "// | || [B.1] FN_VAL", 1);
    let fixed =
        format_option_a_content_with_profile(&drifted_rust, DEFAULT_FMT_TOLERANCE, &embedded.rust);
    if fixed.formatted != rust_gold
        || fixed.lines_fixed < 3
        || !fixed.diagnostics.is_empty()
        || fixed.alignment.posture != TemplatePosture::NearTemplate
    {
        return Err("fmt self-audit failed: Tier 1 template repair did not restore Rust gold");
    }

    let cmake_gold = concat_template_blocks(EMBEDDED_CMAKE_BLOCKS);
    let drifted_cmake = cmake_gold
        .replacen("===", "=", 1)
        .replacen("---+", "-+", 1)
        .replacen(" # | || [O.1] CMAKE_MIN", "# | || [O.1] CMAKE_MIN", 1);
    let fixed_cm = format_option_a_content_with_profile(
        &drifted_cmake,
        DEFAULT_FMT_TOLERANCE,
        &embedded.cmake,
    );
    if fixed_cm.formatted != cmake_gold
        || fixed_cm.lines_fixed < 3
        || !fixed_cm.diagnostics.is_empty()
        || fixed_cm.alignment.posture != TemplatePosture::NearTemplate
    {
        return Err("fmt self-audit failed: Tier 1 template repair did not restore CMake gold");
    }

    let seal_drifted = rust_gold.replacen("@scripture_seal OMNI-SEAL-V2:", "@scripture_seal O:", 1);
    let locked =
        format_option_a_content_with_profile(&seal_drifted, DEFAULT_FMT_TOLERANCE, &embedded.rust);
    if locked.changed
        || locked.alignment.posture != TemplatePosture::DriftedTemplate
        || !locked
            .diagnostics
            .iter()
            .any(|d| d.tier == FmtTier::Tier3Locked)
    {
        return Err("fmt self-audit failed: Tier 3 lock did not protect template seal line");
    }

    let classic = concat!(
        "// BLOCK 1:\n// BLOCK 2:\n// BLOCK 3:\n",
        "// BLOCK 4:\n// BLOCK 5:\npub fn c() {}\n"
    );
    let classic_res =
        format_option_a_content_with_profile(classic, DEFAULT_FMT_TOLERANCE, &embedded.rust);
    if !classic_res.skipped_legacy
        || classic_res.changed
        || classic_res.alignment.posture != TemplatePosture::UntemplatedClassic
        || classic_res.alignment.blocks_matched != 5
    {
        return Err("fmt self-audit failed: classic 5-block file misclassified");
    }

    let raw_res = format_option_a_content_with_profile(
        "pub fn raw_only() {}\n",
        DEFAULT_FMT_TOLERANCE,
        &embedded.rust,
    );
    if !raw_res.skipped_legacy
        || raw_res.changed
        || raw_res.alignment.posture != TemplatePosture::UntemplatedRaw
        || raw_res.alignment.alignment_pct != 0
    {
        return Err("fmt self-audit failed: raw untemplated snippet misclassified");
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

    /// Perturbs exact line patterns drawn directly from Rust, C, TOML, and
    /// CMake templates so tests verify all 4 real template blueprints cleanly.
    fn perturb_line_once(line: &str) -> String {
        for pat in [" // ==| ||", " // | ||", " # ==| ||", " # | ||"] {
            if let Some(pos) = line.rfind(pat) {
                return format!("{}{}", &line[..pos], &line[pos + 1..]);
            }
        }
        for pat in [
            "====",
            "----",
            " - - - ",
            "  | ||",
            "  : ||",
            "  || [Z:+1]",
            "   | [Z:",
        ] {
            if let Some(pos) = line.find(pat) {
                let drop_n = if pat == "====" || pat == " - - - " { 2 } else { 1 };
                return format!("{}{}", &line[..pos], &line[pos + drop_n..]);
            }
        }
        line.to_string()
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Live 4-Family Templates & Exact Tier 1 Repair)
    // -------------------------------------------------------------------------

    #[test]
    fn test_fmt_sec1_always_pass_template_roundtrip_and_idempotency() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates valid");

        for (blocks, prof) in [
            (EMBEDDED_RUST_BLOCKS, &set.rust),
            (EMBEDDED_C_BLOCKS, &set.c),
            (EMBEDDED_TOML_BLOCKS, &set.toml),
            (EMBEDDED_CMAKE_BLOCKS, &set.cmake),
            (EMBEDDED_GO_BLOCKS, &set.go),
        ] {
            for block in blocks {
                let r = format_option_a_content_with_profile(block, DEFAULT_FMT_TOLERANCE, prof);
                assert!(!r.changed && r.diagnostics.is_empty() && !r.skipped_legacy);
                assert_eq!(r.alignment.posture, TemplatePosture::OnTemplateFragment);
                assert_eq!(r.alignment.geometry_pct, 100);
            }

            let gold = concat_template_blocks(blocks);
            let mut mutated = Vec::new();
            let mut expected_edits = 0usize;
            for line in gold.lines() {
                let is_target = line.starts_with("// +=")
                    || line.starts_with("# +=")
                    || line.starts_with("// || BLOCK ")
                    || line.starts_with("# || BLOCK ")
                    || line.starts_with("// || +---[ M.1")
                    || line.starts_with("# || +---[ M.1")
                    || line.starts_with("// || | - -")
                    || line.starts_with("# || | - -")
                    || line.starts_with("// || | @file")
                    || line.starts_with("# || | @file")
                    || line.starts_with("// ||   + - -")
                    || line.starts_with("# ||   + - -")
                    || line.starts_with("// ||   :   For Everyday")
                    || line.starts_with("# ||   :   For Everyday")
                    || line.contains("[POD] END_CF")
                    || line.contains("[B.1] FN_VAL")
                    || line.contains("[C.2] SEAL_ID")
                    || line.contains("[O.1] ID")
                    || line.contains("[B.1] T0_NAME")
                    || line.contains("[B.1] FN_BIND")
                    || line.contains("[C.2] POS_1");
                if is_target && !is_tier3_immutable_line(line) {
                    let p = perturb_line_once(line);
                    if p != line {
                        expected_edits += 1;
                    }
                    mutated.push(p);
                } else {
                    mutated.push(line.to_string());
                }
            }
            assert!(expected_edits >= 8, "expected >=8 perturbed rows");
            let crlf_input = format!("{}\r\n", mutated.join("\r\n"));
            let fixed =
                format_option_a_content_with_profile(&crlf_input, DEFAULT_FMT_TOLERANCE, prof);
            assert!(
                fixed.diagnostics.is_empty(),
                "diags ({}): {:?}",
                prof.family.as_str(),
                fixed.diagnostics
            );
            assert_eq!(fixed.alignment.posture, TemplatePosture::NearTemplate);
            assert_eq!(fixed.lines_fixed, expected_edits);
            assert_eq!(fixed.formatted, gold);

            let idem =
                format_option_a_content_with_profile(&fixed.formatted, DEFAULT_FMT_TOLERANCE, prof);
            assert!(!idem.changed);
            assert_eq!(idem.alignment.posture, TemplatePosture::OnTemplate);
            assert_eq!(idem.alignment.alignment_pct, 100);
        }
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Tier 2 Report-Only & Tier 3 Hard Locks)
    // -------------------------------------------------------------------------

    #[test]
    fn test_fmt_sec2_never_fail_tier2_and_tier3_refuse_mutation() {
        let set = FmtTemplateSet::load_embedded().unwrap();
        let cap = EMBEDDED_RUST_BLOCKS[0].lines().next().unwrap();
        let over_100 = format!(
            "const X: &str = \"{}\";  // | || [B.1] OVER      ||",
            "a".repeat(86)
        );
        let cont = format!(
            "#define BAD(x) \\{}// | || [O.3] CONT      ||",
            " ".repeat(101)
        );
        let seal = "// ||   : @scripture_seal OMNI-SEAL-V1:drifted : || [SEAL] ALGO-02  ||";
        let too_wide_drift =
            "// short line that drifts well beyond tolerance ||                 ||";
        let buf = format!("{cap}\n{over_100}\n{cont}\n{seal}\n{too_wide_drift}\n{cap}\n");

        let out = format_option_a_content_with_profile(&buf, DEFAULT_FMT_TOLERANCE, &set.c);
        assert!(!out.changed);
        assert_eq!(out.formatted, buf);
        assert_eq!(out.alignment.posture, TemplatePosture::DriftedTemplate);
        assert!(
            out.diagnostics
                .iter()
                .any(|d| d.line == 2 && d.tier == FmtTier::Tier2ReportOnly)
        );
        assert!(
            out.diagnostics
                .iter()
                .any(|d| d.line == 3 && d.tier == FmtTier::Tier2ReportOnly)
        );
        assert!(
            out.diagnostics
                .iter()
                .any(|d| d.line == 4 && d.tier == FmtTier::Tier3Locked)
        );
        assert!(
            out.diagnostics
                .iter()
                .any(|d| d.line == 5 && d.tier == FmtTier::Tier2ReportOnly)
        );
    }

    #[test]
    fn test_fmt_sec2_zone3_refactor_and_zone4_gutter_cut_never_truncate() {
        let set = FmtTemplateSet::load_embedded().unwrap();
        let cap = EMBEDDED_RUST_BLOCKS[0].lines().next().unwrap();
        let zone3_line = format!("let x: usize = 1;{}// | || [B.1] ZONE3     ||", " ".repeat(88));
        let mut zone3_chars = format!("let x = \"{}\";", "a".repeat(95));
        while zone3_chars.len() < 117 {
            zone3_chars.push(' ');
        }
        let z3 = format!("{zone3_chars}// | || [B.1] Z3_REF    ||");
        let mut z4_code = format!("let cut = \"{}\";", "b".repeat(106));
        let z4 = format!("{z4_code}// | || [B.1] Z4_CUT    ||");
        let _ = zone3_line;
        let _ = &mut z4_code;
        let buf = format!("{cap}\n{z3}\n{z4}\n{cap}\n");
        let res = format_option_a_content_with_profile(&buf, DEFAULT_FMT_TOLERANCE, &set.rust);
        assert!(!res.changed, "formatter must never truncate zone 3/4 code");
        assert_eq!(res.formatted, buf);
        assert!(
            res.diagnostics
                .iter()
                .any(|d| d.line == 2
                    && d.message.contains("Zone3:Refactor")
                    && d.message.contains("/100 cols")),
            "diags: {:?}",
            res.diagnostics
        );
        assert!(
            res.diagnostics
                .iter()
                .any(|d| d.line == 3
                    && d.message.contains("Zone4:GutterCut")
                    && d.message.contains("cols (+")),
            "diags: {:?}",
            res.diagnostics
        );
        assert!(res.alignment.zone_metrics.asymmetric_score_100() < 0);
    }

    #[test]
    fn test_fmt_sec2_smart_wide_gap_rail_box_and_tablet_auto_align() {
        let set = FmtTemplateSet::load_embedded().unwrap();
        assert_eq!(TemplateFamily::for_path(Path::new("x.tablet")), TemplateFamily::Toml);
        assert_eq!(TemplateFamily::for_path(Path::new("x.omni")), TemplateFamily::Toml);
        assert_eq!(TemplateFamily::for_path(Path::new("x.tape")), TemplateFamily::Toml);

        let cap_rs = EMBEDDED_RUST_BLOCKS[0].lines().next().unwrap();
        let tight_code = "pub const X: u8 = 1; // | || [O.3] WIDE_SNAP ||";
        let tight_box = "// || | @file  short.rs | || [M.1] FILE ||";
        let buf = format!("{cap_rs}\n{tight_code}\n{tight_box}\n{cap_rs}\n");
        let rep = format_option_a_content_with_profile(&buf, DEFAULT_FMT_TOLERANCE, &set.rust);
        assert!(rep.diagnostics.is_empty(), "diags: {:?}", rep.diagnostics);
        assert!(rep.changed && rep.lines_fixed == 2);
        for line in rep.formatted.lines() {
            assert_eq!(line.len(), SOVEREIGN_VAULT_COLS);
        }

        let tab_cap = format!("+{}+", "=".repeat(141));
        let tab_box = "|| | id : short | || [O.1] ID ||";
        let tab_buf = format!("{tab_cap}\n{tab_box}\n{tab_cap}\n");
        let tab_rep =
            format_option_a_content_with_profile(&tab_buf, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert!(tab_rep.diagnostics.is_empty(), "diags: {:?}", tab_rep.diagnostics);
        assert_eq!(tab_rep.lines_fixed, 1);
        assert_eq!(tab_rep.formatted.lines().nth(1).unwrap().len(), SOVEREIGN_VAULT_COLS);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Templated vs Untemplated & Disk Parity Bounds)
    // -------------------------------------------------------------------------

    #[test]
    fn test_fmt_sec3_invariants_untemplated_vs_templated_and_parity() {
        let set = FmtTemplateSet::load_default().expect("default templates load");
        let emb = FmtTemplateSet::load_embedded().expect("embedded templates load");
        assert!(set.rust.same_target_shape(&emb.rust));
        assert!(set.c.same_target_shape(&emb.c));
        assert!(set.toml.same_target_shape(&emb.toml));
        assert!(set.cmake.same_target_shape(&emb.cmake));
        assert!(set.go.same_target_shape(&emb.go));

        assert_eq!(TemplateFamily::for_path(Path::new("x.rs")), TemplateFamily::Rust);
        assert_eq!(TemplateFamily::for_path(Path::new("main.go")), TemplateFamily::Go);
        assert_eq!(TemplateFamily::for_path(Path::new("go.mod")), TemplateFamily::Go);
        assert_eq!(TemplateFamily::for_path(Path::new("x.h")), TemplateFamily::C);
        assert_eq!(
            TemplateFamily::for_path(Path::new("registry.toml")),
            TemplateFamily::Toml
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("track.frame")),
            TemplateFamily::Toml
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("cargo.slate")),
            TemplateFamily::Toml
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("CMakeLists.txt")),
            TemplateFamily::Cmake
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("cmake.slate")),
            TemplateFamily::Cmake
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("rules.cmake")),
            TemplateFamily::Cmake
        );

        let frame_gold = format!("+==[ track ]{}+{}+", "=".repeat(110), "=".repeat(19));
        assert_eq!(frame_gold.len(), SOVEREIGN_VAULT_COLS);
        let frame_drifted = format!("+==[ track ]{}+{}+", "=".repeat(108), "=".repeat(19));
        let frame_rep = format_option_a_content_with_profile(
            &format!("{frame_gold}\n{frame_drifted}\n{frame_gold}\n"),
            DEFAULT_FMT_TOLERANCE,
            &set.toml,
        );
        assert!(frame_rep.changed && frame_rep.diagnostics.is_empty());
        assert_eq!(frame_rep.lines_fixed, 1);
        assert_eq!(
            frame_rep.formatted,
            format!("{frame_gold}\n{frame_gold}\n{frame_gold}\n")
        );

        let cap_140 = format!("// +{}+{}+", "=".repeat(115), "=".repeat(19));
        let legacy_140 = format!("{cap_140}\n// || BLOCK 1: LEGACY 140 ||\n{cap_140}\n");
        let skip_140 = format_option_a_content(&legacy_140, DEFAULT_FMT_TOLERANCE);
        assert!(skip_140.skipped_legacy);
        assert!(!skip_140.changed);
        assert_eq!(
            skip_140.alignment.posture,
            TemplatePosture::UntemplatedClassic
        );

        let raw = format_option_a_content("fn plain() {}\n", DEFAULT_FMT_TOLERANCE);
        assert_eq!(raw.alignment.posture, TemplatePosture::UntemplatedRaw);
        assert_eq!(raw.alignment.alignment_pct, 0);

        let rust_gold = concat_template_blocks(EMBEDDED_RUST_BLOCKS);
        let on_tmpl = format_option_a_content(&rust_gold, DEFAULT_FMT_TOLERANCE);
        assert!(raw.alignment.alignment_pct < skip_140.alignment.alignment_pct);
        assert!(skip_140.alignment.alignment_pct < on_tmpl.alignment.alignment_pct);

        assert_eq!(parse_tolerance_value("8"), Ok(8));
        assert!(parse_tolerance_value("0").is_err());
        assert!(parse_tolerance_value("25").is_err());
        assert!(parse_tolerance_value("abc").is_err());
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Epilogue Readiness Probe)
    // -------------------------------------------------------------------------

    #[test]
    fn test_fmt_sec4_emergence_self_audit_and_readiness() {
        assert!(fmt_self_audit().is_ok());
        assert!(is_fmt_ready());
        assert_eq!(fmt_status(), "READY");
        assert_eq!(FMT_MODULE_ID, "omnicode.track7.validator.omnicheck.fmt");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Live Output Port, Epilogue Readiness Probes & T4 Switch Positions )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when [`fmt_self_audit`] verifies all formatter invariants.
pub fn is_fmt_ready() -> bool {
    fmt_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for lightweight Track 7 readiness probes.
pub fn fmt_status() -> &'static str {
    if is_fmt_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

/// Canonical dot-separated module identity emitted by Track 7 telemetry.
pub const FMT_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.fmt";
