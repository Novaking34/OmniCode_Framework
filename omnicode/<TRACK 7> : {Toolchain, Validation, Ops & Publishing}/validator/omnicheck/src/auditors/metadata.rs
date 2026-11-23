// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Sovereign Metadata Vault, Three-Tier & CMake Format Auditor )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/metadata.rs
// @id            omnicode.track7.validator.omnicheck.auditors.metadata
// @layer         Track 7: Automated Toolchain - Sovereign Metadata Auditor
// @archetype     operational | sovereign_metadata_validator
// @version       0.1.3-dev
// @coordinate    13% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-11-22
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Classify Metadata Conformance, Validate 140-Col Vaults & Seals
// @maturity      Rev 5 5-Block Hardened | 3-Tier Sovereign Metadata Auditor
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) single-pass Block 1/5 Vault extractor + O(1) seal check
// @seams         in: core + rules + scripture | out: all format auditors + cli
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Classifies every audited file into -1:ROLLBACK (FAILED),
//                   0:PASSED_OUTDATED, or +1:STANDARD cleanly.
//                3. Verifies 140-col Z-relief Vault geometry (120 + 20) &
//                   live Track 3 OMNI-SEAL-V1 (TESTING) decryption when claimed.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Centralizes Block 1 / Block 5 Metadata Vault auditing across all OmniCode
//   file formats (`.toml`, `.frame`, `.slate`, `CMakeLists.txt`, `.adoc`, `.rs`,
//   `.c`/`.h`, `.omni`/`.tape`, `.tablet`) while respecting each format's syntax
//   skin, distinguishing outdated-but-clean Rev 5 files from hard failures or
//   full 140-col Sovereign Vellum STANDARD vaults.
//
//   ### For Everyday Builders & Non-Programmers:
//   Prevents breaking older valid files during an upgrade while clearly marking
//   which files pass as legacy (`0:PASSED_OUTDATED`), which pass the full new
//   standard (`+1:STANDARD`), and which have broken fields (`-1:ROLLBACK`).
//
//   ### For Systems Programmers & Validator Architects:
//   Performs unified border-stripping over native comment skins, validates
//   `140`-col / col-120 gutter pillar alignment (`Z=+1 / Z=0 / Z=-1`), verifies
//   `YYYY-MM-DD` lifecycle causality, and invokes `scripture::unseal_metadata_payload`
//   against Track 3 KJV/WEB witness texts + Block 5 WEB Decrypting Echoes.
// =============================================================================

//! Sovereign Vellum Metadata Vault & three-tier conformance auditor.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Auditor Identifier, Format Taxonomy & Extracted Metadata Structs )
// =============================================================================

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::core::{
    CheckReport, MetadataTier, audit_common_hygiene_with_rules, is_block_banner_line,
    strip_vault_comment_prefix,
};
use crate::rules::RuleSet;
use crate::scripture::{
    ScriptureLedger, discover_default_ledger_path, discover_scripture_root, is_valid_seal_syntax,
    load_witness_from_store, unseal_metadata_payload,
};

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const METADATA_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.metadata";

/// Language skin classification guiding format-aware metadata extraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataFileKind {
    /// AsciiDoc manual or specification (`.adoc`).
    Adoc,
    /// TOML manifest or rule data contract (`.toml`).
    Toml,
    /// Sealed 100-column Sovereign Vellum vault (`.tablet`).
    Tablet,
    /// Architectural context timber frame (`.frame`).
    Frame,
    /// Double-bracket working roster (`.slate`).
    Slate,
    /// CMake build orchestration manifest (`CMakeLists.txt`).
    Cmake,
    /// Rust source or test module (`.rs`).
    Rust,
    /// C or C++ header or source (`.c`, `.h`, `.cpp`, `.hpp`).
    C,
    /// Native OmniCode object or ribbon source (`.omni`, `.tape`).
    OmniTape,
}

impl MetadataFileKind {
    /// Detects [`MetadataFileKind`] deterministically from file name or extension.
    pub fn from_path(path: &Path) -> Self {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if name == "CMakeLists.txt" || name.ends_with(".cmake") {
            return Self::Cmake;
        }
        match path.extension().and_then(|s| s.to_str()).unwrap_or("") {
            "adoc" => Self::Adoc,
            "toml" => Self::Toml,
            "tablet" => Self::Tablet,
            "frame" => Self::Frame,
            "slate" => Self::Slate,
            "rs" => Self::Rust,
            "c" | "h" | "cpp" | "hpp" => Self::C,
            "omni" | "tape" => Self::OmniTape,
            _ => Self::Toml,
        }
    }

    /// Returns `true` when this format supports full `140`-col Block 1 Vaults.
    pub const fn supports_vault_140(self) -> bool {
        let _ = self;
        true
    }
}

/// Extracted Block 1 & Block 5 Sovereign Metadata attributes for one file.
#[derive(Debug, Clone, Default)]
pub struct ExtractedMetadata {
    /// Key-value `@tag` map (lowercased key without `@`, trimmed value).
    pub tags: BTreeMap<String, String>,
    /// Optional explicit `@group` tag anchoring `ALGO-02` cluster affinity.
    pub group: Option<String>,
    /// Any explicitly declared `@key` lines with empty values (`line_no, tag`).
    pub empty_tags: Vec<(usize, String)>,
    /// Line number if legacy single `@date` tag is present.
    pub bare_date_line: Option<usize>,
    /// Detected `M.1`..`M.8` chamber markers inside Block 1.
    pub modules_found: Vec<String>,
    /// Detected `Z=+1`, `Z=0`, `Z=-1` markers inside Block 1.
    pub z_markers_found: Vec<String>,
    /// True if dual-audience `PURPOSE & ARCHITECTURAL ROLE` is present in Block 1.
    pub has_purpose_dual_audience: bool,
    /// True if Block 1 opens a `vault_cols`-wide (`140`-col) `+===...===+` hull.
    pub has_140_vault_hull: bool,
    /// Line-level geometry faults observed inside a declared `140`-col Block 1 Vault.
    pub vault_geometry_errors: Vec<(usize, String)>,
    /// True if Block 5 holds a WEB Echo (`@scripture_web_echo` / `[SCRIPTURE:WEB:ECHO]`).
    pub has_block5_web_echo: bool,
    /// Extracted Block 5 WEB echo line content.
    pub block5_echo_line: String,
}

/// Complete three-tier assessment outcome for a single audited file.
#[derive(Debug, Clone)]
pub struct MetadataAssessment {
    /// Final three-tier classification (`Standard`, `AlignedOutdated`, `Misaligned`).
    pub tier: MetadataTier,
    /// Parsed Sovereign Metadata fields and geometry flags.
    pub extracted: ExtractedMetadata,
    /// Explicit upgrade debt reasons when `tier != Standard`.
    pub gaps: Vec<String>,
    /// `true` when live Track 4 cryptographic unseal ran and succeeded.
    pub seal_verified_crypto: bool,
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Extraction, 140-Col Z-Depth Geometry, Seal Verification & CMake Auditor )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Format-Aware Block 1 / Block 5 Metadata Extractor
// -----------------------------------------------------------------------------

/// Extracts Block 1 tags, M.1..M.8 chambers, Z-markers, `140`-col geometry,
/// and Block 5 WEB Echoes cleanly across any OmniCode language skin.
pub fn extract_metadata_with_rules(
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
) -> ExtractedMetadata {
    let mut meta = ExtractedMetadata::default();
    let lines: Vec<&str> = text.lines().collect();

    let block2_idx = lines
        .iter()
        .position(|l| is_block_banner_line(l, "BLOCK 2:"))
        .unwrap_or(lines.len());
    let block5_idx = lines
        .iter()
        .position(|l| is_block_banner_line(l, "BLOCK 5:"))
        .unwrap_or(lines.len());

    let block1_lines = &lines[..block2_idx];
    if kind.supports_vault_140() {
        inspect_block1_vault_geometry(block1_lines, rules, &mut meta);
    }

    let mut has_purpose = false;
    let mut has_everyday = false;
    let mut has_systems = false;

    for (idx, raw_line) in block1_lines.iter().enumerate() {
        let line_no = idx + 1;
        let inner = strip_metadata_line_decor(raw_line, rules.vault_cols);

        for m in &rules.meta_standard_modules {
            if contains_module_token(&inner, m) && !meta.modules_found.contains(m) {
                meta.modules_found.push(m.clone());
            }
        }
        for z in &rules.meta_z_markers {
            if (raw_line.contains(z.as_str()) || contains_z_compact(raw_line, z))
                && !meta.z_markers_found.contains(z)
            {
                meta.z_markers_found.push(z.clone());
            }
        }

        if inner.contains("PURPOSE & ARCHITECTURAL ROLE") {
            has_purpose = true;
        }
        if inner.contains("For Everyday Builders") {
            has_everyday = true;
        }
        if inner.contains("For Systems") || inner.contains("Architect") {
            has_systems = true;
        }

        if let Some(after_at) = inner.strip_prefix('@') {
            parse_at_tag_line(after_at, line_no, &mut meta);
        }
    }

    if kind == MetadataFileKind::Tablet {
        extract_tablet_fallback_tags(block1_lines, &mut meta);
    }
    meta.has_purpose_dual_audience = has_purpose && has_everyday && has_systems;

    for raw_line in &lines[block5_idx..] {
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);
        if clean.starts_with("@scripture_web_echo")
            || clean.contains("[SCRIPTURE:WEB:ECHO]")
            || clean.starts_with("scripture_web_echo")
        {
            meta.has_block5_web_echo = true;
            if meta.block5_echo_line.is_empty() {
                meta.block5_echo_line = clean;
            }
        }
    }

    meta
}

/// Checks whether `line` contains module token like `M.1:` or `[M.1]`.
fn contains_module_token(line: &str, module_id: &str) -> bool {
    let colon = format!("{module_id}:");
    let bracket = format!("[{module_id}]");
    let space = format!("{module_id} ");
    line.contains(&colon) || line.contains(&bracket) || line.contains(&space)
}

/// Checks gutter tag forms like `[Z:+1]` alongside `Z=+1`.
pub(crate) fn contains_z_compact(line: &str, z_marker: &str) -> bool {
    let bracketed = format!("[{}]", z_marker.replace('=', ":"));
    line.contains(&bracketed)
}

/// Strips language comment leaders, right-hand Outer Gutter after col 119,
/// and concentric Vault wall characters (`|`, `:`) to expose clean text.
pub(crate) fn strip_metadata_line_decor(line: &str, vault_cols: usize) -> String {
    let body = strip_vault_comment_prefix(line);
    let left_court = if line.len() == vault_cols
        && let Some(pillar) = line.get(119..121)
        && (pillar == "||" || pillar == "+=")
    {
        strip_vault_comment_prefix(&line[..119])
    } else {
        body
    };

    let mut s = left_court.trim();
    loop {
        let before = s;
        s = s
            .trim_start_matches('|')
            .trim_start_matches(':')
            .trim_start();
        s = s.trim_end_matches('|').trim_end_matches(':').trim_end();
        if s.len() == before.len() {
            break;
        }
    }
    s.to_string()
}

fn parse_at_tag_line(after_at: &str, line_no: usize, meta: &mut ExtractedMetadata) {
    let mut split_at = after_at.len();
    for (idx, b) in after_at.bytes().enumerate() {
        if !(b.is_ascii_alphanumeric() || b == b'_') {
            split_at = idx;
            break;
        }
    }
    let key = after_at[..split_at].to_ascii_lowercase();
    if key.is_empty() {
        return;
    }
    let mut val = after_at[split_at..].trim();
    for op in [":=", "=>"] {
        if let Some(rest) = val.strip_prefix(op) {
            val = rest.trim();
            break;
        }
    }
    if val.len() >= 2 && val.starts_with('"') && val.ends_with('"') {
        val = val[1..val.len() - 1].trim();
    }
    if key == "date" {
        meta.bare_date_line = Some(line_no);
    }
    if val.is_empty() {
        if key != "invariants" {
            meta.empty_tags.push((line_no, key));
        }
        return;
    }
    if key == "group" {
        meta.group = Some(val.to_string());
    }
    meta.tags.entry(key).or_insert_with(|| val.to_string());
}

fn extract_tablet_fallback_tags(block1_lines: &[&str], meta: &mut ExtractedMetadata) {
    for line in block1_lines {
        if line.len() != 100 || !line.starts_with("| | ") {
            continue;
        }
        let inner = line[4..74].trim();
        if let Some((k, v)) = inner.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim();
            if !key.is_empty() && !val.is_empty() {
                meta.tags
                    .entry(key)
                    .or_insert_with(|| val.to_string());
            }
        }
    }
}

fn inspect_block1_vault_geometry(
    block1_lines: &[&str],
    rules: &RuleSet,
    meta: &mut ExtractedMetadata,
) {
    let is_wide_cap = |l: &&str| -> bool {
        let b = strip_vault_comment_prefix(l);
        l.len() > rules.max_line_cols
            && b.starts_with("+===")
            && b.ends_with('+')
            && b.len() > rules.max_line_cols
    };

    let Some(open_idx) = block1_lines.iter().position(is_wide_cap) else {
        return;
    };
    meta.has_140_vault_hull = true;

    let mut close_idx = open_idx;
    for (idx, raw_line) in block1_lines.iter().enumerate().skip(open_idx + 1) {
        let b = strip_vault_comment_prefix(raw_line);
        if b.starts_with("+==[") {
            break;
        }
        if is_wide_cap(raw_line) {
            close_idx = idx;
        } else if !(b.starts_with("||") || b.starts_with('|') || b.starts_with('+')) {
            break;
        }
    }
    if close_idx <= open_idx {
        meta.vault_geometry_errors.push((
            open_idx + 1,
            "Block 1 Sovereign Vault opens without closing `+===...===+` cap".into(),
        ));
        return;
    }

    meta.vault_geometry_errors.extend(inspect_sovereign_140_span(
        &block1_lines[open_idx..=close_idx],
        open_idx + 1,
        "Vault",
        rules.vault_cols,
    ));
}

/// Validates exact `vault_cols` width, col-`120..121` pillar continuity, and right
/// `||` walls across any `140`-col Sovereign Vellum frame span (`Block 1` Vault or
/// `Block 2` Opening Vestibule).
pub(crate) fn inspect_sovereign_140_span(
    span: &[&str],
    start_line_no: usize,
    label: &str,
    vault_cols: usize,
) -> Vec<(usize, String)> {
    let mut errs = Vec::new();
    for (rel_idx, raw_line) in span.iter().enumerate() {
        let line_no = start_line_no + rel_idx;
        if raw_line.len() != vault_cols {
            errs.push((
                line_no,
                format!(
                    "Sovereign {label} line width {} != canonical {vault_cols} cols",
                    raw_line.len()
                ),
            ));
            continue;
        }
        let b = raw_line.as_bytes();
        let trimmed = strip_vault_comment_prefix(raw_line);
        if trimmed.starts_with("+==") {
            let col120 = b[119];
            if !(col120 == b'=' || col120 == b'+') {
                errs.push((
                    line_no,
                    format!("{label} horizontal hull malformed across col 120 pillar joint"),
                ));
            }
            if !trimmed.ends_with('+') {
                errs.push((
                    line_no,
                    format!("{label} horizontal hull missing closing '+' at col {vault_cols}"),
                ));
            }
        } else {
            let pillar = &raw_line[119..121];
            if pillar != "||" {
                errs.push((
                    line_no,
                    format!(
                        "{label} missing col 120..121 gutter pillar `||` (found '{pillar}')"
                    ),
                ));
            }
            if !trimmed.ends_with("||") {
                errs.push((
                    line_no,
                    format!("{label} row missing right Outer Gutter wall `||` at col {vault_cols}"),
                ));
            }
        }
    }
    errs
}

/// Validates any full `140`-col Sovereign Terminal-Image span (`Block 2` Opening
/// or `Block 3` Body): hull geometry, `<= max_line_cols` active code lanes, and
/// balanced closed `Z=0` / `Z=-1` inner boxes.
pub(crate) fn inspect_framed_image_span(
    span: &[&str],
    start_ln: usize,
    label: &str,
    is_frame: bool,
    rules: &RuleSet,
) -> Vec<(usize, String)> {
    let mut errs = inspect_sovereign_140_span(span, start_ln, label, rules.vault_cols);
    let mut z0_open = 0usize;
    let mut zm1_open = 0usize;

    for (rel_idx, &raw_line) in span.iter().enumerate() {
        let line_no = start_ln + rel_idx;
        if raw_line.len() != rules.vault_cols || raw_line.get(119..121) != Some("||") {
            continue;
        }
        let body = strip_vault_comment_prefix(raw_line);
        let is_hull_row = body.starts_with("+==") || body.starts_with("||");

        if !is_hull_row {
            let valid_framed = crate::core::is_sovereign_framed_code_line(
                raw_line,
                rules.max_line_cols,
                rules.vault_cols,
            );
            if !valid_framed {
                let kind_note = if is_frame {
                    "frame interior row (<= 100-col payload closed by col-118 `|`)"
                } else {
                    "active code lane (<= 100-col code closed by col-118 `# |`)"
                };
                errs.push((line_no, format!("{label} violates {kind_note}")));
            }
            continue;
        }

        let court = strip_vault_comment_prefix(&raw_line[..119]).trim();
        let inner = court.trim_start_matches("||").trim();
        let is_solid_box_floor = inner.starts_with("+---")
            && !inner.contains('[')
            && inner.ends_with('+')
            && inner.len() >= 6
            && inner[1..inner.len() - 1].bytes().all(|b| b == b'-');
        if inner.starts_with("+---[") && inner.ends_with('+') {
            z0_open += 1;
        } else if is_solid_box_floor {
            if z0_open == 0 {
                errs.push((
                    line_no,
                    format!("{label} closes Z=0 chamber box without matching `+---[ ... ]---+`"),
                ));
            } else {
                z0_open -= 1;
            }
        } else if inner.starts_with("+ - [") && inner.ends_with('+') {
            zm1_open += 1;
        } else if inner.starts_with("+ - -") && !inner.contains('[') && inner.ends_with('+') {
            if zm1_open == 0 {
                errs.push((
                    line_no,
                    format!("{label} closes Z=-1 sanctuary box without matching `+ - [ ... ]`"),
                ));
            } else {
                zm1_open -= 1;
            }
        }
    }

    let end_ln = start_ln + span.len().saturating_sub(1);
    if z0_open > 0 {
        errs.push((
            end_ln,
            format!("{label} leaves {z0_open} unclosed Z=0 chamber box(es)"),
        ));
    }
    if zm1_open > 0 {
        errs.push((
            end_ln,
            format!("{label} leaves {zm1_open} unclosed Z=-1 sanctuary box(es)"),
        ));
    }
    errs
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Three-Tier Classifier & Cryptographic Unseal Gate
// -----------------------------------------------------------------------------

/// Audits Block 1 & Block 5 metadata for one file, pushing hard errors on
/// `FAILED` violations and recording telemetry counters cleanly on `report`.
pub fn audit_metadata_with_rules(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    report: &mut CheckReport,
) -> MetadataAssessment {
    let meta = extract_metadata_with_rules(text, kind, rules);
    let mut hard_errors: Vec<(Option<usize>, String)> = Vec::new();
    let mut gaps: Vec<String> = Vec::new();

    for (line_no, key) in &meta.empty_tags {
        hard_errors.push((
            Some(*line_no),
            format!("Declared metadata tag '@{key}' has empty value"),
        ));
    }

    if let Some(created) = meta.tags.get("created")
        && !is_valid_iso_date_prefix(created)
    {
        hard_errors.push((
            None,
            format!("Invalid @created ISO date '{created}' (YYYY-MM-DD required)"),
        ));
    }
    if let Some(updated) = meta.tags.get("updated") {
        if !is_valid_iso_date_prefix(updated) {
            hard_errors.push((
                None,
                format!("Invalid @updated ISO date '{updated}' (YYYY-MM-DD required)"),
            ));
        } else if let Some(created) = meta.tags.get("created")
            && is_valid_iso_date_prefix(created)
            && updated[..10] < created[..10]
        {
            hard_errors.push((
                None,
                format!(
                    "@updated date '{}' precedes @created date '{}'",
                    &updated[..10],
                    &created[..10]
                ),
            ));
        }
    }

    let kjv_tag = meta.tags.get("scripture_kjv").map(String::as_str);
    let web_tag = meta.tags.get("scripture_web").map(String::as_str);
    let seal_tag = meta.tags.get("scripture_seal").map(String::as_str);

    if kjv_tag.is_some() != web_tag.is_some() {
        hard_errors.push((
            None,
            concat!(
                "Asymmetric dual-witness pair incomplete: ",
                "both @scripture_kjv and @scripture_web required"
            )
            .into(),
        ));
    }
    if (kjv_tag.is_some() || web_tag.is_some()) && seal_tag.is_none() {
        hard_errors.push((
            None,
            "Scripture witness citations declared without @scripture_seal cryptographic binding"
                .into(),
        ));
    }

    let mut seal_verified_crypto = false;
    if let Some(seal_val) = seal_tag {
        if !is_valid_seal_syntax(seal_val)
            || !seal_val.starts_with(&format!("{}:", rules.meta_seal_prefix))
        {
            hard_errors.push((
                None,
                format!(
                    "Malformed @scripture_seal '{seal_val}' (expected {}:<16hex>:<48hex>)",
                    rules.meta_seal_prefix
                ),
            ));
        } else {
            let Some(kjv_ref) = kjv_tag else {
                hard_errors.push((None, "@scripture_seal missing @scripture_kjv".into()));
                return finalize_assessment(
                    path,
                    meta,
                    hard_errors,
                    gaps,
                    false,
                    report,
                );
            };
            let Some(web_ref) = web_tag else {
                hard_errors.push((None, "@scripture_seal missing @scripture_web".into()));
                return finalize_assessment(
                    path,
                    meta,
                    hard_errors,
                    gaps,
                    false,
                    report,
                );
            };
            let Some(file_id) = meta.tags.get("id").map(String::as_str) else {
                hard_errors.push((None, "@scripture_seal missing @id".into()));
                return finalize_assessment(
                    path,
                    meta,
                    hard_errors,
                    gaps,
                    false,
                    report,
                );
            };
            let Some(principle) = meta.tags.get("principle").map(String::as_str) else {
                hard_errors.push((None, "@scripture_seal missing @principle".into()));
                return finalize_assessment(
                    path,
                    meta,
                    hard_errors,
                    gaps,
                    false,
                    report,
                );
            };

            if meta.has_block5_web_echo && !echo_matches_reference(&meta.block5_echo_line, web_ref)
            {
                let echo = &meta.block5_echo_line;
                hard_errors.push((
                    None,
                    format!(
                        "Block 5 WEB echo '{echo}' does not match @scripture_web '{web_ref}'"
                    ),
                ));
            }

            if let Some(sc_root) = discover_scripture_root() {
                let resolved_group = resolve_group_tag(&meta, file_id);
                let Some(group_tag) = resolved_group else {
                    hard_errors.push((
                        None,
                        "@scripture_seal missing @group tag or ledger group entry".into(),
                    ));
                    return finalize_assessment(
                        path,
                        meta,
                        hard_errors,
                        gaps,
                        false,
                        report,
                    );
                };
                match (
                    load_witness_from_store(&sc_root, "KJV", kjv_ref),
                    load_witness_from_store(&sc_root, "WEB", web_ref),
                ) {
                    (Ok(kjv_w), Ok(web_w)) => {
                        match unseal_metadata_payload(
                            seal_val,
                            &kjv_w,
                            &web_w,
                            file_id,
                            &group_tag,
                            principle,
                        ) {
                            Ok(_) => seal_verified_crypto = true,
                            Err(e) => hard_errors.push((None, e)),
                        }
                    }
                    (Err(e), _) | (_, Err(e)) => hard_errors.push((None, e)),
                }
            } else if meta.group.is_some() {
                seal_verified_crypto = false;
            }
        }
    }

    for (line_no, msg) in &meta.vault_geometry_errors {
        hard_errors.push((Some(*line_no), msg.clone()));
    }

    if kind.supports_vault_140() && rules.meta_require_vault_140 && !meta.has_140_vault_hull {
        gaps.push(format!("vault-{} (missing 140-col Block 1 hull)", rules.vault_cols));
    }
    if rules.meta_reject_bare_date && meta.bare_date_line.is_some() {
        gaps.push("legacy:@date (split into @created + @updated)".into());
    }
    if kind.supports_vault_140() {
        for m in &rules.meta_standard_modules {
            if !meta.modules_found.contains(m) {
                gaps.push(format!("module:{m}"));
            }
        }
        for z in &rules.meta_z_markers {
            if !meta.z_markers_found.contains(z) {
                gaps.push(format!("z-relief:{z}"));
            }
        }
        for tag in rules.all_standard_metadata_tags() {
            if !meta.tags.contains_key(tag) {
                gaps.push(format!("tag:@{tag}"));
            }
        }
        if !meta.has_purpose_dual_audience {
            gaps.push("purpose-dual-audience (Everyday + Systems/Architects)".into());
        }
        if rules.meta_require_block5_web_echo && !meta.has_block5_web_echo {
            gaps.push("block5-web-echo".into());
        }
    } else if !meta.has_block5_web_echo {
        gaps.push("block5-web-echo".into());
    }

    if meta.has_140_vault_hull && !gaps.is_empty() {
        hard_errors.push((
            None,
            format!(
                "Incomplete 140-col Sovereign Vault missing: {}",
                gaps.join(", ")
            ),
        ));
    }

    finalize_assessment(path, meta, hard_errors, gaps, seal_verified_crypto, report)
}

fn finalize_assessment(
    path: &Path,
    extracted: ExtractedMetadata,
    hard_errors: Vec<(Option<usize>, String)>,
    gaps: Vec<String>,
    seal_verified_crypto: bool,
    report: &mut CheckReport,
) -> MetadataAssessment {
    let tier = if !hard_errors.is_empty() {
        for (line_no, msg) in hard_errors {
            report.push_error(path, line_no, msg);
        }
        MetadataTier::Misaligned
    } else if gaps.is_empty() {
        MetadataTier::Standard
    } else {
        MetadataTier::AlignedOutdated
    };
    report.record_metadata_tier(tier);
    MetadataAssessment {
        tier,
        extracted,
        gaps,
        seal_verified_crypto,
    }
}

fn is_valid_iso_date_prefix(val: &str) -> bool {
    let t = val.trim();
    if t.len() < 10 || !t.is_ascii() {
        return false;
    }
    let b = t.as_bytes();
    if !(b[0..4].iter().all(u8::is_ascii_digit)
        && b[4] == b'-'
        && b[5..7].iter().all(u8::is_ascii_digit)
        && b[7] == b'-'
        && b[8..10].iter().all(u8::is_ascii_digit))
    {
        return false;
    }
    let mon: u8 = t[5..7].parse().unwrap_or(0);
    let day: u8 = t[8..10].parse().unwrap_or(0);
    (1..=12).contains(&mon) && (1..=31).contains(&day)
}

fn echo_matches_reference(echo_line: &str, kjv_or_web_ref: &str) -> bool {
    let first_part = kjv_or_web_ref
        .split('+')
        .next()
        .unwrap_or(kjv_or_web_ref)
        .trim();
    echo_line.contains(first_part)
}

fn resolve_group_tag(meta: &ExtractedMetadata, file_id: &str) -> Option<String> {
    if let Some(ref g) = meta.group {
        return Some(g.clone());
    }
    let path = discover_default_ledger_path()?;
    let bytes = fs::read(path).ok()?;
    let ledger = ScriptureLedger::from_toml_bytes(&bytes).ok()?;
    ledger.group_for_file_id(file_id).map(ToString::to_string)
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Track Root CMakeLists.txt Structural & Metadata Auditor
// -----------------------------------------------------------------------------

/// Audits `CMakeLists.txt` build manifests for Rev 5 5-Block hygiene, Ninja/zero-dep
/// safety, W^X passivity, companion `cmake.slate` pairing, and Metadata Tier.
pub fn audit_cmake_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let Some(text) = audit_common_hygiene_with_rules(path, raw, true, rules, report) else {
        return;
    };

    if rules.forbid_shebang && text.starts_with("#!") {
        report.push_error(
            path,
            Some(1),
            "CMakeLists.txt must remain W^X passive (`#!` shebang forbidden)",
        );
    }
    if !text.contains("cmake_minimum_required") || !text.contains("project(") {
        report.push_error(
            path,
            None,
            "CMakeLists.txt missing `cmake_minimum_required(...)` or `project(...)`",
        );
    }

    audit_metadata_with_rules(path, &text, MetadataFileKind::Cmake, rules, report);
    crate::auditors::opening::audit_opening_with_rules(
        path,
        &text,
        MetadataFileKind::Cmake,
        rules,
        report,
    );
    crate::auditors::body::audit_body_with_rules(
        path,
        &text,
        MetadataFileKind::Cmake,
        rules,
        report,
    );
    crate::auditors::audit::audit_audit_with_rules(
        path,
        &text,
        MetadataFileKind::Cmake,
        rules,
        report,
    );
    crate::auditors::closing::audit_closing_with_rules(
        path,
        &text,
        MetadataFileKind::Cmake,
        rules,
        report,
    );

    report.push_trace(
        "cmake",
        path,
        format!(
            "{} lines; 5-Block + Sovereign meta, open, body, audit & closing",
            text.lines().count()
        ),
    );
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Pure In-Memory Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

/// Verifies O(1) 3-Tier Metadata classification (`STANDARD`, `PASSED_OUTDATED`, `FAILED`)
/// purely in memory without touching disk.
pub fn metadata_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let legacy = "// BLOCK 1:\n// @version 0.1.3-dev\n// BLOCK 2:\n// BLOCK 3:\n\
                  // BLOCK 4:\n// BLOCK 5:\n";
    let mut r_legacy = CheckReport::default();
    let a_legacy = audit_metadata_with_rules(
        Path::new("legacy.rs"),
        legacy,
        MetadataFileKind::Rust,
        &rules,
        &mut r_legacy,
    );
    if a_legacy.tier != MetadataTier::AlignedOutdated || r_legacy.error_count() != 0 {
        return Err("metadata self-audit failed: clean legacy did not yield PASSED_OUTDATED");
    }

    let broken = "// BLOCK 1:\n// @created bad-date\n// @scripture_kjv Gen 1:1\n\
                  // BLOCK 2:\n// BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
    let mut r_bad = CheckReport::default();
    let a_bad = audit_metadata_with_rules(
        Path::new("bad.rs"),
        broken,
        MetadataFileKind::Rust,
        &rules,
        &mut r_bad,
    );
    if a_bad.tier != MetadataTier::Misaligned || r_bad.error_count() == 0 {
        return Err("metadata self-audit failed: broken metadata did not yield ROLLBACK");
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::core::T4Verdict;
    use crate::scripture::{coord_from_ordinal, seal_metadata_payload, LoadedWitness};

    fn sample_140_standard_toml() -> String {
        let (kjv, web) = if let Some(root) = discover_scripture_root() {
            (
                load_witness_from_store(&root, "KJV", "Proverbs 22:28").unwrap(),
                load_witness_from_store(&root, "WEB", "Proverbs 24:3").unwrap(),
            )
        } else {
            (
                LoadedWitness {
                    reference: "Proverbs 22:28".into(),
                    text: "Remove not the ancient landmark, which thy fathers have set.".into(),
                    coord: coord_from_ordinal(17034),
                },
                LoadedWitness {
                    reference: "Proverbs 24:3".into(),
                    text: "Through wisdom a house is built; by understanding it is established;"
                        .into(),
                    coord: coord_from_ordinal(17080),
                },
            )
        };
        let tok = seal_metadata_payload(
            &kjv,
            &web,
            "omnicode.test.standard",
            "test.group",
            "Truthful geometry holds",
        );

        let top = format!("# +{}+{}+", "=".repeat(116), "=".repeat(19));
        let row = |left: &str, right: &str| {
            let lpad = format!("{left:<114}");
            let rpad = format!("{right:<16}");
            format!("# || {lpad}|| {rpad}||")
        };
        let m1_hdr = "+---[ M.1: HEADER & LINEAGE | M.2: IDENTITY | M.3: LIFECYCLE ]---+";
        let m4_hdr = "+---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS | M.6: SEAMS ]---+";
        let mut out = vec![
            top.clone(),
            row("BLOCK 1: METADATA VAULT | Z=+1 HULL | M.1..M.8", "[Z:+1] HULL"),
            row(m1_hdr, "[M.1..M.3] Z=0"),
            row("| @project       OmniCode", "[Z:0] SURFACE"),
            row("| @file          sample.toml", "[M.1] ID"),
            row("| @id            omnicode.test.standard", "[M.2] GROUP"),
            row("| @group         test.group", "[M.2] CLUSTER"),
            row("| @layer         Track 7 Test", "[M.2] LAYER"),
            row("| @archetype     contract", "[M.2] KIND"),
            row("| @version       0.1.3-dev", "[M.3] VER"),
            row("| @coordinate    13%", "[M.3] COORD"),
            row("| @interface_rev Rev 5", "[M.3] REV5"),
            row("| @created       2026-11-22", "[M.3] BIRTH"),
            row("| @updated       2026-11-22", "[M.3] EDIT"),
            row("| @author        CreativeWorkzStudio LLC", "[M.3] OWNER"),
            row("| @repository    https://example.invalid/repo", "[M.3] REPO"),
            row(m4_hdr, "[M.4..M.6] Z=0"),
            row("| @system        Validator", "[M.4] SYS"),
            row("| @role          Test Standard Vault", "[M.4] ROLE"),
            row("| @maturity      Rev 5", "[M.4] STAGE"),
            row("| @chassis       zero-deps", "[M.5] FLOOR"),
            row("| @scale         O(1)", "[M.5] BIG-O"),
            row("| @seams         in: rules | out: cli", "[M.6] SEAMS"),
            row("| @invariants    1. Pure ASCII 140 cols.", "[M.6] RULES"),
            row("+ - [ M.7: DUAL-WITNESS SEAL (Z=-1 RECESS) ] - +", "[M.7] Z=-1"),
            row(": @scripture_kjv Proverbs 22:28", "[Z:-1] ANCHOR"),
            row(": @scripture_web Proverbs 24:3", "[Z:-1] LIGHT"),
            row(": @principle     Truthful geometry holds", "[M.7] BRIDGE"),
            row(&format!(": @scripture_seal {}", tok.token), "[M.7] CIPHER"),
            row("+ - [ M.8: PURPOSE & ARCHITECTURAL ROLE (Z=-1) ] - +", "[M.8] Z=-1"),
            row(": PURPOSE & ARCHITECTURAL ROLE:", "[M.8] INTENT"),
            row(": For Everyday Builders: Clear 140-col Vault.", "[M.8] HUMAN"),
            row(": For Systems Architects: Verified Z-relief.", "[M.8] ENGINE"),
            top,
        ];
        out.extend([
            "# BLOCK 2: OPENING".to_string(),
            "# BLOCK 3: BODY".to_string(),
            "# BLOCK 4: AUDIT".to_string(),
            "# BLOCK 5: CLOSING".to_string(),
            "# @scripture_web_echo Proverbs 24:3 :: Through wisdom a house is built.".to_string(),
        ]);
        out.join("\n")
    }

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Full 140-Col STANDARD Vault Recognition)
    // -------------------------------------------------------------------------

    #[test]
    fn test_metadata_sec1_always_pass_140_col_standard_vault() {
        let rules = RuleSet::builtin_rev5();
        let src = sample_140_standard_toml();
        let mut r = CheckReport::default();
        let a = audit_metadata_with_rules(
            Path::new("standard.toml"),
            &src,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(r.verdict(), T4Verdict::Proceed, "{:?}", r.issues);
        assert_eq!(a.tier, MetadataTier::Standard, "gaps: {:?}", a.gaps);
        assert_eq!(r.metadata_standard, 1);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Broken Seals, Dates & Fractured Width Rejected)
    // -------------------------------------------------------------------------

    #[test]
    fn test_metadata_sec2_never_fail_rejects_broken_vault_and_dates() {
        let rules = RuleSet::builtin_rev5();
        let mut r1 = CheckReport::default();
        let fractured = sample_140_standard_toml().replacen("|| [Z:+1]", "| [Z:+1]", 1);
        let a1 = audit_metadata_with_rules(
            Path::new("fractured.toml"),
            &fractured,
            MetadataFileKind::Toml,
            &rules,
            &mut r1,
        );
        assert_eq!(a1.tier, MetadataTier::Misaligned);
        assert_eq!(r1.verdict(), T4Verdict::Rollback);

        let mut r2 = CheckReport::default();
        let regressed = sample_140_standard_toml()
            .replacen("@updated       2026-11-22", "@updated       2026-01-01", 1);
        let a2 = audit_metadata_with_rules(
            Path::new("regress.toml"),
            &regressed,
            MetadataFileKind::Toml,
            &rules,
            &mut r2,
        );
        assert_eq!(a2.tier, MetadataTier::Misaligned);
        assert_eq!(r2.verdict(), T4Verdict::Rollback);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Legacy AlignedOutdated Preserves Zero Errors)
    // -------------------------------------------------------------------------

    #[test]
    fn test_metadata_sec3_invariants_outdated_passes_with_itemized_gaps() {
        let rules = RuleSet::builtin_rev5();
        let outdated = "# BLOCK 1:\n# @project OmniCode\n# @date 2026-11-21\n\
                        # BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n";
        let mut r = CheckReport::default();
        let a = audit_metadata_with_rules(
            Path::new("old.toml"),
            outdated,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(a.tier, MetadataTier::AlignedOutdated);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert_eq!(r.metadata_outdated, 1);
        assert!(a.gaps.iter().any(|g| g.contains("vault-140")));
        assert!(a.gaps.iter().any(|g| g.contains("legacy:@date")));
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit Readiness Synthesis)
    // -------------------------------------------------------------------------

    #[test]
    fn test_metadata_sec4_emergence_readiness() {
        assert!(metadata_self_audit().is_ok());
        assert!(is_metadata_auditor_ready());
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe )
// =============================================================================

/// Returns `true` when [`metadata_self_audit`] succeeds cleanly.
pub fn is_metadata_auditor_ready() -> bool {
    metadata_self_audit().is_ok()
}
