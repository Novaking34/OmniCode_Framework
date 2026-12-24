// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Zero-Dependency Dual-Mode POSIX CLI Parser, Output Renderer & Dispatcher )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/cli.rs
// @id            omnicode.track7.validator.omnicheck.cli
// @layer         Track 7: Automated Toolchain - Shared Dual-Mode CLI Library Core
// @archetype     operational | zero_dep_posix_cli_engine
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Unified Chain (`omnitool`) & `omnicheck` Unit
// @role          Parse -(arg) Flags Everywhere & Execute Into Injected Sinks
// @maturity      Rev 5 Data-Driven Dual-Mode POSIX CLI (`std::io::Write` Pure)
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(A + N) over CLI argument tokens and audited filesystem paths
// @seams         in: argv slice + Write sinks | uses: core + rules + auditors/*
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external CLI crates (strict `std`-only POSIX parsing).
//                3. Unknown `-*` flags and bad arity fail fast with ExitCode(2).
//                4. Shared identically by standalone `omnicheck` and `omnitool`.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Centralizes CLI argument parsing, help/version formatting, `--format`
//   rendering (`text` | `compact` | `json`), `--strict` / `--no-tools` / `--`
//   handling, and subcommand execution into a testable library module.
//
//   ### For Everyday Builders & Non-Programmers:
//   Ensures flags like `-v`, `-q`, `-s`, `--rules=...`, and `-h` behave the
//   exact same way whether you run `omnicheck` on its own or invoke it inside
//   the full Track 7 toolchain (`omnitool omnicheck ...` / `omnitool --all`).
//
//   ### For Systems Programmers & Crate Architects:
//   Decouples parsing (`parse_check_args`, `parse_toolchain_args`) and output
//   emission (`std::io::Write`) from `std::process`, allowing standalone and
//   chain binaries to stay thin while Tier 1..3 tests run cleanly in memory.
// =============================================================================

//! Shared zero-dependency POSIX CLI parser and dual-mode dispatcher for `omnicheck`
//! and `omnitool`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Public CLI Types, Exit Constants, Error Contract & Format Enums )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Crate Auditor Imports
// -----------------------------------------------------------------------------

use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::auditors::adoc::audit_adoc_content_with_rules;
use crate::auditors::c_src::audit_c_content_scoped;
use crate::auditors::cmake::audit_cmake_content_scoped;
use crate::auditors::frame::audit_frame_with_pair_scoped;
use crate::auditors::go_src::audit_go_content_with_rules;
use crate::auditors::makefile::audit_makefile_content_scoped;
use crate::auditors::md::audit_md_content_with_rules;
use crate::auditors::omni_tape::audit_omni_tape_content_with_rules;
use crate::auditors::rust_src::audit_rust_content_with_rules;
use crate::auditors::slate::audit_slate_with_pair_scoped;
use crate::auditors::tablet::audit_tablet_with_pair_scoped;
use crate::auditors::toml::audit_toml_content_scoped;
use crate::auditors::track::audit_track_dir_with_options;
use crate::core::ScopeMode;
pub use crate::fmt::FmtMode;
use crate::fmt::{
    DEFAULT_FMT_TOLERANCE, FmtTemplateSet, format_option_a_file_with_templates,
    parse_tolerance_value,
};
use crate::rules::{RuleSet, RuleSource, discover_default_rules_dir, load_ruleset_from_dir};
use crate::{
    CRATE_STANDARD, CheckReport, Severity, T4Verdict, execute_omnicheck_dump_card, run_self_audit,
};

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Identity & Deterministic Exit Constants
// -----------------------------------------------------------------------------

/// Canonical module identifier emitted by diagnostic self-audits.
pub const CLI_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli";

/// Standalone validator executable name.
pub const BINARY_NAME: &str = "omnicheck";

/// Unified Track 7 chain executable name.
pub const TOOLCHAIN_BINARY_NAME: &str = "omnitool";

/// Workspace package version string matching Cargo metadata.
pub const BINARY_VERSION: &str = env!("CARGO_PKG_VERSION");

/// POSIX exit code for clean `+1:PROCEED` outcomes.
pub const EXIT_PROCEED: u8 = 0;

/// POSIX exit code for `-1:ROLLBACK`, `0:AWAIT`, `NULL:HALT`, or strict warnings.
pub const EXIT_ROLLBACK: u8 = 1;

/// POSIX exit code for malformed CLI syntax, unknown flags, or invalid arity.
pub const EXIT_USAGE: u8 = 2;

// -----------------------------------------------------------------------------
// Sub-Assembly 2.3: Public Invocation Structs, Enums & Parse Error Type
// -----------------------------------------------------------------------------

/// Diagnostic output rendering mode selected via `-f` / `--format`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// Human-friendly multi-line output with optional cards and `[TRACE]` lines.
    #[default]
    Text,
    /// Single summary footer line alongside any blocking errors.
    Compact,
    /// Machine-readable deterministic single-line JSON document.
    Json,
}

impl OutputFormat {
    /// Parses a format selector token (`text`, `compact`, or `json`).
    ///
    /// # Examples
    ///
    /// ```rust
    /// use omnicheck::cli::OutputFormat;
    ///
    /// assert_eq!(OutputFormat::parse("json").unwrap(), OutputFormat::Json);
    /// assert!(OutputFormat::parse("xml").is_err());
    /// ```
    pub fn parse(token: &str) -> Result<Self, CliError> {
        match token {
            "text" => Ok(Self::Text),
            "compact" => Ok(Self::Compact),
            "json" => Ok(Self::Json),
            other => Err(CliError::new(format!(
                "invalid --format '{other}' (expected text, compact, or json)"
            ))),
        }
    }
}

/// Shared global CLI options accepted before or after subcommands until `--`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GlobalOpts {
    /// Emit per-file `[TRACE]` provenance diagnostics (`-v` / `--verbose`).
    pub verbose: bool,
    /// Suppress `[INFO]` banners, cards, and non-strict `[WARN]` noise (`-q` / `--quiet`).
    pub quiet: bool,
    /// Treat warnings as blocking `-1:ROLLBACK` errors (`-s` / `--strict`).
    pub strict: bool,
    /// Skip external subprocess compilers such as `asciidoctor` and `gcc`/`g++`.
    pub no_tools: bool,
    /// Explicit rule directory overriding default `validator/rules/` discovery.
    pub rules_dir: Option<PathBuf>,
    /// Output rendering mode (`text`, `compact`, or `json`).
    pub format: OutputFormat,
    /// Audit granularity (`auto`, `whole`, or `block` via `--block`/`--scope`).
    pub scope: ScopeMode,
}

impl GlobalOpts {
    /// Merges outer `omnitool` leading flags cleanly into an inner `omnicheck` config.
    fn merge_from(&mut self, outer: &Self) {
        self.verbose |= outer.verbose;
        self.quiet |= outer.quiet;
        self.strict |= outer.strict;
        self.no_tools |= outer.no_tools;
        if self.rules_dir.is_none() {
            self.rules_dir.clone_from(&outer.rules_dir);
        }
        if self.format == OutputFormat::Text && outer.format != OutputFormat::Text {
            self.format = outer.format;
        }
        if self.scope == ScopeMode::Auto && outer.scope != ScopeMode::Auto {
            self.scope = outer.scope;
        }
    }
}

/// Subcommand payloads supported by standalone `omnicheck`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckCmd {
    /// Run full crate self-audit + disk rule parity + print 60-col card.
    Status,
    /// Run full crate self-audit + disk rule parity without card banner.
    SelfAudit,
    /// Inspect and verify `structural_rulers.{toml,tablet}` & `language_policies`.
    Rules {
        /// Optional explicit rules directory.
        dir: Option<PathBuf>,
    },
    /// Audit one or more AsciiDoc documents.
    Doc {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more Markdown documents.
    Md {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more TOML manifests or data contracts.
    Toml {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more CMake orchestrators or module scripts.
    Cmake {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more GNU Makefiles (`Makefile`, `GNUmakefile`, or `*.mk`).
    Make {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more 100-column geometric `.tablet` vaults.
    Tablet {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more 80-column architectural `.frame` envelopes.
    Frame {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more working `.slate` build and config rosters.
    Slate {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more Rust source files.
    Rust {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more C/C++ header or source files.
    C {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more Go source files or `go.mod` manifests.
    Go {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit one or more paired `.omni` / `.tape` files.
    Omni {
        /// File paths to audit.
        paths: Vec<PathBuf>,
    },
    /// Audit an entire Track directory driven by its `track.toml` contract.
    Track {
        /// Root directory of the target Track.
        dir: PathBuf,
    },
    /// Format or verify Option A (`143`-col) Sovereign Vault spacing safely.
    Fmt(FmtCmd),
    /// Study Track 4 Scripture, mint ALGO-02 seals, or verify metadata contracts.
    Seal(SealCmd),
    /// Display `omnicheck` version and Rev 5 identity.
    Version,
    /// Display top-level or subcommand-specific CLI help.
    Help {
        /// Optional subcommand name requested alongside `-h` / `help`.
        topic: Option<String>,
    },
}

/// Parsed options and file operands for `omnicheck fmt` / `omnitool fmt`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FmtCmd {
    /// Formatting mode (`--check`, `--diff`, or `--write`).
    pub mode: FmtMode,
    /// Horizontal spacing repair tolerance around `143` columns (`1..=24`).
    pub tolerance: usize,
    /// Optional explicit templates directory overriding `validator/templates/`.
    pub templates_dir: Option<PathBuf>,
    /// Candidate file paths to inspect or repair.
    pub paths: Vec<PathBuf>,
}

/// Parsed options and action mode for `omnicheck seal`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SealCmd {
    /// Search offline Track 3 (or legacy Track 4) Scripture (`--study <query>`).
    Study {
        /// Case-insensitive citation, keywords, or phrase to reflect upon.
        query: String,
        /// Maximum matching verse pairs to display (`1..=50`).
        limit: usize,
        /// Optional path to ledger TOML for combinator role and principle mining.
        ledger_path: Option<PathBuf>,
        /// Exclude verses already claimed in the hash ledger (strictly virgin `OPEN`).
        unclaimed_only: bool,
        /// Restrict to combinator-eligible KJV anchors (`OPEN` or `KJV_MINT`).
        for_kjv: bool,
        /// Restrict to combinator-eligible WEB links (`OPEN` or `WEB_LINK`).
        for_web: bool,
        /// Optional KJV anchor citation paired with `--for-web`.
        with_kjv: Option<String>,
        /// Emit full 4-stage CPI-SI Concept-to-Scripture Epistemic Grounding Counsel.
        ground: bool,
        /// Optional book filter (e.g., `"Exodus"` or `"Proverbs"`).
        book_filter: Option<String>,
        /// Optional testament filter (`"OT"` or `"NT"`).
        testament_filter: Option<String>,
        /// Optional `(anchor, cube_pos)` 243-cube cell filter (e.g., `2.11`).
        cube_filter: Option<(usize, usize)>,
        /// Optional content string or module ID for `parallel-ascii-key` resonance.
        content_seed: Option<String>,
        /// Optional ledger group affinity tag for book resonance.
        group_affinity: Option<String>,
    },
    /// Mint or update an `OMNI-SEAL-V2` token in the growing hash ledger.
    Mint {
        /// Canonical file identifier (`@id`).
        file_id: String,
        /// Workspace-relative file path (`@file`).
        file_path: String,
        /// Architectural group tag (`@group`).
        group_tag: String,
        /// KJV encrypting anchor (`@scripture_kjv`).
        kjv_ref: String,
        /// WEB decrypting light (`@scripture_web`).
        web_ref: String,
        /// Governing principle (`@principle`).
        principle: String,
        /// Triadic 3rd-key resolution posture (`--open`, `--close`, or `--cross-lock`).
        seal_mode: crate::scripture::SealMode,
        /// Optional explicit 3rd-key reference or `243..=255` cross-lock sentinel selector.
        explicit_third: Option<String>,
        /// Allow pre-creation bootstrap minting without evaluating a live file on disk.
        bootstrap: bool,
        /// Optional explicit path to ledger TOML.
        ledger_path: Option<PathBuf>,
    },
    /// Re-mint existing ledger entries and update `@scripture_seal` in-place.
    Remint {
        /// File paths to validate, re-mint, and re-seal in-place.
        paths: Vec<PathBuf>,
        /// Optional explicit path to ledger TOML.
        ledger_path: Option<PathBuf>,
    },
    /// Verify format metadata tiers and live cryptographic seals on `paths`.
    Verify {
        /// File paths to inspect and verify.
        paths: Vec<PathBuf>,
        /// Optional ledger cross-check path.
        ledger_path: Option<PathBuf>,
    },
}

/// Complete parsed invocation for standalone `omnicheck`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckInvocation {
    /// Global behavioral flags parsed from the argument vector.
    pub opts: GlobalOpts,
    /// Concrete subcommand and operands to execute.
    pub cmd: CheckCmd,
}

/// Top-level command tree supported by the unified Track 7 binary `omnitool`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum ToolchainCmd {
    /// Delegate directly to the modular `omnicheck` validator subcommand tree.
    Check(CheckInvocation),
    /// Run the registered Track 7 chain sequentially (`status` -> `rules`).
    ChainAll(GlobalOpts),
    /// Show unified Track 7 toolchain and validator readiness summary.
    Status(GlobalOpts),
    /// Print unified Track 7 toolchain version and coordinate metadata.
    Version,
    /// Print unified Track 7 toolchain usage guide.
    Help,
}

/// Structured CLI argument or usage error rendered to stderr with ExitCode(2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliError {
    /// Plain-English explanation of the malformed option, flag value, or arity.
    pub message: String,
}

impl CliError {
    /// Constructs a new [`CliError`] from any displayable string message.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CliError {}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( POSIX Option Scanner, Parsers, Renderers & Subcommand Dispatchers )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Shared POSIX Flag & Cluster Scanner
// -----------------------------------------------------------------------------

/// Result produced while scanning one option token at `args[idx]`.
enum FlagStep {
    NotAnOption,
    DoubleDash,
    Consumed,
}

/// Consumes one global option token (`--long`, `--key=val`, `-x`, `-vs`, `-r=dir`).
fn try_consume_global_flag(
    args: &[String],
    idx: &mut usize,
    opts: &mut GlobalOpts,
    help_req: &mut bool,
    ver_req: &mut bool,
) -> Result<FlagStep, CliError> {
    let arg = &args[*idx];
    if arg == "--" {
        *idx += 1;
        return Ok(FlagStep::DoubleDash);
    }

    match arg.as_str() {
        "--help" => {
            *help_req = true;
            *idx += 1;
            return Ok(FlagStep::Consumed);
        }
        "--version" => {
            *ver_req = true;
            *idx += 1;
            return Ok(FlagStep::Consumed);
        }
        "--verbose" => {
            opts.verbose = true;
            *idx += 1;
            return Ok(FlagStep::Consumed);
        }
        "--quiet" => {
            opts.quiet = true;
            *idx += 1;
            return Ok(FlagStep::Consumed);
        }
        "--strict" => {
            opts.strict = true;
            *idx += 1;
            return Ok(FlagStep::Consumed);
        }
        "--no-tools" => {
            opts.no_tools = true;
            *idx += 1;
            return Ok(FlagStep::Consumed);
        }
        "--block" => {
            opts.scope = ScopeMode::Block;
            *idx += 1;
            return Ok(FlagStep::Consumed);
        }
        "--scope" => {
            let val = args
                .get(*idx + 1)
                .ok_or_else(|| CliError::new("--scope requires auto, whole, or block"))?;
            opts.scope = ScopeMode::parse(val).map_err(CliError::new)?;
            *idx += 2;
            return Ok(FlagStep::Consumed);
        }
        "--rules" => {
            let val = args
                .get(*idx + 1)
                .ok_or_else(|| CliError::new("--rules requires a directory path"))?;
            opts.rules_dir = Some(PathBuf::from(val));
            *idx += 2;
            return Ok(FlagStep::Consumed);
        }
        "--format" => {
            let val = args
                .get(*idx + 1)
                .ok_or_else(|| CliError::new("--format requires text, compact, or json"))?;
            opts.format = OutputFormat::parse(val)?;
            *idx += 2;
            return Ok(FlagStep::Consumed);
        }
        _ => {}
    }

    if let Some(val) = arg.strip_prefix("--rules=") {
        if val.is_empty() {
            return Err(CliError::new("--rules= requires a non-empty directory path"));
        }
        opts.rules_dir = Some(PathBuf::from(val));
        *idx += 1;
        return Ok(FlagStep::Consumed);
    }
    if let Some(val) = arg.strip_prefix("--format=") {
        opts.format = OutputFormat::parse(val)?;
        *idx += 1;
        return Ok(FlagStep::Consumed);
    }
    if let Some(val) = arg.strip_prefix("--scope=") {
        opts.scope = ScopeMode::parse(val).map_err(CliError::new)?;
        *idx += 1;
        return Ok(FlagStep::Consumed);
    }
    if arg.starts_with("--") {
        return Err(CliError::new(format!("unknown option '{arg}'")));
    }

    if !arg.starts_with('-') || arg.len() == 1 {
        return Ok(FlagStep::NotAnOption);
    }

    let cluster = &arg[1..];
    if let Some(val) = cluster.strip_prefix("r=") {
        if val.is_empty() {
            return Err(CliError::new("-r= requires a non-empty directory path"));
        }
        opts.rules_dir = Some(PathBuf::from(val));
        *idx += 1;
        return Ok(FlagStep::Consumed);
    }
    if let Some(val) = cluster.strip_prefix("f=") {
        opts.format = OutputFormat::parse(val)?;
        *idx += 1;
        return Ok(FlagStep::Consumed);
    }

    let chars: Vec<char> = cluster.chars().collect();
    for (pos, &ch) in chars.iter().enumerate() {
        let is_last = pos + 1 == chars.len();
        match ch {
            'v' => opts.verbose = true,
            'q' => opts.quiet = true,
            's' => opts.strict = true,
            'h' => *help_req = true,
            'V' => *ver_req = true,
            'r' => {
                if !is_last {
                    return Err(CliError::new(
                        "-r must appear at the end of a flag group (use -r <dir> or -r=<dir>)",
                    ));
                }
                let val = args
                    .get(*idx + 1)
                    .ok_or_else(|| CliError::new("-r requires a directory path"))?;
                opts.rules_dir = Some(PathBuf::from(val));
                *idx += 2;
                return Ok(FlagStep::Consumed);
            }
            'f' => {
                if !is_last {
                    return Err(CliError::new(
                        "-f must appear at the end of a flag group (use -f <fmt> or -f=<fmt>)",
                    ));
                }
                let val = args
                    .get(*idx + 1)
                    .ok_or_else(|| CliError::new("-f requires text, compact, or json"))?;
                opts.format = OutputFormat::parse(val)?;
                *idx += 2;
                return Ok(FlagStep::Consumed);
            }
            other => return Err(CliError::new(format!("unknown option '-{other}'"))),
        }
    }

    *idx += 1;
    Ok(FlagStep::Consumed)
}

/// Splits any remaining non-option arguments cleanly after global flags and `--`.
fn collect_check_tokens(args: &[String]) -> Result<(GlobalOpts, Vec<&str>, bool, bool), CliError> {
    let mut opts = GlobalOpts::default();
    let mut positionals = Vec::new();
    let mut help_req = false;
    let mut ver_req = false;
    let mut after_double_dash = false;
    let mut i = 0usize;

    while i < args.len() {
        if after_double_dash {
            positionals.push(args[i].as_str());
            i += 1;
            continue;
        }
        match try_consume_global_flag(args, &mut i, &mut opts, &mut help_req, &mut ver_req)? {
            FlagStep::Consumed => {}
            FlagStep::DoubleDash => after_double_dash = true,
            FlagStep::NotAnOption => {
                positionals.push(args[i].as_str());
                i += 1;
            }
        }
    }

    Ok((opts, positionals, help_req, ver_req))
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Standalone `omnicheck` & Unified `omnitool` Parsers
// -----------------------------------------------------------------------------

/// Converts non-empty trailing positional arguments into `PathBuf`s.
fn require_paths(cmd: &str, rest: &[&str]) -> Result<Vec<PathBuf>, CliError> {
    if rest.is_empty() {
        return Err(CliError::new(format!(
            "'{cmd}' requires at least one file path (run 'omnicheck {cmd} --help')"
        )));
    }
    Ok(rest.iter().map(PathBuf::from).collect())
}

/// Ensures zero unexpected trailing operands remain for zero-arg subcommands.
fn require_no_operands(cmd: &str, rest: &[&str]) -> Result<(), CliError> {
    if !rest.is_empty() {
        return Err(CliError::new(format!(
            "unexpected argument '{}' for '{cmd}'",
            rest[0]
        )));
    }
    Ok(())
}

/// Parses standalone `omnicheck` arguments (excluding `argv[0]`).
///
/// Supports global flags before or after the subcommand, `--flag=value`,
/// short-flag bundling (`-vs`, `-qv`), `-h` per subcommand, strict unknown-flag
/// rejection, and `--` end-of-options separation.
///
/// # Examples
///
/// ```rust
/// use omnicheck::cli::{CheckCmd, parse_check_args};
///
/// let args = vec!["-vs".into(), "rules".into()];
/// let inv = parse_check_args(&args).unwrap();
/// assert!(inv.opts.verbose && inv.opts.strict);
/// assert_eq!(inv.cmd, CheckCmd::Rules { dir: None });
/// ```
pub fn parse_check_args(args: &[String]) -> Result<CheckInvocation, CliError> {
    if let Some(seal_idx) = find_custom_subcommand_index(args, "seal") {
        return parse_seal_invocation(args, seal_idx);
    }
    if let Some(fmt_idx) = find_custom_subcommand_index(args, "fmt") {
        return parse_fmt_invocation(args, fmt_idx);
    }

    let (opts, pos, help_req, ver_req) = collect_check_tokens(args)?;

    if help_req {
        let topic = pos.first().map(|s| (*s).to_string());
        return Ok(CheckInvocation {
            opts,
            cmd: CheckCmd::Help { topic },
        });
    }

    if ver_req {
        if pos.is_empty() || (pos.len() == 1 && pos[0] == "version") {
            return Ok(CheckInvocation {
                opts,
                cmd: CheckCmd::Version,
            });
        }
        return Err(CliError::new(
            "unexpected arguments alongside -V/--version",
        ));
    }

    let Some(&sub) = pos.first() else {
        return Err(CliError::new(
            "missing subcommand (run 'omnicheck --help')",
        ));
    };
    let rest = &pos[1..];

    let cmd = match sub {
        "status" => {
            require_no_operands("status", rest)?;
            CheckCmd::Status
        }
        "self-audit" => {
            require_no_operands("self-audit", rest)?;
            CheckCmd::SelfAudit
        }
        "rules" => {
            if rest.len() > 1 {
                return Err(CliError::new(
                    "'rules' accepts at most one directory argument",
                ));
            }
            CheckCmd::Rules {
                dir: rest.first().map(PathBuf::from),
            }
        }
        "doc" => CheckCmd::Doc {
            paths: require_paths("doc", rest)?,
        },
        "md" => CheckCmd::Md {
            paths: require_paths("md", rest)?,
        },
        "toml" => CheckCmd::Toml {
            paths: require_paths("toml", rest)?,
        },
        "cmake" => CheckCmd::Cmake {
            paths: require_paths("cmake", rest)?,
        },
        "make" | "makefile" => CheckCmd::Make {
            paths: require_paths("make", rest)?,
        },
        "tablet" => CheckCmd::Tablet {
            paths: require_paths("tablet", rest)?,
        },
        "frame" => CheckCmd::Frame {
            paths: require_paths("frame", rest)?,
        },
        "slate" => CheckCmd::Slate {
            paths: require_paths("slate", rest)?,
        },
        "rust" => CheckCmd::Rust {
            paths: require_paths("rust", rest)?,
        },
        "c" => CheckCmd::C {
            paths: require_paths("c", rest)?,
        },
        "go" => CheckCmd::Go {
            paths: require_paths("go", rest)?,
        },
        "omni" => CheckCmd::Omni {
            paths: require_paths("omni", rest)?,
        },
        "track" => {
            if rest.len() != 1 {
                return Err(CliError::new("'track' requires exactly one <track_dir>"));
            }
            CheckCmd::Track {
                dir: PathBuf::from(rest[0]),
            }
        }
        "version" => {
            require_no_operands("version", rest)?;
            CheckCmd::Version
        }
        "help" => {
            if rest.len() > 1 {
                return Err(CliError::new("'help' accepts at most one topic"));
            }
            CheckCmd::Help {
                topic: rest.first().map(|s| (*s).to_string()),
            }
        }
        other => {
            return Err(CliError::new(format!(
                "unknown subcommand '{other}' (run 'omnicheck --help')"
            )));
        }
    };

    Ok(CheckInvocation { opts, cmd })
}

fn find_custom_subcommand_index(args: &[String], name: &str) -> Option<usize> {
    let mut dummy = GlobalOpts::default();
    let mut help = false;
    let mut ver = false;
    let mut i = 0usize;
    while i < args.len() {
        match try_consume_global_flag(args, &mut i, &mut dummy, &mut help, &mut ver) {
            Ok(FlagStep::Consumed) => {}
            Ok(FlagStep::DoubleDash) | Err(_) => return None,
            Ok(FlagStep::NotAnOption) => {
                return (args[i] == name).then_some(i);
            }
        }
    }
    None
}

fn parse_seal_invocation(args: &[String], seal_idx: usize) -> Result<CheckInvocation, CliError> {
    let (mut opts, _, help_head, _) = collect_check_tokens(&args[..seal_idx])?;
    if help_head {
        return Ok(CheckInvocation {
            opts,
            cmd: CheckCmd::Help {
                topic: Some("seal".to_string()),
            },
        });
    }

    let mut study_q: Option<String> = None;
    let mut limit = 12usize;
    let mut unclaimed_only = false;
    let mut for_kjv = false;
    let mut for_web = false;
    let mut with_kjv: Option<String> = None;
    let mut ground = false;
    let mut book_filter: Option<String> = None;
    let mut testament_filter: Option<String> = None;
    let mut cube_filter: Option<(usize, usize)> = None;
    let mut content_seed: Option<String> = None;
    let mut do_mint = false;
    let mut do_remint = false;
    let mut do_verify = false;
    let mut file_id = String::new();
    let mut file_path = String::new();
    let mut group_tag = String::new();
    let mut kjv_ref = String::new();
    let mut web_ref = String::new();
    let mut principle = String::new();
    let mut explicit_third: Option<String> = None;
    let mut ledger_path: Option<PathBuf> = None;
    let mut verify_paths: Vec<PathBuf> = Vec::new();
    let mut seal_open = false;
    let mut seal_close = false;
    let mut seal_cross = false;
    let mut bootstrap = false;
    let mut tail_help = false;
    let mut tail_ver = false;

    let tail = &args[seal_idx + 1..];
    let mut i = 0usize;
    while i < tail.len() {
        let tok = tail[i].as_str();
        let next_val = |idx: &mut usize, flag: &str| -> Result<String, CliError> {
            let v = tail
                .get(*idx + 1)
                .ok_or_else(|| CliError::new(format!("{flag} requires a value")))?;
            *idx += 2;
            Ok(v.clone())
        };
        match tok {
            "--study" => study_q = Some(next_val(&mut i, "--study")?),
            "--limit" => {
                let raw = next_val(&mut i, "--limit")?;
                limit = raw
                    .parse()
                    .map_err(|_| CliError::new(format!("invalid --limit '{raw}'")))?;
            }
            "--unclaimed" => {
                unclaimed_only = true;
                i += 1;
            }
            "--for-kjv" => {
                for_kjv = true;
                i += 1;
            }
            "--for-web" => {
                for_web = true;
                i += 1;
            }
            "--with-kjv" => with_kjv = Some(next_val(&mut i, "--with-kjv")?),
            "--ground" => {
                ground = true;
                i += 1;
            }
            "--book" => book_filter = Some(next_val(&mut i, "--book")?),
            "--testament" => {
                let raw = next_val(&mut i, "--testament")?.to_ascii_uppercase();
                if raw != "OT" && raw != "NT" {
                    return Err(CliError::new(format!(
                        "invalid --testament '{raw}' (expected OT or NT)"
                    )));
                }
                testament_filter = Some(raw);
            }
            "--cube" => {
                let raw = next_val(&mut i, "--cube")?;
                cube_filter = Some(parse_cube_flag(&raw)?);
            }
            "--for-content" => content_seed = Some(next_val(&mut i, "--for-content")?),
            "--mint" => {
                do_mint = true;
                i += 1;
            }
            "--open" => {
                seal_open = true;
                i += 1;
            }
            "--close" => {
                seal_close = true;
                i += 1;
            }
            "--cross-lock" => {
                seal_cross = true;
                if let Some(next_tok) = tail.get(i + 1)
                    && !next_tok.starts_with('-')
                {
                    explicit_third = Some(next_tok.clone());
                    i += 2;
                } else {
                    i += 1;
                }
            }
            "--third" => explicit_third = Some(next_val(&mut i, "--third")?),
            "--bootstrap" => {
                bootstrap = true;
                i += 1;
            }
            "--remint" => {
                do_remint = true;
                i += 1;
            }
            "--verify" => {
                do_verify = true;
                i += 1;
            }
            "--id" => file_id = next_val(&mut i, "--id")?,
            "--file" => file_path = next_val(&mut i, "--file")?,
            "--group" => group_tag = next_val(&mut i, "--group")?,
            "--kjv" => kjv_ref = next_val(&mut i, "--kjv")?,
            "--web" => web_ref = next_val(&mut i, "--web")?,
            "--principle" => principle = next_val(&mut i, "--principle")?,
            "--ledger" => ledger_path = Some(PathBuf::from(next_val(&mut i, "--ledger")?)),
            _ => match try_consume_global_flag(
                tail,
                &mut i,
                &mut opts,
                &mut tail_help,
                &mut tail_ver,
            )? {
                FlagStep::Consumed => {
                    if tail_help {
                        return Ok(CheckInvocation {
                            opts,
                            cmd: CheckCmd::Help {
                                topic: Some("seal".to_string()),
                            },
                        });
                    }
                    if tail_ver {
                        return Err(CliError::new("unexpected -V/--version with 'seal'"));
                    }
                }
                FlagStep::DoubleDash => {
                    for p in &tail[i..] {
                        verify_paths.push(PathBuf::from(p));
                    }
                    break;
                }
                FlagStep::NotAnOption => {
                    verify_paths.push(PathBuf::from(tok));
                    i += 1;
                }
            },
        }
    }

    let do_study = study_q.is_some() || cube_filter.is_some() || content_seed.is_some();
    let modes = usize::from(do_study)
        + usize::from(do_mint)
        + usize::from(do_remint)
        + usize::from(do_verify);
    if modes != 1 {
        return Err(CliError::new(
            "'seal' requires --study <q>, --mint, --remint <files>, or --verify <files>",
        ));
    }

    let seal_cmd = if do_study {
        SealCmd::Study {
            query: study_q.unwrap_or_default(),
            limit,
            ledger_path,
            unclaimed_only,
            for_kjv,
            for_web,
            with_kjv,
            ground,
            book_filter,
            testament_filter,
            cube_filter,
            content_seed,
            group_affinity: (!group_tag.is_empty()).then_some(group_tag),
        }
    } else if do_mint {
        let mode_flags =
            usize::from(seal_open) + usize::from(seal_close) + usize::from(seal_cross);
        if mode_flags > 1 {
            return Err(CliError::new(
                "'seal --mint' accepts at most one of --open, --close, or --cross-lock",
            ));
        }
        let seal_mode = if seal_cross {
            crate::scripture::SealMode::CrossLock
        } else if seal_close {
            crate::scripture::SealMode::Close
        } else {
            crate::scripture::SealMode::Open
        };
        if file_id.is_empty()
            || file_path.is_empty()
            || group_tag.is_empty()
            || kjv_ref.is_empty()
            || web_ref.is_empty()
            || principle.is_empty()
        {
            return Err(CliError::new(
                "'seal --mint' requires --id, --file, --group, --kjv, --web, and --principle",
            ));
        }
        SealCmd::Mint {
            file_id,
            file_path,
            group_tag,
            kjv_ref,
            web_ref,
            principle,
            seal_mode,
            explicit_third,
            bootstrap,
            ledger_path,
        }
    } else if do_remint {
        if verify_paths.is_empty() {
            return Err(CliError::new(
                "'seal --remint' requires at least one file path",
            ));
        }
        SealCmd::Remint {
            paths: verify_paths,
            ledger_path,
        }
    } else {
        if verify_paths.is_empty() {
            return Err(CliError::new(
                "'seal --verify' requires at least one file path",
            ));
        }
        SealCmd::Verify {
            paths: verify_paths,
            ledger_path,
        }
    };

    Ok(CheckInvocation {
        opts,
        cmd: CheckCmd::Seal(seal_cmd),
    })
}

fn parse_cube_flag(raw: &str) -> Result<(usize, usize), CliError> {
    let cleaned = raw
        .trim()
        .trim_start_matches(['C', 'c', 'A', 'a'])
        .replace(':', ".");
    let (a_s, p_s) = cleaned.split_once('.').ok_or_else(|| {
        CliError::new(format!("invalid --cube '{raw}' (expected A.P like 2.11)"))
    })?;
    let anchor: usize = a_s
        .trim()
        .trim_start_matches(['A', 'a'])
        .parse()
        .map_err(|_| CliError::new(format!("invalid --cube anchor '{raw}'")))?;
    let pos: usize = p_s
        .trim()
        .trim_start_matches(['P', 'p'])
        .parse()
        .map_err(|_| CliError::new(format!("invalid --cube position '{raw}'")))?;
    if anchor >= 9 || pos >= 27 {
        return Err(CliError::new(format!(
            "--cube '{raw}' out of range (anchor 0..8, pos 0..26)"
        )));
    }
    Ok((anchor, pos))
}

/// Parses `omnicheck fmt [--check|--diff|--write] [--tolerance N] [--templates DIR] <paths...>`.
fn parse_fmt_invocation(args: &[String], fmt_idx: usize) -> Result<CheckInvocation, CliError> {
    let (mut opts, _, help_head, ver_head) = collect_check_tokens(&args[..fmt_idx])?;
    if help_head {
        return Ok(CheckInvocation {
            opts,
            cmd: CheckCmd::Help {
                topic: Some("fmt".to_string()),
            },
        });
    }
    if ver_head {
        return Err(CliError::new("unexpected -V/--version with 'fmt'"));
    }

    let mut mode = FmtMode::Check;
    let mut mode_count = 0usize;
    let mut tolerance = DEFAULT_FMT_TOLERANCE;
    let mut templates_dir: Option<PathBuf> = None;
    let mut paths = Vec::new();
    let mut tail_help = false;
    let mut tail_ver = false;

    let tail = &args[fmt_idx + 1..];
    let mut i = 0usize;
    while i < tail.len() {
        let tok = tail[i].as_str();
        match tok {
            "--check" => {
                mode = FmtMode::Check;
                mode_count += 1;
                i += 1;
            }
            "--diff" => {
                mode = FmtMode::Diff;
                mode_count += 1;
                i += 1;
            }
            "--write" => {
                mode = FmtMode::Write;
                mode_count += 1;
                i += 1;
            }
            "--tolerance" => {
                let raw = tail
                    .get(i + 1)
                    .ok_or_else(|| CliError::new("--tolerance requires a value (1..=24)"))?;
                tolerance = parse_tolerance_value(raw).map_err(CliError::new)?;
                i += 2;
            }
            "--templates" => {
                let raw = tail
                    .get(i + 1)
                    .ok_or_else(|| CliError::new("--templates requires a directory path"))?;
                if raw.is_empty() {
                    return Err(CliError::new("--templates requires a non-empty directory path"));
                }
                templates_dir = Some(PathBuf::from(raw));
                i += 2;
            }
            _ => {
                if let Some(val) = tok.strip_prefix("--tolerance=") {
                    tolerance = parse_tolerance_value(val).map_err(CliError::new)?;
                    i += 1;
                    continue;
                }
                if let Some(val) = tok.strip_prefix("--templates=") {
                    if val.is_empty() {
                        return Err(CliError::new(
                            "--templates= requires a non-empty directory path",
                        ));
                    }
                    templates_dir = Some(PathBuf::from(val));
                    i += 1;
                    continue;
                }
                match try_consume_global_flag(
                    tail,
                    &mut i,
                    &mut opts,
                    &mut tail_help,
                    &mut tail_ver,
                )? {
                    FlagStep::Consumed => {
                        if tail_help {
                            return Ok(CheckInvocation {
                                opts,
                                cmd: CheckCmd::Help {
                                    topic: Some("fmt".to_string()),
                                },
                            });
                        }
                        if tail_ver {
                            return Err(CliError::new("unexpected -V/--version with 'fmt'"));
                        }
                    }
                    FlagStep::DoubleDash => {
                        for p in &tail[i..] {
                            paths.push(PathBuf::from(p));
                        }
                        break;
                    }
                    FlagStep::NotAnOption => {
                        paths.push(PathBuf::from(tok));
                        i += 1;
                    }
                }
            }
        }
    }

    if mode_count > 1 {
        return Err(CliError::new(
            "'fmt' flags --check, --diff, and --write are mutually exclusive",
        ));
    }
    if paths.is_empty() {
        return Err(CliError::new(
            "'fmt' requires at least one file path (run 'omnicheck fmt --help')",
        ));
    }

    Ok(CheckInvocation {
        opts,
        cmd: CheckCmd::Fmt(FmtCmd {
            mode,
            tolerance,
            templates_dir,
            paths,
        }),
    })
}

/// Parses unified Track 7 chain arguments for `omnitool` (excluding `argv[0]`).
///
/// Accepts `omnicheck`/`check`/`--omnicheck`/`-c` (forwarding the tail directly into
/// [`parse_check_args`] while inheriting leading global options), `fmt`,
/// `all`/`--all`, `status`, `version`, and `help`.
///
/// # Examples
///
/// ```rust
/// use omnicheck::cli::{CheckCmd, ToolchainCmd, parse_toolchain_args};
///
/// let args = vec!["--omnicheck".into(), "status".into()];
/// match parse_toolchain_args(&args).unwrap() {
///     ToolchainCmd::Check(inv) => assert_eq!(inv.cmd, CheckCmd::Status),
///     other => panic!("unexpected cmd: {other:?}"),
/// }
/// ```
pub fn parse_toolchain_args(args: &[String]) -> Result<ToolchainCmd, CliError> {
    let mut lead_opts = GlobalOpts::default();
    let mut help_req = false;
    let mut ver_req = false;
    let mut i = 0usize;

    while i < args.len() {
        let tok = args[i].as_str();
        if tok == "--omnicheck" || tok == "-c" || tok == "omnicheck" || tok == "check" {
            let mut inv = parse_check_args(&args[i + 1..])?;
            inv.opts.merge_from(&lead_opts);
            return Ok(ToolchainCmd::Check(inv));
        }
        if tok == "fmt" {
            let mut inv = parse_check_args(&args[i..])?;
            inv.opts.merge_from(&lead_opts);
            return Ok(ToolchainCmd::Check(inv));
        }
        if tok == "--all" || tok == "all" {
            let (mut tail_opts, tail_pos, t_help, t_ver) = collect_check_tokens(&args[i + 1..])?;
            if t_help {
                return Ok(ToolchainCmd::Help);
            }
            if t_ver {
                return Err(CliError::new("unexpected -V/--version with 'all'"));
            }
            if !tail_pos.is_empty() {
                return Err(CliError::new(format!(
                    "unexpected argument '{}' for 'all'",
                    tail_pos[0]
                )));
            }
            tail_opts.merge_from(&lead_opts);
            return Ok(ToolchainCmd::ChainAll(tail_opts));
        }
        if tok == "status" {
            let (mut tail_opts, tail_pos, t_help, t_ver) = collect_check_tokens(&args[i + 1..])?;
            if t_help {
                return Ok(ToolchainCmd::Help);
            }
            if t_ver {
                return Err(CliError::new("unexpected -V/--version with 'status'"));
            }
            if !tail_pos.is_empty() {
                return Err(CliError::new(format!(
                    "unexpected argument '{}' for 'status'",
                    tail_pos[0]
                )));
            }
            tail_opts.merge_from(&lead_opts);
            return Ok(ToolchainCmd::Status(tail_opts));
        }
        if tok == "version" {
            require_no_operands(
                "version",
                &args[i + 1..]
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>(),
            )?;
            return Ok(ToolchainCmd::Version);
        }
        if tok == "help" {
            return Ok(ToolchainCmd::Help);
        }

        match try_consume_global_flag(args, &mut i, &mut lead_opts, &mut help_req, &mut ver_req)? {
            FlagStep::Consumed => {
                if help_req {
                    return Ok(ToolchainCmd::Help);
                }
                if ver_req {
                    return Ok(ToolchainCmd::Version);
                }
            }
            FlagStep::DoubleDash => {
                return Err(CliError::new(
                    "unexpected '--' without toolchain subcommand (run 'omnitool --help')",
                ));
            }
            FlagStep::NotAnOption => {
                return Err(CliError::new(format!(
                    "unknown toolchain command '{tok}' (run 'omnitool --help')"
                )));
            }
        }
    }

    if help_req {
        return Ok(ToolchainCmd::Help);
    }
    if ver_req {
        return Ok(ToolchainCmd::Version);
    }
    Err(CliError::new(
        "missing toolchain command (run 'omnitool --help')",
    ))
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Help Printers, Verdict Algebra & Report Renderers
// -----------------------------------------------------------------------------

/// Computes effective verdict promoting warnings to `-1:ROLLBACK` under `--strict`.
pub fn effective_verdict(report: &CheckReport, strict: bool) -> T4Verdict {
    let v = report.verdict();
    if v == T4Verdict::Proceed && strict && report.warning_count() > 0 {
        T4Verdict::Rollback
    } else {
        v
    }
}

/// Formats the canonical summary footer line for text diagnostics.
pub fn format_verdict_summary(label: &str, report: &CheckReport) -> String {
    format_verdict_summary_with_strict(label, report, false)
}

/// Formats the summary footer accounting for optional `--strict` warning promotion.
fn format_verdict_summary_with_strict(label: &str, report: &CheckReport, strict: bool) -> String {
    format!(
        "OMNICHECK [{label}] checked={} errors={} VERDICT: {}",
        report.items_checked,
        report.error_count(),
        effective_verdict(report, strict).as_token()
    )
}

/// Maps any [`T4Verdict`] and strict warning state cleanly onto [`ExitCode`].
pub fn verdict_to_exit_code(verdict: T4Verdict, strict: bool, warn_count: usize) -> ExitCode {
    if verdict != T4Verdict::Proceed || (strict && warn_count > 0) {
        ExitCode::from(EXIT_ROLLBACK)
    } else {
        ExitCode::from(EXIT_PROCEED)
    }
}

/// Escapes printable and control characters for valid 7-bit JSON strings.
fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_ascii_control() => {
                let code = c as u32;
                out.push_str(&format!("\\u{code:04x}"));
            }
            c => out.push(c),
        }
    }
    out
}

/// Writes general or topic-scoped `omnicheck` help cleanly to `out`.
pub fn write_check_help(topic: Option<&str>, out: &mut impl Write) {
    if let Some(sub) = topic {
        let desc = match sub {
            "status" => concat!(
                "omnicheck status: Run self-audit, rule parity check, ",
                "and print 60-col card",
            ),
            "self-audit" => "omnicheck self-audit: Run 4-section fixture, rule, and crate checks",
            "rules" => "omnicheck rules [dir]: Verify .toml == .tablet == builtin rule parity",
            "doc" => "omnicheck doc <file|dir...>: Audit AsciiDoc 5-Block, ASCII, links & CLI",
            "md" => "omnicheck md <file|dir...>: Audit Markdown 5-Block, fences & links",
            "toml" => "omnicheck toml <file|dir...>: Audit TOML 5-Block, Block 4/5 & zero-deps",
            "cmake" => "omnicheck cmake <file|dir...>: Audit CMake 5-Block, parens & live T4",
            "make" | "makefile" => concat!(
                "omnicheck make <file|dir...>: Audit GNU Makefiles (zero-tab, zero-Python, ",
                "Hub/Forwarder & block-unit prefabs)",
            ),
            "tablet" => "omnicheck tablet <file|dir...>: Audit 100-col vault & pillars",
            "frame" => "omnicheck frame <file|dir...>: Audit 80-col beam frame & W^X",
            "slate" => "omnicheck slate <file|dir...>: Audit .slate roster & zero-deps",
            "rust" => "omnicheck rust <file|dir...>: Audit Rust 5-Block, [80, 100] & docstrings",
            "c" => "omnicheck c <file|dir...>: Audit C/C++ 5-Block, guards & bedrock rules",
            "go" => "omnicheck go <file|dir...>: Audit Go 5-Block, 0-dep & pure-Go",
            "omni" => "omnicheck omni <file|dir...>: Audit .omni/.tape W^X & 5-Block spine",
            "fmt" => concat!(
                "omnicheck fmt [--check|--diff|--write] [--tolerance N] ",
                "[--templates DIR] <file|dir...>: Template-driven 143-col Option A fmt",
            ),
            "track" => "omnicheck track <track_dir>: Audit whole Track via track.toml policy",
            "seal" => concat!(
                "omnicheck seal (--study <q> [--ground] [--unclaimed|--for-kjv|--for-web] ",
                "[--with-kjv R] [--book B] [--testament OT|NT] [--cube A.P] ",
                "[--for-content S] [--group G] | --mint [--open|--close|--cross-lock [S]] ",
                "[--third R] [--bootstrap] ... | --remint <file|dir...> | ",
                "--verify <file|dir...>)",
            ),
            "version" => "omnicheck version: Print version and Rev 5 platform identity",
            "help" => "omnicheck help [subcommand]: Display CLI usage help",
            other => {
                let _ = writeln!(
                    out,
                    "No detailed help topic for '{other}'; showing full usage:\n"
                );
                ""
            }
        };
        if !desc.is_empty() {
            let _ = writeln!(out, "{desc}");
            let _ = writeln!(
                out,
                "Flags: [-v|--verbose] [-q|--quiet] [-s|--strict] [--no-tools] \
                 [-r|--rules <dir>] [-f|--format text|compact|json]"
            );
            return;
        }
    }

    let _ = writeln!(
        out,
        "{BINARY_NAME} v{BINARY_VERSION} (Track 7 Zero-Dep Rev 5 Validator)"
    );
    let _ = writeln!(
        out,
        "Usage: omnicheck [flags] <command> [paths...] [-- [literal_paths...]]"
    );
    let _ = writeln!(out, "Flags:");
    let _ = writeln!(out, "  -v, --verbose         Emit per-file [TRACE] provenance");
    let _ = writeln!(out, "  -q, --quiet           Suppress cards, [INFO], and [WARN]");
    let _ = writeln!(out, "  -s, --strict          Promote warnings to -1:ROLLBACK");
    let _ = writeln!(out, "      --no-tools        Skip asciidoctor and gcc/g++ subprocesses");
    let _ = writeln!(out, "      --block           Grade individual 1-block prefabs or WIP slices");
    let _ = writeln!(out, "      --scope <mode>    Audit scope: auto (default), whole, or block");
    let _ = writeln!(out, "  -r, --rules <dir>     Load rule pair from explicit directory");
    let _ = writeln!(out, "  -f, --format <fmt>    Render output as text, compact, or json");
    let _ = writeln!(out, "  -V, --version         Print validator version and exit");
    let _ = writeln!(out, "  -h, --help            Print usage (or subcommand help)");
    let _ = writeln!(out, "Commands:");
    let _ = writeln!(out, "  status                Self-audit, rule parity, and 60-col card");
    let _ = writeln!(out, "  self-audit            Self-audit without telemetry card");
    let _ = writeln!(out, "  rules [dir]           Verify .toml == .tablet == builtin rules");
    let _ = writeln!(out, "  doc <file|dir...>     Audit AsciiDoc docs & local links");
    let _ = writeln!(out, "  md <file|dir...>      Audit Markdown 5-Block, fences & links");
    let _ = writeln!(out, "  toml <file|dir...>    Audit TOML 5-Block & zero-deps");
    let _ = writeln!(out, "  cmake <file|dir...>   Audit CMake orchestrators & modules");
    let _ = writeln!(out, "  make <file|dir...>    Audit GNU Makefiles (Hub/Forwarder & *.mk)");
    let _ = writeln!(out, "  tablet <file|dir...>  Audit 100-col vault & pillars");
    let _ = writeln!(out, "  frame <file|dir...>   Audit 80-col beam frames & Track parity");
    let _ = writeln!(out, "  slate <file|dir...>   Audit .slate rosters & zero-deps");
    let _ = writeln!(out, "  rust <file|dir...>    Audit Rust 5-Block & docstrings");
    let _ = writeln!(out, "  c <file|dir...>       Audit C/C++ headers, sources & bedrock");
    let _ = writeln!(out, "  go <file|dir...>      Audit Go 5-Block, zero-deps & pure Go");
    let _ = writeln!(out, "  omni <file|dir...>    Audit .omni/.tape W^X & 5-Block spine");
    let _ = writeln!(out, "  fmt [mode] <file|dir> Safely format/check 143-col Option A");
    let _ = writeln!(out, "  track <track_dir>     Audit Track via track.toml policy");
    let _ = writeln!(out, "  seal <mode> [opts]    Study Scripture, mint or verify ALGO-02 seals");
}

/// Writes unified `omnitool` Track 7 toolchain usage guide to `out`.
pub fn write_toolchain_help(out: &mut impl Write) {
    let _ = writeln!(
        out,
        "{TOOLCHAIN_BINARY_NAME} v{BINARY_VERSION} (Track 7 Unified Toolchain Dispatcher)"
    );
    let _ = writeln!(out, "Usage: omnitool [flags] <command> [args...]");
    let _ = writeln!(out, "Chain Commands:");
    let _ = writeln!(
        out,
        "  omnicheck | check | --omnicheck | -c [args...]  Delegate to validator suite"
    );
    let _ = writeln!(
        out,
        "  fmt [--check|--diff|--write] <paths...>         Format/check 143-col Option A"
    );
    let _ = writeln!(
        out,
        "  status                                          Print Track 7 readiness card"
    );
    let _ = writeln!(
        out,
        "  all | --all                                     Run status + rule-parity chain"
    );
    let _ = writeln!(
        out,
        "  version | -V | --version                        Print Track 7 version info"
    );
    let _ = writeln!(
        out,
        "  help | -h | --help                              Print this usage manual"
    );
}

/// Renders `report` into `out` according to `opts.format`, `opts.verbose`, and `opts.quiet`.
fn render_report(label: &str, report: &CheckReport, opts: &GlobalOpts, out: &mut impl Write) {
    let verdict = effective_verdict(report, opts.strict);
    match opts.format {
        OutputFormat::Json => {
            let mut s = format!(
                "{{\"tool\":\"{BINARY_NAME}\",\"label\":\"{}\",\
                 \"checked\":{},\"warnings\":{},\"errors\":{},\
                 \"meta_standard\":{},\"meta_minimal\":{},\"meta_outdated\":{},\
                 \"meta_misaligned\":{},\"open_standard\":{},\"open_minimal\":{},\
                 \"open_outdated\":{},\"open_misaligned\":{},\
                 \"body_standard\":{},\"body_minimal\":{},\"body_outdated\":{},\
                 \"body_misaligned\":{},\"audit_standard\":{},\"audit_minimal\":{},\
                 \"audit_outdated\":{},\"audit_misaligned\":{},\
                 \"closing_standard\":{},\"closing_minimal\":{},\"closing_outdated\":{},\
                 \"closing_misaligned\":{},\"verdict\":\"{}\",\"issues\":[",
                escape_json_str(label),
                report.items_checked,
                report.warning_count(),
                report.error_count(),
                report.metadata_standard,
                report.metadata_minimal,
                report.metadata_outdated,
                report.metadata_misaligned,
                report.opening_standard,
                report.opening_minimal,
                report.opening_outdated,
                report.opening_misaligned,
                report.body_standard,
                report.body_minimal,
                report.body_outdated,
                report.body_misaligned,
                report.audit_standard,
                report.audit_minimal,
                report.audit_outdated,
                report.audit_misaligned,
                report.closing_standard,
                report.closing_minimal,
                report.closing_outdated,
                report.closing_misaligned,
                escape_json_str(verdict.as_token())
            );
            for (idx, issue) in report.issues.iter().enumerate() {
                if idx > 0 {
                    s.push(',');
                }
                let sev = match issue.severity {
                    Severity::Warn => "WARN",
                    Severity::Error => "ERR",
                };
                let line_str = issue
                    .line
                    .map_or_else(|| "null".to_string(), |n| n.to_string());
                s.push_str(&format!(
                    "{{\"severity\":\"{sev}\",\"file\":\"{}\",\
                     \"line\":{line_str},\"message\":\"{}\"}}",
                    escape_json_str(&issue.file.display().to_string()),
                    escape_json_str(&issue.message),
                ));
            }
            s.push(']');
            if opts.verbose {
                s.push_str(",\"traces\":[");
                for (idx, tr) in report.traces.iter().enumerate() {
                    if idx > 0 {
                        s.push(',');
                    }
                    s.push_str(&format!("\"{}\"", escape_json_str(tr)));
                }
                s.push(']');
            }
            s.push('}');
            let _ = writeln!(out, "{s}");
        }
        OutputFormat::Compact => {
            for issue in &report.issues {
                if opts.quiet && issue.severity == Severity::Warn && !opts.strict {
                    continue;
                }
                let tag = match issue.severity {
                    Severity::Warn => "WARN",
                    Severity::Error => "ERR ",
                };
                let loc = match issue.line {
                    Some(n) => format!("{}:{n}", issue.file.display()),
                    None => issue.file.display().to_string(),
                };
                let _ = writeln!(out, "[{tag}] {loc}: {}", issue.message);
            }
            let _ = writeln!(
                out,
                "[{label}] checked={} warn={} err={} verdict={}",
                report.items_checked,
                report.warning_count(),
                report.error_count(),
                verdict.as_token()
            );
        }
        OutputFormat::Text => {
            if !opts.quiet {
                for note in &report.notes {
                    let _ = writeln!(out, "[INFO] {note}");
                }
                if opts.verbose {
                    for trace in &report.traces {
                        let _ = writeln!(out, "{trace}");
                    }
                }
            }
            for issue in &report.issues {
                if opts.quiet && issue.severity == Severity::Warn && !opts.strict {
                    continue;
                }
                let tag = match issue.severity {
                    Severity::Warn => "WARN",
                    Severity::Error => "ERR ",
                };
                let loc = match issue.line {
                    Some(n) => format!("{}:{n}", issue.file.display()),
                    None => issue.file.display().to_string(),
                };
                let _ = writeln!(out, "[{tag}] {loc}: {}", issue.message);
            }
            if opts.strict && report.warning_count() > 0 && !opts.quiet {
                let _ = writeln!(
                    out,
                    "[INFO] strict mode promoted {} warning(s) to -1:ROLLBACK",
                    report.warning_count()
                );
            }
            if !opts.quiet
                && (report.metadata_standard
                    + report.metadata_minimal
                    + report.metadata_outdated
                    + report.metadata_misaligned)
                    > 0
            {
                let _ = writeln!(
                    out,
                    "[META] standard={} minimal={} outdated={} misaligned={}",
                    report.metadata_standard,
                    report.metadata_minimal,
                    report.metadata_outdated,
                    report.metadata_misaligned
                );
            }
            if !opts.quiet
                && (report.opening_standard
                    + report.opening_minimal
                    + report.opening_outdated
                    + report.opening_misaligned)
                    > 0
            {
                let _ = writeln!(
                    out,
                    "[OPEN] standard={} minimal={} outdated={} misaligned={}",
                    report.opening_standard,
                    report.opening_minimal,
                    report.opening_outdated,
                    report.opening_misaligned
                );
            }
            if !opts.quiet
                && (report.body_standard
                    + report.body_minimal
                    + report.body_outdated
                    + report.body_misaligned)
                    > 0
            {
                let _ = writeln!(
                    out,
                    "[BODY] standard={} minimal={} outdated={} misaligned={}",
                    report.body_standard,
                    report.body_minimal,
                    report.body_outdated,
                    report.body_misaligned
                );
            }
            if !opts.quiet
                && (report.audit_standard
                    + report.audit_minimal
                    + report.audit_outdated
                    + report.audit_misaligned)
                    > 0
            {
                let _ = writeln!(
                    out,
                    "[AUDIT] standard={} minimal={} outdated={} misaligned={}",
                    report.audit_standard,
                    report.audit_minimal,
                    report.audit_outdated,
                    report.audit_misaligned
                );
            }
            if !opts.quiet
                && (report.closing_standard
                    + report.closing_minimal
                    + report.closing_outdated
                    + report.closing_misaligned)
                    > 0
            {
                let _ = writeln!(
                    out,
                    "[CLOSING] standard={} minimal={} outdated={} misaligned={}",
                    report.closing_standard,
                    report.closing_minimal,
                    report.closing_outdated,
                    report.closing_misaligned
                );
            }
            let _ = writeln!(
                out,
                "{}",
                format_verdict_summary_with_strict(label, report, opts.strict)
            );
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.4: Rule Resolver & Shared Execution Engines
// -----------------------------------------------------------------------------

/// Resolves active rules from explicit `--rules`, repo `validator/rules/`, or
/// builtin Rev 5 defaults without inflating `report.items_checked`.
fn resolve_active_rules(rules_override: Option<&Path>, report: &mut CheckReport) -> RuleSet {
    let mut rule_report = CheckReport::default();
    let (rules, src) = if let Some(dir) = rules_override {
        load_ruleset_from_dir(dir, &mut rule_report)
    } else if let Some(dir) = discover_default_rules_dir() {
        load_ruleset_from_dir(&dir, &mut rule_report)
    } else {
        let r = RuleSet::builtin_rev5();
        report.push_trace("rules", Path::new("builtin"), "using compiled builtin-rev5");
        return r;
    };

    report.traces.extend(rule_report.traces);
    report.issues.extend(rule_report.issues);
    let _ = src;
    rules
}

/// Subcommand file-eligibility filter used when expanding directory bundles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BundleKind {
    Doc,
    Md,
    Toml,
    Cmake,
    Makefile,
    Tablet,
    Frame,
    Slate,
    Rust,
    C,
    Go,
    Omni,
    Fmt,
    SealVerify,
    SealRemint,
}

impl BundleKind {
    /// Returns the short CLI subcommand label for directory-bundle notes.
    fn label(self) -> &'static str {
        match self {
            Self::Doc => "doc",
            Self::Md => "md",
            Self::Toml => "toml",
            Self::Cmake => "cmake",
            Self::Makefile => "make",
            Self::Tablet => "tablet",
            Self::Frame => "frame",
            Self::Slate => "slate",
            Self::Rust => "rust",
            Self::C => "c",
            Self::Go => "go",
            Self::Omni => "omni",
            Self::Fmt => "fmt",
            Self::SealVerify => "seal-verify",
            Self::SealRemint => "seal-remint",
        }
    }

    /// Returns `true` when `path` is eligible for this subcommand inside a directory bundle.
    fn matches_path(self, path: &Path) -> bool {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        match self {
            Self::Doc => ext.eq_ignore_ascii_case("adoc"),
            Self::Md => ext.eq_ignore_ascii_case("md"),
            Self::Toml => ext.eq_ignore_ascii_case("toml"),
            Self::Cmake => {
                name.eq_ignore_ascii_case("CMakeLists.txt") || ext.eq_ignore_ascii_case("cmake")
            }
            Self::Makefile => is_makefile_bundle_path(name, ext),
            Self::Tablet => ext.eq_ignore_ascii_case("tablet"),
            Self::Frame => ext.eq_ignore_ascii_case("frame"),
            Self::Slate => ext.eq_ignore_ascii_case("slate"),
            Self::Rust => ext.eq_ignore_ascii_case("rs"),
            Self::C => is_c_bundle_ext(ext),
            Self::Go => ext.eq_ignore_ascii_case("go") || name.eq_ignore_ascii_case("go.mod"),
            Self::Omni => ext.eq_ignore_ascii_case("omni") || ext.eq_ignore_ascii_case("tape"),
            Self::Fmt => is_option_a_fmt_path(name, ext),
            Self::SealVerify => {
                is_option_a_fmt_path(name, ext)
                    || ext.eq_ignore_ascii_case("adoc")
                    || ext.eq_ignore_ascii_case("md")
            }
            Self::SealRemint => {
                if !Self::SealVerify.matches_path(path) {
                    return false;
                }
                if name.eq_ignore_ascii_case("scripture_hash_ledger.toml") {
                    return true;
                }
                fs::read(path).ok().is_some_and(|raw| {
                    let txt = String::from_utf8_lossy(&raw);
                    txt.contains("@scripture_seal") || txt.contains(":seal-head:")
                })
            }
        }
    }
}

/// Returns `true` for C/C++/ASM source and header extensions.
fn is_c_bundle_ext(ext: &str) -> bool {
    ext.eq_ignore_ascii_case("h")
        || ext.eq_ignore_ascii_case("hpp")
        || ext.eq_ignore_ascii_case("hh")
        || ext.eq_ignore_ascii_case("c")
        || ext.eq_ignore_ascii_case("cc")
        || ext.eq_ignore_ascii_case("cpp")
        || ext.eq_ignore_ascii_case("cxx")
        || ext.eq_ignore_ascii_case("s")
        || ext.eq_ignore_ascii_case("asm")
}

/// Returns `true` for GNU Makefiles (`Makefile`, `GNUmakefile`, `Makefile.*`, `*.mk`).
fn is_makefile_bundle_path(name: &str, ext: &str) -> bool {
    name == "Makefile"
        || name == "GNUmakefile"
        || name.starts_with("Makefile.")
        || ext.eq_ignore_ascii_case("mk")
}

/// Returns `true` for Option A `143+1` formattable files (including Makefiles, excluding docs).
fn is_option_a_fmt_path(name: &str, ext: &str) -> bool {
    name.eq_ignore_ascii_case("CMakeLists.txt")
        || name.eq_ignore_ascii_case("go.mod")
        || is_makefile_bundle_path(name, ext)
        || ext.eq_ignore_ascii_case("rs")
        || ext.eq_ignore_ascii_case("go")
        || is_c_bundle_ext(ext)
        || ext.eq_ignore_ascii_case("cmake")
        || ext.eq_ignore_ascii_case("toml")
        || ext.eq_ignore_ascii_case("slate")
        || ext.eq_ignore_ascii_case("frame")
        || ext.eq_ignore_ascii_case("tablet")
        || ext.eq_ignore_ascii_case("omni")
        || ext.eq_ignore_ascii_case("tape")
}

/// Returns `true` for heavy build/VCS child directories skipped during recursive bundle walks.
fn skip_bundle_child_dir(name: &str) -> bool {
    matches!(name, ".git" | "target" | "node_modules" | ".asciidoctor")
}

/// Recursively collects regular files inside `dir` in deterministic lexicographical order.
fn collect_bundle_files_sorted(dir: &Path, out: &mut Vec<PathBuf>, report: &mut CheckReport) {
    let entries = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) => {
            report.push_error(dir, None, format!("Failed to read directory: {e}"));
            return;
        }
    };
    let mut children: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        children.push((name, entry.path()));
    }
    children.sort_by(|a, b| a.0.cmp(&b.0));

    for (name, path) in children {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let ft = meta.file_type();
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            if !skip_bundle_child_dir(&name) {
                collect_bundle_files_sorted(&path, out, report);
            }
        } else if ft.is_file() {
            out.push(path);
        }
    }
}

/// Formats relative bundle paths concisely (showing up to 16 entries inline).
fn format_bundle_rel_list(root: &Path, items: &[PathBuf]) -> String {
    const MAX_INLINE: usize = 16;
    let mut parts: Vec<String> = Vec::new();
    for p in items.iter().take(MAX_INLINE) {
        let rel = p.strip_prefix(root).unwrap_or(p);
        parts.push(rel.display().to_string());
    }
    if items.len() > MAX_INLINE {
        parts.push(format!("... (+{} more)", items.len() - MAX_INLINE));
    }
    parts.join(", ")
}

/// Expands any directory in `paths` into sorted auditable files while reporting skipped files.
fn expand_path_bundles(
    paths: &[PathBuf],
    kind: BundleKind,
    report: &mut CheckReport,
) -> Vec<PathBuf> {
    let mut expanded = Vec::new();
    let label = kind.label();

    for p in paths {
        if !p.is_dir() {
            expanded.push(p.clone());
            continue;
        }
        let mut all_files = Vec::new();
        collect_bundle_files_sorted(p, &mut all_files, report);

        let mut auditable = Vec::new();
        let mut skipped = Vec::new();
        for f in all_files {
            if kind.matches_path(&f) {
                auditable.push(f);
            } else {
                skipped.push(f);
            }
        }
        if kind == BundleKind::SealRemint {
            auditable.sort_by_key(|f| {
                f.file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case("scripture_hash_ledger.toml"))
            });
        }

        if auditable.is_empty() {
            report.notes.push(format!(
                "bundle {} [{label}]: can audit 0 file(s)",
                p.display()
            ));
        } else {
            report.notes.push(format!(
                "bundle {} [{label}]: can audit {} file(s): {}",
                p.display(),
                auditable.len(),
                format_bundle_rel_list(p, &auditable)
            ));
        }
        if skipped.is_empty() {
            report.notes.push(format!(
                "bundle {} [{label}]: cannot audit 0 file(s)",
                p.display()
            ));
        } else {
            report.notes.push(format!(
                "bundle {} [{label}]: cannot audit {} file(s): {}",
                p.display(),
                skipped.len(),
                format_bundle_rel_list(p, &skipped)
            ));
        }

        for f in &auditable {
            report.push_trace("bundle-audit", f, format!("eligible for {label}"));
        }
        for f in &skipped {
            report.push_trace("bundle-skip", f, format!("unsupported for {label}"));
        }

        if auditable.is_empty() {
            report.push_error(
                p,
                None,
                format!(
                    "Directory bundle contains 0 files auditable by '{label}' ({} skipped)",
                    skipped.len()
                ),
            );
        } else {
            expanded.extend(auditable);
        }
    }
    expanded
}

/// Reads each path or directory bundle in `paths` and dispatches one shared `audit_fn` callback.
fn audit_file_list(
    paths: &[PathBuf],
    kind: BundleKind,
    rules: &RuleSet,
    report: &mut CheckReport,
    mut audit_fn: impl FnMut(&Path, &[u8], &RuleSet, &mut CheckReport),
) {
    let resolved = expand_path_bundles(paths, kind, report);
    for p in &resolved {
        match fs::read(p) {
            Ok(bytes) => audit_fn(p, &bytes, rules, report),
            Err(e) => report.push_error(p, None, format!("Failed to read file: {e}")),
        }
    }
}

/// Executes a parsed [`CheckInvocation`] cleanly against arbitrary `Write` sinks.
pub fn run_check_invocation(
    inv: &CheckInvocation,
    out: &mut impl Write,
    _err: &mut impl Write,
) -> ExitCode {
    let mut report = CheckReport::default();
    let label: &'static str;

    match &inv.cmd {
        CheckCmd::Help { topic } => {
            write_check_help(topic.as_deref(), out);
            return ExitCode::from(EXIT_PROCEED);
        }
        CheckCmd::Version => {
            let _ = writeln!(out, "{BINARY_NAME} v{BINARY_VERSION} ({CRATE_STANDARD})");
            return ExitCode::from(EXIT_PROCEED);
        }
        CheckCmd::Status => {
            report = run_self_audit();
            if inv.opts.format == OutputFormat::Text && !inv.opts.quiet {
                let _ = writeln!(out, "{}", execute_omnicheck_dump_card(&report));
            }
            label = "status";
        }
        CheckCmd::SelfAudit => {
            report = run_self_audit();
            label = "self-audit";
        }
        CheckCmd::Rules { dir } => {
            let target_dir = dir
                .clone()
                .or_else(|| inv.opts.rules_dir.clone())
                .or_else(discover_default_rules_dir);
            if let Some(d) = target_dir {
                let (loaded, src) = load_ruleset_from_dir(&d, &mut report);
                if inv.opts.format == OutputFormat::Text && !inv.opts.quiet {
                    let _ = writeln!(
                        out,
                        "Active RuleSet [{}]: banner={} line={} vault={} pillar={} spine={} \
                         open_chambers={} body_archetypes={} audit_keys={} closing_keys={}",
                        src.describe(),
                        loaded.banner_cols,
                        loaded.max_line_cols,
                        loaded.tablet_vault_cols,
                        loaded.tablet_pillar_col,
                        loaded.tape_spine.len(),
                        loaded.open_standard_chambers.len(),
                        loaded.body_archetypes.len(),
                        loaded.audit_contract_keys.len(),
                        loaded.closing_contract_keys.len()
                    );
                }
            } else {
                let _fallback = RuleSource::BuiltinRev5;
                report.notes.push(
                    "No validator/rules directory discovered; using builtin-rev5 defaults"
                        .to_string(),
                );
            }
            label = "rules";
        }
        CheckCmd::Doc { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            let run_cli = !inv.opts.no_tools;
            audit_file_list(
                paths,
                BundleKind::Doc,
                &rules,
                &mut report,
                |path, raw, rl, r| {
                    audit_adoc_content_with_rules(path, raw, run_cli, rl, r);
                },
            );
            label = "doc";
        }
        CheckCmd::Md { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(
                paths,
                BundleKind::Md,
                &rules,
                &mut report,
                |path, raw, rl, r| {
                    audit_md_content_with_rules(path, raw, rl, r);
                },
            );
            label = "md";
        }
        CheckCmd::Toml { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::Toml,
                &rules,
                &mut report,
                |path, raw, rl, r| audit_toml_content_scoped(path, raw, rl, scope, r),
            );
            label = "toml";
        }
        CheckCmd::Cmake { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::Cmake,
                &rules,
                &mut report,
                |path, raw, rl, r| audit_cmake_content_scoped(path, raw, rl, scope, r),
            );
            label = "cmake";
        }
        CheckCmd::Make { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::Makefile,
                &rules,
                &mut report,
                |path, raw, rl, r| audit_makefile_content_scoped(path, raw, rl, scope, r),
            );
            label = "make";
        }
        CheckCmd::Tablet { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::Tablet,
                &rules,
                &mut report,
                |path, raw, rl, r| audit_tablet_with_pair_scoped(path, raw, rl, scope, r),
            );
            label = "tablet";
        }
        CheckCmd::Frame { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::Frame,
                &rules,
                &mut report,
                |path, raw, rl, r| audit_frame_with_pair_scoped(path, raw, rl, scope, r),
            );
            label = "frame";
        }
        CheckCmd::Slate { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::Slate,
                &rules,
                &mut report,
                |path, raw, rl, r| audit_slate_with_pair_scoped(path, raw, rl, scope, r),
            );
            label = "slate";
        }
        CheckCmd::Rust { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(
                paths,
                BundleKind::Rust,
                &rules,
                &mut report,
                audit_rust_content_with_rules,
            );
            label = "rust";
        }
        CheckCmd::C { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::C,
                &rules,
                &mut report,
                |path, raw, rl, r| audit_c_content_scoped(path, raw, rl, scope, r),
            );
            label = "c";
        }
        CheckCmd::Go { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(
                paths,
                BundleKind::Go,
                &rules,
                &mut report,
                audit_go_content_with_rules,
            );
            label = "go";
        }
        CheckCmd::Omni { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(
                paths,
                BundleKind::Omni,
                &rules,
                &mut report,
                audit_omni_tape_content_with_rules,
            );
            label = "omni";
        }
        CheckCmd::Track { dir } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_track_dir_with_options(dir, &rules, !inv.opts.no_tools, &mut report);
            label = "track";
        }
        CheckCmd::Fmt(fcmd) => {
            let loaded = match fcmd.templates_dir.as_deref() {
                Some(dir) => FmtTemplateSet::load_from_dir(dir),
                None => FmtTemplateSet::load_default(),
            };
            match loaded {
                Ok(templates) => {
                    report.push_trace(
                        "fmt-templates",
                        Path::new("templates"),
                        format!(
                            "rust={} c={} c_sub_orch={} go={} toml={} toml_cargo={} \
                             toml_cargo_cfg={} cmake={} cmake_mod={} frame={} slate={} \
                             tablet={} make={} make_fwd={} target={} cols pillar={}",
                            templates.rust.source.describe(),
                            templates.c.source.describe(),
                            templates.c_sub_orchestrator.source.describe(),
                            templates.go.source.describe(),
                            templates.toml.source.describe(),
                            templates.toml_cargo.source.describe(),
                            templates.toml_cargo_config.source.describe(),
                            templates.cmake.source.describe(),
                            templates.cmake_module.source.describe(),
                            templates.frame.source.describe(),
                            templates.slate.source.describe(),
                            templates.tablet.source.describe(),
                            templates.makefile.source.describe(),
                            templates.makefile_forwarder.source.describe(),
                            templates.rust.target_cols,
                            templates.rust.pillar_idx,
                        ),
                    );
                    let resolved =
                        expand_path_bundles(&fcmd.paths, BundleKind::Fmt, &mut report);
                    for p in &resolved {
                        format_option_a_file_with_templates(
                            p,
                            fcmd.mode,
                            fcmd.tolerance,
                            &templates,
                            &mut report,
                            out,
                        );
                    }
                }
                Err(e) => {
                    let src = fcmd
                        .templates_dir
                        .as_deref()
                        .unwrap_or_else(|| Path::new("templates"));
                    report.push_error(src, None, e);
                }
            }
            label = "fmt";
        }
        CheckCmd::Seal(scmd) => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            execute_seal_command(scmd, &rules, &inv.opts, &mut report, out);
            label = "seal";
        }
    }

    render_report(label, &report, &inv.opts, out);
    verdict_to_exit_code(
        report.verdict(),
        inv.opts.strict,
        report.warning_count(),
    )
}

/// Executes a parsed [`ToolchainCmd`] for the unified `omnitool` chain.
pub fn run_toolchain_invocation(
    cmd: &ToolchainCmd,
    out: &mut impl Write,
    err: &mut impl Write,
) -> ExitCode {
    match cmd {
        ToolchainCmd::Check(inv) => run_check_invocation(inv, out, err),
        ToolchainCmd::Status(opts) => run_check_invocation(
            &CheckInvocation {
                opts: opts.clone(),
                cmd: CheckCmd::Status,
            },
            out,
            err,
        ),
        ToolchainCmd::ChainAll(opts) => {
            let status_code = run_check_invocation(
                &CheckInvocation {
                    opts: opts.clone(),
                    cmd: CheckCmd::Status,
                },
                out,
                err,
            );
            if status_code != ExitCode::from(EXIT_PROCEED) {
                return status_code;
            }
            let rules_code = run_check_invocation(
                &CheckInvocation {
                    opts: opts.clone(),
                    cmd: CheckCmd::Rules {
                        dir: opts.rules_dir.clone(),
                    },
                },
                out,
                err,
            );
            if opts.format == OutputFormat::Text && !opts.quiet {
                let verdict_str = if rules_code == ExitCode::from(EXIT_PROCEED) {
                    "+1:PROCEED"
                } else {
                    "-1:ROLLBACK"
                };
                let _ = writeln!(out, "OMNITOOL [chain-all] gates=2 VERDICT: {verdict_str}");
            }
            rules_code
        }
        ToolchainCmd::Version => {
            let _ = write!(out, "{TOOLCHAIN_BINARY_NAME} v{BINARY_VERSION} ");
            let _ = writeln!(out, "(Track 7 Unified Chain | {CRATE_STANDARD})");
            ExitCode::from(EXIT_PROCEED)
        }
        ToolchainCmd::Help => {
            write_toolchain_help(out);
            ExitCode::from(EXIT_PROCEED)
        }
    }
}

/// Resolves the live workspace path for `file_path` relative to CWD or `ledger_path`.
fn resolve_mint_target_path(file_path: &str, ledger_path: &Path) -> Option<PathBuf> {
    let raw = Path::new(file_path);
    if raw.is_file() {
        return Some(raw.to_path_buf());
    }
    let abs_lp = if ledger_path.is_absolute() {
        ledger_path.to_path_buf()
    } else if let Ok(cwd) = std::env::current_dir() {
        cwd.join(ledger_path)
    } else {
        ledger_path.to_path_buf()
    };
    let cwd_opt = std::env::current_dir().ok();
    let mut starts: Vec<PathBuf> = vec![abs_lp];
    if let Some(cwd) = cwd_opt {
        starts.push(cwd);
    }
    let stripped_repo = file_path.strip_prefix("omnicode/");
    for start in &starts {
        for anc in start.ancestors().take(7) {
            let direct = anc.join(file_path);
            if direct.is_file() {
                return Some(direct);
            }
            let nested = anc.join("omnicode").join(file_path);
            if nested.is_file() {
                return Some(nested);
            }
            if let Some(rel) = stripped_repo {
                let trimmed = anc.join(rel);
                if trimmed.is_file() {
                    return Some(trimmed);
                }
            }
        }
    }
    None
}

/// Evaluates `target` against Rev 5 Block 1..5 contracts and Option A templates
/// before `seal --mint` issues a hardened V2 seal, blocking misaligned code cleanly.
#[allow(clippy::too_many_arguments)]
fn evaluate_file_before_mint(
    target: &Path,
    kind: crate::auditors::metadata::MetadataFileKind,
    raw: &[u8],
    file_id: &str,
    group_tag: &str,
    kjv_ref: &str,
    web_ref: &str,
    principle: &str,
    rules: &RuleSet,
    report: &mut CheckReport,
) -> Result<String, ()> {
    use crate::auditors::audit::audit_audit_with_rules;
    use crate::auditors::body::audit_body_with_rules;
    use crate::auditors::closing::audit_closing_with_rules;
    use crate::auditors::metadata::{MetadataFileKind, extract_metadata_with_rules};
    use crate::auditors::opening::audit_opening_with_rules;
    use crate::core::{
        OpeningTier, audit_common_hygiene_with_rules, is_open_border_beam, is_sovereign_vault_line,
    };
    use crate::fmt::{FmtTier, TemplatePosture, format_option_a_content_for_path};
    use crate::{AuditTier, BodyTier, ClosingTier};

    let mut eval_rep = CheckReport::default();
    let check_100_col = kind != MetadataFileKind::Adoc;
    let Some(text) =
        audit_common_hygiene_with_rules(target, raw, check_100_col, rules, &mut eval_rep)
    else {
        for iss in eval_rep.issues {
            report.push_error(target, iss.line, iss.message);
        }
        return Err(());
    };

    let meta = extract_metadata_with_rules(&text, kind, rules);
    for (line_no, msg) in &meta.vault_geometry_errors {
        eval_rep.push_error(target, Some(*line_no), msg.clone());
    }
    for (line_no, tag) in &meta.empty_tags {
        eval_rep.push_error(
            target,
            Some(*line_no),
            format!("Empty metadata tag '@{tag}'"),
        );
    }
    if !meta.has_block1_banner || !meta.has_block5_banner {
        eval_rep.push_error(
            target,
            None,
            "Mint evaluation requires BLOCK 1 and BLOCK 5 banners",
        );
    }
    let norm_eq = |a: &str, b: &str| -> bool {
        a.split_whitespace().collect::<Vec<_>>() == b.split_whitespace().collect::<Vec<_>>()
    };
    for (tag, expected) in [
        ("id", file_id),
        ("scripture_kjv", kjv_ref),
        ("scripture_web", web_ref),
        ("principle", principle),
    ] {
        if let Some(found) = meta.tags.get(tag)
            && !found.starts_with('<')
            && !norm_eq(found, expected)
        {
            eval_rep.push_error(
                target,
                None,
                format!("Block 1 @{tag} '{found}' mismatches mint flag '{expected}'"),
            );
        }
    }
    if let Some(ref f_grp) = meta.group
        && !f_grp.starts_with('<')
        && !norm_eq(f_grp, group_tag)
    {
        eval_rep.push_error(
            target,
            None,
            format!("Block 1 @group '{f_grp}' mismatches mint --group '{group_tag}'"),
        );
    }

    let o = audit_opening_with_rules(target, &text, kind, rules, &mut eval_rep);
    let b = audit_body_with_rules(target, &text, kind, rules, &mut eval_rep);
    let q = audit_audit_with_rules(target, &text, kind, rules, &mut eval_rep);
    let cl = audit_closing_with_rules(target, &text, kind, rules, &mut eval_rep);
    if matches!(o.tier, OpeningTier::Misaligned)
        || matches!(b.tier, BodyTier::Misaligned)
        || matches!(q.tier, AuditTier::Misaligned)
        || matches!(cl.tier, ClosingTier::Misaligned)
    {
        eval_rep.push_error(
            target,
            None,
            "Block 2..5 evaluation reported NULL:ERROR / Misaligned state",
        );
    }

    let mut template_summary = String::new();
    match kind {
        MetadataFileKind::Rust
        | MetadataFileKind::C
        | MetadataFileKind::Go
        | MetadataFileKind::Toml
        | MetadataFileKind::Cmake
        | MetadataFileKind::Makefile
        | MetadataFileKind::Slate
        | MetadataFileKind::Frame
        | MetadataFileKind::Tablet => match FmtTemplateSet::load_default() {
            Ok(tpls) => {
                let profile = tpls.profile_for_path_and_text(target, &text);
                let res = format_option_a_content_for_path(
                    target,
                    &text,
                    DEFAULT_FMT_TOLERANCE,
                    profile,
                );
                let lines: Vec<&str> = text.lines().collect();
                if matches!(res.alignment.posture, TemplatePosture::UntemplatedRaw) {
                    eval_rep.push_error(
                        target,
                        None,
                        "Template alignment UntemplatedRaw: frame file before minting",
                    );
                }
                if res.crlf_normalized > 0 {
                    let crlf = res.crlf_normalized;
                    eval_rep.push_error(
                        target,
                        None,
                        format!("{crlf} CRLF line ending(s) must be LF before mint"),
                    );
                }
                for d in &res.diffs {
                    eval_rep.push_error(
                        target,
                        Some(d.line),
                        format!(
                            "Option A spacing drift ({} -> {} cols); run fmt --write first",
                            d.before.len(),
                            d.after.len()
                        ),
                    );
                }
                for diag in &res.diagnostics {
                    let on_migratable_seal = diag.tier == FmtTier::Tier3Locked
                        && lines.get(diag.line.saturating_sub(1)).is_some_and(|l| {
                            l.is_ascii()
                                && (l.contains("@scripture_seal")
                                    || l.contains("@scripture_web_echo")
                                    || l.contains("@scripture_third_key"))
                        });
                    if diag.tier == FmtTier::Tier2ReportOnly
                        || (diag.tier == FmtTier::Tier3Locked && !on_migratable_seal)
                    {
                        eval_rep.push_error(
                            target,
                            Some(diag.line),
                            format!("{}: {}", diag.tier, diag.message),
                        );
                    }
                }
                template_summary = format!(
                    "posture={} align={}% geom={}%",
                    res.alignment.posture.as_str(),
                    res.alignment.alignment_pct,
                    res.alignment.geometry_pct
                );
            }
            Err(e) => eval_rep.push_error(target, None, format!("Template load error: {e}")),
        },
        MetadataFileKind::Adoc => {
            let eff_adoc_max = crate::core::effective_adoc_max_line_cols(&text, rules);
            let mut in_comment = false;
            let mut in_listing = false;
            for (idx, line) in text.lines().enumerate() {
                let lno = idx + 1;
                let tr = line.trim();
                if tr == "////" && !in_listing {
                    in_comment = !in_comment;
                    continue;
                }
                if tr == "----" && !in_comment {
                    in_listing = !in_listing;
                    continue;
                }
                let ok_framed = is_sovereign_vault_line(line, rules.vault_cols)
                    || is_open_border_beam(line, rules.adoc_ceiling_cols);
                if !in_listing && !ok_framed && line.len() > eff_adoc_max {
                    eval_rep.push_error(
                        target,
                        Some(lno),
                        format!("AsciiDoc line {} > {eff_adoc_max} cols", line.len()),
                    );
                }
            }
            if in_comment || in_listing {
                eval_rep.push_error(target, None, "Unclosed AsciiDoc //// or ---- delimiter");
            }
            template_summary = format!(
                "adoc open={} body={} audit={} closing={}",
                o.tier.as_token(),
                b.tier.as_token(),
                q.tier.as_token(),
                cl.tier.as_token()
            );
        }
        MetadataFileKind::Md | MetadataFileKind::OmniTape => {
            template_summary = format!(
                "blocks open={} body={} audit={} closing={}",
                o.tier.as_token(),
                b.tier.as_token(),
                q.tier.as_token(),
                cl.tier.as_token()
            );
        }
    }

    if eval_rep.error_count() > 0 {
        for iss in eval_rep.issues {
            report.push_error(target, iss.line, iss.message);
        }
        return Err(());
    }
    Ok(template_summary)
}

struct MintWitnessTriad<'a> {
    kjv: crate::scripture::LoadedWitness,
    web: crate::scripture::LoadedWitness,
    third: crate::scripture::ThirdKeyWitness,
    third_text: String,
    _marker: std::marker::PhantomData<&'a ()>,
}

/// Loads KJV/WEB witnesses and derives the v0.2.0 3-regime 3rd key witness.
#[allow(clippy::too_many_arguments)]
fn load_mint_witness_triad<'a>(
    sc_root: &Path,
    kjv_ref: &str,
    web_ref: &str,
    file_id: &str,
    group_tag: &str,
    principle: &str,
    seal_mode: crate::scripture::SealMode,
    ledger: Option<&crate::scripture::ScriptureLedger>,
    explicit_third: Option<&str>,
    report: &mut CheckReport,
) -> Option<MintWitnessTriad<'a>> {
    use crate::scripture::{
        derive_third_key_for_ledger, load_third_key_text, load_witness_from_store,
        validate_distinct_witness_refs,
    };

    if let Err(e) = validate_distinct_witness_refs(kjv_ref, web_ref) {
        report.push_error(Path::new("scripture"), None, e);
        return None;
    }
    let kjv = match load_witness_from_store(sc_root, "KJV", kjv_ref) {
        Ok(w) => w,
        Err(e) => {
            report.push_error(Path::new("scripture/KJV"), None, e);
            return None;
        }
    };
    let web = match load_witness_from_store(sc_root, "WEB", web_ref) {
        Ok(w) => w,
        Err(e) => {
            report.push_error(Path::new("scripture/WEB"), None, e);
            return None;
        }
    };
    let third = match derive_third_key_for_ledger(
        sc_root,
        &kjv,
        &web,
        file_id,
        group_tag,
        principle,
        seal_mode,
        ledger,
        explicit_third,
    ) {
        Ok(t) => t,
        Err(e) => {
            report.push_error(Path::new("scripture"), None, e);
            return None;
        }
    };
    let third_text = match load_third_key_text(sc_root, &third) {
        Ok(t) => t,
        Err(e) => {
            report.push_error(Path::new("scripture"), None, e);
            return None;
        }
    };
    Some(MintWitnessTriad {
        kjv,
        web,
        third,
        third_text,
        _marker: std::marker::PhantomData,
    })
}

/// Replaces one `@scripture_seal OMNI-SEAL-V*` token on a single formatted line.
fn replace_scripture_seal_token(line: &str, new_seal: &str) -> Option<String> {
    let idx = line.find("@scripture_seal ")?;
    let after_tag = &line[idx + "@scripture_seal ".len()..];
    let ws_skip = after_tag.len() - after_tag.trim_start().len();
    let tok_start = idx + "@scripture_seal ".len() + ws_skip;
    let rest = &line[tok_start..];
    if !rest.starts_with("OMNI-SEAL-V") {
        return None;
    }
    let tok_len = rest
        .find(|c: char| c.is_ascii_whitespace())
        .unwrap_or(rest.len());
    let old_tok = &rest[..tok_len];
    let mut rebuilt = String::with_capacity(line.len() + new_seal.len());
    rebuilt.push_str(&line[..tok_start]);
    rebuilt.push_str(new_seal);
    let tail = &rest[tok_len..];
    if let Some(col) = tail.find(": ||")
        && old_tok.len() != new_seal.len()
    {
        let diff = new_seal.len() as isize - old_tok.len() as isize;
        let spaces = col.saturating_sub(usize::try_from(diff.max(0)).unwrap_or(0));
        let extra = usize::try_from((-diff).max(0)).unwrap_or(0);
        rebuilt.push_str(&" ".repeat(spaces + extra));
        rebuilt.push_str(&tail[col..]);
    } else {
        rebuilt.push_str(tail);
    }
    Some(rebuilt)
}

/// Rewrites Block 1 `@scripture_seal` (or split `:seal-head:`/`:seal-body:`) in-place
/// while preserving exact frame or 100-col open-border geometry.
fn replace_scripture_seal_in_place(text: &str, new_seal: &str) -> Option<String> {
    if text.lines().any(|l| l.trim_start().starts_with(":seal-head:"))
        && text.lines().any(|l| l.trim_start().starts_with(":seal-body:"))
        && let Some((head, body)) = new_seal.rsplit_once(':')
    {
        let mut saw_head = false;
        let mut saw_body = false;
        let mut lines: Vec<String> = Vec::new();
        for line in text.split('\n') {
            if !saw_head && line.trim_start().starts_with(":seal-head:") {
                lines.push(format!(":seal-head: {head}"));
                saw_head = true;
            } else if !saw_body && line.trim_start().starts_with(":seal-body:") {
                lines.push(format!(":seal-body: {body}"));
                saw_body = true;
            } else {
                lines.push(line.to_string());
            }
        }
        return (saw_head && saw_body).then(|| lines.join("\n"));
    }
    let mut replaced = false;
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if !replaced && let Some(next_line) = replace_scripture_seal_token(line, new_seal) {
            lines.push(next_line);
            replaced = true;
        } else {
            lines.push(line.to_string());
        }
    }
    replaced.then(|| lines.join("\n"))
}

/// Executes `omnicheck seal` study, mint, remint, or cryptographic verify workflow.
fn execute_seal_command(
    scmd: &SealCmd,
    rules: &RuleSet,
    opts: &GlobalOpts,
    report: &mut CheckReport,
    out: &mut impl Write,
) {
    use crate::auditors::metadata::{
        MetadataFileKind, audit_metadata_with_rules, extract_metadata_with_rules,
    };
    use crate::auditors::opening::audit_opening_with_rules;
    use crate::scripture::{
        SEAL_MATURITY, SealMode, ScriptureLedger, SealVersion, StudyOptions,
        compute_file_shape_digest, detect_seal_version, discover_default_ledger_path,
        discover_scripture_root, extract_declared_third_ref, ground_concept_in_scripture,
        study_scripture_with_options, validate_distinct_witness_refs,
    };

    let resolve_ledger_path = |explicit: Option<&PathBuf>| -> PathBuf {
        if let Some(p) = explicit {
            return p.clone();
        }
        if let Some(found) = discover_default_ledger_path() {
            return found;
        }
        if let Some(rdir) = discover_default_rules_dir()
            && let Some(val_root) = rdir.parent()
        {
            return val_root.join("ledger").join("scripture_hash_ledger.toml");
        }
        PathBuf::from("validator/ledger/scripture_hash_ledger.toml")
    };

    match scmd {
        SealCmd::Study {
            query,
            limit,
            ledger_path,
            unclaimed_only,
            for_kjv,
            for_web,
            with_kjv,
            ground,
            book_filter,
            testament_filter,
            cube_filter,
            content_seed,
            group_affinity,
        } => {
            report.items_checked += 1;
            let Some(sc_root) = discover_scripture_root() else {
                report.push_error(
                    Path::new("scripture"),
                    None,
                    "Track 3 bedrock/scripture (or legacy Track 4) store not found",
                );
                return;
            };
            let lp = resolve_ledger_path(ledger_path.as_ref());
            let ledger = fs::read(&lp)
                .ok()
                .and_then(|b| ScriptureLedger::from_toml_bytes(&b).ok());
            let study_opts = StudyOptions {
                limit: *limit,
                unclaimed_only: *unclaimed_only,
                for_kjv: *for_kjv,
                for_web: *for_web,
                with_kjv: with_kjv.clone(),
                book_filter: book_filter.clone(),
                testament_filter: testament_filter.clone(),
                cube_filter: *cube_filter,
                content_seed: content_seed.clone(),
                group_affinity: group_affinity.clone(),
            };
            if *ground {
                match ground_concept_in_scripture(&sc_root, query, &study_opts, ledger.as_ref()) {
                    Ok(counsel) => {
                        if opts.format == OutputFormat::Text && !opts.quiet {
                            let _ = writeln!(
                                out,
                                "SCRIPTURE GROUNDING COUNSEL [posture={} books={} hits={}]",
                                counsel.posture.as_token(),
                                counsel.distinct_books,
                                counsel.hits.len()
                            );
                            let _ = writeln!(out, "  query     : {}", counsel.query);
                            if !counsel.bridge_terms.is_empty() {
                                let _ = writeln!(
                                    out,
                                    "  seed_map  : {}",
                                    counsel.bridge_terms.join(", ")
                                );
                            }
                            if !counsel.pmi_terms.is_empty() {
                                let _ = writeln!(
                                    out,
                                    "  pmi_terms : {}",
                                    counsel.pmi_terms.join(", ")
                                );
                            }
                            if !counsel.learned_terms.is_empty() {
                                let _ = writeln!(
                                    out,
                                    "  learned   : {}",
                                    counsel.learned_terms.join(", ")
                                );
                            }
                            let _ = writeln!(out, "  counsel   : {}", counsel.guidance);
                            if let Some(ref k) = counsel.recommended_kjv {
                                let _ = writeln!(
                                    out,
                                    "  anchor 0  : {} [{}] | \"{}\"",
                                    k.reference,
                                    k.role.display_tag(),
                                    k.kjv_text
                                );
                            }
                            if let Some(ref w) = counsel.recommended_web {
                                let _ = writeln!(
                                    out,
                                    "  light +1  : {} [{}] | \"{}\"",
                                    w.reference,
                                    w.role.display_tag(),
                                    w.web_text
                                );
                            }
                            for h in &counsel.hits {
                                let _ = writeln!(
                                    out,
                                    "  [{}] {} | {} [A{}.P{}] (score={} ord={} {})",
                                    h.role.display_tag(),
                                    h.reference,
                                    h.coord,
                                    h.anchor,
                                    h.cube_pos,
                                    h.score,
                                    h.ordinal,
                                    h.testament
                                );
                                let _ = writeln!(out, "    KJV: {}", h.kjv_text);
                                let _ = writeln!(out, "    WEB: {}", h.web_text);
                            }
                        }
                        report.push_trace(
                            "study-ground",
                            &sc_root,
                            format!(
                                "posture={} hits={} for '{query}'",
                                counsel.posture.as_token(),
                                counsel.hits.len()
                            ),
                        );
                    }
                    Err(e) => report.push_error(Path::new("scripture"), None, e),
                }
            } else {
                match study_scripture_with_options(&sc_root, query, &study_opts, ledger.as_ref()) {
                    Ok(hits) => {
                        if opts.format == OutputFormat::Text && !opts.quiet {
                            let _ = writeln!(
                                out,
                                "SCRIPTURE STUDY [query='{}' hits={}]",
                                query,
                                hits.len()
                            );
                            for h in &hits {
                                let _ = writeln!(
                                    out,
                                    "  [{}] {} | {} [A{}.P{}] (score={} ord={} {})",
                                    h.role.display_tag(),
                                    h.reference,
                                    h.coord,
                                    h.anchor,
                                    h.cube_pos,
                                    h.score,
                                    h.ordinal,
                                    h.testament
                                );
                                let _ = writeln!(out, "    KJV: {}", h.kjv_text);
                                let _ = writeln!(out, "    WEB: {}", h.web_text);
                                let _ = writeln!(
                                    out,
                                    "    KJV_TXT: {} | WEB_TXT: {}",
                                    h.kjv_txt_path.display(),
                                    h.web_txt_path.display()
                                );
                            }
                        }
                        report.push_trace(
                            "study",
                            &sc_root,
                            format!("{} hit(s) for '{query}'", hits.len()),
                        );
                    }
                    Err(e) => report.push_error(Path::new("scripture"), None, e),
                }
            }
        }
        SealCmd::Mint {
            file_id,
            file_path,
            group_tag,
            kjv_ref,
            web_ref,
            principle,
            seal_mode,
            explicit_third,
            bootstrap,
            ledger_path,
        } => {
            report.items_checked += 1;
            if let Err(e) = validate_distinct_witness_refs(kjv_ref, web_ref) {
                report.push_error(Path::new("scripture"), None, e);
                return;
            }
            let Some(sc_root) = discover_scripture_root() else {
                report.push_error(
                    Path::new("scripture"),
                    None,
                    "Track 3 bedrock/scripture (or legacy Track 4) store not found for minting",
                );
                return;
            };
            let lp = resolve_ledger_path(ledger_path.as_ref());
            let kind = MetadataFileKind::from_path(Path::new(file_path));

            let (shape_digest, t4_mint, eval_note) = if *bootstrap {
                (
                    compute_file_shape_digest(kind.shape_tag(), None),
                    "0:AWAIT",
                    "bootstrap (0:AWAIT pre-file)".to_string(),
                )
            } else {
                let Some(target) = resolve_mint_target_path(file_path, &lp) else {
                    report.push_error(
                        Path::new(file_path),
                        None,
                        format!(
                            "Target file '{file_path}' not found on disk (pass --bootstrap for \
                             pre-creation mint)"
                        ),
                    );
                    return;
                };
                let raw = match fs::read(&target) {
                    Ok(b) => b,
                    Err(e) => {
                        report.push_error(&target, None, format!("Failed to read target: {e}"));
                        return;
                    }
                };
                let Ok(summary) = evaluate_file_before_mint(
                    &target,
                    kind,
                    &raw,
                    file_id,
                    group_tag,
                    kjv_ref,
                    web_ref,
                    principle,
                    rules,
                    report,
                ) else {
                    return;
                };
                let text = String::from_utf8_lossy(&raw);
                (
                    compute_file_shape_digest(kind.shape_tag(), Some(&text)),
                    "+1:PROCEED",
                    format!("ALIGNED (+1:PROCEED | {summary})"),
                )
            };

            let mut ledger = if lp.is_file() {
                match fs::read(&lp).and_then(|b| {
                    ScriptureLedger::from_toml_bytes(&b).map_err(std::io::Error::other)
                }) {
                    Ok(l) => l,
                    Err(e) => {
                        report.push_error(&lp, None, format!("Failed to load ledger: {e}"));
                        return;
                    }
                }
            } else {
                ScriptureLedger::empty()
            };

            let Some(triad) = load_mint_witness_triad(
                &sc_root,
                kjv_ref,
                web_ref,
                file_id,
                group_tag,
                principle,
                *seal_mode,
                Some(&ledger),
                explicit_third.as_deref(),
                report,
            ) else {
                return;
            };
            let (kjv, web, third, third_text) =
                (triad.kjv, triad.web, triad.third, triad.third_text);

            let entry = match ledger.mint_or_update_v2(
                file_id,
                file_path,
                group_tag,
                &kjv,
                &web,
                &third,
                &third_text,
                principle,
                &shape_digest,
                t4_mint,
            ) {
                Ok(e) => e,
                Err(e) => {
                    report.push_error(&lp, None, e);
                    return;
                }
            };

            if let Some(parent) = lp.parent()
                && let Err(e) = fs::create_dir_all(parent)
            {
                report.push_error(&lp, None, format!("Failed to create ledger dir: {e}"));
                return;
            }
            if let Err(e) = fs::write(&lp, ledger.to_toml_string().as_bytes()) {
                report.push_error(&lp, None, format!("Failed to write ledger: {e}"));
                return;
            }

            if opts.format == OutputFormat::Text && !opts.quiet {
                let _ = writeln!(
                    out,
                    "SEAL MINTED [seq={} group={} mode={} triad={}:{}]",
                    entry.seq,
                    entry.group_tag,
                    SEAL_MATURITY,
                    seal_mode.as_str(),
                    seal_mode.plane()
                );
                let _ = writeln!(out, "  file_id   : {}", entry.file_id);
                let _ = writeln!(out, "  eval      : {eval_note}");
                let _ = writeln!(
                    out,
                    "  kjv (0)   : {} | {} | \"{}\"",
                    entry.kjv_ref, entry.kjv_coord, kjv.text
                );
                let _ = writeln!(
                    out,
                    "  web (+1)  : {} | {} | \"{}\"",
                    entry.web_ref, entry.web_coord, web.text
                );
                if let Some(ref sig) = third.prelock_signal {
                    let _ = writeln!(
                        out,
                        "  prelock   : SENTINEL 0x{:02X} ({}) -> {} [{} | {}]",
                        sig.trite, sig.symbol, sig.t4_state, sig.reference, sig.meaning
                    );
                }
                let var_tag = match third.variant_sentinel {
                    Some(v) => format!(" [VARIANT_SENTINEL 0x{v:02X}]"),
                    None => String::new(),
                };
                let _ = writeln!(
                    out,
                    "  third ({}): {} | {}{}",
                    third.plane, third.reference, third.coord.label, var_tag
                );
                let _ = writeln!(out, "  third_txt : \"{third_text}\"");
                let _ = writeln!(out, "  shape_sha : {}", entry.shape_digest);
                let _ = writeln!(out, "  seal      : {}", entry.seal);
                let _ = writeln!(out, "  chain_head: {}", ledger.chain_head);
                let _ = writeln!(out, "  ledger    : {}", lp.display());
            }
            report.push_trace("mint", &lp, format!("seq={} id={file_id}", entry.seq));
        }
        SealCmd::Remint { paths, ledger_path } => {
            let Some(sc_root) = discover_scripture_root() else {
                report.push_error(
                    Path::new("scripture"),
                    None,
                    "Track 3 bedrock/scripture (or legacy Track 4) store not found for reminting",
                );
                return;
            };
            let lp = resolve_ledger_path(ledger_path.as_ref());
            let mut ledger = match fs::read(&lp).and_then(|b| {
                ScriptureLedger::from_toml_bytes(&b).map_err(std::io::Error::other)
            }) {
                Ok(l) => l,
                Err(e) => {
                    report.push_error(&lp, None, format!("Failed to load ledger: {e}"));
                    return;
                }
            };
            let canon_lp = fs::canonicalize(&lp).ok();
            let mut ledger_dirty = false;
            let resolved = expand_path_bundles(paths, BundleKind::SealRemint, report);

            for p in &resolved {
                report.items_checked += 1;
                let is_ledger = fs::canonicalize(p)
                    .ok()
                    .is_some_and(|cp| canon_lp.as_ref().is_some_and(|cl| *cl == cp))
                    || p.as_path() == lp.as_path();
                if is_ledger && ledger_dirty {
                    if let Err(e) = fs::write(&lp, ledger.to_toml_string().as_bytes()) {
                        report.push_error(&lp, None, format!("Failed to flush ledger: {e}"));
                        return;
                    }
                    ledger_dirty = false;
                }
                let raw = match fs::read(p) {
                    Ok(b) => b,
                    Err(e) => {
                        report.push_error(p, None, format!("Failed to read file: {e}"));
                        continue;
                    }
                };
                let text = String::from_utf8_lossy(&raw).into_owned();
                let fkind = MetadataFileKind::from_path(p);
                let meta = extract_metadata_with_rules(&text, fkind, rules);
                let Some(id_str) = meta.tags.get("id").map(String::as_str) else {
                    report.push_error(p, None, "Missing Block 1 '@id' for seal --remint");
                    continue;
                };
                let Some(existing) = ledger
                    .entries
                    .iter()
                    .find(|e| e.file_id == id_str)
                    .cloned()
                else {
                    report.push_error(
                        p,
                        None,
                        format!("Ledger entry '{id_str}' not found; run 'seal --mint' first"),
                    );
                    continue;
                };
                if evaluate_file_before_mint(
                    p,
                    fkind,
                    &raw,
                    &existing.file_id,
                    &existing.group_tag,
                    &existing.kjv_ref,
                    &existing.web_ref,
                    &existing.principle,
                    rules,
                    report,
                )
                .is_err()
                {
                    continue;
                }
                let mode = match existing.seal_mode.as_str() {
                    "close" => SealMode::Close,
                    "cross" => SealMode::CrossLock,
                    _ => SealMode::Open,
                };
                let declared_third = meta
                    .has_block5_third_key
                    .then(|| extract_declared_third_ref(&meta.block5_third_key_line))
                    .flatten();
                let Some(triad) = load_mint_witness_triad(
                    &sc_root,
                    &existing.kjv_ref,
                    &existing.web_ref,
                    &existing.file_id,
                    &existing.group_tag,
                    &existing.principle,
                    mode,
                    Some(&ledger),
                    declared_third.as_deref(),
                    report,
                ) else {
                    continue;
                };
                let shape_digest = compute_file_shape_digest(fkind.shape_tag(), Some(&text));
                let entry = match ledger.mint_or_update_v2(
                    &existing.file_id,
                    &existing.file_path,
                    &existing.group_tag,
                    &triad.kjv,
                    &triad.web,
                    &triad.third,
                    &triad.third_text,
                    &existing.principle,
                    &shape_digest,
                    "+1:PROCEED",
                ) {
                    Ok(e) => e,
                    Err(e) => {
                        report.push_error(&lp, None, e);
                        continue;
                    }
                };
                if !is_ledger {
                    let Some(updated_text) = replace_scripture_seal_in_place(&text, &entry.seal)
                    else {
                        report.push_error(
                            p,
                            None,
                            "Missing Block 1 '@scripture_seal OMNI-SEAL-V*' line to update",
                        );
                        continue;
                    };
                    if let Err(e) = fs::write(p, updated_text.as_bytes()) {
                        report.push_error(p, None, format!("Failed to write file: {e}"));
                        continue;
                    }
                }
                ledger_dirty = true;
                if opts.format == OutputFormat::Text && !opts.quiet {
                    let _ = writeln!(
                        out,
                        "SEAL REMINTED [seq={} id={} seal={}]",
                        entry.seq, entry.file_id, entry.seal
                    );
                }
                report.push_trace(
                    "remint",
                    p,
                    format!("seq={} id={}", entry.seq, entry.file_id),
                );
            }
            if ledger_dirty && let Err(e) = fs::write(&lp, ledger.to_toml_string().as_bytes()) {
                report.push_error(&lp, None, format!("Failed to write ledger: {e}"));
            }
        }
        SealCmd::Verify { paths, ledger_path } => {
            let lp = resolve_ledger_path(ledger_path.as_ref());
            let ledger = fs::read(&lp)
                .ok()
                .and_then(|b| ScriptureLedger::from_toml_bytes(&b).ok());
            let resolved = expand_path_bundles(paths, BundleKind::SealVerify, report);
            for p in &resolved {
                report.items_checked += 1;
                match fs::read_to_string(p) {
                    Ok(text) => {
                        let fkind = MetadataFileKind::from_path(p);
                        let a = audit_metadata_with_rules(p, &text, fkind, rules, report);
                        let o = audit_opening_with_rules(p, &text, fkind, rules, report);
                        let b = crate::auditors::body::audit_body_with_rules(
                            p, &text, fkind, rules, report,
                        );
                        let q = crate::auditors::audit::audit_audit_with_rules(
                            p, &text, fkind, rules, report,
                        );
                        let cl = crate::auditors::closing::audit_closing_with_rules(
                            p, &text, fkind, rules, report,
                        );
                        if opts.format == OutputFormat::Text && !opts.quiet {
                            let id_str = a
                                .extracted
                                .tags
                                .get("id")
                                .map_or("<none>", String::as_str);
                            let seal_ver = a
                                .extracted
                                .tags
                                .get("scripture_seal")
                                .and_then(|s| detect_seal_version(s))
                                .map_or("NONE", |v| match v {
                                    SealVersion::V2Triadic => "V2",
                                    SealVersion::V1Legacy => "V1-LEGACY",
                                });
                            let matched_entry = ledger
                                .as_ref()
                                .and_then(|l| l.entries.iter().find(|e| e.file_id == id_str));
                            let in_ledger = matched_entry.is_some();
                            let triad_suffix = matched_entry
                                .filter(|e| !e.seal_mode.is_empty())
                                .map(|e| format!(" | triad={} ({})", e.seal_mode, e.third_ref))
                                .unwrap_or_default();
                            let posture_state = if !o.profile.contradictions.is_empty() {
                                "CONTRADICTION"
                            } else if o.profile.declared_posture.is_empty() {
                                "unsealed"
                            } else {
                                "verified"
                            };
                            let contract_state = if !b.profile.contradictions.is_empty() {
                                "CONTRADICTION"
                            } else if b.profile.declared_contract.is_empty() {
                                "unsealed"
                            } else {
                                "verified"
                            };
                            let qa_state = if !q.profile.contradictions.is_empty() {
                                "CONTRADICTION"
                            } else if q.profile.declared_contract.is_empty() {
                                "unsealed"
                            } else {
                                "verified"
                            };
                            let sendoff_state = if !cl.profile.contradictions.is_empty() {
                                "CONTRADICTION"
                            } else if cl.profile.declared_contract.is_empty() {
                                "unsealed"
                            } else {
                                "verified"
                            };
                            let _ = writeln!(
                                out,
                                "[{}] {} | open={} | body={} | audit={} | closing={} | id={} \
                                 | crypto={} | ver={} | ledger={} | posture={} | contract={} \
                                 | qa={} | sendoff={} | seal_mode={}{}",
                                a.tier.as_token(),
                                p.display(),
                                o.tier.as_token(),
                                b.tier.as_token(),
                                q.tier.as_token(),
                                cl.tier.as_token(),
                                id_str,
                                a.seal_verified_crypto,
                                seal_ver,
                                in_ledger,
                                posture_state,
                                contract_state,
                                qa_state,
                                sendoff_state,
                                SEAL_MATURITY,
                                triad_suffix
                            );
                            if !a.gaps.is_empty() {
                                let _ = writeln!(out, "  meta_gaps: {}", a.gaps.join(", "));
                            }
                            if !o.gaps.is_empty() {
                                let _ = writeln!(out, "  open_gaps: {}", o.gaps.join(", "));
                            }
                            if !b.gaps.is_empty() {
                                let _ = writeln!(out, "  body_gaps: {}", b.gaps.join(", "));
                            }
                            if !q.gaps.is_empty() {
                                let _ = writeln!(out, "  audit_gaps: {}", q.gaps.join(", "));
                            }
                            if !cl.gaps.is_empty() {
                                let _ = writeln!(out, "  closing_gaps: {}", cl.gaps.join(", "));
                            }
                        }
                    }
                    Err(e) => report.push_error(p, None, format!("Failed to read file: {e}")),
                }
            }
        }
    }
}

/// Runs the standalone `omnicheck` CLI over `args` (excluding `argv[0]`).
pub fn run_standalone_cli(
    args: &[String],
    out: &mut impl Write,
    err: &mut impl Write,
) -> ExitCode {
    match parse_check_args(args) {
        Ok(inv) => run_check_invocation(&inv, out, err),
        Err(e) => {
            let _ = writeln!(err, "[ERR ] {e}");
            write_check_help(None, err);
            ExitCode::from(EXIT_USAGE)
        }
    }
}

/// Runs the unified `omnitool` Track 7 CLI over `args` (excluding `argv[0]`).
pub fn run_toolchain_cli(
    args: &[String],
    out: &mut impl Write,
    err: &mut impl Write,
) -> ExitCode {
    match parse_toolchain_args(args) {
        Ok(cmd) => run_toolchain_invocation(&cmd, out, err),
        Err(e) => {
            let _ = writeln!(err, "[ERR ] {e}");
            write_toolchain_help(err);
            ExitCode::from(EXIT_USAGE)
        }
    }
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal CLI Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal CLI Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies CLI constants, POSIX parser contracts, and exit code mapping in memory.
pub fn cli_self_audit() -> Result<(), &'static str> {
    if BINARY_NAME != "omnicheck"
        || TOOLCHAIN_BINARY_NAME != "omnitool"
        || CLI_MODULE_ID != "omnicode.track7.validator.omnicheck.cli"
    {
        return Err("CLI self-audit failed: binary or module identity drifted");
    }

    let mut report = CheckReport {
        items_checked: 2,
        ..Default::default()
    };
    if format_verdict_summary("tablet", &report)
        != "OMNICHECK [tablet] checked=2 errors=0 VERDICT: +1:PROCEED"
    {
        return Err("CLI self-audit failed: nominal verdict formatting drift");
    }
    report.push_warn(Path::new("warn.rs"), Some(1), "missing doc");
    if effective_verdict(&report, true) != T4Verdict::Rollback
        || effective_verdict(&report, false) != T4Verdict::Proceed
    {
        return Err("CLI self-audit failed: strict warning promotion drift");
    }

    let bogus = vec!["doc".to_string(), "--unknown-flag".to_string()];
    if parse_check_args(&bogus).is_ok() {
        return Err("CLI self-audit failed: unknown option escaped rejection");
    }
    let bundled = vec!["-vs".to_string(), "status".to_string()];
    let Ok(inv) = parse_check_args(&bundled) else {
        return Err("CLI self-audit failed: short bundle -vs failed");
    };
    if !inv.opts.verbose || !inv.opts.strict || inv.cmd != CheckCmd::Status {
        return Err("CLI self-audit failed: short bundle state drifted");
    }
    let fmt_args = vec![
        "fmt".to_string(),
        "--diff".to_string(),
        "--tolerance=6".to_string(),
        "--templates=/tmp/t".to_string(),
        "sample.rs".to_string(),
    ];
    let Ok(fmt_inv) = parse_check_args(&fmt_args) else {
        return Err("CLI self-audit failed: fmt invocation parse failed");
    };
    if fmt_inv.cmd
        != CheckCmd::Fmt(FmtCmd {
            mode: FmtMode::Diff,
            tolerance: 6,
            templates_dir: Some(PathBuf::from("/tmp/t")),
            paths: vec![PathBuf::from("sample.rs")],
        })
    {
        return Err("CLI self-audit failed: fmt command state drifted");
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

    fn vec_args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Standalone & Chain CLI Routing)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cli_sec1_always_pass_standalone_and_toolchain_routing() {
        let inv = parse_check_args(&vec_args(&["-vs", "rules", "--format=json"])).unwrap();
        assert!(inv.opts.verbose && inv.opts.strict);
        assert_eq!(inv.opts.format, OutputFormat::Json);
        assert_eq!(inv.cmd, CheckCmd::Rules { dir: None });

        match parse_toolchain_args(&vec_args(&["-v", "--omnicheck", "status"])).unwrap() {
            ToolchainCmd::Check(inner) => {
                assert!(inner.opts.verbose);
                assert_eq!(inner.cmd, CheckCmd::Status);
            }
            other => panic!("unexpected toolchain cmd: {other:?}"),
        }

        match parse_toolchain_args(&vec_args(&["fmt", "--write", "--tolerance", "10", "a.h"]))
            .unwrap()
        {
            ToolchainCmd::Check(inner) => {
                assert_eq!(
                    inner.cmd,
                    CheckCmd::Fmt(FmtCmd {
                        mode: FmtMode::Write,
                        tolerance: 10,
                        templates_dir: None,
                        paths: vec![PathBuf::from("a.h")],
                    })
                );
            }
            other => panic!("unexpected fmt toolchain cmd: {other:?}"),
        }

        let mut out = Vec::new();
        let mut err = Vec::new();
        assert_eq!(
            run_standalone_cli(&vec_args(&["-V"]), &mut out, &mut err),
            ExitCode::from(EXIT_PROCEED)
        );
        assert!(String::from_utf8_lossy(&out).contains("omnicheck"));
        assert!(err.is_empty());
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Unknown Flag / Arity Rejects)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cli_sec2_never_fail_rejects_unknown_flags_and_bad_arity() {
        assert!(parse_check_args(&[]).is_err());
        assert!(parse_check_args(&vec_args(&["doc", "--unknown-flag"])).is_err());
        assert!(parse_check_args(&vec_args(&["status", "extra.rs"])).is_err());
        assert!(parse_check_args(&vec_args(&["doc"])).is_err());
        assert!(parse_toolchain_args(&vec_args(&["-x"])).is_err());

        let mut out = Vec::new();
        let mut err = Vec::new();
        assert_eq!(
            run_standalone_cli(&vec_args(&["doc", "--bogus"]), &mut out, &mut err),
            ExitCode::from(EXIT_USAGE)
        );
        assert!(!err.is_empty());
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Double-Dash Escape, Subcommand Help & Exit Codes)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cli_sec3_invariants_double_dash_and_per_command_help() {
        let escaped = parse_check_args(&vec_args(&["doc", "--", "-literal-name.adoc"])).unwrap();
        assert_eq!(
            escaped.cmd,
            CheckCmd::Doc {
                paths: vec![PathBuf::from("-literal-name.adoc")]
            }
        );

        let topic_help = parse_check_args(&vec_args(&["doc", "-h"])).unwrap();
        assert_eq!(
            topic_help.cmd,
            CheckCmd::Help {
                topic: Some("doc".to_string())
            }
        );

        let md_parsed = parse_check_args(&vec_args(&["md", "a.md"])).unwrap();
        assert_eq!(
            md_parsed.cmd,
            CheckCmd::Md {
                paths: vec![PathBuf::from("a.md")]
            }
        );
        let md_help = parse_check_args(&vec_args(&["md", "-h"])).unwrap();
        assert_eq!(
            md_help.cmd,
            CheckCmd::Help {
                topic: Some("md".to_string())
            }
        );

        let mint_default = parse_check_args(&vec_args(&[
            "seal", "--mint", "--id", "id.x", "--file", "x.rs", "--group", "grp.x",
            "--kjv", "Proverbs 22:28", "--web", "Proverbs 24:3", "--principle", "law",
        ]))
        .unwrap();
        match mint_default.cmd {
            CheckCmd::Seal(SealCmd::Mint {
                seal_mode,
                bootstrap,
                ..
            }) => {
                assert_eq!(seal_mode, crate::scripture::SealMode::Open);
                assert!(!bootstrap);
            }
            other => panic!("unexpected seal mint cmd: {other:?}"),
        }

        let mint_close = parse_check_args(&vec_args(&[
            "seal", "--mint", "--close", "--bootstrap", "--id", "id.x", "--file", "x.rs",
            "--group", "grp.x", "--kjv", "Proverbs 22:28", "--web", "Proverbs 24:3",
            "--principle", "law",
        ]))
        .unwrap();
        match mint_close.cmd {
            CheckCmd::Seal(SealCmd::Mint {
                seal_mode,
                bootstrap,
                ..
            }) => {
                assert_eq!(seal_mode, crate::scripture::SealMode::Close);
                assert!(bootstrap);
            }
            other => panic!("unexpected close mint cmd: {other:?}"),
        }

        assert!(
            parse_check_args(&vec_args(&[
                "seal", "--mint", "--open", "--close", "--id", "id.x", "--file", "x.rs",
                "--group", "grp.x", "--kjv", "Proverbs 22:28", "--web", "Proverbs 24:3",
                "--principle", "law",
            ]))
            .is_err()
        );

        assert_eq!(
            verdict_to_exit_code(T4Verdict::Proceed, false, 1),
            ExitCode::from(0)
        );
        assert_eq!(
            verdict_to_exit_code(T4Verdict::Proceed, true, 1),
            ExitCode::from(1)
        );
        assert_eq!(
            verdict_to_exit_code(T4Verdict::Rollback, false, 0),
            ExitCode::from(1)
        );
    }

    #[test]
    fn test_cli_sec3_seal_mint_evaluates_alignment_and_bootstrap() {
        let Some(_sc) = crate::scripture::discover_scripture_root() else {
            return;
        };
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(1);
        let tmp = std::env::temp_dir().join(format!("omni_cli_mint_eval_{stamp}"));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let bad_rs = tmp.join("unframed.rs");
        fs::write(&bad_rs, "// unframed raw file\nfn broken() {}\n").unwrap();
        let ledger_p = tmp.join("ledger.toml");

        let mut out_bad = Vec::new();
        let mut err_bad = Vec::new();
        let c_bad = run_standalone_cli(
            &vec_args(&[
                "seal",
                "--mint",
                "--open",
                "--id",
                "omnicode.test.bad",
                "--file",
                &bad_rs.display().to_string(),
                "--group",
                "test.grp",
                "--kjv",
                "Proverbs 22:28",
                "--web",
                "Proverbs 24:3",
                "--principle",
                "Law holds",
                "--ledger",
                &ledger_p.display().to_string(),
            ]),
            &mut out_bad,
            &mut err_bad,
        );
        assert_eq!(c_bad, ExitCode::from(EXIT_ROLLBACK));
        assert!(!ledger_p.exists(), "misaligned mint must not write ledger");

        let mut out_boot = Vec::new();
        let mut err_boot = Vec::new();
        let c_boot = run_standalone_cli(
            &vec_args(&[
                "seal",
                "--mint",
                "--bootstrap",
                "--open",
                "--id",
                "omnicode.test.boot",
                "--file",
                &tmp.join("future.toml").display().to_string(),
                "--group",
                "test.grp",
                "--kjv",
                "Proverbs 22:28",
                "--web",
                "Proverbs 24:3",
                "--principle",
                "Law holds",
                "--ledger",
                &ledger_p.display().to_string(),
            ]),
            &mut out_boot,
            &mut err_boot,
        );
        assert_eq!(
            c_boot,
            ExitCode::from(EXIT_PROCEED),
            "{}",
            String::from_utf8_lossy(&out_boot)
        );
        let ldg_txt = fs::read_to_string(&ledger_p).unwrap();
        assert!(ldg_txt.contains("t4_mint = \"0:AWAIT\""));
        assert!(ldg_txt.contains("seal_version = \"V2\""));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_cli_sec3_seal_remint_args_and_in_place_seal_width() {
        let parsed = parse_check_args(&vec_args(&["seal", "--remint", "a.toml", "b.toml"]))
            .expect("valid remint args");
        assert!(matches!(
            parsed.cmd,
            CheckCmd::Seal(SealCmd::Remint { ref paths, .. }) if paths.len() == 2
        ));
        assert!(parse_check_args(&vec_args(&["seal", "--remint"])).is_err());
        assert!(
            parse_check_args(&vec_args(&[
                "seal", "--remint", "--mint", "--id", "i", "--file", "f", "--group", "g",
                "--kjv", "Genesis 1:1", "--web", "Revelation 21:22", "--principle", "p", "a.toml",
            ]))
            .is_err()
        );

        let old_seal = "OMNI-SEAL-V2:O:000000000000000000000000:\
                        000000000000000000000000000000000000000000000000";
        let new_seal = "OMNI-SEAL-V2:O:111111111111111111111111:\
                        222222222222222222222222222222222222222222222222";
        let line = format!("# ||   : @scripture_seal {old_seal}       : || [Z:-1] CIPHER   ||");
        assert_eq!(line.len(), 143);
        let updated = replace_scripture_seal_in_place(&format!("{line}\n"), new_seal).unwrap();
        let out_line = updated.lines().next().unwrap();
        assert_eq!(out_line.len(), 143);
        assert!(out_line.contains(new_seal));
        assert!(updated.ends_with('\n'));
    }

    #[test]
    fn test_cli_sec3_cmake_subcommand_parse_help_and_exec() {
        let parsed = parse_check_args(&vec_args(&["cmake", "CMakeLists.txt", "mod.cmake"]))
            .expect("valid cmake args");
        assert!(matches!(
            parsed.cmd,
            CheckCmd::Cmake { ref paths } if paths.len() == 2
        ));
        assert!(parse_check_args(&vec_args(&["cmake"])).is_err());

        let mut help_out = Vec::new();
        let mut help_err = Vec::new();
        let hc = run_standalone_cli(&vec_args(&["cmake", "--help"]), &mut help_out, &mut help_err);
        assert_eq!(hc, ExitCode::from(EXIT_PROCEED));
        assert!(String::from_utf8_lossy(&help_out).contains("omnicheck cmake"));

        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let tmp = std::env::temp_dir().join(format!("omni_cli_cmake_{stamp}"));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let mod_p = tmp.join("sample_mod.cmake");
        fs::write(
            &mod_p,
            "# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL)\n\
             # BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        )
        .unwrap();

        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run_standalone_cli(
            &vec_args(&["cmake", "-q", &mod_p.display().to_string()]),
            &mut out,
            &mut err,
        );
        assert_eq!(
            code,
            ExitCode::from(EXIT_PROCEED),
            "out={} err={}",
            String::from_utf8_lossy(&out),
            String::from_utf8_lossy(&err)
        );
        assert!(String::from_utf8_lossy(&out).contains("OMNICHECK [cmake]"));
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_cli_sec3_directory_bundle_partitions_auditable_and_skipped_files() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos());
        let tmp = std::env::temp_dir().join(format!("omni_cli_bundle_{stamp}"));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(tmp.join("sub")).unwrap();
        fs::write(
            tmp.join("ok.rs"),
            "// BLOCK 1:\n// BLOCK 2:\n//! Clean.\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n",
        )
        .unwrap();
        fs::write(tmp.join("Makefile"), "all:\n\techo hi\n").unwrap();
        fs::write(tmp.join("notes.txt"), "plain notes\n").unwrap();
        fs::write(tmp.join("sub/README.adoc"), "= Doc\n").unwrap();

        let dir_s = tmp.display().to_string();
        let mut out = Vec::new();
        let mut err = Vec::new();
        let code = run_standalone_cli(&vec_args(&["rust", &dir_s]), &mut out, &mut err);
        let text = String::from_utf8_lossy(&out);
        assert_eq!(code, ExitCode::from(EXIT_PROCEED), "out={text}");
        assert!(text.contains("can audit 1 file(s): ok.rs"), "out={text}");
        assert!(text.contains("cannot audit 3 file(s):"), "out={text}");
        assert!(text.contains("Makefile"), "out={text}");
        assert!(text.contains("notes.txt"), "out={text}");
        assert!(text.contains("checked=1 errors=0"), "out={text}");

        let tmp_empty = std::env::temp_dir().join(format!("omni_cli_bundle_empty_{stamp}"));
        let _ = fs::remove_dir_all(&tmp_empty);
        fs::create_dir_all(&tmp_empty).unwrap();
        fs::write(tmp_empty.join("readme.txt"), "not rust\n").unwrap();
        let mut out2 = Vec::new();
        let mut err2 = Vec::new();
        let code2 = run_standalone_cli(
            &vec_args(&["rust", &tmp_empty.display().to_string()]),
            &mut out2,
            &mut err2,
        );
        let text2 = String::from_utf8_lossy(&out2);
        assert_eq!(code2, ExitCode::from(EXIT_ROLLBACK), "out={text2}");
        assert!(
            text2.contains("Directory bundle contains 0 files auditable by 'rust'"),
            "out={text2}"
        );

        let _ = fs::remove_dir_all(&tmp);
        let _ = fs::remove_dir_all(&tmp_empty);
    }

    #[test]
    fn test_cli_sec3_make_subcommand_and_block_scope_flags() {
        let parsed = parse_check_args(&vec_args(&["make", "--block", "Makefile"]))
            .expect("valid make --block args");
        assert_eq!(parsed.opts.scope, ScopeMode::Block);
        assert_eq!(
            parsed.cmd,
            CheckCmd::Make {
                paths: vec![PathBuf::from("Makefile")]
            }
        );
        let scoped = parse_check_args(&vec_args(&["--scope=whole", "makefile", "a.mk"]))
            .expect("valid --scope=whole makefile args");
        assert_eq!(scoped.opts.scope, ScopeMode::Whole);
        assert_eq!(
            scoped.cmd,
            CheckCmd::Make {
                paths: vec![PathBuf::from("a.mk")]
            }
        );
        assert!(parse_check_args(&vec_args(&["--scope=bad", "make", "Makefile"])).is_err());
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Epilogue Readiness)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cli_sec4_emergence_self_audit_and_readiness() {
        assert!(cli_self_audit().is_ok());
        assert!(is_cli_ready());
        assert_eq!(cli_status(), "READY");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe & Status Handshake )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when internal CLI formatting, parsing, and exit mappings pass.
pub fn is_cli_ready() -> bool {
    cli_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for lightweight CLI readiness diagnostics.
pub fn cli_status() -> &'static str {
    if is_cli_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}
