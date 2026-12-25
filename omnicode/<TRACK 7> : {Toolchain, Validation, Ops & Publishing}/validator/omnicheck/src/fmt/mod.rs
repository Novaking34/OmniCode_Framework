// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Template-Driven Option A 143-Col Sovereign Auto-Formatter Hub )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/fmt/mod.rs
// @id            omnicode.track7.validator.omnicheck.fmt
// @layer         Track 7: Automated Toolchain - Template-Driven Frame Formatter
// @archetype     operational | template_driven_near_aligned_formatter
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-26
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck` / `omnitool`)
// @role          Orchestrate 20-Profile 3-Tier Option A Formatter & Scorer
// @maturity      Rev 5 5-Block Hardened | Modular Orchestrator Hub
// @chassis       zero-deps | Rust 2024 std-only | 20 profiles / 89 templates
// @scale         O(N) bytes per file; idempotent horizontal padding within tol
// @seams         in: validator/templates/* + cli + core | out: omnicheck fmt
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Loads live templates across 20 profiles (disk first,
//                   embedded fallback) via `profiles`, `zones`, and `engine`.
//                3. Tier 3 Hard Lock: NEVER alters @scripture_*, @principle,
//                   or non-ASCII lines.
//                4. Tier 2 Report-Only: Refuses >100-col active lanes, C `\`
//                   continuations & drift beyond tolerance.
//                5. Distinguishes OnTemplate / NearTemplate / DriftedTemplate
//                   from UntemplatedClassic ([80, 100] & 140) and UntemplatedRaw.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Orchestrates OmniCode's template-driven three-tier Option A (`143+1 LF =
//   144 B`) horizontal auto-formatter and conformance scorer from dedicated
//   leaves (`zones`, `profiles`, `engine`), re-exporting the full public API.
//
//   ### For Everyday Builders & Non-Programmers:
//   Reads all live template blueprints to learn what a cleanly framed file
//   looks like, fixes small spacing slips automatically, protects Scripture
//   seals untouched, and reports how closely any file matches its template.
//
//   ### For Systems Programmers & Toolchain Architects:
//   Separates geometric column primitives (`zones`), 20-profile template
//   hydration (`profiles`), and Tier 1/2/3 line-repair + atomic writes
//   (`engine`) behind a single backward-compatible `omnicheck::fmt` surface.
// =============================================================================

//! Template-driven three-tier Option A (`143`-col) auto-formatter and
//! structural alignment assessor (`omnicheck fmt` / `omnitool fmt`).

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Submodule Mounts & Public Re-Exports )
// =============================================================================

/// Option A line-repair engine and Tier-3 lock guard leaf.
pub mod engine;
/// Option A 20-family template profile catalog leaf.
pub mod profiles;
/// Option A relief-zone and rail tolerance geometry leaf.
pub mod zones;

pub use self::engine::{
    FmtDiagnostic, FmtFileResult, FmtLineDiff, FmtMode, FmtTier, format_option_a_content,
    format_option_a_content_for_path, format_option_a_content_with_options,
    format_option_a_content_with_profile, format_option_a_file,
    format_option_a_file_with_templates,
};
pub use self::profiles::{
    FmtTemplateProfile, FmtTemplateSet, TemplateAlignment, TemplateFamily, TemplatePosture,
    TemplateSource, discover_default_templates_dir,
};
pub use self::zones::{
    DEFAULT_FMT_TOLERANCE, MAX_FMT_TOLERANCE, MIN_FMT_TOLERANCE, parse_tolerance_value,
    should_enforce_cap_junction,
};

use self::profiles::{
    EMBEDDED_C_BLOCKS, EMBEDDED_C_SUB_ORCH_BLOCKS, EMBEDDED_CMAKE_BLOCKS,
    EMBEDDED_CMAKE_MODULE_BLOCKS, EMBEDDED_FRAME_BLOCKS, EMBEDDED_GO_BLOCKS,
    EMBEDDED_GO_CMD_BLOCKS, EMBEDDED_GO_MOD_BLOCKS, EMBEDDED_MAKEFILE_BLOCKS,
    EMBEDDED_MAKEFILE_FORWARDER_BLOCKS, EMBEDDED_RUST_BIN_BLOCKS, EMBEDDED_RUST_BLOCKS,
    EMBEDDED_RUST_MOD_HUB_BLOCKS, EMBEDDED_RUST_TEST_BLOCKS, EMBEDDED_SLATE_BLOCKS,
    EMBEDDED_SLATE_CMAKE_BLOCKS, EMBEDDED_TABLET_BLOCKS, EMBEDDED_TOML_BLOCKS,
    EMBEDDED_TOML_CARGO_BLOCKS, EMBEDDED_TOML_CARGO_CONFIG_BLOCKS,
};
use crate::core::SOVEREIGN_VAULT_COLS;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Block-Concatenation Orchestration Helpers )
// =============================================================================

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

/// Joins 5 template blocks honoring `.tablet` monolithic stone continuity
/// (zero blank lines + deduplicating the shared inter-block T-joint cap).
fn concat_template_blocks_for_family(family: TemplateFamily, blocks: [&str; 5]) -> String {
    if family != TemplateFamily::Tablet {
        return concat_template_blocks(blocks);
    }
    let mut out = String::new();
    let mut prev_last: Option<&str> = None;
    for b in blocks {
        let trimmed = b.trim_end_matches('\n');
        let mut lines = trimmed.lines();
        if let Some(first) = lines.next() {
            if prev_last != Some(first) {
                out.push_str(first);
                out.push('\n');
            }
            let mut last = first;
            for ln in lines {
                out.push_str(ln);
                out.push('\n');
                last = ln;
            }
            prev_last = Some(last);
        }
    }
    out
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Live-Template Self-Audit & Four-Section Ontological Unit Tests )
// =============================================================================

/// Runs self-audit proving all 20 Option A template profiles validate cleanly,
/// score `OnTemplate`, restore perturbed rows, enforce Tier 3, and skip legacy.
///
/// # Errors
/// Returns a static diagnostic string if any template invariant or tier check fails.
pub fn fmt_self_audit() -> Result<(), &'static str> {
    zones::zones_self_audit()?;
    profiles::profiles_self_audit()?;
    engine::engine_self_audit()?;

    let embedded = FmtTemplateSet::load_embedded()
        .map_err(|_| "fmt self-audit failed: embedded template load failed")?;
    for (prof, expect_exec) in [
        (&embedded.rust, true),
        (&embedded.rust_mod_hub, true),
        (&embedded.rust_test, true),
        (&embedded.rust_bin, true),
        (&embedded.c, true),
        (&embedded.c_sub_orchestrator, true),
        (&embedded.toml, false),
        (&embedded.toml_cargo, false),
        (&embedded.toml_cargo_config, false),
        (&embedded.cmake, true),
        (&embedded.cmake_module, true),
        (&embedded.go, true),
        (&embedded.go_mod, false),
        (&embedded.go_cmd, true),
        (&embedded.frame, false),
        (&embedded.slate, false),
        (&embedded.slate_cmake, false),
        (&embedded.tablet, false),
        (&embedded.makefile, true),
        (&embedded.makefile_forwarder, true),
    ] {
        let expect_contracts = 7;
        let tags_24_ok = prof.bedrock_tags.len() == 24;
        if prof.target_cols != SOVEREIGN_VAULT_COLS
            || prof.pillar_idx != 122
            || prof.room_right_idx != 120
            || prof.gutter_width != 17
            || prof.right_cap_len != 21
            || prof.block_markers.len() != 5
            || prof.bedrock_chambers.is_empty()
            || !tags_24_ok
            || prof.bedrock_flow_markers.is_empty()
            || prof.contract_markers.len() != expect_contracts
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
            || !disk.rust_mod_hub.same_target_shape(&embedded.rust_mod_hub)
            || !disk.rust_test.same_target_shape(&embedded.rust_test)
            || !disk.rust_bin.same_target_shape(&embedded.rust_bin)
            || !disk.c.same_target_shape(&embedded.c)
            || !disk
                .c_sub_orchestrator
                .same_target_shape(&embedded.c_sub_orchestrator)
            || !disk.toml.same_target_shape(&embedded.toml)
            || !disk.toml_cargo.same_target_shape(&embedded.toml_cargo)
            || !disk
                .toml_cargo_config
                .same_target_shape(&embedded.toml_cargo_config)
            || !disk.cmake.same_target_shape(&embedded.cmake)
            || !disk.cmake_module.same_target_shape(&embedded.cmake_module)
            || !disk.go.same_target_shape(&embedded.go)
            || !disk.go_mod.same_target_shape(&embedded.go_mod)
            || !disk.go_cmd.same_target_shape(&embedded.go_cmd)
            || !disk.frame.same_target_shape(&embedded.frame)
            || !disk.slate.same_target_shape(&embedded.slate)
            || !disk.slate_cmake.same_target_shape(&embedded.slate_cmake)
            || !disk.tablet.same_target_shape(&embedded.tablet)
            || !disk.makefile.same_target_shape(&embedded.makefile)
            || !disk
                .makefile_forwarder
                .same_target_shape(&embedded.makefile_forwarder)
        {
            return Err("fmt self-audit failed: disk templates diverged from embedded templates");
        }
    }

    for (prof, blocks) in [
        (&embedded.rust, EMBEDDED_RUST_BLOCKS),
        (&embedded.rust_mod_hub, EMBEDDED_RUST_MOD_HUB_BLOCKS),
        (&embedded.rust_test, EMBEDDED_RUST_TEST_BLOCKS),
        (&embedded.rust_bin, EMBEDDED_RUST_BIN_BLOCKS),
        (&embedded.c, EMBEDDED_C_BLOCKS),
        (&embedded.c_sub_orchestrator, EMBEDDED_C_SUB_ORCH_BLOCKS),
        (&embedded.toml, EMBEDDED_TOML_BLOCKS),
        (&embedded.toml_cargo, EMBEDDED_TOML_CARGO_BLOCKS),
        (&embedded.toml_cargo_config, EMBEDDED_TOML_CARGO_CONFIG_BLOCKS),
        (&embedded.cmake, EMBEDDED_CMAKE_BLOCKS),
        (&embedded.cmake_module, EMBEDDED_CMAKE_MODULE_BLOCKS),
        (&embedded.go, EMBEDDED_GO_BLOCKS),
        (&embedded.go_mod, EMBEDDED_GO_MOD_BLOCKS),
        (&embedded.go_cmd, EMBEDDED_GO_CMD_BLOCKS),
        (&embedded.frame, EMBEDDED_FRAME_BLOCKS),
        (&embedded.slate, EMBEDDED_SLATE_BLOCKS),
        (&embedded.slate_cmake, EMBEDDED_SLATE_CMAKE_BLOCKS),
        (&embedded.tablet, EMBEDDED_TABLET_BLOCKS),
        (&embedded.makefile, EMBEDDED_MAKEFILE_BLOCKS),
        (&embedded.makefile_forwarder, EMBEDDED_MAKEFILE_FORWARDER_BLOCKS),
    ] {
        let gold = concat_template_blocks_for_family(prof.family, blocks);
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

    let cmake_mod_gold = concat_template_blocks(EMBEDDED_CMAKE_MODULE_BLOCKS);
    let drifted_cm_mod = cmake_mod_gold
        .replacen("===", "=", 1)
        .replacen("---+", "-+", 1)
        .replacen(" # | || [O.1] INC_GUARD", "# | || [O.1] INC_GUARD", 1);
    let fixed_cm_mod = format_option_a_content_with_profile(
        &drifted_cm_mod,
        DEFAULT_FMT_TOLERANCE,
        &embedded.cmake_module,
    );
    if fixed_cm_mod.formatted != cmake_mod_gold
        || fixed_cm_mod.lines_fixed < 3
        || !fixed_cm_mod.diagnostics.is_empty()
        || fixed_cm_mod.alignment.posture != TemplatePosture::NearTemplate
    {
        return Err(
            "fmt self-audit failed: Tier 1 template repair did not restore CMake module gold",
        );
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
    use std::path::Path;

    use super::zones::is_tier3_immutable_line;
    use super::*;

    fn perturb_line_once(line: &str) -> String {
        for pat in [" // ==| ||", " // | ||", " # ==| ||", " # | ||", " | ||"] {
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

    #[test]
    fn test_fmt_sec1_always_pass_template_roundtrip_and_idempotency() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates valid");

        for (blocks, prof) in [
            (EMBEDDED_RUST_BLOCKS, &set.rust),
            (EMBEDDED_C_BLOCKS, &set.c),
            (EMBEDDED_TOML_BLOCKS, &set.toml),
            (EMBEDDED_TOML_CARGO_BLOCKS, &set.toml_cargo),
            (EMBEDDED_TOML_CARGO_CONFIG_BLOCKS, &set.toml_cargo_config),
            (EMBEDDED_CMAKE_BLOCKS, &set.cmake),
            (EMBEDDED_CMAKE_MODULE_BLOCKS, &set.cmake_module),
            (EMBEDDED_GO_BLOCKS, &set.go),
            (EMBEDDED_FRAME_BLOCKS, &set.frame),
            (EMBEDDED_SLATE_BLOCKS, &set.slate),
            (EMBEDDED_SLATE_CMAKE_BLOCKS, &set.slate_cmake),
            (EMBEDDED_TABLET_BLOCKS, &set.tablet),
            (EMBEDDED_MAKEFILE_BLOCKS, &set.makefile),
            (EMBEDDED_MAKEFILE_FORWARDER_BLOCKS, &set.makefile_forwarder),
        ] {
            for block in blocks {
                let r = format_option_a_content_with_profile(block, DEFAULT_FMT_TOLERANCE, prof);
                assert!(!r.changed && r.diagnostics.is_empty() && !r.skipped_legacy);
                assert_eq!(r.alignment.posture, TemplatePosture::OnTemplateFragment);
                assert_eq!(r.alignment.geometry_pct, 100);
                assert_eq!(
                    r.alignment.alignment_pct, 100,
                    "single-block prefab ({}) missed landmarks: {:?}",
                    prof.family.as_str(),
                    r.alignment.missing_landmarks
                );
            }

            let gold = concat_template_blocks_for_family(prof.family, blocks);
            let mut mutated = Vec::new();
            let mut expected_edits = 0usize;
            for line in gold.lines() {
                let is_target = line.starts_with("// +=")
                    || line.starts_with("# +=")
                    || line.starts_with("+===")
                    || line.starts_with("// || BLOCK ")
                    || line.starts_with("# || BLOCK ")
                    || line.starts_with("|| BLOCK ")
                    || line.starts_with("// || +---[ M.1")
                    || line.starts_with("# || +---[ M.1")
                    || line.starts_with("|| +---[ M.1")
                    || line.starts_with("// || | - -")
                    || line.starts_with("# || | - -")
                    || line.starts_with("|| | - -")
                    || line.starts_with("// || | @file")
                    || line.starts_with("# || | @file")
                    || line.starts_with("|| | @file")
                    || line.starts_with("// ||   + - -")
                    || line.starts_with("# ||   + - -")
                    || line.starts_with("||   + - -")
                    || line.starts_with("// ||   :   For Everyday")
                    || line.starts_with("# ||   :   For Everyday")
                    || line.starts_with("||   :   For Everyday")
                    || line.contains("[POD] END_CF")
                    || line.contains("[B.1] FN_VAL")
                    || line.contains("[C.2] SEAL_ID")
                    || line.contains("[O.1] ID")
                    || line.contains("[O.1] CRATE_NAME")
                    || line.contains("[B.1] T0_NAME")
                    || line.contains("[B.1] FN_BIND")
                    || line.contains("[C.2] POS_1")
                    || line.contains("[C.2.1] POS_1");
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
        let mut zone3_chars = format!("let x = \"{}\";", "a".repeat(95));
        while zone3_chars.len() < 117 {
            zone3_chars.push(' ');
        }
        let z3 = format!("{zone3_chars}// | || [B.1] Z3_REF    ||");
        let z4_code = format!("let cut = \"{}\";", "b".repeat(106));
        let z4 = format!("{z4_code}// | || [B.1] Z4_CUT    ||");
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
        assert_eq!(
            TemplateFamily::for_path(Path::new("x.tablet")),
            TemplateFamily::Tablet
        );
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
            format_option_a_content_with_profile(&tab_buf, DEFAULT_FMT_TOLERANCE, &set.tablet);
        assert!(tab_rep.diagnostics.is_empty(), "diags: {:?}", tab_rep.diagnostics);
        assert_eq!(tab_rep.lines_fixed, 1);
        assert_eq!(tab_rep.formatted.lines().nth(1).unwrap().len(), SOVEREIGN_VAULT_COLS);
    }

    #[test]
    fn test_fmt_sec3_invariants_untemplated_vs_templated_and_parity() {
        let set = FmtTemplateSet::load_default().expect("default templates load");
        let emb = FmtTemplateSet::load_embedded().expect("embedded templates load");
        assert!(set.rust.same_target_shape(&emb.rust));
        assert!(set.rust_mod_hub.same_target_shape(&emb.rust_mod_hub));
        assert!(set.rust_test.same_target_shape(&emb.rust_test));
        assert!(set.rust_bin.same_target_shape(&emb.rust_bin));
        assert!(set.c.same_target_shape(&emb.c));
        assert!(set.toml.same_target_shape(&emb.toml));
        assert!(set.toml_cargo.same_target_shape(&emb.toml_cargo));
        assert!(
            set.c_sub_orchestrator
                .same_target_shape(&emb.c_sub_orchestrator)
        );
        assert!(set.toml_cargo_config.same_target_shape(&emb.toml_cargo_config));
        assert!(set.cmake.same_target_shape(&emb.cmake));
        assert!(set.cmake_module.same_target_shape(&emb.cmake_module));
        assert!(set.go.same_target_shape(&emb.go));
        assert!(set.go_mod.same_target_shape(&emb.go_mod));
        assert!(set.go_cmd.same_target_shape(&emb.go_cmd));
        assert!(set.frame.same_target_shape(&emb.frame));
        assert!(set.slate.same_target_shape(&emb.slate));
        assert!(set.slate_cmake.same_target_shape(&emb.slate_cmake));
        assert!(set.tablet.same_target_shape(&emb.tablet));
        assert!(set.makefile.same_target_shape(&emb.makefile));
        assert!(
            set.makefile_forwarder
                .same_target_shape(&emb.makefile_forwarder)
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("Makefile")),
            TemplateFamily::Makefile
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_forwarder.mk")),
            TemplateFamily::MakefileForwarder
        );

        assert_eq!(TemplateFamily::for_path(Path::new("x.rs")), TemplateFamily::Rust);
        assert_eq!(TemplateFamily::for_path(Path::new("Cargo.toml")), TemplateFamily::TomlCargo);
        assert_eq!(
            TemplateFamily::for_path(Path::new(".cargo/config.toml")),
            TemplateFamily::TomlCargoConfig
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_cargo.toml")),
            TemplateFamily::TomlCargo
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_cargo_config.toml")),
            TemplateFamily::TomlCargoConfig
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block.toml")),
            TemplateFamily::Toml
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("body_block_cargo.toml")),
            TemplateFamily::TomlCargo
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("body_block_cargo_config.toml")),
            TemplateFamily::TomlCargoConfig
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("audit_block_cargo.toml")),
            TemplateFamily::TomlCargo
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("audit_block_cargo_config.toml")),
            TemplateFamily::TomlCargoConfig
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("closing_block_cargo.toml")),
            TemplateFamily::TomlCargo
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("closing_block_cargo_config.toml")),
            TemplateFamily::TomlCargoConfig
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("closing_block.toml")),
            TemplateFamily::Toml
        );
        assert!(emb.toml.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.toml_cargo.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.toml_cargo_config.bedrock_chambers.iter().any(|c| c == "O.0"));
        for blk in EMBEDDED_TOML_BLOCKS
            .iter()
            .chain(EMBEDDED_TOML_CARGO_BLOCKS.iter())
            .chain(EMBEDDED_TOML_CARGO_CONFIG_BLOCKS.iter())
        {
            assert!(!blk.lines().any(|l| l.ends_with("||                 ||")));
            assert!(blk.ends_with('\n'), "TOML template must end with LF");
        }
        assert_eq!(TemplateFamily::for_path(Path::new("mod.rs")), TemplateFamily::RustModHub);
        assert_eq!(TemplateFamily::for_path(Path::new("lib.rs")), TemplateFamily::RustModHub);
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_mod_hub.rs")),
            TemplateFamily::RustModHub
        );
        assert_eq!(TemplateFamily::for_path(Path::new("foo_unit.rs")), TemplateFamily::RustTest);
        assert_eq!(
            TemplateFamily::for_path(Path::new("tests/unit/bar.rs")),
            TemplateFamily::RustTest
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("tests/unit/main.rs")),
            TemplateFamily::RustTest
        );
        assert_eq!(TemplateFamily::for_path(Path::new("src/main.rs")), TemplateFamily::RustBin);
        assert_eq!(
            TemplateFamily::for_path(Path::new("src/bin/omnitool.rs")),
            TemplateFamily::RustBin
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_bin.rs")),
            TemplateFamily::RustBin
        );
        assert_eq!(TemplateFamily::for_path(Path::new("pkg.go")), TemplateFamily::Go);
        assert_eq!(TemplateFamily::for_path(Path::new("main.go")), TemplateFamily::GoCmd);
        assert_eq!(TemplateFamily::for_path(Path::new("cmd/omni/run.go")), TemplateFamily::GoCmd);
        assert_eq!(TemplateFamily::for_path(Path::new("go.mod")), TemplateFamily::GoMod);
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_gomod.go")),
            TemplateFamily::GoMod
        );
        for blk in EMBEDDED_RUST_BLOCKS
            .iter()
            .chain(EMBEDDED_RUST_MOD_HUB_BLOCKS.iter())
            .chain(EMBEDDED_RUST_TEST_BLOCKS.iter())
            .chain(EMBEDDED_RUST_BIN_BLOCKS.iter())
            .chain(EMBEDDED_GO_BLOCKS.iter())
            .chain(EMBEDDED_GO_MOD_BLOCKS.iter())
            .chain(EMBEDDED_GO_CMD_BLOCKS.iter())
        {
            assert!(!blk.lines().any(|l| l.ends_with("||                 ||")));
            assert!(blk.ends_with('\n'), "Rust/Go v0.2.0 template must end with LF");
        }
        let full_rust_go_families: [(&str, [&str; 5], &FmtTemplateProfile); 7] = [
            ("tmpl.rs", EMBEDDED_RUST_BLOCKS, &set.rust),
            ("mod.rs", EMBEDDED_RUST_MOD_HUB_BLOCKS, &set.rust_mod_hub),
            ("foo_unit.rs", EMBEDDED_RUST_TEST_BLOCKS, &set.rust_test),
            ("main.rs", EMBEDDED_RUST_BIN_BLOCKS, &set.rust_bin),
            ("pkg.go", EMBEDDED_GO_BLOCKS, &set.go),
            ("go.mod", EMBEDDED_GO_MOD_BLOCKS, &set.go_mod),
            ("main.go", EMBEDDED_GO_CMD_BLOCKS, &set.go_cmd),
        ];
        for (fname, blocks, prof) in full_rust_go_families {
            let joined = blocks.join("\n");
            let rep = format_option_a_content_with_profile(
                &joined,
                DEFAULT_FMT_TOLERANCE,
                prof,
            );
            assert!(
                !rep.changed && rep.diagnostics.is_empty(),
                "{fname} must format clean: changed={} diags={:?}",
                rep.changed,
                rep.diagnostics
            );
            assert_eq!(
                rep.alignment.posture,
                TemplatePosture::OnTemplate,
                "{fname} must achieve OnTemplate posture"
            );
        }
        assert_eq!(TemplateFamily::for_path(Path::new("x.h")), TemplateFamily::C);
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_sub_orchestrator.h")),
            TemplateFamily::CSubOrchestrator
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("registry.toml")),
            TemplateFamily::Toml
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("track.frame")),
            TemplateFamily::Frame
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("cargo.slate")),
            TemplateFamily::Slate
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("CMakeLists.txt")),
            TemplateFamily::Cmake
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("cmake.slate")),
            TemplateFamily::SlateCmake
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("demo.tablet")),
            TemplateFamily::Tablet
        );
        assert!(emb.frame.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.slate.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.slate_cmake.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.tablet.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert_eq!(emb.tablet.bedrock_tags.len(), 24);
        assert_eq!(emb.tablet.contract_markers.len(), 7);
        for blk in EMBEDDED_FRAME_BLOCKS
            .iter()
            .chain(EMBEDDED_SLATE_BLOCKS.iter())
            .chain(EMBEDDED_SLATE_CMAKE_BLOCKS.iter())
            .chain(EMBEDDED_TABLET_BLOCKS.iter())
        {
            assert!(!blk.lines().any(|l| l.ends_with("||                 ||")));
            assert!(blk.ends_with('\n'), "Frame/Slate/Tablet template must end with LF");
        }
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block.cmake")),
            TemplateFamily::Cmake
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("opening_block_module.cmake")),
            TemplateFamily::CmakeModule
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("closing_block_module.cmake")),
            TemplateFamily::CmakeModule
        );
        assert_eq!(
            TemplateFamily::for_path(Path::new("rules.cmake")),
            TemplateFamily::CmakeModule
        );
        assert!(emb.cmake.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert!(emb.cmake_module.bedrock_chambers.iter().any(|c| c == "O.0"));
        for blk in EMBEDDED_CMAKE_BLOCKS
            .iter()
            .chain(EMBEDDED_CMAKE_MODULE_BLOCKS.iter())
        {
            assert!(!blk.lines().any(|l| l.ends_with("||                 ||")));
            assert!(blk.ends_with('\n'), "CMake template must end with LF");
        }
        assert!(emb.c.bedrock_chambers.iter().any(|c| c == "M.0"));
        assert!(emb.c.bedrock_chambers.iter().any(|c| c == "M.9"));
        assert!(emb.c.bedrock_chambers.iter().any(|c| c == "O.0"));
        assert_eq!(emb.c.bedrock_chambers.len(), 20);
        assert!(emb.c.contract_markers.iter().any(|c| c == "@metadata_contract"));
        for (idx, blk) in EMBEDDED_C_BLOCKS
            .iter()
            .chain(EMBEDDED_C_SUB_ORCH_BLOCKS.iter())
            .enumerate()
        {
            assert!(
                !blk.lines().any(|l| l.ends_with("||                 ||")),
                "EMBEDDED_C*_BLOCKS[{idx}] must have 0 blank gutters"
            );
            assert!(
                blk.ends_with('\n'),
                "EMBEDDED_C*_BLOCKS[{idx}] must end with LF"
            );
        }
        let full_c_families: [(&str, [&str; 5], &FmtTemplateProfile); 5] = [
            ("tmpl.h", EMBEDDED_C_BLOCKS, &set.c),
            (
                "tmpl_sub_orchestrator.h",
                EMBEDDED_C_SUB_ORCH_BLOCKS,
                &set.c_sub_orchestrator,
            ),
            (
                "tmpl.c",
                [
                    include_str!("../../../templates/c/metadata_block.c"),
                    include_str!("../../../templates/c/opening_block.c"),
                    include_str!("../../../templates/c/body_block.c"),
                    include_str!("../../../templates/c/audit_block.c"),
                    include_str!("../../../templates/c/closing_block.c"),
                ],
                &set.c,
            ),
            (
                "tmpl.hpp",
                [
                    include_str!("../../../templates/c/metadata_block.hpp"),
                    include_str!("../../../templates/c/opening_block.hpp"),
                    include_str!("../../../templates/c/body_block.hpp"),
                    include_str!("../../../templates/c/audit_block.hpp"),
                    include_str!("../../../templates/c/closing_block.hpp"),
                ],
                &set.c,
            ),
            (
                "tmpl.cpp",
                [
                    include_str!("../../../templates/c/metadata_block.cpp"),
                    include_str!("../../../templates/c/opening_block.cpp"),
                    include_str!("../../../templates/c/body_block.cpp"),
                    include_str!("../../../templates/c/audit_block.cpp"),
                    include_str!("../../../templates/c/closing_block.cpp"),
                ],
                &set.c,
            ),
        ];
        for (fname, blocks, prof) in full_c_families {
            let joined = blocks.join("\n");
            let rep = format_option_a_content_with_profile(
                &joined,
                DEFAULT_FMT_TOLERANCE,
                prof,
            );
            assert!(
                !rep.changed && rep.diagnostics.is_empty(),
                "{fname} must format clean: changed={} diags={:?}",
                rep.changed,
                rep.diagnostics
            );
            assert_eq!(
                rep.alignment.posture,
                TemplatePosture::OnTemplate,
                "{fname} must achieve OnTemplate posture"
            );
        }

        let frame_gold = format!("+==[ track ]{}+{}+", "=".repeat(110), "=".repeat(19));
        assert_eq!(frame_gold.len(), SOVEREIGN_VAULT_COLS);
        let frame_drifted = format!("+==[ track ]{}+{}+", "=".repeat(108), "=".repeat(19));
        let frame_rep = format_option_a_content_with_profile(
            &format!("{frame_gold}\n{frame_drifted}\n{frame_gold}\n"),
            DEFAULT_FMT_TOLERANCE,
            &set.toml,
        );
        assert!(frame_rep.changed && frame_rep.diagnostics.is_empty());

        let ledger_cap = format!("# +={}+{}+", "=".repeat(118), "=".repeat(19));
        assert_eq!(ledger_cap.len(), SOVEREIGN_VAULT_COLS);
        let ledger_hdr = format!(
            "# || BLOCK 3: BODY BLOCK {}|| [Z:+1] BODY     ||",
            " ".repeat(97)
        );
        let ledger_row_ok = format!(
            "# || +---[ B.0: Ledger Body Map ]{}+ || [REQ] B.0 INDEX ||",
            "-".repeat(87)
        );
        let ledger_row_drift = format!(
            "# || | DOC: WHAT - Drifted width inside ledger card.{}| || [B.0] DOC_WHAT  ||",
            " ".repeat(66)
        );
        assert_eq!(ledger_hdr.len(), SOVEREIGN_VAULT_COLS);
        assert_eq!(ledger_row_ok.len(), SOVEREIGN_VAULT_COLS);
        assert_eq!(ledger_row_drift.len(), SOVEREIGN_VAULT_COLS - 2);
        let hybrid_ledger = format!(
            "{ledger_cap}\n{ledger_hdr}\n{ledger_cap}\n\n\
             {ledger_cap}\n{ledger_row_ok}\n{ledger_row_drift}\n{ledger_cap}\n\n\
             # ---[ B.1.1: DOMAIN 01 ]---\n\
             [[seals]]\n\
             seq = 1\n\
             [groups.demo]\n\
             count = 1\n"
        );
        let ledger_fmt = format_option_a_content_with_profile(
            &hybrid_ledger,
            DEFAULT_FMT_TOLERANCE,
            &set.toml,
        );
        assert!(
            ledger_fmt.changed && ledger_fmt.diagnostics.is_empty(),
            "expected hybrid ledger fmt repair with 0 diagnostics, got {:?}",
            ledger_fmt.diagnostics
        );
        assert!(ledger_fmt.formatted.contains("[[seals]]\nseq = 1\n[groups.demo]\ncount = 1\n"));
        assert!(
            ledger_fmt
                .formatted
                .lines()
                .filter(|l| l.starts_with("# +=") || l.starts_with("# || "))
                .all(|l| l.len() == SOVEREIGN_VAULT_COLS)
        );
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

    #[test]
    fn test_fmt_sec3_bedrock_vs_ext_awareness_and_toml_protection() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates load");
        assert_eq!(set.toml.bedrock_tags.len(), 24);
        assert!(set.toml.bedrock_chambers.iter().any(|c| c == "M.0"));
        assert!(set.toml.bedrock_chambers.iter().any(|c| c == "M.9"));
        assert!(set.toml.contract_markers.iter().any(|c| c == "@metadata_contract"));

        let base_toml = concat_template_blocks(EMBEDDED_TOML_BLOCKS);
        let base =
            format_option_a_content_with_profile(&base_toml, DEFAULT_FMT_TOLERANCE, &set.toml);
        let status_body = "@status        verified_probe | custom Option A tag";
        let status_cell = format!("| {status_body:<113}|");
        let custom_tag = format!("# || {status_cell} ||{:<17}||\n", " [EXT] STATUS");
        let m10_banner = "M.10: EXPLORATORY TELEMETRY DRAWER ] ";
        let m10_drawer = format!("# || +---[ {m10_banner:-<109}+ ||{:<17}||\n", " [EXT] M.10");
        let hdr_m10 = "# ||   + - [ M.7";
        let mut ext_toml =
            base_toml.replacen("# || | @tags", &format!("{custom_tag}# || | @tags"), 1);
        ext_toml = ext_toml.replacen(hdr_m10, &format!("{m10_drawer}{hdr_m10}"), 1);
        assert!(ext_toml.contains("M.10: EXPLORATORY TELEMETRY DRAWER"));

        let clean =
            format_option_a_content_with_profile(&ext_toml, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert!(clean.diagnostics.is_empty(), "diags: {:?}", clean.diagnostics);
        assert_eq!(clean.alignment.geometry_pct, 100);
        assert_eq!(clean.alignment.structure_pct, 100);
        assert_eq!(clean.alignment.bedrock_tags_matched, 24);
        assert_eq!(
            clean.alignment.ext_tags_count,
            base.alignment.ext_tags_count + 1
        );
        assert_eq!(
            clean.alignment.ext_chambers_count,
            base.alignment.ext_chambers_count + 1
        );

        let legacy_missing = ext_toml
            .replace("M.0", "MX0")
            .replace("M.9", "MX9")
            .replace("@metadata_contract", "legacy_note_marker")
            .replace("METADATA --> OPENING", "LEGACY_X --> OPENING");
        let leg =
            format_option_a_content_with_profile(&legacy_missing, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert!(leg.alignment.structure_pct < 100);
        for tok in ["M.0", "M.9", "@metadata_contract", "METADATA --> OPENING"] {
            assert!(
                leg.alignment.missing_landmarks.iter().any(|m| m == tok),
                "expected missing {tok} in {:?}",
                leg.alignment.missing_landmarks
            );
        }

        let drift_status_cell = format!("| {status_body:<111}|");
        let drift_m10 = format!("# || +---[ {m10_banner:-<107}+ ||{:<17}||\n", " [EXT] M.10");
        let drifted = ext_toml
            .replacen(&status_cell, &drift_status_cell, 1)
            .replacen(&m10_drawer, &drift_m10, 1)
            .replacen(
                "wx_safe=true | no_leak=true      :",
                "wx_safe=true | no_leak=true    :",
                1,
            );
        let repaired =
            format_option_a_content_with_profile(&drifted, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert!(repaired.changed && repaired.diagnostics.is_empty());
        assert_eq!(repaired.lines_fixed, 3);
        assert!(repaired.formatted.contains(status_body));
        assert!(repaired.formatted.contains("M.10: EXPLORATORY TELEMETRY DRAWER"));
        assert!(repaired.formatted.contains("wx_safe=true | no_leak=true"));
        for line in repaired.formatted.lines().filter(|l| !l.trim().is_empty()) {
            assert_eq!(line.len(), SOVEREIGN_VAULT_COLS);
        }
    }

    #[test]
    fn test_fmt_sec3_hybrid_block_scoped_option_a_and_classic_blocks() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates load");
        let block1 = EMBEDDED_TOML_BLOCKS[0];
        let bar = format!("# {}\n", "=".repeat(78));
        let mut buf = String::from(block1);
        buf.push('\n');
        buf.push_str(&bar);
        buf.push_str("# BLOCK 2: OPENING BLOCK\n");
        buf.push_str(&bar);
        buf.push_str("[ledger]\nalgorithm = \"ALGO-02\"\n\n");
        buf.push_str(&bar);
        buf.push_str("# BLOCK 3: BODY BLOCK\n");
        buf.push_str(&bar);
        buf.push_str("[[seals]]\nseq = 1\n\n");
        buf.push_str(&bar);
        buf.push_str("# BLOCK 4: AUDIT PROCEDURES BLOCK\n");
        buf.push_str(&bar);
        buf.push_str("[audit.ledger]\nexpected_entries = 1\n\n");
        buf.push_str(&bar);
        buf.push_str("# BLOCK 5: CLOSING BLOCK\n");
        buf.push_str(&bar);
        buf.push_str("[closing.seal]\nt4_state = \"+1:PROCEED\"\n");

        let clean = format_option_a_content_with_profile(&buf, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert!(
            !clean.changed && clean.diagnostics.is_empty(),
            "unexpected diags: {:?}",
            clean.diagnostics
        );
        assert_eq!(clean.alignment.posture, TemplatePosture::OnTemplateFragment);
        assert_eq!(clean.alignment.geometry_pct, 100);

        let drifted = buf.replacen("# || | @wx_safe", "# || | drifted_b1", 1);
        let bad_line = drifted
            .lines()
            .position(|l| l.contains("drifted_b1"))
            .unwrap()
            + 1;
        let bad_s = drifted.replacen(
            &drifted.lines().nth(bad_line - 1).unwrap().to_string(),
            "# || | drifted_short_in_framed_block1 ||                 ||",
            1,
        );
        let bad = format_option_a_content_with_profile(&bad_s, DEFAULT_FMT_TOLERANCE, &set.toml);
        assert_eq!(bad.alignment.posture, TemplatePosture::DriftedTemplate);
        assert!(
            bad.diagnostics
                .iter()
                .any(|d| d.line == bad_line && d.tier == FmtTier::Tier2ReportOnly)
        );
    }

    #[test]
    fn test_fmt_sec3_commented_hull_cap_pillar_junction_repair() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates load");
        let unbroken = format!("# +{}+", "=".repeat(139));
        assert_eq!(unbroken.len(), SOVEREIGN_VAULT_COLS);
        let row = format!("# || {} || [Z:+1] AUDIT    ||", " ".repeat(116));
        let buf = format!("{unbroken}\n{row}\n{unbroken}\n");

        let fixed = format_option_a_content_for_path(
            Path::new("track.toml"),
            &buf,
            DEFAULT_FMT_TOLERANCE,
            &set.toml,
        );
        assert!(fixed.diagnostics.is_empty(), "diags: {:?}", fixed.diagnostics);
        assert_eq!(fixed.lines_fixed, 2);
        let cap0 = fixed.formatted.lines().next().unwrap();
        assert_eq!(cap0.as_bytes()[set.toml.pillar_idx], b'+');
        assert_eq!(cap0.len(), SOVEREIGN_VAULT_COLS);

        let slate = format_option_a_content_for_path(
            Path::new("cargo.slate"),
            &buf,
            DEFAULT_FMT_TOLERANCE,
            &set.toml,
        );
        assert!(!slate.changed && slate.diagnostics.is_empty());
    }

    #[test]
    fn test_fmt_sec3_multiline_docstring_window_clean_trim_and_reject() {
        let set = FmtTemplateSet::load_embedded().expect("embedded templates load");
        let cap = EMBEDDED_C_BLOCKS[2].lines().next().unwrap();
        let close = format!("{:<117}// | || {:<16}||", " */", "[B.2] DOC_FN");
        let fn_ln = format!("{:<117}// | || {:<16}||", "int step(int a, int b);", "[B.2] FN_STP");

        let clean = format!(
            "{cap}\n/**\n * @brief Step batch.\n * @param[in] a First.\n \
             * @param[in] b Second.\n{close}\n{fn_ln}\n{cap}\n"
        );
        let r_clean = format_option_a_content_with_profile(&clean, DEFAULT_FMT_TOLERANCE, &set.c);
        assert!(!r_clean.changed && r_clean.diagnostics.is_empty(), "{:?}", r_clean.diagnostics);
        assert_eq!(r_clean.alignment.posture, TemplatePosture::OnTemplateFragment);

        let trail = format!(
            "{cap}\n/**\n * @brief Step batch.   \n{close}\n{fn_ln}\n{cap}\n"
        );
        let r_trail = format_option_a_content_with_profile(&trail, DEFAULT_FMT_TOLERANCE, &set.c);
        assert!(r_trail.changed && r_trail.diagnostics.is_empty(), "{:?}", r_trail.diagnostics);
        assert!(r_trail.formatted.contains("\n * @brief Step batch.\n"));

        let wide_body = format!(" * {}", "x".repeat(100));
        let too_wide = format!("{cap}\n/**\n{wide_body}\n{close}\n{cap}\n");
        let r_wide = format_option_a_content_with_profile(&too_wide, DEFAULT_FMT_TOLERANCE, &set.c);
        assert!(
            r_wide
                .diagnostics
                .iter()
                .any(|d| d.tier == FmtTier::Tier2ReportOnly && d.message.contains("100")),
            "{:?}",
            r_wide.diagnostics
        );

        let unclosed = format!("{cap}\n/**\n * @brief Never closed.\n{cap}\n");
        let r_unc = format_option_a_content_with_profile(&unclosed, DEFAULT_FMT_TOLERANCE, &set.c);
        assert!(
            r_unc
                .diagnostics
                .iter()
                .any(|d| d.tier == FmtTier::Tier2ReportOnly && d.message.contains("Unclosed")),
            "{:?}",
            r_unc.diagnostics
        );
    }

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
