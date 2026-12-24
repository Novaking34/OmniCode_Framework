// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Data-Driven Validator Rules Loader, TOML/Tablet Parity & TrackPolicy )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/rules.rs
// @id            omnicode.track7.validator.omnicheck.rules
// @layer         Track 7: Automated Toolchain - Rule Contracts & TrackPolicy
// @archetype     operational | data_driven_rule_engine
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-21
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Data-Driven Structural Validator (`omnicheck`)
// @role          Load Paired .toml/.tablet RuleSets & Per-Track track.toml Policies
// @maturity      Rev 5 5-Block Hardened | 1:1 Data Parity + Zero-Dep Parsers
// @chassis       zero-deps | Rust 2024 std-only (compiled builtin fallback)
// @scale         O(N) bytes across 4 rule files + 1 track.toml per sweep
// @seams         in: validator/rules/*/*.{toml,tablet}, <TRACK N>/track.toml |
//                out: core + all 7 auditors + lib + cli rules/track commands
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Zero external TOML crates; quote-aware line scanners only.
//                3. Verifies 1:1 equivalence between .toml and .tablet rules
//                   and preserves compiled builtin_rev5() offline fallback.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Turns `omnicheck` from a fixed-constant linter into a data-driven
//   validator. Reads global Rev 5 structural rulers and language policies from
//   `validator/rules/*/*.{toml,tablet}`, proves 1:1 parity across both formats,
//   and parses per-Track `track.toml` contracts (`[[layers]]`, `[toolchains]`,
//   `[filesystem]`, `[audit.invariants]`) so `omnicheck track` adapts across
//   Tracks 0..7 without Track-specific paths compiled into Rust.
//
//   ### For Everyday Builders & Non-Programmers:
//   Instead of trapping rules solely inside compiled code, `omnicheck` reads
//   its measuring tape from plain human-readable `.toml` and `.tablet` sheets
//   and adapts to whichever Track folder it inspects.
//
//   ### For Systems Programmers & Toolchain Architects:
//   Breaks bootstrap recursion cleanly by auditing the rule files themselves
//   against `RuleSet::builtin_rev5()` before parsing both representations into
//   independent `RuleSet` structs and asserting exact equality.
// =============================================================================

//! Data-driven rule contracts (`RuleSet`), `1:1` `.toml`/`.tablet` parity
//! loader, and per-Track `track.toml` (`TrackPolicy`) parser for `omnicheck`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports, Provenance Source Enum, RuleSet & TrackPolicy Structs )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Sibling Module Imports
// -----------------------------------------------------------------------------

use std::fs;
use std::path::{Path, PathBuf};

use crate::auditors::tablet::audit_tablet_with_pair_with_rules;
use crate::auditors::toml::audit_toml_content_with_rules;
use crate::core::CheckReport;

// -----------------------------------------------------------------------------
// Sub-Assembly 2.2: Rule Provenance Source & Global Validation RuleSet
// -----------------------------------------------------------------------------

/// Describes where the active [`RuleSet`] originated for provenance tracing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuleSource {
    /// Compiled offline Rev 5 defaults (`RuleSet::builtin_rev5()`).
    BuiltinRev5,
    /// Loaded from paired `.toml` and `.tablet` files with verified parity.
    DiskParity(PathBuf),
}

impl RuleSource {
    /// Returns a compact ASCII descriptor for `[TRACE]` and telemetry banners.
    pub fn describe(&self) -> String {
        match self {
            RuleSource::BuiltinRev5 => "builtin-rev5".to_string(),
            RuleSource::DiskParity(dir) => {
                format!("disk-parity({})", dir.display())
            }
        }
    }
}

/// Complete set of Rev 5 structural rulers and language policies consumed by
/// every `omnicheck` auditor.
///
/// ### For Everyday Builders & Non-Programmers
/// Holds the inspector's ruler widths (`80` / `100` cols), vault pillar columns,
/// verdict words, and language-specific guardrails in one inspectable record.
///
/// ### For Systems Programmers & Future API Consumers
/// Populated identically from `RuleSet::builtin_rev5()`, `validator/rules/*.toml`,
/// and `validator/rules/*.tablet`, enabling exact `from_toml == from_tablet`
/// parity checks plus per-Track `[audit.invariants]` overrides via [`TrackPolicy`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleSet {
    /// Maximum columns permitted on structural `====` comment banners (`80`).
    pub banner_cols: usize,
    /// Maximum line columns permitted for source code and TOML/comment prose (`100`).
    pub max_line_cols: usize,
    /// Exact column width enforced on every line of a `.tablet` vault (`100`).
    pub tablet_vault_cols: usize,
    /// One-based column index of the solid central `.tablet` pillar (`77`).
    pub tablet_pillar_col: usize,
    /// One-based left inner room wall column in a `.tablet` vault (`3`).
    pub tablet_room_left_col: usize,
    /// One-based right inner room wall column in a `.tablet` vault (`75`).
    pub tablet_room_right_col: usize,
    /// Total columns on a full Sovereign Vellum Metadata Vault (`140`).
    pub vault_cols: usize,
    /// Inner Court (`Logos`) column budget on a `140`-col Sovereign Vellum Vault (`120`).
    pub vault_inner_cols: usize,
    /// Outer Court Gutter (`Rhema`) column budget on a `140`-col Sovereign Vellum Vault (`20`).
    pub vault_gutter_cols: usize,
    /// Exact horizontal symmetry axis `X` on a `140`-col Sovereign Vellum Vault (`70`).
    pub vault_center_col: usize,
    /// Lucas `L(10) = 121` canonical `11^2` inner-court width tier (`121`).
    pub lucas_inner_cols: usize,
    /// When `true`, all audited artifacts must carry monotonic `BLOCK 1..5`.
    pub require_5block: bool,
    /// When `true`, all bytes must fall within 7-bit printable ASCII (`0..=127`).
    pub ascii_only: bool,
    /// Sequential 5-Block markers required in monotonic order.
    pub required_blocks: Vec<String>,
    /// Allowed W^X passivity markers inside `.tablet` Block 1 metadata.
    pub wx_markers: Vec<String>,
    /// Leaked top-level AsciiDoc scaffold words rejected outside fences.
    pub scaffold_heads: Vec<String>,
    /// Canonical `+1` proceed token string.
    pub verdict_proceed: String,
    /// Canonical `0` await token string.
    pub verdict_await: String,
    /// Canonical `-1` rollback token string.
    pub verdict_rollback: String,
    /// Canonical `NULL` halt token string.
    pub verdict_halt: String,
    /// Default ISO C language standards swept for `.h` polyglot headers.
    pub c_standards: Vec<String>,
    /// Default ISO C++ language standards swept for `.h` polyglot headers.
    pub cpp_standards: Vec<String>,
    /// Full polyglot ISO C++ dialect range declared by freestanding C `.h` headers.
    pub polyglot_cpp_standards: Vec<String>,
    /// Directory components enforcing strict freestanding zero-heap C rules.
    pub zero_heap_layers: Vec<String>,
    /// Directory components exempt from hosted libc header bans in tests.
    pub test_exempt_dirs: Vec<String>,
    /// Hosted C headers disallowed inside freestanding zero-heap layers.
    pub forbidden_includes: Vec<String>,
    /// Dynamic heap allocation symbols disallowed inside zero-heap layers.
    pub forbidden_allocs: Vec<String>,
    /// Documentation tokens satisfying C/C++ header brief requirements.
    pub c_doc_markers: Vec<String>,
    /// Real compiler/AST hover docstring tokens required on Option A C/C++ files.
    pub c_ast_doc_markers: Vec<String>,
    /// When `true`, forbids `///`/`//!` doc comments on Option A `// | ||` framed lines.
    pub c_forbid_framed_line_doc: bool,
    /// Ordered 5-Block envelope keywords required on active `.tape` lines.
    pub tape_spine: Vec<String>,
    /// Directional flow operators expected in documented `.omni`/`.tape` code.
    pub flow_operators: Vec<String>,
    /// When `true`, leading `#!` executable shebangs fail `.omni`/`.tape` audits.
    pub forbid_shebang: bool,
    /// Comment prefixes satisfying Rust module/item docstring checks.
    pub rust_doc_prefixes: Vec<String>,
    /// Maximum external Cargo dependencies allowed (`0` keeps crates zero-dep).
    pub max_external_deps: usize,
    /// Minimum Go toolchain version required across Track modules (`"1.26"`).
    pub go_min_version: String,
    /// Comment prefixes satisfying Go package/symbol GoDoc checks.
    pub go_doc_prefixes: Vec<String>,
    /// Maximum external Go module dependencies allowed (`0` keeps Go stdlib-only).
    pub go_max_external_deps: usize,
    /// When `true`, `import "C"` (CGO) is forbidden in zero-dep Go tools.
    pub go_forbid_cgo: bool,
    /// Canonical beam column width expected on `.frame` horizontal dividers.
    pub frame_beam_cols: usize,
    /// Canonical `# ====` trim column ceiling expected inside `.slate` rosters.
    pub slate_trim_cols: usize,
    /// Binding operators permitted inside `.frame` and `.slate` manifests.
    pub config_binding_ops: Vec<String>,
    /// Mandatory `[schema]` identity keys required on passive data `.toml` contracts.
    pub data_schema_keys: Vec<String>,
    /// Whether `[schema]` data contracts require both `[audit.*]` and `[closing.*]`.
    pub require_data_audit_closing: bool,
    /// Whether `.tablet` `ROOM B.N:` headers must match active `BLOCK B` monotonically.
    pub enforce_room_block_alignment: bool,
    /// Whether `omnicheck track` enforces `.toml` <-> `.tablet` schema identity parity.
    pub enforce_pair_identity_parity: bool,
    /// Whether TOML files keep Block 1 strictly in `#` comments (`true` under Option 1).
    pub toml_block1_comment_only: bool,
    /// Whether `omnicheck toml` enforces Block 1 <-> Block 2 `X`-Hemisphere parity.
    pub toml_enforce_x_hemisphere_parity: bool,
    /// `[schema]` keys matched 1:1 against Block 1 `@tags` on data `.toml` contracts.
    pub toml_schema_parity_keys: Vec<String>,
    /// `[track]` keys matched 1:1 against Block 1 `@tags` on `track.toml`.
    pub toml_track_parity_keys: Vec<String>,
    /// Whether `Cargo.toml` verifies `[package].version` prefix parity against Block 1 `@version`.
    pub toml_cargo_version_prefix_match: bool,
    /// When `true`, GNU Makefiles forbid literal TAB (`0x09`) bytes (Option A uses spaces).
    pub makefile_forbid_tabs: bool,
    /// When `true`, GNU Makefiles forbid active `\` line continuations inside Option A frames.
    pub makefile_forbid_backslashes: bool,
    /// When `true`, GNU Makefiles forbid active Python invocations (`python3`/`python `).
    pub makefile_forbid_python: bool,
    /// When `true`, GNU Makefiles must set `.RECIPEPREFIX := >` in Block 2.
    pub makefile_require_recipeprefix: bool,
    /// When `true`, GNU Makefiles must declare `.ONESHELL:` in Block 2.
    pub makefile_require_oneshell: bool,
    /// Canonical Makefile Opening Block host classes (`makefile_opening` + legacy aliases).
    pub open_makefile_classes: Vec<String>,
    /// Canonical Makefile Body Block host classes (`makefile_body` + legacy aliases).
    pub body_makefile_classes: Vec<String>,
    /// Canonical Makefile Audit Block host classes (`makefile_audit` + legacy aliases).
    pub audit_makefile_classes: Vec<String>,
    /// Canonical Makefile Closing Block host classes (`makefile_closing` + legacy aliases).
    pub closing_makefile_classes: Vec<String>,
    /// Canonical Makefile dotted subclasses (`hub`, `forwarder`).
    pub makefile_subclasses: Vec<String>,
    /// Maximum line width permitted inside modern `.adoc` documents (`100`).
    pub adoc_max_line_cols: usize,
    /// Preferred border style for modern `.adoc` documentation frames (`"open"`).
    pub adoc_border_style: String,
    /// Canonical width of open-border `.adoc` ceiling and floor beams (`100`).
    pub adoc_ceiling_cols: usize,
    /// Permits existing closed-border legacy `.adoc` vaults alongside open-border docs.
    pub adoc_allow_closed_legacy: bool,
    /// Maximum line column width permitted inside modern `.md` documents (`100`).
    pub md_max_line_cols: usize,
    /// Preferred border style for modern `.md` documentation frames (`"html_comment_open"`).
    pub md_border_style: String,
    /// Canonical width of open-border `.md` HTML-comment ceiling and floor beams (`100`).
    pub md_ceiling_cols: usize,
    /// Permits legacy `<= 80`-col HTML-framed `.md` files (`.agents/` BIOS & `README.md`).
    pub md_allow_80_col_legacy: bool,
    /// Canonical metadata conformance token emitted for `FAILED` (`NULL:ERROR`) violations.
    pub meta_tier_failed: String,
    /// Canonical metadata conformance token emitted for `OUTDATED` (`-1:OUTDATED`) legacy files.
    pub meta_tier_outdated: String,
    /// Canonical metadata conformance token emitted for clean skeleton mode (`0:MINIMAL`).
    pub meta_tier_minimal: String,
    /// Canonical metadata conformance token emitted for full `STANDARD` (`+1:STANDARD`) vaults.
    pub meta_tier_standard: String,
    /// Required cipher prefix for Block 1 `@scripture_seal` (`OMNI-SEAL-V2`).
    pub meta_seal_prefix: String,
    /// Legacy cipher prefix recognized for clean `-1:OUTDATED` degradation (`OMNI-SEAL-V1`).
    pub meta_legacy_seal_prefix: String,
    /// Minimum baseline gate requiring `BLOCK 1:` and `BLOCK 5:` structure.
    pub meta_require_block1_5: bool,
    /// Minimum baseline gate rejecting corrupted identity fields.
    pub meta_pass_min_identity: bool,
    /// Enables `0:MINIMAL` classification for clean lean skeletons without legacy flags.
    pub meta_allow_minimal_skeleton: bool,
    /// Maximum `@tag` count before an unframed Block 1 classifies as legacy `-1:OUTDATED`.
    pub meta_minimal_max_tags: usize,
    /// Full standard gate requiring a `140`-col Sovereign Vellum Block 1 Vault.
    pub meta_require_vault_140: bool,
    /// Full standard gate requiring distinct/paired KJV + WEB + seal fields.
    pub meta_require_dual_witness: bool,
    /// Full standard gate requiring a Block 5 derived 3rd-key witness (`@scripture_third_key`).
    pub meta_require_block5_web_echo: bool,
    /// Full standard gate requiring a `M.0` Metadata Index inside Block 1.
    pub meta_require_index_m0: bool,
    /// Full standard gate requiring `METADATA --> OPENING` flow marker inside Block 1.
    pub meta_require_flow_arrow: bool,
    /// Full standard gate requiring `[M.9]` `@metadata_contract` handoff gate in Block 1.
    pub meta_require_metadata_contract: bool,
    /// Full standard gate rejecting legacy single `@date` in favor of `@created`/`@updated`.
    pub meta_reject_bare_date: bool,
    /// Mandatory Sovereign Vault module headers (`M.1`..`M.8`).
    pub meta_standard_modules: Vec<String>,
    /// Mandatory Z-axis elevation markers (`Z=+1`, `Z=0`, `Z=-1`).
    pub meta_z_markers: Vec<String>,
    /// Mandatory M.1 header & lineage metadata tags (`project`, `file`).
    pub meta_m1_id_tags: Vec<String>,
    /// Mandatory M.2 identity, cluster & layer metadata tags (`id`, `group`, `layer`, `archetype`).
    pub meta_m2_ver_tags: Vec<String>,
    /// Mandatory M.3 version & lifecycle tags (`version`..`repository`).
    pub meta_m3_time_tags: Vec<String>,
    /// Mandatory M.4 architectural role tags (`system`, `role`, `maturity`).
    pub meta_m4_sys_tags: Vec<String>,
    /// Mandatory M.5 chassis & scale tags (`chassis`, `scale`).
    pub meta_m5_seam_tags: Vec<String>,
    /// Mandatory M.6 seam & invariant tags (`seams`, `invariants`).
    pub meta_m6_kjv_tags: Vec<String>,
    /// Mandatory M.7 Scripture witness, principle & seal tags.
    pub meta_m7_seal_tags: Vec<String>,
    /// Canonical Block 1 C/C++ finite metadata & seat archetype tokens (`26`).
    pub meta_c_archetypes: Vec<String>,
    /// Canonical Block 1 C/C++ M.2 `@archetype` safety and tier qualifiers (`6`).
    pub meta_c_qualifiers: Vec<String>,
    /// Canonical opening conformance token emitted for `FAILED` (`NULL:ERROR`) violations.
    pub open_tier_failed: String,
    /// Canonical opening conformance token emitted for `OUTDATED` (`-1:OUTDATED`) legacy files.
    pub open_tier_outdated: String,
    /// Canonical opening conformance token emitted for clean skeleton mode (`0:MINIMAL`).
    pub open_tier_minimal: String,
    /// Canonical opening conformance token emitted for full `STANDARD` (`+1:STANDARD`) openings.
    pub open_tier_standard: String,
    /// Minimum baseline gate requiring monotonic `BLOCK 2:` presence.
    pub open_require_block2: bool,
    /// Full standard gate requiring a `140`-col Sovereign Opening Vestibule.
    pub open_require_vestibule_140: bool,
    /// Full standard gate forbidding orphan preamble declarations before `BLOCK 2:`.
    pub open_forbid_orphan_preamble: bool,
    /// Enables `0:MINIMAL` classification for clean lean Block 2 skeletons.
    pub open_allow_minimal_skeleton: bool,
    /// Full standard gate requiring a `O.0` Opening Index inside Block 2.
    pub open_require_index_o0: bool,
    /// Full standard gate requiring `[V-SPACE] 0 SHALEM` / `OPENING --> BODY` gate.
    pub open_require_flow_gate: bool,
    /// Full standard gate requiring dual-audience mental model in Block 2.
    pub open_require_dual_audience: bool,
    /// Full standard gate requiring declared `@intake_posture` handshake.
    pub open_require_intake_posture: bool,
    /// Security gate rejecting any contradiction between `@intake_posture` and wiring.
    pub open_require_posture_honesty: bool,
    /// Full standard gate requiring room-welded `DOC:` comments inside `Z=0` chambers.
    pub open_require_room_doc: bool,
    /// Permits `O.x.y` sub-room dividers inside `O.1..O.4` while pinning `O.0..O.6`.
    pub open_allow_subrooms: bool,
    /// Mandatory Block 2 fractal mini-machine chambers (`O.1`..`O.6`).
    pub open_standard_chambers: Vec<String>,
    /// Mandatory Vestibule flow markers (`V-SPACE`, `OPENING`, `BODY`).
    pub open_vestibule_markers: Vec<String>,
    /// Canonical `@intake_posture` key names verified against Block 2 wiring.
    pub open_posture_keys: Vec<String>,
    /// Canonical TOML Opening Block host classes (`toml_opening`, `cargo_opening`).
    pub open_toml_classes: Vec<String>,
    /// Canonical general-TOML Opening subclasses
    /// (`data`, `config`, `rule`, `track`, `registry`, `ledger`).
    pub open_toml_subclasses: Vec<String>,
    /// Canonical Cargo-strict Opening subclasses (`manifest`, `config`).
    pub open_cargo_subclasses: Vec<String>,
    /// Canonical Slate Opening Block host classes (`slate_opening`).
    pub open_slate_classes: Vec<String>,
    /// Canonical Slate Opening subclasses (`cargo_manifest`, `cargo_config`, `cmake`).
    pub open_slate_subclasses: Vec<String>,
    /// Canonical CMake Opening Block host classes (`cmake_orchestrator`, `cmake_module`).
    pub open_cmake_classes: Vec<String>,
    /// Canonical C/C++ Opening Block host classes (`c_opening`, `c_header`..`cpp_probe`).
    pub open_c_classes: Vec<String>,
    /// Canonical C/C++ dotted subclasses (`base`, `header`, `sub_orchestrator`,
    /// `orchestrator`, `reader`, `abi`, `unit`, `entry`, `probe`).
    pub c_subclasses: Vec<String>,
    /// Canonical body conformance token emitted for `FAILED` (`NULL:ERROR`) violations.
    pub body_tier_failed: String,
    /// Canonical body conformance token emitted for legacy/outdated (`-1:OUTDATED`) files.
    pub body_tier_outdated: String,
    /// Canonical body conformance token emitted for clean minimal skeleton (`0:MINIMAL`) files.
    pub body_tier_minimal: String,
    /// Canonical body conformance token emitted for full `+1:STANDARD` bodies.
    pub body_tier_standard: String,
    /// Minimum baseline gate requiring monotonic `BLOCK 3:` presence.
    pub body_require_block3: bool,
    /// Full standard gate requiring a `143`-col Sovereign Body Card
    /// (`140`-col hulls accepted cleanly as `-1:OUTDATED`).
    pub body_require_frame_140: bool,
    /// Full standard gate requiring `[B.0]` Internal Org Chart navigation map.
    pub body_require_org_chart: bool,
    /// Full standard gate requiring at least one `B.1..B.N` cog room.
    pub body_require_non_empty: bool,
    /// Permits clean minimal skeleton Block 3 buffers (`0:MINIMAL`) when zero errors exist.
    pub body_allow_minimal_skeleton: bool,
    /// Full standard gate requiring `[PROTO]` / `SYNTYNE` and `BODY --> AUDIT`.
    pub body_require_flow_gate: bool,
    /// Full standard gate requiring dual-audience `WHY` rationale in Block 3.
    pub body_require_dual_audience: bool,
    /// Full standard gate requiring co-located `DOC: WHAT / WHY / HOW` in TOML working sections.
    pub body_require_colocated_doc: bool,
    /// Full standard gate requiring internal `B.x.1..B.x.M` subsections in TOML working sections.
    pub body_require_subsections: bool,
    /// Full standard gate requiring declared `@body_contract` handshake.
    pub body_require_contract: bool,
    /// Honesty gate rejecting any contradiction between `@body_contract` and code.
    pub body_require_contract_honesty: bool,
    /// Firewall forbidding Block 2/4/5 sections from leaking inside Block 3.
    pub body_forbid_block_leakage: bool,
    /// Allowed `@body_contract archetype=...` taxonomy tokens.
    pub body_archetypes: Vec<String>,
    /// Mandatory Block 3 flow tokens (`PROTO`, `BODY`, `AUDIT`).
    pub body_flow_markers: Vec<String>,
    /// Canonical TOML Body Block host classes (`toml_body`, `cargo_body`).
    pub body_toml_classes: Vec<String>,
    /// Canonical general-TOML Body subclasses
    /// (`data`, `config`, `rule`, `track`, `registry`, `ledger`).
    pub body_toml_subclasses: Vec<String>,
    /// Canonical Cargo-strict Body subclasses (`manifest`, `config`).
    pub body_cargo_subclasses: Vec<String>,
    /// Canonical Slate Body Block host classes (`slate_body`).
    pub body_slate_classes: Vec<String>,
    /// Canonical Slate Body subclasses (`cargo_manifest`, `cargo_config`, `cmake`).
    pub body_slate_subclasses: Vec<String>,
    /// Canonical CMake Body Block host classes (`cmake_orchestrator`, `cmake_module`).
    pub body_cmake_classes: Vec<String>,
    /// Canonical C/C++ Body Block host classes (`c_header`..`cpp_probe`).
    pub body_c_classes: Vec<String>,
    /// Canonical Rust Body Block host classes (`rust_lib`, `rust_bin`, `rust_probe`).
    pub body_rust_classes: Vec<String>,
    /// Canonical Go Body Block host classes (`go_pkg`, `go_cmd`).
    pub body_go_classes: Vec<String>,
    /// Core `@body_contract` keys verified against active Block 3 cogs.
    pub body_contract_keys: Vec<String>,
    /// Failure status string reported for broken/dishonest Block 4 Audit QA (`NULL:ERROR`).
    pub audit_tier_failed: String,
    /// Advisory tier string reported for valid legacy Block 4 sections (`-1:OUTDATED`).
    pub audit_tier_outdated: String,
    /// Canonical audit conformance token emitted for clean skeleton mode (`0:MINIMAL`).
    pub audit_tier_minimal: String,
    /// Target tier string reported for full `143`-col Block 4 QA Bench (`+1:STANDARD`).
    pub audit_tier_standard: String,
    /// Minimum gate requiring a `BLOCK 4:` banner.
    pub audit_require_block4: bool,
    /// Minimum gate requiring a `143`-col Sovereign Audit Frame (`140`-col legacy `-1:OUTDATED`).
    pub audit_require_frame_140: bool,
    /// Minimum gate requiring `A.0:` QA Index inside Block 4.
    pub audit_require_qa_map: bool,
    /// Minimum gate requiring non-empty Block 4 QA rooms (`A.1..A.N`).
    pub audit_require_non_empty: bool,
    /// Permits clean minimal skeleton Block 4 buffers (`0:MINIMAL`) when zero errors exist.
    pub audit_allow_minimal_skeleton: bool,
    /// Full standard gate requiring explicit `AUDIT --> CLOSING` flow handoff.
    pub audit_require_flow_gate: bool,
    /// Full standard gate requiring dual-audience WHY prose inside Block 4.
    pub audit_require_dual_audience: bool,
    /// Full standard gate requiring declared `@audit_contract` handshake.
    pub audit_require_contract: bool,
    /// Honesty gate rejecting any contradiction between `@audit_contract` and Block 4.
    pub audit_require_contract_honesty: bool,
    /// Firewall gate rejecting Block 2/3/5 sections leaked inside Block 4.
    pub audit_forbid_block_leakage: bool,
    /// Non-destructive law rejecting `rm -rf` or `file(REMOVE` in Block 4.
    pub audit_require_non_destructive: bool,
    /// Canonical Block 4 QA room classification tags
    /// (`VERIFY`, `VALIDATE`, `ASSERT`, `TRIAD`, `EMERGE`, `PROOF`, `WHY`).
    pub audit_room_classes: Vec<String>,
    /// Required Block 4 flow-handoff tokens (`AUDIT`, `CLOSING`, `T4`).
    pub audit_flow_markers: Vec<String>,
    /// Canonical TOML Block 4 host classes (`toml_audit`, `cargo_audit`).
    pub audit_toml_classes: Vec<String>,
    /// Canonical general-TOML Audit subclasses
    /// (`data`, `config`, `rule`, `track`, `registry`, `ledger`).
    pub audit_toml_subclasses: Vec<String>,
    /// Canonical Cargo-strict Audit subclasses (`manifest`, `config`).
    pub audit_cargo_subclasses: Vec<String>,
    /// Canonical Slate Block 4 host classes (`slate_audit`).
    pub audit_slate_classes: Vec<String>,
    /// Canonical Slate Audit subclasses (`cargo_manifest`, `cargo_config`, `cmake`).
    pub audit_slate_subclasses: Vec<String>,
    /// Canonical CMake Block 4 host classes (`cmake_orchestrator`, `cmake_module`).
    pub audit_cmake_classes: Vec<String>,
    /// Canonical C/C++ Block 4 host classes (`c_*` and `cpp_*`).
    pub audit_c_classes: Vec<String>,
    /// Canonical Block 4 C/C++ finite `@audit_contract archetype=` categories (`15`).
    pub audit_c_archetypes: Vec<String>,
    /// Canonical Rust Block 4 host classes (`rust_lib`, `rust_mod`, `rust_bin`).
    pub audit_rust_classes: Vec<String>,
    /// Canonical Go Block 4 host classes (`go_pkg`, `go_main`).
    pub audit_go_classes: Vec<String>,
    /// Canonical main architectural domain tags verified when `@audit_contract` declares `domain=`.
    pub audit_domain_tags: Vec<String>,
    /// Canonical 4x4 epistemic proof sections
    /// (`always_pass`, `never_fail`, `assertions`, `emergence`).
    pub audit_proof_sections: Vec<String>,
    /// Canonical Block 4 4-Signal Quad states (`CLEAR:+1`, `CATCH:0`, `THROW:-1`, `TRIPWIRE:NULL`).
    pub audit_signal_states: Vec<String>,
    /// Core `@audit_contract` keys verified against active Block 4 QA checks.
    pub audit_contract_keys: Vec<String>,
    /// Failure status string reported for broken/dishonest Block 5 Closing (`NULL:ERROR`).
    pub closing_tier_failed: String,
    /// Advisory tier string reported for valid legacy Block 5 sections (`-1:OUTDATED`).
    pub closing_tier_outdated: String,
    /// Canonical closing conformance token emitted for clean skeleton mode (`0:MINIMAL`).
    pub closing_tier_minimal: String,
    /// Target tier string reported for full `143`-col Block 5 Closing Output (`+1:STANDARD`).
    pub closing_tier_standard: String,
    /// Minimum gate requiring a `BLOCK 5:` banner.
    pub closing_require_block5: bool,
    /// Minimum gate requiring a `143`-col Sovereign Closing Frame (`140`-col legacy `-1:OUTDATED`).
    pub closing_require_frame_140: bool,
    /// Minimum gate requiring `C.0:` Closing Index inside Block 5.
    pub closing_require_closing_map: bool,
    /// Minimum gate requiring non-empty Block 5 rooms (`C.1..C.N`).
    pub closing_require_non_empty: bool,
    /// Permits clean minimal skeleton Block 5 buffers (`0:MINIMAL`) when zero errors exist.
    pub closing_allow_minimal_skeleton: bool,
    /// Full standard gate requiring `AUDIT --> CLOSING` flow handoff.
    pub closing_require_flow_gate: bool,
    /// Full standard gate requiring dual-audience WHY prose inside Block 5.
    pub closing_require_dual_audience: bool,
    /// Full standard gate requiring declared `@closing_contract` handshake.
    pub closing_require_contract: bool,
    /// Honesty gate rejecting any contradiction between `@closing_contract` and Block 5.
    pub closing_require_contract_honesty: bool,
    /// Firewall gate rejecting Block 1..4 sections leaked inside Block 5.
    pub closing_forbid_block_leakage: bool,
    /// Full standard gate requiring all 4 explicit `T4` switch positions.
    pub closing_require_t4_positions: bool,
    /// Required Block 5 flow-handoff tokens (`AUDIT`, `CLOSING`, `T4`).
    pub closing_flow_markers: Vec<String>,
    /// Core `@closing_contract` keys verified against live Block 5 output ports.
    pub closing_contract_keys: Vec<String>,
    /// Canonical TOML Closing Block host classes (`toml_closing`, `cargo_closing`).
    pub closing_toml_classes: Vec<String>,
    /// Canonical general-TOML Closing subclasses
    /// (`data`, `config`, `rule`, `track`, `registry`, `ledger`).
    pub closing_toml_subclasses: Vec<String>,
    /// Canonical Cargo-strict Closing subclasses (`manifest`, `config`).
    pub closing_cargo_subclasses: Vec<String>,
    /// Canonical Slate Closing Block host classes (`slate_closing`).
    pub closing_slate_classes: Vec<String>,
    /// Canonical Slate Closing subclasses (`cargo_manifest`, `cargo_config`, `cmake`).
    pub closing_slate_subclasses: Vec<String>,
    /// Canonical CMake Closing Block host classes (`cmake_orchestrator`, `cmake_module`).
    pub closing_cmake_classes: Vec<String>,
    /// Canonical C/C++ Closing Block host classes (`c_header`..`cpp_probe`).
    pub closing_c_classes: Vec<String>,
    /// Canonical Block 5 C/C++ finite `@closing_contract archetype=` categories (`8`).
    pub closing_c_archetypes: Vec<String>,
    /// Canonical Block 5 C/C++ finite `@closing_contract role=` categories (`12`).
    pub closing_c_roles: Vec<String>,
    /// Canonical Block 5 C/C++ finite `@closing_contract lifecycle=` categories (`6`).
    pub closing_c_lifecycles: Vec<String>,
    /// Canonical Rust Closing Block host classes (`rust_lib`, `rust_mod`, `rust_bin`).
    pub closing_rust_classes: Vec<String>,
    /// Canonical Go Closing Block host classes (`go_pkg`, `go_cmd`).
    pub closing_go_classes: Vec<String>,
}

impl RuleSet {
    /// Returns the compiled offline Rev 5 reference ruleset matching all
    /// `validator/rules/*/*.{toml,tablet}` defaults.
    pub fn builtin_rev5() -> Self {
        Self {
            banner_cols: 80,
            max_line_cols: 100,
            tablet_vault_cols: 100,
            tablet_pillar_col: 77,
            tablet_room_left_col: 3,
            tablet_room_right_col: 75,
            vault_cols: 143,
            vault_inner_cols: 123,
            vault_gutter_cols: 20,
            vault_center_col: 72,
            lucas_inner_cols: 121,
            require_5block: true,
            ascii_only: true,
            required_blocks: svec(&["BLOCK 1:", "BLOCK 2:", "BLOCK 3:", "BLOCK 4:", "BLOCK 5:"]),
            wx_markers: svec(&["wx_safe", "pure_data"]),
            scaffold_heads: svec(&["PLAY", "PROJECT", "RECORD", "COMMIT"]),
            verdict_proceed: "+1:PROCEED".to_string(),
            verdict_await: "0:AWAIT".to_string(),
            verdict_rollback: "-1:ROLLBACK".to_string(),
            verdict_halt: "NULL:HALT".to_string(),
            c_standards: svec(&["c99", "c11", "c17", "c23"]),
            cpp_standards: svec(&["c++17", "c++20", "c++23"]),
            polyglot_cpp_standards: svec(&["c++11", "c++14", "c++17", "c++20", "c++23"]),
            zero_heap_layers: svec(&["bedrock"]),
            test_exempt_dirs: svec(&["tests"]),
            forbidden_includes: svec(&["<stdio.h>", "<stdlib.h>", "<string.h>"]),
            forbidden_allocs: svec(&["malloc", "calloc", "realloc", "free"]),
            c_doc_markers: svec(&[
                "/**",
                "/**<",
                "///",
                "@role",
                "PURPOSE & ARCHITECTURAL ROLE:",
            ]),
            c_ast_doc_markers: svec(&["/**", "/*!", "/**<"]),
            c_forbid_framed_line_doc: true,
            tape_spine: svec(&["METADATA", "HEAD", "BODY", "AUDIT", "REEL"]),
            flow_operators: svec(&["-->", "<--", ":=", "<=>", "v--"]),
            forbid_shebang: true,
            rust_doc_prefixes: svec(&["//!", "///", "/*!", "/**"]),
            max_external_deps: 0,
            go_min_version: "1.26".to_string(),
            go_doc_prefixes: svec(&["//"]),
            go_max_external_deps: 0,
            go_forbid_cgo: true,
            frame_beam_cols: 80,
            slate_trim_cols: 80,
            config_binding_ops: svec(&[":=", "=>"]),
            data_schema_keys: svec(&[
                "id",
                "name",
                "version",
                "interface_rev",
                "passivity",
                "tablet_pair",
            ]),
            require_data_audit_closing: true,
            enforce_room_block_alignment: true,
            enforce_pair_identity_parity: true,
            toml_block1_comment_only: true,
            toml_enforce_x_hemisphere_parity: true,
            toml_schema_parity_keys: svec(&["id", "version", "coordinate", "interface_rev"]),
            toml_track_parity_keys: svec(&["version", "coordinate", "interface_rev"]),
            toml_cargo_version_prefix_match: true,
            makefile_forbid_tabs: true,
            makefile_forbid_backslashes: true,
            makefile_forbid_python: true,
            makefile_require_recipeprefix: true,
            makefile_require_oneshell: true,
            open_makefile_classes: svec(&[
                "makefile_opening",
                "gnu_makefile",
                "gnu_makefile_forwarder",
            ]),
            body_makefile_classes: svec(&[
                "makefile_body",
                "gnu_makefile",
                "gnu_makefile_forwarder",
            ]),
            audit_makefile_classes: svec(&[
                "makefile_audit",
                "gnu_makefile",
                "gnu_makefile_forwarder",
            ]),
            closing_makefile_classes: svec(&[
                "makefile_closing",
                "gnu_makefile",
                "gnu_makefile_forwarder",
            ]),
            makefile_subclasses: svec(&["hub", "forwarder"]),
            adoc_max_line_cols: 100,
            adoc_border_style: "open".to_string(),
            adoc_ceiling_cols: 100,
            adoc_allow_closed_legacy: true,
            md_max_line_cols: 100,
            md_border_style: "html_comment_open".to_string(),
            md_ceiling_cols: 100,
            md_allow_80_col_legacy: true,
            meta_tier_failed: "NULL:ERROR".to_string(),
            meta_tier_outdated: "-1:OUTDATED".to_string(),
            meta_tier_minimal: "0:MINIMAL".to_string(),
            meta_tier_standard: "+1:STANDARD".to_string(),
            meta_seal_prefix: "OMNI-SEAL-V2".to_string(),
            meta_legacy_seal_prefix: "OMNI-SEAL-V1".to_string(),
            meta_require_block1_5: true,
            meta_pass_min_identity: true,
            meta_allow_minimal_skeleton: true,
            meta_minimal_max_tags: 6,
            meta_require_vault_140: true,
            meta_require_dual_witness: true,
            meta_require_block5_web_echo: true,
            meta_require_index_m0: true,
            meta_require_flow_arrow: true,
            meta_require_metadata_contract: true,
            meta_reject_bare_date: true,
            meta_standard_modules: svec(&[
                "M.1", "M.2", "M.3", "M.4", "M.5", "M.6", "M.7", "M.8",
            ]),
            meta_z_markers: svec(&["Z=+1", "Z=0", "Z=-1"]),
            meta_m1_id_tags: svec(&["project", "file"]),
            meta_m2_ver_tags: svec(&["id", "group", "layer", "archetype"]),
            meta_m3_time_tags: svec(&[
                "version",
                "coordinate",
                "interface_rev",
                "created",
                "updated",
                "author",
                "repository",
            ]),
            meta_m4_sys_tags: svec(&["system", "role", "maturity"]),
            meta_m5_seam_tags: svec(&["chassis", "scale"]),
            meta_m6_kjv_tags: svec(&["seams", "invariants"]),
            meta_m7_seal_tags: svec(&[
                "scripture_kjv",
                "scripture_web",
                "principle",
                "scripture_seal",
            ]),
            meta_c_archetypes: svec(&[
                "c_metadata",
                "cpp_metadata",
                "bedrock_base",
                "bedrock_header",
                "bedrock_sub_orchestrator",
                "bedrock_orchestrator",
                "bedrock_reader",
                "bedrock_abi",
                "c_base",
                "c_header",
                "c_sub_orchestrator",
                "c_orchestrator",
                "c_reader",
                "c_abi",
                "c_unit",
                "c_entry",
                "c_probe",
                "cpp_base",
                "cpp_header",
                "cpp_sub_orchestrator",
                "cpp_orchestrator",
                "cpp_reader",
                "cpp_abi",
                "cpp_unit",
                "cpp_entry",
                "cpp_probe",
            ]),
            meta_c_qualifiers: svec(&[
                "wx_safe",
                "freestanding",
                "hosted_probe",
                "tier_0_bedrock",
                "tier_1_working",
                "tier_2_quarantine",
            ]),
            open_tier_failed: "NULL:ERROR".to_string(),
            open_tier_outdated: "-1:OUTDATED".to_string(),
            open_tier_minimal: "0:MINIMAL".to_string(),
            open_tier_standard: "+1:STANDARD".to_string(),
            open_require_block2: true,
            open_require_vestibule_140: true,
            open_forbid_orphan_preamble: true,
            open_allow_minimal_skeleton: true,
            open_require_index_o0: true,
            open_require_flow_gate: true,
            open_require_dual_audience: true,
            open_require_intake_posture: true,
            open_require_posture_honesty: true,
            open_require_room_doc: true,
            open_allow_subrooms: true,
            open_standard_chambers: svec(&["O.1", "O.2", "O.3", "O.4", "O.5", "O.6"]),
            open_vestibule_markers: svec(&["V-SPACE", "OPENING", "BODY"]),
            open_posture_keys: svec(&[
                "wx_safe",
                "zero_deps",
                "zero_heap",
                "read_only",
                "egress",
                "python",
                "strict_warnings",
                "freestanding",
                "extern_c",
                "asm_safe",
                "no_std",
                "no_std_crate",
                "repr_c",
                "zero_unsafe",
                "cgo",
                "no_leak",
                "audience",
                "schema_tier",
                "subsections",
                "groups",
                "zero_tab",
                "zero_backslash",
                "recipeprefix",
                "oneshell",
            ]),
            open_toml_classes: svec(&["toml_opening", "cargo_opening"]),
            open_toml_subclasses: svec(&["data", "config", "rule", "track", "registry", "ledger"]),
            open_cargo_subclasses: svec(&["manifest", "config"]),
            open_slate_classes: svec(&["slate_opening"]),
            open_slate_subclasses: svec(&["cargo_manifest", "cargo_config", "cmake"]),
            open_cmake_classes: svec(&["cmake_opening", "cmake_orchestrator", "cmake_module"]),
            open_c_classes: svec(&[
                "c_opening",
                "c_header",
                "c_sub_orchestrator",
                "c_unit",
                "c_probe",
                "cpp_opening",
                "cpp_header",
                "cpp_sub_orchestrator",
                "cpp_unit",
                "cpp_probe",
            ]),
            c_subclasses: svec(&[
                "base",
                "header",
                "sub_orchestrator",
                "orchestrator",
                "reader",
                "abi",
                "unit",
                "entry",
                "probe",
            ]),
            body_tier_failed: "NULL:ERROR".to_string(),
            body_tier_outdated: "-1:OUTDATED".to_string(),
            body_tier_minimal: "0:MINIMAL".to_string(),
            body_tier_standard: "+1:STANDARD".to_string(),
            body_require_block3: true,
            body_require_frame_140: true,
            body_require_org_chart: true,
            body_require_non_empty: true,
            body_allow_minimal_skeleton: true,
            body_require_flow_gate: true,
            body_require_dual_audience: true,
            body_require_colocated_doc: true,
            body_require_subsections: true,
            body_require_contract: true,
            body_require_contract_honesty: true,
            body_forbid_block_leakage: true,
            body_archetypes: svec(&[
                "operational",
                "pure_types",
                "protocol_prelude",
                "common_foundation",
                "facade_umbrella",
                "split_orchestrator",
                "capstone_orchestrator",
                "schema_reader",
                "abi_contract",
                "verification_probe",
                "quarantined_fallback",
                "documentation",
                "data_contract",
            ]),
            body_flow_markers: svec(&["PROTO", "BODY", "AUDIT"]),
            body_toml_classes: svec(&["toml_body", "cargo_body"]),
            body_toml_subclasses: svec(&["data", "config", "rule", "track", "registry", "ledger"]),
            body_cargo_subclasses: svec(&["manifest", "config"]),
            body_slate_classes: svec(&["slate_body"]),
            body_slate_subclasses: svec(&["cargo_manifest", "cargo_config", "cmake"]),
            body_cmake_classes: svec(&["cmake_body", "cmake_orchestrator", "cmake_module"]),
            body_c_classes: svec(&[
                "c_body",
                "c_header",
                "c_sub_orchestrator",
                "c_unit",
                "c_probe",
                "cpp_body",
                "cpp_header",
                "cpp_sub_orchestrator",
                "cpp_unit",
                "cpp_probe",
            ]),
            body_rust_classes: svec(&["rust_lib", "rust_bin", "rust_probe"]),
            body_go_classes: svec(&["go_pkg", "go_cmd"]),
            body_contract_keys: svec(&[
                "class",
                "archetype",
                "acyclic_dag",
                "no_leak",
                "strict_lints",
                "strict_link",
                "layers",
                "surfaces",
                "lib",
                "tests",
                "bins",
                "records",
                "tiers",
                "subsystems",
                "factory",
                "zero_heap",
                "no_inline",
                "omni_null",
                "no_std",
                "zero_unsafe",
                "cgo",
                "zero_deps",
                "portable_aliases",
                "audience",
                "schema_tier",
                "subsections",
                "groups",
                "zero_tab",
                "zero_backslash",
                "phony_parity",
            ]),
            audit_tier_failed: "NULL:ERROR".to_string(),
            audit_tier_outdated: "-1:OUTDATED".to_string(),
            audit_tier_minimal: "0:MINIMAL".to_string(),
            audit_tier_standard: "+1:STANDARD".to_string(),
            audit_require_block4: true,
            audit_require_frame_140: true,
            audit_require_qa_map: true,
            audit_require_non_empty: true,
            audit_allow_minimal_skeleton: true,
            audit_require_flow_gate: true,
            audit_require_dual_audience: true,
            audit_require_contract: true,
            audit_require_contract_honesty: true,
            audit_forbid_block_leakage: true,
            audit_require_non_destructive: true,
            audit_room_classes: svec(&[
                "VERIFY",
                "VALIDATE",
                "ASSERT",
                "TRIAD",
                "EMERGE",
                "PROOF",
                "WHY",
            ]),
            audit_flow_markers: svec(&["AUDIT", "CLOSING", "T4"]),
            audit_toml_classes: svec(&["toml_audit", "cargo_audit"]),
            audit_toml_subclasses: svec(&["data", "config", "rule", "track", "registry", "ledger"]),
            audit_cargo_subclasses: svec(&["manifest", "config"]),
            audit_slate_classes: svec(&["slate_audit"]),
            audit_slate_subclasses: svec(&["cargo_manifest", "cargo_config", "cmake"]),
            audit_cmake_classes: svec(&["cmake_audit", "cmake_orchestrator", "cmake_module"]),
            audit_c_classes: svec(&[
                "c_audit",
                "c_header",
                "c_sub_orchestrator",
                "c_unit",
                "c_probe",
                "cpp_audit",
                "cpp_header",
                "cpp_sub_orchestrator",
                "cpp_unit",
                "cpp_probe",
            ]),
            audit_c_archetypes: svec(&[
                "c_base_abi",
                "c_header_abi",
                "c_sub_orchestrator_qa",
                "c_orchestrator_qa",
                "c_reader_qa",
                "c_unit_qa",
                "c_test_driver",
                "cpp_base_abi",
                "cpp_header_abi",
                "cpp_sub_orchestrator_qa",
                "cpp_orchestrator_qa",
                "cpp_reader_qa",
                "cpp_unit_qa",
                "cpp_test_driver",
                "facade_umbrella",
            ]),
            audit_rust_classes: svec(&["rust_lib", "rust_mod", "rust_bin"]),
            audit_go_classes: svec(&["go_pkg", "go_main"]),
            audit_domain_tags: svec(&[
                "prelude",
                "chassis",
                "sentinels",
                "scan",
                "trit",
                "integrity",
                "time",
                "std",
                "registers",
                "vault",
                "isa",
                "fs",
                "capabilities",
                "landmarks",
                "embodiment",
                "sabbath",
                "quarantine",
                "readers",
                "bedrock",
                "config",
                "data",
                "hal",
                "boot",
                "verify",
                "tests",
                "cartridge",
                "rules",
                "toolchain",
                "ledger",
                "docs",
                "build",
                "workspace",
            ]),
            audit_proof_sections: svec(&[
                "always_pass",
                "never_fail",
                "assertions",
                "emergence",
            ]),
            audit_signal_states: svec(&["CLEAR:+1", "CATCH:0", "THROW:-1", "TRIPWIRE:NULL"]),
            audit_contract_keys: svec(&[
                "class",
                "archetype",
                "verify",
                "validate",
                "t4_tripwires",
                "dev_deps_empty",
                "ctest_targets",
                "non_destructive",
                "no_leak",
                "bounds_checked",
                "dar_cell",
                "dar_table",
                "four_sections",
                "live_assertions",
                "proof_sheet",
                "static_asserts",
                "self_audit",
                "unit_tests",
                "signal_triad",
                "zero_heap",
                "omni_null",
                "domain",
                "subsystems",
                "t4_conditions",
                "signal_quad",
                "audience",
                "schema_tier",
                "subsections",
                "groups",
                "zero_tab",
                "zero_backslash",
                "live_target",
            ]),
            closing_tier_failed: "NULL:ERROR".to_string(),
            closing_tier_outdated: "-1:OUTDATED".to_string(),
            closing_tier_minimal: "0:MINIMAL".to_string(),
            closing_tier_standard: "+1:STANDARD".to_string(),
            closing_require_block5: true,
            closing_require_frame_140: true,
            closing_require_closing_map: true,
            closing_require_non_empty: true,
            closing_allow_minimal_skeleton: true,
            closing_require_flow_gate: true,
            closing_require_dual_audience: true,
            closing_require_contract: true,
            closing_require_contract_honesty: true,
            closing_forbid_block_leakage: true,
            closing_require_t4_positions: true,
            closing_flow_markers: svec(&["AUDIT", "CLOSING", "T4"]),
            closing_contract_keys: svec(&[
                "class",
                "archetype",
                "role",
                "profiles",
                "baton_consumers",
                "t4_state",
                "t4_positions",
                "double_rail",
                "triple_rail",
                "proof_bound",
                "lifecycle",
                "commit_mode",
                "witness_states",
                "third_key",
                "seal_macro",
                "guard_close",
                "extern_c_close",
                "namespace_close",
                "zero_heap",
                "omni_null",
                "readiness_probe",
                "module_id",
                "flight_card",
                "no_leak",
                "audience",
                "schema_tier",
                "subsections",
                "groups",
                "zero_tab",
                "zero_backslash",
            ]),
            closing_toml_classes: svec(&["toml_closing", "cargo_closing"]),
            closing_toml_subclasses: svec(&[
                "data", "config", "rule", "track", "registry", "ledger",
            ]),
            closing_cargo_subclasses: svec(&["manifest", "config"]),
            closing_slate_classes: svec(&["slate_closing"]),
            closing_slate_subclasses: svec(&["cargo_manifest", "cargo_config", "cmake"]),
            closing_cmake_classes: svec(&["cmake_closing", "cmake_orchestrator", "cmake_module"]),
            closing_c_classes: svec(&[
                "c_closing",
                "c_header",
                "c_sub_orchestrator",
                "c_unit",
                "c_probe",
                "cpp_closing",
                "cpp_header",
                "cpp_sub_orchestrator",
                "cpp_unit",
                "cpp_probe",
            ]),
            closing_c_archetypes: svec(&[
                "c_closing_port",
                "cpp_closing_port",
                "split_orchestrator",
                "capstone_orchestrator",
                "facade_umbrella",
                "operational",
                "c_test_driver",
                "cpp_test_driver",
            ]),
            closing_c_roles: svec(&[
                "common_base",
                "header_abi",
                "cpp_header_abi",
                "sub_orchestrator",
                "floor_orchestrator",
                "bedrock_capstone",
                "schema_reader",
                "abi_boundary",
                "translation_unit",
                "cpp_translation_unit",
                "entry_point",
                "test_driver",
            ]),
            closing_c_lifecycles: svec(&[
                "inline_exec",
                "constexpr_exec",
                "macro_epilogue",
                "tu_exec",
                "entry_exec",
                "probe_exec",
            ]),
            closing_rust_classes: svec(&["rust_lib", "rust_mod", "rust_bin"]),
            closing_go_classes: svec(&["go_pkg", "go_cmd"]),
        }
    }

    /// Returns all 24 canonical Block 1 metadata tag keys required for `STANDARD`.
    pub fn all_standard_metadata_tags(&self) -> Vec<&str> {
        self.meta_m1_id_tags
            .iter()
            .chain(self.meta_m2_ver_tags.iter())
            .chain(self.meta_m3_time_tags.iter())
            .chain(self.meta_m4_sys_tags.iter())
            .chain(self.meta_m5_seam_tags.iter())
            .chain(self.meta_m6_kjv_tags.iter())
            .chain(self.meta_m7_seal_tags.iter())
            .map(String::as_str)
            .collect()
    }
}

impl Default for RuleSet {
    fn default() -> Self {
        Self::builtin_rev5()
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 2.3: Per-Track Declarative Topology & Policy Contract
// -----------------------------------------------------------------------------

/// Single downward architectural layer entry parsed from `[[layers]]` in `track.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackLayer {
    /// Logical layer name (`"data"`, `"bedrock"`, `"validator"`, etc.).
    pub name: String,
    /// Relative directory path inside `<TRACK N>`.
    pub path: String,
    /// Numeric architectural rank (`0` = lowest data/standards floor).
    pub rank: u8,
    /// Allowed downward dependency layer names.
    pub allowed_dependencies: Vec<String>,
}

/// Structured per-Track contract extracted from `<TRACK N>/track.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackPolicy {
    /// Canonical track identifier (`"track_0"`, `"track_7"`, etc.).
    pub track_id: String,
    /// Relative path to primary Cargo manifest (`"Cargo.toml"` by default).
    pub cargo_manifest: String,
    /// Relative path to master AsciiDoc manual (`"TRACK.adoc"` by default).
    pub primary_doc: String,
    /// Declared operational Python flag (`false` required by contract).
    pub python_allowed: bool,
    /// Declared data/rule directories scanned for `.toml`/`.tablet` 1:1 pairs.
    pub data_dirs: Vec<String>,
    /// Declared `.h` polyglot header scan directories (when explicitly configured).
    pub header_dirs: Vec<String>,
    /// True when `[toolchains].header_dirs` was explicitly present in `track.toml`.
    pub has_explicit_header_dirs: bool,
    /// Declared downward layers parsed from `[[layers]]`.
    pub layers: Vec<TrackLayer>,
    /// C standards matrix override from `[toolchains].c_standards`.
    pub c_standards: Vec<String>,
    /// C++ standards matrix override from `[toolchains].cpp_compat_standards`.
    pub cpp_standards: Vec<String>,
    /// Structural banner ceiling from `[audit.invariants]`.
    pub banner_cols: usize,
    /// Maximum line column ceiling from `[audit.invariants]`.
    pub max_line_cols: usize,
    /// Maximum external Rust crate dependencies (`0`).
    pub max_external_deps: usize,
    /// Whether monotonic `BLOCK 1..5` framing is enforced.
    pub require_5block: bool,
    /// Whether 7-bit printable ASCII is enforced.
    pub ascii_only: bool,
    /// Optional declared fallback chassis tier (`"TIER_MIN"`, etc.).
    pub fallback_tier: String,
    /// Optional required Track root/contract surfaces verified on disk.
    pub required_surfaces: Vec<String>,
    /// Optional declared Include House floor count (`0` = unchecked).
    pub expected_floors: usize,
    /// Optional declared Include House `.h`/`.hpp` header quota (`0` = unchecked).
    pub expected_headers: usize,
    /// Optional declared Pass-1 limb bitmask (`0` = unchecked).
    pub limb_mask_pass1: usize,
    /// Optional declared full Wave-D limb bitmask (`0` = unchecked).
    pub limb_mask_all: usize,
    /// Optional declared Floor 5 readers bitmask (`0` = unchecked).
    pub readers_mask_all: usize,
    /// Optional declared paired `data/` `.toml`/`.tablet` schema count (`0` = unchecked).
    pub expected_schema_pairs: usize,
    /// Optional declared Rank-0 config valve quota (`0` = unchecked).
    pub expected_config_valves: usize,
    /// Optional declared Rank-0 error code quota (`0` = unchecked).
    pub expected_error_codes: usize,
    /// Optional declared ASM ABI constant quota (`0` = unchecked).
    pub expected_asm_consts: usize,
    /// Optional declared CTest polyglot probe quota (`0` = unchecked).
    pub expected_ctest_probes: usize,
    /// Optional declared CMake House `.cmake` module count (`0` = unchecked).
    pub expected_cmake_modules: usize,
}

impl TrackPolicy {
    /// Returns default Track policy seeded from `base` when optional fields are absent.
    pub fn defaults_from(base: &RuleSet) -> Self {
        Self {
            track_id: "track".to_string(),
            cargo_manifest: "Cargo.toml".to_string(),
            primary_doc: "TRACK.adoc".to_string(),
            python_allowed: false,
            data_dirs: svec(&["data"]),
            header_dirs: Vec::new(),
            has_explicit_header_dirs: false,
            layers: Vec::new(),
            c_standards: base.c_standards.clone(),
            cpp_standards: base.cpp_standards.clone(),
            banner_cols: base.banner_cols,
            max_line_cols: base.max_line_cols,
            max_external_deps: base.max_external_deps,
            require_5block: base.require_5block,
            ascii_only: base.ascii_only,
            fallback_tier: String::new(),
            required_surfaces: Vec::new(),
            expected_floors: 0,
            expected_headers: 0,
            limb_mask_pass1: 0,
            limb_mask_all: 0,
            readers_mask_all: 0,
            expected_schema_pairs: 0,
            expected_config_valves: 0,
            expected_error_codes: 0,
            expected_asm_consts: 0,
            expected_ctest_probes: 0,
            expected_cmake_modules: 0,
        }
    }

    /// Merges per-Track overrides atop `base` [`RuleSet`] cleanly.
    pub fn effective_ruleset(&self, base: &RuleSet) -> RuleSet {
        let mut eff = base.clone();
        eff.banner_cols = self.banner_cols;
        eff.max_line_cols = self.max_line_cols;
        eff.max_external_deps = self.max_external_deps;
        eff.require_5block = self.require_5block;
        eff.ascii_only = self.ascii_only;
        if !self.c_standards.is_empty() {
            eff.c_standards = self.c_standards.clone();
        }
        if !self.cpp_standards.is_empty() {
            eff.cpp_standards = self.cpp_standards.clone();
        }
        eff
    }
}

/// Converts a slice of string literals into owned `Vec<String>`.
fn svec(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Zero-Dep TOML / Tablet Rule Parsers, Parity Loader & TrackPolicy Engine )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Quote-Aware TOML Statement Extractor
// -----------------------------------------------------------------------------

/// Decoded TOML property value supporting scalars and string arrays.
#[derive(Debug, Clone)]
enum TomlVal {
    Scalar(String),
    List(Vec<String>),
}

/// Single key-value assignment paired with its enclosing section metadata.
#[derive(Debug, Clone)]
struct TomlEntry {
    section: String,
    table_seq: usize,
    key: String,
    val: TomlVal,
}

/// Strips unquoted `# ...` TOML comments without truncating `"#!"` or `'#!'` inside strings.
fn strip_toml_comment(line: &str) -> &str {
    let bytes = line.as_bytes();
    let mut in_dquote = false;
    let mut in_squote = false;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' && !in_squote {
            let escaped = i > 0 && bytes[i - 1] == b'\\';
            if !escaped {
                in_dquote = !in_dquote;
            }
        } else if bytes[i] == b'\'' && !in_dquote {
            in_squote = !in_squote;
        } else if bytes[i] == b'#' && !in_dquote && !in_squote {
            return &line[..i];
        }
        i += 1;
    }
    line
}

/// Unquotes a single TOML string literal (`"..."` or `'...'`) when enclosed in matching quotes.
fn unquote_scalar(raw: &str) -> String {
    let t = raw.trim();
    if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

/// Parses a quote-aware TOML array literal (`["a", 'b']`) into trimmed strings.
fn parse_toml_string_array(raw: &str) -> Result<Vec<String>, String> {
    let t = raw.trim();
    let Some(inner) = t.strip_prefix('[').and_then(|s| s.strip_suffix(']')) else {
        return Err(format!("Expected TOML array '[...]', found '{t}'"));
    };
    let mut out = Vec::new();
    let bytes = inner.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        while i < bytes.len() && matches!(bytes[i], b' ' | b'\t' | b'\n' | b'\r' | b',') {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        if bytes[i] == b'"' || bytes[i] == b'\'' {
            let q = bytes[i];
            i += 1;
            let start = i;
            while i < bytes.len() {
                if bytes[i] == q && (q == b'\'' || bytes[i - 1] != b'\\') {
                    break;
                }
                i += 1;
            }
            if i >= bytes.len() {
                return Err("Unterminated string inside TOML array".to_string());
            }
            out.push(inner[start..i].to_string());
            i += 1;
        } else {
            let start = i;
            while i < bytes.len() && bytes[i] != b',' {
                i += 1;
            }
            let item = inner[start..i].trim();
            if !item.is_empty() {
                out.push(item.to_string());
            }
        }
    }
    Ok(out)
}

/// Splits top-level comma-separated pairs inside a TOML inline table `{ a = 1, b = "x" }`.
fn split_top_level_inline_pairs(inner: &str) -> Vec<&str> {
    let bytes = inner.as_bytes();
    let mut out = Vec::new();
    let mut in_dquote = false;
    let mut in_squote = false;
    let mut bracket_depth = 0usize;
    let mut brace_depth = 0usize;
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' && !in_squote && (i == 0 || bytes[i - 1] != b'\\') {
            in_dquote = !in_dquote;
        } else if b == b'\'' && !in_dquote {
            in_squote = !in_squote;
        } else if !in_dquote && !in_squote {
            match b {
                b'[' => bracket_depth += 1,
                b']' => bracket_depth = bracket_depth.saturating_sub(1),
                b'{' => brace_depth += 1,
                b'}' => brace_depth = brace_depth.saturating_sub(1),
                b',' if bracket_depth == 0 && brace_depth == 0 => {
                    let seg = inner[start..i].trim();
                    if !seg.is_empty() {
                        out.push(seg);
                    }
                    start = i + 1;
                }
                _ => {}
            }
        }
        i += 1;
    }
    let tail = inner[start..].trim();
    if !tail.is_empty() {
        out.push(tail);
    }
    out
}

/// Parses TOML entries while preserving section names, inline tables, and multiline arrays.
fn parse_toml_entries(raw: &[u8]) -> Result<Vec<TomlEntry>, String> {
    let text = std::str::from_utf8(raw).map_err(|e| format!("Invalid UTF-8 TOML: {e}"))?;
    let mut entries = Vec::new();
    let mut section = String::new();
    let mut table_seq = 0usize;
    let mut in_multiline_str = false;
    let mut pending_arr: Option<(String, usize, String, String)> = None;

    for raw_line in text.lines() {
        let trimmed_raw = raw_line.trim();
        if in_multiline_str {
            if trimmed_raw.ends_with("\"\"\"") {
                in_multiline_str = false;
            }
            continue;
        }
        let clean = strip_toml_comment(raw_line).trim();
        if clean.is_empty() {
            continue;
        }
        if let Some((sec, seq, key, mut buf)) = pending_arr.take() {
            buf.push(' ');
            buf.push_str(clean);
            if has_closing_bracket_outside_quotes(&buf) {
                let list = parse_toml_string_array(&buf)?;
                entries.push(TomlEntry {
                    section: sec,
                    table_seq: seq,
                    key,
                    val: TomlVal::List(list),
                });
            } else {
                pending_arr = Some((sec, seq, key, buf));
            }
            continue;
        }

        if clean.starts_with('[') {
            table_seq += 1;
            section = clean
                .trim_start_matches('[')
                .trim_end_matches(']')
                .trim()
                .to_string();
            continue;
        }

        if clean.contains("\"\"\"") && clean.matches("\"\"\"").count() == 1 {
            in_multiline_str = true;
            continue;
        }

        if let Some((k, v)) = clean.split_once('=') {
            let key = k.trim().to_string();
            let rhs = v.trim();
            if rhs.starts_with('[') {
                if has_closing_bracket_outside_quotes(rhs) {
                    let list = parse_toml_string_array(rhs)?;
                    entries.push(TomlEntry {
                        section: section.clone(),
                        table_seq,
                        key,
                        val: TomlVal::List(list),
                    });
                } else {
                    pending_arr = Some((section.clone(), table_seq, key, rhs.to_string()));
                }
            } else if let Some(inner) = rhs.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
                for pair in split_top_level_inline_pairs(inner) {
                    if let Some((subk, subv)) = pair.split_once('=') {
                        let subkey = format!("{key}.{}", subk.trim());
                        let subrhs = subv.trim();
                        let val = if subrhs.starts_with('[')
                            && has_closing_bracket_outside_quotes(subrhs)
                        {
                            TomlVal::List(parse_toml_string_array(subrhs)?)
                        } else {
                            TomlVal::Scalar(unquote_scalar(subrhs))
                        };
                        entries.push(TomlEntry {
                            section: section.clone(),
                            table_seq,
                            key: subkey,
                            val,
                        });
                    }
                }
            } else {
                entries.push(TomlEntry {
                    section: section.clone(),
                    table_seq,
                    key,
                    val: TomlVal::Scalar(unquote_scalar(rhs)),
                });
            }
        }
    }
    if pending_arr.is_some() {
        return Err("Unclosed multi-line TOML array".to_string());
    }
    Ok(entries)
}

/// Checks whether a quote-aware TOML array buffer contains its closing `]`.
fn has_closing_bracket_outside_quotes(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut in_dquote = false;
    let mut in_squote = false;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' && !in_squote {
            let escaped = i > 0 && bytes[i - 1] == b'\\';
            if !escaped {
                in_dquote = !in_dquote;
            }
        } else if bytes[i] == b'\'' && !in_dquote {
            in_squote = !in_squote;
        } else if bytes[i] == b']' && !in_dquote && !in_squote {
            return true;
        }
        i += 1;
    }
    false
}

/// Parses an ASCII unsigned integer field supporting TOML 1.0 `_`, `0x`, `0b`, and `0o`.
fn parse_usize_field(val: &str, key: &str) -> Result<usize, String> {
    let raw = val.trim();
    let (radix, body) =
        if let Some(rest) = raw.strip_prefix("0x").or_else(|| raw.strip_prefix("0X")) {
            (16, rest)
        } else if let Some(rest) = raw.strip_prefix("0b").or_else(|| raw.strip_prefix("0B")) {
            (2, rest)
        } else if let Some(rest) = raw.strip_prefix("0o").or_else(|| raw.strip_prefix("0O")) {
            (8, rest)
        } else {
            (10, raw)
        };
    if body.is_empty() || body.starts_with('_') || body.ends_with('_') || body.contains("__") {
        return Err(format!("Invalid integer for '{key}': '{val}'"));
    }
    let clean: String = body.chars().filter(|&c| c != '_').collect();
    usize::from_str_radix(&clean, radix)
        .map_err(|_| format!("Invalid integer for '{key}': '{val}'"))
}

/// Parses a strict `true`/`false` ASCII boolean field.
fn parse_bool_field(val: &str, key: &str) -> Result<bool, String> {
    match val.trim() {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(format!("Invalid boolean for '{key}': '{other}'")),
    }
}

/// Extracts a scalar string from a [`TomlVal`].
fn expect_scalar<'a>(val: &'a TomlVal, key: &str) -> Result<&'a str, String> {
    match val {
        TomlVal::Scalar(s) => Ok(s.as_str()),
        TomlVal::List(_) => Err(format!("Expected scalar for '{key}', found array")),
    }
}

/// Extracts a string list from a [`TomlVal`].
fn expect_list(val: &TomlVal, key: &str) -> Result<Vec<String>, String> {
    match val {
        TomlVal::List(v) => Ok(v.clone()),
        TomlVal::Scalar(s) => Err(format!("Expected array for '{key}', found '{s}'")),
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Paired .toml / .tablet Rule Parsers
// -----------------------------------------------------------------------------

/// Parses `structural_rulers.toml` bytes into `out` [`RuleSet`].
pub fn parse_structural_rulers_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for entry in parse_toml_entries(raw)? {
        let sec = entry.section.as_str();
        let key = entry.key.as_str();
        match (sec, key) {
            ("rulers", "banner_cols") => {
                out.banner_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "max_line_cols") => {
                out.max_line_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "tablet_vault_cols") => {
                out.tablet_vault_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "tablet_pillar_col") => {
                out.tablet_pillar_col = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "tablet_room_left_col") => {
                out.tablet_room_left_col =
                    parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "tablet_room_right_col") => {
                out.tablet_room_right_col =
                    parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "vault_cols") => {
                out.vault_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "vault_inner_cols") => {
                out.vault_inner_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "vault_gutter_cols") => {
                out.vault_gutter_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "vault_center_col") => {
                out.vault_center_col = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "lucas_inner_cols") => {
                out.lucas_inner_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "require_5block") => {
                out.require_5block = parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rulers", "ascii_only") => {
                out.ascii_only = parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("envelopes", "required_blocks") => {
                out.required_blocks = expect_list(&entry.val, key)?;
            }
            ("envelopes", "wx_markers") => {
                out.wx_markers = expect_list(&entry.val, key)?;
            }
            ("envelopes", "scaffold_heads") => {
                out.scaffold_heads = expect_list(&entry.val, key)?;
            }
            ("verdicts", "proceed") => {
                out.verdict_proceed = expect_scalar(&entry.val, key)?.to_string();
            }
            ("verdicts", "await") => {
                out.verdict_await = expect_scalar(&entry.val, key)?.to_string();
            }
            ("verdicts", "rollback") => {
                out.verdict_rollback = expect_scalar(&entry.val, key)?.to_string();
            }
            ("verdicts", "halt") => {
                out.verdict_halt = expect_scalar(&entry.val, key)?.to_string();
            }
            _ => {}
        }
    }
    Ok(())
}

/// Parses `language_policies.toml` bytes into `out` [`RuleSet`].
pub fn parse_language_policies_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for entry in parse_toml_entries(raw)? {
        let sec = entry.section.as_str();
        let key = entry.key.as_str();
        match (sec, key) {
            ("c_policy", "c_standards") => out.c_standards = expect_list(&entry.val, key)?,
            ("c_policy", "cpp_standards") => out.cpp_standards = expect_list(&entry.val, key)?,
            ("c_policy", "polyglot_cpp_standards") => {
                out.polyglot_cpp_standards = expect_list(&entry.val, key)?;
            }
            ("c_policy", "zero_heap_layers") => {
                out.zero_heap_layers = expect_list(&entry.val, key)?;
            }
            ("c_policy", "test_exempt_dirs") => {
                out.test_exempt_dirs = expect_list(&entry.val, key)?;
            }
            ("c_policy", "forbidden_includes") => {
                out.forbidden_includes = expect_list(&entry.val, key)?;
            }
            ("c_policy", "forbidden_allocs") => {
                out.forbidden_allocs = expect_list(&entry.val, key)?;
            }
            ("c_policy", "doc_markers") => out.c_doc_markers = expect_list(&entry.val, key)?,
            ("c_policy", "ast_doc_markers") => {
                out.c_ast_doc_markers = expect_list(&entry.val, key)?;
            }
            ("c_policy", "forbid_framed_line_doc") => {
                out.c_forbid_framed_line_doc =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("omni_policy", "tape_spine") => out.tape_spine = expect_list(&entry.val, key)?,
            ("omni_policy", "flow_operators") => {
                out.flow_operators = expect_list(&entry.val, key)?;
            }
            ("omni_policy", "forbid_shebang") => {
                out.forbid_shebang = parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("rust_policy", "doc_prefixes") => {
                out.rust_doc_prefixes = expect_list(&entry.val, key)?;
            }
            ("rust_policy", "max_external_deps") => {
                out.max_external_deps = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("go_policy", "go_min_version") => {
                out.go_min_version = expect_scalar(&entry.val, key)?.to_string();
            }
            ("go_policy", "go_doc_prefixes") => {
                out.go_doc_prefixes = expect_list(&entry.val, key)?;
            }
            ("go_policy", "go_max_external_deps") => {
                out.go_max_external_deps = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("go_policy", "go_forbid_cgo") => {
                out.go_forbid_cgo = parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("config_policy", "frame_beam_cols") => {
                out.frame_beam_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("config_policy", "slate_trim_cols") => {
                out.slate_trim_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("config_policy", "config_binding_ops") => {
                out.config_binding_ops = expect_list(&entry.val, key)?;
            }
            ("data_contract_policy", "schema_keys") => {
                out.data_schema_keys = expect_list(&entry.val, key)?;
            }
            ("data_contract_policy", "require_data_audit_closing") => {
                out.require_data_audit_closing =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("data_contract_policy", "enforce_room_block_alignment") => {
                out.enforce_room_block_alignment =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("data_contract_policy", "enforce_pair_identity_parity") => {
                out.enforce_pair_identity_parity =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("adoc_policy", "adoc_max_line_cols") => {
                out.adoc_max_line_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("adoc_policy", "adoc_border_style") => {
                out.adoc_border_style = expect_scalar(&entry.val, key)?.to_string();
            }
            ("adoc_policy", "adoc_ceiling_cols") => {
                out.adoc_ceiling_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("adoc_policy", "adoc_allow_closed_legacy") => {
                out.adoc_allow_closed_legacy =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("md_policy", "md_max_line_cols") => {
                out.md_max_line_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("md_policy", "md_border_style") => {
                out.md_border_style = expect_scalar(&entry.val, key)?.to_string();
            }
            ("md_policy", "md_ceiling_cols") => {
                out.md_ceiling_cols = parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("md_policy", "md_allow_80_col_legacy") => {
                out.md_allow_80_col_legacy =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("toml_policy", "toml_block1_comment_only") => {
                out.toml_block1_comment_only =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("toml_policy", "toml_enforce_x_hemisphere_parity") => {
                out.toml_enforce_x_hemisphere_parity =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("toml_policy", "toml_schema_parity_keys") => {
                out.toml_schema_parity_keys = expect_list(&entry.val, key)?;
            }
            ("toml_policy", "toml_track_parity_keys") => {
                out.toml_track_parity_keys = expect_list(&entry.val, key)?;
            }
            ("toml_policy", "toml_cargo_version_prefix_match") => {
                out.toml_cargo_version_prefix_match =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("makefile_policy", "makefile_forbid_tabs") => {
                out.makefile_forbid_tabs =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("makefile_policy", "makefile_forbid_backslashes") => {
                out.makefile_forbid_backslashes =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("makefile_policy", "makefile_forbid_python") => {
                out.makefile_forbid_python =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("makefile_policy", "makefile_require_recipeprefix") => {
                out.makefile_require_recipeprefix =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("makefile_policy", "makefile_require_oneshell") => {
                out.makefile_require_oneshell =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Parses `metadata_standard.toml` bytes into `out` [`RuleSet`].
pub fn parse_metadata_standard_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for entry in parse_toml_entries(raw)? {
        let sec = entry.section.as_str();
        let key = entry.key.as_str();
        match (sec, key) {
            ("conformance_tiers", "tier_failed") => {
                out.meta_tier_failed = expect_scalar(&entry.val, key)?.to_string();
            }
            ("conformance_tiers", "tier_outdated") => {
                out.meta_tier_outdated = expect_scalar(&entry.val, key)?.to_string();
            }
            ("conformance_tiers", "tier_minimal") => {
                out.meta_tier_minimal = expect_scalar(&entry.val, key)?.to_string();
            }
            ("conformance_tiers", "tier_standard") => {
                out.meta_tier_standard = expect_scalar(&entry.val, key)?.to_string();
            }
            ("conformance_tiers", "seal_prefix") => {
                out.meta_seal_prefix = expect_scalar(&entry.val, key)?.to_string();
            }
            ("metadata_pass_minimum", "require_block1_5") => {
                out.meta_require_block1_5 = parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_pass_minimum", "pass_min_identity") => {
                out.meta_pass_min_identity =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_pass_minimum", "allow_minimal_skeleton") => {
                out.meta_allow_minimal_skeleton =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_pass_minimum", "minimal_max_tags") => {
                out.meta_minimal_max_tags =
                    parse_usize_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_full_standard", "require_vault_140") => {
                out.meta_require_vault_140 =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_full_standard", "require_dual_witness") => {
                out.meta_require_dual_witness =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_full_standard", "require_web_echo")
            | ("metadata_full_standard", "require_third_key") => {
                out.meta_require_block5_web_echo =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_full_standard", "require_index_m0") => {
                out.meta_require_index_m0 =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_full_standard", "require_flow_arrow") => {
                out.meta_require_flow_arrow =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_full_standard", "require_metadata_contract") => {
                out.meta_require_metadata_contract =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_full_standard", "reject_bare_date") => {
                out.meta_reject_bare_date =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("metadata_full_standard", "standard_modules") => {
                out.meta_standard_modules = expect_list(&entry.val, key)?;
            }
            ("metadata_full_standard", "z_markers") => {
                out.meta_z_markers = expect_list(&entry.val, key)?;
            }
            ("metadata_full_standard", "m1_id_tags")
            | ("metadata_full_standard", "m1_header_tags") => {
                out.meta_m1_id_tags = expect_list(&entry.val, key)?;
            }
            ("metadata_full_standard", "m2_ver_tags")
            | ("metadata_full_standard", "m2_id_tags") => {
                out.meta_m2_ver_tags = expect_list(&entry.val, key)?;
            }
            ("metadata_full_standard", "m3_time_tags")
            | ("metadata_full_standard", "m3_lifecycle_tags") => {
                out.meta_m3_time_tags = expect_list(&entry.val, key)?;
            }
            ("metadata_full_standard", "m4_sys_tags")
            | ("metadata_full_standard", "m4_role_tags") => {
                out.meta_m4_sys_tags = expect_list(&entry.val, key)?;
            }
            ("metadata_full_standard", "m5_seam_tags")
            | ("metadata_full_standard", "m5_chassis_tags") => {
                out.meta_m5_seam_tags = expect_list(&entry.val, key)?;
            }
            ("metadata_full_standard", "m6_kjv_tags")
            | ("metadata_full_standard", "m6_seam_tags") => {
                out.meta_m6_kjv_tags = expect_list(&entry.val, key)?;
            }
            ("metadata_full_standard", "m7_seal_tags") => {
                out.meta_m7_seal_tags = expect_list(&entry.val, key)?;
            }
            ("metadata_full_standard", "meta_c_archetypes") => {
                out.meta_c_archetypes = expect_list(&entry.val, key)?;
            }
            ("metadata_full_standard", "meta_c_qualifiers") => {
                out.meta_c_qualifiers = expect_list(&entry.val, key)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Parses `opening_standard.toml` bytes into `out` [`RuleSet`].
pub fn parse_opening_standard_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for entry in parse_toml_entries(raw)? {
        let sec = entry.section.as_str();
        let key = entry.key.as_str();
        match (sec, key) {
            ("opening_tiers", "open_tier_failed") => {
                out.open_tier_failed = expect_scalar(&entry.val, key)?.to_string();
            }
            ("opening_tiers", "open_tier_outdated") => {
                out.open_tier_outdated = expect_scalar(&entry.val, key)?.to_string();
            }
            ("opening_tiers", "open_tier_minimal") => {
                out.open_tier_minimal = expect_scalar(&entry.val, key)?.to_string();
            }
            ("opening_tiers", "open_tier_standard") => {
                out.open_tier_standard = expect_scalar(&entry.val, key)?.to_string();
            }
            ("opening_pass_minimum", "open_require_block2") => {
                out.open_require_block2 = parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_pass_minimum", "open_require_vestibule_140") => {
                out.open_require_vestibule_140 =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_pass_minimum", "open_forbid_orphan_preamble") => {
                out.open_forbid_orphan_preamble =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_pass_minimum", "open_allow_minimal_skeleton") => {
                out.open_allow_minimal_skeleton =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_full_standard", "open_require_index_o0") => {
                out.open_require_index_o0 =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_full_standard", "open_require_flow_gate") => {
                out.open_require_flow_gate =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_full_standard", "open_require_dual_audience") => {
                out.open_require_dual_audience =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_full_standard", "open_require_intake_posture") => {
                out.open_require_intake_posture =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_full_standard", "open_require_posture_honesty") => {
                out.open_require_posture_honesty =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_full_standard", "open_require_room_doc") => {
                out.open_require_room_doc =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_full_standard", "open_allow_subrooms") => {
                out.open_allow_subrooms =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("opening_full_standard", "open_standard_chambers") => {
                out.open_standard_chambers = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_vestibule_markers") => {
                out.open_vestibule_markers = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_posture_keys") => {
                out.open_posture_keys = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_toml_classes") => {
                out.open_toml_classes = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_toml_subclasses") => {
                out.open_toml_subclasses = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_cargo_subclasses") => {
                out.open_cargo_subclasses = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_slate_classes") => {
                out.open_slate_classes = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_slate_subclasses") => {
                out.open_slate_subclasses = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_cmake_classes") => {
                out.open_cmake_classes = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_c_classes") => {
                out.open_c_classes = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_c_subclasses")
            | ("opening_full_standard", "c_subclasses") => {
                out.c_subclasses = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_makefile_classes") => {
                out.open_makefile_classes = expect_list(&entry.val, key)?;
            }
            ("opening_full_standard", "open_makefile_subclasses")
            | ("opening_full_standard", "makefile_subclasses") => {
                out.makefile_subclasses = expect_list(&entry.val, key)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Extracts `snake_case_key : value` pairs from `.tablet` Inner Room content lines.
///
/// Supports legacy `100`-col `| | ... |` rule rows as well as transitional `140`-col
/// and Option A `143`-col `|| | ... | ||` rows inside Blocks 2 & 3.
fn parse_tablet_kv_pairs(raw: &[u8]) -> Result<Vec<(String, String)>, String> {
    let text = std::str::from_utf8(raw).map_err(|e| format!("Invalid UTF-8 .tablet: {e}"))?;
    let mut pairs = Vec::new();
    let mut active_block = 0usize;
    for line in text.lines() {
        if line.contains("BLOCK 1:") {
            active_block = 1;
        } else if line.contains("BLOCK 2:") {
            active_block = 2;
        } else if line.contains("BLOCK 3:") {
            active_block = 3;
        } else if line.contains("BLOCK 4:") {
            active_block = 4;
        } else if line.contains("BLOCK 5:") {
            active_block = 5;
        }

        let inner = if line.starts_with("| | ") && line.len() >= 75 {
            line[4..74].trim()
        } else if (active_block == 2 || active_block == 3)
            && line.starts_with("|| | ")
            && (line.len() == crate::core::SOVEREIGN_VAULT_COLS
                || line.len() == crate::core::LEGACY_VAULT_COLS)
        {
            let p = crate::core::vault_pillar_idx_for_width(line.len());
            let r = crate::core::vault_room_right_idx_for_width(line.len());
            if line.get(p..p + 2) != Some("||") || line.as_bytes().get(r) != Some(&b'|') {
                continue;
            }
            line[5..r].trim()
        } else {
            continue;
        };
        let Some((lhs, rhs)) = inner.split_once(':') else {
            continue;
        };
        let key = lhs.trim();
        if key.is_empty()
            || !key
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            continue;
        }
        pairs.push((key.to_string(), rhs.trim().to_string()));
    }
    Ok(pairs)
}

/// Splits pipe-delimited `.tablet` list values cleanly with whitespace trimming.
fn split_pipe_list(rhs: &str) -> Vec<String> {
    rhs.split('|')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .collect()
}

/// Parses `structural_rulers.tablet` bytes into `out` [`RuleSet`].
pub fn parse_structural_rulers_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for (k, v) in parse_tablet_kv_pairs(raw)? {
        match k.as_str() {
            "banner_cols" => out.banner_cols = parse_usize_field(&v, &k)?,
            "max_line_cols" => out.max_line_cols = parse_usize_field(&v, &k)?,
            "tablet_vault_cols" => out.tablet_vault_cols = parse_usize_field(&v, &k)?,
            "tablet_pillar_col" => out.tablet_pillar_col = parse_usize_field(&v, &k)?,
            "tablet_room_left_col" => out.tablet_room_left_col = parse_usize_field(&v, &k)?,
            "tablet_room_right_col" => out.tablet_room_right_col = parse_usize_field(&v, &k)?,
            "vault_cols" => out.vault_cols = parse_usize_field(&v, &k)?,
            "vault_inner_cols" => out.vault_inner_cols = parse_usize_field(&v, &k)?,
            "vault_gutter_cols" => out.vault_gutter_cols = parse_usize_field(&v, &k)?,
            "vault_center_col" => out.vault_center_col = parse_usize_field(&v, &k)?,
            "lucas_inner_cols" => out.lucas_inner_cols = parse_usize_field(&v, &k)?,
            "require_5block" => out.require_5block = parse_bool_field(&v, &k)?,
            "ascii_only" => out.ascii_only = parse_bool_field(&v, &k)?,
            "required_blocks" => out.required_blocks = split_pipe_list(&v),
            "wx_markers" => out.wx_markers = split_pipe_list(&v),
            "scaffold_heads" => out.scaffold_heads = split_pipe_list(&v),
            "proceed" => out.verdict_proceed = v,
            "await" => out.verdict_await = v,
            "rollback" => out.verdict_rollback = v,
            "halt" => out.verdict_halt = v,
            _ => {}
        }
    }
    Ok(())
}

/// Parses `language_policies.tablet` bytes into `out` [`RuleSet`].
pub fn parse_language_policies_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for (k, v) in parse_tablet_kv_pairs(raw)? {
        match k.as_str() {
            "c_standards" => out.c_standards = split_pipe_list(&v),
            "cpp_standards" => out.cpp_standards = split_pipe_list(&v),
            "polyglot_cpp_standards" => out.polyglot_cpp_standards = split_pipe_list(&v),
            "zero_heap_layers" => out.zero_heap_layers = split_pipe_list(&v),
            "test_exempt_dirs" => out.test_exempt_dirs = split_pipe_list(&v),
            "forbidden_includes" => out.forbidden_includes = split_pipe_list(&v),
            "forbidden_allocs" => out.forbidden_allocs = split_pipe_list(&v),
            "doc_markers" => out.c_doc_markers = split_pipe_list(&v),
            "ast_doc_markers" => out.c_ast_doc_markers = split_pipe_list(&v),
            "forbid_framed_line_doc" => {
                out.c_forbid_framed_line_doc = parse_bool_field(&v, &k)?;
            }
            "tape_spine" => out.tape_spine = split_pipe_list(&v),
            "flow_operators" => out.flow_operators = split_pipe_list(&v),
            "forbid_shebang" => out.forbid_shebang = parse_bool_field(&v, &k)?,
            "doc_prefixes" => out.rust_doc_prefixes = split_pipe_list(&v),
            "max_external_deps" => out.max_external_deps = parse_usize_field(&v, &k)?,
            "go_min_version" => out.go_min_version = v,
            "go_doc_prefixes" => out.go_doc_prefixes = split_pipe_list(&v),
            "go_max_external_deps" => out.go_max_external_deps = parse_usize_field(&v, &k)?,
            "go_forbid_cgo" => out.go_forbid_cgo = parse_bool_field(&v, &k)?,
            "frame_beam_cols" => out.frame_beam_cols = parse_usize_field(&v, &k)?,
            "slate_trim_cols" => out.slate_trim_cols = parse_usize_field(&v, &k)?,
            "config_binding_ops" => out.config_binding_ops = split_pipe_list(&v),
            "schema_keys" => out.data_schema_keys = split_pipe_list(&v),
            "require_data_audit_closing" => {
                out.require_data_audit_closing = parse_bool_field(&v, &k)?;
            }
            "enforce_room_block_alignment" => {
                out.enforce_room_block_alignment = parse_bool_field(&v, &k)?;
            }
            "enforce_pair_identity_parity" => {
                out.enforce_pair_identity_parity = parse_bool_field(&v, &k)?;
            }
            "adoc_max_line_cols" => out.adoc_max_line_cols = parse_usize_field(&v, &k)?,
            "adoc_border_style" => out.adoc_border_style = v,
            "adoc_ceiling_cols" => out.adoc_ceiling_cols = parse_usize_field(&v, &k)?,
            "adoc_allow_closed_legacy" => {
                out.adoc_allow_closed_legacy = parse_bool_field(&v, &k)?;
            }
            "md_max_line_cols" => out.md_max_line_cols = parse_usize_field(&v, &k)?,
            "md_border_style" => out.md_border_style = v,
            "md_ceiling_cols" => out.md_ceiling_cols = parse_usize_field(&v, &k)?,
            "md_allow_80_col_legacy" => {
                out.md_allow_80_col_legacy = parse_bool_field(&v, &k)?;
            }
            "toml_block1_comment_only" => {
                out.toml_block1_comment_only = parse_bool_field(&v, &k)?;
            }
            "toml_enforce_x_hemisphere_parity" => {
                out.toml_enforce_x_hemisphere_parity = parse_bool_field(&v, &k)?;
            }
            "toml_schema_parity_keys" => out.toml_schema_parity_keys = split_pipe_list(&v),
            "toml_track_parity_keys" => out.toml_track_parity_keys = split_pipe_list(&v),
            "toml_cargo_version_prefix_match" => {
                out.toml_cargo_version_prefix_match = parse_bool_field(&v, &k)?;
            }
            "makefile_forbid_tabs" => {
                out.makefile_forbid_tabs = parse_bool_field(&v, &k)?;
            }
            "makefile_forbid_backslashes" => {
                out.makefile_forbid_backslashes = parse_bool_field(&v, &k)?;
            }
            "makefile_forbid_python" => {
                out.makefile_forbid_python = parse_bool_field(&v, &k)?;
            }
            "makefile_require_recipeprefix" => {
                out.makefile_require_recipeprefix = parse_bool_field(&v, &k)?;
            }
            "makefile_require_oneshell" => {
                out.makefile_require_oneshell = parse_bool_field(&v, &k)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Parses `metadata_standard.tablet` bytes into `out` [`RuleSet`].
pub fn parse_metadata_standard_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for (k, v) in parse_tablet_kv_pairs(raw)? {
        match k.as_str() {
            "tier_failed" => out.meta_tier_failed = v,
            "tier_outdated" => out.meta_tier_outdated = v,
            "tier_minimal" => out.meta_tier_minimal = v,
            "tier_standard" => out.meta_tier_standard = v,
            "seal_prefix" => out.meta_seal_prefix = v,
            "require_block1_5" => out.meta_require_block1_5 = parse_bool_field(&v, &k)?,
            "pass_min_identity" => out.meta_pass_min_identity = parse_bool_field(&v, &k)?,
            "allow_minimal_skeleton" => {
                out.meta_allow_minimal_skeleton = parse_bool_field(&v, &k)?;
            }
            "minimal_max_tags" => out.meta_minimal_max_tags = parse_usize_field(&v, &k)?,
            "require_vault_140" => out.meta_require_vault_140 = parse_bool_field(&v, &k)?,
            "require_dual_witness" => out.meta_require_dual_witness = parse_bool_field(&v, &k)?,
            "require_web_echo" | "require_third_key" => {
                out.meta_require_block5_web_echo = parse_bool_field(&v, &k)?;
            }
            "require_index_m0" => out.meta_require_index_m0 = parse_bool_field(&v, &k)?,
            "require_flow_arrow" => out.meta_require_flow_arrow = parse_bool_field(&v, &k)?,
            "require_metadata_contract" => {
                out.meta_require_metadata_contract = parse_bool_field(&v, &k)?;
            }
            "reject_bare_date" => out.meta_reject_bare_date = parse_bool_field(&v, &k)?,
            "standard_modules" => out.meta_standard_modules = split_pipe_list(&v),
            "z_markers" => out.meta_z_markers = split_pipe_list(&v),
            "m1_id_tags" | "m1_header_tags" => out.meta_m1_id_tags = split_pipe_list(&v),
            "m2_ver_tags" | "m2_id_tags" => out.meta_m2_ver_tags = split_pipe_list(&v),
            "m3_time_tags" | "m3_lifecycle_tags" => out.meta_m3_time_tags = split_pipe_list(&v),
            "m4_sys_tags" | "m4_role_tags" => out.meta_m4_sys_tags = split_pipe_list(&v),
            "m5_seam_tags" | "m5_chassis_tags" => out.meta_m5_seam_tags = split_pipe_list(&v),
            "m6_kjv_tags" | "m6_seam_tags" => out.meta_m6_kjv_tags = split_pipe_list(&v),
            "m7_seal_tags" => out.meta_m7_seal_tags = split_pipe_list(&v),
            "meta_c_archetypes" => out.meta_c_archetypes = split_pipe_list(&v),
            "meta_c_archetypes_ext" | "meta_c_archetypes_cpp" => {
                out.meta_c_archetypes.extend(split_pipe_list(&v));
            }
            "meta_c_qualifiers" => out.meta_c_qualifiers = split_pipe_list(&v),
            _ => {}
        }
    }
    Ok(())
}

/// Parses `opening_standard.tablet` bytes into `out` [`RuleSet`].
pub fn parse_opening_standard_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for (k, v) in parse_tablet_kv_pairs(raw)? {
        match k.as_str() {
            "open_tier_failed" => out.open_tier_failed = v,
            "open_tier_outdated" => out.open_tier_outdated = v,
            "open_tier_minimal" => out.open_tier_minimal = v,
            "open_tier_standard" => out.open_tier_standard = v,
            "open_require_block2" => out.open_require_block2 = parse_bool_field(&v, &k)?,
            "open_require_vestibule_140" => {
                out.open_require_vestibule_140 = parse_bool_field(&v, &k)?;
            }
            "open_forbid_orphan_preamble" => {
                out.open_forbid_orphan_preamble = parse_bool_field(&v, &k)?;
            }
            "open_allow_minimal_skeleton" => {
                out.open_allow_minimal_skeleton = parse_bool_field(&v, &k)?;
            }
            "open_require_index_o0" => {
                out.open_require_index_o0 = parse_bool_field(&v, &k)?;
            }
            "open_require_flow_gate" => {
                out.open_require_flow_gate = parse_bool_field(&v, &k)?;
            }
            "open_require_dual_audience" => {
                out.open_require_dual_audience = parse_bool_field(&v, &k)?;
            }
            "open_require_intake_posture" => {
                out.open_require_intake_posture = parse_bool_field(&v, &k)?;
            }
            "open_require_posture_honesty" => {
                out.open_require_posture_honesty = parse_bool_field(&v, &k)?;
            }
            "open_require_room_doc" => {
                out.open_require_room_doc = parse_bool_field(&v, &k)?;
            }
            "open_allow_subrooms" => {
                out.open_allow_subrooms = parse_bool_field(&v, &k)?;
            }
            "open_standard_chambers" => out.open_standard_chambers = split_pipe_list(&v),
            "open_vestibule_markers" => out.open_vestibule_markers = split_pipe_list(&v),
            "open_posture_keys" => out.open_posture_keys = split_pipe_list(&v),
            "open_posture_more" | "open_posture_ext" | "open_posture_tail" => {
                out.open_posture_keys.extend(split_pipe_list(&v));
            }
            "open_toml_classes" => out.open_toml_classes = split_pipe_list(&v),
            "open_toml_subclasses" => out.open_toml_subclasses = split_pipe_list(&v),
            "open_cargo_subclasses" => out.open_cargo_subclasses = split_pipe_list(&v),
            "open_slate_classes" => out.open_slate_classes = split_pipe_list(&v),
            "open_slate_subclasses" => out.open_slate_subclasses = split_pipe_list(&v),
            "open_cmake_classes" => out.open_cmake_classes = split_pipe_list(&v),
            "open_c_classes" => out.open_c_classes = split_pipe_list(&v),
            "open_c_classes_ext" | "open_cpp_classes" => {
                out.open_c_classes.extend(split_pipe_list(&v));
            }
            "open_c_subclasses" | "c_subclasses" => {
                out.c_subclasses = split_pipe_list(&v);
            }
            "open_makefile_classes" => out.open_makefile_classes = split_pipe_list(&v),
            "open_makefile_subclasses" | "makefile_subclasses" => {
                out.makefile_subclasses = split_pipe_list(&v);
            }
            _ => {}
        }
    }
    Ok(())
}

/// Parses `body_standard.toml` bytes into `out` [`RuleSet`].
pub fn parse_body_standard_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for entry in parse_toml_entries(raw)? {
        let sec = entry.section.as_str();
        let key = entry.key.as_str();
        match (sec, key) {
            ("body_tiers", "body_tier_failed") => {
                out.body_tier_failed = expect_scalar(&entry.val, key)?.to_string();
            }
            ("body_tiers", "body_tier_outdated") => {
                out.body_tier_outdated = expect_scalar(&entry.val, key)?.to_string();
            }
            ("body_tiers", "body_tier_minimal") => {
                out.body_tier_minimal = expect_scalar(&entry.val, key)?.to_string();
            }
            ("body_tiers", "body_tier_standard") => {
                out.body_tier_standard = expect_scalar(&entry.val, key)?.to_string();
            }
            ("body_pass_minimum", "body_require_block3") => {
                out.body_require_block3 = parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_pass_minimum", "body_require_frame_140") => {
                out.body_require_frame_140 =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_pass_minimum", "body_require_org_chart") => {
                out.body_require_org_chart =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_pass_minimum", "body_require_non_empty") => {
                out.body_require_non_empty =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_pass_minimum", "body_allow_minimal_skeleton") => {
                out.body_allow_minimal_skeleton =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_full_standard", "body_require_flow_gate") => {
                out.body_require_flow_gate =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_full_standard", "body_require_dual_audience") => {
                out.body_require_dual_audience =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_full_standard", "body_require_colocated_doc") => {
                out.body_require_colocated_doc =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_full_standard", "body_require_subsections") => {
                out.body_require_subsections =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_full_standard", "body_require_contract") => {
                out.body_require_contract =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_full_standard", "body_require_contract_honesty") => {
                out.body_require_contract_honesty =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_full_standard", "body_forbid_block_leakage") => {
                out.body_forbid_block_leakage =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("body_full_standard", "body_archetypes") => {
                out.body_archetypes = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_flow_markers") => {
                out.body_flow_markers = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_toml_classes") => {
                out.body_toml_classes = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_toml_subclasses") => {
                out.body_toml_subclasses = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_cargo_subclasses") => {
                out.body_cargo_subclasses = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_slate_classes") => {
                out.body_slate_classes = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_slate_subclasses") => {
                out.body_slate_subclasses = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_cmake_classes") => {
                out.body_cmake_classes = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_c_classes") => {
                out.body_c_classes = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_c_subclasses")
            | ("body_full_standard", "c_subclasses") => {
                out.c_subclasses = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_rust_classes") => {
                out.body_rust_classes = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_go_classes") => {
                out.body_go_classes = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_makefile_classes") => {
                out.body_makefile_classes = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_makefile_subclasses")
            | ("body_full_standard", "makefile_subclasses") => {
                out.makefile_subclasses = expect_list(&entry.val, key)?;
            }
            ("body_full_standard", "body_contract_keys") => {
                out.body_contract_keys = expect_list(&entry.val, key)?;
            }
            _ => {}
        }
    }
    Ok(())
}

/// Parses `body_standard.tablet` bytes into `out` [`RuleSet`].
pub fn parse_body_standard_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for (k, v) in parse_tablet_kv_pairs(raw)? {
        match k.as_str() {
            "body_tier_failed" => out.body_tier_failed = v,
            "body_tier_outdated" => out.body_tier_outdated = v,
            "body_tier_minimal" => out.body_tier_minimal = v,
            "body_tier_standard" => out.body_tier_standard = v,
            "body_require_block3" => out.body_require_block3 = parse_bool_field(&v, &k)?,
            "body_require_frame_140" => out.body_require_frame_140 = parse_bool_field(&v, &k)?,
            "body_require_org_chart" => out.body_require_org_chart = parse_bool_field(&v, &k)?,
            "body_require_non_empty" => out.body_require_non_empty = parse_bool_field(&v, &k)?,
            "body_allow_minimal_skeleton" => {
                out.body_allow_minimal_skeleton = parse_bool_field(&v, &k)?;
            }
            "body_require_flow_gate" => out.body_require_flow_gate = parse_bool_field(&v, &k)?,
            "body_require_dual_audience" => {
                out.body_require_dual_audience = parse_bool_field(&v, &k)?;
            }
            "body_require_colocated_doc" => {
                out.body_require_colocated_doc = parse_bool_field(&v, &k)?;
            }
            "body_require_subsections" => {
                out.body_require_subsections = parse_bool_field(&v, &k)?;
            }
            "body_require_contract" => out.body_require_contract = parse_bool_field(&v, &k)?,
            "body_require_contract_honesty" => {
                out.body_require_contract_honesty = parse_bool_field(&v, &k)?;
            }
            "body_forbid_block_leakage" => {
                out.body_forbid_block_leakage = parse_bool_field(&v, &k)?;
            }
            "body_archetypes" => out.body_archetypes = split_pipe_list(&v),
            "body_archetypes_ext" | "body_archetypes_tail" => {
                out.body_archetypes.extend(split_pipe_list(&v));
            }
            "body_flow_markers" => out.body_flow_markers = split_pipe_list(&v),
            "body_toml_classes" => out.body_toml_classes = split_pipe_list(&v),
            "body_toml_subclasses" => out.body_toml_subclasses = split_pipe_list(&v),
            "body_cargo_subclasses" => out.body_cargo_subclasses = split_pipe_list(&v),
            "body_slate_classes" => out.body_slate_classes = split_pipe_list(&v),
            "body_slate_subclasses" => out.body_slate_subclasses = split_pipe_list(&v),
            "body_cmake_classes" => out.body_cmake_classes = split_pipe_list(&v),
            "body_c_classes" => out.body_c_classes = split_pipe_list(&v),
            "body_c_classes_ext" | "body_cpp_classes" => {
                out.body_c_classes.extend(split_pipe_list(&v));
            }
            "body_c_subclasses" | "c_subclasses" => {
                out.c_subclasses = split_pipe_list(&v);
            }
            "body_rust_classes" => out.body_rust_classes = split_pipe_list(&v),
            "body_go_classes" => out.body_go_classes = split_pipe_list(&v),
            "body_makefile_classes" => out.body_makefile_classes = split_pipe_list(&v),
            "body_makefile_subclasses" | "makefile_subclasses" => {
                out.makefile_subclasses = split_pipe_list(&v);
            }
            "body_contract_keys" => out.body_contract_keys = split_pipe_list(&v),
            "body_contract_more" | "body_contract_ext" | "body_contract_tail" => {
                out.body_contract_keys.extend(split_pipe_list(&v));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Parses `audit_standard.toml` bytes into `out` [`RuleSet`].
pub fn parse_audit_standard_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for entry in parse_toml_entries(raw)? {
        let key = entry.key.as_str();
        match (entry.section.as_str(), key) {
            ("schema", _) => {}
            (tbl, _) if tbl.starts_with("closing.") => {}
            (tbl, _) if tbl.starts_with("audit.") => {}
            ("audit_tiers", "audit_tier_failed") => {
                out.audit_tier_failed = expect_scalar(&entry.val, key)?.to_string();
            }
            ("audit_tiers", "audit_tier_outdated") => {
                out.audit_tier_outdated = expect_scalar(&entry.val, key)?.to_string();
            }
            ("audit_tiers", "audit_tier_minimal") => {
                out.audit_tier_minimal = expect_scalar(&entry.val, key)?.to_string();
            }
            ("audit_tiers", "audit_tier_standard") => {
                out.audit_tier_standard = expect_scalar(&entry.val, key)?.to_string();
            }
            ("audit_pass_minimum", "audit_require_block4") => {
                out.audit_require_block4 = parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_pass_minimum", "audit_require_frame_140") => {
                out.audit_require_frame_140 =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_pass_minimum", "audit_require_qa_map") => {
                out.audit_require_qa_map = parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_pass_minimum", "audit_require_non_empty") => {
                out.audit_require_non_empty =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_pass_minimum", "audit_allow_minimal_skeleton") => {
                out.audit_allow_minimal_skeleton =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_full_standard", "audit_require_flow_gate") => {
                out.audit_require_flow_gate =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_full_standard", "audit_require_dual_audience") => {
                out.audit_require_dual_audience =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_full_standard", "audit_require_contract") => {
                out.audit_require_contract =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_full_standard", "audit_require_contract_honesty") => {
                out.audit_require_contract_honesty =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_full_standard", "audit_forbid_block_leakage") => {
                out.audit_forbid_block_leakage =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_full_standard", "audit_require_non_destructive") => {
                out.audit_require_non_destructive =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("audit_full_standard", "audit_room_classes") => {
                out.audit_room_classes = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_flow_markers") => {
                out.audit_flow_markers = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_toml_classes") => {
                out.audit_toml_classes = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_toml_subclasses") => {
                out.audit_toml_subclasses = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_cargo_subclasses") => {
                out.audit_cargo_subclasses = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_slate_classes") => {
                out.audit_slate_classes = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_slate_subclasses") => {
                out.audit_slate_subclasses = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_cmake_classes") => {
                out.audit_cmake_classes = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_c_classes") => {
                out.audit_c_classes = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_c_subclasses")
            | ("audit_full_standard", "c_subclasses") => {
                out.c_subclasses = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_c_archetypes") => {
                out.audit_c_archetypes = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_rust_classes") => {
                out.audit_rust_classes = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_go_classes") => {
                out.audit_go_classes = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_makefile_classes") => {
                out.audit_makefile_classes = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_makefile_subclasses")
            | ("audit_full_standard", "makefile_subclasses") => {
                out.makefile_subclasses = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_domain_tags") => {
                out.audit_domain_tags = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_proof_sections") => {
                out.audit_proof_sections = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_signal_states") => {
                out.audit_signal_states = expect_list(&entry.val, key)?;
            }
            ("audit_full_standard", "audit_contract_keys") => {
                out.audit_contract_keys = expect_list(&entry.val, key)?;
            }
            (tbl, _) => {
                return Err(format!("unknown key [{tbl}].{key} in audit_standard.toml"));
            }
        }
    }
    Ok(())
}

/// Parses `audit_standard.tablet` bytes into `out` [`RuleSet`].
pub fn parse_audit_standard_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for (k, v) in parse_tablet_kv_pairs(raw)? {
        match k.as_str() {
            "audit_tier_failed" => out.audit_tier_failed = v,
            "audit_tier_outdated" => out.audit_tier_outdated = v,
            "audit_tier_minimal" => out.audit_tier_minimal = v,
            "audit_tier_standard" => out.audit_tier_standard = v,
            "audit_require_block4" => out.audit_require_block4 = parse_bool_field(&v, &k)?,
            "audit_require_frame_140" => out.audit_require_frame_140 = parse_bool_field(&v, &k)?,
            "audit_require_qa_map" => out.audit_require_qa_map = parse_bool_field(&v, &k)?,
            "audit_require_non_empty" => out.audit_require_non_empty = parse_bool_field(&v, &k)?,
            "audit_allow_minimal_skeleton" => {
                out.audit_allow_minimal_skeleton = parse_bool_field(&v, &k)?;
            }
            "audit_require_flow_gate" => out.audit_require_flow_gate = parse_bool_field(&v, &k)?,
            "audit_require_dual_audience" => {
                out.audit_require_dual_audience = parse_bool_field(&v, &k)?;
            }
            "audit_require_contract" => out.audit_require_contract = parse_bool_field(&v, &k)?,
            "audit_require_contract_honesty" => {
                out.audit_require_contract_honesty = parse_bool_field(&v, &k)?;
            }
            "audit_forbid_block_leakage" => {
                out.audit_forbid_block_leakage = parse_bool_field(&v, &k)?;
            }
            "audit_require_non_destructive" => {
                out.audit_require_non_destructive = parse_bool_field(&v, &k)?;
            }
            "audit_room_classes" => out.audit_room_classes = split_pipe_list(&v),
            "audit_flow_markers" => out.audit_flow_markers = split_pipe_list(&v),
            "audit_toml_classes" => out.audit_toml_classes = split_pipe_list(&v),
            "audit_toml_subclasses" => out.audit_toml_subclasses = split_pipe_list(&v),
            "audit_cargo_subclasses" => out.audit_cargo_subclasses = split_pipe_list(&v),
            "audit_slate_classes" => out.audit_slate_classes = split_pipe_list(&v),
            "audit_slate_subclasses" => out.audit_slate_subclasses = split_pipe_list(&v),
            "audit_cmake_classes" => out.audit_cmake_classes = split_pipe_list(&v),
            "audit_c_classes" => out.audit_c_classes = split_pipe_list(&v),
            "audit_cpp_classes" => out.audit_c_classes.extend(split_pipe_list(&v)),
            "audit_c_subclasses" | "c_subclasses" => {
                out.c_subclasses = split_pipe_list(&v);
            }
            "audit_c_archetypes" => out.audit_c_archetypes = split_pipe_list(&v),
            "audit_c_archetypes_ext" | "audit_cpp_archetypes" => {
                out.audit_c_archetypes.extend(split_pipe_list(&v));
            }
            "audit_rust_classes" => out.audit_rust_classes = split_pipe_list(&v),
            "audit_go_classes" => out.audit_go_classes = split_pipe_list(&v),
            "audit_makefile_classes" => out.audit_makefile_classes = split_pipe_list(&v),
            "audit_makefile_subclasses" | "makefile_subclasses" => {
                out.makefile_subclasses = split_pipe_list(&v);
            }
            "audit_domain_tags" => out.audit_domain_tags = split_pipe_list(&v),
            "audit_domain_more" | "audit_domain_ext" | "audit_domain_tail" => {
                out.audit_domain_tags.extend(split_pipe_list(&v));
            }
            "audit_proof_sections" => out.audit_proof_sections = split_pipe_list(&v),
            "audit_signal_states" => out.audit_signal_states = split_pipe_list(&v),
            "audit_contract_keys" => out.audit_contract_keys = split_pipe_list(&v),
            "audit_contract_more"
            | "audit_contract_tail"
            | "audit_contract_ext"
            | "audit_contract_sys" => {
                out.audit_contract_keys.extend(split_pipe_list(&v));
            }
            _ => {}
        }
    }
    Ok(())
}

/// Parses `closing_standard.toml` bytes into `out` [`RuleSet`].
pub fn parse_closing_standard_toml(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for entry in parse_toml_entries(raw)? {
        let key = entry.key.as_str();
        match (entry.section.as_str(), key) {
            ("schema", _)
            | ("closing.handoff", _)
            | ("closing.positions", _)
            | ("closing.rails", _)
            | ("closing.seal", _) => {}
            (tbl, _) if tbl.starts_with("audit.") => {}
            ("closing_tiers", "closing_tier_failed") => {
                out.closing_tier_failed = expect_scalar(&entry.val, key)?.to_string();
            }
            ("closing_tiers", "closing_tier_outdated") => {
                out.closing_tier_outdated = expect_scalar(&entry.val, key)?.to_string();
            }
            ("closing_tiers", "closing_tier_minimal") => {
                out.closing_tier_minimal = expect_scalar(&entry.val, key)?.to_string();
            }
            ("closing_tiers", "closing_tier_standard") => {
                out.closing_tier_standard = expect_scalar(&entry.val, key)?.to_string();
            }
            ("closing_pass_minimum", "closing_require_block5") => {
                out.closing_require_block5 =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_pass_minimum", "closing_require_frame_140") => {
                out.closing_require_frame_140 =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_pass_minimum", "closing_require_closing_map") => {
                out.closing_require_closing_map =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_pass_minimum", "closing_require_non_empty") => {
                out.closing_require_non_empty =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_pass_minimum", "closing_allow_minimal_skeleton") => {
                out.closing_allow_minimal_skeleton =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_full_standard", "closing_require_flow_gate") => {
                out.closing_require_flow_gate =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_full_standard", "closing_require_dual_audience") => {
                out.closing_require_dual_audience =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_full_standard", "closing_require_contract") => {
                out.closing_require_contract =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_full_standard", "closing_require_contract_honesty") => {
                out.closing_require_contract_honesty =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_full_standard", "closing_forbid_block_leakage") => {
                out.closing_forbid_block_leakage =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_full_standard", "closing_require_t4_positions") => {
                out.closing_require_t4_positions =
                    parse_bool_field(expect_scalar(&entry.val, key)?, key)?;
            }
            ("closing_full_standard", "closing_flow_markers") => {
                out.closing_flow_markers = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_contract_keys") => {
                out.closing_contract_keys = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_toml_classes") => {
                out.closing_toml_classes = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_toml_subclasses") => {
                out.closing_toml_subclasses = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_cargo_subclasses") => {
                out.closing_cargo_subclasses = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_slate_classes") => {
                out.closing_slate_classes = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_slate_subclasses") => {
                out.closing_slate_subclasses = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_cmake_classes") => {
                out.closing_cmake_classes = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_c_classes") => {
                out.closing_c_classes = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_c_subclasses")
            | ("closing_full_standard", "c_subclasses") => {
                out.c_subclasses = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_c_archetypes") => {
                out.closing_c_archetypes = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_c_roles") => {
                out.closing_c_roles = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_c_lifecycles") => {
                out.closing_c_lifecycles = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_rust_classes") => {
                out.closing_rust_classes = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_go_classes") => {
                out.closing_go_classes = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_makefile_classes") => {
                out.closing_makefile_classes = expect_list(&entry.val, key)?;
            }
            ("closing_full_standard", "closing_makefile_subclasses")
            | ("closing_full_standard", "makefile_subclasses") => {
                out.makefile_subclasses = expect_list(&entry.val, key)?;
            }
            (tbl, _) => {
                return Err(format!(
                    "unknown key [{tbl}].{key} in closing_standard.toml"
                ));
            }
        }
    }
    Ok(())
}

/// Parses `closing_standard.tablet` bytes into `out` [`RuleSet`].
pub fn parse_closing_standard_tablet(raw: &[u8], out: &mut RuleSet) -> Result<(), String> {
    for (k, v) in parse_tablet_kv_pairs(raw)? {
        match k.as_str() {
            "closing_tier_failed" => out.closing_tier_failed = v,
            "closing_tier_outdated" => out.closing_tier_outdated = v,
            "closing_tier_minimal" => out.closing_tier_minimal = v,
            "closing_tier_standard" => out.closing_tier_standard = v,
            "closing_require_block5" => out.closing_require_block5 = parse_bool_field(&v, &k)?,
            "closing_require_frame_140" => {
                out.closing_require_frame_140 = parse_bool_field(&v, &k)?;
            }
            "closing_require_closing_map" => {
                out.closing_require_closing_map = parse_bool_field(&v, &k)?;
            }
            "closing_require_non_empty" => {
                out.closing_require_non_empty = parse_bool_field(&v, &k)?;
            }
            "closing_allow_minimal_skeleton" => {
                out.closing_allow_minimal_skeleton = parse_bool_field(&v, &k)?;
            }
            "closing_require_flow_gate" => {
                out.closing_require_flow_gate = parse_bool_field(&v, &k)?;
            }
            "closing_require_dual_audience" => {
                out.closing_require_dual_audience = parse_bool_field(&v, &k)?;
            }
            "closing_require_contract" => {
                out.closing_require_contract = parse_bool_field(&v, &k)?;
            }
            "closing_require_contract_honesty" => {
                out.closing_require_contract_honesty = parse_bool_field(&v, &k)?;
            }
            "closing_forbid_block_leakage" => {
                out.closing_forbid_block_leakage = parse_bool_field(&v, &k)?;
            }
            "closing_require_t4_positions" => {
                out.closing_require_t4_positions = parse_bool_field(&v, &k)?;
            }
            "closing_flow_markers" => out.closing_flow_markers = split_pipe_list(&v),
            "closing_contract_keys" => out.closing_contract_keys = split_pipe_list(&v),
            "closing_contract_more"
            | "closing_contract_code"
            | "closing_contract_tail" => out.closing_contract_keys.extend(split_pipe_list(&v)),
            "closing_toml_classes" => out.closing_toml_classes = split_pipe_list(&v),
            "closing_toml_subclasses" => out.closing_toml_subclasses = split_pipe_list(&v),
            "closing_cargo_subclasses" => out.closing_cargo_subclasses = split_pipe_list(&v),
            "closing_slate_classes" => out.closing_slate_classes = split_pipe_list(&v),
            "closing_slate_subclasses" => out.closing_slate_subclasses = split_pipe_list(&v),
            "closing_cmake_classes" => out.closing_cmake_classes = split_pipe_list(&v),
            "closing_c_classes" => out.closing_c_classes = split_pipe_list(&v),
            "closing_cpp_classes" => out.closing_c_classes.extend(split_pipe_list(&v)),
            "closing_c_subclasses" | "c_subclasses" => {
                out.c_subclasses = split_pipe_list(&v);
            }
            "closing_c_archetypes" => out.closing_c_archetypes = split_pipe_list(&v),
            "closing_c_archetypes_ext" => {
                out.closing_c_archetypes.extend(split_pipe_list(&v));
            }
            "closing_c_roles" => out.closing_c_roles = split_pipe_list(&v),
            "closing_c_roles_ext" => {
                out.closing_c_roles.extend(split_pipe_list(&v));
            }
            "closing_c_lifecycles" => out.closing_c_lifecycles = split_pipe_list(&v),
            "closing_c_lifecycles_ext" => {
                out.closing_c_lifecycles.extend(split_pipe_list(&v));
            }
            "closing_rust_classes" => out.closing_rust_classes = split_pipe_list(&v),
            "closing_go_classes" => out.closing_go_classes = split_pipe_list(&v),
            "closing_makefile_classes" => out.closing_makefile_classes = split_pipe_list(&v),
            "closing_makefile_subclasses" | "makefile_subclasses" => {
                out.makefile_subclasses = split_pipe_list(&v);
            }
            _ => {}
        }
    }
    Ok(())
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Disk Rule Directory Loader, Discovery & TrackPolicy Parser
// -----------------------------------------------------------------------------

/// Resolves a rule contract path inside `rules_dir`, preferring per-rule capsule
/// subdirectories (`<stem>/<stem>.<ext>`) with flat directory fallback.
pub fn resolve_rule_file(rules_dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let nested = rules_dir.join(stem).join(format!("{stem}.{ext}"));
    if nested.is_file() {
        return nested;
    }
    let flat = rules_dir.join(format!("{stem}.{ext}"));
    if flat.is_file() || !rules_dir.join(stem).is_dir() {
        return flat;
    }
    nested
}

/// Audits and loads both rule pairs inside `rules_dir`, enforcing exact
/// `from_toml == from_tablet` parity and recording provenance traces.
pub fn load_ruleset_from_dir(rules_dir: &Path, report: &mut CheckReport) -> (RuleSet, RuleSource) {
    let bootstrap = RuleSet::builtin_rev5();
    let rulers_toml_p = resolve_rule_file(rules_dir, "structural_rulers", "toml");
    let rulers_tab_p = resolve_rule_file(rules_dir, "structural_rulers", "tablet");
    let pol_toml_p = resolve_rule_file(rules_dir, "language_policies", "toml");
    let pol_tab_p = resolve_rule_file(rules_dir, "language_policies", "tablet");
    let meta_toml_p = resolve_rule_file(rules_dir, "metadata_standard", "toml");
    let meta_tab_p = resolve_rule_file(rules_dir, "metadata_standard", "tablet");
    let has_meta_pair = meta_toml_p.is_file() || meta_tab_p.is_file();
    let open_toml_p = resolve_rule_file(rules_dir, "opening_standard", "toml");
    let open_tab_p = resolve_rule_file(rules_dir, "opening_standard", "tablet");
    let has_open_pair = open_toml_p.is_file() || open_tab_p.is_file();
    let body_toml_p = resolve_rule_file(rules_dir, "body_standard", "toml");
    let body_tab_p = resolve_rule_file(rules_dir, "body_standard", "tablet");
    let has_body_pair = body_toml_p.is_file() || body_tab_p.is_file();
    let audit_toml_p = resolve_rule_file(rules_dir, "audit_standard", "toml");
    let audit_tab_p = resolve_rule_file(rules_dir, "audit_standard", "tablet");
    let has_audit_pair = audit_toml_p.is_file() || audit_tab_p.is_file();
    let close_toml_p = resolve_rule_file(rules_dir, "closing_standard", "toml");
    let close_tab_p = resolve_rule_file(rules_dir, "closing_standard", "tablet");
    let has_closing_pair = close_toml_p.is_file() || close_tab_p.is_file();

    let mut read_checked = |p: &Path, is_tablet: bool| -> Option<Vec<u8>> {
        match fs::read(p) {
            Ok(bytes) => {
                if is_tablet {
                    audit_tablet_with_pair_with_rules(p, &bytes, &bootstrap, report);
                } else {
                    audit_toml_content_with_rules(p, &bytes, &bootstrap, report);
                }
                Some(bytes)
            }
            Err(e) => {
                report.push_error(p, None, format!("Failed to read rule contract: {e}"));
                None
            }
        }
    };

    let rt = read_checked(&rulers_toml_p, false);
    let rtab = read_checked(&rulers_tab_p, true);
    let pt = read_checked(&pol_toml_p, false);
    let ptab = read_checked(&pol_tab_p, true);
    let mt = if has_meta_pair {
        read_checked(&meta_toml_p, false)
    } else {
        None
    };
    let mtab = if has_meta_pair {
        read_checked(&meta_tab_p, true)
    } else {
        None
    };
    let ot = if has_open_pair {
        read_checked(&open_toml_p, false)
    } else {
        None
    };
    let otab = if has_open_pair {
        read_checked(&open_tab_p, true)
    } else {
        None
    };
    let bt = if has_body_pair {
        read_checked(&body_toml_p, false)
    } else {
        None
    };
    let btab = if has_body_pair {
        read_checked(&body_tab_p, true)
    } else {
        None
    };
    let qt = if has_audit_pair {
        read_checked(&audit_toml_p, false)
    } else {
        None
    };
    let qtab = if has_audit_pair {
        read_checked(&audit_tab_p, true)
    } else {
        None
    };
    let clt = if has_closing_pair {
        read_checked(&close_toml_p, false)
    } else {
        None
    };
    let cltab = if has_closing_pair {
        read_checked(&close_tab_p, true)
    } else {
        None
    };

    let (Some(rt), Some(rtab), Some(pt), Some(ptab)) = (rt, rtab, pt, ptab) else {
        return (bootstrap, RuleSource::BuiltinRev5);
    };
    if (has_meta_pair && (mt.is_none() || mtab.is_none()))
        || (has_open_pair && (ot.is_none() || otab.is_none()))
        || (has_body_pair && (bt.is_none() || btab.is_none()))
        || (has_audit_pair && (qt.is_none() || qtab.is_none()))
        || (has_closing_pair && (clt.is_none() || cltab.is_none()))
    {
        return (bootstrap, RuleSource::BuiltinRev5);
    }

    let mut from_toml = RuleSet::builtin_rev5();
    let mut from_tablet = RuleSet::builtin_rev5();
    if let Err(e) = parse_structural_rulers_toml(&rt, &mut from_toml)
        .and_then(|()| parse_language_policies_toml(&pt, &mut from_toml))
        .and_then(|()| {
            if let Some(ref bytes) = mt {
                parse_metadata_standard_toml(bytes, &mut from_toml)
            } else {
                Ok(())
            }
        })
        .and_then(|()| {
            if let Some(ref bytes) = ot {
                parse_opening_standard_toml(bytes, &mut from_toml)
            } else {
                Ok(())
            }
        })
        .and_then(|()| {
            if let Some(ref bytes) = bt {
                parse_body_standard_toml(bytes, &mut from_toml)
            } else {
                Ok(())
            }
        })
        .and_then(|()| {
            if let Some(ref bytes) = qt {
                parse_audit_standard_toml(bytes, &mut from_toml)
            } else {
                Ok(())
            }
        })
        .and_then(|()| {
            if let Some(ref bytes) = clt {
                parse_closing_standard_toml(bytes, &mut from_toml)
            } else {
                Ok(())
            }
        })
    {
        report.push_error(&rulers_toml_p, None, format!("TOML rule parse error: {e}"));
        return (bootstrap, RuleSource::BuiltinRev5);
    }
    if let Err(e) = parse_structural_rulers_tablet(&rtab, &mut from_tablet)
        .and_then(|()| parse_language_policies_tablet(&ptab, &mut from_tablet))
        .and_then(|()| {
            if let Some(ref bytes) = mtab {
                parse_metadata_standard_tablet(bytes, &mut from_tablet)
            } else {
                Ok(())
            }
        })
        .and_then(|()| {
            if let Some(ref bytes) = otab {
                parse_opening_standard_tablet(bytes, &mut from_tablet)
            } else {
                Ok(())
            }
        })
        .and_then(|()| {
            if let Some(ref bytes) = btab {
                parse_body_standard_tablet(bytes, &mut from_tablet)
            } else {
                Ok(())
            }
        })
        .and_then(|()| {
            if let Some(ref bytes) = qtab {
                parse_audit_standard_tablet(bytes, &mut from_tablet)
            } else {
                Ok(())
            }
        })
        .and_then(|()| {
            if let Some(ref bytes) = cltab {
                parse_closing_standard_tablet(bytes, &mut from_tablet)
            } else {
                Ok(())
            }
        })
    {
        report.push_error(&rulers_tab_p, None, format!(".tablet rule parse error: {e}"));
        return (bootstrap, RuleSource::BuiltinRev5);
    }

    if from_toml != from_tablet {
        report.push_error(
            rules_dir,
            None,
            "Rule parity mismatch: parsed .toml rule set diverges from .tablet twin",
        );
    }
    if from_toml != bootstrap {
        report.push_trace(
            "rules",
            rules_dir,
            "loaded custom .toml == .tablet parity ruleset (diverges from builtin-rev5)",
        );
    } else {
        report.push_trace(
            "rules",
            rules_dir,
            "loaded .toml == .tablet == builtin-rev5 parity=exact",
        );
    }

    (from_toml, RuleSource::DiskParity(rules_dir.to_path_buf()))
}

/// Discovers `<TRACK 7>/validator/rules` automatically when running inside `omnicode/`.
pub fn discover_default_rules_dir() -> Option<PathBuf> {
    let manifest_rel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules");
    if resolve_rule_file(&manifest_rel, "structural_rulers", "toml").is_file() {
        return Some(fs::canonicalize(&manifest_rel).unwrap_or(manifest_rel));
    }
    let cwd_rel = Path::new(
        "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/rules",
    );
    if resolve_rule_file(cwd_rel, "structural_rulers", "toml").is_file() {
        return Some(cwd_rel.to_path_buf());
    }
    None
}

/// Parses `<TRACK N>/track.toml` bytes into a [`TrackPolicy`] driving `omnicheck track`.
pub fn parse_track_policy_toml(raw: &[u8], defaults: &RuleSet) -> Result<TrackPolicy, String> {
    let mut pol = TrackPolicy::defaults_from(defaults);
    let mut active_layer_seq: Option<usize> = None;
    let mut cur_layer = TrackLayer {
        name: String::new(),
        path: String::new(),
        rank: 0,
        allowed_dependencies: Vec::new(),
    };

    for entry in parse_toml_entries(raw)? {
        let sec = entry.section.as_str();
        let key = entry.key.as_str();
        if sec == "layers" {
            if active_layer_seq != Some(entry.table_seq) {
                if active_layer_seq.is_some() && !cur_layer.path.is_empty() {
                    pol.layers.push(cur_layer.clone());
                }
                active_layer_seq = Some(entry.table_seq);
                cur_layer = TrackLayer {
                    name: String::new(),
                    path: String::new(),
                    rank: 0,
                    allowed_dependencies: Vec::new(),
                };
            }
            match key {
                "name" => cur_layer.name = expect_scalar(&entry.val, key)?.to_string(),
                "path" => cur_layer.path = expect_scalar(&entry.val, key)?.to_string(),
                "rank" => {
                    cur_layer.rank = parse_usize_field(expect_scalar(&entry.val, key)?, key)? as u8;
                }
                "allowed_dependencies" => {
                    cur_layer.allowed_dependencies = expect_list(&entry.val, key)?;
                }
                _ => {}
            }
            continue;
        }

        apply_track_policy_kv(&mut pol, sec, key, &entry.val)?;
    }
    if active_layer_seq.is_some() && !cur_layer.path.is_empty() {
        pol.layers.push(cur_layer);
    }
    Ok(pol)
}

/// Applies one decoded `(section, key, val)` tuple onto [`TrackPolicy`].
fn apply_track_policy_kv(
    pol: &mut TrackPolicy,
    sec: &str,
    key: &str,
    val: &TomlVal,
) -> Result<(), String> {
    match (sec, key) {
        ("track", "id") => pol.track_id = expect_scalar(val, key)?.to_string(),
        ("track", "cargo_manifest") => {
            pol.cargo_manifest = expect_scalar(val, key)?.to_string();
        }
        ("track", "primary_doc") => {
            pol.primary_doc = expect_scalar(val, key)?.to_string();
        }
        ("track", "python_allowed") => {
            pol.python_allowed = parse_bool_field(expect_scalar(val, key)?, key)?;
        }
        ("track", "fallback_tier") => {
            pol.fallback_tier = expect_scalar(val, key)?.to_string();
        }
        ("toolchains", "c_standards") => {
            pol.c_standards = expect_list(val, key)?;
        }
        ("toolchains", "cpp_compat_standards") => {
            pol.cpp_standards = expect_list(val, key)?;
        }
        ("toolchains", "header_dirs") => {
            pol.header_dirs = expect_list(val, key)?;
            pol.has_explicit_header_dirs = true;
        }
        ("filesystem", "data_dirs") => {
            pol.data_dirs = expect_list(val, key)?;
        }
        ("filesystem", "required_surfaces") | ("contracts", "required_surfaces") => {
            pol.required_surfaces = expect_list(val, key)?;
        }
        ("include_house", "expected_floors") => {
            pol.expected_floors = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("include_house", "expected_headers") => {
            pol.expected_headers = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("include_house", "limb_mask_pass1") | ("include_house", "limb_masks.pass1") => {
            pol.limb_mask_pass1 = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("include_house", "limb_mask_all") | ("include_house", "limb_masks.all") => {
            pol.limb_mask_all = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("include_house", "readers_mask_all") | ("include_house", "limb_masks.readers") => {
            pol.readers_mask_all = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("contracts", "expected_schema_pairs") => {
            pol.expected_schema_pairs = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("contracts", "expected_config_valves") => {
            pol.expected_config_valves = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("contracts", "expected_error_codes") => {
            pol.expected_error_codes = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("contracts", "expected_asm_consts") => {
            pol.expected_asm_consts = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("contracts", "expected_ctest_probes") => {
            pol.expected_ctest_probes = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("cmake_house", "expected_modules") => {
            pol.expected_cmake_modules = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("audit.invariants", "structural_banner_cols") => {
            pol.banner_cols = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("audit.invariants", "max_line_cols") => {
            pol.max_line_cols = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("audit.invariants", "max_external_rust_deps") => {
            pol.max_external_deps = parse_usize_field(expect_scalar(val, key)?, key)?;
        }
        ("audit.invariants", "require_5block") => {
            pol.require_5block = parse_bool_field(expect_scalar(val, key)?, key)?;
        }
        ("audit.invariants", "ascii_only") => {
            pol.ascii_only = parse_bool_field(expect_scalar(val, key)?, key)?;
        }
        _ => {}
    }
    Ok(())
}

/// Returns `true` if `s` contains `op` prior to any string quote or array bracket.
fn has_top_level_op(s: &str, op: &str) -> bool {
    let prefix_end = s.find(['"', '[']).unwrap_or(s.len());
    s[..prefix_end].contains(op)
}

/// Strips leading uppercase `<SHAPE>` tags and balanced outer containers
/// (`[...]`, `<...>`, `{...}`).
fn unwrap_frame_container(raw: &str) -> &str {
    let mut s = raw.trim();
    loop {
        if let Some(gt) = s.strip_prefix('<').and_then(|rest| rest.find('>')) {
            let tag = &s[1..=gt];
            let after = s[gt + 2..].trim_start();
            let is_shape_tag = !tag.is_empty()
                && tag
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
            if is_shape_tag && !after.is_empty() {
                s = after;
                continue;
            }
        }
        let next = if let Some(inner) = s.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
            let trimmed = inner.trim();
            if trimmed.contains(":=") || trimmed.contains("=>") {
                trimmed
            } else {
                break;
            }
        } else if let Some(inner) = s.strip_prefix('<').and_then(|t| t.strip_suffix('>')) {
            inner.trim()
        } else if let Some(inner) = s.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
            inner.trim()
        } else {
            break;
        };
        s = next;
    }
    s
}

/// Splits a `.frame` statement outside quotes, inner arrays, and inline braces on `::` and `&!`.
fn split_frame_clauses(stmt: &str) -> Vec<String> {
    let unwrapped = unwrap_frame_container(stmt);
    let bytes = unwrapped.as_bytes();
    let mut out = Vec::new();
    let mut in_dquote = false;
    let mut in_squote = false;
    let mut depth = 0usize;
    let mut brace_depth = 0usize;
    let mut start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' && !in_squote && (i == 0 || bytes[i - 1] != b'\\') {
            in_dquote = !in_dquote;
            i += 1;
            continue;
        }
        if b == b'\'' && !in_dquote {
            in_squote = !in_squote;
            i += 1;
            continue;
        }
        if !in_dquote && !in_squote {
            if b == b'[' {
                depth += 1;
            } else if b == b']' && depth > 0 {
                depth -= 1;
            } else if b == b'{' {
                brace_depth += 1;
            } else if b == b'}' && brace_depth > 0 {
                brace_depth -= 1;
            } else if depth == 0 && brace_depth == 0 && i + 1 < bytes.len() {
                let pair = &bytes[i..i + 2];
                if pair == b"::" || pair == b"&!" {
                    let seg = unwrap_frame_container(&unwrapped[start..i]);
                    if !seg.is_empty() {
                        out.push(seg.to_string());
                    }
                    i += 2;
                    start = i;
                    continue;
                }
            }
        }
        i += 1;
    }
    let tail = unwrap_frame_container(&unwrapped[start..]);
    if !tail.is_empty() {
        out.push(tail.to_string());
    }
    out
}

/// Returns `true` when `body` begins a new `.frame` binding or composite shape row.
fn starts_new_frame_stmt(body: &str) -> bool {
    let unwrapped = unwrap_frame_container(body);
    let stripped = unwrapped.trim_start_matches(['[', '<', '{', ' ']);
    has_top_level_op(stripped, ":=")
        || has_top_level_op(stripped, "=>")
        || has_top_level_op(stripped, "=:")
}

/// Finds index of matching `]` outside quoted strings inside a `[...]` slice.
fn find_closing_bracket(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut in_dquote = false;
    let mut in_squote = false;
    let mut depth = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' && !in_squote && (i == 0 || bytes[i - 1] != b'\\') {
            in_dquote = !in_dquote;
        } else if bytes[i] == b'\'' && !in_dquote {
            in_squote = !in_squote;
        } else if !in_dquote && !in_squote {
            if bytes[i] == b'[' {
                depth += 1;
            } else if bytes[i] == b']' && depth > 0 {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
        }
        i += 1;
    }
    None
}

/// Extracts scalar or string-list RHS from a `.frame` `:=` statement, stripping
/// trailing unquoted `( ... )` or `< ... >` aside annotations.
fn parse_frame_value(raw_rhs: &str) -> Result<TomlVal, String> {
    let t = raw_rhs.trim();
    if let Some(rest) = t.strip_prefix('"') {
        let bytes = rest.as_bytes();
        let mut i = 0usize;
        while i < bytes.len() {
            if bytes[i] == b'"' && (i == 0 || bytes[i - 1] != b'\\') {
                return Ok(TomlVal::Scalar(rest[..i].to_string()));
            }
            i += 1;
        }
        return Err("Unterminated string literal inside track.frame".to_string());
    }
    if let Some(rest) = t.strip_prefix('\'') {
        if let Some(end) = rest.find('\'') {
            return Ok(TomlVal::Scalar(rest[..end].to_string()));
        }
        return Err("Unterminated literal string inside track.frame".to_string());
    }
    if t.starts_with('[') {
        let end = find_closing_bracket(t)
            .ok_or_else(|| "Unterminated array literal inside track.frame".to_string())?;
        return Ok(TomlVal::List(parse_toml_string_array(&t[..=end])?));
    }
    let scalar = t
        .split(|c: char| c.is_whitespace() || c == '(' || c == '<' || c == '|' || c == '}')
        .next()
        .unwrap_or("");
    Ok(TomlVal::Scalar(scalar.to_string()))
}

/// Parses one `[rank] name <--[!] [ deps... ] ( path: "..." )` row from `track.frame`.
fn parse_frame_layer_row(row: &str) -> Result<TrackLayer, String> {
    let rank_end = row
        .find(']')
        .ok_or_else(|| format!("Malformed layer rank in track.frame: '{row}'"))?;
    let rank = parse_usize_field(&row[1..rank_end], "rank")? as u8;
    let rest = row[rank_end + 1..].trim();
    let (name_raw, rhs) = rest
        .split_once("<--")
        .ok_or_else(|| format!("Missing '<--' flow arrow in layer row: '{row}'"))?;
    let rhs_t = rhs.strip_prefix('!').unwrap_or(rhs).trim();
    let arr_end = find_closing_bracket(rhs_t)
        .ok_or_else(|| format!("Malformed layer dependency list in track.frame: '{row}'"))?;
    let allowed_dependencies = parse_toml_string_array(&rhs_t[..=arr_end])?;
    let after = &rhs_t[arr_end + 1..];
    let path_rhs = if let Some(p_idx) = after.find("path:") {
        after[p_idx + "path:".len()..].trim()
    } else if let Some(p_idx) = after.find("path :=") {
        after[p_idx + "path :=".len()..].trim()
    } else {
        return Err(format!("Missing '( path: \"...\" )' in layer row: '{row}'"));
    };
    let path = match parse_frame_value(path_rhs)? {
        TomlVal::Scalar(s) => s,
        TomlVal::List(_) => return Err(format!("Expected scalar path in layer row: '{row}'")),
    };
    Ok(TrackLayer {
        name: name_raw.trim().to_string(),
        path,
        rank,
        allowed_dependencies,
    })
}

/// Flushes a folded `.frame` logical statement into `pol`, supporting shaped `::`/`&!` cells.
fn flush_frame_statement(pol: &mut TrackPolicy, sec: &str, stmt: &str) -> Result<(), String> {
    let s = stmt.trim();
    if s.is_empty() {
        return Ok(());
    }
    if sec == "layers" && s.starts_with('[') {
        pol.layers.push(parse_frame_layer_row(s)?);
        return Ok(());
    }
    if !s.contains(":=") && s.contains("=:") {
        return Ok(());
    }
    for clause in split_frame_clauses(s) {
        let c = unwrap_frame_container(&clause);
        if let Some((lhs, rhs)) = c.split_once(":=")
            && has_top_level_op(c, ":=")
        {
            let key = lhs.trim();
            if !key.starts_with('@') {
                let trimmed_rhs = rhs.trim();
                if let Some(after_open) = trimmed_rhs.strip_prefix('{')
                    && let Some(close_idx) = after_open.rfind('}')
                {
                    let inner = &after_open[..close_idx];
                    for pair in split_top_level_inline_pairs(inner) {
                        let sub = pair.trim();
                        if let Some((subk, subv)) =
                            sub.split_once(":=").or_else(|| sub.split_once('='))
                        {
                            let dotted = format!("{key}.{}", subk.trim());
                            let val = parse_frame_value(subv)?;
                            apply_track_policy_kv(pol, sec, &dotted, &val)?;
                        }
                    }
                } else {
                    let val = parse_frame_value(trimmed_rhs)?;
                    apply_track_policy_kv(pol, sec, key, &val)?;
                }
            }
        }
    }
    Ok(())
}

/// Parses `<TRACK N>/track.frame` bytes into a [`TrackPolicy`] matching `track.toml`.
pub fn parse_track_policy_frame(raw: &[u8], defaults: &RuleSet) -> Result<TrackPolicy, String> {
    let text = std::str::from_utf8(raw).map_err(|e| format!("Invalid UTF-8 track.frame: {e}"))?;
    let mut pol = TrackPolicy::defaults_from(defaults);
    let mut section = String::new();
    let mut pending = String::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("+==[") {
            flush_frame_statement(&mut pol, &section, &pending)?;
            pending.clear();
            if let Some(end) = rest.find(']') {
                section = rest[..end].trim().to_string();
            }
            continue;
        }
        if trimmed.starts_with("+==")
            || trimmed.starts_with("+--")
            || trimmed.starts_with("||")
            || trimmed.starts_with("| BLOCK ")
        {
            flush_frame_statement(&mut pol, &section, &pending)?;
            pending.clear();
            continue;
        }
        let room_slice = if crate::core::is_supported_vault_width(line.len(), defaults.vault_cols) {
            let p = crate::core::vault_pillar_idx_for_width(line.len());
            let r = crate::core::vault_room_right_idx_for_width(line.len());
            if line.as_bytes().get(p..p + 2) == Some(b"||") {
                line[..=r]
                    .trim_end()
                    .strip_suffix('|')
                    .unwrap_or(&line[..r])
                    .trim()
            } else {
                line.trim()
            }
        } else {
            trimmed
        };
        let body = room_slice.strip_prefix('|').unwrap_or(room_slice).trim();
        if body.is_empty() {
            continue;
        }
        let starts_new = if section == "layers" {
            body.starts_with('[')
                || has_top_level_op(body.trim_start_matches(['<', '{', ' ']), "=:")
        } else {
            starts_new_frame_stmt(body)
        };
        if starts_new {
            flush_frame_statement(&mut pol, &section, &pending)?;
            pending = body.to_string();
        } else if !pending.is_empty() {
            pending.push(' ');
            pending.push_str(body);
        }
    }
    flush_frame_statement(&mut pol, &section, &pending)?;
    Ok(pol)
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Internal Rules Engine Self-Audit & Four-Section Ontological Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Pure In-Memory Rules Self-Audit Probe
// -----------------------------------------------------------------------------

/// Executes O(1) pure in-memory checks on `RuleSet::builtin_rev5()` geometry,
/// verdict tokens, and multi-line TOML + `.tablet` key-value extractors.
///
/// # Errors
/// Returns a static diagnostic reason if default rulers or parsers drift.
pub fn rules_self_audit() -> Result<(), &'static str> {
    let base = RuleSet::builtin_rev5();
    if base.banner_cols != 80
        || base.max_line_cols != 100
        || base.tablet_vault_cols != 100
        || base.tablet_pillar_col != 77
        || base.vault_cols != 143
        || base.vault_inner_cols != 123
        || base.vault_gutter_cols != 20
        || base.vault_center_col != 72
        || base.lucas_inner_cols != 121
        || base.all_standard_metadata_tags().len() != 24
        || base.required_blocks.len() != 5
        || base.cpp_standards.len() != 3
        || base.polyglot_cpp_standards.len() != 5
        || base.c_ast_doc_markers.len() != 3
        || !base.c_forbid_framed_line_doc
        || !base.open_require_room_doc
        || !base.open_allow_subrooms
        || base.open_posture_keys.len() != 24
        || base.open_toml_subclasses.len() != 6
        || base.open_cargo_subclasses.len() != 2
        || base.open_slate_classes.len() != 1
        || base.open_slate_subclasses.len() != 3
        || base.open_cmake_classes.len() != 3
        || base.meta_c_archetypes.len() != 26
        || base.meta_c_qualifiers.len() != 6
        || base.open_c_classes.len() != 10
        || base.c_subclasses.len() != 9
        || base.body_archetypes.len() != 13
        || base.audit_c_archetypes.len() != 15
        || base.audit_domain_tags.len() != 32
        || base.closing_c_archetypes.len() != 8
        || base.closing_c_roles.len() != 12
        || base.closing_c_lifecycles.len() != 6
        || base.open_makefile_classes.len() != 3
        || base.makefile_subclasses.len() != 2
        || base.body_toml_subclasses.len() != 6
        || base.body_cargo_subclasses.len() != 2
        || base.body_slate_classes.len() != 1
        || base.body_slate_subclasses.len() != 3
        || base.body_cmake_classes.len() != 3
        || base.body_c_classes.len() != 10
        || base.body_rust_classes.len() != 3
        || base.body_go_classes.len() != 2
        || base.body_makefile_classes.len() != 3
        || base.body_contract_keys.len() != 30
        || base.audit_toml_subclasses.len() != 6
        || base.audit_cargo_subclasses.len() != 2
        || base.audit_slate_classes.len() != 1
        || base.audit_slate_subclasses.len() != 3
        || base.audit_c_classes.len() != 10
        || base.audit_makefile_classes.len() != 3
        || base.audit_contract_keys.len() != 32
        || base.closing_toml_subclasses.len() != 6
        || base.closing_cargo_subclasses.len() != 2
        || base.closing_slate_classes.len() != 1
        || base.closing_slate_subclasses.len() != 3
        || base.closing_c_classes.len() != 10
        || base.closing_makefile_classes.len() != 3
        || base.closing_contract_keys.len() != 30
    {
        return Err("rules self-audit failed: builtin_rev5 ruler bounds drifted");
    }

    let meta_toml = concat!(
        "[conformance_tiers]\ntier_standard = \"+1:STANDARD\"\ntier_minimal = \"0:MINIMAL\"\n",
        "tier_outdated = \"-1:OUTDATED\"\ntier_failed = \"NULL:ERROR\"\n",
        "[metadata_pass_minimum]\nallow_minimal_skeleton = true\nminimal_max_tags = 6\n",
        "[metadata_full_standard]\nrequire_third_key = true\nrequire_index_m0 = true\n",
        "m7_seal_tags = [\"scripture_kjv\", \"scripture_web\", \"principle\", \"scripture_seal\"]\n"
    );
    let mut meta_out = RuleSet::builtin_rev5();
    meta_out.meta_tier_standard.clear();
    meta_out.meta_tier_minimal.clear();
    meta_out.meta_tier_outdated.clear();
    meta_out.meta_tier_failed.clear();
    meta_out.meta_require_index_m0 = false;
    meta_out.meta_m7_seal_tags.clear();
    if parse_metadata_standard_toml(meta_toml.as_bytes(), &mut meta_out).is_err()
        || meta_out.meta_tier_standard != "+1:STANDARD"
        || meta_out.meta_tier_minimal != "0:MINIMAL"
        || meta_out.meta_tier_outdated != "-1:OUTDATED"
        || meta_out.meta_tier_failed != "NULL:ERROR"
        || !meta_out.meta_require_index_m0
        || meta_out.meta_m7_seal_tags.len() != 4
        || meta_out.all_standard_metadata_tags().len() != 24
    {
        return Err("rules self-audit failed: metadata_standard.toml parse drifted");
    }

    let open_toml = concat!(
        "[opening_tiers]\nopen_tier_standard = \"+1:STANDARD\"\n",
        "open_tier_minimal = \"0:MINIMAL\"\nopen_tier_outdated = \"-1:OUTDATED\"\n",
        "open_tier_failed = \"NULL:ERROR\"\n",
        "[opening_pass_minimum]\nopen_allow_minimal_skeleton = true\n",
        "[opening_full_standard]\nopen_require_index_o0 = true\nopen_require_room_doc = true\n\
         open_allow_subrooms = true\n",
        "open_standard_chambers = [\"O.1\", \"O.2\"]\n",
        "open_toml_classes = [\"toml_opening\", \"cargo_opening\"]\n",
        "open_cmake_classes = [\"cmake_orchestrator\", \"cmake_module\"]\n",
        "open_c_classes = [\"c_header\", \"c_sub_orchestrator\", \"c_unit\", \"c_probe\"]\n"
    );
    let mut open_out = RuleSet::builtin_rev5();
    open_out.open_tier_standard.clear();
    open_out.open_tier_minimal.clear();
    open_out.open_tier_outdated.clear();
    open_out.open_tier_failed.clear();
    open_out.open_require_index_o0 = false;
    open_out.open_require_room_doc = false;
    open_out.open_allow_subrooms = false;
    open_out.open_standard_chambers.clear();
    open_out.open_toml_classes.clear();
    open_out.open_cmake_classes.clear();
    open_out.open_c_classes.clear();
    if parse_opening_standard_toml(open_toml.as_bytes(), &mut open_out).is_err()
        || open_out.open_tier_standard != "+1:STANDARD"
        || open_out.open_tier_minimal != "0:MINIMAL"
        || open_out.open_tier_outdated != "-1:OUTDATED"
        || open_out.open_tier_failed != "NULL:ERROR"
        || !open_out.open_require_index_o0
        || !open_out.open_require_room_doc
        || !open_out.open_allow_subrooms
        || open_out.open_standard_chambers.len() != 2
        || open_out.open_toml_classes.len() != 2
        || open_out.open_cmake_classes.len() != 2
        || open_out.open_c_classes.len() != 4
    {
        return Err("rules self-audit failed: opening_standard.toml parse drifted");
    }

    let body_toml = concat!(
        "[body_tiers]\nbody_tier_standard = \"+1:STANDARD\"\nbody_tier_minimal = \"0:MINIMAL\"\n",
        "body_tier_outdated = \"-1:OUTDATED\"\nbody_tier_failed = \"NULL:ERROR\"\n",
        "[body_full_standard]\n\
         body_require_colocated_doc = true\n\
         body_require_subsections = true\n",
        "body_archetypes = [\"operational\", \"protocol_prelude\"]\n",
        "body_toml_classes = [\"toml_body\", \"cargo_body\"]\n",
        "body_contract_keys = [\"class\", \"archetype\", \"bins\"]\n"
    );
    let mut body_out = RuleSet::builtin_rev5();
    body_out.body_tier_standard.clear();
    body_out.body_tier_minimal.clear();
    body_out.body_tier_outdated.clear();
    body_out.body_tier_failed.clear();
    body_out.body_require_colocated_doc = false;
    body_out.body_require_subsections = false;
    body_out.body_archetypes.clear();
    body_out.body_toml_classes.clear();
    body_out.body_contract_keys.clear();
    if parse_body_standard_toml(body_toml.as_bytes(), &mut body_out).is_err()
        || body_out.body_tier_standard != "+1:STANDARD"
        || body_out.body_tier_minimal != "0:MINIMAL"
        || body_out.body_tier_outdated != "-1:OUTDATED"
        || body_out.body_tier_failed != "NULL:ERROR"
        || !body_out.body_require_colocated_doc
        || !body_out.body_require_subsections
        || body_out.body_archetypes.len() != 2
        || body_out.body_toml_classes.len() != 2
        || body_out.body_contract_keys.len() != 3
    {
        return Err("rules self-audit failed: body_standard.toml parse drifted");
    }

    let audit_toml = concat!(
        "[audit_tiers]\naudit_tier_standard = \"+1:STANDARD\"\n",
        "audit_tier_minimal = \"0:MINIMAL\"\naudit_tier_outdated = \"-1:OUTDATED\"\n",
        "audit_tier_failed = \"NULL:ERROR\"\n",
        "[audit_pass_minimum]\naudit_allow_minimal_skeleton = true\n",
        "[audit_full_standard]\naudit_room_classes = [\"VERIFY\", \"VALIDATE\"]\n",
        "audit_flow_markers = [\"AUDIT\", \"CLOSING\", \"T4\"]\n",
        "audit_toml_classes = [\"toml_audit\", \"cargo_audit\"]\n",
        "audit_cmake_classes = [\"cmake_orchestrator\", \"cmake_module\"]\n",
        "audit_c_classes = [\"c_header\", \"c_sub_orchestrator\", \"c_unit\", \"c_probe\", ",
        "\"cpp_header\", \"cpp_sub_orchestrator\", \"cpp_unit\", \"cpp_probe\"]\n",
        "audit_rust_classes = [\"rust_lib\", \"rust_mod\", \"rust_bin\"]\n",
        "audit_go_classes = [\"go_pkg\", \"go_main\"]\n",
        "audit_domain_tags = [\"prelude\", \"scan\"]\n",
        "audit_proof_sections = [\"always_pass\", \"never_fail\", \"assertions\", \"emergence\"]\n",
        "audit_signal_states = [\"CLEAR:+1\", \"CATCH:0\", \"THROW:-1\", \"TRIPWIRE:NULL\"]\n",
        "audit_contract_keys = [\"class\", \"archetype\", \"dar_table\", \"proof_sheet\"]\n"
    );
    let mut audit_out = RuleSet::builtin_rev5();
    audit_out.audit_tier_standard.clear();
    audit_out.audit_tier_minimal.clear();
    audit_out.audit_tier_outdated.clear();
    audit_out.audit_tier_failed.clear();
    audit_out.audit_room_classes.clear();
    audit_out.audit_flow_markers.clear();
    audit_out.audit_toml_classes.clear();
    audit_out.audit_cmake_classes.clear();
    audit_out.audit_c_classes.clear();
    audit_out.audit_rust_classes.clear();
    audit_out.audit_go_classes.clear();
    audit_out.audit_domain_tags.clear();
    audit_out.audit_proof_sections.clear();
    audit_out.audit_signal_states.clear();
    audit_out.audit_contract_keys.clear();
    if parse_audit_standard_toml(audit_toml.as_bytes(), &mut audit_out).is_err()
        || audit_out.audit_tier_standard != "+1:STANDARD"
        || audit_out.audit_tier_minimal != "0:MINIMAL"
        || audit_out.audit_tier_outdated != "-1:OUTDATED"
        || audit_out.audit_tier_failed != "NULL:ERROR"
        || audit_out.audit_room_classes.len() != 2
        || audit_out.audit_flow_markers.len() != 3
        || audit_out.audit_toml_classes.len() != 2
        || audit_out.audit_cmake_classes.len() != 2
        || audit_out.audit_c_classes.len() != 8
        || audit_out.audit_rust_classes.len() != 3
        || audit_out.audit_go_classes.len() != 2
        || audit_out.audit_domain_tags.len() != 2
        || audit_out.audit_proof_sections.len() != 4
        || audit_out.audit_signal_states.len() != 4
        || audit_out.audit_contract_keys.len() != 4
    {
        return Err("rules self-audit failed: audit_standard.toml parse drifted");
    }

    let close_toml = concat!(
        "[closing_tiers]\nclosing_tier_standard = \"+1:STANDARD\"\n",
        "closing_tier_minimal = \"0:MINIMAL\"\nclosing_tier_outdated = \"-1:OUTDATED\"\n",
        "closing_tier_failed = \"NULL:ERROR\"\n",
        "[closing_pass_minimum]\nclosing_allow_minimal_skeleton = true\n",
        "[closing_full_standard]\nclosing_flow_markers = [\"AUDIT\", \"CLOSING\", \"T4\"]\n"
    );
    let mut close_out = RuleSet::builtin_rev5();
    close_out.closing_tier_standard.clear();
    close_out.closing_tier_minimal.clear();
    close_out.closing_tier_outdated.clear();
    close_out.closing_tier_failed.clear();
    close_out.closing_allow_minimal_skeleton = false;
    close_out.closing_flow_markers.clear();
    if parse_closing_standard_toml(close_toml.as_bytes(), &mut close_out).is_err()
        || close_out.closing_tier_standard != "+1:STANDARD"
        || close_out.closing_tier_minimal != "0:MINIMAL"
        || close_out.closing_tier_outdated != "-1:OUTDATED"
        || close_out.closing_tier_failed != "NULL:ERROR"
        || !close_out.closing_allow_minimal_skeleton
        || close_out.closing_flow_markers.len() != 3
    {
        return Err("rules self-audit failed: closing_standard.toml parse drifted");
    }

    let sample_toml = concat!(
        "[rulers]\nbanner_cols = 80\n",
        "[envelopes]\nrequired_blocks = [\n  \"BLOCK 1:\",\n  \"BLOCK 2:\",\n]\n"
    );
    let mut parsed = RuleSet::builtin_rev5();
    if parse_structural_rulers_toml(sample_toml.as_bytes(), &mut parsed).is_err()
        || parsed.required_blocks.len() != 2
    {
        return Err("rules self-audit failed: multi-line TOML array parse drifted");
    }

    let tab_row = "| | banner_cols : 80                                                      \
                   | | rev5 ruler           |\n";
    let mut from_tab = RuleSet::builtin_rev5();
    from_tab.banner_cols = 0;
    if parse_structural_rulers_tablet(tab_row.as_bytes(), &mut from_tab).is_err()
        || from_tab.banner_cols != 80
    {
        return Err("rules self-audit failed: .tablet KV extraction drifted");
    }

    let sample_frame = concat!(
        "+==[ track ]===================================================================+\n",
        "|   id             := \"probe\"\n",
        "|   python_allowed := false\n",
        "+==[ layers ]==================================================================+\n",
        "|   [0] data <-- [] ( path: \"data\" )\n",
    );
    let Ok(fpol) = parse_track_policy_frame(sample_frame.as_bytes(), &base) else {
        return Err("rules self-audit failed: .frame TrackPolicy extraction drifted");
    };
    if fpol.track_id != "probe" || fpol.layers.len() != 1 {
        return Err("rules self-audit failed: .frame TrackPolicy fields drifted");
    }

    if base.adoc_max_line_cols != 100
        || base.adoc_border_style != "open"
        || base.adoc_ceiling_cols != 100
        || !base.adoc_allow_closed_legacy
    {
        return Err("rules self-audit failed: adoc_policy defaults drifted");
    }

    if base.md_max_line_cols != 100
        || base.md_border_style != "html_comment_open"
        || base.md_ceiling_cols != 100
        || !base.md_allow_80_col_legacy
    {
        return Err("rules self-audit failed: md_policy defaults drifted");
    }

    let md_toml = concat!(
        "[md_policy]\nmd_max_line_cols = 100\nmd_border_style = \"html_comment_open\"\n",
        "md_ceiling_cols = 100\nmd_allow_80_col_legacy = true\n"
    );
    let mut md_out = RuleSet::builtin_rev5();
    md_out.md_max_line_cols = 0;
    md_out.md_border_style.clear();
    md_out.md_ceiling_cols = 0;
    md_out.md_allow_80_col_legacy = false;
    if parse_language_policies_toml(md_toml.as_bytes(), &mut md_out).is_err()
        || md_out.md_max_line_cols != 100
        || md_out.md_border_style != "html_comment_open"
        || md_out.md_ceiling_cols != 100
        || !md_out.md_allow_80_col_legacy
    {
        return Err("rules self-audit failed: md_policy TOML parse drifted");
    }

    let md_tab = concat!(
        "| | md_max_line_cols : 100                                               ",
        " | | [B.9] |\n",
        "| | md_border_style : html_comment_open                                  ",
        " | | [B.9] |\n",
        "| | md_ceiling_cols : 100                                                ",
        " | | [B.9] |\n",
        "| | md_allow_80_col_legacy : true                                        ",
        " | | [B.9] |\n"
    );
    let mut md_tab_out = RuleSet::builtin_rev5();
    md_tab_out.md_max_line_cols = 0;
    md_tab_out.md_border_style.clear();
    md_tab_out.md_ceiling_cols = 0;
    md_tab_out.md_allow_80_col_legacy = false;
    if parse_language_policies_tablet(md_tab.as_bytes(), &mut md_tab_out).is_err()
        || md_tab_out.md_max_line_cols != 100
        || md_tab_out.md_border_style != "html_comment_open"
        || md_tab_out.md_ceiling_cols != 100
        || !md_tab_out.md_allow_80_col_legacy
    {
        return Err("rules self-audit failed: md_policy tablet parse drifted");
    }

    let go_toml = concat!(
        "[go_policy]\ngo_min_version = \"1.26\"\ngo_doc_prefixes = [\"//\"]\n",
        "go_max_external_deps = 0\ngo_forbid_cgo = true\n"
    );
    let mut go_out = RuleSet::builtin_rev5();
    go_out.go_min_version.clear();
    go_out.go_doc_prefixes.clear();
    go_out.go_max_external_deps = 9;
    go_out.go_forbid_cgo = false;
    if parse_language_policies_toml(go_toml.as_bytes(), &mut go_out).is_err()
        || go_out.go_min_version != "1.26"
        || go_out.go_doc_prefixes != vec!["//"]
        || go_out.go_max_external_deps != 0
        || !go_out.go_forbid_cgo
    {
        return Err("rules self-audit failed: go_policy parse drifted");
    }

    let toml_pol = concat!(
        "[toml_policy]\ntoml_block1_comment_only = true\ntoml_enforce_x_hemisphere_parity = true\n",
        "toml_schema_parity_keys = [\"id\", \"version\"]\ntoml_cargo_version_prefix_match = true\n"
    );
    let mut toml_out = RuleSet::builtin_rev5();
    toml_out.toml_block1_comment_only = false;
    toml_out.toml_enforce_x_hemisphere_parity = false;
    toml_out.toml_schema_parity_keys.clear();
    toml_out.toml_cargo_version_prefix_match = false;
    if parse_language_policies_toml(toml_pol.as_bytes(), &mut toml_out).is_err()
        || !toml_out.toml_block1_comment_only
        || !toml_out.toml_enforce_x_hemisphere_parity
        || toml_out.toml_schema_parity_keys.len() != 2
        || !toml_out.toml_cargo_version_prefix_match
    {
        return Err("rules self-audit failed: toml_policy parse drifted");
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
    use crate::core::T4Verdict;

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Nominal Golden Path & Disk Parity)
    // -------------------------------------------------------------------------

    #[test]
    fn test_rules_sec1_always_pass_default_disk_rules_parity() {
        let dir = discover_default_rules_dir().expect("default validator/rules dir must exist");
        let mut r = CheckReport::default();
        let (loaded, source) = load_ruleset_from_dir(&dir, &mut r);
        assert_eq!(r.verdict(), T4Verdict::Proceed, "issues: {:?}", r.issues);
        assert_eq!(loaded, RuleSet::builtin_rev5());
        assert!(matches!(source, RuleSource::DiskParity(_)));
        assert!(!r.traces.is_empty());
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Fault Inversion & Missing Rules Fallback)
    // -------------------------------------------------------------------------

    #[test]
    fn test_rules_sec2_never_fail_missing_dir_reports_error_gracefully() {
        let mut r = CheckReport::default();
        let (loaded, source) = load_ruleset_from_dir(Path::new("/nonexistent/rules"), &mut r);
        assert_eq!(source, RuleSource::BuiltinRev5);
        assert_eq!(loaded, RuleSet::builtin_rev5());
        assert_eq!(r.verdict(), T4Verdict::Rollback);
        assert_eq!(r.error_count(), 4);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Quote-Aware TOML, Frame & TrackPolicy Extraction)
    // -------------------------------------------------------------------------

    #[test]
    fn test_rules_sec3_invariants_parses_track_policy_toml_and_frame_parity() {
        let base = RuleSet::builtin_rev5();
        let raw = concat!(
            "[track]\nid = \"track_7\"\ncargo_manifest = \"validator/omnicheck/Cargo.toml\"\n",
            "python_allowed = false\n[toolchains]\nc_standards = [\"c11\", \"c23\"]\n",
            "header_dirs = []\n[filesystem]\ndata_dirs = [\"validator/rules\"]\n",
            "[[layers]]\nname = \"rules\"\nrank = 0\npath = \"validator/rules\"\n",
            "[[layers]]\nname = \"validator\"\nrank = 1\npath = \"validator/omnicheck/src\"\n",
            "[[layers]]\nnote = \"# hash inside string stays intact\"\n",
            "[audit.invariants]\nmax_line_cols = 96\n"
        );
        let pol = parse_track_policy_toml(raw.as_bytes(), &base).expect("policy parse");
        assert_eq!(pol.track_id, "track_7");
        assert_eq!(pol.cargo_manifest, "validator/omnicheck/Cargo.toml");
        assert_eq!(pol.data_dirs, vec!["validator/rules"]);
        assert!(pol.has_explicit_header_dirs);
        assert!(pol.header_dirs.is_empty());
        assert_eq!(pol.layers.len(), 2);
        let eff = pol.effective_ruleset(&base);
        assert_eq!(eff.max_line_cols, 96);
        assert_eq!(eff.c_standards, vec!["c11", "c23"]);

        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let t7_dir = manifest_dir.join("../..");
        let t7_toml = std::fs::read(t7_dir.join("track.toml")).expect("read track 7 toml");
        let t7_frame = std::fs::read(t7_dir.join("track.frame")).expect("read track 7 frame");
        assert_eq!(
            parse_track_policy_toml(&t7_toml, &base),
            parse_track_policy_frame(&t7_frame, &base)
        );
    }

    #[test]
    fn test_rules_sec3_shaped_frame_parity_with_toml() {
        let base = RuleSet::builtin_rev5();
        let toml_raw = concat!(
            "[track]\nid = \"track_0\"\nnumber = 0\npython_allowed = false\n",
            "cargo_manifest = \"Cargo.toml\"\n",
            "[toolchains]\nc_standards = [\"c99\", \"c23\"]\nheader_dirs = [\"include\"]\n",
            "[elasticity]\nclock_hz_min = 1\nclock_hz_ideal = 60\nclock_hz_max = 240\n",
            "[filesystem]\ndata_dirs = [\"data\", \"config\"]\n",
            "[[layers]]\nname = \"data\"\nrank = 0\nallowed_dependencies = []\npath = \"data\"\n",
            "[[layers]]\nname = \"include\"\nrank = 1\n",
            "allowed_dependencies = [\"data\"]\npath = \"include\"\n",
            "[audit.invariants]\nmax_line_cols = 100\n"
        );
        let frame_raw = concat!(
            "+==[ track ]==+\n",
            "|   <HOUSE> [ id := \"track_0\" :: number := 0 ]\n",
            "|   cargo_manifest := \"Cargo.toml\"\n",
            "|   &! < python_allowed := false >\n",
            "+==[ toolchains ]==+\n",
            "|   [ c_standards := [ \"c99\", \"c23\" ] :: header_dirs := [ \"include\" ] ]\n",
            "+==[ elasticity ]==+\n",
            "|   { clock_hz_band } =: [ 1 ] |! [ 60 ] |! [ 240 ]\n",
            "+==[ filesystem ]==+\n",
            "|   data_dirs := [ \"data\", \"config\" ]\n",
            "+==[ layers ]==+\n",
            "|   [0] data <--! [] ( path: \"data\" )\n",
            "|   [1] include <--! [ \"data\" ] :: path := \"include\"\n",
            "+==[ audit.invariants ]==+\n",
            "|   max_line_cols := 100\n"
        );
        assert_eq!(
            parse_track_policy_toml(toml_raw.as_bytes(), &base),
            parse_track_policy_frame(frame_raw.as_bytes(), &base)
        );

        let toml_v02 = concat!(
            "[track]\nid = 'track_0'\nfallback_tier = 'TIER_MIN'\npython_allowed = false\n",
            "[include_house]\nexpected_floors = 7\nexpected_headers = 103\n",
            "limb_masks = { pass1 = 0x003F, all = 0xFFFF, readers = 0x0001_FFFF }\n",
            "[contracts]\nrequired_surfaces = ['track.toml', 'track.frame']\n",
            "expected_schema_pairs = 40\nexpected_config_valves = 307\n",
            "expected_error_codes = 599\nexpected_asm_consts = 142\nexpected_ctest_probes = 117\n",
            "[cmake_house]\nexpected_modules = 7\n"
        );
        let frame_v02 = concat!(
            "+==[ track ]==+\n",
            "|   <CUBE> [ id := 'track_0' :: fallback_tier := 'TIER_MIN' ]\n",
            "|   python_allowed := false\n",
            "+==[ include_house ]==+\n",
            "|   <RECTANGLE> [ expected_floors := 7 :: expected_headers := 103 ]\n",
            "|   <VALVE> limb_masks := { pass1 := 0x003F, ",
            "all := 0xFFFF, readers := 0x0001_FFFF }\n",
            "+==[ contracts ]==+\n",
            "|   required_surfaces := [ 'track.toml', 'track.frame' ]\n",
            "|   [ expected_schema_pairs := 40 :: expected_config_valves := 307 ]\n",
            "|   [ expected_error_codes := 599 :: expected_asm_consts := 142 ]\n",
            "|   expected_ctest_probes := 117\n",
            "+==[ cmake_house ]==+\n",
            "|   expected_modules := 7\n"
        );
        let p_toml = parse_track_policy_toml(toml_v02.as_bytes(), &base).unwrap();
        let p_frame = parse_track_policy_frame(frame_v02.as_bytes(), &base).unwrap();
        assert_eq!(p_toml, p_frame);
        assert_eq!(p_toml.limb_mask_pass1, 0x003F);
        assert_eq!(p_toml.limb_mask_all, 0xFFFF);
        assert_eq!(p_toml.readers_mask_all, 0x0001_FFFF);
        assert_eq!(p_toml.expected_headers, 103);
        assert_eq!(p_toml.expected_cmake_modules, 7);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Readiness Handshake)
    // -------------------------------------------------------------------------

    #[test]
    fn test_rules_sec4_emergence_self_audit_and_readiness() {
        assert!(rules_self_audit().is_ok());
        assert!(is_rules_ready());
        assert_eq!(rules_status(), "READY");
        assert_eq!(RULES_MODULE_ID, "omnicode.track7.validator.omnicheck.rules");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Rules Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when the data-driven rules subsystem passes [`rules_self_audit`].
pub fn is_rules_ready() -> bool {
    rules_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for Track 7 module diagnostics.
pub fn rules_status() -> &'static str {
    if is_rules_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical Rules Module Identity Seal
// -----------------------------------------------------------------------------

/// Canonical module identifier for Track 7's data-driven rule loader.
pub const RULES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.rules";
