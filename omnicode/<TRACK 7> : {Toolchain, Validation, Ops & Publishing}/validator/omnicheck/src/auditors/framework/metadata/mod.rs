// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Track 7 Sovereign Metadata Vault, Three-Tier & CMake Format Auditor )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/framework/metadata/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.metadata
// @layer         Track 7: Automated Toolchain - Sovereign Metadata Auditor
// @archetype     operational | sovereign_metadata_validator
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-22
// @updated       2026-12-24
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
use std::path::Path;

use crate::common::contracts::parse_contract_kv_tokens;
use crate::common::lex::is_multiline_doc_window_open;
pub(crate) use crate::common::vault::{contains_z_compact, strip_metadata_line_decor};
use crate::core::{
    AuditScope, CheckReport, ColumnZone, GroupCoord, MetadataTier, SubsectionCoord,
    audit_subsection_group_hierarchy, find_open_border_adoc_span, inspect_framed_code_line,
    is_block_banner_line, is_open_border_beam, is_supported_vault_width,
    strip_vault_comment_prefix, vault_pillar_idx_for_width, vault_room_right_idx_for_width,
};
use crate::rules::RuleSet;
use crate::scripture::{
    SealMode, SealVersion, compute_file_shape_digest, detect_seal_version,
    discover_scripture_root, group_for_file_id_from_default_ledger, is_valid_seal_v1_syntax,
    is_valid_seal_v2_syntax, legacy_combinator_gaps_from_default_ledger,
    load_witness_from_store, load_witness_v1_compat, unseal_metadata_payload_v1,
    unseal_metadata_payload_v2_with_declared_third, validate_distinct_witness_refs,
};

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const METADATA_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.metadata";

/// Language skin classification guiding format-aware metadata extraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetadataFileKind {
    /// AsciiDoc manual or specification (`.adoc`).
    Adoc,
    /// Markdown manual, README storefront, or Cognitive BIOS document (`.md`).
    Md,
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
    /// GNU Make command-base orchestrator or forwarder (`Makefile`, `*.mk`).
    Makefile,
    /// Rust source or test module (`.rs`).
    Rust,
    /// Go source or test module (`.go`).
    Go,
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
        if name == "Makefile"
            || name == "GNUmakefile"
            || name.starts_with("Makefile.")
            || name.ends_with(".mk")
        {
            return Self::Makefile;
        }
        if name == "go.mod" {
            return Self::Go;
        }
        match path.extension().and_then(|s| s.to_str()).unwrap_or("") {
            "adoc" => Self::Adoc,
            "md" | "markdown" => Self::Md,
            "toml" => Self::Toml,
            "tablet" => Self::Tablet,
            "frame" => Self::Frame,
            "slate" => Self::Slate,
            "rs" => Self::Rust,
            "go" => Self::Go,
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

    /// Canonical format tag mixed into `ALGO-02` `V2` `shape_digest`.
    pub const fn shape_tag(self) -> &'static str {
        match self {
            Self::Adoc => "adoc",
            Self::Md => "md",
            Self::Toml => "toml",
            Self::Tablet => "tablet",
            Self::Frame => "frame",
            Self::Slate => "slate",
            Self::Cmake => "cmake",
            Self::Makefile => "makefile",
            Self::Rust => "rust",
            Self::Go => "go",
            Self::C => "c",
            Self::OmniTape => "omnitape",
        }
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
    /// True if tri-audience (`Everyday` + `Intermediate` + `Systems/Senior/CPI-SI`) appears.
    pub has_tri_audience: bool,
    /// True if Block 1 opens a Sovereign (`140` or `143`-col) `+===...===+` hull.
    pub has_140_vault_hull: bool,
    /// Detected width of the Block 1 Sovereign hull (`140`, `143`, or `0` if unframed).
    pub detected_vault_cols: usize,
    /// Line-level geometry faults observed inside a declared Block 1 Sovereign Vault.
    pub vault_geometry_errors: Vec<(usize, String)>,
    /// True when `BLOCK 1:` banner exists in the buffer.
    pub has_block1_banner: bool,
    /// True when `BLOCK 5:` banner exists in the buffer.
    pub has_block5_banner: bool,
    /// True when Block 1 explicitly declares skeleton / minimal / wireframe mode.
    pub has_skeleton_marker: bool,
    /// True if Block 5 holds a legacy WEB Echo (`@scripture_web_echo` / `[SCRIPTURE:WEB:ECHO]`).
    pub has_block5_web_echo: bool,
    /// Extracted Block 5 legacy WEB echo line content.
    pub block5_echo_line: String,
    /// True if Block 5 holds a triadic V2 3rd key
    /// (`@scripture_third_key` / `[SCRIPTURE:THIRD:KEY]`).
    pub has_block5_third_key: bool,
    /// Extracted Block 5 `@scripture_third_key` line content.
    pub block5_third_key_line: String,
    /// Exploratory domain `@tag` keys declared beyond the 24 canonical Vault tags.
    pub custom_tags: Vec<String>,
    /// True if Block 1 declares `[M.0]` Metadata Index / TOC (`meta_require_index_m0`).
    pub has_m0_index: bool,
    /// True if Block 1 declares `[M.9]` Metadata Contract gate (`meta_require_metadata_contract`).
    pub has_m9_contract: bool,
    /// True if Block 1 declares `METADATA --> OPENING` flow arrow (`meta_require_flow_arrow`).
    pub has_flow_arrow: bool,
    /// Extracted `@metadata_contract` payload when declared inside Block 1.
    pub metadata_contract_line: Option<String>,
    /// True when `@metadata_contract` explicitly includes `no_leak=true`.
    pub has_metadata_contract_no_leak: bool,
    /// Optional exploratory Block 1 chambers (`M.10`..`M.99`, `M.X`) beyond `M.0`..`M.9`.
    pub exploratory_modules: Vec<String>,
    /// Extracted 3-level `Subsection` coordinates (`M.y.z`) inside Block 1.
    pub subsections_found: Vec<SubsectionCoord>,
    /// Extracted 4-level `Group` coordinates (`M.y.z.<g>`) inside Block 1.
    pub groups_found: Vec<GroupCoord>,
    /// True when Block 1 uses modern `100`-col tagged open-border ceilings/floors.
    pub is_open_border_doc: bool,
}

/// Complete quad-state Block 1 assessment outcome for a single audited file.
#[derive(Debug, Clone)]
pub struct MetadataAssessment {
    /// Final quad-state tier (`Standard`, `Minimal`, `AlignedOutdated`, `Misaligned`).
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
    let block5_opt = lines.iter().position(|l| is_block_banner_line(l, "BLOCK 5:"));
    let block5_idx = block5_opt.unwrap_or(lines.len());
    meta.has_block5_banner = block5_opt.is_some();

    let block1_lines = &lines[..block2_idx];
    meta.has_block1_banner = block1_lines
        .iter()
        .any(|l| is_block_banner_line(l, "BLOCK 1:"));
    if kind.supports_vault_140() {
        inspect_block1_vault_geometry(block1_lines, kind, rules, &mut meta);
    }
    let (subs, grps, h_errs) = audit_subsection_group_hierarchy('M', block1_lines, 1);
    meta.subsections_found = subs;
    meta.groups_found = grps;
    meta.vault_geometry_errors.extend(h_errs);

    let mut has_purpose = false;
    let mut has_everyday = false;
    let mut has_intermediate = false;
    let mut has_systems = false;
    let mut active_multiline_tag: Option<String> = None;
    let mut adoc_raw_attrs: BTreeMap<String, String> = BTreeMap::new();
    let mut saw_adoc_title = false;
    let mut idx = 0usize;

    while idx < block1_lines.len() {
        let raw_line = block1_lines[idx];
        let line_no = idx + 1;
        let trimmed_raw = raw_line.trim();
        let inner = strip_metadata_line_decor(raw_line, rules.vault_cols);
        if raw_line.contains("SKELETON") || raw_line.contains("MINIMAL SKELETON") {
            meta.has_skeleton_marker = true;
        }

        expand_module_range_tokens(&inner, &rules.meta_standard_modules, &mut meta.modules_found);
        for m in &rules.meta_standard_modules {
            if contains_module_token(&inner, m) && !meta.modules_found.contains(m) {
                meta.modules_found.push(m.clone());
            }
        }
        if contains_module_token(&inner, "M.0") {
            meta.has_m0_index = true;
        }
        if contains_module_token(&inner, "M.9") {
            meta.has_m9_contract = true;
        }
        if raw_line.contains("METADATA --> OPENING") || inner.contains("METADATA --> OPENING") {
            meta.has_flow_arrow = true;
        }
        if let Some(ext_m) = extract_exploratory_module(&inner)
            && !meta.exploratory_modules.contains(&ext_m)
        {
            meta.exploratory_modules.push(ext_m);
        }
        for z in &rules.meta_z_markers {
            if (raw_line.contains(z.as_str()) || contains_z_compact(raw_line, z))
                && !meta.z_markers_found.contains(z)
            {
                meta.z_markers_found.push(z.clone());
            }
        }

        if inner.contains("PURPOSE & ARCHITECTURAL ROLE")
            || inner.contains("DUAL-AUDIENCE PURPOSE")
            || inner.contains("TRI-AUDIENCE")
        {
            has_purpose = true;
        }
        if inner.contains("For Everyday") || inner.contains("Everyday:") {
            has_everyday = true;
        }
        if inner.contains("For Intermediate") || inner.contains("Intermediate:") {
            has_intermediate = true;
        }
        if inner.contains("For Systems")
            || inner.contains("For Senior")
            || inner.contains("CPI-SI")
            || inner.contains("Architect")
            || inner.contains("Systems:")
            || inner.contains("Systems :")
        {
            has_systems = true;
        }

        if kind == MetadataFileKind::Adoc {
            if trimmed_raw.starts_with("= ") && !saw_adoc_title {
                saw_adoc_title = true;
                if idx + 1 < block1_lines.len() {
                    let next_t = block1_lines[idx + 1].trim();
                    if !next_t.is_empty()
                        && !next_t.starts_with("//")
                        && !next_t.starts_with(':')
                    {
                        meta.tags
                            .entry("author".to_string())
                            .or_insert_with(|| next_t.to_string());
                    }
                }
            } else if let Some(after_colon) = trimmed_raw.strip_prefix(':')
                && let Some((attr_raw, val_first)) = after_colon.split_once(':')
            {
                let attr_name = attr_raw.trim().to_ascii_lowercase();
                if !attr_name.is_empty()
                    && attr_name
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                {
                    let mut val_joined = val_first.trim().to_string();
                    while val_joined.ends_with(" \\") && idx + 1 < block1_lines.len() {
                        val_joined.truncate(val_joined.len() - 2);
                        idx += 1;
                        let cont = block1_lines[idx].trim();
                        if !val_joined.is_empty() && !cont.is_empty() {
                            val_joined.push(' ');
                        }
                        val_joined.push_str(cont);
                    }
                    let expanded = resolve_adoc_attr_refs(&val_joined, &adoc_raw_attrs);
                    adoc_raw_attrs.insert(attr_name.clone(), expanded.clone());
                    record_doc_attr_tag(
                        &attr_name,
                        &expanded,
                        &mut meta,
                        &mut has_purpose,
                        &mut has_everyday,
                        &mut has_intermediate,
                        &mut has_systems,
                    );
                    active_multiline_tag = None;
                    idx += 1;
                    continue;
                }
            }
        }

        if let Some(after_at) = inner.strip_prefix('@') {
            let parsed_key = parse_at_tag_line(after_at, line_no, kind, &mut meta);
            if matches!(kind, MetadataFileKind::Adoc | MetadataFileKind::Md) {
                if meta.tags.contains_key("purpose_layman") {
                    has_purpose = true;
                    has_everyday = true;
                }
                if meta.tags.contains_key("purpose_intermediate") {
                    has_purpose = true;
                    has_intermediate = true;
                }
                if meta.tags.contains_key("purpose_expert") {
                    has_purpose = true;
                    has_systems = true;
                }
            }
            active_multiline_tag = parsed_key.filter(|k| is_multiline_metadata_key(k));
        } else if is_multiline_break_line(&inner) {
            active_multiline_tag = None;
        } else if let Some(ref key) = active_multiline_tag
            && let Some(existing) = meta.tags.get_mut(key)
        {
            if !existing.is_empty() {
                existing.push(' ');
            }
            existing.push_str(&inner);
        }
        idx += 1;
    }

    for tag_key in ["archetype", "maturity"] {
        if let Some(val) = meta.tags.get(tag_key) {
            let low = val.to_ascii_lowercase();
            if low.contains("skeleton") || low.contains("minimal") || low.contains("wireframe") {
                meta.has_skeleton_marker = true;
            }
        }
    }

    if kind == MetadataFileKind::Tablet {
        extract_tablet_fallback_tags(block1_lines, &mut meta);
    }
    if let Some(contract_raw) = meta.tags.get("metadata_contract") {
        let trimmed = contract_raw.trim().to_string();
        meta.has_metadata_contract_no_leak = parse_contract_kv_tokens(&trimmed)
            .is_some_and(|pairs| pairs.iter().any(|(k, v)| *k == "no_leak" && *v == "true"));
        meta.metadata_contract_line = Some(trimmed);
    }
    let std_tags = rules.all_standard_metadata_tags();
    meta.custom_tags = meta
        .tags
        .keys()
        .filter(|k| k.as_str() != "metadata_contract" && !std_tags.contains(&k.as_str()))
        .cloned()
        .collect();
    meta.has_purpose_dual_audience = has_purpose && has_everyday && has_systems;
    meta.has_tri_audience = has_purpose && has_everyday && has_intermediate && has_systems;

    for raw_line in &lines[block5_idx..] {
        let clean = strip_metadata_line_decor(raw_line, rules.vault_cols);
        if clean.starts_with("@scripture_third_key")
            || clean.starts_with("@scripture-third-key")
            || clean.contains("[SCRIPTURE:THIRD:KEY]")
            || clean.starts_with("scripture_third_key")
            || clean.starts_with("scripture-third-key")
        {
            meta.has_block5_third_key = true;
            if meta.block5_third_key_line.is_empty() {
                meta.block5_third_key_line = clean;
            }
        } else if clean.starts_with("@scripture_web_echo")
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

/// Detects optional exploratory Block 1 chambers (`M.10`..`M.99` or `M.X`).
fn extract_exploratory_module(line: &str) -> Option<String> {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i + 2 < bytes.len() {
        if bytes[i] == b'M' && bytes[i + 1] == b'.' {
            let prev_ok = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
            let mut j = i + 2;
            if bytes[j] == b'X'
                && (j + 1 >= bytes.len() || matches!(bytes[j + 1], b':' | b']' | b' '))
            {
                if prev_ok {
                    return Some("M.X".to_string());
                }
            } else {
                while j < bytes.len() && bytes[j].is_ascii_digit() {
                    j += 1;
                }
                if prev_ok
                    && j > i + 2
                    && j < bytes.len()
                    && matches!(bytes[j], b':' | b']' | b' ')
                    && let Ok(n) = line[i + 2..j].parse::<usize>()
                    && n >= 10
                {
                    return Some(format!("M.{n}"));
                }
            }
        }
        i += 1;
    }
    None
}

fn is_multiline_metadata_key(key: &str) -> bool {
    !matches!(
        key,
        "id" | "group"
            | "file"
            | "project"
            | "layer"
            | "archetype"
            | "ontology"
            | "version"
            | "coordinate"
            | "interface_rev"
            | "created"
            | "updated"
            | "repository"
            | "date"
            | "scripture_kjv"
            | "scripture_web"
            | "scripture_seal"
            | "wx_safe"
            | "stratum"
            | "schema_kind"
            | "generator"
            | "format"
            | "width_ladder"
            | "envelope"
            | "metadata_contract"
    )
}

fn is_multiline_break_line(inner: &str) -> bool {
    inner.is_empty()
        || inner.starts_with('+')
        || inner.starts_with("- -")
        || inner.starts_with("---")
        || inner.starts_with("===")
        || inner.starts_with('"')
        || inner.starts_with("Coordinates:")
        || inner.starts_with("PURPOSE")
        || inner.starts_with("For Everyday")
        || inner.starts_with("For Intermediate")
        || inner.starts_with("For Senior")
        || inner.starts_with("For Systems")
        || inner.starts_with("For Verifiers")
        || inner.starts_with("ROOM ")
        || inner.starts_with("BLOCK ")
        || inner.starts_with("FILE:")
        || inner.starts_with("M.")
}

fn expand_module_range_tokens(line: &str, std_mods: &[String], out: &mut Vec<String>) {
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i + 5 < bytes.len() {
        if bytes[i] == b'M' && bytes[i + 1] == b'.' && bytes[i + 2].is_ascii_digit() {
            let start = (bytes[i + 2] - b'0') as usize;
            if bytes[i + 3] == b'.'
                && bytes[i + 4] == b'.'
                && i + 7 < bytes.len()
                && bytes[i + 5] == b'M'
                && bytes[i + 6] == b'.'
                && bytes[i + 7].is_ascii_digit()
            {
                let end = (bytes[i + 7] - b'0') as usize;
                if end >= start {
                    for n in start..=end {
                        let tok = format!("M.{n}");
                        if std_mods.contains(&tok) && !out.contains(&tok) {
                            out.push(tok);
                        }
                    }
                }
            }
        }
        i += 1;
    }
}

pub use crate::core::is_md_v2_seal_exempt_line;

fn normalize_doc_meta_key(raw_key: &str, kind: MetadataFileKind) -> String {
    let norm = raw_key.trim_end_matches(':').replace('-', "_");
    if matches!(kind, MetadataFileKind::Adoc | MetadataFileKind::Md) {
        let mapped = norm.strip_prefix("doc_").unwrap_or(&norm);
        match mapped {
            "meta_contract" => "metadata_contract".to_string(),
            "scripture_principle" => "principle".to_string(),
            other => other.to_string(),
        }
    } else {
        norm
    }
}

fn resolve_adoc_attr_refs(val: &str, attrs: &BTreeMap<String, String>) -> String {
    let mut out = String::with_capacity(val.len());
    let mut rest = val;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        if let Some(close) = after.find('}') {
            let name = after[..close].trim().to_ascii_lowercase();
            if let Some(rep) = attrs.get(&name) {
                out.push_str(rep);
            } else {
                out.push('{');
                out.push_str(&after[..close]);
                out.push('}');
            }
            rest = &after[close + 1..];
        } else {
            out.push_str(&rest[open..]);
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn record_doc_attr_tag(
    attr_name: &str,
    val: &str,
    meta: &mut ExtractedMetadata,
    has_purpose: &mut bool,
    has_everyday: &mut bool,
    has_intermediate: &mut bool,
    has_systems: &mut bool,
) {
    let key = normalize_doc_meta_key(attr_name, MetadataFileKind::Adoc);
    if key == "purpose_layman" && !val.is_empty() {
        *has_purpose = true;
        *has_everyday = true;
    } else if key == "purpose_intermediate" && !val.is_empty() {
        *has_purpose = true;
        *has_intermediate = true;
    } else if key == "purpose_expert" && !val.is_empty() {
        *has_purpose = true;
        *has_systems = true;
    }
    if key == "group" && !val.is_empty() {
        meta.group = Some(val.to_string());
    }
    if !val.is_empty() {
        meta.tags.entry(key).or_insert_with(|| val.to_string());
    }
}

fn parse_at_tag_line(
    after_at: &str,
    line_no: usize,
    kind: MetadataFileKind,
    meta: &mut ExtractedMetadata,
) -> Option<String> {
    if let Some(cont) = after_at.strip_prefix("metadata_contract+") {
        let rest = cont.trim();
        if !rest.is_empty() {
            let entry = meta
                .tags
                .entry("metadata_contract".to_string())
                .or_default();
            if !entry.is_empty() {
                entry.push_str(" | ");
            }
            entry.push_str(rest);
        }
        return None;
    }
    let mut split_at = after_at.len();
    for (idx, b) in after_at.bytes().enumerate() {
        if !(b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
            split_at = idx;
            break;
        }
    }
    let raw_key = after_at[..split_at].to_ascii_lowercase();
    let key = normalize_doc_meta_key(&raw_key, kind);
    if key.is_empty() {
        return None;
    }
    let mut val = after_at[split_at..].trim();
    for op in [":=", "=>", ":", "="] {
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
        return None;
    }
    if key == "group" {
        meta.group = Some(val.to_string());
    }
    meta.tags.entry(key.clone()).or_insert_with(|| val.to_string());
    Some(key)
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
    kind: MetadataFileKind,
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
        if kind == MetadataFileKind::Adoc {
            let b1_ln = block1_lines
                .iter()
                .position(|l| is_block_banner_line(l, "BLOCK 1:"))
                .map_or(usize::MAX, |i| i + 1);
            if let Some((start_ln, end_ln)) = find_open_border_adoc_span(
                block1_lines,
                b1_ln,
                block1_lines.len() + 1,
                rules.adoc_ceiling_cols,
            ) {
                meta.has_140_vault_hull = true;
                meta.detected_vault_cols = block1_lines[start_ln - 1].len();
                meta.is_open_border_doc = crate::core::is_tagged_open_border_adoc_open(
                    block1_lines[start_ln - 1],
                    rules.adoc_ceiling_cols,
                );
                let span_limit = if meta.is_open_border_doc {
                    rules.adoc_max_line_cols
                } else {
                    crate::core::effective_adoc_max_line_cols(
                        &block1_lines.join("\n"),
                        rules,
                    )
                };
                meta.vault_geometry_errors.extend(inspect_open_border_adoc_span(
                    &block1_lines[start_ln - 1..end_ln],
                    start_ln,
                    "Vault",
                    rules.adoc_ceiling_cols,
                    span_limit,
                ));
            } else if let Some((idx, _)) = block1_lines
                .iter()
                .enumerate()
                .find(|(_, l)| is_open_border_beam(l, rules.adoc_ceiling_cols))
            {
                meta.has_140_vault_hull = true;
                meta.vault_geometry_errors.push((
                    idx + 1,
                    "Block 1 Open-Border Vault opens without closing `===...===` floor".into(),
                ));
            }
        } else if kind == MetadataFileKind::Md {
            let b1_ln = block1_lines
                .iter()
                .position(|l| is_block_banner_line(l, "BLOCK 1:"))
                .map_or(usize::MAX, |i| i + 1);
            if let Some((start_ln, end_ln)) = crate::core::find_open_border_md_span(
                block1_lines,
                b1_ln,
                block1_lines.len() + 1,
                rules.md_ceiling_cols,
            ) {
                meta.has_140_vault_hull = true;
                meta.is_open_border_doc = true;
                meta.detected_vault_cols = block1_lines[start_ln - 1].len();
                for (rel_idx, &raw_line) in block1_lines[start_ln - 1..end_ln].iter().enumerate() {
                    let ln = start_ln + rel_idx;
                    if raw_line.len() > rules.md_max_line_cols
                        && !is_md_v2_seal_exempt_line(raw_line)
                    {
                        meta.vault_geometry_errors.push((
                            ln,
                            format!(
                                "Vault open-border line {} cols exceeds {} cols",
                                raw_line.len(),
                                rules.md_max_line_cols
                            ),
                        ));
                    }
                    let tr = raw_line.trim();
                    if tr.starts_with("||") || tr.ends_with("||") {
                        meta.vault_geometry_errors.push((
                            ln,
                            "Vault open-border frame forbids vertical '||' side walls".into(),
                        ));
                    }
                }
            }
        }
        return;
    };
    meta.has_140_vault_hull = true;
    let span_cols = if is_supported_vault_width(block1_lines[open_idx].len(), rules.vault_cols) {
        block1_lines[open_idx].len()
    } else {
        rules.vault_cols
    };
    meta.detected_vault_cols = span_cols;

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
        span_cols,
    ));
}

/// Validates exact `vault_cols` width (`143` or transitional `140`), `||` pillar
/// continuity, right `||` walls, and Multi-Line Docstring Windows across a Sovereign span.
pub(crate) fn inspect_sovereign_140_span(
    span: &[&str],
    start_line_no: usize,
    label: &str,
    vault_cols: usize,
) -> Vec<(usize, String)> {
    let mut errs = Vec::new();
    let p = vault_pillar_idx_for_width(vault_cols);
    let pillar_col_1b = p + 1;
    let mut in_multiline_doc = false;
    for (rel_idx, raw_line) in span.iter().enumerate() {
        let line_no = start_line_no + rel_idx;
        if !in_multiline_doc && is_multiline_doc_window_open(raw_line) {
            if raw_line.len() > crate::core::MAX_LINE_COLS {
                errs.push((
                    line_no,
                    format!(
                        "{label} multi-line docstring open line {} cols exceeds {} cols",
                        raw_line.len(),
                        crate::core::MAX_LINE_COLS
                    ),
                ));
            } else if raw_line.len() != raw_line.trim_end().len() {
                errs.push((
                    line_no,
                    format!("{label} multi-line docstring line carries trailing whitespace"),
                ));
            }
            in_multiline_doc = true;
            continue;
        }
        if in_multiline_doc {
            if raw_line.contains("*/") {
                in_multiline_doc = false;
                // Closing `*/ ... // | || [TAG] ||` falls through to normal 143-col rail check.
            } else if raw_line.contains("||") || raw_line.trim_start().starts_with("//") {
                errs.push((
                    line_no,
                    format!(
                        "{label} unclosed multi-line docstring window collided with frame border"
                    ),
                ));
                in_multiline_doc = false;
                continue;
            } else {
                if raw_line.len() > crate::core::MAX_LINE_COLS {
                    errs.push((
                        line_no,
                        format!(
                            "{label} multi-line docstring line {} cols exceeds {} cols",
                            raw_line.len(),
                            crate::core::MAX_LINE_COLS
                        ),
                    ));
                } else if !raw_line.trim_start().starts_with('*') {
                    errs.push((
                        line_no,
                        format!("{label} multi-line docstring interior line must begin with '*'"),
                    ));
                } else if raw_line.len() != raw_line.trim_end().len() {
                    errs.push((
                        line_no,
                        format!("{label} multi-line docstring line carries trailing whitespace"),
                    ));
                }
                continue;
            }
        }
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
            let col_p = b[p];
            if !(col_p == b'=' || col_p == b'+') {
                errs.push((
                    line_no,
                    format!(
                        "{label} horizontal hull malformed across col {pillar_col_1b} pillar joint"
                    ),
                ));
            }
            if !trimmed.ends_with('+') {
                errs.push((
                    line_no,
                    format!("{label} horizontal hull missing closing '+' at col {vault_cols}"),
                ));
            }
        } else {
            let pillar = &raw_line[p..p + 2];
            if pillar != "||" {
                let msg = format!(
                    "{label} missing col {pillar_col_1b}..{} gutter pillar `||` ('{pillar}')",
                    pillar_col_1b + 1
                );
                errs.push((line_no, msg));
            }
            if !trimmed.ends_with("||") {
                errs.push((
                    line_no,
                    format!("{label} row missing right Outer Gutter wall `||` at col {vault_cols}"),
                ));
            }
        }
    }
    if in_multiline_doc {
        errs.push((
            start_line_no + span.len().saturating_sub(1),
            format!("{label} unclosed multi-line docstring window at end of Sovereign frame"),
        ));
    }
    errs
}

/// Validates open-border `.adoc` documentation frame: horizontal `=` ceiling & floor
/// beams ONLY, forbidding vertical `||` side walls and keeping lines `<= max_adoc_cols`.
pub(crate) fn inspect_open_border_adoc_span(
    span: &[&str],
    start_ln: usize,
    label: &str,
    ceiling_cols: usize,
    max_adoc_cols: usize,
) -> Vec<(usize, String)> {
    let mut errs = Vec::new();
    if span.len() < 2 {
        errs.push((
            start_ln,
            format!("{label} open-border frame missing closing floor beam"),
        ));
        return errs;
    }
    for (rel_idx, &raw_line) in span.iter().enumerate() {
        let line_no = start_ln + rel_idx;
        if rel_idx == 0 || rel_idx + 1 == span.len() {
            if !is_open_border_beam(raw_line, ceiling_cols) {
                errs.push((
                    line_no,
                    format!(
                        "{label} open-border ceiling/floor beam must be {ceiling_cols} '=' chars"
                    ),
                ));
            }
            continue;
        }
        if raw_line.len() > max_adoc_cols {
            errs.push((
                line_no,
                format!(
                    "{label} open-border line {} cols exceeds {max_adoc_cols} cols",
                    raw_line.len()
                ),
            ));
        }
        let trimmed = raw_line.trim();
        if trimmed.starts_with("||") || trimmed.ends_with("||") {
            errs.push((
                line_no,
                format!("{label} open-border frame forbids vertical '||' side walls"),
            ));
        }
    }
    errs
}

/// Validates open-border `.md` documentation frame: tagged HTML-comment ceiling & floor
/// beams ONLY, forbidding vertical `||` side walls and keeping lines `<= max_md_cols`.
pub(crate) fn inspect_open_border_md_span(
    span: &[&str],
    start_ln: usize,
    label: &str,
    ceiling_cols: usize,
    max_md_cols: usize,
) -> Vec<(usize, String)> {
    let mut errs = Vec::new();
    if span.len() < 2 {
        errs.push((
            start_ln,
            format!("{label} open-border frame missing closing floor beam"),
        ));
        return errs;
    }
    for (rel_idx, &raw_line) in span.iter().enumerate() {
        let line_no = start_ln + rel_idx;
        if rel_idx == 0 {
            if !crate::core::is_tagged_open_border_md_open(raw_line, ceiling_cols) {
                errs.push((
                    line_no,
                    format!("{label} Markdown ceiling beam must be exact {ceiling_cols} cols"),
                ));
            }
            continue;
        }
        if rel_idx + 1 == span.len() {
            if !crate::core::is_tagged_open_border_md_close(raw_line, ceiling_cols) {
                errs.push((
                    line_no,
                    format!("{label} Markdown floor beam must be exact {ceiling_cols} cols"),
                ));
            }
            continue;
        }
        if raw_line.len() > max_md_cols {
            errs.push((
                line_no,
                format!(
                    "{label} open-border line {} cols exceeds {max_md_cols} cols",
                    raw_line.len()
                ),
            ));
        }
        let trimmed = raw_line.trim();
        if trimmed.starts_with("||") || trimmed.ends_with("||") {
            errs.push((
                line_no,
                format!("{label} open-border frame forbids vertical '||' side walls"),
            ));
        }
    }
    errs
}

/// Validates any full Option A (`143`-col) or transitional (`140`-col) Sovereign
/// Terminal-Image span (`Block 2..5`): hull geometry, `<= max_line_cols` active
/// code lanes, and balanced closed `Z=0` / `Z=-1` inner boxes.
pub(crate) fn inspect_framed_image_span(
    span: &[&str],
    start_ln: usize,
    label: &str,
    is_frame: bool,
    rules: &RuleSet,
) -> Vec<(usize, String)> {
    let span_cols = span
        .first()
        .copied()
        .filter(|l| is_supported_vault_width(l.len(), rules.vault_cols))
        .map_or(rules.vault_cols, str::len);
    let p = vault_pillar_idx_for_width(span_cols);
    let room_right_1b = vault_room_right_idx_for_width(span_cols) + 1;
    let mut errs = inspect_sovereign_140_span(span, start_ln, label, span_cols);
    let mut z0_open = 0usize;
    let mut z0_sub_open = 0usize;
    let mut zm1_open = 0usize;

    for (rel_idx, &raw_line) in span.iter().enumerate() {
        let line_no = start_ln + rel_idx;
        if raw_line.len() != span_cols || raw_line.get(p..p + 2) != Some("||") {
            continue;
        }
        let body = strip_vault_comment_prefix(raw_line);
        let is_hull_row = body.starts_with("+==") || body.starts_with("||");

        if !is_hull_row {
            let mut framed_handled = false;
            if let Some((zone, marker, active_len, max_code)) =
                inspect_framed_code_line(raw_line, span_cols)
            {
                framed_handled = true;
                match zone {
                    ColumnZone::Golden
                    | ColumnZone::RiskyValid
                    | ColumnZone::RefactorOptimize => {}
                    ColumnZone::GutterCut | ColumnZone::HullOverflow => errs.push((
                        line_no,
                        format!(
                            "{label} Zone4:GutterCut: active code ({active_len} cols) cuts into \
                             OmniCode hotlink gutter (max {max_code} before '{}')",
                            marker.as_str()
                        ),
                    )),
                }
            }
            if !framed_handled {
                let kind_note = if is_frame {
                    format!(
                        "frame interior row (<= {} payload closed by col-{room_right_1b} `|`)",
                        rules.max_line_cols
                    )
                } else {
                    format!(
                        "active code lane (<= {} code closed by col-{room_right_1b} `# |`)",
                        rules.max_line_cols
                    )
                };
                errs.push((line_no, format!("{label} violates {kind_note}")));
            }
            if !is_frame
                && let Some((code_lane, _)) = raw_line
                    .split_once("// | ||")
                    .or_else(|| raw_line.split_once("// ==| ||"))
                    .or_else(|| raw_line.split_once("// =| ||"))
                && code_lane.trim_end().ends_with('\\')
            {
                errs.push((
                    line_no,
                    format!(
                        "{label} uses trailing `\\` line continuation inside framed C code lane"
                    ),
                ));
            }
            continue;
        }

        let court = strip_vault_comment_prefix(&raw_line[..p]).trim();
        let inner = court.trim_start_matches("||").trim();
        let is_solid_box_floor = inner.starts_with("+---")
            && !inner.contains('[')
            && inner.ends_with('+')
            && inner.len() >= 6
            && inner[1..inner.len() - 1].bytes().all(|b| b == b'-');
        let is_subbox_floor = inner.starts_with("+---")
            && !inner.contains('[')
            && inner.ends_with("====+")
            && inner.len() >= 9
            && inner[1..inner.len() - 5].bytes().all(|b| b == b'-');
        if inner.starts_with("+---[") && inner.ends_with('+') {
            z0_open += 1;
        } else if inner.starts_with("+--[") && inner.ends_with('+') {
            z0_sub_open += 1;
        } else if is_solid_box_floor {
            if z0_open == 0 {
                errs.push((
                    line_no,
                    format!("{label} closes Z=0 chamber box without matching `+---[ ... ]---+`"),
                ));
            } else {
                z0_open -= 1;
            }
        } else if is_subbox_floor {
            if z0_sub_open == 0 {
                errs.push((
                    line_no,
                    format!("{label} closes notched sub-box without matching `+--[ ... ]`"),
                ));
            } else {
                z0_sub_open -= 1;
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
    if z0_sub_open > 0 {
        errs.push((
            end_ln,
            format!("{label} leaves {z0_sub_open} unclosed notched sub-box(es)"),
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
    audit_metadata_scoped(path, text, kind, rules, AuditScope::WholeFile, report)
}

/// Audits Block 1 metadata with explicit whole-file vs block-unit [`AuditScope`].
pub fn audit_metadata_scoped(
    path: &Path,
    text: &str,
    kind: MetadataFileKind,
    rules: &RuleSet,
    scope: AuditScope,
    report: &mut CheckReport,
) -> MetadataAssessment {
    let meta = extract_metadata_with_rules(text, kind, rules);
    let mut hard_errors: Vec<(Option<usize>, String)> = Vec::new();
    let mut gaps: Vec<String> = Vec::new();
    let is_tpl = scope.is_template_schema();

    if rules.require_5block && rules.meta_require_block1_5 {
        if !meta.has_block1_banner {
            hard_errors.push((None, "Missing BLOCK 1: METADATA envelope banner".into()));
        }
        if scope.has_block(5) && !meta.has_block5_banner {
            hard_errors.push((None, "Missing BLOCK 5: CLOSING envelope banner".into()));
        }
    }

    for (line_no, key) in &meta.empty_tags {
        hard_errors.push((
            Some(*line_no),
            format!("Declared metadata tag '@{key}' has empty value"),
        ));
    }

    if let Some(created) = meta.tags.get("created") {
        let trimmed = created.trim();
        let tpl_placeholder = is_tpl
            && (trimmed.starts_with("YYYY-MM-DD") || trimmed.starts_with("<YYYY-MM-DD"));
        if !tpl_placeholder && !is_valid_iso_date_prefix(created) {
            hard_errors.push((
                None,
                format!("Invalid @created ISO date '{created}' (YYYY-MM-DD required)"),
            ));
        }
    }
    if let Some(updated) = meta.tags.get("updated") {
        let trimmed = updated.trim();
        let tpl_placeholder = is_tpl
            && (trimmed.starts_with("YYYY-MM-DD") || trimmed.starts_with("<YYYY-MM-DD"));
        if !tpl_placeholder && !is_valid_iso_date_prefix(updated) {
            hard_errors.push((
                None,
                format!("Invalid @updated ISO date '{updated}' (YYYY-MM-DD required)"),
            ));
        } else if !tpl_placeholder
            && let Some(created) = meta.tags.get("created")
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
    let mut legacy_gaps: Vec<String> = Vec::new();
    let open_ceiling_cols = if kind == MetadataFileKind::Md {
        rules.md_ceiling_cols
    } else {
        rules.adoc_ceiling_cols
    };
    let template_placeholder_seal = is_tpl
        && seal_tag.is_some_and(|s| {
            s.starts_with("OMNI-SEAL-V2:") && (s.contains('<') || s.contains("HEX"))
        });
    let pending_md_seal = kind == MetadataFileKind::Md
        && seal_tag.is_some_and(|s| s.starts_with("PENDING_"));
    if template_placeholder_seal {
        seal_verified_crypto = false;
    } else if pending_md_seal {
        gaps.push("seal:pending-mint (run seal --mint once md ledger row activates)".into());
    } else if let Some(seal_val) = seal_tag {
        match detect_seal_version(seal_val) {
            None => {
                hard_errors.push((
                    None,
                    format!(
                        "Malformed @scripture_seal '{seal_val}' \
                         (expected {}:<O|C|X>:<24hex>:<48hex>)",
                        rules.meta_seal_prefix
                    ),
                ));
            }
            Some(SealVersion::V2Triadic) if !is_valid_seal_v2_syntax(seal_val) => {
                hard_errors.push((
                    None,
                    format!(
                        "Malformed @scripture_seal '{seal_val}' \
                         (expected {}:<O|C|X>:<24hex>:<48hex>)",
                        rules.meta_seal_prefix
                    ),
                ));
            }
            Some(SealVersion::V1Legacy) if !is_valid_seal_v1_syntax(seal_val) => {
                hard_errors.push((
                    None,
                    format!(
                        "Malformed @scripture_seal '{seal_val}' (expected {}:<16hex>:<48hex>)",
                        rules.meta_legacy_seal_prefix
                    ),
                ));
            }
            Some(seal_ver) => {
                let Some(kjv_ref) = kjv_tag else {
                    hard_errors.push((None, "@scripture_seal missing @scripture_kjv".into()));
                    return finalize_assessment(
                        path,
                        meta,
                        hard_errors,
                        gaps,
                        false,
                        rules,
                        report,
                        open_ceiling_cols,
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
                        rules,
                        report,
                        open_ceiling_cols,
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
                        rules,
                        report,
                        open_ceiling_cols,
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
                        rules,
                        report,
                        open_ceiling_cols,
                    );
                };

                if let Err(e) = validate_distinct_witness_refs(kjv_ref, web_ref) {
                    hard_errors.push((None, e));
                }

                match seal_ver {
                    SealVersion::V2Triadic => {
                        if crate::scripture::is_local_cipher_available()
                            && let Some(sc_root) = discover_scripture_root()
                        {
                            let resolved_group = resolve_group_tag(&meta, file_id);
                            let Some(group_tag) = resolved_group else {
                                hard_errors.push((
                                    None,
                                    "@scripture_seal missing @group tag or ledger group entry"
                                        .into(),
                                ));
                                return finalize_assessment(
                                    path,
                                    meta,
                                    hard_errors,
                                    gaps,
                                    false,
                                    rules,
                                    report,
                                    open_ceiling_cols,
                                );
                            };
                            let shape_digest =
                                compute_file_shape_digest(kind.shape_tag(), Some(text));
                            match (
                                load_witness_from_store(&sc_root, "KJV", kjv_ref),
                                load_witness_from_store(&sc_root, "WEB", web_ref),
                            ) {
                                (Ok(kjv_w), Ok(web_w)) => {
                                    let declared_third = meta
                                        .has_block5_third_key
                                        .then_some(meta.block5_third_key_line.as_str());
                                    match unseal_metadata_payload_v2_with_declared_third(
                                        seal_val,
                                        &sc_root,
                                        &kjv_w,
                                        &web_w,
                                        file_id,
                                        &group_tag,
                                        principle,
                                        &shape_digest,
                                        declared_third,
                                    ) {
                                        Ok((_plain, derived_third, _third_text)) => {
                                            seal_verified_crypto = true;
                                            if !meta.has_block5_third_key {
                                                let r = &derived_third.reference;
                                                hard_errors.push((
                                                    None,
                                                    format!(
                                                        "OMNI-SEAL-V2 requires Block 5 \
                                                         @scripture_third_key matching '{r}'"
                                                    ),
                                                ));
                                            } else if !echo_matches_reference(
                                                &meta.block5_third_key_line,
                                                &derived_third.reference,
                                            ) {
                                                let line = &meta.block5_third_key_line;
                                                let r = &derived_third.reference;
                                                hard_errors.push((
                                                    None,
                                                    format!(
                                                        "Block 5 @scripture_third_key '{line}' \
                                                         does not match derived 3rd key '{r}'"
                                                    ),
                                                ));
                                            } else {
                                                let low = meta
                                                    .block5_third_key_line
                                                    .to_ascii_lowercase();
                                                let mode_ok = match derived_third.mode {
                                                    SealMode::Open => {
                                                        !low.contains("(close:")
                                                            && !low.contains("(cross:")
                                                    }
                                                    SealMode::Close => {
                                                        !low.contains("(open:")
                                                            && !low.contains("(cross:")
                                                    }
                                                    SealMode::CrossLock => {
                                                        low.contains("(cross:")
                                                    }
                                                };
                                                if !mode_ok {
                                                    let line = &meta.block5_third_key_line;
                                                    let m = derived_third.mode.as_str();
                                                    hard_errors.push((
                                                        None,
                                                        format!(
                                                            "Block 5 @scripture_third_key \
                                                             '{line}' mode mismatches V2 \
                                                             {m} token"
                                                        ),
                                                    ));
                                                }
                                            }
                                            let combo_gaps =
                                                legacy_combinator_gaps_from_default_ledger(
                                                    file_id,
                                                    kjv_ref,
                                                    web_ref,
                                                    Some(derived_third.mode),
                                                    Some(&derived_third.reference),
                                                );
                                            legacy_gaps.extend(combo_gaps);
                                        }
                                        Err(e) => hard_errors.push((None, e)),
                                    }
                                }
                                (Err(e), _) | (_, Err(e)) => hard_errors.push((None, e)),
                            }
                        } else {
                            seal_verified_crypto = false;
                            if resolve_group_tag(&meta, file_id).is_none() {
                                hard_errors.push((
                                    None,
                                    "@scripture_seal missing @group tag or ledger group entry"
                                        .into(),
                                ));
                            }
                        }
                    }
                    SealVersion::V1Legacy => {
                        legacy_gaps.push(format!(
                            "legacy:{} (upgrade to {} + @scripture_third_key)",
                            rules.meta_legacy_seal_prefix, rules.meta_seal_prefix
                        ));
                        if meta.has_block5_web_echo
                            && !echo_matches_reference(&meta.block5_echo_line, web_ref)
                        {
                            let echo = &meta.block5_echo_line;
                            hard_errors.push((
                                None,
                                format!(
                                    "Block 5 WEB echo '{echo}' does not match \
                                     @scripture_web '{web_ref}'"
                                ),
                            ));
                        }
                        if crate::scripture::is_local_cipher_available()
                            && let Some(sc_root) = discover_scripture_root()
                        {
                            let resolved_group = resolve_group_tag(&meta, file_id);
                            let Some(group_tag) = resolved_group else {
                                hard_errors.push((
                                    None,
                                    "@scripture_seal missing @group tag or ledger group entry"
                                        .into(),
                                ));
                                return finalize_assessment(
                                    path,
                                    meta,
                                    hard_errors,
                                    gaps,
                                    false,
                                    rules,
                                    report,
                                    open_ceiling_cols,
                                );
                            };
                            match (
                                load_witness_v1_compat(&sc_root, "KJV", kjv_ref),
                                load_witness_v1_compat(&sc_root, "WEB", web_ref),
                            ) {
                                (Ok(kjv_w), Ok(web_w)) => {
                                    match unseal_metadata_payload_v1(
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
    if let Some(contract_raw) = meta.metadata_contract_line.as_deref() {
        match parse_contract_kv_tokens(contract_raw) {
            None => hard_errors.push((
                None,
                "Malformed @metadata_contract payload (expected key=value pairs)".into(),
            )),
            Some(_) if !meta.has_metadata_contract_no_leak => hard_errors.push((
                None,
                "@metadata_contract missing mandatory no_leak=true lock".into(),
            )),
            Some(pairs) => {
                let mut schema_tier_val: Option<String> = None;
                let mut contract_arch: Option<String> = None;
                for (k, v) in pairs {
                    let kl = k.to_ascii_lowercase();
                    let vl = v.to_ascii_lowercase();
                    if kl == "archetype" {
                        contract_arch = Some(vl);
                    } else if kl == "audience" {
                        if vl == "tri" && !meta.has_tri_audience {
                            hard_errors.push((
                                None,
                                "@metadata_contract claims audience=tri without \
                                 Everyday + Intermediate + Senior/Systems prose in M.8"
                                    .into(),
                            ));
                        } else if !matches!(vl.as_str(), "dual" | "tri") {
                            hard_errors.push((
                                None,
                                format!("@metadata_contract unknown audience='{v}' (dual|tri)"),
                            ));
                        }
                    } else if kl == "schema_tier" {
                        if !crate::core::is_valid_schema_tier(&vl) {
                            hard_errors.push((
                                None,
                                format!(
                                    "@metadata_contract unknown schema_tier='{v}' \
                                     (minimum|standard|extended|template_schema)"
                                ),
                            ));
                        } else {
                            schema_tier_val = Some(vl);
                        }
                    } else if kl == "subsections" {
                        match vl.parse::<usize>() {
                            Ok(expected) if expected != meta.subsections_found.len() => {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "@metadata_contract claims subsections={expected} while \
                                         Block 1 declares {}",
                                        meta.subsections_found.len()
                                    ),
                                ));
                            }
                            Err(_) => hard_errors.push((
                                None,
                                format!(
                                    "@metadata_contract subsections='{v}' must be an integer"
                                ),
                            )),
                            _ => {}
                        }
                    } else if kl == "groups" {
                        match vl.parse::<usize>() {
                            Ok(expected) if expected != meta.groups_found.len() => {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "@metadata_contract claims groups={expected} while \
                                         Block 1 declares {}",
                                        meta.groups_found.len()
                                    ),
                                ));
                            }
                            Err(_) => hard_errors.push((
                                None,
                                format!("@metadata_contract groups='{v}' must be an integer"),
                            )),
                            _ => {}
                        }
                    }
                }
                if kind == MetadataFileKind::C
                    && let Some(ref tier_v) = schema_tier_val
                {
                    let ext_low = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    if let Some(ref arch_v) = contract_arch {
                        let valid_meta_arch =
                            if rules.meta_c_archetypes.iter().any(|a| a == arch_v) {
                                true
                            } else if let Ok((root, Some(sub))) =
                                crate::core::split_class_and_subclass(arch_v)
                            {
                                let root_ok = match ext_low.as_str() {
                                    "h" | "c" => root == "c_metadata",
                                    "hpp" | "hh" | "hxx" | "cpp" | "cc" | "cxx" => {
                                        root == "cpp_metadata"
                                    }
                                    _ => root == "c_metadata" || root == "cpp_metadata",
                                };
                                root_ok && rules.c_subclasses.iter().any(|c| c == sub)
                            } else {
                                false
                            };
                        if !valid_meta_arch {
                            hard_errors.push((
                                None,
                                format!(
                                    "@metadata_contract declares unknown C/C++ archetype \
                                     '{arch_v}' (expected c_metadata[.<subclass>], \
                                     cpp_metadata[.<subclass>], or meta_c_archetypes)"
                                ),
                            ));
                        }
                    }
                    if let Some(m2_raw) = meta.tags.get("archetype") {
                        let is_tmpl = tier_v == "template_schema";
                        for seg in m2_raw.split(['|', '<', '>']) {
                            let tok = seg.trim();
                            if tok.is_empty() {
                                continue;
                            }
                            if !is_tmpl && tok.contains(' ') {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "Block 1 M.2 @archetype token '{tok}' is not a bounded \
                                         v0.2.0 C/C++ category identifier"
                                    ),
                                ));
                                continue;
                            }
                            let root = tok.split('.').next().unwrap_or(tok);
                            let allowed = rules.meta_c_archetypes.iter().any(|a| a == tok)
                                || rules.body_archetypes.iter().any(|a| a == root)
                                || rules.meta_c_qualifiers.iter().any(|q| q == tok);
                            if !allowed {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "Block 1 M.2 @archetype declares unbounded C/C++ token \
                                         '{tok}' (use bounded meta_c_archetypes, \
                                         body_archetypes, or meta_c_qualifiers)"
                                    ),
                                ));
                            }
                        }
                    }
                } else if kind == MetadataFileKind::Rust
                    && let Some(ref tier_v) = schema_tier_val
                {
                    if let Some(ref arch_v) = contract_arch {
                        let valid_meta_arch =
                            if rules.meta_rust_archetypes.iter().any(|a| a == arch_v) {
                                true
                            } else if let Ok((root, Some(sub))) =
                                crate::core::split_class_and_subclass(arch_v)
                            {
                                root == "rust_metadata"
                                    && rules.rust_subclasses.iter().any(|c| c == sub)
                            } else {
                                false
                            };
                        if !valid_meta_arch {
                            hard_errors.push((
                                None,
                                format!(
                                    "@metadata_contract declares unknown Rust archetype \
                                     '{arch_v}' (expected rust_metadata[.<subclass>] or \
                                     meta_rust_archetypes)"
                                ),
                            ));
                        }
                    }
                    if let Some(m2_raw) = meta.tags.get("archetype") {
                        let is_tmpl = tier_v == "template_schema";
                        for seg in m2_raw.split(['|', '<', '>']) {
                            let tok = seg.trim();
                            if tok.is_empty() {
                                continue;
                            }
                            if !is_tmpl && tok.contains(' ') {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "Block 1 M.2 @archetype token '{tok}' is not a bounded \
                                         v0.2.0 Rust category identifier"
                                    ),
                                ));
                                continue;
                            }
                            let root = tok.split('.').next().unwrap_or(tok);
                            let allowed = rules.meta_rust_archetypes.iter().any(|a| a == tok)
                                || rules.body_archetypes.iter().any(|a| a == root)
                                || rules.meta_rust_qualifiers.iter().any(|q| q == tok);
                            if !allowed {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "Block 1 M.2 @archetype declares unbounded Rust token \
                                         '{tok}' (use bounded meta_rust_archetypes, \
                                         body_archetypes, or meta_rust_qualifiers)"
                                    ),
                                ));
                            }
                        }
                    }
                } else if kind == MetadataFileKind::Go
                    && let Some(ref tier_v) = schema_tier_val
                {
                    if let Some(ref arch_v) = contract_arch {
                        let valid_meta_arch =
                            if rules.meta_go_archetypes.iter().any(|a| a == arch_v) {
                                true
                            } else if let Ok((root, Some(sub))) =
                                crate::core::split_class_and_subclass(arch_v)
                            {
                                root == "go_metadata"
                                    && rules.go_subclasses.iter().any(|c| c == sub)
                            } else {
                                false
                            };
                        if !valid_meta_arch {
                            hard_errors.push((
                                None,
                                format!(
                                    "@metadata_contract declares unknown Go archetype \
                                     '{arch_v}' (expected go_metadata[.<subclass>] or \
                                     meta_go_archetypes)"
                                ),
                            ));
                        }
                    }
                    if let Some(m2_raw) = meta.tags.get("archetype") {
                        let is_tmpl = tier_v == "template_schema";
                        for seg in m2_raw.split(['|', '<', '>']) {
                            let tok = seg.trim();
                            if tok.is_empty() {
                                continue;
                            }
                            if !is_tmpl && tok.contains(' ') {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "Block 1 M.2 @archetype token '{tok}' is not a bounded \
                                         v0.2.0 Go category identifier"
                                    ),
                                ));
                                continue;
                            }
                            let root = tok.split('.').next().unwrap_or(tok);
                            let allowed = rules.meta_go_archetypes.iter().any(|a| a == tok)
                                || rules.body_archetypes.iter().any(|a| a == root)
                                || rules.meta_go_qualifiers.iter().any(|q| q == tok);
                            if !allowed {
                                hard_errors.push((
                                    None,
                                    format!(
                                        "Block 1 M.2 @archetype declares unbounded Go token \
                                         '{tok}' (use bounded meta_go_archetypes, \
                                         body_archetypes, or meta_go_qualifiers)"
                                    ),
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    if kind.supports_vault_140() {
        for m in &rules.meta_standard_modules {
            if !meta.modules_found.contains(m) {
                gaps.push(format!("module:{m}"));
            }
        }
        if !meta.is_open_border_doc {
            for z in &rules.meta_z_markers {
                if !meta.z_markers_found.contains(z) {
                    gaps.push(format!("z-relief:{z}"));
                }
            }
        }
        for tag in rules.all_standard_metadata_tags() {
            if meta.is_open_border_doc
                && (matches!(tag, "system" | "chassis" | "scale")
                    || (kind == MetadataFileKind::Md && tag == "author"))
            {
                continue;
            }
            if !meta.tags.contains_key(tag) {
                gaps.push(format!("tag:@{tag}"));
            }
        }
        if !meta.has_purpose_dual_audience {
            gaps.push("purpose-dual-audience (Everyday + Systems/Architects)".into());
        }
        if scope.has_block(5) && !meta.has_block5_third_key {
            if meta.has_block5_web_echo {
                legacy_gaps.push(
                    "legacy:block5-web-echo (replace @scripture_web_echo with @scripture_third_key)"
                        .into(),
                );
            } else if rules.meta_require_block5_web_echo && !pending_md_seal {
                gaps.push("block5-third-key".into());
            }
        }
        let requires_m0_m9_vault = matches!(
            kind,
            MetadataFileKind::Toml
                | MetadataFileKind::Slate
                | MetadataFileKind::Frame
                | MetadataFileKind::Tablet
                | MetadataFileKind::Cmake
                | MetadataFileKind::Makefile
                | MetadataFileKind::C
                | MetadataFileKind::Rust
                | MetadataFileKind::Go
        );
        if requires_m0_m9_vault || meta.is_open_border_doc {
            let (target, prefix) = if requires_m0_m9_vault && meta.has_140_vault_hull {
                (&mut legacy_gaps, "legacy:")
            } else {
                (&mut gaps, "")
            };
            if rules.meta_require_index_m0 && !meta.has_m0_index {
                target.push(format!("{prefix}m0-index"));
            }
            if !meta.is_open_border_doc && rules.meta_require_flow_arrow && !meta.has_flow_arrow {
                target.push(format!("{prefix}flow-arrow"));
            }
            if rules.meta_require_metadata_contract
                && (!meta.has_m9_contract || meta.metadata_contract_line.is_none())
            {
                target.push(format!("{prefix}m9-contract"));
            }
        }
    } else if !meta.has_block5_third_key {
        if meta.has_block5_web_echo {
            legacy_gaps.push(
                "legacy:block5-web-echo (replace @scripture_web_echo with @scripture_third_key)"
                    .into(),
            );
        } else {
            gaps.push("block5-third-key".into());
        }
    }

    if meta.has_140_vault_hull && !gaps.is_empty() && !pending_md_seal {
        hard_errors.push((
            None,
            format!(
                "Incomplete {}-col Sovereign Vault missing: {}",
                meta.detected_vault_cols,
                gaps.join(", ")
            ),
        ));
    }

    if matches!(
        kind,
        MetadataFileKind::Toml
            | MetadataFileKind::Slate
            | MetadataFileKind::Frame
            | MetadataFileKind::Tablet
            | MetadataFileKind::Cmake
            | MetadataFileKind::Makefile
            | MetadataFileKind::C
            | MetadataFileKind::Rust
            | MetadataFileKind::Go
    ) && meta.has_140_vault_hull
        && hard_errors.is_empty()
    {
        let pairs = meta
            .metadata_contract_line
            .as_deref()
            .and_then(parse_contract_kv_tokens)
            .unwrap_or_default();
        let schema_tier = pairs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("schema_tier"))
            .map(|(_, v)| v.to_ascii_lowercase());
        let audience = pairs
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("audience"))
            .map(|(_, v)| v.to_ascii_lowercase());
        match schema_tier.as_deref() {
            None => legacy_gaps.push(
                "legacy:v0.2-schema-tier (declare schema_tier=minimum|standard|extended \
                 in @metadata_contract)"
                    .into(),
            ),
            Some("minimum") => {
                gaps.push("minimal:schema-tier-minimum (explicit v0.2.0 minimum tier)".into());
            }
            Some(_) => {}
        }
        if schema_tier.as_deref() != Some("minimum")
            && (audience.as_deref() != Some("tri") || !meta.has_tri_audience)
        {
            legacy_gaps.push(
                "legacy:v0.2-tri-audience (upgrade M.8 & @metadata_contract to audience=tri)"
                    .into(),
            );
        }
    }

    gaps.extend(legacy_gaps);

    let is_matched_open_border =
        meta.is_open_border_doc && meta.detected_vault_cols == open_ceiling_cols;
    if kind.supports_vault_140()
        && meta.has_140_vault_hull
        && !is_matched_open_border
        && meta.detected_vault_cols != 0
        && meta.detected_vault_cols != rules.vault_cols
        && hard_errors.is_empty()
    {
        gaps.push(format!(
            "vault-{} (transitional {}-col hull; upgrade to Option A {}+1 LF = {} B)",
            rules.vault_cols,
            meta.detected_vault_cols,
            rules.vault_cols,
            rules.vault_cols + 1
        ));
    }

    finalize_assessment(
        path,
        meta,
        hard_errors,
        gaps,
        seal_verified_crypto,
        rules,
        report,
        open_ceiling_cols,
    )
}

#[allow(clippy::too_many_arguments)]
fn finalize_assessment(
    path: &Path,
    extracted: ExtractedMetadata,
    hard_errors: Vec<(Option<usize>, String)>,
    gaps: Vec<String>,
    seal_verified_crypto: bool,
    rules: &RuleSet,
    report: &mut CheckReport,
    open_ceiling_cols: usize,
) -> MetadataAssessment {
    let is_matched_open_border =
        extracted.is_open_border_doc && extracted.detected_vault_cols == open_ceiling_cols;
    let is_transitional_140 = extracted.has_140_vault_hull
        && !is_matched_open_border
        && extracted.detected_vault_cols != 0
        && extracted.detected_vault_cols != rules.vault_cols;
    let has_legacy_gap = gaps.iter().any(|g| g.starts_with("legacy:"));
    let only_minimal_gaps = !gaps.is_empty() && gaps.iter().all(|g| g.starts_with("minimal:"));
    let is_legacy_rev5 = !extracted.has_skeleton_marker
        && (extracted.bare_date_line.is_some()
            || extracted.has_purpose_dual_audience
            || extracted.tags.len() > rules.meta_minimal_max_tags);

    let tier = if !hard_errors.is_empty() {
        for (line_no, msg) in hard_errors {
            report.push_error(path, line_no, msg);
        }
        MetadataTier::Misaligned
    } else if gaps.is_empty() {
        MetadataTier::Standard
    } else if only_minimal_gaps
        && rules.meta_allow_minimal_skeleton
        && !is_transitional_140
        && extracted.bare_date_line.is_none()
    {
        MetadataTier::Minimal
    } else if !rules.meta_allow_minimal_skeleton
        || is_transitional_140
        || is_legacy_rev5
        || has_legacy_gap
    {
        MetadataTier::AlignedOutdated
    } else {
        MetadataTier::Minimal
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
    group_for_file_id_from_default_ledger(file_id)
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Track Root CMakeLists.txt Auditor Re-Export
// -----------------------------------------------------------------------------

pub use crate::auditors::cmake::audit_cmake_content_with_rules;

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Pure In-Memory Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

/// Verifies O(1) Quad-State Metadata classification (`+1:STANDARD`, `0:MINIMAL`,
/// `-1:OUTDATED`, `NULL:ERROR`) purely in memory without touching disk.
pub fn metadata_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let skeleton = "// BLOCK 1:\n// @id omnicode.skeleton\n// BLOCK 2:\n// BLOCK 3:\n\
                    // BLOCK 4:\n// BLOCK 5:\n";
    let mut r_skel = CheckReport::default();
    let a_skel = audit_metadata_with_rules(
        Path::new("skeleton.rs"),
        skeleton,
        MetadataFileKind::Rust,
        &rules,
        &mut r_skel,
    );
    if a_skel.tier != MetadataTier::Minimal || r_skel.error_count() != 0 {
        return Err("metadata self-audit failed: clean skeleton did not yield 0:MINIMAL");
    }

    let legacy = "// BLOCK 1:\n// @version 0.1.3-dev\n// @date 2026-11-21\n// BLOCK 2:\n\
                  // BLOCK 3:\n// BLOCK 4:\n// BLOCK 5:\n";
    let mut r_legacy = CheckReport::default();
    let a_legacy = audit_metadata_with_rules(
        Path::new("legacy.rs"),
        legacy,
        MetadataFileKind::Rust,
        &rules,
        &mut r_legacy,
    );
    if a_legacy.tier != MetadataTier::AlignedOutdated || r_legacy.error_count() != 0 {
        return Err("metadata self-audit failed: clean legacy did not yield -1:OUTDATED");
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
        return Err("metadata self-audit failed: broken metadata did not yield NULL:ERROR");
    }

    Ok(())
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::core::T4Verdict;
    use crate::scripture::{
        LoadedWitness, SealMode, coord_from_ordinal, derive_third_key_offline,
        derive_third_key_witness, load_third_key_text, seal_metadata_payload,
        seal_metadata_payload_v2,
    };

    fn sample_witnesses() -> (LoadedWitness, LoadedWitness) {
        if let Some(root) = discover_scripture_root() {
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
        }
    }

    fn sample_third_for(
        kjv: &LoadedWitness,
        web: &LoadedWitness,
        file_id: &str,
        group_tag: &str,
        principle: &str,
    ) -> (crate::scripture::ThirdKeyWitness, String) {
        if !crate::scripture::is_local_cipher_available() {
            return (
                crate::scripture::ThirdKeyWitness {
                    mode: SealMode::Open,
                    plane: "WEB".into(),
                    ordinal: 15994,
                    reference: "Psalm 119:105".into(),
                    coord: coord_from_ordinal(15994),
                    variant_sentinel: None,
                    prelock_signal: None,
                    txt_path: None,
                },
                "Your word is a lamp to my feet, and a light for my path.".into(),
            );
        }
        if let Some(root) = discover_scripture_root() {
            let tw = derive_third_key_witness(
                &root,
                kjv,
                web,
                file_id,
                group_tag,
                principle,
                SealMode::Open,
            )
            .unwrap();
            let tt = load_third_key_text(&root, &tw).unwrap();
            (tw, tt)
        } else {
            derive_third_key_offline(kjv, web, file_id, group_tag, principle, SealMode::Open)
                .unwrap()
        }
    }

    fn sample_140_standard_toml() -> String {
        let (kjv, web) = sample_witnesses();
        let principle = "Truthful geometry holds";
        let (third, third_text) =
            sample_third_for(&kjv, &web, "omnicode.test.standard", "test.group", principle);
        let placeholder = "OMNI-SEAL-V2:O:000000000000000000000000:\
                           000000000000000000000000000000000000000000000000";

        let top = format!("# +{}+{}+", "=".repeat(119), "=".repeat(19));
        let row = |left: &str, right: &str| {
            let lpad = format!("{left:<117}");
            let rpad = format!("{right:<16}");
            format!("# || {lpad}|| {rpad}||")
        };
        let m0_hdr = "+---[ M.0: METADATA INDEX (M.0 -> M.1..M.9 | METADATA --> OPENING) ]---+";
        let m1_hdr = "+---[ M.1: HEADER & LINEAGE | M.2: IDENTITY | M.3: LIFECYCLE ]---+";
        let m4_hdr = "+---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS | M.6: SEAMS ]---+";
        let mut out = vec![
            top.clone(),
            row(
                "BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | M.0..M.9",
                "[Z:+1] METADATA",
            ),
            row(m0_hdr, "[M.0] INDEX"),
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
            row(&format!(": @scripture_seal {placeholder}"), "[M.7] CIPHER"),
            row("+ - [ M.8: PURPOSE & ARCHITECTURAL ROLE (Z=-1) ] - +", "[M.8] Z=-1"),
            row(": PURPOSE & ARCHITECTURAL ROLE:", "[M.8] INTENT"),
            row(": For Everyday Builders: Clear 140-col Vault.", "[M.8] HUMAN"),
            row(": For Intermediate Developers: Mapped Z-relief.", "[M.8] MID"),
            row(": For Systems Architects: Verified Z-relief.", "[M.8] ENGINE"),
            row("+ - [ M.9: METADATA CONTRACT & HANDOFF GATE (Z=-1) ] - +", "[M.9] Z=-1"),
            row(
                concat!(
                    ": @metadata_contract archetype=toml_metadata | ",
                    "modules=10 | tags=24 | seal=V2 | no_leak=true"
                ),
                "[M.9] CONTRACT",
            ),
            row(
                ": @metadata_contract+ audience=tri | schema_tier=standard",
                "[M.9] CONTRACT+",
            ),
            top,
        ];
        out.extend([
            "# BLOCK 2: OPENING".to_string(),
            "# BLOCK 3: BODY".to_string(),
            "# BLOCK 4: AUDIT".to_string(),
            "# BLOCK 5: CLOSING".to_string(),
            format!(
                "# @scripture_third_key {} (open:WEB) [{}]",
                third.reference, third.coord.label
            ),
            format!("#   \"{third_text}\""),
        ]);
        let draft = out.join("\n");
        if !crate::scripture::is_local_cipher_available() {
            return draft;
        }
        let shape = compute_file_shape_digest("toml", Some(&draft));
        let tok = seal_metadata_payload_v2(
            &kjv,
            &web,
            &third,
            &third_text,
            "omnicode.test.standard",
            "test.group",
            principle,
            &shape,
        )
        .unwrap();
        draft.replacen(placeholder, &tok.token, 1)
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

        let row = |left: &str, right: &str| -> String {
            format!("# || {left:<117}|| {right:<16}||")
        };
        let ext_block = [
            row("| @width_ladder  16b..64b <=> 8t..32t", "[EXT] LADDER"),
            row("| @envelope      NULL..MIN..IDEAL..MAX", "[EXT] ENVELOPE"),
            row("| @format        multi_target | polyglot", "[EXT] FORMAT"),
            row("+---[ M.10: EXPLORATORY DOMAIN PROFILE ]---+", "[M.10] EXPLORE"),
            row("| @tags          tier_elastic,dar_sensor", "[M.10] TAGS"),
        ]
        .join("\n");
        let with_ext = src.replacen(
            &row("| @scale         O(1)", "[M.5] BIG-O"),
            &format!("{}\n{ext_block}", row("| @scale         O(1)", "[M.5] BIG-O")),
            1,
        );
        let mut r_ext = CheckReport::default();
        let a_ext = audit_metadata_with_rules(
            Path::new("ext_meta.toml"),
            &with_ext,
            MetadataFileKind::Toml,
            &rules,
            &mut r_ext,
        );
        assert_eq!(r_ext.verdict(), T4Verdict::Proceed, "{:?}", r_ext.issues);
        assert_eq!(a_ext.tier, MetadataTier::Standard, "gaps: {:?}", a_ext.gaps);
        assert!(a_ext.extracted.custom_tags.iter().any(|t| t == "width_ladder"));
        assert!(a_ext.extracted.custom_tags.iter().any(|t| t == "envelope"));
        assert!(a_ext.extracted.custom_tags.iter().any(|t| t == "format"));
        assert!(a_ext.extracted.custom_tags.iter().any(|t| t == "tags"));
        assert_eq!(a_ext.extracted.exploratory_modules, vec!["M.10"]);

        let empty_ext = with_ext.replacen(
            &row("| @envelope      NULL..MIN..IDEAL..MAX", "[EXT] ENVELOPE"),
            &row("| @envelope", "[EXT] EMPTY"),
            1,
        );
        let mut r_empty = CheckReport::default();
        let a_empty = audit_metadata_with_rules(
            Path::new("empty_ext.toml"),
            &empty_ext,
            MetadataFileKind::Toml,
            &rules,
            &mut r_empty,
        );
        assert_eq!(a_empty.tier, MetadataTier::Misaligned);

        // v0.1.3 framed TOML (no schema_tier/audience=tri) -> -1:OUTDATED, 0 errors, PROCEED.
        let (kjv, web) = sample_witnesses();
        let principle = "Truthful geometry holds";
        let (third, third_text) =
            sample_third_for(&kjv, &web, "omnicode.test.standard", "test.group", principle);
        let seal_line = src
            .lines()
            .find(|l| l.contains("@scripture_seal OMNI-SEAL-V2:"))
            .unwrap()
            .to_string();
        let reseal = |draft: String| -> String {
            if !crate::scripture::is_local_cipher_available() {
                return draft;
            }
            let shape = compute_file_shape_digest("toml", Some(&draft));
            let tok = seal_metadata_payload_v2(
                &kjv,
                &web,
                &third,
                &third_text,
                "omnicode.test.standard",
                "test.group",
                principle,
                &shape,
            )
            .unwrap();
            let new_seal = row(&format!(": @scripture_seal {}", tok.token), "[M.7] CIPHER");
            draft.replacen(&seal_line, &new_seal, 1)
        };
        let old_c_plus =
            row(": @metadata_contract+ audience=tri | schema_tier=standard", "[M.9] CONTRACT+");
        let v013_legacy = reseal(
            src.replace(
                &row(": For Intermediate Developers: Mapped Z-relief.", "[M.8] MID"),
                &row(": Context note inside M.8 vault.", "[M.8] NOTE"),
            )
            .replace(&old_c_plus, &row(": Handing Static Hemisphere X to Block 2.", "[M.9] GATE")),
        );
        let mut r_leg = CheckReport::default();
        let a_leg = audit_metadata_with_rules(
            Path::new("v013_legacy.toml"),
            &v013_legacy,
            MetadataFileKind::Toml,
            &rules,
            &mut r_leg,
        );
        assert_eq!(r_leg.verdict(), T4Verdict::Proceed, "{:?}", r_leg.issues);
        assert_eq!(r_leg.error_count(), 0);
        assert_eq!(a_leg.tier, MetadataTier::AlignedOutdated, "gaps: {:?}", a_leg.gaps);
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-schema-tier")));
        assert!(a_leg.gaps.iter().any(|g| g.starts_with("legacy:v0.2-tri-audience")));

        // v0.2.0 explicit schema_tier=minimum (dual audience ok) -> 0:MINIMAL, 0 errors.
        let v020_min = reseal(
            src.replace(
                &row(": For Intermediate Developers: Mapped Z-relief.", "[M.8] MID"),
                &row(": Compact v0.2.0 minimum M.8 note.", "[M.8] NOTE"),
            )
            .replace(&old_c_plus, &row(": @metadata_contract+ schema_tier=minimum", "[M.9] TIER")),
        );
        let mut r_min = CheckReport::default();
        let a_min = audit_metadata_with_rules(
            Path::new("v020_min.toml"),
            &v020_min,
            MetadataFileKind::Toml,
            &rules,
            &mut r_min,
        );
        assert_eq!(r_min.verdict(), T4Verdict::Proceed, "{:?}", r_min.issues);
        assert_eq!(r_min.error_count(), 0);
        assert_eq!(a_min.tier, MetadataTier::Minimal, "gaps: {:?}", a_min.gaps);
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

        let mut r_same = CheckReport::default();
        let same_witness = sample_140_standard_toml()
            .replace("Proverbs 24:3", "Proverbs 22:28");
        let a_same = audit_metadata_with_rules(
            Path::new("same_witness.toml"),
            &same_witness,
            MetadataFileKind::Toml,
            &rules,
            &mut r_same,
        );
        assert_eq!(a_same.tier, MetadataTier::Misaligned);
        assert_eq!(r_same.verdict(), T4Verdict::Rollback);
        assert!(
            r_same
                .issues
                .iter()
                .any(|i| i.message.contains("TWO DISTINCT") && i.message.contains("19:15")),
            "expected distinct-witness rejection, got {:?}",
            r_same.issues
        );
    }

    #[test]
    fn test_metadata_sec2_never_fail_rejects_trailing_backslash_in_framed_c() {
        let rules = RuleSet::builtin_rev5();
        let ok_code = "#define OMNI_GOOD_OK 1U";
        let ok_line = format!("{ok_code:<117}// | || [O.1] GOOD_DEF  ||");
        let bad_code = "#define OMNI_BAD(x) \\";
        let bad_line = format!("{bad_code:<117}// | || [O.1] BAD_DEF   ||");
        assert_eq!(ok_line.len(), 143);
        assert_eq!(bad_line.len(), 143);

        let ok_errs = inspect_framed_image_span(&[ok_line.as_str()], 1, "C Frame", false, &rules);
        assert!(ok_errs.is_empty(), "unexpected errors: {ok_errs:?}");

        let bad_errs = inspect_framed_image_span(&[bad_line.as_str()], 1, "C Frame", false, &rules);
        assert!(
            bad_errs.iter().any(|(_, m)| m.contains("line continuation")),
            "expected trailing backslash error, got {bad_errs:?}"
        );

        let key_code = "#define OMNI_KEY_OK 1U";
        let key_line = format!("{key_code:<115}// ==| || [O.1] KEY_DEF   ||");
        let dox_line = format!(
            concat!(
                "/// ||   + - [ O.2: Recessed Doxygen ] - - - - - - - - - - - - ",
                "- - - - {}+ || [O.2] DOX       ||"
            ),
            "- ".repeat(26)
        );
        assert_eq!(key_line.len(), 143);
        let key_errs = inspect_framed_image_span(&[key_line.as_str()], 1, "C Key", false, &rules);
        assert!(key_errs.is_empty(), "key border failed: {key_errs:?}");
        assert_eq!(strip_vault_comment_prefix(&dox_line).get(0..2), Some("||"));

        let cap_row = format!("// +{}+{}+", "=".repeat(118), "=".repeat(19));
        let room_open = format!(
            "// || +---[ O.1: Room ]{}+ ||                 ||",
            "-".repeat(97)
        );
        let sub_open = format!(
            "// || +--[ KEY ]{}====+ || >> KEY          ||",
            "-".repeat(100)
        );
        let sub_close = format!(
            "// || +{}====+ ||                 ||",
            "-".repeat(109)
        );
        let room_close = format!("// || +{}+ ||                 ||", "-".repeat(113));
        let nest_errs = inspect_framed_image_span(
            &[&cap_row, &room_open, &sub_open, &key_line, &sub_close, &room_close, &cap_row],
            1,
            "Nested C",
            false,
            &rules,
        );
        assert!(nest_errs.is_empty(), "nested subbox failed: {nest_errs:?}");
    }

    #[test]
    fn test_metadata_sec2_offwidth_seal_avoids_malformed_seal_cascade() {
        let rules = RuleSet::builtin_rev5();
        let src = sample_140_standard_toml();
        let offwidth: String = src
            .lines()
            .map(|l| {
                if l.contains("@scripture_seal") {
                    l.replacen(" || [M.7]", "|| [M.7]", 1)
                } else {
                    l.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let mut r = CheckReport::default();
        let a = audit_metadata_with_rules(
            Path::new("offwidth.toml"),
            &offwidth,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(a.tier, MetadataTier::Misaligned);
        assert!(
            r.issues
                .iter()
                .any(|i| i.message.contains("line width 142 != canonical 143 cols")),
            "expected width error, got: {:?}",
            r.issues
        );
        assert!(
            !r.issues
                .iter()
                .any(|i| i.message.contains("Malformed @scripture_seal")),
            "unexpected cascade: {:?}",
            r.issues
        );
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Minimal Skeleton & Legacy Outdated Zero Errors)
    // -------------------------------------------------------------------------

    #[test]
    fn test_metadata_sec3_invariants_minimal_skeleton_and_legacy_outdated() {
        let rules = RuleSet::builtin_rev5();
        let skeleton = "# BLOCK 1:\n# @id omnicode.skel\n# BLOCK 2:\n# BLOCK 3:\n\
                        # BLOCK 4:\n# BLOCK 5:\n";
        let mut r_skel = CheckReport::default();
        let a_skel = audit_metadata_with_rules(
            Path::new("skel.toml"),
            skeleton,
            MetadataFileKind::Toml,
            &rules,
            &mut r_skel,
        );
        assert_eq!(a_skel.tier, MetadataTier::Minimal);
        assert_eq!(r_skel.verdict(), T4Verdict::Proceed);
        assert_eq!(r_skel.metadata_minimal, 1);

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
        assert!(a.gaps.iter().any(|g| g.contains("vault-143")));
        assert!(a.gaps.iter().any(|g| g.contains("legacy:@date")));
    }

    #[test]
    fn test_metadata_sec3_invariants_multiline_principle_unseals() {
        let rules = RuleSet::builtin_rev5();
        let (kjv, web) = sample_witnesses();
        let multi = "Truthful geometry holds cleanly across lines one and two.";
        let (third, third_text) =
            sample_third_for(&kjv, &web, "omnicode.test.standard", "test.group", multi);
        let placeholder = "OMNI-SEAL-V2:O:000000000000000000000000:\
                           000000000000000000000000000000000000000000000000";

        let src = sample_140_standard_toml();
        let row = |left: &str, right: &str| format!("# || {left:<117}|| {right:<16}||");
        let old_seal_line = src
            .lines()
            .find(|l| l.contains(": @scripture_seal "))
            .unwrap()
            .to_string();
        let new_seal_placeholder = row(&format!(": @scripture_seal {placeholder}"), "[M.7] CIPHER");
        let l1 = row(
            ": @principle     Truthful geometry holds cleanly across lines",
            "[M.7] BRIDGE",
        );
        let l2 = row(":                one and two.", "[M.7] BRIDGE2");
        let old_p = row(": @principle     Truthful geometry holds", "[M.7] BRIDGE");
        let old_third_line = src
            .lines()
            .find(|l| l.starts_with("# @scripture_third_key"))
            .unwrap()
            .to_string();
        let new_third_line = format!(
            "# @scripture_third_key {} (open:WEB) [{}]",
            third.reference, third.coord.label
        );
        let draft = src
            .replace(&old_p, &format!("{l1}\n{l2}"))
            .replace(&old_seal_line, &new_seal_placeholder)
            .replace(&old_third_line, &new_third_line);
        let patched = if crate::scripture::is_local_cipher_available() {
            let shape = compute_file_shape_digest("toml", Some(&draft));
            let tok = seal_metadata_payload_v2(
                &kjv,
                &web,
                &third,
                &third_text,
                "omnicode.test.standard",
                "test.group",
                multi,
                &shape,
            )
            .unwrap();
            draft.replacen(placeholder, &tok.token, 1)
        } else {
            draft
        };

        let mut r = CheckReport::default();
        let a = audit_metadata_with_rules(
            Path::new("multi.toml"),
            &patched,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(a.tier, MetadataTier::Standard, "issues: {:?} gaps: {:?}", r.issues, a.gaps);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert_eq!(a.extracted.tags.get("principle").map(String::as_str), Some(multi));
    }

    #[test]
    fn test_metadata_sec3_t4_legacy_v1_outdated_and_tampered_v1_rejected() {
        if !crate::scripture::is_local_cipher_available() {
            return;
        }
        let rules = RuleSet::builtin_rev5();
        let (kjv_v1, web_v1) = if let Some(root) = discover_scripture_root() {
            (
                load_witness_v1_compat(&root, "KJV", "Proverbs 22:28").unwrap(),
                load_witness_v1_compat(&root, "WEB", "Proverbs 24:3").unwrap(),
            )
        } else {
            sample_witnesses()
        };
        let principle = "Truthful geometry holds";
        let v1_tok = seal_metadata_payload(
            &kjv_v1,
            &web_v1,
            "omnicode.test.standard",
            "test.group",
            principle,
        );
        let src = sample_140_standard_toml();
        let row = |left: &str, right: &str| format!("# || {left:<117}|| {right:<16}||");
        let old_seal_line = src
            .lines()
            .find(|l| l.contains(": @scripture_seal "))
            .unwrap()
            .to_string();
        let v1_seal_line = row(&format!(": @scripture_seal {}", v1_tok.token), "[M.7] CIPHER");
        let old_third_line = src
            .lines()
            .find(|l| l.starts_with("# @scripture_third_key"))
            .unwrap()
            .to_string();
        let legacy_src = src.replace(&old_seal_line, &v1_seal_line).replace(
            &old_third_line,
            "# @scripture_web_echo Proverbs 24:3 :: \"Through wisdom...\"",
        );

        let mut r_v1 = CheckReport::default();
        let a_v1 = audit_metadata_with_rules(
            Path::new("legacy_v1.toml"),
            &legacy_src,
            MetadataFileKind::Toml,
            &rules,
            &mut r_v1,
        );
        assert_eq!(
            a_v1.tier,
            MetadataTier::AlignedOutdated,
            "issues: {:?} gaps: {:?}",
            r_v1.issues,
            a_v1.gaps
        );
        assert_eq!(r_v1.error_count(), 0);
        assert_eq!(r_v1.verdict(), T4Verdict::Proceed);
        if discover_scripture_root().is_some() {
            assert!(a_v1.seal_verified_crypto);
        }
        assert!(a_v1.gaps.iter().any(|g| g.starts_with("legacy:OMNI-SEAL-V1")));

        let mut bytes = v1_tok.token.as_bytes().to_vec();
        let last = bytes.len() - 1;
        bytes[last] = if bytes[last] == b'0' { b'1' } else { b'0' };
        let bad_v1_tok = String::from_utf8(bytes).unwrap();
        let bad_v1_line = row(&format!(": @scripture_seal {bad_v1_tok}"), "[M.7] CIPHER");
        let tampered_src = legacy_src.replace(&v1_seal_line, &bad_v1_line);
        let mut r_bad = CheckReport::default();
        let a_bad = audit_metadata_with_rules(
            Path::new("tampered_v1.toml"),
            &tampered_src,
            MetadataFileKind::Toml,
            &rules,
            &mut r_bad,
        );
        assert_eq!(a_bad.tier, MetadataTier::Misaligned);
        assert_eq!(r_bad.verdict(), T4Verdict::Rollback);
        if discover_scripture_root().is_some() {
            assert!(!a_bad.seal_verified_crypto);
            assert!(r_bad.error_count() >= 1);
        }
    }

    #[test]
    fn test_metadata_sec2_never_fail_rejects_malformed_or_leaky_metadata_contract() {
        let rules = RuleSet::builtin_rev5();
        let src = sample_140_standard_toml();
        let row = |left: &str, right: &str| format!("# || {left:<117}|| {right:<16}||");
        let old_contract = row(
            concat!(
                ": @metadata_contract archetype=toml_metadata | ",
                "modules=10 | tags=24 | seal=V2 | no_leak=true"
            ),
            "[M.9] CONTRACT",
        );

        let leaky = src.replacen(
            &old_contract,
            &row(
                ": @metadata_contract archetype=toml_metadata | modules=10 | tags=24 | seal=V2",
                "[M.9] CONTRACT",
            ),
            1,
        );
        let mut r_leaky = CheckReport::default();
        let a_leaky = audit_metadata_with_rules(
            Path::new("leaky_contract.toml"),
            &leaky,
            MetadataFileKind::Toml,
            &rules,
            &mut r_leaky,
        );
        assert_eq!(a_leaky.tier, MetadataTier::Misaligned);
        assert_eq!(r_leaky.verdict(), T4Verdict::Rollback);
        assert!(
            r_leaky
                .issues
                .iter()
                .any(|i| i.message.contains("no_leak=true")),
            "expected no_leak=true error, got {:?}",
            r_leaky.issues
        );

        let malformed = src.replacen(
            &old_contract,
            &row(
                ": @metadata_contract broken_unkeyed_prose_without_equals",
                "[M.9] CONTRACT",
            ),
            1,
        );
        let mut r_bad = CheckReport::default();
        let a_bad = audit_metadata_with_rules(
            Path::new("bad_contract.toml"),
            &malformed,
            MetadataFileKind::Toml,
            &rules,
            &mut r_bad,
        );
        assert_eq!(a_bad.tier, MetadataTier::Misaligned);
        assert_eq!(r_bad.verdict(), T4Verdict::Rollback);
        assert!(
            r_bad
                .issues
                .iter()
                .any(|i| i.message.contains("Malformed @metadata_contract")),
            "expected malformed contract error, got {:?}",
            r_bad.issues
        );
    }

    #[test]
    fn test_metadata_sec3_toml_legacy_vault_without_m0_m9_is_outdated_zero_errors() {
        let rules = RuleSet::builtin_rev5();
        let (kjv, web) = sample_witnesses();
        let principle = "Truthful geometry holds";
        let (third, third_text) =
            sample_third_for(&kjv, &web, "omnicode.test.legacy", "test.group", principle);
        let placeholder = "OMNI-SEAL-V2:O:000000000000000000000000:\
                           000000000000000000000000000000000000000000000000";
        let top = format!("# +{}+{}+", "=".repeat(119), "=".repeat(19));
        let row = |left: &str, right: &str| format!("# || {left:<117}|| {right:<16}||");
        let m1_hdr = "+---[ M.1: HEADER & LINEAGE | M.2: IDENTITY | M.3: LIFECYCLE ]---+";
        let m4_hdr = "+---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS | M.6: SEAMS ]---+";
        let draft = [
            top.clone(),
            row("BLOCK 1: METADATA VAULT | Z=+1 HULL | M.1..M.8", "[Z:+1] HULL"),
            row(m1_hdr, "[M.1..M.3] Z=0"),
            row("| @project       OmniCode", "[Z:0] SURFACE"),
            row("| @file          legacy_143.toml", "[M.1] ID"),
            row("| @id            omnicode.test.legacy", "[M.2] GROUP"),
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
            row("| @role          Legacy 143 Vault", "[M.4] ROLE"),
            row("| @maturity      Rev 5", "[M.4] STAGE"),
            row("| @chassis       zero-deps", "[M.5] FLOOR"),
            row("| @scale         O(1)", "[M.5] BIG-O"),
            row("| @seams         in: rules | out: cli", "[M.6] SEAMS"),
            row("| @invariants    1. Pure ASCII 143 cols.", "[M.6] RULES"),
            row("+ - [ M.7: DUAL-WITNESS SEAL (Z=-1 RECESS) ] - +", "[M.7] Z=-1"),
            row(": @scripture_kjv Proverbs 22:28", "[Z:-1] ANCHOR"),
            row(": @scripture_web Proverbs 24:3", "[Z:-1] LIGHT"),
            row(": @principle     Truthful geometry holds", "[M.7] BRIDGE"),
            row(&format!(": @scripture_seal {placeholder}"), "[M.7] CIPHER"),
            row("+ - [ M.8: PURPOSE & ARCHITECTURAL ROLE (Z=-1) ] - +", "[M.8] Z=-1"),
            row(": PURPOSE & ARCHITECTURAL ROLE:", "[M.8] INTENT"),
            row(": For Everyday Builders: Clear 143-col Vault.", "[M.8] HUMAN"),
            row(": For Systems Architects: Verified Z-relief.", "[M.8] ENGINE"),
            top,
            "# BLOCK 2: OPENING".to_string(),
            "# BLOCK 3: BODY".to_string(),
            "# BLOCK 4: AUDIT".to_string(),
            "# BLOCK 5: CLOSING".to_string(),
            format!(
                "# @scripture_third_key {} (open:WEB) [{}]",
                third.reference, third.coord.label
            ),
            format!("#   \"{third_text}\""),
        ]
        .join("\n");
        let src = if crate::scripture::is_local_cipher_available() {
            let shape = compute_file_shape_digest("toml", Some(&draft));
            let tok = seal_metadata_payload_v2(
                &kjv,
                &web,
                &third,
                &third_text,
                "omnicode.test.legacy",
                "test.group",
                principle,
                &shape,
            )
            .unwrap();
            draft.replacen(placeholder, &tok.token, 1)
        } else {
            draft
        };

        let mut r = CheckReport::default();
        let a = audit_metadata_with_rules(
            Path::new("legacy_143.toml"),
            &src,
            MetadataFileKind::Toml,
            &rules,
            &mut r,
        );
        assert_eq!(
            a.tier,
            MetadataTier::AlignedOutdated,
            "issues: {:?} gaps: {:?}",
            r.issues,
            a.gaps
        );
        assert_eq!(r.error_count(), 0);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert!(a.gaps.iter().any(|g| g == "legacy:m0-index"));
        assert!(a.gaps.iter().any(|g| g == "legacy:flow-arrow"));
        assert!(a.gaps.iter().any(|g| g == "legacy:m9-contract"));
    }

    #[test]
    fn test_metadata_sec3_upgraded_toml_cmake_c_templates_and_legacy_c_vault() {
        let rules = RuleSet::builtin_rev5();
        let templates = [
            (
                include_str!("../../../../../templates/toml/metadata_block.toml"),
                MetadataFileKind::Toml,
                "toml/metadata_block.toml",
            ),
            (
                include_str!("../../../../../templates/tablet/metadata_block.tablet"),
                MetadataFileKind::Tablet,
                "tablet/metadata_block.tablet",
            ),
            (
                include_str!("../../../../../templates/cmake/metadata_block.cmake"),
                MetadataFileKind::Cmake,
                "cmake/metadata_block.cmake",
            ),
            (
                include_str!("../../../../../templates/c/metadata_block.h"),
                MetadataFileKind::C,
                "c/metadata_block.h",
            ),
            (
                include_str!("../../../../../templates/c/metadata_block.c"),
                MetadataFileKind::C,
                "c/metadata_block.c",
            ),
            (
                include_str!("../../../../../templates/c/metadata_block.hpp"),
                MetadataFileKind::C,
                "c/metadata_block.hpp",
            ),
            (
                include_str!("../../../../../templates/c/metadata_block.cpp"),
                MetadataFileKind::C,
                "c/metadata_block.cpp",
            ),
        ];
        for (txt, kind, label) in templates {
            let meta = extract_metadata_with_rules(txt, kind, &rules);
            assert!(
                meta.vault_geometry_errors.is_empty(),
                "{label} geometry errors: {:?}",
                meta.vault_geometry_errors
            );
            assert!(meta.has_m0_index, "{label} missing M.0");
            assert!(meta.has_flow_arrow, "{label} missing METADATA --> OPENING");
            assert!(meta.has_m9_contract, "{label} missing M.9");
            assert!(meta.has_metadata_contract_no_leak, "{label} missing no_leak=true");
            let raw_c = meta
                .metadata_contract_line
                .as_deref()
                .expect("metadata_contract line");
            assert!(
                parse_contract_kv_tokens(raw_c).is_some(),
                "{label} malformed @metadata_contract: {raw_c}"
            );
            for tag in rules.all_standard_metadata_tags() {
                assert!(meta.tags.contains_key(tag), "{label} missing @{tag}");
            }
            for m in &rules.meta_standard_modules {
                assert!(meta.modules_found.contains(m), "{label} missing {m}");
            }
        }

        let (kjv, web) = sample_witnesses();
        let principle = "Truthful geometry holds";
        let (third, third_text) =
            sample_third_for(&kjv, &web, "omnicode.test.legacy_c", "test.group", principle);
        let placeholder = "OMNI-SEAL-V2:O:000000000000000000000000:\
                           000000000000000000000000000000000000000000000000";
        let top = format!("// +{}+{}+", "=".repeat(118), "=".repeat(19));
        let row = |left: &str, right: &str| format!("// || {left:<116}|| {right:<16}||");
        let m1_hdr = "+---[ M.1: HEADER & LINEAGE | M.2: IDENTITY | M.3: LIFECYCLE ]---+";
        let m4_hdr = "+---[ M.4: ARCHITECTURAL ROLE | M.5: CHASSIS | M.6: SEAMS ]---+";
        let draft = [
            top.clone(),
            row("BLOCK 1: METADATA VAULT | Z=+1 HULL | M.1..M.8", "[Z:+1] HULL"),
            row(m1_hdr, "[M.1..M.3] Z=0"),
            row("| @project       OmniCode", "[Z:0] SURFACE"),
            row("| @file          legacy_143.h", "[M.1] ID"),
            row("| @id            omnicode.test.legacy_c", "[M.2] GROUP"),
            row("| @group         test.group", "[M.2] CLUSTER"),
            row("| @layer         Track 0 Test", "[M.2] LAYER"),
            row("| @archetype     bedrock_header", "[M.2] KIND"),
            row("| @version       0.1.3-dev", "[M.3] VER"),
            row("| @coordinate    13%", "[M.3] COORD"),
            row("| @interface_rev Rev 5", "[M.3] REV5"),
            row("| @created       2026-11-26", "[M.3] BIRTH"),
            row("| @updated       2026-11-26", "[M.3] EDIT"),
            row("| @author        CreativeWorkzStudio LLC", "[M.3] OWNER"),
            row("| @repository    https://example.invalid/repo", "[M.3] REPO"),
            row(m4_hdr, "[M.4..M.6] Z=0"),
            row("| @system        Bedrock", "[M.4] SYS"),
            row("| @role          Legacy 143 C Header", "[M.4] ROLE"),
            row("| @maturity      Rev 5", "[M.4] STAGE"),
            row("| @chassis       freestanding", "[M.5] FLOOR"),
            row("| @scale         O(1)", "[M.5] BIG-O"),
            row("| @seams         in: prelude.h | out: cli", "[M.6] SEAMS"),
            row("| @invariants    1. Pure ASCII 143 cols.", "[M.6] RULES"),
            row("+ - [ M.7: DUAL-WITNESS SEAL (Z=-1 RECESS) ] - +", "[M.7] Z=-1"),
            row(": @scripture_kjv Proverbs 22:28", "[Z:-1] ANCHOR"),
            row(": @scripture_web Proverbs 24:3", "[Z:-1] LIGHT"),
            row(": @principle     Truthful geometry holds", "[M.7] BRIDGE"),
            row(&format!(": @scripture_seal {placeholder}"), "[M.7] CIPHER"),
            row("+ - [ M.8: PURPOSE & ARCHITECTURAL ROLE (Z=-1) ] - +", "[M.8] Z=-1"),
            row(": PURPOSE & ARCHITECTURAL ROLE:", "[M.8] INTENT"),
            row(": For Everyday Builders: Clear 143-col C Vault.", "[M.8] HUMAN"),
            row(": For Systems Architects: Verified Z-relief.", "[M.8] ENGINE"),
            top,
            "// BLOCK 2: OPENING".to_string(),
            "// BLOCK 3: BODY".to_string(),
            "// BLOCK 4: AUDIT".to_string(),
            "// BLOCK 5: CLOSING".to_string(),
            format!(
                "// @scripture_third_key {} (open:WEB) [{}]",
                third.reference, third.coord.label
            ),
            format!("//   \"{third_text}\""),
        ]
        .join("\n");
        let src = if crate::scripture::is_local_cipher_available() {
            let shape = compute_file_shape_digest("c", Some(&draft));
            let tok = seal_metadata_payload_v2(
                &kjv,
                &web,
                &third,
                &third_text,
                "omnicode.test.legacy_c",
                "test.group",
                principle,
                &shape,
            )
            .unwrap();
            draft.replacen(placeholder, &tok.token, 1)
        } else {
            draft
        };

        let mut r = CheckReport::default();
        let a = audit_metadata_with_rules(
            Path::new("legacy_143.h"),
            &src,
            MetadataFileKind::C,
            &rules,
            &mut r,
        );
        assert_eq!(a.tier, MetadataTier::AlignedOutdated, "issues: {:?}", r.issues);
        assert_eq!(r.error_count(), 0);
        assert_eq!(r.verdict(), T4Verdict::Proceed);
        assert!(a.gaps.iter().any(|g| g == "legacy:m0-index"));
        assert!(a.gaps.iter().any(|g| g == "legacy:flow-arrow"));
        assert!(a.gaps.iter().any(|g| g == "legacy:m9-contract"));
    }

    #[test]
    fn test_metadata_sec2_cmake_module_requires_guard_and_forbids_project() {
        let rules = RuleSet::builtin_rev5();
        let bad_mod = concat!(
            "# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
            "project(ForbiddenModule)\n",
        );
        let mut r_bad = CheckReport::default();
        audit_cmake_content_with_rules(
            Path::new("cmake/probe_factory.cmake"),
            bad_mod.as_bytes(),
            &rules,
            &mut r_bad,
        );
        assert!(
            r_bad.issues.iter().any(|i| i.message.contains("include_guard(GLOBAL)")),
            "{:?}",
            r_bad.issues
        );
        assert!(
            r_bad.issues.iter().any(|i| i.message.contains("must not declare `project(...)`")),
            "{:?}",
            r_bad.issues
        );

        let ok_mod = concat!(
            "# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL)\n",
            "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
        );
        let mut r_ok = CheckReport::default();
        audit_cmake_content_with_rules(
            Path::new("cmake/probe_factory.cmake"),
            ok_mod.as_bytes(),
            &rules,
            &mut r_ok,
        );
        assert_eq!(r_ok.error_count(), 0, "{:?}", r_ok.issues);

        let mut r_root = CheckReport::default();
        audit_cmake_content_with_rules(
            Path::new("CMakeLists.txt"),
            b"# BLOCK 1:\n# BLOCK 2:\n# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
            &rules,
            &mut r_root,
        );
        assert!(
            r_root.issues.iter().any(|i| i.message.contains("cmake_minimum_required")),
            "{:?}",
            r_root.issues
        );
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
