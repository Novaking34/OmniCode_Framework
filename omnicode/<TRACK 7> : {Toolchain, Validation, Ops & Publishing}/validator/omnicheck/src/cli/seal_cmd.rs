// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 7 CLI Seal & Scripture Study Subcommand Leaf )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/cli/seal_cmd.rs
// @id            omnicode.track7.validator.omnicheck.cli.seal_cmd
// @layer         Track 7: Automated Toolchain - Rung 7 CLI Seal Command Leaf
// @archetype     operational | zero_dep_cli_seal
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Drive `omnicheck seal` (--study, --verify, --mint, --remint)
// @maturity      Rev 5 5-Block Hardened CLI Seal Command Leaf
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(F) over target files or O(V) over Track 3 study corpus
// @seams         parent: cli/mod.rs | below: crate::scripture, crate::auditors
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Mode A/B safe dispatch through `crate::scripture` public seams.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Hosts `omnicheck seal` subcommand execution (`--study`, `--ground`,
//   `--verify`, `--mint`, `--remint`), pre-mint Rev 5 file evaluation, and
//   width-preserving in-place `@scripture_seal` token replacement.
//
//   ### For Everyday Builders & Non-Programmers:
//   Runs Scripture study searches publicly and manages V2 seals on workstations.
//
//   ### For Systems Programmers & Crate Architects:
//   Isolates sealing CLI orchestration cleanly from general auditor dispatch.
// =============================================================================

//! Rung 7 `omnicheck seal` subcommand leaf for `omnicheck::cli`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Standard Library, Peer & Crate Imports )
// =============================================================================

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use super::args::{GlobalOpts, OutputFormat, SealCmd};
use super::bundles::{BundleKind, expand_path_bundles};
use crate::core::CheckReport;
use crate::fmt::{DEFAULT_FMT_TOLERANCE, FmtTemplateSet};
use crate::rules::{RuleSet, discover_default_rules_dir};

/// Seal subcommand revision pin (`Rev 5`).
pub const CLI_SEAL_CMD_REV: u32 = 5;

struct MintWitnessTriad<'a> {
    kjv: crate::scripture::LoadedWitness,
    web: crate::scripture::LoadedWitness,
    third: crate::scripture::ThirdKeyWitness,
    third_text: String,
    _marker: std::marker::PhantomData<&'a ()>,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Pre-Mint Evaluation, In-Place Seal Updater & `seal` Subcommand Executor )
// =============================================================================

/// Returns `true` when the active build supports local ALGO-02 cryptographic minting.
#[must_use]
pub const fn can_mint_local_seals() -> bool {
    crate::scripture::cipher_seam::is_local_cipher_available()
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
        MetadataFileKind::Md
        | MetadataFileKind::OmniTape
        | MetadataFileKind::Shell
        | MetadataFileKind::Json
        | MetadataFileKind::Jsonc
        | MetadataFileKind::Generic => {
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
pub(crate) fn replace_scripture_seal_in_place(text: &str, new_seal: &str) -> Option<String> {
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
pub(crate) fn execute_seal_command(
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
        SEAL_MATURITY, ScriptureLedger, SealMode, SealVersion, StudyOptions,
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

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(CLI_SEAL_CMD_REV == 5);

/// Verifies Mode A/B seal-command capability parity for `cli::seal_cmd`.
///
/// # Errors
/// Returns a static diagnostic string if capability parity drifts.
pub fn seal_cmd_self_audit() -> Result<(), &'static str> {
    if can_mint_local_seals() != cfg!(omni_has_local_cipher) {
        return Err("cli::seal_cmd self-audit failed: Mode A/B parity drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `cli::seal_cmd`.
pub const CLI_SEAL_CMD_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.seal_cmd";
