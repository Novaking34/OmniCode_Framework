// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 7 CLI Subcommand Dispatch Routing Leaf )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/cli/dispatch.rs
// @id            omnicode.track7.validator.omnicheck.cli.dispatch
// @layer         Track 7: Automated Toolchain - Rung 7 CLI Command Dispatch
// @archetype     operational | zero_dep_cli_dispatch
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Route Parsed CLI Subcommands Across Auditors, Fmt & Self-Audit
// @maturity      Rev 5 5-Block Hardened CLI Dispatch Leaf
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) over target files
// @seams         parent: cli/mod.rs | peers: args, bundles, seal_cmd, render
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Shared identically by standalone `omnicheck` and `omnitool`.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Hosts subcommand execution (`run_check_invocation`, `run_toolchain_invocation`,
//   `run_standalone_cli`, `run_toolchain_cli`) and rule resolution cleanly
//   decoupled from POSIX parsing and report formatting.
//
//   ### For Everyday Builders & Non-Programmers:
//   Sends each `omnicheck` command to the exact right inspector cleanly.
//
//   ### For Systems Programmers & Crate Architects:
//   Keeps `cli/mod.rs` thin by isolating subcommand execution handlers.
// =============================================================================

//! Rung 7 CLI subcommand dispatch leaf for `omnicheck::cli`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports & Revision Pin )
// =============================================================================

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use super::args::{
    BINARY_NAME, BINARY_VERSION, CheckCmd, CheckInvocation, EXIT_PROCEED, EXIT_USAGE, OutputFormat,
    TOOLCHAIN_BINARY_NAME, ToolchainCmd, parse_check_args, parse_toolchain_args,
};
use super::bundles::{BundleKind, expand_path_bundles};
use super::render::{
    render_report, verdict_to_exit_code, write_check_help, write_toolchain_help,
};
use super::seal_cmd::execute_seal_command;
use crate::auditors::adoc::audit_adoc_content_scoped;
use crate::auditors::c_src::audit_c_content_scoped;
use crate::auditors::cmake::audit_cmake_content_scoped;
use crate::auditors::frame::audit_frame_with_pair_scoped;
use crate::auditors::go_src::audit_go_content_scoped;
use crate::auditors::makefile::audit_makefile_content_scoped;
use crate::auditors::md::audit_md_content_scoped;
use crate::auditors::omni_tape::audit_omni_tape_content_with_rules;
use crate::auditors::rust_src::audit_rust_content_scoped;
use crate::auditors::slate::audit_slate_with_pair_scoped;
use crate::auditors::tablet::audit_tablet_with_pair_scoped;
use crate::auditors::toml::audit_toml_content_scoped;
use crate::auditors::track::audit_track_dir_with_options;
use crate::fmt::{FmtTemplateSet, format_option_a_file_with_templates};
use crate::rules::{RuleSet, RuleSource, discover_default_rules_dir, load_ruleset_from_dir_with};
use crate::{
    CRATE_STANDARD, CheckReport, execute_omnicheck_dump_card, full_auditor_rule_preaudit,
    run_self_audit,
};

/// CLI dispatcher revision pin (`Rev 5`).
pub const CLI_DISPATCH_REV: u32 = 5;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Rule Resolver, Shared File Loop & Standalone / Toolchain Runners )
// =============================================================================

/// Returns `true` when `cmd` is a known built-in `omnicheck` top-level command token.
#[must_use]
pub fn is_known_top_command(cmd: &str) -> bool {
    matches!(
        cmd,
        "self-audit"
            | "rules"
            | "fmt"
            | "seal"
            | "track"
            | "adoc"
            | "md"
            | "toml"
            | "tablet"
            | "frame"
            | "slate"
            | "rust"
            | "c"
            | "go"
            | "cmake"
            | "makefile"
            | "omni"
            | "metadata"
            | "opening"
            | "body"
            | "audit"
            | "closing"
    )
}

/// Resolves active rules from explicit `--rules`, repo `validator/rules/`, or
/// builtin Rev 5 defaults without inflating `report.items_checked`.
fn resolve_active_rules(rules_override: Option<&Path>, report: &mut CheckReport) -> RuleSet {
    let mut rule_report = CheckReport::default();
    let (rules, src) = if let Some(dir) = rules_override {
        load_ruleset_from_dir_with(dir, full_auditor_rule_preaudit, &mut rule_report)
    } else if let Some(dir) = discover_default_rules_dir() {
        load_ruleset_from_dir_with(&dir, full_auditor_rule_preaudit, &mut rule_report)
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
                let (loaded, src) =
                    load_ruleset_from_dir_with(&d, full_auditor_rule_preaudit, &mut report);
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
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::Doc,
                &rules,
                &mut report,
                |path, raw, rl, r| {
                    audit_adoc_content_scoped(path, raw, run_cli, rl, scope, r);
                },
            );
            label = "doc";
        }
        CheckCmd::Md { paths } => {
            let rules = resolve_active_rules(inv.opts.rules_dir.as_deref(), &mut report);
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::Md,
                &rules,
                &mut report,
                |path, raw, rl, r| {
                    audit_md_content_scoped(path, raw, rl, scope, r);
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
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::Rust,
                &rules,
                &mut report,
                |path, raw, rl, r| audit_rust_content_scoped(path, raw, rl, scope, r),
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
            let scope = inv.opts.scope;
            audit_file_list(
                paths,
                BundleKind::Go,
                &rules,
                &mut report,
                |path, raw, rl, r| audit_go_content_scoped(path, raw, rl, scope, r),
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
                            "rust={} rust_hub={} rust_test={} rust_bin={} c={} c_sub_orch={} \
                             go={} go_mod={} go_cmd={} toml={} toml_cargo={} toml_cargo_cfg={} \
                             cmake={} cmake_mod={} frame={} slate={} tablet={} make={} \
                             make_fwd={} target={} cols pillar={}",
                            templates.rust.source.describe(),
                            templates.rust_mod_hub.source.describe(),
                            templates.rust_test.source.describe(),
                            templates.rust_bin.source.describe(),
                            templates.c.source.describe(),
                            templates.c_sub_orchestrator.source.describe(),
                            templates.go.source.describe(),
                            templates.go_mod.source.describe(),
                            templates.go_cmd.source.describe(),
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
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(CLI_DISPATCH_REV == 5);

/// Verifies top-level command recognition for `cli::dispatch`.
///
/// # Errors
/// Returns a static diagnostic string if dispatch command table drifts.
pub fn dispatch_self_audit() -> Result<(), &'static str> {
    if !is_known_top_command("track")
        || !is_known_top_command("makefile")
        || is_known_top_command("python-legacy")
    {
        return Err("cli::dispatch self-audit failed: command table drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `cli::dispatch`.
pub const CLI_DISPATCH_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.dispatch";
