// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( CMake Auditor: Parentheses, Class A/B, Live T4 Routing & Registry Parity )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/auditors/languages/traditional/cmake/mod.rs
// @id            omnicode.track7.validator.omnicheck.auditors.cmake
// @layer         Track 7: Automated Toolchain - CMake Build & Floor DAG Auditor
// @archetype     operational | cmake_auditor
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-11-29
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Track 7 Structural Validator (`omnicheck`)
// @role          Audit 2-Class CMake Files, Quote-Safe Parens, T4 & Floor DAG
// @maturity      Rev 5 5-Block Hardened | Class A/B, T4 Routing & DAG Gate
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(N) bytes per CMake file + O(M+E) across `cmake/registry.toml`
// @seams         in: core + opening..closing + registry.toml | out: track + mod
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Enforces Class B `include_guard(GLOBAL)` & no `project(...)`
//                   plus Class A `cmake_minimum_required(...)` & `project(...)`.
//                3. Enforces quote/comment-safe paren balance, live Block 5 T4
//                   routing (`if/elseif`), and strict monotonic registry ranks.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Centralizes CMake structural verification for `omnicheck`: quote- and
//   comment-safe parenthesis balance, 2-class isolation (`cmake_orchestrator`
//   vs `cmake_module`), Option A Block 5 live T4 decision checking, and strict
//   downward rank verification over `omnicode/cmake/registry.toml`.
//
//   ### For Everyday Builders & Non-Programmers:
//   Checks every CMake build recipe (`CMakeLists.txt` and `cmake/*.cmake`)
//   for matched parentheses, clear 5-Block rooms, honest four-way error
//   routing in Block 5, and clean bottom-up floor ordering in `registry.toml`.
//
//   ### For Systems Programmers & Toolchain Architects:
//   Replaces Track 6 regex-naive paren scanning with an explicit string/comment
//   state machine so Option A `# | || ... ||` gutters never trigger false
//   positives, while enforcing `rank(dep) < rank(module)` across the CMake house.
// =============================================================================

//! Structural, parenthesis, live-T4, and registry-DAG auditor for CMake files.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Core Hygiene, Cross-Block Auditors & Standard Collection Imports )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 2.1: Standard Library & Crate Imports
// -----------------------------------------------------------------------------

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use crate::auditors::audit::audit_audit_scoped;
use crate::auditors::body::audit_body_scoped;
use crate::auditors::closing::audit_closing_scoped;
use crate::auditors::metadata::{MetadataFileKind, audit_metadata_scoped};
use crate::auditors::opening::audit_opening_scoped;
use crate::common::paths::is_cmake_module_path;
use crate::core::{
    CheckReport, ScopeMode, audit_common_hygiene_scoped, detect_audit_scope, strip_unquoted_hash,
};
use crate::rules::RuleSet;

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Paren Scanner, T4 Decision Audit, Registry DAG Check & Primary Entry )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 3.1: Quote- and Comment-Safe CMake Parenthesis Balance Scanner
// -----------------------------------------------------------------------------

/// Audits CMake script parentheses outside `"..."` string literals and `#`
/// line comments (so Option A `# | || ... ||` right gutters stay neutral).
pub fn audit_cmake_parentheses(path: &Path, text: &str, report: &mut CheckReport) {
    let mut depth: i32 = 0;
    let mut open_line = 0usize;
    let mut in_quotes = false;

    for (idx, line) in text.lines().enumerate() {
        let line_no = idx + 1;
        let mut escaped = false;
        for ch in line.chars() {
            if in_quotes {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_quotes = false;
                }
                continue;
            }
            if ch == '#' {
                break;
            }
            if ch == '"' {
                in_quotes = true;
                continue;
            }
            if ch == '(' {
                if depth == 0 {
                    open_line = line_no;
                }
                depth += 1;
            } else if ch == ')' {
                depth -= 1;
                if depth < 0 {
                    report.push_error(
                        path,
                        Some(line_no),
                        format!("Unmatched closing CMake parenthesis ')' at line {line_no}"),
                    );
                    depth = 0;
                }
            }
        }
    }

    if in_quotes {
        report.push_error(path, None, "Unclosed CMake string literal (`\"`)");
    }
    if depth > 0 {
        report.push_error(
            path,
            Some(open_line),
            format!("Unclosed CMake parenthesis '(' opened at line {open_line}"),
        );
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.2: Executable Block 5 T4 Decision-Path Checker
// -----------------------------------------------------------------------------

/// Verifies Option A framed CMake Block 5 scripts route closing state via live
/// conditional logic (`if`/`elseif`) rather than hardcoding `+1:PROCEED` blindly.
pub fn audit_cmake_t4_decisions(path: &Path, text: &str, report: &mut CheckReport) {
    let is_option_a = text.contains("OMNI-SEAL-V2:")
        || text.lines().next().is_some_and(|l| l.starts_with("# +="));
    if !is_option_a {
        return;
    }

    let mut in_block5 = false;
    let mut has_closing_state_set = false;
    let mut has_branch = false;
    let mut hardcodes_proceed = false;

    for line in text.lines() {
        if line.contains("BLOCK 5:") {
            in_block5 = true;
            continue;
        }
        if !in_block5 {
            continue;
        }
        let active = strip_unquoted_hash(line).trim().to_ascii_lowercase();
        if active.is_empty() {
            continue;
        }
        if active.starts_with("if(") || active.starts_with("elseif(") {
            has_branch = true;
        }
        if active.starts_with("set(") && active.contains("_closing_state") {
            has_closing_state_set = true;
            if active.contains("+1:proceed") {
                hardcodes_proceed = true;
            }
        }
    }

    if has_closing_state_set && hardcodes_proceed && !has_branch {
        report.push_error(
            path,
            None,
            "Option A CMake Block 5 hardcodes +1:PROCEED without live `if/elseif` T4 routing",
        );
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.3: Workspace `cmake/registry.toml` Parity & Strict Floor DAG
// -----------------------------------------------------------------------------

#[derive(Default)]
struct RegFloor {
    name: String,
    rank: Option<i64>,
    modules: Vec<String>,
}

#[derive(Default)]
struct RegModule {
    path: String,
    floor: String,
    rank: Option<i64>,
    depends_on: Vec<String>,
}

#[derive(Copy, Clone, PartialEq, Eq)]
enum RegSection {
    None,
    Floor,
    Module,
}

fn unquote_toml_str(raw: &str) -> String {
    let t = raw.trim().trim_end_matches(',');
    t.trim_matches('"').to_string()
}

fn push_quoted_items(buf: &str, out: &mut Vec<String>) {
    let mut rest = buf;
    while let Some(s) = rest.find('"') {
        let after = &rest[s + 1..];
        let Some(e) = after.find('"') else {
            break;
        };
        let item = &after[..e];
        if !item.is_empty() {
            out.push(item.to_string());
        }
        rest = &after[e + 1..];
    }
}

fn parse_cmake_registry(text: &str) -> (Vec<RegFloor>, Vec<RegModule>) {
    let mut floors = Vec::new();
    let mut modules = Vec::new();
    let mut sec = RegSection::None;
    let mut cur_floor = RegFloor::default();
    let mut cur_mod = RegModule::default();
    let mut open_arr: Option<&'static str> = None;

    for raw in text.lines() {
        let active = strip_unquoted_hash(raw).trim();
        if active.is_empty() {
            continue;
        }
        if let Some(arr_key) = open_arr {
            match arr_key {
                "floor.modules" => push_quoted_items(active, &mut cur_floor.modules),
                "mod.depends_on" => push_quoted_items(active, &mut cur_mod.depends_on),
                _ => {}
            }
            if active.contains(']') {
                open_arr = None;
            }
            continue;
        }
        if active.starts_with('[') && active.ends_with(']') && !active.contains('=') {
            match sec {
                RegSection::Floor => floors.push(std::mem::take(&mut cur_floor)),
                RegSection::Module => modules.push(std::mem::take(&mut cur_mod)),
                RegSection::None => {}
            }
            let hdr = active.trim_matches(|c| c == '[' || c == ']').trim();
            sec = match hdr {
                "floors" => RegSection::Floor,
                "modules" => RegSection::Module,
                _ => RegSection::None,
            };
            continue;
        }
        let Some((lhs, rhs)) = active.split_once('=') else {
            continue;
        };
        let key = lhs.trim();
        let val = rhs.trim();
        match sec {
            RegSection::Floor => match key {
                "name" => cur_floor.name = unquote_toml_str(val),
                "rank" => cur_floor.rank = val.parse::<i64>().ok(),
                "modules" => {
                    push_quoted_items(val, &mut cur_floor.modules);
                    if val.contains('[') && !val.contains(']') {
                        open_arr = Some("floor.modules");
                    }
                }
                _ => {}
            },
            RegSection::Module => match key {
                "path" => cur_mod.path = unquote_toml_str(val),
                "floor" => cur_mod.floor = unquote_toml_str(val),
                "rank" => cur_mod.rank = val.parse::<i64>().ok(),
                "depends_on" => {
                    push_quoted_items(val, &mut cur_mod.depends_on);
                    if val.contains('[') && !val.contains(']') {
                        open_arr = Some("mod.depends_on");
                    }
                }
                _ => {}
            },
            RegSection::None => {}
        }
    }
    match sec {
        RegSection::Floor => floors.push(cur_floor),
        RegSection::Module => modules.push(cur_mod),
        RegSection::None => {}
    }
    (floors, modules)
}

fn collect_direct_cmake_files(dir: &Path, ws_root: &Path, out: &mut BTreeSet<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for ent in entries.filter_map(Result::ok) {
        let p = ent.path();
        if p.is_file()
            && p.extension()
                .and_then(|s| s.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("cmake"))
            && let Ok(rel) = p.strip_prefix(ws_root)
        {
            out.insert(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// Validates `omnicode/cmake/registry.toml` floor ranks, dependency DAG
/// strict monotonicity (`rank(dep) < rank(mod)`), and live disk parity.
pub fn audit_cmake_registry_parity(
    shared_cmake_dir: &Path,
    active_track_id: &str,
    report: &mut CheckReport,
) {
    let reg_path = shared_cmake_dir.join("registry.toml");
    if !reg_path.is_file() {
        return;
    }
    let Ok(text) = fs::read_to_string(&reg_path) else {
        return;
    };
    let Some(ws_root) = shared_cmake_dir.parent() else {
        return;
    };

    let (floors, modules) = parse_cmake_registry(&text);
    if floors.is_empty() || modules.is_empty() {
        report.push_error(
            &reg_path,
            None,
            "CMake registry.toml must declare at least one `[[floors]]` and `[[modules]]`",
        );
        return;
    }

    let mut floor_ranks = BTreeMap::new();
    for f in &floors {
        let Some(rk) = f.rank else {
            report.push_error(&reg_path, None, format!("Floor '{}' missing integer rank", f.name));
            continue;
        };
        floor_ranks.insert(f.name.clone(), rk);
    }

    let mut mod_ranks = BTreeMap::new();
    let mut registered_cmake_paths = BTreeSet::new();
    let active_track_prefix = format!("cmake/{active_track_id}/");

    for m in &modules {
        if m.path.is_empty() {
            report.push_error(&reg_path, None, "CMake registry [[modules]] entry has empty path");
            continue;
        }
        let Some(rk) = m.rank else {
            report.push_error(&reg_path, None, format!("Module '{}' missing integer rank", m.path));
            continue;
        };
        if let Some(&fl_rk) = floor_ranks.get(&m.floor) {
            if fl_rk != rk {
                report.push_error(
                    &reg_path,
                    None,
                    format!(
                        "Module '{}' rank {rk} disagrees with floor '{}' rank {fl_rk}",
                        m.path, m.floor
                    ),
                );
            }
        } else {
            report.push_error(
                &reg_path,
                None,
                format!("Module '{}' references unknown floor '{}'", m.path, m.floor),
            );
        }
        mod_ranks.insert(m.path.clone(), rk);
        if m.path.starts_with("cmake/")
            && (!m.path.starts_with("cmake/track_") || m.path.starts_with(&active_track_prefix))
        {
            registered_cmake_paths.insert(m.path.clone());
            if !ws_root.join(&m.path).is_file() {
                report.push_error(
                    &reg_path,
                    None,
                    format!("Registered CMake module '{}' missing on disk", m.path),
                );
            }
        }
    }

    for f in &floors {
        for f_mod in &f.modules {
            if !mod_ranks.contains_key(f_mod) {
                report.push_error(
                    &reg_path,
                    None,
                    format!(
                        "Floor '{}' lists module '{}' missing from [[modules]]",
                        f.name, f_mod
                    ),
                );
            }
        }
    }

    for m in &modules {
        let Some(&rk) = mod_ranks.get(&m.path) else {
            continue;
        };
        for dep in &m.depends_on {
            if let Some(&dep_rk) = mod_ranks.get(dep) {
                if dep_rk >= rk {
                    report.push_error(
                        &reg_path,
                        None,
                        format!(
                            "CMake DAG rank inversion: '{}' (rank {rk}) depends on '{}' \
                             (rank {dep_rk}; expected strictly lower rank)",
                            m.path, dep
                        ),
                    );
                }
            } else {
                report.push_error(
                    &reg_path,
                    None,
                    format!("Module '{}' depends on unregistered '{}'", m.path, dep),
                );
            }
        }
    }

    let mut disk_cmake_paths = BTreeSet::new();
    collect_direct_cmake_files(shared_cmake_dir, ws_root, &mut disk_cmake_paths);
    if !active_track_id.is_empty() {
        collect_direct_cmake_files(
            &shared_cmake_dir.join(active_track_id),
            ws_root,
            &mut disk_cmake_paths,
        );
    }
    for live in disk_cmake_paths {
        if !registered_cmake_paths.contains(&live) {
            report.push_error(
                &reg_path,
                None,
                format!("Live CMake module '{live}' on disk is unregistered in registry.toml"),
            );
        }
    }

    let reg_frame = shared_cmake_dir.join("registry.frame");
    if reg_frame.is_file()
        && let Ok(ftext) = fs::read_to_string(&reg_frame)
    {
        let mut frame_ok = true;
        for f in &floors {
            if !f.name.is_empty() && !ftext.contains(&f.name) {
                frame_ok = false;
                report.push_error(
                    &reg_frame,
                    None,
                    format!(
                        "CMake registry.frame missing floor '{}' declared in registry.toml",
                        f.name
                    ),
                );
            }
        }
        for m in &modules {
            if !m.path.is_empty() && !ftext.contains(&m.path) {
                frame_ok = false;
                report.push_error(
                    &reg_frame,
                    None,
                    format!(
                        "CMake registry.frame missing module '{}' declared in registry.toml",
                        m.path
                    ),
                );
            }
        }
        if frame_ok {
            report.push_trace(
                "cmake-frame-pair",
                &reg_frame,
                format!(
                    "registry.frame == registry.toml ({} floors, {} modules)",
                    floors.len(),
                    modules.len()
                ),
            );
        }
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 3.4: Primary CMake Build & Module Audit Dispatch
// -----------------------------------------------------------------------------

/// Audits `CMakeLists.txt` and `*.cmake` modules with explicit [`ScopeMode`].
pub fn audit_cmake_content_scoped(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    scope_mode: ScopeMode,
    report: &mut CheckReport,
) {
    report.items_checked += 1;
    let raw_str = std::str::from_utf8(raw).unwrap_or("");
    let scope = detect_audit_scope(path, raw_str, scope_mode);
    let Some(text) = audit_common_hygiene_scoped(path, raw, true, rules, scope, report) else {
        return;
    };
    let scope = detect_audit_scope(path, &text, scope_mode);

    if rules.forbid_shebang && text.starts_with("#!") {
        report.push_error(
            path,
            Some(1),
            "CMakeLists.txt must remain W^X passive (`#!` shebang forbidden)",
        );
    }
    if scope.has_block(2) {
        if is_cmake_module_path(path) {
            let mut has_include_guard = false;
            let mut active_project_line = None;
            for (idx, line) in text.lines().enumerate() {
                let active = strip_unquoted_hash(line).trim();
                if active.is_empty() {
                    continue;
                }
                let low = active.to_ascii_lowercase();
                if low.starts_with("include_guard(") {
                    has_include_guard = true;
                }
                if low.starts_with("project(") && active_project_line.is_none() {
                    active_project_line = Some(idx + 1);
                }
            }
            if !has_include_guard {
                report.push_error(
                    path,
                    None,
                    "CMake module (*.cmake) missing `include_guard(GLOBAL)`",
                );
            }
            if let Some(ln) = active_project_line {
                report.push_error(
                    path,
                    Some(ln),
                    "CMake module (*.cmake) must not declare `project(...)`; \
                     keep it in root CMakeLists.txt",
                );
            }
        } else if !text.contains("cmake_minimum_required") || !text.contains("project(") {
            report.push_error(
                path,
                None,
                "CMakeLists.txt missing `cmake_minimum_required(...)` or `project(...)`",
            );
        }
    }

    audit_cmake_parentheses(path, &text, report);
    if scope.has_block(5) {
        audit_cmake_t4_decisions(path, &text, report);
    }

    if scope.has_block(1) {
        audit_metadata_scoped(path, &text, MetadataFileKind::Cmake, rules, scope, report);
    }
    if scope.has_block(2) {
        audit_opening_scoped(path, &text, MetadataFileKind::Cmake, rules, scope, report);
    }
    if scope.has_block(3) {
        audit_body_scoped(path, &text, MetadataFileKind::Cmake, rules, scope, report);
    }
    if scope.has_block(4) {
        audit_audit_scoped(path, &text, MetadataFileKind::Cmake, rules, scope, report);
    }
    if scope.has_block(5) {
        audit_closing_scoped(path, &text, MetadataFileKind::Cmake, rules, scope, report);
    }

    report.push_trace(
        "cmake",
        path,
        format!(
            "{} lines; 5-Block + Sovereign meta, open, body, audit, closing & CMake T4/parens \
             (mask=0x{:02X})",
            text.lines().count(),
            scope.present_mask()
        ),
    );
}

/// Audits `CMakeLists.txt` and `*.cmake` modules for 5-Block hygiene, Class A/B
/// `project()` vs `include_guard(GLOBAL)` discipline, balanced parentheses,
/// live Block 5 T4 routing, and Metadata..Closing integrity.
pub fn audit_cmake_content_with_rules(
    path: &Path,
    raw: &[u8],
    rules: &RuleSet,
    report: &mut CheckReport,
) {
    audit_cmake_content_scoped(path, raw, rules, ScopeMode::Auto, report);
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( O(1) Self-Audit Probe & Four-Section Ontological Unit Tests )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 4.1: Internal In-Memory CMake Auditor Self-Audit
// -----------------------------------------------------------------------------

/// Verifies CMake parenthesis checking, Class B module isolation, and live T4
/// routing enforcement strictly in memory without touching disk.
///
/// # Errors
/// Returns an invariant description if nominal or fault-injection checks fail.
pub fn cmake_self_audit() -> Result<(), &'static str> {
    let rules = RuleSet::builtin_rev5();
    let ok_mod = concat!(
        "# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL)\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r_ok = CheckReport::default();
    audit_cmake_content_with_rules(
        Path::new("cmake/toolchain.cmake"),
        ok_mod.as_bytes(),
        &rules,
        &mut r_ok,
    );
    if r_ok.error_count() != 0 {
        return Err("cmake self-audit failed: valid module reported errors");
    }

    let bad_paren = concat!(
        "# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL\n",
        "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
    );
    let mut r_bad = CheckReport::default();
    audit_cmake_content_with_rules(
        Path::new("cmake/toolchain.cmake"),
        bad_paren.as_bytes(),
        &rules,
        &mut r_bad,
    );
    if !r_bad.issues.iter().any(|i| i.message.contains("Unclosed CMake parenthesis")) {
        return Err("cmake self-audit failed: unclosed parenthesis escaped check");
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

    // -------------------------------------------------------------------------
    // Section 1: Always Pass (Quote/Gutter Parens & Live T4 Decision Routing)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cmake_sec1_always_pass_parens_ignore_quotes_and_option_a_gutters() {
        let rules = RuleSet::builtin_rev5();
        let mod_src = concat!(
            "# +=\n",
            "# BLOCK 1:\n",
            "# || COMMENT WITH (UNCLOSED PAREN IN PROSE | || [O.1] DOC ||\n",
            "# BLOCK 2:\n",
            "include_guard(GLOBAL) # | || [O.1] GUARD ||\n",
            "set(MSG \"literal (paren)\")\n",
            "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
            "if(OMNI_T4 STREQUAL \"+1:PROCEED\")\n",
            "    set(OMNI_MOD_CLOSING_STATE \"+1:PROCEED\")\n",
            "elseif(OMNI_T4 STREQUAL \"0:AWAIT\")\n",
            "    set(OMNI_MOD_CLOSING_STATE \"0:AWAIT\")\n",
            "endif()\n",
        );
        let mut r = CheckReport::default();
        audit_cmake_content_with_rules(
            Path::new("cmake/toolchain.cmake"),
            mod_src.as_bytes(),
            &rules,
            &mut r,
        );
        assert_eq!(r.error_count(), 0, "{:?}", r.issues);
    }

    // -------------------------------------------------------------------------
    // Section 2: Never Fail (Hardcoded +1:PROCEED, Unbalanced Parens & Rank DAG)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cmake_sec2_never_fail_catches_unbalanced_parens_and_static_closing() {
        let rules = RuleSet::builtin_rev5();
        let bad = concat!(
            "# +=\n",
            "# BLOCK 1:\n# BLOCK 2:\ninclude_guard(GLOBAL)\n",
            "# BLOCK 3:\n# BLOCK 4:\n# BLOCK 5:\n",
            "set(OMNI_MOD_CLOSING_STATE \"+1:PROCEED\")\n",
            "set(BROKEN ))\n",
        );
        let mut r = CheckReport::default();
        audit_cmake_content_with_rules(
            Path::new("cmake/toolchain.cmake"),
            bad.as_bytes(),
            &rules,
            &mut r,
        );
        assert!(
            r.issues.iter().any(|i| i.message.contains("Unmatched closing CMake parenthesis")),
            "{:?}",
            r.issues
        );
        assert!(
            r.issues.iter().any(|i| i.message.contains("hardcodes +1:PROCEED")),
            "{:?}",
            r.issues
        );
    }

    #[test]
    fn test_cmake_sec2_never_fail_rejects_same_rank_dependency_in_registry() {
        let tmp = std::env::temp_dir().join(format!("omnicheck_reg_dag_{}", std::process::id()));
        let cmake_dir = tmp.join("cmake");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&cmake_dir).expect("create temp cmake dir");
        fs::write(cmake_dir.join("a.cmake"), "include_guard(GLOBAL)\n").expect("write a");
        fs::write(cmake_dir.join("b.cmake"), "include_guard(GLOBAL)\n").expect("write b");
        let reg = concat!(
            "[[floors]]\nname = \"f0\"\nrank = 0\n",
            "modules = [\"cmake/a.cmake\", \"cmake/b.cmake\"]\n",
            "[[modules]]\npath = \"cmake/a.cmake\"\nfloor = \"f0\"\nrank = 0\ndepends_on = []\n",
            "[[modules]]\npath = \"cmake/b.cmake\"\nfloor = \"f0\"\nrank = 0\n",
            "depends_on = [\"cmake/a.cmake\"]\n",
        );
        fs::write(cmake_dir.join("registry.toml"), reg).expect("write registry");

        let mut rep = CheckReport::default();
        audit_cmake_registry_parity(&cmake_dir, "", &mut rep);
        assert!(
            rep.issues.iter().any(|i| i.message.contains("rank inversion")),
            "{:?}",
            rep.issues
        );
        let _ = fs::remove_dir_all(&tmp);
    }

    // -------------------------------------------------------------------------
    // Section 3: Invariants (Module Class Wall & Monotonic Floor Registry Parity)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cmake_sec3_invariants_registry_passes_monotonic_5_floor_parity() {
        let tmp = std::env::temp_dir().join(format!("omnicheck_reg_ok_{}", std::process::id()));
        let cmake_dir = tmp.join("cmake");
        let t0_dir = cmake_dir.join("track_0");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&t0_dir).expect("create temp t0 cmake dir");
        fs::write(cmake_dir.join("toolchain.cmake"), "include_guard(GLOBAL)\n").expect("tc");
        fs::write(cmake_dir.join("probe_factory.cmake"), "include_guard(GLOBAL)\n").expect("pf");
        fs::write(t0_dir.join("headers.cmake"), "include_guard(GLOBAL)\n").expect("hdr");
        let reg = concat!(
            "[[floors]]\nname = \"f0\"\nrank = 0\nmodules = [\"cmake/toolchain.cmake\"]\n",
            "[[floors]]\nname = \"f1\"\nrank = 1\nmodules = [\"cmake/probe_factory.cmake\"]\n",
            "[[floors]]\nname = \"f2\"\nrank = 2\nmodules = [\"cmake/track_0/headers.cmake\"]\n",
            "[[modules]]\npath = \"cmake/toolchain.cmake\"\nfloor = \"f0\"\nrank = 0\n",
            "depends_on = []\n",
            "[[modules]]\npath = \"cmake/probe_factory.cmake\"\nfloor = \"f1\"\nrank = 1\n",
            "depends_on = [\"cmake/toolchain.cmake\"]\n",
            "[[modules]]\npath = \"cmake/track_0/headers.cmake\"\nfloor = \"f2\"\nrank = 2\n",
            "depends_on = [\"cmake/toolchain.cmake\"]\n",
        );
        fs::write(cmake_dir.join("registry.toml"), reg).expect("write reg");

        let mut rep = CheckReport::default();
        audit_cmake_registry_parity(&cmake_dir, "track_0", &mut rep);
        assert_eq!(rep.error_count(), 0, "{:?}", rep.issues);
        let _ = fs::remove_dir_all(&tmp);
    }

    // -------------------------------------------------------------------------
    // Section 4: Emergence (Self-Audit & Suite Readiness Handshake)
    // -------------------------------------------------------------------------

    #[test]
    fn test_cmake_sec4_emergence_self_audit_and_status_ready() {
        assert!(cmake_self_audit().is_ok());
        assert!(is_cmake_auditor_ready());
        assert_eq!(cmake_auditor_status(), "READY");
        assert_eq!(CMAKE_AUDITOR_ID, "omnicode.track7.validator.omnicheck.auditors.cmake");
    }
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Epilogue Readiness Probe, Status Handshake & Module Identity Seal )
// =============================================================================

// -----------------------------------------------------------------------------
// Sub-Assembly 5.1: Epilogue Readiness Probe & Status Handshake
// -----------------------------------------------------------------------------

/// Returns `true` when [`cmake_self_audit`] succeeds cleanly.
pub fn is_cmake_auditor_ready() -> bool {
    cmake_self_audit().is_ok()
}

/// Returns `"READY"` or `"UNAVAILABLE"` for the Track 7 CMake auditor module.
pub fn cmake_auditor_status() -> &'static str {
    if is_cmake_auditor_ready() {
        "READY"
    } else {
        "UNAVAILABLE"
    }
}

// -----------------------------------------------------------------------------
// Sub-Assembly 5.2: Canonical CMake Auditor Module Identity Seal
// -----------------------------------------------------------------------------

/// Canonical module identifier registered inside `ACTIVE_AUDITORS`.
pub const CMAKE_AUDITOR_ID: &str = "omnicode.track7.validator.omnicheck.auditors.cmake";
