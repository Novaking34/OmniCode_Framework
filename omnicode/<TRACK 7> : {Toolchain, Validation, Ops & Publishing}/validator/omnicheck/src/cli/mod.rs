// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Zero-Dependency Dual-Mode POSIX CLI Hub & Four-Section Test Harness )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/cli/mod.rs
// @id            omnicode.track7.validator.omnicheck.cli
// @layer         Track 7: Automated Toolchain - Shared Dual-Mode CLI Hub
// @archetype     operational | modular_directory_index
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Unified Chain (`omnitool`) & `omnicheck` Unit
// @role          Orchestrate POSIX CLI Parsing, Bundles, Seal, Render & Dispatch
// @maturity      Rev 5 5-Block Hardened Modular CLI Hub
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(5) cascade over CLI leaf submodules
// @seams         children: args, bundles, dispatch, render, seal_cmd
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external CLI crates (strict `std`-only POSIX parsing).
//                3. Unknown `-*` flags and bad arity fail fast with ExitCode(2).
//                4. Shared identically by standalone `omnicheck` and `omnitool`.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Orchestrates the 5 modular CLI leaves (`args`, `bundles`, `dispatch`,
//   `render`, `seal_cmd`) and re-exports the complete dual-mode CLI surface
//   for standalone `omnicheck` and unified Track 7 `omnitool`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Ensures flags like `-v`, `-q`, `-s`, `--rules=...`, and `-h` behave the
//   exact same way whether you run `omnicheck` on its own or via `omnitool`.
//
//   ### For Systems Programmers & Crate Architects:
//   Decouples parsing, bundle walking, seal workflows, rendering, and dispatch
//   into dedicated single-responsibility leaves while preserving 100% API parity.
// =============================================================================

//! Shared zero-dependency POSIX CLI hub and dual-mode dispatcher for `omnicheck`
//! and `omnitool`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Public CLI Leaf Submodules & Flat Re-Export Surface )
// =============================================================================

/// POSIX CLI argument and flag parsing leaf.
pub mod args;
/// Directory-bundle expansion and skip-filter leaf.
pub mod bundles;
/// Subcommand dispatch routing leaf.
pub mod dispatch;
/// Report rendering & structured log adapter leaf.
pub mod render;
/// `omnicheck seal` subcommand & Mode A/B gate leaf.
pub mod seal_cmd;

pub use self::args::{
    BINARY_NAME, BINARY_VERSION, CheckCmd, CheckInvocation, CliError, EXIT_PROCEED, EXIT_ROLLBACK,
    EXIT_USAGE, FmtCmd, FmtMode, GlobalOpts, OutputFormat, SealCmd, TOOLCHAIN_BINARY_NAME,
    ToolchainCmd, parse_check_args, parse_toolchain_args,
};
pub use self::dispatch::{
    run_check_invocation, run_standalone_cli, run_toolchain_cli, run_toolchain_invocation,
};
pub use self::render::{
    effective_verdict, format_verdict_summary, format_verdict_summary_with_strict,
    issue_to_log_record, verdict_to_exit_code, write_check_help, write_toolchain_help,
};

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( CLI Module Identity Constants )
// =============================================================================

/// Canonical module identifier emitted by diagnostic self-audits.
pub const CLI_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli";

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal CLI Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal CLI Self-Audit Probe
// -----------------------------------------------------------------------------

/// Verifies CLI constants, leaf self-audits, POSIX parser contracts, and exit maps.
pub fn cli_self_audit() -> Result<(), &'static str> {
    if BINARY_NAME != "omnicheck"
        || TOOLCHAIN_BINARY_NAME != "omnitool"
        || CLI_MODULE_ID != "omnicode.track7.validator.omnicheck.cli"
    {
        return Err("CLI self-audit failed: binary or module identity drifted");
    }

    args::args_self_audit()?;
    render::render_self_audit()?;
    bundles::bundles_self_audit()?;
    seal_cmd::seal_cmd_self_audit()?;
    dispatch::dispatch_self_audit()?;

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
            templates_dir: Some(std::path::PathBuf::from("/tmp/t")),
            paths: vec![std::path::PathBuf::from("sample.rs")],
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
    use std::fs;
    use std::path::PathBuf;
    use std::process::ExitCode;

    use super::seal_cmd::replace_scripture_seal_in_place;
    use super::*;
    use crate::T4Verdict;
    use crate::core::ScopeMode;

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
        if !crate::scripture::is_local_cipher_available() {
            return;
        }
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
