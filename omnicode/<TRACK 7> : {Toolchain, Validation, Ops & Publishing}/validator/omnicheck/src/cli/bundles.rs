// =============================================================================
// BLOCK 1: METADATA BLOCK
// ( Rung 7 CLI Directory Bundle Expansion & Partitioning Leaf )
// =============================================================================
// @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)
// @file          validator/omnicheck/src/cli/bundles.rs
// @id            omnicode.track7.validator.omnicheck.cli.bundles
// @layer         Track 7: Automated Toolchain - Rung 7 CLI Bundle Expander
// @archetype     operational | zero_dep_cli_bundles
// @version       0.2.0-dev
// @coordinate    20% of Cycle 0 toward 1.0.0
// @interface_rev Rev 5
// @created       2026-12-24
// @updated       2026-12-24
// @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren
// @repository    https://github.com/Novaking34/OmniCode_Framework
// @system        OmniCode Clean-Room Track 7 Validator (`omnicheck`)
// @role          Expand Directory Targets Into Deterministic Auditable Bundles
// @maturity      Rev 5 5-Block Hardened CLI Bundle Expander Leaf
// @chassis       zero-deps | Rust 2024 std-only
// @scale         O(F) over walked directory entries F
// @seams         parent: cli/mod.rs | peers: args, dispatch, seal_cmd
// @invariants    1. Universal 5-Block Lifecycle Protocol (Rev 5, [80, 100] cols).
//                2. Deterministic lexicographical walk excluding VCS/build trees.
//
// PURPOSE & ARCHITECTURAL ROLE:
//   Hosts directory-bundle expansion, file-extension matching per subcommand,
//   and auditable-vs-skipped target partitioning across all CLI subcommands.
//
//   ### For Everyday Builders & Non-Programmers:
//   Lets you point `omnicheck` at a whole folder and skips build artifacts.
//
//   ### For Systems Programmers & Crate Architects:
//   Separates directory traversal rules cleanly from core CLI command dispatch.
// =============================================================================

//! Rung 7 CLI directory-bundle expansion leaf for `omnicheck::cli`.

// =============================================================================
// BLOCK 2: OPENING BLOCK
// ( Imports, Skip Constants & Bundle Kind Enum )
// =============================================================================

use std::fs;
use std::path::{Path, PathBuf};

use crate::core::CheckReport;

/// Directory basenames always excluded from recursive directory bundle walks.
pub const SKIPPED_BUNDLE_DIRS: [&str; 4] = [".git", "target", "build", "node_modules"];

/// Subcommand file-eligibility filter used when expanding directory bundles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BundleKind {
    Doc,
    Md,
    Toml,
    Cmake,
    Makefile,
    Tablet,
    Frame,
    Slate,
    Rust,
    C,
    Go,
    Omni,
    Fmt,
    SealVerify,
    SealRemint,
}

impl BundleKind {
    /// Returns the short CLI subcommand label for directory-bundle notes.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Doc => "doc",
            Self::Md => "md",
            Self::Toml => "toml",
            Self::Cmake => "cmake",
            Self::Makefile => "make",
            Self::Tablet => "tablet",
            Self::Frame => "frame",
            Self::Slate => "slate",
            Self::Rust => "rust",
            Self::C => "c",
            Self::Go => "go",
            Self::Omni => "omni",
            Self::Fmt => "fmt",
            Self::SealVerify => "seal-verify",
            Self::SealRemint => "seal-remint",
        }
    }

    /// Returns `true` when `path` is eligible for this subcommand inside a directory bundle.
    pub(crate) fn matches_path(self, path: &Path) -> bool {
        let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
        let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
        match self {
            Self::Doc => ext.eq_ignore_ascii_case("adoc"),
            Self::Md => ext.eq_ignore_ascii_case("md"),
            Self::Toml => ext.eq_ignore_ascii_case("toml"),
            Self::Cmake => {
                name.eq_ignore_ascii_case("CMakeLists.txt") || ext.eq_ignore_ascii_case("cmake")
            }
            Self::Makefile => is_makefile_bundle_path(name, ext),
            Self::Tablet => ext.eq_ignore_ascii_case("tablet"),
            Self::Frame => ext.eq_ignore_ascii_case("frame"),
            Self::Slate => ext.eq_ignore_ascii_case("slate"),
            Self::Rust => ext.eq_ignore_ascii_case("rs"),
            Self::C => is_c_bundle_ext(ext),
            Self::Go => ext.eq_ignore_ascii_case("go") || name.eq_ignore_ascii_case("go.mod"),
            Self::Omni => ext.eq_ignore_ascii_case("omni") || ext.eq_ignore_ascii_case("tape"),
            Self::Fmt => is_option_a_fmt_path(name, ext),
            Self::SealVerify => {
                is_option_a_fmt_path(name, ext)
                    || ext.eq_ignore_ascii_case("adoc")
                    || ext.eq_ignore_ascii_case("md")
            }
            Self::SealRemint => {
                if !Self::SealVerify.matches_path(path) {
                    return false;
                }
                if name.eq_ignore_ascii_case("scripture_hash_ledger.toml") {
                    return true;
                }
                fs::read(path).ok().is_some_and(|raw| {
                    let txt = String::from_utf8_lossy(&raw);
                    txt.contains("@scripture_seal") || txt.contains(":seal-head:")
                })
            }
        }
    }
}

// =============================================================================
// BLOCK 3: BODY BLOCK
// ( Extension Matchers, Skip Filter & Sorted Directory Bundle Expander )
// =============================================================================

/// Returns `true` when a directory basename should be pruned during bundle walks.
#[must_use]
pub fn is_skipped_bundle_dir(name: &str) -> bool {
    SKIPPED_BUNDLE_DIRS.contains(&name)
}

/// Returns `true` for C/C++/ASM source and header extensions.
fn is_c_bundle_ext(ext: &str) -> bool {
    ext.eq_ignore_ascii_case("h")
        || ext.eq_ignore_ascii_case("hpp")
        || ext.eq_ignore_ascii_case("hh")
        || ext.eq_ignore_ascii_case("c")
        || ext.eq_ignore_ascii_case("cc")
        || ext.eq_ignore_ascii_case("cpp")
        || ext.eq_ignore_ascii_case("cxx")
        || ext.eq_ignore_ascii_case("s")
        || ext.eq_ignore_ascii_case("asm")
}

/// Returns `true` for GNU Makefiles (`Makefile`, `GNUmakefile`, `Makefile.*`, `*.mk`).
fn is_makefile_bundle_path(name: &str, ext: &str) -> bool {
    name == "Makefile"
        || name == "GNUmakefile"
        || name.starts_with("Makefile.")
        || ext.eq_ignore_ascii_case("mk")
}

/// Returns `true` for Option A `143+1` formattable files (including Makefiles, excluding docs).
fn is_option_a_fmt_path(name: &str, ext: &str) -> bool {
    name.eq_ignore_ascii_case("CMakeLists.txt")
        || name.eq_ignore_ascii_case("go.mod")
        || is_makefile_bundle_path(name, ext)
        || ext.eq_ignore_ascii_case("rs")
        || ext.eq_ignore_ascii_case("go")
        || is_c_bundle_ext(ext)
        || ext.eq_ignore_ascii_case("cmake")
        || ext.eq_ignore_ascii_case("toml")
        || ext.eq_ignore_ascii_case("slate")
        || ext.eq_ignore_ascii_case("frame")
        || ext.eq_ignore_ascii_case("tablet")
        || ext.eq_ignore_ascii_case("omni")
        || ext.eq_ignore_ascii_case("tape")
}

/// Returns `true` for heavy build/VCS child directories skipped during recursive bundle walks.
fn skip_bundle_child_dir(name: &str) -> bool {
    matches!(name, ".git" | "target" | "node_modules" | ".asciidoctor")
}

/// Recursively collects regular files inside `dir` in deterministic lexicographical order.
fn collect_bundle_files_sorted(dir: &Path, out: &mut Vec<PathBuf>, report: &mut CheckReport) {
    let entries = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(e) => {
            report.push_error(dir, None, format!("Failed to read directory: {e}"));
            return;
        }
    };
    let mut children: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        children.push((name, entry.path()));
    }
    children.sort_by(|a, b| a.0.cmp(&b.0));

    for (name, path) in children {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        let ft = meta.file_type();
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            if !skip_bundle_child_dir(&name) {
                collect_bundle_files_sorted(&path, out, report);
            }
        } else if ft.is_file() {
            out.push(path);
        }
    }
}

/// Formats relative bundle paths concisely (showing up to 16 entries inline).
fn format_bundle_rel_list(root: &Path, items: &[PathBuf]) -> String {
    const MAX_INLINE: usize = 16;
    let mut parts: Vec<String> = Vec::new();
    for p in items.iter().take(MAX_INLINE) {
        let rel = p.strip_prefix(root).unwrap_or(p);
        parts.push(rel.display().to_string());
    }
    if items.len() > MAX_INLINE {
        parts.push(format!("... (+{} more)", items.len() - MAX_INLINE));
    }
    parts.join(", ")
}

/// Expands any directory in `paths` into sorted auditable files while reporting skipped files.
pub(crate) fn expand_path_bundles(
    paths: &[PathBuf],
    kind: BundleKind,
    report: &mut CheckReport,
) -> Vec<PathBuf> {
    let mut expanded = Vec::new();
    let label = kind.label();

    for p in paths {
        if !p.is_dir() {
            expanded.push(p.clone());
            continue;
        }
        let mut all_files = Vec::new();
        collect_bundle_files_sorted(p, &mut all_files, report);

        let mut auditable = Vec::new();
        let mut skipped = Vec::new();
        for f in all_files {
            if kind.matches_path(&f) {
                auditable.push(f);
            } else {
                skipped.push(f);
            }
        }
        if kind == BundleKind::SealRemint {
            auditable.sort_by_key(|f| {
                f.file_name()
                    .and_then(|s| s.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case("scripture_hash_ledger.toml"))
            });
        }

        if auditable.is_empty() {
            report.notes.push(format!(
                "bundle {} [{label}]: can audit 0 file(s)",
                p.display()
            ));
        } else {
            report.notes.push(format!(
                "bundle {} [{label}]: can audit {} file(s): {}",
                p.display(),
                auditable.len(),
                format_bundle_rel_list(p, &auditable)
            ));
        }
        if skipped.is_empty() {
            report.notes.push(format!(
                "bundle {} [{label}]: cannot audit 0 file(s)",
                p.display()
            ));
        } else {
            report.notes.push(format!(
                "bundle {} [{label}]: cannot audit {} file(s): {}",
                p.display(),
                skipped.len(),
                format_bundle_rel_list(p, &skipped)
            ));
        }

        for f in &auditable {
            report.push_trace("bundle-audit", f, format!("eligible for {label}"));
        }
        for f in &skipped {
            report.push_trace("bundle-skip", f, format!("unsupported for {label}"));
        }

        if auditable.is_empty() {
            report.push_error(
                p,
                None,
                format!(
                    "Directory bundle contains 0 files auditable by '{label}' ({} skipped)",
                    skipped.len()
                ),
            );
        } else {
            expanded.extend(auditable);
        }
    }
    expanded
}

// =============================================================================
// BLOCK 4: AUDIT PROCEDURES BLOCK
// ( Static Calipers & Non-Destructive Self-Audit )
// =============================================================================

const _: () = assert!(SKIPPED_BUNDLE_DIRS.len() == 4);

/// Verifies skip-directory and bundle-extension matching invariants for `cli::bundles`.
///
/// # Errors
/// Returns a static diagnostic string if skip-dir filtering or match predicates drift.
pub fn bundles_self_audit() -> Result<(), &'static str> {
    if !is_skipped_bundle_dir("target")
        || is_skipped_bundle_dir("src")
        || !BundleKind::Makefile.matches_path(Path::new("Makefile"))
        || !BundleKind::Rust.matches_path(Path::new("lib.rs"))
        || BundleKind::Rust.matches_path(Path::new("notes.txt"))
    {
        return Err("cli::bundles self-audit failed: skip filter or match predicate drifted");
    }
    Ok(())
}

// =============================================================================
// BLOCK 5: CLOSING BLOCK
// ( Module Identity Seal )
// =============================================================================

/// Canonical dot-separated module identity for `cli::bundles`.
pub const CLI_BUNDLES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.cli.bundles";
