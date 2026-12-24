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

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::rules::RuleSet;

/// Canonical width of structural `====` comment banners (`[STANDARD BEDROCK]`).
///
/// Kept at 80 columns so block dividers align cleanly in classic split panes,
/// rescue serial TTYs, and Sovereign Vellum vault walls while body prose and
/// deep file paths share the 100-column ceiling ([`MAX_LINE_COLS`]).
pub const BANNER_COLS: usize = 80;

/// Maximum permitted column width for normal code, TOML lines, and comment prose.
pub const MAX_LINE_COLS: usize = 100;

/// Exact line length required on every row of a legacy `100`-col `.tablet` vault.
pub const TABLET_VAULT_COLS: usize = 100;

/// One-based column index of the solid central pillar separating Inner Court
/// machine data (`cols 2..76`) from the Outer Court Gutter (`cols 78..99`).
pub const TABLET_PILLAR_COL: usize = 77;

/// One-based left outer column index of an Inner Room inside a `.tablet` vault.
pub const TABLET_ROOM_LEFT_COL: usize = 3;

/// One-based right outer column index of an Inner Room inside a `.tablet` vault.
pub const TABLET_ROOM_RIGHT_COL: usize = 75;

/// Transitional legacy Sovereign Vellum Vault column width (`140` cols).
pub const LEGACY_VAULT_COLS: usize = 140;

/// One-based starting column of `||` Pillar inside transitional `140`-col frames.
pub const LEGACY_VAULT_PILLAR_COL: usize = 120;

/// Option A Sovereign Vellum Vault visible column width (`143` + `1` LF = `144` B).
pub const SOVEREIGN_VAULT_COLS: usize = 143;

/// One-based starting column of `||` Pillar inside Option A `143`-col frames (`cols 123..124`).
pub const SOVEREIGN_PILLAR_COL: usize = 123;

/// One-based right rail column of Inner Room inside Option A `143`-col frames (`Lucas L(10)=121`).
pub const SOVEREIGN_ROOM_RIGHT_COL: usize = 121;

/// Golden code column ceiling (`1..=80` cols) carrying `+1` zone weight.
pub const CODE_GOLDEN_COLS: usize = 80;

/// Risky-but-valid code column ceiling (`81..=100` cols) carrying neutral `0` weight.
pub const CODE_RISKY_MAX_COLS: usize = 100;

/// Zero-based gap start column (`121`, 1-based col `122`) before central `||` gutter.
pub const GUTTER_START_COL: usize = 122;

/// Standard line ceiling for modern AsciiDoc (`.adoc`) open-border documents (`100`).
pub const ADOC_MAX_LINE_COLS: usize = 100;

/// Legacy extended line ceiling retained for unwrapped legacy `.adoc` prose/tables (`1024`).
pub const LEGACY_ADOC_MAX_LINE_COLS: usize = 1024;

/// Canonical open-border ceiling/floor width (`100`-col tagged beams) for modern `.adoc` files.
pub const ADOC_CEILING_COLS: usize = 100;

/// Standard line ceiling for modern Markdown (`.md`) open-border documents (`100`).
pub const MD_MAX_LINE_COLS: usize = 100;

/// Canonical open-border ceiling/floor width (`100`-col HTML-comment seams) for modern `.md`.
pub const MD_CEILING_COLS: usize = 100;

/// Asymmetric zone score weight for Golden (`1..=80`) active code lines (`+1`).
pub const ZONE_WEIGHT_GOLDEN: i64 = 1;

/// Asymmetric zone score weight for RiskyValid (`81..=100`) active code lines (`0`).
pub const ZONE_WEIGHT_RISKY: i64 = 0;

/// Asymmetric zone score weight for RefactorOptimize (`101..=max`) lines (`-4`).
pub const ZONE_WEIGHT_REFACTOR: i64 = -4;

/// Asymmetric zone score weight for GutterCut code-into-gutter lines (`-15`).
pub const ZONE_WEIGHT_GUTTER_CUT: i64 = -15;

/// Asymmetric zone score weight for framed lines overflowing `vault_cols` (`-25`).
pub const ZONE_WEIGHT_OVERFLOW: i64 = -25;

/// Requested audit granularity passed from CLI or callers (`auto`, `whole`, or `block`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScopeMode {
    /// Automatically uses [`AuditScope::BlockUnit`] only for single-block template schemas;
    /// every normal production file defaults to strict [`AuditScope::WholeFile`].
    #[default]
    Auto,
    /// Strictly requires all 5 blocks (`BLOCK 1:`..`BLOCK 5:`) in monotonic order.
    Whole,
    /// Evaluates only the present block(s) (`1..=5`) for block-by-block WIP or prefabs.
    Block,
}

impl ScopeMode {
    /// Parses a CLI `--scope` selector token (`auto`, `whole`, or `block`).
    ///
    /// # Errors
    /// Returns a concise diagnostic string when `token` is unrecognized.
    pub fn parse(token: &str) -> Result<Self, String> {
        match token.trim().to_ascii_lowercase().as_str() {
            "auto" => Ok(Self::Auto),
            "whole" => Ok(Self::Whole),
            "block" => Ok(Self::Block),
            other => Err(format!(
                "invalid --scope '{other}' (expected auto, whole, or block)"
            )),
        }
    }

    /// Returns the canonical ASCII CLI token (`"auto"`, `"whole"`, or `"block"`).
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Whole => "whole",
            Self::Block => "block",
        }
    }
}

/// Resolved dual-granularity audit scope governing whole-file vs block-unit grading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditScope {
    /// Full 5-block sovereign artifact (`BLOCK 1:`..`BLOCK 5:` mandatory).
    WholeFile,
    /// Individual block template or WIP slice (`present_mask` bit `i` = Block `i+1`).
    BlockUnit {
        /// Bitmask of present `BLOCK 1..5` banners (`bit 0` = Block 1 .. `bit 4` = Block 5).
        present_mask: u8,
        /// `true` when buffer is a living template schema (`schema_tier=template_schema` or
        /// located under `validator/templates/`).
        is_template_schema: bool,
    },
}

impl AuditScope {
    /// Returns `true` when 1-based block `block_num` (`1..=5`) is active in this scope.
    pub const fn has_block(self, block_num: usize) -> bool {
        if block_num < 1 || block_num > 5 {
            return false;
        }
        match self {
            Self::WholeFile => true,
            Self::BlockUnit { present_mask, .. } => (present_mask & (1u8 << (block_num - 1))) != 0,
        }
    }

    /// Returns `true` when evaluating a single block or partial block slice.
    pub const fn is_block_unit(self) -> bool {
        matches!(self, Self::BlockUnit { .. })
    }

    /// Returns `true` when evaluating a living template schema blueprint.
    pub const fn is_template_schema(self) -> bool {
        matches!(
            self,
            Self::BlockUnit {
                is_template_schema: true,
                ..
            }
        )
    }

    /// Returns the active 5-bit block mask (`0x1F` for `WholeFile`).
    pub const fn present_mask(self) -> u8 {
        match self {
            Self::WholeFile => 0x1F,
            Self::BlockUnit { present_mask, .. } => present_mask,
        }
    }
}

/// Parsed 3-level Subsection coordinate (`---[ <B>.<S>.<U>: <Title> ]---`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubsectionCoord {
    /// Enclosing block letter (`M`, `O`, `B`, `A`, or `C`).
    pub block: char,
    /// Enclosing section number (`Y` in `X.Y.Z`).
    pub section: usize,
    /// Monotonic subsection index within the section (`Z` in `X.Y.Z`, `>= 1`).
    pub subsection: usize,
}

/// Parsed 4-level Semantic Group coordinate (`- - [ Group <B>.<S>.<U>.<g>: <Title> ] - -`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupCoord {
    /// Enclosing block letter (`M`, `O`, `B`, `A`, or `C`).
    pub block: char,
    /// Enclosing section number (`Y` in `X.Y.Z.<g>`).
    pub section: usize,
    /// Enclosing subsection number (`Z` in `X.Y.Z.<g>`).
    pub subsection: usize,
    /// Monotonic lowercase semantic group letter (`a..=z`).
    pub group: char,
}

/// Sequential 5-Block envelope markers required across clean-room artifacts.
pub const REQUIRED_BLOCKS: [&str; 5] = ["BLOCK 1:", "BLOCK 2:", "BLOCK 3:", "BLOCK 4:", "BLOCK 5:"];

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

/// Quad-state Sovereign Metadata Standard classification verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataTier {
    /// Full `143`-col Option A Sovereign Vellum Vault (`M.1..M.8`, `Z=+1/0/-1`, seal + echo).
    Standard,
    /// Clean minimal / skeleton-mode Block 1 passing baseline gates awaiting uplift (`0:MINIMAL`).
    Minimal,
    /// Clean legacy Rev 5 or transitional `140`-col Block 1 passing with debt (`-1:OUTDATED`).
    AlignedOutdated,
    /// Broken metadata syntax, tampered seal, missing blocks, or errors (`NULL:ERROR`).
    Misaligned,
}

impl MetadataTier {
    /// Returns the canonical token (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, `NULL:ERROR`).
    pub const fn as_token(self) -> &'static str {
        match self {
            Self::Standard => "+1:STANDARD",
            Self::Minimal => "0:MINIMAL",
            Self::AlignedOutdated => "-1:OUTDATED",
            Self::Misaligned => "NULL:ERROR",
        }
    }

    /// Returns `true` when Block 1 passed (`+1:STANDARD`, `0:MINIMAL`, or `-1:OUTDATED`).
    pub const fn is_passing(self) -> bool {
        !matches!(self, Self::Misaligned)
    }
}

/// Quad-state Opening Block (Block 2 Fractal Intake) conformance classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpeningTier {
    /// Full `143`-col Option A Opening Vestibule, `O.1..O.6`, zero orphan preamble, honest posture.
    Standard,
    /// Clean minimal / skeleton-mode Block 2 passing baseline gates (`0:MINIMAL`).
    Minimal,
    /// Clean legacy Rev 5 or transitional `140`-col Block 2 passing with debt (`-1:OUTDATED`).
    AlignedOutdated,
    /// Missing `BLOCK 2:`, broken Vestibule hull, or dishonest posture claim (`NULL:ERROR`).
    Misaligned,
}

impl OpeningTier {
    /// Returns the canonical token (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, `NULL:ERROR`).
    pub const fn as_token(self) -> &'static str {
        match self {
            Self::Standard => "+1:STANDARD",
            Self::Minimal => "0:MINIMAL",
            Self::AlignedOutdated => "-1:OUTDATED",
            Self::Misaligned => "NULL:ERROR",
        }
    }

    /// Returns `true` when Block 2 passed (`+1:STANDARD`, `0:MINIMAL`, or `-1:OUTDATED`).
    pub const fn is_passing(self) -> bool {
        !matches!(self, Self::Misaligned)
    }
}

/// Quad-state Body Block (Block 3 Engine of Cogs) conformance classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyTier {
    /// Full `143`-col Option A Body Card (`[PROTO]` / `SYNTYNE`), `B.0 -> B.1..B.N`,
    /// zero leaks & honest `@body_contract`.
    Standard,
    /// Clean minimal / skeleton-mode Block 3 passing baseline gates awaiting uplift (`0:MINIMAL`).
    Minimal,
    /// Clean legacy Rev 5 (`[EXEC]` or transitional `140`-col hull) passing with upgrade debt
    /// (`-1:OUTDATED`).
    AlignedOutdated,
    /// Missing `BLOCK 3:`, fractured frame, leaked Block 2/4/5 sections, or contract drift
    /// (`NULL:ERROR`).
    Misaligned,
}

impl BodyTier {
    /// Returns the canonical token (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, `NULL:ERROR`).
    pub const fn as_token(self) -> &'static str {
        match self {
            Self::Standard => "+1:STANDARD",
            Self::Minimal => "0:MINIMAL",
            Self::AlignedOutdated => "-1:OUTDATED",
            Self::Misaligned => "NULL:ERROR",
        }
    }

    /// Returns `true` when Block 3 passed (`+1:STANDARD`, `0:MINIMAL`, or `-1:OUTDATED`).
    pub const fn is_passing(self) -> bool {
        !matches!(self, Self::Misaligned)
    }
}

/// Quad-state Audit Block (Block 4 DAR QA Bench) conformance classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditTier {
    /// Full `143`-col Option A `A.0 -> A.1..A.N` QA Bench (`[VERIFY]`/`[VALIDATE]`/`[TRIAD]`,
    /// optional `[EMERGE]`), `AUDIT --> CLOSING` interlock, and honest `@audit_contract` (`+1`).
    Standard,
    /// Clean minimal / skeleton-mode Block 4 passing baseline gates (`0:MINIMAL`).
    Minimal,
    /// Valid legacy Rev 5 or transitional `140`-col Block 4 passing with debt (`-1:OUTDATED`).
    AlignedOutdated,
    /// Missing `BLOCK 4:`, malformed QA frame, destructive op, block leakage, out-of-order
    /// `A.0..A.N`, or false `@audit_contract` claim (`NULL:ERROR`).
    Misaligned,
}

impl AuditTier {
    /// Returns the canonical token (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, `NULL:ERROR`).
    pub const fn as_token(self) -> &'static str {
        match self {
            Self::Standard => "+1:STANDARD",
            Self::Minimal => "0:MINIMAL",
            Self::AlignedOutdated => "-1:OUTDATED",
            Self::Misaligned => "NULL:ERROR",
        }
    }

    /// Returns `true` when Block 4 passed (`+1:STANDARD`, `0:MINIMAL`, or `-1:OUTDATED`).
    pub const fn is_passing(self) -> bool {
        !matches!(self, Self::Misaligned)
    }
}

/// Quad-state Closing Block (Block 5 Output Port & Seal) conformance classification
/// across sovereign OmniCode files without breaking clean legacy or skeleton files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosingTier {
    /// Full `143`-col Option A `C.0 -> C.1..C.N` Output Port, 4 explicit `T4`
    /// positions, `AUDIT --> CLOSING` gate, WHY, and `@closing_contract` (`+1`).
    Standard,
    /// Clean minimal / skeleton-mode Block 5 passing baseline gates (`0:MINIMAL`).
    Minimal,
    /// Valid legacy Rev 5 or transitional `140`-col Block 5 (`-1:OUTDATED`).
    AlignedOutdated,
    /// Missing `BLOCK 5:`, malformed Closing frame, upstream block leakage, out-of-order
    /// `C.0..C.N`, or false `@closing_contract` claim (`NULL:ERROR`).
    Misaligned,
}

impl ClosingTier {
    /// Returns the token string (`+1:STANDARD`, `0:MINIMAL`, `-1:OUTDATED`, `NULL:ERROR`).
    pub const fn as_token(self) -> &'static str {
        match self {
            Self::Standard => "+1:STANDARD",
            Self::Minimal => "0:MINIMAL",
            Self::AlignedOutdated => "-1:OUTDATED",
            Self::Misaligned => "NULL:ERROR",
        }
    }

    /// Returns `true` when Block 5 passed (`+1:STANDARD`, `0:MINIMAL`, or `-1:OUTDATED`).
    pub const fn is_passing(self) -> bool {
        !matches!(self, Self::Misaligned)
    }
}

/// Aggregated validation outcome collected across one or more audited targets.
#[derive(Debug, Default)]
pub struct CheckReport {
    /// Count of files, Track directories, or fixture suites inspected.
    pub items_checked: usize,
    /// Count of audited files achieving full `+1:STANDARD` Sovereign Vellum metadata.
    pub metadata_standard: usize,
    /// Count of audited files passing in clean skeleton mode (`0:MINIMAL`).
    pub metadata_minimal: usize,
    /// Count of audited files passing as legacy/outdated (`-1:OUTDATED`).
    pub metadata_outdated: usize,
    /// Count of audited files failing (`NULL:ERROR`) Metadata Standard checks.
    pub metadata_misaligned: usize,
    /// Count of audited files achieving full `+1:STANDARD` Opening Block intake.
    pub opening_standard: usize,
    /// Count of audited files passing in clean skeleton mode (`0:MINIMAL`).
    pub opening_minimal: usize,
    /// Count of audited files passing as legacy/outdated (`-1:OUTDATED`).
    pub opening_outdated: usize,
    /// Count of audited files failing (`NULL:ERROR`) Opening Block checks.
    pub opening_misaligned: usize,
    /// Count of audited files achieving full `+1:STANDARD` Body Block conformance.
    pub body_standard: usize,
    /// Count of audited files passing in clean skeleton mode (`0:MINIMAL`).
    pub body_minimal: usize,
    /// Count of audited files passing as `-1:OUTDATED` for Body Block upgrades.
    pub body_outdated: usize,
    /// Count of audited files failing (`NULL:ERROR`) Body Block checks.
    pub body_misaligned: usize,
    /// Count of audited files achieving full `+1:STANDARD` Audit Block QA Bench.
    pub audit_standard: usize,
    /// Count of audited files passing in clean skeleton mode (`0:MINIMAL`).
    pub audit_minimal: usize,
    /// Count of audited files passing as `-1:OUTDATED` for Audit Block upgrades.
    pub audit_outdated: usize,
    /// Count of audited files failing (`NULL:ERROR`) Audit Block checks.
    pub audit_misaligned: usize,
    /// Count of audited files achieving full `+1:STANDARD` Closing Block output port.
    pub closing_standard: usize,
    /// Count of audited files passing in clean skeleton mode (`0:MINIMAL`).
    pub closing_minimal: usize,
    /// Count of audited files passing as `-1:OUTDATED` for Closing Block upgrades.
    pub closing_outdated: usize,
    /// Count of audited files failing (`NULL:ERROR`) Closing Block checks.
    pub closing_misaligned: usize,
    /// Informational notes emitted during execution (e.g., pending C headers).
    pub notes: Vec<String>,
    /// Ordered provenance traces recording what each auditor read and verified.
    pub traces: Vec<String>,
    /// Ordered list of warnings and errors discovered across checked items.
    pub issues: Vec<CheckIssue>,
}

impl CheckReport {
    /// Records an observable read-provenance trace surfaced under `-v`/`--verbose`.
    pub fn push_trace(&mut self, tag: &str, file: &Path, detail: impl Into<String>) {
        self.traces.push(format!(
            "[TRACE] [{tag}] {}: {}",
            file.display(),
            detail.into()
        ));
    }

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
        self.issues
            .iter()
            .filter(|i| i.severity == Severity::Error)
            .count()
    }

    /// Returns the total count of non-blocking advisory warnings recorded in this report.
    pub fn warning_count(&self) -> usize {
        self.issues
            .iter()
            .filter(|i| i.severity == Severity::Warn)
            .count()
    }

    /// Computes the overall [`T4Verdict`] (`Proceed` only when zero errors exist).
    pub fn verdict(&self) -> T4Verdict {
        if self.error_count() == 0 {
            T4Verdict::Proceed
        } else {
            T4Verdict::Rollback
        }
    }

    /// Increments the report counter corresponding to `tier`.
    pub fn record_metadata_tier(&mut self, tier: MetadataTier) {
        match tier {
            MetadataTier::Standard => self.metadata_standard += 1,
            MetadataTier::Minimal => self.metadata_minimal += 1,
            MetadataTier::AlignedOutdated => self.metadata_outdated += 1,
            MetadataTier::Misaligned => self.metadata_misaligned += 1,
        }
    }

    /// Increments the Opening Block conformance counter corresponding to `tier`.
    pub fn record_opening_tier(&mut self, tier: OpeningTier) {
        match tier {
            OpeningTier::Standard => self.opening_standard += 1,
            OpeningTier::Minimal => self.opening_minimal += 1,
            OpeningTier::AlignedOutdated => self.opening_outdated += 1,
            OpeningTier::Misaligned => self.opening_misaligned += 1,
        }
    }

    /// Increments the Body Block conformance counter corresponding to `tier`.
    pub fn record_body_tier(&mut self, tier: BodyTier) {
        match tier {
            BodyTier::Standard => self.body_standard += 1,
            BodyTier::Minimal => self.body_minimal += 1,
            BodyTier::AlignedOutdated => self.body_outdated += 1,
            BodyTier::Misaligned => self.body_misaligned += 1,
        }
    }

    /// Increments the Audit Block conformance counter corresponding to `tier`.
    pub fn record_audit_tier(&mut self, tier: AuditTier) {
        match tier {
            AuditTier::Standard => self.audit_standard += 1,
            AuditTier::Minimal => self.audit_minimal += 1,
            AuditTier::AlignedOutdated => self.audit_outdated += 1,
            AuditTier::Misaligned => self.audit_misaligned += 1,
        }
    }

    /// Increments the Closing Block conformance counter corresponding to `tier`.
    pub fn record_closing_tier(&mut self, tier: ClosingTier) {
        match tier {
            ClosingTier::Standard => self.closing_standard += 1,
            ClosingTier::Minimal => self.closing_minimal += 1,
            ClosingTier::AlignedOutdated => self.closing_outdated += 1,
            ClosingTier::Misaligned => self.closing_misaligned += 1,
        }
    }
}

/// Shared schema identity and lifecycle seal metadata extracted from paired
/// `.toml` (`[schema]`) and `.tablet` (`ROOM 1.1` / `ROOM 5.1`) data files.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DataPairIdentity {
    /// Canonical dot-separated schema identifier (`omnicode.trackN.data...`).
    pub id: String,
    /// Machine-readable schema name (`signed_tribble_register_bank`, etc.).
    pub name: String,
    /// Declared companion twin filename (`<stem>.tablet` or `<stem>.toml`).
    pub pair_ref: String,
    /// Closing lifecycle verdict token (`+1:PROCEED`, `0:AWAIT`, etc.) when present.
    pub t4_state: String,
}

/// Option A active-code rail separator tokens pairing source with right-gutter hotlinks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeRailMarker {
    /// Rust/C double-pinned ABI rail (`"// ==| ||"`, len 9; max 114 code cols at 143).
    SlashPin2,
    /// Rust/C single-pinned rail (`"// =| ||"`, len 8; max 115 code cols at 143).
    SlashPin1,
    /// Rust/C standard framed rail (`"// | ||"`, len 7; max 116 code cols at 143).
    SlashStd,
    /// TOML/CMake/Slate double-pinned rail (`"# ==| ||"`, len 8; max 115 code cols at 143).
    HashPin2,
    /// TOML/CMake/Slate single-pinned rail (`"# =| ||"`, len 7; max 116 code cols at 143).
    HashPin1,
    /// TOML/CMake/Slate standard rail (`"# | ||"`, len 6; max 117 code cols at 143).
    HashStd,
    /// Raw `.frame` pipe rail (`"| ||"`, len 4; max 119 code cols at 143).
    FramePipe,
}

impl CodeRailMarker {
    /// Returns the literal framed rail marker token.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SlashPin2 => "// ==| ||",
            Self::SlashPin1 => "// =| ||",
            Self::SlashStd => "// | ||",
            Self::HashPin2 => "# ==| ||",
            Self::HashPin1 => "# =| ||",
            Self::HashStd => "# | ||",
            Self::FramePipe => "| ||",
        }
    }

    /// Maximum active-code columns permitted before colliding into `pillar_idx` hotlinks.
    pub const fn max_code_cols_for_pillar(self, pillar_idx: usize) -> usize {
        ((pillar_idx + 2).saturating_sub(self.as_str().len())).saturating_sub(1)
    }
}

/// Column zone classification along an Option A `143`-column code card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnZone {
    /// Zone 1 (`1..=80`): golden narrow code lane (`+1` weight).
    Golden,
    /// Zone 2 (`81..=100`): risky-but-valid code lane (`0` weight).
    RiskyValid,
    /// Zone 3 (`101..=max_code`): refactor/optimize advisory zone (`-4` weight).
    RefactorOptimize,
    /// Zone 4 (`> max_code`): cuts into OmniCode hotlink gutter (`-15` weight).
    GutterCut,
    /// Zone 5 (`> vault_cols`): overflows framed Option A width (`-25` weight).
    HullOverflow,
}

/// Aggregated column-zone telemetry and asymmetric `[-100, +100]` hygiene score.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ColumnZoneMetrics {
    /// Active code lines resting inside `1..=80` golden zone.
    pub golden: usize,
    /// Active code lines resting inside `81..=100` risky-but-valid zone.
    pub risky_valid: usize,
    /// Active code lines inside `101..=max_code` needing refactor review.
    pub refactor_optimize: usize,
    /// Active code lines cutting into the OmniCode hotlink gutter.
    pub gutter_cut: usize,
    /// Framed lines overflowing canonical Option A width.
    pub hull_overflow: usize,
}

impl ColumnZoneMetrics {
    /// Total classified code lines contributing to the asymmetric score.
    pub const fn total(&self) -> usize {
        self.golden
            + self.risky_valid
            + self.refactor_optimize
            + self.gutter_cut
            + self.hull_overflow
    }

    /// Records one [`ColumnZone`] observation.
    pub fn record(&mut self, zone: ColumnZone) {
        match zone {
            ColumnZone::Golden => self.golden += 1,
            ColumnZone::RiskyValid => self.risky_valid += 1,
            ColumnZone::RefactorOptimize => self.refactor_optimize += 1,
            ColumnZone::GutterCut => self.gutter_cut += 1,
            ColumnZone::HullOverflow => self.hull_overflow += 1,
        }
    }

    /// Computes asymmetric integer gauge in `[-100, +100]` (`-1.00 .. +1.00` scaled x100).
    pub const fn asymmetric_score_100(&self) -> i8 {
        let total = self.total();
        if total == 0 {
            return 0;
        }
        let raw = (self.golden as i64) * ZONE_WEIGHT_GOLDEN
            + (self.risky_valid as i64) * ZONE_WEIGHT_RISKY
            + (self.refactor_optimize as i64) * ZONE_WEIGHT_REFACTOR
            + (self.gutter_cut as i64) * ZONE_WEIGHT_GUTTER_CUT
            + (self.hull_overflow as i64) * ZONE_WEIGHT_OVERFLOW;
        let scaled = (raw * 100) / (total as i64);
        if scaled > 100 {
            100
        } else if scaled < -100 {
            -100
        } else {
            scaled as i8
        }
    }

    /// Formats deterministic fixed-point asymmetric gauge without floating point.
    pub fn format_gauge(&self) -> String {
        let s = self.asymmetric_score_100();
        let sign = if s < 0 { '-' } else { '+' };
        let abs = i16::from(s).unsigned_abs();
        let whole = abs / 100;
        let frac = abs % 100;
        format!(
            "{s:+}({sign}{whole}.{frac:02}) [G:{} R:{} F:{} C:{} O:{}]",
            self.golden,
            self.risky_valid,
            self.refactor_optimize,
            self.gutter_cut,
            self.hull_overflow,
        )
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

/// Scans raw bytes for carriage return (`0x0D` / `\r`), returning the 1-based line.
pub fn find_carriage_return(bytes: &[u8]) -> Option<usize> {
    let mut line = 1usize;
    for &b in bytes {
        if b == b'\n' {
            line += 1;
        } else if b == b'\r' {
            return Some(line);
        }
    }
    None
}

/// Returns `true` when `len` matches either the Option A `vault_cols` (`143`)
/// target or transitional `LEGACY_VAULT_COLS` (`140`).
pub const fn is_supported_vault_width(len: usize, vault_cols: usize) -> bool {
    len == vault_cols || len == LEGACY_VAULT_COLS
}

/// Returns the 0-based byte offset of the two-byte `||` Sovereign Pillar
/// (`122` for `143`-col Option A, `119` for transitional `140`-col).
pub const fn vault_pillar_idx_for_width(line_len: usize) -> usize {
    if line_len == SOVEREIGN_VAULT_COLS {
        122
    } else if line_len == LEGACY_VAULT_COLS {
        119
    } else {
        line_len.saturating_sub(21)
    }
}

/// Returns the 0-based byte offset of the Inner Room right rail (`120` = col `121`
/// for `143`-col Option A; `117` = col `118` for transitional `140`-col).
pub const fn vault_room_right_idx_for_width(line_len: usize) -> usize {
    vault_pillar_idx_for_width(line_len).saturating_sub(2)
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

/// Identifies leaked explicit scaffold headings using custom scaffold words.
///
/// Inspects strictly the *leading* word of a visible heading so domain terms
/// mid-title (such as `PROJECT` in syntax tables) never false-positive.
pub fn is_scaffold_heading_with(trimmed_heading_text: &str, heads: &[String]) -> bool {
    let words: Vec<&str> = trimmed_heading_text.split_whitespace().collect();
    let Some(&first) = words.first() else {
        return false;
    };
    if first.eq_ignore_ascii_case("block")
        && let Some(&second) = words.get(1)
    {
        return second
            .trim_end_matches(':')
            .chars()
            .all(|c| c.is_ascii_digit());
    }
    heads.iter().any(|h| h == first)
}

/// Identifies leaked explicit scaffold headings (`== Block N`, `=== PLAY`, etc.).
pub fn is_scaffold_heading(trimmed_heading_text: &str) -> bool {
    let defaults = RuleSet::builtin_rev5();
    is_scaffold_heading_with(trimmed_heading_text, &defaults.scaffold_heads)
}

/// Returns `Some(len)` if a comment `====` structural banner exceeds `banner_cols`.
pub fn banner_line_over_limit_with(line: &str, banner_cols: usize) -> Option<usize> {
    let stripped = line.trim_start_matches("//").trim_start_matches('#').trim();
    if stripped.len() >= 16 && stripped.bytes().all(|b| b == b'=') && line.len() > banner_cols {
        return Some(line.len());
    }
    None
}

/// Returns `Some(len)` if a comment `====` structural banner exceeds [`BANNER_COLS`].
pub fn banner_line_over_limit(line: &str) -> Option<usize> {
    banner_line_over_limit_with(line, BANNER_COLS)
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Universal Cross-Format Hygiene Pass: ASCII, 5-Block & [80, 100] Rulers )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Universal Cross-Format Hygiene Pass
// -----------------------------------------------------------------------------

/// Returns `true` when `line` opens a structural banner beginning with `marker`.
///
/// Strips leading comment/vault markers (`///`, `//!`, `//`, `/*`, `<!--`, `*`, `#`, `|`)
/// plus tagged open-border wrappers (`===[ ... ]===`) so quoted strings and exposed
/// AsciiDoc headings (`=== BLOCK 1:`) never pose as out-of-order block transitions.
pub fn is_block_banner_line(line: &str, marker: &str) -> bool {
    let mut s = line.trim();
    loop {
        let slash_stripped = if s.starts_with("//") {
            s.trim_start_matches('/').trim_start_matches('!')
        } else {
            s
        };
        let next = slash_stripped
            .trim_start_matches("<!--")
            .trim_start_matches("/*")
            .trim_start_matches('*')
            .trim_start_matches('#')
            .trim_start_matches('|')
            .trim_start();
        if next.len() == s.len() {
            break;
        }
        s = next;
    }
    if let Some(after_eq) = s.strip_prefix("===[")
        && after_eq.contains("]===")
    {
        s = after_eq.trim_start();
    }
    s.starts_with(marker)
}

/// Strips optional language comment leaders (`///`, `//!`, `//`, `#`, `/*`) cleanly
/// to expose raw Sovereign Vellum Vault border geometry (`+===...`, `||...`, `| ...`).
pub fn strip_vault_comment_prefix(line: &str) -> &str {
    let mut s = line.trim_start();
    for pfx in ["///", "//!", "//", "#", "/*"] {
        if let Some(rest) = s.strip_prefix(pfx) {
            s = rest.trim_start();
            break;
        }
    }
    s
}

/// Returns `true` when `line` is a bordered Sovereign Vellum Vault line fitting within
/// `vault_cols` (`140` by default) via valid outer hull/frame delimiters (`+`, `|`).
pub fn is_sovereign_vault_line(line: &str, vault_cols: usize) -> bool {
    if line.len() > vault_cols {
        return false;
    }
    let body = strip_vault_comment_prefix(line);
    (body.starts_with("+===") && body.ends_with('+'))
        || (body.starts_with("+==[") && body.ends_with('+'))
        || (body.starts_with("+---") && body.ends_with('+'))
        || (body.starts_with("||") && body.ends_with("||"))
        || (body.starts_with('|') && body.ends_with('|'))
}

/// Splits framed line into active code payload, [`CodeRailMarker`], and right-gutter label.
pub fn detect_framed_code_rail(line: &str) -> Option<(&str, CodeRailMarker, &str)> {
    const MARKERS: [CodeRailMarker; 6] = [
        CodeRailMarker::SlashPin2,
        CodeRailMarker::SlashPin1,
        CodeRailMarker::SlashStd,
        CodeRailMarker::HashPin2,
        CodeRailMarker::HashPin1,
        CodeRailMarker::HashStd,
    ];
    for marker in MARKERS {
        let tok = marker.as_str();
        if let Some(pos) = line.rfind(tok) {
            let tail = &line[pos + tok.len()..];
            if let Some(gutter) = tail.strip_suffix("||")
                && !gutter.contains("||")
            {
                return Some((&line[..pos], marker, gutter));
            }
        }
    }
    if line.starts_with('|') && !line.starts_with("||") {
        let tok = CodeRailMarker::FramePipe.as_str();
        if let Some(pos) = line.rfind(tok) {
            let tail = &line[pos + tok.len()..];
            if let Some(gutter) = tail.strip_suffix("||")
                && !gutter.contains("||")
            {
                return Some((&line[..pos], CodeRailMarker::FramePipe, gutter));
            }
        }
    }
    None
}

/// Classifies an active code line length into one of the five Option A column zones.
pub fn classify_framed_code_zone(
    active_code_len: usize,
    total_line_len: usize,
    marker: CodeRailMarker,
    vault_cols: usize,
) -> ColumnZone {
    if total_line_len > vault_cols {
        return ColumnZone::HullOverflow;
    }
    let width = if is_supported_vault_width(total_line_len, vault_cols) {
        total_line_len
    } else {
        vault_cols
    };
    let max_code = marker.max_code_cols_for_pillar(vault_pillar_idx_for_width(width));
    if active_code_len > max_code {
        ColumnZone::GutterCut
    } else if active_code_len > CODE_RISKY_MAX_COLS {
        ColumnZone::RefactorOptimize
    } else if active_code_len > CODE_GOLDEN_COLS {
        ColumnZone::RiskyValid
    } else {
        ColumnZone::Golden
    }
}

/// Inspects an Option A framed active code line returning zone, marker, active length & max.
pub fn inspect_framed_code_line(
    line: &str,
    vault_cols: usize,
) -> Option<(ColumnZone, CodeRailMarker, usize, usize)> {
    if !is_supported_vault_width(line.len(), vault_cols) || line.len() < 121 {
        return None;
    }
    let p = vault_pillar_idx_for_width(line.len());
    if line.as_bytes().get(p..p + 2) != Some(b"||") || !line.ends_with("||") {
        return None;
    }
    let (left, marker, _) = detect_framed_code_rail(line)?;
    let active_len = left.trim_end().len();
    let max_code = marker.max_code_cols_for_pillar(p);
    let zone = classify_framed_code_zone(active_len, line.len(), marker, vault_cols);
    Some((zone, marker, active_len, max_code))
}

/// Returns `true` when `line` is an active Block 2..5 code/config line enclosed
/// inside a full Option A (`143`-col) or transitional (`140`-col) Sovereign
/// Terminal-Image Card (`<= max_cols` payload closed on the right by `# | ||`,
/// `# ==| ||`, `// | ||`, `// ==| ||`, or `.frame` `| ||` plus Control Gutter).
pub fn is_sovereign_framed_code_line(line: &str, max_cols: usize, vault_cols: usize) -> bool {
    let Some((_, _, active_len, max_code)) = inspect_framed_code_line(line, vault_cols) else {
        return false;
    };
    active_len <= max_cols.min(max_code)
}

/// Returns `true` if `text` opens or closes a wide (`> max_cols`) Sovereign Vault hull.
fn has_sovereign_vault_hull(text: &str, max_cols: usize, vault_cols: usize) -> bool {
    text.lines().any(|l| {
        let b = strip_vault_comment_prefix(l);
        l.len() <= vault_cols
            && l.len() > max_cols
            && b.starts_with("+===")
            && b.ends_with('+')
            && b.len() > max_cols
    })
}

/// Strips unquoted trailing `# ...` comments cleanly across TOML, CMake, and Slate.
///
/// Tracks both double-quoted basic strings (`"..."` with `\` escapes) and
/// single-quoted TOML literal strings (`'...'`, where backslashes stay literal)
/// so `#` inside quoted literals never truncates active data while Option A
/// `# | ||` right-hand rails strip cleanly.
pub fn strip_unquoted_hash(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_double = false;
    let mut in_single = false;
    let mut escaped = false;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if in_double {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_double = false;
            }
        } else if in_single {
            if b == b'\'' {
                in_single = false;
            }
        } else if b == b'"' {
            in_double = true;
        } else if b == b'\'' && bytes[i + 1..].contains(&b'\'') {
            in_single = true;
        } else if b == b'#' {
            return &line[..i];
        }
        i += 1;
    }
    line
}

/// Returns `true` when `val` matches a canonical `v0.2.0` living-schema tier.
pub fn is_valid_schema_tier(val: &str) -> bool {
    matches!(val, "minimum" | "standard" | "extended" | "template_schema")
}

/// Splits a contract `class=` token into `(root_class, optional_subclass)`.
///
/// Supports either a bare root class (`"toml_opening"`, `"cargo_body"`) or a
/// single dotted subclass (`"toml_opening.data"`, `"cargo_body.config"`,
/// `"slate_closing.cargo_manifest"`). Rejects empty segments, multiple dots, or
/// characters outside `[a-z0-9_]`.
///
/// # Errors
/// Returns a concise diagnostic when the class identifier syntax is malformed.
pub fn split_class_and_subclass(raw: &str) -> Result<(&str, Option<&str>), String> {
    let t = raw.trim();
    let is_ident = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    };
    if let Some((root, rest)) = t.split_once('.') {
        if rest.contains('.') || !is_ident(root) || !is_ident(rest) {
            return Err(format!(
                "malformed dotted class '{raw}' (expected <root> or <root>.<subclass>)"
            ));
        }
        Ok((root, Some(rest)))
    } else if is_ident(t) {
        Ok((t, None))
    } else {
        Err(format!("malformed class '{raw}' (expected lowercase [a-z0-9_])"))
    }
}

/// Locates optional `1..`-based `[start, end]` span of a wide `140`-col Sovereign
/// Terminal-Image card framing `block_line` (`BLOCK 2:` or `BLOCK 3:`) strictly
/// before `next_block_line`.
pub fn is_sovereign_wide_cap(line: &str, max_cols: usize, vault_cols: usize) -> bool {
    let b = strip_vault_comment_prefix(line);
    line.len() <= vault_cols
        && line.len() > max_cols
        && b.starts_with("+===")
        && b.ends_with('+')
        && b.len() > max_cols
}

fn scan_sovereign_card_close(
    lines: &[&str],
    open_idx: usize,
    max_scan: usize,
    max_cols: usize,
    vault_cols: usize,
) -> Option<(usize, usize)> {
    let mut close_idx = open_idx;
    let mut in_multiline_doc = false;
    for (idx, line) in lines.iter().enumerate().take(max_scan).skip(open_idx + 1) {
        if !in_multiline_doc && crate::auditors::metadata::is_multiline_doc_window_open(line) {
            if line.len() > max_cols {
                break;
            }
            in_multiline_doc = true;
            continue;
        }
        let b = strip_vault_comment_prefix(line);
        if !in_multiline_doc && is_sovereign_wide_cap(line, max_cols, vault_cols) {
            close_idx = idx;
            continue;
        }
        let framed_row =
            (line.contains("# | ||") || line.contains("// | ||") || line.contains("| ||"))
                && line.ends_with("||");
        if in_multiline_doc {
            if line.contains("*/") {
                in_multiline_doc = false;
                if framed_row {
                    continue;
                }
                break;
            }
            if line.trim_start().starts_with('*') && line.len() <= max_cols {
                continue;
            }
            break;
        }
        let keeps_span = (b.starts_with("+==[") && line.len() <= vault_cols && b.ends_with('+'))
            || b.starts_with("||")
            || b.starts_with('|')
            || b.starts_with('+')
            || b.starts_with(':')
            || framed_row;
        if !keeps_span {
            break;
        }
    }
    (close_idx > open_idx).then_some((open_idx + 1, close_idx + 1))
}

fn find_sovereign_block_span(
    text: &str,
    block_line: usize,
    next_block_line: usize,
    max_cols: usize,
    vault_cols: usize,
) -> Option<(usize, usize)> {
    if block_line == usize::MAX || block_line >= next_block_line {
        return None;
    }
    let lines: Vec<&str> = text.lines().collect();
    let search_lo = block_line.saturating_sub(2);
    let search_hi = (block_line + 1)
        .min(lines.len())
        .min(next_block_line.saturating_sub(1));
    let mut open_idx = None;
    for (idx, line) in lines.iter().enumerate().take(search_hi).skip(search_lo) {
        if is_sovereign_wide_cap(line, max_cols, vault_cols) {
            let prev_is_hull =
                idx > 0 && strip_vault_comment_prefix(lines[idx - 1]).starts_with("||");
            let shared_frame_joint = idx + 1 == block_line.saturating_sub(1)
                && idx + 1 < lines.len()
                && strip_vault_comment_prefix(lines[idx + 1]).starts_with("||");
            if !prev_is_hull || shared_frame_joint {
                open_idx = Some(idx);
                break;
            }
        }
    }
    let open_idx = open_idx?;
    let max_scan = lines.len().min(next_block_line.saturating_sub(1));
    scan_sovereign_card_close(&lines, open_idx, max_scan, max_cols, vault_cols)
}

/// Locates optional `1..`-based `[start, end]` span of a wide Opening Card
/// framing `BLOCK 2:` up to its final closing hull strictly before `block3_line`.
pub fn find_opening_vestibule_span(
    text: &str,
    block2_line: usize,
    block3_line: usize,
    max_cols: usize,
    vault_cols: usize,
) -> Option<(usize, usize)> {
    find_sovereign_block_span(text, block2_line, block3_line, max_cols, vault_cols)
}

/// Locates optional `1..`-based `[start, end]` span of a wide Body Terminal-Image
/// Card framing `BLOCK 3:` up to its final closing hull strictly before `block4_line`.
pub fn find_body_frame_span(
    text: &str,
    block3_line: usize,
    block4_line: usize,
    max_cols: usize,
    vault_cols: usize,
) -> Option<(usize, usize)> {
    find_sovereign_block_span(text, block3_line, block4_line, max_cols, vault_cols)
}

/// Locates all `1..`-based `[start, end]` Option A framed card spans inside Block 3
/// (`block3_line..block4_line`), supporting hybrid multi-card streams like ledgers.
pub fn find_body_card_spans(
    text: &str,
    block3_line: usize,
    block4_line: usize,
    max_cols: usize,
    vault_cols: usize,
) -> Vec<(usize, usize)> {
    let Some(first) = find_body_frame_span(text, block3_line, block4_line, max_cols, vault_cols)
    else {
        return Vec::new();
    };
    let mut spans = vec![first];
    if block3_line == usize::MAX || block3_line >= block4_line {
        return spans;
    }
    let lines: Vec<&str> = text.lines().collect();
    let max_scan = lines.len().min(block4_line.saturating_sub(1));
    let mut cursor = first.1;
    while cursor < max_scan {
        let Some(open_idx) = (cursor..max_scan).find(|&idx| {
            is_sovereign_wide_cap(lines[idx], max_cols, vault_cols)
                && (idx == 0 || !strip_vault_comment_prefix(lines[idx - 1]).starts_with("||"))
        }) else {
            break;
        };
        if let Some(span) =
            scan_sovereign_card_close(&lines, open_idx, max_scan, max_cols, vault_cols)
        {
            cursor = span.1;
            spans.push(span);
        } else {
            cursor = open_idx + 1;
        }
    }
    spans
}

/// Locates optional `1..`-based `[start, end]` span of a wide Audit QA Frame
/// framing `BLOCK 4:` up to its final closing hull strictly before `block5_line`.
pub fn find_audit_frame_span(
    text: &str,
    block4_line: usize,
    block5_line: usize,
    max_cols: usize,
    vault_cols: usize,
) -> Option<(usize, usize)> {
    find_sovereign_block_span(text, block4_line, block5_line, max_cols, vault_cols)
}

/// Extracts `(tag_name, is_open)` from a tagged open-border `.adoc` or `.md` seam line.
pub fn extract_open_border_tag(line: &str) -> Option<(&str, bool)> {
    let core = line.strip_suffix(" -->").unwrap_or(line);
    let rest = core.strip_suffix("[]")?;
    for (marker, is_open) in [(" tag::", true), (" end::", false)] {
        if let Some(pos) = rest.rfind(marker) {
            let name = &rest[pos + marker.len()..];
            if !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            {
                return Some((name, is_open));
            }
        }
    }
    None
}

/// Returns `true` when `line` opens a tagged open-border `.adoc` Block ceiling at `ceiling_cols`.
pub fn is_tagged_open_border_adoc_open(line: &str, ceiling_cols: usize) -> bool {
    line.len() == ceiling_cols
        && line.starts_with("// ===")
        && matches!(extract_open_border_tag(line), Some((_, true)))
}

/// Returns `true` when `line` closes a tagged open-border `.adoc` Block floor at `ceiling_cols`.
pub fn is_tagged_open_border_adoc_close(line: &str, ceiling_cols: usize) -> bool {
    line.len() == ceiling_cols
        && line.starts_with("// ===")
        && matches!(extract_open_border_tag(line), Some((_, false)))
}

/// Returns `true` when `line` is any exact-width tagged open-border `.adoc` Block/Room seam.
pub fn is_tagged_open_border_adoc_seam(line: &str, ceiling_cols: usize) -> bool {
    line.len() == ceiling_cols
        && (line.starts_with("// ===") || line.starts_with("// ---"))
        && extract_open_border_tag(line).is_some()
}

/// Returns `true` when `line` opens a tagged open-border `.md` Block ceiling at `ceiling_cols`.
pub fn is_tagged_open_border_md_open(line: &str, ceiling_cols: usize) -> bool {
    line.len() == ceiling_cols
        && line.starts_with("<!-- ===")
        && line.ends_with("[] -->")
        && matches!(extract_open_border_tag(line), Some((_, true)))
}

/// Returns `true` when `line` closes a tagged open-border `.md` Block floor at `ceiling_cols`.
pub fn is_tagged_open_border_md_close(line: &str, ceiling_cols: usize) -> bool {
    line.len() == ceiling_cols
        && line.starts_with("<!-- ===")
        && line.ends_with("[] -->")
        && matches!(extract_open_border_tag(line), Some((_, false)))
}

/// Returns `true` when `line` is any exact-width tagged open-border `.md` Block/Room seam.
pub fn is_tagged_open_border_md_seam(line: &str, ceiling_cols: usize) -> bool {
    line.len() == ceiling_cols
        && (line.starts_with("<!-- ===") || line.starts_with("<!-- ---"))
        && line.ends_with("[] -->")
        && extract_open_border_tag(line).is_some()
}

/// Returns `true` when an `.adoc` payload declares modern tagged open-border Block ceilings.
pub fn is_tagged_open_border_adoc_doc(text: &str) -> bool {
    text.lines().any(|l| {
        let t = l.trim_start();
        t.starts_with("// ===[ BLOCK ") && t.contains("]===") && t.contains(" tag::")
    })
}

/// Computes the effective `.adoc` line limit (`100` for modern tagged docs, `1024` for legacy).
pub fn effective_adoc_max_line_cols(text: &str, rules: &RuleSet) -> usize {
    if rules.adoc_allow_closed_legacy && !is_tagged_open_border_adoc_doc(text) {
        rules.adoc_max_line_cols.max(LEGACY_ADOC_MAX_LINE_COLS)
    } else {
        rules.adoc_max_line_cols
    }
}

/// Returns `true` when `line` is a pure `=` or tagged open-border `.adoc` ceiling/floor beam.
pub fn is_open_border_beam(line: &str, ceiling_cols: usize) -> bool {
    if is_tagged_open_border_adoc_open(line, ceiling_cols)
        || is_tagged_open_border_adoc_close(line, ceiling_cols)
    {
        return true;
    }
    !line.is_empty()
        && line.bytes().all(|b| b == b'=')
        && (line.len() == ceiling_cols
            || line.len() == SOVEREIGN_VAULT_COLS
            || line.len() == LEGACY_VAULT_COLS)
}

/// Locates `[start, end]` 1-based line span of an open-border `.adoc` block framed by
/// tagged `// ===... tag::[]` / `end::[]` seams or legacy `=` beams without vertical walls.
pub fn find_open_border_adoc_span(
    lines: &[&str],
    block_line: usize,
    next_block_line: usize,
    ceiling_cols: usize,
) -> Option<(usize, usize)> {
    if block_line == usize::MAX || block_line >= next_block_line {
        return None;
    }
    if block_line >= 1
        && block_line <= lines.len()
        && is_tagged_open_border_adoc_open(lines[block_line - 1], ceiling_cols)
    {
        let (open_tag, _) = extract_open_border_tag(lines[block_line - 1])?;
        let max_scan = lines.len().min(next_block_line.saturating_sub(1));
        for (idx, line) in lines.iter().enumerate().take(max_scan).skip(block_line) {
            if is_tagged_open_border_adoc_close(line, ceiling_cols)
                && matches!(extract_open_border_tag(line), Some((tag, false)) if tag == open_tag)
            {
                return Some((block_line, idx + 1));
            }
        }
        return None;
    }
    let search_lo = block_line.saturating_sub(2);
    let search_hi = (block_line + 1)
        .min(lines.len())
        .min(next_block_line.saturating_sub(1));
    let mut open_idx = None;
    for (idx, line) in lines.iter().enumerate().take(search_hi).skip(search_lo) {
        if is_open_border_beam(line, ceiling_cols) {
            let prev_is_beam = idx > 0 && is_open_border_beam(lines[idx - 1], ceiling_cols);
            if !prev_is_beam {
                open_idx = Some(idx);
                break;
            }
        }
    }
    let open_idx = open_idx?;
    let max_scan = lines.len().min(next_block_line.saturating_sub(1));
    let mut close_idx = open_idx;
    for (idx, line) in lines.iter().enumerate().take(max_scan).skip(open_idx + 1) {
        if line.trim() == "////" {
            break;
        }
        if is_open_border_beam(line, ceiling_cols) {
            close_idx = idx;
        }
    }
    (close_idx > open_idx).then_some((open_idx + 1, close_idx + 1))
}

/// Locates `[start, end]` 1-based line span of a tagged open-border `.md` HTML-comment block.
pub fn find_open_border_md_span(
    lines: &[&str],
    block_line: usize,
    next_block_line: usize,
    ceiling_cols: usize,
) -> Option<(usize, usize)> {
    if block_line == usize::MAX || block_line == 0 || block_line >= next_block_line {
        return None;
    }
    if block_line > lines.len()
        || !is_tagged_open_border_md_open(lines[block_line - 1], ceiling_cols)
    {
        return None;
    }
    let (open_tag, _) = extract_open_border_tag(lines[block_line - 1])?;
    let max_scan = lines.len().min(next_block_line.saturating_sub(1));
    for (idx, line) in lines.iter().enumerate().take(max_scan).skip(block_line) {
        if is_tagged_open_border_md_close(line, ceiling_cols)
            && matches!(extract_open_border_tag(line), Some((tag, false)) if tag == open_tag)
        {
            return Some((block_line, idx + 1));
        }
    }
    None
}

fn md_fence_marker(trimmed: &str) -> Option<(u8, usize)> {
    let first = trimmed.as_bytes().first().copied()?;
    if first != b'`' && first != b'~' {
        return None;
    }
    let count = trimmed.bytes().take_while(|&b| b == first).count();
    (count >= 3).then_some((first, count))
}

/// Verifies `1:1` `tag::<name>[]` / `end::<name>[]` seam pairing and exact `ceiling_cols`
/// geometry across `.adoc` (`is_md = false`) or `.md` (`is_md = true`) lines outside code fences.
pub fn audit_tagged_open_border_pairs(
    lines: &[&str],
    is_md: bool,
    ceiling_cols: usize,
) -> Vec<(usize, String)> {
    let mut errs = Vec::new();
    let mut stack: Vec<(&str, usize)> = Vec::new();
    let mut fence: Option<(u8, usize)> = None;
    let mut in_adoc_delim = false;

    for (idx, raw) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if is_md {
            if let Some((f_ch, f_len)) = md_fence_marker(trimmed) {
                match fence {
                    None => fence = Some((f_ch, f_len)),
                    Some((o_ch, o_len))
                        if o_ch == f_ch && f_len >= o_len && trimmed.bytes().all(|b| b == o_ch) =>
                    {
                        fence = None;
                    }
                    _ => {}
                }
                continue;
            }
            if fence.is_some() {
                continue;
            }
        } else {
            if trimmed == "----" || trimmed == "...." {
                in_adoc_delim = !in_adoc_delim;
                continue;
            }
            if in_adoc_delim {
                continue;
            }
        }

        let is_seam_candidate = if is_md {
            (raw.starts_with("<!-- ===") || raw.starts_with("<!-- ---"))
                && (raw.contains(" tag::") || raw.contains(" end::"))
        } else {
            (raw.starts_with("// ===") || raw.starts_with("// ---"))
                && (raw.contains(" tag::") || raw.contains(" end::"))
        };
        if !is_seam_candidate {
            continue;
        }
        if raw.len() != ceiling_cols {
            errs.push((
                line_no,
                format!(
                    "Tagged open-border seam {} cols does not match {ceiling_cols}-col ruler",
                    raw.len()
                ),
            ));
        }
        let Some((name, is_open)) = extract_open_border_tag(raw) else {
            errs.push((line_no, "Malformed tagged open-border tag::/end:: token".into()));
            continue;
        };
        if is_open {
            if let Some((_, prev_ln)) = stack.iter().find(|(n, _)| *n == name) {
                errs.push((
                    line_no,
                    format!("Duplicate open tag '{name}' already active from line {prev_ln}"),
                ));
            } else {
                stack.push((name, line_no));
            }
        } else {
            match stack.last().copied() {
                Some((top_name, _)) if top_name == name => {
                    stack.pop();
                }
                Some((top_name, top_ln)) => {
                    errs.push((
                        line_no,
                        format!(
                            "Out-of-order end::{name}[]: expected end::{top_name}[] (line {top_ln})"
                        ),
                    ));
                    if let Some(pos) = stack.iter().rposition(|(n, _)| *n == name) {
                        stack.remove(pos);
                    }
                }
                None => errs.push((
                    line_no,
                    format!("Unmatched end::{name}[] with no matching tag::{name}[]"),
                )),
            }
        }
    }

    for (name, open_ln) in stack {
        errs.push((open_ln, format!("Unclosed tag::{name}[] without matching end::{name}[]")));
    }
    errs
}

/// Validates optional `// [PAGE NN: ...]` (`.adoc`) or `<!-- [PAGE NN: ...] -->` (`.md`)
/// markers outside fenced blocks. Returns zero errors when no page markers appear.
pub fn audit_optional_page_markers(lines: &[&str], is_md: bool) -> Vec<(usize, String)> {
    let mut errs = Vec::new();
    let mut prev_page: Option<u32> = None;
    let mut fence: Option<(u8, usize)> = None;
    let mut in_adoc_delim = false;

    for (idx, raw) in lines.iter().enumerate() {
        let line_no = idx + 1;
        let trimmed = raw.trim();
        if is_md {
            if let Some((f_ch, f_len)) = md_fence_marker(trimmed) {
                match fence {
                    None => fence = Some((f_ch, f_len)),
                    Some((o_ch, o_len))
                        if o_ch == f_ch && f_len >= o_len && trimmed.bytes().all(|b| b == o_ch) =>
                    {
                        fence = None;
                    }
                    _ => {}
                }
                continue;
            }
            if fence.is_some() {
                continue;
            }
        } else {
            if trimmed == "----" || trimmed == "...." {
                in_adoc_delim = !in_adoc_delim;
                continue;
            }
            if in_adoc_delim {
                continue;
            }
        }

        let rest = if is_md {
            trimmed.strip_prefix("<!-- [PAGE ")
        } else {
            trimmed.strip_prefix("// [PAGE ")
        };
        let Some(after_prefix) = rest else {
            continue;
        };
        let digits: String = after_prefix
            .bytes()
            .take_while(u8::is_ascii_digit)
            .map(char::from)
            .collect();
        let Ok(page_no) = digits.parse::<u32>() else {
            errs.push((line_no, "Page landmark marker missing numeric NN after '[PAGE '".into()));
            continue;
        };
        if page_no == 0 {
            errs.push((line_no, "Page landmark index must be >= 01".into()));
            continue;
        }
        if let Some(prev) = prev_page
            && page_no <= prev
        {
            errs.push((
                line_no,
                format!("Page landmark [PAGE {page_no:02}] is not monotonic after {prev:02}"),
            ));
            continue;
        }
        prev_page = Some(page_no);
    }
    errs
}

/// Locates optional `1..`-based `[start, end]` span of a wide Closing Output Frame
/// framing `BLOCK 5:` through its final closing hull at EOF.
pub fn find_closing_frame_span(
    text: &str,
    block5_line: usize,
    total_lines: usize,
    max_cols: usize,
    vault_cols: usize,
) -> Option<(usize, usize)> {
    find_sovereign_block_span(
        text,
        block5_line,
        total_lines.saturating_add(1),
        max_cols,
        vault_cols,
    )
}

/// Computes a 5-bit presence mask (`bit 0` = `BLOCK 1:` .. `bit 4` = `BLOCK 5:`)
/// across all structural block banners in `text`.
pub fn present_block_mask(text: &str) -> u8 {
    let mut mask = 0u8;
    for (idx, marker) in REQUIRED_BLOCKS.iter().enumerate() {
        if text.lines().any(|line| is_block_banner_line(line, marker)) {
            mask |= 1u8 << idx;
        }
    }
    mask
}

/// Returns `true` when `path` resides inside a `validator/templates/` tree.
fn is_templates_dir_path(path: &Path) -> bool {
    let mut saw_validator = false;
    for comp in path.components() {
        let name = comp.as_os_str().to_str().unwrap_or("");
        if name.eq_ignore_ascii_case("validator") {
            saw_validator = true;
        } else if name.eq_ignore_ascii_case("templates") && saw_validator {
            return true;
        }
    }
    false
}

/// Returns `true` when `path` or `text` identifies a living `v0.2.0` template schema.
pub fn is_template_schema_buffer(path: &Path, text: &str) -> bool {
    text.contains("schema_tier=template_schema") || is_templates_dir_path(path)
}

/// Resolves the effective [`AuditScope`] from `path`, `text`, and requested `mode`.
///
/// Under [`ScopeMode::Auto`], only living template schemas carrying `1..=4` blocks enter
/// [`AuditScope::BlockUnit`]; every normal production file with missing blocks stays
/// strictly in [`AuditScope::WholeFile`] so whole-file errors are never weakened.
pub fn detect_audit_scope(path: &Path, text: &str, mode: ScopeMode) -> AuditScope {
    let present_mask = present_block_mask(text);
    let is_template_schema = is_template_schema_buffer(path, text);
    match mode {
        ScopeMode::Whole => AuditScope::WholeFile,
        ScopeMode::Block => AuditScope::BlockUnit {
            present_mask,
            is_template_schema,
        },
        ScopeMode::Auto => {
            if is_template_schema && present_mask != 0 && present_mask != 0x1F {
                AuditScope::BlockUnit {
                    present_mask,
                    is_template_schema: true,
                }
            } else {
                AuditScope::WholeFile
            }
        }
    }
}

/// Strips Option A comment prefixes, outer `||` walls, inner `|`/`:` rails, and trailing
/// `||` gutter payloads so Subsection (`---[`) and Group (`- - [`) headers parse uniformly.
fn strip_hierarchy_header_inner(line: &str) -> Option<&str> {
    if line.trim_end().ends_with('\\') {
        return None;
    }
    let mut s = strip_vault_comment_prefix(line).trim_start();
    if let Some(rest) = s.strip_prefix("||") {
        s = rest.trim_start();
    } else if let Some(rest) = s.strip_prefix('|') {
        s = rest.trim_start();
    }
    if let Some(pillar) = s.find("||") {
        s = s[..pillar].trim_end();
    }
    if let Some(rest) = s.strip_prefix('|') {
        s = rest.trim_start();
    } else if let Some(rest) = s.strip_prefix(':') {
        s = rest.trim_start();
    }
    if s.starts_with("DOC:")
        || s.starts_with("For Everyday")
        || s.starts_with("For Intermediate")
        || s.starts_with("For Senior")
        || s.starts_with("For Systems")
        || s.starts_with('@')
    {
        return None;
    }
    Some(s)
}

/// Parses an explicit 3-level Subsection divider (`---[ <B>.<S>.<U>: <Title> ]---`).
pub fn detect_subsection_coord(line: &str) -> Option<SubsectionCoord> {
    let inner = strip_hierarchy_header_inner(line)?;
    let after_open = inner.strip_prefix("---[")?;
    let close_idx = after_open.find(']')?;
    let payload = after_open[..close_idx].trim();
    let bytes = payload.as_bytes();
    if bytes.len() < 5 {
        return None;
    }
    let block = bytes[0] as char;
    if !matches!(block, 'M' | 'O' | 'B' | 'A' | 'C') || bytes[1] != b'.' {
        return None;
    }
    let mut i = 2usize;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 2 || i >= bytes.len() || bytes[i] != b'.' {
        return None;
    }
    let section = payload[2..i].parse::<usize>().ok()?;
    let sub_start = i + 1;
    let mut j = sub_start;
    while j < bytes.len() && bytes[j].is_ascii_digit() {
        j += 1;
    }
    if j == sub_start {
        return None;
    }
    if j < bytes.len() && !matches!(bytes[j], b':' | b' ') {
        return None;
    }
    let subsection = payload[sub_start..j].parse::<usize>().ok()?;
    if subsection == 0 {
        return None;
    }
    Some(SubsectionCoord {
        block,
        section,
        subsection,
    })
}

/// Parses an explicit 4-level Semantic Group divider (`- - [ Group <B>.<S>.<U>.<g>: ... ] - -`).
pub fn detect_group_coord(line: &str) -> Option<GroupCoord> {
    let inner = strip_hierarchy_header_inner(line)?;
    let after_open = inner
        .strip_prefix("- - [")
        .or_else(|| inner.strip_prefix("-- ["))?;
    let close_idx = after_open.find(']')?;
    let payload = after_open[..close_idx].trim();
    let payload = payload
        .strip_prefix("Group ")
        .or_else(|| payload.strip_prefix("GROUP "))
        .or_else(|| payload.strip_prefix("group "))?
        .trim_start();
    let bytes = payload.as_bytes();
    if bytes.len() < 7 {
        return None;
    }
    let block = bytes[0] as char;
    if !matches!(block, 'M' | 'O' | 'B' | 'A' | 'C') || bytes[1] != b'.' {
        return None;
    }
    let mut i = 2usize;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 2 || i >= bytes.len() || bytes[i] != b'.' {
        return None;
    }
    let section = payload[2..i].parse::<usize>().ok()?;
    let sub_start = i + 1;
    let mut j = sub_start;
    while j < bytes.len() && bytes[j].is_ascii_digit() {
        j += 1;
    }
    if j == sub_start || j + 1 >= bytes.len() || bytes[j] != b'.' {
        return None;
    }
    let subsection = payload[sub_start..j].parse::<usize>().ok()?;
    if subsection == 0 {
        return None;
    }
    let group_byte = bytes[j + 1];
    if !group_byte.is_ascii_lowercase() {
        return None;
    }
    if j + 2 < bytes.len() && !matches!(bytes[j + 2], b':' | b' ') {
        return None;
    }
    Some(GroupCoord {
        block,
        section,
        subsection,
        group: group_byte as char,
    })
}

/// Scans one block slice for 3-level `Subsection` (`X.Y.Z`) and 4-level `Group` (`X.Y.Z.<g>`)
/// coordinates, enforcing block ownership, monotonic numbering, and parent-subsection containment.
pub fn audit_subsection_group_hierarchy(
    expected_block: char,
    lines: &[&str],
    start_line: usize,
) -> (Vec<SubsectionCoord>, Vec<GroupCoord>, Vec<(usize, String)>) {
    let mut subsections = Vec::new();
    let mut groups = Vec::new();
    let mut errors = Vec::new();
    let mut last_sub_by_sec: BTreeMap<usize, usize> = BTreeMap::new();
    let mut seen_subs: BTreeSet<(usize, usize)> = BTreeSet::new();
    let mut last_grp_by_sub: BTreeMap<(usize, usize), char> = BTreeMap::new();
    let mut active_sub: Option<(usize, usize)> = None;

    for (rel_idx, raw) in lines.iter().enumerate() {
        let line_no = start_line + rel_idx;
        if let Some(sub) = detect_subsection_coord(raw) {
            if sub.block != expected_block {
                errors.push((
                    line_no,
                    format!(
                        "Subsection {}.{}.{} belongs to block '{}' but sits in block '{}'",
                        sub.block, sub.section, sub.subsection, sub.block, expected_block
                    ),
                ));
            } else {
                if let Some(&prev) = last_sub_by_sec.get(&sub.section)
                    && sub.subsection <= prev
                {
                    errors.push((
                        line_no,
                        format!(
                            "Non-monotonic Subsection {}.{}.{} after {}.{}.{}",
                            sub.block, sub.section, sub.subsection, sub.block, sub.section, prev
                        ),
                    ));
                }
                last_sub_by_sec.insert(sub.section, sub.subsection);
                seen_subs.insert((sub.section, sub.subsection));
                active_sub = Some((sub.section, sub.subsection));
                subsections.push(sub);
            }
        } else if let Some(grp) = detect_group_coord(raw) {
            if grp.block != expected_block {
                errors.push((
                    line_no,
                    format!(
                        "Group {}.{}.{}.{} belongs to block '{}' but sits in block '{}'",
                        grp.block,
                        grp.section,
                        grp.subsection,
                        grp.group,
                        grp.block,
                        expected_block
                    ),
                ));
            } else {
                let parent = (grp.section, grp.subsection);
                if !seen_subs.contains(&parent) {
                    errors.push((
                        line_no,
                        format!(
                            "Orphan Group {}.{}.{}.{} has no enclosing Subsection {}.{}.{}",
                            grp.block,
                            grp.section,
                            grp.subsection,
                            grp.group,
                            grp.block,
                            grp.section,
                            grp.subsection
                        ),
                    ));
                } else if active_sub != Some(parent) {
                    errors.push((
                        line_no,
                        format!(
                            "Group {}.{}.{}.{} placed outside active Subsection {}.{}.{}",
                            grp.block,
                            grp.section,
                            grp.subsection,
                            grp.group,
                            grp.block,
                            grp.section,
                            grp.subsection
                        ),
                    ));
                }
                if let Some(&prev_g) = last_grp_by_sub.get(&parent)
                    && grp.group <= prev_g
                {
                    errors.push((
                        line_no,
                        format!(
                            "Non-monotonic Group {}.{}.{}.{} after .{prev_g}",
                            grp.block, grp.section, grp.subsection, grp.group
                        ),
                    ));
                }
                last_grp_by_sub.insert(parent, grp.group);
                groups.push(grp);
            }
        }
    }

    (subsections, groups, errors)
}

/// Enforces cross-language hygiene parameterized by a loaded [`RuleSet`] and [`AuditScope`].
///
/// In [`AuditScope::WholeFile`], requires all 5 `BLOCK 1:`..`BLOCK 5:` banners in monotonic
/// order. In [`AuditScope::BlockUnit`], validates only the present block(s) without loosening
/// ASCII, LF, banner width, or Option A column-zone geometry rules.
pub fn audit_common_hygiene_scoped(
    path: &Path,
    raw: &[u8],
    enforce_line_limit: bool,
    rules: &RuleSet,
    scope: AuditScope,
    report: &mut CheckReport,
) -> Option<String> {
    if rules.ascii_only
        && let Some((line_no, byte_val)) = find_non_ascii(raw)
    {
        report.push_error(
            path,
            Some(line_no),
            format!("Non-ASCII byte 0x{byte_val:02X} violates 7-bit plain-ASCII floor"),
        );
        return None;
    }

    if let Some(cr_line) = find_carriage_return(raw) {
        report.push_error(
            path,
            Some(cr_line),
            "Carriage return byte 0x0D (CRLF) violates Option A 143+1 LF = 144 B Unix line ending",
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

    if rules.require_5block {
        match scope {
            AuditScope::WholeFile => {
                let mut prev_line = 0usize;
                for marker in &rules.required_blocks {
                    let found = text
                        .lines()
                        .enumerate()
                        .find(|(_, line)| is_block_banner_line(line, marker));
                    match found {
                        Some((idx, _)) => {
                            let line_no = idx + 1;
                            if line_no < prev_line {
                                report.push_error(
                                    path,
                                    Some(line_no),
                                    format!("Out-of-order structural banner '{marker}'"),
                                );
                            }
                            prev_line = line_no;
                        }
                        None => report.push_error(
                            path,
                            None,
                            format!("Missing mandatory 5-Block banner '{marker}'"),
                        ),
                    }
                }
            }
            AuditScope::BlockUnit { present_mask, .. } => {
                if present_mask == 0 {
                    report.push_error(
                        path,
                        None,
                        "Block-unit audit found 0 structural 'BLOCK 1..5:' banners",
                    );
                } else {
                    let mut prev_line = 0usize;
                    for (b_idx, marker) in rules.required_blocks.iter().enumerate() {
                        if (present_mask & (1u8 << b_idx)) == 0 {
                            continue;
                        }
                        let matches: Vec<usize> = text
                            .lines()
                            .enumerate()
                            .filter_map(|(i, line)| {
                                is_block_banner_line(line, marker).then_some(i + 1)
                            })
                            .collect();
                        if matches.len() > 1 {
                            report.push_error(
                                path,
                                Some(matches[1]),
                                format!("Duplicate structural banner '{marker}'"),
                            );
                        }
                        if let Some(&line_no) = matches.first() {
                            if line_no < prev_line {
                                report.push_error(
                                    path,
                                    Some(line_no),
                                    format!("Out-of-order structural banner '{marker}'"),
                                );
                            }
                            prev_line = line_no;
                        }
                    }
                }
            }
        }
    }

    let has_vault_hull = has_sovereign_vault_hull(text, rules.max_line_cols, rules.vault_cols);
    let find_blk = |m: &str| {
        text.lines()
            .enumerate()
            .find(|(_, l)| is_block_banner_line(l, m))
            .map(|(i, _)| i + 1)
    };
    let block2_line = find_blk("BLOCK 2:").unwrap_or(usize::MAX);
    let block5_line = find_blk("BLOCK 5:").unwrap_or(usize::MAX);
    let block4_line = find_blk("BLOCK 4:").unwrap_or(block5_line);
    let block3_line = find_blk("BLOCK 3:").unwrap_or(block4_line);
    let opening_vestibule_span = find_opening_vestibule_span(
        text,
        block2_line,
        block3_line,
        rules.max_line_cols,
        rules.vault_cols,
    );
    let body_card_spans = find_body_card_spans(
        text,
        block3_line,
        block4_line,
        rules.max_line_cols,
        rules.vault_cols,
    );
    let audit_frame_span = find_audit_frame_span(
        text,
        block4_line,
        block5_line,
        rules.max_line_cols,
        rules.vault_cols,
    );
    let total_lines = text.lines().count();
    let closing_frame_span = find_closing_frame_span(
        text,
        block5_line,
        total_lines,
        rules.max_line_cols,
        rules.vault_cols,
    );

    let is_adoc = path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("adoc"));
    let is_md = path
        .extension()
        .and_then(|s| s.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md"));

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let in_opening = opening_vestibule_span.is_some_and(|(s, e)| line_no >= s && line_no <= e);
        let in_body = body_card_spans
            .iter()
            .any(|&(s, e)| line_no >= s && line_no <= e);
        let in_audit = audit_frame_span.is_some_and(|(s, e)| line_no >= s && line_no <= e);
        let in_closing = closing_frame_span.is_some_and(|(s, e)| line_no >= s && line_no <= e);
        let in_framed_block = in_opening || in_body || in_audit || in_closing;
        let in_vault_zone = line_no < block2_line || in_framed_block || line_no >= block5_line;
        if (is_adoc
            && (is_open_border_beam(line, rules.adoc_ceiling_cols)
                || is_tagged_open_border_adoc_seam(line, rules.adoc_ceiling_cols)))
            || (is_md && is_tagged_open_border_md_seam(line, rules.md_ceiling_cols))
        {
            continue;
        }
        if let Some(len) = banner_line_over_limit_with(line, rules.banner_cols) {
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Structural divider banner {len} cols exceeds {} cols",
                    rules.banner_cols
                ),
            );
        } else if enforce_line_limit && line.len() > rules.max_line_cols {
            let vault_ok =
                has_vault_hull && in_vault_zone && is_sovereign_vault_line(line, rules.vault_cols);
            if vault_ok {
                continue;
            }
            if has_vault_hull
                && in_vault_zone
                && in_framed_block
                && let Some((zone, marker, active_len, max_code)) =
                    inspect_framed_code_line(line, rules.vault_cols)
            {
                match zone {
                    ColumnZone::Golden | ColumnZone::RiskyValid => {}
                    ColumnZone::RefactorOptimize => report.push_warn(
                        path,
                        Some(line_no),
                        format!(
                            "Zone3:Refactor: active code ({active_len} cols) in 101..={max_code} \
                             before '{}' -- review/simplify",
                            marker.as_str()
                        ),
                    ),
                    ColumnZone::GutterCut | ColumnZone::HullOverflow => report.push_error(
                        path,
                        Some(line_no),
                        format!(
                            "Zone4:GutterCut: active code ({active_len} cols) cuts into \
                             OmniCode hotlink gutter (max {max_code} before '{}')",
                            marker.as_str()
                        ),
                    ),
                }
                continue;
            }
            report.push_error(
                path,
                Some(line_no),
                format!(
                    "Line length {} cols exceeds {} cols",
                    line.len(),
                    rules.max_line_cols
                ),
            );
        }
    }

    Some(text.to_string())
}

/// Enforces cross-language hygiene parameterized by a loaded [`RuleSet`].
///
/// Verifies optional 7-bit printable ASCII, monotonic 5-Block markers, custom
/// structural divider ceilings (`rules.banner_cols`), and optional source line
/// limits (`rules.max_line_cols`).
pub fn audit_common_hygiene_with_rules(
    path: &Path,
    raw: &[u8],
    enforce_line_limit: bool,
    rules: &RuleSet,
    report: &mut CheckReport,
) -> Option<String> {
    audit_common_hygiene_scoped(
        path,
        raw,
        enforce_line_limit,
        rules,
        AuditScope::WholeFile,
        report,
    )
}

/// Enforces cross-language hygiene common to `.adoc`, `.toml`, `.rs`, and `.tablet`
/// using the compiled Rev 5 default [`RuleSet`].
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
    let defaults = RuleSet::builtin_rev5();
    audit_common_hygiene_with_rules(path, raw, enforce_line_limit, &defaults, report)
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
        && TABLET_PILLAR_COL < TABLET_VAULT_COLS
        && LEGACY_VAULT_COLS == 140
        && SOVEREIGN_VAULT_COLS == 143
        && SOVEREIGN_ROOM_RIGHT_COL == 121
        && SOVEREIGN_PILLAR_COL == 123
        && vault_pillar_idx_for_width(143) == 122
        && vault_pillar_idx_for_width(140) == 119
        && find_carriage_return(b"a\r\nb\n") == Some(1);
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

    if CodeRailMarker::SlashPin2.max_code_cols_for_pillar(122) != 114
        || CodeRailMarker::SlashStd.max_code_cols_for_pillar(122) != 116
        || CodeRailMarker::HashStd.max_code_cols_for_pillar(122) != 117
        || CodeRailMarker::FramePipe.max_code_cols_for_pillar(122) != 119
    {
        return Err("core self-audit failed: marker zone max_code calculation drifted");
    }
    let mut zm = ColumnZoneMetrics::default();
    zm.record(ColumnZone::Golden);
    zm.record(ColumnZone::Golden);
    zm.record(ColumnZone::RefactorOptimize);
    if zm.asymmetric_score_100() != -66 {
        return Err("core self-audit failed: asymmetric zone score formula drifted");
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

    clean_report.push_trace("core", Path::new("core.probe.ok"), "self-audit trace probe");
    if clean_report.traces.len() != 1
        || !clean_report.traces[0].starts_with("[TRACE] [core] core.probe.ok:")
    {
        return Err("core self-audit failed: provenance trace buffer drifted");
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

    let adoc_open = concat!(
        "// ===[ BLOCK 1: METADATA ]=================================================",
        " tag::block-1-metadata[]"
    );
    let adoc_close = concat!(
        "// =========================================================================",
        " end::block-1-metadata[]"
    );
    let md_open = concat!(
        "<!-- ===[ BLOCK 1: METADATA ]===========================================",
        " tag::block-1-metadata[] -->"
    );
    let md_close = concat!(
        "<!-- ===================================================================",
        " end::block-1-metadata[] -->"
    );
    if !is_block_banner_line(adoc_open, "BLOCK 1:")
        || !is_block_banner_line(md_open, "BLOCK 1:")
        || is_block_banner_line("=== BLOCK 1: Exposed Heading", "BLOCK 1:")
    {
        return Err("core self-audit failed: tagged open-border banner matching drifted");
    }
    let adoc_pair = [adoc_open, "body", adoc_close];
    let md_pair = [md_open, "body", md_close];
    if find_open_border_adoc_span(&adoc_pair, 1, usize::MAX, 100) != Some((1, 3))
        || find_open_border_md_span(&md_pair, 1, usize::MAX, 100) != Some((1, 3))
        || !audit_tagged_open_border_pairs(&adoc_pair, false, 100).is_empty()
        || !audit_tagged_open_border_pairs(&md_pair, true, 100).is_empty()
        || !audit_optional_page_markers(&["// [PAGE 01: Cover]", "// [PAGE 02: Index]"], false)
            .is_empty()
    {
        return Err("core self-audit failed: tagged open-border span/pair/page probe drifted");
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
        assert_eq!(LEGACY_VAULT_COLS, 140);
        assert_eq!(SOVEREIGN_VAULT_COLS, 143);
        assert_eq!(SOVEREIGN_ROOM_RIGHT_COL, 121);
        assert_eq!(SOVEREIGN_PILLAR_COL, 123);
        assert_eq!(vault_pillar_idx_for_width(143), 122);
        assert_eq!(vault_pillar_idx_for_width(140), 119);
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

        let mut r_cr = CheckReport::default();
        let res_cr = audit_common_hygiene(
            Path::new("crlf.rs"),
            b"// BLOCK 1:\r\n// BLOCK 2:\r\n",
            true,
            &mut r_cr,
        );
        assert!(res_cr.is_none());
        assert_eq!(r_cr.verdict(), T4Verdict::Rollback);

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

        let quoted = sample_block("    ( \"BLOCK 1:\" . . \"BLOCK 5:\" )");
        let mut qr = CheckReport::default();
        audit_common_hygiene(Path::new("quoted.tape"), quoted.as_bytes(), true, &mut qr);
        assert_eq!(qr.verdict(), T4Verdict::Proceed);
    }

    #[test]
    fn test_core_sec3_invariants_strip_unquoted_hash_and_schema_tiers() {
        assert_eq!(
            strip_unquoted_hash("glob = 'track_#0/*.toml' # | || [O.1] GLOB ||").trim(),
            "glob = 'track_#0/*.toml'"
        );
        assert_eq!(
            strip_unquoted_hash(r#"msg = "escaped \" # hash" # trailing"#).trim(),
            r#"msg = "escaped \" # hash""#
        );
        assert_eq!(
            strip_unquoted_hash(r#"raw = 'C:\raw\win\' # | || [O.1] RAW ||"#).trim(),
            r#"raw = 'C:\raw\win\'"#
        );
        assert!(is_valid_schema_tier("minimum"));
        assert!(is_valid_schema_tier("standard"));
        assert!(is_valid_schema_tier("extended"));
        assert!(is_valid_schema_tier("template_schema"));
        assert!(!is_valid_schema_tier("rigid_legacy"));
    }

    #[test]
    fn test_core_sec3_invariants_banner_over_80_detected() {
        let banner81 = format!("// {}", "=".repeat(78));
        assert_eq!(banner_line_over_limit(&banner81), Some(81));

        let banner80 = format!("// {}", "=".repeat(77));
        assert_eq!(banner_line_over_limit(&banner80), None);
    }

    #[test]
    fn test_core_sec3_invariants_column_zones_and_asymmetric_gauge() {
        assert_eq!(CodeRailMarker::SlashPin2.max_code_cols_for_pillar(122), 114);
        assert_eq!(CodeRailMarker::SlashPin1.max_code_cols_for_pillar(122), 115);
        assert_eq!(CodeRailMarker::SlashStd.max_code_cols_for_pillar(122), 116);
        assert_eq!(CodeRailMarker::HashPin2.max_code_cols_for_pillar(122), 115);
        assert_eq!(CodeRailMarker::HashPin1.max_code_cols_for_pillar(122), 116);
        assert_eq!(CodeRailMarker::HashStd.max_code_cols_for_pillar(122), 117);
        assert_eq!(CodeRailMarker::FramePipe.max_code_cols_for_pillar(122), 119);

        assert_eq!(
            classify_framed_code_zone(80, 143, CodeRailMarker::SlashStd, 143),
            ColumnZone::Golden
        );
        assert_eq!(
            classify_framed_code_zone(100, 143, CodeRailMarker::SlashStd, 143),
            ColumnZone::RiskyValid
        );
        assert_eq!(
            classify_framed_code_zone(110, 143, CodeRailMarker::SlashStd, 143),
            ColumnZone::RefactorOptimize
        );
        assert_eq!(
            classify_framed_code_zone(117, 143, CodeRailMarker::SlashStd, 143),
            ColumnZone::GutterCut
        );
        assert_eq!(
            classify_framed_code_zone(80, 144, CodeRailMarker::SlashStd, 143),
            ColumnZone::HullOverflow
        );

        let mut all_gold = ColumnZoneMetrics::default();
        all_gold.record(ColumnZone::Golden);
        assert_eq!(all_gold.asymmetric_score_100(), 100);
        let mut all_risky = ColumnZoneMetrics::default();
        all_risky.record(ColumnZone::RiskyValid);
        assert_eq!(all_risky.asymmetric_score_100(), 0);

        let mut mixed_ref = ColumnZoneMetrics::default();
        for _ in 0..3 {
            mixed_ref.record(ColumnZone::Golden);
        }
        mixed_ref.record(ColumnZone::RefactorOptimize);
        assert_eq!(mixed_ref.asymmetric_score_100(), -25);

        let mut cut = ColumnZoneMetrics::default();
        for _ in 0..15 {
            cut.record(ColumnZone::Golden);
        }
        cut.record(ColumnZone::GutterCut);
        assert_eq!(cut.asymmetric_score_100(), 0);
        cut.record(ColumnZone::RefactorOptimize);
        assert_eq!(cut.asymmetric_score_100(), -23);
        assert!(cut.format_gauge().starts_with("-23(-0.23)"));
    }

    #[test]
    fn test_core_sec3_invariants_tagged_open_borders_and_page_markers() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let adoc_path = manifest_dir.join("../templates/adoc/document_wireframe.adoc");
        let md_path = manifest_dir.join("../templates/md/document_wireframe.md");
        let adoc_raw = std::fs::read(&adoc_path).expect("read document_wireframe.adoc");
        let md_raw = std::fs::read(&md_path).expect("read document_wireframe.md");

        let rules = RuleSet::builtin_rev5();
        let mut r_adoc = CheckReport::default();
        let adoc_txt =
            audit_common_hygiene_with_rules(&adoc_path, &adoc_raw, true, &rules, &mut r_adoc)
                .expect("utf8 adoc");
        assert_eq!(r_adoc.verdict(), T4Verdict::Proceed, "{:?}", r_adoc.issues);
        let adoc_lines: Vec<&str> = adoc_txt.lines().collect();
        assert!(audit_tagged_open_border_pairs(&adoc_lines, false, 100).is_empty());
        assert!(audit_optional_page_markers(&adoc_lines, false).is_empty());

        let mut r_md = CheckReport::default();
        let md_txt = audit_common_hygiene_with_rules(&md_path, &md_raw, true, &rules, &mut r_md)
            .expect("utf8 md");
        assert_eq!(r_md.verdict(), T4Verdict::Proceed, "{:?}", r_md.issues);
        let md_lines: Vec<&str> = md_txt.lines().collect();
        assert!(audit_tagged_open_border_pairs(&md_lines, true, 100).is_empty());
        assert!(audit_optional_page_markers(&md_lines, true).is_empty());

        let adoc_b2 = adoc_lines
            .iter()
            .position(|l| l.contains("tag::block-2-axioms[]"))
            .expect("block-2-axioms tag")
            + 1;
        assert_eq!(
            find_open_border_adoc_span(&adoc_lines, 1, adoc_b2, 100),
            Some((1, adoc_b2 - 2))
        );
        assert_eq!(find_open_border_md_span(&md_lines, 1, 75, 100), Some((1, 73)));

        let bad_pages = ["// [PAGE 02: Two]", "// [PAGE 02: Dup]", "// [PAGE 00: Zero]"];
        assert_eq!(audit_optional_page_markers(&bad_pages, false).len(), 2);

        let bad_pairs = [
            "// ---[ M.0: SHORT ]--- tag::short[]",
            "// ===[ BLOCK 1: X ]=== tag::b1[]",
        ];
        assert!(audit_tagged_open_border_pairs(&bad_pairs, false, 100).len() >= 2);
        assert!(is_open_border_beam(&"=".repeat(143), 100));
        assert!(is_open_border_beam(&"=".repeat(140), 100));
        assert_eq!(split_class_and_subclass("toml_opening"), Ok(("toml_opening", None)));
        assert_eq!(
            split_class_and_subclass("cargo_body.config"),
            Ok(("cargo_body", Some("config")))
        );
        assert_eq!(
            split_class_and_subclass("slate_closing.cargo_manifest"),
            Ok(("slate_closing", Some("cargo_manifest")))
        );
        assert!(split_class_and_subclass("cargo_body.").is_err());
        assert!(split_class_and_subclass(".config").is_err());
        assert!(split_class_and_subclass("a.b.c").is_err());
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (System Integration & Readiness Synthesis)
    // -------------------------------------------------------------------------

    #[test]
    fn test_core_sec4_emergence_report_warning_vs_error() {
        let mut r = CheckReport::default();
        r.push_warn(Path::new("a.rs"), None, "advisory");
        r.push_trace("rust", Path::new("a.rs"), "8 lines");
        assert_eq!(r.traces.len(), 1);
        assert!(r.traces[0].contains("[TRACE] [rust] a.rs: 8 lines"));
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

    #[test]
    fn test_core_sec3_invariants_subsection_group_and_audit_scope() {
        let lines = [
            "# || | ---[ B.1.1: Core Floor ]--- | || [B.1.1] CORE ||",
            "# || | - - [ Group B.1.1.a: First Group ] - - | || [GRP] B.1.1.a ||",
            "# || | - - [ Group B.1.1.b: Second Group ] - - | || [GRP] B.1.1.b ||",
            "# || | ---[ B.1.2: Next Floor ]--- | || [B.1.2] NEXT ||",
            "# || | - - [ Group B.1.2.a: Third Group ] - - | || [GRP] B.1.2.a ||",
        ];
        let (subs, grps, errs) = audit_subsection_group_hierarchy('B', &lines, 1);
        assert!(errs.is_empty(), "unexpected hierarchy errors: {errs:?}");
        assert_eq!(subs.len(), 2);
        assert_eq!(grps.len(), 3);
        assert_eq!(subs[0], SubsectionCoord { block: 'B', section: 1, subsection: 1 });
        assert_eq!(
            grps[2],
            GroupCoord { block: 'B', section: 1, subsection: 2, group: 'a' }
        );

        let bad = [
            "# || | - - [ Group B.1.1.a: Orphan ] - - | || [GRP] B.1.1.a ||",
            "# || | ---[ M.1.1: Wrong Block ]--- | || [M.1.1] BAD ||",
        ];
        let (_, _, bad_errs) = audit_subsection_group_hierarchy('B', &bad, 1);
        assert_eq!(bad_errs.len(), 2);

        let single_tpl = "# BLOCK 2:\n# @intake_posture schema_tier=template_schema\n";
        let s_auto =
            detect_audit_scope(Path::new("opening_block.toml"), single_tpl, ScopeMode::Auto);
        assert!(s_auto.is_block_unit() && s_auto.is_template_schema() && s_auto.has_block(2));
        assert!(!s_auto.has_block(1) && !s_auto.has_block(5));

        let broken_prod = "# BLOCK 1:\n# BLOCK 2:\n";
        assert_eq!(
            detect_audit_scope(Path::new("track.toml"), broken_prod, ScopeMode::Auto),
            AuditScope::WholeFile
        );
        let forced = detect_audit_scope(Path::new("wip.toml"), broken_prod, ScopeMode::Block);
        assert!(forced.is_block_unit() && forced.has_block(1) && forced.has_block(2));

        let rules = RuleSet::builtin_rev5();
        let mut r = CheckReport::default();
        assert!(audit_common_hygiene_scoped(
            Path::new("opening_block.toml"),
            single_tpl.as_bytes(),
            true,
            &rules,
            s_auto,
            &mut r
        )
        .is_some());
        assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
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
