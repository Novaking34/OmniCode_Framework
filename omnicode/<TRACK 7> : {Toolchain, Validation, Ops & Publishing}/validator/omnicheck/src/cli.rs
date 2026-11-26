// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Zero-Dependency Dual-Mode POSIX CLI Parser, Output Renderer & Dispatcher )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/cli.rs
// @id            omnicode.track7.validator.omnicheck.cli
// @layer         Track 7: Automated Toolchain - Shared Dual-Mode CLI Library Core
// @archetype     operational | zero_dep_posix_cli_engine
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-11-21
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
use crate::auditors::c_src::audit_c_content_with_rules;
use crate::auditors::frame::audit_frame_with_pair_with_rules;
use crate::auditors::omni_tape::audit_omni_tape_content_with_rules;
use crate::auditors::rust_src::audit_rust_content_with_rules;
use crate::auditors::slate::audit_slate_with_pair_with_rules;
use crate::auditors::tablet::audit_tablet_with_pair_with_rules;
use crate::auditors::toml::audit_toml_content_with_rules;
use crate::auditors::track::audit_track_dir_with_options;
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
    /// Audit one or more TOML manifests or data contracts.
    Toml {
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

/// Parsed options and action mode for `omnicheck seal`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SealCmd {
    /// Search offline Track 3 (or legacy Track 4) Scripture (`--study <query>`).
    Study {
        /// Case-insensitive citation or text substring to reflect upon.
        query: String,
        /// Maximum matching verse pairs to display (`1..=50`).
        limit: usize,
        /// Optional path to ledger TOML for `[CLAIMED]` flagging.
        ledger_path: Option<PathBuf>,
    },
    /// Mint or update an `OMNI-SEAL-V1` token in the growing hash ledger.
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
    if let Some(seal_idx) = find_seal_subcommand_index(args) {
        return parse_seal_invocation(args, seal_idx);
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
        "toml" => CheckCmd::Toml {
            paths: require_paths("toml", rest)?,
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

fn find_seal_subcommand_index(args: &[String]) -> Option<usize> {
    let mut dummy = GlobalOpts::default();
    let mut help = false;
    let mut ver = false;
    let mut i = 0usize;
    while i < args.len() {
        match try_consume_global_flag(args, &mut i, &mut dummy, &mut help, &mut ver) {
            Ok(FlagStep::Consumed) => {}
            Ok(FlagStep::DoubleDash) | Err(_) => return None,
            Ok(FlagStep::NotAnOption) => {
                return (args[i] == "seal").then_some(i);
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
    let mut do_mint = false;
    let mut do_verify = false;
    let mut file_id = String::new();
    let mut file_path = String::new();
    let mut group_tag = String::new();
    let mut kjv_ref = String::new();
    let mut web_ref = String::new();
    let mut principle = String::new();
    let mut ledger_path: Option<PathBuf> = None;
    let mut verify_paths: Vec<PathBuf> = Vec::new();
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
            "--mint" => {
                do_mint = true;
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

    let modes = usize::from(study_q.is_some()) + usize::from(do_mint) + usize::from(do_verify);
    if modes != 1 {
        return Err(CliError::new(
            "'seal' requires exactly one mode: --study <query>, --mint, or --verify <paths...>",
        ));
    }

    let seal_cmd = if let Some(query) = study_q {
        SealCmd::Study {
            query,
            limit,
            ledger_path,
        }
    } else if do_mint {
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

/// Parses unified Track 7 chain arguments for `omnitool` (excluding `argv[0]`).
///
/// Accepts `omnicheck`/`check`/`--omnicheck`/`-c` (forwarding the tail directly into
/// [`parse_check_args`] while inheriting leading global options), `all`/`--all`,
/// `status`, `version`, and `help`.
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
            "doc" => "omnicheck doc <file.adoc...>: Audit AsciiDoc 5-Block, ASCII, links & CLI",
            "toml" => "omnicheck toml <file.toml...>: Audit TOML 5-Block, Block 4/5 & zero-deps",
            "tablet" => "omnicheck tablet <file.tablet...>: Audit 100-col vault & pillars",
            "frame" => "omnicheck frame <file.frame...>: Audit 80-col beam frame & W^X",
            "slate" => "omnicheck slate <file.slate...>: Audit .slate roster & zero-deps",
            "rust" => "omnicheck rust <file.rs...>: Audit Rust 5-Block, [80, 100] & docstrings",
            "c" => "omnicheck c <file.h|c...>: Audit C/C++ 5-Block, guards & bedrock rules",
            "omni" => "omnicheck omni <file.omni|tape...>: Audit .omni/.tape W^X & 5-Block spine",
            "track" => "omnicheck track <track_dir>: Audit whole Track via track.toml policy",
            "seal" => "omnicheck seal (--study <q> | --mint ... | --verify <files...>)",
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
    let _ = writeln!(out, "  -r, --rules <dir>     Load rule pair from explicit directory");
    let _ = writeln!(out, "  -f, --format <fmt>    Render output as text, compact, or json");
    let _ = writeln!(out, "  -V, --version         Print validator version and exit");
    let _ = writeln!(out, "  -h, --help            Print usage (or subcommand help)");
    let _ = writeln!(out, "Commands:");
    let _ = writeln!(out, "  status                Self-audit, rule parity, and 60-col card");
    let _ = writeln!(out, "  self-audit            Self-audit without telemetry card");
    let _ = writeln!(out, "  rules [dir]           Verify .toml == .tablet == builtin rules");
    let _ = writeln!(out, "  doc <file.adoc...>    Audit AsciiDoc docs & local links");
    let _ = writeln!(out, "  toml <file.toml...>   Audit TOML 5-Block & zero-deps");
    let _ = writeln!(out, "  tablet <file.tablet.> Audit 100-col vault & pillars");
    let _ = writeln!(out, "  frame <file.frame...> Audit 80-col beam frames & Track parity");
    let _ = writeln!(out, "  slate <file.slate...> Audit .slate rosters & zero-deps");
    let _ = writeln!(out, "  rust <file.rs...>     Audit Rust 5-Block & docstrings");
    let _ = writeln!(out, "  c <file.h|c...>       Audit C/C++ headers, sources & bedrock");
    let _ = writeln!(out, "  omni <file.omni|tape> Audit .omni/.tape W^X & 5-Block spine");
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

/// Reads each path in `paths` and dispatches one shared `audit_fn` callback cleanly.
fn audit_file_list(
    paths: &[PathBuf],
    rules: &RuleSet,
    report: &mut CheckReport,
    mut audit_fn: impl FnMut(&Path, &[u8], &RuleSet, &mut CheckReport),
) {
    for p in paths {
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
            audit_file_list(paths, &rules, &mut report, |path, raw, rl, r| {
                audit_adoc_content_with_rules(path, raw, run_cli, rl, r);
            });
            label = "doc";
        }
        CheckCmd::Toml { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(paths, &rules, &mut report, audit_toml_content_with_rules);
            label = "toml";
        }
        CheckCmd::Tablet { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(
                paths,
                &rules,
                &mut report,
                audit_tablet_with_pair_with_rules,
            );
            label = "tablet";
        }
        CheckCmd::Frame { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(
                paths,
                &rules,
                &mut report,
                audit_frame_with_pair_with_rules,
            );
            label = "frame";
        }
        CheckCmd::Slate { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(
                paths,
                &rules,
                &mut report,
                audit_slate_with_pair_with_rules,
            );
            label = "slate";
        }
        CheckCmd::Rust { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(paths, &rules, &mut report, audit_rust_content_with_rules);
            label = "rust";
        }
        CheckCmd::C { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(paths, &rules, &mut report, audit_c_content_with_rules);
            label = "c";
        }
        CheckCmd::Omni { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            audit_file_list(
                paths,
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

/// Executes `omnicheck seal` study, mint, or cryptographic verify workflow.
fn execute_seal_command(
    scmd: &SealCmd,
    rules: &RuleSet,
    opts: &GlobalOpts,
    report: &mut CheckReport,
    out: &mut impl Write,
) {
    use crate::auditors::metadata::{MetadataFileKind, audit_metadata_with_rules};
    use crate::auditors::opening::audit_opening_with_rules;
    use crate::scripture::{
        SEAL_MATURITY, ScriptureLedger, discover_default_ledger_path, discover_scripture_root,
        load_witness_from_store, study_scripture,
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
            match study_scripture(&sc_root, query, *limit, ledger.as_ref()) {
                Ok(hits) => {
                    if opts.format == OutputFormat::Text && !opts.quiet {
                        let _ = writeln!(
                            out,
                            "SCRIPTURE STUDY [query='{}' hits={}]",
                            query,
                            hits.len()
                        );
                        for h in &hits {
                            let tag = if h.already_claimed { "CLAIMED" } else { "OPEN" };
                            let _ = writeln!(
                                out,
                                "  [{}] {} | {} (ord={})",
                                tag, h.reference, h.coord, h.ordinal
                            );
                            let _ = writeln!(out, "    KJV: {}", h.kjv_text);
                            let _ = writeln!(out, "    WEB: {}", h.web_text);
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
        SealCmd::Mint {
            file_id,
            file_path,
            group_tag,
            kjv_ref,
            web_ref,
            principle,
            ledger_path,
        } => {
            report.items_checked += 1;
            let Some(sc_root) = discover_scripture_root() else {
                report.push_error(
                    Path::new("scripture"),
                    None,
                    "Track 3 bedrock/scripture (or legacy Track 4) store not found for minting",
                );
                return;
            };
            let kjv = match load_witness_from_store(&sc_root, "KJV", kjv_ref) {
                Ok(w) => w,
                Err(e) => {
                    report.push_error(Path::new("scripture/KJV"), None, e);
                    return;
                }
            };
            let web = match load_witness_from_store(&sc_root, "WEB", web_ref) {
                Ok(w) => w,
                Err(e) => {
                    report.push_error(Path::new("scripture/WEB"), None, e);
                    return;
                }
            };

            let lp = resolve_ledger_path(ledger_path.as_ref());
            let mut ledger = if lp.is_file() {
                match fs::read(&lp).and_then(|b| {
                    ScriptureLedger::from_toml_bytes(&b)
                        .map_err(std::io::Error::other)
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

            let entry = match ledger.mint_or_update(
                file_id,
                file_path,
                group_tag,
                &kjv,
                &web,
                principle,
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
                    "SEAL MINTED [seq={} group={} mode={}]",
                    entry.seq, entry.group_tag, SEAL_MATURITY
                );
                let _ = writeln!(out, "  file_id   : {}", entry.file_id);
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
                let _ = writeln!(out, "  seal      : {}", entry.seal);
                let _ = writeln!(out, "  chain_head: {}", ledger.chain_head);
                let _ = writeln!(out, "  ledger    : {}", lp.display());
            }
            report.push_trace("mint", &lp, format!("seq={} id={file_id}", entry.seq));
        }
        SealCmd::Verify { paths, ledger_path } => {
            let lp = resolve_ledger_path(ledger_path.as_ref());
            let ledger = fs::read(&lp)
                .ok()
                .and_then(|b| ScriptureLedger::from_toml_bytes(&b).ok());
            for p in paths {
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
                            let in_ledger = ledger
                                .as_ref()
                                .and_then(|l| l.entries.iter().find(|e| e.file_id == id_str))
                                .is_some();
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
                                 | crypto={} | ledger={} | posture={} | contract={} | qa={} \
                                 | sendoff={} | seal_mode={}",
                                a.tier.as_token(),
                                p.display(),
                                o.tier.as_token(),
                                b.tier.as_token(),
                                q.tier.as_token(),
                                cl.tier.as_token(),
                                id_str,
                                a.seal_verified_crypto,
                                in_ledger,
                                posture_state,
                                contract_state,
                                qa_state,
                                sendoff_state,
                                SEAL_MATURITY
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
