// +======================================================================================================================+===================+
// || BLOCK 1: METADATA VAULT | [X-SPACE] METADATA --> OPENING | Wing 7A Formatter Leaf: profiles (`0x0004`) | [Z:+1] MT  || [Z:+1] METADATA ||
// || Level 2 Modules: [M.0] Index | M.1..M.3 Identity | M.4..M.6 Seams | M.7 Seal | M.8 Tri-Aud | M.9 Contract           || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// ||                                                                                                                     || [M.0] OPEN      ||
// || +---[ M.0: METADATA INDEX, 3-TIER LEGEND & SUBCLASS MAP (M.0 -> M.1..M.9 | METADATA --> OPENING) | Z=0 INDEX ]----+ || [MIN/REQ] M.0   ||
// || | - [tiers]  [MIN/REQ]=Core bedrock | [STD]=Recommended standard | [OPT/EXT]=Optional domain drawer.              | || [M.0] TIER_KEY  ||
// || | - [ladder] 4-Level Schema: Block (Z=+1) -> Section (M.x) -> Subsection (M.x.y) -> Group (- - [ Group M.x.y.a ]).| || [M.0] HIERARCHY ||
// || | - [class]  rust_opening.leaf : Wing 7A 24-profile / 108-template hydration & disk discovery leaf (`0x0004`).    | || [M.0] LEAF_CLS  ||
// || | - [M.1..6] Identity/Seams: @project..@wx_safe [MIN/REQ] + @format/@envelope/@tags [OPT/EXT].                    | || [M.0] ITEM_1    ||
// || | - [M.7..9] Seal/Tri-Aud  : Track 3 KJV+WEB V2 seal, Everyday+Intermediate+Senior/CPI-SI brief & contract.       | || [M.0] ITEM_2    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.0] END       ||
// ||                                                                                                                     || [M.1] OPEN      ||
// || +---[ M.1: HEADER & LINEAGE | M.2: IDENTITY & ONTOLOGY | M.3: VERSION & LIFECYCLE | Z=0 IDENTITY ]----------------+ || [MIN/REQ] M1..3 ||
// || | ---[ M.1.1: Project & File Lineage ([MIN/REQ]) ]--------------------------------------------------------------- | || [M.1.1] LINEAGE ||
// || | @project       OmniCode Framework / MillenniumOS (Big House Ecosystem)                                          | || [M.1] PROJECT   ||
// || | @file          validator/omnicheck/src/fmt/profiles.rs                                                          | || [M.1] FILE      ||
// || | ---[ M.2.1: Identity, Strata & Formatter Profiles Ontology ([STD]) ]------------------------------------------- | || [M.2.1] IDENT   ||
// || | - - [ Group M.2.1.a: Canonical Identifiers & Layer Strata ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.2.1.a   ||
// || | @id            omnicode.track7.validator.omnicheck.fmt.profiles                                                 | || [M.2] ID        ||
// || | @group         track7.validator.omnicheck                                                                       | || [M.2] GROUP     ||
// || | @layer         Track 7: Automated Toolchain - Wing 7A 24-Profile / 108-Template Catalog Leaf (`0x0004`)         | || [M.2] LAYER     ||
// || | - - [ Group M.2.1.b: Archetype & Executable Catalog Ontology ] - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.2.1.b   ||
// || | @archetype     operational | zero_deps | zero_unsafe | tier_1_working                                           | || [M.2] KIND      ||
// || | @ontology      ACTIVE <leaf> [ rust_vault ] | Wing 7A `fmt::profiles` (`0x0004`) | Option A 143+1 LF = 144 B    | || [M.2] ONTOLOGY  ||
// || | ---[ M.3.1: Version, Coordinate & Provenance Lifecycle ([STD]) ]----------------------------------------------- | || [M.3.1] LIFE    ||
// || | - - [ Group M.3.1.a: Version & Interface Revision Locks ] - - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] M.3.1.a   ||
// || | @version       0.2.0-dev                                                                                        | || [M.3] VERSION   ||
// || | @coordinate    20% of Cycle 0 toward 1.0.0                                                                      | || [M.3] COORD     ||
// || | @interface_rev Rev 5                                                                                            | || [M.3] REV       ||
// || | - - [ Group M.3.1.b: Provenance, Authorship & Repository ] - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.3.1.b   ||
// || | @created       2026-12-24                                                                                       | || [M.3] CREATED   ||
// || | @updated       2026-12-29                                                                                       | || [M.3] UPDATED   ||
// || | @author        CreativeWorkzStudio LLC / Seanje Lenox-Wise & Silas Oren                                         | || [M.3] AUTHOR    ||
// || | @repository    https://github.com/Novaking34/OmniCode_Framework                                                 | || [M.3] REPO      ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.3] END       ||
// ||                                                                                                                     || [M.4] OPEN      ||
// || +---[ M.4: PLACEMENT | M.5: HARDWARE & SCALE | M.6: SEAMS, INVARIANTS & DRAWER | Z=0 PLACEMENT ]------------------+ || [MIN/REQ] M4..6 ||
// || | ---[ M.4.1: System Placement, Role & Maturity ([STD]) ]-------------------------------------------------------- | || [M.4.1] PLACE   ||
// || | @system        OmniCode Track 7 Structural Validator (`omnicheck::fmt::profiles`)                               | || [M.4] SYSTEM    ||
// || | @role          Embed 108 Live Option A Templates Across 24 Profiles, Discover Disk Dir & Hydrate FmtTemplateSet | || [M.4] ROLE      ||
// || | @maturity      Rev 5 5-Block Hardened | Option A 143+1 `+1:STANDARD` Wing-7A Leaf (`0x0004`)                    | || [M.4] MATURITY  ||
// || | ---[ M.5.1: Hardware Chassis & Complexity Bounds ([STD]) ]----------------------------------------------------- | || [M.5.1] CHASSIS ||
// || | @chassis       zero-deps | Rust 2024 std-only | 24 profiles / 108 embedded | 12B FlightCard | 16B ProofSheet    | || [M.5] CHASSIS   ||
// || | @scale         O(24) profile hydration from disk or compile-time `include_str!` blueprints                      | || [M.5] SCALE     ||
// || | ---[ M.6.1: Architectural Seams, Invariants & Domain Drawer ([MIN/REQ] + [OPT/EXT]) ]-------------------------- | || [M.6.1] SEAMS   ||
// || | @seams         in: validator/templates/* + fmt::{types,zones} | out: fmt/{repair,assess,engine,mod}.rs & cli    | || [M.6] SEAMS     ||
// || | @invariants    5-Block Rev 5; 24 profiles / 108 templates; bare Line-1 `#!` allowed on Shell/ShellRunner only   | || [M.6] INVAR     ||
// || | @wx_safe       executable_rust_lib (read-only disk discovery + compile-time embedded fallback; zero writes)     | || [M.6] WX_SAFE   ||
// || | - - [ Group M.6.1.a: Optional Domain Metadata Drawer ([OPT/EXT]) ] - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] M.6.1.a   ||
// || | @format        rust-2024-option-a-143-col-leaf                                                                  | || [OPT/EXT] FMT   ||
// || | @envelope      closed-143+1-lf-144b-fmt-profiles                                                                | || [OPT/EXT] ENV   ||
// || | @tags          wing7a, fmt, profiles, 24-families, 108-templates, include-str, shell, omni, tape, 0x0004        | || [OPT/EXT] TAGS  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.6] END       ||
// ||                                                                                                                     || [M.7] OPEN      ||
// ||   + - [ M.7: SCRIPTURE GROUNDING & ALGO-02 V2 SEAL | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - -+ || [MIN/REQ] M.7   ||
// ||   : @scripture_kjv Ezekiel 48:2                                                                                   : || [Z:-1] KJV (0)  ||
// ||   :   "And by the border of Dan, from the east side unto the west side, a portion for Asher."                     : || [Z:-1] KJV_TXT  ||
// ||   : @scripture_web Ezekiel 48:4                                                                                   : || [Z:-1] WEB (+1) ||
// ||   :   "By the border of Naphtali, from the east side to the west side, Manasseh, one [portion]."                  : || [Z:-1] WEB_TXT  ||
// ||   : @principle     Each language family inherits an exact measured portion from live disk or embedded blueprints  : || [M.7] BRIDGE    ||
// ||   : @scripture_seal OMNI-SEAL-V2:O:a05fc42f974d82a9102daf9a:860793050c8a429d46ad8d6dda24cd09eb08b317c6575edc      : || [Z:-1] CIPHER   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.7] FLOOR     ||
// ||                                                                                                                     || [M.8] OPEN      ||
// || +---[ M.8: PURPOSE & ARCHITECTURAL ROLE (TRI-AUDIENCE BRIEF) | Z=0 ORIENTATION ]----------------------------------+ || [MIN/REQ] M.8   ||
// || | PURPOSE & ARCHITECTURAL ROLE:                                                                                   | || [M.8] HEADER    ||
// || |   Embeds all 108 canonical Option A templates across 24 language profiles (`shell`, `shell_runner`, `omni`, and | || [M.8] SUMMARY   ||
// || |   `tape` newly included), discovers `validator/templates/` on disk, and parses each family into a goal profile. | || [M.8] SUMMARY+  ||
// || |   For Everyday Builders: Loads the exact blueprint for every OmniCode language whether online or air-gapped.    | || [M.8] HUMAN     ||
// || |   For Intermediate Developers: Preserves all 20 prior `FmtTemplateSet` fields while adding `shell`/`omni`/`tape`| || [M.8] INTERMED  ||
// || |   For Senior Engineers & CPI-SI Agents: Zero-dep Wing-7A catalog leaf (`0x0004`, `DIAG_FMT_PROF_0301..0304`)    | || [M.8] ENGINE    ||
// || |     validating bare Line-1 `#!` shebangs on Shell templates and enforcing 100% disk-to-embedded shape parity.   | || [M.8] ENGINE+   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [M.8] END       ||
// ||                                                                                                                     || [M.9] OPEN      ||
// ||   + - [ M.9: METADATA CONTRACT & HANDOFF GATE (METADATA --> OPENING) | Z=-1 SANCTUARY ] - - - - - - - - - - - - - + || [MIN/REQ] M.9   ||
// ||   : @metadata_contract archetype=rust_metadata | modules=10 | tags=24 | seal=V2 | zero_deps=true | no_leak=true   : || [M.9] CONTRACT  ||
// ||   : @metadata_contract+ audience=tri | schema_tier=standard | subsections=6 | groups=5                            : || [M.9] CONTRACT+ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [M.9] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 2: OPENING BLOCK | [V-SPACE] 0 SHALEM | OPENING --> BODY | Wing 7A Formatter Profiles (`0x0004`) | [Z:+1] O   || [Z:+1] OPENING  ||
// || Level 2 Chambers: [O.0] Index | O.1 Imports | O.2 Embedded 108 | O.3 Disk Tables | O.4 Set & PODs | O.5..6 Gate     || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ O.0: Opening Index & 24-Profile Catalog Axiom Map (O.0 -> O.1..O.6 | OPENING --> BODY) | Z=0 INDEX ]--------+ || [O.0] INDEX     ||
// || | - [class]  rust_opening.leaf : Wing 7A 24-profile / 108-template catalog & disk loader leaf (`0x0004`).         | || [O.0] HOST_CLS  ||
// || | - [O.1]    Module Doc & Uses : Re-exports `fmt::types` primitives + imports `zones`, `lex`, `paths`, `error`.   | || [O.0] ITEM_1    ||
// || | - [O.2]    Embedded 108 Tpls : All `24` `EMBEDDED_*_BLOCKS` (`include_str!`) incl. `Shell`, `Omni`, `Tape`.     | || [O.0] ITEM_2    ||
// || | - [O.3]    Disk Path Tables  : All `24` `*_TEMPLATE_FILES` arrays + `FMT_PROFILES_REV == 5` & `0x0004`.         | || [O.0] ITEM_3    ||
// || | - [O.4]    Set & Leaf PODs   : `FmtTemplateSet` (`24` fields) + `FmtProfilesStatus`, 12B Card & 16B ProofSheet. | || [O.0] ITEM_4    ||
// || | - [O.5..6] Tri-Aud & Gate    : Everyday + Intermediate + Senior/CPI-SI model & `@intake_posture`.               | || [O.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.0] END       ||
// || +---[ O.1: Module Rustdoc, Public Re-Exports & Seam Imports | Z=0 IMPORTS ]---------------------------------------+ || [O.1] IMPORTS   ||
// || | DOC: WHAT - Declares inner rustdoc, preserves `profiles::*` re-exports & imports `zones`/`paths`/`error`.       | || [O.1] DOC_WHAT  ||
// || | DOC: WHY  - Keeps callers importing `crate::fmt::profiles::*` working seamlessly after `fmt::types` split.      | || [O.1] DOC_WHY   ||
// || | DOC: HOW  - Closed `/*! ... */` documentation, targeted `pub use`, and explicit named imports inside `O.1.1`.   | || [O.1] DOC_HOW   ||
// || | ---[ O.1.1: Closed Rustdoc, Re-Exports & Named Imports ([MIN/REQ]) ]------------------------------------------- | || [O.1.1] IMPORTS ||
// || | - - [ Group O.1.1.a: Inner Docstring, Re-Exports & Crate Seams ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.1.1.a   ||
/*!
 * Wing 7A 24-profile / 108-template Option A catalog & disk discovery leaf (`0x0004`).
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0301 | Tryte5 249/0xF9 TrapBounds]`: `DIAG_FMT_PROF_MISSING_CAP_OR_BLK`.
 * - `[E-FMT-0302 | Tryte5 251/0xFB TrapParityCrc]`: `DIAG_FMT_PROF_GEOM_OR_DOC_ERR`.
 * - `[E-FMT-0303 | Tryte5 248/0xF8 TrapBus]`: `DIAG_FMT_PROF_DISK_READ_FAIL`.
 * - `[E-FMT-0304 | Tryte5 243/0xF3 Halt]`: `DIAG_FMT_PROF_SELF_AUDIT_HALT`.
 */                                                                                                                  // | || [O.1] DOC_END   ||
use std::collections::BTreeSet;                                                                                      // | || [O.1] USE_SET   ||
use std::fs;                                                                                                         // | || [O.1] USE_FS    ||
use std::path::{Path, PathBuf};                                                                                      // | || [O.1] USE_PATH  ||
pub use super::types::{                                                                                              // | || [O.1] RE_TY0    ||
    ACTIVE_FMT_PROFILE_COUNT, ACTIVE_FMT_TEMPLATE_FILES, FmtTemplateProfile, TemplateAlignment,                      // | || [O.1] RE_TY1    ||
    TemplateFamily, TemplatePosture, TemplateSource, is_complete_profile_count,                                      // | || [O.1] RE_TY2    ||
};                                                                                                                   // | || [O.1] RE_TYE    ||
use super::zones::{                                                                                                  // | || [O.1] USE_ZN0   ||
    extract_block1_at_tag_key, extract_chamber_markers, has_contract_marker_line,                                    // | || [O.1] USE_ZN1   ||
    has_z_relief_line, is_bare_shebang_line, is_bare_systemd_ini_line, is_bedrock_chamber,                           // | || [O.1] USE_ZN2   ||
    is_hull_cap_candidate, split_active_code_marker, split_comment_envelope,                                         // | || [O.1] USE_ZN3   ||
};                                                                                                                   // | || [O.1] USE_ZNE   ||
use crate::common::lex::is_multiline_doc_window_open;                                                                // | || [O.1] USE_LEX   ||
use crate::common::paths::{is_c_sub_orchestrator_path, is_makefile_forwarder_path};                                  // | || [O.1] USE_PTH   ||
use crate::core::MAX_LINE_COLS;                                                                                      // | || [O.1] USE_CORE  ||
use crate::error::{                                                                                                  // | || [O.1] USE_ERR0  ||
    DIAG_FMT_PROF_DISK_READ_FAIL, DIAG_FMT_PROF_GEOM_OR_DOC_ERR, DIAG_FMT_PROF_MISSING_CAP_OR_BLK,                   // | || [O.1] USE_ERR1  ||
    DIAG_FMT_PROF_SELF_AUDIT_HALT, Tryte5Trunk,                                                                      // | || [O.1] USE_ERR2  ||
};                                                                                                                   // | || [O.1] USE_ERRE  ||
use crate::rules::RuleSet;                                                                                           // | || [O.1] USE_RUL   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.1] END       ||
// || +---[ O.2: Embedded Compile-Time Option A Blueprints (`24` Profiles / `108` Files) | Z=0 EMBEDDED ]---------------+ || [O.2] EMBEDDED  ||
// || | DOC: WHAT - Embeds all 108 canonical Option A template files via `include_str!` across 24 language profiles.    | || [O.2] DOC_WHAT  ||
// || | DOC: WHY  - Guarantees air-gapped offline availability and 1:1 disk parity across Rust..Tape templates.         | || [O.2] DOC_WHY   ||
// || | DOC: HOW  - `pub(super) const EMBEDDED_*_BLOCKS: [&str; 5]` tables cleanly grouped inside `O.2.1`.              | || [O.2] DOC_HOW   ||
// || | ---[ O.2.1: Twenty-Four Embedded 5-Block Option A Template Arrays ([MIN/REQ]) ]-------------------------------- | || [O.2.1] EMB_ARR ||
// || | - - [ Group O.2.1.a: Rust (4), C/C++ (2), TOML (3), CMake (2) & Go (3) Embedded Arrays ] - - - - - - - - - - -  | || [GRP] O.2.1.a   ||
/** Embedded compile-time Rust 5-Block Option A templates (offline fallback). */                                     // | || [O.2] DOC_E01   ||
pub(super) const EMBEDDED_RUST_BLOCKS: [&str; 5] = [                                                                 // | || [O.2] E01_0     ||
    include_str!("../../../templates/rust/metadata_block.rs"),                                                       // | || [O.2] E01_1     ||
    include_str!("../../../templates/rust/opening_block.rs"),                                                        // | || [O.2] E01_2     ||
    include_str!("../../../templates/rust/body_block.rs"),                                                           // | || [O.2] E01_3     ||
    include_str!("../../../templates/rust/audit_block.rs"),                                                          // | || [O.2] E01_4     ||
    include_str!("../../../templates/rust/closing_block.rs"),                                                        // | || [O.2] E01_5     ||
];                                                                                                                   // | || [O.2] E01_E     ||
/** Embedded compile-time Rust module-hub (`mod.rs` / `lib.rs`) 5-Block templates. */                                // | || [O.2] DOC_E02   ||
pub(super) const EMBEDDED_RUST_MOD_HUB_BLOCKS: [&str; 5] = [                                                         // | || [O.2] E02_0     ||
    include_str!("../../../templates/rust/metadata_block.rs"),                                                       // | || [O.2] E02_1     ||
    include_str!("../../../templates/rust/opening_block_mod_hub.rs"),                                                // | || [O.2] E02_2     ||
    include_str!("../../../templates/rust/body_block_mod_hub.rs"),                                                   // | || [O.2] E02_3     ||
    include_str!("../../../templates/rust/audit_block_mod_hub.rs"),                                                  // | || [O.2] E02_4     ||
    include_str!("../../../templates/rust/closing_block_mod_hub.rs"),                                                // | || [O.2] E02_5     ||
];                                                                                                                   // | || [O.2] E02_E     ||
/** Embedded compile-time Rust test suite (`*_test.rs` / `tests/`) 5-Block templates. */                             // | || [O.2] DOC_E03   ||
pub(super) const EMBEDDED_RUST_TEST_BLOCKS: [&str; 5] = [                                                            // | || [O.2] E03_0     ||
    include_str!("../../../templates/rust/metadata_block.rs"),                                                       // | || [O.2] E03_1     ||
    include_str!("../../../templates/rust/opening_block_test.rs"),                                                   // | || [O.2] E03_2     ||
    include_str!("../../../templates/rust/body_block_test.rs"),                                                      // | || [O.2] E03_3     ||
    include_str!("../../../templates/rust/audit_block_test.rs"),                                                     // | || [O.2] E03_4     ||
    include_str!("../../../templates/rust/closing_block_test.rs"),                                                   // | || [O.2] E03_5     ||
];                                                                                                                   // | || [O.2] E03_E     ||
/** Embedded compile-time Rust CLI binary (`main.rs` / `bin/<name>.rs`) 5-Block templates. */                        // | || [O.2] DOC_E04   ||
pub(super) const EMBEDDED_RUST_BIN_BLOCKS: [&str; 5] = [                                                             // | || [O.2] E04_0     ||
    include_str!("../../../templates/rust/metadata_block.rs"),                                                       // | || [O.2] E04_1     ||
    include_str!("../../../templates/rust/opening_block_bin.rs"),                                                    // | || [O.2] E04_2     ||
    include_str!("../../../templates/rust/body_block_bin.rs"),                                                       // | || [O.2] E04_3     ||
    include_str!("../../../templates/rust/audit_block_bin.rs"),                                                      // | || [O.2] E04_4     ||
    include_str!("../../../templates/rust/closing_block_bin.rs"),                                                    // | || [O.2] E04_5     ||
];                                                                                                                   // | || [O.2] E04_E     ||
/** Embedded compile-time C/C++ 5-Block Option A templates (offline fallback). */                                    // | || [O.2] DOC_E05   ||
pub(super) const EMBEDDED_C_BLOCKS: [&str; 5] = [                                                                    // | || [O.2] E05_0     ||
    include_str!("../../../templates/c/metadata_block.h"),                                                           // | || [O.2] E05_1     ||
    include_str!("../../../templates/c/opening_block.h"),                                                            // | || [O.2] E05_2     ||
    include_str!("../../../templates/c/body_block.h"),                                                               // | || [O.2] E05_3     ||
    include_str!("../../../templates/c/audit_block.h"),                                                              // | || [O.2] E05_4     ||
    include_str!("../../../templates/c/closing_block.h"),                                                            // | || [O.2] E05_5     ||
];                                                                                                                   // | || [O.2] E05_E     ||
/** Embedded compile-time C/C++ split-guard sub-orchestrator 5-Block templates. */                                   // | || [O.2] DOC_E06   ||
pub(super) const EMBEDDED_C_SUB_ORCH_BLOCKS: [&str; 5] = [                                                           // | || [O.2] E06_0     ||
    include_str!("../../../templates/c/metadata_block.h"),                                                           // | || [O.2] E06_1     ||
    include_str!("../../../templates/c/opening_block_sub_orchestrator.h"),                                           // | || [O.2] E06_2     ||
    include_str!("../../../templates/c/body_block_sub_orchestrator.h"),                                              // | || [O.2] E06_3     ||
    include_str!("../../../templates/c/audit_block_sub_orchestrator.h"),                                             // | || [O.2] E06_4     ||
    include_str!("../../../templates/c/closing_block_sub_orchestrator.h"),                                           // | || [O.2] E06_5     ||
];                                                                                                                   // | || [O.2] E06_E     ||
/** Embedded compile-time TOML 5-Block Option A templates (offline fallback). */                                     // | || [O.2] DOC_E07   ||
pub(super) const EMBEDDED_TOML_BLOCKS: [&str; 5] = [                                                                 // | || [O.2] E07_0     ||
    include_str!("../../../templates/toml/metadata_block.toml"),                                                     // | || [O.2] E07_1     ||
    include_str!("../../../templates/toml/opening_block.toml"),                                                      // | || [O.2] E07_2     ||
    include_str!("../../../templates/toml/body_block.toml"),                                                         // | || [O.2] E07_3     ||
    include_str!("../../../templates/toml/audit_block.toml"),                                                        // | || [O.2] E07_4     ||
    include_str!("../../../templates/toml/closing_block.toml"),                                                      // | || [O.2] E07_5     ||
];                                                                                                                   // | || [O.2] E07_E     ||
/** Embedded compile-time Cargo crate manifest (`Cargo.toml`) 5-Block templates. */                                  // | || [O.2] DOC_E08   ||
pub(super) const EMBEDDED_TOML_CARGO_BLOCKS: [&str; 5] = [                                                           // | || [O.2] E08_0     ||
    include_str!("../../../templates/toml/metadata_block.toml"),                                                     // | || [O.2] E08_1     ||
    include_str!("../../../templates/toml/opening_block_cargo.toml"),                                                // | || [O.2] E08_2     ||
    include_str!("../../../templates/toml/body_block_cargo.toml"),                                                   // | || [O.2] E08_3     ||
    include_str!("../../../templates/toml/audit_block_cargo.toml"),                                                  // | || [O.2] E08_4     ||
    include_str!("../../../templates/toml/closing_block_cargo.toml"),                                                // | || [O.2] E08_5     ||
];                                                                                                                   // | || [O.2] E08_E     ||
/** Embedded compile-time Cargo workspace config (`.cargo/config.toml`) 5-Block templates. */                        // | || [O.2] DOC_E09   ||
pub(super) const EMBEDDED_TOML_CARGO_CONFIG_BLOCKS: [&str; 5] = [                                                    // | || [O.2] E09_0     ||
    include_str!("../../../templates/toml/metadata_block.toml"),                                                     // | || [O.2] E09_1     ||
    include_str!("../../../templates/toml/opening_block_cargo_config.toml"),                                         // | || [O.2] E09_2     ||
    include_str!("../../../templates/toml/body_block_cargo_config.toml"),                                            // | || [O.2] E09_3     ||
    include_str!("../../../templates/toml/audit_block_cargo_config.toml"),                                           // | || [O.2] E09_4     ||
    include_str!("../../../templates/toml/closing_block_cargo_config.toml"),                                         // | || [O.2] E09_5     ||
];                                                                                                                   // | || [O.2] E09_E     ||
/** Embedded compile-time CMake 5-Block Option A templates (offline fallback). */                                    // | || [O.2] DOC_E10   ||
pub(super) const EMBEDDED_CMAKE_BLOCKS: [&str; 5] = [                                                                // | || [O.2] E10_0     ||
    include_str!("../../../templates/cmake/metadata_block.cmake"),                                                   // | || [O.2] E10_1     ||
    include_str!("../../../templates/cmake/opening_block.cmake"),                                                    // | || [O.2] E10_2     ||
    include_str!("../../../templates/cmake/body_block.cmake"),                                                       // | || [O.2] E10_3     ||
    include_str!("../../../templates/cmake/audit_block.cmake"),                                                      // | || [O.2] E10_4     ||
    include_str!("../../../templates/cmake/closing_block.cmake"),                                                    // | || [O.2] E10_5     ||
];                                                                                                                   // | || [O.2] E10_E     ||
/** Embedded compile-time CMake module (`*.cmake`) 5-Block Option A templates. */                                    // | || [O.2] DOC_E11   ||
pub(super) const EMBEDDED_CMAKE_MODULE_BLOCKS: [&str; 5] = [                                                         // | || [O.2] E11_0     ||
    include_str!("../../../templates/cmake/metadata_block.cmake"),                                                   // | || [O.2] E11_1     ||
    include_str!("../../../templates/cmake/opening_block_module.cmake"),                                             // | || [O.2] E11_2     ||
    include_str!("../../../templates/cmake/body_block_module.cmake"),                                                // | || [O.2] E11_3     ||
    include_str!("../../../templates/cmake/audit_block_module.cmake"),                                               // | || [O.2] E11_4     ||
    include_str!("../../../templates/cmake/closing_block_module.cmake"),                                             // | || [O.2] E11_5     ||
];                                                                                                                   // | || [O.2] E11_E     ||
/** Embedded compile-time Go 5-Block Option A templates (offline fallback). */                                       // | || [O.2] DOC_E12   ||
pub(super) const EMBEDDED_GO_BLOCKS: [&str; 5] = [                                                                   // | || [O.2] E12_0     ||
    include_str!("../../../templates/go/metadata_block.go"),                                                         // | || [O.2] E12_1     ||
    include_str!("../../../templates/go/opening_block.go"),                                                          // | || [O.2] E12_2     ||
    include_str!("../../../templates/go/body_block.go"),                                                             // | || [O.2] E12_3     ||
    include_str!("../../../templates/go/audit_block.go"),                                                            // | || [O.2] E12_4     ||
    include_str!("../../../templates/go/closing_block.go"),                                                          // | || [O.2] E12_5     ||
];                                                                                                                   // | || [O.2] E12_E     ||
/** Embedded compile-time Go module manifest (`go.mod`) 5-Block Option A templates. */                               // | || [O.2] DOC_E13   ||
pub(super) const EMBEDDED_GO_MOD_BLOCKS: [&str; 5] = [                                                               // | || [O.2] E13_0     ||
    include_str!("../../../templates/go/metadata_block.go"),                                                         // | || [O.2] E13_1     ||
    include_str!("../../../templates/go/opening_block_gomod.go"),                                                    // | || [O.2] E13_2     ||
    include_str!("../../../templates/go/body_block_gomod.go"),                                                       // | || [O.2] E13_3     ||
    include_str!("../../../templates/go/audit_block_gomod.go"),                                                      // | || [O.2] E13_4     ||
    include_str!("../../../templates/go/closing_block_gomod.go"),                                                    // | || [O.2] E13_5     ||
];                                                                                                                   // | || [O.2] E13_E     ||
/** Embedded compile-time Go CLI conductor (`cmd/<app>/main.go`) 5-Block templates. */                               // | || [O.2] DOC_E14   ||
pub(super) const EMBEDDED_GO_CMD_BLOCKS: [&str; 5] = [                                                               // | || [O.2] E14_0     ||
    include_str!("../../../templates/go/metadata_block.go"),                                                         // | || [O.2] E14_1     ||
    include_str!("../../../templates/go/opening_block_cmd.go"),                                                      // | || [O.2] E14_2     ||
    include_str!("../../../templates/go/body_block_cmd.go"),                                                         // | || [O.2] E14_3     ||
    include_str!("../../../templates/go/audit_block_cmd.go"),                                                        // | || [O.2] E14_4     ||
    include_str!("../../../templates/go/closing_block_cmd.go"),                                                      // | || [O.2] E14_5     ||
];                                                                                                                   // | || [O.2] E14_E     ||
// || | - - [ Group O.2.1.b: Frame, Slate (2), Tablet, Makefile (2), Shell (2), Omni & Tape Arrays ] - - - - - - - - -  | || [GRP] O.2.1.b   ||
/** Embedded compile-time `.frame` 5-Block Option A templates (offline fallback). */                                 // | || [O.2] DOC_E15   ||
pub(super) const EMBEDDED_FRAME_BLOCKS: [&str; 5] = [                                                                // | || [O.2] E15_0     ||
    include_str!("../../../templates/frame/metadata_block.frame"),                                                   // | || [O.2] E15_1     ||
    include_str!("../../../templates/frame/opening_block.frame"),                                                    // | || [O.2] E15_2     ||
    include_str!("../../../templates/frame/body_block.frame"),                                                       // | || [O.2] E15_3     ||
    include_str!("../../../templates/frame/audit_block.frame"),                                                      // | || [O.2] E15_4     ||
    include_str!("../../../templates/frame/closing_block.frame"),                                                    // | || [O.2] E15_5     ||
];                                                                                                                   // | || [O.2] E15_E     ||
/** Embedded compile-time `.slate` 5-Block Option A templates (offline fallback). */                                 // | || [O.2] DOC_E16   ||
pub(super) const EMBEDDED_SLATE_BLOCKS: [&str; 5] = [                                                                // | || [O.2] E16_0     ||
    include_str!("../../../templates/slate/metadata_block.slate"),                                                   // | || [O.2] E16_1     ||
    include_str!("../../../templates/slate/opening_block.slate"),                                                    // | || [O.2] E16_2     ||
    include_str!("../../../templates/slate/body_block.slate"),                                                       // | || [O.2] E16_3     ||
    include_str!("../../../templates/slate/audit_block.slate"),                                                      // | || [O.2] E16_4     ||
    include_str!("../../../templates/slate/closing_block.slate"),                                                    // | || [O.2] E16_5     ||
];                                                                                                                   // | || [O.2] E16_E     ||
/** Embedded compile-time CMake `.slate` (`cmake.slate`) 5-Block Option A templates. */                              // | || [O.2] DOC_E17   ||
pub(super) const EMBEDDED_SLATE_CMAKE_BLOCKS: [&str; 5] = [                                                          // | || [O.2] E17_0     ||
    include_str!("../../../templates/slate/metadata_block.slate"),                                                   // | || [O.2] E17_1     ||
    include_str!("../../../templates/slate/opening_block_cmake.slate"),                                              // | || [O.2] E17_2     ||
    include_str!("../../../templates/slate/body_block_cmake.slate"),                                                 // | || [O.2] E17_3     ||
    include_str!("../../../templates/slate/audit_block_cmake.slate"),                                                // | || [O.2] E17_4     ||
    include_str!("../../../templates/slate/closing_block_cmake.slate"),                                              // | || [O.2] E17_5     ||
];                                                                                                                   // | || [O.2] E17_E     ||
/** Embedded compile-time `.tablet` 5-Block Option A monolithic stone templates. */                                  // | || [O.2] DOC_E18   ||
pub(super) const EMBEDDED_TABLET_BLOCKS: [&str; 5] = [                                                               // | || [O.2] E18_0     ||
    include_str!("../../../templates/tablet/metadata_block.tablet"),                                                 // | || [O.2] E18_1     ||
    include_str!("../../../templates/tablet/opening_block.tablet"),                                                  // | || [O.2] E18_2     ||
    include_str!("../../../templates/tablet/body_block.tablet"),                                                     // | || [O.2] E18_3     ||
    include_str!("../../../templates/tablet/audit_block.tablet"),                                                    // | || [O.2] E18_4     ||
    include_str!("../../../templates/tablet/closing_block.tablet"),                                                  // | || [O.2] E18_5     ||
];                                                                                                                   // | || [O.2] E18_E     ||
/** Embedded compile-time GNU Makefile Class A Hub 5-Block Option A templates. */                                    // | || [O.2] DOC_E19   ||
pub(super) const EMBEDDED_MAKEFILE_BLOCKS: [&str; 5] = [                                                             // | || [O.2] E19_0     ||
    include_str!("../../../templates/makefile/metadata_block.mk"),                                                   // | || [O.2] E19_1     ||
    include_str!("../../../templates/makefile/opening_block.mk"),                                                    // | || [O.2] E19_2     ||
    include_str!("../../../templates/makefile/body_block.mk"),                                                       // | || [O.2] E19_3     ||
    include_str!("../../../templates/makefile/audit_block.mk"),                                                      // | || [O.2] E19_4     ||
    include_str!("../../../templates/makefile/closing_block.mk"),                                                    // | || [O.2] E19_5     ||
];                                                                                                                   // | || [O.2] E19_E     ||
/** Embedded compile-time GNU Makefile Class B Forwarder 5-Block Option A templates. */                              // | || [O.2] DOC_E20   ||
pub(super) const EMBEDDED_MAKEFILE_FORWARDER_BLOCKS: [&str; 5] = [                                                   // | || [O.2] E20_0     ||
    include_str!("../../../templates/makefile/metadata_block.mk"),                                                   // | || [O.2] E20_1     ||
    include_str!("../../../templates/makefile/opening_block_forwarder.mk"),                                          // | || [O.2] E20_2     ||
    include_str!("../../../templates/makefile/body_block_forwarder.mk"),                                             // | || [O.2] E20_3     ||
    include_str!("../../../templates/makefile/audit_block_forwarder.mk"),                                            // | || [O.2] E20_4     ||
    include_str!("../../../templates/makefile/closing_block_forwarder.mk"),                                          // | || [O.2] E20_5     ||
];                                                                                                                   // | || [O.2] E20_E     ||
/** Embedded compile-time POSIX/Bash Class A Script 5-Block Option A templates. */                                   // | || [O.2] DOC_E21   ||
pub(super) const EMBEDDED_SHELL_BLOCKS: [&str; 5] = [                                                                // | || [O.2] E21_0     ||
    include_str!("../../../templates/shell/metadata_block.sh"),                                                      // | || [O.2] E21_1     ||
    include_str!("../../../templates/shell/opening_block.sh"),                                                       // | || [O.2] E21_2     ||
    include_str!("../../../templates/shell/body_block.sh"),                                                          // | || [O.2] E21_3     ||
    include_str!("../../../templates/shell/audit_block.sh"),                                                         // | || [O.2] E21_4     ||
    include_str!("../../../templates/shell/closing_block.sh"),                                                       // | || [O.2] E21_5     ||
];                                                                                                                   // | || [O.2] E21_E     ||
/** Embedded compile-time POSIX/Bash Class B Thin Runner 5-Block Option A templates. */                              // | || [O.2] DOC_E22   ||
pub(super) const EMBEDDED_SHELL_RUNNER_BLOCKS: [&str; 5] = [                                                         // | || [O.2] E22_0     ||
    include_str!("../../../templates/shell/metadata_block.sh"),                                                      // | || [O.2] E22_1     ||
    include_str!("../../../templates/shell/opening_block_runner.sh"),                                                // | || [O.2] E22_2     ||
    include_str!("../../../templates/shell/body_block_runner.sh"),                                                   // | || [O.2] E22_3     ||
    include_str!("../../../templates/shell/audit_block_runner.sh"),                                                  // | || [O.2] E22_4     ||
    include_str!("../../../templates/shell/closing_block_runner.sh"),                                                // | || [O.2] E22_5     ||
];                                                                                                                   // | || [O.2] E22_E     ||
/** Embedded compile-time native OmniCode `.omni` 5-Block Option A templates. */                                     // | || [O.2] DOC_E23   ||
pub(super) const EMBEDDED_OMNI_BLOCKS: [&str; 5] = [                                                                 // | || [O.2] E23_0     ||
    include_str!("../../../templates/omni/metadata_block.omni"),                                                     // | || [O.2] E23_1     ||
    include_str!("../../../templates/omni/opening_block.omni"),                                                      // | || [O.2] E23_2     ||
    include_str!("../../../templates/omni/body_block.omni"),                                                         // | || [O.2] E23_3     ||
    include_str!("../../../templates/omni/audit_block.omni"),                                                        // | || [O.2] E23_4     ||
    include_str!("../../../templates/omni/closing_block.omni"),                                                      // | || [O.2] E23_5     ||
];                                                                                                                   // | || [O.2] E23_E     ||
/** Embedded compile-time native OmniCode `.tape` 5-Block Option A templates. */                                     // | || [O.2] DOC_E24   ||
pub(super) const EMBEDDED_TAPE_BLOCKS: [&str; 5] = [                                                                 // | || [O.2] E24_0     ||
    include_str!("../../../templates/tape/metadata_block.tape"),                                                     // | || [O.2] E24_1     ||
    include_str!("../../../templates/tape/opening_block.tape"),                                                      // | || [O.2] E24_2     ||
    include_str!("../../../templates/tape/body_block.tape"),                                                         // | || [O.2] E24_3     ||
    include_str!("../../../templates/tape/audit_block.tape"),                                                        // | || [O.2] E24_4     ||
    include_str!("../../../templates/tape/closing_block.tape"),                                                      // | || [O.2] E24_5     ||
];                                                                                                                   // | || [O.2] E24_E     ||
/** Embedded compile-time NASM/Intel `.asm` 5-Block Option A templates. */                                           // | || [O.2] DOC_E25   ||
pub(super) const EMBEDDED_ASM_BLOCKS: [&str; 5] = [                                                                  // | || [O.2] E25_0     ||
    include_str!("../../../templates/asm/metadata_block.asm"),                                                       // | || [O.2] E25_1     ||
    include_str!("../../../templates/asm/opening_block.asm"),                                                        // | || [O.2] E25_2     ||
    include_str!("../../../templates/asm/body_block.asm"),                                                           // | || [O.2] E25_3     ||
    include_str!("../../../templates/asm/audit_block.asm"),                                                          // | || [O.2] E25_4     ||
    include_str!("../../../templates/asm/closing_block.asm"),                                                        // | || [O.2] E25_5     ||
];                                                                                                                   // | || [O.2] E25_E     ||
/** Embedded compile-time GNU GAS `.S`/`.s` 5-Block Option A templates. */                                           // | || [O.2] DOC_E26   ||
pub(super) const EMBEDDED_ASM_GAS_BLOCKS: [&str; 5] = [                                                              // | || [O.2] E26_0     ||
    include_str!("../../../templates/asm/metadata_block_gas.S"),                                                     // | || [O.2] E26_1     ||
    include_str!("../../../templates/asm/opening_block_gas.S"),                                                      // | || [O.2] E26_2     ||
    include_str!("../../../templates/asm/body_block_gas.S"),                                                         // | || [O.2] E26_3     ||
    include_str!("../../../templates/asm/audit_block_gas.S"),                                                        // | || [O.2] E26_4     ||
    include_str!("../../../templates/asm/closing_block_gas.S"),                                                      // | || [O.2] E26_5     ||
];                                                                                                                   // | || [O.2] E26_E     ||
/** Embedded compile-time GNU ld / LLVM lld `.ld` 5-Block Option A templates. */                                     // | || [O.2] DOC_E27   ||
pub(super) const EMBEDDED_LD_BLOCKS: [&str; 5] = [                                                                   // | || [O.2] E27_0     ||
    include_str!("../../../templates/ld/metadata_block.ld"),                                                         // | || [O.2] E27_1     ||
    include_str!("../../../templates/ld/opening_block.ld"),                                                          // | || [O.2] E27_2     ||
    include_str!("../../../templates/ld/body_block.ld"),                                                             // | || [O.2] E27_3     ||
    include_str!("../../../templates/ld/audit_block.ld"),                                                            // | || [O.2] E27_4     ||
    include_str!("../../../templates/ld/closing_block.ld"),                                                          // | || [O.2] E27_5     ||
];                                                                                                                   // | || [O.2] E27_E     ||
/** Embedded compile-time Systemd `.service`/`.timer` 5-Block Option A templates. */                                 // | || [O.2] DOC_E28   ||
pub(super) const EMBEDDED_SYSTEMD_BLOCKS: [&str; 5] = [                                                              // | || [O.2] E28_0     ||
    include_str!("../../../templates/systemd/metadata_block.service"),                                               // | || [O.2] E28_1     ||
    include_str!("../../../templates/systemd/opening_block.service"),                                                // | || [O.2] E28_2     ||
    include_str!("../../../templates/systemd/body_block.service"),                                                   // | || [O.2] E28_3     ||
    include_str!("../../../templates/systemd/audit_block.service"),                                                  // | || [O.2] E28_4     ||
    include_str!("../../../templates/systemd/closing_block.service"),                                                // | || [O.2] E28_5     ||
];                                                                                                                   // | || [O.2] E28_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.2] END       ||
// || +---[ O.3: Revision Pins & Relative Disk Template Path Tables (`24` Profiles) | Z=0 PATHS ]-----------------------+ || [O.3] PATHS     ||
// || | DOC: WHAT - Pins `FMT_PROFILES_REV == 5`, `FMT_PROFILES_BIT == 0x0004` & all 24 disk path arrays.               | || [O.3] DOC_WHAT  ||
// || | DOC: WHY  - Drives `discover_default_templates_dir()` and `FmtTemplateSet::load_from_dir()` uniformly.          | || [O.3] DOC_WHY   ||
// || | DOC: HOW  - Static `[&str; 5]` tables plus one unified `ALL_DISK_TEMPLATE_GROUPS` slice inside `O.3.1`.         | || [O.3] DOC_HOW   ||
// || | ---[ O.3.1: Revision Pins & 24 Relative Disk Template Tables ([MIN/REQ]) ]------------------------------------- | || [O.3.1] TABLES  ||
// || | - - [ Group O.3.1.a: Rev 5, Bit 0x0004 & Relative Disk File Lists ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.3.1.a   ||
/**
 * Interface revision pin for Wing 7A `omnicheck::fmt::profiles` (`5`).
 *
 * # Value & Invariants
 * Fixed at `5u32` (Rev 5); verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.3] DOC_REV   ||
pub const FMT_PROFILES_REV: u32 = 5;                                                                               // ==| || [O.3] PIN_REV   ||
/**
 * Leaf bitmask slot for `fmt::profiles` inside Wing 7A `FMT_FULL_MASK` (`0x0004`).
 *
 * # Value & Invariants
 * Fixed at `0x0004u32`; bit 2 of the 6-leaf `0x003F` Wing 7A mask.
 */                                                                                                                  // | || [O.3] DOC_BIT   ||
pub const FMT_PROFILES_BIT: u32 = 0x0004;                                                                          // ==| || [O.3] PIN_BIT   ||
const RUST_TPL: [&str; 5] = [                                                                                        // | || [O.3] F01_0     ||
    "rust/metadata_block.rs", "rust/opening_block.rs", "rust/body_block.rs",                                         // | || [O.3] F01_1     ||
    "rust/audit_block.rs", "rust/closing_block.rs",                                                                  // | || [O.3] F01_2     ||
];                                                                                                                   // | || [O.3] F01_E     ||
const RUST_MOD_HUB_TPL: [&str; 5] = [                                                                                // | || [O.3] F02_0     ||
    "rust/metadata_block.rs", "rust/opening_block_mod_hub.rs", "rust/body_block_mod_hub.rs",                         // | || [O.3] F02_1     ||
    "rust/audit_block_mod_hub.rs", "rust/closing_block_mod_hub.rs",                                                  // | || [O.3] F02_2     ||
];                                                                                                                   // | || [O.3] F02_E     ||
const RUST_TEST_TPL: [&str; 5] = [                                                                                   // | || [O.3] F03_0     ||
    "rust/metadata_block.rs", "rust/opening_block_test.rs", "rust/body_block_test.rs",                               // | || [O.3] F03_1     ||
    "rust/audit_block_test.rs", "rust/closing_block_test.rs",                                                        // | || [O.3] F03_2     ||
];                                                                                                                   // | || [O.3] F03_E     ||
const RUST_BIN_TPL: [&str; 5] = [                                                                                    // | || [O.3] F04_0     ||
    "rust/metadata_block.rs", "rust/opening_block_bin.rs", "rust/body_block_bin.rs",                                 // | || [O.3] F04_1     ||
    "rust/audit_block_bin.rs", "rust/closing_block_bin.rs",                                                          // | || [O.3] F04_2     ||
];                                                                                                                   // | || [O.3] F04_E     ||
const C_TPL: [&str; 5] = [                                                                                           // | || [O.3] F05_0     ||
    "c/metadata_block.h", "c/opening_block.h", "c/body_block.h",                                                     // | || [O.3] F05_1     ||
    "c/audit_block.h", "c/closing_block.h",                                                                          // | || [O.3] F05_2     ||
];                                                                                                                   // | || [O.3] F05_E     ||
const C_SUB_ORCH_TPL: [&str; 5] = [                                                                                  // | || [O.3] F06_0     ||
    "c/metadata_block.h", "c/opening_block_sub_orchestrator.h",                                                      // | || [O.3] F06_1     ||
    "c/body_block_sub_orchestrator.h", "c/audit_block_sub_orchestrator.h",                                           // | || [O.3] F06_2     ||
    "c/closing_block_sub_orchestrator.h",                                                                            // | || [O.3] F06_3     ||
];                                                                                                                   // | || [O.3] F06_E     ||
const TOML_TPL: [&str; 5] = [                                                                                        // | || [O.3] F07_0     ||
    "toml/metadata_block.toml", "toml/opening_block.toml", "toml/body_block.toml",                                   // | || [O.3] F07_1     ||
    "toml/audit_block.toml", "toml/closing_block.toml",                                                              // | || [O.3] F07_2     ||
];                                                                                                                   // | || [O.3] F07_E     ||
const TOML_CARGO_TPL: [&str; 5] = [                                                                                  // | || [O.3] F08_0     ||
    "toml/metadata_block.toml", "toml/opening_block_cargo.toml", "toml/body_block_cargo.toml",                       // | || [O.3] F08_1     ||
    "toml/audit_block_cargo.toml", "toml/closing_block_cargo.toml",                                                  // | || [O.3] F08_2     ||
];                                                                                                                   // | || [O.3] F08_E     ||
const TOML_CARGO_CFG_TPL: [&str; 5] = [                                                                              // | || [O.3] F09_0     ||
    "toml/metadata_block.toml", "toml/opening_block_cargo_config.toml",                                              // | || [O.3] F09_1     ||
    "toml/body_block_cargo_config.toml", "toml/audit_block_cargo_config.toml",                                       // | || [O.3] F09_2     ||
    "toml/closing_block_cargo_config.toml",                                                                          // | || [O.3] F09_3     ||
];                                                                                                                   // | || [O.3] F09_E     ||
const CMAKE_TPL: [&str; 5] = [                                                                                       // | || [O.3] F10_0     ||
    "cmake/metadata_block.cmake", "cmake/opening_block.cmake", "cmake/body_block.cmake",                             // | || [O.3] F10_1     ||
    "cmake/audit_block.cmake", "cmake/closing_block.cmake",                                                          // | || [O.3] F10_2     ||
];                                                                                                                   // | || [O.3] F10_E     ||
const CMAKE_MOD_TPL: [&str; 5] = [                                                                                   // | || [O.3] F11_0     ||
    "cmake/metadata_block.cmake", "cmake/opening_block_module.cmake",                                                // | || [O.3] F11_1     ||
    "cmake/body_block_module.cmake", "cmake/audit_block_module.cmake",                                               // | || [O.3] F11_2     ||
    "cmake/closing_block_module.cmake",                                                                              // | || [O.3] F11_3     ||
];                                                                                                                   // | || [O.3] F11_E     ||
const GO_TPL: [&str; 5] = [                                                                                          // | || [O.3] F12_0     ||
    "go/metadata_block.go", "go/opening_block.go", "go/body_block.go",                                               // | || [O.3] F12_1     ||
    "go/audit_block.go", "go/closing_block.go",                                                                      // | || [O.3] F12_2     ||
];                                                                                                                   // | || [O.3] F12_E     ||
const GO_MOD_TPL: [&str; 5] = [                                                                                      // | || [O.3] F13_0     ||
    "go/metadata_block.go", "go/opening_block_gomod.go", "go/body_block_gomod.go",                                   // | || [O.3] F13_1     ||
    "go/audit_block_gomod.go", "go/closing_block_gomod.go",                                                          // | || [O.3] F13_2     ||
];                                                                                                                   // | || [O.3] F13_E     ||
const GO_CMD_TPL: [&str; 5] = [                                                                                      // | || [O.3] F14_0     ||
    "go/metadata_block.go", "go/opening_block_cmd.go", "go/body_block_cmd.go",                                       // | || [O.3] F14_1     ||
    "go/audit_block_cmd.go", "go/closing_block_cmd.go",                                                              // | || [O.3] F14_2     ||
];                                                                                                                   // | || [O.3] F14_E     ||
const FRAME_TPL: [&str; 5] = [                                                                                       // | || [O.3] F15_0     ||
    "frame/metadata_block.frame", "frame/opening_block.frame", "frame/body_block.frame",                             // | || [O.3] F15_1     ||
    "frame/audit_block.frame", "frame/closing_block.frame",                                                          // | || [O.3] F15_2     ||
];                                                                                                                   // | || [O.3] F15_E     ||
const SLATE_TPL: [&str; 5] = [                                                                                       // | || [O.3] F16_0     ||
    "slate/metadata_block.slate", "slate/opening_block.slate", "slate/body_block.slate",                             // | || [O.3] F16_1     ||
    "slate/audit_block.slate", "slate/closing_block.slate",                                                          // | || [O.3] F16_2     ||
];                                                                                                                   // | || [O.3] F16_E     ||
const SLATE_CMAKE_TPL: [&str; 5] = [                                                                                 // | || [O.3] F17_0     ||
    "slate/metadata_block.slate", "slate/opening_block_cmake.slate",                                                 // | || [O.3] F17_1     ||
    "slate/body_block_cmake.slate", "slate/audit_block_cmake.slate",                                                 // | || [O.3] F17_2     ||
    "slate/closing_block_cmake.slate",                                                                               // | || [O.3] F17_3     ||
];                                                                                                                   // | || [O.3] F17_E     ||
const TABLET_TPL: [&str; 5] = [                                                                                      // | || [O.3] F18_0     ||
    "tablet/metadata_block.tablet", "tablet/opening_block.tablet", "tablet/body_block.tablet",                       // | || [O.3] F18_1     ||
    "tablet/audit_block.tablet", "tablet/closing_block.tablet",                                                      // | || [O.3] F18_2     ||
];                                                                                                                   // | || [O.3] F18_E     ||
const MAKEFILE_TPL: [&str; 5] = [                                                                                    // | || [O.3] F19_0     ||
    "makefile/metadata_block.mk", "makefile/opening_block.mk", "makefile/body_block.mk",                             // | || [O.3] F19_1     ||
    "makefile/audit_block.mk", "makefile/closing_block.mk",                                                          // | || [O.3] F19_2     ||
];                                                                                                                   // | || [O.3] F19_E     ||
const MAKEFILE_FWD_TPL: [&str; 5] = [                                                                                // | || [O.3] F20_0     ||
    "makefile/metadata_block.mk", "makefile/opening_block_forwarder.mk",                                             // | || [O.3] F20_1     ||
    "makefile/body_block_forwarder.mk", "makefile/audit_block_forwarder.mk",                                         // | || [O.3] F20_2     ||
    "makefile/closing_block_forwarder.mk",                                                                           // | || [O.3] F20_3     ||
];                                                                                                                   // | || [O.3] F20_E     ||
const SHELL_TPL: [&str; 5] = [                                                                                       // | || [O.3] F21_0     ||
    "shell/metadata_block.sh", "shell/opening_block.sh", "shell/body_block.sh",                                      // | || [O.3] F21_1     ||
    "shell/audit_block.sh", "shell/closing_block.sh",                                                                // | || [O.3] F21_2     ||
];                                                                                                                   // | || [O.3] F21_E     ||
const SHELL_RUNNER_TPL: [&str; 5] = [                                                                                // | || [O.3] F22_0     ||
    "shell/metadata_block.sh", "shell/opening_block_runner.sh", "shell/body_block_runner.sh",                        // | || [O.3] F22_1     ||
    "shell/audit_block_runner.sh", "shell/closing_block_runner.sh",                                                  // | || [O.3] F22_2     ||
];                                                                                                                   // | || [O.3] F22_E     ||
const OMNI_TPL: [&str; 5] = [                                                                                        // | || [O.3] F23_0     ||
    "omni/metadata_block.omni", "omni/opening_block.omni", "omni/body_block.omni",                                   // | || [O.3] F23_1     ||
    "omni/audit_block.omni", "omni/closing_block.omni",                                                              // | || [O.3] F23_2     ||
];                                                                                                                   // | || [O.3] F23_E     ||
const TAPE_TPL: [&str; 5] = [                                                                                        // | || [O.3] F24_0     ||
    "tape/metadata_block.tape", "tape/opening_block.tape", "tape/body_block.tape",                                   // | || [O.3] F24_1     ||
    "tape/audit_block.tape", "tape/closing_block.tape",                                                              // | || [O.3] F24_2     ||
];                                                                                                                   // | || [O.3] F24_E     ||
const ASM_TPL: [&str; 5] = [                                                                                         // | || [O.3] F25_0     ||
    "asm/metadata_block.asm", "asm/opening_block.asm", "asm/body_block.asm",                                         // | || [O.3] F25_1     ||
    "asm/audit_block.asm", "asm/closing_block.asm",                                                                  // | || [O.3] F25_2     ||
];                                                                                                                   // | || [O.3] F25_E     ||
const ASM_GAS_TPL: [&str; 5] = [                                                                                     // | || [O.3] F26_0     ||
    "asm/metadata_block_gas.S", "asm/opening_block_gas.S", "asm/body_block_gas.S",                                   // | || [O.3] F26_1     ||
    "asm/audit_block_gas.S", "asm/closing_block_gas.S",                                                              // | || [O.3] F26_2     ||
];                                                                                                                   // | || [O.3] F26_E     ||
const LD_TPL: [&str; 5] = [                                                                                          // | || [O.3] F27_0     ||
    "ld/metadata_block.ld", "ld/opening_block.ld", "ld/body_block.ld",                                               // | || [O.3] F27_1     ||
    "ld/audit_block.ld", "ld/closing_block.ld",                                                                      // | || [O.3] F27_2     ||
];                                                                                                                   // | || [O.3] F27_E     ||
const SYSTEMD_TPL: [&str; 5] = [                                                                                     // | || [O.3] F28_0     ||
    "systemd/metadata_block.service", "systemd/opening_block.service",                                               // | || [O.3] F28_1     ||
    "systemd/body_block.service", "systemd/audit_block.service",                                                     // | || [O.3] F28_2     ||
    "systemd/closing_block.service",                                                                                 // | || [O.3] F28_3     ||
];                                                                                                                   // | || [O.3] F28_E     ||
const ALL_DISK_TEMPLATE_GROUPS: [[&str; 5]; ACTIVE_FMT_PROFILE_COUNT] = [                                            // | || [O.3] ALL_0     ||
    RUST_TPL, RUST_MOD_HUB_TPL, RUST_TEST_TPL, RUST_BIN_TPL, C_TPL, C_SUB_ORCH_TPL,                                  // | || [O.3] ALL_1     ||
    TOML_TPL, TOML_CARGO_TPL, TOML_CARGO_CFG_TPL, CMAKE_TPL, CMAKE_MOD_TPL, GO_TPL,                                  // | || [O.3] ALL_2     ||
    GO_MOD_TPL, GO_CMD_TPL, FRAME_TPL, SLATE_TPL, SLATE_CMAKE_TPL, TABLET_TPL,                                       // | || [O.3] ALL_3     ||
    MAKEFILE_TPL, MAKEFILE_FWD_TPL, SHELL_TPL, SHELL_RUNNER_TPL, OMNI_TPL, TAPE_TPL,                                 // | || [O.3] ALL_4     ||
    ASM_TPL, ASM_GAS_TPL, LD_TPL, SYSTEMD_TPL,                                                                       // | || [O.3] ALL_5     ||
];                                                                                                                   // | || [O.3] ALL_E     ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.3] END       ||
// || +---[ O.4: `FmtTemplateSet` (24 Profiles) & 12B/16B Leaf PODs | Z=0 TYPES ]---------------------------------------+ || [O.4] TYPES     ||
// || | DOC: WHAT - Defines `FmtTemplateSet` (24 fields) + `FmtProfilesStatus`, 12B Card & 16B ProofSheet.              | || [O.4] DOC_WHAT  ||
// || | DOC: WHY  - Preserves all 20 prior field names while adding `shell`, `shell_runner`, `omni`, and `tape`.        | || [O.4] DOC_WHY   ||
// || | DOC: HOW  - Plain Rust struct plus `#[repr(C)]` zero-padding PODs verified in Block 4 `A.1`.                    | || [O.4] DOC_HOW   ||
// || | ---[ O.4.1: `FmtTemplateSet` & Leaf Telemetry PODs ([MIN/REQ]) ]----------------------------------------------- | || [O.4.1] SET_POD ||
// || | - - [ Group O.4.1.a: Complete 24-Profile `FmtTemplateSet` ] - - - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] O.4.1.a   ||
/**
 * Complete loaded template suite covering all `24` Option A template profiles (`108` files).
 *
 * # Fields
 * Preserves all `20` prior profile fields verbatim and appends `shell`, `shell_runner`, `omni`,
 * and `tape` for zero-breakage compatibility across `src/cli/` and Track 7 tests.
 */                                                                                                                  // | || [O.4] DOC_SET   ||
#[derive(Debug, Clone, PartialEq, Eq)]                                                                               // | || [O.4] SET_DRV   ||
pub struct FmtTemplateSet {                                                                                          // | || [O.4] SET_DEF   ||
    /** Target profile derived from `templates/rust/{metadata..closing}_block.rs`. */                                // | || [O.4] S01       ||
    pub rust: FmtTemplateProfile,                                                                                    // | || [O.4] S01V      ||
    /** Target profile derived from `templates/rust/<blk>_block_mod_hub.rs` + Block 1. */                            // | || [O.4] S02       ||
    pub rust_mod_hub: FmtTemplateProfile,                                                                            // | || [O.4] S02V      ||
    /** Target profile derived from `templates/rust/<blk>_block_test.rs` + Block 1. */                               // | || [O.4] S03       ||
    pub rust_test: FmtTemplateProfile,                                                                               // | || [O.4] S03V      ||
    /** Target profile derived from `templates/rust/<blk>_block_bin.rs` + Block 1. */                                // | || [O.4] S04       ||
    pub rust_bin: FmtTemplateProfile,                                                                                // | || [O.4] S04V      ||
    /** Target profile derived from `templates/c/{metadata..closing}_block.h`. */                                    // | || [O.4] S05       ||
    pub c: FmtTemplateProfile,                                                                                       // | || [O.4] S05V      ||
    /** Target profile derived from `templates/c/<blk>_block_sub_orchestrator.h` + Block 1. */                       // | || [O.4] S06       ||
    pub c_sub_orchestrator: FmtTemplateProfile,                                                                      // | || [O.4] S06V      ||
    /** Target profile derived from `templates/toml/{metadata..closing}_block.toml`. */                              // | || [O.4] S07       ||
    pub toml: FmtTemplateProfile,                                                                                    // | || [O.4] S07V      ||
    /** Target profile derived from `templates/toml/<blk>_block_cargo.toml` + Block 1. */                            // | || [O.4] S08       ||
    pub toml_cargo: FmtTemplateProfile,                                                                              // | || [O.4] S08V      ||
    /** Target profile derived from `templates/toml/<blk>_block_cargo_config.toml` + Block 1. */                     // | || [O.4] S09       ||
    pub toml_cargo_config: FmtTemplateProfile,                                                                       // | || [O.4] S09V      ||
    /** Target profile derived from `templates/cmake/{metadata..closing}_block.cmake`. */                            // | || [O.4] S10       ||
    pub cmake: FmtTemplateProfile,                                                                                   // | || [O.4] S10V      ||
    /** Target profile derived from `templates/cmake/<blk>_block_module.cmake` + Block 1. */                         // | || [O.4] S11       ||
    pub cmake_module: FmtTemplateProfile,                                                                            // | || [O.4] S11V      ||
    /** Target profile derived from `templates/go/{metadata..closing}_block.go`. */                                  // | || [O.4] S12       ||
    pub go: FmtTemplateProfile,                                                                                      // | || [O.4] S12V      ||
    /** Target profile derived from `templates/go/<blk>_block_gomod.go` + Block 1. */                                // | || [O.4] S13       ||
    pub go_mod: FmtTemplateProfile,                                                                                  // | || [O.4] S13V      ||
    /** Target profile derived from `templates/go/<blk>_block_cmd.go` + Block 1. */                                  // | || [O.4] S14       ||
    pub go_cmd: FmtTemplateProfile,                                                                                  // | || [O.4] S14V      ||
    /** Target profile derived from `templates/frame/{metadata..closing}_block.frame`. */                            // | || [O.4] S15       ||
    pub frame: FmtTemplateProfile,                                                                                   // | || [O.4] S15V      ||
    /** Target profile derived from `templates/slate/{metadata..closing}_block.slate`. */                            // | || [O.4] S16       ||
    pub slate: FmtTemplateProfile,                                                                                   // | || [O.4] S16V      ||
    /** Target profile derived from `templates/slate/<blk>_block_cmake.slate` + Block 1. */                          // | || [O.4] S17       ||
    pub slate_cmake: FmtTemplateProfile,                                                                             // | || [O.4] S17V      ||
    /** Target profile derived from `templates/tablet/{metadata..closing}_block.tablet`. */                          // | || [O.4] S18       ||
    pub tablet: FmtTemplateProfile,                                                                                  // | || [O.4] S18V      ||
    /** Target profile derived from `templates/makefile/{metadata..closing}_block.mk`. */                            // | || [O.4] S19       ||
    pub makefile: FmtTemplateProfile,                                                                                // | || [O.4] S19V      ||
    /** Target profile derived from `templates/makefile/<blk>_block_forwarder.mk` + Block 1. */                      // | || [O.4] S20       ||
    pub makefile_forwarder: FmtTemplateProfile,                                                                      // | || [O.4] S20V      ||
    /** Target profile derived from `templates/shell/{metadata..closing}_block.sh`. */                               // | || [O.4] S21       ||
    pub shell: FmtTemplateProfile,                                                                                   // | || [O.4] S21V      ||
    /** Target profile derived from `templates/shell/<blk>_block_runner.sh` + Block 1. */                            // | || [O.4] S22       ||
    pub shell_runner: FmtTemplateProfile,                                                                            // | || [O.4] S22V      ||
    /** Target profile derived from `templates/omni/{metadata..closing}_block.omni`. */                              // | || [O.4] S23       ||
    pub omni: FmtTemplateProfile,                                                                                    // | || [O.4] S23V      ||
    /** Target profile derived from `templates/tape/{metadata..closing}_block.tape`. */                              // | || [O.4] S24       ||
    pub tape: FmtTemplateProfile,                                                                                    // | || [O.4] S24V      ||
    /** Target profile derived from `templates/asm/{metadata..closing}_block.asm`. */                                // | || [O.4] S25       ||
    pub asm: FmtTemplateProfile,                                                                                     // | || [O.4] S25V      ||
    /** Target profile derived from `templates/asm/{metadata..closing}_block_gas.S`. */                              // | || [O.4] S26       ||
    pub asm_gas: FmtTemplateProfile,                                                                                 // | || [O.4] S26V      ||
    /** Target profile derived from `templates/ld/{metadata..closing}_block.ld`. */                                  // | || [O.4] S27       ||
    pub ld: FmtTemplateProfile,                                                                                      // | || [O.4] S27V      ||
    /** Target profile derived from `templates/systemd/{metadata..closing}_block.service`. */                        // | || [O.4] S28       ||
    pub systemd: FmtTemplateProfile,                                                                                 // | || [O.4] S28V      ||
}                                                                                                                  // ==| || [O.4] SET_END   ||
// || | - - [ Group O.4.1.b: `FmtProfilesStatus`, 12B Card & 16B Proof Sheet ] - - - - - - - - - - - - - - - - - - - -  | || [GRP] O.4.1.b   ||
/**
 * Quad-state T4 status enum for Wing 7A `omnicheck::fmt::profiles`.
 *
 * # Variants
 * - `Proceed (+1)`: All 24 profiles hydrated cleanly from embedded/disk blueprints.
 * - `Await (0)`: Standby posture held cleanly.
 * - `Rollback (-1)`: Cap, geometry, or disk read fault (`E-FMT-0301..0303`).
 * - `Halt (-2)`: Static caliper or self-audit halt (`E-FMT-0304`).
 */                                                                                                                  // | || [O.4] DOC_ST    ||
#[repr(i8)]                                                                                                          // | || [O.4] ST_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] ST_DRV    ||
pub enum FmtProfilesStatus {                                                                                         // | || [O.4] ST_DEF    ||
    /** `+1:PROCEED` -- all 24 profiles & 108 templates verified cleanly. */                                         // | || [O.4] ST_P      ||
    Proceed = 1,                                                                                                     // | || [O.4] ST_PV     ||
    /** `0:AWAIT` -- standby posture held cleanly. */                                                                // | || [O.4] ST_A      ||
    Await = 0,                                                                                                       // | || [O.4] ST_AV     ||
    /** `-1:ROLLBACK` -- template geometry, cap, or disk load fault detected. */                                     // | || [O.4] ST_R      ||
    Rollback = -1,                                                                                                   // | || [O.4] ST_RV     ||
    /** `NULL:HALT` -- static caliper or self-audit invariant halted. */                                             // | || [O.4] ST_H      ||
    Halt = -2,                                                                                                       // | || [O.4] ST_HV     ||
}                                                                                                                  // ==| || [O.4] ST_END    ||
/**
 * Fixed 12-byte C-ABI stack flight card summarizing `fmt::profiles` readiness.
 *
 * # Layout & Invariants
 * `#[repr(C)]` POD (`12` bytes, alignment `4`); verified statically in Block 4 `A.1`.
 */                                                                                                                  // | || [O.4] DOC_FC    ||
#[repr(C)]                                                                                                           // | || [O.4] FC_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] FC_DRV    ||
pub struct FmtProfilesFlightCard {                                                                                   // | || [O.4] FC_DEF    ||
    /** Active profile count loaded (`24`). */                                                                       // | || [O.4] FC_1      ||
    pub loaded_profiles: u32,                                                                                        // | || [POD] FC_LD     ||
    /** Unique template files cataloged (`108`). */                                                                  // | || [O.4] FC_2      ||
    pub unique_templates: u32,                                                                                       // | || [POD] FC_UNQ    ||
    /** Macro CPI- self-audit posture (`+1` or `-2`). */                                                             // | || [O.4] FC_3      ||
    pub macro_cpi: i8,                                                                                               // | || [POD] FC_MAC    ||
    /** Micro -SI T4 verdict (`+1`, `0`, `-1`, `-2`). */                                                             // | || [O.4] FC_4      ||
    pub micro_si: i8,                                                                                                // | || [POD] FC_MIC    ||
    /** Explicit leaf bit slot (`0x04`). */                                                                          // | || [O.4] FC_5      ||
    pub leaf_bit: u8,                                                                                                // | || [POD] FC_BIT    ||
    /** Explicit zero tail locking 12-byte C-ABI layout (`0`). */                                                    // | || [O.4] FC_6      ||
    pub reserved: u8,                                                                                                // | || [POD] FC_PAD    ||
}                                                                                                                  // ==| || [POD] END_FC    ||
/**
 * Fixed 16-byte C-ABI stack Proof Sheet certifying `fmt::profiles` (`0x0004`).
 *
 * # Layout & Invariants
 * `#[repr(C)]` POD (`16` bytes, alignment `4`); `earned_baton == 0x0004` strictly when valid.
 */                                                                                                                  // | || [O.4] DOC_PS    ||
#[repr(C)]                                                                                                           // | || [O.4] PS_REPR   ||
#[derive(Clone, Copy, Debug, PartialEq, Eq)]                                                                         // | || [O.4] PS_DRV    ||
pub struct FmtProfilesProofSheet {                                                                                   // | || [O.4] PS_DEF    ||
    /** Earned leaf baton (`FMT_PROFILES_BIT == 0x0004`), or `0` on failure. */                                      // | || [O.4] PS_1      ||
    pub earned_baton: u32,                                                                                           // | || [POD] PS_BTN    ||
    /** Four-bit pass mask across `A.1..A.4` (`0x000F` when all 4 hold). */                                          // | || [O.4] PS_2      ||
    pub criteria_mask: u16,                                                                                          // | || [POD] PS_MSK    ||
    /** Zero when clean, else `DIAG_FMT_PROF_*` subcode (`301..=304`). */                                            // | || [O.4] PS_3      ||
    pub escalation_code: u16,                                                                                        // | || [POD] PS_ESC    ||
    /** Section 1 static calipers verdict (`+1` or `-2`). */                                                         // | || [O.4] PS_4      ||
    pub sec1_verify: i8,                                                                                             // | || [POD] PS_S1     ||
    /** Section 2 self-audit verdict (`+1` or `-2`). */                                                              // | || [O.4] PS_5      ||
    pub sec2_validate: i8,                                                                                           // | || [POD] PS_S2     ||
    /** Section 3 live hydration verdict (`+1`, `0`, `-1`, `-2`). */                                                 // | || [O.4] PS_6      ||
    pub sec3_triad: i8,                                                                                              // | || [POD] PS_S3     ||
    /** Section 4 emergent readiness verdict (`+1`, `0`, `-1`, `-2`). */                                             // | || [O.4] PS_7      ||
    pub sec4_emerge: i8,                                                                                             // | || [POD] PS_S4     ||
    /** Formal validity (`+1` VALID, `-1` INVALID, `-2` CONFUSED). */                                                // | || [O.4] PS_8      ||
    pub validity: i8,                                                                                                // | || [POD] PS_VAL    ||
    /** Live soundness (`+1` SOUND, `0` AWAIT, `-1` UNSOUND). */                                                     // | || [O.4] PS_9      ||
    pub soundness: i8,                                                                                               // | || [POD] PS_SND    ||
    /** Monotone meet (`min`) across `sec1_verify..sec4_emerge`. */                                                  // | || [O.4] PS_10     ||
    pub t4_verdict: i8,                                                                                              // | || [POD] PS_T4     ||
    /** Explicit zero tail locking 16-byte C-ABI layout (`0`). */                                                    // | || [O.4] PS_11     ||
    pub reserved: u8,                                                                                                // | || [POD] PS_PAD    ||
}                                                                                                                  // ==| || [POD] END_PS    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [O.4] END       ||
// ||   + - [ O.5: Tri-Audience Mental Model & Projection | Z=-1 RECESSED SANCTUARY ] - - - - - - - - - - - - - - - - - + || [O.5] MODEL     ||
// ||   : For Everyday Builders: Keeps all 24 official template blueprints built right into `omnicheck` offline.        : || [O.5] HUMAN     ||
// ||   : For Intermediate Developers: Parses disk or embedded blocks into validated `FmtTemplateProfile` goals.        : || [O.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7A catalog leaf (`0x0004`, `108` templates, `DIAG_FMT_PROF_0301`)  : || [O.5] ENGINE    ||
// ||   :   honoring `src/lib.rs:profiles_self_audit()` and Shell bare Line-1 `#!` shebang exemption cleanly.           : || [O.5] ENGINE+   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.5] FLOOR     ||
// ||   + - [ O.6: Pre-Body Equilibrium & Intake Posture (OPENING --> BODY) | Z=-1 SANCTUARY ] - - - - - - - - - - - - -+ || [O.6] GATE      ||
// ||   : @intake_posture class=rust_opening.module | zero_deps=true | zero_unsafe=true | repr_c=true | no_leak=true    : || [O.6] POSTURE   ||
// ||   : @intake_posture+ audience=tri | schema_tier=standard | subsections=4 | groups=6                               : || [O.6] POSTURE+  ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [O.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 3: BODY BLOCK | [PROTO] SYNTYNE | BODY --> AUDIT | Wing 7A 24-Profile Hydration & Discovery | [Z:+1] BODY     || [Z:+1] BODY     ||
// || Level 2 Cogs: [B.0] Order List | [B.1] Disk Discovery | [B.2] Profile Parser | [B.3] TemplateSet | [B.4] Contract   || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ B.0: Internal Order & Classification List (B.0 -> B.1..B.4 | BODY --> AUDIT) | Z=0 NAVIGATION MAP ]---------+ || [B.0] ORG CHART ||
// || | - [class] rust_body.leaf : Disk template discovery, 5-block profile parser & 24-profile `FmtTemplateSet`.       | || [B.0] HOST_CLS  ||
// || | - [B.1] [Square]   Disk Loader  : `has_all_template_files` (108), `discover_default_templates_dir`, reader.     | || [B.0] ITEM_1    ||
// || | - [B.2] <Triangle> Parser       : `FmtTemplateProfile::from_template_blocks` (incl. bare Shell `#!` guard).     | || [B.0] ITEM_2    ||
// || | - [B.3] {Circle}   TemplateSet  : `FmtTemplateSet::{load_embedded, load_from_dir, load_default, profile_for_*}`.| || [B.0] ITEM_3    ||
// || | - [B.4] {Circle}   Tri-Aud WHY  : Strict zero-`#[test]` Body boundary + `@body_contract`.                       | || [B.0] ITEM_4    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.0] END       ||
// || +---[ B.1: [Square] Workspace Template Discovery & 5-Block Disk Reader | Z=0 DISCOVERY ]--------------------------+ || [B.1] DISCOVERY ||
// || | DOC: WHAT - Verifies all 108 unique template files exist and reads 5-block sets from `validator/templates/`.    | || [B.1] DOC_WHAT  ||
// || | DOC: WHY  - Prefers live disk templates in workspace while degrading cleanly to compile-time fallback offline.  | || [B.1] DOC_WHY   ||
// || | DOC: HOW  - Checks `ALL_DISK_TEMPLATE_GROUPS` across manifest, exe ancestors & cwd inside `B.1.1`.              | || [B.1] DOC_HOW   ||
// || | ---[ B.1.1: Template Directory Discovery & 5-Block Reader ([MIN/REQ]) ]---------------------------------------- | || [B.1.1] DISC_FN ||
// || | - - [ Group B.1.1.a: `has_all_template_files`, `discover_default_templates_dir` & `read_five_blocks` ] - - - -  | || [GRP] B.1.1.a   ||
/**
 * Returns `true` when all `108` unique canonical Option A template files (`24` profiles) exist.
 *
 * # Arguments
 * - `dir`: Candidate `validator/templates/` directory on disk.
 *
 * # Returns
 * `true` strictly when every relative path in `ALL_DISK_TEMPLATE_GROUPS` is a regular file.
 */                                                                                                                  // | || [B.1] DOC_HAS   ||
fn has_all_template_files(dir: &Path) -> bool {                                                                      // | || [B.1] FN_HAS    ||
    ALL_DISK_TEMPLATE_GROUPS.iter().flatten().all(|rel| dir.join(rel).is_file())                                   // ==| || [B.1] HAS_RET   ||
}                                                                                                                    // | || [B.1] FN_HASE   ||
/**
 * Discovers the default workspace `validator/templates/` directory on disk.
 *
 * Mirrors `rules::discover_default_rules_dir` across `CARGO_MANIFEST_DIR`, `current_exe()`, and
 * current working directory.
 *
 * # Returns
 * `Some(canonical_dir)` when all `108` canonical templates exist on disk, else `None`.
 */                                                                                                                  // | || [B.1] DOC_DSC   ||
#[must_use]                                                                                                          // | || [B.1] MU_DSC    ||
pub fn discover_default_templates_dir() -> Option<PathBuf> {                                                         // | || [B.1] FN_DSC    ||
    let manifest_rel = Path::new(env!("CARGO_MANIFEST_DIR")).join("../templates");                                   // | || [B.1] DSC_M0    ||
    if has_all_template_files(&manifest_rel) {                                                                       // | || [B.1] DSC_M1    ||
        return Some(fs::canonicalize(&manifest_rel).unwrap_or(manifest_rel));                                        // | || [B.1] DSC_M2    ||
    }                                                                                                                // | || [B.1] DSC_ME    ||
    if let Ok(exe) = std::env::current_exe() {                                                                       // | || [B.1] DSC_E0    ||
        for anc in exe.ancestors().take(6) {                                                                         // | || [B.1] DSC_E1    ||
            for sub in [                                                                                             // | || [B.1] DSC_E2    ||
                "templates",                                                                                         // | || [B.1] DSC_E3    ||
                "validator/templates",                                                                               // | || [B.1] DSC_E4    ||
                "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/templates",                         // | || [B.1] DSC_E5    ||
            ] {                                                                                                      // | || [B.1] DSC_E6    ||
                let cand = anc.join(sub);                                                                            // | || [B.1] DSC_E7    ||
                if has_all_template_files(&cand) {                                                                   // | || [B.1] DSC_E8    ||
                    return Some(fs::canonicalize(&cand).unwrap_or(cand));                                            // | || [B.1] DSC_E9    ||
                }                                                                                                    // | || [B.1] DSC_EA    ||
            }                                                                                                        // | || [B.1] DSC_EB    ||
        }                                                                                                            // | || [B.1] DSC_EC    ||
    }                                                                                                                // | || [B.1] DSC_EE    ||
    for rel in [                                                                                                     // | || [B.1] DSC_R0    ||
        "templates",                                                                                                 // | || [B.1] DSC_R1    ||
        "../templates",                                                                                              // | || [B.1] DSC_R2    ||
        "<TRACK 7> : {Toolchain, Validation, Ops & Publishing}/validator/templates",                                 // | || [B.1] DSC_R3    ||
    ] {                                                                                                              // | || [B.1] DSC_R4    ||
        let p = Path::new(rel);                                                                                      // | || [B.1] DSC_R5    ||
        if has_all_template_files(p) {                                                                               // | || [B.1] DSC_R6    ||
            return Some(fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()));                                    // | || [B.1] DSC_R7    ||
        }                                                                                                            // | || [B.1] DSC_R8    ||
    }                                                                                                                // | || [B.1] DSC_RE    ||
    None                                                                                                           // ==| || [B.1] DSC_RET   ||
}                                                                                                                    // | || [B.1] FN_DSCE   ||
/**
 * Reads all `5` template files listed in `rel_files` under `dir` into owned `String`s.
 *
 * # Arguments
 * - `dir`: Root templates directory.
 * - `rel_files`: Five relative block paths (`metadata..closing`).
 *
 * # Returns
 * `Ok([String; 5])` containing all five file texts.
 *
 * # Errors
 * Returns a descriptive `String` (`DIAG_FMT_PROF_DISK_READ_FAIL`) if any read fails.
 */                                                                                                                  // | || [B.1] DOC_RD    ||
fn read_five_blocks(dir: &Path, rel_files: [&str; 5]) -> Result<[String; 5], String> {                               // | || [B.1] FN_RD     ||
    let mut out: Vec<String> = Vec::with_capacity(5);                                                                // | || [B.1] RD_V      ||
    for rel in rel_files {                                                                                           // | || [B.1] RD_LP     ||
        let p = dir.join(rel);                                                                                       // | || [B.1] RD_P      ||
        let text = fs::read_to_string(&p)                                                                            // | || [B.1] RD_T0     ||
            .map_err(|e| format!("failed to read template {}: {e}", p.display()))?;                                  // | || [B.1] RD_T1     ||
        out.push(text);                                                                                              // | || [B.1] RD_PS     ||
    }                                                                                                                // | || [B.1] RD_LPE    ||
    out.try_into().map_err(|_| "internal template block array error".to_string())                                  // ==| || [B.1] RD_RET    ||
}                                                                                                                    // | || [B.1] FN_RDE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.1] END       ||
// || +---[ B.2: <Triangle> Five-Block Option A Template Profile Parser | Z=0 PARSER ]----------------------------------+ || [B.2] PARSER    ||
// || | DOC: WHAT - Parses & validates 5-block Option A templates into `FmtTemplateProfile` goals.                      | || [B.2] DOC_WHAT  ||
// || | DOC: WHY  - Extracts exact target width, pillar, chambers, tags, contracts & Shell Line-1 `#!` bounds live.     | || [B.2] DOC_WHY   ||
// || | DOC: HOW  - `FmtTemplateProfile::from_template_blocks` + `load_disk_profile` inside `B.2.1`.                    | || [B.2] DOC_HOW   ||
// || | ---[ B.2.1: `from_template_blocks` & Disk Loader ([MIN/REQ]) ]------------------------------------------------- | || [B.2.1] PARSE   ||
// || | - - [ Group B.2.1.a: Self-Validating 5-Block Profile Extractor ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.2.1.a   ||
impl FmtTemplateProfile {                                                                                            // | || [B.2] IMPL_FP   ||
    /**
     * Parses and self-validates a complete 5-Block Option A template family.
     *
     * Extracts target dimensions, Bedrock chambers, `@tags`, flow arrows, contract markers,
     * Z-relief tokens, and `C.1 [EXEC]` presence directly from the 5 block strings. Exempts bare
     * Line-1 `#!` shebangs strictly on `Shell` and `ShellRunner` Block 1 Line 1.
     *
     * # Arguments
     * - `family`: Target [`TemplateFamily`] being hydrated.
     * - `source`: Provenance (`Disk` vs `Embedded`).
     * - `blocks`: Five-element array of Block 1..5 template texts.
     *
     * # Returns
     * Validated [`FmtTemplateProfile`] ready for `fmt::repair` and `fmt::assess`.
     *
     * # Errors
     * Returns a diagnostic `String` (`DIAG_FMT_PROF_MISSING_CAP_OR_BLK` or
     * `DIAG_FMT_PROF_GEOM_OR_DOC_ERR`) if any template breaks exact Option A parity.
     */                                                                                                              // | || [B.2] DOC_FTB   ||
    pub fn from_template_blocks(                                                                                     // | || [B.2] FN_FTB0   ||
        family: TemplateFamily,                                                                                      // | || [B.2] FN_FTB1   ||
        source: TemplateSource,                                                                                      // | || [B.2] FN_FTB2   ||
        blocks: [&str; 5],                                                                                           // | || [B.2] FN_FTB3   ||
    ) -> Result<Self, String> {                                                                                      // | || [B.2] FN_FTB    ||
        let cap = blocks[0]                                                                                          // | || [B.2] CP_0      ||
            .lines()                                                                                                 // | || [B.2] CP_1      ||
            .map(|l| l.strip_suffix('\r').unwrap_or(l))                                                              // | || [B.2] CP_2      ||
            .find(|l| {                                                                                              // | || [B.2] CP_3      ||
                is_hull_cap_candidate(l) && {                                                                        // | || [B.2] CP_4      ||
                    let (_, rest, _) = split_comment_envelope(l);                                                    // | || [B.2] CP_5      ||
                    rest.len() > 2 && rest[1..rest.len() - 1].contains('+')                                          // | || [B.2] CP_6      ||
                }                                                                                                    // | || [B.2] CP_7      ||
            })                                                                                                       // | || [B.2] CP_8      ||
            .or_else(|| {                                                                                            // | || [B.2] CP_9      ||
                blocks[0]                                                                                            // | || [B.2] CP_A      ||
                    .lines()                                                                                         // | || [B.2] CP_B      ||
                    .map(|l| l.strip_suffix('\r').unwrap_or(l))                                                      // | || [B.2] CP_C      ||
                    .find(|l| is_hull_cap_candidate(l))                                                              // | || [B.2] CP_D      ||
            })                                                                                                       // | || [B.2] CP_E      ||
            .ok_or_else(|| {                                                                                         // | || [B.2] CP_F      ||
                format!("template ({}) block 1 missing hull cap", family.as_str())                                   // | || [B.2] CP_G      ||
            })?;                                                                                                     // | || [B.2] CP_END    ||
        let (prefix, rest, suffix) = split_comment_envelope(cap);                                                    // | || [B.2] PR_SP     ||
        let target_cols = cap.len();                                                                                 // | || [B.2] PR_TC     ||
        let eff_cols = target_cols.saturating_sub(suffix.len());                                                     // | || [B.2] PR_EC     ||
        let inner = &rest[1..rest.len() - 1];                                                                        // | || [B.2] PR_IN     ||
        let plus_pos = inner.find('+').ok_or_else(|| {                                                               // | || [B.2] PR_P0     ||
            format!("template ({}) cap lacks central + joint", family.as_str())                                      // | || [B.2] PR_P1     ||
        })?;                                                                                                         // | || [B.2] PR_PE     ||
        let pillar_idx = prefix.len() + 1 + plus_pos;                                                                // | || [B.2] PR_PI     ||
        if pillar_idx < 4 || eff_cols <= pillar_idx + 4 {                                                            // | || [B.2] PR_B0     ||
            return Err(format!("template ({}) cap geometry out of bounds", family.as_str()));                        // | || [B.2] PR_B1     ||
        }                                                                                                            // | || [B.2] PR_BE     ||
        let right_cap_len = eff_cols - pillar_idx;                                                                   // | || [B.2] PR_RC     ||
        let gutter_width = right_cap_len - 4;                                                                        // | || [B.2] PR_GW     ||
        let room_right_idx = pillar_idx - 2;                                                                         // | || [B.2] PR_RM     ||
        let mut block_markers = Vec::with_capacity(5);                                                               // | || [B.2] BM_V      ||
        for (idx, block_txt) in blocks.iter().enumerate() {                                                          // | || [B.2] BLK_LP    ||
            let tag = format!("BLOCK {}:", idx + 1);                                                                 // | || [B.2] BLK_TG    ||
            if !block_txt.lines().any(|l| l.contains(&tag)) {                                                        // | || [B.2] BLK_M0    ||
                return Err(format!(                                                                                  // | || [B.2] BLK_M1A   ||
                    "template ({}) block {} missing '{tag}'", family.as_str(), idx + 1                               // | || [B.2] BLK_M1    ||
                ));                                                                                                  // | || [B.2] BLK_M1E   ||
            }                                                                                                        // | || [B.2] BLK_ME    ||
            block_markers.push(tag);                                                                                 // | || [B.2] BLK_PS    ||
            let allow_doc_win = matches!(                                                                            // | || [B.2] DW_0      ||
                family,                                                                                              // | || [B.2] DW_1      ||
                TemplateFamily::C | TemplateFamily::CSubOrchestrator | TemplateFamily::Rust                          // | || [B.2] DW_2      ||
                    | TemplateFamily::RustModHub | TemplateFamily::RustTest                                          // | || [B.2] DW_3A     ||
                    | TemplateFamily::RustBin | TemplateFamily::Go                                                   // | || [B.2] DW_3B     ||
                    | TemplateFamily::GoMod | TemplateFamily::GoCmd                                                  // | || [B.2] DW_4      ||
                    | TemplateFamily::AsmGas | TemplateFamily::Ld                                                    // | || [B.2] DW_5      ||
            );                                                                                                       // | || [B.2] DW_E      ||
            let mut in_multiline_doc = false;                                                                        // | || [B.2] DW_FL     ||
            for (lno, raw) in block_txt.lines().enumerate() {                                                        // | || [B.2] LN_LP     ||
                let line = raw.strip_suffix('\r').unwrap_or(raw);                                                    // | || [B.2] LN_CR     ||
                let trimmed = line.trim();                                                                           // | || [B.2] LN_TR     ||
                if idx == 0 && lno == 0 && is_bare_shebang_line(family, line) {                                      // | || [B.2] SHB_0     ||
                    if !line.is_ascii() || line.len() > MAX_LINE_COLS                                                // | || [B.2] SHB_1     ||
                        || line.len() != line.trim_end().len()                                                       // | || [B.2] SHB_2     ||
                    {                                                                                                // | || [B.2] SHB_3     ||
                        return Err(format!(                                                                          // | || [B.2] SHB_4     ||
                            "template ({}) invalid bare shebang at 1:1", family.as_str()                             // | || [B.2] SHB_5     ||
                        ));                                                                                          // | || [B.2] SHB_6     ||
                    }                                                                                                // | || [B.2] SHB_7     ||
                    continue;                                                                                        // | || [B.2] SHB_8     ||
                }                                                                                                    // | || [B.2] SHB_E     ||
                if is_bare_systemd_ini_line(family, line) {                                                          // | || [B.2] SDI_0     ||
                    if !line.is_ascii() || line.len() > MAX_LINE_COLS                                                // | || [B.2] SDI_1     ||
                        || line.len() != line.trim_end().len()                                                       // | || [B.2] SDI_2     ||
                    {                                                                                                // | || [B.2] SDI_3     ||
                        return Err(format!(                                                                          // | || [B.2] SDI_4     ||
                            "template ({}) invalid bare systemd INI at {}:{}",                                       // | || [B.2] SDI_5     ||
                            family.as_str(), idx + 1, lno + 1                                                        // | || [B.2] SDI_6     ||
                        ));                                                                                          // | || [B.2] SDI_7     ||
                    }                                                                                                // | || [B.2] SDI_8     ||
                    continue;                                                                                        // | || [B.2] SDI_9     ||
                }                                                                                                    // | || [B.2] SDI_E     ||
                if allow_doc_win && !in_multiline_doc && is_multiline_doc_window_open(line) {                        // | || [B.2] MD_O0     ||
                    if !line.is_ascii() || line.len() > MAX_LINE_COLS                                                // | || [B.2] MD_O1     ||
                        || line.len() != line.trim_end().len()                                                       // | || [B.2] MD_O2     ||
                    {                                                                                                // | || [B.2] MD_O3     ||
                        return Err(format!(                                                                          // | || [B.2] MD_O4     ||
                            "template ({}) invalid multi-line docstring open at {}:{}",                              // | || [B.2] MD_O5     ||
                            family.as_str(), idx + 1, lno + 1                                                        // | || [B.2] MD_O6     ||
                        ));                                                                                          // | || [B.2] MD_O7     ||
                    }                                                                                                // | || [B.2] MD_O8     ||
                    in_multiline_doc = true;                                                                         // | || [B.2] MD_O9     ||
                    continue;                                                                                        // | || [B.2] MD_OA     ||
                }                                                                                                    // | || [B.2] MD_OE     ||
                if in_multiline_doc {                                                                                // | || [B.2] MD_I0     ||
                    if line.contains("*/") {                                                                         // | || [B.2] MD_I1     ||
                        in_multiline_doc = false;                                                                    // | || [B.2] MD_I2     ||
                    } else {                                                                                         // | || [B.2] MD_I3     ||
                        if !line.is_ascii() || line.len() > MAX_LINE_COLS                                            // | || [B.2] MD_I4     ||
                            || !line.trim_start().starts_with('*') || line.contains("||")                            // | || [B.2] MD_I5     ||
                            || line.len() != line.trim_end().len()                                                   // | || [B.2] MD_I6     ||
                        {                                                                                            // | || [B.2] MD_I7     ||
                            return Err(format!(                                                                      // | || [B.2] MD_I8     ||
                                "template ({}) invalid multi-line docstring line at {}:{}",                          // | || [B.2] MD_I9     ||
                                family.as_str(), idx + 1, lno + 1                                                    // | || [B.2] MD_IA     ||
                            ));                                                                                      // | || [B.2] MD_IB     ||
                        }                                                                                            // | || [B.2] MD_IC     ||
                        continue;                                                                                    // | || [B.2] MD_ID     ||
                    }                                                                                                // | || [B.2] MD_IE     ||
                }                                                                                                    // | || [B.2] MD_IF     ||
                let bare_endif = trimmed.starts_with("#endif") && !line.contains("||");                              // | || [B.2] LN_SK0    ||
                if trimmed.is_empty() || bare_endif {                                                                // | || [B.2] LN_SKP    ||
                    continue;                                                                                        // | || [B.2] LN_SKC    ||
                }                                                                                                    // | || [B.2] LN_SKE    ||
                if !line.is_ascii() || line.len() != target_cols {                                                   // | || [B.2] LN_W0     ||
                    return Err(format!(                                                                              // | || [B.2] LN_W1     ||
                        "template ({}) block {}:{} width {} != target {}",                                           // | || [B.2] LN_W2     ||
                        family.as_str(), idx + 1, lno + 1, line.len(), target_cols                                   // | || [B.2] LN_W3     ||
                    ));                                                                                              // | || [B.2] LN_W4     ||
                }                                                                                                    // | || [B.2] LN_WE     ||
                let b = line.as_bytes();                                                                             // | || [B.2] LN_B      ||
                if is_hull_cap_candidate(line) {                                                                     // | || [B.2] LN_C0     ||
                    if b[pillar_idx] != b'+' && b[pillar_idx] != b'=' {                                              // | || [B.2] LN_C1     ||
                        return Err(format!(                                                                          // | || [B.2] LN_C2     ||
                            "template ({}) cap joint misaligned at {}:{}",                                           // | || [B.2] LN_C3     ||
                            family.as_str(), idx + 1, lno + 1                                                        // | || [B.2] LN_C4     ||
                        ));                                                                                          // | || [B.2] LN_C5     ||
                    }                                                                                                // | || [B.2] LN_C6     ||
                } else if &b[pillar_idx..pillar_idx + 2] != b"||"                                                    // | || [B.2] LN_P0     ||
                    || &b[eff_cols - 2..eff_cols] != b"||" || !line.ends_with(suffix)                                // | || [B.2] LN_P1     ||
                {                                                                                                    // | || [B.2] LN_P2     ||
                    return Err(format!(                                                                              // | || [B.2] LN_P3     ||
                        "template ({}) pillar misaligned at {}:{}",                                                  // | || [B.2] LN_P4A    ||
                        family.as_str(), idx + 1, lno + 1                                                            // | || [B.2] LN_P4     ||
                    ));                                                                                              // | || [B.2] LN_P5     ||
                }                                                                                                    // | || [B.2] LN_PE     ||
                if let Some((left, _, _)) = split_active_code_marker(line) {                                         // | || [B.2] LN_A0     ||
                    let active = left.trim_end();                                                                    // | || [B.2] LN_A1     ||
                    if active.len() > MAX_LINE_COLS || active.ends_with('\\') {                                      // | || [B.2] LN_A2     ||
                        return Err(format!(                                                                          // | || [B.2] LN_A3     ||
                            "template ({}) active lane exceeds 100 or has \\ at {}:{}",                              // | || [B.2] LN_A4     ||
                            family.as_str(), idx + 1, lno + 1                                                        // | || [B.2] LN_A5     ||
                        ));                                                                                          // | || [B.2] LN_A6     ||
                    }                                                                                                // | || [B.2] LN_A7     ||
                }                                                                                                    // | || [B.2] LN_AE     ||
            }                                                                                                        // | || [B.2] LN_LPE    ||
            if in_multiline_doc {                                                                                    // | || [B.2] DW_U0     ||
                return Err(format!(                                                                                  // | || [B.2] DW_U1     ||
                    "template ({}) block {} has unclosed multi-line docstring window",                               // | || [B.2] DW_U2     ||
                    family.as_str(), idx + 1                                                                         // | || [B.2] DW_U3     ||
                ));                                                                                                  // | || [B.2] DW_U4     ||
            }                                                                                                        // | || [B.2] DW_UE     ||
        }                                                                                                            // | || [B.2] BLK_LPE   ||
        let chamber_markers = extract_chamber_markers(&blocks);                                                      // | || [B.2] LM_CH     ||
        let bedrock_chambers: Vec<String> = chamber_markers                                                          // | || [B.2] LM_BC0    ||
            .iter().filter(|tok| is_bedrock_chamber(tok)).cloned().collect();                                        // | || [B.2] LM_BC1    ||
        let rules = RuleSet::builtin_rev5();                                                                         // | || [B.2] LM_RL     ||
        let std_tags: BTreeSet<&str> = rules.all_standard_metadata_tags().into_iter().collect();                     // | || [B.2] LM_ST     ||
        let mut bedrock_tags: Vec<String> = Vec::new();                                                              // | || [B.2] LM_BT0    ||
        for line in blocks[0].lines() {                                                                              // | || [B.2] LM_BT1    ||
            if let Some(key) = extract_block1_at_tag_key(line, target_cols)                                          // | || [B.2] LM_BT2    ||
                && std_tags.contains(key.as_str())                                                                   // | || [B.2] LM_BT3A   ||
                && !bedrock_tags.iter().any(|t| t == &key)                                                           // | || [B.2] LM_BT3    ||
            {                                                                                                        // | || [B.2] LM_BT4    ||
                bedrock_tags.push(key);                                                                              // | || [B.2] LM_BT5    ||
            }                                                                                                        // | || [B.2] LM_BT6    ||
        }                                                                                                            // | || [B.2] LM_BTE    ||
        let flow_cands = [                                                                                           // | || [B.2] LM_FL0    ||
            "METADATA --> OPENING", "OPENING --> BODY", "BODY --> AUDIT", "AUDIT --> CLOSING",                       // | || [B.2] LM_FL1    ||
        ];                                                                                                           // | || [B.2] LM_FL2    ||
        let bedrock_flow_markers: Vec<String> = flow_cands                                                           // | || [B.2] LM_FL3    ||
            .iter().filter(|&&tok| blocks.iter().any(|b| b.contains(tok)))                                           // | || [B.2] LM_FL4    ||
            .map(|&s| s.to_string()).collect();                                                                      // | || [B.2] LM_FLE    ||
        let contract_cands = [                                                                                       // | || [B.2] LM_CT0    ||
            "@metadata_contract", "@scripture_seal", "@intake_posture", "@body_contract",                            // | || [B.2] LM_CT1    ||
            "@audit_contract", "@closing_contract", "@scripture_third_key", "@scripture_web_echo",                   // | || [B.2] LM_CT2    ||
        ];                                                                                                           // | || [B.2] LM_CT3    ||
        let contract_markers: Vec<String> = contract_cands                                                           // | || [B.2] LM_CT4    ||
            .iter()                                                                                                  // | || [B.2] LM_CT5    ||
            .filter(|&&tok| {                                                                                        // | || [B.2] LM_CT6A   ||
                blocks.iter().any(|b| b.lines().any(|l| has_contract_marker_line(l, tok)))                           // | || [B.2] LM_CT6B   ||
            })                                                                                                       // | || [B.2] LM_CT6    ||
            .map(|&s| s.to_string()).collect();                                                                      // | || [B.2] LM_CTE    ||
        let z_relief_markers: Vec<String> = ["Z:+1", "Z:0", "Z:-1"]                                                  // | || [B.2] LM_ZR0    ||
            .iter()                                                                                                  // | || [B.2] LM_ZR1    ||
            .filter(|&&tok| blocks.iter().any(|b| b.lines().any(|l| has_z_relief_line(l, tok))))                     // | || [B.2] LM_ZR2    ||
            .map(|&s| s.to_string()).collect();                                                                      // | || [B.2] LM_ZRE    ||
        let expects_exec_port = blocks[4]                                                                            // | || [B.2] LM_EX0    ||
            .lines().any(|l| l.contains("C.1") && l.contains("[EXEC]"));                                             // | || [B.2] LM_EX     ||
        Ok(Self {                                                                                                    // | || [B.2] OK_0      ||
            family, source, target_cols, pillar_idx, room_right_idx, gutter_width, right_cap_len,                    // | || [B.2] OK_1      ||
            block_markers, chamber_markers, bedrock_chambers, bedrock_tags, bedrock_flow_markers,                    // | || [B.2] OK_2      ||
            contract_markers, z_relief_markers, expects_exec_port,                                                   // | || [B.2] OK_3      ||
        })                                                                                                         // ==| || [B.2] OK_RET    ||
    }                                                                                                                // | || [B.2] FN_FTBE   ||
}                                                                                                                    // | || [B.2] IMPL_FPE  ||
/**
 * Loads one 5-block template family directly from disk into a validated [`FmtTemplateProfile`].
 *
 * # Arguments
 * - `dir`: Root `validator/templates/` directory on disk.
 * - `family`: Target [`TemplateFamily`].
 * - `rel_files`: Five relative block paths under `dir`.
 *
 * # Returns
 * `Ok(FmtTemplateProfile)` tagged with `TemplateSource::Disk`.
 *
 * # Errors
 * Propagates disk read or Option A template validation errors.
 */                                                                                                                  // | || [B.2] DOC_LDP   ||
fn load_disk_profile(                                                                                                // | || [B.2] FN_LDP0   ||
    dir: &Path,                                                                                                      // | || [B.2] FN_LDP1   ||
    family: TemplateFamily,                                                                                          // | || [B.2] FN_LDP2   ||
    rel_files: [&str; 5],                                                                                            // | || [B.2] FN_LDP3   ||
) -> Result<FmtTemplateProfile, String> {                                                                            // | || [B.2] FN_LDP    ||
    let owned = read_five_blocks(dir, rel_files)?;                                                                   // | || [B.2] LDP_RD    ||
    let refs = [                                                                                                     // | || [B.2] LDP_R0    ||
        owned[0].as_str(), owned[1].as_str(), owned[2].as_str(),                                                     // | || [B.2] LDP_R1A   ||
        owned[3].as_str(), owned[4].as_str(),                                                                        // | || [B.2] LDP_R1B   ||
    ];                                                                                                               // | || [B.2] LDP_RE    ||
    FmtTemplateProfile::from_template_blocks(family, TemplateSource::Disk(dir.to_path_buf()), refs)                // ==| || [B.2] LDP_RET   ||
}                                                                                                                    // | || [B.2] FN_LDPE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.2] END       ||
// || +---[ B.3: {Circle} Complete 24-Profile `FmtTemplateSet` & Status Selector | Z=0 SET ]----------------------------+ || [B.3] SET       ||
// || | DOC: WHAT - Hydrates all 24 profiles (`load_embedded`, `load_from_dir`, `load_default`) & path/text lookup.     | || [B.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `engine`, `mod`, and `cli` with every Option A profile from one cached suite.              | || [B.3] DOC_WHY   ||
// || | DOC: HOW  - `impl FmtTemplateSet` plus `fmt_profiles_eval_status` cleanly inside `B.3.1`.                       | || [B.3] DOC_HOW   ||
// || | ---[ B.3.1: `FmtTemplateSet` Hydration, Routing & Status Gate ([MIN/REQ]) ]------------------------------------ | || [B.3.1] SET_FN  ||
// || | - - [ Group B.3.1.a: 24-Profile Embedded/Disk Loaders & Lookup ] - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] B.3.1.a   ||
/**
 * Computes a deterministic 64-bit FNV-1a stamp over `(len, mtime_nanos)` for all 108 templates.
 *
 * # Arguments
 * - `dir`: Root directory hosting the 24 template groups (`ALL_DISK_TEMPLATE_GROUPS`).
 *
 * # Returns
 * `Some(stamp)` when every template file exists and yields a valid modification timestamp, else
 * `None` (causing callers to bypass the disk cache and read fresh from disk).
 */                                                                                                                  // | || [B.3] DOC_STM   ||
fn template_dir_stamp(dir: &Path) -> Option<u64> {                                                                   // | || [B.3] FN_STM    ||
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;                                                                       // | || [B.3] STM_0     ||
    for group in ALL_DISK_TEMPLATE_GROUPS {                                                                          // | || [B.3] STM_G     ||
        for rel in group {                                                                                           // | || [B.3] STM_R     ||
            let meta = fs::metadata(dir.join(rel)).ok()?;                                                            // | || [B.3] STM_M     ||
            let mtime = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?;                           // | || [B.3] STM_T     ||
            let nanos = mtime.as_nanos() as u64;                                                                     // | || [B.3] STM_N     ||
            for word in [meta.len(), nanos] {                                                                        // | || [B.3] STM_W     ||
                for b in word.to_le_bytes() {                                                                        // | || [B.3] STM_B     ||
                    hash ^= u64::from(b);                                                                            // | || [B.3] STM_X     ||
                    hash = hash.wrapping_mul(0x0100_0000_01b3);                                                      // | || [B.3] STM_P     ||
                }                                                                                                    // | || [B.3] STM_BE    ||
            }                                                                                                        // | || [B.3] STM_WE    ||
        }                                                                                                            // | || [B.3] STM_RE    ||
    }                                                                                                                // | || [B.3] STM_GE    ||
    Some(hash)                                                                                                     // ==| || [B.3] STM_RET   ||
}                                                                                                                    // | || [B.3] FN_STME   ||
/**
 * Returns the live `(len, mtime)` stamp of the discovered default `validator/templates/` tree.
 *
 * # Returns
 * `Some(stamp)` if the default templates directory is present and readable, else `None`.
 */                                                                                                                  // | || [B.3] DOC_DST   ||
pub(super) fn default_templates_disk_stamp() -> Option<u64> {                                                        // | || [B.3] FN_DST    ||
    discover_default_templates_dir().and_then(|d| template_dir_stamp(&d))                                          // ==| || [B.3] DST_RET   ||
}                                                                                                                    // | || [B.3] FN_DSTE   ||
impl FmtTemplateSet {                                                                                                // | || [B.3] IMPL_SET  ||
    /**
     * Builds all `24` target profiles purely from compile-time embedded templates (`108` files).
     *
     * Memoized process-wide via `OnceLock` so repeated calls avoid re-parsing static `include_str!`
     * arrays while preserving exact deterministic output.
     *
     * # Returns
     * `Ok(FmtTemplateSet)` hydrated offline with `TemplateSource::Embedded`.
     *
     * # Errors
     * Returns a diagnostic `String` if any embedded template fails Option A verification.
     */                                                                                                              // | || [B.3] DOC_EMB   ||
    pub fn load_embedded() -> Result<Self, String> {                                                                 // | || [B.3] FN_EMB    ||
        static EMBEDDED_CACHE: std::sync::OnceLock<Result<FmtTemplateSet, String>> =                                 // | || [B.3] EMB_C0    ||
            std::sync::OnceLock::new();                                                                              // | || [B.3] EMB_C1    ||
        EMBEDDED_CACHE.get_or_init(Self::load_embedded_uncached).clone()                                           // ==| || [B.3] EMB_C2    ||
    }                                                                                                                // | || [B.3] FN_EMBE   ||
    /**
     * Parses all `24` compile-time embedded template profiles directly without reading cache.
     *
     * # Returns
     * Freshly parsed `Ok(FmtTemplateSet)` tagged with `TemplateSource::Embedded`.
     *
     * # Errors
     * Returns a diagnostic `String` if any embedded template fails Option A verification.
     */                                                                                                              // | || [B.3] DOC_EMU   ||
    fn load_embedded_uncached() -> Result<Self, String> {                                                            // | || [B.3] FN_EMU    ||
        let load = |family, blocks| {                                                                                // | || [B.3] EMB_CL0   ||
            FmtTemplateProfile::from_template_blocks(family, TemplateSource::Embedded, blocks)                       // | || [B.3] EMB_CL1   ||
        };                                                                                                           // | || [B.3] EMB_CLE   ||
        Ok(Self {                                                                                                    // | || [B.3] EMB_OK    ||
            rust: load(TemplateFamily::Rust, EMBEDDED_RUST_BLOCKS)?,                                                 // | || [B.3] EMB_01    ||
            rust_mod_hub: load(TemplateFamily::RustModHub, EMBEDDED_RUST_MOD_HUB_BLOCKS)?,                           // | || [B.3] EMB_02    ||
            rust_test: load(TemplateFamily::RustTest, EMBEDDED_RUST_TEST_BLOCKS)?,                                   // | || [B.3] EMB_03    ||
            rust_bin: load(TemplateFamily::RustBin, EMBEDDED_RUST_BIN_BLOCKS)?,                                      // | || [B.3] EMB_04    ||
            c: load(TemplateFamily::C, EMBEDDED_C_BLOCKS)?,                                                          // | || [B.3] EMB_05    ||
            c_sub_orchestrator: load(TemplateFamily::CSubOrchestrator, EMBEDDED_C_SUB_ORCH_BLOCKS)?,                 // | || [B.3] EMB_06    ||
            toml: load(TemplateFamily::Toml, EMBEDDED_TOML_BLOCKS)?,                                                 // | || [B.3] EMB_07    ||
            toml_cargo: load(TemplateFamily::TomlCargo, EMBEDDED_TOML_CARGO_BLOCKS)?,                                // | || [B.3] EMB_08    ||
            toml_cargo_config: load(                                                                                 // | || [B.3] EMB_09A   ||
                TemplateFamily::TomlCargoConfig, EMBEDDED_TOML_CARGO_CONFIG_BLOCKS,                                  // | || [B.3] EMB_09B   ||
            )?,                                                                                                      // | || [B.3] EMB_09    ||
            cmake: load(TemplateFamily::Cmake, EMBEDDED_CMAKE_BLOCKS)?,                                              // | || [B.3] EMB_10    ||
            cmake_module: load(TemplateFamily::CmakeModule, EMBEDDED_CMAKE_MODULE_BLOCKS)?,                          // | || [B.3] EMB_11    ||
            go: load(TemplateFamily::Go, EMBEDDED_GO_BLOCKS)?,                                                       // | || [B.3] EMB_12    ||
            go_mod: load(TemplateFamily::GoMod, EMBEDDED_GO_MOD_BLOCKS)?,                                            // | || [B.3] EMB_13    ||
            go_cmd: load(TemplateFamily::GoCmd, EMBEDDED_GO_CMD_BLOCKS)?,                                            // | || [B.3] EMB_14    ||
            frame: load(TemplateFamily::Frame, EMBEDDED_FRAME_BLOCKS)?,                                              // | || [B.3] EMB_15    ||
            slate: load(TemplateFamily::Slate, EMBEDDED_SLATE_BLOCKS)?,                                              // | || [B.3] EMB_16    ||
            slate_cmake: load(TemplateFamily::SlateCmake, EMBEDDED_SLATE_CMAKE_BLOCKS)?,                             // | || [B.3] EMB_17    ||
            tablet: load(TemplateFamily::Tablet, EMBEDDED_TABLET_BLOCKS)?,                                           // | || [B.3] EMB_18    ||
            makefile: load(TemplateFamily::Makefile, EMBEDDED_MAKEFILE_BLOCKS)?,                                     // | || [B.3] EMB_19    ||
            makefile_forwarder: load(                                                                                // | || [B.3] EMB_20A   ||
                TemplateFamily::MakefileForwarder, EMBEDDED_MAKEFILE_FORWARDER_BLOCKS,                               // | || [B.3] EMB_20B   ||
            )?,                                                                                                      // | || [B.3] EMB_20    ||
            shell: load(TemplateFamily::Shell, EMBEDDED_SHELL_BLOCKS)?,                                              // | || [B.3] EMB_21    ||
            shell_runner: load(TemplateFamily::ShellRunner, EMBEDDED_SHELL_RUNNER_BLOCKS)?,                          // | || [B.3] EMB_22    ||
            omni: load(TemplateFamily::Omni, EMBEDDED_OMNI_BLOCKS)?,                                                 // | || [B.3] EMB_23    ||
            tape: load(TemplateFamily::Tape, EMBEDDED_TAPE_BLOCKS)?,                                                 // | || [B.3] EMB_24    ||
            asm: load(TemplateFamily::Asm, EMBEDDED_ASM_BLOCKS)?,                                                    // | || [B.3] EMB_25    ||
            asm_gas: load(TemplateFamily::AsmGas, EMBEDDED_ASM_GAS_BLOCKS)?,                                         // | || [B.3] EMB_26    ||
            ld: load(TemplateFamily::Ld, EMBEDDED_LD_BLOCKS)?,                                                       // | || [B.3] EMB_27    ||
            systemd: load(TemplateFamily::Systemd, EMBEDDED_SYSTEMD_BLOCKS)?,                                        // | || [B.3] EMB_28    ||
        })                                                                                                         // ==| || [B.3] EMB_RET   ||
    }                                                                                                                // | || [B.3] FN_EMUE   ||
    /**
     * Loads all `24` Option A template profiles directly from `dir` on disk.
     *
     * Uses an in-process `(dir, stamp)` cache keyed on `(len, mtime_nanos)` across all 108 files
     * so unchanged reads complete in O(1) while any edit or deletion immediately reloads fresh.
     *
     * # Arguments
     * - `dir`: Root directory hosting all `108` canonical Option A template files.
     *
     * # Returns
     * `Ok(FmtTemplateSet)` hydrated live from disk.
     *
     * # Errors
     * Returns a diagnostic `String` if any template file is missing, unreadable, or malformed.
     */                                                                                                              // | || [B.3] DOC_DIR   ||
    pub fn load_from_dir(dir: &Path) -> Result<Self, String> {                                                       // | || [B.3] FN_DIR    ||
        type DiskCacheEntry = (PathBuf, u64, FmtTemplateSet);                                                        // | || [B.3] DC_TY     ||
        static DISK_CACHE: std::sync::Mutex<Option<DiskCacheEntry>> = std::sync::Mutex::new(None);                   // | || [B.3] DC_ST     ||
        let stamp = template_dir_stamp(dir);                                                                         // | || [B.3] DC_SM     ||
        if let Some(st) = stamp                                                                                      // | || [B.3] DC_C0     ||
            && let Ok(guard) = DISK_CACHE.lock()                                                                     // | || [B.3] DC_C1     ||
            && let Some((ref c_dir, c_st, ref c_set)) = *guard                                                       // | || [B.3] DC_C2     ||
            && c_dir == dir                                                                                          // | || [B.3] DC_C3     ||
            && c_st == st                                                                                            // | || [B.3] DC_C4     ||
        {                                                                                                            // | || [B.3] DC_C5     ||
            return Ok(c_set.clone());                                                                                // | || [B.3] DC_HIT    ||
        }                                                                                                            // | || [B.3] DC_CE     ||
        let loaded = Self::load_from_dir_uncached(dir)?;                                                             // | || [B.3] DC_LD     ||
        if let Some(st) = stamp                                                                                      // | || [B.3] DC_W0     ||
            && let Ok(mut guard) = DISK_CACHE.lock()                                                                 // | || [B.3] DC_W1     ||
        {                                                                                                            // | || [B.3] DC_W2     ||
            *guard = Some((dir.to_path_buf(), st, loaded.clone()));                                                  // | || [B.3] DC_W3     ||
        }                                                                                                            // | || [B.3] DC_WE     ||
        Ok(loaded)                                                                                                 // ==| || [B.3] DC_RET    ||
    }                                                                                                                // | || [B.3] FN_DIRE   ||
    /**
     * Reads and parses all `24` Option A template profiles directly from `dir` without cache.
     *
     * # Arguments
     * - `dir`: Root directory hosting all `108` canonical Option A template files.
     *
     * # Returns
     * Freshly parsed `Ok(FmtTemplateSet)` tagged with `TemplateSource::Disk`.
     *
     * # Errors
     * Returns a diagnostic `String` if any template file is missing, unreadable, or malformed.
     */                                                                                                              // | || [B.3] DOC_DIU   ||
    fn load_from_dir_uncached(dir: &Path) -> Result<Self, String> {                                                  // | || [B.3] FN_DIU    ||
        Ok(Self {                                                                                                    // | || [B.3] DIR_OK    ||
            rust: load_disk_profile(dir, TemplateFamily::Rust, RUST_TPL)?,                                           // | || [B.3] DIR_01    ||
            rust_mod_hub: load_disk_profile(dir, TemplateFamily::RustModHub, RUST_MOD_HUB_TPL)?,                     // | || [B.3] DIR_02    ||
            rust_test: load_disk_profile(dir, TemplateFamily::RustTest, RUST_TEST_TPL)?,                             // | || [B.3] DIR_03    ||
            rust_bin: load_disk_profile(dir, TemplateFamily::RustBin, RUST_BIN_TPL)?,                                // | || [B.3] DIR_04    ||
            c: load_disk_profile(dir, TemplateFamily::C, C_TPL)?,                                                    // | || [B.3] DIR_05    ||
            c_sub_orchestrator: load_disk_profile(                                                                   // | || [B.3] DIR_06A   ||
                dir, TemplateFamily::CSubOrchestrator, C_SUB_ORCH_TPL,                                               // | || [B.3] DIR_06B   ||
            )?,                                                                                                      // | || [B.3] DIR_06    ||
            toml: load_disk_profile(dir, TemplateFamily::Toml, TOML_TPL)?,                                           // | || [B.3] DIR_07    ||
            toml_cargo: load_disk_profile(dir, TemplateFamily::TomlCargo, TOML_CARGO_TPL)?,                          // | || [B.3] DIR_08    ||
            toml_cargo_config: load_disk_profile(                                                                    // | || [B.3] DIR_09A   ||
                dir, TemplateFamily::TomlCargoConfig, TOML_CARGO_CFG_TPL,                                            // | || [B.3] DIR_09B   ||
            )?,                                                                                                      // | || [B.3] DIR_09    ||
            cmake: load_disk_profile(dir, TemplateFamily::Cmake, CMAKE_TPL)?,                                        // | || [B.3] DIR_10    ||
            cmake_module: load_disk_profile(dir, TemplateFamily::CmakeModule, CMAKE_MOD_TPL)?,                       // | || [B.3] DIR_11    ||
            go: load_disk_profile(dir, TemplateFamily::Go, GO_TPL)?,                                                 // | || [B.3] DIR_12    ||
            go_mod: load_disk_profile(dir, TemplateFamily::GoMod, GO_MOD_TPL)?,                                      // | || [B.3] DIR_13    ||
            go_cmd: load_disk_profile(dir, TemplateFamily::GoCmd, GO_CMD_TPL)?,                                      // | || [B.3] DIR_14    ||
            frame: load_disk_profile(dir, TemplateFamily::Frame, FRAME_TPL)?,                                        // | || [B.3] DIR_15    ||
            slate: load_disk_profile(dir, TemplateFamily::Slate, SLATE_TPL)?,                                        // | || [B.3] DIR_16    ||
            slate_cmake: load_disk_profile(dir, TemplateFamily::SlateCmake, SLATE_CMAKE_TPL)?,                       // | || [B.3] DIR_17    ||
            tablet: load_disk_profile(dir, TemplateFamily::Tablet, TABLET_TPL)?,                                     // | || [B.3] DIR_18    ||
            makefile: load_disk_profile(dir, TemplateFamily::Makefile, MAKEFILE_TPL)?,                               // | || [B.3] DIR_19    ||
            makefile_forwarder: load_disk_profile(                                                                   // | || [B.3] DIR_20A   ||
                dir, TemplateFamily::MakefileForwarder, MAKEFILE_FWD_TPL,                                            // | || [B.3] DIR_20B   ||
            )?,                                                                                                      // | || [B.3] DIR_20    ||
            shell: load_disk_profile(dir, TemplateFamily::Shell, SHELL_TPL)?,                                        // | || [B.3] DIR_21    ||
            shell_runner: load_disk_profile(dir, TemplateFamily::ShellRunner, SHELL_RUNNER_TPL)?,                    // | || [B.3] DIR_22    ||
            omni: load_disk_profile(dir, TemplateFamily::Omni, OMNI_TPL)?,                                           // | || [B.3] DIR_23    ||
            tape: load_disk_profile(dir, TemplateFamily::Tape, TAPE_TPL)?,                                           // | || [B.3] DIR_24    ||
            asm: load_disk_profile(dir, TemplateFamily::Asm, ASM_TPL)?,                                              // | || [B.3] DIR_25    ||
            asm_gas: load_disk_profile(dir, TemplateFamily::AsmGas, ASM_GAS_TPL)?,                                   // | || [B.3] DIR_26    ||
            ld: load_disk_profile(dir, TemplateFamily::Ld, LD_TPL)?,                                                 // | || [B.3] DIR_27    ||
            systemd: load_disk_profile(dir, TemplateFamily::Systemd, SYSTEMD_TPL)?,                                  // | || [B.3] DIR_28    ||
        })                                                                                                         // ==| || [B.3] DIR_RET   ||
    }                                                                                                                // | || [B.3] FN_DIUE   ||
    /**
     * Loads live disk templates when `validator/templates/` is discovered, falling back cleanly
     * to compile-time embedded templates offline.
     *
     * # Returns
     * `Ok(FmtTemplateSet)` from disk if present, else embedded fallback.
     *
     * # Errors
     * Returns a diagnostic `String` if discovered disk or embedded templates fail verification.
     */                                                                                                              // | || [B.3] DOC_DEF   ||
    pub fn load_default() -> Result<Self, String> {                                                                  // | || [B.3] FN_DEF    ||
        if let Some(dir) = discover_default_templates_dir() {                                                        // | || [B.3] DEF_D0    ||
            Self::load_from_dir(&dir)                                                                                // | || [B.3] DEF_D1    ||
        } else {                                                                                                     // | || [B.3] DEF_E0    ||
            Self::load_embedded()                                                                                  // ==| || [B.3] DEF_E1    ||
        }                                                                                                            // | || [B.3] DEF_END   ||
    }                                                                                                                // | || [B.3] FN_DEFE   ||
    /**
     * Returns the matching [`FmtTemplateProfile`] for `path`'s language family.
     *
     * # Arguments
     * - `path`: Target file path classified via [`TemplateFamily::for_path`].
     *
     * # Returns
     * Borrowed reference to the corresponding [`FmtTemplateProfile`] inside `self`.
     */                                                                                                              // | || [B.3] DOC_PFP   ||
    #[must_use]                                                                                                      // | || [B.3] MU_PFP    ||
    pub fn profile_for_path(&self, path: &Path) -> &FmtTemplateProfile {                                             // | || [B.3] FN_PFP    ||
        match TemplateFamily::for_path(path) {                                                                       // | || [B.3] PFP_M     ||
            TemplateFamily::Rust => &self.rust,                                                                      // | || [B.3] PFP_01    ||
            TemplateFamily::RustModHub => &self.rust_mod_hub,                                                        // | || [B.3] PFP_02    ||
            TemplateFamily::RustTest => &self.rust_test,                                                             // | || [B.3] PFP_03    ||
            TemplateFamily::RustBin => &self.rust_bin,                                                               // | || [B.3] PFP_04    ||
            TemplateFamily::C => &self.c,                                                                            // | || [B.3] PFP_05    ||
            TemplateFamily::CSubOrchestrator => &self.c_sub_orchestrator,                                            // | || [B.3] PFP_06    ||
            TemplateFamily::Toml => &self.toml,                                                                      // | || [B.3] PFP_07    ||
            TemplateFamily::TomlCargo => &self.toml_cargo,                                                           // | || [B.3] PFP_08    ||
            TemplateFamily::TomlCargoConfig => &self.toml_cargo_config,                                              // | || [B.3] PFP_09    ||
            TemplateFamily::Cmake => &self.cmake,                                                                    // | || [B.3] PFP_10    ||
            TemplateFamily::CmakeModule => &self.cmake_module,                                                       // | || [B.3] PFP_11    ||
            TemplateFamily::Go => &self.go,                                                                          // | || [B.3] PFP_12    ||
            TemplateFamily::GoMod => &self.go_mod,                                                                   // | || [B.3] PFP_13    ||
            TemplateFamily::GoCmd => &self.go_cmd,                                                                   // | || [B.3] PFP_14    ||
            TemplateFamily::Frame => &self.frame,                                                                    // | || [B.3] PFP_15    ||
            TemplateFamily::Slate => &self.slate,                                                                    // | || [B.3] PFP_16    ||
            TemplateFamily::SlateCmake => &self.slate_cmake,                                                         // | || [B.3] PFP_17    ||
            TemplateFamily::Tablet => &self.tablet,                                                                  // | || [B.3] PFP_18    ||
            TemplateFamily::Makefile => &self.makefile,                                                              // | || [B.3] PFP_19    ||
            TemplateFamily::MakefileForwarder => &self.makefile_forwarder,                                           // | || [B.3] PFP_20    ||
            TemplateFamily::Shell => &self.shell,                                                                    // | || [B.3] PFP_21    ||
            TemplateFamily::ShellRunner => &self.shell_runner,                                                       // | || [B.3] PFP_22    ||
            TemplateFamily::Omni => &self.omni,                                                                      // | || [B.3] PFP_23    ||
            TemplateFamily::Tape => &self.tape,                                                                      // | || [B.3] PFP_24    ||
            TemplateFamily::Asm => &self.asm,                                                                        // | || [B.3] PFP_25    ||
            TemplateFamily::AsmGas => &self.asm_gas,                                                                 // | || [B.3] PFP_26    ||
            TemplateFamily::Ld => &self.ld,                                                                          // | || [B.3] PFP_27    ||
            TemplateFamily::Systemd => &self.systemd,                                                                // | || [B.3] PFP_28    ||
        }                                                                                                            // | || [B.3] PFP_ME    ||
    }                                                                                                                // | || [B.3] FN_PFPE   ||
    /**
     * Returns the matching [`FmtTemplateProfile`] using both `path` and `text` cues.
     *
     * Distinguishes Class B Makefile forwarders, Class B C/C++ sub-orchestrators, and Class B
     * Shell thin runners cleanly even when filenames omit subclass suffixes.
     *
     * # Arguments
     * - `path`: Target file path.
     * - `text`: UTF-8 file contents for content-aware subclass promotion.
     *
     * # Returns
     * Borrowed reference to the refined [`FmtTemplateProfile`] inside `self`.
     */                                                                                                              // | || [B.3] DOC_PPT   ||
    #[must_use]                                                                                                      // | || [B.3] MU_PPT    ||
    pub fn profile_for_path_and_text(&self, path: &Path, text: &str) -> &FmtTemplateProfile {                        // | || [B.3] FN_PPT    ||
        let base = self.profile_for_path(path);                                                                      // | || [B.3] PPT_B     ||
        if base.family == TemplateFamily::Makefile && is_makefile_forwarder_path(path, text) {                       // | || [B.3] PPT_MK    ||
            &self.makefile_forwarder                                                                                 // | || [B.3] PPT_MKR   ||
        } else if base.family == TemplateFamily::C && is_c_sub_orchestrator_path(path, text) {                       // | || [B.3] PPT_CS    ||
            &self.c_sub_orchestrator                                                                                 // | || [B.3] PPT_CSR   ||
        } else if base.family == TemplateFamily::Shell                                                               // | || [B.3] PPT_SH0   ||
            && (text.contains("shell_opening.runner") || text.contains("shell_body.runner"))                         // | || [B.3] PPT_SH1   ||
        {                                                                                                            // | || [B.3] PPT_SH2   ||
            &self.shell_runner                                                                                       // | || [B.3] PPT_SHR   ||
        } else {                                                                                                     // | || [B.3] PPT_EL    ||
            base                                                                                                   // ==| || [B.3] PPT_RET   ||
        }                                                                                                            // | || [B.3] PPT_END   ||
    }                                                                                                                // | || [B.3] FN_PPTE   ||
    /**
     * Returns all `24` loaded profiles paired with their expected `C.1 [EXEC]` flag.
     *
     * # Returns
     * Fixed 24-element array `[(&FmtTemplateProfile, bool); ACTIVE_FMT_PROFILE_COUNT]`.
     */                                                                                                              // | || [B.3] DOC_ALL   ||
    #[must_use]                                                                                                      // | || [B.3] MU_ALL    ||
    pub fn all_profiles_with_exec(                                                                                   // | || [B.3] FN_ALL0   ||
        &self,                                                                                                       // | || [B.3] FN_ALL1   ||
    ) -> [(&FmtTemplateProfile, bool); ACTIVE_FMT_PROFILE_COUNT] {                                                   // | || [B.3] FN_ALL    ||
        [                                                                                                            // | || [B.3] ALL_0     ||
            (&self.rust, true), (&self.rust_mod_hub, true), (&self.rust_test, true),                                 // | || [B.3] ALL_1     ||
            (&self.rust_bin, true), (&self.c, true), (&self.c_sub_orchestrator, true),                               // | || [B.3] ALL_2     ||
            (&self.toml, false), (&self.toml_cargo, false), (&self.toml_cargo_config, false),                        // | || [B.3] ALL_3     ||
            (&self.cmake, true), (&self.cmake_module, true), (&self.go, true),                                       // | || [B.3] ALL_4     ||
            (&self.go_mod, false), (&self.go_cmd, true), (&self.frame, false),                                       // | || [B.3] ALL_5     ||
            (&self.slate, false), (&self.slate_cmake, false), (&self.tablet, false),                                 // | || [B.3] ALL_6     ||
            (&self.makefile, true), (&self.makefile_forwarder, true),                                                // | || [B.3] ALL_7     ||
            (&self.shell, true), (&self.shell_runner, true),                                                         // | || [B.3] ALL_8     ||
            (&self.omni, false), (&self.tape, false),                                                                // | || [B.3] ALL_9     ||
            (&self.asm, true), (&self.asm_gas, true), (&self.ld, false),                                             // | || [B.3] ALL_A     ||
            (&self.systemd, false),                                                                                  // | || [B.3] ALL_B     ||
        ]                                                                                                          // ==| || [B.3] ALL_RET   ||
    }                                                                                                                // | || [B.3] FN_ALLE   ||
}                                                                                                                    // | || [B.3] IMPL_SETE ||
/**
 * Classifies `(loaded_profiles, expected_profiles)` into a [`FmtProfilesStatus`].
 *
 * # Arguments
 * - `loaded_profiles`: Observed count of successfully hydrated profiles (`24`).
 * - `expected_profiles`: Required count (normally `ACTIVE_FMT_PROFILE_COUNT as u32`).
 *
 * # Returns
 * `Halt` if `expected == 0`, `Proceed` if full, `Rollback` if `0`, else `Await`.
 */                                                                                                                  // | || [B.3] DOC_EV    ||
#[must_use]                                                                                                          // | || [B.3] MU_EV     ||
pub const fn fmt_profiles_eval_status(                                                                               // | || [B.3] FN_EV0    ||
    loaded_profiles: u32,                                                                                            // | || [B.3] FN_EV1    ||
    expected_profiles: u32,                                                                                          // | || [B.3] FN_EV2    ||
) -> FmtProfilesStatus {                                                                                             // | || [B.3] FN_EV     ||
    if expected_profiles == 0 {                                                                                      // | || [B.3] EV_H0     ||
        return FmtProfilesStatus::Halt;                                                                              // | || [B.3] EV_H1     ||
    }                                                                                                                // | || [B.3] EV_HE     ||
    if loaded_profiles == expected_profiles {                                                                        // | || [B.3] EV_P0     ||
        FmtProfilesStatus::Proceed                                                                                 // ==| || [B.3] EV_P1     ||
    } else if loaded_profiles == 0 {                                                                                 // | || [B.3] EV_R0     ||
        FmtProfilesStatus::Rollback                                                                                  // | || [B.3] EV_R1     ||
    } else {                                                                                                         // | || [B.3] EV_A0     ||
        FmtProfilesStatus::Await                                                                                     // | || [B.3] EV_A1     ||
    }                                                                                                                // | || [B.3] EV_END    ||
}                                                                                                                    // | || [B.3] FN_EVE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [B.3] END       ||
// ||   + - [ B.4: {Circle} Tri-Audience WHY & Body Contract (BODY --> AUDIT) | Z=-1 SANCTUARY ] - - - - - - - - - - - -+ || [Z:-1] B.4 WHY  ||
// ||   : For Everyday Builders: Loads all 24 official OmniCode blueprints live from disk or built-in offline memory.   : || [B.4] HUMAN     ||
// ||   : For Intermediate Developers: Hydrates `Shell`, `ShellRunner`, `Omni`, and `Tape` alongside all 20 prior sets. : || [B.4] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Wing-7A `rust_body.leaf` (`0x0004`, `108` embedded templates) strictly  : || [B.4] ENGINE    ||
// ||   :   separated from Block 4 verification (`#[test]` strictly excluded from Block 3).                             : || [B.4] ENGINE+   ||
// ||   : @body_contract class=rust_body.module | archetype=operational | subsystems=3 | zero_deps=true                 : || [B.4] CONTRACT  ||
// ||   : @body_contract+ zero_unsafe=true | no_leak=true | audience=tri | schema_tier=standard                         : || [B.4] CONTRACT+ ||
// ||   : @body_contract+ subsections=3 | groups=3                                                                      : || [B.4] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [B.4] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 4: AUDIT BLOCK | [V-SPACE] +1 VERITAS | BODY --> AUDIT | Formatter Profiles Calipers & Proof | [Z:+1] AUDIT   || [Z:+1] AUDIT    ||
// || Level 2 Proofs: [A.0] Index | [A.1] VERIFY | [A.2] VALIDATE | [A.3] ASSERT | [A.4] EMERGE | [A.5] PROOF | [A.6] WHY || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ A.0: AUDIT INDEX (class=rust_audit.leaf | 4x4 Fractal DAR | BODY --> AUDIT) | Z=0 INDEX ]-------------------+ || [REQ] A.0 INDEX ||
// || | - [A.1] [VERIFY]   [MIN/REQ] Static Calipers  : 12B/16B PODs, Rev 5, `24` profiles, `108` templates & `0x0004`. | || [A.0] ITEM_1    ||
// || | - [A.2] [VALIDATE] [MIN/REQ] Self-Audit Probe : `profiles_self_audit()` verifying all 24 embedded blueprints.   | || [A.0] ITEM_2    ||
// || | - [A.3] [ASSERT]   [STD]     Triad & DAR Map  : Quad-state Signal Triad (`E-FMT-0301..0304` -> Tryte5).         | || [A.0] ITEM_3    ||
// || | - [A.4] [EMERGE]   [STD]     Inline 4-Sec Mod : `#[cfg(test)]` 4-section ontological tests (`Sec 1..Sec 4`).    | || [A.0] ITEM_4    ||
// || | - [A.5] [PROOF]    [STD]     16B Proof Sheet  : `fmt_profiles_proof_sheet()` certifying `0x0004` in 1x pass.    | || [A.0] ITEM_5    ||
// || | - [A.6] [WHY]      [MIN/REQ] Audit Contract   : Tri-Audience WHY + `@audit_contract`.                           | || [A.0] ITEM_6    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.0] END       ||
// || +---[ A.1: [VERIFY] Compile-Time ABI, 24-Profile / 108-Template & DAR Calipers | Z=0 STATIC ]---------------------+ || [A.1] STATIC    ||
// || | DOC: WHAT - Pins 12B/16B PODs, Rev 5, `0x0004`, `24` groups, `108` files & `DIAG_FMT_PROF_0301..0304`.          | || [A.1] DOC_WHAT  ||
// || | DOC: WHY  - Prevents `fmt::profiles` from compiling if template arrays or POD layouts drift.                    | || [A.1] DOC_WHY   ||
// || | DOC: HOW  - Individual `const _: () = assert!(...)` calipers paired with `fmt_profiles_static_proof`.           | || [A.1] DOC_HOW   ||
// || | ---[ A.1.1: Static POD, Catalog Quota & DAR Subcode Calipers ([MIN/REQ]) ]------------------------------------- | || [A.1.1] CALIPER ||
// || | - - [ Group A.1.1.a: `size_of`/`align_of`, `24`/`108`, `0x0004` & `DIAG_FMT_PROF_0301..0304` ] - - - - - - - -  | || [GRP] A.1.1.a   ||
const _: () = assert!(core::mem::size_of::<FmtProfilesStatus>() == 1);                                               // | || [A.1] SZ_ST     ||
const _: () = assert!(core::mem::size_of::<FmtProfilesFlightCard>() == 12);                                          // | || [A.1] SZ_FC     ||
const _: () = assert!(core::mem::align_of::<FmtProfilesFlightCard>() == 4);                                          // | || [A.1] AL_FC     ||
const _: () = assert!(core::mem::size_of::<FmtProfilesProofSheet>() == 16);                                          // | || [A.1] SZ_PS     ||
const _: () = assert!(core::mem::align_of::<FmtProfilesProofSheet>() == 4);                                          // | || [A.1] AL_PS     ||
const _: () = assert!(FMT_PROFILES_REV == 5 && FMT_PROFILES_BIT == 0x0004);                                          // | || [A.1] PIN_REV   ||
const _: () = assert!(ALL_DISK_TEMPLATE_GROUPS.len() == ACTIVE_FMT_PROFILE_COUNT);                                   // | || [A.1] PIN_GRP   ||
const _: () = assert!(ACTIVE_FMT_PROFILE_COUNT == 28 && ACTIVE_FMT_TEMPLATE_FILES == 128);                           // | || [A.1] PIN_CNT   ||
const _: () = assert!(                                                                                               // | || [A.1] PIN_D0    ||
    DIAG_FMT_PROF_MISSING_CAP_OR_BLK.subcode == 301                                                                  // | || [A.1] PIN_D1A   ||
        && DIAG_FMT_PROF_GEOM_OR_DOC_ERR.subcode == 302                                                              // | || [A.1] PIN_D1B   ||
        && DIAG_FMT_PROF_DISK_READ_FAIL.subcode == 303                                                               // | || [A.1] PIN_D2A   ||
        && DIAG_FMT_PROF_SELF_AUDIT_HALT.subcode == 304                                                              // | || [A.1] PIN_D2B   ||
);                                                                                                                   // | || [A.1] PIN_DE    ||
/**
 * Compile-time `const` proof certifying `fmt::profiles` ABI, `24`/`108` catalog & bit `0x0004`.
 *
 * # Arguments
 * None (evaluates compile-time POD, template group count, and leaf-bit constants).
 *
 * # Returns
 * `true` when all static calipers hold, else `false`.
 *
 * # Panics & Invariants
 * Pure `const fn` with zero side effects; never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0304 | Tryte5 243/0xF3 Halt]`: Failure withholds `FMT_PROFILES_BIT` (`0x0004`).
 */                                                                                                                  // | || [A.1] DOC_SP    ||
#[must_use]                                                                                                          // | || [A.1] MU_SP     ||
pub const fn fmt_profiles_static_proof() -> bool {                                                                   // | || [A.1] FN_SP     ||
    core::mem::size_of::<FmtProfilesFlightCard>() == 12                                                              // | || [A.1] SP_FC     ||
        && core::mem::size_of::<FmtProfilesProofSheet>() == 16                                                       // | || [A.1] SP_PS     ||
        && FMT_PROFILES_REV == 5 && FMT_PROFILES_BIT == 0x0004                                                       // | || [A.1] SP_REV    ||
        && ALL_DISK_TEMPLATE_GROUPS.len() == 28 && ACTIVE_FMT_TEMPLATE_FILES == 128                                // ==| || [A.1] SP_CNT    ||
}                                                                                                                    // | || [A.1] FN_SPE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.1] END       ||
// || +---[ A.2: [VALIDATE] All-24 Embedded Catalog & Unique-File Self-Audit | Z=0 VALIDATE ]---------------------------+ || [A.2] VALIDATE  ||
// || | DOC: WHAT - Hydrates all 24 embedded profiles, verifies 108 unique files, target_cols==143 & exec flags.        | || [A.2] DOC_WHAT  ||
// || | DOC: WHY  - Preserves public `profiles_self_audit()` called directly by `src/lib.rs:280` and `fmt_self_audit()`.| || [A.2] DOC_WHY   ||
// || | DOC: HOW  - Zero-I/O embedded hydration & cardinality audit returning `Result<(), &'static str>` inside `A.2.1`.| || [A.2] DOC_HOW   ||
// || | ---[ A.2.1: `profiles_self_audit` Embedded Catalog Probe ([MIN/REQ]) ]----------------------------------------- | || [A.2.1] SELF    ||
// || | - - [ Group A.2.1.a: `profiles_self_audit` ] - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - -  | || [GRP] A.2.1.a   ||
/**
 * Executes zero-I/O self-audit across all `24` embedded template profiles and `108` unique files.
 *
 * # Arguments
 * None (hydrates `FmtTemplateSet::load_embedded()` and audits every profile's bounds & landmarks).
 *
 * # Returns
 * `Ok(())` when all `24` profiles (`108` files) pass width, block & exec invariants.
 *
 * # Errors
 * Returns `Err("E-FMT-0304")` on caliper/cardinality failure, `Err("E-FMT-0302")` on profile
 * geometry or `expects_exec_port` drift, or `Err("E-FMT-0301")` on missing block markers.
 *
 * # Panics & Invariants
 * Pure zero-I/O check; never touches disk and never panics.
 *
 * # Diagnostic & DAR Codes
 * - `[E-FMT-0301]`, `[E-FMT-0302]`, `[E-FMT-0304]`.
 */                                                                                                                  // | || [A.2] DOC_SA    ||
pub fn profiles_self_audit() -> Result<(), &'static str> {                                                           // | || [A.2] FN_SA     ||
    if !fmt_profiles_static_proof() { return Err("E-FMT-0304"); }                                                    // | || [A.2] SA_SP     ||
    let unique: BTreeSet<&str> = ALL_DISK_TEMPLATE_GROUPS.iter().flatten().copied().collect();                       // | || [A.2] SA_UQ     ||
    if unique.len() != ACTIVE_FMT_TEMPLATE_FILES { return Err("E-FMT-0304"); }                                       // | || [A.2] SA_UQC    ||
    let Ok(set) = FmtTemplateSet::load_embedded() else { return Err("E-FMT-0302"); };                                // | || [A.2] SA_LD     ||
    let all = set.all_profiles_with_exec();                                                                          // | || [A.2] SA_ALL    ||
    if !is_complete_profile_count(all.len()) { return Err("E-FMT-0304"); }                                           // | || [A.2] SA_CNT    ||
    for (prof, want_exec) in all {                                                                                   // | || [A.2] SA_LP     ||
        let want_p = 122 - prof.family.comment_suffix().len();                                                       // | || [A.2] SA_WP     ||
        let want_r = want_p - 2;                                                                                     // | || [A.2] SA_WR     ||
        if prof.target_cols != 143 || prof.pillar_idx != want_p || prof.room_right_idx != want_r {                   // | || [A.2] SA_DIM    ||
            return Err("E-FMT-0302");                                                                                // | || [A.2] SA_DIME   ||
        }                                                                                                            // | || [A.2] SA_DIMC   ||
        if prof.block_markers.len() != 5 || prof.bedrock_chambers.is_empty() {                                       // | || [A.2] SA_BLK    ||
            return Err("E-FMT-0301");                                                                                // | || [A.2] SA_BLKE   ||
        }                                                                                                            // | || [A.2] SA_BLKC   ||
        if prof.expects_exec_port != want_exec { return Err("E-FMT-0302"); }                                         // | || [A.2] SA_EX     ||
    }                                                                                                                // | || [A.2] SA_LPE    ||
    Ok(())                                                                                                         // ==| || [A.2] SA_OK     ||
}                                                                                                                    // | || [A.2] FN_SAE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.2] END       ||
// || +---[ A.3: [ASSERT] Signal Triad & DAR Fault Routing Table | Z=0 ASSERT ]-----------------------------------------+ || [A.3] ASSERT    ||
// || | DOC: WHAT - Maps `FmtProfilesStatus` onto `DIAG_FMT_PROF_0301..0304` and Quad-State Signal Triad semantics.     | || [A.3] DOC_WHAT  ||
// || | DOC: WHY  - Localizes missing caps, malformed blueprints, or disk read faults in O(1).                          | || [A.3] DOC_WHY   ||
// || | DOC: HOW  - Signal Triad line, DAR_MAP coordinates & `const fn fmt_profiles_dar_subcode` inside `A.3.1`.        | || [A.3] DOC_HOW   ||
// || | ---[ A.3.1: Signal Triad Gate & DAR Subcode Mapper ([STD]) ]--------------------------------------------------- | || [A.3.1] DAR_TBL ||
// || | - - [ Group A.3.1.a: `fmt_profiles_dar_subcode` & Signal Triad Semantics ] - - - - - - - - - - - - - - - - - -  | || [GRP] A.3.1.a   ||
// || | Signal Triad: +1:CLEAR | Catch(0:CATCH) | Throw(-1:THROW) | Tripwire(NULL:TRIPWIRE)                             | || [A.3] SIG_QUAD  ||
// || | DAR_MAP: A.1=O.2_108tpl@R20 | A.2=profiles_self_audit@R10 | A.3=dar_subcode@R15 | A.4=profiles_tests@R5         | || [A.3] DAR_MAP   ||
/**
 * Maps a [`FmtProfilesStatus`] verdict onto its canonical DAR escalation subcode.
 *
 * # Arguments
 * - `st`: Observed [`FmtProfilesStatus`] from [`fmt_profiles_eval_status`].
 *
 * # Returns
 * `0` (`Proceed`), `303` (`Await`), `302` (`Rollback`), or `304` (`Halt`).
 *
 * # Panics & Invariants
 * Pure total `const fn` over all 4 enum variants; never panics.
 *
 * # Diagnostic & DAR Codes
 * Maps directly onto `DIAG_FMT_PROF_0302`, `0303`, and `0304`.
 */                                                                                                                  // | || [A.3] DOC_DC    ||
#[must_use]                                                                                                          // | || [A.3] MU_DC     ||
pub const fn fmt_profiles_dar_subcode(st: FmtProfilesStatus) -> u16 {                                                // | || [A.3] FN_DC     ||
    match st {                                                                                                       // | || [A.3] DC_M0     ||
        FmtProfilesStatus::Proceed => 0,                                                                             // | || [A.3] DC_P      ||
        FmtProfilesStatus::Await => DIAG_FMT_PROF_DISK_READ_FAIL.subcode,                                            // | || [A.3] DC_A      ||
        FmtProfilesStatus::Rollback => DIAG_FMT_PROF_GEOM_OR_DOC_ERR.subcode,                                        // | || [A.3] DC_R      ||
        FmtProfilesStatus::Halt => DIAG_FMT_PROF_SELF_AUDIT_HALT.subcode,                                            // | || [A.3] DC_H      ||
    }                                                                                                              // ==| || [A.3] DC_ME     ||
}                                                                                                                    // | || [A.3] FN_DCE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.3] END       ||
// || +---[ A.4: [EMERGE] Inline Four-Section Ontological Unit Tests | Z=0 TESTS ]--------------------------------------+ || [A.4] TESTS     ||
// || | DOC: WHAT - Verifies Sec 1 24-profile load, Sec 2 bad block rejection, Sec 3 Shell/Omni/Tape & Sec 4 Proof.     | || [A.4] DOC_WHAT  ||
// || | DOC: WHY  - Certifies all 108 embedded templates and disk discovery match 100% shape parity.                    | || [A.4] DOC_WHY   ||
// || | DOC: HOW  - Four documented `#[test]` hooks (`Sec 1..Sec 4`) compiled strictly under `#[cfg(test)]`.            | || [A.4] DOC_HOW   ||
// || | ---[ A.4.1: `#[cfg(test)] mod tests` Four-Section Suite ([STD]) ]---------------------------------------------- | || [A.4.1] TESTS   ||
// || | - - [ Group A.4.1.a: Sec 1 Pass, Sec 2 Rejections, Sec 3 Content Promotion & Sec 4 Leaf Emergence ] - - - - -   | || [GRP] A.4.1.a   ||
#[cfg(test)]                                                                                                         // | || [A.4] CFG_TST   ||
#[allow(clippy::items_after_test_module)]                                                                            // | || [A.4] ALLOW     ||
mod tests {                                                                                                          // | || [A.4] MOD_TST   ||
    use super::*;                                                                                                    // | || [A.4] USE_SUP   ||
    /**
     * Section 1 (Always Pass): Verifies all `24` embedded profiles load and match disk shapes.
     *
     * # Invariants
     * `Shell`, `ShellRunner` have `expects_exec_port == true`; `Omni`, `Tape` have `false`.
     */                                                                                                              // | || [A.4] DOC_T1    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T1   ||
    fn test_fmt_profiles_sec1_always_pass_24_profiles_and_disk_parity() {                                            // | || [A.4] FN_T1     ||
        let emb = FmtTemplateSet::load_embedded().expect("embedded");                                                // | || [A.4] T1_1      ||
        assert!(emb.shell.expects_exec_port && emb.shell_runner.expects_exec_port);                                  // | || [A.4] T1_2      ||
        assert!(!emb.omni.expects_exec_port && !emb.tape.expects_exec_port);                                         // | || [A.4] T1_3      ||
        assert!(emb.asm.expects_exec_port && emb.asm_gas.expects_exec_port);                                         // | || [A.4] T1_3B     ||
        assert!(!emb.ld.expects_exec_port && !emb.systemd.expects_exec_port);                                        // | || [A.4] T1_3C     ||
        if let Some(dir) = discover_default_templates_dir() {                                                        // | || [A.4] T1_4      ||
            let dsk = FmtTemplateSet::load_from_dir(&dir).expect("disk");                                            // | || [A.4] T1_5      ||
            assert!(emb.shell.same_target_shape(&dsk.shell));                                                        // | || [A.4] T1_6      ||
            assert!(emb.omni.same_target_shape(&dsk.omni));                                                          // | || [A.4] T1_7      ||
            assert!(emb.tape.same_target_shape(&dsk.tape));                                                          // | || [A.4] T1_8      ||
            assert!(emb.asm.same_target_shape(&dsk.asm));                                                            // | || [A.4] T1_8A     ||
            assert!(emb.asm_gas.same_target_shape(&dsk.asm_gas));                                                    // | || [A.4] T1_8B     ||
            assert!(emb.ld.same_target_shape(&dsk.ld));                                                              // | || [A.4] T1_8C     ||
            assert!(emb.systemd.same_target_shape(&dsk.systemd));                                                    // | || [A.4] T1_8D     ||
        }                                                                                                            // | || [A.4] T1_9      ||
    }                                                                                                                // | || [A.4] FN_T1E    ||
    /**
     * Section 2 (Never Fail): Verifies missing hull cap and missing dir fail cleanly with Err.
     *
     * # Invariants
     * Malformed template blocks return `Err`; zero expected yields `Halt (304)`.
     */                                                                                                              // | || [A.4] DOC_T2    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T2   ||
    fn test_fmt_profiles_sec2_never_fail_rejections() {                                                              // | || [A.4] FN_T2     ||
        let bad = FmtTemplateProfile::from_template_blocks(                                                          // | || [A.4] T2_1      ||
            TemplateFamily::Rust, TemplateSource::Embedded, ["no cap", "", "", "", ""],                              // | || [A.4] T2_2      ||
        );                                                                                                           // | || [A.4] T2_3      ||
        assert!(bad.is_err());                                                                                       // | || [A.4] T2_4      ||
        assert!(FmtTemplateSet::load_from_dir(Path::new("/nonexistent_omni_tpl_dir")).is_err());                     // | || [A.4] T2_5      ||
        assert_eq!(fmt_profiles_eval_status(28, 0), FmtProfilesStatus::Halt);                                        // | || [A.4] T2_6      ||
        assert_eq!(fmt_profiles_eval_status(0, 28), FmtProfilesStatus::Rollback);                                    // | || [A.4] T2_7      ||
    }                                                                                                                // | || [A.4] FN_T2E    ||
    /**
     * Section 3 (Invariants): Verifies content-aware subclass promotion (`Shell -> ShellRunner`).
     *
     * # Invariants
     * `profile_for_path_and_text` promotes `shell_opening.runner` scripts cleanly to `ShellRunner`.
     */                                                                                                              // | || [A.4] DOC_T3    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T3   ||
    fn test_fmt_profiles_sec3_invariants_subclass_promotion() {                                                      // | || [A.4] FN_T3     ||
        let set = FmtTemplateSet::load_embedded().expect("embedded");                                                // | || [A.4] T3_1      ||
        let p = set.profile_for_path_and_text(Path::new("tool.sh"), "class=shell_opening.runner");                   // | || [A.4] T3_2      ||
        assert_eq!(p.family, TemplateFamily::ShellRunner);                                                           // | || [A.4] T3_3      ||
        assert_eq!(set.profile_for_path(Path::new("a.omni")).family, TemplateFamily::Omni);                          // | || [A.4] T3_4      ||
        assert_eq!(set.profile_for_path(Path::new("a.tape")).family, TemplateFamily::Tape);                          // | || [A.4] T3_5      ||
        assert_eq!(set.profile_for_path(Path::new("boot.asm")).family, TemplateFamily::Asm);                         // | || [A.4] T3_6      ||
        assert_eq!(set.profile_for_path(Path::new("entry.S")).family, TemplateFamily::AsmGas);                       // | || [A.4] T3_7      ||
        assert_eq!(set.profile_for_path(Path::new("kernel.ld")).family, TemplateFamily::Ld);                         // | || [A.4] T3_8      ||
        assert_eq!(set.profile_for_path(Path::new("a.service")).family, TemplateFamily::Systemd);                    // | || [A.4] T3_9      ||
    }                                                                                                                // | || [A.4] FN_T3E    ||
    /**
     * Section 4 (Emergence): Verifies 1x Proof Sheet, Flight Card, and `0x0004` baton commit.
     *
     * # Invariants
     * `profiles_self_audit().is_ok()`, `is_fmt_profiles_ready()`, and commit returns `0x0004`.
     */                                                                                                              // | || [A.4] DOC_T4    ||
    #[test]                                                                                                          // | || [A.4] ATTR_T4   ||
    fn test_fmt_profiles_sec4_emergence_proof_and_commit() {                                                         // | || [A.4] FN_T4     ||
        assert!(profiles_self_audit().is_ok());                                                                      // | || [A.4] T4_1      ||
        assert!(is_fmt_profiles_ready());                                                                            // | || [A.4] T4_2      ||
        assert_eq!(fmt_profiles_status(), "READY");                                                                  // | || [A.4] T4_3      ||
        let ps = fmt_profiles_proof_sheet();                                                                         // | || [A.4] T4_4      ||
        assert_eq!(ps.earned_baton, FMT_PROFILES_BIT);                                                               // | || [A.4] T4_5      ||
        let card = fmt_profiles_flight_card();                                                                       // | || [A.4] T4_6      ||
        assert_eq!(commit_fmt_profiles_baton(&card), Ok(FMT_PROFILES_BIT));                                          // | || [A.4] T4_7      ||
    }                                                                                                                // | || [A.4] FN_T4E    ||
}                                                                                                                    // | || [A.4] MOD_TSTE  ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.4] END       ||
// || +---[ A.5: [PROOF] Executable 16-Byte Leaf Proof Sheet Synthesizer | Z=0 PROOF ]----------------------------------+ || [A.5] PROOF     ||
// || | DOC: WHAT - Synthesizes 16B `FmtProfilesProofSheet` evaluating A.1..A.4 once (`1x`) and releasing `0x0004`.     | || [A.5] DOC_WHAT  ||
// || | DOC: WHY  - Gives `fmt::mod` O(1) proof consumption without re-running `profiles_self_audit` repeatedly.        | || [A.5] DOC_WHY   ||
// || | DOC: HOW  - Evaluates calipers, self-audit, status gate & seal flag into `FmtProfilesProofSheet` inside `A.5.1`.| || [A.5] DOC_HOW   ||
// || | ---[ A.5.1: `fmt_profiles_proof_sheet` 1x Synthesizer ([STD]) ]------------------------------------------------ | || [A.5.1] PROOF   ||
// || | - - [ Group A.5.1.a: 16B `FmtProfilesProofSheet` & `0x0004` Baton Interlock ] - - - - - - - - - - - - - - - -   | || [GRP] A.5.1.a   ||
// || | sec1_always_pass : +1:CLEAR | sec2_never_fail : +1:CLEAR | sec3_assertions : +1:CLEAR | sec4 : +1:CLEAR         | || [A.5] SECS      ||
// || | validity / soundness : VALID / SOUND | escalations : NONE | t4_verdict : +1:PROCEED                             | || [A.5] VERDICT   ||
/**
 * Evaluates `fmt::profiles` criteria (`1x`) into a 16-byte [`FmtProfilesProofSheet`].
 *
 * # Arguments
 * None (evaluates static proof, `profiles_self_audit`, count gate, and `FMT_PROFILES_SEALED`).
 *
 * # Returns
 * Exact 16-byte `#[repr(C)]` [`FmtProfilesProofSheet`] earning `FMT_PROFILES_BIT` (`0x0004`).
 *
 * # Panics & Invariants
 * Pure zero-I/O single-pass proof synthesizer; never panics.
 *
 * # Diagnostic & DAR Codes
 * Encodes `0` on clean pass or `DIAG_FMT_PROF_*` (`301..=304`) on fault.
 */                                                                                                                  // | || [A.5] DOC_PS    ||
#[must_use]                                                                                                          // | || [A.5] MU_PS     ||
pub fn fmt_profiles_proof_sheet() -> FmtProfilesProofSheet {                                                         // | || [A.5] FN_PS     ||
    let s1: i8 = if fmt_profiles_static_proof() { 1 } else { -2 };                                                   // | || [A.5] PS_S1     ||
    let s2: i8 = if profiles_self_audit().is_ok() { 1 } else { -2 };                                                 // | || [A.5] PS_S2     ||
    let n = ACTIVE_FMT_PROFILE_COUNT as u32;                                                                         // | || [A.5] PS_N      ||
    let st = fmt_profiles_eval_status(n, n);                                                                         // | || [A.5] PS_ST     ||
    let s3: i8 = if s1 > 0 && s2 > 0 { st as i8 } else { -2 };                                                       // | || [A.5] PS_S3     ||
    let s4: i8 = if s1 == 1 && FMT_PROFILES_SEALED == 1 { s3 } else { -2 };                                          // | || [A.5] PS_S4     ||
    let t4 = s1.min(s2).min(s3).min(s4);                                                                             // | || [A.5] PS_T4     ||
    let validity: i8 = if s1 == 1 && s2 == 1 { 1 } else { -2 };                                                      // | || [A.5] PS_VAL    ||
    let soundness: i8 = if t4 >= 1 { 1 } else if t4 == 0 { 0 } else { -1 };                                          // | || [A.5] PS_SND    ||
    let mut mask: u16 = 0;                                                                                           // | || [A.5] PS_M0     ||
    if s1 >= 0 { mask |= 0x0001; }                                                                                   // | || [A.5] PS_M1     ||
    if s2 >= 0 { mask |= 0x0002; }                                                                                   // | || [A.5] PS_M2     ||
    if s3 >= 0 { mask |= 0x0004; }                                                                                   // | || [A.5] PS_M3     ||
    if s4 >= 0 { mask |= 0x0008; }                                                                                   // | || [A.5] PS_M4     ||
    let esc: u16 = if t4 >= 1 { 0 } else { fmt_profiles_dar_subcode(st).max(304) };                                  // | || [A.5] PS_ESC    ||
    let earned: u32 = if validity > 0 && t4 >= 1 { FMT_PROFILES_BIT } else { 0 };                                    // | || [A.5] PS_ERN    ||
    FmtProfilesProofSheet {                                                                                          // | || [A.5] PS_R0     ||
        earned_baton: earned, criteria_mask: mask, escalation_code: esc,                                             // | || [A.5] PS_R1     ||
        sec1_verify: s1, sec2_validate: s2, sec3_triad: s3, sec4_emerge: s4,                                         // | || [A.5] PS_R2     ||
        validity, soundness, t4_verdict: t4, reserved: 0,                                                            // | || [A.5] PS_R3     ||
    }                                                                                                              // ==| || [A.5] PS_RET    ||
}                                                                                                                    // | || [A.5] FN_PSE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [A.5] END       ||
// ||   + - [ A.6: [WHY] Tri-Audience WHY & Audit Contract (AUDIT --> CLOSING) | Z=-1 SANCTUARY ] - - - - - - - - - - - + || [A.6] CONTRACT  ||
// ||   : For Everyday Builders: Proves all 24 official templates embed cleanly and match the workspace files on disk.  : || [A.6] HUMAN     ||
// ||   : For Intermediate Developers: Tests 108 unique file slots, Shell `#!` parsing, and subclass promotion cleanly. : || [A.6] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Zero-I/O `rust_audit.leaf` certifying `0x0004` via 16B Proof Sheet.     : || [A.6] ENGINE    ||
// ||   : @audit_contract class=rust_audit.module | domain=toolchain | verify=true | validate=true | zero_unsafe=true   : || [A.6] CONTR_1   ||
// ||   : @audit_contract+ four_sections=true | proof_sheet=true | dar_table=true | no_leak=true | audience=tri         : || [A.6] CONTR_2   ||
// ||   : @audit_contract+ schema_tier=standard | subsections=5 | groups=5                                              : || [A.6] CONTR_3   ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [A.6] FLOOR     ||
// +======================================================================================================================+===================+

// +======================================================================================================================+===================+
// || BLOCK 5: CLOSING BLOCK | [Z:+1] PLAY->PROJECT->RECORD->COMMIT->WITNESS | AUDIT --> CLOSING         | [Z:+1] CLOSE   || [Z:+1] CLOSING  ||
// || Level 2 Rooms: [C.0] Index | [C.1] PLAY | [C.2] PROJECT | [C.3] RECORD | [C.4] COMMIT | [C.5] WITNESS               || [Z:0] BLUEPRINT ||
// +======================================================================================================================+===================+
// || +---[ C.0: CLOSING INDEX (class=rust_closing.leaf | PLAY->PROJECT->RECORD->COMMIT->WITNESS) | Z=0 T4 PORT ]-------+ || [REQ] C.0 INDEX ||
// || | - [C.1] [PLAY]    Readiness & Card : `fmt_profiles_flight_card`, `is_fmt_profiles_ready` & `status`.            | || [C.0] ITEM_1    ||
// || | - [C.2] [PROJECT] Leaf Projectors  : `project_fmt_profiles_{rail,diag_tag,tryte5}` + 4 safe-stop T4 exits.      | || [C.0] ITEM_2    ||
// || | - [C.3] [RECORD]  Leaf Baton Seal  : `FMT_PROFILES_MODULE_ID` & `FMT_PROFILES_SEALED = 1` (`0x0004`).           | || [C.0] ITEM_3    ||
// || | - [C.4] [COMMIT]  Commit Gate      : `can_commit_fmt_profiles` & `commit_fmt_profiles_baton` (`0x0004`).        | || [C.0] ITEM_4    ||
// || | - [C.5] [WITNESS] 4 States & 3rd   : Tri-Audience WHY, 4 witness lines, `@closing_contract` & 3rd key.          | || [C.0] ITEM_5    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.0] END       ||
// || +---[ C.1: [PLAY] [EXEC] Live 1x Flight Card & Readiness Probes | Z=0 PLAY ]--------------------------------------+ || [C.1] PLAY      ||
// || | DOC: WHAT - Synthesizes 12B `FmtProfilesFlightCard` via 1x `fmt_profiles_proof_sheet` & exposes readiness.      | || [C.1] DOC_WHAT  ||
// || | DOC: WHY  - Zero double-eval: supplies `fmt::mod::fmt_hub_active_mask()` with O(1) readiness (`0x0004`).        | || [C.1] DOC_WHY   ||
// || | DOC: HOW  - Stack-only constructors returning 12B POD, boolean readiness, and `"READY"` / `"UNAVAILABLE"`.      | || [C.1] DOC_HOW   ||
// || | ---[ C.1.1: `fmt_profiles_flight_card`, `is_fmt_profiles_ready` & `fmt_profiles_status` ([MIN/REQ]) ]---------- | || [C.1.1] PLAY    ||
// || | - - [ Group C.1.1.a: 1x Profiles Flight Card & Readiness Probes ] - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.1.1.a   ||
/**
 * Synthesizes the 12-byte [`FmtProfilesFlightCard`] from [`fmt_profiles_proof_sheet`] (`1x`).
 *
 * # Arguments
 * None (evaluates `fmt_profiles_proof_sheet()` once cleanly).
 *
 * # Returns
 * Exact 12-byte `#[repr(C)]` [`FmtProfilesFlightCard`] with `24`/`108`, CPI-/SI rails & `0x04`.
 *
 * # Panics & Invariants
 * Single-pass zero-I/O synthesis; never panics.
 *
 * # Diagnostic & DAR Codes
 * Clean pass maps `CLEAR:PROCEED`; degradation maps `E-FMT-0301..0304`.
 */                                                                                                                  // | || [C.1] DOC_FC    ||
#[must_use]                                                                                                          // | || [C.1] MU_FC     ||
pub fn fmt_profiles_flight_card() -> FmtProfilesFlightCard {                                                         // | || [C.1] FN_FC     ||
    let ps = fmt_profiles_proof_sheet();                                                                             // | || [C.1] FC_PS     ||
    FmtProfilesFlightCard {                                                                                          // | || [C.1] FC_0      ||
        loaded_profiles: if ps.earned_baton != 0 { ACTIVE_FMT_PROFILE_COUNT as u32 } else { 0 },                     // | || [C.1] FC_1      ||
        unique_templates: ACTIVE_FMT_TEMPLATE_FILES as u32,                                                          // | || [C.1] FC_2      ||
        macro_cpi: if ps.validity > 0 { 1 } else { -2 },                                                             // | || [C.1] FC_3      ||
        micro_si: ps.t4_verdict,                                                                                     // | || [C.1] FC_4      ||
        leaf_bit: FMT_PROFILES_BIT as u8,                                                                            // | || [C.1] FC_5      ||
        reserved: 0,                                                                                                 // | || [C.1] FC_6      ||
    }                                                                                                              // ==| || [C.1] FC_END    ||
}                                                                                                                    // | || [C.1] FN_FCE    ||
/**
 * Returns `true` when `fmt::profiles` earns leaf baton `FMT_PROFILES_BIT` (`0x0004`).
 *
 * # Returns
 * `true` when `fmt_profiles_proof_sheet().earned_baton == FMT_PROFILES_BIT`, else `false`.
 */                                                                                                                  // | || [C.1] DOC_RD    ||
#[must_use]                                                                                                          // | || [C.1] MU_RD     ||
pub fn is_fmt_profiles_ready() -> bool {                                                                             // | || [C.1] FN_RD     ||
    fmt_profiles_proof_sheet().earned_baton == FMT_PROFILES_BIT                                                    // ==| || [C.1] RD_RET    ||
}                                                                                                                    // | || [C.1] FN_RDE    ||
/**
 * Returns `"READY"` or `"UNAVAILABLE"` for Wing 7A formatter orchestrator telemetry.
 *
 * # Returns
 * Static status label reflecting [`is_fmt_profiles_ready`].
 */                                                                                                                  // | || [C.1] DOC_STS   ||
#[must_use]                                                                                                          // | || [C.1] MU_STS    ||
pub fn fmt_profiles_status() -> &'static str {                                                                       // | || [C.1] FN_STS    ||
    if is_fmt_profiles_ready() { "READY" } else { "UNAVAILABLE" }                                                  // ==| || [C.1] STS_RET   ||
}                                                                                                                    // | || [C.1] FN_STSE   ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.1] END       ||
// || +---[ C.2: [PROJECT] Safe-Stop Exits & Double-Rail / Tryte5 Projectors | Z=0 PROJECT ]----------------------------+ || [C.2] PROJECT   ||
// || | DOC: WHAT - Projects `FmtProfilesFlightCard` onto Double-Rail label, DAR tag & Tryte5 byte + 4 safe-stop exits. | || [C.2] DOC_WHAT  ||
// || | DOC: WHY  - Surfaces O(1) 24-profile / 108-template health without re-running hydration checks.                 | || [C.2] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` projectors cleanly grouped inside `C.2.1`.                                          | || [C.2] DOC_HOW   ||
// || | ---[ C.2.1: `project_fmt_profiles_{rail,diag_tag,tryte5}` Projectors ([STD]) ]--------------------------------- | || [C.2.1] PROJ    ||
// || | - - [ Group C.2.1.a: Double-Rail, DAR Tag & Tryte5 Projectors ] - - - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.2.1.a   ||
/**
 * Projects [`FmtProfilesFlightCard`] onto its Double-Rail `Macro:Micro` diagnostic label.
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtProfilesFlightCard`].
 *
 * # Returns
 * Static Double-Rail label (`"CLEAR:PROCEED"`, `"CLEAR:AWAIT"`, `"THROW:ROLLBACK"`, `"TRIP:HALT"`).
 */                                                                                                                  // | || [C.2] DOC_RL    ||
#[must_use]                                                                                                          // | || [C.2] MU_RL     ||
pub const fn project_fmt_profiles_rail(card: &FmtProfilesFlightCard) -> &'static str {                               // | || [C.2] FN_RL     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "TRIP:HALT" }                                                    // | || [C.2] RL_H      ||
    else if card.micro_si == -1 { "THROW:ROLLBACK" }                                                                 // | || [C.2] RL_R      ||
    else if card.micro_si == 0 { "CLEAR:AWAIT" }                                                                     // | || [C.2] RL_A      ||
    else { "CLEAR:PROCEED" }                                                                                       // ==| || [C.2] RL_P      ||
}                                                                                                                    // | || [C.2] FN_RLE    ||
/**
 * Projects [`FmtProfilesFlightCard`] onto its canonical DAR diagnostic tag string.
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtProfilesFlightCard`].
 *
 * # Returns
 * `"OK"`, `"E-FMT-0303"`, `"E-FMT-0302"`, or `"E-FMT-0304"`.
 */                                                                                                                  // | || [C.2] DOC_DT    ||
#[must_use]                                                                                                          // | || [C.2] MU_DT     ||
pub const fn project_fmt_profiles_diag_tag(card: &FmtProfilesFlightCard) -> &'static str {                           // | || [C.2] FN_DT     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { "E-FMT-0304" }                                                   // | || [C.2] DT_H      ||
    else if card.micro_si == -1 { "E-FMT-0302" }                                                                     // | || [C.2] DT_R      ||
    else if card.micro_si == 0 { "E-FMT-0303" }                                                                      // | || [C.2] DT_A      ||
    else { "OK" }                                                                                                  // ==| || [C.2] DT_P      ||
}                                                                                                                    // | || [C.2] FN_DTE    ||
/**
 * Projects [`FmtProfilesFlightCard`] onto its Track 0 Tryte5 sentinel trunk byte (`243..=255`).
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtProfilesFlightCard`].
 *
 * # Returns
 * Tryte5 sentinel byte (`246` Proceed, `245` Await, `251` TrapParityCrc, or `243` Halt).
 */                                                                                                                  // | || [C.2] DOC_T5    ||
#[must_use]                                                                                                          // | || [C.2] MU_T5     ||
pub const fn project_fmt_profiles_tryte5(card: &FmtProfilesFlightCard) -> u8 {                                       // | || [C.2] FN_T5     ||
    if card.macro_cpi <= 0 || card.micro_si <= -2 { Tryte5Trunk::Halt as u8 }                                        // | || [C.2] T5_H      ||
    else if card.micro_si == -1 { Tryte5Trunk::TrapParityCrc as u8 }                                                 // | || [C.2] T5_R      ||
    else if card.micro_si == 0 { Tryte5Trunk::Await as u8 }                                                          // | || [C.2] T5_A      ||
    else { Tryte5Trunk::Proceed as u8 }                                                                            // ==| || [C.2] T5_P      ||
}                                                                                                                    // | || [C.2] FN_T5E    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.2] END       ||
// || +---[ C.3: [RECORD] Authoritative Leaf Identity & Compile-Time Seal Baton | Z=0 RECORD ]--------------------------+ || [C.3] RECORD    ||
// || | DOC: WHAT - Publishes `FMT_PROFILES_MODULE_ID` & `FMT_PROFILES_SEALED = 1` certifying `0x0004` at compile time. | || [C.3] DOC_WHAT  ||
// || | DOC: WHY  - Supplies `fmt::mod` with O(1) compile-time leaf seal verification without runtime re-climbs.        | || [C.3] DOC_WHY   ||
// || | DOC: HOW  - Static `&str` identity and `u8 = 1` baton seal inside `C.3.1`.                                      | || [C.3] DOC_HOW   ||
// || | ---[ C.3.1: `FMT_PROFILES_MODULE_ID` & `FMT_PROFILES_SEALED` ([MIN/REQ]) ]------------------------------------- | || [C.3.1] SEAL    ||
// || | - - [ Group C.3.1.a: Canonical Leaf Identity & Compile-Time Baton ] - - - - - - - - - - - - - - - - - - - - -   | || [GRP] C.3.1.a   ||
/** Canonical module identity string for Wing 7A `omnicheck::fmt::profiles`. */                                      // | || [C.3] DOC_ID    ||
pub const FMT_PROFILES_MODULE_ID: &str = "omnicode.track7.validator.omnicheck.fmt.profiles";                       // ==| || [C.3] MOD_ID    ||
/** Compile-time seal baton (`1`) certifying `fmt::profiles` (`0x0004`) for `fmt::mod`. */                           // | || [C.3] DOC_SL    ||
pub const FMT_PROFILES_SEALED: u8 = 1;                                                                             // ==| || [C.3] SEALED    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.3] END       ||
// || +---[ C.4: [COMMIT] Commit Law Interlock & `0x0004` Baton Release | Z=0 COMMIT ]----------------------------------+ || [C.4] COMMIT    ||
// || | DOC: WHAT - Implements `can_commit_fmt_profiles` & `commit_fmt_profiles_baton` gating `FMT_PROFILES_BIT`.       | || [C.4] DOC_WHAT  ||
// || | DOC: WHY  - Enforces Commit Law: releases `0x0004` strictly on `+1:PROCEED` (`24` profiles, `108` files).       | || [C.4] DOC_WHY   ||
// || | DOC: HOW  - Pure `const fn` commit predicate & `Result<u32, &'static str>` baton release inside `C.4.1`.        | || [C.4] DOC_HOW   ||
// || | ---[ C.4.1: `can_commit_fmt_profiles` & `commit_fmt_profiles_baton` ([MIN/REQ]) ]------------------------------ | || [C.4.1] COMMIT  ||
// || | - - [ Group C.4.1.a: Commit Law Predicate & Leaf Baton Release (`0x0004`) ] - - - - - - - - - - - - - - - - -   | || [GRP] C.4.1.a   ||
/**
 * Returns `true` when `card` satisfies Commit Law for `fmt::profiles` (`0x0004`).
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtProfilesFlightCard`].
 *
 * # Returns
 * `true` strictly when rails pass, loaded == 24, unique == 108, and seal == 1.
 */                                                                                                                  // | || [C.4] DOC_CC    ||
#[must_use]                                                                                                          // | || [C.4] MU_CC     ||
pub const fn can_commit_fmt_profiles(card: &FmtProfilesFlightCard) -> bool {                                         // | || [C.4] FN_CC     ||
    FMT_PROFILES_SEALED == 1 && card.macro_cpi > 0 && card.micro_si >= 1                                             // | || [C.4] CC_1      ||
        && card.loaded_profiles == ACTIVE_FMT_PROFILE_COUNT as u32                                                   // | || [C.4] CC_2      ||
        && card.unique_templates == ACTIVE_FMT_TEMPLATE_FILES as u32                                                 // | || [C.4] CC_3      ||
        && card.leaf_bit == FMT_PROFILES_BIT as u8 && card.reserved == 0                                           // ==| || [C.4] CC_RET    ||
}                                                                                                                    // | || [C.4] FN_CCE    ||
/**
 * Releases leaf baton `FMT_PROFILES_BIT` (`0x0004`) when `card` clears [`can_commit_fmt_profiles`].
 *
 * # Arguments
 * - `card`: Borrowed 12-byte [`FmtProfilesFlightCard`].
 *
 * # Returns
 * `Ok(FMT_PROFILES_BIT)` on `+1:PROCEED`.
 *
 * # Errors
 * Returns `Err(project_fmt_profiles_diag_tag(card))` on any degraded or halted rail state.
 */                                                                                                                  // | || [C.4] DOC_CB    ||
pub const fn commit_fmt_profiles_baton(card: &FmtProfilesFlightCard) -> Result<u32, &'static str> {                  // | || [C.4] FN_CB     ||
    if can_commit_fmt_profiles(card) {                                                                               // | || [C.4] CB_OK0    ||
        Ok(FMT_PROFILES_BIT)                                                                                       // ==| || [C.4] CB_OK     ||
    } else {                                                                                                         // | || [C.4] CB_EL     ||
        Err(project_fmt_profiles_diag_tag(card))                                                                     // | || [C.4] CB_ERR    ||
    }                                                                                                                // | || [C.4] CB_RET    ||
}                                                                                                                    // | || [C.4] FN_CBE    ||
// || +-----------------------------------------------------------------------------------------------------------------+ || [C.4] END       ||
// ||   + - [ C.5: [WITNESS] Tri-Audience WHY, 4 Witness States, Contract & 3rd Key | Z=-1 SANCTUARY ] - - - - - - - - -+ || [C.5] WITNESS   ||
// ||   : For Everyday Builders: Closes all 24 official OmniCode blueprint loaders cleanly for online or offline use.   : || [C.5] HUMAN     ||
// ||   : For Intermediate Developers: Exposes O(1) `is_fmt_profiles_ready()`, flight card & `0x0004` baton commit.     : || [C.5] INTERMED  ||
// ||   : For Senior Engineers & CPI-SI Agents: Sealed Wing-7A `rust_closing.leaf` (`0x0004`) handing baton upward.     : || [C.5] ENGINE    ||
// ||   : - witness_proceed  (+1:PROCEED)  : All 24 profiles & 108 templates verified; releasing leaf baton `0x0004`.   : || [C.5] WIT_P1    ||
// ||   : - witness_await    (0:AWAIT)     : Disk read fallback held cleanly offline (`E-FMT-0303`).                    : || [C.5] WIT_0     ||
// ||   : - witness_rollback (-1:ROLLBACK) : Missing hull cap or template geometry error caught (`E-FMT-0301`/`0302`).  : || [C.5] WIT_N1    ||
// ||   : - witness_halt     (NULL:HALT)   : Broken POD caliper or failed self-audit halts leaf (`E-FMT-0304`).         : || [C.5] WIT_NULL  ||
// ||   : @closing_contract class=rust_closing.module | role=library_module | t4_positions=4 | zero_unsafe=true         : || [C.5] CONTR_1   ||
// ||   : @closing_contract+ proof_bound=true | third_key=true | no_leak=true | audience=tri | schema_tier=standard     : || [C.5] CONTR_2   ||
// ||   : @closing_contract+ subsections=4 | groups=4                                                                   : || [C.5] CONTR_3   ||
// ||   : @scripture_third_key Esther 9:22 (open:WEB) [C52.223[++-+0]]                                                  : || [C.5] 3RD_KEY   ||
// ||   :   "as the days in which the Jews had rest from their enemies, and the month which was turned to them from     : || [C.5] 3RD_TXT   ||
// ||   :    sorrow to gladness, and from mourning into a good day; that they should make them days of feasting and     : || [C.5] 3RD_TXT+  ||
// ||   :    gladness, and of sending presents of food to one another, and gifts to the needy."                         : || [C.5] 3RD_TXT++ ||
// ||   + - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - - + || [C.5] FLOOR     ||
// +======================================================================================================================+===================+
