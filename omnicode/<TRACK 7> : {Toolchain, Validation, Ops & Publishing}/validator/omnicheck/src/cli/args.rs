// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 7 CLI Argument Parsing Leaf: Flags, Scopes & Subcommands )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/cli/args.rs
// @id            omnicode.track7.validator.omnicheck.cli.args
// @layer         Track 7: Automated Toolchain - Rung 7 CLI Argument Parser
// @archetype     operational | zero_dep_cli_args
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Parse POSIX CLI Flags, Scopes & Subcommands Deterministically
// @maturity      Rev 5 5-Block Hardened POSIX CLI Parser Leaf
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(A) over CLI argv length A
// @seams         parent: cli/mod.rs | peers: bundles, dispatch, seal_cmd, render
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external CLI crates (strict `std`-only POSIX parsing).
//                3. Unknown `-*` flags and bad arity fail fast cleanly.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Houses zero-dependency POSIX argument parsing, exit code constants,
//   `OutputFormat`, `GlobalOpts`, `CheckCmd`, `FmtCmd`, `SealCmd`,
//   `ToolchainCmd`, `CliError`, and `parse_check_args` / `parse_toolchain_args`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Reads command-line flags like `--verbose`, `--json`, and `--scope` cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Decouples pure argv parsing from filesystem dispatch and report rendering.
// =============================================================================

//! Rung 7 POSIX CLI argument parsing leaf for `omnicheck::cli`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Constants, CLI Types, Option Structs & Error Contract )
// =============================================================================

use std::fmt;
use std::path::PathBuf;

use crate::core::ScopeMode;
pub use crate::fmt::FmtMode;
use crate::fmt::{DEFAULT_FMT_TOLERANCE, parse_tolerance_value};

/// CLI argument parser revision pin (`Rev 5`).
pub const CLI_ARGS_REV: u32 = 5;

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
    /// Study Track 3 Scripture, mint ALGO-02 seals, or verify metadata contracts.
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
// ( POSIX Flag Scanner & Standalone / Toolchain Argument Parsers )
// =============================================================================

/// Returns `true` when `arg` is a POSIX long or short option flag (excluding `--`).
#[must_use]
pub fn is_option_flag(arg: &str) -> bool {
    arg.starts_with('-') && arg != "-" && arg != "--"
}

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

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(CLI_ARGS_REV == 5);

/// Verifies flag recognition and POSIX parser contracts for `cli::args`.
///
/// # Errors
/// Returns a static diagnostic string if option detection or argument parsing drifts.
pub fn args_self_audit() -> Result<(), &'static str> {
    if !is_option_flag("--json") || !is_option_flag("-v") || is_option_flag("--") {
        return Err("cli::args self-audit failed: option predicate drifted");
    }
    let bogus = vec!["doc".to_string(), "--unknown-flag".to_string()];
    if parse_check_args(&bogus).is_ok() {
        return Err("cli::args self-audit failed: unknown option escaped rejection");
    }
    let bundled = vec!["-vs".to_string(), "status".to_string()];
    let Ok(inv) = parse_check_args(&bundled) else {
        return Err("cli::args self-audit failed: short bundle -vs failed");
    };
    if !inv.opts.verbose || !inv.opts.strict || inv.cmd != CheckCmd::Status {
        return Err("cli::args self-audit failed: short bundle state drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `cli::args`.
pub const CLI_ARGS_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.args";
